// Video de las llamadas. La librería solo transporta H.264 ya comprimido: la cámara, el codificador, el decodificador y
// el dibujo los pone la ventana (`ui/video.js`, con WebCodecs, que viene con Windows). Aquí pasan los cuadros de un lado
// al otro, se cuida que a cada decodificador le llegue algo que pueda abrir y se decide la calidad según la red.
//
//   cámara → codificador → `video_enviar` → `Camara` → librería → red
//   red → librería → `Pantalla` → `video_recibir` → decodificador → ventana
//
// En H.264 casi todos los cuadros dependen del anterior. Si se pierde uno, los que siguen no sirven hasta el próximo
// cuadro completo (IDR); por eso todo el archivo gira alrededor de quién lo pide y cuándo.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::State;
use whatsapp_rust::async_channel::{self, Receiver, Sender};
use whatsapp_rust::voip::{CallHandle, KeyframeUrgency, TimedVideoFrame, VideoFrame, VideoSink, VideoSource, VideoState, VideoUpgradeToken};
use whatsapp_rust::wacore::voip::h264::{nal_unit_type, packetize_au, split_annexb, H264Depacketizer, PacketizedAu};
use whatsapp_rust::wacore::voip_control::MediaRtcpReportBlock;
use whatsapp_rust::CallError;

use crate::perfiles::Perfiles;

/// Cuadros nuestros en espera de salir. Pocos: si la red no alcanza, es mejor saltarse cuadros que ir con retraso.
const EN_SALIDA: usize = 4;
/// Cuadros recibidos en espera de que la ventana los pida (unos tres segundos).
const EN_LLEGADA: usize = 64;
/// Cuánto espera la ventana un cuadro antes de volver a preguntar.
const ESPERA: Duration = Duration::from_millis(500);

// Tipos de unidad H.264 que interesan.
const IDR: u8 = 5;
const SPS: u8 = 7;
const PPS: u8 = 8;
const INICIO: [u8; 4] = [0, 0, 0, 1];

/// Nuestra cámara, para la librería.
pub struct Camara(Receiver<TimedVideoFrame>);

impl VideoSource for Camara {
    /// Los cuadros van siempre con su hora (`timed_frames`); este canal queda vacío.
    fn frames(&self) -> Receiver<Vec<u8>> {
        async_channel::bounded(1).1
    }

    fn timed_frames(&self) -> Option<Receiver<TimedVideoFrame>> {
        Some(self.0.clone())
    }
}

/// Donde la librería deja el video de la otra persona.
pub struct Pantalla(Sender<VideoFrame>);

impl VideoSink for Pantalla {
    fn playout(&self) -> Sender<VideoFrame> {
        self.0.clone()
    }
}

/// Lo que se contesta a cada cuadro que manda la ventana.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
pub struct Respuesta {
    /// El próximo tiene que ser un cuadro completo.
    pub clave: bool,
    /// Con qué calidad mandar los siguientes (`NIVELES` en `ui/video.js`).
    pub nivel: u8,
}

/// Paso del video entre la librería y la ventana durante una llamada.
pub struct Puente {
    camara: Mutex<Option<Sender<TimedVideoFrame>>>,
    pantalla: Sender<VideoFrame>,
    llegada: Receiver<VideoFrame>,
    /// Hasta el próximo cuadro completo nuestro no se puede mandar nada.
    falta_clave: AtomicBool,
    lector: Mutex<Lector>,
    calidad: Mutex<Calidad>,
    enviados: AtomicU32,
    descartados: AtomicU32,
    recibidos: AtomicU32,
}

fn abrir<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Default for Puente {
    fn default() -> Self {
        let (pantalla, llegada) = async_channel::bounded(EN_LLEGADA);
        Self {
            camara: Mutex::new(None),
            pantalla,
            llegada,
            falta_clave: AtomicBool::new(true),
            lector: Mutex::default(),
            calidad: Mutex::new(Calidad::nueva(Instant::now())),
            enviados: AtomicU32::new(0),
            descartados: AtomicU32::new(0),
            recibidos: AtomicU32::new(0),
        }
    }
}

impl Puente {
    /// Los dos extremos para la librería. Cada vez que se enciende la cámara el canal es nuevo: lo que hubiera quedado
    /// en el anterior ya no sirve.
    pub fn extremos(&self) -> (Camara, Pantalla) {
        let (tx, rx) = async_channel::bounded(EN_SALIDA);
        *abrir(&self.camara) = Some(tx);
        self.falta_clave.store(true, Ordering::SeqCst);
        (Camara(rx), Pantalla(self.pantalla.clone()))
    }

    /// Deja de aceptar cuadros de la cámara.
    pub fn apagar(&self) {
        *abrir(&self.camara) = None;
    }

    /// La librería (o la otra persona) necesita un cuadro completo nuestro.
    pub fn pedir_clave(&self) {
        self.falta_clave.store(true, Ordering::SeqCst);
    }

    /// Nuestros cuadros no alcanzan a salir.
    pub fn atasco(&self) {
        abrir(&self.calidad).bajar(Instant::now());
    }

    /// La otra persona informa de cuánto le llega.
    pub fn informe(&self, bloques: &[MediaRtcpReportBlock]) {
        // Un mismo informe puede hablar del audio y del video; van por la misma red, así que vale el peor.
        if let Some(peor) = bloques.iter().map(|b| b.fraction_lost).max() {
            abrir(&self.calidad).perdida(f32::from(peor) / 256.0, Instant::now());
        }
    }

    /// Un cuadro de nuestra cámara. `ts` es su hora en el reloj de 90 kHz del video.
    pub fn enviar(&self, ts: u32, completo: bool, datos: &[u8]) -> Result<Respuesta, String> {
        let salida = abrir(&self.camara).clone().ok_or("La cámara está apagada")?;
        // Los que dependen de uno que no salió no se podrían abrir del otro lado.
        if completo || !self.falta_clave.load(Ordering::SeqCst) {
            if salida.try_send(TimedVideoFrame::builder().data(datos.to_vec()).timestamp(ts).build()).is_ok() {
                self.enviados.fetch_add(1, Ordering::Relaxed);
                if completo {
                    self.falta_clave.store(false, Ordering::SeqCst);
                }
            } else {
                self.descartados.fetch_add(1, Ordering::Relaxed);
                self.falta_clave.store(true, Ordering::SeqCst);
                self.atasco();
            }
        } else {
            self.descartados.fetch_add(1, Ordering::Relaxed);
        }
        Ok(Respuesta { clave: self.falta_clave.load(Ordering::SeqCst), nivel: abrir(&self.calidad).nivel })
    }

    /// Lo que haya llegado de la otra persona, listo para el decodificador, y si hay que pedirle un cuadro completo.
    /// Vuelve vacío si no llega nada en un rato.
    pub async fn recibir(&self) -> (Vec<u8>, bool) {
        // Con la cola llena la librería tira lo nuevo: lo que queda es viejo y le falta la continuación.
        let atrasado = self.llegada.is_full();
        let Ok(Ok(primero)) = tokio::time::timeout(ESPERA, self.llegada.recv()).await else {
            return (Vec::new(), false);
        };
        let mut lector = abrir(&self.lector);
        let mut salida = Vec::with_capacity(primero.data.len() + CABECERA);
        let mut cuadros = vec![primero];
        cuadros.extend(std::iter::from_fn(|| self.llegada.try_recv().ok()));
        self.recibidos.fetch_add(cuadros.len() as u32, Ordering::Relaxed);
        if atrasado {
            lector.espera = true;
            return (salida, true);
        }
        let mut pedir = false;
        for c in cuadros {
            pedir = !lector.preparar(&c, &mut salida);
        }
        (salida, pedir)
    }

    /// El decodificador falló: no sirve nada hasta el próximo cuadro completo.
    pub fn reiniciar_lectura(&self) {
        abrir(&self.lector).espera = true;
    }

    /// Una línea para el registro de la app, si hubo video.
    pub fn resumen(&self) -> Option<String> {
        let n = |a: &AtomicU32| a.load(Ordering::Relaxed);
        let (e, d, r) = (n(&self.enviados), n(&self.descartados), n(&self.recibidos));
        (e + d + r > 0).then(|| format!("{e} cuadros enviados, {d} descartados, {r} recibidos, calidad {}", abrir(&self.calidad).nivel))
    }
}

// ---------- lo que llega ----------

/// Cabecera de cada cuadro para la ventana: tamaño (u32), si es completo, giro y los tres bytes que dicen el tipo de H.264.
const CABECERA: usize = 9;

/// Prepara para el decodificador lo que llega de la otra persona.
struct Lector {
    /// Falta un cuadro completo: con lo que llegue antes no se puede empezar.
    espera: bool,
    /// Descripción de la imagen (SPS y PPS). Sin ella no se abre un cuadro completo, y no siempre viene con él.
    sps: Vec<u8>,
    pps: Vec<u8>,
}

impl Default for Lector {
    fn default() -> Self {
        Self { espera: true, sps: Vec::new(), pps: Vec::new() }
    }
}

impl Lector {
    /// Agrega el cuadro a `salida` si se puede abrir. Devuelve `false` si hace falta pedir uno completo.
    fn preparar(&mut self, c: &VideoFrame, salida: &mut Vec<u8>) -> bool {
        let (mut completo, mut imagen, mut con_sps, mut con_pps) = (false, false, false, false);
        for unidad in split_annexb(&c.data) {
            match nal_unit_type(unidad) {
                IDR => (completo, imagen) = (true, true),
                1..=4 => imagen = true,
                // Más corta está dañada: ni siquiera dice el tipo de H.264.
                SPS if unidad.len() >= 4 => {
                    self.sps = unidad.to_vec();
                    con_sps = true;
                }
                PPS => {
                    if !con_pps {
                        self.pps.clear();
                    }
                    self.pps.extend_from_slice(&INICIO);
                    self.pps.extend_from_slice(unidad);
                    con_pps = true;
                }
                _ => {}
            }
        }
        if !imagen {
            return !self.espera;
        }
        // Un cuadro completo sin su descripción solo sirve si ya se conoce.
        if completo {
            self.espera = self.sps.is_empty();
        }
        if self.espera {
            return false;
        }
        let descripcion = if completo && !con_sps { INICIO.len() + self.sps.len() + self.pps.len() } else { 0 };
        salida.extend_from_slice(&((descripcion + c.data.len()) as u32).to_le_bytes());
        salida.extend_from_slice(&[completo as u8, c.orientation & 3]);
        salida.extend_from_slice(&self.sps[1..4]);
        if descripcion > 0 {
            salida.extend_from_slice(&INICIO);
            salida.extend_from_slice(&self.sps);
            salida.extend_from_slice(&self.pps);
        }
        salida.extend_from_slice(&c.data);
        true
    }
}

// ---------- calidad ----------

/// Con qué calidad se manda: baja en cuanto se pierde video y sube poco a poco mientras llegue bien.
struct Calidad {
    nivel: u8,
    /// Último cambio de nivel, para dar tiempo a que se note.
    cambio: Instant,
    /// Desde cuándo llega todo bien.
    bien_desde: Instant,
    /// Cuánto tiene que ir bien para subir. Crece con cada bajada, para no estar subiendo y bajando.
    paciencia: Duration,
}

impl Calidad {
    const MAX: u8 = 4;

    fn nueva(ahora: Instant) -> Self {
        Self { nivel: 2, cambio: ahora, bien_desde: ahora, paciencia: Duration::from_secs(6) }
    }

    fn perdida(&mut self, fraccion: f32, ahora: Instant) {
        if fraccion > 0.10 {
            self.bajar(ahora);
        } else if fraccion > 0.03 {
            self.bien_desde = ahora;
        } else if self.nivel < Self::MAX && ahora.duration_since(self.bien_desde) >= self.paciencia {
            self.nivel += 1;
            (self.cambio, self.bien_desde) = (ahora, ahora);
        }
    }

    fn bajar(&mut self, ahora: Instant) {
        self.bien_desde = ahora;
        if self.nivel > 0 && ahora.duration_since(self.cambio) >= Duration::from_secs(2) {
            self.nivel -= 1;
            self.cambio = ahora;
            self.paciencia = (self.paciencia * 2).min(Duration::from_secs(60));
        }
    }
}

// ---------- estado del video en la llamada ----------

/// Cómo está el video de una llamada, para la ventana.
#[derive(Serialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct EstadoVideo {
    /// Nuestra cámara está encendida.
    pub camara: bool,
    /// La otra persona tiene la suya encendida.
    pub video_otro: bool,
    /// Pedimos pasar de voz a video y falta que acepte.
    pub espera_video: bool,
    /// La otra persona pide pasar de voz a video.
    pub pide_video: bool,
}

impl EstadoVideo {
    pub fn de(handle: &CallHandle) -> Self {
        let Some((nuestro, otro)) = handle.video_states() else { return Self::default() };
        Self {
            camara: !nuestro.is_inactive_for_call_mode(),
            video_otro: otro == VideoState::Enabled,
            espera_video: nuestro.is_upgrade_request(),
            pide_video: otro.is_upgrade_request(),
        }
    }

    pub fn hay_video(self) -> bool {
        self.camara && !self.espera_video || self.video_otro
    }
}

/// Enciende nuestra cámara. Según cómo esté la llamada es aceptar el video que pidió la otra persona, volver a mandar el
/// nuestro o pedirle que la llamada pase de voz a video.
pub async fn encender(handle: &CallHandle, puente: &Puente, pedido: Option<VideoUpgradeToken>) -> Result<(), CallError> {
    let otro = handle.video_states().map_or(VideoState::Disabled, |(_, otro)| otro);
    let (camara, pantalla) = puente.extremos();
    let hecho = match pedido {
        Some(p) if otro.is_upgrade_request() => handle.accept_video(p, camara, pantalla).await,
        _ if !otro.is_inactive_for_call_mode() => handle.resume_video(camara, pantalla).await,
        _ => handle.start_video(camara, pantalla).await,
    };
    if hecho.is_err() {
        puente.apagar();
    }
    hecho
}

// ---------- probar la cámara ----------

/// «Probar cámara»: la imagen propia vuelve a la ventana por el mismo camino que en una llamada, sin llamar a nadie.
#[derive(Default)]
pub struct Prueba(Mutex<Option<Arc<Puente>>>);

/// Devuelve cada cuadro como le llegaría a la otra persona: partido en paquetes y vuelto a armar.
async fn eco(camara: Camara, pantalla: Pantalla) {
    let (mut paquetes, mut armador, mut orden) = (PacketizedAu::default(), H264Depacketizer::default(), 0u16);
    while let Ok(c) = camara.0.recv().await {
        packetize_au(&c.data, &mut paquetes);
        for (i, p) in paquetes.iter().enumerate() {
            if let Some((_, datos)) = armador.push(orden, c.timestamp, p, i + 1 == paquetes.len()) {
                let _ = pantalla.0.try_send(VideoFrame::new(datos));
            }
            orden = orden.wrapping_add(1);
        }
    }
}

impl Prueba {
    pub fn poner(&self, activa: bool) {
        let nuevo = activa.then(|| {
            let puente = Arc::new(Puente::default());
            let (camara, pantalla) = puente.extremos();
            tauri::async_runtime::spawn(eco(camara, pantalla));
            puente
        });
        if let Some(p) = std::mem::replace(&mut *abrir(&self.0), nuevo) {
            p.apagar();
        }
    }
}

#[tauri::command]
pub fn video_prueba(prueba: State<'_, Prueba>, activa: bool) {
    prueba.poner(activa);
}

// ---------- la ventana ----------

/// El paso del video de la llamada de esa cuenta, o el de la prueba de cámara si no se dice cuenta.
fn puente_de(perfiles: &Perfiles, prueba: &Prueba, perfil: &str) -> Result<(Arc<Puente>, Option<CallHandle>), String> {
    if perfil.is_empty() {
        return abrir(&prueba.0).clone().map(|p| (p, None)).ok_or_else(|| "La prueba terminó".into());
    }
    let wa = perfiles.cuenta(perfil)?;
    let llamada = abrir(&wa.calls);
    llamada.active.as_ref().map(|a| (a.video.clone(), Some(a.handle.clone()))).ok_or_else(|| "No hay una llamada activa".into())
}

/// Un cuadro de nuestra cámara, ya comprimido. Los primeros cinco bytes son su hora (u32) y si es completo.
#[tauri::command]
pub async fn video_enviar(perfiles: State<'_, Perfiles>, prueba: State<'_, Prueba>, peticion: Request<'_>) -> Result<Respuesta, String> {
    let perfil = peticion.headers().get("perfil").and_then(|v| v.to_str().ok()).unwrap_or_default();
    let (puente, _) = puente_de(&perfiles, &prueba, perfil)?;
    // Si la ventana no puede mandar bytes tal cual, llegan como una lista de números.
    let lista: Vec<u8>;
    let datos: &[u8] = match peticion.body() {
        InvokeBody::Raw(b) => b,
        InvokeBody::Json(v) => {
            lista = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
            &lista
        }
    };
    let (hora, resto) = datos.split_first_chunk::<4>().ok_or("cuadro incompleto")?;
    let (completo, cuadro) = resto.split_first().ok_or("cuadro incompleto")?;
    puente.enviar(u32::from_le_bytes(*hora), *completo == 1, cuadro)
}

/// Lo que haya llegado de la otra persona. Espera un momento si no hay nada.
#[tauri::command]
pub async fn video_recibir(perfiles: State<'_, Perfiles>, prueba: State<'_, Prueba>, perfil: String) -> Result<Response, String> {
    let (puente, llamada) = puente_de(&perfiles, &prueba, &perfil)?;
    let (datos, pedir) = puente.recibir().await;
    if pedir {
        pedir_completo(&puente, llamada.as_ref(), KeyframeUrgency::Coalesced);
    }
    Ok(Response::new(datos))
}

/// El decodificador de la ventana falló o se atrasó.
#[tauri::command]
pub async fn video_clave(perfiles: State<'_, Perfiles>, prueba: State<'_, Prueba>, perfil: String) -> Result<(), String> {
    let (puente, llamada) = puente_de(&perfiles, &prueba, &perfil)?;
    puente.reiniciar_lectura();
    pedir_completo(&puente, llamada.as_ref(), KeyframeUrgency::Immediate);
    Ok(())
}

/// Pide un cuadro completo a la otra persona (la librería cuida de no repetirlo de más). En la prueba, a nosotros.
fn pedir_completo(puente: &Puente, llamada: Option<&CallHandle>, prisa: KeyframeUrgency) {
    match llamada {
        Some(h) => h.request_peer_keyframe(prisa),
        None => puente.pedir_clave(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use whatsapp_rust::test_support::CallFixture;
    use whatsapp_rust::voip::CallEvent;
    use whatsapp_rust::wacore_binary::{builder::NodeBuilder, Node};

    fn unidad(tipo: u8, n: usize) -> Vec<u8> {
        [&INICIO[..], &[0x60 | tipo], &vec![0xAB; n]].concat()
    }
    /// SPS de H.264 Constrained Baseline 3.1.
    fn sps() -> Vec<u8> {
        [&INICIO[..], &[0x67, 0x42, 0xE0, 0x1F, 0x8C]].concat()
    }
    fn completo(n: usize) -> Vec<u8> {
        [sps(), unidad(PPS, 4), unidad(IDR, n)].concat()
    }
    fn parcial(n: usize) -> Vec<u8> {
        unidad(1, n)
    }

    #[test]
    fn solo_sale_lo_que_la_otra_persona_puede_abrir() {
        let p = Puente::default();
        assert!(p.enviar(0, true, &completo(9)).is_err(), "la cámara está apagada");
        let (camara, _) = p.extremos();
        // Nada sale antes del primer cuadro completo.
        assert!(p.enviar(0, false, &parcial(9)).unwrap().clave);
        assert!(camara.0.is_empty());
        assert!(!p.enviar(1, true, &completo(9)).unwrap().clave);
        for t in 2..=EN_SALIDA as u32 {
            assert!(!p.enviar(t, false, &parcial(9)).unwrap().clave);
        }
        // No caben más: ese se pierde y los que siguen esperan a otro completo.
        assert!(p.enviar(90, false, &parcial(9)).unwrap().clave);
        assert_eq!(camara.0.len(), EN_SALIDA);
        assert_eq!(camara.0.try_recv().unwrap().timestamp, 1);
        assert!(p.enviar(91, false, &parcial(9)).unwrap().clave);
        assert_eq!(camara.0.len(), EN_SALIDA - 1);
        assert!(!p.enviar(92, true, &completo(9)).unwrap().clave);
        // La otra persona pide uno.
        p.pedir_clave();
        assert!(p.enviar(93, false, &parcial(9)).unwrap().clave);
        // Al encenderla otra vez se empieza de nuevo.
        let (otra, _) = p.extremos();
        assert!(p.enviar(94, false, &parcial(9)).unwrap().clave);
        assert!(!p.enviar(95, true, &completo(9)).unwrap().clave);
        assert_eq!(otra.0.len(), 1);
        p.apagar();
        assert!(p.enviar(96, true, &completo(9)).is_err());
        assert_eq!(p.resumen().unwrap(), "6 cuadros enviados, 5 descartados, 0 recibidos, calidad 2");
    }

    /// Separa lo que recibe la ventana: (completo, giro, tipo de H.264, datos).
    fn separar(mut b: &[u8]) -> Vec<(bool, u8, [u8; 3], Vec<u8>)> {
        let mut v = Vec::new();
        while !b.is_empty() {
            let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
            v.push((b[4] == 1, b[5], b[6..9].try_into().unwrap(), b[CABECERA..CABECERA + n].to_vec()));
            b = &b[CABECERA + n..];
        }
        v
    }

    #[test]
    fn lo_que_llega_se_puede_abrir() {
        let mut l = Lector::default();
        let mut leer = |datos: Vec<u8>, giro: u8| {
            let (mut c, mut salida) = (VideoFrame::new(datos), Vec::new());
            c.orientation = giro;
            (l.preparar(&c, &mut salida), separar(&salida))
        };
        // Se entró a media transmisión: falta uno completo.
        assert_eq!(leer(parcial(5), 0), (false, vec![]));
        // Un completo sin su descripción tampoco se puede abrir.
        assert_eq!(leer(unidad(IDR, 5), 0), (false, vec![]));
        // La descripción puede llegar sola, antes.
        assert_eq!(leer([sps(), unidad(PPS, 4)].concat(), 0), (false, vec![]));
        let tipo = [0x42, 0xE0, 0x1F];
        assert_eq!(leer(unidad(IDR, 5), 1), (true, vec![(true, 1, tipo, completo(5))]));
        assert_eq!(leer(parcial(7), 3), (true, vec![(false, 3, tipo, parcial(7))]));
        // Si ya la trae, no se repite.
        assert_eq!(leer(completo(6), 0), (true, vec![(true, 0, tipo, completo(6))]));
        // Una dañada no cambia la que se conoce.
        let danada = [&INICIO[..], &[0x67, 0x42], &parcial(5)].concat();
        assert_eq!(leer(danada.clone(), 0), (true, vec![(false, 0, tipo, danada)]));
        l.espera = true;
        assert!(!l.preparar(&VideoFrame::new(parcial(5)), &mut Vec::new()));
    }

    #[tokio::test]
    async fn si_la_ventana_se_atrasa_vuelve_a_lo_mas_reciente() {
        let p = Puente::default();
        let (_, pantalla) = p.extremos();
        assert_eq!(p.recibir().await, (vec![], false), "no llegó nada");
        for d in [completo(5), parcial(6), parcial(7)] {
            pantalla.0.try_send(VideoFrame::new(d)).unwrap();
        }
        let (b, pedir) = p.recibir().await;
        assert_eq!((separar(&b).len(), pedir), (3, false));
        while pantalla.0.try_send(VideoFrame::new(parcial(3))).is_ok() {}
        assert_eq!(p.recibir().await, (vec![], true));
        // Lo que sigue depende de lo que se tiró.
        pantalla.0.try_send(VideoFrame::new(parcial(3))).unwrap();
        assert_eq!(p.recibir().await, (vec![], true));
        pantalla.0.try_send(VideoFrame::new(completo(3))).unwrap();
        let (b, pedir) = p.recibir().await;
        assert_eq!((separar(&b).len(), pedir), (1, false));
        p.reiniciar_lectura();
        pantalla.0.try_send(VideoFrame::new(parcial(3))).unwrap();
        assert!(p.recibir().await.1);
    }

    #[test]
    fn la_calidad_sigue_a_la_red() {
        let t0 = Instant::now();
        let t = |s: u64| t0 + Duration::from_secs(s);
        let mut c = Calidad::nueva(t0);
        // Mientras llegue bien, sube un nivel cada tanto.
        (1..=5).for_each(|s| c.perdida(0.0, t(s)));
        assert_eq!(c.nivel, 2);
        c.perdida(0.01, t(6));
        assert_eq!(c.nivel, 3);
        c.perdida(0.0, t(12));
        assert_eq!(c.nivel, 4);
        c.perdida(0.0, t(60));
        assert_eq!(c.nivel, 4, "no hay más alto");
        // Se pierde mucho: baja, pero no todo de golpe.
        c.perdida(0.3, t(70));
        c.perdida(0.3, t(71));
        assert_eq!(c.nivel, 3);
        c.perdida(0.3, t(72));
        assert_eq!(c.nivel, 2);
        // Ahora tarda más en volver a subir, y con pérdida moderada se queda como está.
        c.perdida(0.0, t(90));
        assert_eq!(c.nivel, 2);
        c.perdida(0.05, t(95));
        c.perdida(0.0, t(110));
        assert_eq!(c.nivel, 2);
        c.perdida(0.0, t(119));
        assert_eq!(c.nivel, 3);
        (0..20).for_each(|i| c.bajar(t(200 + i * 5)));
        assert_eq!((c.nivel, c.paciencia), (0, Duration::from_secs(60)));
    }

    #[tokio::test]
    async fn la_prueba_de_camara_devuelve_lo_mismo() {
        let p = Puente::default();
        let (camara, pantalla) = p.extremos();
        let tarea = tokio::spawn(eco(camara, pantalla));
        // Uno grande viaja en muchos paquetes.
        for (i, d) in [completo(20_000), parcial(900), parcial(3000)].iter().enumerate() {
            p.enviar(i as u32 * 4500, i == 0, d).unwrap();
        }
        let mut llego = Vec::new();
        while llego.len() < 3 {
            llego.extend(separar(&p.recibir().await.0));
        }
        assert_eq!(llego.iter().map(|c| c.3.clone()).collect::<Vec<_>>(), [completo(20_000), parcial(900), parcial(3000)]);
        assert_eq!(llego.iter().map(|c| c.0).collect::<Vec<_>>(), [true, false, false]);
        p.apagar();
        tokio::time::timeout(Duration::from_secs(2), tarea).await.expect("la prueba termina sola").unwrap();
    }

    // ---------- con el simulador de llamadas de la librería ----------

    /// Llamada de voz o video ya contestada por la otra persona. No hay red de por medio, solo las señales.
    async fn llamada(f: &CallFixture, puente: &Puente, video: bool) -> CallHandle {
        let (_mic, mic) = async_channel::bounded::<Vec<i16>>(1);
        let (bocina, _) = async_channel::bounded::<Vec<i16>>(1);
        let (cliente, otro, extremos) = (f.client().clone(), f.peer().clone(), video.then(|| puente.extremos()));
        let inicio = tokio::spawn(async move {
            let voip = cliente.voip();
            let mut c = voip.call(&otro).audio_opus(mic, bocina);
            if let Some((camara, pantalla)) = extremos {
                c = c.video(camara, pantalla);
            }
            c.start().await
        });
        let oferta = f.next_offer().await.unwrap();
        assert_eq!(oferta.stanza().as_node_ref().get_optional_child("offer").unwrap().get_optional_child("video").is_some(), video);
        oferta.complete().unwrap();
        let h = inicio.await.unwrap().unwrap();
        let mut hijos = vec![NodeBuilder::new("audio").attr("enc", "opus").attr("rate", "16000").build()];
        if video {
            hijos.push(NodeBuilder::new("video").attr("dec", "H264").attr("device_orientation", "0").build());
        }
        f.inject(senal(f, &h, NodeBuilder::new("accept").children(hijos))).await.unwrap();
        h
    }

    fn senal(f: &CallFixture, h: &CallHandle, accion: NodeBuilder) -> Node {
        let accion = accion.attr("call-id", h.call_id()).attr("call-creator", f.client().lid().unwrap()).build();
        NodeBuilder::new("call").attr("from", f.peer().clone()).attr("id", "PRUEBA").attr("t", "1788840000").children([accion]).build()
    }

    /// La otra persona cambia su video.
    async fn otro(f: &CallFixture, h: &CallHandle, estado: &str) {
        let v = NodeBuilder::new("video").attr("state", estado).attr("dec", "H264").attr("device_orientation", "0");
        f.inject(senal(f, h, v)).await.unwrap();
    }

    /// Estados de video que mandamos desde la última vez.
    fn mandados(f: &CallFixture, desde: &mut usize) -> Vec<String> {
        let todo = f.outgoing_stanzas().unwrap();
        let v = todo[*desde..]
            .iter()
            .filter_map(|n| n.as_node_ref().get_optional_child("video").and_then(|v| v.attrs().optional_string("state").map(|s| s.into_owned())))
            .collect();
        *desde = todo.len();
        v
    }

    fn estado(camara: bool, video_otro: bool, espera_video: bool, pide_video: bool) -> EstadoVideo {
        EstadoVideo { camara, video_otro, espera_video, pide_video }
    }

    #[tokio::test]
    async fn de_voz_a_video_y_de_vuelta() {
        let (f, p, mut n) = (CallFixture::new().await.unwrap(), Puente::default(), 0);
        let h = llamada(&f, &p, false).await;
        assert_eq!(EstadoVideo::de(&h), EstadoVideo::default());
        mandados(&f, &mut n);
        // Encender la cámara en una de voz pide permiso.
        encender(&h, &p, None).await.unwrap();
        assert_eq!(mandados(&f, &mut n), ["11"]);
        assert_eq!(EstadoVideo::de(&h), estado(true, false, true, false));
        assert!(!EstadoVideo::de(&h).hay_video());
        // Acepta.
        otro(&f, &h, "4").await;
        assert_eq!(EstadoVideo::de(&h), estado(true, true, false, false));
        mandados(&f, &mut n);
        // Se apaga y se vuelve a encender sin pedir permiso otra vez.
        p.apagar();
        h.stop_video().await.unwrap();
        assert_eq!(EstadoVideo::de(&h), estado(false, true, false, false));
        encender(&h, &p, None).await.unwrap();
        assert_eq!(mandados(&f, &mut n), ["6", "1"]);
        assert_eq!(EstadoVideo::de(&h), estado(true, true, false, false));
        // Con las dos apagadas la llamada vuelve a ser de voz: para el video hay que pedirlo.
        h.stop_video().await.unwrap();
        otro(&f, &h, "6").await;
        assert_eq!(EstadoVideo::de(&h), EstadoVideo::default());
        encender(&h, &p, None).await.unwrap();
        assert_eq!(mandados(&f, &mut n), ["6", "11"]);
        // No quiso.
        otro(&f, &h, "5").await;
        assert_eq!(EstadoVideo::de(&h), EstadoVideo::default());
        f.shutdown().await.unwrap();
    }

    #[tokio::test]
    async fn la_otra_persona_pide_video() {
        let (f, p, mut n) = (CallFixture::new().await.unwrap(), Puente::default(), 0);
        let h = llamada(&f, &p, false).await;
        let mut avisos = h.take_events().unwrap();
        mandados(&f, &mut n);
        otro(&f, &h, "11").await;
        assert_eq!(EstadoVideo::de(&h), estado(false, false, false, true));
        let CallEvent::PeerVideoStateChanged { state, upgrade_token, .. } = avisos.recv().await.unwrap() else { panic!("otro aviso") };
        assert!(state.is_upgrade_request());
        encender(&h, &p, upgrade_token).await.unwrap();
        assert_eq!(mandados(&f, &mut n), ["4", "1"]);
        assert_eq!(EstadoVideo::de(&h), estado(true, true, false, false));
        // Aceptar una petición que ya pasó no deja la cámara mandando.
        p.apagar();
        h.stop_video().await.unwrap();
        otro(&f, &h, "6").await;
        otro(&f, &h, "11").await;
        assert!(encender(&h, &p, upgrade_token).await.is_err());
        assert!(p.enviar(0, true, &completo(5)).is_err());
        f.shutdown().await.unwrap();
    }

    #[tokio::test]
    async fn videollamada_desde_el_principio() {
        let (f, p) = (CallFixture::new().await.unwrap(), Puente::default());
        let h = llamada(&f, &p, true).await;
        assert_eq!(EstadoVideo::de(&h), estado(true, true, false, false));
        // Contestar sin cámara: se avisa que está apagada y se sigue viendo a la otra persona.
        h.stop_video().await.unwrap();
        assert_eq!(EstadoVideo::de(&h), estado(false, true, false, false));
        assert!(EstadoVideo::de(&h).hay_video());
        h.terminate().await;
        assert_eq!(EstadoVideo::de(&h), EstadoVideo::default());
        f.shutdown().await.unwrap();
    }
}
