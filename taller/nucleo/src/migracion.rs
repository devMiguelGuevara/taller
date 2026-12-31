//! El plan de migración de rust-anything, resumido en español.

use anyhow::{Context, ensure};
use serde::Deserialize;

use crate::texto::{celda, cuenta};

#[derive(Deserialize)]
struct Informe {
    schema: String,
    language: String,
    summary: Cuentas,
    units: Vec<Unidad>,
    start_here: Vec<String>,
    dependencies: Vec<Dependencia>,
    #[serde(default)]
    warnings: Vec<String>,
    #[serde(default)]
    scope: Option<Alcance>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
pub struct Cuentas {
    pub source_files: usize,
    pub test_files: usize,
    pub loc: usize,
    pub units: usize,
    pub ready: usize,
    pub caution: usize,
    pub blocked: usize,
    pub keep: usize,
    pub parse_errors: usize,
}

#[derive(Deserialize)]
struct Unidad {
    id: String,
    loc: usize,
    wave: usize,
    status: String,
    risks: Vec<Riesgo>,
    external_deps: Vec<String>,
    direct_tests: usize,
}

#[derive(Deserialize)]
struct Riesgo {
    risk: String,
    severity: String,
    count: usize,
    samples: Vec<String>,
}

#[derive(Deserialize)]
struct Dependencia {
    name: String,
    used_by: usize,
    crates: Option<String>,
    fit: String,
}

#[derive(Default, Deserialize)]
struct Alcance {
    #[serde(default)]
    left_out: Vec<serde_json::Value>,
}

/// Una parte del código que se puede pasar por separado.
#[derive(Clone, Debug, PartialEq)]
pub struct Pieza {
    pub nombre: String,
    pub lineas: usize,
    pub vuelta: usize,
    pub estado: Paso,
    pub dificultades: Vec<String>,
    pub pruebas: usize,
    pub motivo: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Paso {
    Lista,
    Cuidado,
    Bloqueada,
    SeQueda,
}

impl Paso {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Lista => "Lista",
            Self::Cuidado => "Con cuidado",
            Self::Bloqueada => "Bloqueada",
            Self::SeQueda => "Se queda",
        }
    }
}

pub struct Plan {
    pub titular: String,
    pub cuentas: Cuentas,
    /// Primero las que el motor recomienda, en su orden; después, el resto.
    pub piezas: Vec<Pieza>,
    pub texto: String,
}

/// Todo lo que rust-anything avisa que cambia al pasar a Rust.
pub const RIESGOS: [(&str, &str); 36] = [
    ("string-offsets", "Posiciones dentro de textos"),
    ("regex-syntax", "Expresiones regulares"),
    ("dynamic-regex", "Expresiones regulares creadas al vuelo"),
    ("dynamic-code", "Código generado al vuelo"),
    ("dynamic-typing", "Tipos que cambian"),
    ("ordered-collections", "Listas y mapas con orden"),
    ("exceptions", "Excepciones"),
    ("async", "Tareas asíncronas"),
    ("generators", "Generadores"),
    ("class-inheritance", "Herencia de clases"),
    ("reflection", "Código que se examina a sí mismo"),
    ("callbacks", "Funciones pasadas como datos"),
    ("number-semantics", "Números con decimales"),
    ("json", "Lectura y escritura de JSON"),
    ("integer-semantics", "Tamaño de los enteros"),
    ("division-semantics", "División y resto"),
    ("unordered-iteration", "Recorridos sin orden fijo"),
    ("pointers", "Punteros"),
    ("concurrency", "Hilos y bloqueos"),
    ("null-references", "Valores nulos"),
    ("monkeypatching", "Clases modificadas en marcha"),
    ("already-compiled", "Ya está compilado: Rust aporta poco"),
    ("array-parameters", "Matrices de numpy"),
    ("platform-specific", "Depende del procesador"),
    ("clock-and-random", "Reloj o azar"),
    ("pipeline-output", "Salida por la tubería de PowerShell"),
    ("case-insensitive", "No distingue mayúsculas"),
    ("loose-conversion", "Conversiones automáticas"),
    ("intl", "Reglas de cada idioma"),
    ("date-parsing", "Lectura de fechas"),
    ("web-apis", "Funciones del navegador"),
    ("swift-traps", "Paradas de seguridad de Swift"),
    ("grapheme-strings", "Letras compuestas de Swift"),
    ("double-formatting", "Formato de decimales de Swift"),
    ("shared-state", "Variables compartidas"),
    ("app-state", "Estado de la aplicación en marcha"),
];

fn lenguaje(c: &str) -> String {
    match c {
        "ts" => "TypeScript o JavaScript".into(),
        "python" => "Python".into(),
        "c" => "C".into(),
        "go" => "Go".into(),
        "ruby" => "Ruby".into(),
        "java" => "Java".into(),
        "kotlin" => "Kotlin".into(),
        "php" => "PHP".into(),
        "csharp" => "C#".into(),
        "powershell" => "PowerShell".into(),
        "swift" => "Swift".into(),
        otro => celda(otro),
    }
}

/// Entiende la respuesta del motor y la resume. No recalcula nada: los datos son los suyos.
pub fn lee(nombre: &str, json: &[u8]) -> anyhow::Result<Plan> {
    let i: Informe = serde_json::from_slice(json).ok().context("la respuesta del motor de migración no se entiende; puede ser de otra versión")?;
    ensure!(i.schema == "rust-anything/analyze@1", "el motor de migración responde en un formato que taller no conoce ({})", celda(&i.schema));

    let mut piezas: Vec<(usize, Pieza)> = i.units.iter().map(|u| (i.start_here.iter().position(|s| *s == u.id).unwrap_or(usize::MAX), pieza(u, &i.dependencies))).collect();
    piezas.sort_by(|(a, x), (b, y)| a.cmp(b).then(x.estado.cmp(&y.estado)).then(x.vuelta.cmp(&y.vuelta)).then(x.nombre.cmp(&y.nombre)));
    let recomendadas = piezas.iter().filter(|(n, _)| *n != usize::MAX).count();
    let piezas: Vec<Pieza> = piezas.into_iter().map(|(_, p)| p).collect();

    let c = i.summary;
    let titular = if c.units == 0 {
        "No hay nada que pasar a Rust".to_string()
    } else {
        format!("{} de {} listas para pasar a Rust", c.ready, cuenta(c.units, "pieza", "piezas"))
    };
    let mut t = format!("# Plan de migración de {nombre}\n\n**{titular}.** Lenguaje analizado: {}.\n", lenguaje(&i.language));
    t.push_str(&format!(
        "\n| Archivos | De pruebas | Líneas | Listas | Con cuidado | Bloqueadas | Se quedan |\n|---|---|---|---|---|---|---|\n| {} | {} | {} | {} | {} | {} | {} |\n",
        c.source_files, c.test_files, c.loc, c.ready, c.caution, c.blocked, c.keep
    ));
    if c.parse_errors > 0 {
        t.push_str(&format!("\n**Ojo:** {} con errores de sintaxis; lo que diga de esos archivos puede estar incompleto.\n", cuenta(c.parse_errors, "archivo", "archivos")));
    }
    let fuera = i.scope.unwrap_or_default().left_out.len();
    if fuera > 0 {
        t.push_str(&format!("\nEl motor dejó fuera {} que no forman parte del código publicado, como demos o documentación. La lista está en los datos.\n", cuenta(fuera, "grupo de archivos", "grupos de archivos")));
    }
    // Lo que diga de la versión de Node solo importa para ejecutar el original, y aquí no se hace.
    let avisos: Vec<&String> = i.warnings.iter().filter(|w| !w.starts_with("this machine runs Node")).collect();
    if !avisos.is_empty() {
        t.push_str("\n## Avisos del motor, en inglés\n\n");
        for w in avisos {
            t.push_str(&format!("- {}\n", celda(w)));
        }
    }
    if recomendadas > 0 {
        t.push_str("\n## Por dónde empezar\n\n| Pieza | Líneas | Estado | Pruebas | Lo más delicado |\n|---|---|---|---|---|\n");
        for p in &piezas[..recomendadas] {
            fila(&mut t, p);
        }
    }
    let resto = &piezas[recomendadas..];
    if !resto.is_empty() {
        t.push_str("\n## El resto\n\n| Pieza | Líneas | Estado | Pruebas | Lo más delicado |\n|---|---|---|---|---|\n");
        for p in resto.iter().take(200) {
            fila(&mut t, p);
        }
        if resto.len() > 200 {
            t.push_str(&format!("\nY {} más, en los datos.\n", resto.len() - 200));
        }
    }
    if i.dependencies.iter().any(|d| d.used_by > 0) {
        t.push_str("\n## Dependencias\n\n| Hoy | En Rust | ¿Encaja? | Piezas que la usan |\n|---|---|---|---|\n");
        for d in i.dependencies.iter().filter(|d| d.used_by > 0).take(200) {
            let encaja = match d.fit.as_str() {
                "good" => "Sí",
                "partial" => "En parte",
                "none" => "No hay equivalente",
                _ => "Sin datos",
            };
            t.push_str(&format!("| {} | {} | {encaja} | {} |\n", celda(&d.name), d.crates.as_deref().map_or("—".into(), celda), d.used_by));
        }
    }
    t.push_str("\nLos datos son de rust-anything, que solo lee el código. «Lista» quiere decir que parece fácil por cómo está escrita, no que esté probada.\n");
    Ok(Plan { titular, cuentas: c, piezas, texto: t })
}

fn pieza(u: &Unidad, deps: &[Dependencia]) -> Pieza {
    let estado = match u.status.as_str() {
        "ready" => Paso::Lista,
        "blocked" => Paso::Bloqueada,
        "keep" => Paso::SeQueda,
        _ => Paso::Cuidado,
    };
    let peso = |s: &str| ["high", "medium", "low"].iter().position(|x| *x == s).unwrap_or(3);
    let mut r: Vec<&Riesgo> = u.risks.iter().collect();
    r.sort_by_key(|r| (peso(&r.severity), std::cmp::Reverse(r.count)));
    let dificultades = r
        .iter()
        .map(|r| {
            let n = RIESGOS.iter().find(|(c, _)| *c == r.risk).map_or(r.risk.as_str(), |(_, e)| e);
            match r.samples.first() {
                Some(donde) => format!("{n} ({}, desde {donde})", r.count),
                None => format!("{n} ({})", r.count),
            }
        })
        .collect();
    let motivo = match estado {
        Paso::Bloqueada => {
            let sin: Vec<&str> = u.external_deps.iter().filter(|d| deps.iter().any(|x| x.name == **d && x.fit == "none")).map(String::as_str).collect();
            if sin.is_empty() { "Usa código que se genera al vuelo".into() } else { format!("Usa algo sin equivalente en Rust: {}", sin.join(", ")) }
        }
        Paso::SeQueda => "Es interfaz o depende del editor: conviene dejarla como está".into(),
        _ => String::new(),
    };
    Pieza { nombre: u.id.clone(), lineas: u.loc, vuelta: u.wave, estado, dificultades, pruebas: u.direct_tests, motivo }
}

fn fila(t: &mut String, p: &Pieza) {
    let detalle = if p.motivo.is_empty() {
        let d: Vec<String> = p.dificultades.iter().take(3).map(|x| celda(x)).collect();
        if d.is_empty() { "Nada destacable".into() } else { d.join("; ") }
    } else {
        celda(&p.motivo)
    };
    let pruebas = if p.pruebas == 0 { "No tiene".to_string() } else { p.pruebas.to_string() };
    t.push_str(&format!("| {} | {} | {} | {pruebas} | {detalle} |\n", celda(&p.nombre), p.lineas, p.estado.etiqueta()));
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Si una versión nueva del motor añade una dificultad, esta prueba lo dice.
    #[test]
    fn todas_las_dificultades_del_motor_tienen_nombre_en_espanol() {
        let f = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../repos/rust-anything/src/risks.rs")).expect("falta repos/rust-anything");
        let cuerpo = f.split("pub enum Risk {").nth(1).unwrap().split("\n}").next().unwrap();
        let motor: Vec<String> = cuerpo
            .lines()
            .map(str::trim)
            .filter(|l| !l.starts_with("//") && l.ends_with(','))
            .map(|l| l.trim_end_matches(',').chars().enumerate().flat_map(|(i, c)| (c.is_uppercase() && i > 0).then_some('-').into_iter().chain(c.to_lowercase())).collect())
            .collect();
        let nuestras: Vec<&str> = RIESGOS.iter().map(|(c, _)| *c).collect();
        assert_eq!(motor, nuestras);
    }

    const BUENO: &str = r#"{"schema":"rust-anything/analyze@1","language":"ts","summary":{"packages":1,"source_files":3,"test_files":1,"ui_files":0,"loc":30,"units":3,"ready":1,"caution":0,"blocked":2,"keep":0,"parse_errors":0},
        "units":[
          {"id":"a|b.ts","loc":10,"wave":0,"status":"blocked","risks":[],"external_deps":["svelte"],"direct_tests":0},
          {"id":"c.ts","loc":5,"wave":0,"status":"blocked","risks":[{"risk":"dynamic-code","severity":"high","count":1,"samples":["c.ts:1"]}],"external_deps":[],"direct_tests":0},
          {"id":"z.ts","loc":15,"wave":1,"status":"ready","risks":[{"risk":"json","severity":"low","count":9,"samples":[]},{"risk":"nuevo-raro","severity":"high","count":2,"samples":["z.ts:4"]}],"external_deps":[],"direct_tests":2}],
        "start_here":["z.ts"],"dependencies":[{"name":"svelte","used_by":1,"crates":null,"fit":"none","note":""}]}"#;

    #[test]
    fn se_resume_en_el_orden_del_motor() {
        let p = lee("x", BUENO.as_bytes()).unwrap();
        assert_eq!(p.titular, "1 de 3 piezas listas para pasar a Rust");
        assert_eq!(p.piezas.iter().map(|p| p.nombre.as_str()).collect::<Vec<_>>(), ["z.ts", "a|b.ts", "c.ts"]);
        assert_eq!(p.piezas[0].dificultades, ["nuevo-raro (2, desde z.ts:4)", "Lectura y escritura de JSON (9)"]);
        assert!(p.piezas[1].motivo.ends_with("svelte") && p.piezas[2].motivo.contains("al vuelo"));
        assert!(p.texto.contains("a\\|b.ts") && p.texto.contains("No hay equivalente"), "{}", p.texto);
    }

    #[test]
    fn una_respuesta_rara_no_se_da_por_buena() {
        for j in ["", "{}", "[]", &BUENO[..200], &BUENO.replace("analyze@1", "analyze@2")] {
            assert!(lee("x", j.as_bytes()).is_err(), "{j}");
        }
    }
}
