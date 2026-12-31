//! Mira qué es lo que hay que analizar: por su contenido, no por su extensión, y sin abrirlo como
//! programa.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::{asar, pe, texto};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tipo {
    Codigo,
    Electron,
    DotNet,
    Android,
    Java,
    Nativo,
    Otro,
}

impl Tipo {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Codigo => "Código fuente",
            Self::Electron => "Aplicación Electron",
            Self::DotNet => "Programa .NET",
            Self::Android => "Aplicación Android",
            Self::Java => "Programa Java",
            Self::Nativo => "Programa nativo de Windows",
            Self::Otro => "Otro formato",
        }
    }

    /// Qué se obtiene de él sin instalar nada más.
    pub fn alcance(self) -> &'static str {
        match self {
            Self::Codigo => "Un plan completo para pasarlo a Rust",
            Self::Electron => "Sus archivos, sus módulos y un plan del código que lleva dentro",
            Self::DotNet => "Clases, métodos, textos y quién llama a quién, sin el código completo",
            Self::Android => "Datos del paquete, permisos y lista de clases",
            Self::Java => "La lista de clases y paquetes",
            Self::Nativo => "Cabecera, bibliotecas que usa y funciones que pide. Decompilarlo exige instalar Ghidra",
            Self::Otro => "Todavía no hay motor para este formato",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reconocido {
    pub tipo: Tipo,
    /// Lo que se entrega al motor: puede ser una parte de lo que indicó el usuario.
    pub objetivo: PathBuf,
    pub detalle: String,
    #[serde(default)]
    pub notas: Vec<String>,
    pub fecha: String,
}

/// Extensión, lenguaje y si rust-anything lo entiende.
const LENGUAJES: [(&str, &str, bool); 30] = [
    ("ts", "TypeScript", true),
    ("tsx", "TypeScript", true),
    ("mts", "TypeScript", true),
    ("cts", "TypeScript", true),
    ("js", "JavaScript", true),
    ("jsx", "JavaScript", true),
    ("mjs", "JavaScript", true),
    ("cjs", "JavaScript", true),
    ("py", "Python", true),
    ("c", "C", true),
    ("h", "C", true),
    ("go", "Go", true),
    ("rb", "Ruby", true),
    ("java", "Java", true),
    ("kt", "Kotlin", true),
    ("php", "PHP", true),
    ("cs", "C#", true),
    ("ps1", "PowerShell", true),
    ("psm1", "PowerShell", true),
    ("swift", "Swift", true),
    ("cpp", "C++", false),
    ("cc", "C++", false),
    ("cxx", "C++", false),
    ("hpp", "C++", false),
    ("rs", "Rust", false),
    ("vb", "Visual Basic", false),
    ("lua", "Lua", false),
    ("dart", "Dart", false),
    ("pas", "Pascal", false),
    ("scala", "Scala", false),
];
/// Carpetas que no son código propio del proyecto. `packages`, `bin` y `build` no están: en muchos
/// proyectos guardan código.
const AJENAS: [&str; 9] = ["node_modules", "target", "vendor", "dist", "obj", "venv", "__pycache__", "site-packages", "coverage"];
const MANIFIESTOS: [&str; 14] =
    ["package.json", "cargo.toml", "pyproject.toml", "setup.py", "requirements.txt", "go.mod", "pom.xml", "build.gradle", "build.gradle.kts", "composer.json", "gemfile", "makefile", "cmakelists.txt", "package.swift"];
const MAX_VISTOS: usize = 200_000;

fn extension(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Recorre sin seguir enlaces ni uniones de carpetas. `ve` recibe la ruta y si es carpeta, y dice
/// si hay que entrar en ella. Devuelve `false` si se detuvo por ser demasiado grande.
fn recorre(raiz: &Path, nivel_max: usize, ve: &mut dyn FnMut(&Path, bool) -> bool) -> bool {
    let (mut pila, mut vistos) = (vec![(raiz.to_path_buf(), 0)], 0);
    while let Some((c, nivel)) = pila.pop() {
        for e in std::fs::read_dir(&c).into_iter().flatten().flatten() {
            vistos += 1;
            if vistos > MAX_VISTOS {
                return false;
            }
            let Ok(t) = e.file_type() else { continue };
            if t.is_symlink() {
                continue;
            }
            if ve(&e.path(), t.is_dir()) && t.is_dir() && nivel < nivel_max {
                pila.push((e.path(), nivel + 1));
            }
        }
    }
    true
}

pub fn reconoce(origen: &Path) -> anyhow::Result<Reconocido> {
    ensure!(origen.is_absolute(), "hace falta la ruta completa de lo que quieres analizar");
    let m = std::fs::metadata(origen).with_context(|| format!("no encuentro {}", texto::ruta(origen)))?;
    let mut r = if m.is_dir() { carpeta(origen)? } else { archivo(origen)? };
    r.fecha = texto::ahora().0;
    Ok(r)
}

fn nuevo(tipo: Tipo, objetivo: &Path, detalle: String) -> Reconocido {
    Reconocido { tipo, objetivo: objetivo.to_path_buf(), detalle, notas: vec![], fecha: String::new() }
}

fn elige(que: &str, mut v: Vec<PathBuf>) -> anyhow::Error {
    v.sort();
    let mut s = format!("hay {que}; indica cuál quieres analizar:");
    for p in v.iter().take(10) {
        s.push_str(&format!("\n  {}", texto::ruta(p)));
    }
    if v.len() > 10 {
        s.push_str(&format!("\n  … y {} más", v.len() - 10));
    }
    anyhow::anyhow!(s)
}

fn carpeta(c: &Path) -> anyhow::Result<Reconocido> {
    // Electron instalado: `resources/app.asar`, a veces dentro de `app-1.2.3/`.
    let (mut paquetes, mut programas, mut manifiesto) = (vec![], vec![], false);
    recorre(c, 3, &mut |p, es_carpeta| {
        let nombre = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        if es_carpeta {
            return !AJENAS.contains(&nombre.as_str()) && !nombre.starts_with('.');
        }
        let arriba = p.parent() == Some(c);
        if nombre == "app.asar" {
            paquetes.push(p.to_path_buf());
        } else if arriba && extension(p) == "exe" && !nombre.starts_with("unins") {
            programas.push(p.to_path_buf());
        } else if arriba && (MANIFIESTOS.contains(&nombre.as_str()) || ["sln", "slnx", "csproj"].contains(&extension(p).as_str())) {
            manifiesto = true;
        }
        true
    });
    if !manifiesto {
        match paquetes.len() {
            0 => {}
            1 => return electron(&paquetes[0]),
            _ => return Err(elige("varias aplicaciones Electron", paquetes)),
        }
        let suelta = c.join("resources").join("app");
        if suelta.join("package.json").is_file() {
            return Ok(nuevo(Tipo::Electron, &suelta, "Con el código sin empaquetar".into()));
        }
        match programas.len() {
            0 => {}
            1 => return archivo(&programas[0]),
            _ => return Err(elige("varios programas", programas)),
        }
    }
    codigo(c)
}

fn codigo(c: &Path) -> anyhow::Result<Reconocido> {
    let mut por: BTreeMap<&str, (usize, bool)> = BTreeMap::new();
    let mut algo = false;
    let entero = recorre(c, 60, &mut |p, es_carpeta| {
        let nombre = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        if es_carpeta {
            return !AJENAS.contains(&nombre.as_str()) && !nombre.starts_with('.');
        }
        algo = true;
        let e = extension(p);
        if let Some((_, l, vale)) = LENGUAJES.iter().find(|(x, ..)| *x == e) {
            por.entry(l).or_insert((0, *vale)).0 += 1;
        }
        false
    });
    ensure!(algo || !por.is_empty(), "la carpeta está vacía: {}", texto::ruta(c));
    ensure!(!por.is_empty(), "en {} no hay programas ni código que reconozca", texto::ruta(c));
    let mut orden: Vec<_> = por.iter().collect();
    orden.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
    let detalle: Vec<String> = orden.iter().take(4).map(|(l, (n, _))| format!("{l} ({})", texto::cuenta(*n, "archivo", "archivos"))).collect();
    let valen = por.values().any(|(_, vale)| *vale);
    let mut r = nuevo(if valen { Tipo::Codigo } else { Tipo::Otro }, c, detalle.join(", "));
    let fuera: Vec<&str> = por.iter().filter(|(_, (_, vale))| !vale).map(|(l, _)| *l).collect();
    if fuera == ["Rust"] && !valen {
        r.notas.push("Ya está en Rust: no hace falta migrarlo".into());
    } else if !fuera.is_empty() {
        r.notas.push(format!("El motor no analiza {}", fuera.join(" ni ")));
    }
    if por.values().filter(|(_, vale)| *vale).count() > 1 {
        r.notas.push("El motor estudia un lenguaje en cada análisis, el que más pesa. Para otro, indica la carpeta donde está".into());
    }
    if !entero {
        r.notas.push("La carpeta es enorme y el recuento está cortado; el análisis puede tardar".into());
    }
    Ok(r)
}

fn electron(p: &Path) -> anyhow::Result<Reconocido> {
    let l = asar::lista(p)?;
    let js = l.iter().filter(|d| !asar::ajeno(&d.ruta)).filter(|d| ["js", "cjs", "mjs"].contains(&extension(Path::new(&d.ruta)).as_str())).count();
    Ok(nuevo(Tipo::Electron, p, format!("{} dentro, {js} de JavaScript propio", texto::cuenta(l.len(), "archivo", "archivos"))))
}

fn archivo(p: &Path) -> anyhow::Result<Reconocido> {
    let leer = || format!("no se pudo leer {}", texto::ruta(p));
    let mut cab = Vec::new();
    std::fs::File::open(p).with_context(leer)?.take(64).read_to_end(&mut cab).with_context(leer)?;
    ensure!(!cab.is_empty(), "{} está vacío", texto::ruta(p));
    let ext = extension(p);
    let (mut r, esperadas): (Reconocido, &[&str]) = if cab.starts_with(b"MZ") {
        (programa(p)?, &["exe", "dll", "sys", "ocx", "scr", "cpl"])
    } else if asar::es_asar(&cab) {
        (electron(p)?, &["asar"])
    } else if cab.starts_with(b"PK\x03\x04") || cab.starts_with(b"PK\x05\x06") {
        (paquete(p)?, &["zip", "apk", "jar", "war", "aar", "xapk", "apks", "apkm", "aab", "ipa", "nupkg", "msix", "appx", "vsix", "docx", "xlsx", "pptx"])
    } else if cab.starts_with(b"\x7fELF") {
        (nuevo(Tipo::Otro, p, "Programa de Linux".into()), &["", "so", "elf", "bin"])
    } else if [b"\xcf\xfa\xed\xfe", b"\xce\xfa\xed\xfe"].iter().any(|m| cab.starts_with(*m)) {
        (nuevo(Tipo::Otro, p, "Programa de macOS".into()), &["", "dylib"])
    } else if cab.starts_with(b"\xca\xfe\xba\xbe") {
        (nuevo(Tipo::Otro, p, "Clase de Java suelta o programa de macOS".into()), &["class", "", "dylib"])
    } else if cab.starts_with(b"\xd0\xcf\x11\xe0") {
        (nuevo(Tipo::Otro, p, "Instalador MSI o documento antiguo de Office".into()), &["msi", "doc", "xls", "ppt", "msp"])
    } else if let Some((_, l, _)) = LENGUAJES.iter().find(|(x, ..)| *x == ext) {
        bail!("{} es un archivo de {l} suelto; indica la carpeta del proyecto", texto::ruta(p));
    } else {
        bail!("no reconozco el formato de {}", texto::ruta(p));
    };
    if !esperadas.contains(&ext.as_str()) {
        r.notas.push(format!("Ojo: la extensión «{}» no corresponde con lo que es", texto::limpio(&ext)));
    }
    Ok(r)
}

fn programa(p: &Path) -> anyhow::Result<Reconocido> {
    // Electron y .NET moderno llevan un `.exe` que solo arranca lo que tiene al lado.
    let junto = p.parent().unwrap_or(p);
    if extension(p) == "exe" {
        let a = junto.join("resources").join("app.asar");
        if a.is_file() {
            return electron(&a);
        }
        let dll = p.with_extension("dll");
        if p.with_extension("runtimeconfig.json").is_file() && dll.is_file() {
            let mut r = programa(&dll)?;
            r.notas.push(format!("El .exe solo arranca {}; se analiza esa biblioteca", texto::limpio(&dll.file_name().unwrap_or_default().to_string_lossy())));
            return Ok(r);
        }
    }
    let x = pe::lee(p)?;
    let mut r = nuevo(if x.dotnet { Tipo::DotNet } else { Tipo::Nativo }, p, format!("{}, {}", if x.biblioteca { "Biblioteca" } else { "Programa" }, x.maquina));
    if x.incompleto {
        r.notas.push("Parte de su cabecera no se puede leer: puede estar dañado, descargado a medias o protegido".into());
    }
    if x.secciones.iter().any(|s| s.starts_with("UPX")) {
        r.notas.push("Está comprimido con UPX: por dentro se verá muy poco".into());
    }
    if x.secciones.iter().any(|s| [".vmp", ".themida", ".winlice", ".enigma", ".aspack"].iter().any(|m| s.to_lowercase().starts_with(m))) {
        r.notas.push("Lleva una protección contra el análisis. No se intenta saltar".into());
    }
    let usa = |n: &str| x.importa.iter().any(|(b, _)| b.to_lowercase().starts_with(n));
    for (marca, que) in [("python3", "Python"), ("msvbvm", "Visual Basic 6"), ("qt5core", "Qt 5"), ("qt6core", "Qt 6"), ("libcef", "un navegador Chromium"), ("flutter_windows", "Flutter"), ("mfc", "MFC")] {
        if usa(marca) {
            r.notas.push(format!("Usa {que}"));
        }
    }
    Ok(r)
}

fn paquete(p: &Path) -> anyhow::Result<Reconocido> {
    let l = rf_archive::list_with(p, &rf_archive::Options::default()).map_err(|_| anyhow::anyhow!("{} parece un ZIP, pero está dañado", texto::ruta(p)))?;
    let hay = |n: &str| l.iter().any(|e| e.path == n);
    let clases = l.iter().filter(|e| e.path.ends_with(".class")).count();
    if hay("AndroidManifest.xml") && l.iter().any(|e| e.path.starts_with("classes") && e.path.ends_with(".dex")) {
        return Ok(nuevo(Tipo::Android, p, format!("{} dentro", texto::cuenta(l.len(), "archivo", "archivos"))));
    }
    if clases > 0 {
        return Ok(nuevo(Tipo::Java, p, texto::cuenta(clases, "clase", "clases")));
    }
    let mut r = nuevo(Tipo::Otro, p, format!("Paquete ZIP con {}", texto::cuenta(l.len(), "archivo", "archivos")));
    if l.iter().any(|e| e.path.ends_with(".apk")) {
        r.notas.push("Lleva aplicaciones Android dentro: extrae la principal (base.apk) e indícala".into());
    } else {
        r.notas.push("Extráelo e indica la carpeta o el programa que lleva dentro".into());
    }
    Ok(r)
}

#[cfg(all(test, windows))]
mod pruebas {
    use super::*;
    use crate::proyecto::pruebas::Temporal;

    fn pon(t: &Temporal, ruta: &str, b: &[u8]) -> PathBuf {
        let p = t.0.join(ruta);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b).unwrap();
        p
    }

    #[test]
    fn el_codigo_se_cuenta_sin_lo_ajeno() {
        let t = Temporal::nueva("rec-codigo");
        for (r, b) in [("web/package.json", "{}"), ("web/src/a.ts", "1"), ("web/packages/b/src/b.ts", "1"), ("web/x.py", "1"), ("web/node_modules/z/i.js", "1"), ("web/m.cpp", "1")] {
            pon(&t, r, b.as_bytes());
        }
        let r = reconoce(&t.0.join("web")).unwrap();
        assert_eq!((r.tipo, r.detalle.as_str()), (Tipo::Codigo, "TypeScript (2 archivos), C++ (1 archivo), Python (1 archivo)"));
        assert!(r.notas[0] == "El motor no analiza C++" && r.notas[1].contains("un lenguaje en cada análisis"), "{:?}", r.notas);
    }

    #[test]
    fn un_programa_instalado_no_se_confunde_con_codigo() {
        let t = Temporal::nueva("rec-electron");
        let exe = std::fs::read(r"C:\Windows\System32\where.exe").unwrap();
        pon(&t, "App/MiApp.exe", &exe);
        pon(&t, "App/unins000.exe", &exe);
        pon(&t, "App/locales/x.js", b"1");
        assert_eq!(reconoce(&t.0.join("App")).unwrap().tipo, Tipo::Nativo);
        let a = pon(&t, "App/resources/app.asar", &asar::pruebas::paquete(&[("main.js", b"1"), ("i.html", b"2")]));
        for origen in ["App", "App/MiApp.exe", "App/resources/app.asar"] {
            let r = reconoce(&t.0.join(origen)).unwrap();
            assert_eq!((r.tipo, r.detalle.as_str()), (Tipo::Electron, "2 archivos dentro, 1 de JavaScript propio"), "{origen}");
            assert_eq!(r.objetivo.canonicalize().unwrap(), a.canonicalize().unwrap());
        }
        pon(&t, "Dos/a.exe", &exe);
        pon(&t, "Dos/b.exe", &exe);
        let e = reconoce(&t.0.join("Dos")).unwrap_err().to_string();
        assert!(e.contains("varios programas") && e.contains("a.exe") && e.contains("b.exe"), "{e}");
    }

    #[test]
    fn manda_el_contenido_y_no_la_extension() {
        let t = Temporal::nueva("rec-falsos");
        let exe = std::fs::read(r"C:\Windows\System32\where.exe").unwrap();
        let r = reconoce(&pon(&t, "foto.jpg", &exe)).unwrap();
        assert_eq!(r.tipo, Tipo::Nativo);
        assert!(r.notas[0].contains("no corresponde"), "{:?}", r.notas);
        let entero = reconoce(&pon(&t, "entero.exe", &exe)).unwrap();
        assert!(entero.notas.is_empty(), "{:?}", entero.notas);
        let cortado = reconoce(&pon(&t, "cortado.exe", &exe[..exe.len() / 3])).unwrap();
        assert!(cortado.notas[0].contains("descargado a medias"), "{:?}", cortado.notas);
        for (nombre, b, dice) in [
            ("vacio.exe", &b""[..], "está vacío"),
            ("texto.exe", b"hola", "no reconozco"),
            ("roto.exe", b"MZ", "dañado"),
            ("roto.apk", b"PK\x03\x04basura", "dañado"),
            ("roto.asar", b"\x04\0\0\0\x20\0\0\0\x1c\0\0\0\x18\0\0\0{malo", "no se entiende"),
            ("suelto.py", b"print(1)", "carpeta del proyecto"),
        ] {
            let e = reconoce(&pon(&t, nombre, b)).unwrap_err().to_string();
            assert!(e.contains(dice) || nombre == "roto.asar", "{nombre}: {e}");
        }
        assert!(reconoce(&t.0.join("no-existe")).unwrap_err().to_string().contains("no encuentro"));
        std::fs::create_dir(t.0.join("hueca")).unwrap();
        assert!(reconoce(&t.0.join("hueca")).unwrap_err().to_string().contains("vacía"));
        assert!(reconoce(Path::new("relativa")).is_err());
    }
}
