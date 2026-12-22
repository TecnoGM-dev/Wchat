// Segundo plano: con la ventana cerrada la app sigue conectada (ícono junto al reloj) para que el teléfono y
// esta copia estén siempre sincronizados; una sola copia abierta a la vez; arranque con Windows si se pide.
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_notification::NotificationExt;

use crate::perfiles::Perfiles;

pub fn mostrar_ventana(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Escribe ya lo pendiente de todas las cuentas (preferencias, palomitas, reacciones).
pub fn guardar_todo(app: &AppHandle) {
    for wa in app.state::<Perfiles>().todos() {
        wa.prefs.guardar_ya();
        wa.extras.guardar_ya();
    }
}

pub fn salir(app: &AppHandle) {
    guardar_todo(app);
    app.exit(0);
}

/// Hay ícono junto al reloj (solo entonces se puede cerrar la ventana sin salir).
static BANDEJA: AtomicBool = AtomicBool::new(false);

pub fn crear_bandeja(app: &AppHandle) -> tauri::Result<()> {
    // Fuera de Windows el ícono depende de bibliotecas del sistema que pueden faltar.
    if !cfg!(windows) {
        return Ok(());
    }
    let abrir = MenuItem::with_id(app, "abrir", "Abrir Wchat", true, None::<&str>)?;
    let cerrar = MenuItem::with_id(app, "salir", "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&abrir, &cerrar])?;
    let mut b = TrayIconBuilder::with_id("principal")
        .tooltip("Wchat")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "abrir" => mostrar_ventana(app),
            "salir" => salir(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                mostrar_ventana(tray.app_handle());
            }
        });
    if let Some(icono) = app.default_window_icon() {
        b = b.icon(icono.clone());
    }
    b.build(app)?;
    BANDEJA.store(true, Ordering::SeqCst);
    Ok(())
}

static AVISADO: AtomicBool = AtomicBool::new(false);

/// Al cerrar la ventana: si está activo el segundo plano, solo se oculta y sigue sincronizando.
/// Devuelve true si la ventana debe quedarse abierta (oculta).
pub fn al_cerrar(app: &AppHandle) -> bool {
    if !BANDEJA.load(Ordering::SeqCst) || !app.state::<Perfiles>().segundo_plano.load(Ordering::Relaxed) {
        guardar_todo(app);
        return false;
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
    crate::calls::al_ocultar(app);
    // Con la ventana cerrada se puede instalar una versión nueva sin interrumpir.
    crate::actualizaciones::al_ocultar(app);
    if !AVISADO.swap(true, Ordering::SeqCst) {
        let _ = app
            .notification()
            .builder()
            .title("Wchat sigue sincronizando")
            .body("La ventana se cerró, pero los mensajes siguen llegando. Para salir usa el ícono junto al reloj.")
            .show();
    }
    true
}

#[tauri::command]
pub fn set_segundo_plano(state: State<'_, Perfiles>, on: bool) {
    state.segundo_plano.store(on, Ordering::Relaxed);
}

#[tauri::command]
pub fn salir_app(app: AppHandle) {
    salir(&app);
}

// ---------- una sola copia abierta ----------

/// Carpeta de datos de la app, la misma que usa Tauri (se calcula antes de iniciar la app).
pub fn carpeta_datos(identificador: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    base.map(|b| b.join(identificador))
}

pub struct Instancia {
    _candado: std::fs::File,
    oyente: Option<TcpListener>,
}

#[cfg(windows)]
fn abrir_candado(ruta: &Path) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    // Sin compartir: mientras esta copia esté abierta, ninguna otra puede abrir el archivo.
    std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).share_mode(0).open(ruta).ok()
}

#[cfg(not(windows))]
fn abrir_candado(ruta: &Path) -> Option<std::fs::File> {
    std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(ruta).ok()
}

/// Pide a la copia que ya está abierta que muestre su ventana. Devuelve true si respondió.
fn avisar_a_la_otra(puerto: &Path) -> bool {
    let Ok(t) = std::fs::read_to_string(puerto) else { return false };
    let Ok(p) = t.trim().parse::<u16>() else { return false };
    let dir = SocketAddr::from((Ipv4Addr::LOCALHOST, p));
    let Ok(mut s) = TcpStream::connect_timeout(&dir, Duration::from_millis(600)) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_millis(1500)));
    if s.write_all(b"mostrar\n").is_err() {
        return false;
    }
    let mut r = String::new();
    BufReader::new(s).read_line(&mut r).is_ok() && r.trim() == "ok"
}

/// Si ya hay una copia abierta, le pide que se muestre y devuelve None: esta debe terminar.
pub fn reclamar(dir: &Path) -> Option<Instancia> {
    let _ = std::fs::create_dir_all(dir);
    let puerto = dir.join("instancia.puerto");
    let Some(candado) = abrir_candado(&dir.join("instancia.candado")) else {
        // Otra copia la tiene; puede estar arrancando: se le avisa unas cuantas veces.
        for _ in 0..20 {
            if avisar_a_la_otra(&puerto) {
                break;
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        return None;
    };
    // Donde no hay candado exclusivo (Linux), la otra copia se reconoce porque contesta.
    #[cfg(not(windows))]
    if avisar_a_la_otra(&puerto) {
        return None;
    }
    let oyente = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok();
    if let Some(o) = &oyente {
        if let Ok(a) = o.local_addr() {
            let _ = std::fs::write(&puerto, a.port().to_string());
        }
    }
    Some(Instancia { _candado: candado, oyente })
}

static APP: OnceLock<AppHandle> = OnceLock::new();
static MOSTRAR_PENDIENTE: AtomicBool = AtomicBool::new(false);

/// Atiende a las copias que se abran después: muestran esta ventana en lugar de abrir otra. Arranca antes
/// que la app, para contestar desde el primer momento aunque la ventana todavía se esté creando.
pub fn escuchar(instancia: Instancia) {
    let Instancia { _candado, oyente } = instancia;
    std::thread::spawn(move || {
        let _candado = _candado;
        let Some(oyente) = oyente else { return };
        for c in oyente.incoming().flatten() {
            let _ = c.set_read_timeout(Some(Duration::from_millis(1500)));
            let mut linea = String::new();
            if BufReader::new(&c).read_line(&mut linea).is_ok() && linea.trim() == "mostrar" {
                let _ = (&c).write_all(b"ok\n");
                match APP.get() {
                    Some(app) => mostrar_ventana(app),
                    None => MOSTRAR_PENDIENTE.store(true, Ordering::SeqCst),
                }
            }
        }
    });
}

/// La app ya tiene ventana: si mientras arrancaba otra copia pidió verla, se muestra.
pub fn listo(app: &AppHandle) {
    let _ = APP.set(app.clone());
    if MOSTRAR_PENDIENTE.swap(false, Ordering::SeqCst) {
        mostrar_ventana(app);
    }
}

// ---------- abrir con Windows ----------

#[cfg(windows)]
const CLAVE_RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const VALOR_RUN: &str = "Wchat";

#[cfg(windows)]
fn reg(args: &[&str]) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("reg")
        .args(args)
        .creation_flags(0x0800_0000)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[tauri::command]
pub fn get_inicio_windows() -> bool {
    #[cfg(windows)]
    {
        reg(&["query", CLAVE_RUN, "/v", VALOR_RUN])
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Abre la app (oculta, junto al reloj) al iniciar sesión en Windows.
#[tauri::command]
pub fn set_inicio_windows(on: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let ok = if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let dato = format!("\"{}\" --oculto", exe.display());
            reg(&["add", CLAVE_RUN, "/v", VALOR_RUN, "/t", "REG_SZ", "/d", &dato, "/f"])
        } else {
            reg(&["delete", CLAVE_RUN, "/v", VALOR_RUN, "/f"])
        };
        if ok {
            Ok(())
        } else {
            Err("No se pudo cambiar el inicio con Windows".into())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = on;
        Err("Solo disponible en Windows".into())
    }
}
