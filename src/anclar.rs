// Anclar la app a la barra de tareas de Windows.
//
// Windows no deja que un instalador ancle programas por su cuenta: la app, abierta y en primer plano, lo pide con
// TaskbarManager y Windows pregunta a la persona. El instalador abre la app con `--anclar` si se marcó la casilla,
// y en Configuración hay un botón para pedirlo después.
use tauri::AppHandle;

/// Da a este proceso la misma identidad que sus accesos directos, para que Windows sepa que el ícono anclado, la
/// ventana y los avisos son de la misma app. Debe llamarse antes de crear ventanas.
#[cfg(windows)]
pub fn identificar(app_id: &str) {
    use windows::core::HSTRING;
    let r = unsafe { windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(app_id)) };
    if let Err(e) = r {
        eprintln!("[wchat] no se pudo fijar la identidad de la app: {e}"); // aún no hay bitácora
    }
}

#[cfg(not(windows))]
pub fn identificar(_app_id: &str) {}

#[cfg(windows)]
mod barra {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use tauri::{AppHandle, Emitter, Manager};
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD};
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    use windows::UI::Shell::{ITaskbarManagerDesktopAppSupportStatics, TaskbarManager};

    /// Antes de enero de 2026 (KB5074105) Windows exigía una clave de Microsoft para anclar; ahí no se puede pedir.
    fn exige_clave() -> bool {
        let mut valor = 0u32;
        let mut largo = std::mem::size_of::<u32>() as u32;
        let r = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModel\LimitedAccessFeatures\com.microsoft.windows.taskbar.pin"),
                w!("4096B239A7295B635C090E647E867B5707DA6AB6CB78340B01FE4E0C8F4953D4"),
                RRF_RT_REG_DWORD,
                None,
                Some((&mut valor as *mut u32).cast()),
                Some(&mut largo),
            )
        };
        r.is_ok() && valor != 0
    }

    /// Ejecuta en el hilo de la ventana (Windows lo exige para pedir el anclado) y espera la respuesta.
    fn en_principal<T: Send + 'static>(
        app: &AppHandle,
        f: impl FnOnce() -> windows::core::Result<T> + Send + 'static,
    ) -> Result<T, String> {
        let (tx, rx) = mpsc::channel();
        app.run_on_main_thread(move || {
            let _ = tx.send(f());
        })
        .map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())?.map_err(|e| e.message())
    }

    /// anclada, disponible, no-ahora (la ventana no está al frente) o no-disponible. Bloqueante.
    pub fn estado(app: &AppHandle) -> Result<String, String> {
        if exige_clave() || windows::core::factory::<TaskbarManager, ITaskbarManagerDesktopAppSupportStatics>().is_err() {
            return Ok("no-disponible".into());
        }
        let (compatible, permitido, consulta) = en_principal(app, || {
            let b = TaskbarManager::GetDefault()?;
            Ok((b.IsSupported()?, b.IsPinningAllowed()?, b.IsCurrentAppPinnedAsync()?))
        })?;
        let estado = if consulta.join().map_err(|e| e.message())? {
            "anclada"
        } else if !compatible {
            "no-disponible"
        } else if !permitido {
            "no-ahora"
        } else {
            "disponible"
        };
        Ok(estado.into())
    }

    /// Windows pregunta a la persona si quiere anclarla. Devuelve true si quedó anclada. Bloqueante.
    pub fn pedir(app: &AppHandle) -> Result<bool, String> {
        let op = en_principal(app, || TaskbarManager::GetDefault()?.RequestPinCurrentAppAsync())?;
        op.join().map_err(|e| e.message())
    }

    /// La ventana de la app es la activa. No sirve `is_focused`: el foco lo tiene la parte web, que es una ventana
    /// hija, y responde que no aunque esté al frente.
    fn al_frente(app: &AppHandle) -> bool {
        let Some(propia) = app.get_webview_window("main").and_then(|w| w.hwnd().ok()) else { return false };
        let activa = unsafe { GetForegroundWindow() };
        activa == propia
    }

    /// Tras instalar con la casilla marcada: en cuanto la ventana está al frente, pide anclarla una sola vez.
    pub fn al_instalar(app: &AppHandle) {
        let app = app.clone();
        std::thread::spawn(move || {
            let limite = Instant::now() + Duration::from_secs(10 * 60);
            let resultado = loop {
                if Instant::now() > limite {
                    break "no-ahora".to_string();
                }
                std::thread::sleep(Duration::from_millis(1200));
                if !al_frente(&app) {
                    continue;
                }
                match estado(&app) {
                    Ok(e) if e == "no-ahora" => continue,
                    Ok(e) if e == "disponible" => {
                        break match pedir(&app) {
                            Ok(true) => "anclada".into(),
                            Ok(false) => "rechazada".into(),
                            Err(e) => {
                                crate::registro::anotar(format!("barra de tareas: no se pudo pedir el anclado: {e}"));
                                "no-disponible".into()
                            }
                        };
                    }
                    Ok(e) => break e,
                    Err(e) => {
                        crate::registro::anotar(format!("barra de tareas: no se pudo consultar: {e}"));
                        break "no-disponible".into();
                    }
                }
            };
            crate::registro::anotar(format!("barra de tareas tras instalar: {resultado}"));
            let _ = app.emit("anclado", resultado);
        });
    }
}

#[cfg(windows)]
pub use barra::al_instalar;

#[cfg(not(windows))]
pub fn al_instalar(_app: &AppHandle) {}

#[tauri::command]
pub async fn anclado_estado(app: AppHandle) -> Result<String, String> {
    #[cfg(windows)]
    {
        let r = tokio::task::spawn_blocking(move || barra::estado(&app)).await.map_err(|e| e.to_string())?;
        crate::registro::anotar(match &r {
            Ok(e) => format!("barra de tareas: {e}"),
            Err(e) => format!("barra de tareas: no se pudo consultar: {e}"),
        });
        r
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Ok("no-disponible".into())
    }
}

#[tauri::command]
pub async fn anclar_barra(app: AppHandle) -> Result<bool, String> {
    #[cfg(windows)]
    {
        tokio::task::spawn_blocking(move || barra::pedir(&app)).await.map_err(|e| e.to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Err("Solo disponible en Windows".into())
    }
}
