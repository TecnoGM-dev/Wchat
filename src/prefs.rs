// Preferencias locales: nombres de la agenda y de perfil, chats silenciados, mensajes destacados
// y etiquetas. Se guardan en prefs.json dentro de la carpeta de datos (nada sale a un servidor propio).
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Prefs {
    /// Nombres de la agenda del teléfono (tienen prioridad).
    #[serde(default)]
    pub names: HashMap<String, String>,
    /// Nombres de perfil que cada persona usa en su cuenta (respaldo).
    #[serde(default)]
    pub push_names: HashMap<String, String>,
    #[serde(default)]
    pub muted: HashSet<String>,
    /// Hasta cuándo, si el silencio tiene fin (8 horas, una semana). Los que no están aquí son «siempre».
    #[serde(default)]
    pub muted_hasta: HashMap<String, i64>,
    #[serde(default)]
    pub starred: Vec<Starred>,
    #[serde(default)]
    pub labels: Vec<Label>,
    #[serde(default)]
    pub chat_labels: HashMap<String, Vec<String>>,
    /// Identificador nuevo (LID) -> número de teléfono, para mostrar el número de quien no está en la agenda.
    #[serde(default)]
    pub lid_pn: HashMap<String, String>,
    /// Mensajes sin leer por conversación (igual que en el teléfono).
    #[serde(default)]
    pub no_leidos: HashMap<String, u32>,
    #[serde(default)]
    pub archivados: HashSet<String>,
    /// Chats fijados arriba, con el momento en que se fijaron.
    #[serde(default)]
    pub fijados: HashMap<String, u64>,
    /// Canales seguidos: nombre, descripción, seguidores y foto.
    #[serde(default)]
    pub canales: HashMap<String, Canal>,
    /// Estados que ya se vieron en este equipo.
    #[serde(default)]
    pub estados_vistos: HashSet<String>,
    /// Qué se repasó completo de la cuenta y en qué versión: ver `REPASO`.
    #[serde(default)]
    pub repaso: HashMap<String, u32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Starred {
    pub id: String,
    pub chat: String,
    pub text: String,
    pub ts: i64,
    pub from_me: bool,
}

/// Canal seguido.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct Canal {
    pub nombre: String,
    #[serde(default)]
    pub descripcion: String,
    #[serde(default)]
    pub seguidores: u64,
    #[serde(default)]
    pub verificado: bool,
    /// Ruta de la foto en el servidor.
    #[serde(default)]
    pub foto: Option<String>,
}

/// Etiqueta de chat (como en las cuentas de empresa), con nombre y color.
#[derive(Serialize, Deserialize, Clone)]
pub struct Label {
    pub id: String,
    pub name: String,
    pub color: String,
}

fn etiquetas_iniciales() -> Vec<Label> {
    vec![
        Label { id: "nuevo-cliente".into(), name: "Nuevo cliente".into(), color: "#00a884".into() },
        Label { id: "pendiente-pago".into(), name: "Pendiente de pago".into(), color: "#f5a623".into() },
        Label { id: "pedido-enviado".into(), name: "Pedido enviado".into(), color: "#3b82f6".into() },
        Label { id: "seguimiento".into(), name: "Seguimiento".into(), color: "#8b5cf6".into() },
        Label { id: "urgente".into(), name: "Urgente".into(), color: "#e5484d".into() },
        Label { id: "proveedor".into(), name: "Proveedor".into(), color: "#64748b".into() },
    ]
}

/// Quita el número de dispositivo de un identificador ("123:4@lid" → "123@lid").
pub fn sin_dispositivo(jid: &str) -> String {
    match (jid.find(':'), jid.find('@')) {
        (Some(c), Some(a)) if c < a => format!("{}{}", &jid[..c], &jid[a..]),
        _ => jid.to_string(),
    }
}

/// Identificador equivalente: el número de un identificador nuevo (LID), o al revés.
fn equivalente(p: &Prefs, jid: &str) -> Option<String> {
    if let Some(pn) = p.lid_pn.get(jid) {
        return Some(pn.clone());
    }
    p.lid_pn.iter().find(|(_, pn)| pn.as_str() == jid).map(|(lid, _)| lid.clone())
}

fn escribir(path: &Path, p: &Prefs) {
    if let Ok(text) = serde_json::to_string_pretty(p) {
        let _ = std::fs::write(path, text);
    }
}

/// El silencio con fin se quita solo, como en el teléfono. Devuelve true si quitó alguno.
fn quitar_silencios_vencidos(p: &mut Prefs, ahora: i64) -> bool {
    let vencidos: Vec<String> = p.muted_hasta.iter().filter(|(_, t)| **t <= ahora).map(|(c, _)| c.clone()).collect();
    for c in &vencidos {
        p.muted_hasta.remove(c);
        p.muted.remove(c);
    }
    !vencidos.is_empty()
}

pub struct PrefsStore {
    path: PathBuf,
    inner: Arc<Mutex<Prefs>>,
    /// Hay cambios de nombres pendientes de guardar (se escriben en lotes).
    dirty: Arc<AtomicBool>,
}

impl PrefsStore {
    pub fn open(dir: &Path) -> Self {
        let path = dir.join("prefs.json");
        let mut inner: Prefs = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if inner.labels.is_empty() {
            inner.labels = etiquetas_iniciales();
        }
        let store = Self {
            path: path.clone(),
            inner: Arc::new(Mutex::new(inner)),
            dirty: Arc::new(AtomicBool::new(false)),
        };
        store.flush();
        // Los nombres llegan en ráfagas (sincronización de la agenda): se escriben cada segundo como mucho.
        let (datos, pendiente) = (store.inner.clone(), store.dirty.clone());
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(1000));
            if datos.lock().is_ok_and(|mut p| quitar_silencios_vencidos(&mut p, crate::now_secs())) {
                pendiente.store(true, Ordering::SeqCst);
            }
            if pendiente.swap(false, Ordering::SeqCst) {
                if let Ok(p) = datos.lock() {
                    escribir(&path, &p);
                }
            }
        });
        store
    }

    /// Guarda todo de inmediato.
    fn flush(&self) {
        if let Ok(p) = self.inner.lock() {
            escribir(&self.path, &p);
        }
        self.dirty.store(false, Ordering::SeqCst);
    }

    /// Escribe ya lo pendiente (al salir de la app).
    pub fn guardar_ya(&self) {
        if self.dirty.load(Ordering::SeqCst) {
            self.flush();
        }
    }

    /// Identificador equivalente de una persona: su número o su identificador nuevo (LID).
    pub fn equivalente_de(&self, jid: &str) -> Option<String> {
        let p = self.inner.lock().ok()?;
        equivalente(&p, jid)
    }

    /// Lo de una conversación pasa a otra (al unir a la misma persona con su número y su identificador nuevo).
    pub fn mover_chat(&self, de: &str, a: &str) -> bool {
        self.cambiar(|p| {
            let mut cambio = false;
            if p.muted.remove(de) {
                p.muted.insert(a.to_string());
                cambio = true;
            }
            if let Some(t) = p.muted_hasta.remove(de) {
                p.muted_hasta.insert(a.to_string(), t);
                cambio = true;
            }
            if p.archivados.remove(de) {
                p.archivados.insert(a.to_string());
                cambio = true;
            }
            if let Some(t) = p.fijados.remove(de) {
                p.fijados.entry(a.to_string()).or_insert(t);
                cambio = true;
            }
            if let Some(n) = p.no_leidos.remove(de) {
                *p.no_leidos.entry(a.to_string()).or_insert(0) += n;
                cambio = true;
            }
            if let Some(ls) = p.chat_labels.remove(de) {
                let e = p.chat_labels.entry(a.to_string()).or_default();
                for l in ls {
                    if !e.contains(&l) {
                        e.push(l);
                    }
                }
                cambio = true;
            }
            for s in p.starred.iter_mut() {
                if s.chat == de {
                    s.chat = a.to_string();
                    cambio = true;
                }
            }
            cambio
        })
    }

    /// Al cerrar sesión: borra nombres, silenciados, destacados y relaciones de la cuenta; conserva las etiquetas.
    pub fn clear_cuenta(&self) {
        if let Ok(mut p) = self.inner.lock() {
            p.names.clear();
            p.push_names.clear();
            p.muted.clear();
            p.muted_hasta.clear();
            p.starred.clear();
            p.chat_labels.clear();
            p.lid_pn.clear();
            p.no_leidos.clear();
            p.archivados.clear();
            p.fijados.clear();
            p.canales.clear();
            p.estados_vistos.clear();
            p.repaso.clear();
        }
        self.flush();
    }

    pub fn set_repasado(&self, parte: &str, version: u32) {
        self.cambiar(|p| p.repaso.insert(parte.to_string(), version) != Some(version));
        self.flush();
    }

    pub fn repasado(&self, parte: &str, version: u32) -> bool {
        self.inner.lock().is_ok_and(|p| p.repaso.get(parte).is_some_and(|v| *v >= version))
    }

    pub fn cuantos_nombres(&self) -> usize {
        self.inner.lock().map(|p| p.names.len()).unwrap_or(0)
    }

    pub fn is_archivado(&self, chat: &str) -> bool {
        self.inner.lock().map(|p| p.archivados.contains(chat)).unwrap_or(false)
    }

    pub fn is_fijado(&self, chat: &str) -> bool {
        self.inner.lock().map(|p| p.fijados.contains_key(chat)).unwrap_or(false)
    }

    pub fn snapshot(&self) -> Prefs {
        self.inner.lock().map(|p| p.clone()).unwrap_or_default()
    }

    /// Relación entre identificador nuevo (LID) y número de teléfono (PN). Devuelve true si es nueva.
    pub fn set_lid_pn(&self, lid: &str, pn: &str) -> bool {
        if !lid.ends_with("@lid") || !pn.ends_with("@s.whatsapp.net") {
            return false;
        }
        let Ok(mut p) = self.inner.lock() else { return false };
        if p.lid_pn.get(lid).map(|x| x == pn).unwrap_or(false) {
            return false;
        }
        p.lid_pn.insert(lid.to_string(), pn.to_string());
        self.dirty.store(true, Ordering::SeqCst);
        true
    }

    /// Nombre de la agenda. Devuelve true si cambió.
    pub fn set_name(&self, jid: &str, name: &str) -> bool {
        self.guardar_nombre(jid, name, true)
    }

    /// Nombre de perfil (respaldo). Devuelve true si cambió.
    pub fn set_push_name(&self, jid: &str, name: &str) -> bool {
        self.guardar_nombre(jid, name, false)
    }

    fn guardar_nombre(&self, jid: &str, name: &str, agenda: bool) -> bool {
        let name = name.trim();
        if name.is_empty() || jid.is_empty() {
            return false;
        }
        let Ok(mut p) = self.inner.lock() else { return false };
        let mapa = if agenda { &mut p.names } else { &mut p.push_names };
        if mapa.get(jid).map(|n| n == name).unwrap_or(false) {
            return false;
        }
        mapa.insert(jid.to_string(), name.to_string());
        self.dirty.store(true, Ordering::SeqCst);
        true
    }

    /// Nombre para mostrar: el de la agenda y, si no hay, el de perfil. Busca también con el número o el
    /// identificador nuevo equivalente, porque un mismo contacto puede llegar con cualquiera de los dos.
    pub fn nombre(&self, jid: &str) -> Option<String> {
        let jid = sin_dispositivo(jid);
        let p = self.inner.lock().ok()?;
        let alt = equivalente(&p, &jid);
        let buscar = |mapa: &HashMap<String, String>| {
            mapa.get(&jid).or_else(|| alt.as_ref().and_then(|a| mapa.get(a))).cloned()
        };
        buscar(&p.names).or_else(|| buscar(&p.push_names))
    }

    /// Número de teléfono (solo dígitos) de un contacto, si se conoce.
    pub fn telefono(&self, jid: &str) -> Option<String> {
        let jid = sin_dispositivo(jid);
        if jid.ends_with("@s.whatsapp.net") {
            return jid.split('@').next().map(str::to_string);
        }
        let p = self.inner.lock().ok()?;
        p.lid_pn.get(&jid).and_then(|pn| pn.split('@').next().map(str::to_string))
    }

    fn cambiar<F: FnOnce(&mut Prefs) -> bool>(&self, f: F) -> bool {
        let Ok(mut p) = self.inner.lock() else { return false };
        let cambio = f(&mut p);
        if cambio {
            self.dirty.store(true, Ordering::SeqCst);
        }
        cambio
    }

    /// Fija cuántos mensajes sin leer tiene una conversación. Devuelve true si cambió.
    pub fn set_no_leidos(&self, chat: &str, n: u32) -> bool {
        self.cambiar(|p| {
            let antes = p.no_leidos.get(chat).copied().unwrap_or(0);
            if antes == n {
                return false;
            }
            if n == 0 {
                p.no_leidos.remove(chat);
            } else {
                p.no_leidos.insert(chat.to_string(), n);
            }
            true
        })
    }

    pub fn sumar_no_leido(&self, chat: &str) {
        self.cambiar(|p| {
            *p.no_leidos.entry(chat.to_string()).or_insert(0) += 1;
            true
        });
    }

    pub fn set_archivado(&self, chat: &str, on: bool) -> bool {
        self.cambiar(|p| if on { p.archivados.insert(chat.to_string()) } else { p.archivados.remove(chat) })
    }

    pub fn set_fijado(&self, chat: &str, cuando: Option<u64>) -> bool {
        self.cambiar(|p| match cuando {
            Some(t) => p.fijados.insert(chat.to_string(), t) != Some(t),
            None => p.fijados.remove(chat).is_some(),
        })
    }

    pub fn quitar_canal(&self, jid: &str) -> bool {
        self.cambiar(|p| p.canales.remove(jid).is_some())
    }

    pub fn set_canal(&self, jid: &str, canal: Canal) -> bool {
        self.cambiar(|p| {
            if p.canales.get(jid) == Some(&canal) {
                return false;
            }
            p.canales.insert(jid.to_string(), canal);
            true
        })
    }

    pub fn canal(&self, jid: &str) -> Option<Canal> {
        self.inner.lock().ok().and_then(|p| p.canales.get(jid).cloned())
    }

    /// Recuerda que un estado ya se vio (se guardan los últimos 3000).
    pub fn marcar_estado_visto(&self, id: &str) -> bool {
        self.cambiar(|p| {
            if p.estados_vistos.len() > 3000 {
                p.estados_vistos.clear();
            }
            p.estados_vistos.insert(id.to_string())
        })
    }

    pub fn is_muted(&self, chat: &str) -> bool {
        self.inner.lock().map(|p| p.muted.contains(chat)).unwrap_or(false)
    }

    /// Silencia para siempre, o quita el silencio (desde esta copia).
    pub fn set_muted(&self, chat: &str, muted: bool) {
        self.set_silencio(chat, muted, None);
        self.flush();
    }

    /// Silencio que llega del teléfono, con su fin si lo tiene. Uno que ya venció no silencia nada.
    pub fn set_silencio(&self, chat: &str, muted: bool, hasta: Option<i64>) -> bool {
        let vigente = muted && hasta.is_none_or(|t| t > crate::now_secs());
        self.cambiar(|p| {
            let fin_antes = match hasta.filter(|_| vigente) {
                Some(t) => p.muted_hasta.insert(chat.to_string(), t),
                None => p.muted_hasta.remove(chat),
            };
            let cambio = if vigente { p.muted.insert(chat.to_string()) } else { p.muted.remove(chat) };
            cambio || fin_antes != hasta.filter(|_| vigente)
        })
    }

    pub fn set_starred(&self, m: Starred, on: bool) {
        if let Ok(mut p) = self.inner.lock() {
            p.starred.retain(|s| s.id != m.id);
            if on {
                p.starred.push(m);
            }
            p.starred.sort_by(|a, b| b.ts.cmp(&a.ts));
        }
        self.flush();
    }

    /// Crea o actualiza una etiqueta.
    pub fn save_label(&self, label: Label) {
        let name = label.name.trim().to_string();
        if name.is_empty() {
            return;
        }
        if let Ok(mut p) = self.inner.lock() {
            let id = if label.id.is_empty() { format!("e{}", p.labels.len() + 1) } else { label.id.clone() };
            let nueva = Label { id: id.clone(), name, color: label.color.clone() };
            match p.labels.iter_mut().find(|l| l.id == id) {
                Some(l) => *l = nueva,
                None => p.labels.push(nueva),
            }
        }
        self.flush();
    }

    pub fn delete_label(&self, id: &str) {
        if let Ok(mut p) = self.inner.lock() {
            p.labels.retain(|l| l.id != id);
            for ids in p.chat_labels.values_mut() {
                ids.retain(|x| x != id);
            }
        }
        self.flush();
    }

    /// Asigna o quita una etiqueta a un chat.
    pub fn set_chat_label(&self, chat: &str, id: &str, on: bool) {
        if let Ok(mut p) = self.inner.lock() {
            let ids = p.chat_labels.entry(chat.to_string()).or_default();
            ids.retain(|x| x != id);
            if on {
                ids.push(id.to_string());
            }
        }
        self.flush();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_silencio_con_fin_se_quita_solo() {
        let dir = std::env::temp_dir().join(format!("wa-silencio-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = PrefsStore::open(&dir);
        let ahora = crate::now_secs();
        assert!(p.set_silencio("siempre@g.us", true, None));
        assert!(p.set_silencio("horas@g.us", true, Some(ahora + 3600)));
        assert!(!p.set_silencio("horas@g.us", true, Some(ahora + 3600)), "igual, sin cambio");
        assert!(!p.set_silencio("vencido@g.us", true, Some(ahora - 5)), "ya venció");
        assert!(p.is_muted("siempre@g.us") && p.is_muted("horas@g.us") && !p.is_muted("vencido@g.us"));
        let mut datos = p.snapshot();
        assert!(!quitar_silencios_vencidos(&mut datos, ahora));
        assert!(quitar_silencios_vencidos(&mut datos, ahora + 3600));
        assert!(datos.muted.contains("siempre@g.us") && !datos.muted.contains("horas@g.us"));
        assert!(p.set_silencio("horas@g.us", false, None) && !p.is_muted("horas@g.us"));
        // El repaso se marca por partes.
        p.set_repasado("contactos", 2);
        assert!(p.repasado("contactos", 2) && !p.repasado("contactos", 3) && !p.repasado("llamadas", 2));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mover_chat_pasa_todo_al_identificador_nuevo() {
        let dir = std::env::temp_dir().join(format!("wa-prefs-prueba-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let prefs = PrefsStore::open(&dir);
        let (pn, lid) = ("5215511111111@s.whatsapp.net", "123456789@lid");
        prefs.cambiar(|p| {
            p.muted.insert(pn.into());
            p.archivados.insert(pn.into());
            p.fijados.insert(pn.into(), 7);
            p.no_leidos.insert(pn.into(), 2);
            p.no_leidos.insert(lid.into(), 1);
            p.chat_labels.insert(pn.into(), vec!["a".into(), "b".into()]);
            p.chat_labels.insert(lid.into(), vec!["b".into()]);
            p.starred.push(Starred { id: "S1".into(), chat: pn.into(), text: "x".into(), ts: 1, from_me: false });
            true
        });

        assert!(prefs.mover_chat(pn, lid));
        let p = prefs.snapshot();
        assert!(p.muted.contains(lid) && !p.muted.contains(pn));
        assert!(p.archivados.contains(lid) && !p.archivados.contains(pn));
        assert_eq!(p.fijados.get(lid), Some(&7));
        assert_eq!(p.no_leidos.get(lid), Some(&3), "los no leídos se suman");
        assert!(!p.no_leidos.contains_key(pn));
        assert_eq!(p.chat_labels.get(lid), Some(&vec!["b".to_string(), "a".to_string()]), "etiquetas sin repetir");
        assert_eq!(p.starred[0].chat, lid);
        assert!(!prefs.mover_chat(pn, lid), "la segunda vez ya no hay nada que mover");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
