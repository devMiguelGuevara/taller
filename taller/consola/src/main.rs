//! Taller en la consola: lleva un proyecto desde el programa de partida hasta el encargo.

use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, bail, ensure};
use nucleo::acciones::{self, Nuevo};
use nucleo::motores::Motores;
use nucleo::proyecto::{Estado, Permiso, Proyecto, Taller};
use nucleo::texto::{limpio, ruta};

const AYUDA: &str = "\
Taller: analiza un programa, reúne referencias y prepara el encargo para rehacerlo.
Nunca ejecuta ni modifica el programa que analiza.

  taller nuevo NOMBRE --objetivo \"QUÉ QUIERES\" --permiso mio|libre|escrito|ninguno
               [--prueba \"LICENCIA O DÓNDE ESTÁ EL PERMISO\"] [--origen RUTA]
  taller estado [NOMBRE]              Los proyectos, o las estaciones de uno
  taller reconocer NOMBRE             Mira qué es: código, Electron, .NET, Android o .exe
  taller analizar NOMBRE              Lo lee por dentro y guarda un informe
  taller referencia NOMBRE ENLACE --licencia LICENCIA [--nota TEXTO]
                                      Apunta una referencia y dice si se puede copiar
  taller lenguaje NOMBRE [LENGUAJE] [--motivo TEXTO]
                                      Compara los lenguajes, o elige uno
  taller aprobar NOMBRE               Da por buena especificacion.md tal como está
  taller encargo NOMBRE               Prepara la carpeta para la Fábrica

Pon entre comillas los nombres y las rutas con espacios.
Resultado (código de salida): 0 correcto, 2 error.
";

struct Entrada {
    sueltos: Vec<OsString>,
    opciones: Vec<(String, OsString)>,
}

impl Entrada {
    fn lee(args: &[OsString], validas: &[&str]) -> anyhow::Result<Self> {
        let (mut sueltos, mut opciones) = (vec![], vec![]);
        let mut i = args.iter();
        while let Some(a) = i.next() {
            let t = a.to_string_lossy();
            if t.starts_with("--") {
                ensure!(validas.contains(&&*t), "no existe la opción {}", limpio(&t));
                ensure!(!opciones.iter().any(|(o, _)| *o == t), "la opción {t} está repetida");
                let v = i.next().filter(|v| !v.to_string_lossy().starts_with("--")).with_context(|| format!("falta el valor de {t}"))?;
                opciones.push((t.into_owned(), v.clone()));
            } else {
                sueltos.push(a.clone());
            }
        }
        Ok(Entrada { sueltos, opciones })
    }

    fn opcion(&self, o: &str) -> Option<&OsString> {
        self.opciones.iter().find(|(x, _)| x == o).map(|(_, v)| v)
    }

    fn texto(&self, o: &str) -> String {
        self.opcion(o).map(|v| v.to_string_lossy().into_owned()).unwrap_or_default()
    }

    /// Los valores sueltos, si hay tantos como hacen falta.
    fn piden(&self, minimo: usize, maximo: usize, que: &str) -> anyhow::Result<Vec<String>> {
        ensure!(self.sueltos.len() >= minimo, "falta {que}");
        ensure!(self.sueltos.len() <= maximo, "sobra «{}». Si lleva espacios, ponlo entre comillas", limpio(&self.sueltos[maximo].to_string_lossy()));
        Ok(self.sueltos.iter().map(|s| s.to_string_lossy().into_owned()).collect())
    }
}

fn muestra(out: &mut dyn Write, t: &Taller, p: &Proyecto) -> anyhow::Result<()> {
    writeln!(out, "{}\n", limpio(&p.nombre))?;
    let e = t.estaciones(p);
    for x in &e {
        let marca = match x.estado {
            Estado::Hecha => "[x]",
            Estado::Pendiente => "[ ]",
            Estado::Opcional => "[·]",
            Estado::NoAplica => " - ",
        };
        writeln!(out, "  {marca} {} {:<15} {}", x.numero, x.nombre, limpio(&x.detalle))?;
    }
    match e.iter().find(|x| x.estado == Estado::Pendiente) {
        Some(x) => writeln!(out, "\nSiguiente: {}", x.nombre)?,
        None => writeln!(out, "\nTodo listo para construir.")?,
    }
    writeln!(out, "Carpeta: {}", ruta(&t.carpeta(&p.nombre)?))?;
    Ok(())
}

fn orden(args: &[OsString], out: &mut dyn Write) -> anyhow::Result<()> {
    let primera = args.first().map(|a| a.to_string_lossy().into_owned()).unwrap_or_default();
    let resto = args.get(1..).unwrap_or_default();
    if matches!(primera.as_str(), "" | "ayuda" | "--ayuda" | "--help" | "-h" | "/?") {
        write!(out, "{AYUDA}")?;
        return Ok(());
    }
    let validas: &[&str] = match primera.as_str() {
        "nuevo" => &["--objetivo", "--permiso", "--prueba", "--origen"],
        "referencia" => &["--licencia", "--nota"],
        "lenguaje" => &["--motivo"],
        "estado" | "reconocer" | "analizar" | "aprobar" | "encargo" => &[],
        otra => bail!("no conozco la orden «{}». Escribe «taller ayuda»", limpio(otra)),
    };
    let e = Entrada::lee(resto, validas)?;
    let uno = || Ok::<_, anyhow::Error>(e.piden(1, 1, "el nombre del proyecto")?.remove(0));
    let t = Taller::encuentra()?;
    match primera.as_str() {
        "nuevo" => {
            let permiso = e.texto("--permiso");
            ensure!(!permiso.is_empty(), "falta --permiso: mio, libre, escrito o ninguno");
            let permiso = Permiso::de(&permiso).with_context(|| format!("«{}» no es un permiso: usa mio, libre, escrito o ninguno", limpio(&permiso)))?;
            let p = acciones::nuevo(&t, Nuevo { nombre: uno()?, objetivo: e.texto("--objetivo"), permiso, prueba: e.texto("--prueba"), origen: e.opcion("--origen").map(PathBuf::from) })?;
            muestra(out, &t, &p)?;
        }
        "estado" => {
            if let Some(n) = e.piden(0, 1, "")?.first() {
                return muestra(out, &t, &t.abre(n)?);
            }
            let l = t.lista();
            if l.is_empty() {
                writeln!(out, "Todavía no hay proyectos. Crea uno con «taller nuevo».")?;
            }
            for (n, p) in l {
                let siguiente = match &p {
                    Ok(p) => t.estaciones(p).into_iter().find(|x| x.estado == Estado::Pendiente).map_or("listo para construir".into(), |x| format!("siguiente: {}", x.nombre)),
                    Err(x) => limpio(&x.to_string()),
                };
                writeln!(out, "  {:<30} {siguiente}", limpio(&n))?;
            }
            for f in Motores::busca(&t).faltan() {
                writeln!(out, "\nFalta en este PC: {f}")?;
            }
        }
        "reconocer" => {
            let r = acciones::reconocer(&t, &uno()?)?;
            writeln!(out, "{}: {}\nSe analizará: {}\nQué se obtiene: {}", r.tipo.etiqueta(), limpio(&r.detalle), ruta(&r.objetivo), r.tipo.alcance())?;
            for n in &r.notas {
                writeln!(out, "  - {}", limpio(n))?;
            }
        }
        "analizar" => {
            let n = uno()?;
            let a = acciones::analizar(&t, &Motores::busca(&t), &n, &AtomicBool::new(false), &|paso| eprintln!("{paso}"))?;
            writeln!(out, "{}\nInforme: {}", limpio(&a.titular), ruta(&t.carpeta(&n)?.join(&a.resumen)))?;
        }
        "referencia" => {
            let v = e.piden(2, 2, "el nombre del proyecto y el enlace")?;
            let r = acciones::referencia(&t, &v[0], &v[1], &e.texto("--licencia"), &e.texto("--nota"))?;
            writeln!(out, "{}. {}.", r.uso.etiqueta(), r.motivo)?;
        }
        "lenguaje" => {
            let v = e.piden(1, 2, "el nombre del proyecto")?;
            if let Some(l) = v.get(1) {
                let x = acciones::lenguaje(&t, &v[0], l, &e.texto("--motivo"))?;
                writeln!(out, "Elegido: {}. {}", x.nombre, limpio(&x.motivo))?;
            } else {
                t.abre(&v[0])?;
                for o in &nucleo::lenguaje::OPCIONES {
                    writeln!(out, "{}\n  Memoria: {}\n  Estado: {}\n  {}\n", o.nombre, o.memoria, o.estado, o.cuando)?;
                }
                writeln!(out, "Elige con: taller lenguaje \"{}\" Rust", limpio(&v[0]))?;
            }
        }
        "aprobar" => {
            acciones::aprobar(&t, &uno()?)?;
            writeln!(out, "Especificación aprobada. Si la cambias, tendrás que aprobarla otra vez.")?;
        }
        _ => {
            let c = acciones::preparar_encargo(&t, &uno()?)?;
            writeln!(out, "Encargo listo en {}\nAbre Claude Code en esa carpeta y sigue ENCARGO.md.", ruta(&c))?;
        }
    }
    Ok(())
}

fn main() {
    // La consola de Windows puede no estar en UTF-8 si se abre sin Taller.bat; Rust ya convierte
    // al escribir en ella, y al redirigir a un archivo se guarda en UTF-8.
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut out = std::io::stdout().lock();
    let codigo = match orden(&args, &mut out).and_then(|()| Ok(out.flush()?)) {
        Ok(()) => 0,
        // Quien lee cerró antes de tiempo (por ejemplo, `| more`): no es un error.
        Err(e) if e.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::BrokenPipe) => 0,
        Err(e) => {
            let texto = format!("Error: {e}");
            if std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none() && std::env::var_os("WT_SESSION").is_some() {
                eprintln!("\x1b[31m{texto}\x1b[0m");
            } else {
                eprintln!("{texto}");
            }
            2
        }
    };
    std::process::exit(codigo);
}
