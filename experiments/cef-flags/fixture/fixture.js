/* Fixture JS/DOM para experiments/cef-flags.
 * Cada página/iframe calcula un valor determinista con JS, hace fetch a /api/ping,
 * y los iframes cross-site avisan al padre mediante postMessage.
 */
(function () {
  var cfg = window.__jupFixture || {};
  var calc = cfg.label + ':' + (cfg.seed * 7 + 3) + ':' + location.hostname + ':' + location.port;
  var calcEl = document.getElementById('calc');
  if (calcEl) calcEl.textContent = calc;
  window.__jupFixtureCalc = calc;

  var state = {
    kind: cfg.kind,
    name: cfg.name,
    from: cfg.from || null,
    label: cfg.label,
    origin: location.origin,
    hostname: location.hostname,
    port: location.port,
    title: document.title,
    calc: calc,
    timeOrigin: performance.timeOrigin,
    inlineRan: window.__inlineRan || 0,
    fetch: null,
    crossFetch: null,
    frames: [],
    framesRequested: cfg.expectedFrames || 0,
    domOk: false
  };
  window.__jupFixtureState = state;

  function doFetch(url) {
    if (!url) return Promise.resolve('none');
    return fetch(url, { cache: 'no-store' })
      .then(function (r) { return r.json(); })
      .then(function (j) { return (j && j.ok) ? ('ok:' + j.client) : ('bad:' + JSON.stringify(j)); })
      .catch(function (e) { return 'err:' + e; });
  }

  var fetchP = doFetch(cfg.fetchUrl);
  var crossP = doFetch(cfg.crossUrl);

  function updateDom() {
    var f = document.getElementById('fetch');
    if (f) f.textContent = String(state.fetch) + ' / ' + String(state.crossFetch);
    var n = document.getElementById('iframes');
    if (n) n.textContent = String(state.frames.length) + '/' + String(state.framesRequested);
    state.domOk = !!(calcEl && calcEl.textContent === calc &&
      (cfg.kind === 'frame' || document.querySelectorAll('iframe').length === cfg.expectedFrames));
  }

  if (cfg.kind === 'page') {
    window.addEventListener('message', function (ev) {
      var d = ev.data || {};
      if (!d.__jupFixtureFrame) return;
      // Guardar también el origin real del mensaje (debe coincidir con el declarado).
      if (!state.frames.some(function (x) { return x.from === d.from && x.name === d.name; })) {
        state.frames.push({
          from: d.from,
          name: d.name,
          origin: d.origin,
          messageOrigin: ev.origin,
          title: d.title,
          calc: d.calc,
          fetch: d.fetch
        });
      }
      updateDom();
    });

    window.__jupFixtureReady = function () {
      return Promise.all([fetchP, crossP]).then(function (vals) {
        state.fetch = vals[0];
        state.crossFetch = vals[1];
        updateDom();
        return new Promise(function (resolve, reject) {
          var t0 = Date.now();
          (function check() {
            if (state.frames.length >= (cfg.expectedFrames || 0)) {
              updateDom();
              state.ready = true;
              resolve(state);
            } else if (Date.now() - t0 > 9000) {
              state.ready = false;
              state.error = 'timeout iframes: ' + state.frames.length + '/' + (cfg.expectedFrames || 0);
              reject(new Error(state.error));
            } else {
              setTimeout(check, 50);
            }
          })();
        });
      });
    };
  } else {
    Promise.all([fetchP, crossP]).then(function (vals) {
      state.fetch = vals[0];
      state.crossFetch = vals[1];
      updateDom();
      state.ready = true;
      try {
        parent.postMessage({
          __jupFixtureFrame: true,
          from: cfg.from,
          name: cfg.name,
          origin: state.origin,
          title: state.title,
          calc: state.calc,
          fetch: state.fetch
        }, '*');
      } catch (e) {
        state.postError = String(e);
      }
    });
    window.__jupFixtureReady = function () {
      return Promise.all([fetchP, crossP]).then(function (vals) {
        state.fetch = vals[0];
        state.crossFetch = vals[1];
        updateDom();
        return state;
      });
    };
  }
})();
