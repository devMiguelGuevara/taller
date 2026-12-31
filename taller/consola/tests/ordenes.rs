//! El programa entero, desde fuera: un proyecto de la ficha al encargo y los errores más comunes.
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::process::Command;

struct Caja(PathBuf);

impl Caja {
    fn nueva(n: &str) -> Self {
        let p = std::env::temp_dir().join(format!("taller-cli-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("proyectos")).unwrap();
        Caja(p)
    }
    fn usa(&self, args: &[&str]) -> (i32, String) {
        let s = Command::new(env!("CARGO_BIN_EXE_taller")).args(args).env("TALLER_RAIZ", &self.0).output().unwrap();
        (s.status.code().unwrap(), format!("{}{}", String::from_utf8(s.stdout).unwrap(), String::from_utf8(s.stderr).unwrap()))
    }
    fn bien(&self, args: &[&str]) -> String {
        let (c, s) = self.usa(args);
        assert_eq!(c, 0, "{args:?}: {s}");
        s
    }
    fn mal(&self, args: &[&str], dice: &str) {
        let (c, s) = self.usa(args);
        assert!(c == 2 && s.contains(dice) && s.contains("Error: "), "{args:?} → {c}: {s}");
    }
}

impl Drop for Caja {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn de_la_ficha_al_encargo() {
    let c = Caja::nueva("todo");
    let origen = c.0.join("código");
    std::fs::create_dir(&origen).unwrap();
    std::fs::write(origen.join("suma.py"), "def suma(a, b):\n    return a + b\n").unwrap();
    assert!(c.bien(&["estado"]).contains("Todavía no hay proyectos"));
    let s = c.bien(&["nuevo", "Mi suma", "--objetivo", "Pasarla a Rust", "--permiso", "mío", "--origen", origen.to_str().unwrap()]);
    assert!(s.contains("Siguiente: Reconocer"), "{s}");
    let s = c.bien(&["reconocer", "Mi suma"]);
    assert!(s.contains("Código fuente: Python (1 archivo)"), "{s}");
    assert!(c.bien(&["referencia", "Mi suma", "https://ejemplo.org", "--licencia", "AGPL-3.0"]).starts_with("Solo como servicio"));
    assert!(c.bien(&["lenguaje", "Mi suma"]).contains("Blood"));
    c.bien(&["lenguaje", "Mi suma", "Rust", "--motivo", "Es lo que uso"]);
    c.mal(&["aprobar", "Mi suma"], "Qué debe hacer");
    c.mal(&["encargo", "Mi suma"], "falta aprobar");
    let spec = c.0.join("proyectos/Mi suma/especificacion.md");
    let s = std::fs::read_to_string(&spec).unwrap().replace("_Por escribir._", "Sumar dos números.");
    std::fs::write(&spec, s).unwrap();
    c.bien(&["aprobar", "Mi suma"]);
    c.bien(&["encargo", "Mi suma"]);
    let e = std::fs::read_to_string(c.0.join("proyectos/Mi suma/construccion/ENCARGO.md")).unwrap();
    assert!(e.contains("Pasarla a Rust") && e.contains("/fabrica-init") && !e.contains("sin-obreros"), "{e}");
    let s = c.bien(&["estado", "Mi suma"]);
    assert!(s.contains("[ ] 3 Analizar") && s.contains("[x] 7 Construir"), "{s}");
    // Aquí no está el motor: el mensaje dice cómo recuperarlo.
    c.mal(&["analizar", "Mi suma"], "falta el motor de migración");
}

#[test]
fn los_errores_se_explican() {
    let c = Caja::nueva("errores");
    assert!(c.bien(&[]).contains("taller nuevo NOMBRE"));
    c.mal(&["volar"], "no conozco la orden");
    c.mal(&["nuevo", "a"], "falta --permiso");
    c.mal(&["nuevo", "a", "--permiso", "quizá", "--objetivo", "x"], "no es un permiso");
    c.mal(&["nuevo", "a", "--permiso"], "falta el valor");
    c.mal(&["nuevo", "a", "b", "--permiso", "mio", "--objetivo", "x"], "sobra «b»");
    c.mal(&["nuevo", "a", "--color", "x"], "no existe la opción");
    c.mal(&["estado", "nada"], "no existe el proyecto");
    c.mal(&["reconocer"], "falta el nombre");
    c.bien(&["nuevo", "ajeno", "--permiso", "ninguno", "--objetivo", "x", "--origen", "C:\\no\\existe.exe"]);
    c.mal(&["analizar", "ajeno"], "sin permiso no se mira por dentro");
    assert!(!Path::new(&c.0).join("a").exists());
}
