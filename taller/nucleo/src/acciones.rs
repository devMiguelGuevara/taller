//! Lo que se puede hacer con un proyecto. La consola y la ventana usan estas mismas funciones.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, ensure};
use serde_json::Value;

use crate::motores::{Motores, REA_PROBADA};
use crate::proyecto::{self, Analisis, Aprobacion, ESQUEMA, Permiso, Proyecto, Taller};
use crate::reconocer::{self, Reconocido, Tipo};
use crate::referencias::{self, Referencia};
use crate::{asar, encargo, informe, lenguaje, migracion, pe, texto};

pub struct Nuevo {
    pub nombre: String,
    pub objetivo: String,
    pub permiso: Permiso,
    pub prueba: String,
    pub origen: Option<PathBuf>,
}

pub fn nuevo(t: &Taller, n: Nuevo) -> anyhow::Result<Proyecto> {
    let limpia = |s: &str| s.trim().replace(['\r', '\n'], " ");
    let (nombre, objetivo, prueba) = (limpia(&n.nombre), limpia(&n.objetivo), limpia(&n.prueba));
    ensure!(!objetivo.is_empty(), "falta el objetivo: qué quieres conseguir");
    ensure!(!matches!(n.permiso, Permiso::Libre | Permiso::Escrito) || !prueba.is_empty(), "falta indicar {}", if n.permiso == Permiso::Libre { "qué licencia tiene" } else { "dónde está el permiso por escrito" });
    let origen = match n.origen {
        Some(o) if n.permiso.deja_mirar() => {
            ensure!(!o.to_string_lossy().contains('"'), "hay una comilla de más en la ruta. Quita la barra final de las rutas entre comillas");
            let o = std::path::absolute(&o).with_context(|| format!("la ruta no es válida: {}", texto::ruta(&o)))?;
            ensure!(o.exists(), "no encuentro {}", texto::ruta(&o));
            Some(o)
        }
        // Sin permiso se apunta tal cual, sin comprobar siquiera si existe: no se va a abrir.
        o => o,
    };
    let p = Proyecto { esquema: ESQUEMA, nombre, objetivo, permiso: n.permiso, prueba, origen, creado: texto::ahora().0, reconocido: None, analisis: vec![], referencias: vec![], lenguaje: None, aprobada: None, encargo: None };
    t.crea(&p)?;
    Ok(p)
}

/// La única puerta hacia el programa analizado: sin permiso no devuelve su ruta.
fn origen(p: &Proyecto) -> anyhow::Result<&Path> {
    ensure!(p.permiso.deja_mirar(), "sin permiso no se mira por dentro. Describe en especificacion.md lo que se ve al usarlo, o cambia la ficha si consigues permiso");
    p.origen.as_deref().context("este proyecto no tiene programa de partida, así que no hay nada que mirar")
}

pub fn reconocer(t: &Taller, nombre: &str) -> anyhow::Result<Reconocido> {
    let p = t.abre(nombre)?;
    let r = reconocer::reconoce(origen(&p)?)?;
    t.guarda(&Proyecto { reconocido: Some(r.clone()), ..t.abre(nombre)? })?;
    Ok(r)
}

/// Entre un motor y otro se mira si el usuario ha cancelado.
fn sigue(cancelar: &AtomicBool) -> anyhow::Result<()> {
    ensure!(!cancelar.load(Ordering::Relaxed), "cancelado");
    Ok(())
}

pub fn analizar(t: &Taller, m: &Motores, nombre: &str, cancelar: &AtomicBool, avisa: &dyn Fn(&str)) -> anyhow::Result<Analisis> {
    let p = t.abre(nombre)?;
    origen(&p)?;
    avisa("Mirando qué es…");
    let r = reconocer(t, nombre)?;
    let (fecha, hora) = texto::ahora();
    let carpeta = t.carpeta(nombre)?;
    std::fs::create_dir_all(carpeta.join("analisis"))?;
    let base = (0..100)
        .map(|n| if n == 0 { format!("{fecha}-{hora}") } else { format!("{fecha}-{hora}-{n}") })
        .find(|b| !carpeta.join(format!("analisis/{b}.md")).exists())
        .context("demasiados análisis a la vez")?;
    let mut datos: Vec<String> = vec![];
    let mut guarda = |sufijo: &str, b: &[u8]| -> anyhow::Result<()> {
        let n = format!("analisis/{base}-{sufijo}.json");
        texto::escribe(&carpeta.join(&n), b)?;
        datos.push(n);
        Ok(())
    };
    let lee_rea = |orden: &str, extra: &[&str]| -> anyhow::Result<(Vec<u8>, Value)> {
        let b = m.rea(orden, &r.objetivo, extra, cancelar, &|_, _| {})?;
        let v: Value = serde_json::from_slice(&b)?;
        Ok((b, v.get("normalized_result").cloned().unwrap_or_default()))
    };

    let (motor, titular, cuerpo) = match r.tipo {
        Tipo::Codigo => {
            avisa("Preparando el plan de migración…");
            let b = m.migra(&r.objetivo, cancelar)?;
            let plan = migracion::lee(nombre, &b)?;
            guarda("migracion", &b)?;
            ("rust-anything".to_string(), plan.titular, plan.texto)
        }
        Tipo::Electron => {
            let mut cuerpo = String::new();
            let codigo = if r.objetivo.is_dir() {
                r.objetivo.clone()
            } else {
                avisa("Copiando su código para estudiarlo…");
                let d = format!("analisis/{base}-codigo");
                let (n, fuera) = asar::copia_codigo(&r.objetivo, &carpeta.join(&d))?;
                cuerpo.push_str(&format!("\nSu código propio se copió a `{d}` ({}), sin las bibliotecas de terceros. Es del autor original: no se pasa a `construccion/`.\n", texto::cuenta(n, "archivo", "archivos")));
                if fuera > 0 {
                    cuerpo.push_str(&format!("No se copiaron {} por su nombre, su tamaño o por estar fuera del paquete.\n", texto::cuenta(fuera, "archivo", "archivos")));
                }
                carpeta.join(d)
            };
            avisa("Preparando el plan de migración…");
            // El plan y la lectura de REA son independientes: si falla uno, el otro vale igual.
            let plan = m.migra(&codigo, cancelar).and_then(|b| Ok((migracion::lee(nombre, &b)?, b)));
            sigue(cancelar)?;
            avisa("Leyendo la aplicación…");
            let extra = ["--artifact-format", "directory"];
            let lento = Motores { limites: crate::proceso::Limites { tiempo: m.limites.tiempo * 4, ..m.limites }, ..m.clone() };
            let leido = lento.rea("analyze-javascript-application", &codigo, &extra, cancelar, &|van, son| avisa(&format!("Leyendo la aplicación… {van} de {son} archivos")));
            sigue(cancelar)?;
            let mut titular = None;
            match leido.and_then(|b| Ok((serde_json::from_slice::<Value>(&b)?, b))) {
                Ok((v, b)) => {
                    guarda("electron", &b)?;
                    let e = informe::electron(v.get("normalized_result").unwrap_or(&Value::Null));
                    cuerpo.insert_str(0, &e.texto);
                    titular = Some(e.titular);
                }
                Err(x) if plan.is_err() => return Err(x),
                Err(x) => cuerpo.push_str(&format!("\n**REA no pudo leerla:** {}\n", texto::celda(&x.to_string()))),
            }
            match plan {
                Ok((plan, b)) => {
                    guarda("migracion", &b)?;
                    cuerpo.push_str(&format!("\n---\n\n{}", plan.texto));
                    titular.get_or_insert(plan.titular);
                }
                Err(x) => cuerpo.push_str(&format!("\n**No hay plan de migración:** {}\n", texto::celda(&x.to_string()))),
            }
            ("rust-anything y REA".into(), titular.unwrap_or_default(), cuerpo)
        }
        Tipo::DotNet => {
            avisa("Leyendo clases y métodos…");
            let (a, va) = lee_rea("inspect-managed-artifact", &[])?;
            let (b, vb) = lee_rea("inspect-managed-members", &[])?;
            guarda("dotnet", &a)?;
            guarda("dotnet-miembros", &b)?;
            let e = informe::dotnet(&vb, &va);
            ("REA".into(), e.titular, e.texto)
        }
        Tipo::Android => {
            avisa("Leyendo el paquete de Android…");
            let (a, va) = lee_rea("inspect-android-package", &[])?;
            let (b, vb) = lee_rea("search-android-classes", &[""])?;
            guarda("android", &a)?;
            guarda("android-clases", &b)?;
            let e = informe::android(&va, &vb);
            ("REA con JADX".into(), e.titular, e.texto)
        }
        Tipo::Java => {
            avisa("Leyendo las clases…");
            let l = rf_archive::list_with(&r.objetivo, &rf_archive::Options::default()).ok().context("el paquete de Java está dañado")?;
            let clases: Vec<String> = l.into_iter().map(|e| e.path).filter(|p| p.ends_with(".class")).collect();
            guarda("java", &serde_json::to_vec_pretty(&clases)?)?;
            let e = informe::java(&clases);
            ("lectura propia".into(), e.titular, e.texto)
        }
        Tipo::Nativo => {
            avisa("Leyendo la cabecera…");
            let x = pe::lee(&r.objetivo)?;
            guarda("nativo", &serde_json::to_vec_pretty(&x)?)?;
            avisa("Leyendo los recursos…");
            // Los recursos son un añadido: sin REA el resto del análisis vale igual.
            let recursos = lee_rea("inspect-pe-resources", &[]);
            sigue(cancelar)?;
            let e = informe::nativo(&x, recursos.as_ref().ok().map(|(_, v)| v));
            let mut cuerpo = e.texto;
            match recursos {
                Ok((b, _)) => guarda("recursos", &b)?,
                Err(x) => cuerpo.push_str(&format!("\n**No se leyeron los recursos:** {}\n", texto::celda(&x.to_string()))),
            }
            ("lectura propia y REA".into(), e.titular, cuerpo)
        }
        Tipo::Otro => {
            let mut s = format!("todavía no hay motor para esto: {}", r.detalle);
            for n in &r.notas {
                s.push_str(&format!(". {n}"));
            }
            anyhow::bail!(s)
        }
    };

    let mut md = if cuerpo.starts_with("# ") { String::new() } else { format!("# Análisis de {nombre}\n\n**{titular}.**\n") };
    md.push_str(&format!("{cuerpo}\n## Sobre este análisis\n\n- Qué es: {}. {}\n- Origen: `{}`\n", r.tipo.etiqueta(), texto::celda(&r.detalle), texto::ruta(&r.objetivo).replace('`', "'")));
    for n in &r.notas {
        md.push_str(&format!("- {}\n", texto::celda(n)));
    }
    if motor.contains("REA") {
        match m.version_rea() {
            Some(v) if v == REA_PROBADA => {}
            Some(v) => md.push_str(&format!("- Ojo: REA es la versión {} y taller se probó con la {REA_PROBADA}\n", texto::celda(&v))),
            None => {}
        }
    }
    md.push_str(&format!("- Datos completos: {}\n", datos.iter().map(|d| format!("`{d}`")).collect::<Vec<_>>().join(", ")));
    let resumen = format!("analisis/{base}.md");
    texto::escribe(&carpeta.join(&resumen), md.as_bytes())?;
    let a = Analisis { fecha, motor, resumen, datos, titular };
    // Se vuelve a abrir: el análisis tarda y la ficha pudo cambiar mientras tanto.
    let mut p = t.abre(nombre)?;
    p.analisis.push(a.clone());
    t.guarda(&p)?;
    Ok(a)
}

/// El informe del último análisis, para abrirlo.
pub fn informe(t: &Taller, p: &Proyecto) -> anyhow::Result<PathBuf> {
    let a = p.analisis.last().context("todavía no hay ningún análisis")?;
    ensure!(dentro(&a.resumen).is_some() && a.resumen.ends_with(".md"), "la ficha apunta a un informe que no es de este proyecto");
    Ok(t.carpeta(&p.nombre)?.join(&a.resumen))
}

/// El plan de migración del último análisis que lo tenga, para mostrarlo por piezas.
pub fn plan(t: &Taller, p: &Proyecto) -> Option<migracion::Plan> {
    let d = p.analisis.last()?.datos.iter().find(|d| d.ends_with("-migracion.json"))?;
    dentro(d)?;
    migracion::lee(&p.nombre, &std::fs::read(t.carpeta(&p.nombre).ok()?.join(d)).ok()?).ok()
}

/// La ruta viene de proyecto.json, que se puede editar a mano: solo vale una de `analisis/`.
fn dentro(d: &str) -> Option<()> {
    let n = d.strip_prefix("analisis/")?;
    proyecto::nombre_valido(n).then_some(())
}

pub fn referencia(t: &Taller, nombre: &str, enlace: &str, licencia: &str, nota: &str) -> anyhow::Result<Referencia> {
    let mut p = t.abre(nombre)?;
    let limpia = |s: &str| s.trim().replace(['\r', '\n'], " ");
    let enlace = limpia(enlace);
    ensure!(!enlace.is_empty(), "falta el enlace o el nombre de la referencia");
    let (uso, motivo) = referencias::segun_licencia(licencia);
    let r = Referencia { enlace, licencia: limpia(licencia), uso, motivo: motivo.into(), nota: limpia(nota), fecha: texto::ahora().0 };
    p.referencias.retain(|x| x.enlace != r.enlace);
    p.referencias.push(r.clone());
    texto::escribe(&t.carpeta(nombre)?.join("referencias.md"), referencias::tabla(nombre, &p.referencias).as_bytes())?;
    t.guarda(&p)?;
    Ok(r)
}

pub fn lenguaje(t: &Taller, nombre: &str, elegido: &str, motivo: &str) -> anyhow::Result<lenguaje::Eleccion> {
    let mut p = t.abre(nombre)?;
    let nombres = || lenguaje::OPCIONES.iter().map(|o| o.nombre).collect::<Vec<_>>().join(", ");
    let o = lenguaje::busca(elegido).with_context(|| format!("«{}» no está entre los comparados: {}", texto::limpio(elegido), nombres()))?;
    let motivo = Some(motivo.trim()).filter(|m| !m.is_empty()).unwrap_or(o.cuando).replace(['\r', '\n'], " ");
    let e = lenguaje::Eleccion { nombre: o.nombre.into(), motivo, fecha: texto::ahora().0 };
    p.lenguaje = Some(e.clone());
    texto::escribe(&t.carpeta(nombre)?.join("lenguaje.md"), lenguaje::tabla(nombre, &e).as_bytes())?;
    t.guarda(&p)?;
    Ok(e)
}

/// Da por buena la especificación tal como está ahora y guarda una copia de lo aprobado.
pub fn aprobar(t: &Taller, nombre: &str) -> anyhow::Result<()> {
    let mut p = t.abre(nombre)?;
    let s = t.especificacion(&p)?;
    if let Some(f) = proyecto::falta_en(&s) {
        anyhow::bail!("a la especificación le falta la parte «{}»", f.trim_start_matches("## "));
    }
    ensure!(!p.permiso.es_ajeno() || !s.contains("```"), "la especificación lleva bloques de código. El programa de partida es de otro autor: descríbelo con palabras");
    let huella = texto::huella(&s);
    let (fecha, hora) = texto::ahora();
    if p.aprobada.as_ref().is_none_or(|a| a.huella != huella) {
        let d = t.carpeta(nombre)?.join("aprobadas");
        std::fs::create_dir_all(&d)?;
        texto::escribe(&d.join(format!("especificacion-{fecha}-{hora}.md")), s.as_bytes())?;
        p.aprobada = Some(Aprobacion { fecha, huella });
        t.guarda(&p)?;
    }
    Ok(())
}

/// Deja `construccion/` lista para la Fábrica. Solo escribe el encargo, la especificación aprobada
/// y el guion de los obreros: nada del análisis pasa a esa carpeta.
pub fn preparar_encargo(t: &Taller, nombre: &str) -> anyhow::Result<PathBuf> {
    let mut p = t.abre(nombre)?;
    let s = t.especificacion(&p)?;
    let a = p.aprobada.clone().context("falta aprobar la especificación")?;
    ensure!(a.huella == texto::huella(&s), "la especificación cambió después de aprobarla. Revísala y apruébala otra vez");
    ensure!(p.lenguaje.is_some(), "falta elegir el lenguaje");
    let c = t.carpeta(nombre)?.join("construccion");
    std::fs::create_dir_all(&c).with_context(|| format!("no se pudo crear {}", texto::ruta(&c)))?;
    let fecha = texto::ahora().0;
    texto::escribe(&c.join("especificacion.md"), s.as_bytes())?;
    texto::escribe(&c.join("ENCARGO.md"), encargo::texto(&p, &fecha).as_bytes())?;
    if p.permiso.es_ajeno() {
        texto::escribe(&c.join("sin-obreros.ps1"), encargo::sin_obreros().as_bytes())?;
    }
    p.encargo = Some(Aprobacion { fecha, huella: a.huella });
    t.guarda(&p)?;
    Ok(c)
}

#[cfg(all(test, windows))]
mod pruebas {
    use super::*;
    use crate::motores::pruebas::falso;
    use crate::proyecto::Estado;
    use crate::proyecto::pruebas::Temporal;

    fn datos(nombre: &str, permiso: Permiso, origen: Option<PathBuf>) -> Nuevo {
        Nuevo { nombre: nombre.into(), objetivo: "Rehacerlo".into(), permiso, prueba: "MIT".into(), origen }
    }

    fn escribe_spec(t: &Taller, nombre: &str, extra: &str) {
        let s: String = proyecto::SECCIONES.iter().map(|x| format!("{x}\n\nAlgo.\n\n")).collect();
        std::fs::write(t.carpeta(nombre).unwrap().join("especificacion.md"), s + extra).unwrap();
    }

    #[test]
    fn sin_permiso_ningun_motor_recibe_el_archivo() {
        let tmp = Temporal::nueva("acc-permiso");
        let t = tmp.taller();
        let m = falso(&tmp, "import fs from 'fs'; fs.writeFileSync(process.argv[1] + '.usado', ''); console.log('{\"normalized_result\":{}}')");
        nuevo(&t, datos("ajeno", Permiso::Ninguno, Some(r"C:\Windows\System32\where.exe".into()))).unwrap();
        for e in [reconocer(&t, "ajeno").map(|_| ()), analizar(&t, &m, "ajeno", &AtomicBool::new(false), &|_| {}).map(|_| ())] {
            assert!(e.unwrap_err().to_string().contains("sin permiso no se mira por dentro"));
        }
        assert!(!tmp.0.join("falso.mjs.usado").exists());
        assert!(std::fs::read_dir(t.carpeta("ajeno").unwrap().join("analisis")).unwrap().next().is_none());
    }

    #[test]
    fn un_exe_se_analiza_aunque_rea_falle_y_no_se_modifica() {
        let tmp = Temporal::nueva("acc-nativo");
        let t = tmp.taller();
        let exe = tmp.0.join("mio.exe");
        std::fs::copy(r"C:\Windows\System32\where.exe", &exe).unwrap();
        let antes = std::fs::read(&exe).unwrap();
        nuevo(&t, datos("mio", Permiso::Mio, Some(exe.clone()))).unwrap();
        let m = falso(&tmp, "process.exit(3)");
        let a = analizar(&t, &m, "mio", &AtomicBool::new(false), &|_| {}).unwrap();
        let md = std::fs::read_to_string(t.carpeta("mio").unwrap().join(&a.resumen)).unwrap();
        assert!(md.contains("No se leyeron los recursos") && md.contains("KERNEL32") | md.contains("api-ms-win"), "{md}");
        let b = analizar(&t, &m, "mio", &AtomicBool::new(false), &|_| {}).unwrap();
        assert_ne!(a.resumen, b.resumen, "un análisis nuevo no pisa el anterior");
        assert_eq!(std::fs::read(&exe).unwrap(), antes);
        let e = analizar(&t, &m, "mio", &AtomicBool::new(true), &|_| {}).unwrap_err();
        assert_eq!(e.to_string(), "cancelado");
        assert_eq!(t.abre("mio").unwrap().analisis.len(), 2);
    }

    #[test]
    fn electron_vale_aunque_falle_un_motor() {
        let tmp = Temporal::nueva("acc-electron");
        let t = tmp.taller();
        let a = tmp.0.join("app.asar");
        std::fs::write(&a, asar::pruebas::paquete(&[("main.js", b"1"), ("node_modules/x/i.js", b"2")])).unwrap();
        nuevo(&t, datos("e", Permiso::Escrito, Some(a))).unwrap();
        // El motor de migración no está en la carpeta de prueba, y REA es de mentira.
        let bien = "console.log(JSON.stringify({normalized_result: {arg: process.argv}}))";
        let x = analizar(&t, &falso(&tmp, bien), "e", &AtomicBool::new(false), &|_| {}).unwrap();
        let c = t.carpeta("e").unwrap();
        let md = std::fs::read_to_string(c.join(&x.resumen)).unwrap();
        assert!(md.contains("No hay plan de migración") && md.contains("1 archivo)"), "{md}");
        let codigo = c.join(x.resumen.replace(".md", "-codigo"));
        assert!(codigo.join("main.js").is_file() && !codigo.join("node_modules").exists());
        let e = analizar(&t, &falso(&tmp, "process.exit(1)"), "e", &AtomicBool::new(false), &|_| {}).unwrap_err();
        assert!(e.to_string().contains("terminó con el código 1"), "si fallan los dos, se dice: {e}");
    }

    #[test]
    fn el_encargo_exige_aprobacion_y_no_lleva_nada_del_analisis() {
        let tmp = Temporal::nueva("acc-encargo");
        let t = tmp.taller();
        nuevo(&t, datos("x", Permiso::Libre, None)).unwrap();
        std::fs::write(t.carpeta("x").unwrap().join("analisis/original.js"), "codigo ajeno").unwrap();
        assert!(aprobar(&t, "x").unwrap_err().to_string().contains("Qué debe hacer"));
        escribe_spec(&t, "x", "```js\nfoo()\n```\n");
        assert!(aprobar(&t, "x").unwrap_err().to_string().contains("bloques de código"));
        escribe_spec(&t, "x", "");
        assert!(preparar_encargo(&t, "x").unwrap_err().to_string().contains("falta aprobar"));
        aprobar(&t, "x").unwrap();
        assert!(preparar_encargo(&t, "x").unwrap_err().to_string().contains("lenguaje"));
        assert!(lenguaje(&t, "x", "Cobol", "").is_err());
        lenguaje(&t, "x", "rust", "").unwrap();
        referencia(&t, "x", "https://ejemplo.org/a", "MIT", "ideas").unwrap();
        referencia(&t, "x", "https://ejemplo.org/a", "GPL-3.0", "").unwrap();
        assert_eq!(t.abre("x").unwrap().referencias.len(), 1, "repetir una referencia la corrige");
        let c = preparar_encargo(&t, "x").unwrap();
        let mut hay: Vec<String> = std::fs::read_dir(&c).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        hay.sort();
        assert_eq!(hay, ["ENCARGO.md", "especificacion.md", "sin-obreros.ps1"]);
        assert_eq!(t.estaciones(&t.abre("x").unwrap())[6].estado, Estado::Hecha);

        std::fs::create_dir_all(c.join(".fabrica/bin")).unwrap();
        std::fs::write(c.join(".fabrica/bin/delegar.ps1"), "param()").unwrap();
        let construir = &t.estaciones(&t.abre("x").unwrap())[6];
        assert!(construir.estado == Estado::Pendiente && construir.detalle.contains("obreros gratuitos"), "{construir:?}");
        std::fs::remove_dir_all(c.join(".fabrica")).unwrap();

        escribe_spec(&t, "x", "Más.\n");
        assert!(preparar_encargo(&t, "x").unwrap_err().to_string().contains("cambió después"));
        assert_eq!(t.estaciones(&t.abre("x").unwrap())[6].estado, Estado::Pendiente);
        assert_eq!(std::fs::read_dir(t.carpeta("x").unwrap().join("aprobadas")).unwrap().count(), 1);
    }

    #[test]
    fn avisa_si_los_obreros_gratuitos_siguen_abiertos() {
        let tmp = Temporal::nueva("acc-obreros");
        let c = tmp.0.join("construccion");
        assert!(!encargo::obreros_abiertos(&c));
        std::fs::create_dir_all(c.join(".fabrica/bin")).unwrap();
        std::fs::write(c.join(".fabrica/bin/delegar.ps1"), "<#\n.SYNOPSIS\n#>").unwrap();
        std::fs::write(c.join(".fabrica/perfil.json"), r#"{"revisores":{"seguridad":"claude","codigo":"opencode","ui":"no"}}"#).unwrap();
        assert!(encargo::obreros_abiertos(&c));
        std::fs::write(c.join("sin-obreros.ps1"), encargo::sin_obreros()).unwrap();
        let s = std::process::Command::new("pwsh").args(["-NoProfile", "-File"]).arg(c.join("sin-obreros.ps1")).output().unwrap();
        assert!(s.status.success(), "{}", String::from_utf8_lossy(&s.stderr));
        assert!(!encargo::obreros_abiertos(&c));
        let s = std::process::Command::new("pwsh").args(["-NoProfile", "-File"]).arg(c.join(".fabrica/bin/delegar.ps1")).args(["-Obrero", "gemini", "-Tarea", "x", "-Escribe"]).output().unwrap();
        assert_eq!(s.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&s.stdout).starts_with("ESCALAR A CLAUDE"));
        let j: Value = serde_json::from_slice(&std::fs::read(c.join(".fabrica/perfil.json")).unwrap()).unwrap();
        assert_eq!((j["revisores"]["codigo"].as_str(), j["revisores"]["ui"].as_str()), (Some("claude"), Some("no")));
    }

    #[test]
    fn la_ficha_pide_lo_imprescindible() {
        let tmp = Temporal::nueva("acc-ficha");
        let t = tmp.taller();
        let e = |n: Nuevo| nuevo(&t, n).unwrap_err().to_string();
        assert!(e(Nuevo { objetivo: " ".into(), ..datos("a", Permiso::Mio, None) }).contains("objetivo"));
        assert!(e(Nuevo { prueba: String::new(), ..datos("a", Permiso::Libre, None) }).contains("licencia"));
        assert!(e(Nuevo { prueba: String::new(), ..datos("a", Permiso::Escrito, None) }).contains("permiso"));
        assert!(e(datos("a", Permiso::Mio, Some(tmp.0.join("nada")))).contains("no encuentro"));
        assert!(e(datos("..\\a", Permiso::Mio, None)).contains("no sirve como nombre"));
        assert!(!t.proyectos().join("a").exists());
    }

    #[test]
    fn las_rutas_de_la_ficha_no_salen_de_analisis() {
        for (d, vale) in [("analisis/x.json", true), ("analisis/../../x.json", false), ("C:/x.json", false), ("analisis/a/b", false)] {
            assert_eq!(dentro(d).is_some(), vale, "{d}");
        }
        let tmp = Temporal::nueva("acc-informe");
        let mut p = crate::proyecto::pruebas::ficha("x", Permiso::Mio, None);
        assert!(informe(&tmp.taller(), &p).is_err());
        for (r, vale) in [("analisis/a.md", true), ("analisis/a.exe", false), ("../../a.md", false)] {
            p.analisis = vec![Analisis { fecha: String::new(), motor: String::new(), resumen: r.into(), datos: vec![], titular: String::new() }];
            assert_eq!(informe(&tmp.taller(), &p).is_ok(), vale, "{r}");
        }
    }
}
