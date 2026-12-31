//! Cómo se muestran las cosas: colores solo en una terminal que los admite, tamaños, fechas y
//! nombres sin caracteres que puedan engañar o alterar la terminal.

use std::io::IsTerminal;

pub struct Estilo {
    color: bool,
}

impl Estilo {
    pub fn detectar() -> Self {
        let hay = |v: &str| std::env::var_os(v).is_some_and(|x| !x.is_empty());
        Estilo { color: std::io::stdout().is_terminal() && !hay("NO_COLOR") && (hay("WT_SESSION") || hay("TERM")) }
    }

    fn pinta(&self, codigo: &str, t: &str) -> String {
        if self.color { format!("\x1b[{codigo}m{t}\x1b[0m") } else { t.to_string() }
    }

    pub fn titulo(&self, t: &str) -> String {
        self.pinta("1", t)
    }
    pub fn tenue(&self, t: &str) -> String {
        self.pinta("2", t)
    }
    pub fn bien(&self, t: &str) -> String {
        self.pinta("32", t)
    }
    pub fn aviso(&self, t: &str) -> String {
        self.pinta("33", t)
    }
}

/// Un nombre que viene del disco o de un archivo comprimido, con los caracteres de control y los
/// que cambian el sentido de la escritura a la vista (`foto\u{202e}gpj.exe` se vería «fotoexe.jpg»).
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

pub fn ruta(p: &std::path::Path) -> String {
    limpio(&p.to_string_lossy())
}

pub fn tamano(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let (mut n, mut u) = (bytes as f64, 0);
    while n >= 1023.95 && u < 5 {
        n /= 1024.0;
        u += 1;
    }
    format!("{n:.1} {}", ["B", "KB", "MB", "GB", "TB", "PB"][u]).replace('.', ",")
}

/// «1 archivo», «3 archivos».
pub fn cuenta(n: usize, uno: &str, varios: &str) -> String {
    format!("{n} {}", if n == 1 { uno } else { varios })
}

/// Fecha y hora local; «sin fecha» si no se conoce.
pub fn fecha(ms: i64) -> String {
    use chrono::TimeZone;
    if ms == 0 {
        return "sin fecha".into();
    }
    chrono::Local.timestamp_millis_opt(ms).single().map_or("sin fecha".into(), |d| d.format("%Y-%m-%d %H:%M").to_string())
}

/// Milisegundos desde 1970, también antes de esa fecha; 0 si no se conoce.
pub fn milisegundos(t: std::io::Result<std::time::SystemTime>) -> i64 {
    match t.map(|t| t.duration_since(std::time::UNIX_EPOCH)) {
        Ok(Ok(d)) => d.as_millis() as i64,
        Ok(Err(e)) => -(e.duration().as_millis() as i64),
        Err(_) => 0,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nombres_y_tamanos() {
        assert_eq!(limpio("añoñ 👨‍👩‍👧.txt"), "añoñ 👨‍👩‍👧.txt");
        assert_eq!(limpio("a\u{1b}[2J\u{202e}b\n"), "a\\u{1b}[2J\\u{202e}b\\u{a}");
        assert_eq!([tamano(0), tamano(1023), tamano(1536), tamano(1024 * 1024 - 1), tamano(5 << 30)], ["0 B", "1023 B", "1,5 KB", "1,0 MB", "5,0 GB"]);
        assert_eq!(fecha(0), "sin fecha");
    }
}
