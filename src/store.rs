// Almacén local de mensajes: un archivo JSON Lines por conversación dentro de
// la carpeta de datos del usuario. Nada sale de la PC hacia un servidor propio.
// La paginación devuelve 20 mensajes por página, del más reciente hacia atrás.
// Los archivos (fotos, videos, documentos…) se describen aquí con su miniatura y se
// descargan aparte, cuando hacen falta, a la carpeta `media` de la cuenta.
use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

pub const PAGE_SIZE: usize = 20;

/// Datos para descargar un archivo del servidor (cifrado de punta a punta).
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Descarga {
    #[serde(default)]
    pub direct_path: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    /// Llave y huellas del archivo, en base64.
    #[serde(default)]
    pub media_key: Option<String>,
    #[serde(default)]
    pub file_sha256: Option<String>,
    #[serde(default)]
    pub file_enc_sha256: Option<String>,
    #[serde(default)]
    pub file_length: Option<u64>,
    /// image | video | audio | document | sticker
    pub tipo: String,
}

/// Archivo o contenido especial de un mensaje: foto, video, audio, documento, sticker, contacto o ubicación.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Media {
    /// imagen | video | gif | audio | nota | documento | sticker | contacto | ubicacion
    pub tipo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nombre: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub segundos: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paginas: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ancho: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alto: Option<u32>,
    /// Miniatura que ya trae el mensaje (JPEG o PNG en base64).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub miniatura: Option<String>,
    /// Forma de onda de la nota de voz: 64 valores de 0 a 100 en base64, como viaja en el mensaje.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onda: Option<String>,
    /// vCard del contacto, o coordenadas "lat,lng" de la ubicación.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descarga: Option<Descarga>,
    /// Ruta del archivo ya descargado en este equipo. Se calcula al leer; nunca se guarda.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local: Option<String>,
}

/// Mensaje al que se responde (cita).
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Cita {
    pub id: String,
    /// Quién escribió el mensaje citado (vacío si fue esta cuenta).
    #[serde(default)]
    pub autor: String,
    #[serde(default)]
    pub texto: String,
    /// Tipo de archivo del mensaje citado (imagen, video, documento…), si tenía.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tipo: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Reaccion {
    /// Quién reaccionó (vacío = esta cuenta).
    pub quien: String,
    pub emoji: String,
}

/// Total de una reacción en una publicación de canal (los canales solo dan totales, no quién reaccionó).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Conteo {
    pub emoji: String,
    pub n: u64,
}

fn es_cero(v: &u8) -> bool {
    *v == 0
}

fn es_falso(v: &bool) -> bool {
    !*v
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Msg {
    pub id: String,
    pub chat: String,
    pub sender: String,
    pub from_me: bool,
    pub text: String,
    pub ts: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Media>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cita: Option<Cita>,
    // Lo siguiente se calcula al leer (extras.json) y nunca se guarda en el historial.
    /// Palomitas: 1 enviado, 2 entregado, 3 visto, 4 reproducido.
    #[serde(default, skip_serializing_if = "es_cero")]
    pub estado: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reacciones: Vec<Reaccion>,
    #[serde(default, skip_serializing_if = "es_falso")]
    pub eliminado: bool,
    #[serde(default, skip_serializing_if = "es_falso")]
    pub editado: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conteos: Vec<Conteo>,
}

impl Msg {
    /// Texto corto para la lista de chats y los avisos ("📷 Foto", "📄 contrato.pdf"…).
    pub fn resumen(&self) -> String {
        let Some(m) = &self.media else { return self.text.clone() };
        if m.tipo == "texto" {
            return self.text.clone();
        }
        let (icono, base) = match m.tipo.as_str() {
            "imagen" => ("📷", "Foto".to_string()),
            "video" => ("🎥", "Video".to_string()),
            "gif" => ("🎞️", "GIF".to_string()),
            "nota" => (
                "🎤",
                format!(
                    "Nota de voz{}",
                    m.segundos.map(|s| format!(" ({}:{:02})", s / 60, s % 60)).unwrap_or_default()
                ),
            ),
            "audio" => ("🎵", "Audio".to_string()),
            "documento" => ("📄", m.nombre.clone().unwrap_or_else(|| "Documento".into())),
            "sticker" => ("🖼️", "Sticker".to_string()),
            "contacto" => ("👤", m.nombre.clone().unwrap_or_else(|| "Contacto".into())),
            "ubicacion" => (
                "📍",
                m.nombre.clone().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Ubicación".into()),
            ),
            _ => ("📎", "Archivo".to_string()),
        };
        let texto = self.text.trim();
        if texto.is_empty() {
            format!("{icono} {base}")
        } else {
            format!("{icono} {texto}")
        }
    }

    /// Texto que se indexa para la búsqueda: el mensaje y, si lleva archivo con nombre, el nombre.
    pub fn buscable(&self) -> String {
        match self.media.as_ref().and_then(|m| m.nombre.as_deref()) {
            Some(n) if !self.text.contains(n) => format!("{} {}", self.text, n),
            _ => self.text.clone(),
        }
    }

    pub fn tiene_enlace(&self) -> bool {
        self.text.contains("http://") || self.text.contains("https://") || self.text.contains("www.")
    }
}

#[derive(Serialize, Clone)]
pub struct ChatRow {
    pub chat: String,
    /// Id del último mensaje (para sus palomitas).
    pub last_id: String,
    pub last_estado: u8,
    pub last_text: String,
    pub last_ts: i64,
    pub last_from_me: bool,
    /// Quién escribió el último mensaje (en los grupos se muestra "Nombre: mensaje").
    pub last_sender: String,
}

pub struct Store {
    dir: PathBuf,
    // ids ya guardados por conversación, para no duplicar en la sincronización
    seen: Mutex<HashMap<String, HashSet<String>>>,
    // Último mensaje de cada conversación (por nombre de archivo), para la lista de chats. Con un año de
    // historial leer todos los archivos cada vez que llega un mensaje trababa la ventana. Se arma la
    // primera vez que se pide y después se mantiene al guardar.
    resumen: Mutex<Option<HashMap<String, ChatRow>>>,
}

/// Fila de la lista para el último mensaje de una conversación.
fn fila_de(last: &Msg) -> ChatRow {
    ChatRow {
        last_id: last.id.clone(),
        last_estado: 0,
        last_text: last.resumen(),
        last_ts: last.ts,
        last_from_me: last.from_me,
        last_sender: last.sender.clone(),
        chat: last.chat.clone(),
    }
}

/// El último de una conversación: el de hora mayor y, si empatan, el guardado después (como al ordenar).
/// `max_by_key` devuelve el último de los empatados.
fn ultimo_de(msgs: &[Msg]) -> Option<&Msg> {
    msgs.iter().max_by_key(|m| m.ts)
}

/// Minúsculas y sin acentos, para buscar sin importar cómo se escribió.
pub fn normalizar(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            otro => otro,
        })
        .collect()
}

fn safe_name(chat: &str) -> String {
    chat.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

impl Store {
    pub fn open(dir: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(dir.join("chats"))?;
        Ok(Self { dir, seen: Mutex::new(HashMap::new()), resumen: Mutex::new(None) })
    }

    fn chat_path(&self, chat: &str) -> PathBuf {
        self.dir.join("chats").join(format!("{}.jsonl", safe_name(chat)))
    }

    fn read_chat(&self, chat: &str) -> Vec<Msg> {
        let Ok(f) = fs::File::open(self.chat_path(chat)) else { return Vec::new() };
        BufReader::new(f)
            .lines()
            .filter_map(|l| l.ok())
            .filter_map(|l| serde_json::from_str::<Msg>(&l).ok())
            .collect()
    }

    /// Nombres de archivo de todas las conversaciones guardadas.
    fn stems(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(self.dir.join("chats")) else { return Vec::new() };
        entries
            .filter_map(|e| e.ok())
            .filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().into_owned()))
            .collect()
    }

    /// Borra todos los mensajes de esta cuenta (al cerrar sesión).
    pub fn clear(&self) {
        let _ = fs::remove_dir_all(self.dir.join("chats"));
        let _ = fs::create_dir_all(self.dir.join("chats"));
        if let Ok(mut s) = self.seen.lock() {
            s.clear();
        }
        if let Ok(mut r) = self.resumen.lock() {
            *r = Some(HashMap::new());
        }
    }

    /// Pone al día la fila de la lista de una conversación (si la lista ya está armada).
    fn anotar_resumen(&self, chat: &str, ultimo: Option<&Msg>) {
        let Ok(mut r) = self.resumen.lock() else { return };
        let Some(mapa) = r.as_mut() else { return };
        match ultimo {
            Some(m) => {
                mapa.insert(safe_name(chat), fila_de(m));
            }
            None => {
                mapa.remove(&safe_name(chat));
            }
        }
    }

    /// Inserta un mensaje; ignora duplicados (la sincronización puede repetirlos).
    pub fn insert(&self, m: &Msg) -> std::io::Result<bool> {
        let mut seen = self.seen.lock().unwrap();
        let ids = seen
            .entry(m.chat.clone())
            .or_insert_with(|| self.read_chat(&m.chat).into_iter().map(|x| x.id).collect());
        if !ids.insert(m.id.clone()) {
            return Ok(false);
        }
        // Lo que se calcula al leer (ruta local, palomitas, reacciones…) nunca se guarda en el archivo.
        let mut copia = m.clone();
        if let Some(media) = copia.media.as_mut() {
            media.local = None;
        }
        copia.estado = 0;
        copia.reacciones.clear();
        copia.eliminado = false;
        copia.editado = false;
        copia.conteos.clear();
        let line = serde_json::to_string(&copia).map_err(std::io::Error::other)?;
        let mut f = OpenOptions::new().create(true).append(true).open(self.chat_path(&m.chat))?;
        if let Err(e) = writeln!(f, "{line}") {
            ids.remove(&m.id);
            return Err(e);
        }
        // Lo del historial llega del más nuevo al más viejo: solo cambia la lista si este es más reciente.
        if let Ok(mut r) = self.resumen.lock() {
            if let Some(mapa) = r.as_mut() {
                let clave = safe_name(&m.chat);
                if mapa.get(&clave).map_or(true, |f| copia.ts >= f.last_ts) {
                    mapa.insert(clave, fila_de(&copia));
                }
            }
        }
        Ok(true)
    }

    /// ¿Hay mensajes guardados de esta conversación?
    pub fn existe(&self, chat: &str) -> bool {
        self.chat_path(chat).exists()
    }

    /// Pasa los mensajes de una conversación a otra (la misma persona con su número y con su identificador
    /// nuevo) y borra la primera. Devuelve los mensajes que se movieron.
    pub fn unir(&self, de: &str, a: &str) -> std::io::Result<Vec<Msg>> {
        let mut seen = self.seen.lock().unwrap();
        let mut destino = self.read_chat(a);
        let ids: HashSet<String> = destino.iter().map(|m| m.id.clone()).collect();
        let mut movidos = Vec::new();
        for mut m in self.read_chat(de) {
            if ids.contains(&m.id) {
                continue;
            }
            m.chat = a.to_string();
            movidos.push(m);
        }
        destino.extend(movidos.iter().cloned());
        destino.sort_by_key(|m| m.ts);
        let ruta = self.chat_path(a);
        let tmp = ruta.with_extension("jsonl.tmp");
        {
            let mut f = fs::File::create(&tmp)?;
            for m in &destino {
                writeln!(f, "{}", serde_json::to_string(m).map_err(std::io::Error::other)?)?;
            }
        }
        fs::rename(&tmp, &ruta)?;
        let _ = fs::remove_file(self.chat_path(de));
        seen.remove(de);
        seen.insert(a.to_string(), destino.iter().map(|m| m.id.clone()).collect());
        self.anotar_resumen(de, None);
        self.anotar_resumen(a, ultimo_de(&destino));
        Ok(movidos)
    }

    /// Una página de hasta 20 mensajes anteriores a `before_ts` (o los más recientes si es None).
    pub fn page(&self, chat: &str, before_ts: Option<i64>) -> Vec<Msg> {
        let mut all = self.read_chat(chat);
        all.sort_by_key(|m| m.ts);
        let before = before_ts.unwrap_or(i64::MAX);
        let eligible: Vec<Msg> = all.into_iter().filter(|m| m.ts < before).collect();
        let start = eligible.len().saturating_sub(PAGE_SIZE);
        eligible[start..].to_vec()
    }

    /// El mensaje más antiguo guardado de una conversación: desde ahí se le piden al teléfono los anteriores.
    pub fn mas_antiguo(&self, chat: &str) -> Option<Msg> {
        self.read_chat(chat).into_iter().filter(|m| m.ts > 0).min_by_key(|m| m.ts)
    }

    /// Un mensaje por su id (para descargar su archivo).
    pub fn find(&self, chat: &str, id: &str) -> Option<Msg> {
        self.read_chat(chat).into_iter().find(|m| m.id == id)
    }

    /// Mensajes de una conversación que contienen un texto (sin importar mayúsculas ni acentos),
    /// del más reciente al más antiguo.
    pub fn buscar(&self, chat: &str, texto: &str) -> Vec<Msg> {
        let q = normalizar(texto.trim());
        if q.is_empty() {
            return Vec::new();
        }
        let mut v: Vec<Msg> = self
            .read_chat(chat)
            .into_iter()
            .filter(|m| normalizar(&m.buscable()).contains(&q))
            .collect();
        v.sort_by(|a, b| b.ts.cmp(&a.ts));
        v.truncate(300);
        v
    }

    /// Todos los mensajes desde `desde_ts` hasta el final, en orden (para abrir un resultado de búsqueda).
    pub fn desde(&self, chat: &str, desde_ts: i64) -> Vec<Msg> {
        let mut all = self.read_chat(chat);
        all.sort_by_key(|m| m.ts);
        all.into_iter().filter(|m| m.ts >= desde_ts).collect()
    }

    /// Borra en este equipo todos los mensajes de una conversación.
    pub fn vaciar(&self, chat: &str) -> std::io::Result<()> {
        let mut seen = self.seen.lock().unwrap();
        match fs::remove_file(self.chat_path(chat)) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        seen.remove(chat);
        self.anotar_resumen(chat, None);
        Ok(())
    }

    /// Quita un mensaje de este equipo ("eliminar para mí"). Su id queda recordado para que una
    /// nueva sincronización no lo vuelva a traer.
    pub fn eliminar(&self, chat: &str, id: &str) -> std::io::Result<bool> {
        let _bloqueo = self.seen.lock().unwrap();
        let msgs = self.read_chat(chat);
        let antes = msgs.len();
        let quedan: Vec<Msg> = msgs.into_iter().filter(|m| m.id != id).collect();
        if quedan.len() == antes {
            return Ok(false);
        }
        let mut texto = String::new();
        for m in &quedan {
            texto.push_str(&serde_json::to_string(m).map_err(std::io::Error::other)?);
            texto.push('\n');
        }
        fs::write(self.chat_path(chat), texto)?;
        self.anotar_resumen(chat, ultimo_de(&quedan));
        Ok(true)
    }

    /// Mensajes con archivos o enlaces de una conversación, del más reciente al más antiguo.
    pub fn con_media(&self, chat: &str) -> Vec<Msg> {
        let mut v: Vec<Msg> = self
            .read_chat(chat)
            .into_iter()
            .filter(|m| m.media.is_some() || m.tiene_enlace())
            .collect();
        v.sort_by(|a, b| b.ts.cmp(&a.ts));
        v
    }

    /// Mensajes con archivos de estos tipos (stickers, GIF…) de todas las conversaciones, del más nuevo al
    /// más viejo. Solo se interpretan las líneas que mencionan el tipo, para no leer todo el historial.
    pub fn con_tipos(&self, tipos: &[&str]) -> Vec<Msg> {
        let marcas: Vec<String> = tipos.iter().map(|t| format!("\"tipo\":\"{t}\"")).collect();
        let mut v = Vec::new();
        for stem in self.stems() {
            let Ok(f) = fs::File::open(self.chat_path(&stem)) else { continue };
            for l in BufReader::new(f).lines().map_while(Result::ok) {
                if !marcas.iter().any(|m| l.contains(m.as_str())) {
                    continue;
                }
                if let Ok(m) = serde_json::from_str::<Msg>(&l) {
                    if m.media.as_ref().is_some_and(|md| tipos.contains(&md.tipo.as_str())) {
                        v.push(m);
                    }
                }
            }
        }
        v.sort_by(|a, b| b.ts.cmp(&a.ts));
        v
    }

    /// Todos los mensajes guardados (para reconstruir el índice de búsqueda).
    pub fn all_messages(&self) -> Vec<Msg> {
        self.stems().into_iter().flat_map(|stem| self.read_chat(&stem)).collect()
    }

    /// Identificadores conocidos: las conversaciones y quienes escribieron en los grupos.
    pub fn jids_conocidos(&self) -> Vec<String> {
        let mut set = HashSet::new();
        for stem in self.stems() {
            let grupo = stem.ends_with("_g_us");
            for m in self.read_chat(&stem) {
                set.insert(m.chat.clone());
                // También las personas mencionadas, para mostrar su nombre o su número en lugar del identificador.
                if grupo && m.text.contains('@') {
                    set.extend(crate::menciones::identificadores(&m.text).into_iter().filter(|j| j.ends_with("@lid")));
                }
                if grupo && !m.sender.is_empty() {
                    set.insert(m.sender);
                }
            }
        }
        set.into_iter().collect()
    }

    /// Conversaciones ordenadas por el último mensaje.
    pub fn chats(&self) -> Vec<ChatRow> {
        // Se sostiene `seen` mientras se arma, para que nada se guarde a medias de la lectura.
        let _bloqueo = self.seen.lock().unwrap();
        let mut r = self.resumen.lock().unwrap();
        let mapa = r.get_or_insert_with(|| {
            self.stems()
                .into_iter()
                .filter_map(|stem| {
                    let msgs = self.read_chat(&stem);
                    let fila = fila_de(ultimo_de(&msgs)?);
                    Some((stem, fila))
                })
                .collect()
        });
        let mut rows: Vec<ChatRow> = mapa.values().cloned().collect();
        rows.sort_by(|a, b| b.last_ts.cmp(&a.last_ts));
        rows
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn msg(id: &str, texto: &str, media: Option<Media>) -> Msg {
        Msg {
            id: id.into(),
            chat: "5215500000000@s.whatsapp.net".into(),
            sender: String::new(),
            from_me: false,
            text: texto.into(),
            ts: 1,
            media,
            ..Default::default()
        }
    }

    #[test]
    fn lee_los_mensajes_guardados_antes_de_los_archivos() {
        let viejo = r#"{"id":"A1","chat":"521@s.whatsapp.net","sender":"","from_me":true,"text":"hola","ts":5}"#;
        let m: Msg = serde_json::from_str(viejo).expect("el formato anterior debe seguir leyéndose");
        assert!(m.media.is_none());
        assert_eq!(m.resumen(), "hola");
    }

    #[test]
    fn resume_los_archivos_para_la_lista_y_los_avisos() {
        let doc = Media { tipo: "documento".into(), nombre: Some("Contrato.pdf".into()), ..Default::default() };
        assert_eq!(msg("1", "", Some(doc.clone())).resumen(), "📄 Contrato.pdf");
        assert_eq!(msg("2", "revísalo", Some(doc)).resumen(), "📄 revísalo");
        let nota = Media { tipo: "nota".into(), segundos: Some(75), ..Default::default() };
        assert_eq!(msg("3", "", Some(nota)).resumen(), "🎤 Nota de voz (1:15)");
        let foto = Media { tipo: "imagen".into(), ..Default::default() };
        assert_eq!(msg("4", "", Some(foto)).resumen(), "📷 Foto");
    }

    #[test]
    fn no_guarda_la_ruta_local_y_encuentra_archivos_y_enlaces() {
        let dir = std::env::temp_dir().join(format!("wa-store-prueba-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = Store::open(dir.clone()).unwrap();
        let mut foto = Media { tipo: "imagen".into(), ..Default::default() };
        foto.local = Some("C:/algo.jpg".into());
        store.insert(&msg("F1", "", Some(foto))).unwrap();
        store.insert(&msg("T1", "texto normal", None)).unwrap();
        store.insert(&msg("L1", "mira https://ejemplo.com", None)).unwrap();
        let guardado = fs::read_to_string(dir.join("chats").join("5215500000000_s_whatsapp_net.jsonl")).unwrap();
        assert!(!guardado.contains("algo.jpg"), "la ruta local no se guarda");
        let ids: Vec<String> = store.con_media("5215500000000@s.whatsapp.net").into_iter().map(|m| m.id).collect();
        assert!(ids.contains(&"F1".to_string()) && ids.contains(&"L1".to_string()) && !ids.contains(&"T1".to_string()));
        assert!(store.find("5215500000000@s.whatsapp.net", "F1").is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn junta_stickers_y_gif_de_todos_los_chats() {
        let dir = std::env::temp_dir().join(format!("wa-store-tipos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = Store::open(dir.clone()).unwrap();
        let con = |id: &str, chat: &str, tipo: &str, ts: i64| Msg {
            id: id.into(),
            chat: chat.into(),
            ts,
            media: Some(Media { tipo: tipo.into(), ..Default::default() }),
            ..Default::default()
        };
        store.insert(&con("1", "a@s.whatsapp.net", "sticker", 10)).unwrap();
        store.insert(&con("2", "b@g.us", "gif", 30)).unwrap();
        store.insert(&con("3", "b@g.us", "imagen", 40)).unwrap();
        store.insert(&Msg { id: "4".into(), chat: "a@s.whatsapp.net".into(), text: "\"tipo\":\"sticker\"".into(), ts: 50, ..Default::default() }).unwrap();
        store.insert(&con("5", "c@lid", "sticker", 20)).unwrap();
        let ids: Vec<String> = store.con_tipos(&["sticker", "gif"]).into_iter().map(|m| m.id).collect();
        assert_eq!(ids, vec!["2", "5", "1"], "del más nuevo al más viejo, sin fotos ni textos que solo lo mencionan");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn une_el_chat_del_numero_con_el_del_identificador_nuevo() {
        let dir = std::env::temp_dir().join(format!("wa-store-unir-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = Store::open(dir.clone()).unwrap();
        let (pn, lid) = ("5215511111111@s.whatsapp.net", "123456789@lid");
        let en = |chat: &str, id: &str, ts: i64| Msg { id: id.into(), chat: chat.into(), text: id.into(), ts, ..Default::default() };
        store.insert(&en(pn, "P1", 10)).unwrap();
        store.insert(&en(pn, "D1", 30)).unwrap();
        store.insert(&en(lid, "L1", 20)).unwrap();
        store.insert(&en(lid, "D1", 30)).unwrap();

        let movidos = store.unir(pn, lid).unwrap();
        assert_eq!(movidos.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["P1"], "el repetido no se mueve");
        assert!(movidos.iter().all(|m| m.chat == lid));
        assert!(!store.existe(pn), "el chat del número ya no existe");
        let pagina = store.page(lid, None);
        assert_eq!(pagina.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["P1", "L1", "D1"], "quedan en orden de hora");
        assert!(pagina.iter().all(|m| m.chat == lid));
        assert!(!store.insert(&en(lid, "P1", 10)).unwrap(), "lo movido ya cuenta como visto");
        assert!(store.insert(&en(lid, "N1", 40)).unwrap());
        assert_eq!(store.page(lid, None).len(), 4);
        let _ = fs::remove_dir_all(&dir);
    }

    /// La lista guardada en memoria debe ser siempre la misma que sale de leer los archivos.
    #[test]
    fn la_lista_de_chats_sigue_a_los_archivos() {
        let dir = std::env::temp_dir().join(format!("wa-lista-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = Store::open(dir.clone()).unwrap();
        let m = |id: &str, chat: &str, ts: i64| Msg { id: id.into(), chat: chat.into(), text: id.into(), ts, ..Default::default() };
        let (a, b, lid, pn) = ("1@s.whatsapp.net", "2@g.us", "9@lid", "3@s.whatsapp.net");
        let desde_archivos = |s: &Store| {
            let fresco = Store::open(dir.clone()).unwrap();
            let _ = s;
            let mut v: Vec<(String, String, i64)> = fresco.chats().into_iter().map(|f| (f.chat, f.last_id, f.last_ts)).collect();
            v.sort();
            v
        };
        let en_memoria = |s: &Store| {
            let mut v: Vec<(String, String, i64)> = s.chats().into_iter().map(|f| (f.chat, f.last_id, f.last_ts)).collect();
            v.sort();
            v
        };
        store.insert(&m("a1", a, 10)).unwrap();
        assert_eq!(en_memoria(&store).len(), 1, "la primera vez se arma leyendo");
        // El historial llega del más nuevo al más viejo: uno anterior no cambia la fila.
        store.insert(&m("a0", a, 5)).unwrap();
        store.insert(&m("a2", a, 10)).unwrap(); // empate: gana el guardado después
        store.insert(&m("b1", b, 7)).unwrap();
        assert!(!store.insert(&m("b1", b, 7)).unwrap(), "repetido");
        assert_eq!(en_memoria(&store), desde_archivos(&store));
        assert!(en_memoria(&store).contains(&(a.to_string(), "a2".to_string(), 10)));
        // Unir dos chats de la misma persona, borrar el último mensaje y vaciar un chat.
        store.insert(&m("p1", pn, 20)).unwrap();
        store.insert(&m("l1", lid, 15)).unwrap();
        store.unir(pn, lid).unwrap();
        assert_eq!(en_memoria(&store), desde_archivos(&store));
        assert!(store.eliminar(lid, "p1").unwrap());
        assert_eq!(en_memoria(&store), desde_archivos(&store));
        store.vaciar(b).unwrap();
        assert_eq!(en_memoria(&store), desde_archivos(&store));
        assert_eq!(en_memoria(&store).len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

}
