// Notas de voz: graba del micrófono, codifica en Opus y lo guarda en un contenedor Ogg
// (el mismo formato que usa el teléfono). Se puede pausar y escuchar antes de enviar. Al enviar se sube
// cifrado con su forma de onda, para que el teléfono la dibuje igual que las suyas.
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use ogg::writing::{PacketWriteEndInfo, PacketWriter};
use serde::Serialize;
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, State};
use whatsapp_rust::media::{audio_message, AudioOptions};
use whatsapp_rust::wacore::download::MediaType;
use whatsapp_rust::voip::AudioSource;
use whatsapp_rust::{Jid, UploadOptions};

use crate::acciones::{contexto_cita, CitaEnvio};
use crate::audio::{self, FRAME, RATE};
use crate::perfiles::{Perfiles, WaState};
use crate::store::{Media, Msg};

/// Lo grabado hasta ahora: los paquetes Opus (uno por trama de 60 ms) y el volumen de cada uno.
#[derive(Default)]
struct Grabado {
    paquetes: Vec<Vec<u8>>,
    niveles: Vec<f32>,
}

/// Grabación en curso.
pub struct Recording {
    stop: Arc<AtomicBool>,
    pausa: Arc<AtomicBool>,
    datos: Arc<Mutex<Grabado>>,
    handle: std::thread::JoinHandle<Result<(), String>>,
}

/// Cada trama de 960 muestras a 16 kHz son 60 ms = 2880 muestras a 48 kHz (base de Ogg Opus).
const GRANULE_POR_TRAMA: u64 = 2880;
/// Muestras (a 48 kHz) que el reproductor descarta al inicio: el retraso propio del codificador.
const PRE_SKIP: u16 = 312;
/// No se envían notas de menos de un segundo.
const MIN_TRAMAS: usize = 17;
/// Valores de la forma de onda que lleva cada nota de voz.
const BARRAS: usize = 64;

/// Cabeceras Ogg Opus (RFC 7845) para audio mono a 16 kHz.
fn cabeceras() -> (Vec<u8>, Vec<u8>) {
    let mut head = Vec::new();
    head.extend_from_slice(b"OpusHead");
    head.push(1); // versión
    head.push(1); // canales
    head.extend_from_slice(&PRE_SKIP.to_le_bytes());
    head.extend_from_slice(&RATE.to_le_bytes()); // tasa de entrada
    head.extend_from_slice(&0i16.to_le_bytes()); // ganancia de salida
    head.push(0); // mapeo de canales
    let vendor = b"Wchat";
    let mut tags = Vec::new();
    tags.extend_from_slice(b"OpusTags");
    tags.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    tags.extend_from_slice(vendor);
    tags.extend_from_slice(&0u32.to_le_bytes()); // sin comentarios
    (head, tags)
}

/// Arma el archivo Ogg Opus con los paquetes grabados.
fn armar_ogg(paquetes: &[Vec<u8>]) -> Result<Vec<u8>, String> {
    let mut ogg = PacketWriter::new(Cursor::new(Vec::new()));
    let serie = 0x5ea5_u32;
    let (head, tags) = cabeceras();
    ogg.write_packet(head, serie, PacketWriteEndInfo::EndPage, 0).map_err(|e| e.to_string())?;
    ogg.write_packet(tags, serie, PacketWriteEndInfo::EndPage, 0).map_err(|e| e.to_string())?;
    let n = paquetes.len();
    for (i, p) in paquetes.iter().enumerate() {
        let fin = if i + 1 == n {
            PacketWriteEndInfo::EndStream
        } else if (i + 1) % 50 == 0 {
            // Una página cada ~3 s: así el reproductor puede adelantar sin leer todo.
            PacketWriteEndInfo::EndPage
        } else {
            PacketWriteEndInfo::NormalPacket
        };
        ogg.write_packet(p.clone(), serie, fin, (i as u64 + 1) * GRANULE_POR_TRAMA).map_err(|e| e.to_string())?;
    }
    Ok(ogg.into_inner().into_inner())
}

/// Volumen de una trama, de 0 a 1 (raíz del promedio de los cuadrados).
fn nivel(trama: &[i16]) -> f32 {
    if trama.is_empty() {
        return 0.0;
    }
    let suma: f64 = trama.iter().map(|&s| (s as f64) * (s as f64)).sum();
    ((suma / trama.len() as f64).sqrt() / 32768.0).min(1.0) as f32
}

/// Forma de onda para el mensaje: 64 valores de 0 a 100, el máximo de cada tramo, escalados al más alto.
fn forma_de_onda(niveles: &[f32]) -> Vec<u8> {
    if niveles.is_empty() {
        return vec![0; BARRAS];
    }
    let n = niveles.len();
    let tramos: Vec<f32> = (0..BARRAS)
        .map(|b| {
            let a = b * n / BARRAS;
            let z = ((b + 1) * n / BARRAS).max(a + 1).min(n);
            niveles[a.min(n - 1)..z].iter().cloned().fold(0.0, f32::max)
        })
        .collect();
    let tope = tramos.iter().cloned().fold(0.0, f32::max);
    if tope <= 0.0005 {
        return vec![0; BARRAS];
    }
    tramos.iter().map(|v| ((v / tope).powf(0.7) * 100.0).round().clamp(0.0, 100.0) as u8).collect()
}

#[derive(Serialize, Clone)]
struct NivelVoz {
    perfil: String,
    nivel: f32,
}

#[tauri::command]
pub fn voice_start(app: AppHandle, state: State<'_, Perfiles>, perfil: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let mut grabando = wa.voice.lock().map_err(|_| "estado bloqueado".to_string())?;
    if grabando.is_some() {
        return Err("Ya se está grabando una nota de voz".into());
    }
    let mic = audio::start_mic()?;
    let rx = mic.frames();
    let stop = Arc::new(AtomicBool::new(false));
    let pausa = Arc::new(AtomicBool::new(false));
    let datos = Arc::new(Mutex::new(Grabado::default()));
    let (parar, pausado, destino) = (stop.clone(), pausa.clone(), datos.clone());
    let handle = std::thread::Builder::new()
        .name("wa-voz".into())
        .spawn(move || {
            // `mic` se mantiene vivo mientras el hilo lee el micrófono.
            let _mic = mic;
            let mut enc = opus::Encoder::new(RATE, opus::Channels::Mono, opus::Application::Voip)
                .map_err(|e| format!("codificador de voz: {e}"))?;
            let mut salida = vec![0u8; 4000];
            while !parar.load(Ordering::SeqCst) {
                let Ok(trama) = rx.recv_blocking() else { break };
                if trama.len() != FRAME {
                    continue;
                }
                // En pausa se sigue leyendo el micrófono (para no juntar audio viejo) pero no se guarda.
                if pausado.load(Ordering::SeqCst) {
                    continue;
                }
                let n = enc.encode(&trama, &mut salida).map_err(|e| format!("opus: {e}"))?;
                let v = nivel(&trama);
                if let Ok(mut d) = destino.lock() {
                    d.paquetes.push(salida[..n].to_vec());
                    d.niveles.push(v);
                }
                let _ = app.emit("voz-nivel", NivelVoz { perfil: perfil.clone(), nivel: v });
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
    *grabando = Some(Recording { stop, pausa, datos, handle });
    Ok(())
}

/// Pausa o sigue la grabación.
#[tauri::command]
pub fn voice_pause(state: State<'_, Perfiles>, perfil: String, on: bool) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let grabando = wa.voice.lock().map_err(|_| "estado bloqueado".to_string())?;
    let rec = grabando.as_ref().ok_or_else(|| "No hay ninguna grabación en curso".to_string())?;
    rec.pausa.store(on, Ordering::SeqCst);
    Ok(())
}

/// Lo grabado hasta ahora, como archivo Ogg, para escucharlo antes de enviar.
#[tauri::command]
pub fn voice_preview(state: State<'_, Perfiles>, perfil: String) -> Result<Response, String> {
    let wa = state.cuenta(&perfil)?;
    let grabando = wa.voice.lock().map_err(|_| "estado bloqueado".to_string())?;
    let rec = grabando.as_ref().ok_or_else(|| "No hay ninguna grabación en curso".to_string())?;
    let paquetes = rec.datos.lock().map_err(|_| "estado bloqueado".to_string())?.paquetes.clone();
    if paquetes.is_empty() {
        return Err("Todavía no hay nada grabado".into());
    }
    Ok(Response::new(armar_ogg(&paquetes)?))
}

/// Detiene la grabación y devuelve el archivo, los segundos y la forma de onda.
fn detener(state: &WaState) -> Result<(Vec<u8>, u32, Vec<u8>), String> {
    let rec = state
        .voice
        .lock()
        .map_err(|_| "estado bloqueado".to_string())?
        .take()
        .ok_or_else(|| "No hay ninguna grabación en curso".to_string())?;
    rec.stop.store(true, Ordering::SeqCst);
    rec.handle.join().map_err(|_| "la grabación se interrumpió".to_string())??;
    let datos = std::mem::take(&mut *rec.datos.lock().map_err(|_| "estado bloqueado".to_string())?);
    if datos.paquetes.len() < MIN_TRAMAS {
        return Err("La nota de voz es muy corta".into());
    }
    let bytes = armar_ogg(&datos.paquetes)?;
    let segundos = ((datos.paquetes.len() * FRAME) as f64 / RATE as f64).round().max(1.0) as u32;
    Ok((bytes, segundos, forma_de_onda(&datos.niveles)))
}

/// Detiene la grabación y envía la nota de voz al chat (como respuesta si viene `cita`).
#[tauri::command]
pub async fn voice_send(
    state: State<'_, Perfiles>,
    perfil: String,
    chat: String,
    cita: Option<CitaEnvio>,
) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let (bytes, segundos, onda) = detener(&wa)?;
    let client = wa.cliente().ok_or_else(|| "Todavía no estás conectado".to_string())?;
    let jid: Jid = chat.parse().map_err(|e| format!("destino inválido: {e:?}"))?;
    let contexto = match &cita {
        Some(c) => Some(Box::new(contexto_cita(&wa, &client, &chat, &jid, c)?)),
        None => None,
    };
    let largo = bytes.len() as u64;
    let copia = bytes.clone();
    let subido = client
        .upload(bytes, MediaType::Audio, UploadOptions::default())
        .await
        .map_err(|e| format!("no se pudo subir la nota de voz: {e}"))?;
    let mut o = AudioOptions::default();
    o.mimetype = Some("audio/ogg; codecs=opus".into());
    o.ptt = Some(true);
    o.duration_seconds = Some(segundos);
    o.waveform = Some(onda.clone());
    o.context_info = contexto;
    let mensaje = audio_message(subido, o);
    let enviado = client
        .send_message(jid, mensaje)
        .await
        .map_err(|e| format!("no se pudo enviar la nota de voz: {e}"))?;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let msg = Msg {
        id: enviado.message_id.to_string(),
        chat,
        sender: String::new(),
        from_me: true,
        text: String::new(),
        ts,
        media: Some(Media {
            tipo: "nota".into(),
            mime: Some("audio/ogg; codecs=opus".into()),
            segundos: Some(segundos),
            bytes: Some(largo),
            onda: Some(B64.encode(&onda)),
            ..Default::default()
        }),
        cita: cita.as_ref().map(|c| c.guardada()),
        ..Default::default()
    };
    crate::media::guardar_copia(&wa, &msg, None, Some(&copia));
    wa.store.insert(&msg).map_err(|e| e.to_string())?;
    wa.search.add(&msg).map_err(|e| e.to_string())?;
    wa.extras.subir_estado(&msg.id, crate::extras::ENVIADO);
    Ok(())
}

/// Descarta la grabación en curso.
#[tauri::command]
pub fn voice_cancel(state: State<'_, Perfiles>, perfil: String) -> Result<(), String> {
    if let Ok(wa) = state.cuenta(&perfil) {
        if let Ok(mut g) = wa.voice.lock() {
            if let Some(rec) = g.take() {
                rec.stop.store(true, Ordering::SeqCst);
                let _ = rec.handle.join();
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use ogg::reading::PacketReader;

    #[test]
    fn ogg_con_cabeceras_y_fin() {
        let paquetes: Vec<Vec<u8>> = (0..120u8).map(|i| vec![0xf8, i, i]).collect();
        let bytes = armar_ogg(&paquetes).unwrap();
        let mut r = PacketReader::new(Cursor::new(bytes));
        let head = r.read_packet_expected().unwrap();
        assert!(head.data.starts_with(b"OpusHead"));
        assert_eq!(u16::from_le_bytes([head.data[10], head.data[11]]), PRE_SKIP);
        let tags = r.read_packet_expected().unwrap();
        assert!(tags.data.starts_with(b"OpusTags"));
        let mut n = 0;
        let mut ultimo = None;
        while let Some(p) = r.read_packet().unwrap() {
            assert_eq!(p.data, paquetes[n]);
            n += 1;
            ultimo = Some(p);
        }
        assert_eq!(n, 120);
        let ultimo = ultimo.unwrap();
        assert!(ultimo.last_in_stream());
        assert_eq!(ultimo.absgp_page(), 120 * GRANULE_POR_TRAMA);
    }

    #[test]
    fn onda_de_64_valores() {
        assert_eq!(forma_de_onda(&[]), vec![0; 64]);
        assert_eq!(forma_de_onda(&[0.0; 30]), vec![0; 64]);
        // Menos tramas que barras: cada barra toma la trama que le toca.
        let pocas = forma_de_onda(&[0.1, 0.5, 0.2]);
        assert_eq!(pocas.len(), 64);
        assert_eq!(*pocas.iter().max().unwrap(), 100);
        // Muchas tramas: sube y baja como la voz, el máximo queda en 100.
        let niveles: Vec<f32> = (0..1000).map(|i| ((i as f32) / 80.0).sin().abs() * 0.4).collect();
        let onda = forma_de_onda(&niveles);
        assert_eq!(onda.len(), 64);
        assert_eq!(*onda.iter().max().unwrap(), 100);
        assert!(onda.iter().any(|&v| v < 40));
    }

    /// Con WA_NOTA_PRUEBA=<ruta> escribe una nota real (tono de 3 s) para revisarla en un navegador.
    #[test]
    fn nota_real_para_revisar() {
        let Ok(ruta) = std::env::var("WA_NOTA_PRUEBA") else { return };
        let mut enc = opus::Encoder::new(RATE, opus::Channels::Mono, opus::Application::Voip).unwrap();
        let mut salida = vec![0u8; 4000];
        let (mut paquetes, mut niveles) = (Vec::new(), Vec::new());
        for t in 0..50 {
            let trama: Vec<i16> = (0..FRAME)
                .map(|i| {
                    let x = (t * FRAME + i) as f32 / RATE as f32;
                    ((x * 440.0 * std::f32::consts::TAU).sin() * 9000.0 * ((x * 2.0).sin().abs() + 0.1)) as i16
                })
                .collect();
            let n = enc.encode(&trama, &mut salida).unwrap();
            paquetes.push(salida[..n].to_vec());
            niveles.push(nivel(&trama));
        }
        std::fs::write(&ruta, armar_ogg(&paquetes).unwrap()).unwrap();
        std::fs::write(format!("{ruta}.onda"), B64.encode(forma_de_onda(&niveles))).unwrap();
    }

    #[test]
    fn nivel_de_trama() {
        assert_eq!(nivel(&[]), 0.0);
        assert_eq!(nivel(&[0; 960]), 0.0);
        let fuerte = nivel(&[i16::MAX; 960]);
        assert!(fuerte > 0.99 && fuerte <= 1.0);
    }
}
