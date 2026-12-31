//! `listar`: el contenido de un archivo comprimido, sin extraer nada.

use std::io::Write;
use std::path::Path;

use anyhow::{Context, bail};

use crate::salida::{Estilo, cuenta, fecha, limpio, ruta, tamano};

/// ¿Escribiría fuera de la carpeta al extraerlo sin cuidado?
fn peligrosa(nombre: &str) -> bool {
    let b = nombre.as_bytes();
    nombre.starts_with(['/', '\\']) || (b.len() > 1 && b[1] == b':' && b[0].is_ascii_alphabetic()) || nombre.split(['/', '\\']).any(|p| p == "..")
}

pub fn listar(archivo: &Path, out: &mut dyn Write, e: &Estilo) -> anyhow::Result<i32> {
    match std::fs::metadata(archivo) {
        Ok(m) if m.is_dir() => bail!("{} es una carpeta, no un archivo comprimido", ruta(archivo)),
        Err(x) if x.kind() == std::io::ErrorKind::NotFound => bail!("no existe {}", ruta(archivo)),
        r => r.with_context(|| format!("no se puede leer {}", ruta(archivo)))?,
    };
    // un archivo dañado no debe tumbar el programa, pase lo que pase en el lector
    let lista = std::panic::catch_unwind(|| rf_archive::list(archivo));
    let lista = match lista {
        Ok(r) => r?,
        Err(_) => bail!("{} está dañado y no se pudo leer", ruta(archivo)),
    };

    writeln!(out, "{}  {}\n", e.titulo("Contenido"), ruta(archivo))?;
    let mut total = 0u64;
    for x in &lista {
        let t = if x.is_dir { "carpeta".to_string() } else { tamano(x.size) };
        total = total.saturating_add(if x.is_dir { 0 } else { x.size });
        let nota = if peligrosa(&x.path) { e.aviso("  [ruta peligrosa]") } else { String::new() };
        let candado = if x.encrypted { e.tenue("  [con contraseña]") } else { String::new() };
        writeln!(out, "  {t:>10}  {}  {}{candado}{nota}", e.tenue(&format!("{:<16}", fecha(x.modified_ms))), limpio(&x.path))?;
    }
    if lista.is_empty() {
        writeln!(out, "  (vacío)")?;
    }
    let carpetas = lista.iter().filter(|x| x.is_dir).count();
    let mut resumen = format!("{}, {}", cuenta(lista.len() - carpetas, "archivo", "archivos"), cuenta(carpetas, "carpeta", "carpetas"));
    resumen += &format!(" · {} descomprimido", tamano(total));
    writeln!(out, "\n{} {resumen}", e.titulo("Resumen:"))?;
    let nombre = archivo.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    if [".tar", ".tgz", ".tbz", ".txz", ".tzst", ".cbt", ".iso"].iter().any(|x| nombre.contains(x)) {
        writeln!(out, "{}", e.tenue("Si contiene enlaces a otros archivos o carpetas, no aparecen en esta lista."))?;
    }
    let malas = lista.iter().filter(|x| peligrosa(&x.path)).count();
    if malas > 0 {
        let q = cuenta(malas, "ruta peligrosa", "rutas peligrosas");
        writeln!(out, "{}", e.aviso(&format!("Cuidado: {q}. Al extraer podría escribir fuera de la carpeta elegida.")))?;
    }
    Ok(0)
}
