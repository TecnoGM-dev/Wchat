// Enlaces: abrir en el navegador y vista previa (imagen, título, descripción y sitio) leída de las
// etiquetas que publica la página (Open Graph / Twitter / meta description), como hacen otras apps de mensajes.
// Por seguridad, la vista previa solo lee páginas públicas: nunca direcciones de la red local.
use std::collections::HashMap;
use std::net::{IpAddr, ToSocketAddrs};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use scraper::{Html, Selector};
use serde::Serialize;
use url::Url;

#[derive(Serialize, Clone)]
pub struct LinkPreview {
    pub url: String,
    pub site: String,
    pub title: String,
    pub description: String,
    pub image: String,
}

static CACHE: OnceLock<Mutex<HashMap<String, Option<LinkPreview>>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, Option<LinkPreview>>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn ip_publica(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_multicast()
                || v4.is_unspecified()
                || o[0] == 0
                || (o[0] == 100 && (o[1] & 0xc0) == 64))
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00
                || (s[0] & 0xffc0) == 0xfe80)
        }
    }
}

fn es_http(u: &Url) -> bool {
    matches!(u.scheme(), "http" | "https")
}

/// Solo páginas cuyo nombre resuelve exclusivamente a direcciones públicas.
fn url_publica(u: &Url) -> bool {
    if !es_http(u) {
        return false;
    }
    let Some(host) = u.host_str() else { return false };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let minusculas = host.to_ascii_lowercase();
    if minusculas == "localhost" || minusculas.ends_with(".local") || minusculas.ends_with(".internal") {
        return false;
    }
    let puerto = u.port_or_known_default().unwrap_or(443);
    match (host, puerto).to_socket_addrs() {
        Ok(direcciones) => {
            let direcciones: Vec<_> = direcciones.collect();
            !direcciones.is_empty() && direcciones.iter().all(|a| ip_publica(a.ip()))
        }
        Err(_) => false,
    }
}

fn descargar(url: &Url) -> Option<(Url, String)> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .max_redirects(3)
        .build();
    let agente = ureq::Agent::new_with_config(config);
    let mut respuesta = agente
        .get(url.as_str())
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120 Safari/537.36")
        .header("Accept", "text/html,application/xhtml+xml")
        .call()
        .ok()?;
    let tipo = respuesta
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !tipo.contains("text/html") {
        return None;
    }
    let texto = respuesta
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .ok()?;
    Some((url.clone(), texto))
}

fn recortar(texto: &str, max: usize) -> String {
    let limpio: String = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if limpio.chars().count() <= max {
        limpio
    } else {
        format!("{}…", limpio.chars().take(max).collect::<String>())
    }
}

fn extraer(base: &Url, html: &str) -> LinkPreview {
    let doc = Html::parse_document(html);
    let mut metas: HashMap<String, String> = HashMap::new();
    if let Ok(sel) = Selector::parse("meta") {
        for m in doc.select(&sel) {
            let el = m.value();
            let clave = el.attr("property").or_else(|| el.attr("name")).unwrap_or("").to_ascii_lowercase();
            let valor = el.attr("content").unwrap_or("").trim().to_string();
            if !clave.is_empty() && !valor.is_empty() {
                metas.entry(clave).or_insert(valor);
            }
        }
    }
    let titulo_tag = Selector::parse("title")
        .ok()
        .and_then(|s| doc.select(&s).next().map(|t| t.text().collect::<String>()))
        .unwrap_or_default();
    let elegir = |claves: &[&str]| -> String {
        claves.iter().find_map(|k| metas.get(*k).cloned()).unwrap_or_default()
    };
    let titulo = elegir(&["og:title", "twitter:title"]);
    let title = recortar(if titulo.is_empty() { &titulo_tag } else { &titulo }, 200);
    let description = recortar(&elegir(&["og:description", "twitter:description", "description"]), 300);
    let imagen_cruda = elegir(&["og:image", "og:image:url", "twitter:image", "twitter:image:src"]);
    let image = if imagen_cruda.is_empty() {
        String::new()
    } else {
        base.join(&imagen_cruda).map(|u| u.to_string()).unwrap_or_default()
    };
    let site = {
        let s = elegir(&["og:site_name"]);
        if s.is_empty() {
            base.host_str().unwrap_or("").trim_start_matches("www.").to_string()
        } else {
            recortar(&s, 60)
        }
    };
    LinkPreview { url: base.to_string(), site, title, description, image }
}

/// Vista previa de un enlace (con caché en memoria). Devuelve None si no hay datos utiles.
pub fn preview(url_texto: &str) -> Result<Option<LinkPreview>, String> {
    let url = Url::parse(url_texto).map_err(|e| e.to_string())?;
    let clave = url.to_string();
    if let Ok(c) = cache().lock() {
        if let Some(previo) = c.get(&clave) {
            return Ok(previo.clone());
        }
    }
    let resultado = if !url_publica(&url) {
        None
    } else {
        descargar(&url)
            .map(|(base, html)| extraer(&base, &html))
            .filter(|p| !(p.title.is_empty() && p.description.is_empty() && p.image.is_empty()))
    };
    if let Ok(mut c) = cache().lock() {
        c.insert(clave, resultado.clone());
    }
    Ok(resultado)
}

/// Abre un enlace http(s) en el navegador predeterminado.
pub fn abrir(url_texto: &str) -> Result<(), String> {
    let url = Url::parse(url_texto).map_err(|e| e.to_string())?;
    if !es_http(&url) {
        return Err("Solo se pueden abrir enlaces http o https".into());
    }
    open::that(url.as_str()).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn link_preview(url: String) -> Result<Option<LinkPreview>, String> {
    tokio::task::spawn_blocking(move || preview(&url))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    abrir(&url)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_las_etiquetas_open_graph_y_resuelve_la_imagen() {
        let html = r#"<html><head><title>Respaldo</title>
            <meta property="og:title" content="Titulo  de   prueba">
            <meta property="og:description" content="Una descripcion.">
            <meta property="og:image" content="/img/portada.png">
            <meta property="og:site_name" content="Sitio Demo">
            </head><body></body></html>"#;
        let base = Url::parse("https://www.ejemplo.mx/articulo").unwrap();
        let p = extraer(&base, html);
        assert_eq!(p.title, "Titulo de prueba");
        assert_eq!(p.description, "Una descripcion.");
        assert_eq!(p.image, "https://www.ejemplo.mx/img/portada.png");
        assert_eq!(p.site, "Sitio Demo");
    }

    #[test]
    fn usa_el_titulo_de_la_pagina_si_no_hay_open_graph() {
        let html = "<html><head><title>Solo titulo</title></head></html>";
        let base = Url::parse("https://sin-etiquetas.test/").unwrap();
        let p = extraer(&base, html);
        assert_eq!(p.title, "Solo titulo");
        assert_eq!(p.site, "sin-etiquetas.test");
    }

    #[test]
    fn bloquea_la_red_local_y_solo_acepta_http() {
        for u in ["http://localhost/", "http://127.0.0.1/", "http://192.168.1.10/", "http://10.0.0.5/admin", "http://[::1]/"] {
            let url = Url::parse(u).unwrap();
            assert!(!url_publica(&url), "debe bloquearse: {u}");
        }
        assert!(abrir("file:///C:/Windows/win.ini").is_err());
        assert!(abrir("javascript:alert(1)").is_err());
    }

    #[test]
    fn obtiene_vista_previa_de_una_pagina_publica() {
        // Requiere salida a Internet; si no hay conexión, la prueba solo verifica que no falle.
        let r = preview("https://example.com/");
        assert!(r.is_ok());
        if let Ok(Some(p)) = r {
            assert!(p.title.to_lowercase().contains("example"), "título inesperado: {}", p.title);
        }
    }
}
