//! La ventana de taller. Solo muestra y llama a `nucleo::acciones`; los análisis van en otro hilo.
#![windows_subsystem = "windows"]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use nucleo::acciones::{self, Nuevo};
use nucleo::migracion::Pieza;
use nucleo::motores::Motores;
use nucleo::proyecto::{Estado, Permiso, Proyecto, Taller};
use nucleo::texto::limpio;
use nucleo::{lenguaje, referencias};
use slint::{ComponentHandle, ModelRc, SharedString, StandardListViewItem, VecModel};

slint::include_modules!();

struct App {
    taller: Taller,
    nombres: Vec<String>,
    actual: Option<String>,
    cancelar: Arc<AtomicBool>,
    /// Fechas de los archivos del proyecto abierto, para volver a leerlo si cambian desde fuera.
    vistos: Vec<Option<SystemTime>>,
}

type Compartida = Rc<RefCell<App>>;

fn lista<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn celda(s: &str) -> StandardListViewItem {
    StandardListViewItem::from(SharedString::from(limpio(s)))
}

fn dice(v: &Ventana, r: anyhow::Result<String>) {
    v.set_aviso_malo(r.is_err());
    v.set_aviso(match r {
        Ok(s) => s.into(),
        Err(e) => {
            let s = e.to_string();
            let mut c = s.chars();
            c.next().map(|p| p.to_uppercase().chain(c).collect::<String>()).unwrap_or_default().into()
        }
    });
}

impl App {
    fn escrita(&self, p: &Proyecto) -> bool {
        self.taller.especificacion(p).is_ok_and(|s| nucleo::proyecto::falta_en(&s).is_none())
    }

    fn vigila(&self) -> Vec<Option<SystemTime>> {
        let Some(c) = self.actual.as_ref().and_then(|n| self.taller.carpeta(n).ok()) else { return vec![] };
        ["proyecto.json", "especificacion.md", "construccion/.fabrica/bin/delegar.ps1"].iter().map(|a| std::fs::metadata(c.join(a)).and_then(|m| m.modified()).ok()).collect()
    }

    /// Lee los proyectos del disco y deja elegido el actual.
    fn carga(&mut self, v: &Ventana) {
        self.nombres = self.taller.lista().into_iter().map(|(n, _)| n).collect();
        v.set_proyectos(lista(self.nombres.iter().map(|n| celda(n)).collect()));
        let i = self.actual.as_ref().and_then(|a| self.nombres.iter().position(|n| n == a));
        if i.is_none() {
            self.actual = None;
        }
        v.set_elegido(i.map_or(-1, |i| i as i32));
        self.pinta(v);
    }

    fn pinta(&mut self, v: &Ventana) {
        self.vistos = self.vigila();
        let Some(n) = self.actual.clone() else { return };
        v.set_nombre(limpio(&n).into());
        match self.taller.abre(&n) {
            Ok(p) => self.pinta_proyecto(v, &p),
            Err(e) => {
                v.set_objetivo("".into());
                v.set_ficha("".into());
                v.set_estaciones(lista(vec![]));
                v.set_piezas(lista(vec![]));
                v.set_resumen_plan("".into());
                dice(v, Err(e));
            }
        }
    }

    fn pinta_proyecto(&self, v: &Ventana, p: &Proyecto) {
        v.set_objetivo(limpio(&p.objetivo).into());
        let mut ficha = p.permiso.etiqueta().to_string();
        if !p.prueba.is_empty() {
            ficha.push_str(&format!(" ({})", limpio(&p.prueba)));
        }
        if let Some(o) = &p.origen {
            ficha.push_str(&format!(" · {}", nucleo::texto::ruta(o)));
        }
        v.set_ficha(ficha.into());
        let e = self.taller.estaciones(p);
        let siguiente = e.iter().find(|x| x.estado == Estado::Pendiente).map(|x| x.numero);
        let construccion = self.taller.carpeta(&p.nombre).is_ok_and(|c| c.join("construccion").is_dir());
        let filas = e.into_iter().map(|x| {
            let mira = x.estado != Estado::NoAplica;
            let (boton, otro) = match x.numero {
                2 if mira => ("Reconocer", ""),
                3 if mira => ("Analizar", if p.analisis.is_empty() { "" } else { "Ver informe" }),
                4 => ("Añadir…", if p.referencias.is_empty() { "" } else { "Ver" }),
                5 if self.escrita(p) => ("Aprobar", "Escribir"),
                5 => ("Escribir", ""),
                6 => ("Elegir…", ""),
                7 => ("Preparar", if construccion { "Abrir carpeta" } else { "" }),
                _ => ("", ""),
            };
            Estacion {
                numero: x.numero as i32,
                nombre: x.nombre.into(),
                // El objetivo ya se ve arriba.
                detalle: if x.numero == 1 { p.permiso.etiqueta().into() } else { limpio(&x.detalle).into() },
                estado: match x.estado {
                    Estado::Hecha => 0,
                    Estado::Pendiente => 1,
                    Estado::Opcional => 2,
                    Estado::NoAplica => 3,
                },
                siguiente: Some(x.numero) == siguiente,
                boton: boton.into(),
                otro: otro.into(),
            }
        });
        v.set_estaciones(lista(filas.collect()));
        match acciones::plan(&self.taller, p) {
            Some(plan) => {
                v.set_resumen_plan(format!("{}. {} líneas en {} archivos. Primero, las que conviene pasar antes.", plan.titular, plan.cuentas.loc, plan.cuentas.source_files).into());
                let detalle = |x: &Pieza, n: usize| if x.motivo.is_empty() { x.dificultades.iter().take(n).cloned().collect::<Vec<_>>().join("; ") } else { x.motivo.clone() };
                v.set_detalles(lista(plan.piezas.iter().map(|x| format!("{}: {}.", limpio(&x.nombre), limpio(&detalle(x, 12))).into()).collect()));
                let filas = plan.piezas.iter().map(|x| {
                    let pruebas = if x.pruebas == 0 { "No".to_string() } else { x.pruebas.to_string() };
                    lista(vec![celda(&x.nombre), celda(&x.lineas.to_string()), celda(x.estado.etiqueta()), celda(&pruebas), celda(&detalle(x, 3))])
                });
                v.set_piezas(lista(filas.collect()));
            }
            None => {
                v.set_resumen_plan(if p.analisis.is_empty() { "Aparecerá al analizar un proyecto con código." } else { "Este programa no tiene código que se pueda planificar. Lo que se sabe de él está en el informe." }.into());
                v.set_piezas(lista(vec![]));
            }
        }
    }
}

/// Abre una carpeta o un documento propio con lo que Windows tenga asignado.
fn abre(p: &Path) -> anyhow::Result<()> {
    anyhow::ensure!(p.exists(), "no encuentro {}", nucleo::texto::ruta(p));
    std::process::Command::new(r"C:\Windows\explorer.exe").arg(p.as_os_str().to_string_lossy().replace('/', "\\")).spawn()?;
    Ok(())
}

fn hace(v: &Ventana, a: &Compartida, numero: i32, principal: bool) -> anyhow::Result<Option<String>> {
    let mut app = a.borrow_mut();
    let Some(n) = app.actual.clone() else { return Ok(None) };
    let t = app.taller.clone();
    let c = t.carpeta(&n)?;
    let dicho = match (numero, principal) {
        (2, _) => {
            let r = acciones::reconocer(&t, &n)?;
            let mut s = format!("{}. Se obtiene: {}.", r.tipo.etiqueta(), r.tipo.alcance());
            r.notas.iter().for_each(|x| s.push_str(&format!(" {}.", limpio(x))));
            Some(s)
        }
        (3, true) => {
            app.cancelar = Arc::new(AtomicBool::new(false));
            let cancelar = app.cancelar.clone();
            v.set_ocupado(true);
            v.set_cancelando(false);
            v.set_aviso_malo(false);
            v.set_aviso("Empezando…".into());
            let w = v.as_weak();
            std::thread::spawn(move || {
                let paso = w.clone();
                let avisa = move |s: &str| {
                    let s = SharedString::from(s);
                    let _ = paso.upgrade_in_event_loop(move |v| v.set_aviso(s));
                };
                let hecho = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| acciones::analizar(&t, &Motores::busca(&t), &n, &cancelar, &avisa)));
                let r = hecho.unwrap_or_else(|_| Err(anyhow::anyhow!("el análisis falló por un error interno de taller")));
                let r = r.map(|a| format!("{}: {}", limpio(&n), limpio(&a.titular))).map_err(|e| e.to_string());
                let _ = w.upgrade_in_event_loop(move |v| {
                    v.set_ocupado(false);
                    v.invoke_terminado();
                    dice(&v, r.map_err(|e| anyhow::anyhow!(if e == "cancelado" { "Análisis cancelado".into() } else { e })));
                });
            });
            return Ok(None);
        }
        (3, false) => {
            let p = t.abre(&n)?;
            abre(&acciones::informe(&t, &p)?)?;
            None
        }
        (4, true) => {
            v.set_r_uso("".into());
            v.invoke_ir(Vista::Referencia);
            return Ok(None);
        }
        (4, false) => {
            abre(&c.join("referencias.md"))?;
            None
        }
        (5, true) if app.escrita(&t.abre(&n)?) => {
            acciones::aprobar(&t, &n)?;
            Some("Especificación aprobada. Si la cambias, tendrás que aprobarla otra vez.".into())
        }
        (5, _) => {
            abre(&c.join("especificacion.md"))?;
            None
        }
        (6, _) => {
            v.invoke_ir(Vista::Lenguaje);
            return Ok(None);
        }
        (7, true) => {
            acciones::preparar_encargo(&t, &n)?;
            Some("Encargo listo. Abre Claude Code en la carpeta «construccion» y sigue ENCARGO.md.".into())
        }
        (7, false) => {
            abre(&c.join("construccion"))?;
            None
        }
        _ => None,
    };
    app.pinta(v);
    Ok(dicho)
}

fn abrir() -> anyhow::Result<()> {
    let taller = Taller::encuentra()?;
    let v = Ventana::new()?;
    v.set_version(env!("CARGO_PKG_VERSION").into());
    v.set_faltan(Motores::busca(&taller).faltan().join(". ").into());
    v.set_lenguajes(lista(lenguaje::OPCIONES.iter().map(|o| Opcion { nombre: o.nombre.into(), memoria: o.memoria.into(), estado: o.estado.into(), cuando: o.cuando.into() }).collect()));
    let a: Compartida = Rc::new(RefCell::new(App { taller, nombres: vec![], actual: None, cancelar: Arc::default(), vistos: vec![] }));
    a.borrow_mut().carga(&v);
    // El tema es el de Windows; esta variable sirve para probar el otro.
    match std::env::var("TALLER_TEMA").as_deref() {
        Ok("claro") => v.invoke_tema(false),
        Ok("oscuro") => v.invoke_tema(true),
        _ => {}
    }

    // Cada respuesta de la ventana necesita la ventana y el estado; `une` se los da.
    macro_rules! une {
        ($pon:ident, |$v:ident, $a:ident $(, $x:ident)*| $cuerpo:expr) => {{
            let (w, $a) = (v.as_weak(), a.clone());
            v.$pon(move |$($x),*| {
                let $v = w.unwrap();
                $cuerpo
            });
        }};
    }
    une!(on_elegir, |v, a, i| {
        let mut a = a.borrow_mut();
        a.actual = usize::try_from(i).ok().and_then(|i| a.nombres.get(i).cloned());
        a.pinta(&v);
    });
    une!(on_accion, |v, a, numero, principal| {
        v.set_aviso("".into());
        match hace(&v, &a, numero, principal) {
            Ok(None) => {}
            Ok(Some(s)) => dice(&v, Ok(s)),
            Err(e) => dice(&v, Err(e)),
        }
    });
    une!(on_terminado, |v, a| a.borrow_mut().carga(&v));
    une!(on_cancelar, |v, a| {
        a.borrow().cancelar.store(true, Ordering::Relaxed);
        v.set_cancelando(true);
    });
    une!(on_abrir_carpeta, |v, a| {
        let r = a.borrow().actual.as_ref().map_or(Ok(()), |n| a.borrow().taller.carpeta(n).and_then(|c| abre(&c)));
        if let Err(e) = r {
            dice(&v, Err(e));
        }
    });
    une!(on_crear, |v, a, nombre, objetivo, permiso, prueba, origen| {
        let origen = origen.trim().trim_matches('"').to_string();
        let permiso = usize::try_from(permiso).ok().and_then(|i| Permiso::TODOS.get(i).copied()).unwrap_or(Permiso::Ninguno);
        let prueba = if matches!(permiso, Permiso::Libre | Permiso::Escrito) { prueba.to_string() } else { String::new() };
        let n = Nuevo { nombre: nombre.into(), objetivo: objetivo.into(), permiso, prueba, origen: (!origen.is_empty()).then(|| PathBuf::from(&origen)) };
        let taller = a.borrow().taller.clone();
        match acciones::nuevo(&taller, n) {
            Ok(p) => {
                a.borrow_mut().actual = Some(p.nombre);
                a.borrow_mut().carga(&v);
                v.set_n_origen("".into());
                v.invoke_ir(Vista::Proyecto);
            }
            Err(e) => dice(&v, Err(e)),
        }
    });
    let elige = |carpeta: bool| {
        let w = v.as_weak();
        move || {
            let v = w.unwrap();
            let d = rfd::FileDialog::new().set_parent(&v.window().window_handle()).set_title(if carpeta { "Carpeta de partida" } else { "Programa de partida" });
            if let Some(p) = if carpeta { d.pick_folder() } else { d.pick_file() } {
                v.set_n_origen(p.to_string_lossy().as_ref().into());
            }
        }
    };
    v.on_busca_archivo(elige(false));
    v.on_busca_carpeta(elige(true));
    une!(on_clasifica, |v, _a, licencia| {
        let (uso, motivo) = referencias::segun_licencia(&licencia);
        v.set_r_uso(format!("{}. {}.", uso.etiqueta(), motivo).into());
    });
    une!(on_apuntar, |v, a, enlace, licencia, nota| {
        let mut a = a.borrow_mut();
        let Some(n) = a.actual.clone() else { return };
        match acciones::referencia(&a.taller, &n, &enlace, &licencia, &nota) {
            Ok(r) => {
                a.pinta(&v);
                v.invoke_ir(Vista::Proyecto);
                dice(&v, Ok(format!("{}. {}.", r.uso.etiqueta(), r.motivo)));
            }
            Err(e) => dice(&v, Err(e)),
        }
    });
    une!(on_elegir_lenguaje, |v, a, cual, motivo| {
        let mut a = a.borrow_mut();
        let Some(n) = a.actual.clone() else { return };
        match acciones::lenguaje(&a.taller, &n, &cual, &motivo) {
            Ok(e) => {
                a.pinta(&v);
                v.invoke_ir(Vista::Proyecto);
                dice(&v, Ok(format!("Elegido {}.", e.nombre)));
            }
            Err(e) => dice(&v, Err(e)),
        }
    });

    // La especificación se escribe en otro programa: si cambia en el disco, se vuelve a leer.
    let reloj = slint::Timer::default();
    let (w, b) = (v.as_weak(), a.clone());
    reloj.start(slint::TimerMode::Repeated, Duration::from_secs(2), move || {
        let v = w.unwrap();
        let cambio = b.borrow().vigila() != b.borrow().vistos;
        if cambio && !v.get_ocupado() {
            b.borrow_mut().pinta(&v);
        }
    });

    v.run()?;
    // Al salir se paran los motores que siguieran trabajando.
    a.borrow().cancelar.store(true, Ordering::Relaxed);
    Ok(())
}

fn main() {
    if let Err(e) = abrir() {
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Taller").set_description(e.to_string()).show();
        std::process::exit(2);
    }
}
