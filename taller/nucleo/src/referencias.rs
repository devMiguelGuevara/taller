//! Lo que se consulta de otros proyectos y qué permite hacer su licencia. Es una guía para
//! decidir, no un consejo legal.

use serde::{Deserialize, Serialize};

use crate::texto;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Uso {
    SePuedeCopiar,
    SoloServicio,
    SoloIdeas,
}

impl Uso {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::SePuedeCopiar => "Se puede copiar",
            Self::SoloServicio => "Solo como servicio",
            Self::SoloIdeas => "Solo ideas",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Referencia {
    pub enlace: String,
    pub licencia: String,
    pub uso: Uso,
    pub motivo: String,
    #[serde(default)]
    pub nota: String,
    pub fecha: String,
}

/// Qué permite una licencia, por su nombre SPDX o el habitual. Ante la duda, solo ideas.
pub fn segun_licencia(licencia: &str) -> (Uso, &'static str) {
    const LIBRES: [&str; 14] = ["mit", "mit-0", "apache-2.0", "bsd-2-clause", "bsd-3-clause", "0bsd", "isc", "zlib", "unlicense", "cc0-1.0", "bsl-1.0", "unicode-3.0", "blueoak-1.0.0", "wtfpl"];
    let l = licencia.trim().to_lowercase().replace("apache 2.0", "apache-2.0").replace("apache2", "apache-2.0").replace('/', " or ");
    // Con paréntesis se exige que todas sean libres, sin interpretar cómo se combinan.
    let l = if l.contains('(') { l.replace(" or ", " and ").replace(['(', ')'], " ") } else { l };
    let opciones: Vec<Vec<&str>> = l.split(" or ").map(|o| o.split(" and ").map(str::trim).collect()).collect();
    if opciones.iter().any(|o| o.iter().all(|x| LIBRES.contains(x))) {
        return (Uso::SePuedeCopiar, "Conserva su aviso de licencia y de autor");
    }
    if l.contains("agpl") || l.contains("sspl") {
        return (Uso::SoloServicio, "Copiar su código obliga a publicar el tuyo, también si solo lo ofreces por red");
    }
    if l.contains("gpl") || l.contains("mpl") || l.contains("eupl") || l.contains("epl") {
        return (Uso::SoloIdeas, "Copiar su código obliga a publicar lo que lo use, en todo o en parte");
    }
    if l.trim().is_empty() || l.contains("ninguna") || l.contains("sin licencia") {
        return (Uso::SoloIdeas, "Sin licencia, todos los derechos son de su autor");
    }
    (Uso::SoloIdeas, "No reconozco esta licencia; léela antes de copiar nada")
}

pub fn tabla(nombre: &str, refs: &[Referencia]) -> String {
    let mut s = format!("# Referencias de {nombre}\n\nLas añade `taller`; no edites la tabla a mano, porque se vuelve a escribir. Es una guía, no un consejo legal.\n\n| Referencia | Licencia | Uso | Motivo | Nota |\n|---|---|---|---|---|\n");
    for r in refs {
        let c = texto::celda;
        let licencia = if r.licencia.trim().is_empty() { "ninguna".into() } else { c(&r.licencia) };
        s.push_str(&format!("| {} | {licencia} | **{}** | {} | {} |\n", c(&r.enlace), r.uso.etiqueta(), c(&r.motivo), c(&r.nota)));
    }
    s
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_licencia_cae_en_su_sitio() {
        for (l, uso) in [
            ("MIT", Uso::SePuedeCopiar),
            ("MIT OR Apache-2.0", Uso::SePuedeCopiar),
            ("MIT/Apache-2.0", Uso::SePuedeCopiar),
            ("Apache 2.0", Uso::SePuedeCopiar),
            ("GPL-3.0-only OR MIT", Uso::SePuedeCopiar),
            ("MIT AND GPL-3.0", Uso::SoloIdeas),
            ("(MIT OR Apache-2.0) AND Unicode-3.0", Uso::SePuedeCopiar),
            ("(MIT OR Apache-2.0) AND GPL-3.0", Uso::SoloIdeas),
            ("GPL-3.0", Uso::SoloIdeas),
            ("LGPL-2.1", Uso::SoloIdeas),
            ("MPL-2.0", Uso::SoloIdeas),
            ("AGPL-3.0", Uso::SoloServicio),
            ("", Uso::SoloIdeas),
            ("ninguna", Uso::SoloIdeas),
            ("Comercial de Pepe", Uso::SoloIdeas),
            ("Submit your code", Uso::SoloIdeas),
        ] {
            assert_eq!(segun_licencia(l).0, uso, "{l}");
        }
    }
}
