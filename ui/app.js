// Wchat: lógica de la interfaz. Sin frameworks. Los textos de otros
// usuarios se insertan siempre como texto (textContent), nunca como HTML.
(() => {
  'use strict';
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const PAGE = 20;
  const $ = (s) => document.querySelector(s);

  // Íconos propios (trazos simples), no son logotipos ni íconos oficiales.
  const P = {
    chats: '<path d="M4 5.5h16v10.5H9.2L5 19.5V16H4z"/>',
    status: '<circle cx="12" cy="12" r="8.5" stroke-dasharray="3.2 3"/><circle cx="12" cy="12" r="2.2"/>',
    channels: '<path d="M4 10v4h3l7 4V6L7 10z"/><path d="M17.5 9.2a4.2 4.2 0 0 1 0 5.6"/>',
    calls: '<path d="M5.2 3.8h3.6l1.9 4.9-2.3 1.6a11.4 11.4 0 0 0 5.3 5.3l1.6-2.3 4.9 1.9v3.6a2 2 0 0 1-2.1 2A16.9 16.9 0 0 1 3.2 5.9a2 2 0 0 1 2-2.1z"/>',
    settings: '<circle cx="12" cy="12" r="3"/><path d="M12 2.8v3M12 18.2v3M2.8 12h3M18.2 12h3M5.5 5.5l2.1 2.1M16.4 16.4l2.1 2.1M5.5 18.5l2.1-2.1M16.4 7.6l2.1-2.1"/>',
    newchat: '<path d="M4 5.5h16v10.5H9.2L5 19.5V16H4z"/><path d="M12 8v5.5M9.25 10.75h5.5"/>',
    menu: '<circle cx="12" cy="5" r="1.6" fill="currentColor"/><circle cx="12" cy="12" r="1.6" fill="currentColor"/><circle cx="12" cy="19" r="1.6" fill="currentColor"/>',
    search: '<circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4.6-4.6"/>',
    video: '<rect x="3" y="7" width="12.5" height="10" rx="2.2"/><path d="M15.5 11.2l5.2-3v7.6l-5.2-3"/>',
    videoOff: '<rect x="3" y="7" width="12.5" height="10" rx="2.2"/><path d="M15.5 11.2l5.2-3v7.6l-5.2-3"/><path d="M3.5 3.5l17 17"/>',
    cambiar: '<path d="M4 8.5h11.5M12.5 5.5l3 3-3 3M20 15.5H8.5M11.5 12.5l-3 3 3 3"/>',
    girar: '<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3"/><path d="M19.5 3.5v4.2h-4.2"/>',
    voice: '<path d="M5.2 3.8h3.6l1.9 4.9-2.3 1.6a11.4 11.4 0 0 0 5.3 5.3l1.6-2.3 4.9 1.9v3.6a2 2 0 0 1-2.1 2A16.9 16.9 0 0 1 3.2 5.9a2 2 0 0 1 2-2.1z"/>',
    emoji: '<circle cx="12" cy="12" r="9"/><path d="M8.4 14.2a4.4 4.4 0 0 0 7.2 0"/><circle cx="9" cy="10" r="1" fill="currentColor"/><circle cx="15" cy="10" r="1" fill="currentColor"/>',
    attach: '<path d="M8.5 12.6l6.6-6.6a3.6 3.6 0 0 1 5.1 5.1l-8.2 8.2a5.2 5.2 0 0 1-7.4-7.4l8.6-8.6"/>',
    mic: '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21"/>',
    micOff: '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21"/><path d="M3.5 3.5l17 17"/>',
    send: '<path d="M4 12l16-8-5.5 16-2.8-6.2z"/>',
    back: '<path d="M15 5l-7 7 7 7"/>',
    unmute: '<path d="M4 9.5h3.6L12 5.5v13l-4.4-4H4z"/><path d="M16 9a4.2 4.2 0 0 1 0 6M18.8 6.5a8 8 0 0 1 0 11"/>',
    hang: '<path d="M3.5 14.5c4.6-4.6 12.4-4.6 17 0l-2.4 2.9-3.5-1.3v-2.1c-2-.6-4.2-.6-6.2 0v2.1l-3.5 1.3z"/>',
    accept: '<path d="M5.2 3.8h3.6l1.9 4.9-2.3 1.6a11.4 11.4 0 0 0 5.3 5.3l1.6-2.3 4.9 1.9v3.6a2 2 0 0 1-2.1 2A16.9 16.9 0 0 1 3.2 5.9a2 2 0 0 1 2-2.1z"/>',
    check: '<path d="M4.5 12.5l4.6 4.6L19.5 7"/>',
    checks: '<path d="M1.8 12.6l4.4 4.4L15.5 7.6"/><path d="M8.4 16.2L9.6 17.3 19.5 7.4"/>',
    lock: '<rect x="5" y="11" width="14" height="10" rx="2.2"/><path d="M8.2 11V8.2a3.8 3.8 0 0 1 7.6 0V11"/>',
    user: '<circle cx="12" cy="9" r="3.6"/><path d="M5 20c1.2-3.4 3.9-5 7-5s5.8 1.6 7 5"/>',
    group: '<circle cx="9" cy="9" r="3.2"/><circle cx="16.5" cy="10" r="2.6"/><path d="M3.5 19c1-2.9 3-4.5 5.5-4.5s4.5 1.6 5.5 4.5M14.5 14.8c2.4-.3 4.3.9 5.2 3.4"/>',
    close: '<path d="M6 6l12 12M18 6L6 18"/>',
    sticker: '<path d="M20 12.5V7a3 3 0 0 0-3-3H7a3 3 0 0 0-3 3v10a3 3 0 0 0 3 3h5.5"/><path d="M20 12.5L12.5 20"/><path d="M20 12.5h-4.5a3 3 0 0 0-3 3V20"/><path d="M9 9.5v.5M15 9.5v.5"/><path d="M8.8 14c.9.8 2 1.2 3.2 1.2"/>',
    star: '<path d="M12 3.8l2.5 5.2 5.7.8-4.1 4 1 5.7L12 16.7 6.9 19.5l1-5.7-4.1-4 5.7-.8z"/>',
    bellOff: '<path d="M6 9a6 6 0 0 1 12 0c0 5 2 6 2 6H4s2-1 2-6z"/><path d="M10 19a2 2 0 0 0 4 0"/><path d="M3.5 3.5l17 17"/>',
    chev: '<path d="M9 6l6 6-6 6"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    zoomIn: '<circle cx="10.5" cy="10.5" r="6.5"/><path d="M20 20l-4.9-4.9M7.7 10.5h5.6M10.5 7.7v5.6"/>',
    zoomOut: '<circle cx="10.5" cy="10.5" r="6.5"/><path d="M20 20l-4.9-4.9M7.7 10.5h5.6"/>',
    media: '<rect x="3.5" y="4.5" width="17" height="15" rx="2.5"/><circle cx="9" cy="10" r="1.8"/><path d="M4 17l5-4.5 3.5 3 3-2.5 4.5 4"/>',
    phoneIn: '<path d="M5.2 3.8h3.6l1.9 4.9-2.3 1.6a11.4 11.4 0 0 0 5.3 5.3l1.6-2.3 4.9 1.9v3.6a2 2 0 0 1-2.1 2A16.9 16.9 0 0 1 3.2 5.9a2 2 0 0 1 2-2.1z"/><path d="M15 3.5v4.5M15 3.5h4.5M15 3.5l4.6 4.6"/>',
    phoneOut: '<path d="M5.2 3.8h3.6l1.9 4.9-2.3 1.6a11.4 11.4 0 0 0 5.3 5.3l1.6-2.3 4.9 1.9v3.6a2 2 0 0 1-2.1 2A16.9 16.9 0 0 1 3.2 5.9a2 2 0 0 1 2-2.1z"/><path d="M19.5 8V3.5M19.5 3.5h-4.5M19.5 3.5l-4.6 4.6"/>',
    phoneMiss: '<path d="M5.2 3.8h3.6l1.9 4.9-2.3 1.6a11.4 11.4 0 0 0 5.3 5.3l1.6-2.3 4.9 1.9v3.6a2 2 0 0 1-2.1 2A16.9 16.9 0 0 1 3.2 5.9a2 2 0 0 1 2-2.1z"/><path d="M15 4l6 6M21 4l-6 6"/>',
    play: '<path d="M8 5.2v13.6L19 12z" fill="currentColor" stroke="none"/>',
    pause: '<rect x="6.8" y="5.2" width="3.6" height="13.6" rx="1" fill="currentColor" stroke="none"/><rect x="13.6" y="5.2" width="3.6" height="13.6" rx="1" fill="currentColor" stroke="none"/>',
    download: '<path d="M12 4v11M7.5 10.5L12 15l4.5-4.5M5 19.5h14"/>',
    open: '<path d="M14 5h5v5M19 5l-8 8M18 14v4a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 4 18V7.5A1.5 1.5 0 0 1 5.5 6H10"/>',
    music: '<path d="M9 17.5V6l10-2v11.5"/><circle cx="6.5" cy="17.5" r="2.5"/><circle cx="16.5" cy="15.5" r="2.5"/>',
    pin: '<path d="M12 21s-6.5-5.6-6.5-11a6.5 6.5 0 0 1 13 0c0 5.4-6.5 11-6.5 11z"/><circle cx="12" cy="10" r="2.4"/>',
    chincheta: '<path d="M9 3.5h6l-1 5.5 3.5 3.5h-11L10 9z"/><path d="M12 12.5V20"/>',
    archivo: '<rect x="3.5" y="4.5" width="17" height="4.5" rx="1"/><path d="M5 9v9.5a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9M10 13h4"/>',
    verificado: '<path d="M12 2.8l2.2 1.6 2.7-.2.9 2.6 2.3 1.5-.7 2.6.7 2.6-2.3 1.5-.9 2.6-2.7-.2L12 21.2l-2.2-1.6-2.7.2-.9-2.6-2.3-1.5.7-2.6-.7-2.6 2.3-1.5.9-2.6 2.7.2z" fill="currentColor" stroke="none"/><path d="M8.6 12.2l2.3 2.3 4.5-4.6" stroke="#fff" stroke-width="2"/>',
    encuesta: '<path d="M5 20V11M12 20V5M19 20v-6"/>',
    salir: '<path d="M10 5H6a1.5 1.5 0 0 0-1.5 1.5v11A1.5 1.5 0 0 0 6 19h4M14 8l4 4-4 4M18 12H9"/>',
    ojo: '<path d="M2.5 12s3.5-6.5 9.5-6.5 9.5 6.5 9.5 6.5-3.5 6.5-9.5 6.5S2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.8"/>',
    paleta: '<path d="M12 3.5a8.5 8.5 0 1 0 0 17c1.2 0 1.8-.8 1.8-1.7 0-1.2-1-1.6-1-2.6 0-.9.7-1.6 1.7-1.6h2a4 4 0 0 0 4-4c0-4-3.8-7.1-8.5-7.1z"/><circle cx="7.6" cy="11" r="1.1" fill="currentColor"/><circle cx="10.4" cy="7.4" r="1.1" fill="currentColor"/><circle cx="14.6" cy="7.6" r="1.1" fill="currentColor"/>',
    estados: '<circle cx="12" cy="12" r="8.5" stroke-dasharray="4.2 2.2"/><circle cx="12" cy="12" r="4.2"/>',
    link: '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>',
    doc: '<path d="M7 3.5h7l4.5 4.5V20a1 1 0 0 1-1 1h-10.5a1 1 0 0 1-1-1V4.5a1 1 0 0 1 1-1z"/><path d="M14 3.5V8h4.5M9 12.5h6M9 16h6"/>',
    up: '<path d="M6 15l6-6 6 6"/>',
    down: '<path d="M6 9l6 6 6-6"/>',
    forward: '<path d="M14 5l6 6-6 6"/><path d="M20 11H10a6 6 0 0 0-6 6v1"/>',
    reply: '<path d="M10 5l-6 6 6 6"/><path d="M4 11h10a6 6 0 0 1 6 6v1"/>',
    trash: '<path d="M4.5 7h15M9.5 7V4.5h5V7M6.5 7l1 12.5h9L17.5 7"/>',
    folder: '<path d="M3.5 7a1.5 1.5 0 0 1 1.5-1.5h4l2 2h8a1.5 1.5 0 0 1 1.5 1.5v8.5A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5z"/>',
    actualizar: '<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3"/><path d="M19.5 4.5v4h-4"/><path d="M12 8.5v4l2.5 1.5"/>',
    rayo: '<path d="M13.2 2.8L5.5 13.4h5.7l-1 7.8 8.3-11h-5.9z"/>',
    lapiz: '<path d="M4.5 19.5l1-4.2L15.8 5a2 2 0 0 1 2.8 0l.4.4a2 2 0 0 1 0 2.8L8.7 18.5z"/><path d="M13.8 7l3.2 3.2"/>',
    lista: '<circle cx="5.5" cy="7" r="1.2" fill="currentColor"/><circle cx="5.5" cy="12" r="1.2" fill="currentColor"/><circle cx="5.5" cy="17" r="1.2" fill="currentColor"/><path d="M9.5 7h10M9.5 12h10M9.5 17h10"/>',
    listaNum: '<path d="M10 7h9.5M10 12h9.5M10 17h9.5"/><path d="M4.3 5.4l1.4-.7v4.6M3.9 14.3a1.3 1.3 0 0 1 2.5.5c0 1-2.5 1.8-2.5 2.6h2.7" stroke-width="1.35"/>',
    cita: '<path d="M5 6v12" stroke-width="2.4"/><path d="M9.5 8.5h10M9.5 12h10M9.5 15.5h7"/>',
  };
  const ico = (name, cls = '') =>
    `<svg class="${cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${P[name]}</svg>`;

  const S = {
    screen: 'starting',
    view: 'chats',
    filter: 'all',
    chats: [],
    unread: {},
    current: null,
    msgs: [],
    oldest: null,
    atStart: false,
    // Mensajes anteriores pedidos al teléfono, por perfil|chat: { estado, pendientes, timer, llegaron, ultimo }.
    hist: {},
    // Lo que se quedó a medio escribir en cada chat, por perfil|chat: { texto, elegidas }.
    borradores: (() => { try { return JSON.parse(localStorage.getItem('wa-borradores')) || {}; } catch (e) { return {}; } })(),
    // Pestaña del selector: emoji, gif o stickers.
    epModo: localStorage.getItem('wa-ep-modo') || 'emoji',
    // Mensaje al que se le elige una reacción en el selector de emojis completo.
    reaccionPara: null,
    loading: false,
    connected: false,
    call: { phase: 'idle' },
    callTimer: null,
    callSince: 0,
    incoming: null,
    searchTimer: null,
    confirmLogout: false,
    settings: null,
    prefs: { names: {}, pushNames: {}, lidPn: {}, muted: [], starred: [], labels: [], chatLabels: {} },
    avatars: {},
    avStatus: {},
    avIntentos: {},
    fotoCuenta: {},
    pnLid: null,
    pegado: true,
    archivos: [],
    archivosTab: 'media',
    audioActual: null,
    // Mensajes rápidos guardados en este equipo: [{ id, atajo, texto }].
    rapidos: (() => { try { const v = JSON.parse(localStorage.getItem('wa-rapidos') || '[]'); return Array.isArray(v) ? v.filter((r) => r && typeof r.texto === 'string' && r.texto.trim()) : []; } catch (e) { return []; } })(),
    // Respuestas rápidas de cada cuenta de empresa (vienen del teléfono), por perfil.
    cuentas: {},
    // Forma de onda calculada de notas de voz que no la traen.
    ondas: {},
    est: { mensajes: [], vistos: new Set(), vistosPor: {}, grupos: [] },
    canales: [],
    visor: null,
    infoPedida: {},
    verTodosIntegrantes: false,
    yo: {},
    presencia: {},
    escribiendo: {},
    escribiendoYo: null,
    respondiendo: null,
    verArchivados: false,
    infoExtra: {},
    msgById: {},
    infoOpen: false,
    ctx: null,
    perfil: null,
    perfiles: [],
    dlgPerfil: null,
    confirmDelete: false,
  };
  // Cada orden al servidor va dirigida a la cuenta que se está viendo.
  const api = (cmd, args = {}) => invoke(cmd, Object.assign({ perfil: S.perfil }, args));

  // ---------- temas y colores ----------
  // `fondo` es el fondo que trae el tema (ver FONDOS); si no hay, el color `wall` con o sin dibujos.
  const THEMES = [
    { id: 'clasico', name: 'Clásico', accent: '#00a884', accent2: '#008069', bubble: '#d9fdd3', wall: '#efeae2', dark: false, blobs: ['#e3e9ee', '#eceff2', '#e6e4ee'], panel: '#eef1f3' },
    { id: 'azul', name: 'Azul', accent: '#1d8cf8', accent2: '#1565c0', bubble: '#d4e8ff', wall: '#e7eef7', dark: false, blobs: ['#a9d4ff', '#c3e0ff', '#e4d7ff'], panel: '#e6f0fb' },
    { id: 'cielo', name: 'Cielo', accent: '#0ea5e9', accent2: '#0369a1', bubble: '#d3f0fd', wall: '#e8f4fa', dark: false, blobs: ['#a5e3fb', '#cdeffd', '#d6e4ff'], panel: '#e5f3fa', fondo: 'f:733' },
    { id: 'turquesa', name: 'Turquesa', accent: '#0d9488', accent2: '#0f766e', bubble: '#cdf5ef', wall: '#e6f4f2', dark: false, blobs: ['#a3ebe1', '#c8f3ee', '#c5e6ff'], panel: '#e3f4f1' },
    { id: 'esmeralda', name: 'Esmeralda', accent: '#10b981', accent2: '#047857', bubble: '#d1fae5', wall: '#ecf7f1', dark: false, blobs: ['#b5f2da', '#c6f7e2', '#b8e6ff'], panel: '#e6f7f0' },
    { id: 'lima', name: 'Lima', accent: '#65a30d', accent2: '#3f6212', bubble: '#e6f7c7', wall: '#f2f6e6', dark: false, blobs: ['#d5f09a', '#e8f7c1', '#fdf1b0'], panel: '#f0f6e2' },
    { id: 'violeta', name: 'Violeta', accent: '#8b5cf6', accent2: '#6d3fd1', bubble: '#e9dfff', wall: '#eee9f7', dark: false, blobs: ['#d9c7ff', '#b9d4ff', '#ffd3f1'], panel: '#efe9fb' },
    { id: 'lavanda', name: 'Lavanda', accent: '#7c83fd', accent2: '#4c51bf', bubble: '#e3e5ff', wall: '#eeeffa', dark: false, blobs: ['#cdd0ff', '#e2d8ff', '#d3e8ff'], panel: '#ebecfb' },
    { id: 'rosa', name: 'Rosa', accent: '#ec4899', accent2: '#be185d', bubble: '#ffe0ef', wall: '#f8eaf2', dark: false, blobs: ['#ffc2e0', '#ffd9c2', '#e5c7ff'], panel: '#fbe9f2' },
    { id: 'cerezo', name: 'Cerezo', accent: '#e0517f', accent2: '#a21f4c', bubble: '#ffe3ea', wall: '#fbeff2', dark: false, blobs: ['#ffc9d6', '#ffe1e8', '#d9ecff'], panel: '#fcecf0', fondo: 'f:106' },
    { id: 'coral', name: 'Coral', accent: '#f0614f', accent2: '#b93424', bubble: '#ffe2db', wall: '#faeeea', dark: false, blobs: ['#ffc7bb', '#ffe0c9', '#ffd0dd'], panel: '#fcebe7' },
    { id: 'naranja', name: 'Naranja', accent: '#f97316', accent2: '#c2410c', bubble: '#ffe6d4', wall: '#f7efe6', dark: false, blobs: ['#ffd2a8', '#ffe7b3', '#ffc6b0'], panel: '#fcefe5' },
    { id: 'miel', name: 'Miel', accent: '#eab308', accent2: '#854d0e', bubble: '#fdf0b8', wall: '#faf5e4', dark: false, blobs: ['#fde68a', '#fff1b8', '#ffddb0'], panel: '#fbf5e0' },
    { id: 'arena', name: 'Arena', accent: '#b0793a', accent2: '#7c4f1d', bubble: '#f5e6cf', wall: '#f5eee3', dark: false, blobs: ['#ecd3ae', '#f5e6cf', '#e3d9d0'], panel: '#f5eee4', fondo: 'f:796' },
    { id: 'grafito', name: 'Grafito', accent: '#64748b', accent2: '#334155', bubble: '#e2e8f0', wall: '#eef1f4', dark: false, blobs: ['#cfd8e3', '#dfe6ee', '#e9edf3'], panel: '#eaedf1' },
    { id: 'oscuro', name: 'Oscuro', accent: '#00a884', accent2: '#00a884', bubble: '#005c4b', wall: '#0b141a', dark: true, blobs: ['#0d3b33', '#1b2a4a', '#2a1b3d'], panel: '#111b21' },
    { id: 'negro', name: 'Negro puro', accent: '#22c55e', accent2: '#22c55e', bubble: '#14532d', entrada: '#1c1c1e', wall: '#000000', dark: true, blobs: ['#06150c', '#0a0a0a', '#0b0f14'], panel: '#050505' },
    { id: 'medianoche', name: 'Medianoche', accent: '#6366f1', accent2: '#4f46e5', bubble: '#312e81', wall: '#0f1020', dark: true, blobs: ['#1e1b4b', '#172554', '#2e1065'], panel: '#141a33' },
    { id: 'oceano', name: 'Océano', accent: '#22a7d8', accent2: '#0e7490', bubble: '#0c4a6e', entrada: '#16303f', wall: '#07202e', dark: true, blobs: ['#083344', '#0c4a6e', '#134e4a'], panel: '#0a2230', fondo: 'f:848' },
    { id: 'bosque', name: 'Bosque', accent: '#4ade80', accent2: '#15803d', bubble: '#1f4d34', entrada: '#1d2c24', wall: '#0c1a12', dark: true, blobs: ['#14532d', '#1a3a2a', '#3f3a12'], panel: '#0f1f17' },
    { id: 'aurora', name: 'Aurora', accent: '#2dd4a7', accent2: '#0f766e', bubble: '#0f4d43', entrada: '#1a2b30', wall: '#071a16', dark: true, blobs: ['#064e3b', '#134e4a', '#312e81'], panel: '#0b1f1c', fondo: 'f:1022' },
    { id: 'uva', name: 'Uva', accent: '#c084fc', accent2: '#7e22ce', bubble: '#4c1d7a', entrada: '#2b2138', wall: '#150d20', dark: true, blobs: ['#3b0764', '#4a1d6e', '#1e1b4b'], panel: '#1a1126' },
    { id: 'vino', name: 'Vino', accent: '#fb7185', accent2: '#be123c', bubble: '#6b1a33', entrada: '#33212a', wall: '#1c0d13', dark: true, blobs: ['#4c0519', '#500724', '#3b0764'], panel: '#22121a' },
    { id: 'atardecer', name: 'Atardecer', accent: '#f472b6', accent2: '#be185d', bubble: '#6d2458', entrada: '#30213a', wall: '#1d1026', dark: true, blobs: ['#500724', '#4a1d6e', '#7c2d12'], panel: '#22152c', fondo: 'f:888' },
    { id: 'cafe', name: 'Café', accent: '#d9a066', accent2: '#92581f', bubble: '#5a3a1e', entrada: '#31271f', wall: '#1a130d', dark: true, blobs: ['#422006', '#3b2a1a', '#451a03'], panel: '#201812' },
    { id: 'carbon', name: 'Carbón', accent: '#94a3b8', accent2: '#475569', bubble: '#3b4655', entrada: '#25292f', wall: '#121417', dark: true, blobs: ['#1f2937', '#22262c', '#2a2f37'], panel: '#17191d' },
  ];
  const WALLS = [
    { id: 'clasico', name: 'Clásico', c: '#efeae2' },
    { id: 'blanco', name: 'Blanco', c: '#fbfbfb' },
    { id: 'gris', name: 'Gris', c: '#ececec' },
    { id: 'azulado', name: 'Azulado', c: '#e6eff7' },
    { id: 'menta', name: 'Menta', c: '#e6f5ee' },
    { id: 'lila', name: 'Lila', c: '#efe9f7' },
    { id: 'durazno', name: 'Durazno', c: '#fbeadf' },
    { id: 'vainilla', name: 'Vainilla', c: '#faf4dc' },
    { id: 'pizarra', name: 'Pizarra', c: '#2b3640' },
    { id: 'verde-oscuro', name: 'Verde oscuro', c: '#12241d' },
    { id: 'noche', name: 'Noche', c: '#0b141a' },
    { id: 'negro', name: 'Negro', c: '#000000' },
  ];
  // Fotos de Unsplash (uso libre; autores en fondos/CREDITOS.txt), guardadas con el programa: no se descarga nada.
  const FOTOS = [
    { n: 213, name: 'Mar al amanecer' }, { n: 733, name: 'Sobre las nubes' }, { n: 1056, name: 'Cielo' }, { n: 813, name: 'Bruma azul' },
    { n: 853, name: 'Mar en calma' }, { n: 989, name: 'Bosque con niebla' }, { n: 730, name: 'Pinos nevados' }, { n: 796, name: 'Arena' },
    { n: 106, name: 'Flores' }, { n: 287, name: 'Colinas' }, { n: 634, name: 'Pinos' }, { n: 666, name: 'Bambú' },
    { n: 851, name: 'Costa' }, { n: 846, name: 'Ola' }, { n: 924, name: 'Otoño' }, { n: 525, name: 'Duna' },
    { n: 830, name: 'Montañas azules' }, { n: 848, name: 'Fondo del mar' }, { n: 867, name: 'Muelle' }, { n: 888, name: 'Nube violeta' },
    { n: 1022, name: 'Aurora boreal' }, { n: 967, name: 'Desde el espacio' }, { n: 683, name: 'Estrellas' }, { n: 769, name: 'Anochecer' },
  ];
  const DEGRADADOS = [
    { id: 'brisa', name: 'Brisa', c: ['#dff3f7', '#c3dbf5'] }, { id: 'durazno', name: 'Durazno', c: ['#ffe9d6', '#ffc9c9'] },
    { id: 'algodon', name: 'Algodón', c: ['#fbd3ea', '#c9d8ff'] }, { id: 'pradera', name: 'Pradera', c: ['#e9f8cf', '#a9e3c9'] },
    { id: 'atardecer', name: 'Atardecer', c: ['#f7b48c', '#c86f95', '#5c5a9c'] }, { id: 'laguna', name: 'Laguna', c: ['#0f5e63', '#123a5a'] },
    { id: 'ciruela', name: 'Ciruela', c: ['#4b1d57', '#1d1640'] }, { id: 'carbon', name: 'Carbón', c: ['#2a2f36', '#0e1013'] },
  ];
  const DEFAULTS = { theme: 'clasico', accent: null, bubble: null, bubbleIn: null, wall: null, fondo: null, velo: 30, dibujos: true, glassAlpha: 70, blur: 28, modo: null, notify: true };
  const hexToRgb = (h) => { const n = parseInt(h.slice(1), 16); return [(n >> 16) & 255, (n >> 8) & 255, n & 255]; };
  const rgbToHex = (r, g, b) => '#' + [r, g, b].map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');
  const mixHex = (a, b, t) => { const A = hexToRgb(a), B = hexToRgb(b); return rgbToHex(A[0] + (B[0] - A[0]) * t, A[1] + (B[1] - A[1]) * t, A[2] + (B[2] - A[2]) * t); };
  // Legibilidad con la medida de las pautas de accesibilidad (WCAG): 4.5 para texto, 3 para íconos.
  const luz = (hex) => {
    const [r, g, b] = hexToRgb(hex).map((v) => { const c = v / 255; return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const contraste = (a, b) => { const A = luz(a), B = luz(b); return (Math.max(A, B) + 0.05) / (Math.min(A, B) + 0.05); };
  // Tinta para escribir sobre un color: la de siempre si se lee bien; si no, negro o blanco puros (siempre hay una que cumple).
  function inkFor(fondo) {
    const mejor = (a, b) => (contraste(a, fondo) >= contraste(b, fondo) ? a : b);
    const suave = mejor('#111b21', '#e9edef');
    return contraste(suave, fondo) >= 4.5 ? suave : mejor('#000000', '#ffffff');
  }
  // Acerca un color a la tinta hasta que se lea sobre ese fondo, sin perder su tono más de lo necesario.
  function legible(color, fondo, minimo, tinta = inkFor(fondo)) {
    for (let t = 0; t < 1; t += 0.08) {
      const c = mixHex(color, tinta, t);
      if (contraste(c, fondo) >= minimo) return c;
    }
    return tinta;
  }
  const currentTheme = () => THEMES.find((x) => x.id === S.settings.theme) || THEMES[0];
  const COLORES_AUTOR = ['#d93f3f', '#c26a00', '#1f9d55', '#0e8fae', '#2f6fdb', '#7c4ddb', '#c2367a', '#0f8f80', '#b8530f', '#4c55d8', '#5e9e16', '#b5294f'];
  // Modo de color: claro, oscuro o el que tenga Windows (cambia solo cuando cambia el sistema).
  const sistemaOscuro = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
  const modoActual = () => S.settings.modo || (currentTheme().dark ? 'oscuro' : 'claro');
  const isDark = () => {
    const m = modoActual();
    if (m === 'sistema') return !!(sistemaOscuro && sistemaOscuro.matches);
    return m === 'oscuro';
  };

  function applyAppearance() {
    const t = currentTheme();
    const dark = isDark();
    const accent = S.settings.accent || t.accent;
    const accent2 = S.settings.accent ? mixHex(accent, '#000000', 0.25) : (dark && t.dark ? accent : t.accent2);
    // En modo oscuro, los temas claros conservan su color: burbujas, fondo y paneles oscuros teñidos del acento.
    // Y al revés: los temas oscuros en modo claro usan una versión clara de su acento.
    let bubble = S.settings.bubble || t.bubble;
    if (!S.settings.bubble && dark && !t.dark) bubble = mixHex(accent, '#111b21', 0.62);
    if (!S.settings.bubble && !dark && t.dark) bubble = mixHex(accent, '#ffffff', 0.78);
    // Recibidas: blancas o gris oscuro, con un toque del tema.
    let entrada = S.settings.bubbleIn;
    if (!entrada) entrada = dark ? (t.dark && t.entrada ? t.entrada : mixHex('#202c33', accent, 0.05)) : '#ffffff';
    const wall = S.settings.wall || (dark ? (t.dark ? t.wall : mixHex('#0b141a', accent, 0.07)) : (t.dark ? mixHex('#efeae2', accent, 0.06) : t.wall));
    // La barra de contactos y chats, la de navegación y el vidrio toman el color del tema.
    const panelBase = dark ? (t.dark ? t.panel : mixHex('#111b21', accent, 0.1)) : (t.dark ? mixHex('#eef1f3', accent, 0.08) : t.panel);
    const [pr, pg, pb] = hexToRgb(panelBase);
    ponerAcento(dark ? accent : accent2, panelBase);
    const pa = (alfa) => `rgba(${pr},${pg},${pb},${alfa})`;
    const r = document.documentElement.style;
    r.setProperty('--green', accent);
    r.setProperty('--green-2', accent2);
    r.setProperty('--wall', wall);
    const pintarFondo = fondoElegido(wall, dark);
    // Todo lo que se escribe sobre las burbujas, los paneles y los botones se ajusta para que siempre se lea.
    for (const [lado, fondo] of [['in', entrada], ['out', bubble]]) {
      const tinta = inkFor(fondo);
      // Las citas y las vistas previas van en un recuadro apenas más oscuro (o más claro, si así se lee mejor):
      // los tonos se calculan contra ese recuadro, que es el caso más difícil.
      let caja = mixHex(fondo, tinta, 0.05);
      if (contraste(tinta, caja) < 4.6) caja = mixHex(fondo, luz(tinta) > 0.5 ? '#000000' : '#ffffff', 0.12);
      const dificil = contraste(tinta, caja) < contraste(tinta, fondo) ? caja : fondo;
      const sobre = (color, minimo) => legible(color, dificil, minimo, tinta);
      r.setProperty(`--bubble-${lado}`, fondo);
      r.setProperty(`--${lado}-ink`, tinta);
      r.setProperty(`--${lado}-caja`, caja);
      r.setProperty(`--${lado}-muted`, sobre(mixHex(tinta, fondo, 0.42), 4.5));
      r.setProperty(`--${lado}-icon`, sobre(mixHex(tinta, fondo, 0.3), 4.5));
      r.setProperty(`--${lado}-link`, sobre('#1279b8', 4.5));
      r.setProperty(`--${lado}-acento`, sobre(dark ? accent : accent2, 4.5));
      r.setProperty(`--${lado}-read`, sobre('#2b9fe0', 3));
      COLORES_AUTOR.forEach((c, i) => r.setProperty(`--${lado}-autor-${i}`, sobre(c, 4.5)));
      // Si la burbuja se confunde con el color del fondo, se le marca el borde.
      const pegada = pintarFondo.liso && contraste(fondo, wall) < 1.1 && distancia(fondo, wall) < 26;
      r.setProperty(`--${lado}-borde`, pegada ? `color-mix(in srgb, ${tinta} 22%, transparent)` : 'transparent');
    }
    r.setProperty('--on-green', contraste('#ffffff', accent) >= 2.6 ? '#ffffff' : inkFor(accent));
    r.setProperty('--badge', accent);
    r.setProperty('--blur', S.settings.blur + 'px');
    const a = S.settings.glassAlpha / 100;
    r.setProperty('--glass-top', pa(a.toFixed(2)));
    r.setProperty('--glass-bottom', pa(Math.max(0, a - 0.22).toFixed(2)));
    r.setProperty('--list-bg', pa(dark ? 0.7 : 0.66));
    r.setProperty('--rail-bg', pa(dark ? 0.8 : 0.74));
    r.setProperty('--head-bg', pa(dark ? 0.9 : 0.86));
    r.setProperty('--page-bg', pa(dark ? 0.86 : 0.82));
    r.setProperty('--empty-top', pa(dark ? 0.94 : 0.92));
    r.setProperty('--empty-bottom', pa(dark ? 0.86 : 0.8));
    r.setProperty('--search-bg', dark ? 'rgba(255,255,255,0.08)' : 'rgba(255,255,255,0.8)');
    r.setProperty('--chip-bg', dark ? 'rgba(255,255,255,0.08)' : 'rgba(255,255,255,0.7)');
    r.setProperty('--active-row', dark ? 'rgba(255,255,255,0.12)' : 'rgba(255,255,255,0.92)');
    r.setProperty('--card-bg', dark ? 'rgba(255,255,255,0.07)' : 'rgba(255,255,255,0.72)');
    const blob = (c) => (dark && !t.dark ? mixHex(c, '#0b141a', 0.72) : (!dark && t.dark ? mixHex(c, '#ffffff', 0.7) : c));
    r.setProperty('--blob-1', blob(t.blobs[0]));
    r.setProperty('--blob-2', blob(t.blobs[1]));
    r.setProperty('--blob-3', blob(t.blobs[2]));
    document.body.classList.toggle('dark', dark);
  }
  const distancia = (a, b) => { const A = hexToRgb(a), B = hexToRgb(b); return Math.hypot(A[0] - B[0], A[1] - B[1], A[2] - B[2]); };
  // Texto del color del tema sobre los paneles (horas sin leer, títulos, enlaces).
  function ponerAcento(color, panel) { document.documentElement.style.setProperty('--acento-tx', legible(color, panel, 4.5)); }

  // ---------- fondo del chat ----------
  // `S.settings.fondo`: null = el del tema; 'color' = liso; 'f:<n>' = foto; 'd:<id>' = degradado; 'propio' = una foto tuya.
  const fondoActual = () => S.settings.fondo || (S.settings.wall ? 'color' : currentTheme().fondo) || 'color';
  const rutaFondo = (n, mini) => new URL(`fondos/${mini ? 'mini/' : ''}${n}.webp`, location.href).href;
  let fondoPropio = null; // dirección de la foto propia ya cargada
  function fondoElegido(wall, dark) {
    const f = fondoActual();
    const r = document.documentElement.style;
    let capas = [], liso = false, base = wall;
    const velo = (S.settings.velo == null ? 30 : S.settings.velo) / 100;
    const [vr, vg, vb] = hexToRgb(dark ? '#0b141a' : '#f4f2ee');
    const foto = f.startsWith('f:') ? rutaFondo(f.slice(2)) : f === 'propio' ? fondoPropio : null;
    if (foto) {
      capas = [`linear-gradient(rgba(${vr},${vg},${vb},${velo}), rgba(${vr},${vg},${vb},${velo}))`, `url("${foto}")`];
      r.setProperty('--fondo-tam', 'cover');
      r.setProperty('--fondo-rep', 'no-repeat');
    } else {
      const d = f.startsWith('d:') ? DEGRADADOS.find((x) => x.id === f.slice(2)) : null;
      if (d) base = d.c[0];
      if (S.settings.dibujos !== false) capas.push(`url("${dibujos(inkFor(base))}")`);
      if (d) capas.push(`linear-gradient(160deg, ${d.c.join(', ')})`);
      liso = !d;
      r.setProperty('--fondo-tam', d && capas.length === 1 ? 'cover' : '360px, cover');
      r.setProperty('--fondo-rep', d && capas.length === 1 ? 'no-repeat' : 'repeat, no-repeat');
    }
    r.setProperty('--fondo', capas.length ? capas.join(', ') : 'none');
    return { liso };
  }
  // Dibujitos de fondo: íconos propios en líneas finas, repetidos como un papel tapiz.
  const DIBUJOS = {};
  function dibujos(tinta) {
    if (DIBUJOS[tinta]) return DIBUJOS[tinta];
    const G = [
      '<path d="M12 20s-7.5-4.6-7.5-10A4.3 4.3 0 0 1 12 7.2 4.3 4.3 0 0 1 19.5 10c0 5.4-7.5 10-7.5 10z"/>',
      '<path d="M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9L3.500 9.700l5.900-.8z"/>',
      '<path d="M7 18.500h10.500a4 4 0 0 0 .5-8 6 6 0 0 0-11.500-1A4.600 4.600 0 0 0 7 18.500z"/>',
      '<path d="M5 19C4 10 10 4.500 19.500 4.500 19.500 14 14 20 5 19zM5 19l8-8"/>',
      '<path d="M20 14.500A8.500 8.500 0 1 1 9.500 4 6.800 6.800 0 0 0 20 14.500z"/>',
      '<path d="M9 18V5.500l10-2V16"/><circle cx="6.500" cy="18" r="2.500"/><circle cx="16.500" cy="16" r="2.500"/>',
      '<path d="M5 8.500h11V14a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5zM16 10h1.500a2.500 2.500 0 0 1 0 5H16M8 3.500v2M12 3.500v2"/>',
      '<path d="M3.500 11.500L20.500 4l-5 16.500-4-7z"/><path d="M11.500 13.500L20.500 4"/>',
      '<circle cx="12" cy="12" r="8.500"/><path d="M8.500 14.500a4.500 4.500 0 0 0 7 0"/><path d="M9 9.500h.01M15 9.500h.01"/>',
      '<path d="M13 3L5.500 13.500h5L10 21l8-11h-5.500z"/>',
      '<circle cx="12" cy="12" r="2.400"/><path d="M12 9.600c-3-6 3-6 0 0zM12 14.400c-3 6 3 6 0 0zM9.600 12c-6-3-6 3 0 0zM14.400 12c6-3 6 3 0 0z"/>',
      '<path d="M12 3.500v1.500M3.500 13a8.500 8.500 0 0 1 17 0c-2-1.800-3.800-1.800-5.600 0-1.900-1.800-3.900-1.800-5.800 0-1.800-1.800-3.600-1.800-5.600 0zM12 13v5.500a2 2 0 0 1-4 0"/>',
      '<path d="M12 3.500c3.600 0 5.500 2.500 5.500 5.500 0 3.600-2.800 6-5.500 6s-5.500-2.400-5.500-6c0-3 1.900-5.500 5.500-5.500zM12 15l-1 2h2zM12 17c0 2-2 2-1 4"/>',
      '<path d="M6 10L5 4l4 3a8 8 0 0 1 6 0l4-3-1 6a6.500 6.500 0 1 1-12 0zM9.500 12.500h.01M14.500 12.500h.01M11 15.500l1 .8 1-.8"/>',
      '<path d="M4 11.500L12 4.500l8 7M6 10.500V19.500h12v-9M10 19.500v-5h4v5"/>',
      '<path d="M4.500 10.500h15v9.500h-15zM4 7h16v3.500H4zM12 7v13M12 7c-5 0-5-4-2.500-4S12 7 12 7zM12 7c5 0 5-4 2.500-4S12 7 12 7z"/>',
      '<path d="M3 13c3 0 3-3 6-3s3 3 6 3 3-3 6-3M3 18c3 0 3-3 6-3s3 3 6 3 3-3 6-3"/>',
      '<path d="M4 8h3l1.500-2.500h7L17 8h3v11H4z"/><circle cx="12" cy="13" r="3.300"/>',
    ];
    let cuerpo = '';
    let k = 0;
    for (let f = 0; f < 6; f++) {
      for (let c = 0; c < 6; c++, k++) {
        const azar = (n) => { const x = Math.sin(k * 127.1 + n * 311.7) * 43758.5453; return x - Math.floor(x); };
        const e = 0.95 + azar(1) * 0.45;
        const x = c * 60 + (f % 2 ? 30 : 0) + 8 + azar(2) * 12, y = f * 60 + 8 + azar(3) * 14;
        // Los de la orilla se repiten del otro lado para que el papel tapiz no se corte.
        for (const dx of x > 320 ? [0, -360] : [0]) {
          cuerpo += `<g transform="translate(${(x + dx).toFixed(1)} ${y.toFixed(1)}) rotate(${Math.round(azar(4) * 50 - 25)} ${(12 * e).toFixed(1)} ${(12 * e).toFixed(1)}) scale(${e.toFixed(2)})">${G[(k * 7 + f) % G.length]}</g>`;
        }
      }
    }
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="360" height="360" viewBox="0 0 360 360" fill="none" stroke="${tinta}" stroke-opacity="0.075" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round">${cuerpo}</svg>`;
    DIBUJOS[tinta] = 'data:image/svg+xml,' + encodeURIComponent(svg).replace(/'/g, '%27').replace(/\(/g, '%28').replace(/\)/g, '%29');
    return DIBUJOS[tinta];
  }
  // La foto propia se guarda reducida en este equipo (IndexedDB del programa).
  function almacenFondo(modo, hacer) {
    return new Promise((ok, mal) => {
      const a = indexedDB.open('wa-fondos', 1);
      a.onupgradeneeded = () => a.result.createObjectStore('fondos');
      a.onerror = () => mal(a.error);
      a.onsuccess = () => {
        const tx = a.result.transaction('fondos', modo);
        const q = hacer(tx.objectStore('fondos'));
        tx.oncomplete = () => { a.result.close(); ok(q.result); };
        tx.onerror = () => { a.result.close(); mal(tx.error); };
      };
    });
  }
  async function cargarFondoPropio() {
    try {
      const blob = await almacenFondo('readonly', (t) => t.get('propio'));
      if (blob) { fondoPropio = URL.createObjectURL(blob); if (fondoActual() === 'propio') applyAppearance(); renderWalls(); }
    } catch (e) { /* sin foto propia */ }
  }
  async function elegirFondoPropio(archivo) {
    try {
      const img = await createImageBitmap(archivo);
      const escala = Math.min(1, 2560 / img.width, 1600 / img.height);
      const lienzo = document.createElement('canvas');
      lienzo.width = Math.round(img.width * escala);
      lienzo.height = Math.round(img.height * escala);
      lienzo.getContext('2d').drawImage(img, 0, 0, lienzo.width, lienzo.height);
      const blob = await new Promise((ok) => lienzo.toBlob(ok, 'image/jpeg', 0.86));
      await almacenFondo('readwrite', (t) => t.put(blob, 'propio'));
      if (fondoPropio) URL.revokeObjectURL(fondoPropio);
      fondoPropio = URL.createObjectURL(blob);
      ponerFondo('propio');
    } catch (e) { toast('No se pudo abrir esa imagen'); }
  }
  function ponerFondo(f, color) {
    S.settings.fondo = f;
    S.settings.wall = color || null;
    saveSettings();
    initSettings();
  }

  function renderThemeGrid() {
    const box = $('#themes');
    box.replaceChildren();
    for (const oscuros of [false, true]) {
      box.appendChild(el('div', 'grupo-titulo', oscuros ? 'Oscuros' : 'Claros'));
      for (const t of THEMES.filter((x) => x.dark === oscuros)) {
        const b = el('button', 'swatch' + (S.settings.theme === t.id ? ' on' : ''));
        b.type = 'button';
        const dots = el('div', 'dots');
        for (const c of [t.accent, t.bubble, t.wall]) {
          const i = document.createElement('i');
          i.style.background = c;
          dots.appendChild(i);
        }
        b.appendChild(dots);
        b.appendChild(el('div', 'sn', t.name));
        b.addEventListener('click', () => {
          const antes = currentTheme();
          Object.assign(S.settings, { theme: t.id, accent: null, bubble: null, bubbleIn: null, wall: null, fondo: null });
          // Con un tema oscuro se pasa a modo oscuro; al salir de él se vuelve a claro (salvo "según el sistema").
          if (t.dark) S.settings.modo = 'oscuro';
          else if (antes.dark && S.settings.modo === 'oscuro') S.settings.modo = 'claro';
          saveSettings();
          initSettings();
        });
        box.appendChild(b);
      }
    }
  }

  function renderWalls() {
    const box = $('#walls');
    if (!box) return;
    box.replaceChildren();
    const actual = fondoActual();
    const color = S.settings.wall || currentTheme().wall;
    const seccion = (titulo) => {
      box.appendChild(el('div', 'grupo-titulo', titulo));
      const fila = el('div', 'wall-row');
      box.appendChild(fila);
      return fila;
    };
    const cuadro = (fila, clase, nombre, puesto, pintar, run) => {
      const b = el('button', clase + (puesto ? ' on' : ''));
      b.type = 'button';
      b.title = nombre;
      pintar(b);
      b.addEventListener('click', run);
      fila.appendChild(b);
      return b;
    };
    const fotos = seccion('Fotos');
    cuadro(fotos, 'wall-foto propia', 'Elegir una foto de esta PC', actual === 'propio', (b) => {
      if (fondoPropio) b.style.backgroundImage = `url("${fondoPropio}")`;
      b.innerHTML = ico('plus');
      b.appendChild(el('span', null, fondoPropio ? 'Tu foto' : 'Elegir foto'));
    }, () => { if (fondoPropio && actual !== 'propio') ponerFondo('propio'); else $('#fondo-input').click(); });
    for (const f of FOTOS) {
      cuadro(fotos, 'wall-foto', f.name, actual === 'f:' + f.n, (b) => { b.style.backgroundImage = `url("${rutaFondo(f.n, true)}")`; }, () => ponerFondo('f:' + f.n));
    }
    const deg = seccion('Degradados');
    for (const d of DEGRADADOS) {
      cuadro(deg, 'wall-swatch ancho', d.name, actual === 'd:' + d.id, (b) => { b.style.background = `linear-gradient(160deg, ${d.c.join(', ')})`; }, () => ponerFondo('d:' + d.id));
    }
    const lisos = seccion('Colores');
    for (const w of WALLS) {
      cuadro(lisos, 'wall-swatch', w.name, actual === 'color' && color === w.c, (b) => { b.style.background = w.c; }, () => ponerFondo('color', w.c));
    }
    const reset = el('button', 'ghost-btn', 'El del tema');
    reset.type = 'button';
    reset.style.margin = '0';
    reset.addEventListener('click', () => ponerFondo(null));
    lisos.appendChild(reset);
    const esFoto = actual === 'propio' || actual.startsWith('f:');
    $('#fila-velo').hidden = !esFoto;
    $('#fila-dibujos').hidden = esFoto;
  }

  function initSettings() {
    renderThemeGrid();
    renderWalls();
    $('#accent').value = S.settings.accent || currentTheme().accent;
    $('#velo').value = S.settings.velo == null ? 30 : S.settings.velo;
    $('#set-dibujos').checked = S.settings.dibujos !== false;
    $('#glass-alpha').value = S.settings.glassAlpha;
    $('#blur').value = S.settings.blur;
    document.querySelectorAll('#modo button').forEach((b) => b.classList.toggle('on', b.dataset.m === modoActual()));
    $('#set-notify').checked = S.settings.notify;
    applyAppearance();
    // Con el tema ya aplicado: las burbujas que de verdad se ven.
    const puesto = (v) => document.documentElement.style.getPropertyValue(v).trim();
    $('#bubble').value = puesto('--bubble-out');
    $('#bubble-in').value = puesto('--bubble-in');
  }

  function saveSettings() { localStorage.setItem('wa-settings', JSON.stringify(S.settings)); }
  function loadSettings() {
    let s;
    try { s = Object.assign({}, DEFAULTS, JSON.parse(localStorage.getItem('wa-settings') || '{}')); } catch (e) { s = Object.assign({}, DEFAULTS); }
    if (!s.modo) {
      const tema = THEMES.find((x) => x.id === s.theme) || THEMES[0];
      s.modo = s.dark === true ? 'oscuro' : s.dark === false ? 'claro' : (tema.dark ? 'oscuro' : 'claro');
    }
    delete s.dark;
    return s;
  }

  // ---------- utilidades ----------
  const el = (tag, cls, text) => {
    const n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text !== undefined) n.textContent = text;
    return n;
  };
  const pad = (n) => String(n).padStart(2, '0');
  const dayKey = (ts) => { const d = new Date(ts * 1000); return `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`; };
  const isToday = (ts) => dayKey(ts) === dayKey(Date.now() / 1000);
  const isYesterday = (ts) => dayKey(ts) === dayKey(Date.now() / 1000 - 86400);
  const hhmm = (ts) => { const d = new Date(ts * 1000); return `${pad(d.getHours())}:${pad(d.getMinutes())}`; };
  const dayLabel = (ts) => {
    if (isToday(ts)) return 'HOY';
    if (isYesterday(ts)) return 'AYER';
    const d = new Date(ts * 1000);
    return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${d.getFullYear()}`;
  };
  const listTime = (ts) => {
    if (isToday(ts)) return hhmm(ts);
    if (isYesterday(ts)) return 'AYER';
    const d = new Date(ts * 1000);
    return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${String(d.getFullYear()).slice(2)}`;
  };
  const isGroup = (jid) => jid.endsWith('@g.us');
  // Ladas (códigos de país) de dos cifras; las de una son 1 y 7, y las demás tienen tres.
  const LADAS_2 = new Set(['20', '27', '30', '31', '32', '33', '34', '36', '39', '40', '41', '43', '44', '45', '46', '47', '48', '49', '51', '52', '53', '54', '55', '56', '57', '58', '60', '61', '62', '63', '64', '65', '66', '81', '82', '84', '86', '90', '91', '92', '93', '94', '95', '98']);
  function ladaDe(numero) {
    const d = String(numero || '').split('@')[0].split(':')[0].replace(/\D/g, '');
    if (d.length < 8) return '';
    if (d[0] === '1' || d[0] === '7') return d[0];
    return LADAS_2.has(d.slice(0, 2)) ? d.slice(0, 2) : d.slice(0, 3);
  }
  function formatoNumero(d) {
    const cc = ladaDe(d), r = d.slice(cc.length);
    if (!cc) return '+' + d;
    if (cc === '52' && /^1\d{10}$/.test(r)) return `+52 1 ${r.slice(1, 4)} ${r.slice(4, 7)} ${r.slice(7)}`;
    if (r.length === 10) return `+${cc} ${r.slice(0, 3)} ${r.slice(3, 6)} ${r.slice(6)}`;
    return `+${cc} ${r.replace(/(\d{3})(?=\d{3,}$)/g, '$1 ')}`;
  }
  const formatNumber = (jid) => {
    if (isGroup(jid)) return 'Grupo';
    const dominio = String(jid).split('@')[1] || '';
    if (dominio === 'newsletter') return 'Canal';
    if (dominio === 'broadcast') return String(jid).startsWith('status@') ? 'Estados' : 'Lista de difusión';
    if (dominio === 'bot') return 'Asistente';
    let user = String(jid).split('@')[0].split(':')[0];
    if (dominio === 'lid') {
      // Identificador nuevo: usamos el número de teléfono que conocemos de esa persona.
      const pn = S.prefs.lidPn && S.prefs.lidPn[jid];
      if (!pn) return 'Contacto';
      user = pn.split('@')[0].split(':')[0];
    } else if (dominio !== 's.whatsapp.net' && dominio !== 'c.us') {
      return 'Contacto';
    }
    if (!/^\d{6,15}$/.test(user)) return 'Contacto';
    // Igual que en el teléfono: lada aparte (en México, «+52 1 477 …» para los números que la llevan).
    return user.length >= 8 ? formatoNumero(user) : `+${user}`;
  };
  const durTxt = (s) => `${pad(Math.floor(s / 60))}:${pad(s % 60)}`;
  const toast = (msg) => {
    const t = $('#toast');
    t.textContent = msg;
    t.hidden = false;
    clearTimeout(toast._t);
    toast._t = setTimeout(() => { t.hidden = true; }, 3200);
  };

  // ---------- pantallas ----------
  function showScreen(name) {
    S.screen = name;
    $('#starting').hidden = name !== 'starting';
    $('#link').hidden = name !== 'link';
    $('#app').hidden = name !== 'app';
  }

  function setView(v) {
    const antes = S.view;
    S.view = v;
    document.querySelectorAll('.rail-btn[data-view]').forEach((b) => b.classList.toggle('active', b.dataset.view === v));
    $('#list-title').textContent = { chats: 'Chats', calls: 'Llamadas', status: 'Estados', channels: 'Canales', settings: 'Configuración' }[v] || 'Chats';
    if (v !== 'chats') S.verArchivados = false;
    $('#calls-view').hidden = v !== 'calls';
    $('#settings-view').hidden = v !== 'settings';
    $('#estado-view').hidden = v !== 'status';
    $('#chips').hidden = v !== 'chats';
    $('.list .search').hidden = v === 'status';
    $('#search').placeholder = v === 'channels' ? 'Buscar canales' : 'Buscar o empezar un chat nuevo';
    if (antes && antes !== v && $('#search').value) $('#search').value = '';
    $('#btn-new').hidden = v === 'channels';
    $('#btn-new').title = v === 'status' ? 'Agregar estado' : 'Nuevo chat';
    $('#btn-new').innerHTML = ico(v === 'status' ? 'plus' : 'newchat');
    if (v === 'calls') loadCalls();
    if (v === 'settings') listarCamaras(); else terminarPrueba();
    if (v === 'status') cargarEstados();
    if (v === 'channels') cargarCanales();
    if (v !== 'status' && S.visor) cerrarVisorEstados();
    // Cada sección recuerda su chat abierto: los canales se leen en "Canales" y los demás en "Chats".
    const esCanal = !!S.current && S.current.endsWith('@newsletter');
    if (S.current && ((v === 'chats' && esCanal) || (v === 'channels' && !esCanal))) {
      if (esCanal) S.ultimoCanal = S.current; else S.ultimoChat = S.current;
      guardarBorrador();
      S.current = null;
      api('set_active_chat', { chat: null }).catch(() => {});
      closeInfo();
      cerrarBusquedaChat();
      const volver = v === 'chats' ? S.ultimoChat : S.ultimoCanal;
      if (volver) { openChat(volver); return; }
    }
    const conChat = !!S.current && (v === 'chats' || v === 'channels');
    $('#chat').hidden = !conChat;
    $('#empty').hidden = conChat;
    if (v === 'channels') {
      $('#empty h2').textContent = 'Canales';
      $('#empty p').textContent = 'Mantente al día de tus temas favoritos. Abre un canal de la lista para leer sus publicaciones.';
    } else {
      $('#empty h2').textContent = 'Wchat para Windows';
      $('#empty p').textContent = 'Envía y recibe mensajes y llamadas. Tus conversaciones se guardan solo en este equipo.';
    }
    if (antes !== v) renderList();
  }

  // ---------- nombres, fotos, destacados y silenciados ----------
  // Un mismo contacto puede llegar con su número o con su identificador nuevo (LID): se busca con los dos.
  const sinDispositivo = (jid) => String(jid || '').replace(/:\d+@/, '@');
  function altDe(jid) {
    const lp = S.prefs.lidPn || {};
    if (lp[jid]) return lp[jid];
    if (!S.pnLid) { S.pnLid = {}; for (const [l, n] of Object.entries(lp)) S.pnLid[n] = l; }
    return S.pnLid[jid] || null;
  }
  function nombreAgenda(jid) {
    const j = sinDispositivo(jid), a = altDe(j), n = S.prefs.names || {};
    return n[j] || (a && n[a]) || '';
  }
  function nombrePerfil(jid) {
    const j = sinDispositivo(jid), a = altDe(j), n = S.prefs.pushNames || {};
    return n[j] || (a && n[a]) || '';
  }
  function nameOf(jid) {
    return nombreAgenda(jid) || nombrePerfil(jid) || (isGroup(jid) ? 'Grupo' : formatNumber(sinDispositivo(jid)));
  }
  // "Nombre: mensaje" en la lista: si no está en la agenda, "~nombre de perfil" o el número.
  function nombreCorto(jid) {
    const a = nombreAgenda(jid);
    if (a) return a;
    const p = nombrePerfil(jid);
    return p ? '~' + p : formatNumber(sinDispositivo(jid));
  }
  // Cada persona tiene su color, ajustado al fondo donde se escribe ('in' o 'out' según la burbuja).
  function colorDe(jid, lado = 'in') {
    let h = 0;
    for (const c of sinDispositivo(jid)) h = (h * 31 + c.charCodeAt(0)) >>> 0;
    return `var(--${lado}-autor-${h % COLORES_AUTOR.length})`;
  }
  // Quién escribió en un grupo: nombre de la agenda; si no está, número y "~nombre de perfil".
  function autorEl(jid) {
    const d = el('div', 'author');
    d.style.color = colorDe(jid);
    const agenda = nombreAgenda(jid);
    if (agenda) { d.textContent = agenda; return d; }
    const perfil = nombrePerfil(jid);
    const numero = formatNumber(sinDispositivo(jid));
    if (numero === 'Contacto' && perfil) { d.textContent = '~' + perfil; return d; }
    d.appendChild(document.createTextNode(numero));
    if (perfil) d.appendChild(el('span', 'alias', '~' + perfil));
    return d;
  }
  const isMuted = (jid) => (S.prefs.muted || []).includes(jid);
  const starredOf = (chat) => (S.prefs.starred || []).filter((s) => s.chat === chat);
  const isStarred = (id) => (S.prefs.starred || []).some((s) => s.id === id);

  function avatarEl(jid, cls) {
    const div = el('div', 'avatar' + (cls ? ' ' + cls : '') + (isGroup(jid) ? ' group' : ''));
    const key = avKey(jid);
    const url = S.avatars[key];
    if (url) {
      const img = document.createElement('img');
      img.src = url;
      img.alt = '';
      img.referrerPolicy = 'no-referrer';
      img.onerror = () => { delete S.avatars[key]; S.avStatus[key] = 'none'; div.replaceChildren(); div.innerHTML = isGroup(jid) ? ico('group') : ico('user'); };
      div.appendChild(img);
    } else {
      div.innerHTML = isGroup(jid) ? ico('group') : ico('user');
      if (!S.avStatus[key]) loadAvatar(jid);
    }
    return div;
  }

  const avKey = (jid) => (S.perfil || '') + '|' + jid;
  // Estado de cada foto: 'pend' (pidiéndola), 'ok', 'none' (sin foto) o 'err' (no se pudo pedir; se reintenta).
  // Se piden pocas a la vez y la lista se redibuja en lotes, para no saturar al servidor ni trabar la interfaz.
  const FOTOS_A_LA_VEZ = 4;
  const FOTO_INTENTOS = 3;
  const colaFotos = [];
  let fotosActivas = 0;
  let pintarFotosT = null;

  function pintarFotos() {
    if (pintarFotosT) return;
    pintarFotosT = setTimeout(() => {
      pintarFotosT = null;
      renderList();
      paintHeader();
      if (S.infoOpen) renderInfo();
    }, 150);
  }

  function loadAvatar(jid) {
    const key = avKey(jid);
    if (S.avStatus[key]) return;
    S.avStatus[key] = 'pend';
    colaFotos.push({ key, jid, perfil: S.perfil });
    atenderFotos();
  }

  function atenderFotos() {
    while (fotosActivas < FOTOS_A_LA_VEZ && colaFotos.length) {
      fotosActivas += 1;
      pedirFoto(colaFotos.shift()).finally(() => { fotosActivas -= 1; atenderFotos(); });
    }
  }

  async function pedirFoto(f) {
    try {
      const url = await invoke('get_avatar', { perfil: f.perfil, chat: f.jid });
      S.avStatus[f.key] = url ? 'ok' : 'none';
      if (url) {
        S.avatars[f.key] = url;
        if (f.perfil === S.perfil) pintarFotos();
      }
    } catch (e) {
      S.avStatus[f.key] = 'err';
      // Sin conexión se espera a que la cuenta conecte; con conexión se reintenta unas pocas veces.
      const cuenta = S.perfiles.find((p) => p.id === f.perfil);
      const n = (S.avIntentos[f.key] || 0) + 1;
      if (cuenta && conectada(cuenta.estado) && n < FOTO_INTENTOS) {
        S.avIntentos[f.key] = n;
        setTimeout(() => {
          if (S.avStatus[f.key] !== 'err') return;
          S.avStatus[f.key] = 'pend';
          colaFotos.push(f);
          atenderFotos();
        }, 4000 * n);
      }
    }
  }

  async function loadPrefs() {
    const p0 = S.perfil;
    try {
      const p = await api('get_prefs');
      if (p0 !== S.perfil) return;
      S.prefs = { names: p.names || {}, pushNames: p.push_names || {}, lidPn: p.lid_pn || {}, muted: p.muted || [], starred: p.starred || [], labels: p.labels || [], chatLabels: p.chat_labels || {} };
      S.pnLid = null;
      S.prefs.archivados = p.archivados || [];
      S.prefs.fijados = p.fijados || {};
      S.prefs.canales = p.canales || {};
      // Los no leídos vienen del teléfono (y se actualizan con cada mensaje).
      for (const k of Object.keys(S.unread)) if (k.startsWith(p0 + '|')) delete S.unread[k];
      for (const [chat, n] of Object.entries(p.no_leidos || {})) if (n > 0 && chat !== S.current) S.unread[p0 + '|' + chat] = n;
    } catch (e) { /* sin preferencias todavía */ }
    renderChips();
    renderList();
    paintHeader();
    if (S.infoOpen) renderInfo();
    // Un nombre o un número recién conocido cambia lo que dicen los autores y las menciones.
    const huella = Object.keys(S.prefs.names).length + '|' + Object.keys(S.prefs.pushNames).length + '|' + Object.keys(S.prefs.lidPn).length;
    if (S.current && isGroup(S.current) && S.msgs.length && S.huellaNombres && S.huellaNombres !== p0 + huella) paintMessages(S.pegado);
    S.huellaNombres = p0 + huella;
  }

  function openInfo() {
    if (!S.current) return;
    S.infoOpen = true;
    $('#info').hidden = false;
    mostrarArchivos(false);
    renderInfo();
    cargarConteoArchivos();
  }

  function closeInfo() {
    S.infoOpen = false;
    $('#info').hidden = true;
    mostrarArchivos(false);
  }

  function renderInfo() {
    if (!S.current) return;
    const jid = S.current;
    const hero = $('#info-hero');
    hero.replaceChildren();
    hero.appendChild(avatarEl(jid, 'big'));
    hero.appendChild(el('div', 'n', nameOf(jid)));
    hero.appendChild(el('div', 's', subtituloInfo(jid)));
    renderInfoExtra(jid);
    $('#mute-switch').classList.toggle('on', !isMuted(jid));
    $('#info-mute').querySelector('.grow').textContent = isMuted(jid) ? 'Notificaciones silenciadas' : 'Notificaciones activadas';
    const list = starredOf(jid);
    $('#starred-cnt').textContent = String(list.length);
    const box = $('#starred-list');
    box.replaceChildren();
    $('#starred-title').hidden = list.length === 0;
    for (const s of list) {
      const item = el('div', 'starred-item');
      item.appendChild(el('div', 'st', textoPlano(s.text)));
      item.appendChild(el('div', 'sd', `${s.from_me ? 'Tú' : nameOf(jid)} · ${dayLabel(s.ts)} ${hhmm(s.ts)}`));
      box.appendChild(item);
    }
    const ic = (id, name) => { const e = $('#' + id); if (e) e.innerHTML = ico(name); };
    ic('ic-mute', isMuted(jid) ? 'bellOff' : 'unmute');
    ic('ic-media', 'media');
    ic('ic-star', 'star');
    ic('ic-find', 'search');
    ic('ic-chev1', 'chev');
    ic('ic-chev2', 'chev');
    ic('ic-chev3', 'chev');
    renderLabelsCard();
  }

  async function toggleMute() {
    if (!S.current) return;
    const jid = S.current;
    const on = !isMuted(jid);
    try {
      await api('set_chat_mute', { chat: jid, muted: on });
      S.prefs.muted = on ? [...(S.prefs.muted || []), jid] : (S.prefs.muted || []).filter((x) => x !== jid);
      renderInfo();
      renderList();
      paintHeader();
      toast(on ? 'Notificaciones silenciadas para este chat' : 'Notificaciones activadas');
    } catch (e) { toast(String(e)); }
  }

  async function toggleStar(m) {
    const on = !isStarred(m.id);
    try {
      await api('set_starred', { msg: m, on });
      S.prefs.starred = on
        ? [{ id: m.id, chat: m.chat, text: m.text, ts: m.ts, from_me: m.from_me }, ...(S.prefs.starred || []).filter((s) => s.id !== m.id)]
        : (S.prefs.starred || []).filter((s) => s.id !== m.id);
      paintMessages(false);
      renderList();
      if (S.infoOpen) renderInfo();
      toast(on ? 'Mensaje destacado' : 'Quitado de destacados');
    } catch (e) { toast(String(e)); }
  }

  function hideCtx() {
    if (S.ctx) { S.ctx.remove(); S.ctx = null; }
  }

  function showCtx(x, y, items) {
    hideCtx();
    const menu = el('div', 'ctx glass');
    for (const it of items) {
      if (it.reacciones) {
        const fila = el('div', 'ctx-reacciones');
        for (const e of it.reacciones) {
          const r = el('button', e === it.actual ? 'on' : null, e);
          r.type = 'button';
          r.addEventListener('click', (ev) => { ev.stopPropagation(); hideCtx(); it.run(e); });
          fila.appendChild(r);
        }
        menu.appendChild(fila);
        continue;
      }
      const b = el('button', null, it.label);
      b.type = 'button';
      b.addEventListener('click', () => { hideCtx(); it.run(); });
      menu.appendChild(b);
    }
    document.body.appendChild(menu);
    menu.style.left = Math.max(8, Math.min(x, window.innerWidth - menu.offsetWidth - 8)) + 'px';
    menu.style.top = Math.max(8, Math.min(y, window.innerHeight - menu.offsetHeight - 8)) + 'px';
    S.ctx = menu;
  }

  // ---------- etiquetas (como en las cuentas de empresa) ----------
  const LABEL_COLORS = ['#00a884', '#f5a623', '#3b82f6', '#8b5cf6', '#e5484d', '#64748b', '#ec4899', '#14b8a6'];
  const labelIdsOf = (chat) => (S.prefs.chatLabels && S.prefs.chatLabels[chat]) || [];
  const labelsOf = (chat) => labelIdsOf(chat).map((id) => (S.prefs.labels || []).find((l) => l.id === id)).filter(Boolean);

  function renderChips() {
    document.querySelectorAll('.chip.dyn').forEach((c) => c.remove());
    const bar = $('#chips');
    for (const l of (S.prefs.labels || [])) {
      const b = el('button', 'chip dyn');
      b.type = 'button';
      b.dataset.f = 'label:' + l.id;
      const dot = el('i', 'lbl-dot');
      dot.style.background = l.color;
      b.appendChild(dot);
      b.appendChild(document.createTextNode(' ' + l.name));
      b.classList.toggle('active', S.filter === b.dataset.f);
      b.addEventListener('click', () => {
        S.filter = b.dataset.f;
        document.querySelectorAll('.chip').forEach((x) => x.classList.toggle('active', x === b));
        renderList();
      });
      bar.appendChild(b);
    }
  }

  async function setChatLabel(id, on) {
    if (!S.current) return;
    const chat = S.current;
    try {
      await api('set_chat_label', { chat, id, on });
      const cur = labelIdsOf(chat).filter((x) => x !== id);
      S.prefs.chatLabels = Object.assign({}, S.prefs.chatLabels, { [chat]: on ? [...cur, id] : cur });
      renderInfo();
      renderList();
    } catch (e) { toast(String(e)); }
  }

  function renderLabelsCard() {
    const card = $('#labels-card');
    if (!card) return;
    card.replaceChildren();
    const assigned = S.current ? labelIdsOf(S.current) : [];
    if (!(S.prefs.labels || []).length) { card.appendChild(el('div', 'info-row muted', 'Aún no tienes etiquetas.')); return; }
    for (const l of S.prefs.labels) {
      const row = el('div', 'info-row');
      const dot = el('i', 'lbl-dot big');
      dot.style.background = l.color;
      row.appendChild(dot);
      row.appendChild(el('span', 'grow', l.name));
      const on = assigned.includes(l.id);
      const mark = el('span', 'ic' + (on ? ' on' : ''));
      mark.innerHTML = ico(on ? 'check' : 'plus');
      row.appendChild(mark);
      row.addEventListener('click', () => setChatLabel(l.id, !on));
      card.appendChild(row);
    }
  }

  function paintLabelColors() {
    const box = $('#label-colors');
    box.replaceChildren();
    LABEL_COLORS.forEach((c, i) => {
      const b = el('button', 'lbl-color' + (i === 0 ? ' on' : ''));
      b.type = 'button';
      b.style.background = c;
      b.addEventListener('click', () => {
        box.querySelectorAll('.lbl-color').forEach((x) => x.classList.toggle('on', x === b));
        box.dataset.color = c;
      });
      box.appendChild(b);
    });
    box.dataset.color = LABEL_COLORS[0];
  }

  async function saveNewLabel() {
    const name = $('#label-name').value.trim();
    if (!name) { toast('Escribe un nombre para la etiqueta'); return; }
    try {
      await api('save_label', { label: { id: '', name, color: $('#label-colors').dataset.color || LABEL_COLORS[0] } });
      $('#label-name').value = '';
      $('#label-form').hidden = true;
      await loadPrefs();
      toast('Etiqueta creada');
    } catch (e) { toast(String(e)); }
  }

  // ---------- selector de emojis: todo Unicode 15.0, con búsqueda, recientes y tono de piel ----------
  // Palabras en español para buscar (los nombres oficiales de Unicode están en inglés).
  const EMOJI_ES = {
    cara: 'face', carita: 'face', feliz: 'smil|grin|happy', sonrisa: 'smil|grin', risa: 'joy|laugh|grin|rolling', reir: 'joy|laugh|grin',
    llorar: 'cry|sob|tear', triste: 'sad|cry|frown|pensive|disappointed', enojo: 'angry|rage|pout', enojado: 'angry|rage|pout',
    beso: 'kiss', amor: 'love|heart|kiss', corazon: 'heart', guino: 'wink', pensar: 'think', duda: 'think|question', sorpresa: 'astonish|surprise|open mouth',
    miedo: 'fear|scream', dormir: 'sleep|zzz', enfermo: 'sick|mask|nause|vomit|thermometer', calor: 'hot', frio: 'cold|freez', loco: 'crazy|zany',
    fiesta: 'party|confetti|tada', ok: 'ok|thumbs up|check', bien: 'thumbs up|ok|check|good', mal: 'thumbs down|cross', pulgar: 'thumbs',
    aplauso: 'clap', mano: 'hand', manos: 'hands', saludo: 'wave', rezar: 'folded hands', gracias: 'folded hands', fuerza: 'flex|muscle',
    dedo: 'finger|point', fuego: 'fire', estrella: 'star', brillo: 'sparkle', cien: '100', regalo: 'gift', pastel: 'cake', globo: 'balloon',
    perro: 'dog', gato: 'cat', caballo: 'horse', vaca: 'cow', cerdo: 'pig', pollo: 'chicken', pajaro: 'bird', pez: 'fish', mono: 'monkey', leon: 'lion',
    oso: 'bear', conejo: 'rabbit', flor: 'flower|rose|tulip|blossom', rosa: 'rose', arbol: 'tree', sol: 'sun', luna: 'moon', nube: 'cloud',
    lluvia: 'rain|umbrella', nieve: 'snow', rayo: 'lightning|zap', arcoiris: 'rainbow', planeta: 'globe|planet',
    comida: 'food|plate', pizza: 'pizza', hamburguesa: 'hamburger', taco: 'taco', burrito: 'burrito', cafe: 'coffee|hot beverage', cerveza: 'beer',
    vino: 'wine', agua: 'water|droplet', fruta: 'fruit|apple|banana|grapes', manzana: 'apple', platano: 'banana', pan: 'bread', helado: 'ice cream',
    carro: 'car|automobile', coche: 'car|automobile', camion: 'truck|bus', avion: 'airplane', casa: 'house|home', edificio: 'building|office',
    dinero: 'money|dollar|banknote', telefono: 'phone|mobile', computadora: 'computer|laptop', correo: 'mail|envelope|e-mail', reloj: 'clock|watch',
    calendario: 'calendar', llave: 'key', candado: 'lock', libro: 'book', lapiz: 'pencil|writing', foto: 'camera', musica: 'music|note',
    futbol: 'soccer', balon: 'ball', trofeo: 'trophy', medalla: 'medal', juego: 'game|video game', bandera: 'flag', mexico: 'mexico',
    si: 'check mark|ok|thumbs up', no: 'cross|prohibited|no entry', alerta: 'warning|alarm', pregunta: 'question', exclamacion: 'exclamation',
    flecha: 'arrow', bebe: 'baby', nino: 'child|boy', nina: 'girl', hombre: 'man', mujer: 'woman', persona: 'person', familia: 'family',
    trabajo: 'office|briefcase|worker', doctor: 'health worker|stethoscope', policia: 'police', bombero: 'firefighter', diablo: 'devil|imp',
    fantasma: 'ghost', calavera: 'skull', caca: 'poo', robot: 'robot', extraterrestre: 'alien', payaso: 'clown', ojos: 'eyes', boca: 'mouth|lips',
    musculo: 'flex', santa: 'santa', navidad: 'christmas|santa', halloween: 'jack-o-lantern', cumpleanos: 'birthday|cake|party',
  };
  const TONO_MANO = ['✋', '✋🏻', '✋🏼', '✋🏽', '✋🏾', '✋🏿'];
  const sinAcentos = (t) => t.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
  const tonoActual = () => +(localStorage.getItem('wa-emoji-tono') || 0);
  const emojiConTono = (e) => (tonoActual() && e[2] ? e[2][tonoActual() - 1] : e[0]);
  function emojisRecientes() {
    try { return JSON.parse(localStorage.getItem('wa-emoji-recientes') || '[]'); } catch (e) { return []; }
  }
  function guardarReciente(c) {
    const r = emojisRecientes().filter((x) => x !== c);
    r.unshift(c);
    localStorage.setItem('wa-emoji-recientes', JSON.stringify(r.slice(0, 36)));
  }
  let selectorListo = false;
  let pintarSelector = () => {};
  function construirSelector() {
    const pop = $('#emoji-pop');
    pop.replaceChildren();
    const grupos = [{ id: 'recientes', nombre: 'Recientes', icono: '🕘', emojis: [] }].concat(window.EMOJI_GRUPOS || []);
    const arriba = el('div', 'ep-arriba');
    const buscar = el('input', 'ep-buscar');
    buscar.type = 'search';
    buscar.placeholder = 'Buscar emoji';
    const tono = el('button', 'ep-tono', TONO_MANO[tonoActual()]);
    tono.type = 'button';
    tono.title = 'Tono de piel';
    arriba.append(buscar, tono);
    const pestanas = el('div', 'ep-tabs');
    const cuerpo = el('div', 'ep-cuerpo');
    pop.append(arriba, pestanas, cuerpo);
    const boton = (car, nombre) => {
      const b = el('button', null, car);
      b.type = 'button';
      if (nombre) b.title = nombre;
      b.addEventListener('click', (ev) => {
        ev.stopPropagation();
        guardarReciente(car);
        if (S.reaccionPara) {
          const m = S.reaccionPara;
          S.reaccionPara = null;
          $('#emoji-pop').hidden = true;
          $('#emoji-pop').classList.remove('para-reaccion');
          reaccionarA(m, car);
          return;
        }
        insertEmoji(car);
      });
      return b;
    };
    const seccion = (g, lista) => {
      const sec = el('div', 'ep-sec');
      sec.dataset.sec = g.id;
      sec.appendChild(el('div', 'ep-titulo', g.nombre));
      const rejilla = el('div', 'ep-grid');
      for (const e of lista) rejilla.appendChild(boton(e[0], e[1]));
      sec.appendChild(rejilla);
      return sec;
    };
    pintarSelector = () => {
      cuerpo.replaceChildren();
      const q = sinAcentos(buscar.value.trim());
      if (q) {
        const terminos = q.split(/\s+/).map((t) => (EMOJI_ES[t] ? EMOJI_ES[t] + '|' + t : t));
        const res = [];
        for (const g of grupos) {
          for (const e of g.emojis) {
            if (terminos.every((t) => new RegExp(t.replace(/[.*+?^${}()[\]\\]/g, (c) => (c === '|' ? c : '\\' + c))).test(e[1]))) res.push([emojiConTono(e), e[1]]);
            if (res.length >= 240) break;
          }
        }
        if (res.length) cuerpo.appendChild(seccion({ id: 'busqueda', nombre: 'Resultados' }, res));
        else cuerpo.appendChild(el('div', 'muted small vacio', 'No se encontraron emojis.'));
        return;
      }
      for (const g of grupos) {
        const lista = g.id === 'recientes' ? emojisRecientes().map((c) => [c, '']) : g.emojis.map((e) => [emojiConTono(e), e[1]]);
        if (lista.length) cuerpo.appendChild(seccion(g, lista));
      }
    };
    for (const g of grupos) {
      const t = el('button', 'ep-tab', g.icono);
      t.type = 'button';
      t.title = g.nombre;
      t.dataset.g = g.id;
      t.addEventListener('click', (ev) => {
        ev.stopPropagation();
        if (buscar.value) { buscar.value = ''; pintarSelector(); }
        const sec = cuerpo.querySelector(`[data-sec="${g.id}"]`);
        if (sec) cuerpo.scrollTop = sec.offsetTop - cuerpo.offsetTop;
      });
      pestanas.appendChild(t);
    }
    cuerpo.addEventListener('scroll', () => {
      let activa = null;
      for (const sec of cuerpo.querySelectorAll('.ep-sec')) if (sec.offsetTop - cuerpo.offsetTop <= cuerpo.scrollTop + 12) activa = sec.dataset.sec;
      pestanas.querySelectorAll('.ep-tab').forEach((t) => t.classList.toggle('on', t.dataset.g === activa));
    });
    buscar.addEventListener('input', pintarSelector);
    buscar.addEventListener('click', (ev) => ev.stopPropagation());
    buscar.addEventListener('keydown', (ev) => { if (ev.key === 'Escape') { ev.stopPropagation(); $('#emoji-pop').hidden = true; $('#input').focus(); } });
    tono.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const t = (tonoActual() + 1) % TONO_MANO.length;
      localStorage.setItem('wa-emoji-tono', String(t));
      tono.textContent = TONO_MANO[t];
      pintarSelector();
    });
    const medios = el('div', 'ep-medios');
    medios.hidden = true;
    const modos = el('div', 'ep-modos');
    for (const [modo, titulo, html] of [['emoji', 'Emojis', ico('emoji')], ['gif', 'GIF', '<span class="ep-gif">GIF</span>'], ['stickers', 'Stickers', ico('sticker')]]) {
      const b = el('button', 'ep-modo');
      b.type = 'button';
      b.title = titulo;
      b.dataset.modo = modo;
      b.innerHTML = html;
      b.addEventListener('click', (ev) => { ev.stopPropagation(); ponerModo(modo); });
      modos.appendChild(b);
    }
    pop.append(medios, modos);
    selectorListo = true;
  }
  function insertEmoji(e) {
    const input = $('#input');
    const s = input.selectionStart ?? input.value.length;
    const f = input.selectionEnd ?? input.value.length;
    input.setRangeText(e, s, f, 'end');
    input.focus();
    input.dispatchEvent(new Event('input', { bubbles: true }));
  }
  function toggleEmoji() {
    const pop = $('#emoji-pop');
    S.reaccionPara = null;
    pop.classList.remove('para-reaccion');
    if (!pop.hidden) { pop.hidden = true; return; }
    if (!selectorListo) construirSelector();
    pintarSelector();
    pop.hidden = false;
    const q = pop.querySelector('.ep-buscar');
    if (q) { q.value = ''; }
    ponerModo(S.epModo);
  }

  // ---------- stickers y GIF (pestañas del selector) ----------
  // Favoritos sincronizados con el teléfono, recientes (los que enviaste) y los que te mandaron en tus chats.
  const PANEL = {};
  const FAVS = {};
  const ARCHIVOS_PANEL = {};
  let observadorPanel = null;
  function ponerModo(modo) {
    const pop = $('#emoji-pop');
    if (pop.classList.contains('para-reaccion')) modo = 'emoji';
    else { S.epModo = modo; localStorage.setItem('wa-ep-modo', modo); }
    const emoji = modo === 'emoji';
    for (const c of pop.querySelectorAll('.ep-arriba, .ep-tabs, .ep-cuerpo')) c.hidden = !emoji;
    const medios = pop.querySelector('.ep-medios');
    if (medios) medios.hidden = emoji;
    pop.querySelectorAll('.ep-modo').forEach((b) => b.classList.toggle('on', b.dataset.modo === modo));
    if (!emoji) pintarMedios();
  }
  async function cargarPanel() {
    const perfil = S.perfil;
    try {
      const p = await invoke('stickers_panel', { perfil });
      PANEL[perfil] = p;
      FAVS[perfil] = new Set(p.favoritos.map((f) => f.hash));
    } catch (e) { /* se queda lo último */ }
    return PANEL[perfil] || null;
  }
  function esFavorito(hash) { return !!hash && !!FAVS[S.perfil] && FAVS[S.perfil].has(hash); }
  function mediosVisibles() {
    const caja = $('#emoji-pop .ep-medios');
    return caja && !caja.hidden && !$('#emoji-pop').hidden ? caja : null;
  }
  async function pintarMedios() {
    const caja = mediosVisibles();
    if (!caja) return;
    const perfil = S.perfil;
    if (PANEL[perfil]) dibujarMedios(caja, PANEL[perfil]);
    else caja.replaceChildren(el('div', 'muted small vacio', 'Cargando…'));
    const antes = JSON.stringify(PANEL[perfil] || null);
    const p = await cargarPanel();
    if (perfil !== S.perfil || !mediosVisibles() || !p) return;
    if (JSON.stringify(p) !== antes || !caja.querySelector('.epm-cuerpo')) dibujarMedios(caja, p);
  }
  function dibujarMedios(caja, p) {
    const gif = S.epModo === 'gif';
    let cab = caja.querySelector('.epm-cab');
    let cuerpo = caja.querySelector('.epm-cuerpo');
    if (!cab || !cuerpo) {
      cab = el('div', 'epm-cab');
      cuerpo = el('div', 'epm-cuerpo');
      caja.replaceChildren(cab, cuerpo);
    }
    const arriba = cuerpo.dataset.modo === S.epModo ? cuerpo.scrollTop : 0;
    cuerpo.dataset.modo = S.epModo;
    cab.replaceChildren(el('span', 'epm-titulo', gif ? 'GIF de tus chats' : 'Stickers'));
    if (!gif) {
      const sync = el('button', 'epm-sync' + (p.sincronizando ? ' girando' : ''));
      sync.type = 'button';
      sync.title = p.sincronizando ? 'Trayendo tus favoritos del teléfono…' : 'Traer los favoritos de tu teléfono';
      sync.innerHTML = ico('actualizar');
      sync.addEventListener('click', (e) => { e.stopPropagation(); if (!p.sincronizando) sincronizarStickers(); });
      cab.appendChild(sync);
    }
    cuerpo.replaceChildren();
    if (!gif && p.sincronizando) cuerpo.appendChild(el('div', 'epm-aviso', 'Trayendo tus stickers favoritos del teléfono…'));
    const secciones = gif
      ? [['Recientes', p.gifs_recientes], ['En tus chats', p.gifs_recibidos]]
      : [['Favoritos', p.favoritos], ['Recientes', p.recientes], ['En tus chats', p.recibidos]];
    let alguno = false;
    for (const [titulo, lista] of secciones) {
      if (!lista || !lista.length) continue;
      alguno = true;
      const sec = el('div', 'ep-sec');
      sec.appendChild(el('div', 'ep-titulo', titulo));
      const rejilla = el('div', gif ? 'epm-gifs' : 'epm-stickers');
      for (const it of lista) rejilla.appendChild(celdaMedio(it));
      sec.appendChild(rejilla);
      cuerpo.appendChild(sec);
    }
    if (!alguno) {
      const v = el('div', 'epm-vacio');
      v.appendChild(el('div', null, gif
        ? 'Aquí aparecerán los GIF que envíes y los que te manden en tus chats.'
        : 'Aquí aparecerán tus stickers favoritos del teléfono, los que envíes y los que te manden.'));
      if (!gif && !p.sincronizando) {
        const b = el('button', 'ghost-btn', 'Traer favoritos del teléfono');
        b.type = 'button';
        b.addEventListener('click', (e) => { e.stopPropagation(); sincronizarStickers(); });
        v.appendChild(b);
      }
      cuerpo.appendChild(v);
    }
    cuerpo.scrollTop = arriba;
    observarCeldas(cuerpo);
  }
  function celdaMedio(it) {
    const gif = it.tipo === 'gif';
    const c = el('button', 'epm-celda' + (gif ? ' gif' : ''));
    c.type = 'button';
    c.title = gif ? 'Enviar GIF' : 'Enviar sticker';
    c._it = it;
    const img = document.createElement('img');
    img.alt = '';
    img.draggable = false;
    if (it.miniatura) img.src = `data:image/${gif ? 'jpeg' : 'png'};base64,${it.miniatura}`;
    c.appendChild(img);
    if (gif) c.appendChild(el('span', 'md-dur', 'GIF'));
    if (it.local) mostrarArchivo(c, it.local);
    c.addEventListener('click', (e) => { e.stopPropagation(); enviarDelPanel(it, c); });
    c.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      e.stopPropagation();
      const items = [{ label: gif ? 'Enviar GIF' : 'Enviar sticker', run: () => enviarDelPanel(it, c) }];
      if (!gif && it.hash) items.push({ label: it.favorito ? 'Quitar de favoritos' : 'Agregar a favoritos', run: () => alternarFavorito(it) });
      showCtx(e.clientX, e.clientY, items);
    });
    if (!gif && it.hash) {
      const est = el('span', 'epm-estrella' + (it.favorito ? ' on' : ''));
      est.innerHTML = ico('star');
      est.title = it.favorito ? 'Quitar de favoritos' : 'Agregar a favoritos';
      est.addEventListener('click', (e) => { e.stopPropagation(); alternarFavorito(it); });
      c.appendChild(est);
    }
    return c;
  }
  function mostrarArchivo(c, ruta) {
    c._cargado = true;
    if (c._it.tipo === 'gif') {
      const v = document.createElement('video');
      v.muted = true;
      v.loop = true;
      v.autoplay = true;
      v.playsInline = true;
      v.src = assetUrl(ruta);
      c.insertBefore(v, c.querySelector('.md-dur'));
    } else {
      c.querySelector('img').src = assetUrl(ruta);
    }
    c.classList.add('listo');
  }
  // Los archivos se piden solo cuando la celda se ve, pocos a la vez (la misma cola que los del chat).
  function archivoPanel(it) {
    const k = S.perfil + '|' + it.clave;
    if (!ARCHIVOS_PANEL[k]) {
      const perfil = S.perfil;
      ARCHIVOS_PANEL[k] = new Promise((ok, mal) => {
        colaDesc.push({ fn: () => invoke('stickers_archivo', { perfil, clave: it.clave }), ok, mal });
        siguienteDescarga();
      }).catch((e) => { delete ARCHIVOS_PANEL[k]; throw e; });
    }
    return ARCHIVOS_PANEL[k];
  }
  function observarCeldas(cuerpo) {
    if (observadorPanel) observadorPanel.disconnect();
    observadorPanel = new IntersectionObserver((entradas) => {
      for (const en of entradas) {
        if (!en.isIntersecting) continue;
        const c = en.target;
        observadorPanel.unobserve(c);
        if (c._cargado) continue;
        c.classList.add('cargando');
        archivoPanel(c._it)
          .then((ruta) => { c._it.local = ruta; if (c.isConnected) mostrarArchivo(c, ruta); })
          .catch((e) => { c.classList.add('fallo'); c.title = String(e); })
          .finally(() => c.classList.remove('cargando'));
      }
    }, { root: cuerpo, rootMargin: '160px 0px' });
    cuerpo.querySelectorAll('.epm-celda').forEach((c) => { if (!c._cargado) observadorPanel.observe(c); });
  }
  async function enviarDelPanel(it, celda) {
    const chat = S.current, perfil = S.perfil;
    if (!chat) { toast('Abre un chat para enviar'); return; }
    if (chat.endsWith('@newsletter')) { toast('Solo los administradores del canal pueden publicar'); return; }
    if (celda) celda.classList.add('enviando');
    try {
      const m = await invoke(it.tipo === 'gif' ? 'enviar_gif' : 'enviar_sticker', { perfil, chat, clave: it.clave });
      if (perfil === S.perfil && chat === S.current) { S.msgs.push(m); appendMessage(m); S.pegado = true; pegarAbajo(); }
      refreshChats();
    } catch (e) { toast(String(e)); }
    finally { if (celda) celda.classList.remove('enviando'); }
  }
  async function alternarFavorito(it) {
    const si = !it.favorito;
    try {
      await api('sticker_favorito', { clave: it.clave, favorito: si });
      toast(si ? 'Agregado a favoritos; también aparece en tu teléfono' : 'Quitado de favoritos');
      await cargarPanel();
      const caja = mediosVisibles();
      if (caja && PANEL[S.perfil]) dibujarMedios(caja, PANEL[S.perfil]);
    } catch (e) { toast(String(e)); }
  }
  async function sincronizarStickers() {
    const perfil = S.perfil;
    const caja = mediosVisibles();
    if (PANEL[perfil]) { PANEL[perfil].sincronizando = true; if (caja) dibujarMedios(caja, PANEL[perfil]); }
    try {
      await invoke('stickers_sincronizar', { perfil });
    } catch (e) {
      toast(String(e));
      await cargarPanel();
      const c = mediosVisibles();
      if (c && PANEL[S.perfil]) dibujarMedios(c, PANEL[S.perfil]);
    }
  }

  // ---------- lista de chats ----------
  async function refreshChats() {
    const p0 = S.perfil;
    let chats = [];
    try { chats = await api('get_chats'); } catch (e) { chats = []; }
    if (p0 !== S.perfil) return;
    S.chats = chats;
    renderList();
  }

  // Un chat puede estar anotado con el número o con el identificador nuevo de la misma persona.
  const estaArchivado = (jid) => { const l = S.prefs.archivados || []; const a = altDe(jid); return l.includes(jid) || (!!a && l.includes(a)); };
  const fijadoDe = (jid) => { const f = S.prefs.fijados || {}; return f[jid] || f[altDe(jid)] || 0; };

  function rowEl({ jid, title, sub, time, unread, active, fromMe, onClick, subIsText = true, muted = false, labels = [], estado = 0, fijado = false, escribiendo = '', borrador = '', onMenu = null, anillo = null, avatar = null, verificado = false, archivado = false }) {
    const row = el('div', 'row' + (active ? ' active' : ''));
    if (onMenu) row.addEventListener('contextmenu', (e) => { e.preventDefault(); onMenu(e); });
    if (archivado) row.classList.add('archivado');
    const av = avatar || avatarEl(jid, '');
    if (anillo) row.appendChild(conAnillo(av, anillo));
    else {
      const g = !isGroup(jid) && !String(jid).includes('@newsletter') ? grupoEstadoDe(jid) : null;
      if (g) {
        const caja = conAnillo(av, [!g.nuevo]);
        caja.title = 'Ver estado';
        caja.addEventListener('click', (e) => { e.stopPropagation(); setView('status'); abrirVisorEstados(g.clave); });
        row.appendChild(caja);
      } else row.appendChild(av);
    }
    const mid = el('div', 'mid');
    const top = el('div', 'top');
    const nom = el('div', 'name', title);
    if (verificado) {
      const caja = el('div', 'name-caja');
      caja.appendChild(nom);
      const v = el('span', 'verificado');
      v.innerHTML = ico('verificado');
      v.title = 'Canal verificado';
      caja.appendChild(v);
      top.appendChild(caja);
    } else top.appendChild(nom);
    if (labels.length) {
      const dots = el('span', 'lbl-dots');
      for (const l of labels.slice(0, 4)) { const d = el('i', 'lbl-dot'); d.style.background = l.color; d.title = l.name; dots.appendChild(d); }
      top.appendChild(dots);
    }
    top.appendChild(el('div', 'time' + (unread > 0 ? ' unread' : ''), time));
    const s = el('div', 'sub');
    const last = el('div', 'last');
    if (escribiendo) {
      last.classList.add('activo');
      last.appendChild(document.createTextNode(escribiendo));
    } else if (borrador) {
      last.appendChild(el('span', 'borrador', 'Borrador: '));
      last.appendChild(document.createTextNode(borrador.replace(/\s+/g, ' ')));
    } else {
      if (fromMe && subIsText) {
        const tk = tickEl(estado);
        tk.classList.add('tick-lista');
        last.appendChild(tk);
      }
      last.appendChild(document.createTextNode(sub));
    }
    s.appendChild(last);
    if (muted) { const mb = el('span', 'mute-ic'); mb.innerHTML = ico('bellOff'); s.appendChild(mb); }
    if (fijado) { const pb = el('span', 'mute-ic fijado-ic'); pb.innerHTML = ico('chincheta'); pb.title = 'Fijado'; s.appendChild(pb); }
    if (unread > 0) s.appendChild(el('div', muted ? 'badge muted-badge' : 'badge', String(unread > 99 ? '99+' : unread)));
    if (onMenu) {
      const mb = el('button', 'row-menu');
      mb.type = 'button';
      mb.title = 'Archivar, fijar y más opciones';
      mb.innerHTML = ico('down');
      mb.addEventListener('click', (e) => {
        e.stopPropagation();
        const r = mb.getBoundingClientRect();
        onMenu({ clientX: r.left, clientY: r.bottom + 4 });
      });
      s.appendChild(mb);
    }
    mid.appendChild(top);
    mid.appendChild(s);
    row.appendChild(mid);
    row.addEventListener('click', onClick);
    return row;
  }

  function renderList() {
    const body = $('#list-body');
    if (S.view === 'status') { body.replaceChildren(); renderEstados(body); return; }
    if (S.view === 'channels') { body.replaceChildren(); renderCanales(body); return; }
    const q = $('#search').value.trim();
    if (q) return; // los resultados de búsqueda los pinta runSearch()
    body.replaceChildren();
    let rows = S.chats.slice();
    // Archivados aparte; fijados arriba.
    const nArchivados = rows.filter((c) => estaArchivado(c.chat)).length;
    if (S.verArchivados) {
      rows = rows.filter((c) => estaArchivado(c.chat));
      const cab = el('div', 'row archivados-cab');
      cab.innerHTML = ico('back');
      cab.appendChild(el('div', 'name', 'Archivados'));
      cab.addEventListener('click', () => { S.verArchivados = false; $('#list-title').textContent = 'Chats'; renderList(); });
      body.appendChild(cab);
    } else {
      rows = rows.filter((c) => !estaArchivado(c.chat));
      rows.sort((a, b) => fijadoDe(b.chat) - fijadoDe(a.chat) || b.last_ts - a.last_ts);
      if (nArchivados && S.filter === 'all') {
        const fila = el('div', 'row archivados-fila');
        fila.innerHTML = ico('archivo');
        fila.appendChild(el('div', 'name', 'Archivados'));
        const nAr = S.chats.filter((c) => estaArchivado(c.chat) && unreadOf(c.chat) > 0).length;
        fila.appendChild(el('div', 'archivados-n', nAr ? String(nAr) : String(nArchivados)));
        fila.addEventListener('click', () => { S.verArchivados = true; $('#list-title').textContent = 'Archivados'; renderList(); });
        body.appendChild(fila);
      }
    }
    if (S.filter === 'unread') rows = rows.filter((c) => unreadOf(c.chat) > 0);
    if (S.filter === 'groups') rows = rows.filter((c) => isGroup(c.chat));
    if (S.filter === 'starred') rows = rows.filter((c) => starredOf(c.chat).length > 0);
    if (S.filter.startsWith('label:')) { const lid = S.filter.slice(6); rows = rows.filter((c) => labelIdsOf(c.chat).includes(lid)); }
    if (!rows.length) {
      const msg = { all: 'Aún no hay chats. Los mensajes nuevos aparecerán aquí.', unread: 'No hay chats sin leer.', groups: 'No hay grupos.', starred: 'No hay mensajes destacados.' };
      const vacio = el('div', 'muted small', S.verArchivados ? 'No hay chats archivados.' : (msg[S.filter] || 'No hay chats en este filtro.'));
      vacio.style.padding = '18px 18px';
      body.appendChild(vacio);
      return;
    }
    for (const c of rows) body.appendChild(filaChat(c));
  }

  // Fila de un chat de la lista. `alAbrir` cambia lo que pasa al hacer clic (en la búsqueda también la limpia).
  function filaChat(c, alAbrir) {
    const unread = unreadOf(c.chat);
    return rowEl({
      jid: c.chat,
      title: nameOf(c.chat),
      sub: (isGroup(c.chat) && !c.last_from_me && c.last_sender ? nombreCorto(c.last_sender) + ': ' : '') + textoPlano(c.last_text),
      time: listTime(c.last_ts),
      unread,
      active: S.current === c.chat,
      fromMe: c.last_from_me,
      estado: c.last_estado,
      muted: isMuted(c.chat),
      labels: labelsOf(c.chat),
      fijado: !!fijadoDe(c.chat),
      archivado: estaArchivado(c.chat),
      escribiendo: textoEscribiendo(c.chat),
      borrador: c.chat === S.current ? '' : (S.borradores[S.perfil + '|' + c.chat] || {}).texto || '',
      onClick: alAbrir || (() => openChat(c.chat)),
      onMenu: (e) => showCtx(e.clientX, e.clientY, opcionesChat(c.chat)),
    });
  }

  // ---------- números de teléfono en la búsqueda ----------
  // Lo escrito parece un número de teléfono. Si no trae lada (por ejemplo, 10 dígitos en México) se completa con
  // la de la cuenta; con «+» o «00» al principio se toma tal cual.
  function numeroDeBusqueda(q) {
    const t = String(q || '').trim();
    if (!/^\+?[\d\s().-]+$/.test(t)) return null;
    let d = t.replace(/\D/g, '');
    if (d.length < 7) return null;
    let intl = t.startsWith('+');
    if (!intl && d.startsWith('00')) { d = d.slice(2); intl = true; }
    if (!intl) {
      const lada = ladaDe((S.yo[S.perfil] || {}).pn);
      // Prefijos viejos de México: 044 y 045 para celulares, 01 para larga distancia.
      if (lada === '52') d = d.replace(/^0(?:44|45|1)(?=\d{10}$)/, '');
      const troncal = d.startsWith('0');
      d = d.replace(/^0+/, '');
      if (troncal || d.length <= 10) {
        if (!lada) return { digitos: d, texto: d, completo: false };
        d = lada + d;
      }
    }
    if (d.length < 8 || d.length > 15) return null;
    return { digitos: d, texto: formatoNumero(d), completo: true };
  }
  function filaNumero(num, alElegir) {
    const av = el('div', 'avatar fila-numero-av');
    av.innerHTML = ico('voice');
    const f = rowEl({
      jid: num.digitos + '@s.whatsapp.net',
      title: num.texto,
      sub: num.completo ? 'Chatear con este número' : 'Escribe la lada del país, por ejemplo +52',
      time: '', unread: 0, active: false, fromMe: false, avatar: av,
      onClick: () => alElegir(f),
    });
    f.classList.add('fila-numero');
    return f;
  }
  // Pregunta al servidor si el número tiene cuenta y abre su chat (el que ya exista o uno nuevo).
  async function abrirNumero(num, fila) {
    if (!num || !num.completo) { toast('Escribe el número con su lada, por ejemplo +52 477 123 4567'); return; }
    const perfil = S.perfil;
    const sub = fila && fila.querySelector('.last');
    if (sub) sub.textContent = 'Buscando en Wchat…';
    try {
      const r = await api('buscar_numero', { numero: num.digitos });
      if (perfil !== S.perfil) return;
      if (!r.registrado) {
        if (sub) sub.textContent = 'Este número no tiene cuenta';
        toast(`${num.texto} no tiene cuenta`);
        return;
      }
      $('#search').value = '';
      abrirChatCon(r.chat);
      renderList();
    } catch (e) {
      if (sub) sub.textContent = 'Chatear con este número';
      toast(String(e));
    }
  }

  async function runSearch() {
    const q = $('#search').value.trim();
    const body = $('#list-body');
    if (!q) { renderList(); return; }
    let hits = [];
    const p0 = S.perfil;
    if (!S.yo[p0]) { try { S.yo[p0] = await invoke('mi_cuenta', { perfil: p0 }); } catch (e) { /* todavía sin cuenta */ } }
    try { hits = await api('search_messages', { query: q }); } catch (e) { hits = []; }
    if (p0 !== S.perfil || $('#search').value.trim() !== q) return;
    const num = numeroDeBusqueda(q);
    const qn = sinAcentos(q);
    const dq = /^\+?[\d\s().-]+$/.test(q) ? q.replace(/\D/g, '') : '';
    const numeroDe = (jid) => (String(jid).endsWith('@lid') ? (S.prefs.lidPn || {})[jid] || '' : String(jid)).split('@')[0];
    const coincide = (jid, nombre) => (!dq && sinAcentos(nombre || '').includes(qn)) || (dq.length >= 4 && numeroDe(jid).includes(dq.length > 10 ? dq : dq.slice(-10)));
    const chats = S.chats.filter((c) => !c.chat.endsWith('@newsletter') && coincide(c.chat, nameOf(c.chat))).slice(0, 40);
    const contactos = contactosAgenda().filter((x) => !S.chats.some((c) => c.chat === chatDe(x.jid)) && coincide(x.jid, x.nombre)).slice(0, 40);
    const abrir = (chat) => () => { $('#search').value = ''; openChat(chat); renderList(); };
    body.replaceChildren();
    if (num) body.appendChild(filaNumero(num, (f) => abrirNumero(num, f)));
    if (chats.length) {
      body.appendChild(el('div', 'busq-cab', 'Chats'));
      for (const c of chats) body.appendChild(filaChat(c, abrir(c.chat)));
    }
    if (contactos.length) {
      body.appendChild(el('div', 'busq-cab', 'Contactos'));
      for (const x of contactos) {
        body.appendChild(rowEl({
          jid: x.jid, title: x.nombre, sub: x.sub || '', time: '', unread: 0, active: false, fromMe: false,
          avatar: avatarSimple(x.jid),
          onClick: () => { $('#search').value = ''; abrirChatCon(x.jid); renderList(); },
        }));
      }
    }
    if (hits.length) body.appendChild(el('div', 'busq-cab', 'Mensajes'));
    if (!body.childElementCount) { body.appendChild(el('div', 'muted small', 'Sin resultados')); body.firstChild.style.padding = '18px'; return; }
    for (const h of hits) {
      body.appendChild(rowEl({
        jid: h.chat,
        title: nameOf(h.chat),
        sub: textoPlano(h.text),
        time: listTime(h.ts),
        unread: 0,
        active: false,
        fromMe: false,
        onClick: () => { $('#search').value = ''; openChat(h.chat); },
        subIsText: false,
      }));
    }
  }

  // ---------- conversación ----------
  function paintHeader() {
    if (!S.current) return;
    const old = $('#chat-avatar');
    const nuevo = avatarEl(S.current, 'sm');
    nuevo.id = 'chat-avatar';
    nuevo.title = 'Información del contacto';
    old.replaceWith(nuevo);
    $('#chat-name').textContent = nameOf(S.current);
    const canal = S.current.endsWith('@newsletter') ? (S.prefs.canales || {})[S.current] : null;
    if (canal && canal.verificado) {
      const v = el('span', 'verificado');
      v.innerHTML = ico('verificado');
      v.title = 'Canal verificado';
      $('#chat-name').appendChild(v);
    }
    paintSub();
  }

  // ---------- enlaces y vista previa ----------
  const LINK_RE = /(?:https?:\/\/|www\.)[^\s<>"']+/gi;
  const PREVIEWS = {};
  function splitLinks(texto) {
    const partes = [];
    let i = 0;
    LINK_RE.lastIndex = 0;
    let m;
    while ((m = LINK_RE.exec(texto))) {
      let url = m[0];
      const sobra = url.match(/[.,;:!?)\]}]+$/);
      if (sobra) url = url.slice(0, -sobra[0].length);
      LINK_RE.lastIndex = m.index + url.length;
      if (!url) continue;
      if (m.index > i) partes.push({ texto: texto.slice(i, m.index) });
      partes.push({ enlace: url });
      i = m.index + url.length;
    }
    if (i < texto.length) partes.push({ texto: texto.slice(i) });
    return partes;
  }
  // Menciones: en el texto llegan como "@10000000000001"; se muestra el nombre de la persona.
  const MENCION_RE = /(^|[^\p{L}\p{N}_])@(\d{7,20})(?![\p{L}\p{N}_])/gu;
  function personaDe(digitos) {
    const lid = digitos + '@lid', pn = digitos + '@s.whatsapp.net';
    for (const j of [lid, pn]) if (esYo(j)) return { jid: j, nombre: 'Tú', yo: true };
    for (const j of [lid, pn]) { const n = nombreAgenda(j) || nombrePerfil(j); if (n) return { jid: j, nombre: n }; }
    if (S.prefs.lidPn && S.prefs.lidPn[lid]) return { jid: lid, nombre: formatNumber(lid) };
    if (digitos.length >= 10 && digitos.length <= 13) return { jid: pn, nombre: formatNumber(pn) };
    return digitos.length >= 14 ? { jid: null, nombre: 'Contacto' } : null;
  }
  function splitMenciones(texto) {
    const partes = [];
    let i = 0;
    for (const m of texto.matchAll(MENCION_RE)) {
      const quien = personaDe(m[2]);
      if (!quien) continue;
      const a = m.index + m[1].length;
      if (a > i) partes.push({ texto: texto.slice(i, a) });
      partes.push({ mencion: quien, digitos: m[2] });
      i = a + 1 + m[2].length;
    }
    if (i < texto.length) partes.push({ texto: texto.slice(i) });
    return partes;
  }
  const jidMencion = (p) => p.mencion.jid || p.digitos + '@lid';
  const mencionadosEn = (texto) => [...new Set(splitMenciones(texto || '').filter((p) => p.mencion).map(jidMencion))];
  // Para editar un mensaje: el texto con los nombres y a quién corresponde cada uno. Si no se conoce el nombre, o
  // dos personas se llaman igual, se queda el número para no mencionar a otra.
  function conNombres(texto) {
    const elegidas = [];
    const partes = splitMenciones(texto).map((p) => {
      if (!p.mencion) return p.texto;
      const jid = jidMencion(p);
      const repetido = elegidas.some((x) => x.nombre === p.mencion.nombre && x.jid !== jid);
      const nombre = p.mencion.jid && !repetido ? p.mencion.nombre : p.digitos;
      elegidas.push({ nombre, jid });
      return '@' + nombre;
    });
    return { texto: partes.join(''), elegidas };
  }
  // Formato del texto: *negrita*, _cursiva_, ~tachado~ y `letra fija`.
  const FORMATOS = [
    { re: /```([^]+?)```/, tag: 'code', crudo: true, bloque: true },
    { re: /(^|[^\p{L}\p{N}`])`([^`\n]+)`(?![\p{L}\p{N}`])/u, tag: 'code', crudo: true, antes: true },
    { re: /(^|[^\p{L}\p{N}*])\*(?!\s)([^*\n]*[^*\s])\*(?![\p{L}\p{N}*])/u, tag: 'strong', antes: true },
    { re: /(^|[^\p{L}\p{N}_])_(?!\s)([^_\n]*[^_\s])_(?![\p{L}\p{N}_])/u, tag: 'em', antes: true },
    { re: /(^|[^\p{L}\p{N}~])~(?!\s)([^~\n]*[^~\s])~(?![\p{L}\p{N}~])/u, tag: 's', antes: true },
  ];
  function primerFormato(texto) {
    let mejor = null;
    for (const f of FORMATOS) {
      const m = f.re.exec(texto);
      if (!m) continue;
      const a = m.index + (f.antes ? m[1].length : 0);
      if (!mejor || a < mejor.a) mejor = { a, b: m.index + m[0].length, dentro: f.antes ? m[2] : m[1], f };
    }
    return mejor;
  }
  function pintarTexto(cont, texto) {
    const x = primerFormato(texto);
    if (x) {
      if (x.a > 0) pintarTexto(cont, texto.slice(0, x.a));
      const n = el(x.f.tag);
      // ```varios renglones``` se ve como un bloque, sin el salto de renglón que va pegado a las marcas.
      if (x.f.bloque && x.dentro.includes('\n')) { n.className = 'bloque'; n.textContent = x.dentro.replace(/^\n/, '').replace(/\n$/, ''); }
      else if (x.f.crudo) n.textContent = x.dentro; else pintarTexto(n, x.dentro);
      cont.appendChild(n);
      if (x.b < texto.length) pintarTexto(cont, texto.slice(x.b));
      return;
    }
    for (const p of splitMenciones(texto)) {
      if (!p.mencion) { cont.appendChild(document.createTextNode(p.texto)); continue; }
      const { jid, nombre, yo } = p.mencion;
      const a = el('span', 'mencion' + (yo ? ' yo' : ''), '@' + nombre);
      if (jid && !yo) a.addEventListener('click', (e) => { e.stopPropagation(); abrirChatCon(jid); });
      cont.appendChild(a);
    }
  }
  // Formato por renglón: "* " o "- " lista, "1. " lista numerada y "> " cita. Dentro de ```así```
  // (que puede ocupar varios renglones) no cuentan.
  const RE_LISTA = /^[*-] (.*)$/;
  const RE_NUM = /^(\d{1,3})\. (.*)$/;
  const RE_CITA = /^> (.*)$/;
  function bloquesDe(texto) {
    const fijos = [];
    const re = /```[^]+?```/g;
    let x;
    while ((x = re.exec(texto))) fijos.push([x.index, x.index + x[0].length]);
    const dentro = (i) => fijos.some(([a, b]) => i > a && i < b);
    const bloques = [];
    let pos = 0;
    for (const linea of texto.split('\n')) {
      let tipo = 'texto', cont = linea, n = null, m;
      if (!dentro(pos)) {
        if ((m = RE_CITA.exec(linea))) { tipo = 'cita'; cont = m[1]; }
        else if ((m = RE_LISTA.exec(linea))) { tipo = 'lista'; cont = m[1]; }
        else if ((m = RE_NUM.exec(linea))) { tipo = 'num'; cont = m[2]; n = Number(m[1]); }
      }
      const ult = bloques[bloques.length - 1];
      if (ult && ult.tipo === tipo) ult.lineas.push({ cont, n });
      else bloques.push({ tipo, lineas: [{ cont, n }] });
      pos += linea.length + 1;
    }
    return bloques;
  }
  // Texto de un renglón o párrafo: enlaces, menciones y *negrita*, _cursiva_, ~tachado~, `código`.
  function pintarEnLinea(cont, texto) {
    for (const p of splitLinks(texto)) {
      if (p.enlace) {
        const a = el('a', 'lnk', p.enlace);
        const href = hrefDe(p.enlace);
        a.title = href;
        a.addEventListener('click', (e) => { e.preventDefault(); e.stopPropagation(); openLink(href); });
        cont.appendChild(a);
      } else {
        pintarTexto(cont, p.texto);
      }
    }
  }
  // Cuerpo completo de un mensaje: párrafos, listas y citas.
  function pintarCuerpo(cont, texto) {
    const bloques = bloquesDe(texto);
    if (bloques.length === 1 && bloques[0].tipo === 'texto') { pintarEnLinea(cont, texto); return; }
    for (const b of bloques) {
      const juntas = () => b.lineas.map((l) => l.cont).join('\n');
      if (b.tipo === 'texto') { pintarEnLinea(cont, juntas()); continue; }
      if (b.tipo === 'cita') { const d = el('div', 'fmt-cita'); pintarEnLinea(d, juntas()); cont.appendChild(d); continue; }
      const lista = el(b.tipo === 'num' ? 'ol' : 'ul', b.tipo === 'num' ? 'fmt-num' : 'fmt-lista');
      for (const l of b.lineas) {
        const li = el('li');
        if (l.n != null) li.value = l.n;
        pintarEnLinea(li, l.cont);
        lista.appendChild(li);
      }
      cont.appendChild(lista);
    }
  }
  // Copia del texto de la barra con el formato a la vista y los signos atenuados. Las letras miden lo mismo que
  // en el cuadro de texto (que queda transparente encima), así el cursor y la selección siguen en su lugar.
  function marcasEnLinea(cont, texto, inicio, completo) {
    const x = primerFormato(texto);
    if (x) {
      if (x.a > 0) marcasEnLinea(cont, texto.slice(0, x.a), inicio, completo);
      const k = (x.b - x.a - x.dentro.length) / 2;
      const span = el('span', 'f-' + x.f.tag);
      span.appendChild(el('span', 'f-marca', texto.slice(x.a, x.a + k)));
      if (x.f.crudo) span.appendChild(document.createTextNode(x.dentro));
      else marcasEnLinea(span, x.dentro, inicio + x.a + k, completo);
      span.appendChild(el('span', 'f-marca', texto.slice(x.b - k, x.b)));
      cont.appendChild(span);
      if (x.b < texto.length) marcasEnLinea(cont, texto.slice(x.b), inicio + x.b, completo);
      return;
    }
    const re = /(^|\n)(\d{1,3}\. |[*-] |> )/g;
    let ult = 0, m;
    while ((m = re.exec(texto))) {
      const pos = m.index + m[1].length;
      if (pos === 0 && inicio > 0 && completo[inicio - 1] !== '\n') continue;
      cont.appendChild(document.createTextNode(texto.slice(ult, pos)));
      cont.appendChild(el('span', 'f-marca', m[2]));
      ult = pos + m[2].length;
    }
    cont.appendChild(document.createTextNode(texto.slice(ult)));
  }
  // Para listas, citas y avisos: con los nombres y sin los signos de formato.
  function textoPlano(texto) {
    let t = String(texto || '');
    if (!/[@*_~`]/.test(t)) return t;
    for (let n = 0; n < 60; n++) {
      const x = primerFormato(t);
      if (!x) break;
      t = t.slice(0, x.a) + x.dentro + t.slice(x.b);
    }
    return splitMenciones(t).map((p) => (p.mencion ? '@' + p.mencion.nombre : p.texto)).join('');
  }
  const hrefDe = (enlace) => (/^https?:\/\//i.test(enlace) ? enlace : 'https://' + enlace);
  const siteOf = (href) => { try { return new URL(href).hostname.replace(/^www\./, ''); } catch (e) { return href; } };
  function openLink(href) {
    invoke('open_link', { url: href }).catch((err) => toast(String(err)));
  }
  function loadPreview(href) {
    if (!PREVIEWS[href]) PREVIEWS[href] = invoke('link_preview', { url: href }).catch(() => null);
    return PREVIEWS[href];
  }
  function previewCard(href) {
    const card = el('div', 'lp');
    card.addEventListener('click', (e) => { e.stopPropagation(); openLink(href); });
    card.appendChild(el('div', 'lp-site', siteOf(href)));
    loadPreview(href).then((p) => {
      if (!p) return;
      card.replaceChildren();
      if (p.image) {
        const img = document.createElement('img');
        img.className = 'lp-img';
        img.src = p.image;
        img.alt = '';
        img.referrerPolicy = 'no-referrer';
        img.onerror = () => img.remove();
        card.appendChild(img);
      }
      if (p.title) card.appendChild(el('div', 'lp-title', p.title));
      if (p.description) card.appendChild(el('div', 'lp-desc', p.description));
      card.appendChild(el('div', 'lp-site', p.site || siteOf(href)));
    });
    return card;
  }

  // ---------- archivos: fotos, videos, audios, documentos, stickers, contactos y ubicaciones ----------
  const assetUrl = (ruta) => window.__TAURI__.core.convertFileSrc(ruta);
  const miniUrl = (md) => (md && md.miniatura ? `data:${md.tipo === 'sticker' ? 'image/png' : 'image/jpeg'};base64,${md.miniatura}` : '');
  const tamTxt = (n) => (!n ? '' : n < 1024 ? `${n} B` : n < 1048576 ? `${Math.round(n / 1024)} kB` : `${(n / 1048576).toFixed(1)} MB`);
  const minSeg = (s) => `${Math.floor(s / 60)}:${pad(Math.floor(s % 60))}`;
  const ES_VISUAL = ['imagen', 'video', 'gif', 'sticker'];
  const DOC_COLORES = { pdf: '#e5484d', doc: '#2b6cd8', docx: '#2b6cd8', xls: '#16a34a', xlsx: '#16a34a', csv: '#16a34a', ppt: '#ea580c', pptx: '#ea580c', zip: '#7c3aed', rar: '#7c3aed', txt: '#64748b' };

  // Descargas: pocas a la vez; cada archivo se descarga una sola vez y queda en la carpeta de la cuenta.
  const DESCARGAS = {};
  const colaDesc = [];
  let descActivas = 0;
  function siguienteDescarga() {
    while (descActivas < 3 && colaDesc.length) {
      const t = colaDesc.shift();
      descActivas += 1;
      t.fn().then(t.ok, t.mal).finally(() => { descActivas -= 1; siguienteDescarga(); });
    }
  }
  function descargar(m) {
    if (m.media.local) return Promise.resolve(m.media.local);
    const k = S.perfil + '|' + m.id;
    if (!DESCARGAS[k]) {
      const perfil = S.perfil;
      DESCARGAS[k] = new Promise((ok, mal) => {
        colaDesc.push({ fn: () => invoke('media_descargar', { perfil, chat: m.chat, id: m.id }), ok, mal });
        siguienteDescarga();
      }).then((ruta) => { m.media.local = ruta; return ruta; }, (e) => { delete DESCARGAS[k]; throw e; });
    }
    return DESCARGAS[k];
  }

  // Reserva el tamaño de la foto o el video para que la conversación no salte al cargar.
  // Con texto debajo, la foto tiene un ancho mínimo (se recorta lo que sobra) y el texto se acomoda a ese ancho.
  function medidas(caja, md, maxW, maxH, minW = 0) {
    let w = maxW, h = Math.round(maxW * 0.75);
    if (md.ancho && md.alto) {
      const r = md.ancho / md.alto;
      w = Math.min(maxW, md.ancho);
      h = Math.round(w / r);
      if (h > maxH) { h = maxH; w = Math.max(110, Math.round(h * r)); }
      if (w < minW) { w = minW; h = Math.min(maxH, Math.max(90, Math.round(w / r))); }
    }
    caja.style.width = w + 'px';
    caja.style.aspectRatio = `${w} / ${h}`;
  }

  function imagenEl(m) {
    const md = m.media;
    const sticker = md.tipo === 'sticker';
    const caja = el('div', 'md-img' + (sticker ? ' md-sticker' : ''));
    medidas(caja, md, sticker ? 150 : 300, sticker ? 150 : 340, !sticker && m.text ? 250 : 0);
    const img = document.createElement('img');
    img.alt = '';
    img.decoding = 'async';
    caja.appendChild(img);
    const poner = (ruta) => { if (!ruta) return; img.src = assetUrl(ruta); caja.classList.remove('borrosa', 'vacia'); };
    if (md.local) poner(md.local);
    else {
      const mini = miniUrl(md);
      if (mini) { img.src = mini; caja.classList.add('borrosa'); } else caja.classList.add('vacia');
      // Las fotos y stickers se descargan solos, como en el teléfono.
      if (!md.bytes || md.bytes <= 15 * 1048576) {
        caja.classList.add('cargando');
        descargar(m).then(poner).catch(() => caja.classList.add('fallo')).finally(() => caja.classList.remove('cargando'));
      }
    }
    if (!sticker) caja.addEventListener('click', (e) => { e.stopPropagation(); abrirVisor(m); });
    return caja;
  }

  function videoEl(m) {
    const md = m.media;
    const gif = md.tipo === 'gif';
    const caja = el('div', 'md-img md-video');
    medidas(caja, md, 300, 340, m.text ? 250 : 0);
    const mini = miniUrl(md);
    if (mini) { const img = document.createElement('img'); img.alt = ''; img.src = mini; caja.appendChild(img); } else caja.classList.add('vacia');
    const play = el('span', 'md-play');
    play.innerHTML = ico('play');
    caja.appendChild(play);
    const etiqueta = gif ? 'GIF' : (md.segundos ? minSeg(md.segundos) : '');
    if (etiqueta) {
      const d = el('span', 'md-dur');
      if (!gif) d.innerHTML = ico('video');
      d.appendChild(document.createTextNode(etiqueta));
      caja.appendChild(d);
    }
    const reproducir = async () => {
      caja.classList.add('cargando');
      try {
        const ruta = await descargar(m);
        const v = document.createElement('video');
        v.src = assetUrl(ruta);
        v.playsInline = true;
        v.autoplay = true;
        if (gif) { v.muted = true; v.loop = true; } else v.controls = true;
        caja.replaceChildren(v);
        caja.classList.remove('vacia');
        caja.classList.add('reproduciendo');
      } catch (err) { toast(String(err)); } finally { caja.classList.remove('cargando'); }
    };
    caja.addEventListener('click', (e) => {
      e.stopPropagation();
      if (!gif) abrirVisor(m);
      else if (!caja.classList.contains('reproduciendo')) reproducir();
    });
    if (gif && (md.local || !md.bytes || md.bytes <= 4 * 1048576)) reproducir();
    return caja;
  }

  // Notas de voz recibidas que ya se escucharon en esta computadora (las demás se ven en verde).
  const OIDAS = new Set((() => { try { return JSON.parse(localStorage.getItem('wa-notas-oidas')) || []; } catch (e) { return []; } })());
  function marcarOida(id) {
    if (OIDAS.has(id)) return;
    OIDAS.add(id);
    localStorage.setItem('wa-notas-oidas', JSON.stringify([...OIDAS].slice(-3000)));
  }
  const VELOCIDADES = [1, 1.5, 2];
  const velTxt = (v) => `${v}×`;
  const velNota = () => (VELOCIDADES.includes(S.settings.velNota) ? S.settings.velNota : 1);
  // Forma de onda de 0 a 1: la que trae la nota (64 valores de 0 a 100) o la calculada del archivo.
  function ondaDe(m) {
    const md = m.media;
    if (md.onda) {
      try {
        const b = atob(md.onda);
        if (b.length) return Array.from(b, (c) => Math.min(100, c.charCodeAt(0)) / 100);
      } catch (e) { /* sin onda */ }
    }
    return S.ondas[m.id] || null;
  }
  // Reduce a n valores tomando el máximo de cada tramo, para no perder los picos.
  function comprimir(valores, n) {
    if (!valores.length) return [];
    return Array.from({ length: n }, (_, i) => {
      const a = Math.floor((i * valores.length) / n);
      const b = Math.max(a + 1, Math.floor(((i + 1) * valores.length) / n));
      return Math.max(...valores.slice(a, b));
    });
  }
  const ONDA_BARRAS = 42;
  function pintarOnda(pista, valores) {
    const barras = valores && valores.length ? comprimir(valores, ONDA_BARRAS).map((v) => Math.max(0.1, v)) : new Array(ONDA_BARRAS).fill(0.1);
    const viejas = pista.querySelectorAll('b');
    if (viejas.length === barras.length) { barras.forEach((v, i) => viejas[i].style.setProperty('--h', Math.round(v * 100) + '%')); return; }
    const punto = pista.querySelector('.md-onda-punto');
    for (const v of barras) {
      const b = document.createElement('b');
      b.style.setProperty('--h', Math.round(v * 100) + '%');
      pista.insertBefore(b, punto);
    }
  }
  // Notas sin onda (enviadas desde versiones anteriores o desde equipos que no la mandan): se calcula del archivo.
  const ondaCola = [];
  let ondaOcupado = false;
  function calcularOnda(m, ruta) {
    if (m.id in S.ondas || (m.media && m.media.onda) || ondaCola.some((x) => x.m.id === m.id)) return;
    ondaCola.push({ m, ruta });
    siguienteOnda();
  }
  async function siguienteOnda() {
    if (ondaOcupado || !ondaCola.length) return;
    ondaOcupado = true;
    const { m, ruta } = ondaCola.shift();
    try {
      const datos = await (await fetch(assetUrl(ruta))).arrayBuffer();
      const buf = await new OfflineAudioContext(1, 16000, 16000).decodeAudioData(datos);
      const c = buf.getChannelData(0);
      const n = 64, paso = Math.max(1, Math.floor(c.length / n));
      const tramos = [];
      for (let i = 0; i < n; i++) {
        let suma = 0, k = 0;
        for (let j = i * paso; j < Math.min(c.length, (i + 1) * paso); j++, k++) suma += c[j] * c[j];
        tramos.push(k ? Math.sqrt(suma / k) : 0);
      }
      const tope = Math.max(...tramos) || 1;
      S.ondas[m.id] = tramos.map((v) => Math.pow(v / tope, 0.7));
      document.querySelectorAll(`.bub[data-id="${CSS.escape(m.id)}"] .md-onda`).forEach((p) => pintarOnda(p, S.ondas[m.id]));
    } catch (e) { S.ondas[m.id] = null; }
    ondaOcupado = false;
    siguienteOnda();
  }
  // Al terminar una nota de voz sigue la siguiente si el mensaje de abajo también es nota.
  function siguienteNota(m) {
    const i = S.msgs.findIndex((x) => x.id === m.id);
    const sig = i >= 0 ? S.msgs[i + 1] : null;
    if (!sig || sig.eliminado || !sig.media || sig.media.tipo !== 'nota') return;
    const b = document.querySelector(`.bub[data-id="${CSS.escape(sig.id)}"] .md-audio-btn`);
    if (b) { b.scrollIntoView({ block: 'nearest', behavior: 'smooth' }); b.click(); }
  }

  function audioEl(m) {
    const md = m.media;
    const nota = md.tipo === 'nota';
    const oida = () => (m.from_me ? (m.estado || 0) >= 4 : !!(m._reproducida || OIDAS.has(m.id)));
    const caja = el('div', 'md-audio' + (nota ? ' nota' : '') + (nota && !m.from_me && !oida() ? ' no-oida' : ''));
    const btn = el('button', 'md-audio-btn');
    btn.type = 'button';
    btn.title = 'Reproducir';
    btn.innerHTML = ico('play');
    let pista, avance = null, punto = null;
    if (nota) {
      pista = el('div', 'md-onda');
      punto = el('i', 'md-onda-punto');
      pista.appendChild(punto);
      pintarOnda(pista, ondaDe(m));
      if (!md.onda && md.local) calcularOnda(m, md.local);
    } else {
      pista = el('div', 'md-audio-pista');
      avance = el('i');
      pista.appendChild(avance);
    }
    const total = md.segundos ? minSeg(md.segundos) : '';
    const tiempo = el('span', 'md-audio-tiempo', total);
    let lado, mic = null;
    if (nota) {
      // Foto de quien grabó con el micrófono: verde si no se ha escuchado, azul si ya.
      lado = el('div', 'md-audio-av');
      if (m.from_me) {
        const av = el('div', 'avatar');
        const url = S.fotoCuenta[S.perfil];
        if (url) { const img = document.createElement('img'); img.src = url; img.alt = ''; av.appendChild(img); } else av.innerHTML = ico('user');
        lado.appendChild(av);
      } else lado.appendChild(avatarEl(isGroup(m.chat) ? m.sender : m.chat));
      mic = el('span', 'md-audio-mic' + (oida() ? ' oida' : ''));
      mic.innerHTML = ico('mic');
      lado.appendChild(mic);
    } else {
      lado = el('span', 'md-audio-ic');
      lado.innerHTML = ico('music');
    }
    const vel = el('button', 'md-audio-vel', velTxt(velNota()));
    vel.type = 'button';
    vel.title = 'Velocidad de reproducción';
    vel.hidden = true;
    if (nota) caja.append(lado, vel, btn, pista, tiempo);
    else caja.append(btn, pista, tiempo, lado);
    let audio = null;
    const duracion = () => (audio && audio.duration && isFinite(audio.duration) ? audio.duration : md.segundos || 0);
    const avanzar = () => {
      if (!audio) return;
      const d = duracion();
      const f = d ? Math.min(1, audio.currentTime / d) : 0;
      if (nota) {
        const barras = pista.querySelectorAll('b');
        const k = Math.round(f * barras.length);
        barras.forEach((b, i) => b.classList.toggle('on', i < k));
        punto.style.left = f * 100 + '%';
      } else avance.style.width = f * 100 + '%';
      tiempo.textContent = minSeg(audio.currentTime);
    };
    const mostrarVel = (on) => { if (nota) { vel.hidden = !on; lado.hidden = on; } };
    let cargando = null;
    const cargar = () => {
      if (audio) return Promise.resolve(audio);
      if (cargando) return cargando;
      btn.classList.add('cargando');
      cargando = (async () => {
        try {
          const ruta = await descargar(m);
          if (nota && !md.onda) calcularOnda(m, ruta);
          const a = new Audio(assetUrl(ruta));
          a.preload = 'auto';
          a.addEventListener('timeupdate', avanzar);
          a.addEventListener('play', () => {
            if (nota) a.playbackRate = velNota();
            if (nota && !m.from_me && !oida()) {
              m._reproducida = true;
              marcarOida(m.id);
              invoke('marcar_reproducido', { perfil: S.perfil, chat: m.chat, id: m.id, autor: m.sender || '' }).catch(() => {});
            }
            if (nota && !m.from_me) { caja.classList.remove('no-oida'); if (mic) mic.classList.add('oida'); }
            if (S.audioActual && S.audioActual !== a) S.audioActual.pause();
            S.audioActual = a;
            btn.innerHTML = ico('pause');
            btn.title = 'Pausar';
            mostrarVel(true);
          });
          a.addEventListener('pause', () => { btn.innerHTML = ico('play'); btn.title = 'Reproducir'; });
          a.addEventListener('ended', () => {
            btn.innerHTML = ico('play');
            mostrarVel(false);
            if (nota) { pista.querySelectorAll('b.on').forEach((b) => b.classList.remove('on')); punto.style.left = '0%'; } else avance.style.width = '0%';
            tiempo.textContent = total;
            if (nota) siguienteNota(m);
          });
          audio = a;
          return a;
        } catch (err) {
          toast(String(err));
          return null;
        } finally {
          btn.classList.remove('cargando');
          cargando = null;
        }
      })();
      return cargando;
    };
    btn.addEventListener('click', async (e) => {
      e.stopPropagation();
      const a = await cargar();
      if (!a) return;
      if (a.paused) a.play().catch((err) => toast(String(err))); else a.pause();
    });
    // Clic o arrastre sobre la onda (o la barra): adelanta o regresa.
    const fraccion = (e) => { const r = pista.getBoundingClientRect(); return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)); };
    const ir = (a, f) => { const d = duracion(); if (d) { a.currentTime = Math.min(d - 0.05, d * f); avanzar(); } };
    let arrastre = false;
    pista.addEventListener('pointerdown', async (e) => {
      e.stopPropagation();
      e.preventDefault();
      const f = fraccion(e);
      try { pista.setPointerCapture(e.pointerId); } catch (err) { /* sin captura */ }
      arrastre = true;
      const a = await cargar();
      if (!a) return;
      if (a.readyState < 1) await new Promise((ok) => { a.addEventListener('loadedmetadata', ok, { once: true }); a.addEventListener('error', ok, { once: true }); });
      ir(a, f);
      if (a.paused) a.play().catch(() => {});
    });
    pista.addEventListener('pointermove', (e) => { if (arrastre && audio && audio.readyState >= 1) ir(audio, fraccion(e)); });
    const soltar = () => { arrastre = false; };
    pista.addEventListener('pointerup', soltar);
    pista.addEventListener('pointercancel', soltar);
    pista.addEventListener('click', (e) => e.stopPropagation());
    vel.addEventListener('click', (e) => {
      e.stopPropagation();
      const v = VELOCIDADES[(VELOCIDADES.indexOf(velNota()) + 1) % VELOCIDADES.length];
      S.settings.velNota = v;
      saveSettings();
      document.querySelectorAll('.md-audio-vel').forEach((x) => { x.textContent = velTxt(v); });
      if (audio) audio.playbackRate = v;
    });
    return caja;
  }

  function documentoEl(m) {
    const md = m.media;
    const nombre = md.nombre || 'Documento';
    const ext = (nombre.includes('.') ? nombre.split('.').pop() : (md.mime || '').split('/').pop() || '').toLowerCase().slice(0, 4);
    const caja = el('div', 'md-doc');
    if (md.miniatura) {
      const prev = el('div', 'md-doc-prev');
      const img = document.createElement('img');
      img.alt = '';
      img.src = miniUrl(md);
      prev.appendChild(img);
      caja.appendChild(prev);
    }
    const fila = el('div', 'md-doc-fila');
    const icono = el('div', 'md-doc-ico', (ext || 'doc').toUpperCase());
    icono.style.background = DOC_COLORES[ext] || '#64748b';
    const info = el('div', 'md-doc-info');
    info.appendChild(el('div', 'md-doc-nombre', nombre));
    const detalle = [ext ? ext.toUpperCase() : '', md.paginas ? `${md.paginas} página${md.paginas === 1 ? '' : 's'}` : '', tamTxt(md.bytes)].filter(Boolean).join(' · ');
    info.appendChild(el('div', 'md-doc-det', detalle));
    const estado = el('span', 'md-doc-estado');
    estado.innerHTML = ico(md.local ? 'ojo' : 'download');
    estado.title = md.local ? 'Ver' : 'Descargar y ver';
    fila.append(icono, info, estado);
    caja.appendChild(fila);
    caja.addEventListener('click', (e) => {
      e.stopPropagation();
      abrirVisor(m);
      if (!md.local) descargar(m).then(() => { estado.innerHTML = ico('ojo'); estado.title = 'Ver'; }).catch(() => {});
    });
    return caja;
  }

  function contactoEl(m) {
    const md = m.media;
    const caja = el('div', 'md-contacto');
    const av = el('div', 'avatar sm');
    av.innerHTML = ico('user');
    const info = el('div', 'md-doc-info');
    info.appendChild(el('div', 'md-doc-nombre', md.nombre || 'Contacto'));
    const tels = ((md.extra || '').match(/^TEL[^:\n]*:[^\n\r]+/gim) || []).map((l) => l.split(':').pop().trim());
    if (tels.length) info.appendChild(el('div', 'md-doc-det', tels.join(' · ')));
    caja.append(av, info);
    caja.addEventListener('click', (e) => {
      e.stopPropagation();
      if (tels[0] && navigator.clipboard) { navigator.clipboard.writeText(tels[0]).catch(() => {}); toast('Número copiado: ' + tels[0]); }
    });
    return caja;
  }

  function ubicacionEl(m) {
    const md = m.media;
    const caja = el('div', 'md-ubic');
    if (md.miniatura) {
      const img = document.createElement('img');
      img.alt = '';
      img.src = miniUrl(md);
      caja.appendChild(img);
    } else {
      const ph = el('div', 'md-ubic-ph');
      ph.innerHTML = ico('pin');
      caja.appendChild(ph);
    }
    caja.appendChild(el('div', 'md-ubic-nombre', md.nombre || 'Ubicación'));
    caja.addEventListener('click', (e) => { e.stopPropagation(); if (md.extra) openLink('https://www.google.com/maps?q=' + encodeURIComponent(md.extra)); });
    return caja;
  }

  function mediaEl(m) {
    switch (m.media.tipo) {
      case 'imagen': case 'sticker': return imagenEl(m);
      case 'video': case 'gif': return videoEl(m);
      case 'nota': case 'audio': return audioEl(m);
      case 'documento': return documentoEl(m);
      case 'contacto': return contactoEl(m);
      case 'ubicacion': return ubicacionEl(m);
      default: return el('div', 'md-doc-det', '📎 Archivo');
    }
  }

  // ---------- visor de fotos, videos y documentos ----------
  // Las fotos y los videos se ajustan a la pantalla. Las fotos se amplían con la rueda del ratón,
  // los botones o un clic, y se mueven arrastrando. Los documentos se ven dentro de la app (PDF, Word,
  // Excel, PowerPoint, texto y ZIP): los lectores están en ui/vendor y se cargan solo cuando hacen falta.
  const VISTA_IMAGEN = ['jpg', 'jpeg', 'jfif', 'png', 'gif', 'webp', 'bmp', 'avif', 'ico', 'svg'];
  const VISTA_VIDEO = ['mp4', 'm4v', 'webm', 'mov', 'ogv', 'mkv', '3gp'];
  const VISTA_AUDIO = ['mp3', 'm4a', 'aac', 'ogg', 'oga', 'opus', 'wav', 'flac', 'weba'];
  const VISTA_HOJA = ['xlsx', 'xlsm', 'xlsb', 'xls', 'ods', 'csv', 'tsv'];
  const VISTA_WORD = ['docx', 'docm', 'dotx', 'dotm'];
  const VISTA_PPT = ['pptx', 'pptm', 'ppsx', 'ppsm', 'potx'];
  const VISTA_TEXTO = ['txt', 'text', 'log', 'md', 'markdown', 'json', 'xml', 'html', 'htm', 'css', 'js', 'mjs', 'ts', 'ini', 'cfg',
    'conf', 'yaml', 'yml', 'toml', 'sql', 'py', 'rs', 'java', 'kt', 'c', 'h', 'cpp', 'hpp', 'cs', 'php', 'rb', 'go', 'swift', 'dart',
    'lua', 'sh', 'bat', 'cmd', 'ps1', 'srt', 'vtt', 'vcf', 'ics', 'tex', 'properties', 'reg', 'nfo'];
  // Más grande que esto (MB) ya no se previsualiza: se abre con la aplicación de Windows.
  const VISTA_MAX_MB = { pdf: 400, word: 80, hoja: 80, ppt: 200, zip: 300, texto: 60 };
  const ZOOM_PASOS = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5];
  const VM = { token: 0, m: null, perfil: null, ruta: null, zoom: null, limpiar: [], foco: null, detalle: '' };

  const extRuta = (r) => { const b = String(r || '').split(/[\\/]/).pop(); return b.includes('.') ? b.split('.').pop().toLowerCase() : ''; };
  const pasoZoom = (esc, dir) => (dir > 0
    ? ZOOM_PASOS.find((p) => p > esc + 0.01) || ZOOM_PASOS[ZOOM_PASOS.length - 1]
    : [...ZOOM_PASOS].reverse().find((p) => p < esc - 0.01) || ZOOM_PASOS[0]);
  // Un "clic" de la rueda acerca o aleja cerca de 16 %; el panel táctil lo hace más suave.
  const factorRueda = (e) => {
    const d = e.deltaMode === 1 ? e.deltaY * 33 : e.deltaMode === 2 ? e.deltaY * 400 : e.deltaY;
    return Math.min(2, Math.max(0.5, Math.exp(-d * 0.0017)));
  };

  const SCRIPTS = {};
  function cargarScript(src) {
    if (!SCRIPTS[src]) {
      SCRIPTS[src] = new Promise((ok, mal) => {
        const s = document.createElement('script');
        s.src = src;
        s.onload = () => ok();
        s.onerror = () => { delete SCRIPTS[src]; s.remove(); mal(new Error('No se pudo cargar el lector de documentos')); };
        document.head.appendChild(s);
      });
    }
    return SCRIPTS[src];
  }
  let PDFJS = null;
  function cargarPdfjs() {
    if (!PDFJS) {
      PDFJS = import('./vendor/pdfjs/pdf.min.mjs').then((lib) => {
        lib.GlobalWorkerOptions.workerSrc = new URL('vendor/pdfjs/pdf.worker.min.mjs', location.href).href;
        return lib;
      }, (e) => { PDFJS = null; throw e; });
    }
    return PDFJS;
  }
  async function leerBytes(ruta) {
    const r = await fetch(assetUrl(ruta));
    if (!r.ok) throw new Error(`No se pudo leer el archivo (${r.status})`);
    return r.arrayBuffer();
  }
  // Texto de un archivo: UTF-8 o UTF-16 si lo dice el archivo; si no es UTF-8 válido, Windows-1252 (el de Excel y el Bloc de notas viejos).
  function decodificarTexto(bytes) {
    if (bytes[0] === 0xff && bytes[1] === 0xfe) return new TextDecoder('utf-16le').decode(bytes.subarray(2));
    if (bytes[0] === 0xfe && bytes[1] === 0xff) return new TextDecoder('utf-16be').decode(bytes.subarray(2));
    const sinMarca = bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf ? bytes.subarray(3) : bytes;
    try { return new TextDecoder('utf-8', { fatal: true }).decode(sinMarca); } catch (e) { return new TextDecoder('windows-1252').decode(sinMarca); }
  }

  function visorDetalle(extra) {
    $('#visor-detalle').textContent = [VM.detalle, extra].filter(Boolean).join(' · ');
  }
  function visorPct(p) { $('#visor-pct').textContent = `${Math.round(p)} %`; }
  function visorZoom(ctl) {
    VM.zoom = ctl || null;
    $('#visor-zoom').hidden = !ctl;
    if (ctl) ctl.avisar();
  }
  function visorCargando(texto) {
    const c = el('div', 'visor-cargando');
    c.appendChild(el('div', 'visor-giro'));
    if (texto) c.appendChild(el('div', '', texto));
    return c;
  }
  function visorBoton(texto, primario, fn) {
    const b = el('button', 'visor-boton' + (primario ? ' primario' : ''), texto);
    b.type = 'button';
    b.addEventListener('click', (e) => { e.stopPropagation(); fn(); });
    return b;
  }
  function nombreVisor() {
    const md = VM.m.media;
    if (md.nombre) return md.nombre;
    if (md.tipo === 'imagen') return 'Foto';
    if (md.tipo === 'video') return 'Video';
    if (md.tipo === 'gif') return 'GIF';
    return VM.ruta ? String(VM.ruta).split(/[\\/]/).pop() : 'Archivo';
  }
  async function visorRutaLista() {
    if (!VM.m) throw new Error('No hay ningún archivo abierto');
    if (!VM.ruta) VM.ruta = await descargar(VM.m);
    return VM.ruta;
  }
  async function visorAbrirFuera() {
    try { const ruta = await visorRutaLista(); await invoke('abrir_archivo', { perfil: VM.perfil, ruta }); } catch (e) { toast(String(e)); }
  }
  async function visorMostrarCarpeta() {
    try { const ruta = await visorRutaLista(); await invoke('mostrar_en_carpeta', { perfil: VM.perfil, ruta }); } catch (e) { toast(String(e)); }
  }
  // Tarjeta para lo que no tiene vista previa o no se pudo mostrar: se abre con la aplicación de Windows.
  function visorAviso(titulo, texto, hayArchivo = true) {
    const md = VM.m.media;
    const nombre = nombreVisor();
    const ext = extRuta(VM.ruta || nombre);
    const caja = el('div', 'visor-aviso');
    const icono = el('div', 'visor-aviso-ico', (ext || 'doc').slice(0, 4).toUpperCase());
    icono.style.background = DOC_COLORES[ext] || '#64748b';
    caja.appendChild(icono);
    caja.appendChild(el('div', 'visor-aviso-nombre', nombre));
    if (md.bytes) caja.appendChild(el('div', 'visor-aviso-det', tamTxt(md.bytes)));
    caja.appendChild(el('div', 'visor-aviso-tx', titulo));
    if (texto) caja.appendChild(el('div', 'visor-aviso-sub', texto));
    const botones = el('div', 'visor-aviso-botones');
    if (hayArchivo) botones.append(visorBoton('Abrir con la aplicación predeterminada', true, visorAbrirFuera), visorBoton('Mostrar en carpeta', false, visorMostrarCarpeta));
    else { const m = VM.m; botones.append(visorBoton('Reintentar', true, () => abrirVisor(m))); }
    caja.appendChild(botones);
    visorZoom(null);
    $('#visor-cuerpo').replaceChildren(caja);
  }
  function visorLimpiar() {
    for (const f of VM.limpiar.splice(0)) { try { f(); } catch (e) { /* ya no importa */ } }
    const c = $('#visor-cuerpo');
    c.querySelectorAll('video, audio').forEach((v) => { try { v.pause(); v.removeAttribute('src'); v.load(); } catch (e) { /* nada */ } });
    c.replaceChildren();
    VM.zoom = null;
  }

  async function abrirVisor(m) {
    if (!m || !m.media) return;
    const token = ++VM.token;
    visorLimpiar();
    const md = m.media;
    VM.m = m;
    VM.perfil = S.perfil;
    VM.ruta = md.local || null;
    const quien = m.from_me ? 'Tú' : nameOf(isGroup(m.chat) ? m.sender : m.chat);
    const dl = dayLabel(m.ts);
    const cuando = `${dl === 'HOY' ? 'hoy' : dl === 'AYER' ? 'ayer' : dl} a las ${hhmm(m.ts)}`;
    const visual = ['imagen', 'video', 'gif'].includes(md.tipo);
    $('#visor-nombre').textContent = visual ? quien : md.nombre || 'Documento';
    VM.detalle = visual ? cuando : [quien, cuando, tamTxt(md.bytes)].filter(Boolean).join(' · ');
    visorDetalle('');
    visorZoom(null);
    const visor = $('#visor');
    if (visor.hidden) { VM.foco = document.activeElement; visor.hidden = false; }
    visor.focus({ preventScroll: true });
    const cuerpo = $('#visor-cuerpo');
    const vivo = () => token === VM.token && !visor.hidden;
    if (md.tipo === 'imagen') { vistaImagen(cuerpo, m, vivo); return; }
    if (md.tipo === 'video' || md.tipo === 'gif') { vistaVideo(cuerpo, m, vivo); return; }
    // Documentos (y audios o fotos mandados como archivo): se descargan y la vista depende de la extensión.
    cuerpo.replaceChildren(visorCargando(md.local ? 'Abriendo…' : md.bytes ? `Descargando ${tamTxt(md.bytes)}…` : 'Descargando…'));
    let ruta;
    try { ruta = await descargar(m); } catch (e) { if (vivo()) visorAviso('No se pudo descargar el archivo.', String(e), false); return; }
    if (!vivo()) return;
    VM.ruta = ruta;
    const ext = extRuta(ruta) || extRuta(md.nombre);
    const tipo = ext === 'pdf' ? 'pdf' : VISTA_WORD.includes(ext) ? 'word' : VISTA_HOJA.includes(ext) ? 'hoja' : VISTA_PPT.includes(ext) ? 'ppt'
      : ext === 'zip' ? 'zip' : VISTA_TEXTO.includes(ext) ? 'texto' : VISTA_IMAGEN.includes(ext) ? 'imagen'
        : VISTA_VIDEO.includes(ext) ? 'video' : VISTA_AUDIO.includes(ext) ? 'audio' : '';
    if (!tipo) { visorAviso('Este tipo de archivo no tiene vista previa.', 'Puedes abrirlo con la aplicación de Windows que le corresponde.'); return; }
    if (VISTA_MAX_MB[tipo] && md.bytes > VISTA_MAX_MB[tipo] * 1048576) { visorAviso('El archivo es muy grande para la vista previa.', 'Ábrelo con la aplicación predeterminada.'); return; }
    cuerpo.replaceChildren(visorCargando('Abriendo…'));
    try {
      if (tipo === 'imagen') vistaImagenArchivo(cuerpo, ruta, vivo);
      else if (tipo === 'video') vistaVideoArchivo(cuerpo, ruta, vivo, 0, 0, '', false);
      else if (tipo === 'audio') vistaAudio(cuerpo, ruta, vivo);
      else if (tipo === 'pdf') await vistaPdf(cuerpo, ruta, vivo);
      else if (tipo === 'word') await vistaWord(cuerpo, ruta, vivo);
      else if (tipo === 'hoja') await vistaHoja(cuerpo, ruta, ext, vivo);
      else if (tipo === 'ppt') await vistaPpt(cuerpo, ruta, vivo);
      else if (tipo === 'zip') await vistaZip(cuerpo, ruta, vivo);
      else await vistaTexto(cuerpo, ruta, ext, vivo);
    } catch (e) {
      if (!vivo()) return;
      console.warn('vista previa:', e);
      const clave = /encrypt|password|contraseña/i.test(String(e && e.message));
      visorAviso(clave ? 'Este archivo está protegido con contraseña.' : 'No se pudo mostrar la vista previa de este archivo.', 'Puedes abrirlo con la aplicación predeterminada.');
    }
  }
  function cerrarVisor() {
    VM.token++;
    visorLimpiar();
    $('#visor').hidden = true;
    VM.m = null;
    VM.ruta = null;
    // El foco regresa a donde estaba; si no había nada (se abrió con un clic), a la caja para escribir.
    const f = VM.foco;
    VM.foco = null;
    const caja = $('#input');
    if (f && f.isConnected && f !== document.body && typeof f.focus === 'function') f.focus({ preventScroll: true });
    else if (S.current && caja && !caja.disabled && caja.offsetParent) caja.focus({ preventScroll: true });
  }

  // Foto ampliable. El tamaño "ajustado" cabe completo en la pantalla (sin agrandar fotos pequeñas);
  // desde ahí se acerca hasta 4 veces el tamaño real, centrado en el puntero.
  function escenaImagen(cuerpo) {
    const escena = el('div', 'visor-escena');
    const img = document.createElement('img');
    img.className = 'visor-img';
    img.alt = '';
    img.draggable = false;
    escena.appendChild(img);
    cuerpo.replaceChildren(escena);
    const z = { nw: 0, nh: 0, esc: 1, fit: 1, x: 0, y: 0, ajustada: true };
    const MARGEN = 24;
    const maximo = () => Math.max(4, z.fit * 4);
    function calcular() {
      const W = escena.clientWidth, H = escena.clientHeight;
      z.fit = z.nw && z.nh ? Math.max(0.02, Math.min(1, (W - MARGEN * 2) / z.nw, (H - MARGEN * 2) / z.nh)) : 1;
    }
    function limitar() {
      const W = escena.clientWidth, H = escena.clientHeight;
      const w = z.nw * z.esc, h = z.nh * z.esc;
      z.x = w <= W ? (W - w) / 2 : Math.min(0, Math.max(W - w, z.x));
      z.y = h <= H ? (H - h) / 2 : Math.min(0, Math.max(H - h, z.y));
    }
    function pintar() {
      if (!z.nw) return;
      img.style.width = `${z.nw * z.esc}px`;
      img.style.height = `${z.nh * z.esc}px`;
      img.style.transform = `translate(${z.x}px, ${z.y}px)`;
      escena.classList.toggle('ampliada', !z.ajustada);
      escena.classList.toggle('ampliable', z.ajustada);
      ctl.avisar();
    }
    function ajustar() { calcular(); z.esc = z.fit; z.ajustada = true; limitar(); pintar(); }
    function zoomA(nueva, cx, cy) {
      if (!z.nw) return;
      if (cx == null) { cx = escena.clientWidth / 2; cy = escena.clientHeight / 2; }
      nueva = Math.min(maximo(), Math.max(z.fit, nueva));
      const k = nueva / z.esc;
      z.x = cx - (cx - z.x) * k;
      z.y = cy - (cy - z.y) * k;
      z.esc = nueva;
      z.ajustada = z.esc <= z.fit * 1.001;
      limitar();
      pintar();
    }
    const ctl = {
      mas: () => zoomA(z.esc * 1.25),
      menos: () => zoomA(z.esc / 1.25),
      ajustar,
      avisar: () => visorPct(z.esc * 100),
    };
    function medidas(w, h) {
      if (!w || !h) return;
      const nuevas = w !== z.nw || h !== z.nh;
      z.nw = w;
      z.nh = h;
      if (nuevas || z.ajustada) ajustar(); else { calcular(); limitar(); pintar(); }
    }
    escena.addEventListener('wheel', (e) => {
      e.preventDefault();
      const r = escena.getBoundingClientRect();
      zoomA(z.esc * factorRueda(e), e.clientX - r.left, e.clientY - r.top);
    }, { passive: false });
    // Arrastrar mueve la foto ampliada; dos dedos la acercan (pantallas táctiles).
    const punteros = new Map();
    let arrastre = null, pellizco = null;
    escena.addEventListener('pointerdown', (e) => {
      if (e.pointerType === 'mouse' && e.button !== 0) return;
      punteros.set(e.pointerId, { x: e.clientX, y: e.clientY });
      try { escena.setPointerCapture(e.pointerId); } catch (err) { /* nada */ }
      if (punteros.size === 1) arrastre = { sx: e.clientX, sy: e.clientY, x0: z.x, y0: z.y, movido: false, enImg: e.target === img };
      else if (punteros.size === 2) {
        const [a, b] = [...punteros.values()];
        pellizco = { d: Math.hypot(a.x - b.x, a.y - b.y), esc: z.esc };
        arrastre = null;
      }
    });
    escena.addEventListener('pointermove', (e) => {
      const p = punteros.get(e.pointerId);
      if (!p) return;
      p.x = e.clientX;
      p.y = e.clientY;
      if (pellizco && punteros.size >= 2) {
        const [a, b] = [...punteros.values()];
        const r = escena.getBoundingClientRect();
        if (pellizco.d > 0) zoomA(pellizco.esc * (Math.hypot(a.x - b.x, a.y - b.y) / pellizco.d), (a.x + b.x) / 2 - r.left, (a.y + b.y) / 2 - r.top);
        return;
      }
      if (!arrastre) return;
      const dx = e.clientX - arrastre.sx, dy = e.clientY - arrastre.sy;
      if (!arrastre.movido && Math.hypot(dx, dy) > 4) { arrastre.movido = true; if (!z.ajustada) escena.classList.add('moviendo'); }
      if (arrastre.movido && !z.ajustada) { z.x = arrastre.x0 + dx; z.y = arrastre.y0 + dy; limitar(); pintar(); }
    });
    const soltar = (e) => {
      if (!punteros.has(e.pointerId)) return;
      punteros.delete(e.pointerId);
      escena.classList.remove('moviendo');
      if (pellizco) { if (punteros.size < 2) pellizco = null; arrastre = null; return; }
      const a = arrastre;
      arrastre = null;
      if (!a || a.movido || e.type === 'pointercancel') return;
      // Un clic sin arrastrar: sobre la foto acerca o regresa al ajuste; fuera de ella cierra el visor.
      if (a.enImg) {
        const r = escena.getBoundingClientRect();
        if (z.ajustada) zoomA(Math.max(1, z.fit * 2.5), e.clientX - r.left, e.clientY - r.top); else ajustar();
      } else cerrarVisor();
    };
    escena.addEventListener('pointerup', soltar);
    escena.addEventListener('pointercancel', soltar);
    const ro = new ResizeObserver(() => { if (z.ajustada) ajustar(); else { calcular(); limitar(); pintar(); } });
    ro.observe(escena);
    VM.limpiar.push(() => ro.disconnect());
    return { img, medidas, ctl };
  }
  function vistaImagen(cuerpo, m, vivo) {
    const md = m.media;
    const z = escenaImagen(cuerpo);
    visorZoom(z.ctl);
    const mini = miniUrl(md);
    if (!md.local && mini && md.ancho && md.alto) { z.img.src = mini; z.img.classList.add('borrosa'); z.medidas(md.ancho, md.alto); }
    const cargar = (ruta, aviso) => {
      VM.ruta = ruta;
      const nueva = new Image();
      nueva.onload = () => {
        if (!vivo()) return;
        if (aviso) aviso.remove();
        z.img.src = nueva.src;
        z.img.classList.remove('borrosa');
        z.medidas(nueva.naturalWidth || md.ancho || 800, nueva.naturalHeight || md.alto || 600);
      };
      nueva.onerror = () => { if (vivo()) visorAviso('No se pudo mostrar la foto.', ''); };
      nueva.src = assetUrl(ruta);
    };
    if (md.local) { cargar(md.local); return; }
    const aviso = visorCargando(md.bytes ? `Descargando ${tamTxt(md.bytes)}…` : 'Descargando…');
    cuerpo.appendChild(aviso);
    descargar(m).then((ruta) => { if (vivo()) cargar(ruta, aviso); }, (e) => { if (vivo()) visorAviso('No se pudo descargar la foto.', String(e), false); });
  }
  function vistaImagenArchivo(cuerpo, ruta, vivo) {
    const nueva = new Image();
    nueva.onload = () => {
      if (!vivo()) return;
      const z = escenaImagen(cuerpo);
      z.img.src = nueva.src;
      visorZoom(z.ctl);
      z.medidas(nueva.naturalWidth || 800, nueva.naturalHeight || 600);
    };
    nueva.onerror = () => { if (vivo()) visorAviso('Esta imagen no se puede mostrar aquí.', 'Puedes abrirla con la aplicación predeterminada.'); };
    nueva.src = assetUrl(ruta);
  }
  function vistaVideo(cuerpo, m, vivo) {
    const md = m.media;
    const gif = md.tipo === 'gif';
    if (md.local) { vistaVideoArchivo(cuerpo, md.local, vivo, md.ancho, md.alto, miniUrl(md), gif); return; }
    const v = vistaVideoArchivo(cuerpo, null, vivo, md.ancho, md.alto, miniUrl(md), gif);
    const aviso = visorCargando(md.bytes ? `Descargando ${tamTxt(md.bytes)}…` : 'Descargando…');
    cuerpo.appendChild(aviso);
    descargar(m).then((ruta) => {
      if (!vivo()) return;
      aviso.remove();
      VM.ruta = ruta;
      v.src = assetUrl(ruta);
    }, (e) => { if (vivo()) visorAviso('No se pudo descargar el video.', String(e), false); });
  }
  // Video centrado y ajustado a la pantalla (los pequeños se agrandan hasta el doble).
  function vistaVideoArchivo(cuerpo, ruta, vivo, ancho, alto, poster, gif) {
    const escena = el('div', 'visor-escena visor-escena-video');
    const v = document.createElement('video');
    v.className = 'visor-video';
    v.playsInline = true;
    v.autoplay = true;
    if (gif) { v.muted = true; v.loop = true; } else v.controls = true;
    if (poster) v.poster = poster;
    escena.appendChild(v);
    cuerpo.replaceChildren(escena);
    let vw = ancho || 0, vh = alto || 0;
    const ajustar = () => {
      if (!vw || !vh) return;
      const k = Math.min((escena.clientWidth - 48) / vw, (escena.clientHeight - 48) / vh, 2);
      v.style.width = `${Math.max(2, Math.floor(vw * k))}px`;
      v.style.height = `${Math.max(2, Math.floor(vh * k))}px`;
    };
    v.addEventListener('loadedmetadata', () => { if (v.videoWidth && v.videoHeight) { vw = v.videoWidth; vh = v.videoHeight; ajustar(); } });
    v.addEventListener('error', () => { if (vivo() && v.getAttribute('src')) visorAviso('Este video no se puede reproducir aquí.', 'Puedes abrirlo con la aplicación predeterminada.'); });
    if (gif) v.addEventListener('click', () => { if (v.paused) v.play().catch(() => {}); else v.pause(); });
    escena.addEventListener('click', (e) => { if (e.target === escena) cerrarVisor(); });
    const ro = new ResizeObserver(ajustar);
    ro.observe(escena);
    VM.limpiar.push(() => ro.disconnect());
    ajustar();
    if (ruta) { VM.ruta = ruta; v.src = assetUrl(ruta); }
    return v;
  }
  function vistaAudio(cuerpo, ruta, vivo) {
    if (S.audioActual) S.audioActual.pause();
    const caja = el('div', 'visor-aviso visor-audio');
    const ic = el('div', 'visor-audio-ic');
    ic.innerHTML = ico('music');
    const a = document.createElement('audio');
    a.controls = true;
    a.autoplay = true;
    a.addEventListener('error', () => { if (vivo() && a.getAttribute('src')) visorAviso('Este audio no se puede reproducir aquí.', 'Puedes abrirlo con la aplicación predeterminada.'); });
    caja.append(ic, el('div', 'visor-aviso-nombre', nombreVisor()), a);
    cuerpo.replaceChildren(caja);
    a.src = assetUrl(ruta);
  }

  // Zoom de documentos que son HTML (Word, Excel, PowerPoint, texto, ZIP): Ctrl + rueda, botones o teclas.
  function zoomCss(cont, objetivo, inicial) {
    let esc = 1, auto = true;
    const aplicar = (nueva, ax, ay, esAuto = false) => {
      nueva = Math.min(5, Math.max(0.25, nueva));
      auto = esAuto;
      if (ax == null) { ax = cont.clientWidth / 2; ay = cont.clientHeight / 2; }
      const fx = (cont.scrollLeft + ax) / Math.max(1, cont.scrollWidth);
      const fy = (cont.scrollTop + ay) / Math.max(1, cont.scrollHeight);
      esc = nueva;
      objetivo.style.zoom = String(esc);
      cont.scrollLeft = fx * cont.scrollWidth - ax;
      cont.scrollTop = fy * cont.scrollHeight - ay;
      ctl.avisar();
    };
    const ctl = {
      mas: () => aplicar(pasoZoom(esc, 1)),
      menos: () => aplicar(pasoZoom(esc, -1)),
      ajustar: () => aplicar(inicial(), null, null, true),
      avisar: () => visorPct(esc * 100),
    };
    cont.addEventListener('wheel', (e) => {
      if (!e.ctrlKey) return;
      e.preventDefault();
      const r = cont.getBoundingClientRect();
      aplicar(esc * factorRueda(e), e.clientX - r.left, e.clientY - r.top);
    }, { passive: false });
    const ro = new ResizeObserver(() => { if (auto) aplicar(inicial(), null, null, true); });
    ro.observe(cont);
    VM.limpiar.push(() => ro.disconnect());
    aplicar(inicial(), null, null, true);
    return ctl;
  }

  // PDF: páginas una debajo de otra; solo se dibujan las que están a la vista (y se sueltan las lejanas).
  const PDF_CSS = 96 / 72;
  const PDF_MAX_PX = 16777216;
  async function vistaPdf(cuerpo, ruta, vivo) {
    const lib = await cargarPdfjs();
    const datos = await leerBytes(ruta);
    if (!vivo()) return;
    const url = (p) => new URL(p, location.href).href;
    const tarea = lib.getDocument({
      data: new Uint8Array(datos),
      cMapUrl: url('vendor/pdfjs/cmaps/'),
      cMapPacked: true,
      standardFontDataUrl: url('vendor/pdfjs/standard_fonts/'),
      wasmUrl: url('vendor/pdfjs/wasm/'),
      iccUrl: url('vendor/pdfjs/iccs/'),
      // Fuentes, tablas y decodificadores los pide la página (no el worker): así siempre los sirve Tauri.
      useWorkerFetch: false,
      enableXfa: false,
      verbosity: 0,
    });
    VM.limpiar.push(() => { tarea.destroy().catch(() => {}); });
    tarea.onPassword = (responder, motivo) => {
      if (vivo()) pedirClavePdf(cuerpo, responder, motivo === lib.PasswordResponses.INCORRECT_PASSWORD);
    };
    const doc = await tarea.promise;
    if (!vivo()) return;
    const n = doc.numPages;
    const p1 = await doc.getPage(1);
    if (!vivo()) return;
    const v1 = p1.getViewport({ scale: 1 });
    const cont = el('div', 'visor-doc');
    cont.tabIndex = -1;
    const pila = el('div', 'visor-paginas');
    cont.appendChild(pila);
    const paginas = [];
    for (let i = 1; i <= n; i++) {
      const div = el('div', 'visor-pagina');
      div.dataset.n = String(i);
      pila.appendChild(div);
      paginas.push({ n: i, div, w: v1.width, h: v1.height, page: i === 1 ? p1 : null, hecha: 0, tarea: null, lienzo: null });
    }
    cuerpo.replaceChildren(cont);
    let esc = 1, auto = true, esperar = false, tRender = 0, ocupado = false;
    const escAuto = () => Math.max(0.25, Math.min(1, (cont.clientWidth - 48) / (v1.width * PDF_CSS)));
    const tamano = (p) => { p.div.style.width = `${Math.round(p.w * PDF_CSS * esc)}px`; p.div.style.height = `${Math.round(p.h * PDF_CSS * esc)}px`; };
    const paginaEn = (y) => {
      let lo = 0, hi = paginas.length - 1;
      while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (paginas[mid].div.offsetTop <= y) lo = mid; else hi = mid - 1; }
      return paginas[lo];
    };
    const distancia = (p) => Math.abs(p.div.offsetTop + p.div.offsetHeight / 2 - (cont.scrollTop + cont.clientHeight / 2));
    const renderizadas = new Set();
    const visibles = new Set();
    function medir(p) {
      const vp = p.page.getViewport({ scale: 1 });
      if (Math.abs(vp.width - p.w) < 0.5 && Math.abs(vp.height - p.h) < 0.5) return;
      const antes = p.div.offsetHeight;
      const arriba = p.div.offsetTop + antes <= cont.scrollTop;
      p.w = vp.width;
      p.h = vp.height;
      tamano(p);
      if (arriba) cont.scrollTop += p.div.offsetHeight - antes;
    }
    function soltarPagina(p) {
      if (p.tarea) { try { p.tarea.cancel(); } catch (e) { /* nada */ } p.tarea = null; }
      if (p.lienzo) { p.lienzo.width = 0; p.lienzo.height = 0; p.lienzo.remove(); p.lienzo = null; }
      p.hecha = 0;
      renderizadas.delete(p);
      if (p.page) p.page.cleanup();
    }
    async function dibujar(p) {
      const escala = esc;
      p.hecha = escala;
      try {
        if (!p.page) { p.page = await doc.getPage(p.n); if (!vivo()) return; medir(p); }
        const base = p.page.getViewport({ scale: 1 });
        let k = escala * PDF_CSS * (window.devicePixelRatio || 1);
        if (base.width * base.height * k * k > PDF_MAX_PX) k = Math.sqrt(PDF_MAX_PX / (base.width * base.height));
        const vp = p.page.getViewport({ scale: k });
        const lienzo = document.createElement('canvas');
        lienzo.width = Math.max(1, Math.floor(vp.width));
        lienzo.height = Math.max(1, Math.floor(vp.height));
        p.tarea = p.page.render({ canvasContext: lienzo.getContext('2d', { alpha: false }), viewport: vp });
        await p.tarea.promise;
        p.tarea = null;
        if (!vivo() || escala !== esc) { lienzo.width = 0; return; }
        if (p.lienzo) { p.lienzo.width = 0; p.lienzo.remove(); }
        p.lienzo = lienzo;
        p.div.replaceChildren(lienzo);
        p.div.classList.remove('fallo');
        renderizadas.add(p);
      } catch (e) {
        p.tarea = null;
        if (e && e.name === 'RenderingCancelledException') return;
        if (vivo()) p.div.classList.add('fallo');
      }
    }
    async function programar() {
      if (ocupado) return;
      ocupado = true;
      try {
        for (;;) {
          if (!vivo() || esperar) return;
          const p = [...visibles].filter((x) => x.hecha !== esc && !x.tarea).sort((a, b) => distancia(a) - distancia(b))[0];
          if (!p) break;
          await dibujar(p);
        }
        if (renderizadas.size > 12) {
          [...renderizadas].filter((p) => !visibles.has(p)).sort((a, b) => distancia(b) - distancia(a))
            .slice(0, renderizadas.size - 12).forEach(soltarPagina);
        }
      } finally { ocupado = false; }
    }
    function ponerEscala(nueva, ax, ay, esAuto = false) {
      nueva = Math.min(5, Math.max(0.25, nueva));
      auto = esAuto;
      if (Math.abs(nueva - esc) < 0.0005) { ctl.avisar(); return; }
      if (ax == null) { ax = cont.clientWidth / 2; ay = cont.clientHeight / 2; }
      const p = paginaEn(cont.scrollTop + ay);
      const fy = (cont.scrollTop + ay - p.div.offsetTop) / Math.max(1, p.div.offsetHeight);
      const fx = (cont.scrollLeft + ax - p.div.offsetLeft) / Math.max(1, p.div.offsetWidth);
      esc = nueva;
      for (const q of paginas) { tamano(q); if (q.tarea) { try { q.tarea.cancel(); } catch (e) { /* nada */ } } }
      cont.scrollTop = p.div.offsetTop + fy * p.div.offsetHeight - ay;
      cont.scrollLeft = p.div.offsetLeft + fx * p.div.offsetWidth - ax;
      ctl.avisar();
      // Se vuelve a dibujar con nitidez cuando el zoom se detiene un momento.
      esperar = true;
      clearTimeout(tRender);
      tRender = setTimeout(() => { esperar = false; programar(); }, 160);
    }
    const ctl = {
      mas: () => ponerEscala(pasoZoom(esc, 1)),
      menos: () => ponerEscala(pasoZoom(esc, -1)),
      ajustar: () => ponerEscala(escAuto(), null, null, true),
      avisar: () => visorPct(esc * 100),
    };
    cont.addEventListener('wheel', (e) => {
      if (!e.ctrlKey) return;
      e.preventDefault();
      const r = cont.getBoundingClientRect();
      ponerEscala(esc * factorRueda(e), e.clientX - r.left, e.clientY - r.top);
    }, { passive: false });
    let marco = 0;
    const indicar = () => { marco = 0; if (vivo()) visorDetalle(n > 1 ? `Página ${paginaEn(cont.scrollTop + cont.clientHeight / 3).n} de ${n}` : '1 página'); };
    cont.addEventListener('scroll', () => { if (!marco) marco = requestAnimationFrame(indicar); }, { passive: true });
    const io = new IntersectionObserver((ents) => {
      for (const e of ents) { const p = paginas[Number(e.target.dataset.n) - 1]; if (e.isIntersecting) visibles.add(p); else visibles.delete(p); }
      programar();
    }, { root: cont, rootMargin: '600px 0px' });
    const ro = new ResizeObserver(() => { if (auto) ponerEscala(escAuto(), null, null, true); });
    VM.limpiar.push(() => { io.disconnect(); ro.disconnect(); clearTimeout(tRender); if (marco) cancelAnimationFrame(marco); });
    esc = escAuto();
    paginas.forEach(tamano);
    visorZoom(ctl);
    indicar();
    paginas.forEach((p) => io.observe(p.div));
    ro.observe(cont);
    cont.focus({ preventScroll: true });
    // Medidas reales de cada página (pueden variar), sin detener la vista.
    for (const p of paginas.slice(0, 3000)) {
      if (!vivo()) return;
      if (p.page) continue;
      try { p.page = await doc.getPage(p.n); } catch (e) { continue; }
      if (!vivo()) return;
      medir(p);
    }
  }
  function pedirClavePdf(cuerpo, responder, incorrecta) {
    const caja = el('form', 'visor-aviso visor-clave');
    const ic = el('div', 'visor-audio-ic');
    ic.innerHTML = ico('lock');
    caja.appendChild(ic);
    caja.appendChild(el('div', 'visor-aviso-nombre', nombreVisor()));
    caja.appendChild(el('div', 'visor-aviso-tx', incorrecta ? 'La contraseña no es correcta. Intenta de nuevo.' : 'Este PDF está protegido con contraseña.'));
    const entrada = document.createElement('input');
    entrada.type = 'password';
    entrada.placeholder = 'Contraseña del PDF';
    entrada.autocomplete = 'off';
    const botones = el('div', 'visor-aviso-botones');
    const abrir = el('button', 'visor-boton primario', 'Abrir');
    abrir.type = 'submit';
    botones.append(abrir, visorBoton('Abrir con la aplicación predeterminada', false, visorAbrirFuera));
    caja.append(entrada, botones);
    caja.addEventListener('submit', (e) => {
      e.preventDefault();
      if (!entrada.value) return;
      cuerpo.replaceChildren(visorCargando('Abriendo…'));
      responder(entrada.value);
    });
    visorZoom(null);
    cuerpo.replaceChildren(caja);
    entrada.focus();
  }

  // Word (.docx): páginas como en Word. Va dentro de una sombra (shadow DOM) para que sus estilos
  // e identificadores no se mezclen con los de la app; los enlaces se abren en el navegador.
  async function vistaWord(cuerpo, ruta, vivo) {
    await cargarScript('vendor/jszip.min.js');
    await cargarScript('vendor/docx-preview.min.js');
    const datos = await leerBytes(ruta);
    if (!vivo()) return;
    const anfitrion = el('div', 'visor-docx');
    const sombra = anfitrion.attachShadow({ mode: 'open' });
    const base = document.createElement('style');
    base.textContent = ':host{display:block}'
      + '.docx-wrapper{background:transparent!important;display:block!important;padding:18px 24px 40px!important;width:max-content;min-width:100%;box-sizing:border-box}'
      + '.docx-wrapper>section.docx{margin:0 auto 18px!important;box-shadow:0 6px 28px rgba(0,0,0,.5)!important}';
    const estilos = document.createElement('div');
    const hojas = document.createElement('div');
    sombra.append(base, estilos, hojas);
    await window.docx.renderAsync(datos, hojas, estilos, {
      className: 'docx', inWrapper: true, ignoreWidth: false, ignoreHeight: false, ignoreFonts: false, breakPages: true,
      ignoreLastRenderedPageBreak: true, experimental: false, trimXmlDeclaration: true, useBase64URL: true,
      renderHeaders: true, renderFooters: true, renderFootnotes: true, renderEndnotes: true, renderComments: false, debug: false,
    });
    if (!vivo()) return;
    // Solo imágenes que vienen dentro del documento (nada de internet).
    const limpiarImgs = () => sombra.querySelectorAll('img').forEach((i) => { if (!/^(data|blob):/i.test(i.getAttribute('src') || '')) i.removeAttribute('src'); });
    limpiarImgs();
    const vigia = new MutationObserver(limpiarImgs);
    vigia.observe(sombra, { subtree: true, childList: true, attributes: true, attributeFilter: ['src'] });
    VM.limpiar.push(() => vigia.disconnect());
    sombra.addEventListener('click', (e) => {
      const a = e.target.closest && e.target.closest('a[href]');
      if (!a) return;
      e.preventDefault();
      const href = a.getAttribute('href') || '';
      if (/^https?:\/\//i.test(href)) openLink(href);
      else if (href.startsWith('#') && href.length > 1) {
        const id = decodeURIComponent(href.slice(1));
        const t = sombra.getElementById(id) || sombra.querySelector(`[name="${CSS.escape(id)}"]`);
        if (t) t.scrollIntoView({ block: 'start' });
      }
    });
    const cont = el('div', 'visor-doc');
    cont.tabIndex = -1;
    cont.appendChild(anfitrion);
    cuerpo.replaceChildren(cont);
    const pagina = sombra.querySelector('section.docx');
    const ancho = (pagina && pagina.offsetWidth) || 816;
    visorZoom(zoomCss(cont, anfitrion, () => Math.max(0.25, Math.min(1, (cont.clientWidth - 48) / ancho))));
    const total = sombra.querySelectorAll('section.docx').length;
    visorDetalle(total > 1 ? `${total} páginas` : '');
    cont.focus({ preventScroll: true });
  }

  // Excel, LibreOffice y CSV: una tabla por hoja, con letras de columna, números de fila y pestañas abajo.
  async function vistaHoja(cuerpo, ruta, ext, vivo) {
    await cargarScript('vendor/xlsx.full.min.js');
    const datos = new Uint8Array(await leerBytes(ruta));
    if (!vivo()) return;
    const X = window.XLSX;
    const FILAS = 1000, COLS = 120;
    let libro;
    if (ext === 'csv' || ext === 'tsv') {
      const op = { type: 'string', raw: true, sheetRows: FILAS };
      if (ext === 'tsv') op.FS = '\t';
      libro = X.read(decodificarTexto(datos), op);
    } else {
      libro = X.read(datos, { type: 'array', sheetRows: FILAS, cellDates: true, dateNF: 'dd/mm/yyyy', cellHTML: false, cellFormula: false, cellStyles: false });
    }
    if (!vivo()) return;
    const info = (libro.Workbook && libro.Workbook.Sheets) || [];
    const nombres = libro.SheetNames.filter((_, i) => !(info[i] && info[i].Hidden));
    if (!nombres.length) throw new Error('El libro no tiene hojas visibles');
    const caja = el('div', 'visor-libro');
    const cont = el('div', 'visor-libro-scroll');
    cont.tabIndex = -1;
    const marco = el('div', 'visor-hoja');
    cont.appendChild(marco);
    const pestanas = el('div', 'visor-pestanas');
    caja.append(cont, pestanas);
    const pareceNumero = /^[-+]?[$€]?\s?\d[\d,]*(\.\d+)?%?$/;
    function pintar(nombre) {
      pestanas.querySelectorAll('button').forEach((b) => b.classList.toggle('on', b.dataset.h === nombre));
      const ws = libro.Sheets[nombre];
      if (!ws || !ws['!ref']) { marco.replaceChildren(el('div', 'visor-hoja-vacia', 'Esta hoja está vacía.')); visorDetalle(''); return; }
      const rango = X.utils.decode_range(ws['!ref']);
      const r1 = Math.min(rango.e.r, rango.s.r + FILAS - 1), c1 = Math.min(rango.e.c, rango.s.c + COLS - 1);
      const tapadas = new Set(), uniones = new Map();
      for (const u of ws['!merges'] || []) {
        if (u.s.r > r1 || u.s.c > c1 || u.e.r < rango.s.r || u.e.c < rango.s.c) continue;
        uniones.set(`${u.s.r},${u.s.c}`, u);
        for (let r = u.s.r; r <= Math.min(u.e.r, r1); r++) for (let c = u.s.c; c <= Math.min(u.e.c, c1); c++) if (r !== u.s.r || c !== u.s.c) tapadas.add(`${r},${c}`);
      }
      const tabla = el('table', 'visor-tabla');
      const cab = document.createElement('thead');
      const fc = document.createElement('tr');
      fc.appendChild(el('th', 'esq'));
      for (let c = rango.s.c; c <= c1; c++) {
        const th = el('th', '', X.utils.encode_col(c));
        const col = ws['!cols'] && ws['!cols'][c];
        if (col && col.wpx) th.style.minWidth = `${Math.min(400, Math.round(col.wpx))}px`;
        fc.appendChild(th);
      }
      cab.appendChild(fc);
      tabla.appendChild(cab);
      const cuerpoT = document.createElement('tbody');
      for (let r = rango.s.r; r <= r1; r++) {
        const tr = document.createElement('tr');
        tr.appendChild(el('th', '', String(r + 1)));
        for (let c = rango.s.c; c <= c1; c++) {
          const k = `${r},${c}`;
          if (tapadas.has(k)) continue;
          const td = document.createElement('td');
          const cel = ws[X.utils.encode_cell({ r, c })];
          if (cel) {
            const v = cel.v instanceof Date ? cel.v.toLocaleDateString('es-MX', { timeZone: 'UTC' }) : cel.v;
            const t = cel.t === 'b' ? (cel.v ? 'VERDADERO' : 'FALSO') : cel.w != null ? String(cel.w) : v != null ? String(v) : '';
            td.textContent = t;
            if (cel.t === 'n' || cel.t === 'd' || (cel.t === 's' && pareceNumero.test(t.trim()))) td.className = 'num';
            else if (cel.t === 'e') td.className = 'err';
            if (t.length > 40) td.title = t;
          }
          const u = uniones.get(k);
          if (u) { td.rowSpan = Math.min(u.e.r, r1) - r + 1; td.colSpan = Math.min(u.e.c, c1) - c + 1; }
          tr.appendChild(td);
        }
        cuerpoT.appendChild(tr);
      }
      tabla.appendChild(cuerpoT);
      marco.replaceChildren(tabla);
      cont.scrollTop = 0;
      cont.scrollLeft = 0;
      const total = ws['!fullref'] ? X.utils.decode_range(ws['!fullref']) : rango;
      const partes = [];
      if (total.e.r > r1) partes.push(`las primeras ${r1 - rango.s.r + 1} filas`);
      if (total.e.c > c1) partes.push(`las primeras ${c1 - rango.s.c + 1} columnas`);
      visorDetalle(partes.length ? `Se muestran ${partes.join(' y ')}` : '');
    }
    for (const h of nombres) {
      const b = el('button', '', h);
      b.type = 'button';
      b.dataset.h = h;
      b.addEventListener('click', () => pintar(h));
      pestanas.appendChild(b);
    }
    pestanas.hidden = nombres.length < 2;
    cuerpo.replaceChildren(caja);
    pintar(nombres[0]);
    visorZoom(zoomCss(cont, marco, () => 1));
    cont.focus({ preventScroll: true });
  }

  // PowerPoint (.pptx): cada diapositiva con su título, textos, tablas e imágenes, en orden.
  // Es una vista del contenido; el diseño exacto se ve abriéndola en PowerPoint.
  async function vistaPpt(cuerpo, ruta, vivo) {
    await cargarScript('vendor/jszip.min.js');
    const datos = await leerBytes(ruta);
    if (!vivo()) return;
    const zip = await window.JSZip.loadAsync(datos);
    const P_NS = 'http://schemas.openxmlformats.org/presentationml/2006/main';
    const A_NS = 'http://schemas.openxmlformats.org/drawingml/2006/main';
    const R_NS = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships';
    const leerXml = async (p) => {
      const f = zip.file(p);
      if (!f) return null;
      const x = new DOMParser().parseFromString(await f.async('string'), 'application/xml');
      return x.getElementsByTagName('parsererror').length ? null : x;
    };
    const resolver = (dir, destino) => {
      if (destino.startsWith('/')) return destino.slice(1);
      const partes = dir.split('/').filter(Boolean);
      for (const s of destino.split('/')) { if (s === '..') partes.pop(); else if (s && s !== '.') partes.push(s); }
      return partes.join('/');
    };
    const relaciones = async (parte) => {
      const i = parte.lastIndexOf('/');
      const dir = parte.slice(0, i);
      const x = await leerXml(`${dir}/_rels/${parte.slice(i + 1)}.rels`);
      const m = new Map();
      if (x) for (const r of x.getElementsByTagName('Relationship')) {
        if (r.getAttribute('TargetMode') === 'External') continue;
        m.set(r.getAttribute('Id'), resolver(dir, r.getAttribute('Target') || ''));
      }
      return m;
    };
    const pres = await leerXml('ppt/presentation.xml');
    if (!pres) throw new Error('No es una presentación válida');
    const relPres = await relaciones('ppt/presentation.xml');
    const diapos = [...pres.getElementsByTagNameNS(P_NS, 'sldId')].map((s) => relPres.get(s.getAttributeNS(R_NS, 'id'))).filter(Boolean).slice(0, 300);
    const parrafos = (cuerpoTx) => {
      const salida = [];
      if (!cuerpoTx) return salida;
      for (const p of cuerpoTx.getElementsByTagNameNS(A_NS, 'p')) {
        let t = '';
        const recorrer = (n) => { for (const h of n.children) { if (h.namespaceURI === A_NS && h.localName === 't') t += h.textContent; else if (h.namespaceURI === A_NS && h.localName === 'br') t += '\n'; else recorrer(h); } };
        recorrer(p);
        const ppr = p.getElementsByTagNameNS(A_NS, 'pPr')[0];
        if (t.trim()) salida.push({ t, nivel: Math.min(4, Number(ppr && ppr.getAttribute('lvl')) || 0) });
      }
      return salida;
    };
    const MIME = { png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', bmp: 'image/bmp', webp: 'image/webp', svg: 'image/svg+xml' };
    const urls = [];
    VM.limpiar.push(() => urls.forEach((u) => URL.revokeObjectURL(u)));
    const lista = el('div', 'visor-ppt');
    let i = 0;
    for (const parte of diapos) {
      i++;
      const x = await leerXml(parte);
      if (!vivo()) return;
      if (!x) continue;
      const rels = await relaciones(parte);
      const elementos = [];
      const recorrerArbol = (arbol) => {
        for (const n of arbol.children) {
          if (n.localName === 'sp') {
            const ph = n.getElementsByTagNameNS(P_NS, 'ph')[0];
            const tipo = ph ? ph.getAttribute('type') || 'body' : '';
            const ps = parrafos(n.getElementsByTagNameNS(P_NS, 'txBody')[0]);
            if (ps.length) elementos.push({ k: tipo === 'title' || tipo === 'ctrTitle' ? 'titulo' : tipo === 'subTitle' ? 'subtitulo' : 'texto', ps });
          } else if (n.localName === 'pic') {
            const blip = n.getElementsByTagNameNS(A_NS, 'blip')[0];
            const destino = blip && rels.get(blip.getAttributeNS(R_NS, 'embed'));
            if (destino) elementos.push({ k: 'imagen', destino });
          } else if (n.localName === 'graphicFrame') {
            const tbl = n.getElementsByTagNameNS(A_NS, 'tbl')[0];
            if (tbl) {
              const filas = [...tbl.getElementsByTagNameNS(A_NS, 'tr')].map((tr) => [...tr.getElementsByTagNameNS(A_NS, 'tc')]
                .map((tc) => parrafos(tc.getElementsByTagNameNS(A_NS, 'txBody')[0]).map((p) => p.t).join('\n')));
              if (filas.length) elementos.push({ k: 'tabla', filas });
            }
          } else if (n.localName === 'grpSp') recorrerArbol(n);
        }
      };
      const arbol = x.getElementsByTagNameNS(P_NS, 'spTree')[0];
      if (arbol) recorrerArbol(arbol);
      elementos.sort((a, b) => (a.k === 'titulo' ? 0 : a.k === 'subtitulo' ? 1 : 2) - (b.k === 'titulo' ? 0 : b.k === 'subtitulo' ? 1 : 2));
      const tarjeta = el('section', 'visor-diapo');
      const oculta = x.documentElement.getAttribute('show') === '0';
      tarjeta.appendChild(el('div', 'visor-diapo-n', `Diapositiva ${i}${oculta ? ' (oculta)' : ''}`));
      const imgs = el('div', 'visor-diapo-imgs');
      let nImgs = 0;
      for (const e of elementos) {
        if (e.k === 'titulo' || e.k === 'subtitulo') tarjeta.appendChild(el(e.k === 'titulo' ? 'h2' : 'h3', '', e.ps.map((p) => p.t).join('\n')));
        else if (e.k === 'texto') e.ps.forEach((p) => tarjeta.appendChild(el('p', p.nivel ? `n${p.nivel}` : '', p.t)));
        else if (e.k === 'tabla') {
          const t = document.createElement('table');
          for (const f of e.filas) { const tr = document.createElement('tr'); f.forEach((c) => tr.appendChild(el('td', '', c))); t.appendChild(tr); }
          tarjeta.appendChild(t);
        } else if (e.k === 'imagen' && nImgs < 8) {
          const ext = extRuta(e.destino);
          const f = zip.file(e.destino);
          if (!f || !MIME[ext]) continue;
          const u = URL.createObjectURL(new Blob([await f.async('uint8array')], { type: MIME[ext] }));
          if (!vivo()) { URL.revokeObjectURL(u); return; }
          urls.push(u);
          const im = document.createElement('img');
          im.alt = '';
          im.src = u;
          imgs.appendChild(im);
          nImgs++;
        }
      }
      if (nImgs) tarjeta.appendChild(imgs);
      if (tarjeta.children.length === 1) tarjeta.appendChild(el('p', 'visor-diapo-vacia', 'Sin texto'));
      lista.appendChild(tarjeta);
    }
    if (!diapos.length) lista.appendChild(el('section', 'visor-diapo', 'La presentación no tiene diapositivas.'));
    const cont = el('div', 'visor-doc');
    cont.tabIndex = -1;
    cont.appendChild(lista);
    cuerpo.replaceChildren(cont);
    visorZoom(zoomCss(cont, lista, () => Math.max(0.25, Math.min(1, (cont.clientWidth - 48) / 920))));
    visorDetalle(`${diapos.length} diapositiva${diapos.length === 1 ? '' : 's'} · vista del contenido`);
    cont.focus({ preventScroll: true });
  }

  // ZIP: la lista de lo que trae, con carpetas y tamaños.
  async function vistaZip(cuerpo, ruta, vivo) {
    await cargarScript('vendor/jszip.min.js');
    const datos = await leerBytes(ruta);
    if (!vivo()) return;
    const zip = await window.JSZip.loadAsync(datos);
    if (!vivo()) return;
    const entradas = [];
    zip.forEach((p, f) => entradas.push({ p: p.replace(/\/$/, ''), dir: f.dir, tam: (f._data && f._data.uncompressedSize) || 0 }));
    entradas.sort((a, b) => a.p.localeCompare(b.p, 'es', { numeric: true }));
    const archivos = entradas.filter((e) => !e.dir);
    const total = archivos.reduce((s, e) => s + e.tam, 0);
    const caja = el('div', 'visor-zip');
    caja.appendChild(el('div', 'visor-zip-cab', `${archivos.length} archivo${archivos.length === 1 ? '' : 's'}${total ? ` · ${tamTxt(total)} sin comprimir` : ''}`));
    for (const e of entradas.slice(0, 3000)) {
      const fila = el('div', 'visor-zip-fila');
      const partes = e.p.split('/');
      fila.style.paddingLeft = `${18 + Math.min(8, partes.length - 1) * 18}px`;
      const ic = el('span', 'visor-zip-ic');
      ic.innerHTML = ico(e.dir ? 'folder' : 'doc');
      fila.append(ic, el('span', 'visor-zip-nombre', partes[partes.length - 1]), el('span', 'visor-zip-tam', e.dir ? '' : tamTxt(e.tam)));
      caja.appendChild(fila);
    }
    if (entradas.length > 3000) caja.appendChild(el('div', 'visor-zip-cab', `Y ${entradas.length - 3000} más…`));
    const cont = el('div', 'visor-doc');
    cont.tabIndex = -1;
    cont.appendChild(caja);
    cuerpo.replaceChildren(cont);
    visorZoom(zoomCss(cont, caja, () => 1));
    cont.focus({ preventScroll: true });
  }

  // Texto y código: se muestra tal cual (nunca se interpreta como página web). Hasta 2 MB.
  async function vistaTexto(cuerpo, ruta, ext, vivo) {
    const datos = new Uint8Array(await leerBytes(ruta));
    if (!vivo()) return;
    const LIM = 2 * 1048576;
    let bytes = datos, cortado = false;
    if (bytes.length > LIM) {
      // Se corta en un salto de línea o, si no hay, al inicio de una letra (sin partir acentos).
      const utf16 = (bytes[0] === 0xff && bytes[1] === 0xfe) || (bytes[0] === 0xfe && bytes[1] === 0xff);
      let fin = LIM;
      if (!utf16) {
        const nl = bytes.lastIndexOf(10, LIM - 1);
        if (nl > LIM / 2) fin = nl + 1;
        else while (fin > 0 && (bytes[fin] & 0xc0) === 0x80) fin--;
      }
      bytes = bytes.subarray(0, fin);
      cortado = true;
    }
    let texto = decodificarTexto(bytes);
    if (ext === 'json' && !cortado) { try { texto = JSON.stringify(JSON.parse(texto), null, 2); } catch (e) { /* se deja como viene */ } }
    const hoja = el('div', 'visor-texto-hoja');
    hoja.appendChild(el('pre', 'visor-texto', texto));
    const cont = el('div', 'visor-doc');
    cont.tabIndex = -1;
    cont.appendChild(hoja);
    cuerpo.replaceChildren(cont);
    visorZoom(zoomCss(cont, hoja, () => Math.max(0.25, Math.min(1, (cont.clientWidth - 48) / 920))));
    visorDetalle(cortado ? 'Se muestran los primeros 2 MB' : '');
    cont.focus({ preventScroll: true });
  }

  // Panel "Archivos, enlaces y documentos" del contacto.
  // Reemplaza el contenido del panel de información (no se encima con transparencia).
  function mostrarArchivos(on) {
    $('#info-archivos').hidden = !on;
    $('#info').classList.toggle('archivos-abiertos', on);
  }
  function marcarTab() {
    document.querySelectorAll('#archivos-tabs button').forEach((b) => b.classList.toggle('on', b.dataset.t === S.archivosTab));
  }
  async function cargarConteoArchivos() {
    if (!S.current) return;
    const chat = S.current, p0 = S.perfil;
    try {
      const lista = await api('media_del_chat', { chat });
      if (chat !== S.current || p0 !== S.perfil) return;
      S.archivos = lista;
      const c = $('#info-media .cnt');
      if (c) c.textContent = String(lista.length);
    } catch (e) { /* sin archivos todavía */ }
  }
  async function abrirArchivos(tab) {
    if (!S.current) return;
    S.archivosTab = tab || 'media';
    marcarTab();
    mostrarArchivos(true);
    $('#archivos-cuerpo').replaceChildren(el('div', 'muted small vacio', 'Cargando…'));
    await cargarConteoArchivos();
    pintarArchivos();
  }
  function pintarArchivos() {
    const cuerpo = $('#archivos-cuerpo');
    cuerpo.replaceChildren();
    const t = S.archivosTab;
    const lista = (S.archivos || []).filter((m) => m.chat === S.current);
    const items = lista.filter((m) => (t === 'media' ? m.media && ES_VISUAL.includes(m.media.tipo)
      : t === 'docs' ? m.media && !ES_VISUAL.includes(m.media.tipo)
        : splitLinks(m.text || '').some((x) => x.enlace)));
    if (!items.length) {
      cuerpo.appendChild(el('div', 'muted small vacio', { media: 'No hay fotos ni videos en este chat.', docs: 'No hay documentos, audios ni contactos en este chat.', enlaces: 'No hay enlaces en este chat.' }[t]));
      return;
    }
    if (t === 'media') {
      const grid = el('div', 'archivos-grid');
      for (const m of items) {
        const c = el('button', 'archivo-celda');
        c.type = 'button';
        const img = document.createElement('img');
        img.alt = '';
        const video = m.media.tipo === 'video' || m.media.tipo === 'gif';
        if (m.media.local && !video) img.src = assetUrl(m.media.local);
        else if (m.media.miniatura) img.src = miniUrl(m.media);
        else if (!video) descargar(m).then((r) => { img.src = assetUrl(r); }).catch(() => {});
        c.appendChild(img);
        if (video) { const pl = el('span', 'md-play mini'); pl.innerHTML = ico('play'); c.appendChild(pl); }
        c.addEventListener('click', () => abrirVisor(m));
        grid.appendChild(c);
      }
      cuerpo.appendChild(grid);
    } else if (t === 'docs') {
      for (const m of items) {
        const fila = el('div', 'archivo-doc');
        fila.appendChild(mediaEl(m));
        fila.appendChild(el('div', 'archivo-fecha', `${dayLabel(m.ts)} · ${hhmm(m.ts)}`));
        cuerpo.appendChild(fila);
      }
    } else {
      for (const m of items) {
        for (const x of splitLinks(m.text).filter((y) => y.enlace)) {
          const href = hrefDe(x.enlace);
          const fila = el('button', 'archivo-enlace');
          fila.type = 'button';
          const ic = el('span', 'archivo-enlace-ic');
          ic.innerHTML = ico('link');
          const tx = el('div', 'archivo-enlace-tx');
          tx.appendChild(el('div', 'archivo-enlace-sitio', siteOf(href)));
          tx.appendChild(el('div', 'archivo-enlace-url', href));
          fila.append(ic, tx);
          fila.addEventListener('click', () => openLink(href));
          cuerpo.appendChild(fila);
        }
      }
    }
  }

  function bubble(m, autor) {
    S.msgById[m.id] = m;
    const md = m.media && m.media.tipo !== 'texto' && !m.eliminado ? m.media : null;
    const sticker = !!md && md.tipo === 'sticker';
    const b = el('div', 'bub' + (m.from_me ? ' me' : '') + (md ? ' con-media' : '') + (sticker ? ' sticker' : '') + (m.eliminado ? ' eliminado' : ''));
    b.dataset.id = m.id;
    if (autor) b.appendChild(autorEl(autor));
    let partes = [];
    if (m.eliminado) {
      b.appendChild(el('span', 'txt-eliminado', m.from_me ? '🚫 Eliminaste este mensaje' : '🚫 Se eliminó este mensaje'));
    } else {
      if (m.cita) b.appendChild(citaEl(m));
      if (md) b.appendChild(mediaEl(m));
      const cont = md ? el('div', 'pie') : b;
      const encuesta = !md && encuestaEl(m);
      if (encuesta) b.appendChild(encuesta);
      partes = encuesta ? [] : splitLinks(m.text || '');
      if (partes.length) pintarCuerpo(cont, m.text || '');
      if (md && partes.length) b.appendChild(cont);
      const primero = partes.find((p) => p.enlace);
      if (primero && !md) b.appendChild(previewCard(hrefDe(primero.enlace)));
    }
    const meta = el('span', 'meta');
    if (md && !partes.length && ES_VISUAL.includes(md.tipo)) meta.classList.add('sobre');
    if (isStarred(m.id)) {
      const st = document.createElement('span');
      st.className = 'star-ic';
      st.innerHTML = ico('star');
      meta.appendChild(st);
    }
    if (m.editado && !m.eliminado) meta.appendChild(el('span', 'editado', 'Editado'));
    meta.appendChild(document.createTextNode(hhmm(m.ts)));
    if (m.from_me && !m.eliminado) meta.appendChild(tickEl(m.estado));
    b.appendChild(meta);
    if (((m.reacciones && m.reacciones.length) || (m.conteos && m.conteos.length)) && !m.eliminado) {
      b.classList.add('con-reacciones');
      b.appendChild(reaccionesEl(m));
    }
    // Al pasar el ratón: carita para reaccionar (fuera de la burbuja) y flecha con el menú del mensaje.
    if (!m.eliminado) {
      const rb = el('button', 'bub-reac');
      rb.type = 'button';
      rb.title = 'Reaccionar';
      rb.innerHTML = ico('emoji');
      rb.addEventListener('click', (e) => { e.stopPropagation(); abrirBandeja(m.id, rb); });
      b.appendChild(rb);
    }
    const mb = el('button', 'bub-menu');
    mb.type = 'button';
    mb.title = 'Más opciones';
    mb.innerHTML = ico('down');
    mb.addEventListener('click', (e) => {
      e.stopPropagation();
      const mm = S.msgById[m.id];
      if (!mm) return;
      const r = mb.getBoundingClientRect();
      showCtx(r.left, r.bottom + 4, opcionesMensaje(mm));
    });
    b.appendChild(mb);
    return b;
  }

  // ---------- bandeja de reacciones ----------
  const REACCIONES = ['👍', '❤️', '😂', '😮', '😢', '🙏'];
  function abrirBandeja(id, ancla) {
    const m = S.msgById[id];
    if (!m) return;
    hideCtx();
    let t = document.getElementById('reac-bandeja');
    if (!t) {
      t = el('div', 'reac-bandeja glass');
      t.id = 'reac-bandeja';
      t.addEventListener('click', (e) => e.stopPropagation());
      document.body.appendChild(t);
    }
    t.replaceChildren();
    const mia = (m.reacciones || []).find((r) => !r.quien);
    for (const e of REACCIONES) {
      const b = el('button', 'rb' + (mia && mia.emoji === e ? ' on' : ''), e);
      b.type = 'button';
      b.addEventListener('click', () => { cerrarBandeja(); reaccionarA(m, mia && mia.emoji === e ? '' : e); });
      t.appendChild(b);
    }
    const mas = el('button', 'rb mas');
    mas.type = 'button';
    mas.title = 'Más reacciones';
    mas.innerHTML = ico('plus');
    mas.addEventListener('click', (ev) => { ev.stopPropagation(); cerrarBandeja(); abrirEmojisParaReaccion(m); });
    t.appendChild(mas);
    t.hidden = false;
    const r = ancla.getBoundingClientRect();
    const w = t.offsetWidth, h = t.offsetHeight;
    const x = Math.max(8, Math.min(r.left + r.width / 2 - w / 2, innerWidth - w - 8));
    const y = r.top - h - 8 >= 8 ? r.top - h - 8 : r.bottom + 8;
    t.style.left = x + 'px';
    t.style.top = y + 'px';
  }
  function cerrarBandeja() {
    const t = document.getElementById('reac-bandeja');
    if (t) t.hidden = true;
  }
  function abrirEmojisParaReaccion(m) {
    S.reaccionPara = m;
    const pop = $('#emoji-pop');
    if (!selectorListo) construirSelector();
    const q = pop.querySelector('.ep-buscar');
    if (q) q.value = '';
    pintarSelector();
    pop.classList.add('para-reaccion');
    pop.hidden = false;
    ponerModo('emoji');
  }

  // Palomitas: 1 enviado (✓), 2 entregado (✓✓), 3 visto y 4 reproducido (✓✓ en azul).
  function tickEl(estado) {
    const e = Math.max(1, estado || 0);
    const t = document.createElement('span');
    const trazo = e >= 2
      ? '<path d="M1.2 6.6l3.3 3.3L11 3.2"/><path d="M7.6 9.1l.8.8L14.6 3.2"/>'
      : '<path d="M2.8 6.6l3.3 3.3L12.6 3.2"/>';
    t.innerHTML = `<svg class="tick${e >= 3 ? ' read' : ''}" viewBox="0 0 16 12" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${trazo}</svg>`;
    const svg = t.firstChild;
    svg.dataset.tick = String(e);
    return svg;
  }

  // ¿Este identificador es de esta cuenta? (para mostrar "Tú" en las citas)
  function esYo(jid) {
    const y = S.yo[S.perfil] || {};
    const j = sinDispositivo(jid || '');
    return !!j && (j === y.pn || j === y.lid);
  }

  function resumenDe(m) {
    const md = m.media;
    const texto = textoPlano(m.text);
    if (!md || md.tipo === 'texto') return texto;
    const base = { imagen: '📷 Foto', video: '🎥 Video', gif: '🎞️ GIF', nota: '🎤 Nota de voz', audio: '🎵 Audio', documento: '📄 ' + (md.nombre || 'Documento'), sticker: '🖼️ Sticker', contacto: '👤 ' + (md.nombre || 'Contacto'), ubicacion: '📍 ' + (md.nombre || 'Ubicación') }[md.tipo] || '📎 Archivo';
    return texto ? base.split(' ')[0] + ' ' + texto : base;
  }

  async function tsDe(chat, id) {
    const local = S.msgs.find((x) => x.id === id);
    if (local) return local.ts;
    try { const m = await api('mensaje', { chat, id }); return m ? m.ts : null; } catch (e) { return null; }
  }

  // Cita del mensaje al que se responde (clic: lleva a ese mensaje).
  function citaEl(m) {
    const c = m.cita;
    const caja = el('div', 'cita');
    const autorJid = c.autor || '';
    const propio = !autorJid || esYo(autorJid);
    const color = propio ? 'var(--acento-tx)' : colorDe(autorJid, m.from_me ? 'out' : 'in');
    caja.style.setProperty('--cita', color);
    const quien = el('div', 'cita-autor', propio ? 'Tú' : nameOf(autorJid));
    quien.style.color = color;
    caja.appendChild(quien);
    caja.appendChild(el('div', 'cita-texto', textoPlano(c.texto) || (c.tipo ? '📎 Archivo' : 'Mensaje')));
    caja.addEventListener('click', async (e) => {
      e.stopPropagation();
      const ts = await tsDe(m.chat, c.id);
      if (ts != null) irAMensaje(m.chat, c.id, ts);
      else toast('El mensaje citado no está guardado en este equipo');
    });
    return caja;
  }

  function reaccionesEl(m) {
    if (m.conteos && m.conteos.length) {
      // Canal: el servidor da los totales de cada reacción.
      const total = m.conteos.reduce((a, c) => a + c.n, 0);
      const mia = (m.reacciones || []).find((r) => !r.quien);
      const caja = el('div', 'reacciones' + (mia ? ' mia' : ''), m.conteos.slice(0, 3).map((c) => c.emoji).join('') + (total > 1 ? ' ' + numCorto(total) : ''));
      caja.title = m.conteos.map((c) => `${c.emoji}  ${c.n.toLocaleString('es-MX')}`).join('\n') + (mia ? `\nTu reacción: ${mia.emoji}` : '');
      caja.addEventListener('click', (e) => { e.stopPropagation(); abrirBandeja(m.id, caja); });
      return caja;
    }
    const cuenta = {};
    for (const r of m.reacciones) cuenta[r.emoji] = (cuenta[r.emoji] || 0) + 1;
    const caja = el('div', 'reacciones', Object.keys(cuenta).slice(0, 4).join('') + (m.reacciones.length > 1 ? ' ' + m.reacciones.length : ''));
    caja.title = m.reacciones.map((r) => `${r.emoji}  ${r.quien ? nameOf(r.quien) : 'Tú'}`).join('\n');
    caja.addEventListener('click', (e) => { e.stopPropagation(); abrirBandeja(m.id, caja); });
    return caja;
  }
  // 1234 → "1.2 mil"; 2500000 → "2.5 M"
  function numCorto(n) {
    if (n < 1000) return String(n);
    if (n < 1e6) return (Math.round(n / 100) / 10).toLocaleString('es-MX') + ' mil';
    return (Math.round(n / 1e5) / 10).toLocaleString('es-MX') + ' M';
  }

  // Vuelve a dibujar solo una burbuja (reacción, edición, eliminación o palomitas).
  function refrescarBurbuja(m) {
    const viejo = document.querySelector(`#msgs .bub[data-id="${CSS.escape(m.id)}"]`);
    if (!viejo) return;
    const i = S.msgs.findIndex((x) => x.id === m.id);
    const prev = i > 0 ? S.msgs[i - 1] : null;
    viejo.replaceWith(bubble(m, autorDe(m, prev)));
  }

  // ---------- responder, reaccionar, editar, eliminar para todos ----------
  function opcionesExtra(m) {
    const items = [];
    if (m.eliminado) return items;
    const esCanal = String(m.chat).endsWith('@newsletter');
    const mia = (m.reacciones || []).find((r) => !r.quien);
    items.push({ reacciones: REACCIONES, actual: mia ? mia.emoji : null, run: (e) => reaccionarA(m, mia && mia.emoji === e ? '' : e) });
    const hashSticker = m.media && m.media.tipo === 'sticker' && m.media.descarga && m.media.descarga.file_sha256;
    if (hashSticker) {
      const fav = esFavorito(hashSticker);
      items.push({ label: fav ? 'Quitar de favoritos' : 'Agregar a favoritos', run: () => alternarFavorito({ clave: `m:${m.chat}|${m.id}`, tipo: 'sticker', hash: hashSticker, favorito: fav }) });
    }
    if (!esCanal) items.push({ label: 'Responder', run: () => responderA(m) });
    const edad = Date.now() / 1000 - m.ts;
    if (m.from_me && !m.media && edad < 15 * 60) items.push({ label: 'Editar', run: () => editarMensaje(m) });
    if (m.from_me && edad < 2 * 24 * 3600) items.push({ label: 'Eliminar para todos', run: () => eliminarParaTodos(m) });
    return items;
  }
  function responderA(m) {
    S.respondiendo = m;
    const autor = isGroup(m.chat) ? m.sender : m.chat;
    $('#resp-autor').textContent = m.from_me ? 'Tú' : nameOf(autor);
    $('#resp-autor').style.color = m.from_me ? 'var(--acento-tx)' : colorDe(autor);
    $('#respuesta').style.setProperty('--cita', m.from_me ? 'var(--acento-tx)' : colorDe(autor));
    $('#resp-texto').textContent = resumenDe(m) || 'Mensaje';
    $('#respuesta').hidden = false;
    $('#input').focus();
  }
  function cancelarRespuesta() {
    S.respondiendo = null;
    $('#respuesta').hidden = true;
  }
  async function reaccionarA(m, emoji) {
    try {
      await api('reaccionar', { chat: m.chat, id: m.id, autor: m.sender || m.chat, fromMe: m.from_me, emoji });
      m.reacciones = (m.reacciones || []).filter((r) => r.quien);
      if (emoji) m.reacciones.push({ quien: '', emoji });
      try {
        const guardado = await api('mensaje', { chat: m.chat, id: m.id });
        if (guardado) { m.reacciones = guardado.reacciones || []; m.conteos = guardado.conteos || []; }
      } catch (e) { /* se queda lo calculado aquí */ }
      refrescarBurbuja(m);
    } catch (e) { toast(String(e)); }
  }
  function pedirTexto(titulo, valor, aceptar) {
    return new Promise((res) => {
      $('#pedir-titulo').textContent = titulo;
      const campo = $('#pedir-texto');
      campo.value = valor || '';
      $('#pedir-si').textContent = aceptar;
      $('#pedir').hidden = false;
      setTimeout(() => { campo.focus(); campo.setSelectionRange(campo.value.length, campo.value.length); }, 0);
      const fin = (v) => { $('#pedir').hidden = true; $('#pedir-si').onclick = null; $('#pedir-no').onclick = null; campo.onkeydown = null; res(v); };
      $('#pedir-si').onclick = () => fin(campo.value.trim() || null);
      $('#pedir-no').onclick = () => fin(null);
      campo.onkeydown = (e) => {
        if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); fin(campo.value.trim() || null); }
        if (e.key === 'Escape') fin(null);
      };
    });
  }
  async function editarMensaje(m) {
    const antes = conNombres(m.text);
    const escrito = await pedirTexto('Editar mensaje', antes.texto, 'Guardar');
    if (!escrito || escrito === antes.texto.trim()) return;
    const { text: texto, jids: menciones } = conMenciones(escrito, antes.elegidas);
    try {
      await api('editar_mensaje', { chat: m.chat, id: m.id, texto, menciones });
      m.text = texto;
      m.editado = true;
      refrescarBurbuja(m);
    } catch (e) { toast(String(e)); }
  }
  async function eliminarParaTodos(m) {
    if (!(await confirmar('¿Eliminar este mensaje para todos? Quienes lo recibieron verán que se eliminó.', 'Eliminar para todos'))) return;
    try {
      await api('eliminar_para_todos', { chat: m.chat, id: m.id });
      m.eliminado = true;
      m.text = '';
      m.media = null;
      refrescarBurbuja(m);
      refreshChats();
    } catch (e) { toast(String(e)); }
  }

  // ---------- leído, "escribiendo…", en línea ----------
  let leerTimer = null;
  function marcarLeido(chat) {
    if (!chat) return;
    const perfil = S.perfil;
    S.unread[perfil + '|' + chat] = 0;
    clearTimeout(leerTimer);
    leerTimer = setTimeout(() => invoke('marcar_leido', { perfil, chat }).catch(() => {}), 400);
  }
  function leerTodo() {
    const perfil = S.perfil;
    for (const c of S.chats) invoke('marcar_leido', { perfil, chat: c.chat }).catch(() => {});
  }
  function textoEscribiendo(chat) {
    const x = S.escribiendo[chat];
    if (!x || x.hasta < Date.now()) return '';
    const accion = x.estado === 'grabando' ? 'grabando audio…' : 'escribiendo…';
    return isGroup(chat) ? `${nombreCorto(x.quien)} está ${accion}` : accion;
  }
  function paintSub() {
    if (!S.current) return;
    const jid = S.current;
    const sub = $('#chat-sub');
    const esc = textoEscribiendo(jid);
    sub.classList.toggle('activo', !!esc);
    if (esc) { sub.textContent = esc; return; }
    if (jid.endsWith('@newsletter')) {
      const c = (S.prefs.canales || {})[jid];
      sub.textContent = c && c.seguidores ? `Canal · ${Number(c.seguidores).toLocaleString('es-MX')} seguidores` : 'Canal';
      return;
    }
    if (isGroup(jid)) {
      const g = S.infoExtra[jid];
      sub.textContent = g && g.integrantes
        ? g.integrantes.map((x) => (esYo(x.jid) || esYo(x.numero || '') ? 'Tú' : nombreCorto(x.numero || x.jid))).slice(0, 14).join(', ')
        : 'Toca aquí para ver la información del grupo';
      return;
    }
    const pres = S.presencia[sinDispositivo(jid)] || S.presencia[altDe(jid) || ''];
    if (pres && pres.en_linea) { sub.textContent = 'en línea'; return; }
    if (pres && pres.ultima) {
      const dl = dayLabel(pres.ultima);
      sub.textContent = `últ. vez ${dl === 'HOY' ? 'hoy' : dl === 'AYER' ? 'ayer' : 'el ' + dl} a las ${hhmm(pres.ultima)}`;
      return;
    }
    sub.textContent = isMuted(jid) ? 'Notificaciones silenciadas' : '';
  }
  function avisarEscribiendo() {
    const chat = S.current, perfil = S.perfil;
    if (!chat || chat.endsWith('@newsletter')) return;
    if (!S.escribiendoYo || S.escribiendoYo.chat !== chat) S.escribiendoYo = { chat, perfil, t: 0 };
    const yo = S.escribiendoYo;
    if (Date.now() - yo.t > 8000) { yo.t = Date.now(); invoke('escribiendo', { perfil, chat, activo: true }).catch(() => {}); }
    clearTimeout(yo.fin);
    yo.fin = setTimeout(() => { invoke('escribiendo', { perfil, chat, activo: false }).catch(() => {}); if (S.escribiendoYo === yo) S.escribiendoYo = null; }, 5000);
  }
  async function cargarInfoExtra(jid) {
    const perfil = S.perfil;
    if (jid.endsWith('@newsletter') || jid === 'status@broadcast') return;
    try {
      const info = await api(isGroup(jid) ? 'grupo_info' : 'contacto_info', { chat: jid });
      if (perfil !== S.perfil) return;
      S.infoExtra[jid] = info;
      if (jid === S.current) { paintSub(); if (S.infoOpen) renderInfo(); }
    } catch (e) { /* sin conexión o sin permiso */ }
  }

  // ---------- chats: archivar, fijar, no leído, silenciar ----------
  function opcionesChat(jid) {
    const arch = estaArchivado(jid);
    const fij = !!fijadoDe(jid);
    const noLeido = unreadOf(jid) > 0;
    const que = isGroup(jid) ? 'grupo' : 'chat';
    return [
      ...(arch ? [] : [{ label: fij ? `Desfijar ${que}` : `Fijar ${que} arriba`, run: () => fijarChat(jid, !fij) }]),
      { label: arch ? `Desarchivar ${que}` : `Archivar ${que}`, run: () => archivarChat(jid, !arch) },
      { label: noLeido ? 'Marcar como leído' : 'Marcar como no leído', run: () => { if (noLeido) { marcarLeido(jid); renderList(); } else marcarNoLeido(jid); } },
      { label: isMuted(jid) ? 'Activar notificaciones' : 'Silenciar notificaciones', run: () => silenciarChat(jid, !isMuted(jid)) },
      { label: 'Vaciar chat en este equipo', run: () => vaciarChat(jid) },
    ];
  }
  async function archivarChat(jid, on) {
    try {
      await api('chat_archivar', { chat: jid, on });
      const set = new Set(S.prefs.archivados || []);
      const fij = S.prefs.fijados || {};
      for (const j of [jid, altDe(jid)].filter(Boolean)) { set.delete(j); if (on) delete fij[j]; }
      if (on) set.add(jid);
      S.prefs.archivados = [...set];
      if (on && S.current === jid) cerrarChat();
      renderList();
      const que = isGroup(jid) ? 'Grupo' : 'Chat';
      toast(on ? `${que} archivado. Lo encuentras en «Archivados», arriba de la lista` : `${que} desarchivado`);
    } catch (e) { toast(String(e)); }
  }
  async function fijarChat(jid, on) {
    const fij = S.prefs.fijados || {};
    if (on && S.chats.filter((c) => !estaArchivado(c.chat) && fijadoDe(c.chat)).length >= 3) { toast('Wchat permite fijar hasta 3 chats. Desfija uno primero'); return; }
    try {
      await api('chat_fijar', { chat: jid, on });
      for (const j of [jid, altDe(jid)].filter(Boolean)) delete fij[j];
      if (on) fij[jid] = Math.floor(Date.now() / 1000);
      S.prefs.fijados = fij;
      renderList();
      const que = isGroup(jid) ? 'Grupo' : 'Chat';
      toast(on ? `${que} fijado arriba de la lista` : `${que} desfijado`);
    } catch (e) { toast(String(e)); }
  }
  async function marcarNoLeido(jid) {
    try {
      await api('chat_no_leido', { chat: jid });
      S.unread[S.perfil + '|' + jid] = 1;
      renderList();
    } catch (e) { toast(String(e)); }
  }
  async function silenciarChat(jid, on) {
    try {
      await api('set_chat_mute', { chat: jid, muted: on });
      S.prefs.muted = on ? [...(S.prefs.muted || []), jid] : (S.prefs.muted || []).filter((x) => x !== jid);
      renderList();
      if (jid === S.current) { paintHeader(); if (S.infoOpen) renderInfo(); }
      toast(on ? 'Notificaciones silenciadas' : 'Notificaciones activadas');
    } catch (e) { toast(String(e)); }
  }

  // La conversación se queda pegada al último mensaje mientras termina de cargar lo que crece después
  // (vistas previas de enlaces, fotos): así el último mensaje nunca queda tapado por la barra de escribir.
  function pegarAbajo() {
    const box = $('#msgs');
    box.scrollTop = box.scrollHeight;
  }
  const filasObservadas = new ResizeObserver(() => { if (S.pegado) pegarAbajo(); });

  // En los grupos, el nombre de quien escribe aparece al empezar cada tanda de mensajes suyos.
  function autorDe(m, prev) {
    if (!isGroup(m.chat) || m.from_me) return null;
    if (prev && !prev.from_me && prev.sender === m.sender && dayLabel(prev.ts) === dayLabel(m.ts)) return null;
    return m.sender || null;
  }

  function paintMessages(keepBottom = true) {
    const box = $('#msgs');
    const prevH = box.scrollHeight;
    const prevTop = box.scrollTop;
    filasObservadas.disconnect();
    box.replaceChildren();
    if (S.atStart && puedeHistorial(S.current)) box.appendChild(filaHistorial());
    let lastDay = '';
    let prev = null;
    for (const m of S.msgs) {
      const d = dayLabel(m.ts);
      if (d !== lastDay) { box.appendChild(el('div', 'day', d)); lastDay = d; }
      const row = el('div', 'msg-row' + (m.from_me ? ' me' : ''));
      row.appendChild(bubble(m, autorDe(m, prev)));
      box.appendChild(row);
      filasObservadas.observe(row);
      prev = m;
    }
    if (keepBottom) { S.pegado = true; box.scrollTop = box.scrollHeight; }
    else box.scrollTop = prevTop + (box.scrollHeight - prevH);
  }

  // Vuelve a leer el chat abierto sin moverlo: los mismos mensajes que ya se ven (desde el más antiguo cargado)
  // más los que se hayan guardado entre ellos. Si se estaba abajo, sigue abajo; si no, queda en el mismo
  // mensaje que se estaba leyendo.
  async function recargarAbierto() {
    const p0 = S.perfil, c0 = S.current;
    if (!c0 || S.loading) return;
    let lista;
    try {
      lista = S.oldest == null
        ? await api('get_page', { chat: c0, beforeTs: null })
        : await api('get_desde', { chat: c0, ts: S.oldest });
    } catch (e) { return; }
    if (p0 !== S.perfil || c0 !== S.current || S.loading) return;
    // Pudo llegar historial más viejo: al subir se vuelve a buscar.
    const estabaAlInicio = S.atStart;
    S.atStart = false;
    const vistos = S.msgs.map((m) => m.id).join('|');
    if (lista.map((m) => m.id).join('|') === vistos) {
      if (estabaAlInicio) pintarFilaHistorial();
      return;
    }
    // Lo que se agregó en pantalla mientras se leía (enviado hace un instante) no se pierde.
    const ids = new Set(lista.map((m) => m.id));
    const extra = S.msgs.filter((m) => !ids.has(m.id) && m.ts >= (lista.length ? lista[0].ts : 0));
    S.msgs = lista.concat(extra).sort((a, b) => a.ts - b.ts);
    if (S.msgs.length) S.oldest = S.msgs[0].ts;
    pintarConservando();
  }

  // Redibuja la conversación dejando a la vista el mismo mensaje que antes.
  function pintarConservando() {
    const box = $('#msgs');
    if (S.pegado) { paintMessages(true); return; }
    const arriba = box.getBoundingClientRect().top;
    let ancla = null, desfase = 0;
    for (const b of box.querySelectorAll('.bub[data-id]')) {
      const r = b.getBoundingClientRect();
      if (r.bottom > arriba) { ancla = b.dataset.id; desfase = r.top - arriba; break; }
    }
    const antes = box.scrollTop;
    paintMessages(false);
    const b = ancla && box.querySelector(`.bub[data-id="${CSS.escape(ancla)}"]`);
    if (b) box.scrollTop += b.getBoundingClientRect().top - arriba - desfase;
    else box.scrollTop = antes;
  }

  // ---------- mensajes anteriores desde el teléfono ----------
  // Al vincular, el teléfono solo manda lo reciente de cada chat. Al llegar al inicio de lo guardado se le piden
  // los anteriores (de 50 en 50); llegan después como historial "bajo pedido" (evento wa-historial).
  function puedeHistorial(chat) {
    return !!chat && !chat.endsWith('@newsletter') && chat !== 'status@broadcast' && S.msgs.length > 0;
  }

  function filaHistorial() {
    const h = S.hist[S.perfil + '|' + S.current] || { estado: 'idle' };
    const f = el('div', 'historial');
    const caja = el('span', 'hist-caja');
    if (h.estado === 'pidiendo') {
      caja.appendChild(el('span', 'hist-giro'));
      caja.appendChild(document.createTextNode('Cargando mensajes anteriores de tu teléfono…'));
    } else if (h.estado === 'sin-mas') {
      caja.textContent = 'No hay mensajes anteriores en tu teléfono';
    } else {
      if (h.estado === 'error') {
        const motivo = /conectad/i.test(h.error || '') ? 'Todavía no estás conectado.' : 'Tu teléfono no respondió. Revisa que tenga internet.';
        caja.appendChild(document.createTextNode(motivo));
      }
      const b = el('button', 'hist-btn', h.estado === 'error' ? 'Reintentar' : 'Cargar mensajes anteriores de tu teléfono');
      b.type = 'button';
      b.addEventListener('click', () => pedirHistorial(true));
      caja.appendChild(b);
    }
    f.appendChild(caja);
    return f;
  }

  // Pone, cambia o quita la fila de arriba sin mover lo que se está viendo.
  function pintarFilaHistorial() {
    const box = $('#msgs');
    const vieja = box.querySelector(':scope > .historial');
    if (!S.atStart || !puedeHistorial(S.current)) { if (vieja) vieja.remove(); return; }
    const antes = box.scrollHeight;
    if (vieja) vieja.replaceWith(filaHistorial()); else box.prepend(filaHistorial());
    box.scrollTop += box.scrollHeight - antes;
  }

  function terminarHistorial(h, estado) {
    clearTimeout(h.timer);
    h.estado = estado;
    if (h === S.hist[S.perfil + '|' + S.current]) pintarFilaHistorial();
  }

  async function pedirHistorial(manual) {
    const perfil = S.perfil, chat = S.current;
    if (!puedeHistorial(chat)) return;
    const k = perfil + '|' + chat;
    const h = S.hist[k] || (S.hist[k] = { estado: 'idle' });
    if (h.estado === 'pidiendo') return;
    // Al subir se pide solo; si ya no hay más o falló, solo con el botón.
    if (!manual && (h.estado !== 'idle' || Date.now() - (h.ultimo || 0) < 4000)) return;
    h.estado = 'pidiendo'; h.llegaron = false; h.ultimo = Date.now(); h.error = ''; h.pendientes = null;
    if (k === S.perfil + '|' + S.current) pintarFilaHistorial();
    clearTimeout(h.timer);
    h.timer = setTimeout(() => { if (h.estado === 'pidiendo') terminarHistorial(h, h.llegaron ? 'idle' : 'error'); }, 25000);
    try {
      const ids = await invoke('pedir_historial', { perfil, chat });
      if (h.estado === 'pidiendo') h.pendientes = new Set(ids || []);
    } catch (e) {
      h.error = String(e);
      terminarHistorial(h, 'error');
    }
  }

  // Muestra lo que acaba de llegar arriba de lo que se está viendo.
  async function traerAnteriores() {
    S.atStart = false;
    const n = await loadPage(false);
    if (n) paintMessages(false); else pintarFilaHistorial();
    return n;
  }

  // Agrega un mensaje al final sin volver a dibujar la conversación (no corta audios ni videos).
  function appendMessage(m) {
    const box = $('#msgs');
    const prev = S.msgs.length > 1 ? S.msgs[S.msgs.length - 2] : null;
    if (!prev || dayLabel(prev.ts) !== dayLabel(m.ts)) box.appendChild(el('div', 'day', dayLabel(m.ts)));
    const row = el('div', 'msg-row' + (m.from_me ? ' me' : ''));
    row.appendChild(bubble(m, autorDe(m, prev)));
    box.appendChild(row);
    filasObservadas.observe(row);
  }

  async function openChat(chat) {
    const vista = chat.endsWith('@newsletter') ? 'channels' : 'chats';
    guardarBorrador();
    if (S.current && S.current !== chat && S.current.endsWith('@newsletter') !== chat.endsWith('@newsletter')) {
      if (S.current.endsWith('@newsletter')) S.ultimoCanal = S.current; else S.ultimoChat = S.current;
    }
    S.current = chat;
    ponerBorrador();
    if (vista === 'channels') S.ultimoCanal = chat; else S.ultimoChat = chat;
    if (S.view !== vista) setView(vista);
    S.verTodosIntegrantes = false;
    S.unread[S.perfil + '|' + chat] = 0;
    S.msgs = []; S.oldest = null; S.atStart = false;
    api('set_active_chat', { chat }).catch(() => {});
    $('#empty').hidden = true;
    $('#calls-view').hidden = true;
    $('#settings-view').hidden = true;
    $('#chat').hidden = false;
    cancelarRespuesta();
    const esCanal = chat.endsWith('@newsletter');
    $('#composer').hidden = esCanal;
    $('#solo-admins').hidden = !esCanal;
    // Las llamadas son de una persona a otra.
    $('#btn-voice').hidden = esCanal || isGroup(chat);
    $('#btn-video').hidden = esCanal || isGroup(chat);
    paintHeader();
    mostrarArchivos(false);
    if (S.infoOpen) { renderInfo(); cargarConteoArchivos(); }
    await loadPage(true);
    paintMessages(true);
    marcarLeido(chat);
    if (isGroup(chat) && !S.infoExtra[chat]) cargarInfoExtra(chat);
    if (!isGroup(chat) && !esCanal) api('presencia', { chat }).catch(() => {});
    if (esCanal) {
      const perfil = S.perfil;
      invoke('canal_actualizar', { perfil, canal: chat }).then(async (n) => {
        if (n && perfil === S.perfil && chat === S.current) { S.msgs = []; S.oldest = null; S.atStart = false; await loadPage(true); paintMessages(true); }
      }).catch(() => {});
    }
    canalEnVivo();
    renderList();
    $('#input').focus();
  }

  // Conteos de reacciones en vivo mientras el canal está abierto y a la vista (el servidor pide renovarlo
  // cada minuto y medio, más o menos).
  let vivoTimer = null;
  async function canalEnVivo() {
    clearTimeout(vivoTimer);
    const canal = S.current, perfil = S.perfil;
    if (!canal || !canal.endsWith('@newsletter') || document.hidden) return;
    let seg = 90;
    try { seg = (await invoke('canal_en_vivo', { perfil, canal })) || 90; } catch (e) { seg = 120; }
    if (S.current !== canal || S.perfil !== perfil) return;
    vivoTimer = setTimeout(canalEnVivo, Math.max(30, seg - 10) * 1000);
  }
  document.addEventListener('visibilitychange', () => { if (!document.hidden) canalEnVivo(); });

  async function loadPage(initial) {
    const p0 = S.perfil, c0 = S.current, esta = p0 + '|' + c0;
    // Si se cambia de chat mientras carga otro, el nuevo no espera al anterior.
    if (!c0 || S.atStart || S.loading === esta) return 0;
    S.loading = esta;
    try {
      const page = await api('get_page', { chat: c0, beforeTs: S.oldest });
      if (p0 !== S.perfil || c0 !== S.current) return 0;
      if (page.length < PAGE) S.atStart = true;
      if (page.length) {
        S.oldest = page[0].ts;
        S.msgs = initial ? page : page.concat(S.msgs);
      }
      return page.length;
    } catch (e) {
      toast('No se pudieron cargar los mensajes');
      return 0;
    } finally {
      if (S.loading === esta) S.loading = false;
    }
  }

  // Al escribir "@" en un grupo aparece la lista de participantes. En el cuadro se ve el nombre; al enviar se
  // cambia por el identificador de la persona, que es lo que entiende el servidor.
  const MENC = { lista: [], i: 0, desde: 0, elegidas: [] };
  function cerrarMenciones() { MENC.lista = []; $('#mencion-pop').hidden = true; }
  async function buscarMenciones() {
    const input = $('#input'), chat = S.current;
    const antes = input.value.slice(0, input.selectionStart || 0);
    const m = chat && isGroup(chat) ? /(^|[\s(¿¡])@([^\s@]{0,30})$/u.exec(antes) : null;
    if (!m) { cerrarMenciones(); return; }
    if (!S.infoExtra[chat] || !S.infoExtra[chat].integrantes) {
      await cargarInfoExtra(chat);
      if (S.current !== chat || !S.infoExtra[chat] || !S.infoExtra[chat].integrantes) return;
      return buscarMenciones();
    }
    const simple = (t) => String(t || '').normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
    const q = simple(m[2]);
    MENC.desde = antes.length - m[2].length - 1;
    MENC.lista = S.infoExtra[chat].integrantes
      .filter((p) => !esYo(p.jid) && !esYo(p.numero || ''))
      .map((p) => ({ jid: p.jid, ver: p.numero || p.jid, nombre: nameOf(p.numero || p.jid) }))
      .map((p) => (p.nombre === 'Contacto' ? Object.assign(p, { nombre: nameOf(p.jid) }) : p))
      .filter((p) => !q || simple(p.nombre).split(/\s+/).some((x) => x.startsWith(q)) || simple(p.nombre).startsWith(q) || p.ver.startsWith(q))
      .sort((a, b) => Number(/^\+/.test(a.nombre)) - Number(/^\+/.test(b.nombre)) || a.nombre.localeCompare(b.nombre, 'es'))
      .slice(0, 50);
    MENC.i = 0;
    pintarMenciones();
  }
  function pintarMenciones() {
    const pop = $('#mencion-pop');
    pop.replaceChildren();
    pop.hidden = !MENC.lista.length;
    MENC.lista.forEach((p, i) => {
      const f = el('button', 'mencion-fila' + (i === MENC.i ? ' on' : ''));
      f.type = 'button';
      f.appendChild(avatarSimple(p.ver));
      const mid = el('div', 'grow');
      mid.appendChild(el('div', 'int-nombre', p.nombre));
      const num = formatNumber(p.ver);
      if (num !== p.nombre && num !== 'Contacto') mid.appendChild(el('div', 'int-sub', num));
      f.appendChild(mid);
      f.addEventListener('mousedown', (e) => { e.preventDefault(); elegirMencion(i); });
      pop.appendChild(f);
      if (i === MENC.i) f.scrollIntoView({ block: 'nearest' });
    });
  }
  function elegirMencion(i) {
    const p = MENC.lista[i], input = $('#input');
    if (!p) return;
    const fin = input.selectionStart;
    const puesto = '@' + p.nombre + ' ';
    input.value = input.value.slice(0, MENC.desde) + puesto + input.value.slice(fin);
    input.setSelectionRange(MENC.desde + puesto.length, MENC.desde + puesto.length);
    MENC.elegidas.push({ nombre: p.nombre, jid: p.jid });
    cerrarMenciones();
    input.focus();
  }
  function teclaMencion(e) {
    if (!MENC.lista.length) return false;
    const n = MENC.lista.length;
    if (e.key === 'ArrowDown') MENC.i = (MENC.i + 1) % n;
    else if (e.key === 'ArrowUp') MENC.i = (MENC.i + n - 1) % n;
    else if (e.key === 'Enter' || e.key === 'Tab') { e.preventDefault(); e.stopPropagation(); elegirMencion(MENC.i); return true; }
    else if (e.key === 'Escape') { e.stopPropagation(); cerrarMenciones(); return true; }
    else return false;
    e.preventDefault();
    pintarMenciones();
    return true;
  }
  // "@Ana" -> "@10000000000001", y la lista de mencionados.
  function conMenciones(text, elegidas) {
    const jids = [];
    for (const { nombre, jid } of elegidas.slice().sort((a, b) => b.nombre.length - a.nombre.length)) {
      const exacto = new RegExp('@' + nombre.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '(?![\\p{L}\\p{N}_])', 'gu');
      text = text.replace(exacto, () => {
        if (!jids.includes(jid)) jids.push(jid);
        return '@' + jid.split('@')[0].split(':')[0];
      });
    }
    return { text, jids };
  }

  // Cada chat conserva lo que se quedó escribiendo: al cambiar no se le manda a otra persona. Se guarda en el equipo
  // para que tampoco se pierda al cerrar o actualizar la app.
  const guardarBorradores = () => localStorage.setItem('wa-borradores', JSON.stringify(S.borradores));
  function anotarBorrador(perfil, chat, texto, elegidas) {
    const k = perfil + '|' + chat;
    if (texto.trim()) S.borradores[k] = { texto, elegidas };
    else if (S.borradores[k]) delete S.borradores[k];
    else return;
    guardarBorradores();
  }
  function guardarBorrador() {
    if (S.current) anotarBorrador(S.perfil, S.current, $('#input').value, MENC.elegidas);
  }
  function ponerBorrador() {
    const b = S.borradores[S.perfil + '|' + S.current] || { texto: '', elegidas: [] };
    $('#input').value = b.texto;
    MENC.elegidas = b.elegidas.slice();
    cerrarMenciones();
    cerrarRapidos();
    $('#send').innerHTML = ico(b.texto ? 'send' : 'mic');
  }
  function olvidarBorradores(perfil) {
    for (const k of Object.keys(S.borradores)) if (k.startsWith(perfil + '|')) delete S.borradores[k];
    guardarBorradores();
    if (perfil === S.perfil) ponerBorrador();
  }

  // Lo que se manda del mensaje citado al responder (texto, o tipo de archivo con su miniatura).
  function citaDe(r) {
    const tipo = r.media && r.media.tipo !== 'texto' ? r.media.tipo : null;
    return {
      id: r.id,
      autor: r.from_me ? '' : (isGroup(r.chat) ? r.sender : r.chat),
      texto: tipo === 'documento' ? (r.media.nombre || 'Documento') : (r.text || resumenDe(r)),
      tipo,
      miniatura: tipo && r.media.miniatura ? r.media.miniatura : null,
    };
  }
  async function sendMessage(ev) {
    ev.preventDefault();
    const input = $('#input');
    const escrito = input.value.trim();
    if (!escrito || !S.current) return;
    const p0 = S.perfil, c0 = S.current;
    const elegidas = MENC.elegidas;
    const { text, jids: menciones } = isGroup(c0) ? conMenciones(escrito, elegidas) : { text: escrito, jids: [] };
    anotarBorrador(p0, c0, '', []);
    ponerBorrador();
    S.pegado = true;
    pegarAbajo();
    const r = S.respondiendo;
    cancelarRespuesta();
    if (S.escribiendoYo) { clearTimeout(S.escribiendoYo.fin); invoke('escribiendo', { perfil: p0, chat: c0, activo: false }).catch(() => {}); S.escribiendoYo = null; }
    try {
      let m;
      if (r) {
        m = await api('enviar_respuesta', { chat: c0, texto: text, cita: citaDe(r), menciones });
      } else {
        m = await api('send_text', { chat: c0, text, menciones });
      }
      if (p0 === S.perfil && c0 === S.current) {
        S.msgs.push(m);
        appendMessage(m);
        S.pegado = true;
        pegarAbajo();
      }
      refreshChats();
    } catch (e) {
      // No se envió: vuelve al cuadro de su chat, si no se empezó a escribir otra cosa.
      const aqui = p0 === S.perfil && c0 === S.current;
      if (!(aqui ? input.value : (S.borradores[p0 + '|' + c0] || {}).texto)) anotarBorrador(p0, c0, escrito, elegidas);
      if (aqui && !input.value) ponerBorrador(); else renderList();
      toast(String(e));
    }
  }

  // ---------- llamadas ----------
  function callIsActive() { return S.call.phase !== 'idle'; }
  const enLlamada = () => ['outgoing', 'connecting', 'connected'].includes(S.call.phase);

  function paintCall() {
    const c = S.call, caja = $('#call');
    clearInterval(S.callTimer);
    // Mientras suena basta el recuadro de la esquina, que tiene los botones para contestar.
    if (c.phase === 'idle' || c.phase === 'incoming') { caja.hidden = true; return; }
    caja.hidden = false;
    if (!$('#visor').hidden) cerrarVisor();
    const hablando = c.phase === 'connected', video = c.phase !== 'ended' && !!(c.camara || c.video_otro);
    const imagen = hablando && !!c.video_otro && V.imagen;
    caja.classList.toggle('con-video', video);
    caja.classList.toggle('con-camara', video && !!c.camara);
    caja.classList.toggle('con-imagen', imagen);
    $('#call-name').textContent = nameOf(c.peer || S.current || '');
    const av = $('#call-avatar');
    av.className = 'avatar xl';
    av.innerHTML = ico('user');
    const fase = () => {
      $('#call-phase').textContent = hablando ? durTxt(Math.floor((Date.now() - S.callSince) / 1000))
        : { outgoing: 'Llamando…', connecting: 'Conectando…', ended: 'Llamada finalizada' }[c.phase] || '';
    };
    fase();
    if (hablando) S.callTimer = setInterval(fase, 1000);
    $('#call-aviso').textContent = c.espera_video ? 'Esperando a que acepte el video…' : hablando && video && !c.video_otro ? 'Tiene la cámara apagada' : '';
    $('#call-pide').hidden = !c.pide_video || V.ahoraNo;
    const boton = (id, visible, icono, titulo, on) => {
      const b = $(id);
      b.hidden = !visible;
      b.className = 'round' + (on ? ' on' : '');
      b.innerHTML = ico(icono);
      b.title = titulo;
    };
    boton('#call-mute', true, c.muted ? 'micOff' : 'mic', c.muted ? 'Activar el micrófono' : 'Silenciar el micrófono', c.muted);
    boton('#call-cam', hablando && !isGroup(c.peer || ''), video && !c.camara ? 'videoOff' : 'video', c.camara ? 'Apagar la cámara' : video ? 'Encender la cámara' : 'Pasar a videollamada', video && !c.camara);
    boton('#call-cambiar', video && c.camara && V.varias, 'cambiar', 'Cambiar de cámara');
    boton('#call-girar', imagen, 'girar', 'Girar la imagen');
    $('#call-hang').innerHTML = ico('hang');
  }

  function applyCallState(st) {
    if (S.incoming && S.incoming.perfil === st.perfil && !st.sonando) quitarEntrante();
    // Con varias cuentas, lo que pase en otra no tapa la llamada en la que se está.
    if (enLlamada() && st.perfil !== S.call.perfil) return;
    const prev = S.call;
    S.call = st;
    if (st.phase === 'connected' && prev.phase !== 'connected') S.callSince = Date.now() - (st.elapsed_ms || 0);
    if (st.phase === 'ended') setTimeout(() => { if (S.call.phase === 'ended') { S.call = { phase: 'idle' }; paintCall(); } }, 1600);
    if (st.video_otro !== prev.video_otro) V.imagen = false;
    if (!st.pide_video) V.ahoraNo = false;
    if (prev.espera_video && st.phase === 'connected' && !st.camara) toast('No aceptó pasar a videollamada');
    ajustarVideo();
    paintCall();
  }

  async function startCall(video, chat = S.current) {
    if (!chat) return;
    if (callIsActive() || V.ocupada) { toast('Ya hay una llamada en curso'); return; }
    const perfil = S.perfil;
    let estado = null;
    V.ocupada = true;
    try {
      // La cámara se abre antes de marcar: si no se puede, todavía se está a tiempo de llamar con voz.
      if (video) {
        const falla = await abrirCamara().then(() => '', (e) => e.message);
        if (falla && !(await confirmar(falla + ' ¿Quieres hacer una llamada de voz?', 'Llamada de voz'))) return;
        video = !falla;
      }
      await invoke('call_start', { perfil, chat, video });
      estado = await invoke('call_state', { perfil });
    } catch (e) {
      toast(String(e));
    } finally {
      V.ocupada = false;
      applyCallState(estado || S.call);
    }
  }

  function showIncoming(inc) {
    S.incoming = inc;
    $('#in-name').textContent = nameOf(inc.peer);
    $('#in-tipo').textContent = inc.video ? 'Videollamada entrante' : 'Llamada entrante';
    $('#in-avatar').className = 'avatar';
    $('#in-avatar').innerHTML = ico('user');
    $('#in-video').hidden = !inc.video;
    $('#in-video').innerHTML = ico('video');
    $('#in-accept').innerHTML = ico('accept');
    $('#in-accept').title = inc.video ? 'Contestar sin cámara' : 'Contestar';
    $('#in-decline').innerHTML = ico('hang');
    $('#incoming').hidden = false;
  }

  function quitarEntrante() {
    S.incoming = null;
    $('#incoming').hidden = true;
  }

  async function contestar(camara) {
    if (!S.incoming) return;
    const { perfil, peer } = S.incoming;
    quitarEntrante();
    // Si había otra llamada, Rust la cuelga; aquí se suelta su video.
    S.call = { phase: 'idle' };
    ajustarVideo();
    applyCallState({ phase: 'connecting', perfil, peer });
    // La cámara se abre sola al llegar el estado de la llamada: contestar no espera a que arranque.
    try { await invoke('call_accept', { perfil, camara }); } catch (e) {
      toast(String(e));
      applyCallState(await invoke('call_state', { perfil }).catch(() => ({ phase: 'idle', perfil })));
    }
  }

  // ---------- video de la llamada ----------
  // Rust dice si nuestra cámara y la de la otra persona están encendidas. Aquí se abre y se cierra la cámara según eso,
  // para que nunca quede encendida sin que se vea.
  const V = { camara: null, abriendo: null, envio: null, recibo: null, ocupada: false, imagen: false, varias: false, ahoraNo: false };

  function abrirCamara() {
    if (V.camara) return Promise.resolve();
    if (!V.abriendo) {
      terminarPrueba();
      V.abriendo = WVideo.abrirCamara().then(async (camara) => {
        V.camara = camara;
        $('#call-yo').srcObject = camara;
        V.varias = (await WVideo.camaras()).length > 1;
      }).finally(() => { V.abriendo = null; });
    }
    return V.abriendo;
  }

  function dejarDeMandar() {
    if (V.envio) V.envio.parar();
    V.envio = null;
  }

  function cerrarCamara() {
    dejarDeMandar();
    if (V.camara) V.camara.getTracks().forEach((t) => t.stop());
    V.camara = null;
    $('#call-yo').srcObject = null;
  }

  function ajustarVideo() {
    const c = S.call, hablando = c.phase === 'connected', viva = enLlamada();
    const encendida = viva && !!c.camara;
    if (encendida && !V.camara && !V.ocupada) {
      abrirCamara().then(() => { ajustarVideo(); paintCall(); }, (e) => { toast(e.message); ponerCamara(false); });
    }
    if (!encendida && !V.ocupada) cerrarCamara();
    // Mientras suena o falta que acepte el video no hay a quién mandárselo.
    if (encendida && hablando && !c.espera_video && V.camara) {
      if (!V.envio) V.envio = WVideo.enviar(V.camara, c.perfil, (motivo) => { V.envio = null; if (motivo) { toast(motivo); ponerCamara(false); } });
    } else dejarDeMandar();
    if (hablando && c.video_otro && !V.recibo) {
      V.recibo = WVideo.recibir(c.perfil, $('#call-otro'), () => { if (!V.imagen) { V.imagen = true; paintCall(); } });
    }
    if (!viva && V.recibo) { V.recibo.parar(); V.recibo = null; }
  }

  // En una llamada de voz, encender la cámara le pide a la otra persona pasar a videollamada.
  async function ponerCamara(encender) {
    if (V.ocupada) return;
    V.ocupada = true;
    const { perfil, pide_video: pide } = S.call;
    try {
      // Si es la otra persona quien lo pide, espera pocos segundos: primero se acepta y luego se abre la cámara.
      if (encender && !pide) await abrirCamara();
      if (!encender) { S.call = { ...S.call, camara: false, espera_video: false }; cerrarCamara(); }
      await invoke('call_video', { perfil, encender });
    } catch (e) { toast(e.message || String(e)); }
    const estado = await invoke('call_state', { perfil }).catch(() => S.call);
    V.ocupada = false;
    applyCallState(estado);
    ajustarVideo();
  }

  async function otraCamara() {
    if (V.ocupada || !V.camara) return;
    V.ocupada = true;
    const usada = V.camara.getVideoTracks()[0].getSettings().deviceId;
    try {
      const lista = await WVideo.camaras();
      WVideo.elegir(lista[(lista.findIndex((d) => d.deviceId === usada) + 1) % lista.length].deviceId);
      cerrarCamara();
      await abrirCamara();
    } catch (e) { toast(e.message); }
    V.ocupada = false;
    ajustarVideo();
    paintCall();
  }

  // «Probar cámara»: se ve la imagen como le llegaría a la otra persona, ya comprimida y vuelta a abrir.
  const AYUDA_CAMARA = 'Así te verá la otra persona. La imagen de la prueba no sale de esta computadora.';
  let prueba = null;

  async function listarCamaras() {
    const lista = (await WVideo.camaras()).filter((d) => d.deviceId), sel = $('#set-camara');
    sel.replaceChildren(new Option('La predeterminada', ''), ...lista.map((d, i) => new Option(d.label || `Cámara ${i + 1}`, d.deviceId)));
    sel.value = lista.some((d) => d.deviceId === WVideo.elegida()) ? WVideo.elegida() : '';
  }

  function terminarPrueba(motivo) {
    $('#cam-estado').textContent = motivo || AYUDA_CAMARA;
    if (!prueba) return;
    const { camara, envio, recibo, reloj } = prueba;
    prueba = null;
    clearInterval(reloj);
    envio.parar();
    recibo.parar();
    camara.getTracks().forEach((t) => t.stop());
    invoke('video_prueba', { activa: false }).catch(() => {});
    $('#cam-lienzo').hidden = true;
    $('#cam-probar').textContent = 'Probar cámara';
  }

  async function probarCamara() {
    if (prueba) { terminarPrueba(); return; }
    if (callIsActive()) { toast('Termina la llamada para probar la cámara'); return; }
    const b = $('#cam-probar');
    b.disabled = true;
    try {
      const camara = await WVideo.abrirCamara();
      await invoke('video_prueba', { activa: true });
      let antes = 0, segundos = 0;
      prueba = {
        camara,
        envio: WVideo.enviar(camara, '', terminarPrueba),
        recibo: WVideo.recibir('', $('#cam-lienzo'), () => { $('#cam-lienzo').hidden = false; }),
        reloj: setInterval(() => {
          const { ancho, alto, cuadros } = prueba.recibo.info;
          segundos += 1;
          if (cuadros) $('#cam-estado').textContent = `${AYUDA_CAMARA} ${ancho}×${alto}, ${cuadros - antes} imágenes por segundo.`;
          else if (segundos > 5) terminarPrueba('La cámara está encendida, pero no manda imagen.');
          antes = cuadros;
        }, 1000),
      };
      b.textContent = 'Detener';
      if (S.view !== 'settings') terminarPrueba();
      // Los nombres de las cámaras se conocen hasta que se abre alguna.
      listarCamaras();
    } catch (e) { terminarPrueba(e.message || String(e)); }
    b.disabled = false;
  }

  const duracionTxt = (seg) => {
    const h = Math.floor(seg / 3600), m = Math.floor((seg % 3600) / 60), s = seg % 60;
    return h ? `${h} h ${m} min` : m ? `${m} min${s ? ` ${s} s` : ''}` : `${s} s`;
  };
  function estadoLlamada(r) {
    const tipo = r.video ? 'Videollamada' : 'Llamada';
    if (r.missed) return { texto: r.video ? 'Videollamada perdida' : 'Perdida', icono: 'phoneMiss', mal: true };
    if (r.en_otro) {
      const que = r.resultado === 'rechazada' ? 'rechazada en otro dispositivo' : 'contestada en otro dispositivo';
      return { texto: r.video ? tipo + ' ' + que : que[0].toUpperCase() + que.slice(1), icono: 'phoneIn' };
    }
    if (r.resultado === 'rechazada') return { texto: r.incoming ? 'Rechazada' : 'No contestó', icono: r.incoming ? 'phoneIn' : 'phoneOut' };
    if (r.resultado === 'sin_respuesta') return { texto: 'Sin respuesta', icono: 'phoneOut' };
    if (r.resultado === 'fallida') return { texto: 'No se pudo conectar', icono: r.incoming ? 'phoneIn' : 'phoneOut' };
    return { texto: (r.video ? tipo + ' ' : '') + (r.incoming ? (r.video ? 'entrante' : 'Entrante') : (r.video ? 'saliente' : 'Saliente')), icono: r.incoming ? 'phoneIn' : 'phoneOut' };
  }
  let llamadasPidiendo = false;
  async function pedirLlamadas() {
    if (llamadasPidiendo) return;
    llamadasPidiendo = true;
    $('#calls-sync').classList.add('girando');
    const p0 = S.perfil;
    try {
      await api('llamadas_sincronizar');
      // Llegan un momento después; la lista se repinta sola.
      setTimeout(() => { if (p0 === S.perfil && S.view === 'calls') loadCalls(); }, 2500);
      toast('Llamadas sincronizadas con tu teléfono');
    } catch (e) { toast(String(e)); }
    llamadasPidiendo = false;
    $('#calls-sync').classList.remove('girando');
  }

  async function loadCalls() {
    const box = $('#calls-body');
    let rows = [];
    const p0 = S.perfil;
    try { rows = await api('call_log'); } catch (e) { rows = []; }
    if (p0 !== S.perfil) return;
    const arriba = box.scrollTop;
    box.replaceChildren();
    if (!rows.length) {
      const v = el('div', 'calls-vacio');
      v.appendChild(el('p', 'muted', 'Aquí aparecen tus llamadas, también las que haces y recibes en el teléfono.'));
      const b = el('button', 'ghost-btn primary', 'Traer las llamadas del teléfono');
      b.type = 'button';
      b.addEventListener('click', pedirLlamadas);
      v.appendChild(b);
      box.appendChild(v);
      return;
    }
    // Varias seguidas de la misma persona, el mismo día y del mismo tipo van en un solo renglón: "Ana (3)".
    const grupos = [];
    for (const r of rows) {
      const g = grupos[grupos.length - 1];
      const misma = g && (g.r.peer === r.peer || altDe(g.r.peer) === r.peer) && g.r.missed === r.missed && dayKey(g.r.ts) === dayKey(r.ts);
      if (misma) g.n += 1; else grupos.push({ r, n: 1 });
    }
    let dia = '';
    for (const { r, n } of grupos) {
      const d = isToday(r.ts) ? 'Hoy' : isYesterday(r.ts) ? 'Ayer' : new Date(r.ts * 1000).toLocaleDateString('es-MX', { day: 'numeric', month: 'long', year: new Date(r.ts * 1000).getFullYear() === new Date().getFullYear() ? undefined : 'numeric' });
      if (d !== dia) { box.appendChild(el('div', 'grupo-titulo', d)); dia = d; }
      const e = estadoLlamada(r);
      const grupo = isGroup(r.peer);
      const item = el('div', 'call-row');
      item.appendChild(avatarEl(r.peer, ''));
      const mid = el('div', 'mid');
      mid.appendChild(el('div', 'n' + (e.mal ? ' miss' : ''), nameOf(r.peer) + (n > 1 ? ` (${n})` : '')));
      const s = el('div', 's' + (e.mal ? ' miss' : ''));
      s.innerHTML = ico(e.icono);
      const varios = (r.participantes || []).length;
      s.appendChild(document.createTextNode(`${e.texto} · ${hhmm(r.ts)}${r.duration_secs && n === 1 ? ' · ' + duracionTxt(r.duration_secs) : ''}${varios > 1 ? ` · ${varios} personas` : ''}`));
      if (varios) s.title = r.participantes.map(nameOf).join(', ');
      mid.appendChild(s);
      item.appendChild(mid);
      item.title = 'Abrir el chat';
      item.addEventListener('click', () => abrirChatCon(r.peer));
      if (!grupo) {
        const btn = el('button', 'icon-btn');
        btn.innerHTML = ico(r.video ? 'video' : 'voice');
        btn.title = r.video ? 'Videollamada' : 'Llamar';
        btn.addEventListener('click', (ev) => { ev.stopPropagation(); startCall(!!r.video, r.peer); });
        item.appendChild(btn);
      }
      box.appendChild(item);
    }
    box.scrollTop = arriba;
  }

  // ---------- cuentas (perfiles, estilo contenedores) ----------
  // Cada cuenta tiene su conexión, sus chats y sus avisos. Todas siguen sincronizando en segundo
  // plano; al cambiar de cuenta solo cambia la vista, sin recargar ninguna conexión.
  const perfilActual = () => S.perfiles.find((p) => p.id === S.perfil) || {};
  const perfilNombre = (id) => (S.perfiles.find((p) => p.id === id) || {}).nombre || '';
  const unreadOf = (chat) => S.unread[S.perfil + '|' + chat] || 0;
  const totalNoLeidos = (perfil) => Object.keys(S.unread)
    .filter((k) => k.startsWith(perfil + '|'))
    .reduce((n, k) => n + (S.unread[k] || 0), 0);
  const initialOf = (nombre) => (Array.from((nombre || '').trim())[0] || '?').toUpperCase();
  const conectada = (estado) => estado === 'connected' || estado === 'syncing';
  const esperaQr = (estado) => estado === 'pairing' || estado === 'starting';

  function renderPerfiles() {
    const box = $('#perfiles');
    if (!box) return;
    box.replaceChildren();
    for (const p of S.perfiles) {
      const b = el('button', 'perfil' + (p.id === S.perfil ? ' on' : ''));
      b.type = 'button';
      b.style.background = p.color || '#64748b';
      const foto = S.fotoCuenta[p.id];
      if (foto) {
        const img = document.createElement('img');
        img.className = 'pfoto';
        img.alt = '';
        img.referrerPolicy = 'no-referrer';
        img.src = foto;
        img.onerror = () => { S.fotoCuenta[p.id] = null; img.replaceWith(document.createTextNode(initialOf(p.nombre))); };
        b.appendChild(img);
      } else {
        b.textContent = initialOf(p.nombre);
      }
      b.title = p.nombre + (conectada(p.estado) ? ' · conectada' : esperaQr(p.estado) ? ' · esperando el código QR' : '');
      b.appendChild(el('i', 'pdot' + (conectada(p.estado) ? ' ok' : esperaQr(p.estado) ? ' wait' : '')));
      const n = p.id === S.perfil ? 0 : totalNoLeidos(p.id);
      if (n > 0) b.appendChild(el('span', 'pbadge', n > 99 ? '99+' : String(n)));
      b.addEventListener('click', () => cambiarPerfil(p.id));
      b.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        const items = [];
        if (p.id !== S.perfil) items.push({ label: 'Abrir esta cuenta', run: () => cambiarPerfil(p.id) });
        items.push({ label: 'Renombrar', run: () => abrirDialogoPerfil('renombrar', p.id) });
        items.push({ label: 'Configurar cuenta', run: () => { cambiarPerfil(p.id).then(() => setView('settings')); } });
        showCtx(e.clientX, e.clientY, items);
      });
      box.appendChild(b);
    }
  }

  function pintarCuenta() {
    const p = perfilActual();
    const info = $('#cuenta-info');
    if (info) {
      info.textContent = p.nombre
        ? `«${p.nombre}» · ${conectada(p.estado) ? 'conectada' : esperaQr(p.estado) ? 'esperando el código QR' : 'sin conexión por ahora'}`
        : '';
    }
    if (!S.confirmLogout) $('#set-logout').textContent = `Cerrar sesión de «${p.nombre || 'esta cuenta'}» en este equipo`;
    if (!S.confirmDelete) $('#set-eliminar').textContent = 'Eliminar este perfil';
    $('#set-eliminar').hidden = !p.nombre || !!p.principal;
  }

  async function recargarPerfiles() {
    const v = await invoke('perfiles_lista');
    S.perfiles = v.perfiles || [];
    renderPerfiles();
    pintarCuenta();
    return v;
  }

  // Cambia la vista a otra cuenta. Las demás siguen conectadas en segundo plano.
  async function cambiarPerfil(id) {
    if (!id || id === S.perfil) return;
    guardarBorrador();
    S.perfil = id;
    S.current = null; S.msgs = []; S.oldest = null; S.atStart = false; S.msgById = {};
    S.chats = [];
    S.prefs = { names: {}, pushNames: {}, lidPn: {}, muted: [], starred: [], labels: [], chatLabels: {} };
    S.pnLid = null;
    S.archivos = [];
    closeInfo();
    hideCtx();
    cerrarRapidos();
    $('#search').value = '';
    $('#list-body').replaceChildren();
    $('#msgs').replaceChildren();
    renderChips();
    renderPerfiles();
    pintarCuenta();
    setView(S.view);
    invoke('perfil_activar', { perfil: id }).catch(() => {});
    let snap = null;
    try { snap = await api('wa_snapshot'); } catch (e) { snap = null; }
    if (S.perfil !== id) return;
    if (!snap) onStatus('error', 'Sin conexión con esta cuenta');
    else if (snap.state === 'pairing' && snap.qr_svg) renderQr(snap.qr_svg, snap.ttl_secs);
    else onStatus(snap.state, snap.detail);
    if (snap.state === 'connected') {
      reintentarFotos(id);
      invoke('mi_cuenta', { perfil: id }).then((y) => { S.yo[id] = y; }).catch(() => {});
    }
    cargarPanel();
    cargarCuenta(id);
    await loadPrefs();
    await refreshChats();
  }

  function onPerfilesChanged(v) {
    S.perfiles = v.perfiles || [];
    renderPerfiles();
    pintarCuenta();
    // Si la cuenta que se veía se eliminó, se pasa a la que indique el servidor (la principal).
    if (S.perfil && !S.perfiles.some((p) => p.id === S.perfil)) cambiarPerfil(v.activo);
  }

  function abrirDialogoPerfil(modo, id) {
    const crear = modo === 'crear';
    S.dlgPerfil = { modo, id: id || null };
    $('#perfil-titulo').textContent = crear ? 'Nueva cuenta' : 'Renombrar perfil';
    $('#perfil-ayuda').textContent = crear
      ? 'Cada cuenta es un Wchat aparte, con sus propios chats y su conexión. Sigue sincronizando aunque no la estés viendo.'
      : 'Así aparecerá en la barra de cuentas.';
    $('#perfil-confirmar').textContent = crear ? 'Crear y vincular' : 'Guardar';
    $('#perfil-nombre').value = crear ? '' : perfilNombre(id);
    $('#perfil-dlg').hidden = false;
    setTimeout(() => $('#perfil-nombre').focus(), 0);
  }

  function cerrarDialogoPerfil() {
    $('#perfil-dlg').hidden = true;
    S.dlgPerfil = null;
  }

  async function confirmarDialogoPerfil() {
    const d = S.dlgPerfil;
    if (!d) return;
    const nombre = $('#perfil-nombre').value.trim();
    if (!nombre) { toast('Escribe un nombre para la cuenta'); return; }
    try {
      if (d.modo === 'crear') {
        const id = await invoke('perfil_crear', { nombre });
        cerrarDialogoPerfil();
        await recargarPerfiles();
        await cambiarPerfil(id);
      } else {
        await invoke('perfil_renombrar', { perfil: d.id, nombre });
        cerrarDialogoPerfil();
        await recargarPerfiles();
        toast('Perfil renombrado');
      }
    } catch (e) { toast(String(e)); }
  }

  // Al conectarse una cuenta se vuelven a pedir las fotos que fallaron mientras no había conexión.
  function reintentarFotos(perfil) {
    const prefijo = perfil + '|';
    let cambio = false;
    for (const k of Object.keys(S.avStatus)) {
      if (k.startsWith(prefijo) && S.avStatus[k] === 'err') { delete S.avStatus[k]; delete S.avIntentos[k]; cambio = true; }
    }
    if (cambio && perfil === S.perfil) { renderList(); paintHeader(); if (S.infoOpen) renderInfo(); }
  }

  // Foto de la propia cuenta, para su círculo en la barra de cuentas.
  async function cargarFotoCuenta(perfil, intento = 1) {
    try {
      const url = await invoke('get_foto_cuenta', { perfil });
      S.fotoCuenta[perfil] = url || null;
      renderPerfiles();
    } catch (e) {
      // Se conserva la foto que ya hubiera y se vuelve a intentar unas pocas veces.
      if (intento < FOTO_INTENTOS) setTimeout(() => cargarFotoCuenta(perfil, intento + 1), 4000 * intento);
    }
  }

  // ---------- enviar archivos: adjuntar, arrastrar y soltar o pegar; con vista previa y pie de foto ----------
  const EXT_IMAGEN = ['jpg', 'jpeg', 'jfif', 'png', 'gif', 'webp'];
  const EXT_VIDEO = ['mp4', 'm4v', 'mov', 'webm', 'mkv', '3gp'];
  const extDe = (nombre) => (String(nombre).includes('.') ? String(nombre).split('.').pop().toLowerCase() : '');
  const nombreDeRuta = (ruta) => String(ruta).split(/[\\/]/).pop() || 'archivo';
  function b64Utf8(texto) {
    const bytes = new TextEncoder().encode(texto);
    let bin = '';
    for (let i = 0; i < bytes.length; i += 1) bin += String.fromCharCode(bytes[i]);
    return btoa(bin);
  }
  function itemDeArchivo(f) {
    const tipo = (f.type || '').split('/')[1] || 'png';
    const nombre = f.name || `imagen-${Date.now()}.${tipo.replace('jpeg', 'jpg')}`;
    const ext = extDe(nombre);
    const visual = EXT_IMAGEN.includes(ext) || EXT_VIDEO.includes(ext);
    return { nombre, archivo: f, bytes: f.size, url: visual ? URL.createObjectURL(f) : null, video: EXT_VIDEO.includes(ext) };
  }
  function itemDeRuta(ruta) {
    const nombre = nombreDeRuta(ruta);
    return { nombre, ruta, video: EXT_VIDEO.includes(extDe(nombre)) };
  }
  function iconoArchivo(nombre) {
    const ext = extDe(nombre).slice(0, 4);
    const d = el('div', 'md-doc-ico', (ext || 'doc').toUpperCase());
    d.style.background = DOC_COLORES[ext] || '#64748b';
    return d;
  }
  function elegirArchivos(modo, agregar = false) {
    $('#adjuntar-menu').hidden = true;
    const input = $('#archivo-input');
    input.value = '';
    input.accept = modo === 'media' ? 'image/*,video/*' : modo === 'audio' ? 'audio/*' : '';
    input.dataset.modo = modo;
    input.dataset.agregar = agregar ? '1' : '';
    input.click();
  }
  function liberarEnvio(env) { for (const it of env.items) if (it.url) URL.revokeObjectURL(it.url); }
  function abrirEnvio(items, opciones = {}) {
    if (S.current && S.current.endsWith('@newsletter') && S.view === 'channels') { toast('Solo los administradores del canal pueden publicar'); return; }
    if (!S.current || S.view !== 'chats') { toast('Abre un chat para enviar archivos'); return; }
    if (!items.length) return;
    if (S.envio) liberarEnvio(S.envio);
    S.envio = { perfil: S.perfil, chat: S.current, items: items.slice(0, 30), sel: 0, documento: !!opciones.documento };
    $('#envio-modo').textContent = S.envio.documento ? 'Enviar como documento a' : 'Enviar a';
    $('#envio-destino').textContent = nameOf(S.current);
    $('#envio-pie').value = '';
    $('#emoji-pop').hidden = true;
    $('#adjuntar-menu').hidden = true;
    $('#envio').hidden = false;
    pintarEnvio();
    setTimeout(() => $('#envio-pie').focus(), 0);
  }
  function cerrarEnvio() {
    if (S.envio) liberarEnvio(S.envio);
    S.envio = null;
    $('#envio').hidden = true;
  }
  function pintarEnvio() {
    const env = S.envio;
    if (!env) return;
    const vista = $('#envio-vista');
    vista.replaceChildren();
    const it = env.items[env.sel] || env.items[0];
    if (it.url && !env.documento) {
      const n = document.createElement(it.video ? 'video' : 'img');
      n.src = it.url;
      if (it.video) { n.controls = true; n.muted = true; } else n.alt = '';
      vista.appendChild(n);
    } else {
      const ficha = el('div', 'envio-ficha');
      ficha.appendChild(iconoArchivo(it.nombre));
      ficha.appendChild(el('div', 'envio-ficha-nombre', it.nombre));
      if (it.bytes) ficha.appendChild(el('div', 'muted small', tamTxt(it.bytes)));
      vista.appendChild(ficha);
    }
    const lista = $('#envio-lista');
    lista.replaceChildren();
    env.items.forEach((x, i) => {
      const t = el('button', 'envio-mini' + (i === env.sel ? ' on' : ''));
      t.type = 'button';
      t.title = x.nombre;
      if (x.url && !x.video) { const img = document.createElement('img'); img.src = x.url; img.alt = ''; t.appendChild(img); } else t.appendChild(iconoArchivo(x.nombre));
      const quitar = el('span', 'envio-quitar', '×');
      quitar.title = 'Quitar';
      quitar.addEventListener('click', (e) => {
        e.stopPropagation();
        if (x.url) URL.revokeObjectURL(x.url);
        env.items.splice(i, 1);
        if (!env.items.length) { cerrarEnvio(); return; }
        env.sel = Math.min(env.sel, env.items.length - 1);
        pintarEnvio();
      });
      t.appendChild(quitar);
      t.addEventListener('click', () => { env.sel = i; pintarEnvio(); });
      lista.appendChild(t);
    });
    const mas = el('button', 'envio-mini envio-mas');
    mas.type = 'button';
    mas.title = 'Agregar archivo';
    mas.innerHTML = ico('plus');
    mas.addEventListener('click', () => elegirArchivos(env.documento ? 'documento' : 'media', true));
    lista.appendChild(mas);
  }
  async function enviarEnvio() {
    const env = S.envio;
    if (!env) return;
    const pie = $('#envio-pie').value.trim();
    S.envio = null;
    $('#envio').hidden = true;
    toast(env.items.length === 1 ? 'Enviando archivo…' : `Enviando ${env.items.length} archivos…`);
    let enviados = 0;
    for (let i = 0; i < env.items.length; i += 1) {
      const it = env.items[i];
      const pieAqui = i === 0 && pie ? pie : null;
      try {
        let msgs;
        if (it.ruta) {
          msgs = await invoke('send_files', { perfil: env.perfil, chat: env.chat, paths: [it.ruta], pie: pieAqui, comoDocumento: env.documento });
        } else {
          const datos = new Uint8Array(await it.archivo.arrayBuffer());
          const meta = { perfil: env.perfil, chat: env.chat, nombre: it.nombre, pie: pieAqui, documento: env.documento };
          msgs = [await invoke('send_datos', datos, { headers: { 'x-meta': b64Utf8(JSON.stringify(meta)) } })];
        }
        enviados += msgs.length;
        if (env.perfil === S.perfil && env.chat === S.current) {
          for (const m of msgs) { S.msgs.push(m); appendMessage(m); }
          S.pegado = true;
          pegarAbajo();
        }
      } catch (err) { toast(String(err)); }
    }
    liberarEnvio(env);
    if (enviados) { toast(enviados === 1 ? 'Archivo enviado' : `${enviados} archivos enviados`); refreshChats(); }
  }

  // ---------- elegir un contacto o un chat: nuevo chat, enviar contacto o reenviar ----------
  function contactosAgenda() {
    const vistos = new Set();
    const lista = [];
    const lp = S.prefs.lidPn || {};
    for (const [jid, nombre] of Object.entries(S.prefs.names || {})) {
      if (!(jid.endsWith('@s.whatsapp.net') || jid.endsWith('@lid'))) continue;
      const pn = jid.endsWith('@lid') ? (lp[jid] || null) : jid;
      const clave = pn || jid;
      if (vistos.has(clave)) continue;
      vistos.add(clave);
      lista.push({ jid: clave, nombre, sub: pn ? formatNumber(pn) : '' });
    }
    return lista.sort((a, b) => a.nombre.localeCompare(b.nombre, 'es'));
  }
  // Si ya hay un chat con esa persona (con su número o su identificador nuevo), se abre ese.
  function chatDe(jid) {
    const existe = (j) => S.chats.some((c) => c.chat === j);
    if (existe(jid)) return jid;
    const alt = altDe(jid);
    if (alt && existe(alt)) return alt;
    return jid;
  }
  function abrirChatCon(jid) { setView('chats'); openChat(chatDe(jid)); }
  // Foto ya conocida o el dibujo de siempre (no pide fotos nuevas para listas largas).
  function avatarSimple(jid) {
    const div = el('div', 'avatar sm' + (isGroup(jid) ? ' group' : ''));
    const url = S.avatars[avKey(jid)];
    if (url) {
      const img = document.createElement('img');
      img.src = url;
      img.alt = '';
      img.referrerPolicy = 'no-referrer';
      img.onerror = () => { img.remove(); div.innerHTML = isGroup(jid) ? ico('group') : ico('user'); };
      div.appendChild(img);
    } else div.innerHTML = isGroup(jid) ? ico('group') : ico('user');
    return div;
  }
  function abrirSelector(opciones) {
    S.selector = opciones;
    $('#sel-titulo').textContent = opciones.titulo;
    $('#sel-buscar').value = '';
    $('#sel-buscar').placeholder = opciones.modo === 'reenviar' ? 'Buscar un chat' : 'Buscar un nombre o número';
    $('#sel-numero').value = '';
    $('#sel-numero-fila').hidden = opciones.modo !== 'nuevo';
    $('#selector').hidden = false;
    pintarSelectorContactos();
    setTimeout(() => $('#sel-buscar').focus(), 0);
  }
  function cerrarSelector() { $('#selector').hidden = true; S.selector = null; }
  function pintarSelectorContactos() {
    if (!S.selector) return;
    const q = sinAcentos($('#sel-buscar').value.trim());
    const lista = $('#sel-lista');
    lista.replaceChildren();
    let items = S.selector.modo === 'reenviar'
      ? S.chats.map((c) => ({ jid: c.chat, nombre: nameOf(c.chat), sub: isGroup(c.chat) ? 'Grupo' : '' }))
      : contactosAgenda();
    if (q) items = items.filter((x) => sinAcentos(`${x.nombre} ${x.sub || ''} ${x.jid.split('@')[0]}`).includes(q));
    const num = S.selector.modo === 'nuevo' ? numeroDeBusqueda($('#sel-buscar').value) : null;
    if (num) {
      const fila = el('button', 'sel-fila sel-fila-numero');
      fila.type = 'button';
      const av = el('div', 'avatar sm fila-numero-av');
      av.innerHTML = ico('voice');
      fila.appendChild(av);
      const tx = el('div', 'sel-tx');
      tx.appendChild(el('div', 'sel-nombre', num.texto));
      tx.appendChild(el('div', 'sel-sub', num.completo ? 'Chatear con este número' : 'Escribe la lada del país, por ejemplo +52'));
      fila.appendChild(tx);
      fila.addEventListener('click', () => { cerrarSelector(); abrirNumero(num); });
      lista.appendChild(fila);
    }
    if (!items.length) {
      if (!num) lista.appendChild(el('div', 'muted small vacio', S.selector.modo === 'reenviar' ? 'No hay chats con ese nombre.' : 'No hay contactos con ese nombre. Puedes escribir el número abajo.'));
      return;
    }
    for (const it of items.slice(0, 500)) {
      const fila = el('button', 'sel-fila');
      fila.type = 'button';
      fila.appendChild(avatarSimple(it.jid));
      const tx = el('div', 'sel-tx');
      tx.appendChild(el('div', 'sel-nombre', it.nombre));
      if (it.sub) tx.appendChild(el('div', 'sel-sub', it.sub));
      fila.appendChild(tx);
      fila.addEventListener('click', () => { const fn = S.selector.alElegir; cerrarSelector(); fn(it); });
      lista.appendChild(fila);
    }
  }
  function abrirNuevoChat() {
    abrirSelector({ titulo: 'Nuevo chat', modo: 'nuevo', alElegir: (it) => abrirChatCon(it.jid) });
  }
  function abrirConNumero() {
    const num = numeroDeBusqueda($('#sel-numero').value);
    if (!num) { toast('Escribe el número, por ejemplo 477 123 4567'); return; }
    if (!num.completo) { toast('Escribe el número con su lada, por ejemplo +52 477 123 4567'); return; }
    cerrarSelector();
    abrirNumero(num);
  }
  function elegirContactoParaEnviar() {
    const chat = S.current, perfil = S.perfil;
    if (!chat) return;
    abrirSelector({
      titulo: 'Enviar contacto',
      modo: 'contacto',
      alElegir: async (it) => {
        const pn = it.jid.endsWith('@s.whatsapp.net') ? it.jid : (altDe(it.jid) || '');
        try {
          const m = await invoke('send_contacto', { perfil, chat, nombre: it.nombre, telefono: pn.split('@')[0] });
          if (perfil === S.perfil && chat === S.current) { S.msgs.push(m); appendMessage(m); S.pegado = true; pegarAbajo(); }
          refreshChats();
        } catch (e) { toast(String(e)); }
      },
    });
  }
  function reenviarMensaje(m) {
    abrirSelector({ titulo: 'Reenviar a…', modo: 'reenviar', alElegir: (it) => reenviar(m, it.jid) });
  }
  async function reenviar(m, destino) {
    const perfil = S.perfil;
    try {
      const md = m.media, menciones = mencionadosEn(m.text);
      let msgs = [];
      if (!md) msgs = [await invoke('send_text', { perfil, chat: destino, text: m.text, menciones })];
      else if (md.tipo === 'contacto') {
        const tel = ((md.extra || '').match(/waid=(\d+)/) || [])[1] || ((md.extra || '').match(/TEL[^:\n]*:\+?([\d ]+)/) || [])[1] || '';
        msgs = [await invoke('send_contacto', { perfil, chat: destino, nombre: md.nombre || 'Contacto', telefono: tel })];
      } else if (md.tipo === 'ubicacion') {
        msgs = [await invoke('send_text', { perfil, chat: destino, text: `📍 ${md.nombre || 'Ubicación'} https://www.google.com/maps?q=${md.extra || ''}` })];
      } else if (md.tipo === 'sticker' || md.tipo === 'gif') {
        msgs = [await invoke(md.tipo === 'gif' ? 'enviar_gif' : 'enviar_sticker', { perfil, chat: destino, clave: `m:${m.chat}|${m.id}` })];
      } else {
        const ruta = await descargar(m);
        msgs = await invoke('send_files', { perfil, chat: destino, paths: [ruta], pie: m.text || null, comoDocumento: md.tipo === 'documento', menciones });
      }
      toast('Mensaje reenviado');
      if (perfil === S.perfil && destino === S.current) { for (const x of msgs) { S.msgs.push(x); appendMessage(x); } S.pegado = true; pegarAbajo(); }
      refreshChats();
    } catch (e) { toast(String(e)); }
  }
  async function eliminarParaMi(m) {
    try {
      await api('eliminar_para_mi', { chat: m.chat, id: m.id });
      S.msgs = S.msgs.filter((x) => x.id !== m.id);
      paintMessages(false);
      refreshChats();
      toast('Mensaje eliminado en este equipo');
    } catch (e) { toast(String(e)); }
  }
  // Opciones al hacer clic derecho en un mensaje.
  function opcionesMensaje(m) {
    const items = [];
    if (typeof opcionesExtra === 'function') items.push(...opcionesExtra(m));
    items.push({ label: 'Reenviar', run: () => reenviarMensaje(m) });
    if (m.text) items.push({ label: 'Copiar texto', run: () => { if (navigator.clipboard) navigator.clipboard.writeText(splitMenciones(m.text).map((p) => (p.mencion ? '@' + p.mencion.nombre : p.texto)).join('')).catch(() => {}); toast('Texto copiado'); } });
    if (m.text && !m.eliminado) items.push({ label: 'Guardar como mensaje rápido', run: () => editarRapido(null, conNombres(m.text).texto) });
    items.push({ label: isStarred(m.id) ? 'Quitar de destacados' : 'Destacar mensaje', run: () => toggleStar(m) });
    if (m.media && m.media.tipo === 'documento') {
      items.push({ label: 'Abrir con la aplicación predeterminada', run: async () => { try { const r = await descargar(m); await api('abrir_archivo', { ruta: r }); } catch (err) { toast(String(err)); } } });
    }
    if (m.media && !['contacto', 'ubicacion'].includes(m.media.tipo)) {
      items.push({ label: 'Mostrar en carpeta', run: async () => { try { const r = await descargar(m); await api('mostrar_en_carpeta', { ruta: r }); } catch (err) { toast(String(err)); } } });
    }
    items.push({ label: 'Eliminar para mí', run: () => eliminarParaMi(m) });
    return items;
  }

  // ---------- estados ----------
  const COLORES_ESTADO = ['#00a884', '#1f7aec', '#7c5cff', '#e8590c', '#d6336c', '#0e8fae', '#2b8a3e', '#5f3dc4', '#c2255c', '#495057', '#b08900', '#364fc7'];
  const FUENTES_ESTADO = [
    { id: 0, familia: "'Segoe UI', system-ui, sans-serif", peso: 500 },
    { id: 2, familia: "'Segoe Script', 'Brush Script MT', cursive", peso: 400 },
    { id: 6, familia: "'Segoe UI', system-ui, sans-serif", peso: 800 },
    { id: 8, familia: "Georgia, 'Times New Roman', serif", peso: 700 },
    { id: 10, familia: "'Courier New', monospace", peso: 700 },
  ];
  const fuenteEstado = (id) => FUENTES_ESTADO.find((f) => f.id === id) || FUENTES_ESTADO[0];
  const cuandoTxt = (ts) => { const d = dayLabel(ts); return `${d === 'HOY' ? 'hoy' : d === 'AYER' ? 'ayer' : d} a las ${hhmm(ts)}`; };

  // La misma persona puede llegar con su número o con su identificador nuevo.
  function clavePersona(jid) {
    const j = sinDispositivo(jid || '');
    if (j.endsWith('@lid')) { const pn = (S.prefs.lidPn || {})[j]; if (pn) return sinDispositivo(pn); }
    return j;
  }
  function agruparEstados() {
    const por = new Map();
    for (const m of S.est.mensajes) {
      const k = m.from_me ? 'yo' : clavePersona(m.sender);
      if (!por.has(k)) por.set(k, { clave: k, autor: m.from_me ? '' : m.sender, propio: !!m.from_me, items: [] });
      por.get(k).items.push(m);
    }
    const grupos = [...por.values()];
    for (const g of grupos) {
      g.items.sort((a, b) => a.ts - b.ts);
      g.vistos = g.items.map((m) => m.from_me || S.est.vistos.has(m.id));
      g.nuevo = g.vistos.some((v) => !v);
      g.ultimo = g.items[g.items.length - 1].ts;
    }
    grupos.sort((a, b) => (Number(b.nuevo) - Number(a.nuevo)) || (b.ultimo - a.ultimo));
    S.est.grupos = grupos;
  }
  function grupoEstadoDe(jid) {
    if (!S.est.grupos.length) return null;
    const k = clavePersona(jid);
    return S.est.grupos.find((g) => !g.propio && g.clave === k) || null;
  }
  async function cargarEstados() {
    const perfil = S.perfil;
    try {
      const r = await api('get_estados');
      if (perfil !== S.perfil) return;
      S.est.mensajes = r.mensajes || [];
      S.est.vistos = new Set(r.vistos || []);
      S.est.vistosPor = r.vistos_por || {};
    } catch (e) { return; }
    agruparEstados();
    if (S.view === 'status' || S.view === 'chats') renderList();
  }
  function alLlegarEstado(m) {
    if (S.est.mensajes.some((x) => x.id === m.id)) return;
    S.est.mensajes.push(m);
    if (m.from_me) S.est.vistosPor[m.id] = S.est.vistosPor[m.id] || [];
    agruparEstados();
    if (S.view === 'status' || S.view === 'chats') renderList();
  }

  // Anillo alrededor de la foto: un tramo por estado, verde si no se ha visto.
  function anilloEl(vistos) {
    const ns = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 100 100');
    svg.setAttribute('class', 'anillo');
    const n = Math.max(1, vistos.length);
    const r = 47;
    const c = 2 * Math.PI * r;
    const hueco = n > 1 ? Math.min(7, c / n / 3) : 0;
    const tramo = c / n;
    for (let i = 0; i < n; i += 1) {
      const k = document.createElementNS(ns, 'circle');
      k.setAttribute('cx', '50');
      k.setAttribute('cy', '50');
      k.setAttribute('r', String(r));
      k.setAttribute('class', vistos[i] ? 'visto' : 'nuevo');
      k.setAttribute('stroke-dasharray', `${tramo - hueco} ${c - tramo + hueco}`);
      k.setAttribute('stroke-dashoffset', String(-(i * tramo) - hueco / 2));
      k.setAttribute('transform', 'rotate(-90 50 50)');
      svg.appendChild(k);
    }
    return svg;
  }
  function conAnillo(av, vistos) {
    const caja = el('div', 'av-anillo');
    caja.appendChild(av);
    caja.appendChild(anilloEl(vistos));
    return caja;
  }
  function avatarCuentaEl(cls) {
    const div = el('div', 'avatar' + (cls ? ' ' + cls : ''));
    const url = S.fotoCuenta[S.perfil];
    if (url) {
      const img = document.createElement('img');
      img.src = url;
      img.alt = '';
      img.referrerPolicy = 'no-referrer';
      img.onerror = () => { img.remove(); div.innerHTML = ico('user'); };
      div.appendChild(img);
    } else div.innerHTML = ico('user');
    return div;
  }

  function renderEstados(body) {
    const mio = S.est.grupos.find((g) => g.propio);
    const fila = rowEl({
      jid: 'yo',
      title: 'Mi estado',
      sub: mio ? `${mio.items.length === 1 ? '1 actualización' : mio.items.length + ' actualizaciones'} · ${cuandoTxt(mio.ultimo)}` : 'Haz clic para añadir una actualización de estado',
      time: '',
      unread: 0,
      fromMe: false,
      avatar: avatarCuentaEl(''),
      anillo: mio ? mio.vistos.map(() => false) : null,
      onClick: (e) => {
        if (mio) abrirVisorEstados('yo');
        else menuEn(e.currentTarget, [{ label: 'Estado de texto', run: nuevoEstadoTexto }, { label: 'Foto o video', run: elegirEstadoMedia }]);
      },
    });
    fila.classList.add('estado-mio');
    const mas = el('button', 'estado-mas');
    mas.type = 'button';
    mas.title = 'Agregar estado';
    mas.innerHTML = ico('plus');
    mas.addEventListener('click', (e) => { e.stopPropagation(); menuEn(mas, [{ label: 'Estado de texto', run: nuevoEstadoTexto }, { label: 'Foto o video', run: elegirEstadoMedia }]); });
    let caja = fila.firstChild;
    if (!caja.classList.contains('av-anillo')) {
      const envoltura = el('div', 'av-anillo sin-anillo');
      fila.replaceChild(envoltura, caja);
      envoltura.appendChild(caja);
      caja = envoltura;
    }
    caja.appendChild(mas);
    body.appendChild(fila);
    const otros = S.est.grupos.filter((g) => !g.propio);
    const recientes = otros.filter((g) => g.nuevo);
    const vistos = otros.filter((g) => !g.nuevo);
    const seccion = (titulo, lista) => {
      if (!lista.length) return;
      body.appendChild(el('div', 'lista-seccion', titulo));
      for (const g of lista) {
        body.appendChild(rowEl({
          jid: g.autor,
          title: nameOf(g.autor),
          sub: cuandoTxt(g.ultimo),
          time: '',
          unread: 0,
          fromMe: false,
          anillo: g.vistos,
          active: !!S.visor && S.visor.grupos[S.visor.gi] && S.visor.grupos[S.visor.gi].clave === g.clave,
          onClick: () => abrirVisorEstados(g.clave),
        }));
      }
    };
    seccion('Recientes', recientes);
    seccion('Vistos', vistos);
    if (!otros.length) {
      const vacio = el('div', 'muted small', 'No hay actualizaciones de estado de tus contactos en las últimas 24 horas.');
      vacio.style.padding = '18px';
      body.appendChild(vacio);
    }
  }

  function abrirVisorEstados(clave) {
    const propios = clave === 'yo';
    const grupos = S.est.grupos.filter((g) => g.propio === propios);
    const gi = propios ? 0 : grupos.findIndex((g) => g.clave === clave);
    if (gi < 0 || !grupos[gi]) return;
    cerrarCreador();
    const g = grupos[gi];
    const k = g.vistos.findIndex((v) => !v);
    S.visor = { grupos, gi, i: k >= 0 ? k : 0, timer: null, pausado: false, restante: 0, inicio: 0, token: 0 };
    $('#estado-vacio').hidden = true;
    $('#visor-estado').hidden = false;
    mostrarEstado();
    renderList();
  }
  function cerrarVisorEstados() {
    const V = S.visor;
    if (!V) return;
    clearTimeout(V.timer);
    const av = $('#ve-contenido').querySelector('video, audio');
    if (av) av.pause();
    S.visor = null;
    $('#visor-estado').hidden = true;
    $('#ve-contenido').replaceChildren();
    if ($('#crear-estado').hidden && $('#estado-media').hidden) $('#estado-vacio').hidden = false;
    agruparEstados();
    if (S.view === 'status' || S.view === 'chats') renderList();
  }
  function barraActual() {
    const V = S.visor;
    const b = V && $('#ve-barras').children[V.i];
    return b ? b.firstChild : null;
  }
  function arrancarTemporizador(ms) {
    const V = S.visor;
    if (!V) return;
    V.restante = ms;
    V.inicio = Date.now();
    V.listo = true;
    const f = barraActual();
    if (f) { f.style.transition = 'none'; f.style.width = '0%'; }
    if (V.pausado) return;
    if (f) { void f.offsetWidth; f.style.transition = `width ${ms}ms linear`; f.style.width = '100%'; }
    V.timer = setTimeout(siguienteEstado, ms);
  }
  function pausarEstado(on) {
    const V = S.visor;
    if (!V || V.pausado === on) return;
    V.pausado = on;
    $('#ve-pausa').innerHTML = ico(on ? 'play' : 'pause');
    $('#ve-pausa').title = on ? 'Continuar' : 'Pausar';
    const av = $('#ve-contenido').querySelector('video, audio');
    if (av) { if (on) av.pause(); else av.play().catch(() => {}); return; }
    if (!V.listo) return;
    const f = barraActual();
    if (on) {
      clearTimeout(V.timer);
      V.restante = Math.max(0, V.restante - (Date.now() - V.inicio));
      if (f) {
        const total = f.parentElement.getBoundingClientRect().width || 1;
        f.style.transition = 'none';
        f.style.width = `${(f.getBoundingClientRect().width / total) * 100}%`;
      }
    } else {
      V.inicio = Date.now();
      if (f) { void f.offsetWidth; f.style.transition = `width ${V.restante}ms linear`; f.style.width = '100%'; }
      V.timer = setTimeout(siguienteEstado, V.restante);
    }
  }
  function siguienteEstado() {
    const V = S.visor;
    if (!V) return;
    const g = V.grupos[V.gi];
    if (V.i < g.items.length - 1) { V.i += 1; mostrarEstado(); return; }
    if (V.gi < V.grupos.length - 1) {
      V.gi += 1;
      const k = V.grupos[V.gi].vistos.findIndex((v) => !v);
      V.i = k >= 0 ? k : 0;
      mostrarEstado();
      renderList();
      return;
    }
    cerrarVisorEstados();
  }
  function anteriorEstado() {
    const V = S.visor;
    if (!V) return;
    if (V.i > 0) V.i -= 1;
    else if (V.gi > 0) { V.gi -= 1; V.i = V.grupos[V.gi].items.length - 1; renderList(); }
    mostrarEstado();
  }
  function textoEstadoEl(m, md) {
    const [color, fuente] = String((md && md.extra) || '#00a884|0').split('|');
    const caja = el('div', 've-texto-fondo');
    caja.style.background = /^#[0-9a-f]{6}$/i.test(color) ? color : '#00a884';
    const t = el('div', 've-texto', m.text || '');
    const f = fuenteEstado(Number(fuente || 0));
    t.style.fontFamily = f.familia;
    t.style.fontWeight = String(f.peso);
    const n = (m.text || '').length;
    t.style.fontSize = n < 40 ? '34px' : n < 120 ? '27px' : n < 300 ? '21px' : '17px';
    caja.appendChild(t);
    return caja;
  }
  async function mostrarEstado() {
    const V = S.visor;
    if (!V) return;
    clearTimeout(V.timer);
    V.listo = false;
    const token = ++V.token;
    const g = V.grupos[V.gi];
    const m = g.items[V.i];
    const barras = $('#ve-barras');
    barras.replaceChildren();
    g.items.forEach((x, k) => {
      const b = el('div', 've-barra');
      const f = el('div', 've-lleno');
      if (k < V.i) f.style.width = '100%';
      b.appendChild(f);
      barras.appendChild(b);
    });
    const av = g.propio ? avatarCuentaEl('sm') : avatarEl(g.autor, 'sm');
    av.id = 've-avatar';
    $('#ve-avatar').replaceWith(av);
    $('#ve-nombre').textContent = g.propio ? 'Mi estado' : nameOf(g.autor);
    $('#ve-hora').textContent = cuandoTxt(m.ts);
    $('#ve-pausa').innerHTML = ico(V.pausado ? 'play' : 'pause');
    $('#ve-ant').disabled = V.gi === 0 && V.i === 0;
    const caja = $('#ve-contenido');
    const viejo = caja.querySelector('video, audio');
    if (viejo) viejo.pause();
    caja.replaceChildren();
    $('#ve-pie').textContent = '';
    $('#ve-pie').hidden = true;
    const md = m.media;
    if (!m.from_me && !S.est.vistos.has(m.id)) {
      S.est.vistos.add(m.id);
      g.vistos[V.i] = true;
      invoke('marcar_estado_visto', { perfil: S.perfil, id: m.id, autor: m.sender }).catch(() => {});
    }
    $('#ve-responder').hidden = g.propio;
    $('#ve-texto').placeholder = g.propio ? '' : `Responder a ${nombreCorto(g.autor)}…`;
    pintarVistas();
    if (!md || md.tipo === 'texto') {
      caja.appendChild(textoEstadoEl(m, md));
      arrancarTemporizador(Math.min(12000, 4500 + (m.text || '').length * 50));
      return;
    }
    if (m.text) { $('#ve-pie').textContent = m.text; $('#ve-pie').hidden = false; }
    const esVideo = md.tipo === 'video' || md.tipo === 'gif';
    const esAudio = md.tipo === 'nota' || md.tipo === 'audio';
    const previa = md.miniatura ? `data:image/jpeg;base64,${md.miniatura}` : null;
    if (previa && !esAudio) {
      const p = document.createElement('img');
      p.className = 've-previa';
      p.src = previa;
      p.alt = '';
      caja.appendChild(p);
    }
    const cargando = el('div', 've-cargando');
    caja.appendChild(cargando);
    let ruta;
    try {
      ruta = await descargar(m);
    } catch (e) {
      if (!S.visor || token !== V.token) return;
      cargando.remove();
      caja.appendChild(el('div', 've-error', 'No se pudo cargar este estado. Puede que ya no esté disponible.'));
      arrancarTemporizador(3500);
      return;
    }
    if (!S.visor || token !== V.token) return;
    const src = window.__TAURI__.core.convertFileSrc(ruta);
    if (esVideo || esAudio) {
      const v = document.createElement(esVideo ? 'video' : 'audio');
      v.className = esVideo ? 've-video' : 've-audio';
      v.src = src;
      v.playsInline = true;
      if (md.tipo === 'gif') { v.muted = true; v.loop = false; }
      v.addEventListener('loadeddata', () => { cargando.remove(); const p = caja.querySelector('.ve-previa'); if (p) p.remove(); });
      v.addEventListener('timeupdate', () => {
        const f = barraActual();
        if (f && v.duration) { f.style.transition = 'none'; f.style.width = `${(v.currentTime / v.duration) * 100}%`; }
      });
      v.addEventListener('ended', () => { if (S.visor && token === S.visor.token) siguienteEstado(); });
      v.addEventListener('error', () => { if (S.visor && token === S.visor.token) { cargando.remove(); arrancarTemporizador(3000); } });
      if (esAudio) {
        const ic = el('div', 've-audio-ic');
        ic.innerHTML = ico('mic');
        caja.appendChild(ic);
      }
      caja.appendChild(v);
      V.listo = true;
      if (!V.pausado) v.play().catch(() => { v.muted = true; v.play().catch(() => {}); });
      return;
    }
    const img = document.createElement('img');
    img.className = 've-imagen';
    img.alt = '';
    img.onload = () => {
      if (!S.visor || token !== S.visor.token) return;
      cargando.remove();
      const p = caja.querySelector('.ve-previa');
      if (p) p.remove();
      arrancarTemporizador(6000);
    };
    img.onerror = () => { if (S.visor && token === S.visor.token) { cargando.remove(); arrancarTemporizador(3000); } };
    img.src = src;
    caja.appendChild(img);
  }
  function pintarVistas() {
    const V = S.visor;
    const caja = $('#ve-vistas');
    if (!V) { caja.hidden = true; return; }
    const g = V.grupos[V.gi];
    const m = g.items[V.i];
    if (!g.propio || !m) { caja.hidden = true; return; }
    const n = (S.est.vistosPor[m.id] || []).length;
    caja.hidden = false;
    caja.innerHTML = ico('ojo');
    caja.appendChild(document.createTextNode(n === 1 ? ' 1 vista' : ` ${n} vistas`));
  }
  async function mostrarQuienVio() {
    const V = S.visor;
    if (!V) return;
    const m = V.grupos[V.gi].items[V.i];
    pausarEstado(true);
    await cargarEstados();
    const quienes = (S.est.vistosPor[m.id] || []).filter(Boolean);
    const cuerpo = $('#lista-cuerpo');
    cuerpo.replaceChildren();
    $('#lista-titulo').textContent = quienes.length ? `Visto por ${quienes.length}` : 'Nadie lo ha visto todavía';
    for (const j of quienes) {
      const fila = el('div', 'sel-fila');
      fila.appendChild(avatarSimple(j));
      const t = el('div', 'sel-tx');
      t.appendChild(el('div', 'sel-nombre', nameOf(j)));
      fila.appendChild(t);
      cuerpo.appendChild(fila);
    }
    $('#lista-dlg').hidden = false;
  }
  async function responderEstado(e) {
    e.preventDefault();
    const V = S.visor;
    if (!V) return;
    const texto = $('#ve-texto').value.trim();
    if (!texto) return;
    const m = V.grupos[V.gi].items[V.i];
    const tipo = m.media && m.media.tipo !== 'texto' ? m.media.tipo : null;
    const cita = { id: m.id, autor: m.sender, texto: m.text || resumenDe(m), tipo, miniatura: tipo && m.media.miniatura ? m.media.miniatura : null, chat: 'status@broadcast' };
    try {
      await api('enviar_respuesta', { chat: chatDe(m.sender), texto, cita });
      $('#ve-texto').value = '';
      $('#ve-texto').blur();
      toast('Respuesta enviada');
      refreshChats();
    } catch (err) { toast(String(err)); }
  }

  // Crear un estado: texto con color de fondo, o una foto o un video.
  const CE = { color: 0, fuente: 0, archivo: null, url: null };
  function cerrarCreador() {
    $('#crear-estado').hidden = true;
    $('#estado-media').hidden = true;
    if (!S.visor) $('#estado-vacio').hidden = false;
    $('#ce-texto').value = '';
    $('#em-pie').value = '';
    $('#em-vista').replaceChildren();
    CE.archivo = null;
    if (CE.url) { URL.revokeObjectURL(CE.url); CE.url = null; }
  }
  function pintarCreador() {
    $('#crear-estado').style.background = COLORES_ESTADO[CE.color];
    const f = FUENTES_ESTADO[CE.fuente];
    const t = $('#ce-texto');
    t.style.fontFamily = f.familia;
    t.style.fontWeight = String(f.peso);
    const n = t.value.length;
    t.style.fontSize = n < 40 ? '34px' : n < 120 ? '27px' : n < 300 ? '21px' : '17px';
  }
  function nuevoEstadoTexto() {
    if (S.view !== 'status') setView('status');
    if (S.visor) cerrarVisorEstados();
    cerrarCreador();
    $('#estado-vacio').hidden = true;
    $('#crear-estado').hidden = false;
    pintarCreador();
    setTimeout(() => $('#ce-texto').focus(), 0);
  }
  async function publicarTexto() {
    const texto = $('#ce-texto').value.trim();
    if (!texto) { toast('Escribe algo para tu estado'); return; }
    const b = $('#ce-enviar');
    b.disabled = true;
    try {
      const m = await api('publicar_estado_texto', { texto, color: COLORES_ESTADO[CE.color], fuente: FUENTES_ESTADO[CE.fuente].id });
      alLlegarEstado(m);
      cerrarCreador();
      toast('Estado publicado');
    } catch (e) { toast(String(e)); } finally { b.disabled = false; }
  }
  function elegirEstadoMedia() {
    const i = $('#estado-input');
    i.value = '';
    i.click();
  }
  function prepararEstadoMedia(archivo) {
    if (!archivo) return;
    const esVideo = archivo.type.startsWith('video/');
    if (!esVideo && !archivo.type.startsWith('image/')) { toast('Elige una foto o un video'); return; }
    if (esVideo && !/mp4|quicktime|m4v/.test(archivo.type)) { toast('Usa un video MP4'); return; }
    if (archivo.size > 64 * 1024 * 1024) { toast('El archivo es demasiado grande (máximo 64 MB)'); return; }
    if (S.view !== 'status') setView('status');
    if (S.visor) cerrarVisorEstados();
    cerrarCreador();
    CE.archivo = archivo;
    CE.url = URL.createObjectURL(archivo);
    const vista = $('#em-vista');
    const e = document.createElement(esVideo ? 'video' : 'img');
    e.src = CE.url;
    if (esVideo) { e.controls = true; e.playsInline = true; }
    vista.appendChild(e);
    $('#estado-vacio').hidden = true;
    $('#estado-media').hidden = false;
    setTimeout(() => $('#em-pie').focus(), 0);
  }
  function lienzoDe(fuente, w, h, max) {
    const k = Math.min(1, max / Math.max(w, h, 1));
    const c = document.createElement('canvas');
    c.width = Math.max(1, Math.round(w * k));
    c.height = Math.max(1, Math.round(h * k));
    const ctx = c.getContext('2d');
    ctx.fillStyle = '#000';
    ctx.fillRect(0, 0, c.width, c.height);
    ctx.drawImage(fuente, 0, 0, c.width, c.height);
    return c;
  }
  // Las fotos van en JPEG (hasta 1600 px) y cada estado lleva su miniatura, como en el teléfono.
  async function prepararArchivoEstado(archivo) {
    const url = URL.createObjectURL(archivo);
    try {
      if (archivo.type.startsWith('video/')) {
        const v = document.createElement('video');
        v.muted = true;
        v.preload = 'auto';
        v.src = url;
        await new Promise((ok, mal) => { v.onloadeddata = ok; v.onerror = () => mal(new Error('No se pudo leer el video')); });
        const segundos = Math.round(v.duration || 0);
        if (segundos > 60) throw new Error('El video dura más de 60 segundos');
        await new Promise((ok) => { v.onseeked = ok; v.currentTime = Math.min(0.5, (v.duration || 1) / 3); setTimeout(ok, 1500); });
        const miniatura = lienzoDe(v, v.videoWidth, v.videoHeight, 120).toDataURL('image/jpeg', 0.6).split(',')[1];
        return { datos: new Uint8Array(await archivo.arrayBuffer()), nombre: /\.mov$/i.test(archivo.name) ? 'estado.mov' : 'estado.mp4', miniatura, segundos };
      }
      const img = new Image();
      img.src = url;
      await img.decode();
      const w = img.naturalWidth;
      const h = img.naturalHeight;
      const grande = await new Promise((ok) => lienzoDe(img, w, h, 1600).toBlob(ok, 'image/jpeg', 0.86));
      const miniatura = lienzoDe(img, w, h, 120).toDataURL('image/jpeg', 0.6).split(',')[1];
      return { datos: new Uint8Array(await grande.arrayBuffer()), nombre: 'estado.jpg', miniatura, segundos: 0 };
    } finally { URL.revokeObjectURL(url); }
  }
  async function publicarMedia() {
    const archivo = CE.archivo;
    if (!archivo) return;
    const b = $('#em-enviar');
    b.disabled = true;
    toast('Publicando estado…');
    try {
      const prep = await prepararArchivoEstado(archivo);
      const meta = { perfil: S.perfil, nombre: prep.nombre, pie: $('#em-pie').value.trim() || null, miniatura: prep.miniatura, segundos: prep.segundos || null };
      const m = await invoke('publicar_estado_media', prep.datos, { headers: { 'x-meta': b64Utf8(JSON.stringify(meta)) } });
      alLlegarEstado(m);
      cerrarCreador();
      toast('Estado publicado');
    } catch (e) { toast(String(e && e.message ? e.message : e)); } finally { b.disabled = false; }
  }

  // ---------- canales ----------
  async function cargarCanales() {
    const perfil = S.perfil;
    try {
      const lista = await api('canales_lista');
      if (perfil !== S.perfil) return;
      S.canales = lista;
    } catch (e) { /* sin conexión: se muestran los ya conocidos */ }
    if (S.view === 'channels') renderList();
  }
  function renderCanales(body) {
    const q = sinAcentos($('#search').value.trim());
    let lista = (S.canales || []).slice();
    if (q) lista = lista.filter((c) => sinAcentos(c.nombre || '').includes(q));
    if (!lista.length) {
      const vacio = el('div', 'muted small', q ? 'Ningún canal coincide con la búsqueda.' : 'No sigues ningún canal. Los canales que sigas desde tu teléfono aparecerán aquí.');
      vacio.style.padding = '18px';
      body.appendChild(vacio);
      return;
    }
    for (const c of lista) {
      const u = c.ultimo;
      body.appendChild(rowEl({
        jid: c.jid,
        title: c.nombre || 'Canal',
        verificado: c.verificado,
        sub: u ? (u.eliminado ? 'Se eliminó este mensaje' : resumenDe(u)) : (c.seguidores ? `${Number(c.seguidores).toLocaleString('es-MX')} seguidores` : 'Canal'),
        time: u ? listTime(u.ts) : '',
        unread: 0,
        active: S.current === c.jid,
        fromMe: false,
        muted: isMuted(c.jid),
        onClick: () => openChat(c.jid),
        onMenu: (e) => showCtx(e.clientX, e.clientY, [
          { label: 'Info. del canal', run: async () => { await openChat(c.jid); openInfo(); } },
          { label: isMuted(c.jid) ? 'Activar notificaciones' : 'Silenciar notificaciones', run: () => silenciarChat(c.jid, !isMuted(c.jid)) },
          { label: 'Dejar de seguir', run: () => dejarCanal(c.jid) },
        ]),
      }));
    }
  }
  async function dejarCanal(jid) {
    if (!(await confirmar(`¿Dejar de seguir "${nameOf(jid)}"?`, 'Dejar de seguir'))) return;
    try {
      await api('canal_dejar', { canal: jid });
      S.canales = (S.canales || []).filter((c) => c.jid !== jid);
      if (S.current === jid) cerrarChat();
      await loadPrefs();
      toast('Dejaste de seguir el canal');
    } catch (e) { toast(String(e)); }
  }

  // ---------- información del contacto, del grupo o del canal ----------
  function subtituloInfo(jid) {
    if (jid.endsWith('@newsletter')) {
      const c = (S.prefs.canales || {})[jid];
      return c && c.seguidores ? `Canal · ${Number(c.seguidores).toLocaleString('es-MX')} seguidores` : 'Canal';
    }
    if (isGroup(jid)) {
      const g = S.infoExtra[jid];
      return g && g.integrantes ? `Grupo · ${g.integrantes.length} participantes` : 'Grupo';
    }
    const i = S.infoExtra[jid];
    const num = formatNumber(jid);
    return i && i.empresa ? `${num} · Cuenta de empresa` : num;
  }
  function tarjetaTexto(titulo, texto) {
    const card = el('div', 'info-card info-texto');
    card.appendChild(el('div', 'it-titulo', titulo));
    const t = el('div', 'it-cuerpo');
    for (const p of splitLinks(texto)) {
      if (p.enlace) {
        const a = el('a', 'lnk', p.enlace);
        const href = hrefDe(p.enlace);
        a.addEventListener('click', (e) => { e.preventDefault(); openLink(href); });
        t.appendChild(a);
      } else t.appendChild(document.createTextNode(p.texto));
    }
    card.appendChild(t);
    return card;
  }
  function filaAccion(texto, icono, run) {
    const card = el('div', 'info-card');
    const fila = el('div', 'info-row peligro');
    const ic = el('span', 'ic');
    ic.innerHTML = ico(icono);
    fila.appendChild(ic);
    fila.appendChild(el('span', 'grow', texto));
    fila.addEventListener('click', run);
    card.appendChild(fila);
    return card;
  }
  function renderInfoExtra(jid) {
    const caja = $('#info-extra');
    const fin = $('#info-fin');
    caja.replaceChildren();
    fin.replaceChildren();
    $('#info-titulo').textContent = jid.endsWith('@newsletter') ? 'Información del canal' : isGroup(jid) ? 'Información del grupo' : 'Información del contacto';
    if (jid.endsWith('@newsletter')) {
      const c = (S.prefs.canales || {})[jid] || {};
      if (c.descripcion) caja.appendChild(tarjetaTexto('Descripción', c.descripcion));
      fin.appendChild(filaAccion('Dejar de seguir el canal', 'salir', () => dejarCanal(jid)));
      return;
    }
    const info = S.infoExtra[jid];
    if (!info && !S.infoPedida[jid]) { S.infoPedida[jid] = true; cargarInfoExtra(jid).finally(() => { setTimeout(() => { delete S.infoPedida[jid]; }, 30000); }); }
    if (isGroup(jid)) {
      if (info && info.descripcion) caja.appendChild(tarjetaTexto('Descripción del grupo', info.descripcion));
      if (info && info.integrantes) {
        caja.appendChild(el('div', 'set-title', `${info.integrantes.length} participantes`));
        const card = el('div', 'info-card integrantes');
        const esMio = (p) => esYo(p.jid) || esYo(p.numero || '');
        const lista = info.integrantes.slice().sort((a, b) => (Number(esMio(b)) - Number(esMio(a)))
          || (Number(!!(b.admin || b.superadmin)) - Number(!!(a.admin || a.superadmin)))
          || nameOf(a.numero || a.jid).localeCompare(nameOf(b.numero || b.jid), 'es'));
        const max = S.verTodosIntegrantes ? lista.length : 12;
        for (const p of lista.slice(0, max)) {
          const quien = p.numero || p.jid;
          const mio = esMio(p);
          const fila = el('div', 'info-row integrante');
          fila.appendChild(avatarSimple(quien));
          const mid = el('div', 'grow');
          const nombre = mio ? 'Tú' : nameOf(quien);
          mid.appendChild(el('div', 'int-nombre', nombre));
          const num = formatNumber(quien);
          if (!mio && num !== nombre && num !== 'Contacto') mid.appendChild(el('div', 'int-sub', num));
          fila.appendChild(mid);
          if (p.admin || p.superadmin) fila.appendChild(el('span', 'int-admin', 'Admin'));
          if (!mio) fila.addEventListener('click', () => abrirChatCon(quien));
          else fila.style.cursor = 'default';
          card.appendChild(fila);
        }
        if (lista.length > max) {
          const mas = el('div', 'info-row ver-todos', `Ver todos (${lista.length - max} más)`);
          mas.addEventListener('click', () => { S.verTodosIntegrantes = true; renderInfo(); });
          card.appendChild(mas);
        }
        caja.appendChild(card);
      }
      fin.appendChild(filaAccion('Salir del grupo', 'salir', () => salirGrupo(jid)));
      return;
    }
    if (info && info.acerca) caja.appendChild(tarjetaTexto('Info.', info.acerca));
    if (info && info.empresa) {
      const card = el('div', 'info-card info-texto');
      card.appendChild(el('div', 'it-titulo', 'Cuenta de empresa'));
      if (info.descripcion) card.appendChild(el('div', 'it-cuerpo', info.descripcion));
      if (info.direccion) card.appendChild(el('div', 'it-dato', '📍 ' + info.direccion));
      if (info.correo) card.appendChild(el('div', 'it-dato', '✉️ ' + info.correo));
      for (const sitio of info.sitios || []) {
        const a = el('a', 'lnk it-dato', '🔗 ' + sitio);
        a.addEventListener('click', (e) => { e.preventDefault(); openLink(hrefDe(sitio)); });
        card.appendChild(a);
      }
      caja.appendChild(card);
    }
  }
  async function salirGrupo(jid) {
    if (!(await confirmar(`¿Salir del grupo "${nameOf(jid)}"? Ya no recibirás sus mensajes.`, 'Salir del grupo'))) return;
    try {
      await api('salir_grupo', { chat: jid });
      delete S.infoExtra[jid];
      toast('Saliste del grupo');
      if (S.infoOpen) renderInfo();
    } catch (e) { toast(String(e)); }
  }

  // ---------- encuestas ----------
  function encuestaEl(m) {
    const t = m.text || '';
    if (!t.startsWith('📊 Encuesta: ')) return null;
    const [cab, ...resto] = t.split('\n');
    const caja = el('div', 'encuesta');
    caja.appendChild(el('div', 'enc-pregunta', cab.slice('📊 Encuesta: '.length)));
    const opciones = resto.filter((l) => l.startsWith('• ')).map((l) => l.slice(2));
    if (opciones.length) caja.appendChild(el('div', 'enc-ayuda', 'Para votar usa tu teléfono'));
    for (const o of opciones) {
      const f = el('div', 'enc-opcion');
      f.appendChild(el('span', 'enc-circulo'));
      f.appendChild(el('span', 'enc-texto', o));
      caja.appendChild(f);
    }
    return caja;
  }
  function agregarOpcion() {
    const box = $('#enc-opciones');
    if (box.children.length >= 12) return;
    const i = el('input');
    i.placeholder = box.children.length < 2 ? `Opción ${box.children.length + 1}` : '+ Agregar opción';
    i.maxLength = 100;
    i.autocomplete = 'off';
    i.addEventListener('input', () => { if (box.lastElementChild === i && i.value.trim()) agregarOpcion(); });
    box.appendChild(i);
  }
  function abrirEncuesta() {
    if (!S.current) return;
    $('#enc-pregunta').value = '';
    $('#enc-varias').checked = true;
    $('#enc-opciones').replaceChildren();
    agregarOpcion();
    agregarOpcion();
    $('#encuesta-dlg').hidden = false;
    setTimeout(() => $('#enc-pregunta').focus(), 0);
  }
  async function enviarEncuesta() {
    const pregunta = $('#enc-pregunta').value.trim();
    const opciones = [...$('#enc-opciones').querySelectorAll('input')].map((x) => x.value.trim()).filter(Boolean);
    if (!pregunta) { toast('Escribe la pregunta'); return; }
    if (opciones.length < 2) { toast('Agrega al menos dos opciones'); return; }
    if (new Set(opciones.map((o) => o.toLowerCase())).size !== opciones.length) { toast('Las opciones no se pueden repetir'); return; }
    const chat = S.current;
    const perfil = S.perfil;
    const b = $('#enc-si');
    b.disabled = true;
    try {
      const m = await api('crear_encuesta', { chat, pregunta, opciones, varias: $('#enc-varias').checked });
      $('#encuesta-dlg').hidden = true;
      if (perfil === S.perfil && chat === S.current) { S.msgs.push(m); appendMessage(m); S.pegado = true; pegarAbajo(); }
      refreshChats();
    } catch (e) { toast(String(e)); } finally { b.disabled = false; }
  }

  // ---------- nuevo grupo ----------
  const NG = { elegidos: new Map() };
  function abrirNuevoGrupo() {
    NG.elegidos = new Map();
    $('#grupo-nombre').value = '';
    $('#grupo-buscar').value = '';
    pintarNuevoGrupo();
    $('#grupo-dlg').hidden = false;
    setTimeout(() => $('#grupo-nombre').focus(), 0);
  }
  function pintarNuevoGrupo() {
    const q = sinAcentos($('#grupo-buscar').value.trim());
    const digitos = q.replace(/\D/g, '');
    const chips = $('#grupo-elegidos');
    chips.replaceChildren();
    for (const [jid, nombre] of NG.elegidos) {
      const c = el('button', 'chip-elegido', nombre);
      c.type = 'button';
      c.title = 'Quitar';
      c.addEventListener('click', () => { NG.elegidos.delete(jid); pintarNuevoGrupo(); });
      chips.appendChild(c);
    }
    const lista = $('#grupo-lista');
    lista.replaceChildren();
    const contactos = contactosAgenda().filter((c) => !q || sinAcentos(c.nombre).includes(q) || (digitos.length > 2 && c.jid.includes(digitos)));
    for (const c of contactos.slice(0, 300)) {
      const fila = el('div', 'sel-fila' + (NG.elegidos.has(c.jid) ? ' elegido' : ''));
      fila.appendChild(avatarSimple(c.jid));
      const t = el('div', 'sel-tx');
      t.appendChild(el('div', 'sel-nombre', c.nombre));
      if (c.sub) t.appendChild(el('div', 'sel-sub', c.sub));
      fila.appendChild(t);
      const marca = el('span', 'sel-marca');
      marca.innerHTML = NG.elegidos.has(c.jid) ? ico('check') : '';
      fila.appendChild(marca);
      fila.addEventListener('click', () => {
        if (NG.elegidos.has(c.jid)) NG.elegidos.delete(c.jid); else NG.elegidos.set(c.jid, c.nombre);
        pintarNuevoGrupo();
      });
      lista.appendChild(fila);
    }
    if (!contactos.length) lista.appendChild(el('div', 'muted small sel-vacio', 'No hay contactos con ese nombre.'));
    $('#grupo-si').textContent = NG.elegidos.size ? `Crear grupo (${NG.elegidos.size})` : 'Crear grupo';
  }
  async function crearGrupo() {
    const nombre = $('#grupo-nombre').value.trim();
    if (!nombre) { toast('Escribe un nombre para el grupo'); return; }
    if (!NG.elegidos.size) { toast('Elige al menos un contacto'); return; }
    const b = $('#grupo-si');
    b.disabled = true;
    try {
      const id = await api('crear_grupo', { nombre, integrantes: [...NG.elegidos.keys()] });
      $('#grupo-dlg').hidden = true;
      S.prefs.names[id] = nombre;
      toast('Grupo creado');
      openChat(id);
    } catch (e) { toast(String(e)); } finally { b.disabled = false; }
  }
  function opcionesLista() {
    return [
      { label: 'Nuevo grupo', run: abrirNuevoGrupo },
      { label: 'Chats archivados', run: () => { setView('chats'); S.verArchivados = true; $('#list-title').textContent = 'Archivados'; renderList(); } },
    ];
  }

  function wireEstadosYMas() {
    $('#ve-cerrar').innerHTML = ico('close');
    $('#ve-ant').innerHTML = ico('back');
    $('#ve-sig').innerHTML = ico('chev');
    $('#ve-enviar').innerHTML = ico('send');
    $('#ce-cerrar').innerHTML = ico('close');
    $('#ce-color').innerHTML = ico('paleta');
    $('#ce-enviar').innerHTML = ico('send');
    $('#em-cerrar').innerHTML = ico('close');
    $('#em-enviar').innerHTML = ico('send');
    $('#resp-cerrar').innerHTML = ico('close');
    $('.estado-logo').innerHTML = ico('estados');
    $('#ve-cerrar').addEventListener('click', cerrarVisorEstados);
    $('#ve-pausa').addEventListener('click', () => { if (S.visor) { S.visor.pausaManual = !S.visor.pausado; pausarEstado(!S.visor.pausado); } });
    $('#ve-ant').addEventListener('click', anteriorEstado);
    $('#ve-sig').addEventListener('click', siguienteEstado);
    $('#ve-contenido').addEventListener('click', (e) => {
      const r = e.currentTarget.getBoundingClientRect();
      if (e.clientX - r.left < r.width * 0.3) anteriorEstado(); else siguienteEstado();
    });
    $('#ve-responder').addEventListener('submit', responderEstado);
    $('#ve-texto').addEventListener('focus', () => pausarEstado(true));
    $('#ve-texto').addEventListener('blur', () => { if (S.visor && !S.visor.pausaManual) pausarEstado(false); });
    $('#ve-vistas').addEventListener('click', mostrarQuienVio);
    $('#lista-cerrar').addEventListener('click', () => { $('#lista-dlg').hidden = true; if (S.visor && !S.visor.pausaManual) pausarEstado(false); });
    $('#ce-cerrar').addEventListener('click', cerrarCreador);
    $('#ce-color').addEventListener('click', () => { CE.color = (CE.color + 1) % COLORES_ESTADO.length; pintarCreador(); $('#ce-texto').focus(); });
    $('#ce-fuente').addEventListener('click', () => { CE.fuente = (CE.fuente + 1) % FUENTES_ESTADO.length; pintarCreador(); $('#ce-texto').focus(); });
    $('#ce-texto').addEventListener('input', pintarCreador);
    $('#ce-enviar').addEventListener('click', publicarTexto);
    $('#em-cerrar').addEventListener('click', cerrarCreador);
    $('#em-enviar').addEventListener('click', publicarMedia);
    $('#em-pie').addEventListener('keydown', (e) => { if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); publicarMedia(); } });
    $('#estado-input').addEventListener('change', (e) => prepararEstadoMedia(e.target.files && e.target.files[0]));
    $('#enc-no').addEventListener('click', () => { $('#encuesta-dlg').hidden = true; });
    $('#enc-si').addEventListener('click', enviarEncuesta);
    $('#grupo-no').addEventListener('click', () => { $('#grupo-dlg').hidden = true; });
    $('#grupo-si').addEventListener('click', crearGrupo);
    $('#grupo-buscar').addEventListener('input', pintarNuevoGrupo);
    document.addEventListener('keydown', (e) => {
      if (!S.visor || S.view !== 'status') return;
      const escribiendoAhora = document.activeElement && ['INPUT', 'TEXTAREA'].includes(document.activeElement.tagName);
      if (e.key === 'Escape') { if (!$('#lista-dlg').hidden) return; cerrarVisorEstados(); return; }
      if (escribiendoAhora) return;
      if (e.key === 'ArrowRight') siguienteEstado();
      else if (e.key === 'ArrowLeft') anteriorEstado();
      else if (e.key === ' ') { e.preventDefault(); S.visor.pausaManual = !S.visor.pausado; pausarEstado(!S.visor.pausado); }
    });
  }

  // ---------- menús, confirmaciones, destacados y buscar dentro del chat ----------
  function confirmar(texto, aceptar = 'Aceptar') {
    return new Promise((res) => {
      $('#conf-texto').textContent = texto;
      $('#conf-si').textContent = aceptar;
      $('#confirmar').hidden = false;
      const fin = (v) => { $('#confirmar').hidden = true; $('#conf-si').onclick = null; $('#conf-no').onclick = null; res(v); };
      $('#conf-si').onclick = () => fin(true);
      $('#conf-no').onclick = () => fin(false);
    });
  }
  function menuEn(boton, items) {
    const r = boton.getBoundingClientRect();
    showCtx(r.right - 230, r.bottom + 4, items);
  }
  function menuLista(e) {
    e.stopPropagation();
    const items = [
      { label: 'Nuevo chat', run: abrirNuevoChat },
      { label: 'Mensajes destacados', run: abrirDestacados },
      { label: 'Marcar todos como leídos', run: marcarTodosLeidos },
      { label: 'Configuración', run: () => setView('settings') },
      { label: 'Salir de Wchat', run: () => invoke('salir_app').catch(() => {}) },
    ];
    if (typeof opcionesLista === 'function') items.splice(1, 0, ...opcionesLista());
    menuEn(e.currentTarget, items);
  }
  function menuChat(e) {
    e.stopPropagation();
    if (!S.current) return;
    const jid = S.current;
    menuEn(e.currentTarget, [
      { label: isGroup(jid) ? 'Info. del grupo' : jid.endsWith('@newsletter') ? 'Info. del canal' : 'Info. del contacto', run: openInfo },
      { label: 'Buscar', run: abrirBusquedaChat },
      ...(jid.endsWith('@newsletter') ? [] : opcionesChat(jid).slice(0, estaArchivado(jid) ? 1 : 2)),
      { label: isMuted(jid) ? 'Activar notificaciones' : 'Silenciar notificaciones', run: toggleMute },
      { label: 'Archivos, enlaces y documentos', run: () => { openInfo(); abrirArchivos('media'); } },
      { label: 'Vaciar chat en este equipo', run: () => vaciarChat(jid) },
      { label: 'Cerrar chat', run: cerrarChat },
    ]);
  }
  async function vaciarChat(jid) {
    const ok = await confirmar(`¿Vaciar el chat con ${nameOf(jid)}? Los mensajes se borran solo en este equipo; en tu teléfono siguen igual.`, 'Vaciar chat');
    if (!ok) return;
    try {
      await api('vaciar_chat', { chat: jid });
      if (S.current === jid) { S.msgs = []; S.oldest = null; S.atStart = true; paintMessages(true); }
      refreshChats();
      toast('Chat vaciado en este equipo');
    } catch (e) { toast(String(e)); }
  }
  function cerrarChat() {
    if (S.current && S.current.endsWith('@newsletter')) S.ultimoCanal = null; else S.ultimoChat = null;
    guardarBorrador();
    S.current = null;
    api('set_active_chat', { chat: null }).catch(() => {});
    closeInfo();
    cerrarBusquedaChat();
    const v = S.view === 'channels' ? 'channels' : 'chats';
    S.view = null;
    setView(v);
    renderList();
  }
  function marcarTodosLeidos() {
    for (const k of Object.keys(S.unread)) if (k.startsWith(S.perfil + '|')) delete S.unread[k];
    if (typeof leerTodo === 'function') leerTodo();
    renderList();
    renderPerfiles();
  }
  function abrirDestacados() {
    const lista = $('#dest-lista');
    lista.replaceChildren();
    const items = (S.prefs.starred || []).slice().sort((a, b) => b.ts - a.ts);
    if (!items.length) lista.appendChild(el('div', 'muted small vacio', 'No tienes mensajes destacados. Haz clic derecho en un mensaje y elige "Destacar mensaje".'));
    for (const st of items) {
      const fila = el('button', 'sel-fila');
      fila.type = 'button';
      fila.appendChild(avatarSimple(st.chat));
      const tx = el('div', 'sel-tx');
      tx.appendChild(el('div', 'sel-nombre', `${st.from_me ? 'Tú' : nameOf(st.chat)} · ${dayLabel(st.ts)} ${hhmm(st.ts)}`));
      tx.appendChild(el('div', 'sel-sub largo', textoPlano(st.text) || '📎 Archivo'));
      fila.appendChild(tx);
      fila.addEventListener('click', () => { $('#destacados').hidden = true; irAMensaje(st.chat, st.id, st.ts); });
      lista.appendChild(fila);
    }
    $('#destacados').hidden = false;
  }
  // Abre el chat y lleva la vista al mensaje, cargando lo necesario y resaltándolo.
  async function irAMensaje(chat, id, ts) {
    if (S.current !== chat) await openChat(chat);
    const buscarBurbuja = () => document.querySelector(`#msgs .bub[data-id="${CSS.escape(id)}"]`);
    let b = buscarBurbuja();
    if (!b) {
      try {
        const msgs = await api('get_desde', { chat, ts });
        if (chat !== S.current) return;
        S.msgs = msgs;
        S.oldest = msgs.length ? msgs[0].ts : null;
        S.atStart = false;
        paintMessages(false);
      } catch (e) { return; }
      b = buscarBurbuja();
    }
    if (b) {
      S.pegado = false;
      b.scrollIntoView({ block: 'center' });
      b.classList.remove('resaltado');
      void b.offsetWidth;
      b.classList.add('resaltado');
    }
  }
  function abrirBusquedaChat() {
    if (!S.current) return;
    closeInfo();
    S.bc = { resultados: [], i: -1, texto: '' };
    $('#buscar-chat').hidden = false;
    $('#bc-cuenta').textContent = '';
    const q = $('#bc-texto');
    q.value = '';
    setTimeout(() => q.focus(), 0);
  }
  function cerrarBusquedaChat() { $('#buscar-chat').hidden = true; S.bc = null; }
  async function buscarEnChat() {
    const texto = $('#bc-texto').value.trim();
    const chat = S.current, p0 = S.perfil;
    if (!texto) { S.bc = { resultados: [], i: -1, texto: '' }; $('#bc-cuenta').textContent = ''; return; }
    let res = [];
    try { res = await api('buscar_en_chat', { chat, texto }); } catch (e) { res = []; }
    if (chat !== S.current || p0 !== S.perfil || $('#bc-texto').value.trim() !== texto) return;
    S.bc = { resultados: res, i: res.length ? 0 : -1, texto };
    $('#bc-cuenta').textContent = res.length ? `1 de ${res.length}` : 'Sin resultados';
    if (res.length) irAMensaje(chat, res[0].id, res[0].ts);
  }
  // Los resultados van del más reciente al más antiguo: "arriba" es más antiguo.
  function moverResultado(paso) {
    const bc = S.bc;
    if (!bc || !bc.resultados.length) return;
    bc.i = Math.min(bc.resultados.length - 1, Math.max(0, bc.i + paso));
    const r = bc.resultados[bc.i];
    $('#bc-cuenta').textContent = `${bc.i + 1} de ${bc.resultados.length}`;
    irAMensaje(S.current, r.id, r.ts);
  }

  // ---------- eventos del backend ----------
  function onStatus(state, detail) {
    S.connected = state === 'connected' || state === 'syncing';
    const pill = $('#pill');
    if (state === 'connected') {
      pill.hidden = true;
      if (S.screen !== 'app') showScreen('app');
    } else if (state === 'syncing') {
      pill.hidden = false;
      pill.textContent = 'Sincronizando mensajes…';
      if (S.screen !== 'app') showScreen('app');
    } else if (state === 'starting') {
      showScreen('starting');
      $('#starting-text').textContent = detail || 'Conectando…';
    } else if (state === 'pairing') {
      showScreen('link');
    } else if (state === 'error' || state === 'logged_out' || state === 'stopped') {
      pill.hidden = false;
      pill.textContent = detail || 'Sin conexión';
      if (S.screen === 'starting') showScreen('app');
    } else {
      $('#starting-text').textContent = detail || 'Conectando…';
    }
  }

  function renderQr(svg, ttl) {
    $('#qr').innerHTML = svg;
    $('#qr-ttl').textContent = ttl ? `El código se actualiza cada ${ttl} s` : '';
    showScreen('link');
  }

  // ---------- arranque y controles ----------
  function paintIcons() {
    const map = { chats: 'chats', status: 'status', channels: 'channels', calls: 'calls', settings: 'settings' };
    document.querySelectorAll('.rail-btn[data-view]').forEach((b) => { b.innerHTML = ico(map[b.dataset.view]); });
    $('#btn-perfil-add').innerHTML = ico('plus');
    $('#aviso-act-ic').innerHTML = ico('actualizar');
    $('#btn-new').innerHTML = ico('newchat');
    $('#btn-menu').innerHTML = ico('menu');
    $('#btn-video').innerHTML = ico('video');
    $('#btn-voice').innerHTML = ico('voice');
    $('#btn-find').innerHTML = ico('search');
    $('#btn-more').innerHTML = ico('menu');
    $('#btn-emoji').innerHTML = ico('emoji');
    $('#btn-attach').innerHTML = ico('attach');
    $('#btn-rapidos').innerHTML = ico('rayo');
    $('#rp-nuevo').innerHTML = ico('plus');
    $('#send').innerHTML = $('#input').value.trim() ? ico('send') : ico('mic');
    $('#search').parentElement.querySelector('.ico-s').innerHTML = ico('search');
    $('#call-hang').innerHTML = ico('hang');
    $('#in-accept').innerHTML = ico('accept');
    $('#in-decline').innerHTML = ico('hang');
    $('#info-close').innerHTML = ico('close');
    $('#rec-cancel').innerHTML = ico('trash');
    $('#ic-plus').innerHTML = ico('plus');
    $('#bc-arriba').innerHTML = ico('up');
    $('#bc-abajo').innerHTML = ico('down');
    $('#bc-cerrar').innerHTML = ico('close');
    $('#envio-cerrar').innerHTML = ico('close');
    $('#envio-enviar').innerHTML = ico('send');
    $('#sel-cerrar').innerHTML = ico('close');
    $('#dest-cerrar').innerHTML = ico('close');
    document.querySelectorAll('#adjuntar-menu [data-a]').forEach((b) => {
      b.querySelector('.am-ic').innerHTML = ico({ documento: 'doc', media: 'media', audio: 'music', contacto: 'user', encuesta: 'encuesta' }[b.dataset.a]);
    });
    $('#visor-cerrar').innerHTML = ico('close');
    $('#visor-abrir').innerHTML = ico('open');
    $('#visor-carpeta').innerHTML = ico('folder');
    $('#visor-mas').innerHTML = ico('zoomIn');
    $('#visor-menos').innerHTML = ico('zoomOut');
    $('#archivos-volver').innerHTML = ico('back');
  }

  function wireSettings() {
    $('#accent').addEventListener('input', (e) => { S.settings.accent = e.target.value; applyAppearance(); });
    $('#accent').addEventListener('change', (e) => { S.settings.accent = e.target.value; saveSettings(); renderThemeGrid(); });
    $('#bubble').addEventListener('input', (e) => { S.settings.bubble = e.target.value; applyAppearance(); });
    $('#bubble').addEventListener('change', (e) => { S.settings.bubble = e.target.value; saveSettings(); });
    $('#bubble-in').addEventListener('input', (e) => { S.settings.bubbleIn = e.target.value; applyAppearance(); });
    $('#bubble-in').addEventListener('change', (e) => { S.settings.bubbleIn = e.target.value; saveSettings(); });
    $('#velo').addEventListener('input', (e) => { S.settings.velo = +e.target.value; applyAppearance(); });
    $('#velo').addEventListener('change', saveSettings);
    $('#set-dibujos').addEventListener('change', (e) => { S.settings.dibujos = e.target.checked; saveSettings(); applyAppearance(); });
    $('#fondo-input').addEventListener('change', (e) => { const f = e.target.files[0]; e.target.value = ''; if (f) elegirFondoPropio(f); });
    cargarFondoPropio();
    $('#glass-alpha').addEventListener('input', (e) => { S.settings.glassAlpha = +e.target.value; applyAppearance(); });
    $('#glass-alpha').addEventListener('change', saveSettings);
    $('#blur').addEventListener('input', (e) => { S.settings.blur = +e.target.value; applyAppearance(); });
    $('#blur').addEventListener('change', saveSettings);
    document.querySelectorAll('#modo button').forEach((b) => b.addEventListener('click', () => {
      S.settings.modo = b.dataset.m;
      saveSettings();
      initSettings();
    }));
    if (sistemaOscuro) sistemaOscuro.addEventListener('change', () => { if (modoActual() === 'sistema') applyAppearance(); });
    $('#set-notify').addEventListener('change', (e) => {
      S.settings.notify = e.target.checked;
      saveSettings();
      invoke('set_avisos', { on: S.settings.notify }).catch(() => {});
    });
    $('#set-camara').addEventListener('change', async (e) => {
      WVideo.elegir(e.target.value);
      if (prueba) { terminarPrueba(); await probarCamara(); }
    });
    $('#cam-probar').addEventListener('click', probarCamara);
    $('#set-fondo').checked = S.settings.segundoPlano !== false;
    $('#set-fondo').addEventListener('change', (e) => {
      S.settings.segundoPlano = e.target.checked;
      saveSettings();
      invoke('set_segundo_plano', { on: S.settings.segundoPlano }).catch(() => {});
    });
    invoke('get_inicio_windows').then((on) => { $('#set-inicio').checked = !!on; }).catch(() => {});
    $('#set-inicio').addEventListener('change', async (e) => {
      const on = e.target.checked;
      try { await invoke('set_inicio_windows', { on }); toast(on ? 'Se abrirá al iniciar Windows, junto al reloj' : 'Ya no se abrirá al iniciar Windows'); } catch (err) { e.target.checked = !on; toast(String(err)); }
    });
    const pintarAnclado = (estado) => {
      const b = $('#set-anclar');
      b.style.display = estado === 'no-disponible' ? 'none' : '';
      b.disabled = estado === 'anclada';
      b.textContent = estado === 'anclada' ? 'Ya está en la barra de tareas' : 'Anclar a la barra de tareas';
    };
    invoke('anclado_estado').then(pintarAnclado).catch(() => {});
    $('#set-anclar').addEventListener('click', async () => {
      try {
        const si = await invoke('anclar_barra');
        if (si) pintarAnclado('anclada');
        toast(si ? 'Wchat quedó en la barra de tareas' : 'No se ancló a la barra de tareas');
      } catch (err) { toast(String(err)); }
    });
    // Recién instalada con la casilla de anclar: aquí llega lo que se respondió a Windows.
    listen('anclado', (e) => {
      if (e.payload === 'anclada') { pintarAnclado('anclada'); toast('Wchat quedó en la barra de tareas'); }
      else if (e.payload === 'rechazada') toast('No se ancló. Puedes hacerlo después en Configuración.');
      else toast('Para anclarla: clic derecho en su icono de la barra de tareas y elige "Anclar a la barra de tareas".');
    });
    $('#set-salir').addEventListener('click', () => invoke('salir_app').catch(() => {}));
    $('#set-actualizar').checked = S.settings.actualizarAuto !== false;
    $('#set-actualizar').addEventListener('change', (e) => {
      S.settings.actualizarAuto = e.target.checked;
      saveSettings();
      invoke('set_actualizar_auto', { on: S.settings.actualizarAuto }).catch(() => {});
    });
    $('#ver-buscar').addEventListener('click', () => {
      const enGithub = S.actualizacion && S.actualizacion.estado === 'sin-fuente';
      (enGithub ? invoke('open_link', { url: 'https://github.com/TecnoGM-dev/Wchat/releases/latest' }) : invoke('actualizacion_buscar')).catch((err) => toast(String(err)));
    });
    const instalarYa = async () => {
      try { await invoke('actualizacion_instalar'); } catch (err) { toast(String(err)); }
    };
    $('#ver-instalar').addEventListener('click', instalarYa);
    $('#aviso-act').addEventListener('click', instalarYa);
    $('#reset-theme').addEventListener('click', () => {
      Object.assign(S.settings, DEFAULTS, { notify: S.settings.notify });
      saveSettings();
      initSettings();
      toast('Colores restablecidos');
    });
    $('#sync-contacts').addEventListener('click', async (e) => {
      const btn = e.target;
      btn.disabled = true;
      toast('Sincronizando agenda…');
      try { toast(await api('sync_contacts')); } catch (err) { toast(String(err)); }
      btn.disabled = false;
      loadPrefs();
    });
    $('#set-renombrar').addEventListener('click', () => abrirDialogoPerfil('renombrar', S.perfil));
    $('#set-agregar').addEventListener('click', () => abrirDialogoPerfil('crear'));
    $('#set-logout').addEventListener('click', async (e) => {
      if (!S.confirmLogout) {
        S.confirmLogout = true;
        e.target.textContent = `Confirmar: se borrará la vinculación de «${perfilActual().nombre || 'esta cuenta'}»`;
        return;
      }
      S.confirmLogout = false;
      toast('Cerrando sesión… aparecerá un código QR nuevo para esta cuenta');
      try { await api('logout'); } catch (err) { toast(String(err)); }
      pintarCuenta();
    });
    $('#set-eliminar').addEventListener('click', async (e) => {
      if (!S.confirmDelete) {
        S.confirmDelete = true;
        e.target.textContent = 'Confirmar: se borrará esta cuenta y sus chats';
        return;
      }
      S.confirmDelete = false;
      try {
        await invoke('perfil_eliminar', { perfil: S.perfil });
        const v = await recargarPerfiles();
        await cambiarPerfil(v.activo);
        toast('Perfil eliminado');
      } catch (err) { toast(String(err)); pintarCuenta(); }
    });
  }

  function wire() {
    document.querySelectorAll('.rail-btn[data-view]').forEach((b) => b.addEventListener('click', () => setView(b.dataset.view)));
    document.querySelectorAll('.chip').forEach((c) => c.addEventListener('click', () => {
      S.filter = c.dataset.f;
      document.querySelectorAll('.chip').forEach((x) => x.classList.toggle('active', x === c));
      renderList();
    }));
    $('#search').addEventListener('input', () => {
      clearTimeout(S.searchTimer);
      if (S.view === 'channels') { renderList(); return; }
      S.searchTimer = setTimeout(runSearch, 180);
    });
    $('#search').addEventListener('keydown', async (e) => {
      if (e.key !== 'Enter' || e.isComposing || S.view === 'channels' || !$('#search').value.trim()) return;
      e.preventDefault();
      clearTimeout(S.searchTimer);
      await runSearch();
      const primera = $('#list-body .row');
      if (primera) primera.click();
    });
    $('#composer').addEventListener('submit', sendMessage);
    $('#send').addEventListener('click', (e) => { if (!$('#input').value.trim()) { e.preventDefault(); voiceStart(); } });
    $('#rec-send').addEventListener('click', voiceSend);
    $('#rec-cancel').addEventListener('click', voiceCancel);
    $('#rec-pausa').addEventListener('click', voicePausa);
    $('#rec-oir').addEventListener('click', voiceOir);
    $('#input').addEventListener('keydown', (e) => {
      if (teclaMencion(e)) return;
      if (teclaRapido(e)) return;
      if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); $('#composer').requestSubmit(); }
    });
    // Al crecer el cuadro se mueve lo que se abre encima y el último mensaje sigue a la vista.
    new ResizeObserver(() => document.documentElement.style.setProperty('--alto-cuadro', ($('#composer').offsetHeight || 61) + 'px')).observe($('#composer'));
    new ResizeObserver(() => { if (S.pegado) pegarAbajo(); }).observe($('#msgs'));
    let borradorTimer = null;
    $('#input').addEventListener('blur', () => setTimeout(() => { cerrarMenciones(); if (RAP.modo === 'barra' && document.activeElement !== $('#input')) cerrarRapidos(); }, 120));
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && S.rec) voiceCancel(); });
    $('#input').addEventListener('input', () => {
      $('#send').innerHTML = $('#input').value.trim() ? ico('send') : ico('mic');
      buscarMenciones();
      buscarRapidoEnBarra();
      if ($('#input').value.trim()) avisarEscribiendo();
      clearTimeout(borradorTimer);
      borradorTimer = setTimeout(guardarBorrador, 400);
    });
    $('#resp-cerrar').addEventListener('click', cancelarRespuesta);
    // Al volver a la ventana (también desde el ícono junto al reloj) se confirma lo leído del chat abierto.
    window.addEventListener('focus', () => { if (S.current) marcarLeido(S.current); });
    $('#msgs').addEventListener('scroll', () => {
      const caja = $('#msgs');
      S.pegado = caja.scrollHeight - caja.scrollTop - caja.clientHeight < 60;
      if (caja.scrollTop < 60 && !S.atStart && !S.loading) {
        // paintMessages(false) ya conserva lo que se estaba viendo.
        loadPage(false).then((n) => { if (n) paintMessages(false); else pintarFilaHistorial(); });
      } else if (caja.scrollTop < 60 && S.atStart && !S.loading) {
        pedirHistorial(false);
      }
    });
    $('#btn-voice').addEventListener('click', () => startCall(false));
    $('#btn-video').addEventListener('click', () => startCall(true));
    $('#call-mute').addEventListener('click', async () => {
      const muted = !S.call.muted;
      try { await invoke('call_mute', { perfil: S.call.perfil || S.perfil, muted }); S.call.muted = muted; paintCall(); } catch (e) { toast(String(e)); }
    });
    $('#call-cam').addEventListener('click', () => ponerCamara(!S.call.camara));
    $('#call-cambiar').addEventListener('click', otraCamara);
    $('#call-girar').addEventListener('click', () => V.recibo.girar());
    $('#call-pide-si').addEventListener('click', () => ponerCamara(true));
    $('#call-pide-no').addEventListener('click', () => { V.ahoraNo = true; paintCall(); });
    $('#call-hang').addEventListener('click', async () => {
      try { await invoke('call_hangup', { perfil: S.call.perfil || S.perfil }); } catch (e) { /* ya colgada */ }
      applyCallState({ ...S.call, phase: 'ended' });
    });
    $('#in-accept').addEventListener('click', () => contestar(false));
    $('#in-video').addEventListener('click', () => contestar(true));
    $('#in-decline').addEventListener('click', async () => {
      if (!S.incoming) return;
      const { perfil } = S.incoming;
      quitarEntrante();
      try { await invoke('call_reject', { perfil }); } catch (e) { /* ya no sonaba */ }
    });
    $('#link-skip').addEventListener('click', () => { showScreen('app'); setView('chats'); });
    $('#btn-more').addEventListener('click', menuChat);
    $('#calls-sync').innerHTML = ico('actualizar');
    $('#calls-sync').addEventListener('click', pedirLlamadas);
    $('#btn-find').addEventListener('click', abrirBusquedaChat);
    $('#btn-emoji').addEventListener('click', (e) => { e.stopPropagation(); cerrarRapidos(); toggleEmoji(); });
    wireFormato();
    wireRapidos();
    $('#btn-attach').addEventListener('click', (e) => {
      e.stopPropagation();
      $('#emoji-pop').hidden = true;
      cerrarRapidos();
      const m = $('#adjuntar-menu');
      m.hidden = !m.hidden;
    });
    $('#btn-new').addEventListener('click', (e) => {
      if (S.view === 'status') {
        e.stopPropagation();
        menuEn(e.currentTarget, [{ label: 'Estado de texto', run: nuevoEstadoTexto }, { label: 'Foto o video', run: elegirEstadoMedia }]);
        return;
      }
      abrirNuevoChat();
    });
    wireEstadosYMas();
    $('#btn-menu').addEventListener('click', menuLista);
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && !$('#incoming').hidden) $('#in-decline').click();
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') { e.preventDefault(); $('#search').focus(); }
    });
    wireSettings();
  }

  function wireExtra() {
    $('#btn-perfil-add').addEventListener('click', () => abrirDialogoPerfil('crear'));
    $('#perfil-confirmar').addEventListener('click', confirmarDialogoPerfil);
    $('#perfil-cancelar').addEventListener('click', cerrarDialogoPerfil);
    $('#perfil-nombre').addEventListener('keydown', (e) => {
      if (e.key === 'Enter') confirmarDialogoPerfil();
      if (e.key === 'Escape') cerrarDialogoPerfil();
    });
    $('#perfil-dlg').addEventListener('click', (e) => { if (e.target.id === 'perfil-dlg') cerrarDialogoPerfil(); });
    $('#chat-who').addEventListener('click', openInfo);
    $('#chat-avatar').addEventListener('click', openInfo);
    $('#info-close').addEventListener('click', closeInfo);
    $('#info-new-label').addEventListener('click', () => { const f = $('#label-form'); f.hidden = !f.hidden; if (!f.hidden) { paintLabelColors(); $('#label-name').focus(); } });
    $('#label-save').addEventListener('click', saveNewLabel);
    $('#label-name').addEventListener('keydown', (e) => { if (e.key === 'Enter') saveNewLabel(); });
    $('#emoji-pop').addEventListener('click', (e) => e.stopPropagation());
    document.addEventListener('click', () => {
      $('#emoji-pop').hidden = true;
      $('#emoji-pop').classList.remove('para-reaccion');
      S.reaccionPara = null;
      $('#adjuntar-menu').hidden = true;
      cerrarBandeja();
    });
    $('#msgs').addEventListener('scroll', cerrarBandeja, { passive: true });
    $('#info-mute').addEventListener('click', toggleMute);
    $('#info-media').addEventListener('click', () => abrirArchivos('media'));
    $('#archivos-volver').addEventListener('click', () => { mostrarArchivos(false); });
    document.querySelectorAll('#archivos-tabs button').forEach((b) => b.addEventListener('click', () => { S.archivosTab = b.dataset.t; marcarTab(); pintarArchivos(); }));
    $('#visor-cerrar').addEventListener('click', cerrarVisor);
    $('#visor').addEventListener('click', (e) => { if (e.target.id === 'visor' || e.target.id === 'visor-cuerpo') cerrarVisor(); });
    $('#visor-abrir').addEventListener('click', (e) => { e.stopPropagation(); visorAbrirFuera(); });
    $('#visor-carpeta').addEventListener('click', (e) => { e.stopPropagation(); visorMostrarCarpeta(); });
    $('#visor-mas').addEventListener('click', (e) => { e.stopPropagation(); if (VM.zoom) VM.zoom.mas(); });
    $('#visor-menos').addEventListener('click', (e) => { e.stopPropagation(); if (VM.zoom) VM.zoom.menos(); });
    $('#visor-pct').addEventListener('click', (e) => { e.stopPropagation(); if (VM.zoom) VM.zoom.ajustar(); });
    // Con el visor abierto: Esc lo cierra (y nada más), + y - acercan o alejan, 0 regresa al ajuste.
    document.addEventListener('keydown', (e) => {
      const visor = $('#visor');
      if (visor.hidden) return;
      if (e.key === 'Escape') { e.preventDefault(); e.stopImmediatePropagation(); cerrarVisor(); return; }
      const t = e.target;
      if (t && visor.contains(t) && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
      if (!VM.zoom || e.altKey) return;
      if (e.key === '+' || e.key === '=' || e.key === 'Add') { e.preventDefault(); VM.zoom.mas(); }
      else if (e.key === '-' || e.key === '_' || e.key === 'Subtract') { e.preventDefault(); VM.zoom.menos(); }
      else if (e.key === '0') { e.preventDefault(); VM.zoom.ajustar(); }
    }, true);
    // Barras de desplazamiento propias: se muestran mientras se desplaza (y al pasar el ratón).
    document.addEventListener('scroll', (e) => {
      const t = e.target;
      if (!t || !t.classList) return;
      t.classList.add('desplazando');
      clearTimeout(t._desplazando);
      t._desplazando = setTimeout(() => t.classList.remove('desplazando'), 900);
    }, true);
    $('#info-find').addEventListener('click', () => { closeInfo(); abrirBusquedaChat(); });
    // Adjuntar, vista previa de envío, pegar imágenes
    $('#adjuntar-menu').addEventListener('click', (e) => e.stopPropagation());
    document.querySelectorAll('#adjuntar-menu [data-a]').forEach((b) => b.addEventListener('click', () => {
      if (b.dataset.a === 'contacto') { $('#adjuntar-menu').hidden = true; elegirContactoParaEnviar(); } else if (b.dataset.a === 'encuesta') { $('#adjuntar-menu').hidden = true; abrirEncuesta(); } else elegirArchivos(b.dataset.a);
    }));
    $('#archivo-input').addEventListener('change', (e) => {
      const files = [...(e.target.files || [])];
      if (!files.length) return;
      const items = files.map(itemDeArchivo);
      if (e.target.dataset.agregar && S.envio) { S.envio.items.push(...items); pintarEnvio(); } else abrirEnvio(items, { documento: e.target.dataset.modo === 'documento' });
    });
    $('#input').addEventListener('paste', (e) => {
      const files = [...((e.clipboardData && e.clipboardData.files) || [])];
      if (!files.length) return;
      e.preventDefault();
      abrirEnvio(files.map(itemDeArchivo));
    });
    $('#envio-cerrar').addEventListener('click', cerrarEnvio);
    $('#envio-enviar').addEventListener('click', enviarEnvio);
    $('#envio-pie').addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); enviarEnvio(); }
      if (e.key === 'Escape') cerrarEnvio();
    });
    // Elegir contacto o chat
    $('#sel-cerrar').addEventListener('click', cerrarSelector);
    $('#selector').addEventListener('click', (e) => { if (e.target.id === 'selector') cerrarSelector(); });
    $('#sel-buscar').addEventListener('input', pintarSelectorContactos);
    $('#sel-buscar').addEventListener('keydown', (e) => { if (e.key === 'Escape') cerrarSelector(); });
    $('#sel-abrir').addEventListener('click', abrirConNumero);
    $('#sel-numero').addEventListener('keydown', (e) => { if (e.key === 'Enter') abrirConNumero(); });
    $('#dest-cerrar').addEventListener('click', () => { $('#destacados').hidden = true; });
    $('#destacados').addEventListener('click', (e) => { if (e.target.id === 'destacados') $('#destacados').hidden = true; });
    // Buscar dentro del chat
    let bcTimer = null;
    $('#bc-texto').addEventListener('input', () => { clearTimeout(bcTimer); bcTimer = setTimeout(buscarEnChat, 250); });
    $('#bc-texto').addEventListener('keydown', (e) => {
      if (e.key === 'Enter') { e.preventDefault(); if (S.bc && S.bc.texto === $('#bc-texto').value.trim() && S.bc.resultados.length) moverResultado(e.shiftKey ? -1 : 1); else buscarEnChat(); }
      if (e.key === 'Escape') cerrarBusquedaChat();
    });
    $('#bc-arriba').addEventListener('click', () => moverResultado(1));
    $('#bc-abajo').addEventListener('click', () => moverResultado(-1));
    $('#bc-cerrar').addEventListener('click', cerrarBusquedaChat);
    document.addEventListener('keydown', (e) => {
      if (e.key !== 'Escape') return;
      if (!$('#envio').hidden) cerrarEnvio();
      if (!$('#selector').hidden) cerrarSelector();
      if (!$('#destacados').hidden) $('#destacados').hidden = true;
    });
    $('#info-starred').addEventListener('click', () => { $('#starred-list').scrollIntoView({ block: 'start', behavior: 'smooth' }); });
    $('#msgs').addEventListener('contextmenu', (e) => {
      const b = e.target.closest && e.target.closest('.bub');
      if (!b) return;
      e.preventDefault();
      const m = S.msgById[b.dataset.id];
      if (!m) return;
      showCtx(e.clientX, e.clientY, opcionesMensaje(m));
    });
    document.addEventListener('click', hideCtx);
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape') { hideCtx(); cerrarBandeja(); } });
  }

  // ---------- notas de voz ----------
  // Se graba en la app (Rust). Aquí se ve el tiempo y la onda en vivo; se puede pausar, escuchar lo grabado,
  // seguir grabando, descartar o enviar (también como respuesta al mensaje elegido).
  async function voiceStart() {
    if (!S.current) { toast('Abre un chat para enviar una nota de voz'); return; }
    if (S.rec) return;
    try { await api('voice_start'); } catch (e) { toast(String(e)); return; }
    S.rec = { perfil: S.perfil, chat: S.current, nombre: nameOf(S.current), acum: 0, desde: Date.now(), pausada: false, niveles: [], oir: null, url: null, oirN: -1, timer: setInterval(paintRec, 100) };
    if (S.audioActual) S.audioActual.pause();
    cerrarRapidos();
    cerrarMenciones();
    ocultarBarraFormato();
    $('#campo').hidden = true;
    $('#recbar').hidden = false;
    $('#send').hidden = true;
    $('#rec-send').hidden = false;
    pintarBotonesRec();
    paintRec();
  }
  const recMs = (r) => r.acum + (r.pausada ? 0 : Date.now() - r.desde);
  function pintarBotonesRec() {
    const r = S.rec;
    if (!r) return;
    const sonando = !!(r.oir && !r.oir.paused);
    $('#rec-cancel').innerHTML = ico('trash');
    $('#rec-send').innerHTML = ico('send');
    $('#rec-pausa').innerHTML = ico(r.pausada ? 'mic' : 'pause');
    $('#rec-pausa').title = r.pausada ? 'Seguir grabando' : 'Pausar';
    $('#rec-dot').hidden = r.pausada;
    $('#rec-oir').hidden = !r.pausada;
    $('#rec-oir').innerHTML = ico(sonando ? 'pause' : 'play');
    $('#rec-oir').title = sonando ? 'Pausar' : 'Escuchar lo grabado';
    $('#recbar').classList.toggle('pausada', r.pausada);
  }
  function paintRec() {
    const r = S.rec;
    if (!r) return;
    const sonando = r.oir && !r.oir.paused;
    $('#rec-time').textContent = minSeg(sonando ? r.oir.currentTime : recMs(r) / 1000);
    $('#rec-para').textContent = r.chat === S.current && r.perfil === S.perfil ? '' : `Para ${r.nombre}`;
    dibujarOndaRec();
  }
  // Grabando: las últimas barras, la más nueva a la derecha. En pausa: toda la grabación, y en verde lo escuchado.
  function dibujarOndaRec() {
    const r = S.rec, c = $('#rec-onda');
    const w = c.clientWidth, h = c.clientHeight;
    if (!r || !w || !h) return;
    const dpr = window.devicePixelRatio || 1;
    if (c.width !== Math.round(w * dpr) || c.height !== Math.round(h * dpr)) { c.width = Math.round(w * dpr); c.height = Math.round(h * dpr); }
    const g = c.getContext('2d');
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, w, h);
    const paso = 4, n = Math.max(1, Math.floor(w / paso));
    const vals = r.pausada ? (r.niveles.length > n ? comprimir(r.niveles, n) : r.niveles.slice()) : r.niveles.slice(-n);
    const x0 = r.pausada ? 0 : w - vals.length * paso;
    const prog = r.pausada && r.oir ? Math.min(1, r.oir.currentTime / Math.max(0.1, recMs(r) / 1000)) : -1;
    const color = getComputedStyle(c).color;
    const verde = getComputedStyle($('#recbar')).getPropertyValue('--green').trim() || '#00a884';
    vals.forEach((v, i) => {
      const alto = Math.max(2, Math.min(h, Math.min(1, Math.sqrt(v) * 2.4) * h));
      g.fillStyle = prog >= 0 && i < prog * vals.length ? verde : color;
      g.fillRect(x0 + i * paso, (h - alto) / 2, 2, alto);
    });
  }
  async function voicePausa() {
    const r = S.rec;
    if (!r) return;
    const on = !r.pausada;
    try { await invoke('voice_pause', { perfil: r.perfil, on }); } catch (e) { toast(String(e)); return; }
    if (S.rec !== r) return;
    if (on) { r.acum += Date.now() - r.desde; r.pausada = true; } else { if (r.oir) r.oir.pause(); r.desde = Date.now(); r.pausada = false; }
    pintarBotonesRec();
    paintRec();
  }
  async function voiceOir() {
    const r = S.rec;
    if (!r || !r.pausada) return;
    if (r.oir && !r.oir.paused) { r.oir.pause(); return; }
    if (!r.oir || r.oirN !== r.niveles.length) {
      let datos;
      try { datos = await invoke('voice_preview', { perfil: r.perfil }); } catch (e) { toast(String(e)); return; }
      if (S.rec !== r) return;
      const buf = datos instanceof ArrayBuffer ? datos : ArrayBuffer.isView(datos) ? datos : new Uint8Array(datos);
      if (r.oir) r.oir.pause();
      if (r.url) URL.revokeObjectURL(r.url);
      r.url = URL.createObjectURL(new Blob([buf], { type: 'audio/ogg' }));
      r.oir = new Audio(r.url);
      r.oirN = r.niveles.length;
      for (const ev of ['play', 'pause', 'ended']) r.oir.addEventListener(ev, () => { pintarBotonesRec(); paintRec(); });
    }
    if (S.audioActual) S.audioActual.pause();
    r.oir.play().catch((e) => toast(String(e)));
  }

  function voiceEnd() {
    const r = S.rec;
    if (r) {
      clearInterval(r.timer);
      if (r.oir) r.oir.pause();
      if (r.url) URL.revokeObjectURL(r.url);
    }
    S.rec = null;
    $('#campo').hidden = false;
    $('#recbar').hidden = true;
    $('#send').hidden = false;
    $('#rec-send').hidden = true;
  }

  async function voiceCancel() {
    const perfil = (S.rec || S).perfil;
    voiceEnd();
    try { await invoke('voice_cancel', { perfil }); } catch (e) { /* sin grabación */ }
  }

  async function voiceSend() {
    const r = S.rec;
    if (!r) return;
    const { perfil, chat } = r;
    // Si se estaba respondiendo a un mensaje de ese chat, la nota va como respuesta.
    const resp = S.respondiendo && S.respondiendo.chat === chat && S.perfil === perfil ? S.respondiendo : null;
    voiceEnd();
    if (resp) cancelarRespuesta();
    toast('Enviando nota de voz…');
    try {
      await invoke('voice_send', { perfil, chat, cita: resp ? citaDe(resp) : null });
      toast('Nota de voz enviada');
      await refreshChats();
      if (S.perfil === perfil && S.current === chat) {
        S.msgs = []; S.oldest = null; S.atStart = false;
        await loadPage(true);
        paintMessages(true);
      }
    } catch (err) { toast(String(err)); }
  }

  // ---------- formato al escribir ----------
  // Ctrl+B negrita, Ctrl+I cursiva, Ctrl+Shift+X tachado, Ctrl+Shift+M monoespaciado; con texto seleccionado
  // aparece una barra con esas opciones y con lista, lista numerada y cita. Se ponen los signos del formato.
  const CAMPOS_FORMATO = ['input', 'pedir-texto', 'envio-pie', 'rapido-texto'];
  const FMT_BOTONES = [
    { f: '*', t: 'Negrita (Ctrl+B)', html: '<b>B</b>' },
    { f: '_', t: 'Cursiva (Ctrl+I)', html: '<i style="font-family: Georgia, serif">I</i>' },
    { f: '~', t: 'Tachado (Ctrl+Shift+X)', html: '<s>S</s>' },
    { f: '```', t: 'Monoespaciado (Ctrl+Shift+M)', html: '<span class="fmt-mono">&lt;/&gt;</span>' },
    { f: '`', t: 'Código en línea', html: '<span class="fmt-mono">{ }</span>' },
    { sep: true },
    { f: '* ', t: 'Lista con viñetas', ico: 'lista' },
    { f: '1. ', t: 'Lista numerada', ico: 'listaNum' },
    { f: '> ', t: 'Cita', ico: 'cita' },
  ];
  let fmtCampo = null, fmtRaf = 0;
  const campoFormato = (n) => (n && n.tagName === 'TEXTAREA' && CAMPOS_FORMATO.includes(n.id) ? n : null);
  // Cambia un tramo del texto como si se hubiera escrito (Ctrl+Z lo deshace).
  function reemplazarEn(t, a, b, texto) {
    const esperado = t.value.slice(0, a) + texto + t.value.slice(b);
    t.focus();
    t.setSelectionRange(a, b);
    let hecho = false;
    try { hecho = document.execCommand('insertText', false, texto); } catch (e) { hecho = false; }
    if (!hecho || t.value !== esperado) {
      t.value = esperado;
      t.setSelectionRange(a + texto.length, a + texto.length);
      t.dispatchEvent(new Event('input', { bubbles: true }));
    }
  }
  function aplicarFormato(t, f) {
    if (f.endsWith(' ')) { aplicarBloque(t, f); return; }
    const v = t.value;
    let a = t.selectionStart, b = t.selectionEnd;
    while (a < b && /\s/.test(v[a])) a++;
    while (b > a && /\s/.test(v[b - 1])) b--;
    const k = f.length;
    if (a === b) {
      // Sin nada seleccionado: pone las dos marcas y deja el cursor en medio para escribir.
      reemplazarEn(t, a, a, f + f);
      t.setSelectionRange(a + k, a + k);
      return;
    }
    const sel = v.slice(a, b);
    if (a >= k && v.slice(a - k, a) === f && v.slice(b, b + k) === f) {
      reemplazarEn(t, a - k, b + k, sel);
      t.setSelectionRange(a - k, b - k);
      return;
    }
    if (sel.length > 2 * k && sel.startsWith(f) && sel.endsWith(f)) {
      const sin = sel.slice(k, -k);
      reemplazarEn(t, a, b, sin);
      t.setSelectionRange(a, a + sin.length);
      return;
    }
    // *así* no cruza renglones: con varios renglones se marca cada uno.
    const nuevo = f !== '```' && sel.includes('\n')
      ? sel.split('\n').map((l) => { const m = /^(\s*)(.*?)(\s*)$/.exec(l); return m[2] ? m[1] + f + m[2] + f + m[3] : l; }).join('\n')
      : f + sel + f;
    reemplazarEn(t, a, b, nuevo);
    t.setSelectionRange(a, a + nuevo.length);
  }
  function aplicarBloque(t, f) {
    const v = t.value, s0 = t.selectionStart, s1 = t.selectionEnd;
    const a = v.lastIndexOf('\n', s0 - 1) + 1;
    let b = v.indexOf('\n', Math.max(s0, s1 > s0 && v[s1 - 1] === '\n' ? s1 - 1 : s1));
    if (b < 0) b = v.length;
    const lineas = v.slice(a, b).split('\n');
    const re = f === '1. ' ? /^\d{1,3}\. / : f === '* ' ? /^[*-] / : /^> /;
    const llenas = lineas.filter((l) => l.trim());
    const quitar = llenas.length > 0 && llenas.every((l) => re.test(l));
    let n = 0;
    const nuevo = lineas.map((l) => {
      if (quitar) return l.replace(re, '');
      if (!l.trim() && lineas.length > 1) return l;
      return (f === '1. ' ? `${++n}. ` : f) + l.replace(/^(\d{1,3}\. |[*-] |> )/, '');
    }).join('\n');
    reemplazarEn(t, a, b, nuevo);
    if (s0 === s1) t.setSelectionRange(a + nuevo.length, a + nuevo.length);
    else t.setSelectionRange(a, a + nuevo.length);
  }
  // Salto de renglón dentro de una lista: sigue con la siguiente viñeta o número; en una viñeta vacía, la termina.
  function seguirLista(t) {
    const v = t.value, a = t.selectionStart;
    if (a !== t.selectionEnd || v.slice(a).split('\n')[0].trim()) return false;
    const ini = v.lastIndexOf('\n', a - 1) + 1;
    const linea = v.slice(ini, a);
    const m = /^(\d{1,3})\. (.*)$/.exec(linea) || /^([*-]) (.*)$/.exec(linea);
    if (!m) return false;
    if (!m[2].trim()) { reemplazarEn(t, ini, a, ''); return true; }
    reemplazarEn(t, a, a, '\n' + (/^\d/.test(m[1]) ? `${Number(m[1]) + 1}. ` : m[1] + ' '));
    return true;
  }
  function teclaFormato(e) {
    const t = e.currentTarget;
    if (e.defaultPrevented || e.isComposing) return;
    if ((e.ctrlKey || e.metaKey) && !e.altKey) {
      const f = !e.shiftKey && e.code === 'KeyB' ? '*' : !e.shiftKey && e.code === 'KeyI' ? '_' : e.shiftKey && e.code === 'KeyX' ? '~' : e.shiftKey && e.code === 'KeyM' ? '```' : null;
      if (f) { e.preventDefault(); aplicarFormato(t, f); programarBarraFormato(); }
      return;
    }
    if (e.key === 'Enter' && (e.shiftKey || t.id === 'rapido-texto') && seguirLista(t)) e.preventDefault();
  }
  // Posición (dentro del cuadro) del carácter en `pos`, con una copia invisible del texto.
  function coordsEn(t, pos) {
    const cs = getComputedStyle(t);
    const d = document.createElement('div');
    for (const k of ['fontFamily', 'fontSize', 'fontWeight', 'fontStyle', 'letterSpacing', 'lineHeight', 'textTransform', 'wordSpacing', 'tabSize', 'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft', 'overflowWrap', 'wordBreak']) d.style[k] = cs[k];
    Object.assign(d.style, { position: 'fixed', left: '-10000px', top: '0', visibility: 'hidden', whiteSpace: 'pre-wrap', boxSizing: 'border-box', border: '0', width: t.clientWidth + 'px' });
    d.textContent = t.value.slice(0, pos);
    const marca = document.createElement('span');
    marca.textContent = t.value.slice(pos) || '.';
    d.appendChild(marca);
    document.body.appendChild(d);
    const out = { x: marca.offsetLeft - t.scrollLeft + (parseFloat(cs.borderLeftWidth) || 0), y: marca.offsetTop - t.scrollTop + (parseFloat(cs.borderTopWidth) || 0) };
    d.remove();
    return out;
  }
  const programarBarraFormato = () => { cancelAnimationFrame(fmtRaf); fmtRaf = requestAnimationFrame(actualizarBarraFormato); };
  function ocultarBarraFormato() { $('#fmt-barra').hidden = true; fmtCampo = null; }
  function actualizarBarraFormato() {
    const t = campoFormato(document.activeElement);
    if (!t || t.selectionStart === t.selectionEnd || t.closest('[hidden]') || !t.value.slice(t.selectionStart, t.selectionEnd).trim()) { ocultarBarraFormato(); return; }
    fmtCampo = t;
    const barra = $('#fmt-barra');
    barra.hidden = false;
    const r = t.getBoundingClientRect();
    const c = coordsEn(t, t.selectionStart);
    const lh = parseFloat(getComputedStyle(t).lineHeight) || 20;
    const y = Math.min(Math.max(c.y, 0), Math.max(0, t.clientHeight - lh));
    let top = r.top + y - barra.offsetHeight - 6;
    if (top < 6) top = r.top + y + lh + 6;
    const left = Math.max(6, Math.min(r.left + c.x - 12, window.innerWidth - barra.offsetWidth - 6));
    barra.style.top = Math.round(top) + 'px';
    barra.style.left = Math.round(left) + 'px';
  }
  // Copia con formato detrás del cuadro de la barra de escribir.
  function pintarFondoCampo() {
    const t = $('#input'), f = $('#campo-fondo');
    if (!t || !f) return;
    const v = t.value;
    if (f._texto !== v) {
      f.replaceChildren();
      marcasEnLinea(f, v, 0, v);
      // Un renglón vacío al final también ocupa lugar en el cuadro.
      if (v.endsWith('\n')) f.appendChild(document.createTextNode('\u200b'));
      f._texto = v;
    }
    f.style.paddingRight = 16 + (t.offsetWidth - t.clientWidth) + 'px';
    f.scrollTop = t.scrollTop;
  }
  // Avisa de los cambios hechos desde el código (borradores, menciones, enviar) para repintar la copia.
  function vigilarValor(t, cb) {
    const d = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value');
    Object.defineProperty(t, 'value', { configurable: true, get() { return d.get.call(this); }, set(v) { d.set.call(this, v); cb(); } });
  }
  function wireFormato() {
    const barra = $('#fmt-barra');
    for (const b of FMT_BOTONES) {
      if (b.sep) { barra.appendChild(el('span', 'fmt-sep')); continue; }
      const x = el('button');
      x.type = 'button';
      x.title = b.t;
      x.dataset.f = b.f;
      x.innerHTML = b.html || ico(b.ico);
      x.addEventListener('mousedown', (e) => e.preventDefault());
      x.addEventListener('click', () => { if (fmtCampo) { aplicarFormato(fmtCampo, b.f); programarBarraFormato(); } });
      barra.appendChild(x);
    }
    for (const id of CAMPOS_FORMATO) {
      const t = document.getElementById(id);
      if (!t) continue;
      t.addEventListener('keydown', teclaFormato);
      for (const ev of ['select', 'keyup', 'mouseup', 'focus', 'scroll']) t.addEventListener(ev, programarBarraFormato);
      t.addEventListener('blur', () => setTimeout(() => { if (!campoFormato(document.activeElement)) ocultarBarraFormato(); }, 60));
    }
    document.addEventListener('selectionchange', programarBarraFormato);
    window.addEventListener('resize', () => { ocultarBarraFormato(); pintarFondoCampo(); });
    const input = $('#input');
    // Si la fuente tiene una cursiva de otro ancho, en la barra no se inclina (los signos _ siguen a la vista).
    const prueba = el('div', 'campo-fondo');
    prueba.style.cssText = 'position: fixed; left: -10000px; top: 0; inset: auto; width: auto; visibility: hidden;';
    const recta = el('span', null, 'Así se escribe una cursiva: Ñandú 0123456789 WMwm');
    const inclinada = el('span', 'f-em', recta.textContent);
    prueba.append(recta, document.createElement('br'), inclinada);
    $('#campo').appendChild(prueba);
    if (Math.abs(recta.getBoundingClientRect().width - inclinada.getBoundingClientRect().width) > 0.5) document.body.classList.add('sin-cursiva-campo');
    prueba.remove();
    vigilarValor(input, pintarFondoCampo);
    input.addEventListener('input', pintarFondoCampo);
    input.addEventListener('scroll', () => { $('#campo-fondo').scrollTop = input.scrollTop; });
    new ResizeObserver(() => pintarFondoCampo()).observe(input);
    pintarFondoCampo();
  }

  // ---------- mensajes rápidos ----------
  // Textos guardados que se ponen en la barra para editarlos antes de enviar: con el botón del rayo o escribiendo
  // "/" en la barra. Se guardan solo en este equipo y sirven para todas las cuentas.
  const RAP = { lista: [], i: 0, desde: -1, modo: null, editando: null };
  const normRap = (t) => sinAcentos(String(t || ''));
  // Las respuestas rápidas de la cuenta de empresa que se está viendo (vienen del teléfono) y las de este equipo.
  const cuentaDe = (p = S.perfil) => S.cuentas[p] || { negocio: false, rapidos: [] };
  const todosRapidos = () => cuentaDe().rapidos.concat(S.rapidos);
  async function cargarCuenta(perfil = S.perfil) {
    if (!perfil) return;
    let v;
    try { v = await invoke('rapidos_cuenta', { perfil }); } catch (e) { return; }
    if (!v) return;
    S.cuentas[perfil] = { negocio: !!v.negocio, rapidos: (v.rapidos || []).map((r) => Object.assign(r, { cuenta: true })) };
    if (perfil !== S.perfil) return;
    pintarRapidosAjustes();
    if (RAP.modo === 'boton') pintarRapidos();
    else if (RAP.modo === 'barra') buscarRapidoEnBarra();
  }
  function guardarRapidos() {
    localStorage.setItem('wa-rapidos', JSON.stringify(S.rapidos));
    pintarRapidosAjustes();
  }
  function filtrarRapidos(q) {
    const todos = todosRapidos();
    const s = normRap(q).trim();
    if (!s) return todos;
    const porAtajo = todos.filter((r) => r.atajo && normRap(r.atajo).startsWith(s));
    const resto = todos.filter((r) => !porAtajo.includes(r) && [r.texto, r.atajo, ...(r.palabras || [])].some((t) => t && normRap(t).includes(s)));
    return porAtajo.concat(resto);
  }
  function filaRapido(r, on, conEditar) {
    const f = el('button', 'rp-fila' + (on ? ' on' : ''));
    f.type = 'button';
    const mid = el('div', 'grow');
    if (r.atajo || r.cuenta) {
      const cab = el('div', 'rp-atajo', r.atajo ? '/' + r.atajo : '');
      if (r.cuenta) {
        const t = el('span', 'rp-cuenta', 'Empresa');
        t.title = 'De tu cuenta de empresa: también está en tu teléfono';
        cab.appendChild(t);
      }
      mid.appendChild(cab);
    }
    mid.appendChild(el('div', 'rp-texto', textoPlano(r.texto)));
    f.appendChild(mid);
    if (conEditar) {
      const ed = el('span', 'icon-btn rp-editar');
      ed.setAttribute('role', 'button');
      ed.title = 'Editar';
      ed.innerHTML = ico('lapiz');
      ed.addEventListener('mousedown', (e) => e.preventDefault());
      ed.addEventListener('click', (e) => { e.stopPropagation(); cerrarRapidos(); editarRapido(r); });
      f.appendChild(ed);
    }
    return f;
  }
  function pintarRapidos() {
    const pop = $('#rapidos-pop'), lista = $('#rp-lista');
    const enBarra = RAP.modo === 'barra';
    const total = todosRapidos().length;
    pop.classList.toggle('en-barra', enBarra);
    if (!enBarra) RAP.lista = filtrarRapidos($('#rp-buscar').value);
    if (RAP.i >= RAP.lista.length) RAP.i = 0;
    lista.replaceChildren();
    RAP.lista.forEach((r, i) => {
      const f = filaRapido(r, i === RAP.i, !enBarra);
      f.addEventListener('mousedown', (e) => e.preventDefault());
      f.addEventListener('click', () => ponerRapido(r));
      lista.appendChild(f);
      if (i === RAP.i) f.scrollIntoView({ block: 'nearest' });
    });
    $('#rp-vacio').hidden = enBarra || total > 0;
    $('#rp-vacio').innerHTML = cuentaDe().negocio
      ? 'Todavía no hay mensajes rápidos. Las respuestas rápidas de tu cuenta de empresa aparecen aquí solas en cuanto llegan de tu teléfono. También puedes crear una con <b>+</b>.'
      : 'Todavía no tienes mensajes rápidos. Guarda los textos que mandas seguido y ponlos en la barra con un clic o escribiendo <b>/</b>.';
    $('#rp-buscar').hidden = !total;
    if (!enBarra && total && !RAP.lista.length) lista.appendChild(el('p', 'rp-vacio', 'Ningún mensaje rápido coincide.'));
    pop.hidden = false;
  }
  function abrirRapidos() {
    if (!S.current || S.rec) return;
    if (RAP.modo === 'boton') { cerrarRapidos(); $('#input').focus(); return; }
    $('#emoji-pop').hidden = true;
    $('#adjuntar-menu').hidden = true;
    cerrarMenciones();
    RAP.modo = 'boton';
    RAP.desde = -1;
    RAP.i = 0;
    $('#rp-buscar').value = '';
    pintarRapidos();
    if (todosRapidos().length) $('#rp-buscar').focus();
  }
  function cerrarRapidos() {
    RAP.modo = null;
    RAP.lista = [];
    RAP.desde = -1;
    $('#rapidos-pop').hidden = true;
  }
  function ponerRapido(r) {
    const t = $('#input');
    let a = t.selectionStart, b = t.selectionEnd;
    if (RAP.modo === 'barra' && RAP.desde >= 0) { a = RAP.desde; b = t.selectionStart; }
    cerrarRapidos();
    reemplazarEn(t, a, b, r.texto);
    const fin = a + r.texto.length;
    t.setSelectionRange(fin, fin);
    t.focus();
    // La barra crece con el texto; el final queda a la vista para seguir editando.
    requestAnimationFrame(() => { t.scrollTop = t.scrollHeight; pintarFondoCampo(); });
  }
  // "/" al inicio o después de un espacio: lista de mensajes rápidos que coinciden con lo que sigue.
  function buscarRapidoEnBarra() {
    if (RAP.modo === 'boton') return;
    const t = $('#input');
    const antes = t.value.slice(0, t.selectionStart || 0);
    const m = todosRapidos().length && !MENC.lista.length && t.selectionStart === t.selectionEnd ? /(^|\s)\/([^\s/]{0,30})$/u.exec(antes) : null;
    const lista = m ? filtrarRapidos(m[2]) : [];
    if (!lista.length) { if (RAP.modo === 'barra') cerrarRapidos(); return; }
    RAP.modo = 'barra';
    RAP.desde = antes.length - m[2].length - 1;
    RAP.lista = lista;
    RAP.i = 0;
    pintarRapidos();
  }
  function teclaRapido(e) {
    if (!RAP.modo) return false;
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      const era = RAP.modo;
      cerrarRapidos();
      if (era === 'boton') $('#input').focus();
      return true;
    }
    const n = RAP.lista.length;
    if (!n) return false;
    if (e.key === 'ArrowDown') RAP.i = (RAP.i + 1) % n;
    else if (e.key === 'ArrowUp') RAP.i = (RAP.i + n - 1) % n;
    else if (e.key === 'Enter' || (e.key === 'Tab' && RAP.modo === 'barra')) { e.preventDefault(); e.stopPropagation(); ponerRapido(RAP.lista[RAP.i]); return true; }
    else return false;
    e.preventDefault();
    pintarRapidos();
    return true;
  }
  // Se guarda en la cuenta de empresa (y en el teléfono) o solo en este equipo.
  const rapidoEnCuenta = () => (RAP.editando ? !!RAP.editando.cuenta : cuentaDe().negocio && $('#rapido-en-cuenta').checked);
  // En la cuenta de empresa el atajo es obligatorio: así lo pide el servidor.
  function etiquetaAtajo() { $('#rapido-atajo-etq').textContent = rapidoEnCuenta() ? 'Atajo' : 'Atajo (opcional)'; }
  function editarRapido(r, textoNuevo) {
    RAP.editando = r || null;
    $('#rapido-titulo').textContent = r ? (r.cuenta ? 'Editar respuesta rápida' : 'Editar mensaje rápido') : 'Nuevo mensaje rápido';
    $('#rapido-atajo').value = r ? r.atajo || '' : '';
    $('#rapido-texto').value = r ? r.texto : textoNuevo || '';
    $('#rapido-error').hidden = true;
    $('#rapido-borrar').hidden = !r;
    $('#rapido-donde').hidden = !!r || !cuentaDe().negocio;
    $('#rapido-en-cuenta').checked = true;
    $('#rapido-nota').hidden = !(r && r.cuenta);
    $('#rapido-si').disabled = false;
    etiquetaAtajo();
    $('#rapido-dlg').hidden = false;
    setTimeout(() => { (r || textoNuevo ? $('#rapido-texto') : $('#rapido-atajo')).focus(); }, 0);
  }
  function cerrarEditorRapido() {
    $('#rapido-dlg').hidden = true;
    RAP.editando = null;
    ocultarBarraFormato();
  }
  async function guardarRapido() {
    const atajo = $('#rapido-atajo').value.replace(/[\s/]+/g, '').slice(0, 30);
    const texto = $('#rapido-texto').value.replace(/\s+$/, '');
    const error = (t) => { $('#rapido-error').textContent = t; $('#rapido-error').hidden = false; };
    const r = RAP.editando, enCuenta = rapidoEnCuenta();
    if ($('#rapido-si').disabled) return;
    if (!texto.trim()) { error('Escribe el mensaje.'); $('#rapido-texto').focus(); return; }
    if (enCuenta && !atajo) { error('Las respuestas rápidas de tu cuenta de empresa necesitan un atajo.'); $('#rapido-atajo').focus(); return; }
    const grupo = enCuenta ? cuentaDe().rapidos : S.rapidos;
    if (atajo && grupo.some((x) => x !== r && !(r && r.cuenta && x.id === r.id) && x.atajo && normRap(x.atajo) === normRap(atajo))) { error(`Ya tienes otro mensaje rápido con el atajo /${atajo}.`); $('#rapido-atajo').focus(); return; }
    if (enCuenta) {
      const perfil = S.perfil, boton = $('#rapido-si');
      boton.disabled = true;
      try {
        await invoke('rapido_cuenta_guardar', { perfil, id: r ? r.id : null, atajo, texto });
        await cargarCuenta(perfil);
        cerrarEditorRapido();
        toast(r ? 'Respuesta rápida actualizada en tu cuenta' : 'Respuesta rápida guardada en tu cuenta');
      } catch (e) { error(String(e)); }
      boton.disabled = false;
      return;
    }
    const nuevo = !r;
    if (r) Object.assign(r, { atajo, texto });
    else S.rapidos.push({ id: Date.now().toString(36) + Math.random().toString(36).slice(2, 6), atajo, texto });
    guardarRapidos();
    cerrarEditorRapido();
    toast(nuevo ? 'Mensaje rápido guardado' : 'Mensaje rápido actualizado');
  }
  async function borrarRapido() {
    const r = RAP.editando;
    if (!r) return;
    $('#rapido-dlg').hidden = true;
    const pregunta = r.cuenta
      ? `¿Eliminar la respuesta rápida /${r.atajo} de tu cuenta? También se borra de tu teléfono.`
      : `¿Eliminar el mensaje rápido${r.atajo ? ' /' + r.atajo : ''}?`;
    if (!(await confirmar(pregunta, 'Eliminar'))) { $('#rapido-dlg').hidden = false; return; }
    if (r.cuenta) {
      const perfil = S.perfil;
      try {
        await invoke('rapido_cuenta_borrar', { perfil, id: r.id });
        RAP.editando = null;
        await cargarCuenta(perfil);
        toast('Respuesta rápida eliminada de tu cuenta');
      } catch (e) {
        $('#rapido-error').textContent = String(e);
        $('#rapido-error').hidden = false;
        $('#rapido-dlg').hidden = false;
      }
      return;
    }
    S.rapidos = S.rapidos.filter((x) => x !== r);
    RAP.editando = null;
    guardarRapidos();
    toast('Mensaje rápido eliminado');
  }
  function pintarRapidosAjustes() {
    const c = $('#set-rapidos');
    if (!c) return;
    c.replaceChildren();
    const cuenta = cuentaDe();
    const fila = (r) => { const f = filaRapido(r, false, true); f.addEventListener('click', () => editarRapido(r)); return f; };
    const conCuenta = cuenta.negocio || cuenta.rapidos.length > 0;
    $('#set-rapidos-local').hidden = conCuenta;
    if (conCuenta) {
      c.appendChild(el('div', 'set-rapidos-sub', 'De tu cuenta de empresa'));
      c.appendChild(el('p', 'muted small set-rapidos-nota', cuenta.rapidos.length
        ? 'Se sincronizan con tu teléfono: lo que cambies aquí también cambia allá.'
        : 'Todavía no hay respuestas rápidas en tu cuenta. Si ya las tienes en el teléfono, aparecen aquí solas en unos minutos.'));
      for (const r of cuenta.rapidos) c.appendChild(fila(r));
      c.appendChild(el('div', 'set-rapidos-sub', 'En esta computadora'));
      c.appendChild(el('p', 'muted small set-rapidos-nota', 'Se guardan solo aquí y sirven para todas tus cuentas.'));
    }
    for (const r of S.rapidos) c.appendChild(fila(r));
  }
  function wireRapidos() {
    $('#btn-rapidos').addEventListener('click', (e) => { e.stopPropagation(); abrirRapidos(); });
    $('#rp-nuevo').addEventListener('click', (e) => { e.stopPropagation(); cerrarRapidos(); editarRapido(null); });
    $('#rp-buscar').addEventListener('input', () => { RAP.i = 0; pintarRapidos(); });
    $('#rp-buscar').addEventListener('keydown', teclaRapido);
    $('#rapidos-pop').addEventListener('click', (e) => e.stopPropagation());
    document.addEventListener('click', () => { if (RAP.modo === 'boton') cerrarRapidos(); });
    $('#rapido-si').addEventListener('click', guardarRapido);
    $('#rapido-no').addEventListener('click', cerrarEditorRapido);
    $('#rapido-borrar').addEventListener('click', borrarRapido);
    $('#rapido-dlg').addEventListener('click', (e) => { if (e.target.id === 'rapido-dlg') cerrarEditorRapido(); });
    $('#rapido-atajo').addEventListener('input', (e) => {
      const v = e.target.value.replace(/[\s/]+/g, '');
      if (v !== e.target.value) e.target.value = v;
      $('#rapido-error').hidden = true;
    });
    $('#rapido-texto').addEventListener('input', () => { $('#rapido-error').hidden = true; });
    $('#rapido-en-cuenta').addEventListener('change', () => { etiquetaAtajo(); $('#rapido-error').hidden = true; });
    $('#rapido-dlg').addEventListener('keydown', (e) => {
      if (e.key === 'Escape') { e.stopPropagation(); cerrarEditorRapido(); }
      if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); guardarRapido(); }
    });
    $('#set-rapido-nuevo').addEventListener('click', () => editarRapido(null));
    pintarRapidosAjustes();
  }

  // ---------- arrastrar archivos al chat seleccionado ----------
  function showDrop(show, text) {
    $('#drop').hidden = !show;
    if (text) $('#drop-text').textContent = text;
  }

  // ---------- versión y actualizaciones ----------
  function pintarActualizacion(a) {
    if (!a) return;
    S.actualizacion = a;
    $('#ver-actual').textContent = a.actual;
    const textos = {
      'al-dia': 'Tienes la versión más reciente.',
      buscando: 'Buscando actualizaciones…',
      descargando: `Preparando la versión ${a.nueva}…`,
      lista: `La versión ${a.nueva} está lista. Se instala sola al cerrar la ventana, o ahora con «Reiniciar y actualizar».`,
      instalando: `Instalando la versión ${a.nueva}… Wchat se volverá a abrir solo.`,
      error: `No se pudo actualizar: ${a.detalle}`,
      'sin-instalar': `Hay una versión ${a.nueva}. Para que se actualice sola, instala Wchat con su instalador.`,
      'sin-fuente': 'Las versiones nuevas se publican en GitHub.',
    };
    $('#ver-estado').textContent = textos[a.estado] || '';
    const conNotas = !!a.notas && ['lista', 'descargando', 'sin-instalar'].includes(a.estado);
    $('#ver-notas').hidden = !conNotas;
    $('#ver-notas').textContent = conNotas ? `Novedades: ${a.notas}` : '';
    $('#ver-instalar').hidden = a.estado !== 'lista';
    $('#set-actualizar').parentElement.hidden = a.estado === 'sin-fuente';
    $('#ver-buscar').textContent = a.estado === 'sin-fuente' ? 'Ver versiones nuevas' : 'Buscar actualizaciones';
    $('#ver-buscar').disabled = a.estado === 'buscando' || a.estado === 'descargando' || a.estado === 'instalando';
    $('#aviso-act').hidden = a.estado !== 'lista';
    $('#aviso-act-titulo').textContent = `Versión ${a.nueva || ''} lista`;
  }

  function wireDrop() {
    listen('tauri://drag-enter', () => {
      const texto = S.current && S.current.endsWith('@newsletter') && S.view === 'channels'
        ? 'Solo los administradores del canal pueden publicar'
        : !S.current || S.view !== 'chats'
          ? 'Abre un chat para enviar archivos'
          : `Suelta para enviar a ${nameOf(S.current)}`;
      showDrop(true, texto);
    });
    listen('tauri://drag-leave', () => showDrop(false));
    listen('tauri://drag-drop', (e) => {
      showDrop(false);
      const paths = (e.payload && e.payload.paths) || [];
      if (!paths.length) return;
      if (!$('#visor').hidden) cerrarVisor();
      abrirEnvio(paths.map(itemDeRuta));
    });
  }

  async function boot() {
    S.settings = loadSettings();
    invoke('set_avisos', { on: S.settings.notify !== false }).catch(() => {});
    invoke('set_segundo_plano', { on: S.settings.segundoPlano !== false }).catch(() => {});
    invoke('set_actualizar_auto', { on: S.settings.actualizarAuto !== false }).catch(() => {});
    invoke('actualizacion_estado').then(pintarActualizacion).catch(() => {});
    // Favoritos de stickers para el menú de los mensajes (sin estorbar el arranque).
    setTimeout(() => { cargarPanel(); }, 4000);
    listen('actualizacion', (e) => pintarActualizacion(e.payload));
    if (navigator.userAgent.includes('Windows')) document.body.classList.add('mica');
    initSettings();
    paintIcons();
    wire();
    wireExtra();
    wireDrop();
    setView('chats');
    showScreen('starting');

    let namesTimer = null;
    listen('wa-names', (e) => {
      if (e.payload.perfil !== S.perfil) return;
      clearTimeout(namesTimer);
      namesTimer = setTimeout(() => loadPrefs(), 700);
    });
    // Respuestas rápidas de la cuenta de empresa (al sincronizar llegan muchas seguidas).
    let rapidosTimer = null;
    listen('wa-rapidos', (e) => {
      const perfil = e.payload && e.payload.perfil;
      if (perfil !== S.perfil) { delete S.cuentas[perfil]; return; }
      clearTimeout(rapidosTimer);
      rapidosTimer = setTimeout(() => cargarCuenta(perfil), 400);
    });
    listen('wa-status', (e) => {
      const { perfil, state, detail } = e.payload;
      const p = S.perfiles.find((x) => x.id === perfil);
      if (p) p.estado = state;
      renderPerfiles();
      if (state === 'connected') {
        cargarFotoCuenta(perfil);
        reintentarFotos(perfil);
        invoke('mi_cuenta', { perfil }).then((y) => { S.yo[perfil] = y; }).catch(() => {});
        cargarCuenta(perfil);
        invoke('canales_lista', { perfil }).then((lista) => { if (perfil === S.perfil) { S.canales = lista; loadPrefs(); } }).catch(() => {});
      }
      // Sin sesión no quedan borradores: la cuenta que se vincule puede ser otra.
      if (['logged_out', 'eliminado', 'pairing'].includes(state)) olvidarBorradores(perfil);
      if (perfil === S.perfil) { onStatus(state, detail); pintarCuenta(); }
    });
    listen('wa-qr', (e) => { if (e.payload.perfil === S.perfil) renderQr(e.payload.svg, e.payload.ttl_secs); });
    listen('wa-message', (e) => {
      const { perfil, msg: m, silenciado } = e.payload;
      if (perfil !== S.perfil) {
        // Otra cuenta: no se muestra aquí, pero cuenta como no leído en su perfil.
        if (!m.from_me && !silenciado) {
          const k = perfil + '|' + m.chat;
          S.unread[k] = (S.unread[k] || 0) + 1;
          renderPerfiles();
        }
        return;
      }
      if (m.chat === 'status@broadcast') { if (typeof alLlegarEstado === 'function') alLlegarEstado(m); return; }
      if (String(m.chat).endsWith('@newsletter') && S.view === 'channels' && typeof cargarCanales === 'function') cargarCanales();
      if (m.chat === S.current) {
        // Aquí solo llegan los de otros y los que mandas desde el teléfono: se baja solo si ya estabas abajo.
        const seguir = S.pegado;
        const ultimo = S.msgs[S.msgs.length - 1];
        S.msgs.push(m);
        // Al reconectar llegan muchos a la vez y alguno puede adelantarse.
        if (ultimo && m.ts < ultimo.ts) { S.msgs.sort((a, b) => a.ts - b.ts); paintMessages(seguir); } else appendMessage(m);
        if (seguir) { S.pegado = true; pegarAbajo(); }
        if (!m.from_me && document.hasFocus()) marcarLeido(m.chat);
        if (S.escribiendo[m.chat] && S.escribiendo[m.chat].quien === m.sender) { delete S.escribiendo[m.chat]; paintSub(); }
        api('set_active_chat', { chat: S.current }).catch(() => {});
      } else if (!m.from_me) {
        const k = S.perfil + '|' + m.chat;
        S.unread[k] = (S.unread[k] || 0) + 1;
      }
      refreshChats();
      renderPerfiles();
    });
    // Al vincular llega un bloque de historial cada pocos segundos: se juntan y se atienden juntos, y el chat
    // abierto solo se vuelve a leer si alguno de esos bloques trajo mensajes suyos.
    let sincT = null, sincPerfil = null, sincChats = new Set(), sincTodos = false;
    listen('wa-synced', (e) => {
      const { perfil, chats } = e.payload || {};
      if (perfil !== S.perfil) return;
      if (sincPerfil !== perfil) { sincChats = new Set(); sincTodos = false; sincPerfil = perfil; }
      if (chats) for (const [c, n] of Object.entries(chats)) { if (n > 0) sincChats.add(c); } else sincTodos = true;
      if (sincT) return;
      sincT = setTimeout(async () => {
        sincT = null;
        const p0 = sincPerfil, tocados = sincChats, todos = sincTodos;
        sincChats = new Set(); sincTodos = false;
        if (p0 !== S.perfil) return;
        await loadPrefs();
        await refreshChats();
        if (S.current && (todos || tocados.has(S.current))) await recargarAbierto();
      }, 1500);
    });
    listen('call-state', (e) => applyCallState(e.payload));
    listen('voz-nivel', (e) => { const r = S.rec; if (r && !r.pausada && e.payload && e.payload.perfil === r.perfil) r.niveles.push(Number(e.payload.nivel) || 0); });
    listen('call-incoming', async (e) => {
      if (e.payload.perfil !== S.perfil) await cambiarPerfil(e.payload.perfil);
      showIncoming(e.payload);
    });
    listen('call-log-changed', (e) => { if (S.view === 'calls' && e.payload.perfil === S.perfil) loadCalls(); });
    listen('perfiles-changed', (e) => onPerfilesChanged(e.payload));
    // La misma persona con su número y con su identificador nuevo quedó en un solo chat.
    listen('wa-unido', (e) => {
      const { perfil, de, a } = e.payload;
      const k = perfil + '|' + de;
      if (S.unread[k]) { S.unread[perfil + '|' + a] = (S.unread[perfil + '|' + a] || 0) + S.unread[k]; delete S.unread[k]; }
      if (perfil !== S.perfil) return;
      if (S.ultimoChat === de) S.ultimoChat = a;
      if (S.current === de) {
        anotarBorrador(perfil, a, $('#input').value, MENC.elegidas);
        openChat(a);
      }
      else if (S.current === a && S.atStart) { S.atStart = false; pintarFilaHistorial(); }
      loadPrefs();
      refreshChats();
    });
    listen('wa-historial', async (e) => {
      const { perfil, sesion, chats } = e.payload || {};
      const lista = chats || {};
      for (const [chat, n] of Object.entries(lista)) {
        const h = S.hist[perfil + '|' + chat];
        if (!h) continue;
        if (sesion && h.pendientes) h.pendientes.delete(sesion);
        if (n > 0) { h.llegaron = true; terminarHistorial(h, 'idle'); }
        else if (h.estado === 'pidiendo' && !h.llegaron && h.pendientes && !h.pendientes.size) terminarHistorial(h, 'sin-mas');
      }
      // Respuesta a una petición nuestra que no trajo ese chat: el teléfono no tiene más.
      if (sesion) {
        for (const [k, h] of Object.entries(S.hist)) {
          if (!h.pendientes || !h.pendientes.has(sesion)) continue;
          h.pendientes.delete(sesion);
          const chat = k.slice(k.indexOf('|') + 1);
          if (!(chat in lista) && h.estado === 'pidiendo' && !h.llegaron && !h.pendientes.size) terminarHistorial(h, 'sin-mas');
        }
      }
      if (perfil === S.perfil && S.current && lista[S.current] > 0) await traerAnteriores();
    });
    listen('wa-estado-visto', (e) => {
      const { perfil, id, vistos } = e.payload;
      if (perfil !== S.perfil) return;
      const lista = S.est.vistosPor[id] || [];
      while (lista.length < vistos) lista.push('');
      S.est.vistosPor[id] = lista;
      if (S.visor) pintarVistas();
    });
    listen('wa-estado', (e) => {
      const { perfil, id, estado } = e.payload;
      if (perfil !== S.perfil) return;
      const m = S.msgById[id];
      if (m && (m.estado || 0) < estado) {
        m.estado = estado;
        const t = document.querySelector(`#msgs .bub[data-id="${CSS.escape(id)}"] .meta [data-tick]`);
        if (t) t.replaceWith(tickEl(estado));
      }
      const c = S.chats.find((x) => x.last_id === id);
      if (c && (c.last_estado || 0) < estado) { c.last_estado = estado; renderList(); }
    });
    listen('wa-stickers', (e) => {
      const p = (e.payload || {}).perfil;
      if (p && p !== S.perfil) { delete PANEL[p]; return; }
      clearTimeout(S.tStickers);
      S.tStickers = setTimeout(async () => {
        await cargarPanel();
        const caja = mediosVisibles();
        if (caja && PANEL[S.perfil]) dibujarMedios(caja, PANEL[S.perfil]);
      }, 400);
    });
    listen('wa-cambio', async (e) => {
      const { perfil, chat, id } = e.payload;
      if (perfil !== S.perfil) return;
      if (chat === S.current) {
        try {
          const nuevo = await api('mensaje', { chat, id });
          const m = S.msgs.find((x) => x.id === id);
          if (nuevo && m) { Object.assign(m, nuevo); if (!nuevo.reacciones) m.reacciones = []; refrescarBurbuja(m); }
        } catch (err) { /* sin cambios */ }
      }
      refreshChats();
    });
    listen('wa-leido', (e) => {
      const { perfil, chat } = e.payload;
      S.unread[perfil + '|' + chat] = 0;
      if (perfil === S.perfil) renderList();
      renderPerfiles();
    });
    listen('wa-chats', (e) => { if (e.payload.perfil === S.perfil) { loadPrefs(); refreshChats(); } });
    listen('wa-presencia', (e) => {
      const { perfil, jid, en_linea: enLinea, ultima } = e.payload;
      if (perfil !== S.perfil) return;
      S.presencia[jid] = { en_linea: enLinea, ultima: ultima || (S.presencia[jid] || {}).ultima };
      if (S.current && (sinDispositivo(S.current) === jid || altDe(S.current) === jid)) paintSub();
    });
    listen('wa-escribiendo', (e) => {
      const { perfil, chat, quien, estado } = e.payload;
      if (perfil !== S.perfil) return;
      if (estado) {
        S.escribiendo[chat] = { quien, estado, hasta: Date.now() + 7000 };
        setTimeout(() => { const x = S.escribiendo[chat]; if (x && x.hasta <= Date.now()) { delete S.escribiendo[chat]; if (chat === S.current) paintSub(); renderList(); } }, 7200);
      } else delete S.escribiendo[chat];
      if (chat === S.current) paintSub();
      renderList();
    });

    try {
      const v = await invoke('perfiles_lista');
      S.perfiles = v.perfiles || [];
      renderPerfiles();
      for (const p of S.perfiles) if (conectada(p.estado)) cargarFotoCuenta(p.id);
      await cambiarPerfil(v.activo);
    } catch (e) { onStatus('error', 'Sin conexión con el servicio'); }
    try { applyCallState(await invoke('call_state', { perfil: S.perfil })); } catch (e) { /* sin llamadas aún */ }
  }

  boot();
})();
