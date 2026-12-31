//! El paquete `app.asar` de las aplicaciones Electron: lista sus archivos y copia su código como
//! texto a una carpeta de análisis. No ejecuta nada.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, ensure};
use serde_json::Value;

const MAX_INDICE: u32 = 64 << 20;
const MAX_ARCHIVO: u64 = 32 << 20;
const MAX_TOTAL: u64 = 512 << 20;
const CODIGO: [&str; 12] = ["js", "cjs", "mjs", "jsx", "ts", "tsx", "json", "html", "css", "vue", "svelte", "map"];

#[derive(Clone, Debug, PartialEq)]
pub struct Dentro {
    pub ruta: String,
    pub tamano: u64,
    desde: Option<u64>,
}

pub fn es_asar(cabecera: &[u8]) -> bool {
    let n = |i: usize| cabecera.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    n(0) == Some(4) && matches!((n(4), n(8), n(12)), (Some(a), Some(b), Some(c)) if a >= b.saturating_add(4) && b >= c.saturating_add(4) && c > 1) && cabecera.get(16) == Some(&b'{')
}

pub fn lista(p: &Path) -> anyhow::Result<Vec<Dentro>> {
    let mut f = File::open(p).with_context(|| format!("no se pudo leer {}", crate::texto::ruta(p)))?;
    let mut c = [0; 17];
    f.read_exact(&mut c).ok().filter(|()| es_asar(&c)).context("el paquete .asar está dañado")?;
    let n = |i: usize| u32::from_le_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]);
    let (cabecera, indice) = (n(4), n(12));
    ensure!(indice <= MAX_INDICE && indice <= cabecera, "el índice del paquete .asar no es creíble");
    let mut j = vec![0; indice as usize];
    f.seek(SeekFrom::Start(16))?;
    f.read_exact(&mut j).ok().context("el paquete .asar está cortado")?;
    let j: Value = serde_json::from_slice(&j).ok().context("el índice del paquete .asar no se entiende")?;
    let mut r = Vec::new();
    recorre(&j, "", 8 + u64::from(cabecera), 0, &mut r)?;
    Ok(r)
}

fn recorre(v: &Value, base: &str, inicio: u64, nivel: usize, r: &mut Vec<Dentro>) -> anyhow::Result<()> {
    ensure!(nivel < 100 && r.len() < 200_000, "el paquete .asar tiene demasiados archivos o niveles");
    for (nombre, x) in v.get("files").and_then(Value::as_object).into_iter().flatten() {
        let ruta = if base.is_empty() { nombre.clone() } else { format!("{base}/{nombre}") };
        if x.get("files").is_some() {
            recorre(x, &ruta, inicio, nivel + 1, r)?;
        } else if let Some(tamano) = x.get("size").and_then(Value::as_u64) {
            // Los que van fuera del paquete («unpacked») se listan, pero no tienen contenido aquí.
            let desde = x.get("offset").and_then(Value::as_str).and_then(|o| o.parse::<u64>().ok()).and_then(|o| o.checked_add(inicio));
            r.push(Dentro { ruta, tamano, desde });
        }
    }
    Ok(())
}

/// Una ruta de dentro del paquete que se puede usar en Windows sin salir de la carpeta de destino.
fn segura(ruta: &str) -> Option<PathBuf> {
    let p = Path::new(ruta);
    let bien = !ruta.is_empty() && p.components().all(|c| matches!(c, Component::Normal(_))) && ruta.split('/').all(crate::proyecto::nombre_valido);
    bien.then(|| p.to_path_buf())
}

/// Es de una biblioteca de terceros, no del programa.
pub fn ajeno(ruta: &str) -> bool {
    ruta.split('/').any(|x| x == "node_modules")
}

/// Copia el código propio del programa a `destino`, que no debe existir. Devuelve cuántos archivos
/// copió y cuántos dejó por su tamaño o por su nombre.
pub fn copia_codigo(p: &Path, destino: &Path) -> anyhow::Result<(usize, usize)> {
    let todo = lista(p)?;
    let mut f = File::open(p)?;
    std::fs::create_dir(destino).with_context(|| format!("no se pudo crear {}", crate::texto::ruta(destino)))?;
    let (mut copiados, mut omitidos, mut total) = (0, 0, 0u64);
    for d in todo {
        let ext = Path::new(&d.ruta).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ajeno(&d.ruta) || !CODIGO.contains(&ext.as_str()) {
            continue;
        }
        let (Some(desde), Some(ruta)) = (d.desde, segura(&d.ruta)) else {
            omitidos += 1;
            continue;
        };
        if d.tamano > MAX_ARCHIVO || total + d.tamano > MAX_TOTAL {
            omitidos += 1;
            continue;
        }
        let mut b = Vec::new();
        f.seek(SeekFrom::Start(desde))?;
        Read::by_ref(&mut f).take(d.tamano).read_to_end(&mut b)?;
        if b.len() as u64 != d.tamano {
            omitidos += 1;
            continue;
        }
        total += d.tamano;
        let a = destino.join(ruta);
        let hecho = a.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| {
            let mut nuevo = File::options().write(true).create_new(true).open(&a)?;
            std::io::Write::write_all(&mut nuevo, &b)
        });
        if hecho.is_ok() { copiados += 1 } else { omitidos += 1 }
    }
    Ok((copiados, omitidos))
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;

    pub fn paquete(archivos: &[(&str, &[u8])]) -> Vec<u8> {
        let (mut datos, mut raiz) = (Vec::new(), serde_json::json!({"files": {}}));
        for (ruta, b) in archivos {
            let mut v = &mut raiz;
            let partes: Vec<&str> = ruta.split('/').collect();
            for (i, parte) in partes.iter().enumerate() {
                let hijos = v["files"].as_object_mut().unwrap();
                let nuevo = if i + 1 == partes.len() { serde_json::json!({"size": b.len(), "offset": datos.len().to_string()}) } else { serde_json::json!({"files": {}}) };
                v = hijos.entry(*parte).or_insert(nuevo);
            }
            datos.extend_from_slice(b);
        }
        let mut j = serde_json::to_vec(&raiz).unwrap();
        let n = j.len() as u32;
        j.resize(j.len().next_multiple_of(4), 0);
        let m = j.len() as u32;
        let mut r: Vec<u8> = [4, m + 8, m + 4, n].iter().flat_map(|x: &u32| x.to_le_bytes()).collect();
        r.extend(j);
        r.extend(datos);
        r
    }

    #[test]
    fn copia_solo_codigo_y_nunca_fuera_de_la_carpeta() {
        let base = std::env::temp_dir().join(format!("taller-asar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir(&base).unwrap();
        let p = base.join("app.asar");
        std::fs::write(&p, paquete(&[("main.js", b"uno"), ("lib/a.js", b"dos"), ("icono.png", b"x"), ("node_modules/z/i.js", b"x"), ("../fuera.js", b"mal"), ("lib/con.js", b"mal"), ("C:/x.js", b"mal")])).unwrap();
        assert_eq!(lista(&p).unwrap().len(), 7);
        assert_eq!(copia_codigo(&p, &base.join("codigo")).unwrap(), (2, 3));
        assert_eq!(std::fs::read(base.join("codigo/lib/a.js")).unwrap(), b"dos");
        assert!(!base.join("fuera.js").exists());
        assert!(copia_codigo(&p, &base.join("codigo")).is_err(), "no debe mezclar con lo que ya hay");

        let entero = std::fs::read(&p).unwrap();
        for n in 0..entero.len() {
            std::fs::write(&p, &entero[..n]).unwrap();
            let _ = lista(&p);
        }
        std::fs::remove_dir_all(&base).unwrap();
    }
}
