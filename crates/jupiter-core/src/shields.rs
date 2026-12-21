//! Escudos: bloqueo de anuncios y rastreadores con `adblock` (adblock-rust).
//!
//! Núcleo compartido sin CEF/UI: arranca con una lista básica integrada y, en segundo
//! plano, descarga EasyList, EasyPrivacy y los filtros de uBlock Origin, y reemplaza el
//! motor cuando termina. El estado es compartido entre el hilo UI y los handlers de red
//! de CEF, pero el motor funciona igual en Servo/WebView2.
//!
//! Además del interruptor global (`shields_enabled`), lleva una allowlist por dominio
//! (`shields_allowlist` en `config.txt`) y contadores reales globales y por sitio,
//! desglosados por tipo de recurso bloqueado.

use adblock::Engine;
use adblock::lists::{FilterFormat, FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::resources::{MimeType, Resource, ResourceType};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BUNDLED_LIST: &str = include_str!("../resources/filters.txt");
const EASYLIST_URL: &str = "https://easylist.to/easylist/easylist.txt";
const EASYPRIVACY_URL: &str = "https://easylist.to/easylist/easyprivacy.txt";
const UBO_FILTERS_URL: &str = "https://ublockorigin.github.io/uAssets/filters/filters.txt";
const UBO_QUICK_FIXES_URL: &str = "https://ublockorigin.github.io/uAssets/filters/quick-fixes.txt";

/// Etiquetas de los tipos de recurso que contamos (mismo orden que `type_index`).
pub const TYPE_LABELS: [&str; 8] = [
    "Scripts",
    "Imágenes",
    "XHR/fetch",
    "Subframes",
    "Estilos",
    "Media",
    "Fuentes",
    "Otros",
];

/// Contadores de bloqueos desglosados por tipo de recurso.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockStats {
    pub by_type: [u64; 8],
}

impl BlockStats {
    pub fn total(&self) -> u64 {
        self.by_type.iter().sum()
    }

    pub fn record(&mut self, resource_type: &str) {
        self.by_type[type_index(resource_type)] += 1;
    }

    /// Solo los tipos con algún bloqueo, para pintar el desglose en la página de Escudos.
    pub fn breakdown(&self) -> Vec<(&'static str, u64)> {
        TYPE_LABELS
            .iter()
            .enumerate()
            .filter_map(|(i, label)| {
                let n = self.by_type[i];
                (n > 0).then_some((*label, n))
            })
            .collect()
    }
}

pub fn type_index(resource_type: &str) -> usize {
    match resource_type {
        "script" => 0,
        "image" | "favicon" => 1,
        "xhr" | "ping" => 2,
        "sub_frame" | "main_frame" | "object" | "plugin_resource" => 3,
        "stylesheet" => 4,
        "media" => 5,
        "font_resource" => 6,
        _ => 7,
    }
}

/// Host normalizado de una URL (sin esquema, ruta, puerto ni `www.`).
pub fn site_of(url: &str) -> String {
    crate::config::normalize_domain(url).unwrap_or_default()
}

pub struct Shields {
    inner: Mutex<Inner>,
    enabled: AtomicBool,
    allowlist: Mutex<Vec<String>>,
    cosmetic_enabled: AtomicBool,
    scriptlets_enabled: AtomicBool,
    cookie_notices_enabled: AtomicBool,
}

struct Inner {
    engine: Engine,
    engine_kind: &'static str,
    #[allow(dead_code)]
    lists_updated_at: Option<u64>,
    total: BlockStats,
    sites: HashMap<String, BlockStats>,
}

impl Shields {
    pub fn new(enabled: bool) -> Self {
        Self::with_engine(build_engine(BUNDLED_LIST), enabled)
    }

    fn with_engine(engine: Engine, enabled: bool) -> Self {
        Self {
            inner: Mutex::new(Inner {
                engine,
                engine_kind: "basic",
                lists_updated_at: None,
                total: BlockStats::default(),
                sites: HashMap::new(),
            }),
            enabled: AtomicBool::new(enabled),
            allowlist: Mutex::new(Vec::new()),
            cosmetic_enabled: AtomicBool::new(true),
            scriptlets_enabled: AtomicBool::new(true),
            cookie_notices_enabled: AtomicBool::new(true),
        }
    }

    /// Fija las opciones de filtros de página (se persisten en `config.txt`).
    pub fn set_page_filters(&self, cosmetic: bool, scriptlets: bool, cookie_notices: bool) {
        self.cosmetic_enabled.store(cosmetic, Ordering::Relaxed);
        self.scriptlets_enabled.store(scriptlets, Ordering::Relaxed);
        self.cookie_notices_enabled
            .store(cookie_notices, Ordering::Relaxed);
    }

    pub fn cosmetic_enabled(&self) -> bool {
        self.cosmetic_enabled.load(Ordering::Relaxed)
    }

    pub fn scriptlets_enabled(&self) -> bool {
        self.scriptlets_enabled.load(Ordering::Relaxed)
    }

    pub fn cookie_notices_enabled(&self) -> bool {
        self.cookie_notices_enabled.load(Ordering::Relaxed)
    }

    /// Script combinado (CSS cosmético + scriptlets + limpieza de avisos de cookies)
    /// que se inyecta en el documento de una URL si Escudos está activo para ese sitio.
    pub fn page_injection(&self, url: &str) -> Option<String> {
        if !(url.starts_with("http://") || url.starts_with("https://"))
            || !self.enabled_for_site(url)
        {
            return None;
        }
        let cosmetic = self.cosmetic_enabled();
        let scriptlets = self.scriptlets_enabled();
        let cookies = self.cookie_notices_enabled();
        if !cosmetic && !scriptlets && !cookies {
            return None;
        }
        let mut selectors: Vec<String> = Vec::new();
        let mut injected_script = String::new();
        let mut generic_scan = false;
        if cosmetic || scriptlets {
            if let Ok(inner) = self.inner.lock() {
                let resources = inner.engine.url_cosmetic_resources(url);
                if cosmetic {
                    selectors.extend(resources.hide_selectors.iter().cloned());
                    generic_scan = !resources.generichide;
                }
                if scriptlets {
                    injected_script = resources.injected_script;
                }
            }
        }
        if cookies {
            selectors.extend(COOKIE_NOTICE_SELECTORS.iter().map(|s| (*s).to_string()));
        }
        selectors.sort();
        selectors.dedup();
        let css = selectors
            .iter()
            .map(|s| format!("{s}{{display:none!important}}"))
            .collect::<Vec<_>>()
            .join("\n");
        Some(build_page_script(
            url,
            &css,
            &injected_script,
            cookies,
            generic_scan,
        ))
    }

    /// Selectores genéricos (clase/id) que aplican a los tokens vistos en el DOM de `url`.
    pub fn generic_hide_css(&self, url: &str, classes: &str, ids: &str) -> String {
        if !(url.starts_with("http://") || url.starts_with("https://"))
            || !self.enabled_for_site(url)
            || !self.cosmetic_enabled()
        {
            return String::new();
        }
        let classes: Vec<&str> = classes
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 128)
            .take(200)
            .collect();
        let ids: Vec<&str> = ids
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 128)
            .take(100)
            .collect();
        let Ok(inner) = self.inner.lock() else {
            return String::new();
        };
        let resources = inner.engine.url_cosmetic_resources(url);
        if resources.generichide {
            return String::new();
        }
        let mut selectors = inner.engine.hidden_class_id_selectors(
            classes.iter(),
            ids.iter(),
            &resources.exceptions,
        );
        selectors.sort();
        selectors.dedup();
        selectors
            .iter()
            .map(|s| format!("{s}{{display:none!important}}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    /// Fija el estado global (se persiste en `config.txt` como `shields_enabled`).
    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    /// Carga la allowlist desde la config (dominios normalizados y sin duplicados).
    pub fn set_allowlist(&self, domains: &[String]) {
        let mut list: Vec<String> = domains
            .iter()
            .filter_map(|d| crate::config::normalize_domain(d))
            .collect();
        list.sort();
        list.dedup();
        if let Ok(mut guard) = self.allowlist.lock() {
            *guard = list;
        }
    }

    pub fn allowlist(&self) -> Vec<String> {
        self.allowlist
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    /// ¿El dominio (o alguno de sus subdominios) está en la allowlist?
    pub fn is_allowlisted(&self, site: &str) -> bool {
        let Some(domain) = crate::config::normalize_domain(site) else {
            return false;
        };
        let Ok(guard) = self.allowlist.lock() else {
            return false;
        };
        guard
            .iter()
            .any(|entry| domain == *entry || domain.ends_with(&format!(".{entry}")))
    }

    /// Escudos activos para un sitio concreto (global activo y dominio no exento).
    pub fn enabled_for_site(&self, site: &str) -> bool {
        self.enabled() && !self.is_allowlisted(site)
    }

    pub fn total_blocked(&self) -> u64 {
        self.total_stats().total()
    }

    pub fn total_stats(&self) -> BlockStats {
        self.inner
            .lock()
            .map(|inner| inner.total.clone())
            .unwrap_or_default()
    }

    pub fn site_stats(&self, site: &str) -> BlockStats {
        let domain = site_of(site);
        if domain.is_empty() {
            return BlockStats::default();
        }
        self.inner
            .lock()
            .ok()
            .and_then(|inner| inner.sites.get(&domain).cloned())
            .unwrap_or_default()
    }

    pub fn reset_stats(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.total = BlockStats::default();
            inner.sites.clear();
        }
    }

    pub fn engine_kind(&self) -> &'static str {
        self.inner
            .lock()
            .map(|inner| inner.engine_kind)
            .unwrap_or("basic")
    }

    /// Devuelve `true` si la petición debe bloquearse y suma al contador global y del sitio.
    pub fn should_block(
        &self,
        url: &str,
        source_url: &str,
        resource_type: &str,
        method: &str,
    ) -> bool {
        if !self.enabled() {
            return false;
        }
        if url.is_empty() || !(url.starts_with("http://") || url.starts_with("https://")) {
            return false;
        }
        // No bloquear la navegación principal en el prototipo.
        if resource_type == "main_frame" {
            return false;
        }
        let site = site_of(source_url);
        if !site.is_empty() && self.is_allowlisted(&site) {
            return false;
        }
        let Ok(req) = Request::new(url, source_url, resource_type, method) else {
            return false;
        };
        let mut inner = self.inner.lock().unwrap();
        let result = inner.engine.check_network_request(&req);
        if result.should_block() {
            inner.total.record(resource_type);
            if !site.is_empty() {
                inner
                    .sites
                    .entry(site)
                    .or_default()
                    .record(resource_type);
            }
            true
        } else {
            false
        }
    }

    /// Descarga las listas (o reutiliza la copia en caché) y cambia el motor.
    pub fn start_lists_update(self: &Arc<Self>) {
        let this = self.clone();
        std::thread::spawn(move || {
            let dir = cache_dir();
            let _ = std::fs::create_dir_all(&dir);
            let file = dir.join("lists-v2.txt");

            let cached = std::fs::read_to_string(&file).ok().filter(|text| {
                std::fs::metadata(&file)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .map(|age| age < Duration::from_secs(7 * 24 * 3600) && text.len() > 50_000)
                    .unwrap_or(false)
            });

            let (text, updated_at) = match cached {
                Some(text) => {
                    let ts = std::fs::metadata(&file)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or_else(now_ms);
                    (text, ts)
                }
                None => match download_lists() {
                    Ok(text) if text.len() > 50_000 => {
                        let _ = std::fs::write(&file, &text);
                        (text, now_ms())
                    }
                    _ => return, // sin red: se queda la lista básica integrada
                },
            };

            let engine = build_engine(&text);
            let Ok(mut inner) = this.inner.lock() else {
                return;
            };
            inner.engine = engine;
            inner.engine_kind = "lists";
            inner.lists_updated_at = Some(updated_at);
        });
    }
}

/// Selectores CSS habituales de avisos/banners de cookies (CMP y temas típicos).
/// Se aplican con `display:none !important` y además un scriptlet los procesa en shadow DOM.
pub const COOKIE_NOTICE_SELECTORS: &[&str] = &[
    "#onetrust-banner-sdk",
    "#onetrust-consent-sdk",
    ".onetrust-pc-dark-filter",
    "#CybotCookiebotDialog",
    "#CybotCookiebotDialogBodyUnderlay",
    "#cookie-banner",
    ".cookie-banner",
    "#cookie-consent",
    ".cookie-consent",
    ".cookie-consent-banner",
    "#cookieConsent",
    "#cookie-notice",
    ".cookie-notice",
    "#cookiebar",
    ".cookie-bar",
    "#cookie-law-info-bar",
    ".cookie-law-info-bar",
    "#cmplz-cookiebanner-container",
    ".cmplz-cookiebanner",
    "#moove_gdpr_cookie_info_bar",
    ".moove_gdpr_cookie_info_bar",
    "#qc-cmp2-container",
    ".qc-cmp2-summary-info",
    "#didomi-host",
    ".didomi-popup-container",
    "#truste-consent-track",
    ".truste_overlay",
    "#gdpr-banner",
    ".gdpr-banner",
    "#consent-banner",
    ".consent-banner",
    "#cookiebanner",
    ".cookiebanner",
    "#wt-cli-cookie-bar",
    ".cli-modal-backdrop",
    "#cookiescript_injected",
    "#cookiescript_badge",
    "[id*=\"cookie-consent\"]",
    "[class*=\"cookie-consent\"]",
    "[id*=\"cookie-banner\"]",
    "[class*=\"cookie-banner\"]",
    "[id*=\"cookie-notice\"]",
    "[class*=\"cookie-notice\"]",
];

fn resource(name: &str, aliases: &[&str], js: &str) -> Resource {
    Resource {
        name: name.to_string(),
        aliases: aliases.iter().map(|s| (*s).to_string()).collect(),
        kind: ResourceType::Mime(MimeType::ApplicationJavascript),
        content: B64.encode(js),
        dependencies: Vec::new(),
        permission: Default::default(),
    }
}

/// Scriptlets propios (JS original, sin copiar código de uBO) con los nombres más usados por
/// las listas de filtros. Los que no estén en este catálogo se ignoran sin romper la página.
fn scriptlet_resources() -> Vec<Resource> {
    let set_js = r#"function jupSet(chain, value) {
  try {
    function parse(v) {
      if (v === 'true') return true;
      if (v === 'false') return false;
      if (v === 'null') return null;
      if (v === 'undefined') return undefined;
      if (v === 'noopFunc') return function() {};
      if (v === 'noopPromiseResolve') return function() { return Promise.resolve(); };
      if (v === 'noopPromiseReject') return function() { return Promise.reject(); };
      if (v === 'emptyArr') return [];
      if (v === 'emptyObj') return {};
      if (v === 'noopStr') return '';
      if (v.length >= 2 && ((v[0] === '"' && v[v.length - 1] === '"') || (v[0] === "'" && v[v.length - 1] === "'"))) return v.slice(1, -1);
      if (/^-?\d+(\.\d+)?$/.test(v)) return Number(v);
      return v;
    }
    chain = String(chain).replace(/^window\./, '');
    var parts = chain.split('.');
    var obj = window;
    for (var i = 0; i < parts.length - 1; i++) {
      if (obj[parts[i]] === undefined || obj[parts[i]] === null) obj[parts[i]] = {};
      obj = obj[parts[i]];
    }
    var prop = parts[parts.length - 1];
    var val = parse(String(value));
    try { Object.defineProperty(obj, prop, { get: function() { return val; }, set: function() {}, configurable: true }); }
    catch (e) { try { obj[prop] = val; } catch (e2) {} }
  } catch (e) {}
}"#;
    let nowoif_js = r#"function nowoif(pattern) {
  try {
    var orig = window.open;
    window.open = function(url) {
      try { if (!pattern || String(url).indexOf(pattern) !== -1) return null; } catch (e) {}
      return orig.apply(window, arguments);
    };
  } catch (e) {}
}"#;
    let nowebrtc_js = r#"function nowebrtc() {
  try {
    window.RTCPeerConnection = undefined;
    window.webkitRTCPeerConnection = undefined;
    window.RTCDataChannel = undefined;
  } catch (e) {}
}"#;
    let noeval_js = r#"function noeval() {
  try { window.eval = function() { return undefined; }; } catch (e) {}
}"#;
    let ra_js = r#"function removeAttr(attr, selector, times) {
  var limit = times ? parseInt(times, 10) : 0;
  function clean() {
    try {
      var nodes = (selector && selector !== '*') ? document.querySelectorAll(selector) : document.querySelectorAll('[' + attr + ']');
      for (var i = 0; i < nodes.length; i++) {
        if (nodes[i].hasAttribute && nodes[i].hasAttribute(attr)) {
          nodes[i].removeAttribute(attr);
          if (limit > 0 && --limit === 0) break;
        }
      }
    } catch (e) {}
  }
  clean();
  try { new MutationObserver(clean).observe(document.documentElement, { childList: true, subtree: true, attributes: true, attributeFilter: [attr] }); } catch (e) {}
}"#;
    let rc_js = r#"function removeClass(classes, selector, times) {
  var tokens = String(classes || '').split(/\s+/).filter(Boolean);
  var limit = times ? parseInt(times, 10) : 0;
  function clean() {
    try {
      var nodes = (selector && selector !== '*') ? document.querySelectorAll(selector) : document.querySelectorAll('[class]');
      for (var i = 0; i < nodes.length; i++) {
        for (var j = 0; j < tokens.length; j++) {
          if (nodes[i].classList && nodes[i].classList.contains(tokens[j])) {
            nodes[i].classList.remove(tokens[j]);
            if (limit > 0 && --limit === 0) return;
          }
        }
      }
    } catch (e) {}
  }
  clean();
  try { new MutationObserver(clean).observe(document.documentElement, { childList: true, subtree: true, attributes: true, attributeFilter: ['class'] }); } catch (e) {}
}"#;
    let cookie_remover_js = r#"function cookieRemover(pattern) {
  try {
    var re = new RegExp(pattern);
    var parts = document.cookie.split(';');
    for (var i = 0; i < parts.length; i++) {
      var name = parts[i].split('=')[0].trim();
      if (name && re.test(name)) {
        document.cookie = name + '=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/';
        document.cookie = name + '=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/; domain=' + location.hostname;
      }
    }
  } catch (e) {}
}"#;
    let no_xhr_js = r#"function noXhrIf(pattern) {
  try {
    var re = new RegExp(pattern);
    var origOpen = XMLHttpRequest.prototype.open;
    var origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.open = function(method, url) {
      if (re.test(String(url))) { this.__jupBlocked = true; return origOpen.call(this, method, 'about:blank', true); }
      return origOpen.apply(this, arguments);
    };
    XMLHttpRequest.prototype.send = function() {
      if (this.__jupBlocked) return;
      return origSend.apply(this, arguments);
    };
  } catch (e) {}
}"#;
    let no_fetch_js = r#"function noFetchIf(pattern) {
  try {
    var re = new RegExp(pattern);
    var orig = window.fetch;
    window.fetch = function(input, init) {
      var url = typeof input === 'string' ? input : (input && input.url) || '';
      if (re.test(url)) return Promise.resolve(new Response('', { status: 200 }));
      return orig.apply(window, arguments);
    };
  } catch (e) {}
}"#;
    let set_local_storage_js = r#"function setLocalStorageItem(key, value) {
  try {
    var v = String(value);
    if (v === '$remove$' || v === 'remove') localStorage.removeItem(key);
    else localStorage.setItem(key, v);
  } catch (e) {}
}"#;
    let aopr_js = r#"function abortOnPropertyRead(chain) {
  try {
    chain = String(chain).replace(/^window\./, '');
    var parts = chain.split('.');
    var obj = window;
    for (var i = 0; i < parts.length - 1; i++) {
      if (!obj[parts[i]]) obj[parts[i]] = {};
      obj = obj[parts[i]];
    }
    Object.defineProperty(obj, parts[parts.length - 1], {
      get: function() { throw new ReferenceError('aborted'); },
      configurable: true
    });
  } catch (e) {}
}"#;
    let aopw_js = r#"function abortOnPropertyWrite(chain) {
  try {
    chain = String(chain).replace(/^window\./, '');
    var parts = chain.split('.');
    var obj = window;
    for (var i = 0; i < parts.length - 1; i++) {
      if (!obj[parts[i]]) obj[parts[i]] = {};
      obj = obj[parts[i]];
    }
    Object.defineProperty(obj, parts[parts.length - 1], {
      set: function() { throw new ReferenceError('aborted'); },
      get: function() { return undefined; },
      configurable: true
    });
  } catch (e) {}
}"#;
    vec![
        resource("set.js", &["set-constant.js"], set_js),
        resource("nowoif.js", &["window.open-defuser.js"], nowoif_js),
        resource("nowebrtc.js", &[], nowebrtc_js),
        resource("noeval.js", &[], noeval_js),
        resource("ra.js", &["remove-attr.js"], ra_js),
        resource("rc.js", &["remove-class.js"], rc_js),
        resource("cookie-remover.js", &[], cookie_remover_js),
        resource("no-xhr-if.js", &[], no_xhr_js),
        resource("no-fetch-if.js", &[], no_fetch_js),
        resource(
            "set-local-storage-item.js",
            &["set-local-storage.js"],
            set_local_storage_js,
        ),
        resource("aopr.js", &["abort-on-property-read.js"], aopr_js),
        resource("aopw.js", &["abort-on-property-write.js"], aopw_js),
    ]
}

fn js_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// JS autocontenido que aplica un CSS en un `<style id="...">` (reutilizado por el canal
/// de selectores genéricos clase/id).
pub fn build_apply_css_js(id: &str, css: &str) -> String {
    format!(
        "(function(){{try{{var d=document;var e=d.getElementById({id});if(!e){{e=d.createElement('style');e.id={id};(d.head||d.documentElement).appendChild(e);}}e.textContent={css};}}catch(e){{}}}})();",
        id = js_string(id),
        css = js_string(css)
    )
}

fn build_page_script(
    url: &str,
    css: &str,
    injected_script: &str,
    cookies: bool,
    generic_scan: bool,
) -> String {
    let mut js = String::new();
    js.push_str("(function(){\n");
    js.push_str("var U=");
    js.push_str(&js_string(url));
    js.push_str(";\nif(window.__jupShieldsUrl===U)return;window.__jupShieldsUrl=U;\n");
    js.push_str("var CSS=");
    js.push_str(&js_string(css));
    js.push_str(";\nfunction addStyle(id,text){try{if(!text)return;var d=document;var e=d.getElementById(id);if(!e){e=d.createElement('style');e.id=id;(d.head||d.documentElement).appendChild(e);}if(e.textContent!==text)e.textContent=text;}catch(e){}}\n");
    js.push_str("function ensureCss(){try{if(document.head||document.documentElement)addStyle('jup-shields-cosmetic',CSS);}catch(e){}}\n");
    js.push_str("ensureCss();document.addEventListener('DOMContentLoaded',ensureCss);var tries=0;var t=setInterval(function(){ensureCss();if(++tries>100||document.readyState==='complete')clearInterval(t);},20);\n");
    if !injected_script.is_empty() {
        js.push_str("try{\n");
        js.push_str(injected_script);
        js.push_str("\n}catch(e){}\n");
    }
    if cookies {
        let selector_list = COOKIE_NOTICE_SELECTORS.join(",");
        js.push_str("try{\n");
        js.push_str("var jupSel=");
        js.push_str(&js_string(&selector_list));
        js.push_str(";\n");
        js.push_str(
            r#"function jupSweep(root){try{var nodes=root.querySelectorAll(jupSel);for(var i=0;i<nodes.length;i++){var el=nodes[i];if(!el||el.__jupCookieHidden)continue;el.__jupCookieHidden=1;el.style.setProperty('display','none','important');el.setAttribute('data-jupiter-cookie','hidden');}var all=root.querySelectorAll('*');for(var j=0;j<all.length;j++){if(all[j].shadowRoot)jupSweep(all[j].shadowRoot);}}catch(e){}}
function jupCookieSchedule(){try{jupSweep(document);window.__jupiterCookieCleanup=(window.__jupiterCookieCleanup||0)+1;}catch(e){}}
jupCookieSchedule();if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',jupCookieSchedule);try{if(document.documentElement)new MutationObserver(function(){clearTimeout(window.__jupCookieTimer);window.__jupCookieTimer=setTimeout(jupCookieSchedule,250);}).observe(document.documentElement,{childList:true,subtree:true});}catch(e){}
"#,
        );
        js.push_str("}catch(e){}\n");
    }
    if generic_scan {
        js.push_str(
            r#"try{
if(!window.__jupCosmeticScan){window.__jupCosmeticScan=1;var sentC='',sentI='',timer=0;
function jupScan(){try{var cs={},ids={};var all=document.querySelectorAll('[class],[id]');var limit=Math.min(all.length,1500);for(var i=0;i<limit;i++){var el=all[i];if(el.id)ids[el.id]=1;if(el.classList){for(var j=0;j<el.classList.length&&j<8;j++)cs[el.classList[j]]=1;}}var c=Object.keys(cs).slice(0,200).join(',');var d=Object.keys(ids).slice(0,100).join(',');if(c!==sentC||d!==sentI){sentC=c;sentI=d;try{console.log('__JUPITER_COSMETIC__:'+c+'|'+d);}catch(e){}}}catch(e){}}
function jupSched(){clearTimeout(timer);timer=setTimeout(jupScan,150);}
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',jupSched);else jupSched();
try{new MutationObserver(jupSched).observe(document.documentElement,{childList:true,subtree:true,attributes:true,attributeFilter:['class','id']});}catch(e){}}
}catch(e){}
"#,
        );
    }
    js.push_str("})();");
    js
}

fn engine_from_set(set: FilterSet) -> Engine {
    let mut engine = Engine::new_with_filter_set(set);
    engine.use_resources(scriptlet_resources());
    engine
}

fn build_engine(list: &str) -> Engine {
    let mut set = FilterSet::new(false);
    set.add_filter_list(
        list.to_string(),
        ParseOptions {
            format: FilterFormat::Standard,
            ..Default::default()
        },
    );
    engine_from_set(set)
}

fn download_list(url: &str) -> Result<String, String> {
    let mut res = ureq::get(url)
        .header("User-Agent", "JupiterRust/0.1 (prototipo)")
        .call()
        .map_err(|e| e.to_string())?;
    res.body_mut().read_to_string().map_err(|e| e.to_string())
}

/// EasyList (anuncios) + EasyPrivacy (rastreadores) + filtros de uBlock Origin
/// (red, cosméticos y arreglos rápidos), como hace Jupiter con sus Escudos.
fn download_lists() -> Result<String, String> {
    let ads = download_list(EASYLIST_URL)?;
    let privacy = download_list(EASYPRIVACY_URL).unwrap_or_default();
    let ubo = download_list(UBO_FILTERS_URL).unwrap_or_default();
    let quick = download_list(UBO_QUICK_FIXES_URL).unwrap_or_default();
    Ok(format!("{ads}\n{privacy}\n{ubo}\n{quick}"))
}

fn cache_dir() -> std::path::PathBuf {
    crate::config::data_dir()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_and_allowlist_match_subdomains() {
        assert_eq!(
            site_of("https://www.YouTube.com:443/watch?v=1"),
            "youtube.com"
        );
        assert_eq!(site_of("not a url"), "");
        let shields = Shields::new(true);
        shields.set_allowlist(&[
            "https://www.Ejemplo.com/ruta".to_string(),
            "ejeMPlo.com".to_string(),
            "mal dominio".to_string(),
        ]);
        assert_eq!(shields.allowlist(), vec!["ejemplo.com"]);
        assert!(shields.is_allowlisted("ejemplo.com"));
        assert!(shields.is_allowlisted("sub.ejemplo.com"));
        assert!(!shields.is_allowlisted("noejemplo.com"));
        assert!(!shields.enabled_for_site("www.ejemplo.com"));
        assert!(shields.enabled_for_site("example.org"));
    }

    #[test]
    fn blocks_and_counts_per_site_and_type() {
        let shields = Shields::new(true);
        assert!(shields.should_block(
            "https://doubleclick.net/ad.js",
            "https://www.example.com/",
            "script",
            "GET"
        ));
        assert!(shields.should_block(
            "https://doubleclick.net/pixel.png",
            "https://example.com/",
            "image",
            "GET"
        ));
        assert_eq!(shields.total_blocked(), 2);
        let total = shields.total_stats();
        assert_eq!(total.by_type[0], 1);
        assert_eq!(total.by_type[1], 1);
        assert_eq!(shields.site_stats("www.example.com").total(), 2);
        assert_eq!(shields.site_stats("https://example.com/").by_type[1], 1);

        shields.set_allowlist(&["example.com".to_string()]);
        assert!(!shields.enabled_for_site("www.example.com"));
        assert!(!shields.should_block(
            "https://doubleclick.net/ad.js",
            "https://example.com/",
            "script",
            "GET"
        ));
        assert_eq!(shields.total_blocked(), 2);

        shields.set_enabled(false);
        assert!(!shields.enabled_for_site("other.org"));
        shields.set_enabled(true);
        shields.reset_stats();
        assert_eq!(shields.total_blocked(), 0);
        assert_eq!(shields.site_stats("example.com").total(), 0);
    }

    #[test]
    fn page_injection_includes_cookie_notices_and_respects_toggles() {
        let shields = Shields::new(true);
        let js = shields.page_injection("https://example.com/").expect("inyección");
        assert!(js.contains("jup-shields-cosmetic"));
        assert!(js.contains("#cookie-banner"));
        assert!(js.contains("__jupiterCookieCleanup"));

        shields.set_page_filters(false, false, false);
        assert!(shields.page_injection("https://example.com/").is_none());
        shields.set_page_filters(true, true, true);
        shields.set_allowlist(&["example.com".to_string()]);
        assert!(shields.page_injection("https://www.example.com/").is_none());
        assert!(shields.page_injection("data:text/html,hola").is_none());
    }

    #[test]
    fn cosmetic_and_scriptlet_resources_apply_for_domain() {
        let mut set = FilterSet::new(false);
        set.add_filter_list(
            "example.com##.ad-banner\nexample.com##+js(set, jupTestFlag, true)\n##.ad-slot\n"
                .to_string(),
            ParseOptions::default(),
        );
        let shields = Shields::with_engine(engine_from_set(set), true);
        let js = shields
            .page_injection("https://example.com/nota")
            .expect("inyección");
        assert!(js.contains(".ad-banner{display:none!important}"));
        assert!(js.contains("jupTestFlag"));
        let css = shields.generic_hide_css("https://example.com/", "ad-slot,other", "");
        assert!(css.contains(".ad-slot{display:none!important}"));
        assert!(shields
            .generic_hide_css("https://example.com/", "", "")
            .is_empty());

        shields.set_page_filters(true, false, false);
        let js = shields
            .page_injection("https://example.com/nota")
            .expect("inyección");
        assert!(js.contains(".ad-banner{display:none!important}"));
        assert!(!js.contains("jupTestFlag"));
        shields.set_page_filters(true, true, false);
        let js = shields
            .page_injection("https://example.com/nota")
            .expect("inyección");
        assert!(!js.contains("__jupiterCookieCleanup"));
    }
}
