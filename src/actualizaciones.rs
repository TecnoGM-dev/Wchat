// Versiones y actualización automática.
//
// Cada versión nueva se deja (su instalador y un version.json) en una carpeta de este equipo, o en una dirección
// https si se configura así. La app la revisa al abrir y cada 10 minutos; si hay una versión más nueva copia el
// instalador, comprueba su huella SHA-256 y lo deja listo. Se instala sola cuando la ventana está cerrada (la app
// sigue junto al reloj) y no hay llamada, o cuando la persona pulsa "Reiniciar y actualizar"; después se vuelve
// a abrir. Nada sale de este equipo: la carpeta es local.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::perfiles::Perfiles;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Donde se publican las versiones nuevas. Se puede cambiar con la variable WCHAT_ACTUALIZACIONES, que también
/// acepta una dirección https (con su version.json y el instalador al lado).
const FUENTE_POR_DEFECTO: &str = r"C:\Wchat\actualizaciones";
const CADA: Duration = Duration::from_secs(10 * 60);
/// Intentos de instalar la misma versión antes de dejar de hacerlo solo (si el instalador falla, no se repite sin fin).
const INTENTOS: u32 = 2;

#[derive(Deserialize, Clone)]
struct Manifiesto {
    version: String,
    archivo: String,
    sha256: String,
    #[serde(default)]
    notas: String,
}

#[derive(Serialize, Clone)]
pub struct EstadoActualizacion {
    pub actual: String,
    /// al-dia, buscando, descargando, lista, instalando, error, sin-instalar o sin-fuente.
    pub estado: String,
    pub nueva: Option<String>,
    pub notas: String,
    pub detalle: String,
    pub fuente: String,
    pub instalada: bool,
}

pub struct Actualizaciones {
    estado: Mutex<EstadoActualizacion>,
    instalador: Mutex<Option<PathBuf>>,
    automatico: AtomicBool,
    revisando: AtomicBool,
}

impl Actualizaciones {
    pub fn new() -> Self {
        Self {
            estado: Mutex::new(EstadoActualizacion {
                actual: VERSION.into(),
                estado: sin_novedad(&fuente()).into(),
                nueva: None,
                notas: String::new(),
                detalle: String::new(),
                fuente: fuente(),
                instalada: instalada(),
            }),
            instalador: Mutex::new(None),
            automatico: AtomicBool::new(true),
            revisando: AtomicBool::new(false),
        }
    }
}

fn fuente() -> String {
    std::env::var("WCHAT_ACTUALIZACIONES")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| FUENTE_POR_DEFECTO.to_string())
}

/// Sin versión nueva: está al día, o no hay dónde buscar porque la carpeta no existe (así pasa en un equipo que
/// instaló la app desde GitHub).
fn sin_novedad(fuente: &str) -> &'static str {
    if es_web(fuente) || Path::new(fuente).is_dir() { "al-dia" } else { "sin-fuente" }
}

/// Se instaló con el instalador (junto al programa está su desinstalador): solo así se puede actualizar sola.
fn instalada() -> bool {
    cfg!(windows)
        && std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join("uninstall.exe").exists()))
            .unwrap_or(false)
}

fn mas_nueva(nueva: &str, actual: &str) -> bool {
    match (semver::Version::parse(nueva.trim()), semver::Version::parse(actual.trim())) {
        (Ok(n), Ok(a)) => n > a,
        _ => false,
    }
}

fn es_web(f: &str) -> bool {
    f.starts_with("https://") || f.starts_with("http://")
}

fn agente() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(300)))
        .max_redirects(3)
        .build();
    ureq::Agent::new_with_config(config)
}

/// Lee el version.json de la fuente. Ok(None) si todavía no se ha publicado ninguna versión ahí.
fn leer_manifiesto(fuente: &str) -> Result<Option<Manifiesto>, String> {
    let texto = if es_web(fuente) {
        let url = format!("{}/version.json", fuente.trim_end_matches('/'));
        let mut r = agente().get(&url).call().map_err(|e| format!("no se pudo consultar las actualizaciones: {e}"))?;
        r.body_mut()
            .with_config()
            .limit(64 * 1024)
            .read_to_string()
            .map_err(|e| e.to_string())?
    } else {
        match std::fs::read_to_string(Path::new(fuente).join("version.json")) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("no se pudo leer version.json: {e}")),
        }
    };
    // PowerShell suele escribir el archivo con marca BOM al inicio.
    serde_json::from_str(texto.trim_start_matches('\u{feff}'))
        .map(Some)
        .map_err(|e| format!("version.json no es válido: {e}"))
}

fn huella(ruta: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(ruta).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Copia (o descarga) el instalador a la carpeta temporal y comprueba que es exactamente el publicado.
fn preparar(fuente: &str, m: &Manifiesto) -> Result<PathBuf, String> {
    let nombre = Path::new(&m.archivo)
        .file_name()
        .filter(|n| n.to_string_lossy().to_ascii_lowercase().ends_with(".exe"))
        .ok_or("el nombre del instalador no es válido")?
        .to_owned();
    let dir = std::env::temp_dir().join("Wchat-actualizacion");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Solo se guarda el instalador más reciente.
    if let Ok(viejos) = std::fs::read_dir(&dir) {
        for v in viejos.flatten() {
            if v.file_name() != nombre {
                let _ = std::fs::remove_file(v.path());
            }
        }
    }
    let destino = dir.join(&nombre);
    if es_web(fuente) {
        let url = format!("{}/{}", fuente.trim_end_matches('/'), nombre.to_string_lossy());
        let mut r = agente().get(&url).call().map_err(|e| format!("no se pudo descargar la actualización: {e}"))?;
        let mut lector = r.body_mut().with_config().limit(1024 * 1024 * 1024).reader();
        let mut f = std::fs::File::create(&destino).map_err(|e| e.to_string())?;
        std::io::copy(&mut lector, &mut f).map_err(|e| format!("la descarga se cortó: {e}"))?;
    } else {
        std::fs::copy(Path::new(fuente).join(&nombre), &destino)
            .map_err(|e| format!("no se pudo copiar el instalador: {e}"))?;
    }
    if !huella(&destino)?.eq_ignore_ascii_case(m.sha256.trim()) {
        let _ = std::fs::remove_file(&destino);
        return Err("el instalador no coincide con su huella SHA-256 y se descartó".into());
    }
    Ok(destino)
}

/// Cambia el estado y avisa a la interfaz.
fn publicar(app: &AppHandle, cambiar: impl FnOnce(&mut EstadoActualizacion)) {
    let copia = {
        let st = app.state::<Actualizaciones>();
        let mut e = st.estado.lock().unwrap_or_else(|p| p.into_inner());
        cambiar(&mut e);
        e.clone()
    };
    let _ = app.emit("actualizacion", copia);
}

fn ventana_oculta(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .and_then(|w| w.is_visible().ok())
        .map(|visible| !visible)
        .unwrap_or(false)
}

fn llamada_activa(app: &AppHandle) -> bool {
    app.state::<Perfiles>().todos().iter().any(|wa| {
        wa.calls
            .lock()
            .map(|c| c.active.is_some() || c.incoming.is_some())
            .unwrap_or(false)
    })
}

// ---------- intentos de instalación (para no repetir sin fin una que falla) ----------

#[derive(Serialize, Deserialize, Default)]
struct Intento {
    version: String,
    veces: u32,
    cuando: i64,
}

fn ruta_intento(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("actualizacion-intento.json"))
}

fn ahora() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn leer_intento(app: &AppHandle) -> Intento {
    ruta_intento(app)
        .and_then(|r| std::fs::read_to_string(r).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn registrar_intento(app: &AppHandle, version: &str) {
    let mut i = leer_intento(app);
    if i.version != version || ahora() - i.cuando > 24 * 3600 {
        i = Intento { version: version.to_string(), veces: 0, cuando: ahora() };
    }
    i.veces += 1;
    if let (Some(r), Ok(t)) = (ruta_intento(app), serde_json::to_string(&i)) {
        let _ = std::fs::write(r, t);
    }
}

fn puede_intentar(app: &AppHandle, version: &str) -> bool {
    let i = leer_intento(app);
    !(i.version == version && i.veces >= INTENTOS && ahora() - i.cuando < 24 * 3600)
}

// ---------- revisar e instalar ----------

/// Busca una versión nueva y, si la hay, la deja lista (y la instala si conviene). Bloqueante: corre en un hilo.
fn revisar(app: &AppHandle) {
    let st = app.state::<Actualizaciones>();
    if st.revisando.swap(true, Ordering::SeqCst) {
        return;
    }
    revisar_ya(app);
    st.revisando.store(false, Ordering::SeqCst);
}

fn revisar_ya(app: &AppHandle) {
    let st = app.state::<Actualizaciones>();
    let fuente = fuente();
    // Ya hay una lista: solo falta instalarla.
    let lista = st.estado.lock().map(|e| e.estado == "lista").unwrap_or(false);
    if lista && st.instalador.lock().map(|i| i.as_ref().is_some_and(|r| r.exists())).unwrap_or(false) {
        instalar_si_conviene(app);
        return;
    }
    publicar(app, |e| {
        e.estado = "buscando".into();
        e.detalle.clear();
    });
    let m = match leer_manifiesto(&fuente) {
        Ok(Some(m)) => m,
        Ok(None) => {
            publicar(app, |e| {
                e.estado = sin_novedad(&fuente).into();
                e.nueva = None;
            });
            return;
        }
        Err(err) => {
            publicar(app, |e| {
                e.estado = "error".into();
                e.detalle = err;
            });
            return;
        }
    };
    if !mas_nueva(&m.version, VERSION) {
        publicar(app, |e| {
            e.estado = "al-dia".into();
            e.nueva = None;
            e.notas.clear();
        });
        return;
    }
    if !instalada() {
        publicar(app, |e| {
            e.estado = "sin-instalar".into();
            e.nueva = Some(m.version.clone());
            e.notas = m.notas.clone();
        });
        return;
    }
    publicar(app, |e| {
        e.estado = "descargando".into();
        e.nueva = Some(m.version.clone());
        e.notas = m.notas.clone();
    });
    match preparar(&fuente, &m) {
        Ok(ruta) => {
            if let Ok(mut i) = st.instalador.lock() {
                *i = Some(ruta);
            }
            publicar(app, |e| e.estado = "lista".into());
            instalar_si_conviene(app);
        }
        Err(err) => publicar(app, |e| {
            e.estado = "error".into();
            e.detalle = err;
        }),
    }
}

/// Instala sola la versión lista si la ventana está cerrada, no hay llamada y no ha fallado ya.
fn instalar_si_conviene(app: &AppHandle) {
    let st = app.state::<Actualizaciones>();
    if !st.automatico.load(Ordering::Relaxed) || !ventana_oculta(app) || llamada_activa(app) {
        return;
    }
    let nueva = st.estado.lock().ok().and_then(|e| e.nueva.clone()).unwrap_or_default();
    if !puede_intentar(app, &nueva) {
        return;
    }
    if let Err(e) = instalar(app, true) {
        eprintln!("[wchat] no se pudo instalar la actualización: {e}");
    }
}

/// Lanza el instalador en silencio y cierra la app; al terminar se vuelve a abrir (oculta si así estaba).
fn instalar(app: &AppHandle, oculto: bool) -> Result<(), String> {
    let st = app.state::<Actualizaciones>();
    let ruta = st
        .instalador
        .lock()
        .ok()
        .and_then(|i| i.clone())
        .filter(|r| r.exists())
        .ok_or("No hay una actualización lista")?;
    if llamada_activa(app) {
        return Err("Termina la llamada para actualizar".into());
    }
    let nueva = st.estado.lock().ok().and_then(|e| e.nueva.clone()).unwrap_or_default();
    lanzar_instalador(&ruta, oculto)?;
    registrar_intento(app, &nueva);
    publicar(app, |e| e.estado = "instalando".into());
    eprintln!("[wchat] instalando la versión {nueva}");
    crate::fondo::salir(app);
    Ok(())
}

#[cfg(windows)]
fn lanzar_instalador(ruta: &Path, oculto: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const SIN_VENTANA: u32 = 0x0800_0000;
    // Espera a que esta copia termine de cerrarse e instala sin preguntar. El instalador vuelve a abrir la
    // app cuando termina de copiar (/R), con --oculto si estaba junto al reloj; así nunca arranca a medias.
    let linea = format!(
        "/d /c ping -n 4 127.0.0.1 >nul & \"{}\" /S /UPDATE /R{}",
        ruta.display(),
        if oculto { " /ARGS --oculto" } else { "" }
    );
    std::process::Command::new("cmd")
        .raw_arg(linea)
        .creation_flags(SIN_VENTANA)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("no se pudo abrir el instalador: {e}"))
}

#[cfg(not(windows))]
fn lanzar_instalador(_ruta: &Path, _oculto: bool) -> Result<(), String> {
    Err("Las actualizaciones automáticas son para Windows".into())
}

/// Arranque: olvida el intento si ya se instaló y revisa en segundo plano al abrir y cada 10 minutos.
pub fn iniciar(app: &AppHandle) {
    if leer_intento(app).version == VERSION {
        if let Some(r) = ruta_intento(app) {
            let _ = std::fs::remove_file(r);
        }
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(20)).await;
        loop {
            let a = app.clone();
            let _ = tokio::task::spawn_blocking(move || revisar(&a)).await;
            tokio::time::sleep(CADA).await;
        }
    });
}

/// La ventana se acaba de cerrar (sigue junto al reloj): buen momento para instalar si hay versión lista.
pub fn al_ocultar(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // Deja que la ventana termine de ocultarse.
        tokio::time::sleep(Duration::from_secs(2)).await;
        let a = app.clone();
        let _ = tokio::task::spawn_blocking(move || instalar_si_conviene(&a)).await;
    });
}

#[tauri::command]
pub fn actualizacion_estado(st: State<'_, Actualizaciones>) -> EstadoActualizacion {
    st.estado.lock().map(|e| e.clone()).unwrap_or_else(|p| p.into_inner().clone())
}

#[tauri::command]
pub async fn actualizacion_buscar(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || revisar(&app)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn actualizacion_instalar(app: AppHandle) -> Result<(), String> {
    instalar(&app, false)
}

#[tauri::command]
pub fn set_actualizar_auto(st: State<'_, Actualizaciones>, on: bool) {
    st.automatico.store(on, Ordering::Relaxed);
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn compara_versiones() {
        assert!(mas_nueva("1.0.1", "1.0.0"));
        assert!(mas_nueva("1.10.0", "1.9.3"));
        assert!(!mas_nueva("1.0.0", "1.0.0"));
        assert!(!mas_nueva("0.9.9", "1.0.0"));
        assert!(!mas_nueva("basura", "1.0.0"));
    }

    #[test]
    fn lee_la_carpeta_y_comprueba_la_huella() {
        let dir = std::env::temp_dir().join(format!("wa-actualizaciones-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fuente = dir.to_string_lossy().to_string();
        assert!(leer_manifiesto(&fuente).unwrap().is_none(), "sin version.json no hay nada publicado");
        assert_eq!(sin_novedad(&fuente), "al-dia");
        assert_eq!(sin_novedad("https://ejemplo.com"), "al-dia");
        assert_eq!(sin_novedad(&format!("{fuente}-no-existe")), "sin-fuente");

        std::fs::write(dir.join("Wchat_9.9.9_x64-setup.exe"), b"instalador de prueba").unwrap();
        let sha = huella(&dir.join("Wchat_9.9.9_x64-setup.exe")).unwrap();
        let json = format!(
            "\u{feff}{{\"version\":\"9.9.9\",\"archivo\":\"Wchat_9.9.9_x64-setup.exe\",\"sha256\":\"{}\",\"notas\":\"x\"}}",
            sha.to_uppercase()
        );
        std::fs::write(dir.join("version.json"), json).unwrap();
        let m = leer_manifiesto(&fuente).unwrap().unwrap();
        assert_eq!(m.version, "9.9.9");
        let listo = preparar(&fuente, &m).unwrap();
        assert_eq!(std::fs::read(&listo).unwrap(), b"instalador de prueba");

        let mut malo = m.clone();
        malo.sha256 = "00".repeat(32);
        assert!(preparar(&fuente, &malo).is_err(), "una huella distinta se rechaza");
        let mut fuera = m;
        fuera.archivo = "..\\..\\otro.txt".into();
        assert!(preparar(&fuente, &fuera).is_err(), "solo instaladores .exe de la misma carpeta");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
