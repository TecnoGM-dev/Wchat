// Varias cuentas a la vez, como los contenedores de un navegador. Cada perfil tiene su
// propia conexión, chats, búsqueda, nombres y llamadas, en su propia carpeta. Todos siguen
// sincronizando en segundo plano aunque no se vean; cambiar de perfil solo cambia la vista.
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use whatsapp_rust::prelude::Client;

use crate::calls::CallState;
use crate::extras::ExtrasStore;
use crate::prefs::PrefsStore;
use crate::search::Search;
use crate::store::Store;
use crate::voice::Recording;
use crate::Snapshot;

/// Archivo de la sesión del perfil principal (dentro de la carpeta base de la app).
pub const SESION_PRINCIPAL: &str = "session.db";
/// Identificador del perfil principal: usa la carpeta base, como antes de existir los perfiles.
pub const PRINCIPAL: &str = "principal";

const COLORES: [&str; 8] = [
    "#00a884", "#3b82f6", "#8b5cf6", "#f5a623", "#e5484d", "#ec4899", "#14b8a6", "#64748b",
];

/// Una cuenta abierta en esta sesión.
pub struct WaState {
    pub id: String,
    pub nombre: Mutex<String>,
    /// Carpeta de datos de esta cuenta.
    pub dir: PathBuf,
    /// Archivo de la sesión dentro de `dir` (cambia cada vez que se cierra sesión).
    pub sesion: Mutex<String>,
    pub client: Mutex<Option<Arc<Client>>>,
    pub snapshot: Mutex<Snapshot>,
    /// Conversación abierta en la interfaz (no se avisa de sus mensajes mientras la ventana esté enfocada).
    pub active_chat: Mutex<Option<String>>,
    pub store: Arc<Store>,
    pub search: Arc<Search>,
    pub calls: Mutex<CallState>,
    /// Registro de llamadas (las de aquí y las del teléfono).
    pub registro: crate::calls::Registro,
    pub prefs: Arc<PrefsStore>,
    /// Palomitas, reacciones, mensajes eliminados y editados.
    pub extras: Arc<ExtrasStore>,
    /// Stickers favoritos (sincronizados con el teléfono) y recientes quitados.
    pub stickers: crate::stickers::Stickers,
    /// Respuestas rápidas de la cuenta de empresa (sincronizadas con el teléfono).
    pub rapidos: crate::rapidos::RapidosCuenta,
    /// Mensajes recibidos que falta marcar como leídos, por conversación: (id, autor).
    pub por_leer: Mutex<HashMap<String, Vec<(String, String)>>>,
    /// Recibos de grupo por mensaje: (grupo, quiénes lo recibieron, quiénes lo vieron).
    pub recibos: Mutex<HashMap<String, (String, HashSet<String>, HashSet<String>)>>,
    /// Integrantes de cada grupo, para saber cuándo lo recibieron o vieron todos.
    pub tam_grupos: Mutex<HashMap<String, usize>>,
    pub voice: Mutex<Option<Recording>>,
    /// Se pidió cerrar sesión (o el teléfono la desvinculó): la sesión empieza de cero y vuelve el código QR.
    pub reiniciar: AtomicBool,
    /// Se pidió eliminar el perfil: se desvincula, se cierra y se borra su carpeta.
    pub eliminado: AtomicBool,
    /// Se está completando la relación número ↔ identificador nuevo (y si hay que repetirlo al terminar).
    pub completando: AtomicBool,
    pub pendiente: AtomicBool,
    /// Ya hay un repaso de la cuenta en marcha (o se agotaron sus intentos): ver `repasar_cuenta`.
    pub repasando: AtomicBool,
}

impl WaState {
    fn abrir(id: &str, nombre: &str, dir: PathBuf, sesion: &str) -> Result<Arc<WaState>, String> {
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("no se pudo crear la carpeta de «{nombre}»: {e}"))?;
        let store = Store::open(dir.clone())
            .map_err(|e| format!("no se pudo abrir los mensajes de «{nombre}»: {e}"))?;
        let search = Search::open(&dir.join("search-index"))
            .map_err(|e| format!("no se pudo abrir la búsqueda de «{nombre}»: {e}"))?;
        // Si el índice está vacío (primera vez o borrado), se reconstruye desde los JSON.
        if search.num_docs() == 0 {
            let all = store.all_messages();
            if !all.is_empty() {
                let _ = search.add_many(&all);
            }
        }
        let prefs = PrefsStore::open(&dir);
        let extras = ExtrasStore::open(&dir);
        let stickers = crate::stickers::Stickers::open(&dir);
        let rapidos = crate::rapidos::RapidosCuenta::open(&dir);
        Ok(Arc::new(WaState {
            id: id.to_string(),
            nombre: Mutex::new(nombre.to_string()),
            dir,
            sesion: Mutex::new(sesion.to_string()),
            client: Mutex::new(None),
            snapshot: Mutex::new(Snapshot {
                state: "starting".into(),
                detail: "Iniciando…".into(),
                ..Default::default()
            }),
            active_chat: Mutex::new(None),
            store: Arc::new(store),
            search: Arc::new(search),
            calls: Mutex::new(CallState::default()),
            registro: Default::default(),
            prefs: Arc::new(prefs),
            extras: Arc::new(extras),
            stickers,
            rapidos,
            por_leer: Mutex::new(HashMap::new()),
            recibos: Mutex::new(HashMap::new()),
            tam_grupos: Mutex::new(HashMap::new()),
            voice: Mutex::new(None),
            reiniciar: AtomicBool::new(false),
            eliminado: AtomicBool::new(false),
            completando: AtomicBool::new(false),
            pendiente: AtomicBool::new(false),
            repasando: AtomicBool::new(false),
        }))
    }

    pub fn sesion_archivo(&self) -> String {
        self.sesion.lock().map(|s| s.clone()).unwrap_or_else(|_| SESION_PRINCIPAL.into())
    }

    pub fn cambiar_sesion(&self, archivo: &str) {
        if let Ok(mut s) = self.sesion.lock() {
            *s = archivo.to_string();
        }
    }

    pub fn nombre_cuenta(&self) -> String {
        self.nombre.lock().map(|n| n.clone()).unwrap_or_default()
    }

    /// Cliente de la conexión mientras la cuenta está abierta (vinculándose o conectada).
    pub fn cliente(&self) -> Option<Arc<Client>> {
        self.client.lock().ok().and_then(|c| c.clone())
    }

    pub fn estado(&self) -> String {
        self.snapshot.lock().map(|s| s.state.clone()).unwrap_or_default()
    }
}

/// Un perfil tal como se guarda en perfiles.json.
#[derive(Serialize, Deserialize, Clone)]
pub struct PerfilInfo {
    pub id: String,
    pub nombre: String,
    /// Carpeta relativa a la de datos de la app; vacía para el perfil principal.
    #[serde(default)]
    pub carpeta: String,
    #[serde(default)]
    pub color: String,
    /// Archivo de la sesión dentro de la carpeta del perfil.
    #[serde(default = "sesion_principal")]
    pub sesion: String,
}

fn sesion_principal() -> String {
    SESION_PRINCIPAL.into()
}

#[derive(Serialize, Deserialize)]
struct Archivo {
    activo: String,
    perfiles: Vec<PerfilInfo>,
}

/// Un perfil tal como lo ve la interfaz, con su estado de conexión.
#[derive(Serialize, Clone)]
pub struct PerfilVista {
    pub id: String,
    pub nombre: String,
    pub color: String,
    /// starting | pairing | connected | syncing | stopped | error | logged_out
    pub estado: String,
    pub principal: bool,
}

#[derive(Serialize, Clone)]
pub struct ListaPerfiles {
    pub activo: String,
    pub perfiles: Vec<PerfilVista>,
}

/// Todas las cuentas de la app, con cuál se está viendo.
pub struct Perfiles {
    base: PathBuf,
    lista: Mutex<Vec<PerfilInfo>>,
    mapa: Mutex<HashMap<String, Arc<WaState>>>,
    activo: Mutex<String>,
    /// La ventana de la app tiene el foco.
    pub focused: AtomicBool,
    /// Avisos de mensajes y llamadas activados (interruptor de Configuración).
    pub avisos: AtomicBool,
    /// Al cerrar la ventana la app sigue conectada junto al reloj.
    pub segundo_plano: AtomicBool,
}

impl Perfiles {
    /// Abre los perfiles guardados (o crea el principal la primera vez).
    pub fn cargar(base: &Path) -> Result<Perfiles, String> {
        std::fs::create_dir_all(base).map_err(|e| e.to_string())?;
        let mut archivo: Archivo = std::fs::read_to_string(base.join("perfiles.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Archivo { activo: PRINCIPAL.into(), perfiles: Vec::new() });
        if !archivo.perfiles.iter().any(|p| p.id == PRINCIPAL) {
            archivo.perfiles.insert(
                0,
                PerfilInfo {
                    id: PRINCIPAL.into(),
                    nombre: "Principal".into(),
                    carpeta: String::new(),
                    color: COLORES[0].into(),
                    sesion: SESION_PRINCIPAL.into(),
                },
            );
        }
        let mut mapa = HashMap::new();
        for p in &archivo.perfiles {
            let dir = if p.carpeta.is_empty() { base.to_path_buf() } else { base.join(&p.carpeta) };
            mapa.insert(p.id.clone(), WaState::abrir(&p.id, &p.nombre, dir, &p.sesion)?);
        }
        let activo = if mapa.contains_key(&archivo.activo) {
            archivo.activo.clone()
        } else {
            PRINCIPAL.into()
        };
        let gestor = Perfiles {
            base: base.to_path_buf(),
            lista: Mutex::new(archivo.perfiles),
            mapa: Mutex::new(mapa),
            activo: Mutex::new(activo),
            focused: AtomicBool::new(true),
            avisos: AtomicBool::new(true),
            segundo_plano: AtomicBool::new(true),
        };
        gestor.guardar();
        Ok(gestor)
    }

    fn guardar(&self) {
        let archivo = Archivo { activo: self.activo_id(), perfiles: self.lista() };
        if let Ok(texto) = serde_json::to_string_pretty(&archivo) {
            let _ = std::fs::write(self.base.join("perfiles.json"), texto);
        }
    }

    pub fn lista(&self) -> Vec<PerfilInfo> {
        self.lista.lock().map(|l| l.clone()).unwrap_or_default()
    }

    pub fn cantidad(&self) -> usize {
        self.lista.lock().map(|l| l.len()).unwrap_or(0)
    }

    pub fn activo_id(&self) -> String {
        self.activo.lock().map(|a| a.clone()).unwrap_or_else(|_| PRINCIPAL.into())
    }

    /// Una cuenta por su identificador.
    pub fn cuenta(&self, id: &str) -> Result<Arc<WaState>, String> {
        self.mapa
            .lock()
            .ok()
            .and_then(|m| m.get(id).cloned())
            .ok_or_else(|| "Esa cuenta no está disponible".to_string())
    }

    /// Todas las cuentas abiertas, en el orden de la lista.
    pub fn todos(&self) -> Vec<Arc<WaState>> {
        let orden = self.lista();
        let Ok(mapa) = self.mapa.lock() else { return Vec::new() };
        orden.iter().filter_map(|p| mapa.get(&p.id).cloned()).collect()
    }

    /// Lista para la interfaz, con el estado de conexión de cada perfil.
    pub fn vista(&self) -> ListaPerfiles {
        let perfiles = self
            .lista()
            .into_iter()
            .map(|p| {
                let estado = self.cuenta(&p.id).map(|w| w.estado()).unwrap_or_else(|_| "error".into());
                PerfilVista {
                    principal: p.id == PRINCIPAL,
                    id: p.id,
                    nombre: p.nombre,
                    color: p.color,
                    estado,
                }
            })
            .collect();
        ListaPerfiles { activo: self.activo_id(), perfiles }
    }

    pub fn set_activo(&self, id: &str) -> Result<(), String> {
        self.cuenta(id)?;
        if let Ok(mut a) = self.activo.lock() {
            *a = id.to_string();
        }
        self.guardar();
        Ok(())
    }

    /// Crea un perfil nuevo, con su propia carpeta, y lo deja como activo.
    pub fn crear(&self, nombre: &str) -> Result<Arc<WaState>, String> {
        let nombre = nombre.trim();
        if nombre.is_empty() {
            return Err("Escribe un nombre para el perfil".into());
        }
        let id = format!(
            "p{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        );
        let carpeta = format!("profiles/{id}");
        let color = COLORES[self.cantidad() % COLORES.len()].to_string();
        let wa = WaState::abrir(&id, nombre, self.base.join(&carpeta), SESION_PRINCIPAL)?;
        if let Ok(mut lista) = self.lista.lock() {
            lista.push(PerfilInfo {
                id: id.clone(),
                nombre: nombre.to_string(),
                carpeta,
                color,
                sesion: SESION_PRINCIPAL.into(),
            });
        }
        if let Ok(mut m) = self.mapa.lock() {
            m.insert(id.clone(), wa.clone());
        }
        if let Ok(mut a) = self.activo.lock() {
            *a = id;
        }
        self.guardar();
        Ok(wa)
    }

    pub fn renombrar(&self, id: &str, nombre: &str) -> Result<(), String> {
        let nombre = nombre.trim();
        if nombre.is_empty() {
            return Err("El nombre no puede estar vacío".into());
        }
        let wa = self.cuenta(id)?;
        {
            let mut lista = self.lista.lock().map_err(|_| "estado bloqueado".to_string())?;
            let p = lista
                .iter_mut()
                .find(|p| p.id == id)
                .ok_or_else(|| "Esa cuenta no existe".to_string())?;
            p.nombre = nombre.to_string();
        }
        if let Ok(mut n) = wa.nombre.lock() {
            *n = nombre.to_string();
        }
        self.guardar();
        Ok(())
    }

    /// Guarda el archivo de sesión nuevo de un perfil (al cerrar sesión).
    pub fn set_sesion(&self, id: &str, archivo: &str) {
        if let Ok(mut lista) = self.lista.lock() {
            if let Some(p) = lista.iter_mut().find(|p| p.id == id) {
                p.sesion = archivo.to_string();
            }
        }
        self.guardar();
    }

    /// Quita un perfil de la lista. Su conexión se cierra y su carpeta se borra al terminar.
    pub fn eliminar(&self, id: &str) -> Result<Arc<WaState>, String> {
        if id == PRINCIPAL {
            return Err("La cuenta principal no se puede eliminar".into());
        }
        let wa = self.cuenta(id)?;
        wa.eliminado.store(true, Ordering::SeqCst);
        if let Ok(mut lista) = self.lista.lock() {
            lista.retain(|p| p.id != id);
        }
        if let Ok(mut m) = self.mapa.lock() {
            m.remove(id);
        }
        if let Ok(mut a) = self.activo.lock() {
            if a.as_str() == id {
                *a = PRINCIPAL.into();
            }
        }
        self.guardar();
        Ok(wa)
    }
}
