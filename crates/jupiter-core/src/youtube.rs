//! Bloqueo de anuncios de YouTube por inyección temprana de JavaScript.
//!
//! EasyList/EasyPrivacy bloquean los anuncios por red, pero YouTube sirve los anuncios de vídeo
//! desde su propio dominio (misma URL `youtube.com`), así que el bloqueo de red no basta.
//! Este script se ejecuta al crearse el contexto V8 (antes de los scripts de la página) en el
//! marco principal de youtube.com / youtube-nocookie.com y:
//!   - elimina `adPlacements`, `playerAds`, `adSlots`, etc. de las respuestas del reproductor
//!     (`ytInitialPlayerResponse`, `ytInitialData`, `JSON.parse` y `fetch` a `/youtubei/v1/*`);
//!   - oculta los huecos de anuncios con CSS.

pub const YT_ADBLOCK_SCRIPT: &str = r#"
(() => {
  try {
    if (window.__jrsAdblock) return;
    window.__jrsAdblock = true;
    const AD_KEYS = new Set([
      'adPlacements', 'playerAds', 'adSlots', 'adBreakHeartbeatParams',
      'adParams', 'adBreakServiceParams', 'adPlacementConfig'
    ]);
    const prune = (v, depth) => {
      if (!v || typeof v !== 'object' || depth > 30) return v;
      if (Array.isArray(v)) {
        for (let i = 0; i < v.length; i++) prune(v[i], depth + 1);
        return v;
      }
      for (const k of Object.keys(v)) {
        if (AD_KEYS.has(k)) {
          try { delete v[k]; } catch (_) {}
        } else {
          prune(v[k], depth + 1);
        }
      }
      return v;
    };
    const maybePrune = (obj) => { try { return prune(obj, 0); } catch (_) { return obj; } };
    const needsPrune = (text) => typeof text === 'string' &&
      (text.includes('adPlacements') || text.includes('playerAds') || text.includes('adSlots'));

    // ytInitialPlayerResponse / ytInitialData los asigna YouTube en el HTML inicial.
    for (const prop of ['ytInitialPlayerResponse', 'ytInitialData']) {
      let val;
      try {
        Object.defineProperty(window, prop, {
          configurable: true,
          get() { return val; },
          set(v) { val = maybePrune(v); }
        });
      } catch (_) {}
    }

    // JSON.parse (respuestas que YouTube parsea en JS).
    const origParse = JSON.parse;
    JSON.parse = function (text, reviver) {
      const res = origParse.call(this, text, reviver);
      try { if (res && typeof res === 'object' && needsPrune(text)) maybePrune(res); } catch (_) {}
      return res;
    };

    // fetch a la API interna del reproductor (/youtubei/v1/player, /next, ...).
    const origFetch = window.fetch;
    if (origFetch) {
      window.fetch = async function (...args) {
        const res = await origFetch.apply(this, args);
        try {
          const url = typeof args[0] === 'string' ? args[0] : (args[0] && args[0].url) || '';
          const ct = res.headers.get('content-type') || '';
          if (url.includes('/youtubei/v1/') && ct.includes('json')) {
            const text = await res.clone().text();
            if (needsPrune(text)) {
              const data = JSON.parse(text);
              maybePrune(data);
              return new Response(JSON.stringify(data), {
                status: res.status,
                statusText: res.statusText,
                headers: { 'content-type': 'application/json' }
              });
            }
          }
        } catch (_) {}
        return res;
      };
    }

    // Ocultar contenedores de anuncios (banner, feed, overlays, companion).
    const css = '.video-ads.ytp-ad-module, #player-ads, ytd-ad-slot-renderer, ' +
      'ytd-in-feed-ad-layout-renderer, ytd-display-ad-renderer, ytd-banner-promo-renderer, ' +
      'ytd-statement-banner-renderer, ytd-companion-slot-renderer, ytd-action-companion-ad-renderer, ' +
      '.ytp-ad-overlay-container, .ytp-ad-image-overlay, .ytp-ad-message-container, ' +
      'ytd-merch-shelf-renderer { display: none !important; }';
    const addCss = () => {
      try {
        const s = document.createElement('style');
        s.textContent = css;
        (document.head || document.documentElement).appendChild(s);
      } catch (_) {}
    };
    if (document.documentElement) addCss();
    else document.addEventListener('DOMContentLoaded', addCss, { once: true });
  } catch (_) {}
})();
"#;
