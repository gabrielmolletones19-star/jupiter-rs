//! Shell experimental S2c (Jupiter Rust, hito S2) sobre Servo 0.9.0 embebido.
//!
//! Sobre S2b (núcleo ampliado `jupiter-core`, páginas internas `jupiter://`,
//! config/historial/marcadores/sesión persistentes, shim `jupiter.invalid`):
//! - **Memory Saver / `page_state` real**: captura con `page_state::snapshot_script`,
//!   valida con `sanitize_snapshot`, suelta la `WebView` de pestañas inactivas
//!   (Servo la cierra al soltar el último handle) y la recrea al activarlas
//!   aplicando `page_state::restore_script` tras `LoadStatus::Complete`;
//!   conserva URL/título, índice activo, historial global y metadatos de
//!   navegación por pestaña. Respeta `memory_saver`, `sleep_after_secs`,
//!   `sleep_never`, `min_free_mb` y `--sleep-after-secs`/`--no-sleep`.
//! - **Escudos reales**: bloqueo de red en `WebViewDelegate::load_web_resource`
//!   con `Shields::should_block` + `WebResourceLoad::intercept(...).cancel()`,
//!   contadores reales, allowlist por sitio, inyección de cosméticos/aviso de
//!   cookies/scriptlets con `Shields::page_injection` al `HeadParsed` (y
//!   `YT_ADBLOCK_SCRIPT` en YouTube, también vía `UserContentManager`).
//! - Acciones de paleta `activate`/`newtab` por puente de consola; se mantiene
//!   el resto de S1/S2a/S2b (`--multiprocess`, `--restore-session`, cierre limpio).
//! - Descargas nativas: Servo 0.9.0 no expone callback/API pública de descargas
//!   (documentado en `REPORT-S2C.md`); la página `jupiter://downloads` sigue
//!   renderizando `jupiter_core::downloads`.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::env;
use std::error::Error;
use std::future::{Future, ready};
use std::io::Write;
use std::path::PathBuf;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use euclid::Scale;
use http::header::{CONTENT_TYPE, HeaderValue};
use jupiter_core::{
    bookmarks, config as core_config, downloads, games, history, html as core_html, memory,
    newtab, page_state, page_theme, palette, passwords, profiles, settings, shields, shields_page,
    update, youtube,
};
use servo::protocol_handler::{
    DoneChannel, FetchContext, HttpStatus, NetworkError, ProtocolHandler, ProtocolRegistry,
    Request, ResourceFetchTiming, Response, ResponseBody,
};
use servo::{
    Code, ConsoleLogLevel, CreateNewWebViewRequest, DevicePoint, EventLoopWaker, ImeEvent,
    InputEvent, JSValue, JavaScriptEvaluationError, Key, KeyState, KeyboardEvent, LoadStatus,
    Location, Modifiers, MouseButton as ServoMouseButton, MouseButtonAction, MouseButtonEvent,
    MouseMoveEvent, NamedKey as ServoNamedKey, Opts, Preferences, RenderingContext, Servo,
    ServoBuilder, UserContentManager, UserScript, WebResourceLoad, WebResourceResponse, WebView,
    WebViewBuilder, WebViewDelegate, WheelDelta, WheelEvent, WheelMode, WindowRenderingContext,
};
use url::Url;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{
    ElementState, KeyEvent as WinitKeyEvent, MouseButton as WinitMouseButton, MouseScrollDelta,
    WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{
    Key as WinitKey, KeyCode, ModifiersState, NamedKey as WinitNamedKey, PhysicalKey,
};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowId};

const BRAND_TAG: &str = "RUST · SERVO";

fn emit(line: impl AsRef<str>) {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = writeln!(lock, "{}", line.as_ref());
    let _ = lock.flush();
}

fn abbrev_url(url: &Url) -> String {
    let raw = url.as_str();
    if raw.len() > 140 {
        let prefix: String = raw.chars().take(120).collect();
        format!("{prefix}...len={}", raw.len())
    } else {
        raw.to_owned()
    }
}

fn abbrev_url_str(raw: &str) -> String {
    if raw.len() > 140 {
        let prefix: String = raw.chars().take(120).collect();
        format!("{prefix}...len={}", raw.len())
    } else {
        raw.to_owned()
    }
}

/// Descripción de `Destination` que espera `jupiter_core::shields::should_block`.
fn destination_resource_type(destination: &str) -> &'static str {
    match destination {
        "document" => "main_frame",
        "script" => "script",
        "image" => "image",
        "style" => "stylesheet",
        "frame" | "iframe" => "sub_frame",
        "audio" | "video" | "track" => "media",
        "font" => "font_resource",
        "object" | "embed" => "object",
        "json" | "report" | "webidentity" | "worker" | "sharedworker" | "serviceworker"
        | "xslt" => "xhr",
        _ => "other",
    }
}

fn is_youtube_url(raw: &str) -> bool {
    Url::parse(raw)
        .ok()
        .and_then(|url| url.host_str().map(|host| host.to_ascii_lowercase()))
        .is_some_and(|host| {
            host == "youtube.com"
                || host.ends_with(".youtube.com")
                || host == "youtube-nocookie.com"
                || host.ends_with(".youtube-nocookie.com")
        })
}

/// Script de usuario temprano (`UserContentManager`): ejecuta `YT_ADBLOCK_SCRIPT`
/// solo en dominios de YouTube. Servo lo inyecta como tarea diferida al enlazar
/// `<head>` al árbol (antes de `Complete`; no hay garantía absoluta frente a
/// scripts inline del parser, por eso además se evalúa en `HeadParsed`).
fn youtube_user_script() -> String {
    format!(
        "(function(){{try{{var h=(location.hostname||'').toLowerCase();\nif(!/(^|\\.)(youtube\\.com|youtube-nocookie\\.com)$/.test(h))return;\n{}\n}}catch(e){{}}}})();",
        youtube::YT_ADBLOCK_SCRIPT
    )
}

/// JS que se evalúa para capturar el snapshot de `page_state::snapshot_script()`
/// sin depender del orden de los mensajes de consola: intercepta `console.log`
/// y devuelve la cadena JSON como resultado de `evaluate_javascript`.
fn sleep_snapshot_eval_script() -> String {
    let snapshot = page_state::snapshot_script();
    let prefix = page_state::SNAPSHOT_PREFIX;
    format!(
        "(function(){{var __s=null;var __o=console.log;console.log=function(){{try{{var m=Array.prototype.slice.call(arguments).join(' ');if(m.indexOf({prefix_lit})===0)__s=m.slice({prefix_len});}}catch(e){{}}}};try{{{snapshot}}}finally{{console.log=__o;}}return __s;}})()",
        prefix_lit = js_string(prefix),
        prefix_len = prefix.len(),
        snapshot = snapshot,
    )
}

fn html_escape_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 16);
    for ch in value.chars() {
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

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 8);
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn js_string(value: &str) -> String {
    format!("\"{}\"", json_escape(value))
}

fn internal_url(route: &str) -> Url {
    Url::parse(&format!("jupiter://{route}")).expect("URL interna jupiter:// válida")
}

fn newtab_url() -> Url {
    internal_url("newtab")
}

/// Shim común inyectado en las páginas de `jupiter-core` servidas por
/// `jupiter://`: traduce los enlaces y formularios `https://jupiter.invalid/...`
/// (que el núcleo usa para no depender del motor) al esquema interno y resuelve
/// las acciones de navegación de la paleta (`go`, `close`, páginas internas).
const PAGE_SHIM_JS: &str = r##"
(function () {
  'use strict';
  window.__jupiterShim = true;
  var JUP = 'https://jupiter.invalid';
  var BASE_MAP = {
    '/set': 'jupiter://settings',
    '': 'jupiter://settings',
    '/newtab': 'jupiter://newtab',
    '/palette': 'jupiter://palette',
    '/shields': 'jupiter://shields',
    '/history': 'jupiter://history',
    '/bookmarks': 'jupiter://bookmarks',
    '/bookmarks/import': 'jupiter://bookmarks?notice=import_pendiente',
    '/downloads': 'jupiter://downloads',
    '/games': 'jupiter://games',
    '/passwords': 'jupiter://passwords',
    '/passwords/import': 'jupiter://passwords?notice=import_pendiente',
    '/profiles': 'jupiter://profiles',
    '/update': 'jupiter://updates',
    '/updates': 'jupiter://updates'
  };
  var PALETTE_MAP = {
    'history': 'jupiter://history',
    'bookmarks': 'jupiter://bookmarks',
    'settings': 'jupiter://settings',
    'shields': 'jupiter://shields',
    'games': 'jupiter://games',
    'downloads': 'jupiter://downloads',
    'updates': 'jupiter://updates',
    'passwords': 'jupiter://passwords',
    'profiles': 'jupiter://profiles'
  };
  function safeDecode(s) {
    try { return decodeURIComponent(s); } catch (e) { return s; }
  }
  function splitQuery(raw) {
    var hash = '';
    var hi = raw.indexOf('#');
    if (hi >= 0) { hash = raw.slice(hi); raw = raw.slice(0, hi); }
    var qi = raw.indexOf('?');
    var path = qi >= 0 ? raw.slice(0, qi) : raw;
    var query = qi >= 0 ? raw.slice(qi + 1) : '';
    return { path: path, query: query, hash: hash };
  }
  function getParam(query, name) {
    var parts = query.split('&');
    for (var i = 0; i < parts.length; i++) {
      var kv = parts[i].split('=');
      if (safeDecode(kv[0] || '') === name) {
        return safeDecode((kv.slice(1).join('=') || '').replace(/\+/g, ' '));
      }
    }
    return null;
  }
  function mapInternal(raw) {
    if (!raw || raw.indexOf(JUP) !== 0) return null;
    var rest = raw.slice(JUP.length);
    var sp = splitQuery(rest);
    if (sp.path === '/palette') {
      var action = getParam(sp.query, 'action');
      if (action && PALETTE_MAP[action]) return PALETTE_MAP[action];
    }
    var base = BASE_MAP[sp.path];
    if (!base) {
      if (sp.path.indexOf('/palette') === 0) base = 'jupiter://palette';
      else if (sp.path.indexOf('/bookmarks') === 0) base = 'jupiter://bookmarks';
      else if (sp.path.indexOf('/passwords') === 0) base = 'jupiter://passwords';
      else if (sp.path.indexOf('/profiles') === 0) base = 'jupiter://profiles';
      else if (sp.path.indexOf('/update') === 0) base = 'jupiter://updates';
      else base = 'jupiter://newtab';
    }
    if (sp.query) base += (base.indexOf('?') >= 0 ? '&' : '?') + sp.query;
    return base + sp.hash;
  }
  function rewriteAll(root) {
    var scope = root || document;
    var links = scope.querySelectorAll('a[href]');
    for (var i = 0; i < links.length; i++) {
      var href = links[i].getAttribute('href') || '';
      var mapped = mapInternal(href);
      if (mapped) links[i].setAttribute('href', mapped);
    }
    var forms = scope.querySelectorAll('form[action]');
    for (var j = 0; j < forms.length; j++) {
      var action = forms[j].getAttribute('action') || '';
      var mappedForm = mapInternal(action);
      if (mappedForm) forms[j].setAttribute('action', mappedForm);
    }
    var bases = scope.querySelectorAll('[data-base]');
    for (var k = 0; k < bases.length; k++) {
      var b = bases[k].getAttribute('data-base') || '';
      if (b === JUP + '/palette') bases[k].setAttribute('data-base', 'jupiter://palette');
    }
  }
  function resolveGo(rawQuery) {
    var q = getParam(rawQuery, 'q');
    if (!q) return null;
    var info = window.__jupiterInfo || {};
    var searchBase = info.searchBase || 'https://www.google.com/search?q=';
    if (/^[a-zA-Z][a-zA-Z0-9+.-]*:\/\//.test(q)) return q;
    if (/^(localhost|127\.0\.0\.1)(:\d+)?(\/.*)?$/i.test(q)) return 'http://' + q;
    if (!/\s/.test(q) && /^[\w-]+(\.[\w-]+)+(:\d+)?(\/.*)?$/.test(q)) return 'https://' + q;
    return searchBase + encodeURIComponent(q);
  }
  function closePalette() {
    if (window.history && window.history.length > 1) window.history.back();
    else location.href = 'jupiter://newtab';
  }
  function handlePaletteClick(raw, ev) {
    var rest = null;
    if (raw.indexOf(JUP + '/palette') === 0) rest = raw.slice((JUP + '/palette').length);
    else if (raw.indexOf('jupiter://palette') === 0) rest = raw.slice('jupiter://palette'.length);
    else return false;
    var sp = splitQuery(rest);
    var action = getParam(sp.query, 'action');
    if (!action) return false;
    if (action === 'go') {
      var target = resolveGo(sp.query);
      if (target) { ev.preventDefault(); location.href = target; }
      return true;
    }
    if (action === 'close') {
      ev.preventDefault();
      closePalette();
      return true;
    }
    if (action === 'activate') {
      ev.preventDefault();
      var tabId = getParam(sp.query, 'tab') || '';
      try { console.log('S2C_PALETTE_ACTION activate ' + tabId); } catch (e) {}
      return true;
    }
    if (action === 'newtab') {
      ev.preventDefault();
      try { console.log('S2C_PALETTE_ACTION newtab'); } catch (e) {}
      return true;
    }
    if (action === 'bookmarks-bar') {
      ev.preventDefault();
      try { console.log('S2C_PALETTE_ACTION bookmarks-bar'); } catch (e) {}
      return true;
    }
    if (PALETTE_MAP[action]) {
      ev.preventDefault();
      location.href = PALETTE_MAP[action];
      return true;
    }
    return false;
  }
  document.addEventListener('click', function (e) {
    var el = e.target;
    while (el && el.nodeName !== 'A') el = el.parentElement;
    if (!el) return;
    var href = el.getAttribute('href') || '';
    if (handlePaletteClick(href, e)) return;
    if (href.indexOf(JUP) === 0) {
      var mapped = mapInternal(href);
      if (mapped) { e.preventDefault(); location.href = mapped; }
    }
  }, true);
  document.addEventListener('keydown', function (e) {
    if ((e.key === 'Escape' || e.key === 'Esc') && window.__jupiterPage === 'palette') {
      e.preventDefault();
      e.stopPropagation();
      closePalette();
    }
  }, true);
  document.addEventListener('submit', function (e) {
    var form = e.target;
    if (!form || form.nodeName !== 'FORM') return;
    var action = form.getAttribute('action') || '';
    if (action.indexOf(JUP) !== 0 && action.indexOf('jupiter://') !== 0) return;
    e.preventDefault();
    var mapped = action.indexOf(JUP) === 0 ? mapInternal(action) : action;
    if (!mapped) return;
    var target = mapped;
    var params = [];
    var els = form.querySelectorAll('input, select, textarea');
    for (var i = 0; i < els.length; i++) {
      var el = els[i];
      if (!el.name || el.disabled) continue;
      if ((el.type === 'checkbox' || el.type === 'radio') && !el.checked) continue;
      params.push(encodeURIComponent(el.name) + '=' + encodeURIComponent(el.value == null ? '' : String(el.value)));
    }
    if (params.length) target += (target.indexOf('?') >= 0 ? '&' : '?') + params.join('&');
    location.href = target;
  }, true);
  function boot() { rewriteAll(document); }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();
"##;

/// Inyecta en una página de `jupiter-core` los metadatos de la página/config
/// (`window.__jupiterInfo`) y el shim de rutas internas antes de `</body>`.
fn inject_page_assets(mut html: String, page: &str, cfg: &core_config::Config) -> String {
    let info = format!(
        "window.__jupiterPage={};window.__jupiterInfo={{page:{},accent:{},pageTheme:{},searchEngine:{},searchBase:{}}};",
        js_string(page),
        js_string(page),
        js_string(&cfg.accent),
        js_string(&cfg.page_theme),
        js_string(&cfg.search_engine),
        js_string(cfg.search_url()),
    );
    let script = format!("<script>{info}{PAGE_SHIM_JS}</script>");
    if let Some(pos) = html.rfind("</body>") {
        html.insert_str(pos, &script);
    } else {
        html.push_str(&script);
    }
    html
}

fn not_found_html(cfg: &core_config::Config, route: &str) -> String {
    let mut html = String::new();
    html.push_str(&page_theme::page_start_config(
        "No encontrado — Jupiter",
        ".shell{padding-top:38px}",
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&page_theme::brand(BRAND_TAG));
    html.push_str("<header class=\"page-head\"><div><p class=\"eyebrow\">Error 404</p><h1>Página interna no encontrada</h1><p class=\"subtitle\"><code>jupiter://");
    html.push_str(&html_escape_attr(route));
    html.push_str("</code></p></div></header><p><a href=\"jupiter://newtab\">jupiter://newtab</a></p></main></body></html>");
    inject_page_assets(html, "notfound", cfg)
}

fn persist_config(cfg: &core_config::Config, reason: &str) -> bool {
    match core_config::save(cfg) {
        Ok(()) => {
            emit(format!(
                "S2_EVENT config_saved accent={} page_theme={} search_engine={} path={} reason={}",
                cfg.accent,
                cfg.page_theme,
                cfg.search_engine,
                core_config::data_dir().join("config.txt").display(),
                reason
            ));
            true
        }
        Err(error) => {
            emit(format!(
                "S2_WARN config_save_error error={}",
                json_escape(&error.to_string())
            ));
            false
        }
    }
}

/// Instantánea de pestañas que el handler de `jupiter://palette` lee desde el
/// hilo de red de Servo para construir los `palette::TabItem`.
#[derive(Clone, Debug)]
struct RuntimeTab {
    id: u32,
    title: String,
    url: String,
    active: bool,
    sleeping: bool,
}

#[derive(Default)]
struct JupiterRuntime {
    tabs: Mutex<Vec<RuntimeTab>>,
}

impl JupiterRuntime {
    fn set_tabs(&self, tabs: Vec<RuntimeTab>) {
        if let Ok(mut guard) = self.tabs.lock() {
            *guard = tabs;
        }
    }

    fn tabs(&self) -> Vec<RuntimeTab> {
        self.tabs
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }
}

static SHIELDS: OnceLock<shields::Shields> = OnceLock::new();

/// Inicializa (una vez) el motor de Escudos y sincroniza el estado de `config`.
fn sync_shields_from_config(cfg: &core_config::Config) -> &'static shields::Shields {
    let shields = SHIELDS.get_or_init(|| shields::Shields::new(cfg.shields_enabled));
    shields.set_enabled(cfg.shields_enabled);
    shields.set_allowlist(&cfg.shields_allowlist);
    shields.set_page_filters(cfg.cosmetic_filters, cfg.scriptlets, cfg.cookie_notices);
    shields
}

/// Esquemas que entran en la pila de historial propio de cada pestaña.
fn is_own_history_url(raw: &str) -> bool {
    raw.starts_with("http://")
        || raw.starts_with("https://")
        || raw.starts_with("file://")
        || raw.starts_with("jupiter://")
}

/// Fichero lateral (propio del shell, fuera del formato de `jupiter-core`)
/// donde se persiste la pila de historial de cada pestaña al guardar sesión.
fn session_history_path() -> PathBuf {
    core_config::data_dir().join("session-history.txt")
}

fn format_session_history(tabs: &[(usize, Vec<String>, usize)]) -> String {
    let mut out = String::from("# Jupiter Servo S2 - historial propio de sesion\n");
    for (tab_index, stack, active) in tabs {
        if stack.is_empty() {
            continue;
        }
        let active = (*active).min(stack.len() - 1);
        out.push_str(&format!(
            "tab={tab_index}\tactive={active}\tlen={}\n",
            stack.len()
        ));
        for url in stack {
            let clean = url.replace(['\n', '\r', '\t'], "");
            out.push_str(&format!("url={tab_index}\t{clean}\n"));
        }
    }
    out
}

fn parse_session_history(text: &str) -> HashMap<usize, (Vec<String>, usize)> {
    let mut stacks: HashMap<usize, Vec<String>> = HashMap::new();
    let mut actives: HashMap<usize, usize> = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("tab=") {
            let mut parts = rest.split('\t');
            let Some(tab_index) = parts.next().and_then(|v| v.parse::<usize>().ok()) else {
                continue;
            };
            for part in parts {
                if let Some(value) = part.strip_prefix("active=") {
                    actives.insert(tab_index, value.trim().parse::<usize>().unwrap_or(0));
                }
            }
            stacks.entry(tab_index).or_default();
        } else if let Some(rest) = line.strip_prefix("url=") {
            let Some((tab_index, url)) = rest.split_once('\t') else {
                continue;
            };
            let Ok(tab_index) = tab_index.parse::<usize>() else {
                continue;
            };
            let url = url.trim();
            if url.is_empty() || !is_own_history_url(url) {
                continue;
            }
            stacks.entry(tab_index).or_default().push(url.to_owned());
        }
    }
    stacks
        .into_iter()
        .filter(|(_, stack)| !stack.is_empty())
        .map(|(tab_index, stack)| {
            let active = actives.get(&tab_index).copied().unwrap_or(0);
            (tab_index, (stack, active))
        })
        .collect()
}

/// Lista abreviada de URLs de una pila de historial para los eventos de log.
fn own_history_urls_log(stack: &[String]) -> String {
    stack
        .iter()
        .map(|raw| match Url::parse(raw) {
            Ok(url) => abbrev_url(&url),
            Err(_) => abbrev_url_str(raw),
        })
        .map(|url| {
            if url.contains(',') || url.contains(' ') {
                format!("<{url}>")
            } else {
                url
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// Handler del esquema interno `jupiter://` registrado en `ServoBuilder`.
///
/// La API de Servo 0.9.0 (`servo::protocol_handler::{ProtocolHandler,
/// ProtocolRegistry}`) pide un `load` síncrono-en-futuro que devuelve
/// `Response` con `ResponseBody::Done(bytes)`, cabecera `Content-Type` y
/// `HttpStatus`. El registro se fusiona con los protocolos internos
/// (`data`, `blob`, `file`) dentro de `Servo::new`.
struct JupiterProtocol {
    runtime: Arc<JupiterRuntime>,
}

impl ProtocolHandler for JupiterProtocol {
    fn load<'a>(
        &'a self,
        request: &'a mut Request,
        _done_chan: &mut DoneChannel,
        _context: &FetchContext,
    ) -> Pin<Box<dyn Future<Output = Response> + Send + 'a>> {
        let response = jupiter_response(request, &self.runtime);
        Box::pin(ready(response))
    }

    fn is_fetchable(&self) -> bool {
        true
    }
}

fn jupiter_response(request: &Request, runtime: &JupiterRuntime) -> Response {
    let current = request.current_url();
    let parsed = match Url::parse(current.as_str()) {
        Ok(url) => url,
        Err(error) => {
            return Response::network_error(NetworkError::ResourceLoadError(format!(
                "URL jupiter:// inválida: {error}"
            )));
        }
    };
    if request.method != http::Method::GET {
        return Response::network_error(NetworkError::InvalidMethod);
    }
    let host = parsed.host_str().unwrap_or("").to_ascii_lowercase();
    let path = parsed.path().trim_matches('/').to_ascii_lowercase();
    let route = if host.is_empty() { path } else { host };
    let query = parsed.query().unwrap_or("");

    let mut status = HttpStatus::default();
    let html = match route.as_str() {
        "newtab" => {
            let mut cfg = core_config::load();
            let mut changed = false;
            let mut saved = false;
            if !query.is_empty() {
                changed = newtab::apply_action_to(&mut cfg, query);
                if changed {
                    saved = persist_config(&cfg, "newtab");
                }
            }
            emit(format!(
                "S2_EVENT jupiter_page route=newtab query={} changed={} saved={} accent={} page_theme={} search_engine={}",
                !query.is_empty(),
                changed,
                saved,
                cfg.accent,
                cfg.page_theme,
                cfg.search_engine
            ));
            inject_page_assets(newtab::render_page(&cfg, BRAND_TAG), "newtab", &cfg)
        }
        "settings" => {
            let mut cfg = core_config::load();
            let mut changed = false;
            let mut saved = false;
            if !query.is_empty() {
                changed = settings::apply_query_to(&mut cfg, query);
                if changed {
                    saved = persist_config(&cfg, "settings");
                }
            }
            sync_shields_from_config(&cfg);
            emit(format!(
                "S2_EVENT jupiter_page route=settings query={} changed={} saved={} accent={} page_theme={} search_engine={}",
                !query.is_empty(),
                changed,
                saved,
                cfg.accent,
                cfg.page_theme,
                cfg.search_engine
            ));
            inject_page_assets(settings::render_page(&cfg, BRAND_TAG), "settings", &cfg)
        }
        "history" => {
            let cfg = core_config::load();
            let entries = history::recent();
            let count = entries.len();
            emit(format!("S2_EVENT jupiter_page route=history count={count}"));
            inject_page_assets(
                history::render_page(&entries, &cfg, BRAND_TAG),
                "history",
                &cfg,
            )
        }
        "bookmarks" => {
            let cfg = core_config::load();
            let notice = parsed.query_pairs().find_map(|(key, value)| {
                let key_str: &str = key.as_ref();
                if key_str == "notice" {
                    let value_str: &str = value.as_ref();
                    Some(match value_str {
                        "import_pendiente" => "La importación nativa de marcadores (diálogo de archivo) queda pendiente en Servo (S2c).".to_string(),
                        other => other.to_string(),
                    })
                } else {
                    None
                }
            });
            let all = bookmarks::all();
            let count = all.len();
            let html = match notice.as_deref() {
                Some(text) => bookmarks::render_page_with_notice(&all, &cfg, BRAND_TAG, Some(text)),
                None => bookmarks::render_page(&all, &cfg, BRAND_TAG),
            };
            emit(format!(
                "S2_EVENT jupiter_page route=bookmarks count={count} notice={}",
                notice.is_some()
            ));
            inject_page_assets(html, "bookmarks", &cfg)
        }
        "downloads" => {
            let cfg = core_config::load();
            let records = downloads::list();
            let dir = downloads::download_dir().to_string_lossy().into_owned();
            let count = records.len();
            emit(format!(
                "S2_EVENT jupiter_page route=downloads count={count} dir={}",
                json_escape(&dir)
            ));
            inject_page_assets(
                downloads::render_page(&records, &dir, &cfg, BRAND_TAG),
                "downloads",
                &cfg,
            )
        }
        "games" => {
            let cfg = core_config::load();
            emit("S2_EVENT jupiter_page route=games".to_owned());
            inject_page_assets(games::render_page(&cfg, BRAND_TAG), "games", &cfg)
        }
        "palette" => {
            let cfg = core_config::load();
            let tabs: Vec<palette::TabItem> = runtime
                .tabs()
                .into_iter()
                .map(|tab| palette::TabItem {
                    id: tab.id,
                    title: tab.title,
                    url: tab.url,
                    active: tab.active,
                    sleeping: tab.sleeping,
                })
                .collect();
            let marks: Vec<bookmarks::Bookmark> =
                bookmarks::all().into_iter().rev().take(40).collect();
            let mut seen = HashSet::new();
            let hist: Vec<history::HistoryEntry> = history::recent()
                .into_iter()
                .filter(|entry| seen.insert(entry.url.clone()))
                .take(40)
                .collect();
            let engine_name = match cfg.search_engine.as_str() {
                "duckduckgo" => "DuckDuckGo",
                "bing" => "Bing",
                _ => "Google",
            };
            let action = parsed
                .query_pairs()
                .find_map(|(key, value)| {
                    let key_str: &str = key.as_ref();
                    (key_str == "action").then(|| value.into_owned())
                })
                .unwrap_or_default();
            emit(format!(
                "S2_EVENT jupiter_page route=palette tabs={} bookmarks={} history={} action={}",
                tabs.len(),
                marks.len(),
                hist.len(),
                json_escape(&action)
            ));
            inject_page_assets(
                palette::render_page(&tabs, &marks, &hist, engine_name, &cfg),
                "palette",
                &cfg,
            )
        }
        "shields" => {
            let mut cfg = core_config::load();
            let shields = sync_shields_from_config(&cfg);
            let mut site = String::new();
            if let Some((site_norm, pairs)) =
                shields_page::parse_action(&format!("https://jupiter.invalid/shields?{query}"))
            {
                if !site_norm.is_empty() {
                    site = site_norm.clone();
                }
                if !query.is_empty() {
                    let (changed, reset_stats) =
                        shields_page::apply_action_to(&mut cfg, &site_norm, &pairs);
                    if changed {
                        let _ = persist_config(&cfg, "shields");
                    }
                    if reset_stats {
                        shields.reset_stats();
                    }
                }
            }
            if site.is_empty() {
                let active_url = runtime
                    .tabs()
                    .into_iter()
                    .find(|tab| tab.active)
                    .map(|tab| tab.url)
                    .unwrap_or_default();
                site = shields::site_of(&active_url);
            }
            sync_shields_from_config(&cfg);
            let total = shields.total_stats();
            let site_stats = shields.site_stats(&site);
            let site_allowed = shields.is_allowlisted(&site);
            emit(format!(
                "S2_EVENT jupiter_page route=shields site={} global={} allowlist={}",
                json_escape(&site),
                cfg.shields_enabled,
                cfg.shields_allowlist.len()
            ));
            inject_page_assets(
                shields_page::render_page(
                    &site,
                    &cfg,
                    &total,
                    &site_stats,
                    &cfg.shields_allowlist,
                    shields.engine_kind(),
                    site_allowed,
                    BRAND_TAG,
                ),
                "shields",
                &cfg,
            )
        }
        "passwords" => {
            let cfg = core_config::load();
            let mut notice = None;
            let mut notice_param = false;
            for (key, value) in parsed.query_pairs() {
                let key_str: &str = key.as_ref();
                if key_str == "notice" {
                    notice_param = true;
                    let value_str: &str = value.as_ref();
                    notice = Some(match value_str {
                        "import_pendiente" => "La importación nativa de CSV (diálogo de archivo) queda pendiente en Servo (S2c).".to_string(),
                        other => other.to_string(),
                    });
                }
            }
            if !query.is_empty() && !notice_param {
                notice = passwords::apply_action(query);
            }
            let status = passwords::status();
            let entries = passwords::entries();
            emit(format!(
                "S2_EVENT jupiter_page route=passwords entries={} notice={}",
                entries.len(),
                notice.is_some()
            ));
            inject_page_assets(
                passwords::render_page(&status, &entries, notice.as_deref(), &cfg, BRAND_TAG),
                "passwords",
                &cfg,
            )
        }
        "profiles" => {
            let cfg = core_config::load();
            let (notice, restart) = if query.is_empty() {
                (None, false)
            } else {
                profiles::apply_action(query)
            };
            if restart {
                emit("S2_EVENT profile_restart pending=true".to_owned());
            }
            let base = core_config::base_data_dir();
            let set = profiles::load_from(&base);
            emit(format!(
                "S2_EVENT jupiter_page route=profiles count={} restart_pending={}",
                set.list.len(),
                restart
            ));
            inject_page_assets(
                profiles::render_page(&set, notice.as_deref(), &cfg, BRAND_TAG),
                "profiles",
                &cfg,
            )
        }
        "updates" => {
            let cfg = core_config::load();
            emit("S2_EVENT jupiter_page route=updates".to_owned());
            inject_page_assets(
                update::render_page(env!("CARGO_PKG_VERSION"), &cfg, BRAND_TAG),
                "updates",
                &cfg,
            )
        }
        other => {
            emit(format!(
                "S2_EVENT jupiter_page route=unknown route={}",
                json_escape(other)
            ));
            status = HttpStatus::new_raw(404, b"Not Found".to_vec());
            let cfg = core_config::load();
            not_found_html(&cfg, other)
        }
    };

    let mut response = Response::new(current, ResourceFetchTiming::new(request.timing_type()));
    response.status = status;
    let _ = response.headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    *response.body.lock() = ResponseBody::Done(html.into_bytes());
    response
}

fn address_overlay_url(current: &str) -> Url {
    // Las URLs data: internas son muy largas: mostrarlas en el <input> haría
    // que el campo nazca con miles de caracteres. En ese caso se deja vacío
    // con un placeholder informativo; las URLs normales se prefijan enteras.
    let (initial, placeholder) = if current.chars().count() > 200 {
        let prefix: String = current.chars().take(80).collect();
        (String::new(), format!("{prefix}... (data: interna)"))
    } else {
        (current.to_owned(), String::new())
    };
    let escaped = html_escape_attr(&initial);
    let escaped_ph = html_escape_attr(&placeholder);
    let html = format!(
        r##"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<title>S2_ADDR_BAR</title>
<style>
  html, body {{ margin: 0; padding: 0; background: #202124; color: #e8eaed;
    font-family: sans-serif; }}
  #bar {{ display: flex; align-items: center; gap: 10px; padding: 14px 16px;
    background: #303134; border-bottom: 1px solid #5f6368; }}
  #label {{ font-size: 14px; color: #9aa0a6; white-space: nowrap; }}
  #addr {{ flex: 1; font-size: 18px; padding: 8px 10px; border-radius: 6px;
    border: 2px solid #8ab4f8; background: #202124; color: #e8eaed; }}
  #hint {{ padding: 28px 18px; font-size: 15px; line-height: 1.5; color: #bdc1c6; }}
</style>
</head>
<body>
<div id="bar">
  <span id="label">Dirección</span>
  <input id="addr" type="text" value="{escaped}" placeholder="{escaped_ph}"
         autofocus autocomplete="off" spellcheck="false">
</div>
<div id="hint">Modo dirección · Enter navega · Escape cancela.<br>
Escribe una URL (http://, https://, file://, data:, jupiter://) o una ruta local.</div>
<script>
(function () {{
  var a = document.getElementById('addr');
  function focusInput() {{
    try {{ a.focus(); a.select(); }} catch (e) {{}}
  }}
  focusInput();
  window.addEventListener('load', focusInput);
  a.addEventListener('focus', function () {{
    try {{ a.select(); }} catch (e) {{}}
  }});
  a.addEventListener('keydown', function (e) {{
    var enter = (e.key === 'Enter') || (e.keyCode === 13);
    var escape = (e.key === 'Escape') || (e.key === 'Esc') || (e.keyCode === 27);
    if (enter) {{
      e.preventDefault();
      document.title = 'S2_ADDR_SUBMIT ' + a.value;
    }} else if (escape) {{
      e.preventDefault();
      document.title = 'S2_ADDR_CANCEL';
    }}
  }});
}})();
</script>
</body>
</html>
"##
    );
    Url::parse(&core_html::data_url(&html)).expect("data URL interna siempre válida")
}

#[derive(Clone, Debug)]
struct Config {
    /// URL posicional opcional; si falta se usa `jupiter://newtab` (o la sesión con --restore-session).
    url: Option<Url>,
    width: u32,
    height: u32,
    tabs: u32,
    multiprocess: bool,
    restore_session: bool,
    exit_after_secs: Option<u64>,
    post_load_js: Option<String>,
    /// `None` = usar `memory_saver`/`sleep_after_secs` de config.txt;
    /// `Some(0)` = `--no-sleep`; `Some(n)` = `--sleep-after-secs n`.
    sleep_override: Option<u64>,
}

fn print_usage(program: &str) {
    eprintln!(
        "Uso: {program} [OPCIONES] [url-o-ruta]\n\
         \n\
         Sin URL arranca en jupiter://newtab. Al salir guarda en <data_dir>/session.txt\n\
         las pestañas http(s)/file (las jupiter:// y data: no se guardan).\n\
         \n\
         Opciones:\n\
           --width N                 Ancho de ventana en píxeles físicos (defecto 1024)\n\
           --height N                Alto de ventana en píxeles físicos (defecto 768)\n\
           --tabs N                  Abre N pestañas iniciales con la URL (defecto 1)\n\
           --restore-session         Reabre las pestañas de session.txt (si existe)\n\
           --multiprocess            Activa Opts.multiprocess (proceso de contenido aparte)\n\
           --exit-after-seconds N    Cierra la ventana automáticamente a los N segundos\n\
           --post-load-js SCRIPT     Evalúa SCRIPT al primer Complete de la pestaña activa\n\
           --sleep-after-secs N      Duerme pestañas inactivas tras N segundos (0 = nunca)\n\
           --no-sleep                Desactiva Memory Saver en esta sesión\n\
           --help                    Muestra esta ayuda\n\
         \n\
         Páginas internas (esquema ProtocolRegistry, render de jupiter-core):\n\
           jupiter://newtab  settings  history  bookmarks  downloads  games  palette\n\
           jupiter://shields  passwords  profiles  updates\n\
         \n\
         Atajos (con foco en la ventana):\n\
           Ctrl+L dirección   Ctrl+T nueva pestaña   Ctrl+W cerrar pestaña\n\
           Ctrl+D añadir/quitar marcador   Ctrl+H historial   Ctrl+Shift+O marcadores\n\
           Ctrl+K paleta   Ctrl+, ajustes\n\
           Ctrl+Tab / Ctrl+Shift+Tab cambiar pestaña   Ctrl+1..9 ir a pestaña\n\
           Alt+Izquierda atrás   Alt+Derecha adelante   Ctrl+R / F5 recargar\n\
           Ctrl+Q salir   F9 snapshot JS de la pestaña activa   F10 volcar estado"
    );
}

fn parse_url_or_path(raw: &str) -> Result<Url, String> {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("://")
        || lower.starts_with("data:")
        || lower.starts_with("about:")
        || lower.starts_with("jupiter:")
    {
        Url::parse(raw).map_err(|err| format!("URL inválida '{raw}': {err}"))
    } else {
        let path = PathBuf::from(raw);
        let absolute = if path.is_absolute() {
            path
        } else {
            env::current_dir()
                .map_err(|err| format!("no se pudo leer cwd: {err}"))?
                .join(path)
        };
        let canonical = absolute.canonicalize().unwrap_or(absolute);
        Url::from_file_path(&canonical)
            .map_err(|_| format!("ruta local inválida: {}", canonical.display()))
    }
}

fn parse_args() -> Result<Config, String> {
    let program = env::args()
        .next()
        .unwrap_or_else(|| "servo-s2-shell".to_owned());
    let mut url_arg: Option<String> = None;
    let mut width = 1024u32;
    let mut height = 768u32;
    let mut tabs = 1u32;
    let mut multiprocess = false;
    let mut restore_session = false;
    let mut exit_after_secs = None;
    let mut post_load_js = None;
    let mut sleep_override = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print_usage(&program);
                std::process::exit(0);
            }
            "--width" => {
                width = args
                    .next()
                    .ok_or_else(|| "falta valor para --width".to_owned())?
                    .parse()
                    .map_err(|_| "valor inválido para --width".to_owned())?;
            }
            "--height" => {
                height = args
                    .next()
                    .ok_or_else(|| "falta valor para --height".to_owned())?
                    .parse()
                    .map_err(|_| "valor inválido para --height".to_owned())?;
            }
            "--tabs" => {
                tabs = args
                    .next()
                    .ok_or_else(|| "falta valor para --tabs".to_owned())?
                    .parse()
                    .map_err(|_| "valor inválido para --tabs".to_owned())?;
            }
            "--restore-session" => restore_session = true,
            "--multiprocess" => multiprocess = true,
            "--exit-after-seconds" => {
                exit_after_secs = Some(
                    args.next()
                        .ok_or_else(|| "falta valor para --exit-after-seconds".to_owned())?
                        .parse()
                        .map_err(|_| "valor inválido para --exit-after-seconds".to_owned())?,
                );
            }
            "--post-load-js" => {
                post_load_js = Some(
                    args.next()
                        .ok_or_else(|| "falta valor para --post-load-js".to_owned())?,
                );
            }
            "--sleep-after-secs" => {
                let secs: u64 = args
                    .next()
                    .ok_or_else(|| "falta valor para --sleep-after-secs".to_owned())?
                    .parse()
                    .map_err(|_| "valor inválido para --sleep-after-secs".to_owned())?;
                sleep_override = Some(secs);
            }
            "--no-sleep" => sleep_override = Some(0),
            other if other.starts_with("--") => {
                return Err(format!("opción desconocida: {other}"));
            }
            other => {
                if url_arg.is_some() {
                    return Err(format!("argumento de URL duplicado: {other}"));
                }
                url_arg = Some(other.to_owned());
            }
        }
    }

    if width == 0 || height == 0 {
        return Err("--width y --height deben ser > 0".to_owned());
    }
    if tabs == 0 {
        return Err("--tabs debe ser >= 1".to_owned());
    }

    let url = match url_arg {
        Some(raw) => Some(parse_url_or_path(&raw)?),
        None => None,
    };

    Ok(Config {
        url,
        width,
        height,
        tabs,
        multiprocess,
        restore_session,
        exit_after_secs,
        post_load_js,
        sleep_override,
    })
}

fn resolve_address_input(raw: &str) -> Result<Url, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("dirección vacía".to_owned());
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("data:")
        || lower.starts_with("about:")
        || lower.starts_with("jupiter:")
        || text.contains("://")
    {
        return Url::parse(text).map_err(|err| format!("URL inválida: {err}"));
    }

    let expanded = if let Some(rest) = text.strip_prefix("~/") {
        env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"))
            .join(rest)
    } else {
        PathBuf::from(text)
    };
    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        env::current_dir()
            .map_err(|err| format!("no se pudo leer cwd: {err}"))?
            .join(expanded)
    };
    let canonical = absolute.canonicalize().unwrap_or(absolute);
    Url::from_file_path(&canonical).map_err(|_| format!("no es URL ni ruta local válida: {text}"))
}

#[derive(Clone, Debug)]
enum UserEvent {
    Wake,
    Exit,
    PostLoad { tab_id: u32 },
    AddrSubmit(String),
    AddrCancel,
    AdoptPendingTabs,
    SleepTick,
    PaletteAction(String),
}

struct Waker(EventLoopProxy<UserEvent>);

impl Waker {
    fn new(event_loop: &EventLoop<UserEvent>) -> Self {
        Self(event_loop.create_proxy())
    }
}

impl servo::EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn servo::EventLoopWaker> {
        Box::new(Self(self.0.clone()))
    }

    fn wake(&self) {
        // Durante el apagado de Servo puede llegar un wake con el event loop ya
        // cerrado; es esperado.
        let _ = self.0.send_event(UserEvent::Wake);
    }
}

struct Tab {
    id: u32,
    /// `None` = pestaña dormida (Memory Saver): la `WebView` se soltó y solo
    /// quedan URL, título, snapshot de `page_state` y metadatos.
    webview: Option<WebView>,
    url: Option<Url>,
    title: String,
    sleeping: bool,
    sleep_pending: bool,
    last_active: Instant,
    snapshot: Option<String>,
    restore_pending: Option<String>,
    suppress_history_once: bool,
    keep_awake: bool,
    /// Metadatos del historial nativo de Servo (solo diagnóstico/log).
    history_entries: Vec<Url>,
    history_index: usize,
    sleep_history: Option<(Vec<Url>, usize)>,
    /// Historial propio de la pestaña (pila + índice) para atrás/adelante con
    /// `WebView::load`; sobrevive a dormir/despertar y a `--restore-session`.
    own_history: Vec<String>,
    own_index: usize,
}

impl Tab {
    fn new(id: u32, webview: Option<WebView>, url: Option<Url>, keep_awake: bool) -> Self {
        Self {
            id,
            webview,
            url,
            title: String::new(),
            sleeping: false,
            sleep_pending: false,
            last_active: Instant::now(),
            snapshot: None,
            restore_pending: None,
            suppress_history_once: false,
            keep_awake,
            history_entries: Vec::new(),
            history_index: 0,
            sleep_history: None,
            own_history: Vec::new(),
            own_index: 0,
        }
    }

    fn own_can_back(&self) -> bool {
        !self.own_history.is_empty() && self.own_index > 0
    }

    fn own_can_forward(&self) -> bool {
        !self.own_history.is_empty() && self.own_index + 1 < self.own_history.len()
    }

    fn own_current(&self) -> Option<&str> {
        self.own_history.get(self.own_index).map(String::as_str)
    }

    /// Registra una navegación nueva en la pila propia: descarta el futuro
    /// (adelante) y evita duplicados consecutivos. Devuelve `true` si cambió.
    fn own_record(&mut self, url: &str) -> bool {
        if url.is_empty() {
            return false;
        }
        if self.own_current() == Some(url) {
            return false;
        }
        if self.own_history.is_empty() {
            self.own_history.push(url.to_owned());
            self.own_index = 0;
            return true;
        }
        self.own_history.truncate(self.own_index + 1);
        if self.own_history.last().map(String::as_str) == Some(url) {
            self.own_index = self.own_history.len() - 1;
            return false;
        }
        self.own_history.push(url.to_owned());
        self.own_index = self.own_history.len() - 1;
        true
    }

    fn own_init(&mut self, url: &str) {
        if !url.is_empty() {
            self.own_history = vec![url.to_owned()];
            self.own_index = 0;
        }
    }

    /// Restaura una pila propia persistida solo si la entrada actual coincide
    /// con la URL de la pestaña restaurada.
    fn own_restore(&mut self, entries: Vec<String>, index: usize, expected_url: &str) -> bool {
        let cleaned: Vec<String> = entries
            .into_iter()
            .map(|url| url.replace(['\n', '\r', '\t'], ""))
            .filter(|url| !url.is_empty())
            .collect();
        if cleaned.is_empty() {
            return false;
        }
        let index = index.min(cleaned.len() - 1);
        if cleaned[index] != expected_url {
            return false;
        }
        self.own_history = cleaned;
        self.own_index = index;
        true
    }

    fn current_url(&self) -> Option<Url> {
        self.webview
            .as_ref()
            .and_then(|webview| webview.url())
            .or_else(|| self.url.clone())
    }

    fn current_title(&self) -> String {
        self.webview
            .as_ref()
            .and_then(|webview| webview.page_title())
            .unwrap_or_else(|| self.title.clone())
    }
}

struct AppState {
    window: Window,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    user_content_manager: Rc<UserContentManager>,
    tabs: RefCell<Vec<Tab>>,
    active: Cell<Option<usize>>,
    address: RefCell<Option<WebView>>,
    pending_tabs: RefCell<Vec<WebView>>,
    next_tab_id: Cell<u32>,
    pointer: Cell<DevicePoint>,
    modifiers: Cell<Modifiers>,
    config: Config,
    proxy: EventLoopProxy<UserEvent>,
    post_load_done: Cell<bool>,
    runtime: Arc<JupiterRuntime>,
    window_title: RefCell<String>,
    sleep_override: Option<u64>,
}

impl AppState {
    fn sync_runtime_tabs(&self) {
        let active_index = self.active.get();
        let (snapshot, sleeping_count): (Vec<RuntimeTab>, usize) = {
            let tabs = self.tabs.borrow();
            let snapshot = tabs
                .iter()
                .enumerate()
                .map(|(index, tab)| RuntimeTab {
                    id: tab.id,
                    title: tab.current_title(),
                    url: tab
                        .current_url()
                        .map(|url| url.to_string())
                        .unwrap_or_default(),
                    active: active_index == Some(index),
                    sleeping: tab.sleeping,
                })
                .collect();
            let sleeping = tabs.iter().filter(|tab| tab.sleeping).count();
            (snapshot, sleeping)
        };
        self.runtime.set_tabs(snapshot);
        let title = if sleeping_count > 0 {
            format!("Jupiter Servo S2 · {sleeping_count} dormidas")
        } else {
            "Jupiter Servo S2".to_owned()
        };
        if *self.window_title.borrow() != title {
            self.window.set_title(&title);
            self.window_title.borrow_mut().clone_from(&title);
        }
    }

    fn tab_id(&self, webview: &WebView) -> Option<u32> {
        self.tabs
            .borrow()
            .iter()
            .find(|tab| tab.webview.as_ref().is_some_and(|candidate| candidate == webview))
            .map(|tab| tab.id)
    }

    fn is_address_webview(&self, webview: &WebView) -> bool {
        self.address
            .borrow()
            .as_ref()
            .is_some_and(|overlay| overlay == webview)
    }

    fn webview_tag(&self, webview: &WebView) -> String {
        if self.is_address_webview(webview) {
            "addr".to_owned()
        } else if let Some(id) = self.tab_id(webview) {
            id.to_string()
        } else {
            "?".to_owned()
        }
    }

    fn active_tab(&self) -> Option<(u32, usize, WebView)> {
        let index = self.active.get()?;
        let tabs = self.tabs.borrow();
        tabs.get(index).and_then(|tab| {
            tab.webview
                .as_ref()
                .map(|webview| (tab.id, index, webview.clone()))
        })
    }

    fn visible_webview(&self) -> Option<WebView> {
        if let Some(overlay) = self.address.borrow().as_ref() {
            return Some(overlay.clone());
        }
        self.active_tab().map(|(_, _, webview)| webview)
    }

    fn address_open(&self) -> bool {
        self.address.borrow().is_some()
    }

    fn alloc_tab_id(&self) -> u32 {
        let id = self.next_tab_id.get() + 1;
        self.next_tab_id.set(id);
        id
    }

    fn activate_index(self: &Rc<Self>, index: usize, reason: &str) {
        let old_active = self.active.get();
        let (target_id, target_sleeping) = {
            let tabs = self.tabs.borrow();
            let Some(tab) = tabs.get(index) else {
                emit(format!(
                    "S2_WARN activate_index fuera de rango index={index}"
                ));
                return;
            };
            (tab.id, tab.webview.is_none())
        };
        if old_active == Some(index) && !target_sleeping {
            return;
        }
        let now = Instant::now();
        let old = old_active.and_then(|old_idx| {
            let mut tabs = self.tabs.borrow_mut();
            tabs.get_mut(old_idx).map(|tab| {
                if old_idx != index {
                    tab.last_active = now;
                }
                (tab.id, tab.webview.clone())
            })
        });
        if old_active != Some(index)
            && let Some((_, Some(old_webview))) = &old
        {
            old_webview.hide();
            old_webview.set_focused(false);
        }
        self.active.set(Some(index));
        let pending_cancelled = {
            let mut tabs = self.tabs.borrow_mut();
            tabs.get_mut(index).and_then(|tab| {
                tab.last_active = now;
                if tab.sleep_pending {
                    tab.sleep_pending = false;
                    Some(tab.id)
                } else {
                    None
                }
            })
        };
        if let Some(tab_id) = pending_cancelled {
            emit(format!(
                "S2_EVENT tab_sleep_cancel tab={tab_id} reason=activated"
            ));
        }
        if target_sleeping {
            self.wake_tab(index, reason);
        }
        let target_webview = {
            let tabs = self.tabs.borrow();
            tabs.get(index).and_then(|tab| tab.webview.clone())
        };
        if let Some(webview) = target_webview {
            webview.show();
            webview.set_focused(true);
        }
        let from = old
            .map(|(id, _)| id.to_string())
            .unwrap_or_else(|| "none".to_owned());
        emit(format!(
            "S2_EVENT tab_switch from={from} to={target_id} index={index} reason={reason}"
        ));
        self.window.request_redraw();
        self.sync_runtime_tabs();
    }

    fn build_webview(self: &Rc<Self>, url: Url) -> WebView {
        let hidpi = Scale::new(self.window.scale_factor() as f32);
        WebViewBuilder::new(&self.servo, self.rendering_context.clone())
            .url(url)
            .hidpi_scale_factor(hidpi)
            .delegate(self.clone())
            .user_content_manager(self.user_content_manager.clone())
            .build()
    }

    /// Despierta una pestaña dormida recreando su `WebView` con la URL guardada.
    /// El snapshot de `page_state` queda en `restore_pending` y se aplica en
    /// `LoadStatus::Complete`; la pila de historial propia (`own_history`) se
    /// conserva en la pestaña y permite atrás/adelante con `WebView::load`.
    fn wake_tab(self: &Rc<Self>, index: usize, reason: &str) {
        let (tab_id, url, snapshot, saved_history, own_len, own_index) = {
            let tabs = self.tabs.borrow();
            let Some(tab) = tabs.get(index) else {
                return;
            };
            let own_len = tab.own_history.len();
            let own_index = tab.own_index;
            let history = tab.sleep_history.clone().or_else(|| {
                (!tab.history_entries.is_empty())
                    .then(|| (tab.history_entries.clone(), tab.history_index))
            });
            (
                tab.id,
                tab.url.clone(),
                tab.snapshot.clone(),
                history,
                own_len,
                own_index,
            )
        };
        let url = url.unwrap_or_else(newtab_url);
        let snapshot_bytes = snapshot.as_ref().map(|value| value.len()).unwrap_or(0);
        let webview = self.build_webview(url.clone());
        webview.resize(self.window.inner_size());
        {
            let mut tabs = self.tabs.borrow_mut();
            if let Some(tab) = tabs.get_mut(index) {
                tab.webview = Some(webview);
                tab.sleeping = false;
                tab.sleep_pending = false;
                tab.restore_pending = snapshot;
                tab.suppress_history_once = true;
                tab.last_active = Instant::now();
                if tab.url.is_none() {
                    tab.url = Some(url.clone());
                }
                if tab.title.is_empty()
                    && let Some(existing) = tab.webview.as_ref().and_then(|wv| wv.page_title())
                {
                    tab.title = existing;
                }
                if saved_history.is_some() {
                    tab.sleep_history = saved_history.clone();
                }
            }
        }
        let (saved_len, saved_index) = if own_len > 0 {
            (own_len, own_index)
        } else {
            saved_history
                .as_ref()
                .map(|(entries, current)| (entries.len(), *current))
                .unwrap_or((0, 0))
        };
        let restore_kind = if own_len > 0 {
            "own_stack"
        } else {
            "metadata_only"
        };
        emit(format!(
            "S2_EVENT tab_wake tab={tab_id} url={} reason={reason} snapshot={} snapshot_bytes={} saved_history_len={} saved_history_index={} own_history_len={} own_history_index={} history_restore={restore_kind}",
            json_escape(&abbrev_url(&url)),
            snapshot_bytes > 0,
            snapshot_bytes,
            saved_len,
            saved_index,
            own_len,
            own_index
        ));
    }

    fn push_existing_tab(
        self: &Rc<Self>,
        webview: WebView,
        activate: bool,
        reason: &str,
        requested_url: Option<String>,
    ) {
        let id = self.alloc_tab_id();
        webview.resize(self.window.inner_size());
        let url_obj = webview.url();
        let url_raw = url_obj.as_ref().map(|url| url.to_string());
        let url = requested_url
            .or_else(|| url_obj.as_ref().map(abbrev_url))
            .unwrap_or_default();
        let index = {
            let mut tabs = self.tabs.borrow_mut();
            let index = tabs.len();
            let mut tab = Tab::new(id, Some(webview.clone()), url_obj, false);
            if let Some(raw) = url_raw.as_deref() {
                tab.own_init(raw);
            }
            tabs.push(tab);
            index
        };
        emit(format!(
            "S2_EVENT tab_new id={id} index={index} url={url} reason={reason}"
        ));
        if activate {
            self.activate_index(index, reason);
        } else {
            webview.hide();
            webview.set_focused(false);
        }
        self.sync_runtime_tabs();
    }

    fn create_tab(self: &Rc<Self>, url: Url, activate: bool, reason: &str, keep_awake: bool) {
        self.create_tab_with_history(url, activate, reason, keep_awake, None);
    }

    fn create_tab_with_history(
        self: &Rc<Self>,
        url: Url,
        activate: bool,
        reason: &str,
        keep_awake: bool,
        history: Option<(Vec<String>, usize)>,
    ) {
        let url_for_log = abbrev_url(&url);
        let raw_for_history = url.to_string();
        let webview = self.build_webview(url.clone());
        let id = self.alloc_tab_id();
        webview.resize(self.window.inner_size());
        let mut restored_info: Option<(usize, usize)> = None;
        let index = {
            let mut tabs = self.tabs.borrow_mut();
            let index = tabs.len();
            let mut tab = Tab::new(id, Some(webview.clone()), Some(url), keep_awake);
            if let Some((entries, active)) = history
                && tab.own_restore(entries, active, &raw_for_history)
            {
                restored_info = Some((tab.own_index, tab.own_history.len()));
            }
            tabs.push(tab);
            index
        };
        if let Some((active, len)) = restored_info {
            let urls = self
                .tabs
                .borrow()
                .get(index)
                .map(|tab| own_history_urls_log(&tab.own_history))
                .unwrap_or_default();
            emit(format!(
                "S2_EVENT own_history tab={id} action=restore current={active} len={len} source=restore_session urls={urls}"
            ));
        }
        emit(format!(
            "S2_EVENT tab_new id={id} index={index} url={url_for_log} reason={reason}"
        ));
        if activate {
            self.activate_index(index, reason);
        } else if let Some(webview) = self.tabs.borrow().get(index).and_then(|tab| tab.webview.clone())
        {
            webview.hide();
            webview.set_focused(false);
        }
        self.sync_runtime_tabs();
    }

    /// Memory Saver: duerme pestañas inactivas por inactividad (`sleep_after_secs`)
    /// o por presión de memoria (`min_free_mb`, orden LRU). Nunca duerme la activa,
    /// las páginas internas (`jupiter://`/`data:`), `sleep_never` ni `keep_awake`.
    fn check_sleep_timers(self: &Rc<Self>) {
        if self.sleep_override == Some(0) {
            return;
        }
        let cfg = core_config::load();
        let time_secs = self.sleep_override.unwrap_or(cfg.sleep_after_secs);
        let enabled = match self.sleep_override {
            Some(secs) => secs > 0,
            None => cfg.memory_saver,
        };
        if !enabled {
            return;
        }
        let pressure = cfg.min_free_mb > 0
            && memory::available_mb().is_some_and(|available| available < cfg.min_free_mb);
        if time_secs == 0 && !pressure {
            return;
        }
        let now = Instant::now();
        let active = self.active.get();
        let mut candidates: Vec<(u32, Instant)> = Vec::new();
        {
            let tabs = self.tabs.borrow();
            if tabs.len() <= 1 {
                return;
            }
            for (index, tab) in tabs.iter().enumerate() {
                if active == Some(index)
                    || tab.sleeping
                    || tab.sleep_pending
                    || tab.keep_awake
                {
                    continue;
                }
                let Some(webview) = tab.webview.as_ref() else {
                    continue;
                };
                let Some(url) = webview.url() else {
                    continue;
                };
                let raw = url.as_str();
                if !(raw.starts_with("http://")
                    || raw.starts_with("https://")
                    || raw.starts_with("file://"))
                {
                    continue;
                }
                if core_config::url_in_domains(raw, &cfg.sleep_never) {
                    continue;
                }
                let elapsed = now.saturating_duration_since(tab.last_active);
                if pressure || (time_secs > 0 && elapsed >= Duration::from_secs(time_secs)) {
                    candidates.push((tab.id, tab.last_active));
                }
            }
        }
        if candidates.is_empty() {
            return;
        }
        if pressure {
            candidates.sort_by_key(|(_, last_active)| *last_active);
        }
        for (tab_id, _) in candidates {
            self.begin_tab_sleep(tab_id);
        }
    }

    fn begin_tab_sleep(self: &Rc<Self>, tab_id: u32) {
        let (webview, url_log) = {
            let mut tabs = self.tabs.borrow_mut();
            let Some(tab) = tabs.iter_mut().find(|tab| tab.id == tab_id) else {
                return;
            };
            if tab.sleeping || tab.sleep_pending {
                return;
            }
            let Some(webview) = tab.webview.clone() else {
                return;
            };
            tab.sleep_pending = true;
            let url_log = tab
                .current_url()
                .map(|url| abbrev_url(&url))
                .unwrap_or_default();
            (webview, url_log)
        };
        emit(format!(
            "S2_EVENT tab_sleep_begin tab={tab_id} url={}",
            json_escape(&url_log)
        ));
        let weak = Rc::downgrade(self);
        let script = sleep_snapshot_eval_script();
        webview.evaluate_javascript(script, move |result| {
            let snapshot = match result {
                Ok(JSValue::String(raw)) => page_state::sanitize_snapshot(&raw),
                _ => None,
            };
            if let Some(state) = weak.upgrade() {
                state.finish_sleep_snapshot(tab_id, snapshot);
            }
        });
    }

    fn finish_sleep_snapshot(self: &Rc<Self>, tab_id: u32, snapshot: Option<String>) {
        let mut cancelled: Option<&'static str> = None;
        let mut sleep_info: Option<(Option<Url>, usize, usize, Option<WebView>)> = None;
        {
            let mut tabs = self.tabs.borrow_mut();
            let Some(index) = tabs.iter().position(|tab| tab.id == tab_id) else {
                return;
            };
            let tab = &mut tabs[index];
            if !tab.sleep_pending {
                return;
            }
            tab.sleep_pending = false;
            if self.active.get() == Some(index) {
                cancelled = Some("active");
            } else if tab.webview.is_none() {
                cancelled = Some("closed");
            }
            if cancelled.is_none() {
                let url = tab.webview.as_ref().and_then(|webview| webview.url());
                let title = tab
                    .webview
                    .as_ref()
                    .and_then(|webview| webview.page_title())
                    .unwrap_or_else(|| tab.title.clone());
                if let Some(url) = &url {
                    tab.url = Some(url.clone());
                }
                tab.title = title;
                let history_len = if tab.own_history.is_empty() {
                    tab.history_entries.len()
                } else {
                    tab.own_history.len()
                };
                let history_index = if tab.own_history.is_empty() {
                    tab.history_index
                } else {
                    tab.own_index
                };
                tab.sleep_history = Some((tab.history_entries.clone(), history_index));
                tab.snapshot = snapshot.clone();
                tab.restore_pending = None;
                tab.sleeping = true;
                let webview = tab.webview.take();
                sleep_info = Some((url, history_len, history_index, webview));
            }
        }
        if let Some(reason) = cancelled {
            emit(format!(
                "S2_EVENT tab_sleep_cancel tab={tab_id} reason={reason}"
            ));
            return;
        }
        if let Some((url, history_len, history_index, webview)) = sleep_info {
            // Soltar el último handle de la WebView dispara CloseWebView/remove_webview.
            drop(webview);
            let url_log = url.map(|url| abbrev_url(&url)).unwrap_or_default();
            let snapshot_bytes = snapshot.as_ref().map(|value| value.len()).unwrap_or(0);
            emit(format!(
                "S2_EVENT tab_sleep tab={tab_id} url={} sleeping=true snapshot={} snapshot_bytes={} history_len={} history_index={} reason=memory_saver",
                json_escape(&url_log),
                snapshot.is_some(),
                snapshot_bytes,
                history_len,
                history_index
            ));
            self.window.request_redraw();
            self.sync_runtime_tabs();
        }
    }

    fn inject_shields(
        &self,
        webview: &WebView,
        tab_id: u32,
        url: &str,
        status: LoadStatus,
    ) {
        let Some(shields) = SHIELDS.get() else {
            return;
        };
        if let Some(script) = shields.page_injection(url) {
            let bytes = script.len();
            emit(format!(
                "S2_EVENT shields_inject tab={tab_id} url={} bytes={bytes} status={status:?} engine={}",
                json_escape(&abbrev_url_str(url)),
                shields.engine_kind()
            ));
            webview.evaluate_javascript(script, move |result| {
                match result {
                    Ok(_) => emit(format!(
                        "S2_EVENT shields_inject_done tab={tab_id} bytes={bytes}"
                    )),
                    Err(error) => emit(format!(
                        "S2_EVENT shields_inject_error tab={tab_id} error={error:?}"
                    )),
                }
            });
        }
        if is_youtube_url(url) {
            let script = youtube::YT_ADBLOCK_SCRIPT.to_owned();
            let bytes = script.len();
            emit(format!(
                "S2_EVENT shields_youtube tab={tab_id} url={} bytes={bytes} status={status:?}",
                json_escape(&abbrev_url_str(url))
            ));
            webview.evaluate_javascript(script, move |result| {
                match result {
                    Ok(_) => emit(format!(
                        "S2_EVENT shields_youtube_done tab={tab_id} bytes={bytes}"
                    )),
                    Err(error) => emit(format!(
                        "S2_EVENT shields_youtube_error tab={tab_id} error={error:?}"
                    )),
                }
            });
        }
    }

    fn next_tab(self: &Rc<Self>, delta: isize, reason: &str) {
        let len = self.tabs.borrow().len();
        if len <= 1 {
            emit(format!("S2_EVENT tab_noop reason={reason} tabs={len}"));
            return;
        }
        let Some(current) = self.active.get() else {
            return;
        };
        let next = ((current as isize + delta).rem_euclid(len as isize)) as usize;
        self.activate_index(next, reason);
    }

    fn select_tab(self: &Rc<Self>, index: usize, reason: &str) {
        let len = self.tabs.borrow().len();
        if index >= len {
            emit(format!(
                "S2_EVENT tab_noop reason={reason} requested={index} tabs={len}"
            ));
            return;
        }
        self.activate_index(index, reason);
    }

    fn close_active_tab(self: &Rc<Self>, reason: &str) {
        let Some(old_index) = self.active.get() else {
            return;
        };
        let removed = {
            let mut tabs = self.tabs.borrow_mut();
            if old_index >= tabs.len() {
                return;
            }
            let tab = tabs.remove(old_index);
            let remaining = tabs.len();
            (tab, remaining)
        };
        let (closed_tab, remaining) = removed;
        let closed_id = closed_tab.id;
        emit(format!(
            "S2_EVENT tab_close id={closed_id} remaining={remaining} reason={reason}"
        ));
        // Soltar la WebView cerrada (CloseWebView + remove_webview en Drop).
        drop(closed_tab);
        self.active.set(None);
        if remaining == 0 {
            self.sync_runtime_tabs();
            emit("S2_EVENT tabs_empty exit=true");
            let _ = self.proxy.send_event(UserEvent::Exit);
            return;
        }
        let next_index = if old_index >= remaining {
            remaining - 1
        } else {
            old_index
        };
        self.activate_index(next_index, "close_tab");
    }

    fn reload_active(self: &Rc<Self>) {
        let Some((id, _, webview)) = self.active_tab() else {
            return;
        };
        let url = webview.url().map(|u| abbrev_url(&u)).unwrap_or_default();
        emit(format!("S2_EVENT reload tab={id} url={url}"));
        webview.reload();
        self.servo.spin_event_loop();
    }

    /// Atrás/adelante con la pila propia de la pestaña: recrea la navegación
    /// con `WebView::load(url)` (funciona aunque la `WebView` sea nueva tras
    /// dormir/despertar o `--restore-session`, donde el historial nativo de
    /// Servo solo tiene la entrada actual). Si la pila está vacía, cae al
    /// historial nativo `go_back`/`go_forward`.
    fn navigate_history(self: &Rc<Self>, forward: bool) {
        let Some((id, tab_index, webview)) = self.active_tab() else {
            return;
        };
        let direction = if forward { "forward" } else { "back" };
        let mut target_info: Option<(String, usize, usize)> = None;
        let mut use_native = false;
        {
            let mut tabs = self.tabs.borrow_mut();
            if let Some(tab) = tabs.get_mut(tab_index) {
                if tab.own_history.is_empty() {
                    use_native = true;
                } else {
                    let next = if forward {
                        (tab.own_index + 1 < tab.own_history.len()).then_some(tab.own_index + 1)
                    } else {
                        (tab.own_index > 0).then_some(tab.own_index - 1)
                    };
                    if let Some(next) = next {
                        let from = tab.own_index;
                        if let Some(url) = tab.own_history.get(next).cloned() {
                            if let Ok(parsed) = Url::parse(&url) {
                                tab.own_index = next;
                                tab.url = Some(parsed);
                                target_info = Some((url, from, next));
                            }
                        }
                    }
                }
            }
        }
        let mut ok = false;
        let mut source = "own_stack";
        if let Some((url, from, to)) = target_info {
            if let Ok(parsed) = Url::parse(&url) {
                emit(format!(
                    "S2_EVENT navigate tab={id} url={} reason=history_{direction} from_index={from} to_index={to}",
                    abbrev_url(&parsed)
                ));
                webview.load(parsed);
                ok = true;
            }
        } else if use_native {
            source = "native";
            let can = if forward {
                webview.can_go_forward()
            } else {
                webview.can_go_back()
            };
            if can {
                if forward {
                    let _ = webview.go_forward(1);
                } else {
                    let _ = webview.go_back(1);
                }
                ok = true;
            }
        }
        let (can_back, can_forward) = {
            let tabs = self.tabs.borrow();
            tabs.get(tab_index)
                .map(|tab| {
                    if tab.own_history.is_empty() {
                        (webview.can_go_back(), webview.can_go_forward())
                    } else {
                        (tab.own_can_back(), tab.own_can_forward())
                    }
                })
                .unwrap_or((false, false))
        };
        emit(format!(
            "S2_EVENT nav direction={direction} tab={id} ok={ok} source={source} can_back={can_back} can_forward={can_forward}"
        ));
        self.servo.spin_event_loop();
    }

    fn open_internal_route(self: &Rc<Self>, route: &str, reason: &str) {
        let Some((tab_id, _, webview)) = self.active_tab() else {
            return;
        };
        let url = internal_url(route);
        emit(format!(
            "S2_EVENT navigate tab={tab_id} url={} reason={reason}",
            abbrev_url(&url)
        ));
        webview.load(url);
        self.servo.spin_event_loop();
    }

    fn toggle_bookmark(&self) {
        let Some((tab_id, _, webview)) = self.active_tab() else {
            emit(
                "S2_EVENT bookmark_toggle tab=0 marked=false changed=false reason=no_active_tab"
                    .to_owned(),
            );
            return;
        };
        let url = webview.url().map(|url| url.to_string()).unwrap_or_default();
        let title = webview.page_title().unwrap_or_default();
        let is_web = url.starts_with("http://") || url.starts_with("https://");
        if !is_web {
            emit(format!(
                "S2_EVENT bookmark_toggle tab={tab_id} url={} marked=false changed=false reason=not_web_url",
                json_escape(&url)
            ));
            return;
        }
        let was_marked = bookmarks::contains(&url);
        let marked = bookmarks::toggle(&url, &title);
        let count = bookmarks::all().len();
        emit(format!(
            "S2_EVENT bookmark_toggle tab={tab_id} url={} title={} marked={} changed={} count={}",
            json_escape(&url),
            json_escape(&title),
            marked,
            was_marked != marked,
            count
        ));
    }

    fn enter_address_mode(self: &Rc<Self>) {
        if self.address_open() {
            return;
        }
        let Some((tab_id, _, active_webview)) = self.active_tab() else {
            return;
        };
        let current = active_webview
            .url()
            .map(|u| u.to_string())
            .unwrap_or_default();
        let url = address_overlay_url(&current);
        let hidpi = Scale::new(self.window.scale_factor() as f32);
        let overlay = WebViewBuilder::new(&self.servo, self.rendering_context.clone())
            .url(url)
            .hidpi_scale_factor(hidpi)
            .delegate(self.clone())
            .build();
        overlay.resize(self.window.inner_size());
        active_webview.hide();
        active_webview.set_focused(false);
        overlay.show();
        overlay.set_focused(true);
        *self.address.borrow_mut() = Some(overlay);
        emit(format!(
            "S2_EVENT addr_open tab={tab_id} current={}",
            abbrev_url(
                &Url::parse(&current).unwrap_or_else(|_| Url::parse("about:blank").unwrap())
            )
        ));
        self.window.request_redraw();
    }

    fn close_address_overlay(&self) -> Option<(u32, usize, WebView)> {
        let overlay = self.address.borrow_mut().take();
        drop(overlay);
        let active = self.active_tab();
        if let Some((_, _, webview)) = &active {
            webview.show();
            webview.set_focused(true);
        }
        self.window.request_redraw();
        active
    }

    fn cancel_address_mode(&self) {
        if !self.address_open() {
            return;
        }
        let active = self.close_address_overlay();
        let tab = active.map(|(id, _, _)| id.to_string()).unwrap_or_default();
        emit(format!("S2_EVENT addr_cancel tab={tab}"));
        self.servo.spin_event_loop();
    }

    fn submit_address(&self, raw: &str) {
        if !self.address_open() {
            return;
        }
        let active = self.close_address_overlay();
        let Some((tab_id, _, webview)) = active else {
            emit("S2_WARN addr_submit sin pestaña activa");
            return;
        };
        match resolve_address_input(raw) {
            Ok(url) => {
                emit(format!(
                    "S2_EVENT addr_submit tab={tab_id} url={}",
                    abbrev_url(&url)
                ));
                webview.load(url);
            }
            Err(error) => {
                emit(format!(
                    "S2_EVENT addr_error tab={tab_id} input={} error={}",
                    json_escape(raw),
                    json_escape(&error)
                ));
            }
        }
        self.servo.spin_event_loop();
    }

    /// Guarda en `<data_dir>/session.txt` solo pestañas http(s)/file mediante
    /// `jupiter_core::config::write_session` (las internas `jupiter://` y
    /// `data:` no forman parte del formato de sesión de `jupiter-core`).
    fn save_session(&self, reason: &str) {
        let tabs = self.tabs.borrow();
        let active = self.active.get().unwrap_or(0);
        let mut session = core_config::Session::default();
        let mut active_mapped = 0usize;
        let mut active_included = false;
        let mut before_active: Option<usize> = None;
        let mut history_sidecar: Vec<(usize, Vec<String>, usize)> = Vec::new();
        for (index, tab) in tabs.iter().enumerate() {
            let Some(url) = tab.current_url() else {
                continue;
            };
            let raw = url.as_str();
            if !(raw.starts_with("http://")
                || raw.starts_with("https://")
                || raw.starts_with("file://"))
            {
                continue;
            }
            let new_index = session.tabs.len();
            if index < active {
                before_active = Some(new_index);
            }
            if index == active {
                active_mapped = new_index;
                active_included = true;
            }
            session.tabs.push(core_config::SessionTab {
                url: raw.to_string(),
                keep_awake: tab.keep_awake,
            });
            // Pila propia de la pestaña si su entrada actual coincide con la URL
            // guardada; si no (navegación a medias), se guarda solo la actual.
            let current_matches = tab.own_current() == Some(raw);
            let (stack, stack_active) = if current_matches {
                (tab.own_history.clone(), tab.own_index)
            } else {
                (vec![raw.to_string()], 0)
            };
            history_sidecar.push((new_index, stack, stack_active));
        }
        if !active_included {
            active_mapped = before_active.unwrap_or(0);
        }
        session.active = active_mapped;
        match core_config::write_session(&session) {
            Ok(()) => emit(format!(
                "S2_EVENT session_saved tabs={} active={} path={} reason={}",
                session.tabs.len(),
                session.active,
                core_config::session_file().display(),
                reason
            )),
            Err(error) => emit(format!(
                "S2_WARN session_save_error error={}",
                json_escape(&error.to_string())
            )),
        }
        let history_path = session_history_path();
        let history_text = format_session_history(&history_sidecar);
        let history_entries: usize = history_sidecar
            .iter()
            .map(|(_, stack, _)| stack.len())
            .sum();
        match std::fs::create_dir_all(core_config::data_dir())
            .and_then(|_| std::fs::write(&history_path, history_text))
        {
            Ok(()) => emit(format!(
                "S2_EVENT session_history_saved tabs={} entries={} path={} reason={}",
                history_sidecar.len(),
                history_entries,
                history_path.display(),
                reason
            )),
            Err(error) => emit(format!(
                "S2_WARN session_history_save_error error={}",
                json_escape(&error.to_string())
            )),
        }
    }

    fn snapshot_active(self: &Rc<Self>) {
        const SNAPSHOT_JS: &str = r##"(function(){
  try {
    var info = window.__jupiterInfo || {};
    var body = document.body;
    var rootStyle = getComputedStyle(document.documentElement);
    var bodyStyle = body ? getComputedStyle(body) : null;
    function center(el) {
      var r = el.getBoundingClientRect();
      return {
        x: Math.round(r.x + r.width / 2),
        y: Math.round(r.y + r.height / 2),
        w: Math.round(r.width),
        h: Math.round(r.height)
      };
    }
    var probes = {};
    var probeEls = document.querySelectorAll('[data-probe]');
    for (var p = 0; p < probeEls.length; p++) {
      probes[probeEls[p].getAttribute('data-probe')] = center(probeEls[p]);
    }
    var links = [];
    var anchors = document.querySelectorAll('a[href]');
    for (var a = 0; a < anchors.length; a++) {
      var c = center(anchors[a]);
      if (c.w <= 0 || c.h <= 0) continue;
      links.push({
        href: anchors[a].getAttribute('href') || '',
        text: (anchors[a].innerText || anchors[a].textContent || '').trim().replace(/\s+/g, ' ').slice(0, 140),
        cls: String(anchors[a].className || ''),
        x: c.x,
        y: c.y
      });
    }
    var entries = [];
    var entryEls = document.querySelectorAll('.entry');
    for (var j = 0; j < entryEls.length; j++) {
      var e = entryEls[j];
      var t = e.querySelector('.title');
      var u = e.querySelector('.url');
      var ae = e.querySelector('a');
      entries.push({
        title: t ? (t.textContent || '').trim() : '',
        url: u ? (u.textContent || '').trim() : (ae ? (ae.getAttribute('href') || '') : '')
      });
    }
    var activeOptions = [];
    var onEls = document.querySelectorAll('.opt.on');
    for (var k = 0; k < onEls.length; k++) {
      activeOptions.push(onEls[k].getAttribute('href') || '');
    }
    var checked = {};
    var radios = document.querySelectorAll('input[type="radio"]:checked');
    for (var i = 0; i < radios.length; i++) {
      checked[radios[i].name] = radios[i].value;
    }
    var forms = [];
    var formEls = document.querySelectorAll('form');
    for (var f = 0; f < formEls.length; f++) {
      forms.push({
        id: formEls[f].id || '',
        action: formEls[f].getAttribute('action') || '',
        method: (formEls[f].getAttribute('method') || 'get').toLowerCase()
      });
    }
    var brandEls = document.querySelectorAll('.brand .tag, .topbar .pill');
    var h1 = document.querySelector('h1');
    var searchForm = document.querySelector('form.search, #search-form');
    var probeStyles = {};
    var styleEls = document.querySelectorAll('[data-probe-style]');
    for (var ps = 0; ps < styleEls.length; ps++) {
      var se = styleEls[ps];
      var scs = getComputedStyle(se);
      var srect = se.getBoundingClientRect();
      probeStyles[se.getAttribute('data-probe-style')] = {
        display: scs.display,
        visibility: scs.visibility,
        cookie: se.getAttribute('data-jupiter-cookie') || '',
        w: Math.round(srect.width),
        h: Math.round(srect.height)
      };
    }
    var formValues = {};
    var controls = document.querySelectorAll('input, textarea, select');
    for (var ctl = 0; ctl < controls.length; ctl++) {
      var elc = controls[ctl];
      if (!elc.id) continue;
      var ctype = (elc.type || '').toLowerCase();
      if (ctype === 'checkbox' || ctype === 'radio') {
        formValues[elc.id] = { checked: !!elc.checked };
      } else if (elc.tagName === 'SELECT') {
        formValues[elc.id] = { index: elc.selectedIndex, value: elc.value };
      } else {
        formValues[elc.id] = { value: elc.value };
      }
    }
    var shieldStyleEl = document.getElementById('jup-shields-cosmetic');
    var fixtures = {
      shieldCss: shieldStyleEl ? (shieldStyleEl.textContent || '') : '',
      shieldGuard: !!window.__jupShieldsUrl,
      adScript: !!window.__s2cAdScript,
      s2c: window.__s2cShields || null
    };
    return JSON.stringify({
      title: document.title,
      url: location.href,
      page: window.__jupiterPage || (body ? body.dataset.page : '') || '',
      accent: info.accent || (body ? (body.dataset.accent || '') : '') || '',
      pageTheme: info.pageTheme || (body ? (body.dataset.theme || '') : '') || '',
      searchEngine: info.searchEngine || '',
      searchBase: info.searchBase || (searchForm ? (searchForm.getAttribute('action') || '') : ''),
      h1: h1 ? (h1.textContent || '').trim() : '',
      brandTag: brandEls.length ? (brandEls[0].textContent || '').trim() : '',
      bodyText: body ? (body.innerText || '').replace(/\s+/g, ' ').trim().slice(0, 1400) : '',
      text: body ? (body.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 4000) : '',
      bg: bodyStyle ? bodyStyle.backgroundColor : '',
      bgToken: rootStyle.getPropertyValue('--bg').trim(),
      accentColor: rootStyle.getPropertyValue('--accent').trim(),
      scrollY: Math.round(window.scrollY || 0),
      hasSearchInput: !!document.querySelector('input[name="q"], #q'),
      hasSettingsForm: !!document.getElementById('settings-form'),
      hasShim: !!window.__jupiterShim,
      checked: checked,
      links: links,
      entries: entries,
      activeOptions: activeOptions,
      probes: probes,
      probeStyles: probeStyles,
      formValues: formValues,
      fixtures: fixtures,
      forms: forms,
      hooks: {
        widgets: typeof window.__jupiterWidgets,
        games: typeof window.__jupiterGames
      }
    });
  } catch (e) {
    return JSON.stringify({error: String(e)});
  }
})()"##;
        let Some((tab_id, _, webview)) = self.active_tab() else {
            emit("S2_WARN snapshot sin pestaña activa");
            return;
        };
        webview.evaluate_javascript(SNAPSHOT_JS, move |result| {
            emit(format!(
                "S2_EVAL tab={tab_id} snapshot {}",
                format_js_result(&result)
            ));
        });
    }

    fn emit_state(&self) {
        let active_index = self.active.get();
        let tabs = self.tabs.borrow();
        let mut items = Vec::new();
        let mut active_id = "null".to_owned();
        for (index, tab) in tabs.iter().enumerate() {
            let url = tab
                .current_url()
                .map(|u| abbrev_url(&u))
                .unwrap_or_default();
            let title = tab.current_title();
            let load = match tab.webview.as_ref() {
                Some(webview) => format!("{:?}", webview.load_status()),
                None => "Sleeping".to_owned(),
            };
            let (can_back, can_forward) = if tab.own_history.is_empty() {
                (
                    tab.webview
                        .as_ref()
                        .is_some_and(|webview| webview.can_go_back()),
                    tab.webview
                        .as_ref()
                        .is_some_and(|webview| webview.can_go_forward()),
                )
            } else {
                (tab.own_can_back(), tab.own_can_forward())
            };
            let (history_len, history_index) = if !tab.own_history.is_empty() {
                (tab.own_history.len(), tab.own_index)
            } else if tab.sleeping {
                tab.sleep_history
                    .as_ref()
                    .map(|(entries, current)| (entries.len(), *current))
                    .unwrap_or((0, 0))
            } else {
                (tab.history_entries.len(), tab.history_index)
            };
            let own_history_len = tab.own_history.len();
            let own_history_index = tab.own_index;
            let snapshot_bytes = tab
                .snapshot
                .as_ref()
                .map(|value| value.len())
                .or_else(|| tab.restore_pending.as_ref().map(|value| value.len()))
                .unwrap_or(0);
            let is_active = active_index == Some(index);
            if is_active {
                active_id = tab.id.to_string();
            }
            items.push(format!(
                "{{\"id\":{},\"index\":{},\"active\":{},\"sleeping\":{},\"sleep_pending\":{},\"url\":\"{}\",\"title\":\"{}\",\"load\":\"{}\",\"can_back\":{},\"can_forward\":{},\"snapshot_bytes\":{},\"history_len\":{},\"history_index\":{},\"own_history_len\":{},\"own_history_index\":{},\"keep_awake\":{}}}",
                tab.id,
                index,
                is_active,
                tab.sleeping,
                tab.sleep_pending,
                json_escape(&url),
                json_escape(&title),
                json_escape(&load),
                can_back,
                can_forward,
                snapshot_bytes,
                history_len,
                history_index,
                own_history_len,
                own_history_index,
                tab.keep_awake
            ));
        }
        emit(format!(
            "S2_STATE {{\"address_active\":{},\"active_id\":{},\"tab_count\":{},\"tabs\":[{}]}}",
            self.address_open(),
            active_id,
            tabs.len(),
            items.join(",")
        ));
    }

    fn forward_key(&self, event: &WinitKeyEvent) {
        let key = match &event.logical_key {
            WinitKey::Character(text) => Some(Key::Character(text.to_string())),
            WinitKey::Named(WinitNamedKey::Space) => Some(Key::Character(" ".to_owned())),
            WinitKey::Named(named) => map_named_key(*named).map(Key::Named),
            _ => None,
        };
        let key_state = match event.state {
            ElementState::Pressed => KeyState::Down,
            ElementState::Released => KeyState::Up,
        };
        let Some(key) = key else {
            return;
        };
        let Some(webview) = self.visible_webview() else {
            return;
        };
        webview.notify_input_event(InputEvent::Keyboard(KeyboardEvent::new_without_event(
            key_state,
            key,
            Code::Unidentified,
            Location::Standard,
            self.modifiers.get(),
            event.repeat,
            false,
        )));
    }

    fn handle_shortcut(self: &Rc<Self>, event: &WinitKeyEvent) -> bool {
        if event.state != ElementState::Pressed {
            return false;
        }
        let mods = self.modifiers.get();
        let ctrl = mods.contains(Modifiers::CONTROL);
        let alt = mods.contains(Modifiers::ALT);
        let shift = mods.contains(Modifiers::SHIFT);
        let physical = event.physical_key;
        let logical = &event.logical_key;

        if ctrl && !alt {
            match physical {
                PhysicalKey::Code(KeyCode::KeyL) => {
                    emit("S2_EVENT shortcut key=ctrl+l".to_owned());
                    self.enter_address_mode();
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyT) => {
                    emit("S2_EVENT shortcut key=ctrl+t".to_owned());
                    self.create_tab(newtab_url(), true, "ctrl_t", false);
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyW) => {
                    emit("S2_EVENT shortcut key=ctrl+w".to_owned());
                    self.close_active_tab("ctrl_w");
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyR) => {
                    emit("S2_EVENT shortcut key=ctrl+r".to_owned());
                    self.reload_active();
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyQ) => {
                    emit("S2_EVENT shortcut key=ctrl+q".to_owned());
                    let _ = self.proxy.send_event(UserEvent::Exit);
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyD) if !shift => {
                    emit("S2_EVENT shortcut key=ctrl+d".to_owned());
                    self.toggle_bookmark();
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyH) if !shift => {
                    emit("S2_EVENT shortcut key=ctrl+h".to_owned());
                    self.open_internal_route("history", "ctrl_h");
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyK) if !shift => {
                    emit("S2_EVENT shortcut key=ctrl+k".to_owned());
                    self.open_internal_route("palette", "ctrl_k");
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyO) if shift => {
                    emit("S2_EVENT shortcut key=ctrl+shift+o".to_owned());
                    self.open_internal_route("bookmarks", "ctrl_shift_o");
                    return true;
                }
                PhysicalKey::Code(KeyCode::Comma) if !shift => {
                    emit("S2_EVENT shortcut key=ctrl+comma".to_owned());
                    self.open_internal_route("settings", "ctrl_comma");
                    return true;
                }
                PhysicalKey::Code(KeyCode::Tab) => {
                    let key = if shift { "ctrl+shift+tab" } else { "ctrl+tab" };
                    emit(format!("S2_EVENT shortcut key={key}"));
                    self.next_tab(if shift { -1 } else { 1 }, key);
                    return true;
                }
                PhysicalKey::Code(code) => {
                    let digit = match code {
                        KeyCode::Digit1 => Some(0),
                        KeyCode::Digit2 => Some(1),
                        KeyCode::Digit3 => Some(2),
                        KeyCode::Digit4 => Some(3),
                        KeyCode::Digit5 => Some(4),
                        KeyCode::Digit6 => Some(5),
                        KeyCode::Digit7 => Some(6),
                        KeyCode::Digit8 => Some(7),
                        KeyCode::Digit9 => Some(8),
                        _ => None,
                    };
                    if let Some(index) = digit {
                        emit(format!("S2_EVENT shortcut key=ctrl+{}", index + 1));
                        self.select_tab(index, "ctrl_digit");
                        return true;
                    }
                }
                _ => {}
            }
        }

        if alt && !ctrl {
            match physical {
                PhysicalKey::Code(KeyCode::ArrowLeft) => {
                    emit("S2_EVENT shortcut key=alt+left".to_owned());
                    self.navigate_history(false);
                    return true;
                }
                PhysicalKey::Code(KeyCode::ArrowRight) => {
                    emit("S2_EVENT shortcut key=alt+right".to_owned());
                    self.navigate_history(true);
                    return true;
                }
                _ => {}
            }
        }

        if !ctrl && !alt {
            match physical {
                PhysicalKey::Code(KeyCode::F5) => {
                    emit("S2_EVENT shortcut key=f5".to_owned());
                    self.reload_active();
                    return true;
                }
                PhysicalKey::Code(KeyCode::F9) => {
                    emit("S2_EVENT shortcut key=f9".to_owned());
                    self.snapshot_active();
                    self.servo.spin_event_loop();
                    return true;
                }
                PhysicalKey::Code(KeyCode::F10) => {
                    emit("S2_EVENT shortcut key=f10".to_owned());
                    self.emit_state();
                    return true;
                }
                _ => {}
            }
        }

        // Respaldo por clave lógica cuando el layout no reporta PhysicalKey::Code.
        if ctrl && !alt {
            if let WinitKey::Character(text) = logical {
                match text.to_ascii_lowercase().as_str() {
                    "l" => {
                        emit("S2_EVENT shortcut key=ctrl+l".to_owned());
                        self.enter_address_mode();
                        return true;
                    }
                    "t" => {
                        emit("S2_EVENT shortcut key=ctrl+t".to_owned());
                        self.create_tab(newtab_url(), true, "ctrl_t", false);
                        return true;
                    }
                    "w" => {
                        emit("S2_EVENT shortcut key=ctrl+w".to_owned());
                        self.close_active_tab("ctrl_w");
                        return true;
                    }
                    "r" => {
                        emit("S2_EVENT shortcut key=ctrl+r".to_owned());
                        self.reload_active();
                        return true;
                    }
                    "q" => {
                        emit("S2_EVENT shortcut key=ctrl+q".to_owned());
                        let _ = self.proxy.send_event(UserEvent::Exit);
                        return true;
                    }
                    "d" if !shift => {
                        emit("S2_EVENT shortcut key=ctrl+d".to_owned());
                        self.toggle_bookmark();
                        return true;
                    }
                    "h" if !shift => {
                        emit("S2_EVENT shortcut key=ctrl+h".to_owned());
                        self.open_internal_route("history", "ctrl_h");
                        return true;
                    }
                    "k" if !shift => {
                        emit("S2_EVENT shortcut key=ctrl+k".to_owned());
                        self.open_internal_route("palette", "ctrl_k");
                        return true;
                    }
                    "o" if shift => {
                        emit("S2_EVENT shortcut key=ctrl+shift+o".to_owned());
                        self.open_internal_route("bookmarks", "ctrl_shift_o");
                        return true;
                    }
                    "," if !shift => {
                        emit("S2_EVENT shortcut key=ctrl+comma".to_owned());
                        self.open_internal_route("settings", "ctrl_comma");
                        return true;
                    }
                    "1" => {
                        self.select_tab(0, "ctrl_digit");
                        return true;
                    }
                    "2" => {
                        self.select_tab(1, "ctrl_digit");
                        return true;
                    }
                    "3" => {
                        self.select_tab(2, "ctrl_digit");
                        return true;
                    }
                    _ => {}
                }
            }
        }

        false
    }
}

impl WebViewDelegate for AppState {
    fn notify_url_changed(&self, webview: WebView, url: Url) {
        let tag = self.webview_tag(&webview);
        emit(format!("S2_EVENT url tab={tag} url={}", abbrev_url(&url)));
        if tag != "addr" {
            let complete_now = matches!(webview.load_status(), LoadStatus::Complete);
            let mut recorded: Option<(usize, usize, String)> = None;
            if let Some(tab_id) = self.tab_id(&webview) {
                let mut tabs = self.tabs.borrow_mut();
                if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == tab_id) {
                    let raw = url.to_string();
                    tab.url = Some(url);
                    // Durante una carga (redirecciones, recarga) se confirma en
                    // LoadStatus::Complete; los cambios SPA (pushState/hash) llegan
                    // con la página ya completa y se registran aquí mismo.
                    if complete_now
                        && is_own_history_url(&raw)
                        && tab.own_record(&raw)
                    {
                        recorded = Some((
                            tab.own_history.len(),
                            tab.own_index,
                            own_history_urls_log(&tab.own_history),
                        ));
                    }
                }
            }
            if let Some((len, index, urls)) = recorded {
                let tab_id = self.tab_id(&webview).unwrap_or(0);
                emit(format!(
                    "S2_EVENT own_history tab={tab_id} action=push current={index} len={len} source=url_changed urls={urls}"
                ));
            }
            self.sync_runtime_tabs();
        }
    }

    fn notify_page_title_changed(&self, webview: WebView, title: Option<String>) {
        let tag = self.webview_tag(&webview);
        if tag == "addr" {
            if let Some(text) = &title {
                if let Some(payload) = text.strip_prefix("S2_ADDR_SUBMIT ") {
                    let _ = self
                        .proxy
                        .send_event(UserEvent::AddrSubmit(payload.to_owned()));
                    return;
                }
                if text.starts_with("S2_ADDR_CANCEL") {
                    let _ = self.proxy.send_event(UserEvent::AddrCancel);
                    return;
                }
                if text.starts_with("S2_ADDR_BAR") {
                    emit("S2_EVENT addr_title ready".to_owned());
                    return;
                }
            }
        }
        let title_text = title.unwrap_or_default();
        if tag != "addr" {
            if let Some(tab_id) = self.tab_id(&webview) {
                {
                    let mut tabs = self.tabs.borrow_mut();
                    if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == tab_id) {
                        tab.title.clone_from(&title_text);
                    }
                }
                if let Some(url) = webview.url() {
                    let raw = url.as_str();
                    if (raw.starts_with("http://") || raw.starts_with("https://"))
                        && !title_text.trim().is_empty()
                    {
                        history::update_title(raw, &title_text);
                        bookmarks::update_title(raw, &title_text);
                        emit(format!(
                            "S2_EVENT history_title tab={tab_id} url={} title={}",
                            json_escape(raw),
                            json_escape(&title_text)
                        ));
                    }
                }
            }
            self.sync_runtime_tabs();
        }
        emit(format!("S2_EVENT title tab={tag} {title_text}"));
    }

    fn notify_load_status_changed(&self, webview: WebView, status: LoadStatus) {
        let tag = self.webview_tag(&webview);
        emit(format!("S2_EVENT load tab={tag} status={status:?}"));
        if tag == "addr" {
            if matches!(status, LoadStatus::Complete) {
                emit("S2_EVENT addr_ready".to_owned());
            }
            return;
        }
        let Some(tab_id) = self.tab_id(&webview) else {
            self.sync_runtime_tabs();
            return;
        };
        let url_raw = webview.url().map(|url| url.to_string()).unwrap_or_default();
        let is_web = url_raw.starts_with("http://") || url_raw.starts_with("https://");
        let mut restore: Option<String> = None;
        let mut suppress_history = false;
        if matches!(status, LoadStatus::Complete) {
            let mut tabs = self.tabs.borrow_mut();
            if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == tab_id) {
                suppress_history = std::mem::take(&mut tab.suppress_history_once);
                if let Some(snapshot) = tab.restore_pending.take() {
                    restore = Some(snapshot);
                    tab.snapshot = None;
                }
            }
        }
        if matches!(status, LoadStatus::Complete) {
            if is_own_history_url(&url_raw) {
                let mut recorded: Option<(usize, usize, String)> = None;
                {
                    let mut tabs = self.tabs.borrow_mut();
                    if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == tab_id)
                        && tab.own_record(&url_raw)
                    {
                        recorded = Some((
                            tab.own_history.len(),
                            tab.own_index,
                            own_history_urls_log(&tab.own_history),
                        ));
                    }
                }
                if let Some((len, index, urls)) = recorded {
                    emit(format!(
                        "S2_EVENT own_history tab={tab_id} action=push current={index} len={len} source=complete urls={urls}"
                    ));
                }
            }
            if is_web && !suppress_history {
                let title = webview.page_title().unwrap_or_default();
                history::record(&url_raw, &title);
                emit(format!(
                    "S2_EVENT history_record tab={tab_id} url={} title={}",
                    json_escape(&url_raw),
                    json_escape(&title)
                ));
            }
            if let Some(snapshot) = restore {
                let script = page_state::restore_script(&snapshot);
                emit(format!(
                    "S2_EVENT tab_restore tab={tab_id} url={} snapshot_bytes={} script_bytes={}",
                    json_escape(&url_raw),
                    snapshot.len(),
                    script.len()
                ));
                webview.evaluate_javascript(script, move |result| {
                    emit(format!(
                        "S2_EVAL tab={tab_id} restore {}",
                        format_js_result(&result)
                    ));
                });
            }
        }
        if matches!(status, LoadStatus::HeadParsed) && is_web {
            self.inject_shields(&webview, tab_id, &url_raw, status);
        }
        if self.config.post_load_js.is_some()
            && !self.post_load_done.get()
            && matches!(status, LoadStatus::Complete | LoadStatus::Stopped)
            && self
                .active_tab()
                .is_some_and(|(active_id, _, _)| active_id == tab_id)
        {
            self.post_load_done.set(true);
            let _ = self.proxy.send_event(UserEvent::PostLoad { tab_id });
        }
        self.sync_runtime_tabs();
    }

    fn notify_history_changed(&self, webview: WebView, entries: Vec<Url>, current: usize) {
        let tag = self.webview_tag(&webview);
        let mut synced: Option<(usize, usize, String)> = None;
        let mut tab_id_for_log: Option<u32> = None;
        if let Some(tab_id) = self.tab_id(&webview) {
            tab_id_for_log = Some(tab_id);
            let mut tabs = self.tabs.borrow_mut();
            if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == tab_id) {
                tab.history_entries = entries.clone();
                tab.history_index = current;
                // Si el historial nativo coincide exactamente con la pila propia
                // (p. ej. history.back() lanzado por JS en la página), sincronizar
                // el índice sin crear duplicados. Tras dormir/despertar o
                // restaurar, el nativo solo tiene la entrada actual y no coincide.
                let same = tab.own_history.len() == entries.len()
                    && tab
                        .own_history
                        .iter()
                        .zip(entries.iter())
                        .all(|(own, native)| own == native.as_str());
                if same && current < tab.own_history.len() && tab.own_index != current {
                    tab.own_index = current;
                    if let Some(native_current) = entries.get(current) {
                        tab.url = Some(native_current.clone());
                    }
                    synced = Some((
                        tab.own_history.len(),
                        current,
                        own_history_urls_log(&tab.own_history),
                    ));
                }
            }
        }
        if let Some((len, index, urls)) = synced {
            emit(format!(
                "S2_EVENT own_history tab={} action=sync current={index} len={len} source=native_history urls={urls}",
                tab_id_for_log.unwrap_or(0)
            ));
        }
        let urls: Vec<String> = entries
            .iter()
            .map(|entry| {
                let url = abbrev_url(entry);
                if url.contains(',') || url.contains(' ') {
                    format!("<{url}>")
                } else {
                    url
                }
            })
            .collect();
        emit(format!(
            "S2_EVENT history tab={tag} current={current} len={} urls={}",
            entries.len(),
            urls.join(",")
        ));
    }

    fn notify_new_frame_ready(&self, _webview: WebView) {
        self.window.request_redraw();
    }

    fn notify_closed(&self, webview: WebView) {
        let tag = self.webview_tag(&webview);
        emit(format!("S2_EVENT webview_closed tab={tag}"));
    }

    fn notify_crashed(&self, webview: WebView, reason: String, backtrace: Option<String>) {
        let tag = self.webview_tag(&webview);
        emit(format!(
            "S2_EVENT crash tab={tag} reason={} backtrace={:?}",
            json_escape(&reason),
            backtrace
        ));
    }

    fn show_console_message(&self, webview: WebView, level: ConsoleLogLevel, message: String) {
        let tag = self.webview_tag(&webview);
        emit(format!("S2_CONSOLE tab={tag} level={level:?} {message}"));
        if let Some(payload) = message.strip_prefix("S2C_PALETTE_ACTION ") {
            let is_palette = webview
                .url()
                .is_some_and(|url| url.scheme() == "jupiter" && url.host_str() == Some("palette"));
            if is_palette {
                let _ = self
                    .proxy
                    .send_event(UserEvent::PaletteAction(payload.trim().to_owned()));
            }
            return;
        }
        if let Some(payload) = message.strip_prefix("__JUPITER_COSMETIC__:") {
            let Some(tab_id) = self.tab_id(&webview) else {
                return;
            };
            let Some(shields) = SHIELDS.get() else {
                return;
            };
            let Some(url) = webview.url() else {
                return;
            };
            let Some((classes, ids)) = payload.split_once('|') else {
                return;
            };
            let css = shields.generic_hide_css(url.as_str(), classes, ids);
            if !css.is_empty() {
                let bytes = css.len();
                emit(format!(
                    "S2_EVENT shields_cosmetic tab={tab_id} css_bytes={bytes}"
                ));
                let script = shields::build_apply_css_js("jup-shields-generic", &css);
                webview.evaluate_javascript(script, move |result| {
                    if let Err(error) = result {
                        emit(format!(
                            "S2_EVENT shields_cosmetic_error tab={tab_id} error={error:?}"
                        ));
                    }
                });
            }
        }
    }

    fn load_web_resource(&self, webview: WebView, load: WebResourceLoad) {
        let (url, method, source, resource_type) = {
            let request = load.request();
            let url = request.url.as_str().to_string();
            let method = request.method.as_str().to_string();
            let source = request
                .referrer_url
                .as_ref()
                .map(|referrer| referrer.as_str().to_string())
                .or_else(|| webview.url().map(|current| current.to_string()))
                .unwrap_or_default();
            let destination = format!("{:?}", request.destination).to_ascii_lowercase();
            (
                url,
                method,
                source,
                destination_resource_type(&destination),
            )
        };
        let Some(shields) = SHIELDS.get() else {
            return;
        };
        if !shields.should_block(&url, &source, resource_type, &method) {
            return;
        }
        let tag = self.webview_tag(&webview);
        let site = shields::site_of(&source);
        emit(format!(
            "S2_EVENT shields_block tab={tag} type={resource_type} url={} site={} method={method} total={}",
            json_escape(&abbrev_url_str(&url)),
            json_escape(&site),
            shields.total_blocked()
        ));
        let response_url = load.request().url.clone().into_url();
        let _ = load
            .intercept(WebResourceResponse::new(response_url))
            .cancel();
    }

    fn request_create_new(&self, parent_webview: WebView, request: CreateNewWebViewRequest) {
        emit("S2_EVENT popup_request".to_owned());
        let webview = request
            .builder(self.rendering_context.clone())
            .delegate(parent_webview.delegate())
            .user_content_manager(self.user_content_manager.clone())
            .hidpi_scale_factor(Scale::new(self.window.scale_factor() as f32))
            .build();
        self.pending_tabs.borrow_mut().push(webview);
        let _ = self.proxy.send_event(UserEvent::AdoptPendingTabs);
    }
}

enum App {
    Initial(Waker),
    Running(Rc<AppState>),
}

impl App {
    fn new(event_loop: &EventLoop<UserEvent>) -> Self {
        Self::Initial(Waker::new(event_loop))
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Self::Initial(waker) = self {
            let config = match parse_args() {
                Ok(config) => config,
                Err(error) => {
                    eprintln!("S2_ERROR {error}");
                    event_loop.exit();
                    return;
                }
            };

            let display_handle = event_loop
                .display_handle()
                .expect("No se pudo obtener DisplayHandle");
            let window_attributes = Window::default_attributes()
                .with_title("Jupiter Servo S2")
                .with_inner_size(PhysicalSize::new(config.width, config.height));
            let window = event_loop
                .create_window(window_attributes)
                .expect("No se pudo crear la ventana winit");
            window.set_ime_allowed(true);
            let window_handle = window
                .window_handle()
                .expect("No se pudo obtener WindowHandle");

            let rendering_context = Rc::new(
                WindowRenderingContext::new(display_handle, window_handle, window.inner_size())
                    .expect("No se pudo crear WindowRenderingContext (GL/EGL)"),
            );
            let _ = rendering_context.make_current();

            let mut opts = Opts::default();
            opts.multiprocess = config.multiprocess;
            let mut preferences = Preferences::default();
            preferences.network_http_proxy_uri = String::new();
            preferences.network_https_proxy_uri = String::new();
            // S4b: WebGL2 y WebGPU son features de compilación de Servo 0.9.0
            // con prefs desactivadas por defecto; se activan aquí explícitamente
            // (WebGL1 no tiene pref y depende solo de la feature `webgl`).
            preferences.dom_webgl2_enabled = true;
            preferences.dom_webgpu_enabled = true;

            let runtime = Arc::new(JupiterRuntime::default());
            let mut protocols = ProtocolRegistry::with_internal_protocols();
            protocols
                .register(
                    "jupiter",
                    JupiterProtocol {
                        runtime: Arc::clone(&runtime),
                    },
                )
                .expect("registro del esquema jupiter://");

            let servo = ServoBuilder::default()
                .opts(opts)
                .preferences(preferences)
                .event_loop_waker(waker.clone_box())
                .protocol_registry(protocols)
                .build();
            servo.setup_logging();

            let user_content_manager = Rc::new(UserContentManager::new(&servo));
            user_content_manager.add_script(Rc::new(UserScript::from(youtube_user_script())));

            let core_cfg = core_config::load();
            sync_shields_from_config(&core_cfg);
            emit(format!(
                "S2_EVENT config_loaded path={} data_dir={} accent={} page_theme={} search_engine={} memory_saver={} sleep_after_secs={} shields_enabled={}",
                core_config::data_dir().join("config.txt").display(),
                core_config::data_dir().display(),
                core_cfg.accent,
                core_cfg.page_theme,
                core_cfg.search_engine,
                core_cfg.memory_saver,
                core_cfg.sleep_after_secs,
                core_cfg.shields_enabled
            ));

            let mut initial_tabs: Vec<(Url, &'static str, bool, Option<(Vec<String>, usize)>)> =
                Vec::new();
            let mut restore_active = 0usize;
            let history_path = session_history_path();
            let restored_history: HashMap<usize, (Vec<String>, usize)> =
                if config.restore_session {
                    std::fs::read_to_string(&history_path)
                        .ok()
                        .map(|text| parse_session_history(&text))
                        .unwrap_or_default()
                } else {
                    HashMap::new()
                };
            if config.restore_session {
                match core_config::read_session() {
                    Some(session) => {
                        for (session_index, tab) in session.tabs.iter().enumerate() {
                            match Url::parse(&tab.url) {
                                Ok(url) => {
                                    let history = restored_history.get(&session_index).cloned();
                                    initial_tabs.push((
                                        url,
                                        "restore_session",
                                        tab.keep_awake,
                                        history,
                                    ))
                                }
                                Err(error) => emit(format!(
                                    "S2_WARN session_url_invalid url={} error={}",
                                    json_escape(&tab.url),
                                    json_escape(&error.to_string())
                                )),
                            }
                        }
                        if !initial_tabs.is_empty() {
                            restore_active = session.active.min(initial_tabs.len() - 1);
                            emit(format!(
                                "S2_EVENT session_restore tabs={} active={} path={}",
                                initial_tabs.len(),
                                restore_active,
                                core_config::session_file().display()
                            ));
                        } else {
                            emit(format!(
                                "S2_EVENT session_empty path={}",
                                core_config::session_file().display()
                            ));
                        }
                    }
                    None => emit(format!(
                        "S2_EVENT session_missing path={}",
                        core_config::session_file().display()
                    )),
                }
                let restored_histories = initial_tabs
                    .iter()
                    .filter(|(_, _, _, history)| history.is_some())
                    .count();
                let restored_entries: usize = initial_tabs
                    .iter()
                    .filter_map(|(_, _, _, history)| history.as_ref().map(|(stack, _)| stack.len()))
                    .sum();
                emit(format!(
                    "S2_EVENT session_history_restore tabs={} entries={} path={}",
                    restored_histories,
                    restored_entries,
                    history_path.display()
                ));
            }
            if initial_tabs.is_empty() {
                let base_url = config.url.clone().unwrap_or_else(newtab_url);
                for _ in 0..config.tabs {
                    initial_tabs.push((base_url.clone(), "initial", false, None));
                }
                restore_active = 0;
            }
            let tabs = initial_tabs.len();

            let proxy = waker.0.clone();
            let app_state = Rc::new(AppState {
                window,
                servo,
                rendering_context,
                user_content_manager,
                tabs: RefCell::new(Vec::new()),
                active: Cell::new(None),
                address: RefCell::new(None),
                pending_tabs: RefCell::new(Vec::new()),
                next_tab_id: Cell::new(0),
                pointer: Cell::new(DevicePoint::new(0.0, 0.0)),
                modifiers: Cell::new(Modifiers::empty()),
                config: config.clone(),
                proxy,
                post_load_done: Cell::new(false),
                runtime,
                window_title: RefCell::new("Jupiter Servo S2".to_owned()),
                sleep_override: config.sleep_override,
            });

            emit(format!(
                "S2_EVENT window_ready pid={} size={}x{} tabs={} multiprocess={} restore_session={}",
                std::process::id(),
                config.width,
                config.height,
                tabs,
                config.multiprocess,
                config.restore_session
            ));

            for (index, (url, reason, keep_awake, history)) in
                initial_tabs.into_iter().enumerate()
            {
                app_state.create_tab_with_history(
                    url,
                    index == restore_active,
                    reason,
                    keep_awake,
                    history,
                );
            }

            if config.exit_after_secs.is_some() || config.sleep_override != Some(0) {
                let exit_after = config.exit_after_secs;
                let sleep_timer = config.sleep_override != Some(0);
                let exit_proxy = app_state.proxy.clone();
                std::thread::spawn(move || {
                    let start = Instant::now();
                    loop {
                        std::thread::sleep(Duration::from_millis(250));
                        if let Some(seconds) = exit_after
                            && start.elapsed() >= Duration::from_secs(seconds)
                        {
                            let _ = exit_proxy.send_event(UserEvent::Exit);
                            break;
                        }
                        if sleep_timer
                            && exit_proxy.send_event(UserEvent::SleepTick).is_err()
                        {
                            break;
                        }
                    }
                });
            }

            *self = Self::Running(app_state);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        let Self::Running(state) = self else {
            return;
        };
        state.servo.spin_event_loop();
        match event {
            UserEvent::Wake => {}
            UserEvent::Exit => event_loop.exit(),
            UserEvent::PostLoad { tab_id } => {
                let script = state.config.post_load_js.clone();
                if let Some(script) = script {
                    let webview = {
                        let tabs = state.tabs.borrow();
                        tabs.iter()
                            .find(|tab| tab.id == tab_id)
                            .and_then(|tab| tab.webview.clone())
                    };
                    if let Some(webview) = webview {
                        webview.evaluate_javascript(script, move |result| {
                            emit(format!(
                                "S2_EVAL tab={tab_id} post_load {}",
                                format_js_result(&result)
                            ));
                        });
                    }
                }
                state.servo.spin_event_loop();
            }
            UserEvent::AddrSubmit(payload) => {
                state.submit_address(&payload);
            }
            UserEvent::AddrCancel => {
                state.cancel_address_mode();
            }
            UserEvent::AdoptPendingTabs => {
                let pending: Vec<WebView> = state.pending_tabs.borrow_mut().drain(..).collect();
                for webview in pending {
                    state.push_existing_tab(webview, true, "window_open", None);
                }
                state.servo.spin_event_loop();
            }
            UserEvent::SleepTick => {
                state.check_sleep_timers();
                state.servo.spin_event_loop();
            }
            UserEvent::PaletteAction(payload) => {
                let mut parts = payload.split_whitespace();
                let action = parts.next().unwrap_or("");
                match action {
                    "activate" => {
                        let tab_id = parts.next().and_then(|value| value.parse::<u32>().ok());
                        match tab_id {
                            Some(tab_id) => {
                                let index = state
                                    .tabs
                                    .borrow()
                                    .iter()
                                    .position(|tab| tab.id == tab_id);
                                if let Some(index) = index {
                                    emit(format!(
                                        "S2_EVENT palette_action action=activate tab={tab_id} ok=true"
                                    ));
                                    state.activate_index(index, "palette_activate");
                                } else {
                                    emit(format!(
                                        "S2_EVENT palette_action action=activate tab={tab_id} ok=false reason=not_found"
                                    ));
                                }
                            }
                            None => emit(
                                "S2_EVENT palette_action action=activate ok=false reason=bad_tab"
                                    .to_owned(),
                            ),
                        }
                    }
                    "newtab" => {
                        emit("S2_EVENT palette_action action=newtab ok=true".to_owned());
                        state.create_tab(newtab_url(), true, "palette_newtab", false);
                    }
                    "bookmarks-bar" => emit(
                        "S2_EVENT palette_action action=bookmarks-bar ok=false reason=sin_barra_marcadores"
                            .to_owned(),
                    ),
                    other => emit(format!(
                        "S2_EVENT palette_action action={} ok=false reason=unknown",
                        json_escape(other)
                    )),
                }
                state.servo.spin_event_loop();
            }
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Romper todos los ciclos AppState <-> WebViewDelegate (cada WebView
        // guarda Rc<AppState> como delegate y AppState guarda las WebView) para
        // que ServoInner::drop se ejecute y no haya SIGSEGV en destructores de
        // SpiderMonkey.
        if let Self::Running(state) = self {
            state.save_session("exit");
            state.address.borrow_mut().take();
            state.pending_tabs.borrow_mut().clear();
            state.tabs.borrow_mut().clear();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Self::Running(state) = self else {
            return;
        };
        let state = Rc::clone(state);
        state.servo.spin_event_loop();

        match event {
            WindowEvent::CloseRequested => {
                emit("S2_EVENT close_requested".to_owned());
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                state.rendering_context.resize(new_size);
                {
                    let tabs = state.tabs.borrow();
                    for tab in tabs.iter() {
                        if let Some(webview) = tab.webview.as_ref() {
                            webview.resize(new_size);
                        }
                    }
                }
                if let Some(overlay) = state.address.borrow().as_ref() {
                    overlay.resize(new_size);
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::RedrawRequested => {
                if let Some(webview) = state.visible_webview() {
                    webview.paint();
                }
                state.rendering_context.present();
            }
            WindowEvent::CursorMoved { position, .. } => {
                state
                    .pointer
                    .set(DevicePoint::new(position.x as f32, position.y as f32));
                if let Some(webview) = state.visible_webview() {
                    webview.notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(
                        state.pointer.get().into(),
                    )));
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::MouseInput {
                state: button_state,
                button,
                ..
            } => {
                let action = match button_state {
                    ElementState::Pressed => MouseButtonAction::Down,
                    ElementState::Released => MouseButtonAction::Up,
                };
                let button = map_mouse_button(button);
                if let Some(webview) = state.visible_webview() {
                    webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(
                        action,
                        button,
                        state.pointer.get().into(),
                    )));
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy, mode) = match delta {
                    MouseScrollDelta::LineDelta(dx, dy) => {
                        ((dx * 76.0) as f64, (dy * 76.0) as f64, WheelMode::DeltaLine)
                    }
                    MouseScrollDelta::PixelDelta(PhysicalPosition { x, y }) => {
                        (x, y, WheelMode::DeltaPixel)
                    }
                };
                if let Some(webview) = state.visible_webview() {
                    webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(
                        WheelDelta {
                            x: dx,
                            y: dy,
                            z: 0.0,
                            mode,
                        },
                        state.pointer.get().into(),
                        state.modifiers.get(),
                    )));
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                state.modifiers.set(map_modifiers(modifiers.state()));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if state.address_open() {
                    state.forward_key(&event);
                } else if state.handle_shortcut(&event) {
                    // atajo consumido por el shell
                } else {
                    state.forward_key(&event);
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::Ime(winit::event::Ime::Commit(text)) => {
                if let Some(webview) = state.visible_webview() {
                    webview.notify_input_event(InputEvent::Ime(ImeEvent::Commit(text)));
                }
                state.servo.spin_event_loop();
            }
            _ => {}
        }
    }
}

fn map_modifiers(modifiers: ModifiersState) -> Modifiers {
    let mut out = Modifiers::empty();
    if modifiers.shift_key() {
        out |= Modifiers::SHIFT;
    }
    if modifiers.control_key() {
        out |= Modifiers::CONTROL;
    }
    if modifiers.alt_key() {
        out |= Modifiers::ALT;
    }
    if modifiers.super_key() {
        out |= Modifiers::META;
    }
    out
}

fn map_mouse_button(button: WinitMouseButton) -> ServoMouseButton {
    match button {
        WinitMouseButton::Left => ServoMouseButton::Primary,
        WinitMouseButton::Right => ServoMouseButton::Secondary,
        WinitMouseButton::Middle => ServoMouseButton::Auxiliary,
        WinitMouseButton::Back => ServoMouseButton::Back,
        WinitMouseButton::Forward => ServoMouseButton::Forward,
        WinitMouseButton::Other(value) => ServoMouseButton::Other(value),
    }
}

fn map_named_key(key: WinitNamedKey) -> Option<ServoNamedKey> {
    use ServoNamedKey as S;
    use WinitNamedKey as W;
    Some(match key {
        W::Alt => S::Alt,
        W::AltGraph => S::AltGraph,
        W::CapsLock => S::CapsLock,
        W::Control => S::Control,
        W::Shift => S::Shift,
        W::Meta | W::Super => S::Meta,
        W::Enter => S::Enter,
        W::Tab => S::Tab,
        W::ArrowDown => S::ArrowDown,
        W::ArrowLeft => S::ArrowLeft,
        W::ArrowRight => S::ArrowRight,
        W::ArrowUp => S::ArrowUp,
        W::End => S::End,
        W::Home => S::Home,
        W::PageDown => S::PageDown,
        W::PageUp => S::PageUp,
        W::Backspace => S::Backspace,
        W::Delete => S::Delete,
        W::Insert => S::Insert,
        W::Escape => S::Escape,
        _ => return None,
    })
}

fn format_js_result(result: &Result<JSValue, JavaScriptEvaluationError>) -> String {
    match result {
        Ok(value) => format_js_value(value),
        Err(error) => format!("ERROR {error:?}"),
    }
}

fn format_js_value(value: &JSValue) -> String {
    match value {
        JSValue::Undefined => "undefined".to_owned(),
        JSValue::Null => "null".to_owned(),
        JSValue::Boolean(value) => value.to_string(),
        JSValue::Number(value) => value.to_string(),
        JSValue::String(value) => value.clone(),
        JSValue::Element(value)
        | JSValue::ShadowRoot(value)
        | JSValue::Frame(value)
        | JSValue::Window(value) => value.clone(),
        JSValue::Array(values) => {
            let inner: Vec<String> = values.iter().map(format_js_value).collect();
            format!("[{}]", inner.join(","))
        }
        JSValue::Object(map) => {
            let inner: Vec<String> = map
                .iter()
                .map(|(key, value)| format!("\"{key}\":{}", format_js_value(value)))
                .collect();
            format!("{{{}}}", inner.join(","))
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // En modo multiproceso, Servo relanza este ejecutable con este argumento.
    let raw_args: Vec<String> = env::args().collect();
    if let Some(index) = raw_args.iter().position(|arg| arg == "--content-process") {
        if let Some(token) = raw_args.get(index + 1) {
            servo::run_content_process(token.clone());
            return Ok(());
        }
    }

    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .ok();

    if let Err(error) = parse_args() {
        eprintln!("S2_ERROR {error}");
        std::process::exit(2);
    }

    emit(format!("S2_EVENT process_start pid={}", std::process::id()));

    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = App::new(&event_loop);
    Ok(event_loop.run_app(&mut app)?)
}
