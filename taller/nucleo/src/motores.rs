//! Los programas que analizan. Solo hay dos y ninguno abre lo analizado: rust-anything lee código
//! fuente y REA lee programas compilados. De REA solo se admiten las órdenes de `LECTURA`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use anyhow::{Context, bail, ensure};
use serde_json::Value;

use crate::proceso::{self, Limites};
use crate::proyecto::Taller;
use crate::texto;

/// Lista cerrada: leen el archivo sin ejecutarlo, sin red y sin escribir. REA tiene otras que
/// abren, depuran, graban o controlan programas; cualquier orden que no esté aquí se rechaza.
pub const LECTURA: [&str; 6] = ["analyze-javascript-application", "inspect-managed-artifact", "inspect-managed-members", "inspect-android-package", "search-android-classes", "inspect-pe-resources"];

/// La versión de REA con la que se comprobó la lista.
pub const REA_PROBADA: &str = "6.5.0";

#[derive(Clone, Debug)]
pub struct Motores {
    pub migracion: PathBuf,
    pub node: Option<PathBuf>,
    pub rea: Option<PathBuf>,
    pub jadx: Option<PathBuf>,
    pub limites: Limites,
}

impl std::fmt::Debug for Limites {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}, {} bytes", self.tiempo, self.salida)
    }
}

impl Motores {
    pub fn busca(taller: &Taller) -> Self {
        let de = |v: &str| std::env::var_os(v).filter(|x| !x.is_empty()).map(PathBuf::from);
        let existe = |p: PathBuf| p.is_file().then_some(p);
        let node = std::env::split_paths(&de("PATH").unwrap_or_default()).filter(|d| d.is_absolute()).map(|d| d.join("node.exe")).find(|p| p.is_file());
        Motores {
            migracion: taller.raiz.join(r"taller\motor\rust-anything.exe"),
            node,
            rea: de("APPDATA").and_then(|d| existe(d.join(r"npm\node_modules\rea-agents\scripts\rea.mjs"))),
            jadx: de("USERPROFILE").and_then(|d| existe(d.join(r".local\share\rea\jadx\jadx-headless-mcp-0.7.1-all.jar"))),
            limites: Limites { tiempo: Duration::from_secs(300), salida: 256 << 20 },
        }
    }

    pub fn version_rea(&self) -> Option<String> {
        let p = self.rea.as_ref()?.parent()?.parent()?.join("package.json");
        let j: Value = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
        Some(j.get("version")?.as_str()?.to_string())
    }

    /// Lo que falta en este PC, para decirlo antes de que haga falta.
    pub fn faltan(&self) -> Vec<&'static str> {
        let mut r = vec![];
        if !self.migracion.is_file() {
            r.push("rust-anything (código fuente): vuelve a compilarlo con scripts\\construir-taller.ps1 -Motor");
        }
        if self.rea.is_none() {
            r.push("REA (programas compilados)");
        } else if self.node.is_none() {
            r.push("Node.js, que REA necesita");
        }
        if self.rea.is_some() && self.jadx.is_none() {
            r.push("JADX (Android)");
        }
        r
    }

    /// El plan de migración de una carpeta de código, en el JSON de rust-anything.
    pub fn migra(&self, carpeta: &Path, cancelar: &AtomicBool) -> anyhow::Result<Vec<u8>> {
        ensure!(self.migracion.is_file(), "falta el motor de migración en {}. Compílalo con scripts\\construir-taller.ps1 -Motor", texto::ruta(&self.migracion));
        ensure!(carpeta.is_absolute(), "hace falta la ruta completa");
        let args = ["analyze".into(), carpeta.into(), "--json".into()];
        let s = proceso::corre(&self.migracion, &args, &[], self.limites, cancelar, &|_| {})?;
        if s.codigo != Some(0) {
            bail!("el motor de migración no pudo analizarlo:\n{}", ultimas(&s.errores));
        }
        Ok(s.texto)
    }

    /// Una orden de lectura de REA. Devuelve la respuesta completa. `avance` recibe cuántos
    /// archivos lleva y cuántos son, cuando REA lo dice.
    pub fn rea(&self, orden: &str, archivo: &Path, extra: &[&str], cancelar: &AtomicBool, avance: &dyn Fn(usize, usize)) -> anyhow::Result<Vec<u8>> {
        ensure!(LECTURA.contains(&orden), "la orden «{}» de REA no está permitida: taller solo usa las que leen", texto::limpio(orden));
        ensure!(archivo.is_absolute(), "hace falta la ruta completa");
        let rea = self.rea.as_ref().context("no encuentro REA en este PC. Se instala con npm y el paquete se llama rea-agents")?;
        let node = self.node.as_ref().context("no encuentro Node.js, que REA necesita")?;
        let mut args: Vec<OsString> = vec![rea.into(), orden.into(), archivo.into()];
        args.extend(extra.iter().map(OsString::from));
        args.extend(["--format".into(), "json".into()]);
        let mut entorno = vec![("NODE_OPTIONS", OsString::new())];
        if orden.contains("android") {
            entorno.push(("REA_JADX_MCP_JAR", self.jadx.as_ref().context("para leer programas de Android falta JADX")?.into()));
        }
        let s = proceso::corre(node, &args, &entorno, self.limites, cancelar, &|l| {
            if let Some((van, son)) = van(l) {
                avance(van, son);
            }
        })?;
        let j: Result<Value, _> = serde_json::from_slice(&s.texto);
        if s.codigo == Some(0) && j.as_ref().is_ok_and(|j| j.get("normalized_result").is_some_and(Value::is_object)) {
            return Ok(s.texto);
        }
        let codigo = j.as_ref().ok().and_then(|j| j.get("code")).and_then(Value::as_str);
        match codigo {
            Some(c @ ("capability_unavailable" | "provider_unavailable")) => bail!("a REA le falta una pieza para esto ({c})"),
            Some(c) => bail!("REA no pudo leer este archivo ({})", texto::limpio(c)),
            None => bail!("la respuesta de REA no se entiende (terminó con {}):\n{}", s.codigo.map_or("un cierre forzado".into(), |c| format!("el código {c}")), ultimas(&s.errores)),
        }
    }
}

/// «… (354/3820)» al final de un aviso de avance de REA.
fn van(linea: &str) -> Option<(usize, usize)> {
    let j: Value = serde_json::from_str(linea).ok()?;
    let (_, n) = j.get("rea_progress")?.get("message")?.as_str()?.strip_suffix(')')?.rsplit_once('(')?;
    let (van, son) = n.split_once('/')?;
    Some((van.parse().ok()?, son.parse().ok()?))
}

fn ultimas(errores: &str) -> String {
    let l: Vec<&str> = errores.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("{\"rea_progress\"")).collect();
    let r: Vec<String> = l[l.len().saturating_sub(4)..].iter().map(|x| format!("  {}", texto::limpio(x).chars().take(300).collect::<String>())).collect();
    if r.is_empty() { "  (no dio ningún mensaje)".into() } else { r.join("\n") }
}

#[cfg(all(test, windows))]
pub(crate) mod pruebas {
    use super::*;
    use crate::proyecto::pruebas::Temporal;

    /// Un motor de mentira: un guion de Node que responde lo que diga la prueba.
    pub fn falso(t: &Temporal, guion: &str) -> Motores {
        let m = Motores::busca(&t.taller());
        let rea = t.0.join("falso.mjs");
        std::fs::write(&rea, guion).unwrap();
        Motores { rea: Some(rea), jadx: None, limites: Limites { tiempo: Duration::from_secs(20), salida: 1 << 20 }, ..m }
    }

    const X: &str = r"C:\Windows\win.ini";

    #[test]
    fn las_ordenes_que_no_son_de_lectura_se_rechazan_sin_abrir_rea() {
        let t = Temporal::nueva("mot-lista");
        let m = falso(&t, "import fs from 'fs'; fs.writeFileSync(process.argv[1] + '.usado', ''); console.log('{\"normalized_result\":{}}')");
        for o in ["setup", "update", "mcp", "execute-program", "debug-start", "capture-process", "instrument-electron", "observe-native-calls", "adb-shell", "extract-artifact", "--update", "", "inspect-pe-resources "] {
            let e = m.rea(o, Path::new(X), &[], &AtomicBool::new(false), &|_, _| {}).unwrap_err();
            assert!(e.to_string().contains("no está permitida"), "{o}: {e}");
        }
        assert!(!t.0.join("falso.mjs.usado").exists());
        m.rea("inspect-pe-resources", Path::new(X), &[], &AtomicBool::new(false), &|_, _| {}).unwrap();
        assert!(t.0.join("falso.mjs.usado").exists());
    }

    #[test]
    fn el_avance_se_lee_de_los_avisos_de_rea() {
        assert_eq!(van(r#"{"rea_progress":{"message":"Parsing app/(all)/x.tsx (354/3820)","sequence":357}}"#), Some((354, 3820)));
        for l in ["", "{}", r#"{"rea_progress":{"message":"Reading (a/b)"}}"#, "texto (1/2)"] {
            assert_eq!(van(l), None, "{l}");
        }
    }

    #[test]
    fn cada_fallo_da_un_mensaje_claro() {
        let t = Temporal::nueva("mot-fallos");
        let no = AtomicBool::new(false);
        let usa = |m: &Motores| m.rea("inspect-pe-resources", Path::new(X), &[], &no, &|_, _| {}).unwrap_err().to_string();
        assert!(usa(&falso(&t, "console.log('esto no es JSON')")).contains("no se entiende"));
        assert!(usa(&falso(&t, "console.log('{}')")).contains("no se entiende"));
        assert!(usa(&falso(&t, "console.log('{\"code\":\"provider_unavailable\"}'); process.exit(1)")).contains("le falta una pieza"));
        assert!(usa(&falso(&t, "console.error('uno\\ndos'); process.exit(7)")).contains("dos"));
        let mut m = falso(&t, "setTimeout(() => {}, 60000)");
        m.limites.tiempo = Duration::from_secs(2);
        assert!(usa(&m).contains("no terminó en 2 segundos"));
        assert!(usa(&Motores { rea: None, ..m.clone() }).contains("no encuentro REA"));
        assert!(usa(&Motores { node: None, ..m.clone() }).contains("Node.js"));
        let e = m.rea("inspect-android-package", Path::new(X), &[], &no, &|_, _| {}).unwrap_err().to_string();
        assert!(e.contains("falta JADX"), "{e}");
        let sin = Motores { migracion: t.0.join("nada.exe"), ..m };
        assert!(sin.migra(Path::new(r"C:\Windows"), &no).unwrap_err().to_string().contains("falta el motor"));
        assert_eq!(sin.faltan().len(), 2);
    }
}
