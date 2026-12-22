//! Respuestas rápidas de una cuenta de empresa. Llegan del teléfono con la sincronización de estado
//! (colección «regular», índice `["quick_reply", id]`) y se guardan en la carpeta de la cuenta. Desde aquí también
//! se crean, editan y borran: el cambio viaja al teléfono.
//!
//! Son aparte de los mensajes rápidos de la interfaz, que se guardan solo en este equipo y sirven para todas las
//! cuentas.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::Client;

use crate::perfiles::{Perfiles, WaState};

/// Largo máximo del atajo (el que se escribe después de «/»).
const ATAJO_MAX: usize = 30;

#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
pub struct Rapido {
    pub id: String,
    /// Sin la «/» del principio.
    pub atajo: String,
    pub texto: String,
    /// Palabras extra con las que también se encuentra (las pone el teléfono).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palabras: Vec<String>,
    /// Veces que se ha usado (lo lleva el teléfono; aquí solo se conserva).
    #[serde(default)]
    pub usos: i32,
}

#[derive(Serialize, Deserialize, Default)]
struct Datos {
    /// Por id: hora (ms) del último cambio y la respuesta vigente, o `None` si se borró. Lo borrado se recuerda
    /// para que un cambio anterior que llegue tarde no la reviva.
    #[serde(default)]
    lista: HashMap<String, (i64, Option<Rapido>)>,
    /// Lo que respondió el servidor al preguntar si la cuenta es de empresa.
    #[serde(default)]
    negocio: Option<bool>,
}

pub struct RapidosCuenta {
    path: PathBuf,
    datos: Mutex<Datos>,
}

/// Atajo como se guarda en la cuenta: sin «/», sin espacios y de largo razonable.
pub fn limpiar_atajo(atajo: &str) -> String {
    atajo.chars().filter(|c| !c.is_whitespace() && *c != '/').take(ATAJO_MAX).collect()
}

impl RapidosCuenta {
    pub fn open(dir: &Path) -> Self {
        let path = dir.join("rapidos-cuenta.json");
        let datos = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self { path, datos: Mutex::new(datos) }
    }

    fn cambiar<F: FnOnce(&mut Datos) -> bool>(&self, f: F) -> bool {
        let Ok(mut d) = self.datos.lock() else { return false };
        let cambio = f(&mut d);
        if cambio {
            if let Ok(t) = serde_json::to_string(&*d) {
                let tmp = self.path.with_extension("json.tmp");
                if std::fs::write(&tmp, t).is_ok() {
                    let _ = std::fs::rename(&tmp, &self.path);
                }
            }
        }
        cambio
    }

    /// Aplica un cambio (del teléfono o hecho aquí) con su hora en ms. Devuelve true si cambió algo.
    pub fn aplicar(&self, id: &str, accion: &wa::sync_action_value::QuickReplyAction, ts: i64) -> bool {
        if id.is_empty() {
            return false;
        }
        let atajo = limpiar_atajo(accion.shortcut.as_deref().unwrap_or_default());
        let texto = accion.message.clone().unwrap_or_default();
        let vigente = !accion.deleted.unwrap_or(false) && !atajo.is_empty() && !texto.trim().is_empty();
        let nueva = vigente.then(|| Rapido {
            id: id.to_string(),
            atajo,
            texto,
            palabras: accion.keywords.iter().filter(|p| !p.trim().is_empty()).cloned().collect(),
            usos: accion.count.unwrap_or(0).max(0),
        });
        self.cambiar(|d| {
            if let Some((antes, actual)) = d.lista.get_mut(id) {
                if *antes > ts {
                    return false;
                }
                if *actual == nueva {
                    // Igual que antes pero más reciente: un cambio viejo que llegue después ya no gana.
                    *antes = ts;
                    return false;
                }
            }
            d.lista.insert(id.to_string(), (ts, nueva));
            true
        })
    }

    /// Las vigentes, ordenadas por atajo.
    pub fn lista(&self) -> Vec<Rapido> {
        let Ok(d) = self.datos.lock() else { return Vec::new() };
        let mut v: Vec<Rapido> = d.lista.values().filter_map(|(_, r)| r.clone()).collect();
        v.sort_by(|a, b| a.atajo.to_lowercase().cmp(&b.atajo.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
        v
    }

    pub fn get(&self, id: &str) -> Option<Rapido> {
        self.datos.lock().ok().and_then(|d| d.lista.get(id).and_then(|(_, r)| r.clone()))
    }

    /// Es cuenta de empresa: lo dijo el servidor o ya tiene respuestas rápidas (solo las tienen las cuentas de empresa).
    pub fn negocio(&self) -> bool {
        self.datos
            .lock()
            .map(|d| d.negocio == Some(true) || d.lista.values().any(|(_, r)| r.is_some()))
            .unwrap_or(false)
    }

    pub fn set_negocio(&self, si: bool) -> bool {
        self.cambiar(|d| {
            let cambia = d.negocio != Some(si);
            d.negocio = Some(si);
            cambia
        })
    }

    /// Se cerró la sesión: lo de la cuenta anterior ya no aplica.
    pub fn limpiar(&self) {
        self.cambiar(|d| {
            *d = Datos::default();
            true
        });
    }

    /// Id para una respuesta nueva: la hora en ms, como número (el teléfono guarda ids numéricos).
    fn id_nuevo(&self) -> String {
        let mut n = ahora_ms();
        let Ok(d) = self.datos.lock() else { return n.to_string() };
        while d.lista.contains_key(&n.to_string()) {
            n += 1;
        }
        n.to_string()
    }
}

fn ahora_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn avisar(app: &AppHandle, wa: &WaState) {
    let _ = app.emit("wa-rapidos", serde_json::json!({ "perfil": wa.id }));
}

/// Pregunta una vez por conexión si la cuenta es de empresa: solo así se ofrece guardar respuestas rápidas en ella.
pub async fn revisar_negocio(app: AppHandle, wa: Arc<WaState>, client: Arc<Client>) {
    tokio::time::sleep(Duration::from_secs(8)).await;
    if !wa.cliente().is_some_and(|c| Arc::ptr_eq(&c, &client)) {
        return;
    }
    let Some(yo) = client.pn().map(|j| j.to_non_ad()) else { return };
    match client.get_business_profile(&yo).await {
        Ok(perfil) => {
            if wa.rapidos.set_negocio(perfil.is_some()) {
                avisar(&app, &wa);
            }
        }
        Err(e) => eprintln!("[wchat] [{}] no se pudo saber si la cuenta es de empresa: {e}", wa.id),
    }
}

#[derive(Serialize)]
pub struct RapidosVista {
    negocio: bool,
    rapidos: Vec<Rapido>,
}

#[tauri::command]
pub fn rapidos_cuenta(state: State<'_, Perfiles>, perfil: String) -> Result<RapidosVista, String> {
    let wa = state.cuenta(&perfil)?;
    Ok(RapidosVista { negocio: wa.rapidos.negocio(), rapidos: wa.rapidos.lista() })
}

/// Crea (sin `id`) o edita una respuesta rápida de la cuenta. Se guarda en la cuenta y aparece en el teléfono.
#[tauri::command]
pub async fn rapido_cuenta_guardar(
    app: AppHandle,
    state: State<'_, Perfiles>,
    perfil: String,
    id: Option<String>,
    atajo: String,
    texto: String,
) -> Result<Rapido, String> {
    let wa = state.cuenta(&perfil)?;
    let atajo = limpiar_atajo(&atajo);
    let texto = texto.trim_end().to_string();
    if atajo.is_empty() {
        return Err("Escribe un atajo.".into());
    }
    if texto.trim().is_empty() {
        return Err("Escribe el mensaje.".into());
    }
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado.".to_string())?;
    let id = id.filter(|i| !i.is_empty()).unwrap_or_else(|| wa.rapidos.id_nuevo());
    let antes = wa.rapidos.get(&id);
    let (palabras, usos) = antes.map(|a| (a.palabras, a.usos)).unwrap_or_default();
    client
        .quick_replies()
        .set_quick_reply(&id, &atajo, &texto, palabras.clone(), usos)
        .await
        .map_err(|e| format!("No se pudo guardar en tu cuenta: {e}"))?;
    let mut accion = wa::sync_action_value::QuickReplyAction::default();
    accion.shortcut = Some(atajo);
    accion.message = Some(texto);
    accion.keywords = palabras;
    accion.count = Some(usos);
    accion.deleted = Some(false);
    wa.rapidos.aplicar(&id, &accion, ahora_ms());
    avisar(&app, &wa);
    wa.rapidos.get(&id).ok_or_else(|| "No se pudo guardar.".to_string())
}

#[tauri::command]
pub async fn rapido_cuenta_borrar(app: AppHandle, state: State<'_, Perfiles>, perfil: String, id: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado.".to_string())?;
    client
        .quick_replies()
        .delete_quick_reply(&id)
        .await
        .map_err(|e| format!("No se pudo eliminar de tu cuenta: {e}"))?;
    let mut accion = wa::sync_action_value::QuickReplyAction::default();
    accion.deleted = Some(true);
    wa.rapidos.aplicar(&id, &accion, ahora_ms());
    avisar(&app, &wa);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accion(atajo: &str, texto: &str, borrada: bool) -> wa::sync_action_value::QuickReplyAction {
        let mut a = wa::sync_action_value::QuickReplyAction::default();
        a.shortcut = Some(atajo.into());
        a.message = Some(texto.into());
        a.keywords = vec!["hola".into(), " ".into()];
        a.count = Some(3);
        a.deleted = Some(borrada);
        a
    }

    fn carpeta(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("wa-rapidos-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn llegan_se_editan_y_se_borran() {
        let dir = carpeta("ciclo");
        let r = RapidosCuenta::open(&dir);
        assert!(!r.negocio());
        assert!(r.aplicar("7", &accion("/saludo ", "Hola, ¿cómo estás?", false), 1000));
        assert!(r.aplicar("3", &accion("gracias", "¡Gracias por tu compra!", false), 1000));
        let l = r.lista();
        assert_eq!(l.iter().map(|x| x.atajo.as_str()).collect::<Vec<_>>(), ["gracias", "saludo"]);
        assert_eq!((l[1].palabras.clone(), l[1].usos), (vec!["hola".to_string()], 3));
        assert!(r.negocio(), "solo las cuentas de empresa tienen respuestas rápidas");
        // Lo mismo otra vez no cambia nada; un cambio más viejo tampoco.
        assert!(!r.aplicar("7", &accion("saludo", "Hola, ¿cómo estás?", false), 1000));
        assert!(!r.aplicar("7", &accion("saludo", "viejo", false), 500));
        assert!(r.aplicar("7", &accion("saludo", "Hola de nuevo", false), 2000));
        // Llega igual con hora posterior y luego uno viejo distinto: gana el de la hora posterior.
        assert!(!r.aplicar("7", &accion("saludo", "Hola de nuevo", false), 2200));
        assert!(!r.aplicar("7", &accion("saludo", "intermedio", false), 2100));
        assert_eq!(r.get("7").unwrap().texto, "Hola de nuevo");
        // Se borra, y un cambio anterior que llega tarde no la revive.
        assert!(r.aplicar("7", &accion("", "", true), 3000));
        assert!(!r.aplicar("7", &accion("saludo", "Hola", false), 2500));
        assert_eq!(r.lista().len(), 1);
        // Se guarda en disco.
        let otra = RapidosCuenta::open(&dir);
        assert_eq!(otra.lista(), r.lista());
        assert!(otra.get("7").is_none());
        otra.limpiar();
        assert!(RapidosCuenta::open(&dir).lista().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn negocio_y_ids_nuevos() {
        let dir = carpeta("negocio");
        let r = RapidosCuenta::open(&dir);
        assert!(r.set_negocio(false));
        assert!(!r.set_negocio(false));
        assert!(!r.negocio());
        assert!(r.set_negocio(true));
        assert!(RapidosCuenta::open(&dir).negocio());
        let id = r.id_nuevo();
        assert!(id.len() >= 13 && id.chars().all(|c| c.is_ascii_digit()), "{id}");
        r.aplicar(&id, &accion("a", "b", false), 1);
        assert_ne!(r.id_nuevo(), id);
        assert_eq!(limpiar_atajo(" /hola mundo/ "), "holamundo");
        assert_eq!(limpiar_atajo(&"x".repeat(50)).len(), ATAJO_MAX);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
