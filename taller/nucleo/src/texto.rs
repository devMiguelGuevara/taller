//! Textos seguros para mostrar, fechas y escritura de archivos.

use std::io::Write;
use std::path::Path;

/// Un texto que viene del disco o de un programa ajeno, con los caracteres de control y los que
/// cambian el sentido de la escritura a la vista (`foto\u{202e}gpj.exe` se vería «fotoexe.jpg»).
pub fn limpio(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        let oculto = matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{61c}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
        if c.is_control() || oculto {
            r.extend(c.escape_unicode());
        } else {
            r.push(c);
        }
    }
    r
}

/// Una ruta para mostrarla, con las barras de Windows.
pub fn ruta(p: &Path) -> String {
    limpio(&p.to_string_lossy().replace('/', std::path::MAIN_SEPARATOR_STR))
}

/// Texto ajeno dentro de un informe en Markdown: en una línea, sin que pueda crear enlaces,
/// tablas, etiquetas ni bloques, y recortado.
pub fn celda(s: &str) -> String {
    let mut r = String::new();
    for (i, c) in limpio(s).chars().enumerate() {
        if i == 200 {
            r.push('…');
            break;
        }
        if matches!(c, '|' | '`' | '[' | ']' | '<' | '>' | '*' | '_' | '#' | '\\' | '!' | '$') {
            r.push('\\');
        }
        r.push(c);
    }
    r
}

/// «1 archivo», «3 archivos».
pub fn cuenta(n: usize, uno: &str, varios: &str) -> String {
    format!("{n} {}", if n == 1 { uno } else { varios })
}

/// Fecha y hora local: (`2026-12-30`, `193015`).
pub fn ahora() -> (String, String) {
    #[cfg(windows)]
    let (a, m, d, h, mi, s) = {
        use windows_sys::Win32::System::SystemInformation::GetLocalTime;
        // SAFETY: GetLocalTime solo rellena la estructura que recibe.
        let t = unsafe {
            let mut t = std::mem::zeroed();
            GetLocalTime(&mut t);
            t
        };
        (t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
    };
    #[cfg(not(windows))]
    let (a, m, d, h, mi, s) = (1970, 1, 1, 0, 0, 0);
    (format!("{a:04}-{m:02}-{d:02}"), format!("{h:02}{mi:02}{s:02}"))
}

/// Escribe el archivo entero o no lo toca: primero uno temporal al lado y luego lo cambia.
pub fn escribe(destino: &Path, contenido: &[u8]) -> anyhow::Result<()> {
    use anyhow::Context;
    let mut nombre = destino.file_name().unwrap_or_default().to_os_string();
    nombre.push(format!(".{}.tmp", std::process::id()));
    let temporal = destino.with_file_name(nombre);
    let hecho = (|| -> std::io::Result<()> {
        let mut f = std::fs::File::create(&temporal)?;
        f.write_all(contenido)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&temporal, destino)
    })();
    if hecho.is_err() {
        let _ = std::fs::remove_file(&temporal);
    }
    hecho.with_context(|| format!("no se pudo guardar {}", ruta(destino)))
}

/// Huella para saber si un texto cambió. No sirve para seguridad.
pub fn huella(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.replace("\r\n", "\n").bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_texto_ajeno_no_altera_la_pantalla_ni_el_informe() {
        assert_eq!(limpio("foto\u{202e}gpj.exe"), "foto\\u{202e}gpj.exe");
        assert_eq!(celda("a|b\n[x](http://y) <img>"), "a\\|b\\\\u{a}\\[x\\](http://y) \\<img\\>");
        assert_eq!(celda(&"ñ".repeat(300)).chars().count(), 201);
    }

    #[test]
    fn la_huella_no_depende_del_fin_de_linea() {
        assert_eq!(huella("a\r\nb"), huella("a\nb"));
        assert_ne!(huella("a"), huella("b"));
    }
}
