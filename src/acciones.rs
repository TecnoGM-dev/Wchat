// Acciones sobre chats y mensajes: marcar como leído, responder citando, reaccionar,
// eliminar para todos, editar, "escribiendo…", presencia, información de contacto y de grupo, crear
// grupo, salir de un grupo, encuestas, archivar y fijar chats, estados y canales.
use std::collections::HashMap;
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Emitter, State};
use whatsapp_rust::prelude::*;
use whatsapp_rust::proto_helpers::build_quote_context_with_info;
use whatsapp_rust::protobuf::Enumeration;
use whatsapp_rust::wacore::download::MediaType;
use whatsapp_rust::waproto::protobuf::MessageField;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::{
    EditRequest, GroupCreateOptions, GroupParticipantOptions, MessageId, MessageRef, StatusSendOptions, UploadOptions,
};

use crate::extras::ENVIADO;
use crate::media;
use crate::perfiles::{Perfiles, WaState};
use crate::prefs::{sin_dispositivo, Canal};
use crate::store::{Cita, Conteo, Media, Msg};

const ESTADOS: &str = "status@broadcast";

fn cliente(wa: &WaState) -> Result<Arc<Client>, String> {
    wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())
}

fn jid(s: &str) -> Result<Jid, String> {
    s.parse().map_err(|e| format!("destino inválido: {e:?}"))
}

fn referencia<'a>(chat: &'a Jid, id: &str, autor: Option<&'a Jid>, from_me: bool) -> Result<MessageRef<'a>, String> {
    let mid = MessageId::new(id).map_err(|e| format!("id de mensaje inválido: {e}"))?;
    MessageRef::new(chat, mid, autor, from_me).map_err(|e| format!("referencia de mensaje inválida: {e}"))
}

/// Guarda un mensaje enviado desde aquí (con su palomita de enviado).
fn guardar_enviado(wa: &WaState, msg: &Msg) -> Result<(), String> {
    wa.store.insert(msg).map_err(|e| e.to_string())?;
    let _ = wa.search.add(msg);
    wa.extras.subir_estado(&msg.id, ENVIADO);
    Ok(())
}

// ---------- leído, reproducido ----------

/// Marca como leída la conversación: palomitas azules para quien escribió (si la privacidad de la
/// cuenta lo permite; la librería respeta ese ajuste) y "leído" en el teléfono y demás dispositivos.
#[tauri::command]
pub async fn marcar_leido(app: AppHandle, state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let mut pendientes = wa.por_leer.lock().ok().and_then(|mut m| m.remove(&chat)).unwrap_or_default();
    let sin_leer = wa.prefs.snapshot().no_leidos.get(&chat).copied().unwrap_or(0) as usize;
    if pendientes.is_empty() && sin_leer > 0 && !chat.ends_with("@newsletter") {
        // Sin leer desde el historial: los últimos mensajes recibidos de ese chat.
        let recibidos: Vec<(String, String)> = wa
            .store
            .page(&chat, None)
            .into_iter()
            .filter(|m| !m.from_me)
            .map(|m| (m.id, m.sender))
            .collect();
        let desde = recibidos.len().saturating_sub(sin_leer);
        pendientes = recibidos[desde..].to_vec();
    }
    let tenia = wa.prefs.set_no_leidos(&chat, 0);
    if let Some(client) = wa.cliente() {
        let chat_jid = jid(&chat)?;
        if !pendientes.is_empty() {
            let es_grupo = chat.ends_with("@g.us");
            let mut por_autor: HashMap<String, Vec<String>> = HashMap::new();
            for (id, autor) in pendientes {
                por_autor.entry(if es_grupo { autor } else { String::new() }).or_default().push(id);
            }
            for (autor, ids) in por_autor {
                let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
                let autor_jid = if autor.is_empty() { None } else { autor.parse::<Jid>().ok() };
                let _ = client.mark_as_read(&chat_jid, autor_jid.as_ref(), &refs).await;
            }
        }
        if tenia {
            let _ = client.chat_actions().mark_chat_as_read(&chat_jid, true, None).await;
        }
    }
    let _ = app.emit("wa-leido", serde_json::json!({ "perfil": perfil, "chat": chat }));
    Ok(())
}

/// Nota de voz escuchada: el micrófono de quien la mandó se pone azul.
#[tauri::command]
pub async fn marcar_reproducido(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    id: String,
    autor: String,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let chat_jid = jid(&chat)?;
    let autor_jid = if chat.ends_with("@g.us") && !autor.is_empty() { autor.parse::<Jid>().ok() } else { None };
    client
        .mark_as_played(&chat_jid, autor_jid.as_ref(), &[id.as_str()])
        .await
        .map_err(|e| e.to_string())
}

// ---------- mensajes anteriores desde el teléfono ----------

/// Pide al teléfono los mensajes anteriores de un chat (los que no llegaron al vincular), a partir del más
/// antiguo que hay guardado. El teléfono responde después con un historial "bajo pedido" que se guarda como
/// el resto y avisa a la interfaz ("wa-historial"). Devuelve los ids de las peticiones.
#[tauri::command]
pub async fn pedir_historial(state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<Vec<String>, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let viejo = wa.store.mas_antiguo(&chat).ok_or_else(|| "Este chat todavía no tiene mensajes".to_string())?;
    // El teléfono puede tener la conversación con el número o con el identificador nuevo: se pregunta por los dos.
    let mut destinos = vec![chat.clone()];
    if !chat.ends_with("@g.us") {
        if let Some(otro) = wa.prefs.equivalente_de(&chat).filter(|o| o != &chat) {
            destinos.push(otro);
        }
    }
    let mut ids = Vec::new();
    let mut fallo = None;
    for d in &destinos {
        let destino = jid(d)?;
        match client.fetch_message_history(&destino, &viejo.id, viejo.from_me, viejo.ts * 1000, 50).await {
            Ok(id) => ids.push(id),
            Err(e) => fallo = Some(e.to_string()),
        }
    }
    eprintln!("[wchat] [{}] mensajes anteriores pedidos al teléfono: {} peticiones", wa.id, ids.len());
    if ids.is_empty() {
        return Err(fallo.unwrap_or_else(|| "No se pudo pedir al teléfono".into()));
    }
    Ok(ids)
}

// ---------- responder, reaccionar, eliminar, editar ----------

#[derive(Deserialize)]
pub struct CitaEnvio {
    pub(crate) id: String,
    /// Quién escribió el mensaje citado ("" si fue esta cuenta).
    pub(crate) autor: String,
    /// Chat del mensaje citado cuando no es el mismo (al responder a un estado: status@broadcast).
    #[serde(default)]
    pub(crate) chat: Option<String>,
    pub(crate) texto: String,
    pub(crate) tipo: Option<String>,
    pub(crate) miniatura: Option<String>,
}

impl CitaEnvio {
    /// Lo que se guarda en el mensaje enviado para pintar la cita.
    pub(crate) fn guardada(&self) -> Cita {
        Cita { id: self.id.clone(), autor: self.autor.clone(), texto: self.texto.clone(), tipo: self.tipo.clone() }
    }
}

/// Contenido mínimo del mensaje citado, para que el teléfono muestre la cita (texto, o el tipo de archivo
/// con su miniatura).
fn mensaje_citado(c: &CitaEnvio) -> wa::Message {
    let mut m = wa::Message::default();
    let pie = Some(c.texto.clone()).filter(|t| !t.is_empty());
    let miniatura = c.miniatura.as_deref().and_then(|b| B64.decode(b).ok());
    match c.tipo.as_deref() {
        Some("imagen") => {
            let mut x = wa::message::ImageMessage::default();
            x.caption = pie;
            x.mimetype = Some("image/jpeg".into());
            x.jpeg_thumbnail = miniatura;
            m.image_message = MessageField::some(x);
        }
        Some("video") | Some("gif") => {
            let mut x = wa::message::VideoMessage::default();
            x.caption = pie;
            x.mimetype = Some("video/mp4".into());
            x.jpeg_thumbnail = miniatura;
            m.video_message = MessageField::some(x);
        }
        Some("documento") => {
            let mut x = wa::message::DocumentMessage::default();
            x.file_name = Some(c.texto.clone());
            x.jpeg_thumbnail = miniatura;
            m.document_message = MessageField::some(x);
        }
        Some("nota") | Some("audio") => {
            let mut x = wa::message::AudioMessage::default();
            x.ptt = Some(c.tipo.as_deref() == Some("nota"));
            m.audio_message = MessageField::some(x);
        }
        Some("sticker") => {
            m.sticker_message = MessageField::some(wa::message::StickerMessage::default());
        }
        _ => m.conversation = Some(c.texto.clone()),
    }
    m
}

/// Identificador propio con el que se cita un mensaje de esta cuenta: el identificador nuevo (LID) en
/// los chats y grupos que ya lo usan, y el número en los demás.
fn propio_en(wa: &WaState, client: &Client, chat: &str) -> Option<Jid> {
    let pn = client.pn().map(|j| j.to_non_ad());
    let lid = client.lid().map(|j| j.to_non_ad());
    let usa_lid = chat.ends_with("@lid")
        || (chat.ends_with("@g.us") && wa.store.page(chat, None).iter().any(|m| m.sender.ends_with("@lid")));
    if usa_lid {
        lid.or(pn)
    } else {
        pn.or(lid)
    }
}

/// Contexto que hace que el mensaje enviado aparezca como respuesta al citado (texto, archivo o nota de voz).
pub(crate) fn contexto_cita(wa: &WaState, client: &Client, chat: &str, destino: &Jid, cita: &CitaEnvio) -> Result<wa::ContextInfo, String> {
    let citado = mensaje_citado(cita);
    let autor: Jid = if cita.autor.is_empty() {
        propio_en(wa, client, chat).ok_or_else(|| "No se conoce el número de esta cuenta".to_string())?
    } else {
        jid(&cita.autor)?
    };
    let chat_citado = match cita.chat.as_deref() {
        Some(c) if !c.is_empty() => jid(c)?,
        _ => destino.clone(),
    };
    Ok(build_quote_context_with_info(cita.id.clone(), &autor, &chat_citado, destino, &citado))
}

/// Responde a un mensaje citándolo.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn enviar_respuesta(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    texto: String,
    cita: CitaEnvio,
    menciones: Option<Vec<String>>,
) -> Result<Msg, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let destino = jid(&chat)?;
    let mut contexto = contexto_cita(&wa, &client, &chat, &destino, &cita)?;
    if let Some(m) = menciones {
        contexto.mentioned_jid = m;
    }
    let mensaje = wa::Message::text_with_context(texto.clone(), contexto);
    let enviado = client.send_message(destino, mensaje).await.map_err(|e| e.to_string())?;
    let msg = Msg {
        id: enviado.message_id.to_string(),
        chat,
        from_me: true,
        text: texto,
        ts: crate::now_secs(),
        cita: Some(cita.guardada()),
        // Una respuesta a un estado se guarda en el chat con quien lo publicó.
        estado: ENVIADO,
        ..Default::default()
    };
    guardar_enviado(&wa, &msg)?;
    Ok(msg)
}

/// Reacciona a un mensaje con un emoji (vacío quita la reacción).
#[tauri::command]
pub async fn reaccionar(
    app: AppHandle,
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    id: String,
    autor: String,
    from_me: bool,
    emoji: String,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let chat_jid = jid(&chat)?;
    if chat.ends_with("@newsletter") {
        // En los canales se reacciona con el número que el servidor le dio a la publicación.
        let numero = match wa.extras.servidor_de(&id) {
            Some(n) => n,
            None => {
                actualizar_canal(&wa, &client, &chat, 100).await?;
                wa.extras.servidor_de(&id).ok_or("No se encontró esa publicación en el canal")?
            }
        };
        client
            .newsletter()
            .send_reaction_raw(&chat_jid, numero, &emoji)
            .await
            .map_err(|e| e.to_string())?;
        let antes = wa.extras.mi_reaccion(&id);
        if antes != emoji {
            wa.extras.ajustar_conteo(&id, &antes, &emoji);
        }
    } else {
        let autor_jid = if chat.ends_with("@g.us") && !from_me && !autor.is_empty() { Some(jid(&autor)?) } else { None };
        let r = referencia(&chat_jid, &id, autor_jid.as_ref(), from_me)?;
        client.send_reaction(&r, &emoji).await.map_err(|e| e.to_string())?;
    }
    wa.extras.reaccion(&id, "", &emoji);
    let _ = app.emit("wa-cambio", serde_json::json!({ "perfil": perfil, "chat": chat, "id": id }));
    Ok(())
}

/// Elimina para todos un mensaje propio.
#[tauri::command]
pub async fn eliminar_para_todos(
    app: AppHandle,
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    id: String,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let chat_jid = jid(&chat)?;
    let r = referencia(&chat_jid, &id, None, true)?;
    client.revoke_message(&r).await.map_err(|e| e.to_string())?;
    wa.extras.eliminar(&id);
    let _ = app.emit("wa-cambio", serde_json::json!({ "perfil": perfil, "chat": chat, "id": id }));
    Ok(())
}

/// Edita el texto de un mensaje propio.
#[tauri::command]
pub async fn editar_mensaje(
    app: AppHandle,
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    id: String,
    texto: String,
    menciones: Option<Vec<String>>,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let chat_jid = jid(&chat)?;
    let r = referencia(&chat_jid, &id, None, true)?;
    let nuevo = match menciones.filter(|m| !m.is_empty()) {
        Some(m) => {
            let mut contexto = wa::ContextInfo::default();
            contexto.mentioned_jid = m;
            wa::Message::text_with_context(texto.clone(), contexto)
        }
        None => wa::Message::text(texto.clone()),
    };
    client
        .edit_message(EditRequest::new(r, nuevo))
        .await
        .map_err(|e| e.to_string())?;
    wa.extras.editar(&id, &texto);
    let _ = app.emit("wa-cambio", serde_json::json!({ "perfil": perfil, "chat": chat, "id": id }));
    Ok(())
}

// ---------- presencia y "escribiendo…" ----------

/// Pide recibir "en línea", "últ. vez" y "escribiendo…" de un contacto.
#[tauri::command]
pub async fn presencia(state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    if chat.ends_with("@g.us") || chat.ends_with("@newsletter") || chat == ESTADOS {
        return Ok(());
    }
    client.presence().subscribe(jid(&chat)?).await.map_err(|e| e.to_string())
}

/// Avisa al contacto que se está escribiendo (o que se dejó de escribir).
#[tauri::command]
pub async fn escribiendo(state: State<'_, Perfiles>, perfil: String, chat: String, activo: bool) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let destino = jid(&chat)?;
    let r = if activo {
        client.chatstate().send_composing(&destino).await
    } else {
        client.chatstate().send_paused(&destino).await
    };
    r.map_err(|e| e.to_string())
}

// ---------- información de contacto y de grupo ----------

#[derive(Serialize, Default)]
pub struct InfoContacto {
    acerca: Option<String>,
    empresa: bool,
    nombre_verificado: Option<String>,
    descripcion: Option<String>,
    correo: Option<String>,
    sitios: Vec<String>,
    direccion: Option<String>,
}

#[tauri::command]
pub async fn contacto_info(state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<InfoContacto, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let j = jid(&chat)?;
    let mut info = InfoContacto::default();
    if let Ok(mapa) = client.contacts().get_user_info(&[j.clone()]).await {
        if let Some(u) = mapa.values().next() {
            info.acerca = u.status.clone().filter(|s| !s.trim().is_empty());
            info.empresa = u.is_business;
            info.nombre_verificado = u.verified_name.as_ref().and_then(|v| v.name.clone());
        }
    }
    if info.empresa {
        if let Ok(Some(p)) = client.get_business_profile(&j).await {
            info.descripcion = Some(p.description.clone()).filter(|s| !s.trim().is_empty());
            info.correo = p.email.clone().filter(|s| !s.trim().is_empty());
            info.sitios = p.website.clone();
            info.direccion = p.address.clone().filter(|s| !s.trim().is_empty());
        }
    }
    if let Some(n) = info.nombre_verificado.as_deref() {
        wa.prefs.set_push_name(&chat, n);
    }
    Ok(info)
}

#[derive(Serialize)]
pub struct Integrante {
    jid: String,
    numero: Option<String>,
    admin: bool,
    superadmin: bool,
}

#[derive(Serialize)]
pub struct InfoGrupo {
    asunto: Option<String>,
    descripcion: Option<String>,
    creado: Option<u64>,
    creador: Option<String>,
    integrantes: Vec<Integrante>,
}

#[tauri::command]
pub async fn grupo_info(app: AppHandle, state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<InfoGrupo, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let meta = client.groups().fetch_metadata(&jid(&chat)?).await.map_err(|e| e.to_string())?;
    if let Some(s) = meta.subject.as_deref() {
        wa.prefs.set_name(&chat, s);
    }
    if let Ok(mut t) = wa.tam_grupos.lock() {
        t.insert(chat.clone(), meta.participants.len());
    }
    let mut numeros_nuevos = false;
    let integrantes = meta
        .participants
        .iter()
        .map(|p| {
            let pn = p.phone_number.as_ref().map(|j| j.to_non_ad().to_string());
            let lid = p.lid.as_ref().map(|j| j.to_non_ad().to_string());
            if let (Some(pn), Some(lid)) = (pn.as_deref(), lid.as_deref()) {
                numeros_nuevos |= wa.prefs.set_lid_pn(lid, pn);
            }
            Integrante {
                jid: sin_dispositivo(&p.jid.to_string()),
                numero: pn,
                admin: p.is_admin(),
                superadmin: p.is_super_admin(),
            }
        })
        .collect();
    // Números que no se conocían: las menciones y los nombres del grupo se vuelven a pintar.
    if numeros_nuevos {
        let _ = app.emit("wa-names", serde_json::json!({ "perfil": wa.id, "jid": "", "name": "" }));
    }
    Ok(InfoGrupo {
        asunto: meta.subject.clone(),
        descripcion: meta.description.clone(),
        creado: meta.creation_time,
        creador: meta.creator.as_ref().map(|j| sin_dispositivo(&j.to_string())),
        integrantes,
    })
}

#[tauri::command]
pub async fn salir_grupo(state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    client.groups().leave(jid(&chat)?).await.map_err(|e| e.to_string())
}

/// Crea un grupo con los contactos elegidos y devuelve su identificador.
#[tauri::command]
pub async fn crear_grupo(
    state: State<'_, Perfiles>,
    perfil: String,
    nombre: String,
    integrantes: Vec<String>,
) -> Result<String, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let nombre = nombre.trim().to_string();
    if nombre.is_empty() {
        return Err("Escribe un nombre para el grupo".into());
    }
    let mut opciones = GroupCreateOptions::new(nombre.clone());
    for i in &integrantes {
        opciones = opciones.with_participant(GroupParticipantOptions::new(jid(i)?));
    }
    let creado = client.groups().create_group(opciones).await.map_err(|e| e.to_string())?;
    let id = creado.metadata.id.to_string();
    wa.prefs.set_name(&id, &nombre);
    Ok(id)
}

/// Encuesta: una pregunta y sus opciones; `varias` permite elegir más de una.
#[tauri::command]
pub async fn crear_encuesta(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    pregunta: String,
    opciones: Vec<String>,
    varias: bool,
) -> Result<Msg, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let opciones: Vec<String> = opciones.into_iter().map(|o| o.trim().to_string()).filter(|o| !o.is_empty()).collect();
    if pregunta.trim().is_empty() || opciones.len() < 2 {
        return Err("La encuesta necesita una pregunta y al menos dos opciones".into());
    }
    let cuantas = if varias { opciones.len() as u32 } else { 1 };
    let creada = client
        .polls()
        .create(jid(&chat)?, pregunta.trim(), &opciones, cuantas)
        .await
        .map_err(|e| e.to_string())?;
    let texto = format!(
        "📊 Encuesta: {}\n{}",
        pregunta.trim(),
        opciones.iter().map(|o| format!("• {o}")).collect::<Vec<_>>().join("\n")
    );
    let msg = Msg {
        id: creada.send_result().message_id.to_string(),
        chat,
        from_me: true,
        text: texto,
        ts: crate::now_secs(),
        estado: ENVIADO,
        ..Default::default()
    };
    guardar_enviado(&wa, &msg)?;
    Ok(msg)
}

// ---------- archivar, fijar, no leído ----------

/// Hasta qué mensaje llega el chat aquí: el teléfono lo usa para no desarchivarlo por mensajes viejos.
fn alcance(wa: &WaState, chat: &str, j: &Jid) -> Option<whatsapp_rust::SyncActionMessageRange> {
    let m = wa.store.page(chat, None).pop()?;
    let autor = if chat.ends_with("@g.us") && !m.from_me { m.sender.parse::<Jid>().ok() } else { None };
    let clave = referencia(j, &m.id, autor.as_ref(), m.from_me).ok()?;
    Some(whatsapp_rust::message_range(m.ts, None, [(clave, m.ts)]))
}

#[tauri::command]
pub async fn chat_archivar(state: State<'_, Perfiles>, perfil: String, chat: String, on: bool) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let j = jid(&chat)?;
    let hasta = alcance(&wa, &chat, &j);
    let r = if on { client.chat_actions().archive_chat(&j, hasta).await } else { client.chat_actions().unarchive_chat(&j, hasta).await };
    r.map_err(|e| e.to_string())?;
    wa.prefs.set_archivado(&chat, on);
    // Un chat archivado no puede quedar fijado.
    if on && wa.prefs.is_fijado(&chat) {
        let _ = client.chat_actions().unpin_chat(&j).await;
        wa.prefs.set_fijado(&chat, None);
    }
    Ok(())
}

#[tauri::command]
pub async fn chat_fijar(state: State<'_, Perfiles>, perfil: String, chat: String, on: bool) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let j = jid(&chat)?;
    let r = if on { client.chat_actions().pin_chat(&j).await } else { client.chat_actions().unpin_chat(&j).await };
    r.map_err(|e| e.to_string())?;
    wa.prefs.set_fijado(&chat, if on { Some(crate::now_secs() as u64) } else { None });
    Ok(())
}

#[tauri::command]
pub async fn chat_no_leido(state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    client
        .chat_actions()
        .mark_chat_as_read(&jid(&chat)?, false, None)
        .await
        .map_err(|e| e.to_string())?;
    wa.prefs.set_no_leidos(&chat, 1);
    Ok(())
}

// ---------- estados ----------

/// Contactos de la agenda con número (a quienes se muestran los estados propios).
fn destinatarios_estado(wa: &WaState) -> Vec<Jid> {
    let p = wa.prefs.snapshot();
    let mut v: Vec<String> = Vec::new();
    for k in p.names.keys() {
        if k.ends_with("@s.whatsapp.net") {
            v.push(k.clone());
        } else if let Some(pn) = p.lid_pn.get(k) {
            v.push(pn.clone());
        }
    }
    v.sort();
    v.dedup();
    v.iter().filter_map(|s| s.parse::<Jid>().ok()).collect()
}

#[derive(Serialize)]
pub struct Estados {
    mensajes: Vec<Msg>,
    vistos: Vec<String>,
    /// id de un estado propio → quién lo vio.
    vistos_por: HashMap<String, Vec<String>>,
}

/// Estados de las últimas 24 horas (propios y de contactos).
#[tauri::command(async)]
pub fn get_estados(state: State<'_, Perfiles>, perfil: String) -> Result<Estados, String> {
    let wa = state.cuenta(&perfil)?;
    let mut mensajes = wa.store.desde(ESTADOS, crate::now_secs() - 24 * 3600);
    media::marcar_locales(&wa, &mut mensajes);
    wa.extras.aplicar(&mut mensajes);
    mensajes.retain(|m| !m.eliminado);
    let p = wa.prefs.snapshot();
    let vistos = mensajes.iter().filter(|m| p.estados_vistos.contains(&m.id)).map(|m| m.id.clone()).collect();
    let vistos_por = mensajes
        .iter()
        .filter(|m| m.from_me)
        .map(|m| (m.id.clone(), wa.extras.vistos_estado(&m.id)))
        .collect();
    Ok(Estados { mensajes, vistos, vistos_por })
}

/// Estado visto: se avisa a quien lo publicó y se recuerda aquí.
#[tauri::command]
pub async fn marcar_estado_visto(state: State<'_, Perfiles>, perfil: String, id: String, autor: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    if !wa.prefs.marcar_estado_visto(&id) {
        return Ok(());
    }
    if let (Some(client), Ok(autor_jid)) = (wa.cliente(), autor.parse::<Jid>()) {
        let _ = client.mark_as_read(&Jid::status_broadcast(), Some(&autor_jid), &[id.as_str()]).await;
    }
    Ok(())
}

/// Publica un estado de texto con color de fondo ("#RRGGBB") y tipo de letra.
#[tauri::command]
pub async fn publicar_estado_texto(
    state: State<'_, Perfiles>,
    perfil: String,
    texto: String,
    color: String,
    fuente: i32,
) -> Result<Msg, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let texto = texto.trim().to_string();
    if texto.is_empty() {
        return Err("Escribe algo para tu estado".into());
    }
    let rgb = u32::from_str_radix(color.trim_start_matches('#'), 16).unwrap_or(0x00a884) & 0x00FF_FFFF;
    let argb = 0xFF00_0000 | rgb;
    let tipo_letra = wa::message::extended_text_message::FontType::from_i32(fuente)
        .unwrap_or(wa::message::extended_text_message::FontType::SYSTEM);
    let destinos = destinatarios_estado(&wa);
    if destinos.is_empty() {
        return Err("No hay contactos en tu agenda para mostrarles el estado".into());
    }
    let enviado = client
        .status()
        .send_text(&texto, argb, tipo_letra, &destinos, StatusSendOptions::default())
        .await
        .map_err(|e| e.to_string())?;
    let msg = Msg {
        id: enviado.message_id.to_string(),
        chat: ESTADOS.into(),
        from_me: true,
        text: texto,
        ts: crate::now_secs(),
        media: Some(Media { tipo: "texto".into(), extra: Some(format!("#{rgb:06x}|{}", tipo_letra.to_i32())), ..Default::default() }),
        ..Default::default()
    };
    wa.store.insert(&msg).map_err(|e| e.to_string())?;
    Ok(msg)
}

#[derive(Deserialize)]
struct MetaEstado {
    perfil: String,
    nombre: String,
    pie: Option<String>,
    /// Miniatura JPEG en base64 (la hace la interfaz con un canvas).
    miniatura: String,
    segundos: Option<u32>,
}

/// Publica una foto o un video como estado. El archivo llega como cuerpo binario y los datos en `x-meta`.
#[tauri::command]
pub async fn publicar_estado_media(request: Request<'_>, state: State<'_, Perfiles>) -> Result<Msg, String> {
    let InvokeBody::Raw(datos) = request.body() else {
        return Err("No llegó el archivo".into());
    };
    let meta = request
        .headers()
        .get("x-meta")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| "Faltan los datos del estado".to_string())?;
    let meta: MetaEstado = serde_json::from_slice(&B64.decode(meta).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let wa = state.cuenta(&meta.perfil)?;
    let client = cliente(&wa)?;
    let ext = meta.nombre.rsplit('.').next().unwrap_or("").to_lowercase();
    let es_video = matches!(ext.as_str(), "mp4" | "m4v" | "mov" | "webm" | "3gp" | "mkv");
    let miniatura = B64.decode(&meta.miniatura).unwrap_or_default();
    let destinos = destinatarios_estado(&wa);
    if destinos.is_empty() {
        return Err("No hay contactos en tu agenda para mostrarles el estado".into());
    }
    let largo = datos.len() as u64;
    let subido = client
        .upload(datos.clone(), if es_video { MediaType::Video } else { MediaType::Image }, UploadOptions::default())
        .await
        .map_err(|e| format!("No se pudo subir: {e}"))?;
    let pie = meta.pie.clone().filter(|p| !p.trim().is_empty());
    let enviado = if es_video {
        client
            .status()
            .send_video(subido, miniatura.clone(), meta.segundos.unwrap_or(0), pie.as_deref(), &destinos, StatusSendOptions::default())
            .await
    } else {
        client
            .status()
            .send_image(subido, miniatura.clone(), pie.as_deref(), &destinos, StatusSendOptions::default())
            .await
    }
    .map_err(|e| e.to_string())?;
    let msg = Msg {
        id: enviado.message_id.to_string(),
        chat: ESTADOS.into(),
        from_me: true,
        text: pie.unwrap_or_default(),
        ts: crate::now_secs(),
        media: Some(Media {
            tipo: if es_video { "video" } else { "imagen" }.into(),
            mime: Some(if es_video { "video/mp4" } else { "image/jpeg" }.into()),
            bytes: Some(largo),
            segundos: meta.segundos,
            miniatura: Some(B64.encode(&miniatura)).filter(|s| !s.is_empty()),
            ..Default::default()
        }),
        ..Default::default()
    };
    media::guardar_copia(&wa, &msg, None, Some(datos));
    wa.store.insert(&msg).map_err(|e| e.to_string())?;
    Ok(msg)
}

// ---------- canales ----------

#[derive(Serialize)]
pub struct CanalVista {
    jid: String,
    nombre: String,
    descripcion: String,
    seguidores: u64,
    verificado: bool,
    foto: Option<String>,
    ultimo: Option<Msg>,
}

/// URL pública de la foto de un canal (sus metadatos traen la ruta en el servidor).
pub fn url_foto_canal(ruta: &str) -> String {
    if ruta.starts_with("http") {
        ruta.to_string()
    } else {
        format!("https://mmg.whatsapp.net{ruta}")
    }
}

/// Canales que sigue la cuenta, con su último mensaje guardado.
#[tauri::command]
pub async fn canales_lista(state: State<'_, Perfiles>, perfil: String) -> Result<Vec<CanalVista>, String> {
    let wa = state.cuenta(&perfil)?;
    if let Some(client) = wa.cliente() {
        if let Ok(lista) = client.newsletter().list_subscribed().await {
            for c in lista {
                let id = c.jid.to_string();
                wa.prefs.set_name(&id, &c.name);
                wa.prefs.set_canal(
                    &id,
                    Canal {
                        nombre: c.name.clone(),
                        descripcion: c.description.clone().unwrap_or_default(),
                        seguidores: c.subscriber_count,
                        verificado: matches!(c.verification, whatsapp_rust::features::NewsletterVerification::Verified),
                        foto: c.preview_url.clone().or_else(|| c.picture_url.clone()),
                    },
                );
            }
        }
    }
    let p = wa.prefs.snapshot();
    let mut vistas: Vec<CanalVista> = p
        .canales
        .iter()
        .map(|(id, c)| {
            let mut ultimo = wa.store.page(id, None).pop();
            if let Some(u) = ultimo.as_mut() {
                wa.extras.aplicar(std::slice::from_mut(u));
            }
            CanalVista {
                jid: id.clone(),
                nombre: c.nombre.clone(),
                descripcion: c.descripcion.clone(),
                seguidores: c.seguidores,
                verificado: c.verificado,
                foto: c.foto.as_deref().map(url_foto_canal),
                ultimo,
            }
        })
        .collect();
    vistas.sort_by(|a, b| {
        let ta = a.ultimo.as_ref().map(|m| m.ts).unwrap_or(0);
        let tb = b.ultimo.as_ref().map(|m| m.ts).unwrap_or(0);
        tb.cmp(&ta)
    });
    Ok(vistas)
}

/// Deja de seguir un canal.
#[tauri::command]
pub async fn canal_dejar(state: State<'_, Perfiles>, perfil: String, canal: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    client.newsletter().leave(&jid(&canal)?).await.map_err(|e| e.to_string())?;
    wa.prefs.quitar_canal(&canal);
    Ok(())
}

/// Trae las publicaciones recientes de un canal y las guarda (sin duplicar).
#[tauri::command]
pub async fn canal_actualizar(state: State<'_, Perfiles>, perfil: String, canal: String) -> Result<usize, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    let (nuevos, cambiados) = actualizar_canal(&wa, &client, &canal, 40).await?;
    // La interfaz vuelve a pintar el canal si algo cambió (publicaciones nuevas o totales de reacciones).
    Ok(nuevos + cambiados)
}

/// Pide los conteos en vivo (reacciones) de un canal mientras está abierto. Devuelve en cuántos segundos hay
/// que renovarlo.
#[tauri::command]
pub async fn canal_en_vivo(state: State<'_, Perfiles>, perfil: String, canal: String) -> Result<u64, String> {
    let wa = state.cuenta(&perfil)?;
    let client = cliente(&wa)?;
    client
        .newsletter()
        .subscribe_live_updates(jid(&canal)?)
        .await
        .map_err(|e| e.to_string())
}

/// Trae las últimas publicaciones de un canal: guarda las nuevas y, de todas, su número en el servidor y los
/// totales de reacciones. Devuelve cuántas publicaciones eran nuevas y a cuántas les cambiaron los totales.
async fn actualizar_canal(wa: &WaState, client: &Arc<Client>, canal: &str, cuantas: u32) -> Result<(usize, usize), String> {
    let mensajes = client
        .newsletter()
        .get_messages(jid(canal)?, cuantas, None)
        .await
        .map_err(|e| e.to_string())?;
    let (mut nuevos, mut cambiados) = (0, 0);
    for nm in mensajes {
        let id = nm.message_id.as_ref().map(|m| m.to_string()).unwrap_or_else(|| format!("s{}", nm.server_id));
        wa.extras.servidor(canal, &id, nm.server_id);
        let totales = nm.reactions.iter().map(|r| Conteo { emoji: r.code.clone(), n: r.count }).collect();
        if wa.extras.conteos(&id, totales) {
            cambiados += 1;
        }
        let Some(contenido) = nm.message.as_ref() else { continue };
        let Some(ex) = media::extraer(contenido) else { continue };
        let msg = Msg {
            id,
            chat: canal.to_string(),
            sender: canal.to_string(),
            text: ex.texto,
            ts: nm.timestamp as i64,
            media: ex.media,
            ..Default::default()
        };
        if wa.store.insert(&msg).unwrap_or(false) {
            let _ = wa.search.add(&msg);
            nuevos += 1;
        }
    }
    Ok((nuevos, cambiados))
}

#[derive(Serialize, Default)]
pub struct MiCuenta {
    pn: Option<String>,
    lid: Option<String>,
}

/// Número e identificador nuevo de esta cuenta (para reconocer citas de mensajes propios).
#[tauri::command]
pub fn mi_cuenta(state: State<'_, Perfiles>, perfil: String) -> Result<MiCuenta, String> {
    let wa = state.cuenta(&perfil)?;
    let Some(client) = wa.cliente() else { return Ok(MiCuenta::default()) };
    Ok(MiCuenta {
        pn: client.pn().map(|j| j.to_non_ad().to_string()),
        lid: client.lid().map(|j| j.to_non_ad().to_string()),
    })
}
