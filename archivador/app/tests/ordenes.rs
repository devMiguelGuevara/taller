//! Pruebas de las tres órdenes, ejecutando el programa de verdad sobre carpetas temporales.
//! `ejecuta` comprueba siempre que la orden no ha cambiado nada en la carpeta de la prueba.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

struct Caso {
    raiz: PathBuf,
}

struct Salida {
    codigo: i32,
    texto: String,
    error: String,
}

impl Drop for Caso {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.raiz);
    }
}

impl Caso {
    fn nuevo(nombre: &str) -> Self {
        let raiz = std::env::temp_dir().join(format!("archivador-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(&raiz).unwrap();
        Caso { raiz }
    }

    fn ruta(&self, r: &str) -> PathBuf {
        self.raiz.join(r)
    }

    fn escribe(&self, r: &str, contenido: &str) -> PathBuf {
        let p = self.ruta(r);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, contenido).unwrap();
        pon_fecha(&p, 100);
        p
    }

    /// Ejecuta la orden con un perfil de usuario inventado dentro de la carpeta de la prueba.
    fn ejecuta(&self, args: &[&str]) -> Salida {
        let antes = huella(&self.raiz);
        let perfil = self.ruta("perfil");
        let o = Command::new(env!("CARGO_BIN_EXE_archivador"))
            .args(args)
            .env("USERPROFILE", &perfil)
            .env("APPDATA", perfil.join(r"AppData\Roaming"))
            .env("LOCALAPPDATA", perfil.join(r"AppData\Local"))
            .output()
            .unwrap();
        assert_eq!(antes, huella(&self.raiz), "la orden ha modificado algo: {args:?}");
        Salida { codigo: o.status.code().unwrap_or(-1), texto: String::from_utf8(o.stdout).unwrap(), error: String::from_utf8(o.stderr).unwrap() }
    }

    fn organiza(&self, reglas: &str) -> Salida {
        let p = self.ruta("reglas.json");
        fs::write(&p, reglas.replace("RAIZ", &self.raiz.to_string_lossy().replace('\\', "\\\\"))).unwrap();
        self.ejecuta(&["organizar", "--reglas", p.to_str().unwrap()])
    }
}

/// Fecha de modificación: mediodía (UTC) de `dias` días después del 1 de enero de 2024.
fn pon_fecha(p: &Path, dias: u64) {
    let t = SystemTime::UNIX_EPOCH + Duration::from_secs(1_704_110_400 + dias * 86_400);
    fs::File::options().write(true).open(p).unwrap().set_modified(t).unwrap();
}

/// Todo lo que hay bajo `raiz`: tipo, tamaño, fechas, atributos y contenido.
fn huella(raiz: &Path) -> BTreeMap<PathBuf, (u32, u64, u64, u64, Vec<u8>)> {
    fn anda(d: &Path, m: &mut BTreeMap<PathBuf, (u32, u64, u64, u64, Vec<u8>)>) {
        for e in fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            let i = fs::symlink_metadata(&p).unwrap();
            let datos = if i.is_file() { fs::read(&p).unwrap_or_default() } else { Vec::new() };
            m.insert(p.clone(), (i.file_attributes(), i.creation_time(), i.last_write_time(), i.len(), datos));
            if i.is_dir() {
                anda(&p, m);
            }
        }
    }
    let mut m = BTreeMap::new();
    anda(raiz, &mut m);
    m
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// Las líneas del grupo que empieza por `titulo`.
fn grupo(texto: &str, titulo: &str) -> Vec<String> {
    texto.lines().skip_while(|l| !l.starts_with(titulo)).skip(1).take_while(|l| l.starts_with("  ")).map(|l| l.trim().to_string()).collect()
}

fn enlace(de: &Path, a: &Path) {
    let o = Command::new("cmd").args(["/C", "mklink", "/J"]).arg(de).arg(a).output().unwrap();
    assert!(o.status.success(), "no se pudo crear el enlace");
}

// ------------------------------------------------------------ comparar

#[test]
fn comparar_iguales() {
    let c = Caso::nuevo("iguales");
    for lado in ["a", "b"] {
        c.escribe(&format!(r"{lado}\año\ñandú.txt"), "hola");
        fs::create_dir_all(c.ruta(&format!(r"{lado}\vacía"))).unwrap();
    }
    let r = c.ejecuta(&["comparar", s(&c.ruta("a")), s(&c.ruta("b"))]);
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("coinciden") && r.texto.contains("--contenido"), "{}", r.texto);
}

#[test]
fn comparar_cada_diferencia_en_su_grupo() {
    let c = Caso::nuevo("grupos");
    c.escribe(r"a\solo a.txt", "1");
    c.escribe(r"b\sub\solo b.txt", "1");
    c.escribe(r"a\sub\igual.txt", "1");
    c.escribe(r"b\sub\IGUAL.txt", "1");
    fs::create_dir_all(c.ruta(r"b\carpeta vacía")).unwrap();
    c.escribe(r"a\tamaño.txt", "corto");
    c.escribe(r"b\tamaño.txt", "más largo");
    c.escribe(r"a\nuevo en a.txt", "x");
    pon_fecha(&c.ruta(r"a\nuevo en a.txt"), 200);
    c.escribe(r"b\nuevo en a.txt", "x");
    c.escribe(r"a\nuevo en b.txt", "x");
    pon_fecha(&c.escribe(r"b\nuevo en b.txt", "x"), 200);
    c.escribe(r"a\cosa", "soy un archivo");
    fs::create_dir_all(c.ruta(r"b\cosa")).unwrap();
    let r = c.ejecuta(&["comparar", s(&c.ruta("a")), s(&c.ruta("b"))]);
    assert_eq!(r.codigo, 1, "{}{}", r.texto, r.error);
    assert_eq!(grupo(&r.texto, "Solo en A"), ["solo a.txt"], "{}", r.texto);
    assert_eq!(grupo(&r.texto, "Solo en B"), [r"carpeta vacía\", r"sub\solo b.txt"], "{}", r.texto);
    assert_eq!(grupo(&r.texto, "Más recientes en A"), ["nuevo en a.txt"]);
    assert_eq!(grupo(&r.texto, "Más recientes en B"), ["nuevo en b.txt"]);
    assert_eq!(grupo(&r.texto, "Misma fecha y distinto tamaño"), ["tamaño.txt"]);
    assert_eq!(grupo(&r.texto, "Archivo en un lado y carpeta en el otro"), ["cosa"]);
    assert!(r.texto.contains("7 diferencias"), "{}", r.texto);
}

#[test]
fn comparar_contenido() {
    let c = Caso::nuevo("contenido");
    c.escribe(r"a\doc.txt", "AAAA");
    c.escribe(r"b\doc.txt", "BBBB");
    let (a, b) = (c.ruta("a"), c.ruta("b"));
    assert_eq!(c.ejecuta(&["comparar", s(&a), s(&b)]).codigo, 0, "sin --contenido no se lee por dentro");
    // el mismo contenido con otra fecha no es lo mismo que una versión más nueva
    c.escribe(r"a\copia.txt", "igual");
    pon_fecha(&c.escribe(r"b\copia.txt", "igual"), 300);
    let r = c.ejecuta(&["comparar", s(&a), s(&b), "--contenido"]);
    assert_eq!(r.codigo, 1);
    assert_eq!(grupo(&r.texto, "Distintos por dentro"), ["doc.txt"], "{}", r.texto);
    assert_eq!(grupo(&r.texto, "Solo cambia la fecha"), ["copia.txt"], "{}", r.texto);
    assert!(!r.texto.contains("Más recientes"), "{}", r.texto);
}

#[test]
fn comparar_no_sigue_enlaces_ni_se_queda_en_bucle() {
    let c = Caso::nuevo("enlaces");
    for lado in ["a", "b"] {
        c.escribe(&format!(r"{lado}\x.txt"), "1");
        enlace(&c.ruta(&format!(r"{lado}\bucle")), &c.ruta(lado));
    }
    let r = c.ejecuta(&["comparar", s(&c.ruta("a")), s(&c.ruta("b"))]);
    let aviso = r.texto.contains("1 enlace");
    for lado in ["a", "b"] {
        fs::remove_dir(c.ruta(&format!(r"{lado}\bucle"))).unwrap();
    }
    assert_eq!(r.codigo, 0, "{}", r.texto);
    assert!(aviso, "{}", r.texto);
}

#[test]
fn comparar_rutas_largas() {
    let c = Caso::nuevo("largas");
    let tramo = "carpeta con un nombre bastante largo ñ";
    let hondo = [tramo; 8].join(r"\");
    for lado in ["a", "b"] {
        c.escribe(&format!(r"{lado}\{hondo}\fin.txt"), "1");
    }
    c.escribe(&format!(r"a\{hondo}\extra.txt"), "1");
    assert!(c.ruta(&hondo).as_os_str().len() > 300);
    let r = c.ejecuta(&["comparar", s(&c.ruta("a")), s(&c.ruta("b")), "--contenido"]);
    assert_eq!(r.codigo, 1, "{}{}", r.texto, r.error);
    assert_eq!(grupo(&r.texto, "Solo en A"), [format!(r"{hondo}\extra.txt")]);
}

#[test]
fn comparar_avisa_de_lo_que_no_pudo_leer() {
    let c = Caso::nuevo("bloqueado");
    c.escribe(r"a\doc.txt", "igual");
    c.escribe(r"b\doc.txt", "igual");
    let candado = fs::OpenOptions::new().read(true).share_mode(0).open(c.ruta(r"b\doc.txt")).unwrap();
    let r = c.ejecuta(&["comparar", s(&c.ruta("a")), s(&c.ruta("b")), "--contenido"]);
    drop(candado);
    assert_eq!(r.codigo, 2, "{}", r.texto);
    assert!(r.texto.contains("incompleta") && r.texto.contains("doc.txt") && !r.texto.contains("coinciden"), "{}", r.texto);
}

// ------------------------------------------------------------ organizar

const FOTOS: &str = r#"{"version":1,"rules":[{"name":"Fotos","folder":"RAIZ\\Descargas",
  "conditions":[{"type":"extension","list":["jpg","png"]}],
  "action":{"type":"move_to_template","template":"RAIZ\\Fotos\\{year}\\{month}"}}]}"#;

#[test]
fn organizar_simula_y_no_propone_sobrescribir() {
    let c = Caso::nuevo("simula");
    c.escribe(r"Descargas\playa.jpg", "1");
    c.escribe(r"Descargas\cumpleaños.PNG", "1");
    c.escribe(r"Descargas\notas.txt", "1");
    c.escribe(r"Descargas\a medias.jpg.crdownload", "1");
    c.escribe(r"Descargas\sub\otra.jpg", "1");
    // ya hay una con ese nombre en el destino (10 de abril de 2024)
    c.escribe(r"Fotos\2024\04\playa.jpg", "la buena");
    let r = c.organiza(FOTOS);
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("Simulación"), "{}", r.texto);
    assert!(r.texto.contains(r"Fotos\2024\04\playa (2).jpg"), "{}", r.texto);
    assert!(r.texto.contains("nombre ocupado"), "{}", r.texto);
    assert!(r.texto.contains(r"Fotos\2024\04\cumpleaños.PNG"), "{}", r.texto);
    assert!(!r.texto.contains("notas.txt") && !r.texto.contains("otra.jpg") && !r.texto.contains("crdownload"), "{}", r.texto);
    assert!(r.texto.contains("2 cambios"), "{}", r.texto);
    assert!(r.texto.contains("archivos con extensión jpg, png"), "{}", r.texto);
}

#[test]
fn organizar_subcarpetas_papelera_y_renombrar() {
    let c = Caso::nuevo("acciones");
    c.escribe(r"Descargas\sub\viejo.tmp1", "1");
    c.escribe(r"Descargas\Factura.pdf", "1");
    let r = c.organiza(
        r#"{"rules":[
      {"name":"Limpieza","folder":"RAIZ\\Descargas","subfolders":true,"conditions":[{"type":"extension","list":["tmp1"]}],"action":{"type":"recycle"}},
      {"name":"Fechar","folder":"RAIZ\\Descargas","conditions":[{"type":"name","op":"starts_with","text":"factura"}],"action":{"type":"rename","template":"{year}-{month}-{day} {name}.{ext}"}}]}"#,
    );
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("a la papelera") && r.texto.contains("viejo.tmp1"), "{}", r.texto);
    assert!(r.texto.contains("renombrar") && r.texto.contains("2024-04-10 Factura.pdf"), "{}", r.texto);
}

#[test]
fn organizar_rechaza_reglas_peligrosas_o_mal_escritas() {
    let c = Caso::nuevo("rechaza");
    c.escribe(r"Descargas\playa.jpg", "1");
    let cond = r#""conditions":[{"type":"extension","list":["jpg"]}]"#;
    let casos = [
        ("sin acción", format!(r#"{{"rules":[{{"name":"R","folder":"RAIZ\\Descargas",{cond}}}]}}"#), "acción"),
        ("sin condiciones", r#"{"rules":[{"name":"R","folder":"RAIZ\\Descargas","action":{"type":"recycle"}}]}"#.into(), "condici"),
        ("condiciones vacías", r#"{"rules":[{"name":"R","folder":"RAIZ\\Descargas","conditions":[],"action":{"type":"move_to","folder":"x"}}]}"#.into(), "condici"),
        ("campo mal escrito", format!(r#"{{"rules":[{{"name":"R","folder":"RAIZ\\Descargas","subfolder":true,{cond},"action":{{"type":"recycle"}}}}]}}"#), "subfolder"),
        ("campo de más en la acción", format!(r#"{{"rules":[{{"name":"R","folder":"RAIZ\\Descargas",{cond},"action":{{"type":"recycle","folder":"x"}}}}]}}"#), "folder"),
        ("automática", format!(r#"{{"rules":[{{"name":"R","folder":"RAIZ\\Descargas","auto":true,{cond},"action":{{"type":"recycle"}}}}]}}"#), "auto"),
        ("condición sin valor", r#"{"rules":[{"name":"R","folder":"RAIZ\\Descargas","conditions":[{"type":"name","op":"contains","text":" "}],"action":{"type":"recycle"}}]}"#.into(), "condición vacía"),
        ("acción desconocida", format!(r#"{{"rules":[{{"name":"R","folder":"RAIZ\\Descargas",{cond},"action":{{"type":"delete"}}}}]}}"#), "delete"),
        ("sin reglas", r#"{"rules":[]}"#.into(), "ninguna regla"),
        ("no es JSON", "{ reglas".into(), "JSON"),
        ("versión futura", r#"{"version":2,"rules":[]}"#.into(), "versión"),
        ("carpeta inexistente", format!(r#"{{"rules":[{{"name":"R","folder":"RAIZ\\Nada",{cond},"action":{{"type":"recycle"}}}}]}}"#), "no existe"),
    ];
    for (que, reglas, pista) in casos {
        let r = c.organiza(&reglas);
        assert_eq!(r.codigo, 2, "{que}: {}{}", r.texto, r.error);
        assert!(r.error.contains(pista), "{que}: {}", r.error);
        assert!(!r.texto.contains("playa.jpg"), "{que}: no debe proponer nada\n{}", r.texto);
    }
}

#[test]
fn organizar_respeta_carpetas_protegidas() {
    let c = Caso::nuevo("protegidas");
    c.escribe(r"perfil\AppData\Roaming\programa\ajuste.jpg", "1");
    c.escribe(r"perfil\Descargas\foto.jpg", "1");
    enlace(&c.ruta("atajo"), &c.ruta(r"perfil\AppData\Roaming"));
    let regla = |carpeta: &str, destino: &str| {
        format!(r#"{{"rules":[{{"name":"R","folder":"{carpeta}","conditions":[{{"type":"extension","list":["jpg","exe"]}}],"action":{{"type":"move_to","folder":"{destino}"}}}}]}}"#)
    };
    for (carpeta, pista) in [
        (r"RAIZ\\perfil\\AppData\\Roaming\\programa", "AppData"),
        (r"RAIZ\\perfil", "carpeta de usuario"),
        (r"C:\\", "raíz"),
        (r"C:\\Windows", "Windows"),
        (r"Descargas", "ruta completa"),
        // un enlace que lleva a una carpeta protegida
        (r"RAIZ\\atajo\\programa", "AppData"),
    ] {
        let r = c.organiza(&regla(carpeta, r"RAIZ\\Fotos"));
        assert_eq!(r.codigo, 2, "{carpeta}: {}{}", r.texto, r.error);
        assert!(r.error.contains(pista), "{carpeta}: {}", r.error);
    }
    let r = c.organiza(&regla(r"RAIZ\\perfil\\Descargas", r"C:\\Windows\\Temp"));
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("destino está protegida") && r.texto.contains("0 cambios"), "{}", r.texto);
    fs::remove_dir(c.ruta("atajo")).unwrap();
}

/// Cada archivo cuenta una vez, aunque dos reglas escriban su carpeta de forma distinta, y dos nombres parecidos son dos archivos.
#[test]
fn organizar_no_repite_ni_pierde_archivos() {
    let c = Caso::nuevo("repetidos");
    for n in ["kır.jpg", "kir.jpg", "caf\u{e9}.jpg", "cafe\u{301}.jpg"] {
        c.escribe(&format!(r"Descargas\{n}"), "1");
    }
    let regla = |n: &str, carpeta: &str| format!(r#"{{"name":"{n}","folder":"{carpeta}","conditions":[{{"type":"extension","list":["jpg"]}}],"action":{{"type":"move_to","folder":"RAIZ\\Fotos"}}}}"#);
    let r = c.organiza(&format!(r#"{{"rules":[{},{}]}}"#, regla("Una", r"RAIZ\\Descargas"), regla("Dos", "RAIZ/descargas/")));
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("4 cambios de 4 archivos"), "{}", r.texto);
    let r = c.organiza(&format!(r#"{{"rules":[{}]}}"#, regla("Rodeo", r"RAIZ\\otra\\..\\Descargas")));
    assert!(r.texto.contains("4 cambios de 4 archivos"), "{}{}", r.texto, r.error);
}

#[test]
fn organizar_avisa_de_reglas_en_bucle() {
    let c = Caso::nuevo("bucle");
    c.escribe(r"Descargas\foto.jpg", "1");
    let r = c.organiza(
        r#"{"rules":[{"name":"Vueltas","folder":"RAIZ\\Descargas","conditions":[{"type":"extension","list":["jpg"]}],"action":{"type":"rename","template":"x {name}.{ext}"}}]}"#,
    );
    assert!(r.texto.contains("Vueltas") && r.texto.contains("otra vez") && r.texto.contains("0 cambios"), "{}{}", r.texto, r.error);
}

// ------------------------------------------------------------ listar

fn zip_con(p: &Path, entradas: &[(&str, &str)], clave: Option<&str>) {
    let mut z = zip::ZipWriter::new(fs::File::create(p).unwrap());
    for (nombre, datos) in entradas {
        let mut o = zip::write::SimpleFileOptions::default();
        if let Some(k) = clave {
            o = o.with_aes_encryption(zip::AesMode::Aes256, k);
        }
        z.start_file(*nombre, o).unwrap();
        z.write_all(datos.as_bytes()).unwrap();
    }
    z.finish().unwrap();
}

#[test]
fn listar_zip_y_tar() {
    let c = Caso::nuevo("listar");
    zip_con(&c.ruta("a.zip"), &[("carpeta/año.txt", "12345"), ("ñ.md", "1")], None);
    let r = c.ejecuta(&["listar", s(&c.ruta("a.zip"))]);
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("carpeta/año.txt") && r.texto.contains("ñ.md") && r.texto.contains("2 archivos") && r.texto.contains("6 B"), "{}", r.texto);

    let mut t = tar::Builder::new(fs::File::create(c.ruta("b.tar")).unwrap());
    let mut h = tar::Header::new_gnu();
    h.set_size(3);
    h.set_mode(0o644);
    h.set_cksum();
    t.append_data(&mut h, "docs/á.txt", &b"abc"[..]).unwrap();
    t.finish().unwrap();
    drop(t);
    let r = c.ejecuta(&["listar", s(&c.ruta("b.tar"))]);
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("docs/á.txt") && r.texto.contains("1 archivo"), "{}", r.texto);
}

/// El `tar` de Windows guarda en la ISO los nombres con tilde de dos formas, y solo una es legible.
#[test]
fn listar_iso_con_tildes_y_enlaces_en_tar() {
    let c = Caso::nuevo("iso");
    c.escribe(r"src\año\canción.txt", "hola");
    let o = Command::new(r"C:\Windows\System32\tar.exe").args(["--format", "iso9660", "-cf"]).arg(c.ruta("d.iso")).arg("-C").arg(c.ruta("src")).arg(".").output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let r = c.ejecuta(&["listar", s(&c.ruta("d.iso"))]);
    assert!(r.codigo == 0 && r.texto.contains("año/canción.txt"), "{}{}", r.texto, r.error);

    let mut t = tar::Builder::new(fs::File::create(c.ruta("e.tar")).unwrap());
    let mut h = tar::Header::new_gnu();
    h.set_entry_type(tar::EntryType::Symlink);
    h.set_size(0);
    t.append_link(&mut h, "atajo", r"C:\Windows").unwrap();
    t.finish().unwrap();
    drop(t);
    let r = c.ejecuta(&["listar", s(&c.ruta("e.tar"))]);
    assert!(r.codigo == 0 && r.texto.contains("enlaces"), "{}{}", r.texto, r.error);
}

#[test]
fn listar_avisa_de_rutas_peligrosas_y_limpia_los_nombres() {
    let c = Caso::nuevo("peligro");
    zip_con(&c.ruta("m.zip"), &[("../../fuera.txt", "1"), ("C:/Windows/x.dll", "1"), ("rojo\u{1b}[31m.txt", "1"), ("foto\u{202e}gpj.exe", "1"), ("bien..txt", "1")], None);
    let r = c.ejecuta(&["listar", s(&c.ruta("m.zip"))]);
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("2 rutas peligrosas"), "{}", r.texto);
    assert!(!r.texto.contains('\u{1b}') && !r.texto.contains('\u{202e}'), "{:?}", r.texto);
    assert!(r.texto.contains(r"foto\u{202e}gpj.exe"), "{}", r.texto);
}

#[test]
fn listar_cifrado_danado_y_no_admitido() {
    let c = Caso::nuevo("raros");
    zip_con(&c.ruta("clave.zip"), &[("secreto.txt", "1234")], Some("clave"));
    let r = c.ejecuta(&["listar", s(&c.ruta("clave.zip"))]);
    assert_eq!(r.codigo, 0, "{}{}", r.texto, r.error);
    assert!(r.texto.contains("secreto.txt") && r.texto.contains("contraseña"), "{}", r.texto);

    let bueno = fs::read(c.ruta("clave.zip")).unwrap();
    fs::write(c.ruta("roto.zip"), &bueno[..bueno.len() / 2]).unwrap();
    fs::write(c.ruta("vacio.7z"), b"").unwrap();
    fs::write(c.ruta("falso.rar"), b"esto no es un rar, de verdad que no").unwrap();
    fs::write(c.ruta("falso.iso"), vec![7u8; 70_000]).unwrap();
    fs::write(c.ruta("foto.jpg"), b"x").unwrap();
    for (f, pista) in [("roto.zip", ""), ("vacio.7z", ""), ("falso.rar", ""), ("falso.iso", ""), ("foto.jpg", "no admitido"), ("nada.zip", "no existe")] {
        let r = c.ejecuta(&["listar", s(&c.ruta(f))]);
        assert_eq!(r.codigo, 2, "{f}: {}{}", r.texto, r.error);
        assert!(r.error.starts_with("Error: ") && r.error.contains(pista), "{f}: {}", r.error);
        assert!(!r.error.contains("panicked"), "{f}: {}", r.error);
    }
}

// ------------------------------------------------------------ órdenes

#[test]
fn ordenes_mal_escritas() {
    let c = Caso::nuevo("ordenes");
    assert_eq!(c.ejecuta(&["ayuda"]).codigo, 0);
    assert_eq!(c.ejecuta(&[]).codigo, 0);
    let a = c.raiz.to_str().unwrap();
    for (args, pista) in [
        (vec!["borrar", a], "borrar"),
        (vec!["comparar", a], "dos carpetas"),
        (vec!["comparar", a, a, "--rapido"], "--rapido"),
        (vec!["comparar", a, r"Z:\no existe"], "no existe"),
        (vec!["organizar"], "--reglas"),
        (vec!["listar"], "listar"),
        (vec!["listar", a], "carpeta"),
    ] {
        let r = c.ejecuta(&args);
        assert_eq!(r.codigo, 2, "{args:?}");
        assert!(r.error.contains(pista), "{args:?}: {}", r.error);
    }
}
