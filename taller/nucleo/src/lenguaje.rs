//! En qué lenguaje se construye. Lo elige el usuario; la tabla solo ayuda a compararlos.

use serde::{Deserialize, Serialize};

use crate::texto;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Eleccion {
    pub nombre: String,
    pub motivo: String,
    pub fecha: String,
}

pub struct Opcion {
    pub nombre: &'static str,
    pub memoria: &'static str,
    pub estado: &'static str,
    pub cuando: &'static str,
}

/// Resumen de `analisis/lenguajes.md`, del 30-12-2026.
pub const OPCIONES: [Opcion; 4] = [
    Opcion { nombre: "Rust", memoria: "Segura, se comprueba al compilar", estado: "Maduro", cuando: "Por defecto. Es lo que entienden los motores y tu Fábrica" },
    Opcion { nombre: "Zig", memoria: "Manual, con ayudas", estado: "Aún cambia", cuando: "Si importa el control fino o convivir con C" },
    Opcion { nombre: "Nim", memoria: "Automática", estado: "Estable", cuando: "Utilidades pequeñas y rápidas de escribir" },
    Opcion { nombre: "Blood", memoria: "Se comprueba al compilar, con fallos conocidos", estado: "Prealfa; en Windows, experimental", cuando: "Solo para experimentar, nunca para algo que vayas a usar" },
];

pub fn busca(nombre: &str) -> Option<&'static Opcion> {
    OPCIONES.iter().find(|o| o.nombre.eq_ignore_ascii_case(nombre.trim()))
}

pub fn tabla(nombre: &str, e: &Eleccion) -> String {
    let mut s = format!("# Lenguaje de {nombre}\n\n**Elegido: {}**, el {}.\n\nMotivo: {}\n\n| Lenguaje | Memoria | Estado | Cuándo conviene |\n|---|---|---|---|\n", e.nombre, e.fecha, texto::celda(&e.motivo));
    for o in &OPCIONES {
        s.push_str(&format!("| {} | {} | {} | {} |\n", o.nombre, o.memoria, o.estado, o.cuando));
    }
    s.push_str("\nLas mediciones y las fuentes están en `analisis/lenguajes.md`.\n");
    s
}
