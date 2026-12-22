// Llamadas y videollamadas: señalización y audio con whatsapp-rust (feature `voip`). Cada cuenta (perfil)
// tiene sus propias llamadas, y el registro de llamadas se guarda en la carpeta de esa cuenta.
// El video pasa por `video.rs`.
//
// De dónde sale el registro:
// - Las de esta copia, al terminar.
// - Las que se hacen desde el teléfono: `CallLogSync`. Por ahí solo llegan las salientes.
// - Las que se reciben: cada dispositivo las anota al sonar, aunque se contesten en otro. Si la PC estaba apagada,
//   llegan al reconectar con el motivo por el que terminaron.
// - Las anteriores a vincular la cuenta, de los dos tipos: `CallLogHistory`, una sola vez, al vincular.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_notification::NotificationExt;
use whatsapp_rust::prelude::*;
use whatsapp_rust::protobuf::Enumeration;
use whatsapp_rust::voip::{CallEvent, CallHandle, VideoUpgradeToken};
use whatsapp_rust::wacore::types::call::{CallAction, IncomingCall, MissedCall, MissedReason};
use whatsapp_rust::wacore::types::events::{Event, EventHandler, EventInterest, EventKind, Subscription};
use whatsapp_rust::wacore::voip_control::CallPhase;
use whatsapp_rust::wacore_binary::NodeRef;
use whatsapp_rust::waproto::whatsapp::{CallLogRecord, WebMessageInfo};
use whatsapp_rust::{AppStateResyncMode, RawNodeLease, WAPatchName};

use crate::audio;
use crate::perfiles::{Perfiles, WaState};
use crate::prefs::sin_dispositivo;
use crate::video::{self, EstadoVideo, Puente};

/// Llamada en curso (saliente o entrante ya aceptada).
pub struct ActiveCall {
    pub handle: CallHandle,
    pub peer: String,
    pub incoming: bool,
    pub connected_at: Option<Instant>,
    pub muted: bool,
    /// Por donde pasa el video (también en las de voz, por si se enciende la cámara).
    pub video: Arc<Puente>,
    pub estado: EstadoVideo,
    /// Hubo video en algún momento, para el registro.
    pub fue_video: bool,
    /// La otra persona pidió pasar a video: con esto se le acepta.
    pub pedido: Option<VideoUpgradeToken>,
}

/// Estado de llamadas de una cuenta (guardado en `WaState`).
#[derive(Default)]
pub struct CallState {
    pub active: Option<ActiveCall>,
    pub incoming: Option<Arc<IncomingCall>>,
}

#[derive(Serialize, Clone, Default)]
pub struct CallSnapshot {
    pub perfil: String,
    pub phase: String,
    pub peer: Option<String>,
    pub muted: bool,
    pub elapsed_ms: u64,
    /// Está sonando una llamada en esta cuenta, aunque haya otra en curso.
    pub sonando: bool,
    /// La que suena es una videollamada (de una persona; las de grupo se contestan con voz).
    pub video: bool,
    #[serde(flatten)]
    pub estado: EstadoVideo,
}

/// Una llamada del registro. `ts` es cuando empezó.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct CallLogRow {
    /// Persona, o grupo si fue una llamada grupal.
    pub peer: String,
    pub incoming: bool,
    pub missed: bool,
    pub ts: i64,
    pub duration_secs: u64,
    /// Identificador de la llamada, igual en todos los dispositivos (las de versiones anteriores no lo tienen).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default, skip_serializing_if = "es_falso")]
    pub video: bool,
    /// "conectada", "perdida", "rechazada", "sin_respuesta" o "fallida"; vacío si no se sabe.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub resultado: String,
    /// Se contestó o se rechazó en el teléfono (u otro dispositivo de la cuenta): no se sabe cuánto duró.
    #[serde(default, skip_serializing_if = "es_falso")]
    pub en_otro: bool,
    /// Quiénes estuvieron en una llamada de grupo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub participantes: Vec<String>,
}

fn es_falso(b: &bool) -> bool {
    !*b
}

/// Llamadas que llegan del teléfono, en espera de guardarse juntas (al sincronizar pueden ser cientos), y
/// candado del archivo del registro.
#[derive(Default)]
pub struct Registro {
    archivo: Mutex<()>,
    pendientes: Mutex<Vec<CallLogRow>>,
    senales: Mutex<HashMap<String, Senal>>,
}

/// Lo que se sabe de una llamada entrante por las señales del servidor.
#[derive(Default, Clone, Debug, PartialEq)]
struct Senal {
    /// Quien llama, o el grupo. Vacío si no llegó su oferta (por ejemplo, porque la llamada se hizo desde aquí).
    quien: String,
    inicio: i64,
    video: bool,
    /// Ya terminó (la oferta puede llegar así al reconectar) y por qué.
    terminada: bool,
    motivo: Option<String>,
}

impl Registro {
    fn senal(&self, id: &str) -> Senal {
        self.senales.lock().ok().and_then(|m| m.get(id).cloned()).unwrap_or_default()
    }

    /// Junta lo que dice una señal con lo que ya se sabía de esa llamada.
    fn anotar_senal(&self, id: String, nueva: Senal) {
        let Ok(mut m) = self.senales.lock() else { return };
        if m.len() > 500 {
            m.clear();
        }
        let e = m.entry(id).or_default();
        if e.quien.is_empty() {
            e.quien = nueva.quien;
        }
        if e.inicio == 0 {
            e.inicio = nueva.inicio;
        }
        e.video |= nueva.video;
        e.terminada |= nueva.terminada;
        if nueva.motivo.is_some() {
            e.motivo = nueva.motivo;
        }
    }
}

/// Cómo terminó una llamada entrante que no se contestó en esta copia.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Desenlace {
    Perdida,
    ContestadaEnOtro,
    RechazadaEnOtro,
}

impl Desenlace {
    /// Según el motivo que manda el servidor al terminar la llamada.
    fn de_motivo(motivo: Option<&str>) -> Self {
        match motivo {
            Some("accepted_elsewhere" | "screened_elsewhere" | "device_switch") => Self::ContestadaEnOtro,
            Some("rejected_elsewhere") => Self::RechazadaEnOtro,
            _ => Self::Perdida,
        }
    }
}

/// Llamadas que se guardan por cuenta y las que se mandan a la interfaz.
const MAX_GUARDADAS: usize = 3000;
const MAX_VISTA: usize = 600;

fn snapshot(perfil: &str, st: &CallState) -> CallSnapshot {
    if let Some(a) = &st.active {
        let phase = if a.connected_at.is_some() {
            "connected"
        } else if a.incoming {
            "connecting"
        } else {
            "outgoing"
        };
        return CallSnapshot {
            perfil: perfil.into(),
            phase: phase.into(),
            peer: Some(a.peer.clone()),
            muted: a.muted,
            elapsed_ms: a.connected_at.map(|t| t.elapsed().as_millis() as u64).unwrap_or(0),
            sonando: st.incoming.is_some(),
            video: false,
            estado: a.estado,
        };
    }
    if let Some(inc) = &st.incoming {
        return CallSnapshot {
            perfil: perfil.into(),
            phase: "incoming".into(),
            peer: Some(quien_llama(inc)),
            sonando: true,
            video: con_camara(inc),
            ..Default::default()
        };
    }
    CallSnapshot { perfil: perfil.into(), phase: "idle".into(), ..Default::default() }
}

/// Avisa a la interfaz del estado de llamadas de esta cuenta.
pub fn emit_state(app: &AppHandle, wa: &WaState) {
    let snap = match wa.calls.lock() {
        Ok(st) => snapshot(&wa.id, &st),
        Err(_) => return,
    };
    let _ = app.emit("call-state", snap);
}

fn log_path(wa: &WaState) -> PathBuf {
    wa.dir.join("calls.jsonl")
}

/// Llamadas guardadas, de la más antigua a la más reciente.
fn leer(ruta: &Path) -> Vec<CallLogRow> {
    let Ok(texto) = std::fs::read_to_string(ruta) else { return Vec::new() };
    texto.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// Qué tanto dice cada resultado, para cuando dos fuentes cuentan distinto la misma llamada.
fn peso(resultado: &str) -> u8 {
    match resultado {
        "conectada" => 4,
        "rechazada" => 3,
        "perdida" | "sin_respuesta" => 2,
        "fallida" => 1,
        _ => 0,
    }
}

/// De dónde salió una fila, según su identificador.
#[derive(PartialEq)]
enum Fuente {
    /// Las primeras versiones no lo guardaban.
    SinId,
    /// `h:`, el registro de llamadas que manda el teléfono al vincular.
    Historial,
    /// `m:`, los avisos de llamada perdida que hay dentro de los chats.
    Mensajes,
    /// Identificador de la llamada, igual en todos los dispositivos.
    Real,
}

fn fuente(id: &str) -> Fuente {
    match id {
        "" => Fuente::SinId,
        _ if id.starts_with("h:") => Fuente::Historial,
        _ if id.starts_with("m:") => Fuente::Mensajes,
        _ => Fuente::Real,
    }
}

/// Cuántas llamadas se agregaron y cuántas ya estaban y cambiaron.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Cambios {
    pub nuevas: usize,
    pub cambiadas: usize,
}

impl Cambios {
    fn total(self) -> usize {
        self.nuevas + self.cambiadas
    }
}

/// Agrega llamadas al registro sin repetir: la misma llamada puede venir de aquí y del teléfono.
fn unir(filas: &mut Vec<CallLogRow>, nuevas: Vec<CallLogRow>, misma_persona: impl Fn(&str, &str) -> bool) -> Cambios {
    let mut por_id: HashMap<String, usize> =
        filas.iter().enumerate().filter(|(_, f)| !f.id.is_empty()).map(|(i, f)| (f.id.clone(), i)).collect();
    let mut cambios = Cambios::default();
    for n in nuevas {
        let donde = por_id.get(&n.id).copied().filter(|_| !n.id.is_empty()).or_else(|| {
            // Dos fuentes distintas cuentan la misma llamada con otro identificador: se reconoce por persona y hora
            // (las primeras versiones anotaban la hora en que terminó). De una misma fuente son llamadas distintas,
            // aunque sean seguidas.
            let lejos = |f: &CallLogRow| (f.ts - n.ts).abs().min((f.ts - f.duration_secs as i64 - n.ts).abs());
            filas
                .iter()
                .enumerate()
                .filter(|(_, f)| {
                    f.incoming == n.incoming
                        && lejos(f) <= 90
                        && (n.id.is_empty() || fuente(&f.id) != fuente(&n.id))
                        && misma_persona(&f.peer, &n.peer)
                })
                .min_by_key(|(_, f)| lejos(f))
                .map(|(i, _)| i)
        });
        match donde {
            Some(i) => {
                let e = &filas[i];
                let duration_secs = e.duration_secs.max(n.duration_secs);
                let (resultado, en_otro) =
                    if peso(&n.resultado) > peso(&e.resultado) { (n.resultado, n.en_otro) } else { (e.resultado.clone(), e.en_otro) };
                let junta = CallLogRow {
                    peer: if e.peer.is_empty() { n.peer } else { e.peer.clone() },
                    incoming: e.incoming,
                    missed: duration_secs == 0
                        && match resultado.as_str() {
                            "perdida" => true,
                            "" => e.missed || n.missed,
                            _ => false,
                        },
                    // Interesa cuándo empezó: la hora más temprana, salvo en las primeras versiones (hora final).
                    ts: if n.ts <= 0 {
                        e.ts
                    } else if e.ts <= 0 || e.id.is_empty() {
                        n.ts
                    } else {
                        e.ts.min(n.ts)
                    },
                    duration_secs,
                    en_otro: duration_secs == 0 && en_otro,
                    id: if fuente(&e.id) == Fuente::SinId || fuente(&n.id) == Fuente::Real { n.id } else { e.id.clone() },
                    video: e.video || n.video,
                    resultado,
                    participantes: if n.participantes.is_empty() { e.participantes.clone() } else { n.participantes },
                };
                if junta != *e {
                    if !junta.id.is_empty() {
                        por_id.insert(junta.id.clone(), i);
                    }
                    filas[i] = junta;
                    cambios.cambiadas += 1;
                }
            }
            None => {
                if !n.id.is_empty() {
                    por_id.insert(n.id.clone(), filas.len());
                }
                filas.push(n);
                cambios.nuevas += 1;
            }
        }
    }
    if cambios.total() > 0 {
        filas.sort_by_key(|f| f.ts);
        if filas.len() > MAX_GUARDADAS {
            filas.drain(..filas.len() - MAX_GUARDADAS);
        }
    }
    cambios
}

/// Guarda llamadas en el registro de la cuenta y avisa a la interfaz si algo cambió.
pub fn registrar(app: &AppHandle, wa: &WaState, nuevas: Vec<CallLogRow>) -> Cambios {
    if nuevas.is_empty() {
        return Cambios::default();
    }
    let cambios = {
        let Ok(_candado) = wa.registro.archivo.lock() else { return Cambios::default() };
        let ruta = log_path(wa);
        let mut filas = leer(&ruta);
        let misma = |a: &str, b: &str| a == b || wa.prefs.equivalente_de(a).as_deref() == Some(b);
        let cambios = unir(&mut filas, nuevas, misma);
        if cambios.total() > 0 {
            let mut texto = String::new();
            for f in &filas {
                if let Ok(l) = serde_json::to_string(f) {
                    texto.push_str(&l);
                    texto.push('\n');
                }
            }
            if let Err(e) = crate::media::escribir_entero(&ruta, texto.as_bytes()) {
                eprintln!("[wchat] [{}] no se pudo guardar el registro de llamadas: {e}", wa.id);
                return Cambios::default();
            }
        }
        cambios
    };
    if cambios.total() > 0 {
        let _ = app.emit("call-log-changed", serde_json::json!({ "perfil": wa.id }));
    }
    cambios
}

/// Una llamada que llega del teléfono: se junta con las demás y se guardan todas tras una pausa corta.
pub fn encolar(app: &AppHandle, wa: &Arc<WaState>, fila: CallLogRow) {
    let primera = {
        let Ok(mut p) = wa.registro.pendientes.lock() else { return };
        p.push(fila);
        p.len() == 1
    };
    if !primera {
        return;
    }
    let (app, wa) = (app.clone(), wa.clone());
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let juntas = wa.registro.pendientes.lock().map(|mut p| std::mem::take(&mut *p)).unwrap_or_default();
        let total = juntas.len();
        let _ = tokio::task::spawn_blocking(move || {
            let c = registrar(&app, &wa, juntas);
            crate::registro::anotar(format!("[{}] llamadas del teléfono: {total} recibidas, {} nuevas, {} actualizadas", wa.id, c.nuevas, c.cambiadas));
        })
        .await;
    });
}

/// Pasa un registro de llamada del teléfono al formato de aquí. `None` si no dice con quién fue.
pub fn fila_de_registro(
    id: Option<&str>,
    saliente: bool,
    creador: Option<&str>,
    r: &CallLogRecord,
    respaldo_ts: i64,
    es_propio: impl Fn(&str) -> bool,
) -> Option<CallLogRow> {
    let texto = |s: &Option<String>| s.as_deref().map(sin_dispositivo).filter(|s| !s.is_empty());
    let mut participantes: Vec<String> =
        r.participants.iter().filter_map(|p| texto(&p.user_jid)).filter(|j| !es_propio(j)).collect();
    participantes.dedup();
    let grupo = texto(&r.group_jid);
    let creador = creador.map(sin_dispositivo).filter(|c| !c.is_empty() && !es_propio(c));
    let peer = grupo.clone().or_else(|| if saliente { None } else { creador }).or_else(|| participantes.first().cloned())?;
    let segundos = |t: i64| if t > 100_000_000_000 { t / 1000 } else { t };
    let ts = r.start_time.filter(|t| *t > 0).map(segundos).unwrap_or(respaldo_ts);
    let duration_secs = r.duration.unwrap_or(0).max(0) as u64;
    // 0 conectada · 1 rechazada · 2 cancelada · 3 contestada en otro dispositivo · 4 perdida · 5 inválida ·
    // 6 no disponible · 7 programada · 8 fallida · 9 abandonada · 10 en curso
    let resultado = match r.call_result.as_ref().map(|c| c.to_i32()) {
        Some(0) | Some(3) | Some(10) => "conectada",
        _ if duration_secs > 0 => "conectada",
        Some(1) => "rechazada",
        Some(5) | Some(7) | Some(8) => "fallida",
        Some(2) | Some(4) | Some(6) | Some(9) if saliente => "sin_respuesta",
        Some(2) | Some(4) | Some(6) | Some(9) => "perdida",
        _ => "",
    };
    let id = id.or(r.call_id.as_deref()).filter(|s| !s.is_empty()).map(str::to_string);
    Some(CallLogRow {
        incoming: !saliente,
        missed: resultado == "perdida",
        ts,
        duration_secs,
        id: id.unwrap_or_else(|| format!("h:{ts}:{peer}")),
        video: r.is_video.unwrap_or(false),
        resultado: resultado.to_string(),
        en_otro: false,
        // Solo interesan en las de grupo (o con varias personas a la vez).
        participantes: if grupo.is_some() || participantes.len() > 1 { participantes } else { Vec::new() },
        peer,
    })
}

/// Llamada que viene como mensaje dentro del historial de un chat. Así se guardan las perdidas.
pub fn fila_de_mensaje(info: &WebMessageInfo, chat: &str) -> Option<CallLogRow> {
    let saliente = info.key.from_me == Some(true);
    let registro = info.message.as_option().and_then(|m| m.get_base_message().call_log_messsage.as_option());
    let (resultado, video, duration_secs, participantes) = if let Some(l) = registro {
        // 0 conectada · 1 perdida · 2 fallida · 3 rechazada · 4 contestada en otro dispositivo · 5 en curso ·
        // 6 y 7 silenciada (no molestar, número desconocido)
        let resultado = match l.call_outcome.as_ref().map(|o| o.to_i32()) {
            Some(0) | Some(4) | Some(5) => "conectada",
            Some(2) => "fallida",
            Some(3) => "rechazada",
            _ if saliente => "sin_respuesta",
            _ => "perdida",
        };
        let personas: Vec<String> = l.participants.iter().filter_map(|p| p.jid.as_deref()).map(sin_dispositivo).collect();
        (resultado, l.is_video.unwrap_or(false), l.duration_secs.unwrap_or(0).max(0) as u64, personas)
    } else {
        // 40/41 perdida de voz o video · 45/46 de grupo · 169/170 silenciada por ser de un desconocido
        match info.message_stub_type.as_ref().map(|t| t.to_i32()) {
            Some(40 | 45 | 169) => ("perdida", false, 0, Vec::new()),
            Some(41 | 46 | 170) => ("perdida", true, 0, Vec::new()),
            _ => return None,
        }
    };
    let ts = info.message_timestamp.unwrap_or(0) as i64;
    if ts <= 0 || chat.is_empty() {
        return None;
    }
    Some(CallLogRow {
        peer: chat.to_string(),
        incoming: !saliente,
        missed: resultado == "perdida" && duration_secs == 0,
        ts,
        duration_secs,
        id: format!("m:{}", info.key.id.as_deref().unwrap_or_default()),
        video,
        resultado: resultado.to_string(),
        en_otro: false,
        participantes: if chat.ends_with("@g.us") { participantes } else { Vec::new() },
    })
}

/// ¿Este identificador es de la cuenta? (su número o su identificador nuevo)
pub fn es_propio(client: &Client, jid: &str) -> bool {
    [client.pn(), client.lid()].into_iter().flatten().any(|j| j.to_non_ad().to_string() == jid)
}

/// Pide al teléfono el registro de llamadas completo de la cuenta.
pub async fn sincronizar(wa: &WaState) -> Result<(), String> {
    let client = client_of(wa)?;
    let informe = client
        .resync_app_state([WAPatchName::Regular], AppStateResyncMode::Snapshot)
        .await
        .map_err(|e| format!("No se pudo sincronizar con tu teléfono: {e}"))?;
    if !informe.all_synced() {
        return Err("Tu teléfono no respondió. Revisa que tenga internet e inténtalo otra vez.".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn llamadas_sincronizar(state: State<'_, Perfiles>, perfil: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    sincronizar(&wa).await
}

/// Olvida el registro (al cerrar sesión).
pub fn olvidar(wa: &WaState) {
    if let Ok(mut p) = wa.registro.pendientes.lock() {
        p.clear();
    }
    if let Ok(_candado) = wa.registro.archivo.lock() {
        let _ = std::fs::remove_file(log_path(wa));
    }
}

fn client_of(wa: &WaState) -> Result<Arc<Client>, String> {
    wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())
}

/// Vigila la llamada: marca cuándo hay audio, sigue el estado del video y registra la llamada al terminar.
fn spawn_monitor(app: AppHandle, wa: Arc<WaState>) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let mut changed = false;
            let finished: Option<(CallLogRow, bool)> = {
                let Ok(mut st) = wa.calls.lock() else { return };
                let Some(a) = st.active.as_mut() else { return };
                let ended = matches!(a.handle.phase(), Some(CallPhase::Ended) | None);
                if !ended {
                    if a.connected_at.is_none() && a.handle.media_connected() {
                        a.connected_at = Some(Instant::now());
                        changed = true;
                    }
                    changed |= a.revisar_video();
                    None
                } else {
                    let duration = a.connected_at.map(|t| t.elapsed().as_secs()).unwrap_or(0);
                    let row = CallLogRow {
                        peer: sin_dispositivo(&a.peer),
                        incoming: a.incoming,
                        ts: crate::now_secs() - duration as i64,
                        duration_secs: duration,
                        id: a.handle.call_id().to_string(),
                        resultado: match (a.connected_at.is_some(), a.incoming) {
                            (true, _) => "conectada",
                            (false, true) => "fallida",
                            (false, false) => "sin_respuesta",
                        }
                        .into(),
                        video: a.fue_video,
                        ..Default::default()
                    };
                    a.video.apagar();
                    if let Some(r) = a.video.resumen() {
                        crate::registro::anotar(format!("[{}] video de la llamada: {r}", wa.id));
                    }
                    st.active = None;
                    Some((row, st.incoming.is_some()))
                }
            };
            if let Some((row, sonando)) = finished {
                registrar(&app, &wa, vec![row.clone()]);
                let _ = app.emit(
                    "call-state",
                    CallSnapshot {
                        perfil: wa.id.clone(),
                        phase: "ended".into(),
                        peer: Some(row.peer.clone()),
                        elapsed_ms: row.duration_secs * 1000,
                        sonando,
                        ..Default::default()
                    },
                );
                return;
            }
            if changed {
                emit_state(&app, &wa);
            }
        }
    });
}

impl ActiveCall {
    /// Pone al día el estado del video según la librería. Devuelve si cambió.
    fn revisar_video(&mut self) -> bool {
        let ahora = EstadoVideo::de(&self.handle);
        self.fue_video |= ahora.hay_video();
        std::mem::replace(&mut self.estado, ahora) != ahora
    }
}

fn begin_call(app: &AppHandle, wa: &Arc<WaState>, handle: CallHandle, peer: String, incoming: bool, video: Arc<Puente>) {
    if let Ok(mut st) = wa.calls.lock() {
        let mut a = ActiveCall {
            handle: handle.clone(),
            peer,
            incoming,
            connected_at: None,
            muted: false,
            video: video.clone(),
            estado: EstadoVideo::default(),
            fue_video: false,
            pedido: None,
        };
        a.revisar_video();
        st.active = Some(a);
    }
    // Ya anotada: los avisos se comparan con la llamada en curso.
    escuchar_avisos(app.clone(), wa.clone(), &handle, video);
    emit_state(app, wa);
    spawn_monitor(app.clone(), wa.clone());
}

/// Lo que la librería avisa durante la llamada: qué necesita del video, cómo está la red y qué hace la otra persona.
fn escuchar_avisos(app: AppHandle, wa: Arc<WaState>, handle: &CallHandle, video: Arc<Puente>) {
    let Some(mut avisos) = handle.take_events() else { return };
    let id = handle.call_id().to_string();
    tauri::async_runtime::spawn(async move {
        while let Ok(aviso) = avisos.recv().await {
            match aviso {
                CallEvent::VideoKeyframeNeeded => video.pedir_clave(),
                CallEvent::OutboundMediaDropped { video_access_units, .. } if video_access_units > 0 => video.atasco(),
                CallEvent::RtcpReceived { reports_video: true, report_blocks, .. } => video.informe(&report_blocks),
                CallEvent::PeerVideoStateChanged { state, upgrade_token, .. } => {
                    {
                        let Ok(mut st) = wa.calls.lock() else { return };
                        let Some(a) = st.active.as_mut().filter(|a| a.handle.call_id() == id) else { return };
                        a.pedido = upgrade_token.filter(|_| state.is_upgrade_request());
                        a.revisar_video();
                    }
                    emit_state(&app, &wa);
                }
                CallEvent::MediaSetupFailed(e) => crate::registro::anotar(format!("[{}] llamada sin conexión: {e}", wa.id)),
                _ => {}
            }
        }
    });
}

/// Escucha las señales de llamada tal como llegan. La librería no cuenta por qué terminó una llamada que llega ya
/// terminada (la PC estaba apagada), y sin ese motivo una contestada en el teléfono parecería perdida. Corre antes
/// de que la librería las reparta, así que el motivo ya está cuando llega su aviso.
struct OidoLlamadas(Weak<WaState>);

impl EventHandler for OidoLlamadas {
    fn handle_event(&self, event: Arc<Event>) {
        let Event::RawNode(nodo) = event.as_ref() else { return };
        if nodo.tag() != "call" {
            return;
        }
        if let (Some(wa), Some((id, senal))) = (self.0.upgrade(), leer_senal(nodo.get())) {
            wa.registro.anotar_senal(id, senal);
        }
    }

    fn interest(&self) -> EventInterest {
        EventInterest::of(&[EventKind::RawNode])
    }
}

/// Empieza a escuchar las señales de llamada; deja de hacerlo al soltar lo que devuelve.
pub fn escuchar(client: &Arc<Client>, wa: &Arc<WaState>) -> (Subscription, RawNodeLease) {
    (client.subscribe_handler(Arc::new(OidoLlamadas(Arc::downgrade(wa)))), client.acquire_raw_node_forwarding())
}

/// Quien llama, o el grupo. En las llamadas de grupo el remitente es un identificador interno (`…@call`).
fn remitente(de: String, grupo: Option<String>, creador: Option<String>) -> String {
    sin_dispositivo(&grupo.or(creador.filter(|_| de.ends_with("@call"))).unwrap_or(de))
}

fn quien_llama(call: &IncomingCall) -> String {
    let (grupo, creador) = match &call.action {
        CallAction::Offer { group_jid, call_creator, .. } => (group_jid.as_ref().map(|j| j.to_string()), Some(call_creator.to_string())),
        _ => (None, None),
    };
    remitente(call.from.to_string(), grupo, creador)
}

fn inicio_de(call: &IncomingCall) -> i64 {
    call.timestamp.as_ref().map(|t| t.as_secs()).unwrap_or_else(crate::now_secs)
}

/// Lee una oferta (`<offer>`) o el final (`<terminate>`) de una llamada: su identificador y lo que se sabe de ella.
fn leer_senal(nodo: &NodeRef<'_>) -> Option<(String, Senal)> {
    let hijo = ["offer", "offer_notice", "terminate"].iter().find_map(|t| nodo.get_optional_child(t))?;
    let texto = |n: &NodeRef<'_>, clave: &str| n.attrs().optional_string(clave).map(|v| v.into_owned()).filter(|v| !v.is_empty());
    let id = texto(hijo, "call-id")?;
    if hijo.tag() == "terminate" {
        return Some((id, Senal { terminada: true, motivo: texto(hijo, "reason"), ..Default::default() }));
    }
    let terminada = texto(hijo, "is_call_ended").as_deref() == Some("1");
    let motivo = match hijo.get_optional_child("terminate_hint") {
        Some(h) => texto(h, "terminate_reason"),
        None => texto(hijo, "terminate_reason"),
    };
    Some((
        id,
        Senal {
            quien: remitente(texto(nodo, "from").unwrap_or_default(), texto(hijo, "group-jid"), texto(hijo, "call-creator")),
            inicio: nodo.attrs().optional_unix_time("t").unwrap_or(0),
            video: hijo.get_optional_child("video").is_some() || texto(hijo, "media").as_deref() == Some("video"),
            terminada,
            motivo: motivo.filter(|_| terminada),
        },
    ))
}

/// Señales de llamada que reparte la librería. Solo suena una oferta que siga en pie; al terminar, se cierra el
/// aviso y queda en el registro. Las demás (contestó, cambio de red…) las usa la librería.
pub fn on_senal(app: &AppHandle, wa: &WaState, call: IncomingCall) {
    let hora = inicio_de(&call);
    match &call.action {
        // Llegó atrasada, al reconectar: ya no se puede contestar. La anota `sin_contestar`.
        CallAction::Offer { .. } if call.offline => {}
        CallAction::Offer { call_id, .. } => {
            let (id, de) = (call_id.clone(), quien_llama(&call));
            if !wa.registro.senal(&id).terminada {
                on_incoming(app, wa, call);
            }
            // Ya había terminado, o colgaron mientras se preparaba el aviso.
            let senal = wa.registro.senal(&id);
            if senal.terminada {
                cerrar_entrante(app, wa, &de, &id, hora, Desenlace::de_motivo(senal.motivo.as_deref()));
            }
        }
        CallAction::Terminate { call_id, reason, .. } => {
            let sonaba = wa.calls.lock().is_ok_and(|st| st.incoming.as_ref().is_some_and(|i| i.action.call_id() == call_id.as_str()));
            let senal = wa.registro.senal(call_id);
            let como = Desenlace::de_motivo(reason.as_deref());
            // Una que llegó atrasada y que se acaba de contestar en el teléfono deja de ser perdida.
            if sonaba || (!senal.quien.is_empty() && como != Desenlace::Perdida) {
                cerrar_entrante(app, wa, &call.from.to_string(), call_id, hora, como);
            }
        }
        _ => {}
    }
}

/// La librería avisa que una llamada quedó sin contestar. Si llegó atrasada, al reconectar, pudo contestarse en el
/// teléfono (o seguir sonando ahí): se espera su final antes de darla por perdida.
pub fn sin_contestar(app: &AppHandle, wa: &Arc<WaState>, c: &MissedCall) {
    let (de, id, ts) = (c.from.to_string(), c.call_id.clone(), c.timestamp.as_secs());
    let cerrar = move |app: &AppHandle, wa: &WaState, de: &str, id: &str| {
        let motivo = wa.registro.senal(id).motivo;
        cerrar_entrante(app, wa, de, id, ts, Desenlace::de_motivo(motivo.as_deref()));
    };
    if matches!(c.reason, MissedReason::Offline) && !wa.registro.senal(&id).terminada {
        let espera = (ts + 60 - crate::now_secs()).clamp(5, 60) as u64;
        let (app, wa) = (app.clone(), wa.clone());
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_secs(espera)).await;
            let _ = tokio::task::spawn_blocking(move || cerrar(&app, &wa, &de, &id)).await;
        });
    } else {
        cerrar(app, wa, &de, &id);
    }
}

/// Cierra una llamada entrante que no se contestó aquí: deja de sonar y queda en el registro. Puede llegar dos veces
/// por la misma llamada (la señal y el aviso de la librería); la segunda no cambia nada.
pub fn cerrar_entrante(app: &AppHandle, wa: &WaState, de: &str, call_id: &str, ts: i64, como: Desenlace) {
    let sonaba = {
        let Ok(mut st) = wa.calls.lock() else { return };
        // Si se contestó aquí, la anota `spawn_monitor` al terminar.
        if st.active.as_ref().is_some_and(|a| a.handle.call_id() == call_id) {
            return;
        }
        if st.incoming.as_ref().is_some_and(|i| i.action.call_id() == call_id) {
            st.incoming.take()
        } else {
            None
        }
    };
    if sonaba.is_some() {
        emit_state(app, wa);
    }
    let senal = wa.registro.senal(call_id);
    let (de, inicio, video) = match sonaba.as_deref() {
        Some(i) => (quien_llama(i), inicio_de(i), es_video(i)),
        None => (
            if senal.quien.is_empty() { de.to_string() } else { senal.quien },
            if senal.inicio > 0 { senal.inicio } else { ts },
            senal.video,
        ),
    };
    let fila = entrante_cerrada(&de, call_id, inicio, video, como);
    let peer = fila.peer.clone();
    let nueva = registrar(app, wa, vec![fila]).nuevas > 0;
    // Al encender la PC no hace falta avisar de las de hace horas: quedan en la lista.
    let reciente = crate::now_secs() - inicio < 6 * 3600;
    if nueva && reciente && como == Desenlace::Perdida && app.state::<Perfiles>().avisos.load(Ordering::Relaxed) {
        let _ = app.notification().builder().title("Llamada perdida").body(format!("De {}", crate::nombre_visible(wa, &peer))).show();
    }
}

fn entrante_cerrada(de: &str, call_id: &str, inicio: i64, video: bool, como: Desenlace) -> CallLogRow {
    CallLogRow {
        peer: sin_dispositivo(de),
        incoming: true,
        missed: como == Desenlace::Perdida,
        ts: inicio,
        id: call_id.to_string(),
        video,
        resultado: match como {
            Desenlace::Perdida => "perdida",
            Desenlace::ContestadaEnOtro => "conectada",
            Desenlace::RechazadaEnOtro => "rechazada",
        }
        .into(),
        en_otro: como != Desenlace::Perdida,
        ..Default::default()
    }
}

fn es_video(call: &IncomingCall) -> bool {
    matches!(call.action, CallAction::Offer { is_video: true, .. })
}

/// ¿Se puede contestar con video? Las de grupo se contestan solo con voz.
fn con_camara(call: &IncomingCall) -> bool {
    es_video(call) && call.group.is_none() && !matches!(call.action, CallAction::Offer { group_jid: Some(_), .. })
}

/// Llamada entrante recibida desde la librería: se guarda y se avisa a la interfaz.
fn on_incoming(app: &AppHandle, wa: &WaState, call: IncomingCall) {
    let peer = quien_llama(&call);
    let (de_video, video) = (es_video(&call), con_camara(&call));
    if let Ok(mut st) = wa.calls.lock() {
        st.incoming = Some(Arc::new(call));
    }
    emit_state(app, wa);
    let _ = app.emit("call-incoming", serde_json::json!({ "perfil": wa.id, "peer": peer, "video": video }));
    if !app.state::<Perfiles>().avisos.load(Ordering::Relaxed) {
        return;
    }
    let quien = crate::nombre_visible(wa, &peer);
    let mut cuerpo = format!("De {quien}");
    if app.state::<Perfiles>().cantidad() > 1 {
        cuerpo = format!("{cuerpo} · {}", wa.nombre_cuenta());
    }
    let _ = app
        .notification()
        .builder()
        .title(if de_video { "Videollamada entrante" } else { "Llamada entrante" })
        .body(cuerpo)
        .show();
}

#[tauri::command]
pub fn call_state(state: State<'_, Perfiles>, perfil: String) -> Result<CallSnapshot, String> {
    let wa = state.cuenta(&perfil)?;
    let st = wa.calls.lock().map_err(|_| "estado bloqueado".to_string())?;
    Ok(snapshot(&wa.id, &st))
}

#[tauri::command]
pub async fn call_start(
    app: AppHandle,
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    video: bool,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    {
        let st = wa.calls.lock().map_err(|_| "estado bloqueado".to_string())?;
        if st.active.is_some() {
            return Err("Ya hay una llamada en curso".into());
        }
    }
    let client = client_of(&wa)?;
    let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
    if video && !jid.is_pn() && !jid.is_lid() {
        return Err("Las videollamadas son de una persona a otra".into());
    }
    let mic = audio::start_mic()?;
    let spk = audio::start_speaker()?;
    let puente = Arc::new(Puente::default());
    let voip = client.voip();
    let mut llamada = voip.call(&jid).audio_opus(mic, spk);
    if video {
        let (camara, pantalla) = puente.extremos();
        llamada = llamada.video(camara, pantalla);
    }
    let handle = llamada.start().await.map_err(|e| e.to_string())?;
    begin_call(&app, &wa, handle, chat, false, puente);
    Ok(())
}

/// Saca la llamada entrante pendiente de la cuenta.
fn tomar_entrante(wa: &WaState) -> Result<Arc<IncomingCall>, String> {
    let mut st = wa.calls.lock().map_err(|_| "estado bloqueado".to_string())?;
    st.incoming.take().ok_or_else(|| "No hay llamadas entrantes".to_string())
}

/// Cuelga la llamada en curso, en la cuenta que sea: el micrófono y la cámara son de una sola a la vez.
async fn colgar_la_actual(perfiles: &Perfiles) {
    for wa in perfiles.todos() {
        let activa = |wa: &WaState| wa.calls.lock().ok().and_then(|st| st.active.as_ref().map(|a| a.handle.clone()));
        let Some(h) = activa(&wa) else { continue };
        let _ = h.terminate().await;
        // Quien la vigila la anota en el registro y la quita.
        for _ in 0..10 {
            if activa(&wa).is_none() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

/// Contesta la llamada que suena. En una videollamada, `camara` dice si se contesta con la cámara encendida; apagada,
/// de todos modos se ve a la otra persona.
#[tauri::command]
pub async fn call_accept(app: AppHandle, state: State<'_, Perfiles>, perfil: String, camara: bool) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let inc = tomar_entrante(&wa)?;
    let client = client_of(&wa)?;
    colgar_la_actual(&state).await;
    let mic = audio::start_mic()?;
    let spk = audio::start_speaker()?;
    let peer = quien_llama(&inc);
    let puente = Arc::new(Puente::default());
    let voip = client.voip();
    let mut llamada = voip.accept(&inc).audio_opus(mic, spk);
    let video = con_camara(&inc);
    if video {
        let (lente, pantalla) = puente.extremos();
        llamada = llamada.video(lente, pantalla);
    }
    let handle = llamada.start().await.map_err(|e| e.to_string())?;
    if video && !camara {
        puente.apagar();
        if let Err(e) = handle.stop_video().await {
            crate::registro::anotar(format!("[{}] no se avisó que la cámara está apagada: {e}", wa.id));
        }
    }
    begin_call(&app, &wa, handle, peer, true, puente);
    Ok(())
}

/// Enciende o apaga nuestra cámara en la llamada. En una de voz, encenderla le pide a la otra persona pasar a video.
#[tauri::command]
pub async fn call_video(app: AppHandle, state: State<'_, Perfiles>, perfil: String, encender: bool) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    poner_camara(&app, &wa, encender).await
}

async fn poner_camara(app: &AppHandle, wa: &WaState, encender: bool) -> Result<(), String> {
    let (handle, puente, pedido) = {
        let mut st = wa.calls.lock().map_err(|_| "estado bloqueado".to_string())?;
        let a = st.active.as_mut().ok_or("No hay una llamada activa")?;
        (a.handle.clone(), a.video.clone(), a.pedido.take())
    };
    let hecho = if encender {
        video::encender(&handle, &puente, pedido).await
    } else {
        puente.apagar();
        handle.stop_video().await
    };
    if let Some(a) = wa.calls.lock().map_err(|_| "estado bloqueado".to_string())?.active.as_mut() {
        a.revisar_video();
    }
    emit_state(app, wa);
    hecho.map_err(|e| e.to_string())
}

/// La ventana se cerró y la app sigue junto al reloj: la llamada continúa, pero sin cámara, porque ya no se ve que está
/// encendida.
pub fn al_ocultar(app: &AppHandle) {
    app.state::<video::Prueba>().poner(false);
    for wa in app.state::<Perfiles>().todos() {
        if wa.calls.lock().is_ok_and(|st| st.active.as_ref().is_some_and(|a| a.estado.camara)) {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = poner_camara(&app, &wa, false).await;
            });
        }
    }
}

#[tauri::command]
pub async fn call_reject(app: AppHandle, state: State<'_, Perfiles>, perfil: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let inc = tomar_entrante(&wa)?;
    let client = client_of(&wa)?;
    let _ = client.voip().reject(&inc).await;
    registrar(
        &app,
        &wa,
        vec![CallLogRow {
            peer: quien_llama(&inc),
            incoming: true,
            ts: inicio_de(&inc),
            id: inc.action.call_id().to_string(),
            video: es_video(&inc),
            resultado: "rechazada".into(),
            ..Default::default()
        }],
    );
    emit_state(&app, &wa);
    Ok(())
}

#[tauri::command]
pub async fn call_hangup(state: State<'_, Perfiles>, perfil: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let handle = {
        let st = wa.calls.lock().map_err(|_| "estado bloqueado".to_string())?;
        st.active.as_ref().map(|a| a.handle.clone())
    };
    if let Some(h) = handle {
        let _ = h.terminate().await;
    }
    Ok(())
}

#[tauri::command]
pub async fn call_mute(
    app: AppHandle,
    state: State<'_, Perfiles>,
    perfil: String,
    muted: bool,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let handle = {
        let st = wa.calls.lock().map_err(|_| "estado bloqueado".to_string())?;
        st.active
            .as_ref()
            .map(|a| a.handle.clone())
            .ok_or_else(|| "No hay una llamada activa".to_string())?
    };
    handle.set_muted(muted).await.map_err(|e| e.to_string())?;
    {
        let mut st = wa.calls.lock().map_err(|_| "estado bloqueado".to_string())?;
        if let Some(a) = st.active.as_mut() {
            a.muted = muted;
        }
    }
    emit_state(&app, &wa);
    Ok(())
}

#[tauri::command]
pub fn call_log(state: State<'_, Perfiles>, perfil: String) -> Result<Vec<CallLogRow>, String> {
    let wa = state.cuenta(&perfil)?;
    let mut filas = {
        let _candado = wa.registro.archivo.lock().map_err(|_| "registro bloqueado".to_string())?;
        leer(&log_path(&wa))
    };
    filas.reverse();
    filas.truncate(MAX_VISTA);
    Ok(filas)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use whatsapp_rust::waproto::whatsapp::call_log_record::{CallResult, ParticipantInfo};

    const YO: &str = "5215500000000@s.whatsapp.net";
    const ANA: &str = "5215511111111@s.whatsapp.net";

    fn registro(resultado: CallResult, inicio: i64, duracion: i64, con: &[&str]) -> CallLogRecord {
        let mut r = CallLogRecord::default();
        r.call_result = Some(resultado);
        r.start_time = Some(inicio);
        r.duration = Some(duracion);
        r.participants = con
            .iter()
            .map(|j| {
                let mut p = ParticipantInfo::default();
                p.user_jid = Some(j.to_string());
                p
            })
            .collect();
        r
    }

    #[test]
    fn lee_las_llamadas_del_telefono() {
        let propio = |j: &str| j == YO;
        // Saliente: la persona sale de los participantes, no de quien llamó (la propia cuenta).
        let f = fila_de_registro(Some("A"), true, Some(YO), &registro(CallResult::CONNECTED, 1_700_000_000, 65, &[YO, ANA]), 5, propio).unwrap();
        assert_eq!((f.peer.as_str(), f.incoming, f.missed, f.ts, f.duration_secs, f.resultado.as_str()), (ANA, false, false, 1_700_000_000, 65, "conectada"));
        assert!(f.participantes.is_empty());
        // Entrante sin contestar; la hora puede venir en milisegundos.
        let f = fila_de_registro(Some("B"), false, Some("5215511111111:4@s.whatsapp.net"), &registro(CallResult::MISSED, 1_700_000_100_000, 0, &[]), 5, propio).unwrap();
        assert_eq!((f.peer.as_str(), f.incoming, f.missed, f.ts), (ANA, true, true, 1_700_000_100));
        // Saliente que nadie contestó: no es "perdida".
        let f = fila_de_registro(Some("C"), true, None, &registro(CallResult::MISSED, 1_700_000_200, 0, &[ANA]), 5, propio).unwrap();
        assert_eq!((f.missed, f.resultado.as_str()), (false, "sin_respuesta"));
        // De grupo.
        let mut g = registro(CallResult::CONNECTED, 1_700_000_300, 30, &[YO, ANA]);
        g.group_jid = Some("123-456@g.us".into());
        let f = fila_de_registro(None, false, Some(ANA), &g, 5, propio).unwrap();
        assert_eq!((f.peer.as_str(), f.participantes.len(), f.id.as_str()), ("123-456@g.us", 1, "h:1700000300:123-456@g.us"));
        // Sin nadie a quien atribuirla no se guarda.
        assert!(fila_de_registro(Some("D"), true, Some(YO), &registro(CallResult::CONNECTED, 1, 1, &[YO]), 5, propio).is_none());
    }

    #[test]
    fn no_repite_la_misma_llamada() {
        let igual = |a: &str, b: &str| a == b;
        let base = CallLogRow { peer: ANA.into(), incoming: true, ts: 1000, ..Default::default() };
        // Guardada por una versión anterior: sin identificador y con la hora en que terminó.
        let mut filas = vec![CallLogRow { ts: 1060, duration_secs: 60, ..base.clone() }];
        let del_telefono = CallLogRow { id: "X".into(), resultado: "conectada".into(), duration_secs: 58, ..base.clone() };
        assert_eq!(unir(&mut filas, vec![del_telefono.clone()], igual), Cambios { nuevas: 0, cambiadas: 1 });
        assert_eq!(filas.len(), 1);
        assert_eq!((filas[0].id.as_str(), filas[0].ts, filas[0].duration_secs), ("X", 1000, 60));
        // Otra vez la misma: nada cambia.
        assert_eq!(unir(&mut filas, vec![CallLogRow { duration_secs: 60, ..del_telefono }], igual).total(), 0);
        // Contestada aquí y anotada como perdida por el teléfono: se queda como contestada.
        assert_eq!(unir(&mut filas, vec![CallLogRow { id: "X".into(), missed: true, resultado: "perdida".into(), ..base.clone() }], igual).total(), 0);
        // Dos llamadas seguidas de la misma persona son distintas, y quedan por hora.
        let otra = |id: &str, ts: i64| CallLogRow { id: id.into(), ts, ..base.clone() };
        assert_eq!(unir(&mut filas, vec![otra("Z", 1020), otra("Y", 900)], igual).nuevas, 2);
        assert_eq!(filas.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["Y", "X", "Z"]);
    }

    #[test]
    fn cada_llamada_entrante_queda_con_su_desenlace() {
        let igual = |a: &str, b: &str| a == b;
        let mut filas = Vec::new();
        let fila = |id: &str, t: i64, como| entrante_cerrada("5215511111111:4@s.whatsapp.net", id, t, false, como);
        // Perdida: la misma puede avisarse dos veces y solo cuenta una (un solo aviso).
        assert_eq!(unir(&mut filas, vec![fila("A", 1000, Desenlace::Perdida)], igual).nuevas, 1);
        assert_eq!(unir(&mut filas, vec![fila("A", 1030, Desenlace::Perdida)], igual).total(), 0);
        assert_eq!((filas[0].peer.as_str(), filas[0].missed, filas[0].ts, filas[0].en_otro), (ANA, true, 1000, false));
        // Se sabe después que se contestó en el teléfono: deja de ser perdida.
        assert_eq!(unir(&mut filas, vec![fila("A", 1030, Desenlace::ContestadaEnOtro)], igual), Cambios { nuevas: 0, cambiadas: 1 });
        assert_eq!((filas[0].missed, filas[0].en_otro, filas[0].resultado.as_str(), filas[0].ts), (false, true, "conectada", 1000));
        // Y al revés: rechazada aquí, y quien llamó cuelga después.
        unir(&mut filas, vec![CallLogRow { missed: false, resultado: "rechazada".into(), ..fila("B", 5000, Desenlace::Perdida) }], igual);
        assert_eq!(unir(&mut filas, vec![fila("B", 5000, Desenlace::Perdida)], igual).total(), 0);
        assert!(!filas[1].missed);
        // Al volver a vincular llega la duración real.
        unir(&mut filas, vec![CallLogRow { duration_secs: 80, ..fila("A", 1000, Desenlace::ContestadaEnOtro) }], igual);
        assert_eq!((filas[0].duration_secs, filas[0].en_otro), (80, false));

        assert_eq!(Desenlace::de_motivo(Some("accepted_elsewhere")), Desenlace::ContestadaEnOtro);
        assert_eq!(Desenlace::de_motivo(Some("rejected_elsewhere")), Desenlace::RechazadaEnOtro);
        assert_eq!(Desenlace::de_motivo(Some("timeout")), Desenlace::Perdida);
        assert_eq!(Desenlace::de_motivo(None), Desenlace::Perdida);
    }

    #[test]
    fn lee_por_que_termino_una_llamada() {
        use whatsapp_rust::wacore_binary::builder::NodeBuilder;
        let leer = |hijo: whatsapp_rust::wacore_binary::Node| {
            let n = NodeBuilder::new("call").attr("from", "5215511111111@s.whatsapp.net").attr("id", "1").attr("t", "1700000000").children([hijo]).build();
            leer_senal(&n.as_node_ref())
        };
        // Suena ahora mismo, de video.
        let (id, s) = leer(NodeBuilder::new("offer").attr("call-id", "AB").children([NodeBuilder::new("video").build()]).build()).unwrap();
        assert_eq!((id.as_str(), s), ("AB", Senal { quien: ANA.into(), inicio: 1_700_000_000, video: true, terminada: false, motivo: None }));
        // Ya se contestó en el teléfono mientras la PC estaba apagada.
        let (_, s) = leer(NodeBuilder::new("offer").attr("call-id", "AB").attr("is_call_ended", "1").attr("terminate_reason", "accepted_elsewhere").build()).unwrap();
        assert_eq!((s.terminada, s.motivo.as_deref()), (true, Some("accepted_elsewhere")));
        // El motivo también puede venir en un hijo.
        let pista = NodeBuilder::new("terminate_hint").attr("terminate_reason", "rejected_elsewhere").build();
        let (_, s) = leer(NodeBuilder::new("offer").attr("call-id", "AB").attr("is_call_ended", "1").attr("terminate_reason", "timeout").children([pista]).build()).unwrap();
        assert_eq!(s.motivo.as_deref(), Some("rejected_elsewhere"));
        // Final de una llamada que sonaba: conserva cuándo empezó.
        let r = Registro::default();
        r.anotar_senal("AB".into(), Senal { quien: ANA.into(), inicio: 1_700_000_000, video: true, ..Default::default() });
        let (id, s) = leer(NodeBuilder::new("terminate").attr("call-id", "AB").attr("reason", "accepted_elsewhere").build()).unwrap();
        r.anotar_senal(id, s);
        assert_eq!(
            r.senal("AB"),
            Senal { quien: ANA.into(), inicio: 1_700_000_000, video: true, terminada: true, motivo: Some("accepted_elsewhere".into()) }
        );
        // En una llamada de grupo interesa el grupo; si no lo dice, quién la empezó.
        let interno = || "AB@call".to_string();
        assert_eq!(remitente(interno(), Some("1203@g.us".into()), Some("5215511111111:3@s.whatsapp.net".into())), "1203@g.us");
        assert_eq!(remitente(interno(), None, Some("5215511111111:3@s.whatsapp.net".into())), ANA);
        assert_eq!(remitente("5215511111111:3@s.whatsapp.net".into(), None, Some("otro@lid".into())), ANA);
        // Otras señales no dicen nada del final.
        assert!(leer(NodeBuilder::new("transport").attr("call-id", "AB").build()).is_none());
    }

    #[test]
    fn las_perdidas_del_historial_pasan_al_registro() {
        use whatsapp_rust::waproto::whatsapp::web_message_info::StubType;
        let mut info = WebMessageInfo::default();
        info.key.get_or_insert_default().id = Some("K1".into());
        info.message_timestamp = Some(2000);
        assert!(fila_de_mensaje(&info, ANA).is_none());
        info.message_stub_type = Some(StubType::CALL_MISSED_VIDEO);
        let f = fila_de_mensaje(&info, ANA).unwrap();
        assert_eq!((f.peer.as_str(), f.incoming, f.missed, f.video, f.ts, f.id.as_str()), (ANA, true, true, true, 2000, "m:K1"));
        // Si ya estaba por su identificador real, es la misma.
        let igual = |a: &str, b: &str| a == b;
        let mut filas = vec![entrante_cerrada(ANA, "REAL", 2010, true, Desenlace::Perdida)];
        assert_eq!(unir(&mut filas, vec![f.clone()], igual).nuevas, 0);
        assert_eq!((filas.len(), filas[0].id.as_str()), (1, "REAL"));
        // Dos llamadas seguidas de la misma persona son dos, y cada fuente las reconoce.
        let otra = |id: &str, ts| CallLogRow { id: id.into(), ts, ..f.clone() };
        let mut filas = Vec::new();
        assert_eq!(unir(&mut filas, vec![otra("m:K1", 2000), otra("m:K2", 2050)], igual).nuevas, 2);
        assert_eq!(unir(&mut filas, vec![otra("h:1", 2002), otra("h:2", 2051)], igual).nuevas, 0);
        unir(&mut filas, vec![otra("B", 2049), otra("A", 1999)], igual);
        assert_eq!(filas.iter().map(|f| (f.id.as_str(), f.ts)).collect::<Vec<_>>(), [("A", 1999), ("B", 2049)]);
    }
}
