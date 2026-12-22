// Wchat: cliente de escritorio para Windows. Backend en Rust (whatsapp-rust para el protocolo
// y el emparejamiento por QR), interfaz en Tauri con efecto de vidrio (Mica/Acrylic
// en Windows). Todo se guarda en este equipo. Puede tener varias cuentas abiertas a la vez.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tauri::webview::{PermissionKind, PermissionResponse};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_notification::NotificationExt;
use whatsapp_rust::prelude::*;
use whatsapp_rust::features::{ChatActivity, PresenceStatus};
use whatsapp_rust::protobuf::Enumeration;
use whatsapp_rust::wacore::stanza::groups::GroupNotificationAction;
use whatsapp_rust::wacore::types::call::ElsewhereOutcome;
use whatsapp_rust::wacore::types::events::{Event, EventKind, LazyHistorySync, Receipt as Recibo};
use whatsapp_rust::wacore::types::presence::ReceiptType;
use whatsapp_rust::waproto::whatsapp::message::protocol_message::Type as TipoProtocolo;

use extras::{ENTREGADO, ENVIADO, REPRODUCIDO, VISTO};
use whatsapp_rust::{AppStateResyncMode, EventDelivery, ProfilePictureRequest, ProfilePictureTarget, ProfilePictureType, WAPatchName};

mod acciones;
mod anclar;
mod actualizaciones;
mod audio;
mod calls;
mod chats;
mod extras;
mod files;
mod fondo;
mod links;
mod media;
mod menciones;
mod perfiles;
mod prefs;
mod rapidos;
mod registro;
mod search;
mod stickers;
mod store;
mod video;
mod voice;

use perfiles::{ListaPerfiles, Perfiles, WaState};
use search::{Hit, Search};
use store::{ChatRow, Msg, Store};

/// Identificador de la app (el mismo de tauri.conf.json): Windows lo usa para las notificaciones.
#[cfg_attr(not(windows), allow(dead_code))]
const APP_ID: &str = "mx.com.prismn.wchat";

/// Último estado conocido de una cuenta: la interfaz lo pide al cargar para no perder un QR ya emitido.
#[derive(Serialize, Clone, Default)]
pub struct Snapshot {
    state: String,
    detail: String,
    qr_svg: String,
    ttl_secs: u64,
}

#[derive(Serialize, Clone)]
struct QrPayload {
    perfil: String,
    svg: String,
    ttl_secs: u64,
}

#[derive(Serialize, Clone)]
struct StatusPayload {
    perfil: String,
    state: String,
    detail: String,
}

#[derive(Serialize, Clone)]
struct SyncPayload {
    perfil: String,
    imported: usize,
    /// Mensajes nuevos por conversación: la interfaz recarga el chat abierto solo si cambió.
    chats: std::collections::HashMap<String, usize>,
}

#[derive(Serialize, Clone)]
struct MensajePayload {
    perfil: String,
    msg: Msg,
    silenciado: bool,
}

#[derive(Serialize, Clone)]
struct NombrePayload {
    perfil: String,
    jid: String,
    name: String,
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn qr_svg(code: &str) -> String {
    use qrcode::{QrCode, render::svg};
    match QrCode::new(code.as_bytes()) {
        Ok(qr) => qr
            .render::<svg::Color>()
            .min_dimensions(256, 256)
            .quiet_zone(true)
            .build(),
        Err(_) => String::new(),
    }
}

fn status(app: &AppHandle, wa: &WaState, state: &str, detail: impl Into<String>) {
    let detail = detail.into();
    eprintln!("[wchat] [{}] {state}: {detail}", wa.id);
    if let Ok(mut snap) = wa.snapshot.lock() {
        snap.state = state.into();
        snap.detail = detail.clone();
    }
    let _ = app.emit(
        "wa-status",
        StatusPayload {
            perfil: wa.id.clone(),
            state: state.into(),
            detail,
        },
    );
}

/// Registra el AppUserModelID en el usuario actual (HKCU, sin permisos de administrador)
/// para que Windows acepte y muestre las notificaciones de la app.
#[cfg(windows)]
fn register_app_id() {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let key = format!(r"HKCU\Software\Classes\AppUserModelId\{APP_ID}");
    let res = std::process::Command::new("reg")
        .args(["add", &key, "/v", "DisplayName", "/t", "REG_SZ", "/d", "Wchat", "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    if let Err(e) = res {
        eprintln!("[wchat] no se pudo registrar el identificador de notificaciones: {e}");
    }
}

#[cfg(not(windows))]
fn register_app_id() {}

/// Efecto de vidrio del sistema en Windows 11 (Mica); en versiones anteriores, Acrylic.
#[cfg(windows)]
fn apply_system_glass(win: &tauri::WebviewWindow) {
    if window_vibrancy::apply_mica(win, Some(false)).is_err() {
        let _ = window_vibrancy::apply_acrylic(win, Some((240, 244, 250, 120)));
    }
}

#[cfg(not(windows))]
fn apply_system_glass(_win: &tauri::WebviewWindow) {}

/// Convierte el historial que entrega el teléfono en mensajes locales.
/// Se ejecuta en un hilo bloqueante porque descomprime y decodifica mucho dato.
///
/// `bajo_pedido`: respuesta del teléfono a "mensajes anteriores" de un chat; trae mensajes viejos, no el estado
/// actual del chat (sin leer, archivado…), así que eso no se toca. Devuelve los mensajes nuevos en total y por chat.
fn import_history(
    lazy: LazyHistorySync,
    store: &Store,
    search: &Search,
    pref_store: &prefs::PrefsStore,
    extras: &extras::ExtrasStore,
    bajo_pedido: bool,
) -> (usize, std::collections::HashMap<String, usize>, Vec<calls::CallLogRow>) {
    let mut stream = lazy.stream();
    let mut fresh: Vec<Msg> = Vec::new();
    let mut llamadas: Vec<calls::CallLogRow> = Vec::new();
    let mut por_chat: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    while let Ok(Some(conv)) = stream.next_conversation() {
        if let Some(name) = conv.name.as_deref() {
            pref_store.set_name(&conv.id, name);
        }
        if let Some(pn) = conv.pn_jid.as_deref() {
            pref_store.set_lid_pn(&conv.id, pn);
        }
        // La misma persona puede tener ya su chat guardado con el otro identificador (número o LID).
        let conv_chat = canonico_guardado(store, pref_store, &conv.id, conv.pn_jid.clone());
        let mut canon: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        canon.insert(conv.id.clone(), conv_chat.clone());
        if bajo_pedido {
            por_chat.entry(conv_chat.clone()).or_insert(0);
        } else {
            // Estado del chat en el teléfono: sin leer, archivado, fijado y silenciado.
            let sin_leer = conv.unread_count.unwrap_or(0).max(u32::from(conv.marked_as_unread == Some(true)));
            pref_store.set_no_leidos(&conv_chat, sin_leer);
            if let Some(a) = conv.archived {
                pref_store.set_archivado(&conv_chat, a);
            }
            if let Some(t) = conv.pinned.filter(|t| *t > 0) {
                pref_store.set_fijado(&conv_chat, Some(t as u64));
            }
            if let Some(fin) = conv.mute_end_time {
                // u64::MAX es "siempre"; cero, que ya no está silenciado.
                if fin > 0 {
                    pref_store.set_silencio(&conv_chat, true, i64::try_from(fin).ok().map(segundos));
                }
            }
        }
        for hm in &conv.messages {
            let info = &hm.message;
            if let (Some(pn), Some(quien)) = (
                info.push_name.as_deref(),
                info.key.participant.as_deref().or(info.key.remote_jid.as_deref()),
            ) {
                if info.key.from_me != Some(true) {
                    pref_store.set_push_name(&prefs::sin_dispositivo(quien), pn);
                }
            }
            let Some(id) = info.key.id.clone() else { continue };
            let crudo = info.key.remote_jid.clone().unwrap_or_else(|| conv.id.clone());
            let chat = canon
                .entry(crudo.clone())
                .or_insert_with(|| canonico_guardado(store, pref_store, &crudo, None))
                .clone();
            if let Some(f) = calls::fila_de_mensaje(info, &chat) {
                llamadas.push(f);
                continue;
            }
            let Some(contenido) = info.message.as_option() else { continue };
            let Some(ex) = media::extraer(contenido) else { continue };
            let from_me = info.key.from_me.unwrap_or(false);
            let sender = if from_me {
                String::new()
            } else {
                prefs::sin_dispositivo(&info.key.participant.clone().unwrap_or_else(|| chat.clone()))
            };
            if from_me {
                if let Some(st) = info.status.as_ref() {
                    let nivel = match st.to_i32() {
                        2 => ENVIADO,
                        3 => ENTREGADO,
                        4 => VISTO,
                        5 => REPRODUCIDO,
                        _ => 0,
                    };
                    if nivel > 0 {
                        extras.subir_estado(&id, nivel);
                    }
                }
            } else if let Some(vb) = info.verified_biz_name.as_deref().filter(|v| !v.trim().is_empty()) {
                pref_store.set_push_name(&sender, vb);
            }
            for r in &info.reactions {
                if let (Some(texto), Some(k)) = (r.text.as_deref(), r.key.as_option()) {
                    let quien = if k.from_me == Some(true) {
                        String::new()
                    } else {
                        prefs::sin_dispositivo(k.participant.as_deref().or(k.remote_jid.as_deref()).unwrap_or(""))
                    };
                    extras.reaccion(&id, &quien, texto);
                }
            }
            let msg = Msg {
                id,
                chat,
                sender,
                from_me,
                text: ex.texto,
                ts: info.message_timestamp.unwrap_or(0) as i64,
                media: ex.media,
                cita: media::cita(contenido),
                ..Default::default()
            };
            if store.insert(&msg).unwrap_or(false) {
                *por_chat.entry(msg.chat.clone()).or_insert(0) += 1;
                fresh.push(msg);
            }
        }
    }
    // Resto del historial: nombres de perfil y los contactos de la agenda del teléfono.
    if let Ok(resto) = stream.remainder() {
        for pn in &resto.pushnames {
            if let (Some(id), Some(nombre)) = (pn.id.as_deref(), pn.pushname.as_deref()) {
                pref_store.set_push_name(id, nombre);
            }
        }
        for c in &resto.inline_contacts {
            let nombre = c
                .full_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .or(c.first_name.as_deref().filter(|s| !s.trim().is_empty()));
            if let Some(nombre) = nombre {
                for id in [c.pn_jid.as_deref(), c.lid_jid.as_deref()].into_iter().flatten() {
                    pref_store.set_name(id, nombre);
                }
            }
            if let (Some(pn), Some(lid)) = (c.pn_jid.as_deref(), c.lid_jid.as_deref()) {
                pref_store.set_lid_pn(lid, pn);
            }
        }
    }
    let imported = fresh.len();
    let _ = search.add_many(&fresh);
    (imported, por_chat, llamadas)
}

/// Una hora que puede venir en milisegundos o en segundos, en segundos.
fn segundos(t: i64) -> i64 {
    if t > 100_000_000_000 {
        t / 1000
    } else {
        t
    }
}

/// Lo que se le pide al teléfono al vincular: el historial completo del último año (como la app de Windows, no
/// solo lo reciente) y poder pedirle después los mensajes anteriores de un chat. Solo cuenta al vincular.
fn props_historial() -> whatsapp_rust::wacore::store::DevicePropsOverride {
    let historial = whatsapp_rust::wacore::store::device::default_history_sync_config()
        .with_full_sync_days_limit(365)
        .with_on_demand_ready(true)
        .with_complete_on_demand_ready(true);
    whatsapp_rust::wacore::store::DevicePropsOverride::new()
        .with_require_full_sync(true)
        .with_history_sync_config(historial)
}

/// "+52 155 1234 5678" a partir de los dígitos del número (igual que en la lista de chats).
fn formato_numero(digitos: &str) -> String {
    if digitos.len() > 10 && digitos.is_ascii() {
        let (cc, resto) = digitos.split_at(digitos.len() - 10);
        format!("+{cc} {} {} {}", &resto[..3], &resto[3..6], &resto[6..])
    } else {
        format!("+{digitos}")
    }
}

/// Nombre con el que se muestra a alguien: el de la agenda, el de perfil o su número.
fn nombre_visible(wa: &WaState, jid: &str) -> String {
    if let Some(n) = wa.prefs.nombre(jid) {
        return n;
    }
    match wa.prefs.telefono(jid) {
        Some(t) => formato_numero(&t),
        None if jid.ends_with("@g.us") => "Grupo".into(),
        None => "Contacto".into(),
    }
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let cut: String = text.chars().take(max).collect();
        format!("{cut}…")
    }
}

/// Descarga una imagen pública (foto de perfil) con límite de tamaño y de tiempo.
fn descargar_url(url: &str) -> Option<Vec<u8>> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(6)))
        .build();
    let agente = ureq::Agent::new_with_config(config);
    let mut resp = agente.get(url).call().ok()?;
    resp.body_mut().with_config().limit(3 * 1024 * 1024).read_to_vec().ok()
}

/// Foto de perfil para el aviso, guardada en la carpeta de la cuenta (se renueva una vez al día).
async fn foto_para_aviso(wa: &WaState, client: &Client, jid: &str) -> Option<PathBuf> {
    let dir = wa.dir.join("fotos");
    let nombre: String = jid.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let ruta = dir.join(format!("{nombre}.jpg"));
    let reciente = std::fs::metadata(&ruta)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|e| e < Duration::from_secs(24 * 3600));
    if reciente {
        return Some(ruta);
    }
    let url = buscar_url_foto(client, jid).await.ok().flatten()?;
    let datos = tokio::task::spawn_blocking(move || descargar_url(&url)).await.ok().flatten()?;
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::write(&ruta, datos).ok()?;
    Some(ruta)
}

/// Muestra el aviso. En Windows se usa el aviso nativo con la foto en círculo; si falla, el del plugin.
fn mostrar_aviso(app: &AppHandle, titulo: &str, cuerpo: &str, foto: Option<&Path>) {
    #[cfg(windows)]
    {
        use tauri_winrt_notification::{IconCrop, Sound, Toast};
        let mut toast = Toast::new(APP_ID).title(titulo).text1(cuerpo).sound(Some(Sound::Default));
        if let Some(f) = foto {
            toast = toast.icon(f, IconCrop::Circular, "");
        }
        if toast.show().is_ok() {
            return;
        }
    }
    let aviso = app.notification().builder().title(titulo).body(cuerpo);
    #[cfg(not(windows))]
    let aviso = match foto {
        Some(f) => aviso.icon(f.to_string_lossy().into_owned()),
        None => aviso,
    };
    let _ = aviso.show();
}

/// Aviso por un mensaje entrante: nombre del contacto (o del grupo y de quién escribió), el texto
/// y la foto de perfil. No avisa si esa conversación ya está abierta en pantalla, ni si los avisos
/// están apagados en Configuración. Con varias cuentas, dice de cuál llegó.
async fn avisar_mensaje(app: AppHandle, wa: Arc<WaState>, msg: Msg) {
    if wa.prefs.is_muted(&msg.chat) {
        return;
    }
    // Lo archivado no avisa, salvo que te mencionen.
    if wa.prefs.is_archivado(&msg.chat) && !menciones::me_menciona(&wa, &msg.text) {
        return;
    }
    let (activa, cantidad, enfocada) = {
        let perfiles = app.state::<Perfiles>();
        if !perfiles.avisos.load(Ordering::Relaxed) {
            return;
        }
        (perfiles.activo_id() == wa.id, perfiles.cantidad(), perfiles.focused.load(Ordering::Relaxed))
    };
    let open_chat = wa.active_chat.lock().map(|c| c.clone()).unwrap_or(None);
    if enfocada && activa && open_chat.as_deref() == Some(msg.chat.as_str()) {
        return;
    }
    let resumen = menciones::para_aviso(&wa, &msg.resumen());
    let (mut titulo, cuerpo) = if msg.chat.ends_with("@g.us") {
        (nombre_visible(&wa, &msg.chat), format!("{}: {resumen}", nombre_visible(&wa, &msg.sender)))
    } else {
        (nombre_visible(&wa, &msg.chat), resumen)
    };
    if cantidad > 1 {
        titulo = format!("{titulo} · {}", wa.nombre_cuenta());
    }
    let foto = match wa.cliente() {
        Some(c) => tokio::time::timeout(Duration::from_secs(5), foto_para_aviso(&wa, &c, &msg.chat))
            .await
            .ok()
            .flatten(),
        None => None,
    };
    mostrar_aviso(&app, &titulo, &truncate(&cuerpo, 160), foto.as_deref());
}

/// Completa la relación número ↔ identificador nuevo de los chats y de quienes escriben en los grupos,
/// con lo que ya sabe la librería. Así se muestran nombres y números aunque el chat use el identificador nuevo.
async fn completar_identidades(app: AppHandle, wa: Arc<WaState>, client: Arc<Client>) {
    if wa.completando.swap(true, Ordering::SeqCst) {
        wa.pendiente.store(true, Ordering::SeqCst);
        return;
    }
    loop {
        wa.pendiente.store(false, Ordering::SeqCst);
        let store = wa.store.clone();
        let jids = tokio::task::spawn_blocking(move || store.jids_conocidos()).await.unwrap_or_default();
        let mut nuevos = 0usize;
        for j in jids {
            let j = prefs::sin_dispositivo(&j);
            if !(j.ends_with("@lid") || j.ends_with("@s.whatsapp.net")) {
                continue;
            }
            let Ok(jid) = j.parse::<Jid>() else { continue };
            if let Ok(Some(e)) = client.get_lid_pn_entry(&jid).await {
                let lid = format!("{}@lid", e.lid);
                let pn = format!("{}@s.whatsapp.net", e.phone_number);
                if wa.prefs.set_lid_pn(&lid, &pn) {
                    nuevos += 1;
                }
            }
        }
        if nuevos > 0 {
            eprintln!("[wchat] [{}] {nuevos} números nuevos para identificadores", wa.id);
            let _ = app.emit(
                "wa-names",
                NombrePayload { perfil: wa.id.clone(), jid: String::new(), name: String::new() },
            );
        }
        if !wa.pendiente.load(Ordering::SeqCst) {
            break;
        }
    }
    let (a2, w2) = (app.clone(), wa.clone());
    let _ = tokio::task::spawn_blocking(move || unir_duplicados(&a2, &w2)).await;
    wa.completando.store(false, Ordering::SeqCst);
}

/// Conversación donde se guarda un mensaje de chat individual. La misma persona puede llegar con su número
/// o con su identificador nuevo (LID): se usa la conversación que ya existe para no partirla en dos, también
/// con lo que se envía desde el teléfono.
fn chat_canonico(wa: &WaState, chat: &str, alt: Option<String>) -> String {
    canonico_guardado(&wa.store, &wa.prefs, chat, alt)
}

/// Chat donde se guarda una conversación individual: si no tiene archivo con este identificador pero sí con el
/// otro de la misma persona (número o LID), se usa ese, para no partir la conversación en dos.
fn canonico_guardado(store: &Store, pref_store: &prefs::PrefsStore, chat: &str, alt: Option<String>) -> String {
    if !(chat.ends_with("@lid") || chat.ends_with("@s.whatsapp.net")) || store.existe(chat) {
        return chat.to_string();
    }
    let otro = alt.map(|a| prefs::sin_dispositivo(&a)).or_else(|| pref_store.equivalente_de(chat));
    match otro {
        Some(o) if o != chat && store.existe(&o) => o,
        _ => chat.to_string(),
    }
}

/// Une las conversaciones repetidas de una misma persona (su número y su identificador nuevo) en la del
/// identificador nuevo, que es la que usa el teléfono.
fn unir_duplicados(app: &AppHandle, wa: &WaState) {
    let pares: Vec<(String, String)> = wa.prefs.snapshot().lid_pn.into_iter().collect();
    for (lid, pn) in pares {
        if !(wa.store.existe(&lid) && wa.store.existe(&pn)) {
            continue;
        }
        match wa.store.unir(&pn, &lid) {
            Ok(movidos) => {
                let _ = wa.search.eliminar_chat(&pn);
                let _ = wa.search.add_many(&movidos);
                wa.prefs.mover_chat(&pn, &lid);
                if let Ok(mut m) = wa.por_leer.lock() {
                    if let Some(v) = m.remove(&pn) {
                        m.entry(lid.clone()).or_default().extend(v);
                    }
                }
                eprintln!("[wchat] [{}] chat unido: {} mensajes", wa.id, movidos.len());
                let _ = app.emit("wa-unido", serde_json::json!({ "perfil": wa.id, "de": pn, "a": lid }));
            }
            Err(e) => eprintln!("[wchat] [{}] no se pudo unir un chat: {e}", wa.id),
        }
    }
}

/// Eventos que atiende la app. Los demás ni siquiera entran a la cola.
const EVENTOS: [EventKind; 20] = [
    EventKind::ArchiveUpdate,
    EventKind::CallEndedElsewhere,
    EventKind::CallLogHistory,
    EventKind::CallLogSync,
    EventKind::ChatPresence,
    EventKind::ContactUpdate,
    EventKind::FavoriteStickerUpdate,
    EventKind::GroupUpdate,
    EventKind::HistorySync,
    EventKind::IncomingCall,
    EventKind::MarkChatAsReadUpdate,
    EventKind::MissedCall,
    EventKind::MuteUpdate,
    EventKind::NewsletterLiveUpdate,
    EventKind::PinUpdate,
    EventKind::Presence,
    EventKind::QuickReplyUpdate,
    EventKind::Receipt,
    EventKind::RemoveRecentStickerUpdate,
    EventKind::ServerAck,
];

/// La librería descarta los eventos que no caben en la cola, y la suya es de 256: al sincronizar la agenda o al
/// reconectar tras muchas horas llegan miles de golpe, mensajes incluidos. Con esta no se pierde ninguno.
const ENTREGA: EventDelivery = EventDelivery::BoundedConcurrent { capacity: 65_536, max_concurrency: 16 };

/// Lo que no viene dentro de los chats y se pide completo una vez por cuenta, con su colección.
const PARTES: [(&str, WAPatchName); 5] = [
    ("contactos", WAPatchName::CriticalUnblockLow),
    ("llamadas", WAPatchName::Regular),
    ("rapidos", WAPatchName::Regular),
    ("silenciados", WAPatchName::RegularHigh),
    ("stickers", WAPatchName::RegularLow),
];

/// Versión del repaso. Se sube cuando se corrige cómo se reciben esos datos, para que las cuentas ya vinculadas se
/// pongan al día una vez. 2: antes se perdían los que no cabían en la cola.
const REPASO: u32 = 2;

/// Pide completo lo que falte de `PARTES`. Lo que falla se vuelve a intentar unas pocas veces, cada vez con más
/// espera (el servidor se molesta si se le pide seguido), y después hasta que se abra otra vez la app.
async fn repasar_cuenta(app: AppHandle, wa: Arc<WaState>, client: Arc<Client>) {
    let falta = |parte: &str| !wa.prefs.repasado(parte, REPASO);
    if !PARTES.iter().any(|(p, _)| falta(p)) || wa.repasando.swap(true, Ordering::SeqCst) {
        return;
    }
    let antes = wa.prefs.cuantos_nombres();
    // Al conectar llegan primero los mensajes pendientes.
    for espera in [15, 120, 1800, 7200] {
        tokio::time::sleep(Duration::from_secs(espera)).await;
        // Colecciones ya pedidas completas en esta vuelta: las partes que comparten una no la piden otra vez.
        let mut pedidas: Vec<WAPatchName> = Vec::new();
        for (parte, coleccion) in PARTES {
            if !falta(parte) {
                continue;
            }
            if parte != "stickers" && pedidas.contains(&coleccion) {
                wa.prefs.set_repasado(parte, REPASO);
                registro::anotar(format!("[{}] repaso de {parte}: completo (junto con otra parte)", wa.id));
                continue;
            }
            // Se cerró la sesión: la siguiente hace su propio repaso.
            if !wa.cliente().is_some_and(|c| Arc::ptr_eq(&c, &client)) {
                return;
            }
            let resultado = if parte == "stickers" {
                stickers::sincronizar(&app, &wa).await.map(|n| format!("completo, {n} favoritos"))
            } else {
                match client.resync_app_state([coleccion], AppStateResyncMode::Snapshot).await {
                    Ok(informe) if informe.all_synced() => Ok("completo".to_string()),
                    Ok(_) => Err("incompleto".to_string()),
                    Err(e) => Err(format!("falló: {e}")),
                }
            };
            if resultado.is_ok() {
                wa.prefs.set_repasado(parte, REPASO);
                if parte != "stickers" {
                    pedidas.push(coleccion);
                }
            }
            let (Ok(texto) | Err(texto)) = resultado;
            registro::anotar(format!("[{}] repaso de {parte}: {texto}", wa.id));
            if parte == "rapidos" {
                // Los eventos se atienden un momento después de pedirlos; solo se anota cuántas hay.
                tokio::time::sleep(Duration::from_secs(5)).await;
                registro::anotar(format!("[{}] respuestas rápidas de la cuenta: {}", wa.id, wa.rapidos.lista().len()));
            }
            tokio::time::sleep(Duration::from_secs(3)).await;
        }
        if !PARTES.iter().any(|(p, _)| falta(p)) {
            break;
        }
    }
    // Los nombres se guardan un momento después de llegar.
    tokio::time::sleep(Duration::from_secs(5)).await;
    registro::anotar(format!(
        "[{}] nombres de la agenda: {antes} antes, {} ahora; eventos descartados: {}",
        wa.id,
        wa.prefs.cuantos_nombres(),
        client.stats().events_dropped
    ));
    completar_identidades(app, wa, client).await;
}

/// Mantiene una cuenta conectada. Si se cierra sesión (o el teléfono la desvincula), la sesión
/// empieza de cero y vuelve el código QR. Si se elimina el perfil, se desvincula y se borra su carpeta.
/// Todo ocurre dentro de la app, sin reiniciarla, y las demás cuentas siguen conectadas.
async fn run_cuenta(app: AppHandle, wa: Arc<WaState>) {
    loop {
        if wa.eliminado.load(Ordering::SeqCst) {
            let dir = wa.dir.clone();
            status(&app, &wa, "eliminado", "Perfil eliminado");
            drop(wa);
            let _ = tokio::task::spawn_blocking(move || borrar_carpeta(&dir)).await;
            return;
        }
        if wa.reiniciar.swap(false, Ordering::SeqCst) {
            reiniciar_sesion(&app, &wa);
        }

        let ruta = wa.dir.join(wa.sesion_archivo());
        let store = match SqliteStore::open(&ruta.to_string_lossy()).await {
            Ok(s) => s,
            Err(e) => {
                status(&app, &wa, "error", format!("no se pudo abrir la sesión: {e}"));
                tokio::time::sleep(Duration::from_secs(10)).await;
                continue;
            }
        };

        let bot = Bot::builder()
            .with_backend(store)
            .with_device_props(props_historial())
            .with_event_delivery(ENTREGA)
            .on_qr_code({
                let (app, wa) = (app.clone(), wa.clone());
                move |code, timeout| {
                    let (app, wa) = (app.clone(), wa.clone());
                    async move {
                        let svg = qr_svg(&code);
                        if let Ok(mut snap) = wa.snapshot.lock() {
                            snap.qr_svg = svg.clone();
                            snap.ttl_secs = timeout.as_secs();
                        }
                        let _ = app.emit(
                            "wa-qr",
                            QrPayload {
                                perfil: wa.id.clone(),
                                svg,
                                ttl_secs: timeout.as_secs(),
                            },
                        );
                        status(&app, &wa, "pairing", "Escanea el código con tu teléfono");
                    }
                }
            })
            .on_connected({
                let (app, wa) = (app.clone(), wa.clone());
                move |client| {
                    let (app, wa) = (app.clone(), wa.clone());
                    async move {
                        status(&app, &wa, "connected", "Conectado");
                        tokio::spawn(completar_identidades(app.clone(), wa.clone(), client.clone()));
                        tokio::spawn(rapidos::revisar_negocio(app.clone(), wa.clone(), client.clone()));
                        tokio::spawn(repasar_cuenta(app, wa, client));
                    }
                }
            })
            .on_logged_out({
                let (app, wa) = (app.clone(), wa.clone());
                move |_info| {
                    let (app, wa) = (app.clone(), wa.clone());
                    async move {
                        status(&app, &wa, "logged_out", "Sesión cerrada desde el teléfono");
                        wa.reiniciar.store(true, Ordering::SeqCst);
                    }
                }
            })
            .on_event_for(&EVENTOS, {
                let (app, wa) = (app.clone(), wa.clone());
                move |event, client| {
                    let (app, wa) = (app.clone(), wa.clone());
                    async move {
                        if let Event::ContactUpdate(cu) = event.as_ref() {
                            let a = &cu.action;
                            let nombre = a
                                .full_name
                                .as_deref()
                                .filter(|s| !s.trim().is_empty())
                                .or(a.first_name.as_deref().filter(|s| !s.trim().is_empty()));
                            if let Some(nombre) = nombre {
                                let mut claves = vec![cu.jid.to_string()];
                                if let Some(pn) = a.pn_jid.as_deref() {
                                    claves.push(pn.to_string());
                                }
                                if let Some(lid) = a.lid_jid.as_deref() {
                                    claves.push(lid.to_string());
                                }
                                if let (Some(pn), Some(lid)) = (a.pn_jid.as_deref(), a.lid_jid.as_deref()) {
                                    wa.prefs.set_lid_pn(lid, pn);
                                }
                                for clave in claves {
                                    if wa.prefs.set_name(&clave, nombre) {
                                        let _ = app.emit(
                                            "wa-names",
                                            NombrePayload {
                                                perfil: wa.id.clone(),
                                                jid: clave,
                                                name: nombre.to_string(),
                                            },
                                        );
                                    }
                                }
                            }
                        }
                        if let Event::IncomingCall(call) = event.as_ref() {
                            calls::on_senal(&app, &wa, (**call).clone());
                        }
                        // Nadie contestó, o llamaron mientras no había conexión.
                        if let Event::MissedCall(c) = event.as_ref() {
                            calls::sin_contestar(&app, &wa, c);
                        }
                        // Se contestó o se rechazó en el teléfono: deja de sonar aquí y queda anotada.
                        if let Event::CallEndedElsewhere(c) = event.as_ref() {
                            let como = match c.outcome {
                                ElsewhereOutcome::Rejected => calls::Desenlace::RechazadaEnOtro,
                                _ => calls::Desenlace::ContestadaEnOtro,
                            };
                            calls::cerrar_entrante(&app, &wa, &c.from.to_string(), &c.call_id, c.timestamp.as_secs(), como);
                        }
                        // Llamadas hechas desde el teléfono: al sincronizar la cuenta y después de cada una.
                        if let Event::CallLogSync(c) = event.as_ref() {
                            let creador = c.call_creator_jid.to_string();
                            let propio = |j: &str| calls::es_propio(&client, j);
                            if let Some(f) = calls::fila_de_registro(Some(&c.call_id), c.from_me, Some(&creador), &c.record, c.timestamp.as_secs(), propio) {
                                calls::encolar(&app, &wa, f);
                            }
                        }
                        // Y las que vienen en el historial al vincular.
                        if let Event::CallLogHistory(c) = event.as_ref() {
                            let creador = c.call_creator_jid.as_ref().map(|j| j.to_string());
                            let saliente = c.from_me.unwrap_or(c.record.is_incoming == Some(false));
                            let propio = |j: &str| calls::es_propio(&client, j);
                            let ts = c.timestamp.as_ref().map(|t| t.as_secs()).unwrap_or(0);
                            if let Some(f) = calls::fila_de_registro(None, saliente, creador.as_deref(), &c.record, ts, propio).filter(|f| f.ts > 0) {
                                calls::encolar(&app, &wa, f);
                            }
                        }
                        if let Event::Receipt(r) = event.as_ref() {
                            aplicar_recibo(&app, &wa, &client, r).await;
                        }
                        if let Event::ServerAck(a) = event.as_ref() {
                            if a.class.as_deref() == Some("message") && a.error.is_none() && wa.extras.subir_estado(&a.id, ENVIADO) {
                                let _ = app.emit("wa-estado", serde_json::json!({ "perfil": wa.id, "id": a.id, "estado": ENVIADO }));
                            }
                        }
                        if let Event::Presence(p) = event.as_ref() {
                            let _ = app.emit(
                                "wa-presencia",
                                serde_json::json!({
                                    "perfil": wa.id,
                                    "jid": prefs::sin_dispositivo(&p.from.to_string()),
                                    "en_linea": matches!(p.status, PresenceStatus::Available),
                                    "ultima": p.last_seen.as_ref().map(|t| t.as_secs()),
                                }),
                            );
                        }
                        if let Event::ChatPresence(c) = event.as_ref() {
                            let estado = match &c.state {
                                ChatActivity::Typing => "escribiendo",
                                ChatActivity::RecordingAudio => "grabando",
                                _ => "",
                            };
                            let _ = app.emit(
                                "wa-escribiendo",
                                serde_json::json!({
                                    "perfil": wa.id,
                                    "chat": c.source.chat.to_string(),
                                    "quien": prefs::sin_dispositivo(&c.source.sender.to_string()),
                                    "estado": estado,
                                }),
                            );
                        }
                        if let Event::NewsletterLiveUpdate(u) = event.as_ref() {
                            // Totales de reacciones de un canal abierto, en vivo.
                            let canal = u.newsletter_jid.to_string();
                            for m in &u.messages {
                                let Some(id) = wa.extras.id_por_numero(&canal, m.server_id) else { continue };
                                let totales = m.reactions.iter().map(|r| store::Conteo { emoji: r.code.clone(), n: r.count }).collect();
                                if wa.extras.conteos(&id, totales) {
                                    let _ = app.emit("wa-cambio", serde_json::json!({ "perfil": wa.id, "chat": canal, "id": id }));
                                }
                            }
                        }
                        if let Event::FavoriteStickerUpdate(u) = event.as_ref() {
                            let fav = stickers::Favorito::desde_accion(&u.filehash, &u.action, u.timestamp.as_millis());
                            if wa.stickers.poner_favorito(fav, u.action.is_favorite.unwrap_or(false)) && !wa.stickers.en_repaso() {
                                let _ = app.emit("wa-stickers", serde_json::json!({ "perfil": wa.id }));
                            }
                        }
                        if let Event::QuickReplyUpdate(u) = event.as_ref() {
                            if wa.rapidos.aplicar(&u.id, &u.action, u.timestamp.as_millis()) {
                                let _ = app.emit("wa-rapidos", serde_json::json!({ "perfil": wa.id }));
                            }
                        }
                        if let Event::RemoveRecentStickerUpdate(u) = event.as_ref() {
                            if wa.stickers.quitar_reciente(&u.filehash, u.action.last_sticker_sent_ts) && !wa.stickers.en_repaso() {
                                let _ = app.emit("wa-stickers", serde_json::json!({ "perfil": wa.id }));
                            }
                        }
                        // Un repaso completo vuelve a traer acciones viejas de «leído» y «archivado» (un mensaje
                        // posterior ya las dejó sin efecto): el estado de los chats vino en el historial y los
                        // cambios llegan en vivo. Lo fijado sí es siempre el estado actual.
                        let ignorar = match event.as_ref() {
                            Event::MarkChatAsReadUpdate(u) => u.from_full_sync,
                            Event::ArchiveUpdate(u) => u.from_full_sync,
                            _ => false,
                        };
                        if let (false, Event::MarkChatAsReadUpdate(u)) = (ignorar, event.as_ref()) {
                            let chat = chat_canonico(&wa, &prefs::sin_dispositivo(&u.jid.to_string()), None);
                            match u.action.read {
                                Some(true) => {
                                    wa.prefs.set_no_leidos(&chat, 0);
                                    if let Ok(mut m) = wa.por_leer.lock() {
                                        m.remove(&chat);
                                    }
                                }
                                Some(false) => {
                                    wa.prefs.set_no_leidos(&chat, 1);
                                }
                                None => {}
                            }
                            let _ = app.emit("wa-chats", serde_json::json!({ "perfil": wa.id }));
                        }
                        if let (false, Event::ArchiveUpdate(u)) = (ignorar, event.as_ref()) {
                            if let Some(a) = u.action.archived {
                                wa.prefs.set_archivado(&chat_canonico(&wa, &prefs::sin_dispositivo(&u.jid.to_string()), None), a);
                                let _ = app.emit("wa-chats", serde_json::json!({ "perfil": wa.id }));
                            }
                        }
                        if let Event::PinUpdate(u) = event.as_ref() {
                            if let Some(f) = u.action.pinned {
                                let cuando = if f { Some(u.timestamp.as_secs() as u64) } else { None };
                                wa.prefs.set_fijado(&chat_canonico(&wa, &prefs::sin_dispositivo(&u.jid.to_string()), None), cuando);
                                let _ = app.emit("wa-chats", serde_json::json!({ "perfil": wa.id }));
                            }
                        }
                        if let Event::MuteUpdate(u) = event.as_ref() {
                            if let Some(m) = u.action.muted {
                                let chat = chat_canonico(&wa, &prefs::sin_dispositivo(&u.jid.to_string()), None);
                                let hasta = u.action.mute_end_timestamp.filter(|t| *t > 0).map(segundos);
                                wa.prefs.set_silencio(&chat, m, hasta);
                                let _ = app.emit("wa-names", NombrePayload { perfil: wa.id.clone(), jid: String::new(), name: String::new() });
                            }
                        }
                        if let Event::GroupUpdate(g) = event.as_ref() {
                            if let GroupNotificationAction::Subject { subject, .. } = g.action.as_ref() {
                                let asunto = subject.to_string();
                                if !asunto.trim().is_empty() && wa.prefs.set_name(&g.group_jid.to_string(), &asunto) {
                                    let _ = app.emit("wa-names", NombrePayload { perfil: wa.id.clone(), jid: g.group_jid.to_string(), name: asunto });
                                }
                            }
                        }
                        if let Event::HistorySync(lazy) = event.as_ref() {
                            let lazy: LazyHistorySync = (**lazy).clone();
                            // 6 = ON_DEMAND: mensajes anteriores de un chat que se le pidieron al teléfono.
                            let bajo_pedido = lazy.sync_type() == 6;
                            let sesion = lazy.peer_data_request_session_id().map(str::to_string);
                            if !bajo_pedido {
                                status(&app, &wa, "syncing", "Sincronizando mensajes…");
                            }
                            let (store, search, prefs, extras) =
                                (wa.store.clone(), wa.search.clone(), wa.prefs.clone(), wa.extras.clone());
                            let (imported, por_chat, llamadas) = tokio::task::spawn_blocking(move || {
                                import_history(lazy, &store, &search, &prefs, &extras, bajo_pedido)
                            })
                            .await
                            .unwrap_or_default();
                            let vistas = llamadas.len();
                            let c = calls::registrar(&app, &wa, llamadas);
                            registro::anotar(format!(
                                "[{}] historial ({}): {imported} mensajes nuevos en {} chats, {vistas} llamadas ({} nuevas)",
                                wa.id,
                                if bajo_pedido { "bajo pedido" } else { "al vincular" },
                                por_chat.len(),
                                c.nuevas
                            ));
                            if bajo_pedido {
                                let _ = app.emit(
                                    "wa-historial",
                                    serde_json::json!({ "perfil": wa.id, "sesion": sesion, "chats": por_chat }),
                                );
                            } else {
                                let _ = app.emit("wa-synced", SyncPayload { perfil: wa.id.clone(), imported, chats: por_chat });
                            }
                            tokio::spawn(completar_identidades(app.clone(), wa.clone(), client.clone()));
                            if !bajo_pedido {
                                status(&app, &wa, "connected", "Conectado");
                            }
                        }
                    }
                }
            })
            .on_message({
                let (app, wa) = (app.clone(), wa.clone());
                move |ctx| {
                    let (app, wa) = (app.clone(), wa.clone());
                    async move {
                        if let Some(alt) = ctx.info.source.sender_alt.as_ref() {
                            wa.prefs.set_lid_pn(&ctx.info.source.sender.to_string(), &alt.to_string());
                        }
                        if let Some(alt) = ctx.info.source.recipient_alt.as_ref() {
                            wa.prefs.set_lid_pn(&ctx.info.source.chat.to_string(), &alt.to_string());
                        }
                        if !ctx.info.source.is_from_me && !ctx.info.push_name.is_empty() {
                            let key = if ctx.info.source.is_group {
                                prefs::sin_dispositivo(&ctx.info.source.sender.to_string())
                            } else {
                                ctx.info.source.chat.to_string()
                            };
                            let nombre = ctx.info.push_name.to_string();
                            if wa.prefs.set_push_name(&key, &nombre) {
                                let _ = app.emit(
                                    "wa-names",
                                    NombrePayload {
                                        perfil: wa.id.clone(),
                                        jid: key,
                                        name: nombre,
                                    },
                                );
                            }
                        }
                        // Nombre verificado de las cuentas de empresa.
                        if !ctx.info.source.is_from_me {
                            if let Some(n) = ctx.info.verified_name.as_ref().and_then(|v| v.name.clone()).filter(|n| !n.trim().is_empty()) {
                                let key = if ctx.info.source.is_group {
                                    prefs::sin_dispositivo(&ctx.info.source.sender.to_string())
                                } else {
                                    ctx.info.source.chat.to_string()
                                };
                                if wa.prefs.set_push_name(&key, &n) {
                                    let _ = app.emit("wa-names", NombrePayload { perfil: wa.id.clone(), jid: key, name: n });
                                }
                            }
                        }
                        let alterno = if ctx.info.source.is_group {
                            None
                        } else if ctx.info.source.is_from_me {
                            ctx.info.source.recipient_alt.as_ref().map(|j| j.to_string())
                        } else {
                            ctx.info.source.sender_alt.as_ref().map(|j| j.to_string())
                        };
                        let chat = chat_canonico(&wa, &ctx.info.source.chat.to_string(), alterno);
                        let base = ctx.message.get_base_message();
                        // Reacción a un mensaje (no es un mensaje nuevo).
                        if let Some(r) = base.reaction_message.as_option() {
                            if let Some(id) = r.key.as_option().and_then(|k| k.id.clone()) {
                                let quien = if ctx.info.source.is_from_me {
                                    String::new()
                                } else {
                                    prefs::sin_dispositivo(&ctx.info.source.sender.to_string())
                                };
                                if wa.extras.reaccion(&id, &quien, r.text.as_deref().unwrap_or("")) {
                                    let _ = app.emit("wa-cambio", serde_json::json!({ "perfil": wa.id, "chat": chat, "id": id }));
                                }
                            }
                            return;
                        }
                        // Mensaje eliminado para todos o editado.
                        if let Some(pm) = base.protocol_message.as_option() {
                            let objetivo = pm.key.as_option().and_then(|k| k.id.clone());
                            if let (Some(t), Some(id)) = (pm.r#type.as_ref(), objetivo) {
                                if t == &TipoProtocolo::REVOKE {
                                    if wa.extras.eliminar(&id) {
                                        let _ = app.emit("wa-cambio", serde_json::json!({ "perfil": wa.id, "chat": chat, "id": id }));
                                    }
                                    return;
                                }
                                if t == &TipoProtocolo::MESSAGE_EDIT {
                                    if let Some(nuevo) = pm.edited_message.as_option().and_then(media::extraer) {
                                        if wa.extras.editar(&id, &nuevo.texto) {
                                            let _ = app.emit("wa-cambio", serde_json::json!({ "perfil": wa.id, "chat": chat, "id": id }));
                                        }
                                    }
                                    return;
                                }
                            }
                        }
                        if let Some(ex) = media::extraer(&ctx.message) {
                            let es_estado = chat == "status@broadcast";
                            let es_canal = chat.ends_with("@newsletter");
                            let msg = Msg {
                                id: ctx.info.id.to_string(),
                                chat: chat.clone(),
                                sender: prefs::sin_dispositivo(&ctx.info.source.sender.to_string()),
                                from_me: ctx.info.source.is_from_me,
                                text: ex.texto,
                                ts: ctx.info.timestamp.as_secs(),
                                media: ex.media,
                                cita: media::cita(&ctx.message),
                                // Lo que mandas desde el teléfono llega ya enviado (una palomita).
                                estado: if ctx.info.source.is_from_me { ENVIADO } else { 0 },
                                ..Default::default()
                            };
                            if es_canal {
                                // Número de la publicación en el servidor: hace falta para reaccionar a ella.
                                if let Some(n) = ctx.info.newsletter_server_id {
                                    wa.extras.servidor(&msg.chat, &msg.id, n);
                                }
                            }
                            if wa.store.insert(&msg).unwrap_or(false) {
                                let _ = wa.search.add(&msg);
                                if msg.from_me {
                                    wa.extras.subir_estado(&msg.id, ENVIADO);
                                } else if !es_estado && !es_canal {
                                    wa.prefs.sumar_no_leido(&msg.chat);
                                    if let Ok(mut m) = wa.por_leer.lock() {
                                        m.entry(msg.chat.clone()).or_default().push((msg.id.clone(), msg.sender.clone()));
                                    }
                                }
                                let _ = app.emit(
                                    "wa-message",
                                    MensajePayload {
                                        perfil: wa.id.clone(),
                                        msg: msg.clone(),
                                        silenciado: wa.prefs.is_muted(&msg.chat),
                                    },
                                );
                                // Mencionan a alguien que todavía no se conoce: se averigua su número.
                                let sin_conocer = msg.chat.ends_with("@g.us")
                                    && menciones::identificadores(&msg.text)
                                        .iter()
                                        .any(|j| j.ends_with("@lid") && wa.prefs.nombre(j).is_none() && wa.prefs.telefono(j).is_none());
                                if sin_conocer {
                                    if let Some(c) = wa.cliente() {
                                        tokio::spawn(completar_identidades(app.clone(), wa.clone(), c));
                                    }
                                }
                                if !msg.from_me && !es_estado && !es_canal {
                                    tokio::spawn(avisar_mensaje(app.clone(), wa.clone(), msg));
                                }
                            }
                        }
                    }
                }
            })
            .build()
            .await;

        let bot = match bot {
            Ok(b) => b,
            Err(e) => {
                status(&app, &wa, "error", format!("no se pudo iniciar: {e}"));
                tokio::time::sleep(Duration::from_secs(10)).await;
                continue;
            }
        };

        // Guardamos el cliente para enviar mensajes desde la interfaz. Si mientras tanto se pidió
        // cerrar sesión o eliminar, no se conecta: la siguiente vuelta lo atiende.
        *wa.client.lock().unwrap() = Some(bot.client());
        if wa.eliminado.load(Ordering::SeqCst) || wa.reiniciar.load(Ordering::SeqCst) {
            *wa.client.lock().unwrap() = None;
            continue;
        }
        let cliente = bot.client();
        let oido = calls::escuchar(&cliente, &wa);
        let motivo = bot.run().await;
        drop(oido);
        *wa.client.lock().unwrap() = None;
        registro::anotar(format!("[{}] conexión terminada: {motivo:?}; eventos descartados: {}", wa.id, cliente.stats().events_dropped));
        drop(cliente);

        if !wa.eliminado.load(Ordering::SeqCst) && !wa.reiniciar.load(Ordering::SeqCst) {
            status(&app, &wa, "stopped", "Conexión terminada; se reintenta en unos segundos");
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }
}

/// Recibo de un mensaje enviado desde esta cuenta: sube sus palomitas. En los grupos, el mensaje queda
/// "entregado" o "visto" cuando lo recibieron o vieron todos los demás integrantes (como en el teléfono).
async fn aplicar_recibo(app: &AppHandle, wa: &Arc<WaState>, client: &Arc<Client>, r: &Recibo) {
    let chat = r.source.chat.to_string();
    if r.source.is_from_me {
        // Leído en el teléfono u otro dispositivo de la cuenta: aquí también deja de estar sin leer.
        if matches!(r.r#type, ReceiptType::ReadSelf | ReceiptType::Read) && chat != "status@broadcast" {
            if let Ok(mut m) = wa.por_leer.lock() {
                m.remove(&chat);
            }
            if wa.prefs.set_no_leidos(&chat, 0) {
                let _ = app.emit("wa-leido", serde_json::json!({ "perfil": wa.id, "chat": chat }));
            }
        }
        return;
    }
    if chat == "status@broadcast" {
        // Alguien vio uno de mis estados.
        if matches!(r.r#type, ReceiptType::Read | ReceiptType::Played) {
            let quien = prefs::sin_dispositivo(&r.source.sender.to_string());
            for id in r.message_ids.iter() {
                if let Some(n) = wa.extras.visto_estado(id, &quien) {
                    let _ = app.emit("wa-estado-visto", serde_json::json!({ "perfil": wa.id, "id": id.to_string(), "vistos": n }));
                }
            }
        }
        return;
    }
    let nivel = match &r.r#type {
        ReceiptType::Delivered => ENTREGADO,
        ReceiptType::Read => VISTO,
        ReceiptType::Played => REPRODUCIDO,
        _ => return,
    };
    let ids: Vec<String> = r.message_ids.iter().map(|i| i.to_string()).collect();
    let mut cambiados: Vec<(String, u8)> = Vec::new();
    if r.source.is_group {
        let quien = prefs::sin_dispositivo(&r.source.sender.to_string());
        let sabido = wa.tam_grupos.lock().ok().and_then(|t| t.get(&chat).copied());
        if sabido.is_none() {
            if let Ok(meta) = client.groups().fetch_metadata(&r.source.chat).await {
                if let Ok(mut t) = wa.tam_grupos.lock() {
                    t.insert(chat.clone(), meta.participants.len());
                }
            }
        }
        let otros = wa.tam_grupos.lock().ok().and_then(|t| t.get(&chat).copied()).map(|n| n.saturating_sub(1).max(1));
        for id in ids {
            let (recibido, visto) = {
                let Ok(mut rec) = wa.recibos.lock() else { continue };
                if rec.len() > 5000 {
                    rec.clear();
                }
                let e = rec.entry(id.clone()).or_insert_with(|| (chat.clone(), HashSet::new(), HashSet::new()));
                e.1.insert(quien.clone());
                if nivel >= VISTO {
                    e.2.insert(quien.clone());
                }
                (e.1.len(), e.2.len())
            };
            let Some(otros) = otros else { continue };
            let nuevo = if visto >= otros {
                VISTO
            } else if recibido >= otros {
                ENTREGADO
            } else {
                continue;
            };
            if wa.extras.subir_estado(&id, nuevo) {
                cambiados.push((id.clone(), nuevo));
            }
            if nuevo == VISTO {
                if let Ok(mut rec) = wa.recibos.lock() {
                    rec.remove(&id);
                }
            }
        }
    } else {
        for id in ids {
            if wa.extras.subir_estado(&id, nivel) {
                cambiados.push((id, nivel));
            }
        }
    }
    for (id, estado) in cambiados {
        let _ = app.emit("wa-estado", serde_json::json!({ "perfil": wa.id, "chat": chat, "id": id, "estado": estado }));
    }
}

/// Empieza una sesión nueva para la cuenta: archivo nuevo, datos locales borrados y código QR.
/// El archivo anterior se borra al final, sin depender de que se pueda borrar en ese momento.
fn reiniciar_sesion(app: &AppHandle, wa: &WaState) {
    let anterior = wa.sesion_archivo();
    let nueva = format!(
        "session-{}.db",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    );
    wa.cambiar_sesion(&nueva);
    app.state::<Perfiles>().set_sesion(&wa.id, &nueva);
    wa.store.clear();
    let _ = wa.search.clear();
    wa.prefs.clear_cuenta();
    wa.extras.limpiar();
    wa.stickers.limpiar();
    wa.rapidos.limpiar();
    if let Ok(mut llamadas) = wa.calls.lock() {
        *llamadas = calls::CallState::default();
    }
    for sufijo in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(wa.dir.join(format!("{anterior}{sufijo}")));
    }
    calls::olvidar(wa);
    wa.repasando.store(false, Ordering::SeqCst);
    status(app, wa, "starting", "Preparando un código nuevo…");
}

/// Borra la carpeta de un perfil eliminado. Reintenta un poco: la conexión puede tardar en soltar archivos.
fn borrar_carpeta(dir: &Path) {
    for _ in 0..30 {
        if !dir.exists() || std::fs::remove_dir_all(dir).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Pide a la cuenta la agenda completa. Los contactos llegan como eventos `ContactUpdate` y se guardan con su nombre.
async fn sincronizar_agenda(client: &Client) -> Result<bool, String> {
    let informe = client
        .resync_app_state([WAPatchName::CriticalUnblockLow], AppStateResyncMode::Snapshot)
        .await
        .map_err(|e| e.to_string())?;
    Ok(informe.all_synced())
}

fn emitir_perfiles(app: &AppHandle, perfiles: &Perfiles) {
    let _ = app.emit("perfiles-changed", perfiles.vista());
}

// ---------- perfiles (cuentas) ----------

#[tauri::command]
fn perfiles_lista(state: State<'_, Perfiles>) -> ListaPerfiles {
    state.vista()
}

/// Agrega una cuenta nueva: carpeta propia, conexión y código QR para vincularla.
#[tauri::command]
fn perfil_crear(app: AppHandle, state: State<'_, Perfiles>, nombre: String) -> Result<String, String> {
    let wa = state.crear(&nombre)?;
    let id = wa.id.clone();
    tauri::async_runtime::spawn(run_cuenta(app.clone(), wa));
    emitir_perfiles(&app, &state);
    Ok(id)
}

#[tauri::command]
fn perfil_activar(app: AppHandle, state: State<'_, Perfiles>, perfil: String) -> Result<(), String> {
    state.set_activo(&perfil)?;
    emitir_perfiles(&app, &state);
    Ok(())
}

#[tauri::command]
fn perfil_renombrar(app: AppHandle, state: State<'_, Perfiles>, perfil: String, nombre: String) -> Result<(), String> {
    state.renombrar(&perfil, &nombre)?;
    emitir_perfiles(&app, &state);
    Ok(())
}

/// Elimina un perfil: lo desvincula del teléfono, cierra su conexión y borra sus datos.
#[tauri::command]
async fn perfil_eliminar(app: AppHandle, state: State<'_, Perfiles>, perfil: String) -> Result<(), String> {
    let wa = state.eliminar(&perfil)?;
    emitir_perfiles(&app, &state);
    if let Some(client) = wa.cliente() {
        let _ = tokio::time::timeout(Duration::from_secs(8), client.logout()).await;
        let _ = client.shutdown().await;
    }
    Ok(())
}

/// Cierra la sesión de una cuenta: la desvincula del teléfono y vuelve el código QR, sin reiniciar la app.
#[tauri::command]
async fn logout(state: State<'_, Perfiles>, perfil: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    wa.reiniciar.store(true, Ordering::SeqCst);
    if let Some(client) = wa.cliente() {
        let _ = tokio::time::timeout(Duration::from_secs(8), client.logout()).await;
        let _ = client.shutdown().await;
    }
    Ok(())
}

// ---------- estado, chats y mensajes ----------

/// Último estado conocido de la cuenta: la interfaz lo pide al cargar para no perder un QR ya emitido.
#[tauri::command]
fn wa_snapshot(state: State<'_, Perfiles>, perfil: String) -> Result<Snapshot, String> {
    let wa = state.cuenta(&perfil)?;
    let snap = wa
        .snapshot
        .lock()
        .map(|s| s.clone())
        .map_err(|_| "estado bloqueado".to_string())?;
    Ok(snap)
}

/// Conversación abierta en la interfaz: no se avisa de sus mensajes mientras la ventana esté enfocada.
#[tauri::command]
fn set_active_chat(state: State<'_, Perfiles>, perfil: String, chat: Option<String>) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    if let Ok(mut active) = wa.active_chat.lock() {
        *active = chat;
    }
    Ok(())
}

/// Aviso de prueba desde la interfaz, para comprobar que Windows lo muestra.
#[tauri::command]
fn test_notification(app: AppHandle) -> Result<(), String> {
    app.notification()
        .builder()
        .title("Wchat")
        .body("Así se verán tus mensajes nuevos.")
        .show()
        .map_err(|e| e.to_string())
}

/// Conversaciones guardadas en este equipo (al abrir la app, sin servidor). Las órdenes que leen archivos de
/// mensajes van fuera del hilo de la ventana (`async`) para que no se trabe con historiales grandes.
#[tauri::command(async)]
fn get_chats(state: State<'_, Perfiles>, perfil: String) -> Result<Vec<ChatRow>, String> {
    let wa = state.cuenta(&perfil)?;
    // Los estados y los canales tienen su propia sección.
    let mut filas: Vec<ChatRow> = wa
        .store
        .chats()
        .into_iter()
        .filter(|c| c.chat != "status@broadcast" && !c.chat.ends_with("@newsletter"))
        .collect();
    for f in filas.iter_mut() {
        f.last_estado = wa.extras.estado(&f.last_id);
    }
    Ok(filas)
}

/// Página de 20 mensajes anteriores a `before_ts`; sin `before_ts` trae los más recientes.
#[tauri::command(async)]
fn get_page(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    before_ts: Option<i64>,
) -> Result<Vec<Msg>, String> {
    let wa = state.cuenta(&perfil)?;
    let mut pagina = wa.store.page(&chat, before_ts);
    media::marcar_locales(&wa, &mut pagina);
    wa.extras.aplicar(&mut pagina);
    Ok(pagina)
}

/// Búsqueda de texto en todos los mensajes guardados de la cuenta.
#[tauri::command]
fn search_messages(state: State<'_, Perfiles>, perfil: String, query: String) -> Result<Vec<Hit>, String> {
    state
        .cuenta(&perfil)?
        .search
        .query(&query, 50)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn send_text(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    text: String,
    menciones: Option<Vec<String>>,
) -> Result<Msg, String> {
    let wa = state.cuenta(&perfil)?;
    let client = wa.cliente().ok_or_else(|| "todavía no estás conectado".to_string())?;
    let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
    let sent = match menciones.filter(|m| !m.is_empty()) {
        Some(m) => {
            let mut contexto = whatsapp_rust::waproto::whatsapp::ContextInfo::default();
            contexto.mentioned_jid = m;
            client.send_message(jid, whatsapp_rust::waproto::whatsapp::Message::text_with_context(text.clone(), contexto)).await
        }
        None => client.send_text(jid, text.clone()).await,
    }
    .map_err(|e| e.to_string())?;
    let msg = Msg {
        id: sent.message_id.to_string(),
        chat: chat.clone(),
        sender: String::new(),
        from_me: true,
        text,
        ts: now_secs(),
        media: None,
        estado: ENVIADO,
        ..Default::default()
    };
    wa.store.insert(&msg).map_err(|e| e.to_string())?;
    wa.search.add(&msg).map_err(|e| e.to_string())?;
    wa.extras.subir_estado(&msg.id, ENVIADO);
    Ok(msg)
}

/// Botón "Sincronizar agenda" en Configuración.
#[tauri::command]
async fn sync_contacts(state: State<'_, Perfiles>, perfil: String) -> Result<String, String> {
    let wa = state.cuenta(&perfil)?;
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    let completa = sincronizar_agenda(&client).await?;
    if completa {
        Ok("Agenda sincronizada. Los nombres aparecerán en unos segundos.".into())
    } else {
        Ok("La agenda se sincronizó parcialmente; vuelve a intentarlo en un momento.".into())
    }
}

// ---------- nombres, silenciados, destacados y fotos de perfil ----------

#[tauri::command]
fn get_prefs(state: State<'_, Perfiles>, perfil: String) -> Result<prefs::Prefs, String> {
    Ok(state.cuenta(&perfil)?.prefs.snapshot())
}

#[tauri::command]
async fn set_chat_mute(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    muted: bool,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    wa.prefs.set_muted(&chat, muted);
    if let Some(client) = wa.cliente() {
        let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
        let res = if muted {
            client.chat_actions().mute_chat(&jid).await
        } else {
            client.chat_actions().unmute_chat(&jid).await
        };
        if let Err(e) = res {
            eprintln!("[wchat] el silencio no se sincronizó con la cuenta: {e}");
        }
    }
    Ok(())
}

#[tauri::command]
fn save_label(state: State<'_, Perfiles>, perfil: String, label: prefs::Label) -> Result<(), String> {
    state.cuenta(&perfil)?.prefs.save_label(label);
    Ok(())
}

#[tauri::command]
fn delete_label(state: State<'_, Perfiles>, perfil: String, id: String) -> Result<(), String> {
    state.cuenta(&perfil)?.prefs.delete_label(&id);
    Ok(())
}

#[tauri::command]
fn set_chat_label(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    id: String,
    on: bool,
) -> Result<(), String> {
    state.cuenta(&perfil)?.prefs.set_chat_label(&chat, &id, on);
    Ok(())
}

#[tauri::command]
fn set_starred(state: State<'_, Perfiles>, perfil: String, msg: Msg, on: bool) -> Result<(), String> {
    state.cuenta(&perfil)?.prefs.set_starred(
        prefs::Starred { id: msg.id, chat: msg.chat, text: msg.text, ts: msg.ts, from_me: msg.from_me },
        on,
    );
    Ok(())
}

/// Foto de perfil de un contacto o grupo. Si el identificador nuevo (LID) no tiene foto, se prueba
/// con su número de teléfono, y al revés. Sin conexión o con error devuelve error: la interfaz vuelve
/// a pedir la foto cuando la cuenta se conecta, en lugar de quedarse sin ella para siempre.
/// Busca la URL de la foto de perfil de un contacto o grupo. Si el identificador nuevo (LID) no tiene
/// foto, prueba con su número de teléfono, y al revés. Un error de red se devuelve como error (no como
/// "sin foto") para que se pueda reintentar.
async fn buscar_url_foto(client: &Client, chat: &str) -> Result<Option<String>, String> {
    let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
    let es_grupo = chat.ends_with("@g.us");
    let mut candidatos = vec![jid.clone()];
    if !es_grupo {
        if let Ok(Some(entrada)) = client.get_lid_pn_entry(&jid).await {
            let otro = if chat.ends_with("@lid") {
                format!("{}@s.whatsapp.net", entrada.phone_number)
            } else {
                format!("{}@lid", entrada.lid)
            };
            if let Ok(otro) = otro.parse::<Jid>() {
                candidatos.push(otro);
            }
        }
    }
    let mut fallo: Option<String> = None;
    for candidato in &candidatos {
        let destino = if es_grupo {
            ProfilePictureTarget::Group(candidato)
        } else {
            ProfilePictureTarget::Contact(candidato)
        };
        match client
            .pictures()
            .lookup(ProfilePictureRequest::new(destino, ProfilePictureType::Preview))
            .await
        {
            Ok(look) => {
                if let Some(foto) = look.found() {
                    return Ok(Some(foto.url.clone()));
                }
            }
            Err(e) => fallo = Some(e.to_string()),
        }
    }
    match fallo {
        Some(e) => Err(e),
        None => Ok(None),
    }
}

/// Foto de perfil de un contacto o grupo. Sin conexión devuelve error: la interfaz vuelve a pedirla
/// cuando la cuenta se conecta, en lugar de quedarse sin ella para siempre.
#[tauri::command]
async fn get_avatar(state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<Option<String>, String> {
    let wa = state.cuenta(&perfil)?;
    if chat.ends_with("@newsletter") {
        return Ok(wa.prefs.canal(&chat).and_then(|c| c.foto).map(|r| acciones::url_foto_canal(&r)));
    }
    let client = wa.cliente().ok_or_else(|| "todavía no estás conectado".to_string())?;
    buscar_url_foto(&client, &chat).await
}

#[derive(Serialize)]
struct NumeroBuscado {
    /// Tiene cuenta.
    registrado: bool,
    /// Conversación donde se escribe: la que ya existe con esa persona (por su número o su identificador
    /// nuevo) o una nueva con su número.
    chat: String,
}

/// Revisa en el servidor si un número completo (con lada, solo dígitos) tiene cuenta, y en qué conversación se
/// escribe. El servidor devuelve el número como lo tiene registrado (en México puede llevar un 1 después del 52).
#[tauri::command]
async fn buscar_numero(app: AppHandle, state: State<'_, Perfiles>, perfil: String, numero: String) -> Result<NumeroBuscado, String> {
    let wa = state.cuenta(&perfil)?;
    let digitos: String = numero.chars().filter(|c| c.is_ascii_digit()).collect();
    if !(8..=15).contains(&digitos.len()) {
        return Err("Escribe el número completo, con su lada.".into());
    }
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado.".to_string())?;
    let resultado = client
        .contacts()
        .is_on_whatsapp(&[Jid::pn(&digitos)])
        .await
        .map_err(|e| format!("No se pudo revisar el número: {e}"))?;
    let Some(r) = resultado.into_iter().find(|r| r.is_registered) else {
        return Ok(NumeroBuscado { registrado: false, chat: String::new() });
    };
    let pn = r.jid.to_non_ad().to_string();
    let lid = r.lid.as_ref().map(|l| l.to_non_ad().to_string());
    if let Some(l) = &lid {
        if wa.prefs.set_lid_pn(l, &pn) {
            let _ = app.emit("wa-names", NombrePayload { perfil: wa.id.clone(), jid: String::new(), name: String::new() });
        }
    }
    Ok(NumeroBuscado { registrado: true, chat: chat_canonico(&wa, &pn, lid) })
}

/// Foto de perfil de la propia cuenta: se muestra en su círculo de la barra de cuentas.
#[tauri::command]
async fn get_foto_cuenta(state: State<'_, Perfiles>, perfil: String) -> Result<Option<String>, String> {
    let wa = state.cuenta(&perfil)?;
    let client = wa.cliente().ok_or_else(|| "todavía no estás conectado".to_string())?;
    // El número propio trae el número de dispositivo (":12"); la foto se pide con el de la cuenta.
    let candidatos: Vec<Jid> = [client.pn(), client.lid()].into_iter().flatten().map(|j| j.to_non_ad()).collect();
    if candidatos.is_empty() {
        return Err("la cuenta todavía no tiene número".into());
    }
    let mut fallo = None;
    for yo in &candidatos {
        match client
            .pictures()
            .lookup(ProfilePictureRequest::new(ProfilePictureTarget::Contact(yo), ProfilePictureType::Preview))
            .await
        {
            Ok(look) => {
                if let Some(foto) = look.found() {
                    return Ok(Some(foto.url.clone()));
                }
            }
            Err(e) => fallo = Some(e.to_string()),
        }
    }
    match fallo {
        Some(e) => Err(e),
        None => Ok(None),
    }
}

/// Interruptor de Configuración: avisos de mensajes y llamadas.
#[tauri::command]
fn set_avisos(state: State<'_, Perfiles>, on: bool) {
    state.avisos.store(on, Ordering::Relaxed);
}

fn main() {
    let test_notify = std::env::args().any(|a| a == "--test-notify");
    let oculto = std::env::args().any(|a| a == "--oculto");
    // El instalador la abre así cuando se marcó "Anclar a la barra de tareas".
    let anclar_ya = std::env::args().any(|a| a == "--anclar");
    anclar::identificar(APP_ID);
    let contexto = tauri::generate_context!();
    // Una sola copia abierta: si ya hay otra, se muestra esa y esta termina.
    let instancia = if test_notify {
        None
    } else {
        match fondo::carpeta_datos(&contexto.config().identifier) {
            Some(dir) => match fondo::reclamar(&dir) {
                Some(i) => Some(i),
                None => return,
            },
            None => None,
        }
    };
    if let Some(i) = instancia {
        fondo::escuchar(i);
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        // La cámara solo la pide nuestra página, y solo al hacer una videollamada o probarla: no hace falta otra pregunta.
        // Quién puede usarla se sigue decidiendo en la privacidad de Windows.
        .on_permission_request(|_, permiso| match permiso {
            PermissionKind::Camera => PermissionResponse::Allow,
            _ => PermissionResponse::Default,
        })
        .setup(move |app| {
            register_app_id();

            let dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("sin carpeta de datos: {e}"))?;
            registro::iniciar(&dir);
            let perfiles = Perfiles::cargar(&dir)?;
            let cuentas = perfiles.todos();
            registro::anotar(format!("inicio de la versión {} con {} cuentas", env!("CARGO_PKG_VERSION"), cuentas.len()));
            app.manage(perfiles);
            app.manage(actualizaciones::Actualizaciones::new());
            app.manage(video::Prueba::default());

            if !test_notify {
                if let Err(e) = fondo::crear_bandeja(app.handle()) {
                    eprintln!("[wchat] sin ícono junto al reloj: {e}");
                }
            }
            if let Some(win) = app.get_webview_window("main") {
                apply_system_glass(&win);
                if oculto {
                    let _ = win.hide();
                }
                let handle = app.handle().clone();
                win.on_window_event(move |event| match event {
                    WindowEvent::Focused(focused) => {
                        handle.state::<Perfiles>().focused.store(*focused, Ordering::Relaxed);
                    }
                    WindowEvent::CloseRequested { api, .. } => {
                        if fondo::al_cerrar(&handle) {
                            api.prevent_close();
                        }
                    }
                    _ => {}
                });
            }
            fondo::listo(app.handle());
            if !test_notify {
                actualizaciones::iniciar(app.handle());
                if anclar_ya {
                    anclar::al_instalar(app.handle());
                }
                // Si cambió dónde está instalada, el inicio con Windows apunta a la copia actual.
                if fondo::get_inicio_windows() {
                    let _ = fondo::set_inicio_windows(true);
                }
            }

            if test_notify {
                // Modo de prueba: muestra un aviso y termina.
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(1));
                    let _ = handle
                        .notification()
                        .builder()
                        .title("Wchat")
                        .body("Prueba de notificación: Windows debe mostrar este aviso.")
                        .show();
                    std::thread::sleep(Duration::from_secs(4));
                    handle.exit(0);
                });
            } else {
                // Todas las cuentas se conectan al abrir la app y siguen sincronizando en segundo plano.
                let handle = app.handle().clone();
                for wa in cuentas {
                    tauri::async_runtime::spawn(run_cuenta(handle.clone(), wa));
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            wa_snapshot,
            perfiles_lista,
            perfil_crear,
            perfil_activar,
            perfil_renombrar,
            perfil_eliminar,
            set_active_chat,
            test_notification,
            anclar::anclado_estado,
            anclar::anclar_barra,
            get_chats,
            get_page,
            send_text,
            search_messages,
            calls::call_state,
            calls::call_start,
            calls::call_accept,
            calls::call_reject,
            calls::call_hangup,
            calls::call_mute,
            calls::call_video,
            calls::call_log,
            calls::llamadas_sincronizar,
            video::video_enviar,
            video::video_recibir,
            video::video_clave,
            video::video_prueba,
            acciones::marcar_leido,
            acciones::marcar_reproducido,
            acciones::pedir_historial,
            acciones::canal_en_vivo,
            stickers::stickers_panel,
            stickers::stickers_archivo,
            stickers::enviar_sticker,
            stickers::enviar_gif,
            stickers::sticker_favorito,
            stickers::stickers_sincronizar,
            acciones::enviar_respuesta,
            acciones::reaccionar,
            acciones::eliminar_para_todos,
            acciones::editar_mensaje,
            acciones::presencia,
            acciones::escribiendo,
            acciones::contacto_info,
            acciones::grupo_info,
            acciones::salir_grupo,
            acciones::crear_grupo,
            acciones::crear_encuesta,
            acciones::chat_archivar,
            acciones::chat_fijar,
            acciones::chat_no_leido,
            acciones::get_estados,
            acciones::marcar_estado_visto,
            acciones::publicar_estado_texto,
            acciones::publicar_estado_media,
            acciones::canales_lista,
            acciones::canal_actualizar,
            acciones::canal_dejar,
            acciones::mi_cuenta,
            chats::mensaje,
            get_prefs,
            set_chat_mute,
            set_starred,
            get_avatar,
            get_foto_cuenta,
            set_avisos,
            media::media_descargar,
            media::abrir_archivo,
            media::media_del_chat,
            files::send_datos,
            files::send_contacto,
            chats::buscar_en_chat,
            chats::get_desde,
            chats::vaciar_chat,
            chats::eliminar_para_mi,
            chats::mostrar_en_carpeta,
            sync_contacts,
            links::link_preview,
            links::open_link,
            save_label,
            files::send_files,
            voice::voice_start,
            voice::voice_send,
            voice::voice_cancel,
            voice::voice_pause,
            voice::voice_preview,
            rapidos::rapidos_cuenta,
            rapidos::rapido_cuenta_guardar,
            rapidos::rapido_cuenta_borrar,
            buscar_numero,
            delete_label,
            set_chat_label,
            logout,
            fondo::set_segundo_plano,
            fondo::salir_app,
            fondo::get_inicio_windows,
            fondo::set_inicio_windows,
            actualizaciones::actualizacion_estado,
            actualizaciones::actualizacion_buscar,
            actualizaciones::actualizacion_instalar,
            actualizaciones::set_actualizar_auto
        ])
        .run(contexto)
        .expect("error al iniciar Wchat");
}
