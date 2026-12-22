// Stickers y GIF para enviar desde la PC, como en la app del teléfono.
//
// - Favoritos: los que se marcan con estrella en el teléfono llegan aquí por la sincronización
//   entre dispositivos, y los que se marcan aquí llegan al teléfono.
// - Recientes: los que esta cuenta envió, desde aquí o desde el teléfono.
// - En tus chats: los que te mandaron.
// Para enviar uno se descarga su archivo del servidor (cifrado de punta a punta), se sube
// otra vez y sale como sticker o como GIF. Todo queda en la carpeta de la cuenta, en este equipo.
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use whatsapp_rust::media::{video_message, VideoOptions};
use whatsapp_rust::wacore::download::MediaType;
use whatsapp_rust::waproto::protobuf::MessageField;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::{schemas, AppStateResyncMode, Jid, UploadOptions, WAPatchName};

use crate::media;
use crate::perfiles::{Perfiles, WaState};
use crate::store::{Descarga, Media, Msg};

/// Cuántos se muestran de cada grupo.
const MAX_RECIENTES: usize = 32;
const MAX_RECIBIDOS: usize = 64;

fn ahora_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Un sticker favorito, con lo necesario para descargarlo del servidor.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Favorito {
    /// Huella del archivo (SHA-256 en base64): así se identifica cada sticker.
    pub hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_enc_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ancho: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alto: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub largo: Option<u64>,
    #[serde(default)]
    pub lottie: bool,
    #[serde(default)]
    pub avatar: bool,
    /// Cuándo se marcó, en milisegundos.
    #[serde(default)]
    pub ts: i64,
}

impl Favorito {
    /// Lo que llega del teléfono por la sincronización.
    pub fn desde_accion(hash: &str, a: &wa::sync_action_value::StickerAction, ts: i64) -> Self {
        let b = |v: &Option<Vec<u8>>| v.as_ref().filter(|x| !x.is_empty()).map(|x| B64.encode(x));
        Favorito {
            hash: hash.to_string(),
            direct_path: a.direct_path.clone(),
            url: a.url.clone(),
            media_key: b(&a.media_key),
            file_enc_sha256: b(&a.file_enc_sha256),
            mime: a.mimetype.clone(),
            ancho: a.width,
            alto: a.height,
            largo: a.file_length,
            lottie: a.is_lottie.unwrap_or(false),
            avatar: a.is_avatar_sticker.unwrap_or(false),
            ts,
        }
    }

    /// Un sticker que llegó (o se envió) en un chat.
    fn desde_mensaje(m: &Msg) -> Result<Self, String> {
        let md = m
            .media
            .as_ref()
            .filter(|x| x.tipo == "sticker")
            .ok_or_else(|| "Solo los stickers se pueden agregar a favoritos".to_string())?;
        let d = md
            .descarga
            .as_ref()
            .ok_or_else(|| "A este sticker le faltan datos para sincronizarlo con tu teléfono".to_string())?;
        let hash = d
            .file_sha256
            .clone()
            .filter(|h| !h.is_empty())
            .ok_or_else(|| "A este sticker le faltan datos para sincronizarlo con tu teléfono".to_string())?;
        Ok(Favorito {
            hash,
            direct_path: d.direct_path.clone(),
            url: d.url.clone(),
            media_key: d.media_key.clone(),
            file_enc_sha256: d.file_enc_sha256.clone(),
            mime: md.mime.clone(),
            ancho: md.ancho,
            alto: md.alto,
            largo: d.file_length.or(md.bytes),
            lottie: es_lottie(md.mime.as_deref()),
            avatar: false,
            ts: 0,
        })
    }

    fn descarga(&self) -> Descarga {
        Descarga {
            direct_path: self.direct_path.clone(),
            url: self.url.clone(),
            media_key: self.media_key.clone(),
            file_sha256: Some(self.hash.clone()),
            file_enc_sha256: self.file_enc_sha256.clone(),
            file_length: self.largo,
            tipo: "sticker".into(),
        }
    }

    /// La acción que se sincroniza con el teléfono al marcarlo o desmarcarlo.
    fn accion(&self, favorito: bool) -> Result<wa::sync_action_value::StickerAction, String> {
        let dec = |s: &Option<String>| s.as_ref().and_then(|t| B64.decode(t).ok());
        let mut a = wa::sync_action_value::StickerAction::default();
        a.url = self.url.clone();
        a.direct_path = self.direct_path.clone();
        a.media_key = dec(&self.media_key);
        a.file_enc_sha256 = dec(&self.file_enc_sha256);
        a.mimetype = Some(self.mime.clone().unwrap_or_else(|| "image/webp".into()));
        a.width = self.ancho;
        a.height = self.alto;
        a.file_length = self.largo;
        a.is_favorite = Some(favorito);
        a.is_lottie = Some(self.lottie);
        a.is_avatar_sticker = Some(self.avatar);
        // Sin estos datos el teléfono no podría descargarlo.
        if favorito && (a.direct_path.is_none() || a.media_key.is_none() || a.file_enc_sha256.is_none()) {
            return Err("A este sticker le faltan datos para sincronizarlo con tu teléfono".into());
        }
        Ok(a)
    }
}

/// Stickers animados en formato Lottie: no se pueden mostrar ni enviar desde aquí.
fn es_lottie(mime: Option<&str>) -> bool {
    mime.is_some_and(|m| m != "image/webp")
}

#[derive(Serialize, Deserialize, Default)]
struct Datos {
    #[serde(default)]
    favoritos: Vec<Favorito>,
    /// Stickers quitados de "Recientes" en el teléfono: huella → hasta cuándo (ms) se ocultan.
    #[serde(default)]
    quitados: HashMap<String, i64>,
}

/// Favoritos y recientes quitados de una cuenta (stickers.json en su carpeta).
pub struct Stickers {
    path: PathBuf,
    datos: Mutex<Datos>,
    /// Mientras se repasa la sincronización para traer los favoritos se ignora lo demás que trae
    /// (leído, archivado, fijado): es estado anterior y podría, por ejemplo, dar por leído un chat con
    /// mensajes nuevos. Segundos (reloj del sistema) hasta los que dura el repaso.
    repaso_hasta: AtomicI64,
}

impl Stickers {
    pub fn open(dir: &Path) -> Self {
        let path = dir.join("stickers.json");
        let datos = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self { path, datos: Mutex::new(datos), repaso_hasta: AtomicI64::new(0) }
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

    /// Un sticker se marcó (o desmarcó) como favorito, en el teléfono o aquí. Devuelve true si cambió algo.
    pub fn poner_favorito(&self, fav: Favorito, si: bool) -> bool {
        self.cambiar(|d| {
            match (si, d.favoritos.iter().position(|f| f.hash == fav.hash)) {
                (true, Some(i)) if d.favoritos[i] == fav => return false,
                (true, Some(i)) => d.favoritos[i] = fav,
                (true, None) => d.favoritos.push(fav),
                (false, Some(i)) => {
                    d.favoritos.remove(i);
                }
                (false, None) => return false,
            }
            d.favoritos.sort_by(|a, b| b.ts.cmp(&a.ts));
            true
        })
    }

    pub fn favorito(&self, hash: &str) -> Option<Favorito> {
        self.datos.lock().ok()?.favoritos.iter().find(|f| f.hash == hash).cloned()
    }

    pub fn cuantos_favoritos(&self) -> usize {
        self.datos.lock().map(|d| d.favoritos.len()).unwrap_or(0)
    }

    /// En el teléfono se quitó un sticker de "Recientes" (lo enviado hasta `hasta` ms deja de mostrarse).
    pub fn quitar_reciente(&self, hash: &str, hasta: Option<i64>) -> bool {
        let hasta = hasta.unwrap_or(i64::MAX);
        self.cambiar(|d| d.quitados.insert(hash.to_string(), hasta) != Some(hasta))
    }

    pub fn en_repaso(&self) -> bool {
        crate::now_secs() < self.repaso_hasta.load(Ordering::SeqCst)
    }

    fn repaso_por(&self, segundos: i64) {
        self.repaso_hasta.store(crate::now_secs() + segundos, Ordering::SeqCst);
    }

    /// Al cerrar sesión se borra todo.
    pub fn limpiar(&self) {
        self.cambiar(|d| {
            *d = Datos::default();
            true
        });
    }
}

// ---------- panel de stickers y GIF ----------

/// Un sticker o GIF del panel.
#[derive(Serialize, Clone, Debug)]
pub struct Elemento {
    /// "f:<huella>" (favorito) o "m:<chat>|<id>" (de un mensaje).
    clave: String,
    tipo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ancho: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    alto: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    segundos: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    miniatura: Option<String>,
    /// Archivo ya descargado en este equipo.
    #[serde(skip_serializing_if = "Option::is_none")]
    local: Option<String>,
    favorito: bool,
}

#[derive(Serialize, Default, Debug)]
pub struct Panel {
    favoritos: Vec<Elemento>,
    recientes: Vec<Elemento>,
    recibidos: Vec<Elemento>,
    gifs_recientes: Vec<Elemento>,
    gifs_recibidos: Vec<Elemento>,
    /// Se están trayendo los favoritos del teléfono.
    sincronizando: bool,
}

fn hash_de(m: &Msg) -> Option<String> {
    m.media.as_ref()?.descarga.as_ref()?.file_sha256.clone().filter(|h| !h.is_empty())
}

/// Dónde se guarda en este equipo un sticker favorito que no vino en ningún chat.
fn ruta_favorito(wa: &WaState, f: &Favorito) -> PathBuf {
    let nombre: String = match B64.decode(&f.hash) {
        Ok(b) => b.iter().map(|x| format!("{x:02x}")).collect(),
        Err(_) => f.hash.chars().filter(|c| c.is_ascii_alphanumeric()).collect(),
    };
    media::carpeta(wa).join("stickers").join(format!("{nombre}.webp"))
}

fn armar_panel(wa: &WaState) -> Panel {
    let mut msgs = wa.store.con_tipos(&["sticker", "gif"]);
    wa.extras.aplicar(&mut msgs);
    msgs.retain(|m| !m.eliminado && m.media.as_ref().is_some_and(|md| !es_lottie_sticker(md)));
    media::marcar_locales(wa, &mut msgs);
    let (favoritos, quitados) = match wa.stickers.datos.lock() {
        Ok(d) => (d.favoritos.clone(), d.quitados.clone()),
        Err(_) => (Vec::new(), HashMap::new()),
    };
    let es_fav: HashSet<&str> = favoritos.iter().map(|f| f.hash.as_str()).collect();
    // Si el mismo sticker ya se descargó en algún chat, no hace falta bajarlo otra vez.
    let mut local_de: HashMap<String, String> = HashMap::new();
    for m in &msgs {
        if let (Some(h), Some(l)) = (hash_de(m), m.media.as_ref().and_then(|x| x.local.clone())) {
            local_de.entry(h).or_insert(l);
        }
    }
    let elemento = |m: &Msg, favorito: bool| -> Elemento {
        let md = m.media.as_ref().cloned().unwrap_or_default();
        let hash = hash_de(m);
        Elemento {
            clave: format!("m:{}|{}", m.chat, m.id),
            tipo: md.tipo.clone(),
            local: md.local.clone().or_else(|| hash.as_ref().and_then(|h| local_de.get(h).cloned())),
            hash,
            ancho: md.ancho,
            alto: md.alto,
            segundos: md.segundos,
            miniatura: md.miniatura.clone(),
            favorito,
        }
    };
    // Se puede enviar si se sabe descargar o si ya está en este equipo.
    let enviable = |m: &Msg| m.media.as_ref().is_some_and(|md| md.descarga.is_some() || md.local.is_some());

    let mut panel = Panel { sincronizando: wa.stickers.en_repaso(), ..Default::default() };
    for f in favoritos.iter().filter(|f| !f.lottie && !es_lottie(f.mime.as_deref())) {
        let ruta = ruta_favorito(wa, f);
        let local = if ruta.exists() { Some(ruta.to_string_lossy().into_owned()) } else { local_de.get(&f.hash).cloned() };
        panel.favoritos.push(Elemento {
            clave: format!("f:{}", f.hash),
            tipo: "sticker".into(),
            hash: Some(f.hash.clone()),
            ancho: f.ancho,
            alto: f.alto,
            segundos: None,
            miniatura: None,
            local,
            favorito: true,
        });
    }
    for tipo in ["sticker", "gif"] {
        let mut usados: HashSet<String> = HashSet::new();
        let (recientes, recibidos) = if tipo == "sticker" {
            (&mut panel.recientes, &mut panel.recibidos)
        } else {
            (&mut panel.gifs_recientes, &mut panel.gifs_recibidos)
        };
        let de_tipo = |m: &&Msg| m.media.as_ref().is_some_and(|md| md.tipo == tipo) && enviable(m);
        for m in msgs.iter().filter(de_tipo).filter(|m| m.from_me) {
            if recientes.len() >= MAX_RECIENTES {
                break;
            }
            let clave = hash_de(m).unwrap_or_else(|| format!("id:{}", m.id));
            if quitados.get(&clave).is_some_and(|hasta| m.ts.saturating_mul(1000) <= *hasta) || !usados.insert(clave.clone()) {
                continue;
            }
            recientes.push(elemento(m, es_fav.contains(clave.as_str())));
        }
        for m in msgs.iter().filter(de_tipo).filter(|m| !m.from_me) {
            if recibidos.len() >= MAX_RECIBIDOS {
                break;
            }
            let clave = hash_de(m).unwrap_or_else(|| format!("id:{}", m.id));
            if es_fav.contains(clave.as_str()) || !usados.insert(clave) {
                continue;
            }
            recibidos.push(elemento(m, false));
        }
    }
    panel
}

fn es_lottie_sticker(md: &Media) -> bool {
    md.tipo == "sticker" && es_lottie(md.mime.as_deref())
}

/// Stickers y GIF para el panel del selector de emojis.
#[tauri::command]
pub async fn stickers_panel(state: State<'_, Perfiles>, perfil: String) -> Result<Panel, String> {
    let wa = state.cuenta(&perfil)?;
    tauri::async_runtime::spawn_blocking(move || armar_panel(&wa)).await.map_err(|e| e.to_string())
}

enum Origen {
    Favorito(Favorito),
    Mensaje(Msg),
}

fn origen(wa: &WaState, clave: &str) -> Result<Origen, String> {
    if let Some(h) = clave.strip_prefix("f:") {
        return wa
            .stickers
            .favorito(h)
            .map(Origen::Favorito)
            .ok_or_else(|| "Ese sticker ya no está en tus favoritos".to_string());
    }
    let (chat, id) = clave
        .strip_prefix("m:")
        .and_then(|r| r.split_once('|'))
        .ok_or_else(|| "No reconozco ese sticker".to_string())?;
    wa.store.find(chat, id).map(Origen::Mensaje).ok_or_else(|| "Ya no encontré ese mensaje".to_string())
}

/// El archivo en este equipo; se descarga si todavía no estaba.
async fn archivo(wa: &WaState, o: &Origen) -> Result<PathBuf, String> {
    match o {
        Origen::Mensaje(m) => media::archivo_de(wa, m).await,
        Origen::Favorito(f) => {
            let ruta = ruta_favorito(wa, f);
            if ruta.exists() {
                return Ok(ruta);
            }
            let datos = media::bajar(wa, &f.descarga()).await.map_err(|e| {
                if e.contains("conectado") {
                    e
                } else {
                    "Este sticker ya no está en el servidor. Vuelve a marcarlo como favorito en tu teléfono.".into()
                }
            })?;
            media::escribir_entero(&ruta, &datos)?;
            Ok(ruta)
        }
    }
}

/// Archivo de un sticker o GIF del panel (lo descarga si hace falta), para mostrarlo.
#[tauri::command]
pub async fn stickers_archivo(state: State<'_, Perfiles>, perfil: String, clave: String) -> Result<String, String> {
    let wa = state.cuenta(&perfil)?;
    let o = origen(&wa, &clave)?;
    Ok(archivo(&wa, &o).await?.to_string_lossy().into_owned())
}

/// Ancho, alto y si es animado, leídos del encabezado de un archivo WebP.
pub fn webp_info(d: &[u8]) -> Option<(u32, u32, bool)> {
    if d.len() < 30 || &d[0..4] != b"RIFF" || &d[8..12] != b"WEBP" {
        return None;
    }
    let tres = |i: usize| d[i] as u32 | (d[i + 1] as u32) << 8 | (d[i + 2] as u32) << 16;
    match &d[12..16] {
        b"VP8X" => Some((1 + tres(24), 1 + tres(27), d[20] & 0x02 != 0)),
        b"VP8 " => {
            let ancho = (d[26] as u32 | (d[27] as u32) << 8) & 0x3fff;
            let alto = (d[28] as u32 | (d[29] as u32) << 8) & 0x3fff;
            Some((ancho, alto, false))
        }
        b"VP8L" if d[20] == 0x2f => {
            let b = u32::from_le_bytes([d[21], d[22], d[23], d[24]]);
            Some(((b & 0x3fff) + 1, ((b >> 14) & 0x3fff) + 1, false))
        }
        _ => None,
    }
}

fn descarga_de(subido: &whatsapp_rust::upload::UploadResponse, tipo: &str) -> Descarga {
    Descarga {
        direct_path: Some(subido.direct_path.clone()),
        url: Some(subido.url.clone()),
        media_key: Some(B64.encode(subido.media_key)),
        file_sha256: Some(B64.encode(subido.file_sha256)),
        file_enc_sha256: Some(B64.encode(subido.file_enc_sha256)),
        file_length: Some(subido.file_length),
        tipo: tipo.into(),
    }
}

/// Guarda el mensaje enviado, con una copia del archivo para verlo en el chat.
fn guardar_enviado(wa: &WaState, mut msg: Msg, archivo: &Path) -> Result<Msg, String> {
    media::guardar_copia(wa, &msg, Some(archivo), None);
    wa.store.insert(&msg).map_err(|e| e.to_string())?;
    let _ = wa.search.add(&msg);
    wa.extras.subir_estado(&msg.id, crate::extras::ENVIADO);
    msg.estado = crate::extras::ENVIADO;
    media::marcar_locales(wa, std::slice::from_mut(&mut msg));
    Ok(msg)
}

/// Envía un sticker (favorito, reciente o de un chat) al chat indicado.
#[tauri::command]
pub async fn enviar_sticker(state: State<'_, Perfiles>, perfil: String, chat: String, clave: String) -> Result<Msg, String> {
    let wa = state.cuenta(&perfil)?;
    let o = origen(&wa, &clave)?;
    let ruta = archivo(&wa, &o).await?;
    let datos = std::fs::read(&ruta).map_err(|e| format!("No se pudo leer el sticker: {e}"))?;
    let (ancho, alto, animado) = webp_info(&datos).ok_or_else(|| "Ese archivo no es un sticker".to_string())?;
    let avatar = matches!(&o, Origen::Favorito(f) if f.avatar);
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
    let largo = datos.len() as u64;
    let subido = client
        .upload(datos, MediaType::Sticker, UploadOptions::default())
        .await
        .map_err(|e| format!("No se pudo subir el sticker: {e}"))?;
    let descarga = descarga_de(&subido, "sticker");
    let mut st = wa::message::StickerMessage::default();
    st.url = Some(subido.url);
    st.direct_path = Some(subido.direct_path);
    st.media_key = Some(subido.media_key.to_vec());
    st.file_sha256 = Some(subido.file_sha256.to_vec());
    st.file_enc_sha256 = Some(subido.file_enc_sha256.to_vec());
    st.file_length = Some(subido.file_length);
    st.media_key_timestamp = Some(subido.media_key_timestamp);
    st.mimetype = Some("image/webp".into());
    st.width = Some(ancho);
    st.height = Some(alto);
    st.is_animated = Some(animado);
    st.is_avatar = Some(avatar);
    st.sticker_sent_ts = Some(ahora_ms());
    let mut mensaje = wa::Message::default();
    mensaje.sticker_message = MessageField::some(st);
    let enviado = client
        .send_message(jid, mensaje)
        .await
        .map_err(|e| format!("No se pudo enviar el sticker: {e}"))?;
    let msg = Msg {
        id: enviado.message_id.to_string(),
        chat,
        sender: String::new(),
        from_me: true,
        text: String::new(),
        ts: crate::now_secs(),
        media: Some(Media {
            tipo: "sticker".into(),
            mime: Some("image/webp".into()),
            bytes: Some(largo),
            ancho: Some(ancho),
            alto: Some(alto),
            descarga: Some(descarga),
            ..Default::default()
        }),
        ..Default::default()
    };
    guardar_enviado(&wa, msg, &ruta)
}

/// Envía un GIF (de los recientes o de un chat) al chat indicado.
#[tauri::command]
pub async fn enviar_gif(state: State<'_, Perfiles>, perfil: String, chat: String, clave: String) -> Result<Msg, String> {
    let wa = state.cuenta(&perfil)?;
    let o = origen(&wa, &clave)?;
    let Origen::Mensaje(m) = &o else { return Err("No reconozco ese GIF".into()) };
    let md = m.media.clone().filter(|x| x.tipo == "gif").ok_or_else(|| "Ese mensaje no tiene un GIF".to_string())?;
    let ruta = archivo(&wa, &o).await?;
    let datos = std::fs::read(&ruta).map_err(|e| format!("No se pudo leer el GIF: {e}"))?;
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
    let largo = datos.len() as u64;
    let subido = client
        .upload(datos, MediaType::Video, UploadOptions::default())
        .await
        .map_err(|e| format!("No se pudo subir el GIF: {e}"))?;
    let descarga = descarga_de(&subido, "video");
    let mime = md.mime.clone().unwrap_or_else(|| "video/mp4".into());
    let mut op = VideoOptions::default();
    op.mimetype = Some(mime.clone());
    op.gif_playback = Some(true);
    op.duration_seconds = md.segundos;
    // La miniatura del mensaje original sirve si es JPEG (así la muestra el teléfono mientras carga).
    op.jpeg_thumbnail = md
        .miniatura
        .as_ref()
        .and_then(|t| B64.decode(t).ok())
        .filter(|b| b.starts_with(&[0xFF, 0xD8]));
    let mut mensaje = video_message(subido, op);
    if let Some(v) = mensaje.video_message.as_option_mut() {
        v.width = md.ancho;
        v.height = md.alto;
    }
    let enviado = client
        .send_message(jid, mensaje)
        .await
        .map_err(|e| format!("No se pudo enviar el GIF: {e}"))?;
    let msg = Msg {
        id: enviado.message_id.to_string(),
        chat,
        sender: String::new(),
        from_me: true,
        text: String::new(),
        ts: crate::now_secs(),
        media: Some(Media {
            tipo: "gif".into(),
            mime: Some(mime),
            bytes: Some(largo),
            segundos: md.segundos,
            ancho: md.ancho,
            alto: md.alto,
            miniatura: md.miniatura.clone(),
            descarga: Some(descarga),
            ..Default::default()
        }),
        ..Default::default()
    };
    guardar_enviado(&wa, msg, &ruta)
}

fn avisar(app: &AppHandle, wa: &WaState) {
    let _ = app.emit("wa-stickers", serde_json::json!({ "perfil": wa.id }));
}

/// Marca o desmarca un sticker como favorito; el cambio llega también al teléfono.
#[tauri::command]
pub async fn sticker_favorito(
    app: AppHandle,
    state: State<'_, Perfiles>,
    perfil: String,
    clave: String,
    favorito: bool,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let mut fav = match origen(&wa, &clave)? {
        Origen::Favorito(f) => f,
        Origen::Mensaje(m) => Favorito::desde_mensaje(&m)?,
    };
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    let ahora = ahora_ms();
    let mut valor = wa::SyncActionValue::default();
    valor.sticker_action = MessageField::some(fav.accion(favorito)?);
    valor.timestamp = Some(ahora);
    client
        .send_app_state_action(&schemas::FAVORITE_STICKER, &[fav.hash.as_str()], &valor)
        .await
        .map_err(|e| format!("No se pudo sincronizar con tu teléfono: {e}"))?;
    fav.ts = ahora;
    wa.stickers.poner_favorito(fav, favorito);
    avisar(&app, &wa);
    Ok(())
}

/// Vuelve a pedir al teléfono la lista de stickers favoritos. Devuelve cuántos hay.
pub async fn sincronizar(app: &AppHandle, wa: &Arc<WaState>) -> Result<usize, String> {
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    wa.stickers.repaso_por(600);
    avisar(app, wa);
    let resultado = client.resync_app_state([WAPatchName::RegularLow], AppStateResyncMode::Snapshot).await;
    // Lo que trae el repaso se entrega un poco después de que vuelve; se da un margen antes de dejar de
    // ignorarlo y de avisar a la interfaz.
    wa.stickers.repaso_por(20);
    {
        let (app, wa) = (app.clone(), wa.clone());
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_secs(21)).await;
            avisar(&app, &wa);
        });
    }
    let informe = resultado.map_err(|e| format!("No se pudo sincronizar con tu teléfono: {e}"))?;
    if !informe.all_synced() {
        return Err("Tu teléfono no respondió. Revisa que tenga internet e inténtalo otra vez.".into());
    }
    Ok(wa.stickers.cuantos_favoritos())
}

#[tauri::command]
pub async fn stickers_sincronizar(app: AppHandle, state: State<'_, Perfiles>, perfil: String) -> Result<usize, String> {
    let wa = state.cuenta(&perfil)?;
    sincronizar(&app, &wa).await
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn webp(tipo: &[u8; 4], cuerpo: &[u8]) -> Vec<u8> {
        let mut v = b"RIFF\0\0\0\0WEBP".to_vec();
        v.extend_from_slice(tipo);
        v.extend_from_slice(&[0, 0, 0, 0]);
        v.extend_from_slice(cuerpo);
        v.resize(40, 0);
        v
    }

    #[test]
    fn lee_tamano_y_animacion_de_webp() {
        // Extendido: banderas (animación = 0x02), 3 reservados, ancho-1 y alto-1 en 24 bits.
        let animado = webp(b"VP8X", &[0x02, 0, 0, 0, 0xFF, 0x01, 0, 0xFF, 0x01, 0]);
        assert_eq!(webp_info(&animado), Some((512, 512, true)));
        // Con pérdida: 3 bytes de cuadro, código de inicio y ancho/alto de 14 bits.
        let fijo = webp(b"VP8 ", &[0, 0, 0, 0x9d, 0x01, 0x2a, 0x00, 0x02, 0x00, 0x01]);
        assert_eq!(webp_info(&fijo), Some((512, 256, false)));
        // Sin pérdida: firma 0x2f y luego ancho-1 y alto-1 de 14 bits.
        let (a, h) = (320u32 - 1, 200u32 - 1);
        let b = (a | (h << 14)).to_le_bytes();
        let sin_perdida = webp(b"VP8L", &[0x2f, b[0], b[1], b[2], b[3]]);
        assert_eq!(webp_info(&sin_perdida), Some((320, 200, false)));
        assert_eq!(webp_info(b"GIF89a esto no es webp, es otra cosa"), None);
    }

    #[test]
    fn lee_encabezados_reales_de_webp() {
        // Primeros 30 bytes de archivos hechos con Pillow: con transparencia, con pérdida, sin pérdida y animado.
        let alfa = [82, 73, 70, 70, 90, 2, 0, 0, 87, 69, 66, 80, 86, 80, 56, 88, 10, 0, 0, 0, 16, 0, 0, 0, 255, 1, 0, 255, 1, 0];
        let perdida = [82, 73, 70, 70, 46, 1, 0, 0, 87, 69, 66, 80, 86, 80, 56, 32, 34, 1, 0, 0, 240, 30, 0, 157, 1, 42, 0, 2, 0, 1];
        let sin_perdida = [82, 73, 70, 70, 36, 0, 0, 0, 87, 69, 66, 80, 86, 80, 56, 76, 24, 0, 0, 0, 47, 63, 193, 49, 0, 7, 208, 161, 150, 53];
        let animado = [82, 73, 70, 70, 206, 6, 0, 0, 87, 69, 66, 80, 86, 80, 56, 88, 10, 0, 0, 0, 2, 0, 0, 0, 255, 1, 0, 255, 1, 0];
        assert_eq!(webp_info(&alfa), Some((512, 512, false)));
        assert_eq!(webp_info(&perdida), Some((512, 256, false)));
        assert_eq!(webp_info(&sin_perdida), Some((320, 200, false)));
        assert_eq!(webp_info(&animado), Some((512, 512, true)));
    }

    #[test]
    fn favoritos_se_marcan_desmarcan_y_quitan_de_recientes() {
        let dir = std::env::temp_dir().join(format!("wa-stickers-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let s = Stickers::open(&dir);
        let fav = |hash: &str, ts| Favorito { hash: hash.into(), direct_path: Some("/v/x".into()), ts, ..Default::default() };
        assert!(s.poner_favorito(fav("A", 1), true));
        assert!(!s.poner_favorito(fav("A", 1), true), "igual, sin cambio");
        assert!(s.poner_favorito(fav("B", 5), true));
        assert_eq!(s.favorito("B").map(|f| f.ts), Some(5));
        assert!(s.poner_favorito(fav("A", 1), false));
        assert!(!s.poner_favorito(fav("Z", 1), false), "quitar uno que no estaba");
        assert_eq!(s.cuantos_favoritos(), 1);
        assert!(s.quitar_reciente("C", Some(1_000)));
        assert!(!s.quitar_reciente("C", Some(1_000)));
        // Se conserva al volver a abrir.
        let s2 = Stickers::open(&dir);
        assert_eq!(s2.favorito("B").map(|f| f.hash), Some("B".to_string()));
        s2.limpiar();
        assert_eq!(Stickers::open(&dir).cuantos_favoritos(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_accion_de_favorito_lleva_los_datos_de_descarga() {
        let f = Favorito {
            hash: "aGFzaA==".into(),
            direct_path: Some("/v/t62/x.enc".into()),
            media_key: Some(B64.encode([7u8; 32])),
            file_enc_sha256: Some(B64.encode([9u8; 32])),
            ancho: Some(512),
            alto: Some(512),
            ..Default::default()
        };
        let a = f.accion(true).unwrap();
        assert_eq!(a.is_favorite, Some(true));
        assert_eq!(a.media_key.as_deref(), Some(&[7u8; 32][..]));
        assert_eq!(a.mimetype.as_deref(), Some("image/webp"));
        let incompleto = Favorito { hash: "x".into(), ..Default::default() };
        assert!(incompleto.accion(true).is_err(), "sin datos de descarga no se sincroniza");
        assert!(incompleto.accion(false).is_ok(), "desmarcar sí se puede");
    }
}
