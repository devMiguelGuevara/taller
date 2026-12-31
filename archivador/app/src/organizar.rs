//! `organizar`: qué harían unas reglas con los archivos de una carpeta. **Solo simula**: aquí no
//! hay ninguna función que mueva, renombre o borre.

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::os::windows::fs::MetadataExt;
use std::path::Path;

use anyhow::{Context, bail, ensure};
use rf_core::organize::plan::plan;
use rf_core::organize::rule::{Action, FileFact, FileKind, Rule, RuleProblem};
use rf_core::organize::summary::summary;
use rf_core::organize::{Dest, PlanContext, ProtectedPaths, Unusable};
use serde_json::{Map, Value};

use crate::salida::{Estilo, cuenta, limpio, milisegundos, ruta};
use crate::textos::es;

const OCULTO_O_DE_SISTEMA: u32 = 0x2 | 0x4;

fn tipo(ext: &str) -> FileKind {
    match ext {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "heic" | "heif" | "avif" | "jxl" | "svg" | "ico" | "raw" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "psd" => FileKind::Image,
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "m4v" | "mpg" | "mpeg" | "3gp" | "flv" => FileKind::Video,
        "mp3" | "wav" | "flac" | "ogg" | "opus" | "m4a" | "aac" | "wma" | "aiff" | "mid" => FileKind::Audio,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "odp" | "txt" | "md" | "rtf" | "csv" | "epub" => FileKind::Document,
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "xz" | "bz2" | "zst" | "iso" | "cab" => FileKind::Archive,
        "exe" | "msi" | "msix" | "appx" | "bat" | "cmd" | "ps1" | "com" | "scr" | "jar" | "apk" => FileKind::Program,
        _ => FileKind::Other,
    }
}

/// Un nombre mal escrito no se puede pasar por alto: la librería lo ignora y usa el valor de fábrica.
fn solo_campos(m: &Map<String, Value>, validos: &[&str], donde: &str) -> anyhow::Result<()> {
    for k in m.keys() {
        ensure!(validos.contains(&k.as_str()), "{donde}: no existe el campo «{}». Valen: {}", limpio(k), validos.join(", "));
    }
    Ok(())
}

fn objeto<'a>(v: &'a Value, donde: &str) -> anyhow::Result<&'a Map<String, Value>> {
    v.as_object().with_context(|| format!("{donde}: se esperaba un objeto entre llaves"))
}

/// Lee las reglas con más rigor que la librería, por dos motivos: a ella le falta la acción y pone
/// «enviar a la papelera», y si el archivo está dañado lo **renombra**.
fn lee_reglas(archivo: &Path) -> anyhow::Result<Vec<Rule>> {
    let texto = match fs::read_to_string(archivo) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => bail!("no existe el archivo de reglas {}", ruta(archivo)),
        r => r.with_context(|| format!("no se puede leer {}", ruta(archivo)))?,
    };
    let v: Value = serde_json::from_str(texto.trim_start_matches('\u{feff}')).context("el archivo de reglas no es JSON válido")?;
    let raiz = objeto(&v, "el archivo de reglas")?;
    solo_campos(raiz, &["version", "auto_enabled", "next_id", "rules"], "el archivo de reglas")?;
    if let Some(n) = raiz.get("version") {
        ensure!(n.as_u64() == Some(1), "versión de reglas no admitida: {n}. Esta herramienta lee la 1");
    }
    ensure!(raiz.get("auto_enabled").is_none_or(|x| x == &Value::Bool(false)), "«auto_enabled» no se admite: esta versión solo simula");
    let lista = raiz.get("rules").and_then(Value::as_array).context("falta la lista «rules»")?;
    ensure!(!lista.is_empty(), "el archivo no tiene ninguna regla");

    let mut reglas = Vec::new();
    for (i, v) in lista.iter().enumerate() {
        let nombre = v.get("name").and_then(Value::as_str).map_or(String::new(), |n| format!(" «{}»", limpio(n)));
        let donde = format!("regla {}{nombre}", i + 1);
        let m = objeto(v, &donde)?;
        solo_campos(m, &["id", "name", "enabled", "folder", "subfolders", "join", "conditions", "action", "auto"], &donde)?;
        ensure!(m.get("auto").is_none_or(|x| x == &Value::Bool(false)), "{donde}: «auto» no se admite, esta versión solo simula");
        let accion = objeto(m.get("action").with_context(|| format!("{donde}: falta la acción («action»)"))?, &format!("{donde}, acción"))?;
        let campos: &[&str] = match accion.get("type").and_then(Value::as_str) {
            Some("move_to") => &["type", "folder"],
            Some("move_to_template" | "rename") => &["type", "template"],
            Some("recycle") => &["type"],
            otra => bail!("{donde}: acción desconocida «{}». Valen: move_to, move_to_template, rename, recycle", limpio(otra.unwrap_or(""))),
        };
        solo_campos(accion, campos, &format!("{donde}, acción"))?;
        let conds = m.get("conditions").and_then(Value::as_array).filter(|c| !c.is_empty());
        for c in conds.with_context(|| format!("{donde}: hace falta al menos una condición («conditions»)"))? {
            let c = objeto(c, &format!("{donde}, condición"))?;
            let campos: &[&str] = match c.get("type").and_then(Value::as_str) {
                Some("name") => &["type", "op", "text"],
                Some("extension") => &["type", "list"],
                Some("kind") => &["type", "kinds"],
                Some("size") => &["type", "cmp", "bytes"],
                Some("age") => &["type", "field", "cmp", "days"],
                otra => bail!("{donde}: condición desconocida «{}». Valen: name, extension, kind, size, age", limpio(otra.unwrap_or(""))),
            };
            solo_campos(c, campos, &format!("{donde}, condición"))?;
        }
        let mut r: Rule = serde_json::from_value(v.clone()).with_context(|| donde.clone())?;
        r.id = i as u32 + 1;
        if let Err(p) = r.validate() {
            let detalle = if let RuleProblem::UnknownVariable(x) = &p { format!(": {{{}}}", limpio(x)) } else { String::new() };
            bail!("{donde}: {}{detalle}", es(p.text()));
        }
        // una sola forma de escribir la carpeta: sin «..», con las barras de Windows
        r.folder = std::path::absolute(&r.folder)?;
        reglas.push(r);
    }
    ensure!(reglas.iter().any(|r| r.enabled), "no hay ninguna regla activada («enabled»)");
    Ok(reglas)
}

/// Los archivos de `dir` (y de sus subcarpetas, sin entrar en enlaces). Lo que no se puede leer va a `fallos`.
fn recoge(dir: &Path, sub: bool, vistos: &mut HashSet<String>, hechos: &mut Vec<FileFact>, fallos: &mut Vec<String>) {
    let mut pendientes = vec![dir.to_path_buf()];
    while let Some(d) = pendientes.pop() {
        let leida = fs::read_dir(&d).and_then(|l| l.collect::<Result<Vec<_>, _>>());
        let mut entradas = match leida {
            Ok(l) => l,
            Err(e) => {
                fallos.push(format!("{}: {e}", ruta(&d)));
                continue;
            }
        };
        entradas.sort_by_key(|e| e.file_name());
        for e in entradas {
            let p = e.path();
            let (Ok(t), Ok(m)) = (e.file_type(), e.metadata()) else {
                fallos.push(ruta(&p));
                continue;
            };
            if t.is_dir() {
                if sub {
                    pendientes.push(p);
                }
            } else if t.is_file() && vistos.insert(p.to_string_lossy().to_lowercase()) {
                let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
                let mut f = FileFact::new(p, m.len(), milisegundos(m.modified()), milisegundos(m.created()), tipo(&ext));
                f.hidden = m.file_attributes() & OCULTO_O_DE_SISTEMA != 0;
                hechos.push(f);
            }
        }
    }
}

pub fn organizar(archivo: &Path, out: &mut dyn Write, e: &Estilo) -> anyhow::Result<i32> {
    let reglas = lee_reglas(archivo)?;
    let prot = ProtectedPaths::from_env();
    ensure!(
        prot.windows.is_some() && prot.user_profile.is_some() && !prot.program_files.is_empty() && !prot.app_data.is_empty(),
        "no se puede saber qué carpetas hay que proteger: faltan variables de entorno de Windows"
    );

    let (mut vistos, mut hechos, mut fallos) = (HashSet::new(), Vec::new(), Vec::new());
    for r in reglas.iter().filter(|r| r.enabled) {
        // también la carpeta real, por si la de la regla es un enlace a una protegida
        let real = fs::canonicalize(&r.folder);
        for p in std::iter::once(&r.folder).chain(real.as_ref().ok()) {
            if let Some(no) = prot.refuse(p, r.subfolders) {
                bail!("regla «{}»: {}", limpio(&r.name), es(no.text()));
            }
        }
        ensure!(r.folder.is_dir(), "regla «{}»: no existe la carpeta {}", limpio(&r.name), ruta(&r.folder));
        recoge(&r.folder, r.subfolders, &mut vistos, &mut hechos, &mut fallos);
    }

    // ante la duda (sin permiso para mirar), el nombre se da por ocupado
    let existe = |p: &Path| !matches!(fs::symlink_metadata(p), Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory));
    let ahora = milisegundos(Ok(std::time::SystemTime::now()));
    let mut ctx = PlanContext::new(ahora, tipo, &existe, &prot);
    ctx.kind_labels = ["Imágenes", "Vídeos", "Audio", "Documentos", "Comprimidos", "Programas", "Otros"].map(String::from);
    let plan = plan(&reglas, &hechos, &ctx);

    writeln!(out, "{}\n", e.aviso("Simulación: no se mueve, renombra ni borra nada."))?;
    let casa = prot.user_profile.as_deref();
    for r in reglas.iter().filter(|r| r.enabled) {
        writeln!(out, "{}  {}", e.titulo(&format!("Regla «{}»", limpio(&r.name))), e.tenue(&limpio(&summary(r, &|s| es(s).to_string(), casa))))?;
        writeln!(out, "  en {}", ruta(&r.folder))?;
        let mut algo = false;
        for s in plan.steps.iter().filter(|s| s.rule_id == r.id) {
            algo = true;
            let de = ruta(s.source.strip_prefix(&r.folder).unwrap_or(&s.source));
            match &s.dest {
                Dest::Recycle => writeln!(out, "  {:<14} {de}", "a la papelera")?,
                Dest::Move(a) if a.parent() == s.source.parent() => writeln!(out, "  {:<14} {de}  →  {}", "renombrar", ruta(Path::new(a.file_name().unwrap_or_default())))?,
                Dest::Move(a) => {
                    let ocupado = !matches!(r.action, Action::Rename { .. }) && a.file_name() != s.source.file_name();
                    writeln!(out, "  {:<14} {de}  →  {}{}", "mover", ruta(a), if ocupado { e.aviso("  [nombre ocupado]") } else { String::new() })?;
                }
            }
        }
        for s in plan.skipped.iter().filter(|s| s.rule_id == r.id) {
            algo = true;
            writeln!(out, "  {:<14} {}  {}", "no se puede", ruta(s.source.strip_prefix(&r.folder).unwrap_or(&s.source)), e.aviso(es(s.reason.text())))?;
        }
        if plan.loops.iter().any(|(id, _)| *id == r.id) {
            algo = true;
            writeln!(out, "  {}", e.aviso("La regla se aplicaría otra vez a su propio resultado, así que no se usa."))?;
        }
        for (_, _, por) in plan.unusable.iter().filter(|(id, ..)| *id == r.id) {
            algo = true;
            let t = match por {
                Unusable::Problem(p) => p.text(),
                Unusable::Refused(p) => p.text(),
            };
            writeln!(out, "  {}", e.aviso(es(t)))?;
        }
        if !algo {
            writeln!(out, "  {}", e.tenue("Ningún archivo que cambiar."))?;
        }
        writeln!(out)?;
    }
    if !fallos.is_empty() {
        writeln!(out, "{}", e.aviso("No se pudo leer:"))?;
        for f in &fallos {
            writeln!(out, "  {f}")?;
        }
    }
    writeln!(
        out,
        "{} {} de {} · {} en su sitio · {} sin tocar (ocultos, de sistema o descargas a medias)",
        e.titulo("Resumen:"),
        cuenta(plan.steps.len(), "cambio", "cambios"),
        cuenta(hechos.len(), "archivo revisado", "archivos revisados"),
        plan.in_place,
        plan.ignored
    )?;
    Ok(if fallos.is_empty() { 0 } else { 2 })
}
