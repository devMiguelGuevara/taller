//! Lee la cabecera de un programa de Windows sin abrirlo: si es .NET, sus secciones, qué funciones
//! pide a cada biblioteca y cuáles ofrece. Todo valor del archivo se comprueba antes de usarlo.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};

const MAX_BIBLIOTECAS: usize = 1000;
const MAX_FUNCIONES: usize = 20_000;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pe {
    pub maquina: String,
    pub dotnet: bool,
    pub biblioteca: bool,
    pub secciones: Vec<String>,
    /// Biblioteca y funciones que le pide al arrancar. `#12` es una función pedida por número.
    pub importa: Vec<(String, Vec<String>)>,
    pub ofrece: Vec<String>,
    /// Alguna lista se cortó por ser enorme o por apuntar fuera del archivo.
    pub incompleto: bool,
}

struct Lector<F> {
    f: F,
    largo: u64,
}

impl<F: Read + Seek> Lector<F> {
    fn lee(&mut self, desde: u64, n: usize) -> Option<Vec<u8>> {
        if desde.checked_add(n as u64)? > self.largo {
            return None;
        }
        let mut b = vec![0; n];
        self.f.seek(SeekFrom::Start(desde)).ok()?;
        self.f.read_exact(&mut b).ok()?;
        Some(b)
    }

    fn u16(&mut self, en: u64) -> Option<u16> {
        Some(u16::from_le_bytes(self.lee(en, 2)?.try_into().ok()?))
    }

    fn u32(&mut self, en: u64) -> Option<u32> {
        Some(u32::from_le_bytes(self.lee(en, 4)?.try_into().ok()?))
    }

    fn nombre(&mut self, en: u64) -> Option<String> {
        let queda = self.largo.checked_sub(en)?.min(512) as usize;
        let b = self.lee(en, queda)?;
        let fin = b.iter().position(|c| *c == 0)?;
        Some(String::from_utf8_lossy(&b[..fin]).into_owned())
    }
}

struct Seccion {
    rva: u32,
    tamano: u32,
    crudo: u32,
    en: u32,
}

fn posicion(secciones: &[Seccion], rva: u32) -> Option<u64> {
    secciones.iter().find_map(|s| {
        let dentro = rva.checked_sub(s.rva)?;
        (dentro < s.tamano.max(s.crudo) && dentro < s.crudo).then(|| u64::from(s.en) + u64::from(dentro))
    })
}

pub fn lee(p: &Path) -> anyhow::Result<Pe> {
    let f = File::open(p).with_context(|| format!("no se pudo leer {}", crate::texto::ruta(p)))?;
    let largo = f.metadata()?.len();
    analiza(f, largo)
}

fn analiza<F: Read + Seek>(f: F, largo: u64) -> anyhow::Result<Pe> {
    let mut l = Lector { f, largo };
    let malo = "no es un programa de Windows válido o está dañado";
    if l.lee(0, 2).as_deref() != Some(b"MZ") {
        bail!(malo);
    }
    let pe = u64::from(l.u32(0x3c).context(malo)?);
    if l.lee(pe, 4).as_deref() != Some(b"PE\0\0") {
        bail!("es un programa de MS-DOS o está dañado");
    }
    let coff = pe + 4;
    let maquina = match l.u16(coff).context(malo)? {
        0x14c => "32 bits (x86)",
        0x8664 => "64 bits (x64)",
        0xaa64 => "ARM de 64 bits",
        0x1c0 | 0x1c4 => "ARM de 32 bits",
        _ => "otro procesador",
    };
    let n_secciones = l.u16(coff + 2).context(malo)?;
    let tam_opcional = u64::from(l.u16(coff + 16).context(malo)?);
    let biblioteca = l.u16(coff + 18).context(malo)? & 0x2000 != 0;
    let opcional = coff + 20;
    let (ancho, directorios) = match l.u16(opcional).context(malo)? {
        0x10b => (4u64, opcional + 96),
        0x20b => (8, opcional + 112),
        _ => bail!(malo),
    };
    let n_dir = l.u32(directorios - 4).context(malo)?;
    let mut r = Pe { maquina: maquina.into(), biblioteca, ..Pe::default() };

    let mut secciones = Vec::new();
    for i in 0..u64::from(n_secciones.min(96)) {
        let Some(s) = l.lee(opcional + tam_opcional + i * 40, 40) else {
            r.incompleto = true;
            break;
        };
        let n = |en: usize| u32::from_le_bytes([s[en], s[en + 1], s[en + 2], s[en + 3]]);
        r.secciones.push(String::from_utf8_lossy(&s[..8]).trim_end_matches('\0').to_string());
        secciones.push(Seccion { tamano: n(8), rva: n(12), crudo: n(16), en: n(20) });
    }

    let mut directorio = |i: u32| -> u32 { if i < n_dir { l.u32(directorios + u64::from(i) * 8).unwrap_or(0) } else { 0 } };
    let (dir_exporta, dir_importa, dir_clr) = (directorio(0), directorio(1), directorio(14));
    r.dotnet = dir_clr != 0;
    if dir_importa != 0 {
        importa(&mut l, &secciones, dir_importa, ancho, &mut r);
    }
    if dir_exporta != 0 {
        exporta(&mut l, &secciones, dir_exporta, &mut r);
    }
    Ok(r)
}

fn importa<F: Read + Seek>(l: &mut Lector<F>, sec: &[Seccion], rva: u32, ancho: u64, r: &mut Pe) {
    let Some(base) = posicion(sec, rva) else {
        r.incompleto = true;
        return;
    };
    let mut total = 0;
    for i in 0.. {
        let d = base + i * 20;
        let (Some(original), Some(nombre), Some(primero)) = (l.u32(d), l.u32(d + 12), l.u32(d + 16)) else {
            r.incompleto = true;
            return;
        };
        if nombre == 0 {
            return;
        }
        let Some(biblioteca) = posicion(sec, nombre).and_then(|p| l.nombre(p)) else {
            r.incompleto = true;
            return;
        };
        if r.importa.len() == MAX_BIBLIOTECAS {
            r.incompleto = true;
            return;
        }
        let mut funciones = Vec::new();
        let tabla = posicion(sec, if original != 0 { original } else { primero });
        r.incompleto |= tabla.is_none();
        for j in 0.. {
            let Some(b) = tabla.and_then(|t| l.lee(t + j * ancho, ancho as usize)) else {
                r.incompleto = true;
                break;
            };
            let mut v = [0; 8];
            v[..b.len()].copy_from_slice(&b);
            let v = u64::from_le_bytes(v);
            if v == 0 {
                break;
            }
            total += 1;
            if total > MAX_FUNCIONES {
                r.incompleto = true;
                break;
            }
            if v >> (ancho * 8 - 1) == 1 {
                funciones.push(format!("#{}", v & 0xffff));
            } else if let Some(n) = posicion(sec, v as u32).and_then(|p| l.nombre(p + 2)) {
                funciones.push(n);
            } else {
                r.incompleto = true;
                break;
            }
        }
        // Algunos programas nombran la misma biblioteca dos veces, con otras mayúsculas.
        match r.importa.iter_mut().find(|(b, _)| b.eq_ignore_ascii_case(&biblioteca)) {
            Some((_, f)) => f.extend(funciones),
            None => r.importa.push((biblioteca, funciones)),
        }
        if total > MAX_FUNCIONES {
            return;
        }
    }
}

fn exporta<F: Read + Seek>(l: &mut Lector<F>, sec: &[Seccion], rva: u32, r: &mut Pe) {
    let leido = (|| {
        let base = posicion(sec, rva)?;
        let (cuantas, nombres) = (l.u32(base + 24)?, l.u32(base + 32)?);
        let tabla = if cuantas == 0 { 0 } else { posicion(sec, nombres)? };
        for i in 0..cuantas {
            if i as usize == MAX_FUNCIONES {
                return None;
            }
            let en = l.u32(tabla + u64::from(i) * 4)?;
            let n = l.nombre(posicion(sec, en)?)?;
            r.ofrece.push(n);
        }
        Some(())
    })();
    r.incompleto |= leido.is_none();
}

#[cfg(all(test, windows))]
mod pruebas {
    use super::*;

    #[test]
    fn lee_un_programa_real() {
        let r = lee(Path::new(r"C:\Windows\System32\kernel32.dll")).unwrap();
        assert!(!r.dotnet && r.biblioteca && !r.incompleto, "{:?}", (r.dotnet, r.biblioteca, r.incompleto));
        assert!(r.ofrece.iter().any(|f| f == "CreateFileW"));
        assert!(r.importa.iter().any(|(b, f)| b.eq_ignore_ascii_case("ntdll.dll") && f.iter().any(|x| x == "NtClose")));
    }

    #[test]
    fn un_archivo_danado_no_rompe_nada() {
        let bueno = std::fs::read(r"C:\Windows\System32\where.exe").unwrap();
        let prueba = |b: &[u8]| analiza(std::io::Cursor::new(b), b.len() as u64).is_ok();
        assert!(prueba(&bueno));
        for n in (0..bueno.len()).step_by(37).chain(0..1100) {
            prueba(&bueno[..n]);
        }
        // Cada byte de la cabecera y de las tablas de funciones, cambiado por valores extremos.
        let mut b = bueno.clone();
        for i in (0..1100).chain((1100..b.len()).step_by(11)) {
            for v in [0, 0x7f, 0xff] {
                b[i] = v;
                prueba(&b);
            }
            b[i] = bueno[i];
        }
    }
}
