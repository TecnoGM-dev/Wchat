// Archivos de los mensajes: fotos, videos, audios, notas de voz, documentos, stickers, contactos y
// ubicaciones. Al llegar se describen con su miniatura; el archivo se descarga cuando hace falta,
// cifrado de punta a punta desde el servidor, a la carpeta `media` de la cuenta.
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tauri::State;
use whatsapp_rust::download::DownloadLimits;
use whatsapp_rust::wacore::download::{Downloadable, MediaType};
use whatsapp_rust::wacore::proto_helpers::MessageExt;
use whatsapp_rust::waproto::whatsapp as wa;

use crate::perfiles::{Perfiles, WaState};
use crate::store::{Cita, Descarga, Media, Msg};
use whatsapp_rust::protobuf::Enumeration;

/// Texto y archivo de un mensaje recibido.
pub struct Extraido {
    pub texto: String,
    pub media: Option<Media>,
}

fn b64(v: &Option<Vec<u8>>) -> Option<String> {
    v.as_ref().filter(|b| !b.is_empty()).map(|b| B64.encode(b))
}

fn descarga(
    tipo: &str,
    direct_path: &Option<String>,
    url: &Option<String>,
    media_key: &Option<Vec<u8>>,
    sha: &Option<Vec<u8>>,
    enc: &Option<Vec<u8>>,
    largo: Option<u64>,
) -> Option<Descarga> {
    if direct_path.is_none() && url.is_none() {
        return None;
    }
    Some(Descarga {
        direct_path: direct_path.clone(),
        url: url.clone(),
        media_key: b64(media_key),
        file_sha256: b64(sha),
        file_enc_sha256: b64(enc),
        file_length: largo,
        tipo: tipo.into(),
    })
}

fn texto(v: &Option<String>) -> String {
    v.clone().unwrap_or_default()
}

/// Describe un mensaje: su texto (o pie de foto) y, si lo trae, su archivo.
/// Devuelve None para lo que no se muestra como mensaje (reacciones, avisos internos…).
pub fn extraer(m: &wa::Message) -> Option<Extraido> {
    let b = m.get_base_message();
    if let Some(x) = b.image_message.as_option() {
        return Some(Extraido {
            texto: texto(&x.caption),
            media: Some(Media {
                tipo: "imagen".into(),
                mime: x.mimetype.clone(),
                bytes: x.file_length,
                ancho: x.width,
                alto: x.height,
                miniatura: b64(&x.jpeg_thumbnail),
                descarga: descarga("image", &x.direct_path, &x.url, &x.media_key, &x.file_sha256, &x.file_enc_sha256, x.file_length),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.video_message.as_option().or_else(|| b.ptv_message.as_option()) {
        let gif = x.gif_playback.unwrap_or(false);
        return Some(Extraido {
            texto: texto(&x.caption),
            media: Some(Media {
                tipo: if gif { "gif" } else { "video" }.into(),
                mime: x.mimetype.clone(),
                bytes: x.file_length,
                segundos: x.seconds,
                ancho: x.width,
                alto: x.height,
                miniatura: b64(&x.jpeg_thumbnail),
                descarga: descarga("video", &x.direct_path, &x.url, &x.media_key, &x.file_sha256, &x.file_enc_sha256, x.file_length),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.audio_message.as_option() {
        let nota = x.ptt.unwrap_or(false);
        return Some(Extraido {
            texto: String::new(),
            media: Some(Media {
                tipo: if nota { "nota" } else { "audio" }.into(),
                mime: x.mimetype.clone(),
                bytes: x.file_length,
                segundos: x.seconds,
                onda: if nota { b64(&x.waveform) } else { None },
                descarga: descarga("audio", &x.direct_path, &x.url, &x.media_key, &x.file_sha256, &x.file_enc_sha256, x.file_length),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.document_message.as_option() {
        let nombre = x
            .file_name
            .clone()
            .filter(|n| !n.trim().is_empty())
            .or_else(|| x.title.clone().filter(|n| !n.trim().is_empty()));
        return Some(Extraido {
            texto: texto(&x.caption),
            media: Some(Media {
                tipo: "documento".into(),
                mime: x.mimetype.clone(),
                nombre,
                bytes: x.file_length,
                paginas: x.page_count,
                miniatura: b64(&x.jpeg_thumbnail),
                descarga: descarga("document", &x.direct_path, &x.url, &x.media_key, &x.file_sha256, &x.file_enc_sha256, x.file_length),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.sticker_message.as_option() {
        return Some(Extraido {
            texto: String::new(),
            media: Some(Media {
                tipo: "sticker".into(),
                mime: x.mimetype.clone().or_else(|| Some("image/webp".into())),
                bytes: x.file_length,
                ancho: x.width,
                alto: x.height,
                miniatura: b64(&x.png_thumbnail),
                descarga: descarga("sticker", &x.direct_path, &x.url, &x.media_key, &x.file_sha256, &x.file_enc_sha256, x.file_length),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.contact_message.as_option() {
        return Some(Extraido {
            texto: String::new(),
            media: Some(Media {
                tipo: "contacto".into(),
                nombre: x.display_name.clone(),
                extra: x.vcard.clone(),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.contacts_array_message.as_option() {
        let vcards: Vec<String> = x.contacts.iter().filter_map(|c| c.vcard.clone()).collect();
        let nombre = x
            .display_name
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| format!("{} contactos", x.contacts.len()));
        return Some(Extraido {
            texto: String::new(),
            media: Some(Media {
                tipo: "contacto".into(),
                nombre: Some(nombre),
                extra: Some(vcards.join("\n")),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.location_message.as_option() {
        return Some(Extraido {
            texto: String::new(),
            media: Some(Media {
                tipo: "ubicacion".into(),
                nombre: x.name.clone().filter(|n| !n.trim().is_empty()).or_else(|| x.address.clone()),
                extra: coordenadas(x.degrees_latitude, x.degrees_longitude),
                miniatura: b64(&x.jpeg_thumbnail),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.live_location_message.as_option() {
        return Some(Extraido {
            texto: texto(&x.caption),
            media: Some(Media {
                tipo: "ubicacion".into(),
                nombre: Some("Ubicación en tiempo real".into()),
                extra: coordenadas(x.degrees_latitude, x.degrees_longitude),
                miniatura: b64(&x.jpeg_thumbnail),
                ..Default::default()
            }),
        });
    }
    if let Some(x) = b.poll_creation_message.as_option().or_else(|| b.poll_creation_message_v3.as_option()) {
        let pregunta = x.name.clone().unwrap_or_default();
        let opciones: Vec<String> = x.options.iter().filter_map(|o| o.option_name.clone()).map(|o| format!("• {o}")).collect();
        let texto = if opciones.is_empty() {
            format!("📊 Encuesta: {pregunta}")
        } else {
            format!("📊 Encuesta: {pregunta}\n{}", opciones.join("\n"))
        };
        return Some(Extraido { texto, media: None });
    }
    // Estados de texto: llevan color de fondo.
    if let Some(x) = b.extended_text_message.as_option() {
        if let (Some(argb), Some(t)) = (x.background_argb, x.text.as_ref()) {
            // Color de fondo y tipo de letra: "#rrggbb|n".
            let fuente = x.font.as_ref().map(|f| f.to_i32()).unwrap_or(0);
            return Some(Extraido {
                texto: t.clone(),
                media: Some(Media {
                    tipo: "texto".into(),
                    extra: Some(format!("#{:06x}|{fuente}", argb & 0x00FF_FFFF)),
                    ..Default::default()
                }),
            });
        }
    }
    m.text_content().map(|t| Extraido { texto: t.to_string(), media: None })
}

/// Mensaje citado, cuando el mensaje responde a otro.
pub fn cita(m: &wa::Message) -> Option<Cita> {
    let ctx = m.context_info()?;
    let id = ctx.stanza_id.clone().filter(|s| !s.is_empty())?;
    let (texto, tipo) = match ctx.quoted_message.as_option().and_then(extraer) {
        Some(ex) => {
            let tipo = ex.media.as_ref().map(|md| md.tipo.clone());
            let resumen = Msg { text: ex.texto, media: ex.media, ..Default::default() }.resumen();
            (resumen, tipo)
        }
        None => (String::new(), None),
    };
    Some(Cita { id, autor: crate::prefs::sin_dispositivo(ctx.participant.as_deref().unwrap_or("")), texto, tipo })
}

fn coordenadas(lat: Option<f64>, lng: Option<f64>) -> Option<String> {
    match (lat, lng) {
        (Some(a), Some(b)) => Some(format!("{a},{b}")),
        _ => None,
    }
}

// ---------- descarga ----------

/// Datos de descarga ya decodificados, en la forma que pide la librería.
struct Fuente {
    direct_path: Option<String>,
    media_key: Option<Vec<u8>>,
    enc: Option<Vec<u8>>,
    sha: Option<Vec<u8>>,
    largo: Option<u64>,
    tipo: MediaType,
}

impl Downloadable for Fuente {
    fn direct_path(&self) -> Option<&str> {
        self.direct_path.as_deref()
    }
    fn media_key(&self) -> Option<&[u8]> {
        self.media_key.as_deref()
    }
    fn file_enc_sha256(&self) -> Option<&[u8]> {
        self.enc.as_deref()
    }
    fn file_sha256(&self) -> Option<&[u8]> {
        self.sha.as_deref()
    }
    fn file_length(&self) -> Option<u64> {
        self.largo
    }
    fn app_info(&self) -> MediaType {
        self.tipo
    }
}

fn fuente(d: &Descarga) -> Result<Fuente, String> {
    let dec = |s: &Option<String>| -> Result<Option<Vec<u8>>, String> {
        s.as_ref().map(|t| B64.decode(t).map_err(|e| format!("datos de descarga dañados: {e}"))).transpose()
    };
    let tipo = match d.tipo.as_str() {
        "image" => MediaType::Image,
        "video" => MediaType::Video,
        "audio" => MediaType::Audio,
        "document" => MediaType::Document,
        "sticker" => MediaType::Sticker,
        otro => return Err(format!("tipo de archivo desconocido: {otro}")),
    };
    Ok(Fuente {
        direct_path: d.direct_path.clone(),
        media_key: dec(&d.media_key)?,
        enc: dec(&d.file_enc_sha256)?,
        sha: dec(&d.file_sha256)?,
        largo: d.file_length,
        tipo,
    })
}

/// Carpeta de archivos descargados de una cuenta.
pub fn carpeta(wa: &WaState) -> PathBuf {
    wa.dir.join("media")
}

/// Nombre de archivo válido en Windows, conservando acentos y la extensión.
pub fn nombre_valido(nombre: &str) -> String {
    let limpio: String = nombre
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '_' } else { c })
        .collect();
    let limpio = limpio.trim().trim_end_matches(['.', ' ']).to_string();
    let p = Path::new(&limpio);
    let ext = p.extension().map(|e| e.to_string_lossy().into_owned());
    let base: String = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().chars().take(60).collect();
    match ext {
        Some(e) if !e.is_empty() => format!("{base}.{}", e.chars().take(10).collect::<String>()),
        _ => base,
    }
}

fn id_valido(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

/// Extensión según el tipo de archivo.
pub fn extension(media: &Media) -> String {
    if media.tipo == "documento" {
        if let Some(e) = media.nombre.as_deref().and_then(|n| Path::new(n).extension()) {
            return e.to_string_lossy().to_lowercase();
        }
    }
    let mime = media.mime.as_deref().unwrap_or("").split(';').next().unwrap_or("").trim().to_lowercase();
    let ext = match mime.as_str() {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "video/mp4" => "mp4",
        "video/3gpp" => "3gp",
        "video/quicktime" => "mov",
        "video/webm" => "webm",
        "audio/ogg" | "audio/opus" => "ogg",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => "m4a",
        "audio/aac" => "aac",
        "audio/amr" => "amr",
        "audio/wav" | "audio/x-wav" => "wav",
        "application/pdf" => "pdf",
        "application/msword" => "doc",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => "docx",
        "application/vnd.ms-excel" => "xls",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => "xlsx",
        "application/vnd.ms-powerpoint" => "ppt",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation" => "pptx",
        "application/zip" => "zip",
        "text/plain" => "txt",
        _ => match media.tipo.as_str() {
            "imagen" => "jpg",
            "video" | "gif" => "mp4",
            "nota" | "audio" => "ogg",
            "sticker" => "webp",
            _ => "bin",
        },
    };
    ext.to_string()
}

/// Dónde queda (o quedará) el archivo de un mensaje en este equipo.
pub fn ruta_local(wa: &WaState, msg: &Msg) -> Option<PathBuf> {
    let media = msg.media.as_ref()?;
    if matches!(media.tipo.as_str(), "contacto" | "ubicacion") {
        return None;
    }
    let base = id_valido(&msg.id);
    let nombre = match (media.tipo.as_str(), media.nombre.as_deref()) {
        ("documento", Some(n)) if !n.trim().is_empty() => format!("{base}-{}", nombre_valido(n)),
        _ => format!("{base}.{}", extension(media)),
    };
    Some(carpeta(wa).join(nombre))
}

/// Marca en cada mensaje la ruta de su archivo si ya está en este equipo.
pub fn marcar_locales(wa: &WaState, msgs: &mut [Msg]) {
    for m in msgs.iter_mut() {
        if let Some(r) = ruta_local(wa, m) {
            if r.exists() {
                if let Some(md) = m.media.as_mut() {
                    md.local = Some(r.to_string_lossy().into_owned());
                }
            }
        }
    }
}

/// Guarda en la carpeta de la cuenta una copia del archivo que se envió desde aquí.
pub fn guardar_copia(wa: &WaState, msg: &Msg, origen: Option<&Path>, datos: Option<&[u8]>) {
    let Some(ruta) = ruta_local(wa, msg) else { return };
    if std::fs::create_dir_all(carpeta(wa)).is_err() {
        return;
    }
    let _ = match (origen, datos) {
        (_, Some(d)) => std::fs::write(&ruta, d).map(|_| ()),
        (Some(o), None) => std::fs::copy(o, &ruta).map(|_| ()),
        _ => Ok(()),
    };
}

/// Descarga y descifra un archivo del servidor.
pub async fn bajar(wa: &WaState, d: &Descarga) -> Result<Vec<u8>, String> {
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    let f = fuente(d)?;
    client
        .download(&f, DownloadLimits::default())
        .await
        .map_err(|e| format!("No se pudo descargar el archivo: {e}"))
}

/// Escribe un archivo completo o nada (primero a un temporal y luego se renombra).
pub fn escribir_entero(ruta: &Path, datos: &[u8]) -> Result<(), String> {
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let parcial = PathBuf::from(format!("{}.parcial", ruta.to_string_lossy()));
    std::fs::write(&parcial, datos).map_err(|e| e.to_string())?;
    std::fs::rename(&parcial, ruta).map_err(|e| e.to_string())
}

/// El archivo de un mensaje guardado en este equipo; lo descarga si todavía no estaba.
pub async fn archivo_de(wa: &WaState, msg: &Msg) -> Result<PathBuf, String> {
    let ruta = ruta_local(wa, msg).ok_or_else(|| "Este mensaje no tiene archivo".to_string())?;
    if ruta.exists() {
        return Ok(ruta);
    }
    let d = msg
        .media
        .as_ref()
        .and_then(|m| m.descarga.as_ref())
        .ok_or_else(|| "Este archivo ya no está disponible para descargar".to_string())?;
    let datos = bajar(wa, d).await?;
    escribir_entero(&ruta, &datos)?;
    Ok(ruta)
}

/// Descarga el archivo de un mensaje (si no estaba ya) y devuelve su ruta en este equipo.
#[tauri::command]
pub async fn media_descargar(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    id: String,
) -> Result<String, String> {
    let wa = state.cuenta(&perfil)?;
    let msg = wa.store.find(&chat, &id).ok_or_else(|| "No encontré ese mensaje".to_string())?;
    Ok(archivo_de(&wa, &msg).await?.to_string_lossy().into_owned())
}

/// Abre un archivo descargado con la aplicación predeterminada (visor de PDF, Word, reproductor…).
#[tauri::command]
pub fn abrir_archivo(state: State<'_, Perfiles>, perfil: String, ruta: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let base = carpeta(&wa).canonicalize().map_err(|_| "Todavía no hay archivos descargados".to_string())?;
    let r = Path::new(&ruta).canonicalize().map_err(|_| "El archivo ya no existe".to_string())?;
    if !r.starts_with(&base) {
        return Err("Solo se abren archivos de esta cuenta".into());
    }
    // Se abre con la ruta normal: en Windows la canónica lleva el prefijo \\?\ y algunos programas no la aceptan.
    open::that(Path::new(&ruta)).map_err(|e| e.to_string())
}

/// Archivos, enlaces y documentos de una conversación (panel de información del contacto).
#[tauri::command(async)]
pub fn media_del_chat(state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<Vec<Msg>, String> {
    let wa = state.cuenta(&perfil)?;
    let mut v = wa.store.con_media(&chat);
    marcar_locales(&wa, &mut v);
    wa.extras.aplicar(&mut v);
    v.retain(|m| !m.eliminado);
    Ok(v)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use whatsapp_rust::waproto::protobuf::MessageField;

    #[test]
    fn describe_foto_con_pie_y_datos_de_descarga() {
        let mut img = wa::message::ImageMessage::default();
        img.caption = Some("Mira esto".into());
        img.mimetype = Some("image/jpeg".into());
        img.jpeg_thumbnail = Some(vec![1, 2, 3]);
        img.direct_path = Some("/v/t62/abc".into());
        img.media_key = Some(vec![9; 32]);
        img.file_length = Some(1234);
        let mut m = wa::Message::default();
        m.image_message = MessageField::some(img);
        let e = extraer(&m).expect("una foto se muestra");
        assert_eq!(e.texto, "Mira esto");
        let media = e.media.unwrap();
        assert_eq!(media.tipo, "imagen");
        assert_eq!(media.miniatura.as_deref(), Some("AQID"));
        let d = media.descarga.unwrap();
        assert_eq!(d.tipo, "image");
        assert_eq!(d.direct_path.as_deref(), Some("/v/t62/abc"));
        let f = fuente(&d).unwrap();
        assert_eq!(f.media_key.as_deref(), Some(&[9u8; 32][..]));
        assert_eq!(f.file_length(), Some(1234));
    }

    #[test]
    fn describe_documento_nota_de_voz_sticker_y_ubicacion() {
        let mut doc = wa::message::DocumentMessage::default();
        doc.file_name = Some("Cotización 2026.pdf".into());
        doc.mimetype = Some("application/pdf".into());
        doc.page_count = Some(3);
        let mut m = wa::Message::default();
        m.document_message = MessageField::some(doc);
        let media = extraer(&m).unwrap().media.unwrap();
        assert_eq!((media.tipo.as_str(), media.paginas), ("documento", Some(3)));
        assert_eq!(extension(&media), "pdf");

        let mut audio = wa::message::AudioMessage::default();
        audio.ptt = Some(true);
        audio.seconds = Some(12);
        let mut m = wa::Message::default();
        m.audio_message = MessageField::some(audio);
        let media = extraer(&m).unwrap().media.unwrap();
        assert_eq!((media.tipo.as_str(), media.segundos), ("nota", Some(12)));

        let mut st = wa::message::StickerMessage::default();
        st.direct_path = Some("/v/st".into());
        let mut m = wa::Message::default();
        m.sticker_message = MessageField::some(st);
        let media = extraer(&m).unwrap().media.unwrap();
        assert_eq!((media.tipo.as_str(), extension(&media).as_str()), ("sticker", "webp"));

        let mut loc = wa::message::LocationMessage::default();
        loc.degrees_latitude = Some(21.12);
        loc.degrees_longitude = Some(-101.68);
        loc.name = Some("Oficina".into());
        let mut m = wa::Message::default();
        m.location_message = MessageField::some(loc);
        let media = extraer(&m).unwrap().media.unwrap();
        assert_eq!(media.extra.as_deref(), Some("21.12,-101.68"));
    }

    #[test]
    fn el_texto_sigue_siendo_texto_y_lo_demas_se_ignora() {
        let mut m = wa::Message::default();
        m.conversation = Some("hola".into());
        let e = extraer(&m).unwrap();
        assert!(e.media.is_none());
        assert_eq!(e.texto, "hola");
        assert!(extraer(&wa::Message::default()).is_none(), "un mensaje vacío no se muestra");
    }

    #[test]
    fn nombres_de_archivo_validos_en_windows() {
        assert_eq!(nombre_valido("Reporte: final?.pdf"), "Reporte_ final_.pdf");
        assert_eq!(nombre_valido("Cotización 2026.pdf"), "Cotización 2026.pdf");
    }
}
