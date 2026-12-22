// Lo que cambia después de que llega un mensaje: palomitas (enviado, entregado, visto), reacciones,
// mensajes eliminados para todos y mensajes editados. Se guarda aparte (extras.json) para no reescribir
// el historial de la conversación con cada recibo; se escribe en lotes, una vez por segundo como mucho.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::store::{Conteo, Msg, Reaccion};

/// Palomitas: 1 enviado (✓), 2 entregado (✓✓), 3 visto (✓✓ azul), 4 reproducido (nota de voz escuchada).
pub const ENVIADO: u8 = 1;
pub const ENTREGADO: u8 = 2;
pub const VISTO: u8 = 3;
pub const REPRODUCIDO: u8 = 4;

#[derive(Serialize, Deserialize, Default, Clone)]
struct Datos {
    #[serde(default)]
    estados: HashMap<String, u8>,
    /// id del mensaje → (quién → emoji). Quién vacío = esta cuenta.
    #[serde(default)]
    reacciones: HashMap<String, BTreeMap<String, String>>,
    #[serde(default)]
    eliminados: HashSet<String>,
    #[serde(default)]
    editados: HashMap<String, String>,
    /// id de un estado propio → quién lo vio.
    #[serde(default)]
    vistos_estado: HashMap<String, BTreeSet<String>>,
    /// id de una publicación de canal → su número en el servidor (para reaccionar a ella).
    #[serde(default)]
    servidores: HashMap<String, u64>,
    /// "canal#número" → id de la publicación (los conteos en vivo llegan por número; cada canal tiene los suyos).
    #[serde(default)]
    por_numero: HashMap<String, String>,
    /// id de una publicación de canal → totales de cada reacción.
    #[serde(default)]
    conteos: HashMap<String, Vec<Conteo>>,
}

pub struct ExtrasStore {
    path: PathBuf,
    inner: Arc<Mutex<Datos>>,
    dirty: Arc<AtomicBool>,
}

fn escribir(path: &Path, d: &Datos) {
    if let Ok(texto) = serde_json::to_string(d) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, texto).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

impl ExtrasStore {
    pub fn open(dir: &Path) -> Self {
        let path = dir.join("extras.json");
        let inner: Datos = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        let store = Self { path: path.clone(), inner: Arc::new(Mutex::new(inner)), dirty: Arc::new(AtomicBool::new(false)) };
        let (datos, pendiente) = (store.inner.clone(), store.dirty.clone());
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(1000));
            if pendiente.swap(false, Ordering::SeqCst) {
                if let Ok(d) = datos.lock() {
                    escribir(&path, &d);
                }
            }
        });
        store
    }

    fn cambiar<F: FnOnce(&mut Datos) -> bool>(&self, f: F) -> bool {
        let Ok(mut d) = self.inner.lock() else { return false };
        let cambio = f(&mut d);
        if cambio {
            self.dirty.store(true, Ordering::SeqCst);
        }
        cambio
    }

    /// Sube las palomitas de un mensaje (nunca las baja). Devuelve true si cambiaron.
    pub fn subir_estado(&self, id: &str, estado: u8) -> bool {
        self.cambiar(|d| {
            let actual = d.estados.get(id).copied().unwrap_or(0);
            if estado > actual {
                d.estados.insert(id.to_string(), estado);
                true
            } else {
                false
            }
        })
    }

    pub fn estado(&self, id: &str) -> u8 {
        self.inner.lock().ok().and_then(|d| d.estados.get(id).copied()).unwrap_or(0)
    }

    /// Reacción de alguien a un mensaje; un emoji vacío la quita.
    pub fn reaccion(&self, id: &str, quien: &str, emoji: &str) -> bool {
        self.cambiar(|d| {
            let mapa = d.reacciones.entry(id.to_string()).or_default();
            let cambio = if emoji.is_empty() {
                mapa.remove(quien).is_some()
            } else {
                mapa.insert(quien.to_string(), emoji.to_string()).as_deref() != Some(emoji)
            };
            if mapa.is_empty() {
                d.reacciones.remove(id);
            }
            cambio
        })
    }

    pub fn eliminar(&self, id: &str) -> bool {
        self.cambiar(|d| d.eliminados.insert(id.to_string()))
    }

    pub fn editar(&self, id: &str, texto: &str) -> bool {
        self.cambiar(|d| d.editados.insert(id.to_string(), texto.to_string()).as_deref() != Some(texto))
    }

    /// Alguien vio un estado propio. Devuelve cuántos lo han visto si cambió.
    pub fn visto_estado(&self, id: &str, quien: &str) -> Option<usize> {
        let Ok(mut d) = self.inner.lock() else { return None };
        let set = d.vistos_estado.entry(id.to_string()).or_default();
        if !set.insert(quien.to_string()) {
            return None;
        }
        let n = set.len();
        self.dirty.store(true, Ordering::SeqCst);
        Some(n)
    }

    pub fn vistos_estado(&self, id: &str) -> Vec<String> {
        self.inner
            .lock()
            .ok()
            .and_then(|d| d.vistos_estado.get(id).map(|s| s.iter().cloned().collect()))
            .unwrap_or_default()
    }

    pub fn servidor(&self, canal: &str, id: &str, numero: u64) -> bool {
        self.cambiar(|d| {
            let clave = format!("{canal}#{numero}");
            let nuevo = d.servidores.insert(id.to_string(), numero) != Some(numero);
            let inverso = d.por_numero.insert(clave, id.to_string()).as_deref() != Some(id);
            nuevo || inverso
        })
    }

    pub fn id_por_numero(&self, canal: &str, numero: u64) -> Option<String> {
        self.inner.lock().ok()?.por_numero.get(&format!("{canal}#{numero}")).cloned()
    }

    pub fn servidor_de(&self, id: &str) -> Option<u64> {
        self.inner.lock().ok().and_then(|d| d.servidores.get(id).copied())
    }

    /// Totales de reacciones de una publicación de canal, tal como los da el servidor.
    pub fn conteos(&self, id: &str, mut lista: Vec<Conteo>) -> bool {
        lista.retain(|c| c.n > 0 && !c.emoji.is_empty());
        lista.sort_by(|a, b| b.n.cmp(&a.n).then_with(|| a.emoji.cmp(&b.emoji)));
        self.cambiar(|d| {
            if lista.is_empty() {
                d.conteos.remove(id).is_some()
            } else if d.conteos.get(id) != Some(&lista) {
                d.conteos.insert(id.to_string(), lista);
                true
            } else {
                false
            }
        })
    }

    /// Esta cuenta cambió su reacción en un canal: se ajustan los totales sin esperar al servidor.
    pub fn ajustar_conteo(&self, id: &str, antes: &str, ahora: &str) {
        self.cambiar(|d| {
            let lista = d.conteos.entry(id.to_string()).or_default();
            if !antes.is_empty() {
                if let Some(c) = lista.iter_mut().find(|c| c.emoji == antes) {
                    c.n = c.n.saturating_sub(1);
                }
            }
            if !ahora.is_empty() {
                match lista.iter_mut().find(|c| c.emoji == ahora) {
                    Some(c) => c.n += 1,
                    None => lista.push(Conteo { emoji: ahora.to_string(), n: 1 }),
                }
            }
            lista.retain(|c| c.n > 0);
            lista.sort_by(|a, b| b.n.cmp(&a.n).then_with(|| a.emoji.cmp(&b.emoji)));
            if lista.is_empty() {
                d.conteos.remove(id);
            }
            true
        });
    }

    /// Reacción actual de esta cuenta a un mensaje ("" si no hay).
    pub fn mi_reaccion(&self, id: &str) -> String {
        self.inner
            .lock()
            .ok()
            .and_then(|d| d.reacciones.get(id).and_then(|r| r.get("").cloned()))
            .unwrap_or_default()
    }

    /// Completa los mensajes con sus palomitas, reacciones, eliminación y edición.
    pub fn aplicar(&self, msgs: &mut [Msg]) {
        let Ok(d) = self.inner.lock() else { return };
        for m in msgs.iter_mut() {
            if let Some(e) = d.estados.get(&m.id) {
                m.estado = *e;
            }
            if let Some(r) = d.reacciones.get(&m.id) {
                m.reacciones = r.iter().map(|(quien, emoji)| Reaccion { quien: quien.clone(), emoji: emoji.clone() }).collect();
            }
            if let Some(c) = d.conteos.get(&m.id) {
                m.conteos = c.clone();
            }
            if d.eliminados.contains(&m.id) {
                m.eliminado = true;
                m.text.clear();
                m.media = None;
            } else if let Some(t) = d.editados.get(&m.id) {
                m.editado = true;
                m.text = t.clone();
            }
        }
    }

    /// Escribe ya lo pendiente (al salir de la app).
    pub fn guardar_ya(&self) {
        if self.dirty.swap(false, Ordering::SeqCst) {
            if let Ok(d) = self.inner.lock() {
                escribir(&self.path, &d);
            }
        }
    }

    /// Al cerrar sesión se borra todo.
    pub fn limpiar(&self) {
        if let Ok(mut d) = self.inner.lock() {
            *d = Datos::default();
            escribir(&self.path, &d);
        }
        self.dirty.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn msg(id: &str) -> Msg {
        Msg { id: id.into(), chat: "1@s.whatsapp.net".into(), from_me: true, text: "hola".into(), ts: 1, ..Default::default() }
    }

    #[test]
    fn palomitas_solo_suben_y_se_aplican() {
        let dir = std::env::temp_dir().join(format!("wa-extras-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ex = ExtrasStore::open(&dir);
        assert!(ex.subir_estado("A", ENTREGADO));
        assert!(!ex.subir_estado("A", ENVIADO), "no baja de entregado a enviado");
        assert!(ex.subir_estado("A", VISTO));
        assert!(ex.reaccion("A", "x@lid", "👍"));
        assert!(ex.reaccion("B", "", "❤️"));
        assert!(ex.reaccion("B", "", ""), "quitar la reacción");
        assert!(ex.editar("C", "texto corregido"));
        assert!(ex.eliminar("D"));
        let mut v = vec![msg("A"), msg("B"), msg("C"), msg("D")];
        ex.aplicar(&mut v);
        assert_eq!(v[0].estado, VISTO);
        assert_eq!(v[0].reacciones.len(), 1);
        assert!(v[1].reacciones.is_empty());
        assert!(v[2].editado && v[2].text == "texto corregido");
        assert!(v[3].eliminado && v[3].text.is_empty());

        // Canal: totales del servidor y cambio de la reacción propia.
        assert!(ex.servidor("c@newsletter", "E", 812));
        assert!(!ex.servidor("c@newsletter", "E", 812));
        assert_eq!(ex.servidor_de("E"), Some(812));
        assert_eq!(ex.id_por_numero("c@newsletter", 812).as_deref(), Some("E"));
        assert_eq!(ex.id_por_numero("otro@newsletter", 812), None, "cada canal numera aparte");
        assert!(ex.conteos("E", vec![Conteo { emoji: "👍".into(), n: 3 }, Conteo { emoji: "❤️".into(), n: 5 }]));
        assert!(!ex.conteos("E", vec![Conteo { emoji: "❤️".into(), n: 5 }, Conteo { emoji: "👍".into(), n: 3 }]), "mismo total, sin cambio");
        ex.ajustar_conteo("E", "", "😂");
        ex.ajustar_conteo("E", "😂", "👍");
        let mut e = vec![msg("E")];
        ex.aplicar(&mut e);
        let totales: Vec<(String, u64)> = e[0].conteos.iter().map(|c| (c.emoji.clone(), c.n)).collect();
        assert_eq!(totales, vec![("❤️".to_string(), 5), ("👍".to_string(), 4)]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
