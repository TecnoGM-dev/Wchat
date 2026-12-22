// Audio de llamadas con cpal (WASAPI en Windows). La librería de llamadas usa tramas de
// 960 muestras mono i16 a 16 kHz (60 ms). Aquí se convierte desde y hacia la tasa y los
// canales reales del dispositivo.
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use whatsapp_rust::async_channel::{self, Receiver, Sender};
use whatsapp_rust::voip::{AudioSink, AudioSource};

pub const RATE: u32 = 16_000;
pub const FRAME: usize = 960;

/// Micrófono: entrega tramas de 960 muestras a la librería de llamadas.
pub struct MicSource(Receiver<Vec<i16>>);

impl AudioSource for MicSource {
    fn frames(&self) -> Receiver<Vec<i16>> {
        self.0.clone()
    }
}

/// Altavoz: recibe tramas de 16 kHz de la librería y las reproduce.
pub struct SpeakerSink(Sender<Vec<i16>>);

impl AudioSink for SpeakerSink {
    fn playout(&self) -> Sender<Vec<i16>> {
        self.0.clone()
    }
}

// ---------- captura ----------

struct Capture {
    step: f64,
    acc: f64,
    channels: usize,
    pending: Vec<i16>,
    tx: Sender<Vec<i16>>,
}

impl Capture {
    fn new(rate: u32, channels: usize, tx: Sender<Vec<i16>>) -> Self {
        Self {
            step: RATE as f64 / rate.max(1) as f64,
            acc: 0.0,
            channels: channels.max(1),
            pending: Vec::with_capacity(FRAME * 2),
            tx,
        }
    }

    fn push(&mut self, data: impl Iterator<Item = f32>) {
        let mut mono = 0.0f32;
        let mut n = 0usize;
        for s in data {
            mono += s;
            n += 1;
            if n == self.channels {
                let v = mono / n as f32;
                mono = 0.0;
                n = 0;
                self.acc += self.step;
                if self.acc >= 1.0 {
                    self.acc -= 1.0;
                    self.pending.push((v.clamp(-1.0, 1.0) * 32767.0) as i16);
                    if self.pending.len() == FRAME {
                        let frame: Vec<i16> = self.pending.drain(..).collect();
                        // Si la librería no alcanza a consumir, se descartan tramas (la voz tolera pérdidas).
                        let _ = self.tx.try_send(frame);
                    }
                }
            }
        }
    }
}

fn build_input(tx: Sender<Vec<i16>>) -> Result<cpal::Stream, String> {
    let host = cpal::default_host();
    let dev = host.default_input_device().ok_or("No se encontró micrófono")?;
    let sup = dev.default_input_config().map_err(|e| format!("micrófono: {e}"))?;
    let fmt = sup.sample_format();
    let rate = sup.sample_rate().0;
    let channels = sup.channels() as usize;
    let cfg: cpal::StreamConfig = sup.into();
    let err = |e: cpal::StreamError| eprintln!("[audio] micrófono: {e}");
    let mut cap = Capture::new(rate, channels, tx);
    let stream = match fmt {
        cpal::SampleFormat::F32 => dev.build_input_stream(
            &cfg,
            move |d: &[f32], _: &cpal::InputCallbackInfo| cap.push(d.iter().copied()),
            err,
            None,
        ),
        cpal::SampleFormat::I16 => dev.build_input_stream(
            &cfg,
            move |d: &[i16], _: &cpal::InputCallbackInfo| cap.push(d.iter().map(|s| *s as f32 / 32768.0)),
            err,
            None,
        ),
        cpal::SampleFormat::U16 => dev.build_input_stream(
            &cfg,
            move |d: &[u16], _: &cpal::InputCallbackInfo| {
                cap.push(d.iter().map(|s| (*s as f32 - 32768.0) / 32768.0))
            },
            err,
            None,
        ),
        other => return Err(format!("formato de micrófono no soportado: {other:?}")),
    }
    .map_err(|e| format!("no se pudo abrir el micrófono: {e}"))?;
    stream.play().map_err(|e| format!("micrófono: {e}"))?;
    Ok(stream)
}

/// Abre el micrófono predeterminado. El flujo vive mientras la librería lea sus tramas.
pub fn start_mic() -> Result<MicSource, String> {
    let (tx, rx) = async_channel::bounded::<Vec<i16>>(64);
    let (ready, status) = mpsc::channel::<Result<(), String>>();
    std::thread::Builder::new()
        .name("wa-mic".into())
        .spawn(move || {
            let stream = match build_input(tx.clone()) {
                Ok(s) => {
                    let _ = ready.send(Ok(()));
                    s
                }
                Err(e) => {
                    let _ = ready.send(Err(e));
                    return;
                }
            };
            while !tx.is_closed() {
                std::thread::sleep(Duration::from_millis(200));
            }
            drop(stream);
        })
        .map_err(|e| e.to_string())?;
    status.recv().map_err(|e| e.to_string())??;
    Ok(MicSource(rx))
}

// ---------- reproducción ----------

struct Player {
    step: f64,
    acc: f64,
    cur: f32,
    channels: usize,
    ring: Arc<Mutex<VecDeque<i16>>>,
}

impl Player {
    fn fill<T: Copy>(&mut self, out: &mut [T], conv: impl Fn(f32) -> T) {
        let ch = self.channels;
        let mut guard = self.ring.try_lock().ok();
        for frame in out.chunks_mut(ch) {
            self.acc += self.step;
            while self.acc >= 1.0 {
                self.acc -= 1.0;
                self.cur = match guard.as_mut().and_then(|q| q.pop_front()) {
                    Some(s) => s as f32 / 32768.0,
                    None => 0.0,
                };
            }
            let v = conv(self.cur);
            for o in frame.iter_mut() {
                *o = v;
            }
        }
    }
}

fn build_output(ring: Arc<Mutex<VecDeque<i16>>>, rate: u32, channels: usize, fmt: cpal::SampleFormat, cfg: &cpal::StreamConfig, dev: &cpal::Device) -> Result<cpal::Stream, String> {
    let err = |e: cpal::StreamError| eprintln!("[audio] altavoces: {e}");
    let mut player = Player {
        step: RATE as f64 / rate.max(1) as f64,
        acc: 0.0,
        cur: 0.0,
        channels: channels.max(1),
        ring,
    };
    let stream = match fmt {
        cpal::SampleFormat::F32 => dev.build_output_stream(
            cfg,
            move |out: &mut [f32], _: &cpal::OutputCallbackInfo| player.fill(out, |v| v),
            err,
            None,
        ),
        cpal::SampleFormat::I16 => dev.build_output_stream(
            cfg,
            move |out: &mut [i16], _: &cpal::OutputCallbackInfo| {
                player.fill(out, |v| (v.clamp(-1.0, 1.0) * 32767.0) as i16)
            },
            err,
            None,
        ),
        cpal::SampleFormat::U16 => dev.build_output_stream(
            cfg,
            move |out: &mut [u16], _: &cpal::OutputCallbackInfo| {
                player.fill(out, |v| ((v.clamp(-1.0, 1.0) * 32767.0) as i32 + 32768) as u16)
            },
            err,
            None,
        ),
        other => return Err(format!("formato de altavoces no soportado: {other:?}")),
    }
    .map_err(|e| format!("no se pudo abrir los altavoces: {e}"))?;
    stream.play().map_err(|e| format!("altavoces: {e}"))?;
    Ok(stream)
}

/// Abre los altavoces predeterminados y devuelve el destino de reproducción de la llamada.
pub fn start_speaker() -> Result<SpeakerSink, String> {
    let (tx, rx) = async_channel::bounded::<Vec<i16>>(64);
    let ring: Arc<Mutex<VecDeque<i16>>> = Arc::new(Mutex::new(VecDeque::with_capacity(RATE as usize)));
    let done = Arc::new(AtomicBool::new(false));
    let (ready, status) = mpsc::channel::<Result<(), String>>();

    // Hilo 1: lleva las tramas recibidas a la cola de reproducción (con un máximo de medio segundo).
    let fill = ring.clone();
    let fill_done = done.clone();
    std::thread::Builder::new()
        .name("wa-fill".into())
        .spawn(move || {
            while let Ok(frame) = rx.recv_blocking() {
                if let Ok(mut q) = fill.lock() {
                    q.extend(frame);
                    let max = (RATE / 2) as usize;
                    if q.len() > max {
                        let sobra = q.len() - max;
                        q.drain(..sobra);
                    }
                }
            }
            fill_done.store(true, Ordering::SeqCst);
        })
        .map_err(|e| e.to_string())?;

    // Hilo 2: dueño del flujo de salida hasta que la llamada termina.
    let play = ring.clone();
    let play_done = done.clone();
    std::thread::Builder::new()
        .name("wa-play".into())
        .spawn(move || {
            let host = cpal::default_host();
            let made = (|| {
                let dev = host.default_output_device().ok_or("No se encontraron altavoces")?;
                let sup = dev.default_output_config().map_err(|e| format!("altavoces: {e}"))?;
                let fmt = sup.sample_format();
                let rate = sup.sample_rate().0;
                let channels = sup.channels() as usize;
                let cfg: cpal::StreamConfig = sup.into();
                build_output(play, rate, channels, fmt, &cfg, &dev)
            })();
            let stream = match made {
                Ok(s) => {
                    let _ = ready.send(Ok(()));
                    s
                }
                Err(e) => {
                    let _ = ready.send(Err(e));
                    return;
                }
            };
            while !play_done.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(200));
            }
            drop(stream);
        })
        .map_err(|e| e.to_string())?;

    status.recv().map_err(|e| e.to_string())??;
    Ok(SpeakerSink(tx))
}
