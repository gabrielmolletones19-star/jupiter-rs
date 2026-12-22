//! Página de nueva pestaña / inicio con widgets, HTML autocontenido (sin red ni servidor).
//!
//! Incluye buscador con el motor configurado, accesos rápidos, reloj en vivo, temporizador
//! Pomodoro con ciclos enfoque/descanso, sonidos ambientales sintetizados localmente con
//! Web Audio (sin descargar archivos) y selector de fondo de páginas internas.
//!
//! Los fondos se guardan en `config.txt` mediante enlaces
//! `https://jupiter.invalid/newtab?bg=...`, interceptados por el host (en CEF,
//! `RequestHandler::on_before_browse`; ese dominio nunca sale a la red) y recargados al
//! instante. Este módulo no depende de CEF ni del estado global: recibe la configuración y
//! la etiqueta de motor del host.

use crate::config::{self, Config};

/// Título de la página (también lo usa la pestaña y las pruebas).
pub const TITLE: &str = "Nueva pestaña";
/// Prefijo de las acciones de la página de inicio.
pub const ACTION_PREFIX: &str = "https://jupiter.invalid/newtab?";

const QUICK_LINKS: &[(&str, &str, &str, &str, &str)] = &[
    ("yt", "Y", "YouTube", "youtube.com", "https://www.youtube.com/"),
    ("wiki", "W", "Wikipedia", "es.wikipedia.org", "https://es.wikipedia.org/"),
    ("gh", "G", "GitHub", "github.com", "https://github.com/"),
    ("x", "X", "X", "x.com", "https://x.com/"),
    ("reddit", "R", "Reddit", "reddit.com", "https://www.reddit.com/"),
    ("mdn", "M", "MDN", "developer.mozilla.org", "https://developer.mozilla.org/"),
];

const PAGE_CSS: &str = r#"
html,body{min-height:100%;margin:0}
body{overflow-x:hidden}
.topbar{max-width:1040px;margin:0 auto;padding:20px 26px 0;display:flex;justify-content:space-between;align-items:center;font-size:12px;color:var(--muted)}
.topbar .brand{margin:0;font-size:13px}
.orb.brand-orb{width:22px;height:22px;box-shadow:0 0 18px rgba(232,149,74,.42)}
.pill{padding:5px 11px;border-radius:999px;border:1px solid rgba(var(--accent-rgb),.32);background:rgba(var(--accent-rgb),.12);color:var(--accent-text);font-size:10px;letter-spacing:.10em;font-weight:700}
.page{max-width:1040px;margin:0 auto;padding:clamp(18px,4vh,40px) 26px 32px;display:flex;flex-direction:column;gap:22px}
.hero{display:flex;flex-direction:column;align-items:center;text-align:center;padding-top:4px}
.orb.hero-orb{width:86px;height:86px;position:relative;box-shadow:0 0 0 1px rgba(255,255,255,.12) inset,0 18px 46px rgba(232,149,74,.30),0 0 58px rgba(var(--accent-rgb),.14)}
.orb.hero-orb::after{content:'';position:absolute;inset:-12px -4px;border-radius:50%;border:1px solid rgba(255,255,255,.10);transform:rotate(-18deg) scaleY(.38)}
h1{margin:18px 0 0;font-size:44px;line-height:1;letter-spacing:-.03em;font-weight:800;background:linear-gradient(120deg,#ffffff 15%,var(--accent-text) 58%,var(--accent-2) 100%);-webkit-background-clip:text;background-clip:text;color:transparent}
.subtitle{margin:9px 0 24px;color:var(--muted);font-size:13.5px}
.search{width:min(640px,100%);max-width:640px;position:relative}
.search svg{left:18px;width:18px;height:18px}
.search input{height:54px;border-radius:18px;border:1px solid rgba(255,255,255,.10);background:linear-gradient(180deg,rgba(25,29,40,.94),rgba(17,19,27,.94));font-size:15px;padding:0 20px 0 50px;box-shadow:0 10px 30px rgba(0,0,0,.24);transition:border-color .15s,box-shadow .15s}
.search input:focus{border-color:rgba(var(--accent-rgb),.85);box-shadow:0 0 0 4px rgba(var(--accent-rgb),.18),0 10px 30px rgba(0,0,0,.28)}
.cards{display:grid;grid-template-columns:repeat(6,minmax(0,1fr));gap:10px;width:100%}
.cards a{display:flex;align-items:center;gap:10px;padding:11px 12px;border-radius:14px;background:rgba(19,22,32,.68);border:1px solid rgba(255,255,255,.07);text-decoration:none;color:#e8ebf5;text-align:left;transition:transform .15s,border-color .15s,background .15s}
.cards a:hover{transform:translateY(-1px);background:rgba(31,36,51,.92);border-color:rgba(var(--accent-rgb),.45)}
.tile{width:30px;height:30px;border-radius:9px;display:grid;place-items:center;font-weight:800;font-size:12.5px;color:#0c0e16;flex:0 0 auto}
.yt .tile{background:linear-gradient(135deg,#ff8a8a,#ff4d4d)}
.wiki .tile{background:linear-gradient(135deg,#f6f7fb,#b9c2d8)}
.gh .tile{background:linear-gradient(135deg,#d9d2ff,#9b8fff)}
.x .tile{background:linear-gradient(135deg,#d7e3ff,#9fb8ff)}
.reddit .tile{background:linear-gradient(135deg,#ffd3a1,#ff9d6c)}
.mdn .tile{background:linear-gradient(135deg,#9ff0d1,#63d5a8)}
.name{display:flex;flex-direction:column;gap:1px;min-width:0}
.name strong{font-size:12.5px;font-weight:650;color:var(--text-strong);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.name span{font-size:10.5px;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.widgets{display:grid;grid-template-columns:1.05fr 1fr 1.15fr;gap:14px;width:100%;align-items:stretch}
@media(min-width:921px){.widgets.with-weather{grid-template-columns:1.05fr 1fr 1.15fr 1fr}}
.widget{display:flex;flex-direction:column;gap:10px;padding:16px 16px 15px;border-radius:18px;border:1px solid var(--border);background:linear-gradient(180deg,rgba(25,29,40,.86),rgba(15,17,24,.88));box-shadow:0 16px 40px rgba(0,0,0,.22);min-width:0}
.widget-head{display:flex;align-items:center;justify-content:space-between;gap:8px}
.widget-title{font-size:10.5px;font-weight:750;letter-spacing:.12em;text-transform:uppercase;color:var(--accent-text)}
.widget-tag{font-size:10.5px;color:var(--muted);padding:3px 8px;border-radius:999px;border:1px solid var(--border);background:rgba(255,255,255,.035);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:60%}
.clock-time{appearance:none;background:none;border:0;padding:0;text-align:left;font-family:inherit;cursor:pointer;font-size:38px;line-height:1;font-weight:800;letter-spacing:-.03em;color:var(--text-strong);font-variant-numeric:tabular-nums}
.clock-time:hover{color:var(--accent-text)}
.clock-date{font-size:12.5px;color:var(--muted)}
.weather-temp{font-size:34px;line-height:1;font-weight:800;letter-spacing:-.02em;color:var(--text-strong);font-variant-numeric:tabular-nums}
.weather-desc{font-size:12.5px;color:var(--muted)}
.weather-meta{font-size:11.5px;color:var(--muted);display:flex;gap:8px;flex-wrap:wrap;margin-top:auto;min-height:16px}
.pomo-display{font-size:34px;line-height:1;font-weight:800;letter-spacing:-.02em;color:var(--text-strong);font-variant-numeric:tabular-nums}
.pomo-progress{height:7px;border-radius:999px;background:rgba(255,255,255,.06);overflow:hidden}
.pomo-progress span{display:block;height:100%;width:0%;border-radius:999px;background:linear-gradient(90deg,var(--accent),var(--accent-2));transition:width .2s linear}
.pomo-modes,.pomo-actions{display:flex;gap:6px;flex-wrap:wrap}
.w-btn{appearance:none;cursor:pointer;font:inherit;font-size:11.5px;font-weight:650;padding:7px 10px;border-radius:10px;color:var(--muted);background:rgba(255,255,255,.04);border:1px solid var(--border);transition:color .15s,border-color .15s,background .15s}
.w-btn:hover{color:#fff;border-color:rgba(var(--accent-rgb),.55);background:rgba(var(--accent-rgb),.10)}
.w-btn.on,.w-btn.primary{color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));border-color:transparent;box-shadow:0 5px 16px rgba(var(--accent-rgb),.22)}
.w-btn:focus-visible,.bg-chip:focus-visible,.sound-btn:focus-visible{outline:2px solid var(--accent-2);outline-offset:2px}
.pomo-actions{margin-top:auto}
.sound-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:7px}
.sound-btn{appearance:none;cursor:pointer;font:inherit;display:flex;align-items:center;gap:7px;padding:8px 9px;border-radius:11px;color:#dfe4ef;background:rgba(255,255,255,.04);border:1px solid var(--border);font-size:11.5px;font-weight:600;text-align:left;transition:color .15s,border-color .15s,background .15s}
.sound-btn svg{width:15px;height:15px;flex:0 0 auto;color:var(--muted)}
.sound-btn:hover{border-color:rgba(var(--accent-rgb),.5);background:rgba(var(--accent-rgb),.09)}
.sound-btn.on{color:var(--accent-text);border-color:rgba(var(--accent-rgb),.6);background:rgba(var(--accent-rgb),.16)}
.sound-btn.on svg{color:var(--accent-text)}
.volume{display:flex;align-items:center;gap:8px;font-size:11px;color:var(--muted);margin-top:auto}
.volume input[type=range]{flex:1;min-width:0;accent-color:var(--accent);height:4px}
.volume span:last-child{min-width:34px;text-align:right;font-variant-numeric:tabular-nums;color:#c9cfdd}
#sound-stop{align-self:flex-start}
.start-foot{display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:14px;border-top:1px solid var(--border);padding-top:14px;margin-top:2px}
.bg-picker{display:flex;align-items:center;gap:6px;flex-wrap:wrap;font-size:11px;color:var(--muted)}
.bg-title{font-weight:650;margin-right:2px}
.bg-chip{display:inline-flex;align-items:center;gap:6px;padding:5px 9px;border-radius:999px;text-decoration:none;color:var(--muted);background:rgba(255,255,255,.035);border:1px solid var(--border);font-size:11px;font-weight:600;transition:color .15s,border-color .15s,background .15s}
.bg-chip:hover{color:#fff;border-color:rgba(var(--accent-rgb),.5);background:rgba(var(--accent-rgb),.08)}
.bg-chip.on{color:var(--accent-text);border-color:rgba(var(--accent-rgb),.55);background:rgba(var(--accent-rgb),.14)}
.bg-dot{width:10px;height:10px;border-radius:50%;flex:0 0 auto;border:1px solid rgba(255,255,255,.18)}
.bg-dot.aurora{background:linear-gradient(135deg,var(--accent),var(--accent-2))}
.bg-dot.black{background:#050608}
.bg-dot.ocean{background:linear-gradient(135deg,#1e96dc,#32dcbe)}
.bg-dot.sunset{background:linear-gradient(135deg,#ff8a4c,#e65c8e)}
.bg-settings{color:var(--accent-text);text-decoration:none;padding:5px 8px;border-radius:999px;font-weight:650}
.bg-settings:hover{background:rgba(var(--accent-rgb),.12)}
.shortcuts{display:flex;align-items:center;gap:12px;flex-wrap:wrap;color:var(--faint);font-size:11px}
.shortcuts span{display:inline-flex;align-items:center;gap:4px}
kbd{font:inherit;font-size:10.5px;font-weight:650;color:#cfd5e2;padding:2px 6px;border-radius:6px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.08)}
@media(max-width:920px){.widgets{grid-template-columns:1fr}.cards{grid-template-columns:repeat(3,minmax(0,1fr))}}
@media(max-width:600px){.cards{grid-template-columns:repeat(2,minmax(0,1fr))}.page{padding:18px 18px 28px}.topbar{padding:16px 18px 0}.shortcuts{display:none}}
"#;

const SCRIPT: &str = r#"
(function () {
  'use strict';
  var $ = function (id) { return document.getElementById(id); };
  function pad(n) { return n < 10 ? '0' + n : '' + n; }

  /* ---------- Reloj (minutos; clic para mostrar segundos) ---------- */
  var clockTime = $('clock-time');
  var clockDate = $('clock-date');
  var clockDay = '';
  var clockWithSeconds = false;
  var clockTimer = null;
  function renderClock() {
    var now = new Date();
    if (clockTime) {
      var timeText = pad(now.getHours()) + ':' + pad(now.getMinutes());
      if (clockWithSeconds) timeText += ':' + pad(now.getSeconds());
      if (clockTime.textContent !== timeText) clockTime.textContent = timeText;
      clockTime.title = clockWithSeconds ? 'Clic para ocultar segundos' : 'Clic para mostrar segundos';
    }
    if (clockDate) {
      var dayKey = now.getFullYear() + '-' + (now.getMonth() + 1) + '-' + now.getDate();
      if (dayKey !== clockDay) {
        clockDay = dayKey;
        var dateText = now.toLocaleDateString('es-ES', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
        clockDate.textContent = dateText.charAt(0).toUpperCase() + dateText.slice(1);
      }
    }
    return now;
  }
  function scheduleClock() {
    clearTimeout(clockTimer);
    var now = renderClock();
    var delay = clockWithSeconds ? 1000 : (60000 - now.getSeconds() * 1000 - now.getMilliseconds());
    clockTimer = setTimeout(scheduleClock, Math.max(250, delay));
  }
  if (clockTime) {
    clockTime.addEventListener('click', function () {
      clockWithSeconds = !clockWithSeconds;
      scheduleClock();
    });
  }
  scheduleClock();

  /* ---------- Audio compartido (Pomodoro + sonidos) ---------- */
  var sound = { ctx: null, master: null, current: null, volume: 0.55 };
  function ensureAudio() {
    var Ctor = window.AudioContext || window.webkitAudioContext;
    if (!Ctor) throw new Error('Web Audio no disponible');
    if (!sound.ctx) {
      sound.ctx = new Ctor();
      sound.master = sound.ctx.createGain();
      sound.master.gain.value = sound.volume;
      sound.master.connect(sound.ctx.destination);
    }
    if (sound.ctx.state === 'suspended' && sound.ctx.resume) {
      sound.ctx.resume().catch(function () {});
    }
    return sound.ctx;
  }
  function makeNoise(ctx, kind) {
    var len = Math.floor(ctx.sampleRate * 2.5);
    var buf = ctx.createBuffer(1, len, ctx.sampleRate);
    var data = buf.getChannelData(0);
    var last = 0;
    for (var i = 0; i < len; i++) {
      var white = Math.random() * 2 - 1;
      if (kind === 'brown') {
        last = (last + 0.02 * white) / 1.02;
        data[i] = last * 3.5;
      } else {
        data[i] = white;
      }
    }
    return buf;
  }
  function chime() {
    var ctx = ensureAudio();
    var now = ctx.currentTime;
    [523.25, 659.25, 783.99].forEach(function (freq, i) {
      var osc = ctx.createOscillator();
      var g = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.value = freq;
      var t = now + i * 0.12;
      g.gain.setValueAtTime(0, t);
      g.gain.linearRampToValueAtTime(0.16, t + 0.02);
      g.gain.exponentialRampToValueAtTime(0.001, t + 0.5);
      osc.connect(g);
      g.connect(ctx.destination);
      osc.start(t);
      osc.stop(t + 0.55);
    });
  }

  /* ---------- Pomodoro ---------- */
  var POMO_TOTAL = { focus: 25 * 60, short: 5 * 60, long: 15 * 60 };
  var POMO_LABEL = { focus: 'Enfoque', short: 'Descanso', long: 'Descanso largo' };
  var pomo = { mode: 'focus', remaining: POMO_TOTAL.focus, running: false, endAt: 0, sessions: 0 };
  var pomoTime = $('pomo-time');
  var pomoBar = $('pomo-bar');
  var pomoStatus = $('pomo-status');
  var pomoStart = $('pomo-start');
  function fmtClock(sec) {
    sec = Math.max(0, Math.ceil(sec));
    return pad(Math.floor(sec / 60)) + ':' + pad(sec % 60);
  }
  function renderPomo() {
    if (pomoTime) {
      pomoTime.textContent = fmtClock(pomo.remaining);
      pomoTime.dataset.remaining = String(Math.max(0, Math.ceil(pomo.remaining)));
      pomoTime.dataset.mode = pomo.mode;
    }
    var total = POMO_TOTAL[pomo.mode];
    if (pomoBar) pomoBar.style.width = Math.max(0, Math.min(100, (1 - pomo.remaining / total) * 100)).toFixed(1) + '%';
    if (pomoStart) pomoStart.textContent = pomo.running ? 'Pausar' : (pomo.remaining < total ? 'Reanudar' : 'Iniciar');
    if (pomoStatus) pomoStatus.textContent = pomo.running ? (POMO_LABEL[pomo.mode] + ' · en marcha') : (pomo.remaining < total ? 'En pausa' : 'Listo');
    document.querySelectorAll('[data-pomo-mode]').forEach(function (btn) {
      btn.classList.toggle('on', btn.dataset.pomoMode === pomo.mode);
    });
  }
  var pomoTimer = null;
  function startPomoTicker() {
    if (!pomoTimer) pomoTimer = setInterval(pomoTick, 250);
  }
  function stopPomoTicker() {
    if (pomoTimer) { clearInterval(pomoTimer); pomoTimer = null; }
  }
  function setPomoMode(mode) {
    if (!POMO_TOTAL[mode]) return;
    stopPomoTicker();
    pomo.mode = mode;
    pomo.running = false;
    pomo.remaining = POMO_TOTAL[mode];
    pomo.endAt = 0;
    renderPomo();
  }
  function finishPomo() {
    stopPomoTicker();
    var was = pomo.mode;
    pomo.running = false;
    if (was === 'focus') {
      pomo.sessions += 1;
      pomo.mode = (pomo.sessions % 4 === 0) ? 'long' : 'short';
    } else {
      pomo.mode = 'focus';
    }
    pomo.remaining = POMO_TOTAL[pomo.mode];
    pomo.endAt = 0;
    renderPomo();
    if (pomoStatus) pomoStatus.textContent = was === 'focus' ? '¡Enfoque completado!' : '¡Descanso completado!';
    try { chime(); } catch (e) {}
    clearTimeout(finishPomo._t);
    finishPomo._t = setTimeout(renderPomo, 1800);
  }
  function pomoTick() {
    if (!pomo.running) return;
    pomo.remaining = (pomo.endAt - Date.now()) / 1000;
    if (pomo.remaining <= 0) finishPomo();
    else renderPomo();
  }
  if (pomoStart) {
    pomoStart.addEventListener('click', function () {
      if (pomo.running) {
        pomo.remaining = Math.max(0, (pomo.endAt - Date.now()) / 1000);
        pomo.running = false;
        stopPomoTicker();
      } else {
        if (pomo.remaining <= 0) pomo.remaining = POMO_TOTAL[pomo.mode];
        pomo.endAt = Date.now() + pomo.remaining * 1000;
        pomo.running = true;
        startPomoTicker();
        try { ensureAudio(); } catch (e) {}
      }
      renderPomo();
    });
  }
  var pomoReset = $('pomo-reset');
  if (pomoReset) {
    pomoReset.addEventListener('click', function () {
      setPomoMode(pomo.mode);
    });
  }
  document.querySelectorAll('[data-pomo-mode]').forEach(function (btn) {
    btn.addEventListener('click', function () { setPomoMode(btn.dataset.pomoMode); });
  });
  renderPomo();

  /* ---------- Sonidos ambientales (síntesis local) ---------- */
  var SOUND_LABEL = { rain: 'Lluvia', brown: 'Ruido marrón', ocean: 'Oleaje', wind: 'Viento' };
  var soundStatus = $('sound-status');
  function stopSound() {
    if (sound.current) {
      var cur = sound.current;
      sound.current = null;
      try { cur.src.stop(); } catch (e) {}
      cur.extras.forEach(function (node) { try { node.stop(); } catch (e) {} });
      cur.nodes.forEach(function (node) { try { node.disconnect(); } catch (e) {} });
      try { cur.gain.disconnect(); } catch (e) {}
    }
    updateSoundUI();
  }
  function updateSoundUI() {
    document.querySelectorAll('[data-sound]').forEach(function (btn) {
      var on = !!(sound.current && sound.current.name === btn.dataset.sound);
      btn.classList.toggle('on', on);
      btn.setAttribute('aria-pressed', on ? 'true' : 'false');
    });
    if (soundStatus) soundStatus.textContent = sound.current ? SOUND_LABEL[sound.current.name] : 'Silencio';
  }
  function startSound(name) {
    stopSound();
    var ctx = ensureAudio();
    var src = ctx.createBufferSource();
    src.buffer = makeNoise(ctx, (name === 'rain' || name === 'wind') ? 'white' : 'brown');
    src.loop = true;
    var gain = ctx.createGain();
    gain.gain.value = 1;
    var nodes = [src, gain];
    var extras = [];
    if (name === 'rain') {
      var hp = ctx.createBiquadFilter();
      hp.type = 'highpass'; hp.frequency.value = 550; hp.Q.value = 0.4;
      var lp = ctx.createBiquadFilter();
      lp.type = 'lowpass'; lp.frequency.value = 6200; lp.Q.value = 0.3;
      src.connect(hp); hp.connect(lp); lp.connect(gain);
      gain.gain.value = 0.32;
      nodes.push(hp, lp);
    } else if (name === 'brown') {
      var lp2 = ctx.createBiquadFilter();
      lp2.type = 'lowpass'; lp2.frequency.value = 700; lp2.Q.value = 0.2;
      src.connect(lp2); lp2.connect(gain);
      gain.gain.value = 0.5;
      nodes.push(lp2);
    } else if (name === 'ocean') {
      var lp3 = ctx.createBiquadFilter();
      lp3.type = 'lowpass'; lp3.frequency.value = 420; lp3.Q.value = 0.4;
      var swell = ctx.createGain();
      swell.gain.value = 0.38;
      var lfo = ctx.createOscillator();
      lfo.type = 'sine'; lfo.frequency.value = 0.11;
      var lfoGain = ctx.createGain();
      lfoGain.gain.value = 0.22;
      lfo.connect(lfoGain); lfoGain.connect(swell.gain);
      lfo.start();
      src.connect(lp3); lp3.connect(swell); swell.connect(gain);
      nodes.push(lp3, swell);
      extras.push(lfo);
      nodes.push(lfoGain);
    } else if (name === 'wind') {
      var bp = ctx.createBiquadFilter();
      bp.type = 'bandpass'; bp.frequency.value = 520; bp.Q.value = 0.8;
      var lfo2 = ctx.createOscillator();
      lfo2.type = 'sine'; lfo2.frequency.value = 0.17;
      var lfoGain2 = ctx.createGain();
      lfoGain2.gain.value = 260;
      lfo2.connect(lfoGain2); lfoGain2.connect(bp.frequency);
      lfo2.start();
      src.connect(bp); bp.connect(gain);
      gain.gain.value = 0.5;
      nodes.push(bp, lfoGain2);
      extras.push(lfo2);
    } else {
      throw new Error('sonido desconocido');
    }
    gain.connect(sound.master);
    src.start(0);
    sound.current = { name: name, src: src, gain: gain, nodes: nodes, extras: extras };
    updateSoundUI();
  }
  document.querySelectorAll('[data-sound]').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var name = btn.dataset.sound;
      try {
        if (sound.current && sound.current.name === name) stopSound();
        else startSound(name);
      } catch (err) {
        stopSound();
        if (soundStatus) soundStatus.textContent = 'Audio no disponible';
      }
    });
  });
  var soundStop = $('sound-stop');
  if (soundStop) soundStop.addEventListener('click', function () { stopSound(); });
  var volume = $('sound-volume');
  var volumeLabel = $('sound-volume-label');
  if (volume) {
    volume.addEventListener('input', function () {
      var v = Math.max(0, Math.min(100, Number(volume.value) || 0));
      sound.volume = v / 100;
      if (volumeLabel) volumeLabel.textContent = v + ' %';
      if (sound.master) {
        try { sound.master.gain.value = sound.volume; } catch (e) {}
      }
    });
  }
  document.addEventListener('visibilitychange', function () {
    if (document.hidden) stopSound();
    else scheduleClock();
  });
  window.addEventListener('pagehide', stopSound);
  updateSoundUI();

  /* Hook de solo lectura para pruebas/automatización */
  window.__jupiterWidgets = {
    pomodoro: function () { return { mode: pomo.mode, remaining: Math.max(0, Math.ceil(pomo.remaining)), running: pomo.running, sessions: pomo.sessions }; },
    sound: function () { return { current: sound.current ? sound.current.name : null, volume: sound.volume, state: sound.ctx ? sound.ctx.state : 'none' }; }
  };
})();
"#;

/// Script del widget de clima (opt-in): solo se incluye en el HTML si `weather_enabled`.
const WEATHER_SCRIPT: &str = r#"
(function () {
  'use strict';
  var box = document.getElementById('weather-temp');
  if (!box) return;
  var placeEl = document.getElementById('weather-place');
  var descEl = document.getElementById('weather-desc');
  var metaEl = document.getElementById('weather-meta');
  var place = placeEl ? (placeEl.getAttribute('data-place') || '').trim() : '';
  function codeText(code) {
    if (code === 0) return 'Despejado';
    if (code === 1) return 'Mayormente despejado';
    if (code === 2) return 'Parcialmente nublado';
    if (code === 3) return 'Nublado';
    if (code === 45 || code === 48) return 'Niebla';
    if (code >= 51 && code <= 57) return 'Llovizna';
    if (code >= 61 && code <= 67) return 'Lluvia';
    if (code >= 71 && code <= 77) return 'Nieve';
    if (code >= 80 && code <= 82) return 'Chubascos';
    if (code >= 85 && code <= 86) return 'Chubascos de nieve';
    if (code >= 95) return 'Tormenta';
    return 'Tiempo actual';
  }
  function fail(msg) {
    if (descEl) descEl.textContent = msg;
    if (metaEl) metaEl.textContent = '';
  }
  if (!place) {
    if (placeEl) placeEl.textContent = 'Sin ciudad';
    fail('Configura tu ciudad en Ajustes');
    return;
  }
  if (navigator.onLine === false) {
    fail('Sin conexión');
    return;
  }
  var geo = 'https://geocoding-api.open-meteo.com/v1/search?name=' + encodeURIComponent(place) + '&count=1&language=es&format=json';
  fetch(geo).then(function (r) {
    if (!r.ok) throw new Error('geo');
    return r.json();
  }).then(function (g) {
    var hit = g && g.results && g.results[0];
    if (!hit) throw new Error('place');
    var name = hit.name + (hit.country ? ' · ' + hit.country : '');
    if (placeEl) placeEl.textContent = name;
    var url = 'https://api.open-meteo.com/v1/forecast?latitude=' + encodeURIComponent(hit.latitude) +
      '&longitude=' + encodeURIComponent(hit.longitude) +
      '&current=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1';
    return fetch(url);
  }).then(function (r) {
    if (!r.ok) throw new Error('forecast');
    return r.json();
  }).then(function (d) {
    var cur = d && d.current;
    if (!cur) throw new Error('data');
    box.textContent = Math.round(cur.temperature_2m) + '°';
    if (descEl) descEl.textContent = codeText(cur.weather_code);
    var daily = d.daily || {};
    var max = daily.temperature_2m_max && daily.temperature_2m_max[0];
    var min = daily.temperature_2m_min && daily.temperature_2m_min[0];
    if (metaEl && (max != null || min != null)) {
      metaEl.textContent = (max != null ? 'máx ' + Math.round(max) + '°' : '') +
        (min != null ? ' · mín ' + Math.round(min) + '°' : '');
    }
  }).catch(function () {
    fail('No se pudo cargar el clima');
  });
})();
"#;

const IC_RAIN: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7 15.5a4 4 0 0 1 .5-8 5.5 5.5 0 0 1 10.5 1.4A3.3 3.3 0 0 1 17.2 15.5H7z"/><path d="M8.5 18.5l-1 2M12 18.5l-1 2M15.5 18.5l-1 2"/></svg>"#;
const IC_BROWN: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><path d="M4 8h9M7 12h13M5 16h8M15 8h4"/></svg>"#;
const IC_OCEAN: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M3 9c2.5 0 2.5 2 5 2s2.5-2 5-2 2.5 2 5 2 2.5-2 3-2M3 14c2.5 0 2.5 2 5 2s2.5-2 5-2 2.5 2 5 2 2.5-2 3-2"/></svg>"#;
const IC_WIND: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M3 9h10a2.5 2.5 0 1 0-2.5-2.5M3 13h15a2.5 2.5 0 1 1-2.5 2.5M3 17h7"/></svg>"#;

fn escape_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

const PRIVATE_CSS: &str = r#"
.private-banner{max-width:1040px;margin:14px auto 0;padding:11px 16px;display:flex;gap:10px;align-items:center;flex-wrap:wrap;border-radius:14px;border:1px solid rgba(214,208,255,.34);background:rgba(124,108,255,.13);color:#e6e0ff;font-size:12.5px}
.private-banner strong{font-size:11px;letter-spacing:.12em;text-transform:uppercase;color:#fff}
.private-banner span{color:#cfc8ee}
"#;

/// Genera el HTML de la página de inicio (función pura a partir de la config y la marca).
pub fn render_page(cfg: &Config, brand_tag: &str) -> String {
    render_page_with_mode(cfg, brand_tag, false)
}

/// Igual que `render_page` pero con el aviso visible de **modo incógnito** cuando la pestaña
/// es privada.
pub fn render_page_with_mode(cfg: &Config, brand_tag: &str, incognito: bool) -> String {
    let search_url = cfg.search_url();
    let mut html = String::with_capacity(16_000 + if incognito { 700 } else { 0 });
    let css = if incognito {
        format!("{PAGE_CSS}{PRIVATE_CSS}")
    } else {
        PAGE_CSS.to_string()
    };
    html.push_str(&crate::page_theme::page_start_config(TITLE, &css, cfg));
    html.push_str(&format!(
        "<body data-theme=\"{}\" data-accent=\"{}\">",
        escape_attr(&cfg.page_theme),
        escape_attr(&cfg.accent)
    ));
    html.push_str("<div class=\"topbar\"><div class=\"brand\"><span class=\"orb brand-orb\"></span>Jupiter</div><span class=\"pill\">");
    html.push_str(&escape_attr(brand_tag));
    html.push_str("</span></div>");
    if incognito {
        html.push_str("<div class=\"private-banner\" role=\"status\"><strong>Modo incógnito</strong><span>Esta pestaña no guarda historial, cookies ni sesión al cerrarla. Las descargas sí se guardan en disco.</span></div>");
    }
    html.push_str("<main class=\"page\">");
    html.push_str("<section class=\"hero\"><div class=\"orb hero-orb\"></div><h1>Jupiter</h1>");
    html.push_str("<p class=\"subtitle\">Navegador en Rust · rápido y ligero</p>");
    html.push_str("<form class=\"search\" action=\"");
    html.push_str(&escape_attr(search_url));
    html.push_str("\" method=\"GET\">");
    html.push_str(crate::page_theme::search_icon());
    html.push_str("<input name=\"q\" autofocus autocomplete=\"off\" aria-label=\"Buscar en la web o escribir una dirección\" placeholder=\"Busca en la web o escribe una dirección\"></form></section>");

    html.push_str("<section class=\"cards\" aria-label=\"Accesos rápidos\">");
    for (cls, tile, name, host, url) in QUICK_LINKS {
        html.push_str(&format!(
            "<a class=\"{cls}\" href=\"{url}\"><span class=\"tile\">{tile}</span><span class=\"name\"><strong>{name}</strong><span>{host}</span></span></a>"
        ));
    }
    html.push_str("</section>");

    if cfg.weather_enabled {
        html.push_str("<section class=\"widgets with-weather\">");
    } else {
        html.push_str("<section class=\"widgets\">");
    }
    // Reloj
    html.push_str("<article class=\"widget clock-widget\" aria-label=\"Reloj\"><div class=\"widget-head\"><span class=\"widget-title\">Reloj</span><span class=\"widget-tag\">Hora local</span></div><button type=\"button\" class=\"clock-time\" id=\"clock-time\" title=\"Clic para mostrar segundos\">--:--</button><div class=\"clock-date\" id=\"clock-date\">Cargando fecha…</div></article>");
    // Pomodoro
    html.push_str("<article class=\"widget pomo-widget\" aria-label=\"Pomodoro\"><div class=\"widget-head\"><span class=\"widget-title\">Pomodoro</span><span class=\"widget-tag\" id=\"pomo-status\">Listo</span></div><div class=\"pomo-display\" id=\"pomo-time\" data-mode=\"focus\" data-remaining=\"1500\">25:00</div><div class=\"pomo-progress\"><span id=\"pomo-bar\"></span></div><div class=\"pomo-modes\" role=\"group\" aria-label=\"Modo Pomodoro\"><button type=\"button\" class=\"w-btn on\" data-pomo-mode=\"focus\">Enfoque 25</button><button type=\"button\" class=\"w-btn\" data-pomo-mode=\"short\">Descanso 5</button><button type=\"button\" class=\"w-btn\" data-pomo-mode=\"long\">Largo 15</button></div><div class=\"pomo-actions\"><button type=\"button\" class=\"w-btn primary\" id=\"pomo-start\">Iniciar</button><button type=\"button\" class=\"w-btn\" id=\"pomo-reset\">Reiniciar</button></div></article>");
    // Sonidos
    html.push_str("<article class=\"widget sound-widget\" aria-label=\"Sonidos ambientales\"><div class=\"widget-head\"><span class=\"widget-title\">Sonidos</span><span class=\"widget-tag\" id=\"sound-status\">Silencio</span></div><div class=\"sound-grid\">");
    for (id, label, icon) in [
        ("rain", "Lluvia", IC_RAIN),
        ("brown", "Ruido marrón", IC_BROWN),
        ("ocean", "Oleaje", IC_OCEAN),
        ("wind", "Viento", IC_WIND),
    ] {
        html.push_str(&format!(
            "<button type=\"button\" class=\"sound-btn\" data-sound=\"{id}\" aria-pressed=\"false\">{icon}<span>{label}</span></button>"
        ));
    }
    html.push_str("</div><label class=\"volume\"><span>Volumen</span><input id=\"sound-volume\" type=\"range\" min=\"0\" max=\"100\" value=\"55\" aria-label=\"Volumen de sonidos\"><span id=\"sound-volume-label\">55 %</span></label><button type=\"button\" class=\"w-btn\" id=\"sound-stop\">Detener</button></article>");
    if cfg.weather_enabled {
        let place = if cfg.weather_place.is_empty() {
            "Sin ciudad".to_string()
        } else {
            escape_attr(&cfg.weather_place)
        };
        html.push_str(&format!(
            "<article class=\"widget weather-widget\" aria-label=\"Clima\"><div class=\"widget-head\"><span class=\"widget-title\">Clima</span><span class=\"widget-tag\">Open-Meteo</span></div><div class=\"weather-temp\" id=\"weather-temp\">--°</div><div class=\"weather-desc\" id=\"weather-desc\">Cargando clima…</div><div class=\"weather-meta\" id=\"weather-meta\"></div><div class=\"widget-tag\" id=\"weather-place\" data-place=\"{}\">{}</div></article>",
            escape_attr(&cfg.weather_place),
            place
        ));
    }
    html.push_str("</section>");

    html.push_str("<footer class=\"start-foot\"><div class=\"bg-picker\" aria-label=\"Fondo de páginas internas\"><span class=\"bg-title\">Fondo</span>");
    for bg in crate::page_theme::BACKGROUNDS {
        let on = if cfg.page_theme == bg.id { " on" } else { "" };
        html.push_str(&format!(
            "<a class=\"bg-chip{on}\" href=\"{ACTION_PREFIX}bg={}\" data-bg=\"{}\"><span class=\"bg-dot {}\"></span>{}</a>",
            bg.id, bg.id, bg.id, bg.label
        ));
    }
    html.push_str("<a class=\"bg-settings\" href=\"https://jupiter.invalid/palette?action=settings\">Ajustes</a></div>");
    html.push_str("<div class=\"shortcuts\"><span><kbd>Ctrl</kbd>+<kbd>K</kbd> paleta</span><span><kbd>Ctrl</kbd>+<kbd>T</kbd> nueva pestaña</span><span><kbd>Ctrl</kbd>+<kbd>,</kbd> ajustes</span></div></footer>");

    html.push_str("</main><script>");
    html.push_str(SCRIPT);
    if cfg.weather_enabled {
        html.push_str(WEATHER_SCRIPT);
    }
    html.push_str("</script></body></html>");
    html
}

/// URL `data:` de la página de inicio con la configuración y la marca indicadas.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page(cfg, brand_tag))
}

/// URL `data:` de la página de inicio en modo normal o con el aviso de incógnito.
pub fn page_url_for_mode(cfg: &Config, brand_tag: &str, incognito: bool) -> String {
    if incognito {
        crate::html::data_url(&render_page_with_mode(cfg, brand_tag, true))
    } else {
        page_url(cfg, brand_tag)
    }
}

/// Aplica una query (`bg=ocean&...`) a la config. Devuelve si cambió el fondo.
pub fn apply_action_to(cfg: &mut Config, query: &str) -> bool {
    let mut changed = false;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        if key == "bg" {
            if let Some(theme) = config::normalize_page_theme(value) {
                if cfg.page_theme != theme {
                    cfg.page_theme = theme;
                    changed = true;
                }
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    const CEF_BRAND_TAG: &str = "RUST · CEF VIEWS";

    #[test]
    fn private_mode_adds_incognito_banner_only_when_requested() {
        let cfg = Config::default();
        let normal = render_page(&cfg, CEF_BRAND_TAG);
        assert!(!normal.contains("private-banner"));
        assert!(!normal.contains("Modo incógnito"));
        let private = render_page_with_mode(&cfg, CEF_BRAND_TAG, true);
        assert!(private.contains("class=\"private-banner\" role=\"status\""));
        assert!(private.contains("Modo incógnito"));
        assert!(private.contains("no guarda historial, cookies ni sesión"));
        assert!(private.contains("Las descargas sí se guardan en disco"));
        assert!(private.contains("private-banner{"));
        assert!(private.contains("RUST · CEF VIEWS"));
        assert!(!private.contains("https://example.com/"));
        let private_url = page_url_for_mode(&cfg, CEF_BRAND_TAG, true);
        assert!(private_url.starts_with("data:text/html"));
        assert_ne!(private_url, page_url_for_mode(&cfg, CEF_BRAND_TAG, false));
    }

    #[test]
    fn page_contains_widgets_quick_links_and_configured_search() {
        let mut cfg = Config::default();
        cfg.search_engine = "duckduckgo".to_string();
        let html = render_page(&cfg, CEF_BRAND_TAG);
        assert!(html.contains("<title>Nueva pestaña</title>"));
        assert!(html.contains("action=\"https://duckduckgo.com/?q=\""));
        assert!(html.contains("RUST · CEF VIEWS"));
        assert!(html.contains("https://github.com/"));
        assert!(html.contains("id=\"clock-time\""));
        assert!(html.contains("id=\"pomo-time\""));
        assert!(html.contains("data-pomo-mode=\"focus\""));
        assert!(html.contains("data-pomo-mode=\"short\""));
        assert!(html.contains("data-pomo-mode=\"long\""));
        assert!(html.contains("data-sound=\"rain\""));
        assert!(html.contains("data-sound=\"brown\""));
        assert!(html.contains("data-sound=\"ocean\""));
        assert!(html.contains("data-sound=\"wind\""));
        assert!(html.contains("id=\"sound-volume\""));
        assert!(html.contains("data-theme=\"aurora\""));
        assert!(html.contains("data-accent=\"violet\""));
        assert!(html.contains("jupiter.invalid/newtab?bg=ocean"));
        assert!(html.contains("jupiter.invalid/palette?action=settings"));
        assert!(html.contains("AudioContext") || html.contains("webkitAudioContext"));
        assert!(html.contains("__jupiterWidgets"));
        // Clima opt-in: desactivado por defecto no añade widget ni URLs de red.
        assert!(!html.contains("id=\"weather-temp\""));
        assert!(!html.contains("open-meteo.com"));
    }

    #[test]
    fn weather_widget_is_opt_in_and_escapes_place() {
        let mut cfg = Config::default();
        cfg.weather_enabled = true;
        cfg.weather_place = "San < José & \"Co\"".to_string();
        let html = render_page(&cfg, CEF_BRAND_TAG);
        assert!(html.contains("class=\"widgets with-weather\""));
        assert!(html.contains("id=\"weather-temp\""));
        assert!(html.contains("id=\"weather-place\""));
        assert!(html.contains("open-meteo.com"));
        assert!(html.contains("data-place=\"San &lt; José &amp; &quot;Co&quot;\""));
        assert!(html.contains(">San &lt; José &amp; &quot;Co&quot;</div>"));
        assert!(!html.contains("San < José"));

        cfg.weather_place = String::new();
        let empty = render_page(&cfg, CEF_BRAND_TAG);
        assert!(empty.contains("Sin ciudad"));
        assert!(empty.contains("Configura tu ciudad en Ajustes"));
    }

    #[test]
    fn page_reflects_theme_and_accent_and_marks_active_background() {
        let mut cfg = Config::default();
        cfg.page_theme = "ocean".to_string();
        cfg.accent = "emerald".to_string();
        let html = render_page(&cfg, CEF_BRAND_TAG);
        assert!(html.contains("data-theme=\"ocean\""));
        assert!(html.contains("data-accent=\"emerald\""));
        assert!(html.contains("--bg:#06111a"));
        assert!(html.contains("--accent:#23b58a"));
        assert!(html.contains("class=\"bg-chip on\" href=\"https://jupiter.invalid/newtab?bg=ocean\""));
        assert!(!html.contains("class=\"bg-chip on\" href=\"https://jupiter.invalid/newtab?bg=aurora\""));
    }

    #[test]
    fn background_action_updates_only_valid_values() {
        let mut cfg = Config::default();
        assert!(apply_action_to(&mut cfg, "bg=black"));
        assert_eq!(cfg.page_theme, "black");
        assert!(apply_action_to(&mut cfg, "bg=Atardecer"));
        assert_eq!(cfg.page_theme, "sunset");
        assert!(!apply_action_to(&mut cfg, "bg=neon"));
        assert!(!apply_action_to(&mut cfg, "bg=sunset"));
        assert_eq!(cfg.page_theme, "sunset");
    }

    #[test]
    fn configured_engines_render_and_encode_to_data_url() {
        let mut cfg = Config::default();
        cfg.search_engine = "bing".to_string();
        let html = render_page(&cfg, CEF_BRAND_TAG);
        assert!(html.contains("action=\"https://www.bing.com/search?q=\""));
        let url = crate::html::data_url(&html);
        assert!(url.starts_with("data:text/html;charset=utf-8,"));
        assert!(!url.contains(' '));
    }

    #[test]
    fn brand_tag_is_parameterizable_and_escaped() {
        let cfg = Config::default();
        let html = render_page(&cfg, "Servo");
        assert!(html.contains("<span class=\"pill\">Servo</span>"));
        assert!(!html.contains("RUST · CEF VIEWS"));
        let escaped = render_page(&cfg, "Servo & <tag>");
        assert!(escaped.contains("<span class=\"pill\">Servo &amp; &lt;tag&gt;</span>"));
        let url = page_url(&cfg, "Servo");
        assert!(url.starts_with("data:text/html;charset=utf-8,"));
        assert!(url.contains("Servo"));
    }
}
