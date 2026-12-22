// Video de las llamadas: cámara, codificador y decodificador (WebCodecs, que viene con Windows). Los cuadros comprimidos
// van y vienen de Rust con `video_enviar` y `video_recibir`; el recorrido completo está explicado en `src/video.rs`.
window.WVideo = (() => {
  'use strict';
  const { invoke } = window.__TAURI__.core;
  const CODEC = 'avc1.42E01F'; // H.264 básico, hasta 1280×720: lo que abre cualquier teléfono.
  const CLAVE_CADA = 30e6; // Aunque nadie lo pida, un cuadro completo cada 30 segundos (en microsegundos).

  // Calidades, de menor a mayor. Rust dice cuál toca según cómo esté la red. `alto` es el lado corto de la imagen.
  const NIVELES = [
    { alto: 180, fps: 12, bits: 140e3 },
    { alto: 270, fps: 15, bits: 280e3 },
    { alto: 360, fps: 20, bits: 600e3 },
    { alto: 540, fps: 20, bits: 1100e3 },
    { alto: 720, fps: 20, bits: 1800e3 },
  ];

  const config = ({ ancho, alto, fps, bits }, motor) => ({
    codec: CODEC, width: ancho, height: alto, framerate: fps, bitrate: bits, bitrateMode: 'constant',
    latencyMode: 'realtime', hardwareAcceleration: motor, avc: { format: 'annexb' },
  });

  // El codificador por programa se porta igual en todas las computadoras; el de la tarjeta de video queda de respaldo.
  let motores = null;
  async function disponible() {
    if (!motores) {
      const hay = [];
      if (window.VideoEncoder && window.VideoDecoder && window.MediaStreamTrackProcessor && navigator.mediaDevices) {
        const abre = await VideoDecoder.isConfigSupported({ codec: CODEC }).catch(() => ({}));
        for (const m of abre.supported ? ['prefer-software', 'no-preference'] : []) {
          const r = await VideoEncoder.isConfigSupported(config({ ...NIVELES[4], ancho: 1280 }, m)).catch(() => ({}));
          if (r.supported) hay.push(m);
        }
      }
      motores = hay;
    }
    return motores.length > 0;
  }

  // ---------- cámara ----------
  const elegida = () => localStorage.getItem('wa-camara') || '';
  const elegir = (id) => localStorage.setItem('wa-camara', id);
  const camaras = async () => (navigator.mediaDevices ? await navigator.mediaDevices.enumerateDevices() : []).filter((d) => d.kind === 'videoinput');

  const MOTIVOS = {
    NotAllowedError: 'Windows no deja usar la cámara. Actívala en Configuración de Windows, Privacidad y seguridad, Cámara.',
    NotFoundError: 'No se encontró ninguna cámara.',
    NotReadableError: 'No se pudo abrir la cámara. Puede que la esté usando otro programa.',
  };
  async function abrirCamara() {
    if (!(await disponible())) throw new Error('Esta computadora no puede comprimir video.');
    const pedir = (cual) => navigator.mediaDevices.getUserMedia({ video: { ...cual, width: { ideal: 1280 }, height: { ideal: 720 }, frameRate: { ideal: 30 } } });
    const id = elegida();
    try {
      if (!id) return await pedir();
      // Si la elegida ya no está conectada, se usa la predeterminada.
      return await pedir({ deviceId: { exact: id } }).catch((e) => { if (e.name === 'OverconstrainedError') return pedir(); throw e; });
    } catch (e) { throw new Error(MOTIVOS[e.name] || 'No se pudo abrir la cámara.'); }
  }

  // ---------- lo que se manda ----------
  const par = (x) => Math.max(2, Math.round(x / 2) * 2);

  // Comprime la cámara y se la pasa a Rust. `alTerminar` avisa si se detuvo sola, con el motivo si hay algo que decir.
  function enviar(camara, perfil, alTerminar) {
    const info = { ancho: 0, alto: 0, cuadros: 0 };
    let nivel = NIVELES[2], motor = 0, puesto = '', cod = null, parado = false;
    let clave = true, ultimaClave = 0, ultimo = 0, proximo = 0, reloj = null;
    let enCamino = 0, cola = Promise.resolve();

    const parar = () => {
      if (parado) return;
      parado = true;
      if (cod && cod.state !== 'closed') cod.close();
    };
    const terminar = (motivo) => { if (!parado) { parar(); alTerminar(motivo); } };

    // Uno nuevo en cada cambio de tamaño: si se reconfigura, manda también la descripción de la imagen anterior y el
    // teléfono puede tomar la que no es.
    const crear = (c) => {
      if (cod && cod.state !== 'closed') cod.close();
      const este = new VideoEncoder({
        output: salir,
        error: () => {
          if (este !== cod) return;
          puesto = '';
          motor += 1;
          if (motor === motores.length) terminar('No se pudo comprimir el video de la cámara.');
        },
      });
      cod = este;
      cod.configure(config(c, motores[motor]));
    };

    function salir(trozo) {
      const ts = trozo.timestamp, b = new Uint8Array(5 + trozo.byteLength);
      new DataView(b.buffer).setUint32(0, Math.round(ts * 0.09), true); // La hora, en el reloj de 90 kHz del video.
      b[4] = trozo.type === 'key' ? 1 : 0;
      trozo.copyTo(b.subarray(5));
      info.cuadros += 1;
      enCamino += 1;
      // De uno en uno, para que lleguen en orden.
      cola = cola.then(async () => {
        if (parado) return;
        const r = await invoke('video_enviar', b, { headers: { perfil } });
        nivel = NIVELES[r.nivel];
        // Lo que se pidió antes del último cuadro completo ya está atendido.
        if (r.clave && ts >= ultimaClave) clave = true;
      }).catch(() => terminar()).finally(() => { enCamino -= 1; });
    }

    // Algunas cámaras dan un formato que el codificador no abre; dibujado en un lienzo, sí.
    let lienzo = null;
    const dibujado = (cuadro, { ancho, alto }) => {
      if (!lienzo || lienzo.width !== ancho || lienzo.height !== alto) lienzo = new OffscreenCanvas(ancho, alto);
      lienzo.getContext('2d', { alpha: false }).drawImage(cuadro, 0, 0, ancho, alto);
      return lienzo;
    };

    function codificar(cuadro) {
      // La hora no vuelve atrás aunque se cambie de cámara a media llamada.
      if (reloj === null) reloj = performance.now() * 1000 - cuadro.timestamp;
      const ts = Math.max(ultimo + 1, Math.round(reloj + cuadro.timestamp)), paso = 1e6 / nivel.fps;
      // Se saltan los que sobran para la velocidad elegida y los que llegan con el codificador o el envío atrasados.
      if (ts < proximo - paso / 6 || (cod && cod.encodeQueueSize > 1) || enCamino > 3) return;
      proximo = Math.max(proximo, ts - paso) + paso;
      const w = cuadro.displayWidth, h = cuadro.displayHeight;
      const escala = Math.min(1, nivel.alto / Math.min(w, h), nivel.alto * Math.sqrt(16 / 9 / (w * h)));
      const c = { ancho: par(w * escala), alto: par(h * escala), fps: nivel.fps, bits: nivel.bits };
      if (JSON.stringify(c) !== puesto) {
        crear(c);
        puesto = JSON.stringify(c);
        clave = true;
        Object.assign(info, { ancho: c.ancho, alto: c.alto });
      }
      const completo = clave || ts - ultimaClave > CLAVE_CADA;
      if (completo) { clave = false; ultimaClave = ts; }
      ultimo = ts;
      const copia = new VideoFrame(cuadro.format ? cuadro : dibujado(cuadro, c), { timestamp: ts });
      cod.encode(copia, { keyFrame: completo });
      copia.close();
    }

    (async () => {
      const lector = new MediaStreamTrackProcessor({ track: camara.getVideoTracks()[0], maxBufferSize: 1 }).readable.getReader();
      try {
        while (!parado) {
          const { value, done } = await lector.read();
          if (done) { terminar('La cámara se desconectó.'); break; }
          try { if (!parado) codificar(value); } finally { value.close(); }
        }
      } catch (e) { terminar('No se pudo comprimir el video de la cámara.'); }
      lector.cancel().catch(() => {});
    })();
    return { parar, info };
  }

  // ---------- lo que llega ----------
  const hex = (b) => [...b].map((x) => x.toString(16).padStart(2, '0')).join('');

  // Dibuja en `lienzo` el video de la otra persona. `alPintar` se llama con cada cuadro dibujado.
  function recibir(perfil, lienzo, alPintar) {
    const dibujo = lienzo.getContext('2d', { alpha: false });
    const info = { ancho: 0, alto: 0, cuadros: 0 };
    let parado = false, dec = null, tipo = '', espera = true, fallos = 0, n = 0, girado = 0, pendiente = null;

    const pintar = () => {
      const c = pendiente;
      pendiente = null;
      if (!c) return;
      // El giro viaja en la hora del cuadro (ver `abrir`), para que cada imagen salga con el suyo.
      const giro = (c.timestamp + girado) % 4, w = c.displayWidth, h = c.displayHeight;
      [info.ancho, info.alto] = giro % 2 ? [h, w] : [w, h];
      if (lienzo.width !== info.ancho || lienzo.height !== info.alto) Object.assign(lienzo, { width: info.ancho, height: info.alto });
      dibujo.setTransform(1, 0, 0, 1, info.ancho / 2, info.alto / 2);
      dibujo.rotate((giro * Math.PI) / 2);
      dibujo.drawImage(c, -w / 2, -h / 2, w, h);
      c.close();
      info.cuadros += 1;
      alPintar();
    };

    const soltar = () => {
      if (dec && dec.state !== 'closed') dec.close();
      dec = null;
      espera = true;
    };
    // Con la imagen rota o atrasada no se puede seguir hasta el próximo cuadro completo.
    const pedir = () => {
      soltar();
      // Si nunca se puede abrir, no se insiste sin fin.
      if (fallos < 10) invoke('video_clave', { perfil }).catch(() => {}); else parado = true;
    };

    const crear = () => {
      soltar();
      const este = new VideoDecoder({
        output: (c) => {
          fallos = 0;
          if (parado || este !== dec) { c.close(); return; }
          // Solo interesa el más reciente: si la ventana no alcanza a dibujar, los demás se sueltan.
          if (pendiente) pendiente.close(); else requestAnimationFrame(pintar);
          pendiente = c;
        },
        error: () => { if (!parado && este === dec) { fallos += 1; pedir(); } },
      });
      dec = este;
      dec.configure({ codec: 'avc1.' + tipo, optimizeForLatency: true, hardwareAcceleration: fallos ? 'prefer-software' : 'no-preference' });
    };

    function abrir(completo, giro, suTipo, datos) {
      if (completo && (!dec || dec.state === 'closed' || suTipo !== tipo)) { tipo = suTipo; crear(); }
      if (espera && !completo) return;
      espera = false;
      if (dec.decodeQueueSize > 30) { pedir(); return; }
      dec.decode(new EncodedVideoChunk({ type: completo ? 'key' : 'delta', timestamp: n * 40000 + giro, data: datos }));
      n += 1;
    }

    (async () => {
      while (!parado) {
        let b;
        try { b = await invoke('video_recibir', { perfil }); } catch (e) { return; } // Terminó la llamada.
        const v = new DataView(b);
        // Cada cuadro trae antes su tamaño, si es completo, el giro y el tipo de H.264.
        for (let i = 0; i < b.byteLength && !parado;) {
          const largo = v.getUint32(i, true), datos = new Uint8Array(b, i + 9, largo);
          try { abrir(v.getUint8(i + 4) === 1, v.getUint8(i + 5), hex(new Uint8Array(b, i + 6, 3)), datos); } catch (e) { fallos += 1; pedir(); }
          i += 9 + largo;
        }
      }
    })();
    return {
      info,
      girar: () => { girado = (girado + 1) % 4; },
      parar: () => {
        parado = true;
        soltar();
        if (pendiente) pendiente.close();
        pendiente = null;
      },
    };
  }

  return { disponible, camaras, elegida, elegir, abrirCamara, enviar, recibir };
})();
