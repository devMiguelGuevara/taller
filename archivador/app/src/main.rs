//! Archivador: compara carpetas, simula reglas de organización y lista archivos comprimidos.
//! Esta versión solo lee: no mueve, renombra, borra, extrae ni crea ningún archivo.

mod comparar;
mod listar;
mod organizar;
mod salida;
mod textos;

use std::ffi::OsString;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, ensure};

const AYUDA: &str = "\
Archivador: solo lee, nunca modifica tus archivos.

  archivador comparar CARPETA_A CARPETA_B [--contenido]
      Muestra qué falta, sobra o cambia entre dos carpetas.
      Con --contenido compara también los archivos por dentro (más lento).

  archivador organizar --reglas REGLAS.json
      Simula unas reglas y muestra qué movería, renombraría o enviaría a la papelera.

  archivador listar ARCHIVO
      Muestra lo que hay dentro de un ZIP, 7z, RAR, TAR o ISO sin extraerlo.

Pon entre comillas las rutas con espacios.
Resultado (código de salida): 0 correcto, 1 hay diferencias, 2 error o lectura incompleta.
";

/// Separa las opciones (`--x`) de las rutas y rechaza las que no se conocen.
fn separa(args: &[OsString], validas: &[&str]) -> anyhow::Result<(Vec<PathBuf>, Vec<String>)> {
    let (mut rutas, mut opciones) = (Vec::new(), Vec::new());
    for a in args {
        let t = a.to_string_lossy();
        if t.starts_with("--") {
            ensure!(validas.contains(&&*t), "no existe la opción {}", salida::limpio(&t));
            opciones.push(t.into_owned());
        } else {
            ensure!(!t.contains('"'), "hay una comilla de más en {}. Quita la barra final de las rutas entre comillas", salida::limpio(&t));
            rutas.push(PathBuf::from(a));
        }
    }
    Ok((rutas, opciones))
}

fn orden(args: &[OsString], out: &mut dyn Write) -> anyhow::Result<i32> {
    let e = salida::Estilo::detectar();
    let Some(primera) = args.first().map(|a| a.to_string_lossy().into_owned()) else {
        write!(out, "{AYUDA}")?;
        return Ok(0);
    };
    let resto = &args[1..];
    match primera.as_str() {
        "ayuda" | "--ayuda" | "--help" | "-h" | "/?" => {
            write!(out, "{AYUDA}")?;
            Ok(0)
        }
        "--version" => {
            writeln!(out, "archivador {}", env!("CARGO_PKG_VERSION"))?;
            Ok(0)
        }
        "comparar" => {
            let (r, o) = separa(resto, &["--contenido"])?;
            let [a, b] = r.as_slice() else { bail!("comparar necesita dos carpetas: archivador comparar A B") };
            comparar::comparar(a, b, !o.is_empty(), out, &e)
        }
        "organizar" => {
            let (r, o) = separa(resto, &["--reglas"])?;
            let ([f], [_]) = (r.as_slice(), o.as_slice()) else { bail!("falta el archivo de reglas: archivador organizar --reglas reglas.json") };
            organizar::organizar(f, out, &e)
        }
        "listar" => {
            let (r, _) = separa(resto, &[])?;
            let [f] = r.as_slice() else { bail!("falta el archivo: archivador listar archivo.zip") };
            listar::listar(Path::new(f), out, &e)
        }
        otra => bail!("no existe la orden «{}». Escribe «archivador ayuda» para ver las que hay", salida::limpio(otra)),
    }
}

fn main() {
    textos::instalar();
    // los fallos internos se cuentan como un error normal, sin el volcado técnico
    std::panic::set_hook(Box::new(|_| {}));
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut out = BufWriter::new(std::io::stdout().lock());
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| orden(&args, &mut out)))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("fallo interno del programa; el resultado no es fiable")))
        .and_then(|c| Ok(out.flush().map(|()| c)?));
    std::process::exit(match r {
        Ok(c) => c,
        // quien leía la salida la cerró (por ejemplo «| Select-Object -First 5»)
        Err(e) if e.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::BrokenPipe) => 0,
        Err(e) => {
            let _ = out.flush();
            eprintln!("Error: {}", salida::limpio(&format!("{e:#}")));
            2
        }
    });
}
