//! La ficha de cada proyecto y en qué estación va. Todo se guarda en `proyectos/<nombre>/`.

use std::path::{Path, PathBuf};

use anyhow::{Context, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::lenguaje::Eleccion;
use crate::reconocer::Reconocido;
use crate::referencias::Referencia;
use crate::texto;

pub const ESQUEMA: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Permiso {
    Mio,
    Libre,
    Escrito,
    Ninguno,
}

impl Permiso {
    pub const TODOS: [Permiso; 4] = [Self::Mio, Self::Libre, Self::Escrito, Self::Ninguno];

    pub fn clave(self) -> &'static str {
        match self {
            Self::Mio => "mio",
            Self::Libre => "libre",
            Self::Escrito => "escrito",
            Self::Ninguno => "ninguno",
        }
    }

    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Mio => "Es mío",
            Self::Libre => "Licencia libre",
            Self::Escrito => "Permiso por escrito",
            Self::Ninguno => "Sin permiso",
        }
    }

    pub fn de(s: &str) -> Option<Self> {
        let s = s.to_lowercase().replace('í', "i");
        Self::TODOS.into_iter().find(|p| p.clave() == s)
    }

    /// Solo con permiso se abre el programa para mirarlo por dentro.
    pub fn deja_mirar(self) -> bool {
        self != Self::Ninguno
    }

    /// El código es de otro: no debe llegar a servicios que puedan entrenar con él.
    pub fn es_ajeno(self) -> bool {
        self != Self::Mio
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Analisis {
    pub fecha: String,
    pub motor: String,
    /// Rutas dentro de la carpeta del proyecto.
    pub resumen: String,
    pub datos: Vec<String>,
    pub titular: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aprobacion {
    pub fecha: String,
    pub huella: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proyecto {
    pub esquema: u32,
    pub nombre: String,
    pub objetivo: String,
    pub permiso: Permiso,
    /// Qué licencia es o dónde está el permiso.
    #[serde(default)]
    pub prueba: String,
    #[serde(default)]
    pub origen: Option<PathBuf>,
    pub creado: String,
    #[serde(default)]
    pub reconocido: Option<Reconocido>,
    #[serde(default)]
    pub analisis: Vec<Analisis>,
    #[serde(default)]
    pub referencias: Vec<Referencia>,
    #[serde(default)]
    pub lenguaje: Option<Eleccion>,
    #[serde(default)]
    pub aprobada: Option<Aprobacion>,
    #[serde(default)]
    pub encargo: Option<Aprobacion>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Hecha,
    Pendiente,
    Opcional,
    NoAplica,
}

#[derive(Clone, Debug)]
pub struct Estacion {
    pub numero: usize,
    pub nombre: &'static str,
    pub estado: Estado,
    pub detalle: String,
}

/// Un nombre que Windows admite para un archivo o carpeta y que no engaña al leerlo.
pub fn nombre_valido(n: &str) -> bool {
    let base = n.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let numerado = |p: &str| base.strip_prefix(p).is_some_and(|r| r.chars().count() == 1 && r.chars().all(|c| matches!(c, '0'..='9' | '¹' | '²' | '³')));
    let reservado = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") || numerado("COM") || numerado("LPT");
    !n.is_empty() && n.chars().count() <= 200 && !reservado && !n.ends_with(['.', ' ']) && !n.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*']) && texto::limpio(n) == n
}

/// Dónde están los proyectos.
#[derive(Clone, Debug)]
pub struct Taller {
    pub raiz: PathBuf,
}

impl Taller {
    /// Busca hacia arriba, desde el programa y desde la carpeta actual, la que contiene
    /// `Taller.bat`. `TALLER_RAIZ` la fija a mano.
    pub fn encuentra() -> anyhow::Result<Self> {
        if let Some(r) = std::env::var_os("TALLER_RAIZ").filter(|r| !r.is_empty()) {
            let raiz = PathBuf::from(r);
            ensure!(raiz.is_dir(), "TALLER_RAIZ apunta a una carpeta que no existe: {}", texto::ruta(&raiz));
            return Ok(Taller { raiz });
        }
        let desde = [std::env::current_exe().ok(), std::env::current_dir().ok()];
        desde.iter().flatten().find_map(|p| Self::desde(p)).context("no encuentro la carpeta del taller (la que contiene Taller.bat)")
    }

    fn desde(p: &Path) -> Option<Self> {
        p.ancestors().find(|p| p.join("Taller.bat").is_file()).map(|p| Taller { raiz: p.to_path_buf() })
    }

    pub fn proyectos(&self) -> PathBuf {
        self.raiz.join("proyectos")
    }

    pub fn carpeta(&self, nombre: &str) -> anyhow::Result<PathBuf> {
        ensure!(nombre_valido(nombre) && !nombre.starts_with('.') && nombre.chars().count() <= 60, "«{}» no sirve como nombre de proyecto: usa letras, números, espacios o guiones, 60 como mucho", texto::limpio(nombre));
        Ok(self.proyectos().join(nombre))
    }

    pub fn crea(&self, p: &Proyecto) -> anyhow::Result<PathBuf> {
        let c = self.carpeta(&p.nombre)?;
        ensure!(!c.exists(), "ya existe un proyecto llamado «{}»", p.nombre);
        std::fs::create_dir_all(c.join("analisis")).with_context(|| format!("no se pudo crear {}", texto::ruta(&c)))?;
        self.guarda(p)?;
        texto::escribe(&c.join("especificacion.md"), plantilla(p).as_bytes())?;
        Ok(c)
    }

    pub fn guarda(&self, p: &Proyecto) -> anyhow::Result<()> {
        let mut j = serde_json::to_string_pretty(p)?;
        j.push('\n');
        texto::escribe(&self.carpeta(&p.nombre)?.join("proyecto.json"), j.as_bytes())
    }

    pub fn abre(&self, nombre: &str) -> anyhow::Result<Proyecto> {
        let c = self.carpeta(nombre)?;
        let archivo = c.join("proyecto.json");
        if !archivo.is_file() {
            bail!("no existe el proyecto «{}». Los que hay: {}", nombre, self.nombres_en_linea());
        }
        let j = std::fs::read(&archivo).with_context(|| format!("no se pudo leer {}", texto::ruta(&archivo)))?;
        let p: Proyecto = serde_json::from_slice(&j).map_err(|e| anyhow::anyhow!("{} está dañado (línea {}). Corrígelo o recupera una copia", texto::ruta(&archivo), e.line()))?;
        ensure!(p.esquema == ESQUEMA, "«{nombre}» se guardó con otra versión de taller ({})", p.esquema);
        // El nombre de la carpeta manda: así se puede renombrar o copiar un proyecto desde el Explorador.
        Ok(Proyecto { nombre: nombre.to_string(), ..p })
    }

    /// Los proyectos por orden alfabético, incluidos los que no se pueden leer.
    pub fn lista(&self) -> Vec<(String, anyhow::Result<Proyecto>)> {
        let mut r: Vec<_> = std::fs::read_dir(self.proyectos())
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().join("proyecto.json").is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .map(|n| (n.clone(), self.abre(&n)))
            .collect();
        r.sort_by_key(|(n, _)| n.to_lowercase());
        r
    }

    fn nombres_en_linea(&self) -> String {
        let n: Vec<String> = self.lista().into_iter().map(|(n, _)| texto::limpio(&n)).collect();
        if n.is_empty() { "ninguno todavía".into() } else { n.join(", ") }
    }

    pub fn especificacion(&self, p: &Proyecto) -> anyhow::Result<String> {
        let a = self.carpeta(&p.nombre)?.join("especificacion.md");
        std::fs::read_to_string(&a).with_context(|| format!("no se pudo leer {}", texto::ruta(&a)))
    }

    pub fn estaciones(&self, p: &Proyecto) -> Vec<Estacion> {
        use Estado::{Hecha, NoAplica, Opcional, Pendiente};
        let mira = p.permiso.deja_mirar() && p.origen.is_some();
        let sin_mirar = || (NoAplica, if p.origen.is_none() { "No hay programa de partida" } else { "Sin permiso no se mira por dentro" }.to_string());
        let reconocer = match &p.reconocido {
            _ if !mira => sin_mirar(),
            Some(r) => (Hecha, format!("{}: {}", r.tipo.etiqueta(), r.detalle)),
            None => (Pendiente, "Falta mirar qué tipo de programa es".into()),
        };
        let analizar = match p.analisis.last() {
            _ if !mira => sin_mirar(),
            Some(a) => (Hecha, a.titular.clone()),
            None => (Pendiente, "Falta analizarlo".into()),
        };
        let referencias = match p.referencias.len() {
            0 => (Opcional, "Ninguna todavía".into()),
            n => (Hecha, texto::cuenta(n, "referencia", "referencias")),
        };
        let texto_spec = self.especificacion(p).unwrap_or_default();
        let especificacion = match &p.aprobada {
            Some(a) if a.huella == texto::huella(&texto_spec) => (Hecha, format!("Aprobada el {}", a.fecha)),
            Some(_) => (Pendiente, "Cambió después de aprobarla: revísala y apruébala otra vez".into()),
            None if falta_en(&texto_spec).is_some() => (Pendiente, "Falta escribirla en especificacion.md".into()),
            None => (Pendiente, "Escrita; falta que la apruebes".into()),
        };
        let lenguaje = match &p.lenguaje {
            Some(l) => (Hecha, l.nombre.clone()),
            None => (Pendiente, "Falta elegirlo; Rust es el recomendado".into()),
        };
        let abiertos = p.permiso.es_ajeno() && self.carpeta(&p.nombre).is_ok_and(|c| crate::encargo::obreros_abiertos(&c.join("construccion")));
        let construir = match (&p.encargo, &p.aprobada) {
            _ if abiertos => (Pendiente, "Cierra los obreros gratuitos antes de construir: ejecuta sin-obreros.ps1 en «construccion»".into()),
            (Some(e), Some(a)) if e.huella == a.huella && especificacion.0 == Hecha => (Hecha, format!("Encargo listo desde el {}", e.fecha)),
            (Some(_), _) => (Pendiente, "El encargo es de una especificación anterior: vuelve a prepararlo".into()),
            (None, _) => (Pendiente, "Falta preparar el encargo para la Fábrica".into()),
        };
        let comprobar = (NoAplica, "Llegará en una próxima versión".to_string());
        ["Ficha", "Reconocer", "Analizar", "Referencias", "Especificación", "Lenguaje", "Construir", "Comprobar"]
            .into_iter()
            .zip([(Hecha, format!("{} · {}", p.permiso.etiqueta(), p.objetivo)), reconocer, analizar, referencias, especificacion, lenguaje, construir, comprobar])
            .enumerate()
            .map(|(i, (nombre, (estado, detalle)))| Estacion { numero: i + 1, nombre, estado, detalle })
            .collect()
    }
}

pub const SECCIONES: [&str; 4] = ["## Qué debe hacer", "## Qué no debe hacer", "## Cómo se sabe que funciona", "## Casos difíciles"];
const HUECO: &str = "_Por escribir._";

fn plantilla(p: &Proyecto) -> String {
    let mut s = format!("# Especificación de {}\n\nObjetivo: {}\n\nDescribe con palabras propias qué debe hacer el programa nuevo. No pegues código del original.\n", p.nombre, texto::celda(&p.objetivo));
    for t in SECCIONES {
        s.push_str(&format!("\n{t}\n\n{HUECO}\n"));
    }
    s
}

/// La primera sección que falta o sigue sin escribir.
pub fn falta_en(spec: &str) -> Option<&'static str> {
    SECCIONES.into_iter().find(|t| {
        let mut lineas = spec.lines().skip_while(|l| l.trim_end() != *t).skip(1).take_while(|l| !l.starts_with("## "));
        !lineas.any(|l| !l.trim().is_empty() && l.trim() != HUECO)
    })
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;

    pub struct Temporal(pub PathBuf);
    impl Temporal {
        pub fn nueva(nombre: &str) -> Self {
            let p = std::env::temp_dir().join(format!("taller-{nombre}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(p.join("proyectos")).unwrap();
            Temporal(p)
        }
        pub fn taller(&self) -> Taller {
            Taller { raiz: self.0.clone() }
        }
    }
    impl Drop for Temporal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    pub fn ficha(nombre: &str, permiso: Permiso, origen: Option<PathBuf>) -> Proyecto {
        Proyecto {
            esquema: ESQUEMA,
            nombre: nombre.into(),
            objetivo: "Probar".into(),
            permiso,
            prueba: String::new(),
            origen,
            creado: "2026-12-30".into(),
            reconocido: None,
            analisis: vec![],
            referencias: vec![],
            lenguaje: None,
            aprobada: None,
            encargo: None,
        }
    }

    #[test]
    fn se_encuentra_aunque_no_haya_proyectos() {
        let t = Temporal::nueva("raiz");
        let programa = t.0.join(r"taller\bin\taller.exe");
        assert!(Taller::desde(&programa).is_none());
        std::fs::remove_dir(t.0.join("proyectos")).unwrap();
        std::fs::write(t.0.join("Taller.bat"), "").unwrap();
        assert_eq!(Taller::desde(&programa).unwrap().raiz, t.0);
    }

    #[test]
    fn los_nombres_que_windows_no_admite_se_rechazan() {
        for n in ["", "..", ".", "a/b", "a\\b", "C:", "con", "CON.txt", "com1", "LPT9.md", "x.", "x ", "a?b", "a\u{202e}b", "nul", "a\nb"] {
            assert!(!nombre_valido(n), "{n:?}");
        }
        for n in ["mi proyecto", "ñandú 2", ".eslintrc.js", "comunidad", "consola", "com10"] {
            assert!(nombre_valido(n), "{n:?}");
        }
        let t = Temporal::nueva("nombres");
        assert!(t.taller().carpeta(".oculto").is_err());
        assert!(t.taller().carpeta(&"a".repeat(61)).is_err());
    }

    #[test]
    fn se_guarda_se_abre_y_no_se_pisa() {
        let t = Temporal::nueva("guardar");
        let taller = t.taller();
        let p = ficha("Mi proyecto ñ", Permiso::Mio, None);
        taller.crea(&p).unwrap();
        assert_eq!(taller.abre("Mi proyecto ñ").unwrap(), p);
        assert!(taller.crea(&p).unwrap_err().to_string().contains("ya existe"));
        assert!(taller.abre("otro").unwrap_err().to_string().contains("Mi proyecto ñ"));

        let j = t.0.join("proyectos/Mi proyecto ñ/proyecto.json");
        std::fs::write(&j, b"{ \"esquema\": 1,").unwrap();
        assert!(taller.abre("Mi proyecto ñ").unwrap_err().to_string().contains("está dañado"));
        assert!(taller.lista()[0].1.is_err(), "un proyecto dañado sigue saliendo en la lista");
    }

    #[test]
    fn la_especificacion_necesita_sus_cuatro_partes() {
        let p = ficha("x", Permiso::Mio, None);
        let vacia = plantilla(&p);
        assert_eq!(falta_en(&vacia), Some(SECCIONES[0]));
        let mut s = vacia.replacen(HUECO, "Suma números.", 3);
        assert_eq!(falta_en(&s), Some(SECCIONES[3]));
        s = s.replace(HUECO, "Números enormes.");
        assert_eq!(falta_en(&s), None);
        assert_eq!(falta_en(&s.replace('\n', "\r\n")), None);
        assert_eq!(falta_en("hola"), Some(SECCIONES[0]));
    }

    #[test]
    fn aprobar_deja_de_valer_si_cambia_el_texto() {
        let t = Temporal::nueva("aprobar");
        let taller = t.taller();
        let mut p = ficha("x", Permiso::Mio, None);
        taller.crea(&p).unwrap();
        let spec = taller.especificacion(&p).unwrap();
        p.aprobada = Some(Aprobacion { fecha: "hoy".into(), huella: texto::huella(&spec) });
        assert_eq!(taller.estaciones(&p)[4].estado, Estado::Hecha);
        std::fs::write(t.0.join("proyectos/x/especificacion.md"), spec + "más").unwrap();
        assert_eq!(taller.estaciones(&p)[4].estado, Estado::Pendiente);
    }

    #[test]
    fn sin_permiso_las_estaciones_que_miran_no_aplican() {
        let t = Temporal::nueva("sinpermiso");
        let e = t.taller().estaciones(&ficha("x", Permiso::Ninguno, Some("C:\\x.exe".into())));
        assert_eq!((e[1].estado, e[2].estado), (Estado::NoAplica, Estado::NoAplica));
        assert_eq!(e.len(), 8);
    }
}
