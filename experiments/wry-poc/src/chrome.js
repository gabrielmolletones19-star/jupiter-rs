// Lógica de la barra (chrome.html). Se inyecta con `with_initialization_script`
// porque en Windows los <script> inline de una página cargada con `with_html`
// (WebView2 NavigateToString) no se ejecutan; los scripts de inicialización sí.
(function () {
  let ready = false;
  let lastArgs = null;
  let urlInput = null;
  let tabsEl = null;
  let statusEl = null;

  function ipc(msg) {
    window.ipc.postMessage(msg);
  }

  function apply(args) {
    const [url, title, active, titles] = args;
    document.title = title || "Jupiter Wry PoC";
    if (urlInput && document.activeElement !== urlInput) urlInput.value = url || "";
    const tabs = Array.isArray(titles) ? titles : [];
    while (tabsEl.children.length < tabs.length) {
      const i = tabsEl.children.length;
      const el = document.createElement("div");
      el.className = "tab";
      el.id = "tab" + i;
      el.addEventListener("click", () => ipc("tab|" + i));
      tabsEl.appendChild(el);
    }
    while (tabsEl.children.length > tabs.length) {
      tabsEl.removeChild(tabsEl.lastChild);
    }
    for (let i = 0; i < tabs.length; i++) {
      const el = tabsEl.children[i];
      el.classList.toggle("active", i === active);
      const label = tabs[i] || ("Pestaña " + (i + 1));
      el.textContent = label;
      el.title = label + " (Ctrl+" + (i + 1) + ")";
    }
  }

  // Llamada desde Rust con evaluate_script: window.setChrome(url, title, active, [titles])
  window.setChrome = function (...args) {
    lastArgs = args;
    if (ready) apply(args);
  };

  window.setStatus = function (txt) {
    if (!statusEl) return;
    statusEl.textContent = txt;
    statusEl.title = txt;
  };

  function boot() {
    const $ = (id) => document.getElementById(id);
    urlInput = $("url");
    tabsEl = $("tabs");
    statusEl = $("status");
    if (!urlInput || !tabsEl) return;

    $("back").addEventListener("click", () => ipc("back"));
    $("fwd").addEventListener("click", () => ipc("forward"));
    $("reload").addEventListener("click", () => ipc("reload"));
    $("devtools").addEventListener("click", () => ipc("devtools"));

    urlInput.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        const v = urlInput.value.trim();
        if (v) ipc("navigate|" + v);
        urlInput.blur();
        ipc("focus-content");
      } else if (e.key === "Escape") {
        e.preventDefault();
        urlInput.blur();
        ipc("focus-content");
      }
    });

    window.addEventListener("keydown", (e) => {
      if (e.key === "F6" || (e.ctrlKey && e.key.toLowerCase() === "l")) {
        e.preventDefault();
        urlInput.focus();
        urlInput.select();
      } else if (e.key === "F5") {
        e.preventDefault();
        ipc("reload");
      } else if (e.key === "F12") {
        e.preventDefault();
        ipc("devtools");
      } else if (e.ctrlKey && e.key === "Tab") {
        e.preventDefault();
        ipc("cycle-tab");
      } else if (e.ctrlKey && e.key >= "1" && e.key <= "9") {
        e.preventDefault();
        ipc("tab|" + (parseInt(e.key, 10) - 1));
      }
    });

    ready = true;
    if (lastArgs) apply(lastArgs);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", boot, { once: true });
  } else {
    boot();
  }
})();
