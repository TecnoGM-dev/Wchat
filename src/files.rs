// Envío de archivos al chat abierto: arrastrar y soltar (por ruta), adjuntar desde el selector de
// archivos o pegar una imagen (por bytes), con pie de foto opcional y la opción de mandarlo como
// documento. Los archivos se suben cifrados al servidor, igual que en la app oficial;
// aquí solo queda una copia en la carpeta de la cuenta para verlos en el chat.
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde::Deserialize;
use tauri::ipc::{InvokeBody, Request};
use tauri::State;
use whatsapp_rust::media::{audio_message, document_message, image_message, video_message};
use whatsapp_rust::media::{AudioOptions, DocumentOptions, ImageOptions, VideoOptions};
use whatsapp_rust::wacore::download::MediaType;
use whatsapp_rust::waproto::protobuf::MessageField;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::{Jid, UploadOptions};

use crate::media;
use crate::perfiles::{Perfiles, WaState};
use crate::store::{Media, Msg};

#[derive(Clone, Copy, PartialEq)]
enum Tipo {
    Imagen,
    Video,
    Audio,
    Documento,
}

fn clasifica(ext: &str) -> (Tipo, &'static str) {
    match ext {
        "jpg" | "jpeg" | "jfif" => (Tipo::Imagen, "image/jpeg"),
        "png" => (Tipo::Imagen, "image/png"),
        "gif" => (Tipo::Imagen, "image/gif"),
        "webp" => (Tipo::Imagen, "image/webp"),
        "mp4" | "m4v" => (Tipo::Video, "video/mp4"),
        "mov" => (Tipo::Video, "video/quicktime"),
        "webm" => (Tipo::Video, "video/webm"),
        "mkv" => (Tipo::Video, "video/x-matroska"),
        "3gp" => (Tipo::Video, "video/3gpp"),
        "ogg" | "opus" => (Tipo::Audio, "audio/ogg; codecs=opus"),
        "mp3" => (Tipo::Audio, "audio/mpeg"),
        "m4a" => (Tipo::Audio, "audio/mp4"),
        "aac" => (Tipo::Audio, "audio/aac"),
        "wav" => (Tipo::Audio, "audio/wav"),
        "pdf" => (Tipo::Documento, "application/pdf"),
        "txt" => (Tipo::Documento, "text/plain"),
        "csv" => (Tipo::Documento, "text/csv"),
        "doc" => (Tipo::Documento, "application/msword"),
        "docx" => (Tipo::Documento, "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "xls" => (Tipo::Documento, "application/vnd.ms-excel"),
        "xlsx" => (Tipo::Documento, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "ppt" => (Tipo::Documento, "application/vnd.ms-powerpoint"),
        "pptx" => (Tipo::Documento, "application/vnd.openxmlformats-officedocument.presentationml.presentation"),
        "zip" => (Tipo::Documento, "application/zip"),
        "rar" => (Tipo::Documento, "application/vnd.rar"),
        _ => (Tipo::Documento, "application/octet-stream"),
    }
}

fn ahora_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Sube y envía un archivo; guarda el mensaje y la copia local. Devuelve el mensaje guardado.
async fn enviar_uno(
    wa: &WaState,
    chat: &str,
    nombre: &str,
    datos: Vec<u8>,
    pie: Option<String>,
    menciones: Vec<String>,
    como_documento: bool,
) -> Result<Msg, String> {
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
    let ext = Path::new(nombre)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let (detectado, mime) = clasifica(&ext);
    let tipo = if como_documento { Tipo::Documento } else { detectado };
    let largo = datos.len() as u64;
    let pie = pie.filter(|p| !p.trim().is_empty());
    // A quién menciona el pie (al reenviar una foto de un grupo).
    let contexto = (pie.is_some() && !menciones.is_empty()).then(|| {
        let mut c = wa::ContextInfo::default();
        c.mentioned_jid = menciones;
        Box::new(c)
    });

    // Copia local antes de subir (se renombra con el id del mensaje al terminar).
    let carpeta = media::carpeta(wa);
    let _ = std::fs::create_dir_all(&carpeta);
    let temporal: PathBuf = carpeta.join(format!("enviando-{}-{}", ahora_ms(), media::nombre_valido(nombre)));
    let _ = std::fs::write(&temporal, &datos);

    let media_type = match tipo {
        Tipo::Imagen => MediaType::Image,
        Tipo::Video => MediaType::Video,
        Tipo::Audio => MediaType::Audio,
        Tipo::Documento => MediaType::Document,
    };
    let subido = match client.upload(datos, media_type, UploadOptions::default()).await {
        Ok(s) => s,
        Err(e) => {
            let _ = std::fs::remove_file(&temporal);
            return Err(format!("No se pudo subir {nombre}: {e}"));
        }
    };
    let mensaje = match tipo {
        Tipo::Imagen => {
            let mut o = ImageOptions::default();
            o.mimetype = Some(mime.into());
            o.caption = pie.clone();
            o.context_info = contexto;
            image_message(subido, o)
        }
        Tipo::Video => {
            let mut o = VideoOptions::default();
            o.mimetype = Some(mime.into());
            o.caption = pie.clone();
            o.context_info = contexto;
            video_message(subido, o)
        }
        Tipo::Audio => {
            let mut o = AudioOptions::default();
            o.mimetype = Some(mime.into());
            o.ptt = Some(false);
            audio_message(subido, o)
        }
        Tipo::Documento => {
            let mut o = DocumentOptions::default();
            o.mimetype = Some(mime.into());
            o.file_name = Some(nombre.to_string());
            o.caption = pie.clone();
            o.context_info = contexto;
            document_message(subido, o)
        }
    };
    let enviado = match client.send_message(jid, mensaje).await {
        Ok(e) => e,
        Err(e) => {
            let _ = std::fs::remove_file(&temporal);
            return Err(format!("No se pudo enviar {nombre}: {e}"));
        }
    };
    let msg = Msg {
        id: enviado.message_id.to_string(),
        chat: chat.to_string(),
        sender: String::new(),
        from_me: true,
        text: pie.unwrap_or_default(),
        ts: crate::now_secs(),
        media: Some(Media {
            tipo: match tipo {
                Tipo::Imagen => "imagen",
                Tipo::Video => "video",
                Tipo::Audio => "audio",
                Tipo::Documento => "documento",
            }
            .into(),
            mime: Some(mime.into()),
            nombre: Some(nombre.to_string()),
            bytes: Some(largo),
            ..Default::default()
        }),
        ..Default::default()
    };
    match media::ruta_local(wa, &msg) {
        Some(destino) => {
            let _ = std::fs::rename(&temporal, destino);
        }
        None => {
            let _ = std::fs::remove_file(&temporal);
        }
    }
    wa.store.insert(&msg).map_err(|e| e.to_string())?;
    let _ = wa.search.add(&msg);
    wa.extras.subir_estado(&msg.id, crate::extras::ENVIADO);
    let mut msg = msg;
    msg.estado = crate::extras::ENVIADO;
    Ok(msg)
}

/// Envía archivos por ruta (arrastrar y soltar). El pie de foto va con el primero.
#[tauri::command]
pub async fn send_files(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    paths: Vec<String>,
    pie: Option<String>,
    como_documento: Option<bool>,
    menciones: Option<Vec<String>>,
) -> Result<Vec<Msg>, String> {
    let wa = state.cuenta(&perfil)?;
    let mut enviados = Vec::new();
    for (i, ruta) in paths.iter().enumerate() {
        let path = Path::new(ruta);
        let nombre = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "archivo".into());
        let datos = std::fs::read(path).map_err(|e| format!("No se pudo leer {nombre}: {e}"))?;
        let (pie, menciones) = if i == 0 { (pie.clone(), menciones.clone().unwrap_or_default()) } else { Default::default() };
        enviados.push(enviar_uno(&wa, &chat, &nombre, datos, pie, menciones, como_documento.unwrap_or(false)).await?);
    }
    Ok(enviados)
}

#[derive(Deserialize)]
struct MetaDatos {
    perfil: String,
    chat: String,
    nombre: String,
    pie: Option<String>,
    documento: Option<bool>,
}

/// Envía un archivo que llega como bytes (selector de archivos o imagen pegada). Los datos del envío
/// van en el encabezado `x-meta` (JSON en base64) y el archivo como cuerpo binario.
#[tauri::command]
pub async fn send_datos(request: Request<'_>, state: State<'_, Perfiles>) -> Result<Msg, String> {
    let InvokeBody::Raw(datos) = request.body() else {
        return Err("No llegaron los datos del archivo".into());
    };
    let meta = request
        .headers()
        .get("x-meta")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| "Faltan los datos del envío".to_string())?;
    let meta = B64.decode(meta).map_err(|e| e.to_string())?;
    let meta: MetaDatos = serde_json::from_slice(&meta).map_err(|e| e.to_string())?;
    let wa = state.cuenta(&meta.perfil)?;
    enviar_uno(&wa, &meta.chat, &meta.nombre, datos.clone(), meta.pie, Vec::new(), meta.documento.unwrap_or(false)).await
}

/// Envía una tarjeta de contacto (vCard) al chat.
#[tauri::command]
pub async fn send_contacto(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    nombre: String,
    telefono: String,
) -> Result<Msg, String> {
    let wa = state.cuenta(&perfil)?;
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
    let digitos: String = telefono.chars().filter(|c| c.is_ascii_digit()).collect();
    if digitos.is_empty() {
        return Err("Ese contacto no tiene número".into());
    }
    let vcard = format!(
        "BEGIN:VCARD\nVERSION:3.0\nN:;{nombre};;;\nFN:{nombre}\nTEL;type=CELL;type=VOICE;waid={digitos}:+{digitos}\nEND:VCARD"
    );
    let mut tarjeta = wa::message::ContactMessage::default();
    tarjeta.display_name = Some(nombre.clone());
    tarjeta.vcard = Some(vcard.clone());
    let mut mensaje = wa::Message::default();
    mensaje.contact_message = MessageField::some(tarjeta);
    let enviado = client
        .send_message(jid, mensaje)
        .await
        .map_err(|e| format!("No se pudo enviar el contacto: {e}"))?;
    let msg = Msg {
        id: enviado.message_id.to_string(),
        chat,
        sender: String::new(),
        from_me: true,
        text: String::new(),
        ts: crate::now_secs(),
        media: Some(Media { tipo: "contacto".into(), nombre: Some(nombre), extra: Some(vcard), ..Default::default() }),
        ..Default::default()
    };
    wa.store.insert(&msg).map_err(|e| e.to_string())?;
    let _ = wa.search.add(&msg);
    wa.extras.subir_estado(&msg.id, crate::extras::ENVIADO);
    let mut msg = msg;
    msg.estado = crate::extras::ENVIADO;
    Ok(msg)
}
