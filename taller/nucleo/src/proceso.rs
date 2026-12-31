//! Lanza un motor aparte, sin ventana y sin entrada, con límite de tiempo y de tamaño. Al parar
//! (por límite, por cancelación o porque taller se cierra) terminan también los procesos que abrió.

use std::ffi::OsString;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use anyhow::{Context, bail};

#[derive(Clone, Copy)]
pub struct Limites {
    pub tiempo: Duration,
    pub salida: usize,
}

#[derive(Debug)]
pub struct Salida {
    pub codigo: Option<i32>,
    pub texto: Vec<u8>,
    pub errores: String,
}

/// Cuánto se guarda de los mensajes del motor: el final, que es donde dice qué falló.
const COLA: usize = 64 * 1024;

/// En `entorno`, un valor vacío quita la variable. `linea` recibe de vez en cuando la última línea
/// que el motor escribió como mensaje, para enseñar el avance.
pub fn corre(programa: &Path, args: &[OsString], entorno: &[(&str, OsString)], lim: Limites, cancelar: &AtomicBool, linea: &dyn Fn(&str)) -> anyhow::Result<Salida> {
    let mut orden = Command::new(programa);
    orden.args(args).current_dir(std::env::temp_dir()).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for (k, v) in entorno {
        if v.is_empty() { orden.env_remove(k) } else { orden.env(k, v) };
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        orden.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
    }
    let mut hijo = orden.spawn().with_context(|| format!("no se pudo abrir {}", crate::texto::ruta(programa)))?;
    let grupo = grupo::Grupo::con(&hijo);

    let pasado = Arc::new(AtomicBool::new(false));
    let (mut de, lleno) = (hijo.stdout.take().context("sin salida")?, pasado.clone());
    let fuera = std::thread::spawn(move || {
        let (mut todo, mut trozo) = (Vec::new(), [0u8; 64 * 1024]);
        while let Ok(n @ 1..) = de.read(&mut trozo) {
            let cabe = n.min(lim.salida - todo.len());
            todo.extend_from_slice(&trozo[..cabe]);
            if cabe < n {
                lleno.store(true, Ordering::Relaxed);
                break;
            }
        }
        todo
    });
    let cola = Arc::new(Mutex::new(Vec::new()));
    let (mut de, guarda) = (hijo.stderr.take().context("sin salida de errores")?, cola.clone());
    let mensajes = std::thread::spawn(move || {
        let mut trozo = [0u8; 16 * 1024];
        while let Ok(n @ 1..) = de.read(&mut trozo) {
            let mut c = guarda.lock().unwrap_or_else(PoisonError::into_inner);
            c.extend_from_slice(&trozo[..n]);
            let sobra = c.len().saturating_sub(COLA);
            c.drain(..sobra);
        }
    });

    let inicio = Instant::now();
    let mut avisado = inicio;
    let fin = loop {
        if let Some(estado) = hijo.try_wait()? {
            break Ok(estado.code());
        }
        if cancelar.load(Ordering::Relaxed) {
            break Err("cancelado".to_string());
        }
        if pasado.load(Ordering::Relaxed) {
            break Err(format!("la respuesta pasa de {} MB; prueba con una parte del proyecto", lim.salida / 1024 / 1024));
        }
        if inicio.elapsed() > lim.tiempo {
            break Err(format!("el motor no terminó en {} segundos y se detuvo", lim.tiempo.as_secs()));
        }
        if avisado.elapsed() > Duration::from_millis(400) {
            avisado = Instant::now();
            let c = cola.lock().unwrap_or_else(PoisonError::into_inner).clone();
            if let Some(l) = c.rsplit(|b| *b == b'\n').nth(1) {
                linea(&String::from_utf8_lossy(l));
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    if fin.is_err() {
        let _ = hijo.kill();
        let _ = hijo.wait();
    }
    // Cerrar el grupo termina lo que el motor dejara abierto; si no, las lecturas no acabarían.
    drop(grupo);
    let texto = fuera.join().unwrap_or_default();
    let _ = mensajes.join();
    let errores = String::from_utf8_lossy(&cola.lock().unwrap_or_else(PoisonError::into_inner)).into_owned();
    match fin {
        Ok(_) if pasado.load(Ordering::Relaxed) => bail!("la respuesta pasa de {} MB; prueba con una parte del proyecto", lim.salida / 1024 / 1024),
        Ok(codigo) => Ok(Salida { codigo, texto, errores }),
        Err(motivo) => bail!(motivo),
    }
}

#[cfg(windows)]
mod grupo {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
    };

    pub struct Grupo(HANDLE);

    impl Grupo {
        pub fn con(hijo: &std::process::Child) -> Option<Self> {
            // SAFETY: las estructuras viven durante la llamada, los tamaños son los suyos y el
            // identificador del proceso es válido mientras exista `hijo`.
            unsafe {
                let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if h.is_null() {
                    return None;
                }
                let grupo = Grupo(h);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let bien = SetInformationJobObject(h, JobObjectExtendedLimitInformation, (&raw const info).cast(), size_of_val(&info) as u32) != 0
                    && AssignProcessToJobObject(h, hijo.as_raw_handle()) != 0;
                bien.then_some(grupo)
            }
        }
    }

    impl Drop for Grupo {
        fn drop(&mut self) {
            // SAFETY: el identificador es nuestro y solo se cierra aquí.
            unsafe { CloseHandle(self.0) };
        }
    }
}

#[cfg(not(windows))]
mod grupo {
    pub struct Grupo;
    impl Grupo {
        pub fn con(_: &std::process::Child) -> Option<Self> {
            None
        }
    }
}

#[cfg(all(test, windows))]
mod pruebas {
    use super::*;

    fn ps(guion: &str, seg: u64, tope: usize, cancelar: &AtomicBool) -> anyhow::Result<Salida> {
        let powershell = Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
        let args: Vec<OsString> = ["-NoProfile", "-NonInteractive", "-Command", guion].map(Into::into).to_vec();
        corre(powershell, &args, &[], Limites { tiempo: Duration::from_secs(seg), salida: tope }, cancelar, &|_| {})
    }

    #[test]
    fn devuelve_la_salida_los_errores_y_el_codigo() {
        let r = ps("[Console]::Out.Write('hola'); [Console]::Error.Write('mal'); exit 3", 60, 1000, &AtomicBool::new(false)).unwrap();
        assert_eq!((r.codigo, r.texto.as_slice(), r.errores.as_str()), (Some(3), b"hola".as_slice(), "mal"));
    }

    #[test]
    fn se_para_por_tiempo_aunque_quede_un_proceso_hijo() {
        let t = Instant::now();
        // El hijo hereda la salida: si no se cerrara, la lectura esperaría 40 segundos.
        let e = ps("Start-Process -NoNewWindow ping.exe -ArgumentList '-n','40','127.0.0.1'; Start-Sleep 40", 4, 1 << 20, &AtomicBool::new(false)).unwrap_err();
        assert!(e.to_string().contains("no terminó en 4 segundos"), "{e}");
        assert!(t.elapsed().as_secs() < 15, "tardó {:?}", t.elapsed());
    }

    #[test]
    fn se_para_si_responde_demasiado() {
        let e = ps("while($true){ [Console]::Out.Write('x' * 10000) }", 60, 2 << 20, &AtomicBool::new(false)).unwrap_err();
        assert!(e.to_string().contains("pasa de 2 MB"), "{e}");
    }

    #[test]
    fn de_los_mensajes_se_guarda_el_final_y_se_ve_el_avance() {
        let visto = std::cell::RefCell::new(vec![]);
        let powershell = Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
        let guion = "[Console]::Error.WriteLine('uno'); Start-Sleep 2; [Console]::Error.Write(('x' * 200000) + 'final')";
        let args: Vec<OsString> = ["-NoProfile", "-NonInteractive", "-Command", guion].map(Into::into).to_vec();
        let r = corre(powershell, &args, &[], Limites { tiempo: Duration::from_secs(60), salida: 10 }, &AtomicBool::new(false), &|l| visto.borrow_mut().push(l.trim().to_string())).unwrap();
        assert!(r.errores.len() == COLA && r.errores.ends_with("final"));
        assert!(visto.borrow().iter().any(|l| l == "uno"), "{:?}", visto.borrow());
    }

    #[test]
    fn se_puede_cancelar() {
        let e = ps("Start-Sleep 40", 60, 1000, &AtomicBool::new(true)).unwrap_err();
        assert_eq!(e.to_string(), "cancelado");
    }

    #[test]
    fn avisa_si_el_motor_no_existe() {
        let e = corre(Path::new(r"C:\no-existe\motor.exe"), &[], &[], Limites { tiempo: Duration::from_secs(1), salida: 10 }, &AtomicBool::new(false), &|_| {}).unwrap_err();
        assert!(e.to_string().contains("no se pudo abrir"), "{e}");
    }
}
