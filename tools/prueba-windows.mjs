// Prueba en Windows el instalador recién compilado: lo instala, abre Wchat con una cámara simulada, comprueba que la
// imagen haga el mismo recorrido que en una videollamada (cámara, codificador, Rust, decodificador, pantalla) y lo
// desinstala. No vincula ninguna cuenta. La corre GitHub Actions; a mano, solo en un equipo sin Wchat:
//   node tools/prueba-windows.mjs Wchat_1.1.0_x64-setup.exe [captura.png]
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [instalador, captura] = process.argv.slice(2);
const version = /^version = "(.+)"/m.exec(readFileSync('Cargo.toml', 'utf8'))[1];
const carpeta = join(process.env.LOCALAPPDATA, 'Wchat'), programa = join(carpeta, 'Wchat.exe');
if (existsSync(programa)) throw new Error('Ya hay un Wchat instalado y esta prueba lo desinstalaría.');

const espera = (ms) => new Promise((r) => setTimeout(r, ms));
const hasta = async (que, segundos, f) => {
  for (const fin = Date.now() + segundos * 1000; Date.now() < fin; await espera(300)) {
    const v = await f();
    if (v) return v;
  }
  throw new Error('No pasó a tiempo: ' + que);
};
const comprobar = (bien, que) => {
  console.log(`${bien ? '✓' : '✗'} ${que}`);
  if (!bien) process.exitCode = 1;
};

execFileSync(instalador, ['/S']);
comprobar(existsSync(programa), 'Se instala');

const ajustes = '--remote-debugging-port=9222 --use-fake-device-for-media-stream';
// En GitHub los programas corren como administrador, y entonces WebView2 solo acepta estos ajustes si están en el
// registro de todo el equipo.
if (process.env.GITHUB_ACTIONS) execFileSync('reg', ['add', 'HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments', '/v', 'Wchat.exe', '/d', ajustes, '/f']);
const app = spawn(programa, { stdio: 'ignore', env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: ajustes } });
try {
  const paginas = () => fetch('http://127.0.0.1:9222/json').then((r) => r.json(), () => []);
  const { webSocketDebuggerUrl } = await hasta('abrir la ventana', 60, async () => (await paginas()).find((p) => p.url.startsWith('http://tauri.localhost')));
  const ws = new WebSocket(webSocketDebuggerUrl), respuestas = new Map(), avisos = [];
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.method === 'Runtime.consoleAPICalled' && /error|warning/.test(m.params.type)) avisos.push(m.params.args.map((a) => a.value ?? a.description).join(' '));
    if (m.method === 'Runtime.exceptionThrown') avisos.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    respuestas.get(m.id)?.(m);
  };
  await new Promise((r) => { ws.onopen = r; });
  let n = 0;
  const orden = (method, params = {}) => new Promise((r) => { respuestas.set(++n, r); ws.send(JSON.stringify({ id: n, method, params })); }).then((m) => m.result);
  // Corre una función dentro de la ventana y devuelve su resultado.
  const dentro = async (f) => {
    const { result, exceptionDetails: e } = await orden('Runtime.evaluate', { expression: `(${f})()`, awaitPromise: true, returnByValue: true });
    if (e) throw new Error(e.exception?.description ?? e.text);
    return result.value;
  };
  await orden('Runtime.enable');
  await hasta('la pantalla para vincular', 60, () => dentro(() => !!window.WVideo && !document.querySelector('#link').hidden));
  comprobar(await dentro(() => window.__TAURI__.core.invoke('actualizacion_estado').then((e) => e.actual)) === version, `Abre y es la versión ${version}`);

  const codec = await dentro(async () => {
    const puede = {};
    for (const m of ['prefer-software', 'prefer-hardware', 'no-preference']) puede[m] = (await VideoEncoder.isConfigSupported({ codec: 'avc1.42E01F', width: 1280, height: 720, bitrate: 1.8e6, framerate: 20, bitrateMode: 'constant', latencyMode: 'realtime', hardwareAcceleration: m, avc: { format: 'annexb' } })).supported;
    return { ...puede, disponible: await WVideo.disponible() };
  });
  comprobar(codec.disponible, `Puede comprimir y abrir video ${JSON.stringify(codec)}`);

  const v = await dentro(async () => {
    const { invoke } = window.__TAURI__.core, camara = await WVideo.abrirCamara(), lienzo = document.createElement('canvas');
    let motivo = '';
    await invoke('video_prueba', { activa: true });
    const ida = WVideo.enviar(camara, '', (m) => { motivo = m || 'se detuvo'; }), vuelta = WVideo.recibir('', lienzo, () => {});
    await new Promise((r) => setTimeout(r, 8000));
    const [rojo, verde, azul] = lienzo.getContext('2d').getImageData(lienzo.width >> 1, lienzo.height >> 1, 1, 1).data;
    ida.parar();
    vuelta.parar();
    camara.getTracks().forEach((t) => t.stop());
    await invoke('video_prueba', { activa: false });
    return { ida: ida.info, vuelta: vuelta.info, color: [rojo, verde, azul], motivo };
  });
  comprobar(!v.motivo && v.ida.cuadros > 80, `La cámara se comprime y llega a Rust ${JSON.stringify(v)}`);
  // La cámara simulada es verde. Sin tarjeta de video se dibuja más despacio de lo que llega.
  comprobar(v.vuelta.cuadros > 20 && v.vuelta.ancho >= 320 && v.color[1] > v.color[0] + 40 && v.color[1] > v.color[2] + 40, 'La imagen vuelve completa y con sus colores');

  await dentro(() => { for (const b of ['#link-skip', '[data-view=settings]', '#cam-probar']) document.querySelector(b).click(); });
  const texto = await hasta('«Probar cámara»', 20, () => dentro(() => (/por segundo/.test(document.querySelector('#cam-estado').textContent) ? document.querySelector('#cam-estado').textContent : '')));
  comprobar(true, `Configuración: «${texto}»`);
  // Nunca con el código para vincular a la vista.
  if (captura && await dentro(() => { document.querySelector('#cam-probar').scrollIntoView({ block: 'center' }); return document.querySelector('#link').hidden; })) {
    writeFileSync(captura, Buffer.from((await orden('Page.captureScreenshot')).data, 'base64'));
  }

  execFileSync('powershell', ['-NoProfile', '-Command', '(Get-Process Wchat).CloseMainWindow()']);
  await hasta('la cámara se apaga al cerrar la ventana', 15, () => dentro(() => document.querySelector('#cam-lienzo').hidden));
  comprobar(app.exitCode === null, 'Al cerrar la ventana la cámara se apaga y Wchat sigue junto al reloj');
  comprobar(!avisos.length, `Sin errores en la ventana ${avisos.join('\n')}`);

  dentro(() => { window.__TAURI__.core.invoke('salir_app'); });
  await hasta('salir', 15, () => app.exitCode !== null);
  comprobar(app.exitCode === 0, 'Sale');
} catch (e) {
  console.log(app.exitCode === null ? 'Wchat seguía abierto.' : `Wchat terminó con el código ${app.exitCode}.`);
  const bitacora = join(process.env.APPDATA, 'mx.com.prismn.wchat', 'bitacora.log');
  if (existsSync(bitacora)) console.log(readFileSync(bitacora, 'utf8'));
  throw e;
} finally {
  app.kill();
}

execFileSync(join(carpeta, 'uninstall.exe'), ['/S']);
await hasta('desinstalar', 60, () => !existsSync(programa));
comprobar(true, 'Se desinstala');
process.exit();
