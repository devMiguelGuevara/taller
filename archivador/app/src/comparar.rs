//! `comparar`: qué falta, sobra o cambia entre dos carpetas. Solo lee.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::os::windows::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};

use rf_core::panecompare::{self, ContentPair, Mark, name_key};
use rf_core::treecompare::{Options, Side, TreeItem, TreeSource, walk};

use crate::salida::{Estilo, cuenta, limpio, milisegundos, ruta};

/// El contenido está solo en la nube (OneDrive y similares): leerlo lo descargaría.
const SOLO_EN_LA_NUBE: u32 = 0x0040_0000 | 0x0004_0000 | 0x1000;

struct Disco<'a> {
    a: &'a Path,
    b: &'a Path,
    /// Nombres de una misma carpeta que solo cambian en mayúsculas: Windows no suele permitirlos.
    repetidos: Vec<String>,
}

fn mismo_contenido(a: &Path, b: &Path) -> io::Result<bool> {
    for p in [a, b] {
        if fs::metadata(p)?.file_attributes() & SOLO_EN_LA_NUBE != 0 {
            return Err(io::Error::other("está solo en la nube y no se ha descargado para leerlo"));
        }
    }
    // nunca se cancela, así que la respuesta siempre llega
    Ok(panecompare::same_content(a, b, &mut |_| {}, &|| false)?.unwrap_or(false))
}

impl TreeSource for Disco<'_> {
    fn list(&mut self, side: Side, rel: &str) -> io::Result<Vec<TreeItem>> {
        let base = if side == Side::Left { self.a } else { self.b };
        let dir = if rel.is_empty() { base.to_path_buf() } else { base.join(rel) };
        let (mut lista, mut vistos) = (Vec::new(), HashSet::new());
        for e in fs::read_dir(&dir)? {
            let e = e?;
            let (tipo, m) = (e.file_type()?, e.metadata()?);
            let name = e.file_name().to_string_lossy().into_owned();
            if !vistos.insert(name_key(&name)) {
                self.repetidos.push(ruta(&dir.join(&name)));
            }
            lista.push(TreeItem { name, dir: tipo.is_dir() || tipo.is_symlink_dir(), size: m.len(), modified_ms: milisegundos(m.modified()), link: tipo.is_symlink() });
        }
        Ok(lista)
    }

    fn same_content(&mut self, left: &str, right: &str, _: &ContentPair) -> io::Result<Option<bool>> {
        mismo_contenido(&self.a.join(left), &self.b.join(right)).map(Some)
    }
}

/// Los grupos del informe, en el orden en que se muestran.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Grupo {
    SoloA,
    SoloB,
    RecienteA,
    RecienteB,
    Tamano,
    Contenido,
    Tipo,
    Fecha,
}

impl Grupo {
    fn titulo(self) -> &'static str {
        match self {
            Grupo::SoloA => "Solo en A",
            Grupo::SoloB => "Solo en B",
            Grupo::RecienteA => "Más recientes en A",
            Grupo::RecienteB => "Más recientes en B",
            Grupo::Tamano => "Misma fecha y distinto tamaño",
            Grupo::Contenido => "Distintos por dentro",
            Grupo::Tipo => "Archivo en un lado y carpeta en el otro",
            Grupo::Fecha => "Solo cambia la fecha (el contenido es igual)",
        }
    }
}

fn carpeta(p: &Path) -> anyhow::Result<PathBuf> {
    match fs::metadata(p) {
        Ok(m) if m.is_dir() => Ok(std::path::absolute(p)?),
        Ok(_) => anyhow::bail!("{} no es una carpeta", ruta(p)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => anyhow::bail!("no existe la carpeta {}", ruta(p)),
        Err(e) => Err(anyhow::Error::new(e).context(format!("no se puede leer {}", ruta(p)))),
    }
}

/// Devuelve 0 si coinciden, 1 si hay diferencias y 2 si algo no se pudo leer.
pub fn comparar(a: &Path, b: &Path, contenido: bool, out: &mut dyn Write, e: &Estilo) -> anyhow::Result<i32> {
    let (a, b) = (carpeta(a)?, carpeta(b)?);
    let mut disco = Disco { a: &a, b: &b, repetidos: Vec::new() };
    let mut halladas: Vec<(Grupo, String, Option<String>)> = Vec::new();
    let opciones = Options { contents: contenido, ..Options::default() };
    let fin = walk(&mut disco, &opciones, &|| false, &mut |f| {
        let grupo = match (f.left_mark, f.right_mark) {
            (Some(Mark::DiffersInside), _) => return,
            (Some(Mark::Unique), _) => Grupo::SoloA,
            (_, Some(Mark::Unique)) => Grupo::SoloB,
            (Some(Mark::Newer), _) => Grupo::RecienteA,
            (Some(Mark::Older), _) => Grupo::RecienteB,
            (Some(Mark::ContentDiffers), _) => Grupo::Contenido,
            (Some(Mark::KindDiffers), _) => Grupo::Tipo,
            _ => Grupo::Tamano,
        };
        halladas.push((grupo, f.left.or(f.right).unwrap_or_default().to_string(), f.right.map(str::to_string)));
    });

    let mut ilegibles: Vec<String> = Vec::new();
    for u in &fin.unreadable {
        let base = if u.side == Some(Side::Right) { &b } else { &a };
        ilegibles.push(format!("{}: {}", ruta(&base.join(&u.path)), limpio(&u.error)));
    }
    let mut sin_leer = fin.unreadable_count;

    let mut grupos: BTreeMap<Grupo, Vec<String>> = BTreeMap::new();
    for (mut grupo, rel, rel_b) in halladas {
        // la librería no abre los que tienen otra fecha; aquí se mira si en realidad son iguales
        if contenido && matches!(grupo, Grupo::RecienteA | Grupo::RecienteB) {
            let (pa, pb) = (a.join(&rel), b.join(rel_b.as_deref().unwrap_or(&rel)));
            match mismo_contenido(&pa, &pb) {
                Ok(true) => grupo = Grupo::Fecha,
                Ok(false) => {}
                Err(x) => {
                    sin_leer += 1;
                    ilegibles.push(format!("{}: {x}", ruta(&pa)));
                }
            }
        }
        let base = if grupo == Grupo::SoloB { &b } else { &a };
        let es_carpeta = matches!(grupo, Grupo::SoloA | Grupo::SoloB) && fs::symlink_metadata(base.join(&rel)).is_ok_and(|m| m.is_dir());
        grupos.entry(grupo).or_default().push(limpio(&rel) + if es_carpeta { "\\" } else { "" });
    }

    writeln!(out, "{}\n  A  {}\n  B  {}\n", e.titulo("Comparar carpetas"), ruta(&a), ruta(&b))?;
    let total: usize = grupos.values().map(Vec::len).sum();
    for (g, mut v) in grupos {
        v.sort_by_key(|r| r.to_lowercase());
        writeln!(out, "{}", e.titulo(&format!("{} ({})", g.titulo(), v.len())))?;
        for r in v {
            writeln!(out, "  {r}")?;
        }
        writeln!(out)?;
    }

    let completa = sin_leer == 0 && fin.too_deep == 0 && disco.repetidos.is_empty();
    if total == 0 && completa {
        let que = if contenido { "nombres, tamaños, fechas y contenido" } else { "nombres, tamaños y fechas" };
        writeln!(out, "{}", e.bien(&format!("Las dos carpetas coinciden en {que}.")))?;
    }
    if !contenido {
        writeln!(out, "{}", e.tenue("No se ha leído el contenido de los archivos: añade --contenido para comprobarlo."))?;
    }
    if fin.links_not_entered > 0 {
        writeln!(out, "{}", e.aviso(&format!("No se ha entrado en {} a otra carpeta.", cuenta(fin.links_not_entered, "enlace", "enlaces"))))?;
    }
    if !completa {
        writeln!(out, "{}", e.aviso("La comparación está incompleta:"))?;
        for i in &ilegibles {
            writeln!(out, "  {i}")?;
        }
        if sin_leer > ilegibles.len() {
            writeln!(out, "  … y {} más que no se pudieron leer", sin_leer - ilegibles.len())?;
        }
        if fin.too_deep > 0 {
            writeln!(out, "  {} con demasiados niveles", cuenta(fin.too_deep, "carpeta", "carpetas"))?;
        }
        for r in &disco.repetidos {
            writeln!(out, "  {r}: hay otro nombre igual salvo en las mayúsculas")?;
        }
    }
    let difs = cuenta(total, "diferencia", "diferencias");
    writeln!(out, "{} {difs} · {} leídos en {}", e.titulo("Resumen:"), cuenta(fin.items_seen as usize, "elemento", "elementos"), cuenta(fin.folders_listed as usize, "carpeta", "carpetas"))?;
    Ok(if !completa { 2 } else { (total > 0) as i32 })
}
