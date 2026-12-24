//! PoC experimental de Jupiter Rust con WebKitGTK (Linux).
//!
//! Ventana GTK3 mínima con un `WebView` de WebKitGTK 4.1 ocupando toda la ventana,
//! script de usuario (cosméticos de prueba), atajos básicos, inspector (F12), perfil
//! persistente o temporal y log con marcas de tiempo para medir el arranque.
//!
//! IMPORTANTE: este crate se escribió en Windows sin poder compilarlo contra
//! WebKitGTK/GTK. La API se contrastó con el código fuente de `webkit2gtk 2.0.2`
//! y `gtk 0.18.2`; si el sistema tiene otra versión de Linux, revisar README.md.

use std::cell::{Cell, RefCell};
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk::{Window, WindowType};
use webkit2gtk::{
    HardwareAccelerationPolicy, LoadEvent, NavigationPolicyDecision, NavigationPolicyDecisionExt,
    PolicyDecisionExt, PolicyDecisionType, SettingsExt, URIRequestExt, UserContentInjectedFrames,
    UserContentManager, UserContentManagerExt, UserScript, UserScriptInjectionTime, WebContext,
    WebInspectorExt, WebView, WebViewExt, WebViewExtManual, WebsiteDataManager,
};

/// Script de usuario mínimo (equivalente al `AddScriptToExecuteOnDocumentCreated`
/// de la PoC de WebView2). Marca la inicialización y oculta cosméticos de prueba.
const COSMETIC_USER_SCRIPT: &str = r#"
(() => {
  window.__JUPITER_WK_INIT__ = 1;
  const style = document.createElement('style');
  style.id = 'jupiter-wk-cosmetic';
  style.textContent = '#AC_ad, #cookie-banner, .ad-slot { display: none !important; }';
  const inject = () => {
    const parent = document.head || document.documentElement;
    if (parent) {
      parent.appendChild(style);
    } else {
      document.addEventListener('DOMContentLoaded', inject, { once: true });
    }
  };
  inject();
})();
"#;

/// Script de usuario para forzar H.264 en YouTube: oculta VP9/AV1/HEVC a
/// `MediaSource.isTypeSupported` y `mediaCapabilities.decodingInfo` para que el
/// reproductor elija `avc1` (decodificable por VA-API `vah264dec` en esta GPU).
const FORCE_H264_USER_SCRIPT: &str = r#"
(() => {
  try {
    if (window.__JUPITER_FORCE_H264__) return;
    window.__JUPITER_FORCE_H264__ = 1;
    const reject = /vp0?9|av01|hev1|hvc1|dvh1|dvhe/i;
    if (window.MediaSource && MediaSource.isTypeSupported) {
      const orig = MediaSource.isTypeSupported.bind(MediaSource);
      MediaSource.isTypeSupported = function (type) {
        return reject.test(String(type)) ? false : orig(type);
      };
    }
    if (navigator.mediaCapabilities && navigator.mediaCapabilities.decodingInfo) {
      const origDec = navigator.mediaCapabilities.decodingInfo.bind(navigator.mediaCapabilities);
      navigator.mediaCapabilities.decodingInfo = function (cfg) {
        const ct = cfg && cfg.video ? String(cfg.video.contentType || '') : '';
        if (reject.test(ct)) {
          return Promise.resolve({ supported: false, smooth: false, powerEfficient: false });
        }
        return origDec(cfg);
      };
    }
  } catch (e) {}
})();
"#;

/// Sonda JS para páginas con `<video>` (YouTube): estado del elemento y, si existe
/// el reproductor de YouTube (`#movie_player`), su estado y estadísticas para nerds.
const MEDIA_PROBE_JS: &str = r#"(function(){
  try {
    var out = { href: location.href, title: document.title };
    var v = document.querySelector('video');
    if (!v) { out.video = null; return JSON.stringify(out); }
    var q = v.getVideoPlaybackQuality ? v.getVideoPlaybackQuality() : null;
    out.paused = v.paused;
    out.ended = v.ended;
    out.readyState = v.readyState;
    out.networkState = v.networkState;
    out.currentTime = Math.round(v.currentTime * 100) / 100;
    out.duration = isFinite(v.duration) ? Math.round(v.duration * 10) / 10 : -1;
    out.videoWidth = v.videoWidth;
    out.videoHeight = v.videoHeight;
    out.muted = v.muted;
    out.volume = v.volume;
    out.buffered = v.buffered.length ? Math.round(v.buffered.end(v.buffered.length - 1) * 10) / 10 : 0;
    out.dropped = q ? q.droppedVideoFrames : -1;
    out.total = q ? q.totalVideoFrames : -1;
    out.error = v.error ? (v.error.code + ':' + v.error.message) : null;
    var p = document.getElementById('movie_player');
    if (p) {
      try { out.playerState = p.getPlayerState(); } catch (e) {}
      try { out.videoData = p.getVideoData(); } catch (e) {}
      try { out.stats = p.getStatsForNerds(); } catch (e) {}
    }
    return JSON.stringify(out);
  } catch (e) { return 'PROBE_EXCEPTION ' + e; }
})()"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HwAccel {
    Auto,
    Always,
    Never,
}

impl HwAccel {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "auto" | "on-demand" | "ondemand" => Some(Self::Auto),
            "always" | "siempre" => Some(Self::Always),
            "never" | "nunca" => Some(Self::Never),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Auto => "on-demand (auto)",
            Self::Always => "always",
            Self::Never => "never",
        }
    }

    fn policy(self) -> HardwareAccelerationPolicy {
        match self {
            Self::Auto => HardwareAccelerationPolicy::OnDemand,
            Self::Always => HardwareAccelerationPolicy::Always,
            Self::Never => HardwareAccelerationPolicy::Never,
        }
    }
}

struct Options {
    url: Option<String>,
    user_data: Option<PathBuf>,
    temp_profile: bool,
    log_path: Option<PathBuf>,
    maximized: bool,
    fullscreen: bool,
    hw_accel: HwAccel,
    cosmetic: bool,
    force_h264: bool,
    window_size: Option<(i32, i32)>,
    media_probe: bool,
    smoke: Option<u32>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            url: None,
            user_data: None,
            temp_profile: false,
            log_path: None,
            maximized: false,
            fullscreen: false,
            hw_accel: HwAccel::Auto,
            cosmetic: true,
            force_h264: false,
            window_size: None,
            media_probe: false,
            smoke: None,
        }
    }
}

impl Options {
    fn parse<I: Iterator<Item = String>>(mut args: I) -> Result<Self, String> {
        let mut opts = Options::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--url" => {
                    opts.url = Some(next_value(&mut args, "--url")?);
                }
                "--user-data" => {
                    opts.user_data = Some(PathBuf::from(next_value(&mut args, "--user-data")?));
                }
                "--temp-profile" | "--perfil-temporal" => {
                    opts.temp_profile = true;
                }
                "--log" => {
                    opts.log_path = Some(PathBuf::from(next_value(&mut args, "--log")?));
                }
                "--maximized" => {
                    opts.maximized = true;
                }
                "--fullscreen" | "--pantalla-completa" => {
                    opts.fullscreen = true;
                }
                "--hw-accel" => {
                    let value = next_value(&mut args, "--hw-accel")?;
                    opts.hw_accel = HwAccel::parse(&value).ok_or_else(|| {
                        format!(
                            "valor inválido para --hw-accel: '{value}' (usa auto|always|never)"
                        )
                    })?;
                }
                "--no-cosmetic" => {
                    opts.cosmetic = false;
                }
                "--window-size" => {
                    let value = next_value(&mut args, "--window-size")?;
                    let (w, h) = value
                        .split_once(['x', 'X'])
                        .ok_or_else(|| format!("valor inválido para --window-size: '{value}' (usa ANCHOxALTO)"))?;
                    let w: i32 = w
                        .parse()
                        .map_err(|_| format!("ancho inválido en --window-size: '{value}'"))?;
                    let h: i32 = h
                        .parse()
                        .map_err(|_| format!("alto inválido en --window-size: '{value}'"))?;
                    if !(320..=7680).contains(&w) || !(240..=4320).contains(&h) {
                        return Err("--window-size fuera de rango (ancho 320..7680, alto 240..4320)".to_string());
                    }
                    opts.window_size = Some((w, h));
                }
                "--force-h264" => {
                    opts.force_h264 = true;
                }
                "--media-probe" => {
                    opts.media_probe = true;
                }
                "--smoke" | "--auto-close" => {
                    let value = next_value(&mut args, "--smoke")?;
                    let seconds: u32 = value
                        .parse()
                        .map_err(|_| format!("valor inválido para --smoke: '{value}'"))?;
                    if !(1..=3600).contains(&seconds) {
                        return Err("--smoke debe estar entre 1 y 3600 segundos".to_string());
                    }
                    opts.smoke = Some(seconds);
                }
                other if other.starts_with('-') => {
                    return Err(format!("opción desconocida: {other}"));
                }
                positional => {
                    if opts.url.is_none() {
                        opts.url = Some(positional.to_string());
                    } else {
                        return Err(format!("argumento de más: {positional}"));
                    }
                }
            }
        }
        Ok(opts)
    }
}

fn next_value<I: Iterator<Item = String>>(args: &mut I, flag: &str) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("falta el valor de {flag}"))
}

fn print_usage() {
    println!(
        "Jupiter WebKitGTK PoC (experimental, Linux)

Uso:
  jupiter-webkitgtk-poc [URL] [opciones]

Opciones:
  --url <URL>              URL inicial (o primer argumento posicional).
  --user-data <DIR>        Perfil persistente en DIR (por defecto ~/.local/share/jupiter-webkitgtk-poc).
  --temp-profile           Contexto efímero en memoria (sin datos en disco; ideal para medir).
  --log <ARCHIVO>          Escribe marcas de tiempo (ms desde el inicio) en ARCHIVO.
  --maximized              Arranca maximizada.
  --fullscreen             Arranca en pantalla completa.
  --hw-accel <modo>        auto|always|never (política de aceleración de WebKitGTK).
  --no-cosmetic            No inyecta el script cosmético de prueba.
  --window-size <WxH>      Tamaño inicial de ventana (por defecto 1280x860).
  --force-h264             Oculta VP9/AV1/HEVC a MediaSource para forzar H.264 (VA-API).
  --media-probe            Sondea cada 2 s el <video> (YouTube: estado, códec, frames).
  --smoke <SEGUNDOS>       Autocierre limpio tras N segundos (1..3600); útil para smoke tests.
  -h, --help               Muestra esta ayuda.

Sin URL abre una fixture interna con anuncios y banner de cookies.
Atajos: F5 recargar, F11 pantalla completa, F12 DevTools, Alt+Izq/Atrás, Alt+Der/Adelante,
Ctrl+Q salir."
    );
}

struct Log {
    start: Instant,
    file: RefCell<Option<File>>,
}

impl Log {
    fn new(path: Option<&PathBuf>, start: Instant) -> Self {
        let file = match path {
            Some(path) => {
                if let Some(parent) = path.parent() {
                    if !parent.as_os_str().is_empty() {
                        let _ = fs::create_dir_all(parent);
                    }
                }
                match OpenOptions::new().create(true).append(true).open(path) {
                    Ok(file) => Some(file),
                    Err(err) => {
                        eprintln!(
                            "[wk-poc] no se pudo abrir el log {}: {err}",
                            path.display()
                        );
                        None
                    }
                }
            }
            None => None,
        };
        Self {
            start,
            file: RefCell::new(file),
        }
    }

    fn event(&self, message: &str) {
        let ms = self.start.elapsed().as_millis();
        let line = format!("[+{ms:>7} ms] {message}");
        eprintln!("{line}");
        if let Some(file) = self.file.borrow_mut().as_mut() {
            let _ = writeln!(file, "{line}");
            let _ = file.flush();
        }
    }
}

fn default_data_dir() -> PathBuf {
    if let Some(xdg) = env::var_os("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("jupiter-webkitgtk-poc");
        }
    }
    if let Some(home) = env::var_os("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home).join(".local/share/jupiter-webkitgtk-poc");
        }
    }
    env::temp_dir().join("jupiter-webkitgtk-poc")
}

fn build_context(opts: &Options) -> Result<(WebContext, String), String> {
    if opts.temp_profile {
        return Ok((
            WebContext::new_ephemeral(),
            "efímero (perfil temporal en memoria, sin datos en disco)".to_string(),
        ));
    }

    let data_dir = opts.user_data.clone().unwrap_or_else(default_data_dir);
    let cache_dir = data_dir.join("cache");
    fs::create_dir_all(&data_dir)
        .map_err(|err| format!("no se pudo crear {}: {err}", data_dir.display()))?;
    fs::create_dir_all(&cache_dir)
        .map_err(|err| format!("no se pudo crear {}: {err}", cache_dir.display()))?;

    let manager = WebsiteDataManager::builder()
        .base_data_directory(data_dir.to_string_lossy().to_string())
        .base_cache_directory(cache_dir.to_string_lossy().to_string())
        .build();
    let context = WebContext::with_website_data_manager(&manager);
    Ok((
        context,
        format!(
            "persistente data={} cache={}",
            data_dir.display(),
            cache_dir.display()
        ),
    ))
}

fn main() {
    let start = Instant::now();

    let raw_args: Vec<String> = env::args().skip(1).collect();
    if raw_args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print_usage();
        return;
    }

    let opts = match Options::parse(raw_args.into_iter()) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("[wk-poc] {err}");
            eprintln!("Prueba: jupiter-webkitgtk-poc --help");
            std::process::exit(2);
        }
    };

    let log = Rc::new(Log::new(opts.log_path.as_ref(), start));
    log.event(&format!("INICIO pid={}", std::process::id()));

    if let Err(err) = gtk::init() {
        log.event(&format!("ERROR gtk::init falló: {err}"));
        eprintln!("[wk-poc] no se pudo inicializar GTK: {err}");
        std::process::exit(1);
    }
    log.event("GTK_INIT_OK");

    let (context, profile_desc) = match build_context(&opts) {
        Ok(value) => value,
        Err(err) => {
            log.event(&format!("ERROR contexto: {err}"));
            eprintln!("[wk-poc] {err}");
            std::process::exit(1);
        }
    };
    log.event(&format!("CONTEXTO {profile_desc}"));

    let user_content = UserContentManager::new();
    if opts.cosmetic {
        let script = UserScript::new(
            COSMETIC_USER_SCRIPT,
            UserContentInjectedFrames::AllFrames,
            UserScriptInjectionTime::Start,
            &[],
            &[],
        );
        user_content.add_script(&script);
        log.event("SCRIPT cosmético registrado (#AC_ad, #cookie-banner, .ad-slot)");
    } else {
        log.event("SCRIPT cosmético desactivado (--no-cosmetic)");
    }
    if opts.force_h264 {
        let script = UserScript::new(
            FORCE_H264_USER_SCRIPT,
            UserContentInjectedFrames::AllFrames,
            UserScriptInjectionTime::Start,
            &[],
            &[],
        );
        user_content.add_script(&script);
        log.event("SCRIPT forzar H.264 registrado (VP9/AV1/HEVC ocultos a MediaSource)");
    }

    let web_view: WebView =
        WebView::new_with_context_and_user_content_manager(&context, &user_content);
    let settings = WebViewExt::settings(&web_view).expect("el WebView debe tener Settings");

    settings.set_enable_javascript(true);
    settings.set_enable_developer_extras(true);
    settings.set_enable_fullscreen(true);
    settings.set_enable_webgl(true);
    settings.set_enable_webaudio(true);
    settings.set_enable_media_stream(true);
    settings.set_enable_mediasource(true);
    settings.set_enable_media_capabilities(true);
    settings.set_enable_encrypted_media(true);
    settings.set_enable_media(true);
    settings.set_enable_smooth_scrolling(true);
    settings.set_media_playback_requires_user_gesture(false);
    settings.set_enable_write_console_messages_to_stdout(true);
    settings.set_hardware_acceleration_policy(opts.hw_accel.policy());

    log.event(&format!(
        "WEBVIEW settings ok hw_accel={} media=true mediasource=true eme=true",
        opts.hw_accel.label()
    ));
    log.event(&format!(
        "USER_AGENT {}",
        settings
            .user_agent()
            .map(|ua| ua.to_string())
            .unwrap_or_default()
    ));

    let window = Window::new(WindowType::Toplevel);
    window.set_title("Jupiter WebKitGTK PoC");
    let (win_w, win_h) = opts.window_size.unwrap_or((1280, 860));
    window.set_default_size(win_w, win_h);
    window.add(&web_view);

    let inspector_open = Rc::new(Cell::new(false));
    if let Some(inspector) = web_view.inspector() {
        let flag = inspector_open.clone();
        let log_inspector = log.clone();
        inspector.connect_closed(move |_| {
            flag.set(false);
            log_inspector.event("DEVTOOLS cerrado");
        });
        log.event("DEVTOOLS inspector disponible (F12)");
    } else {
        log.event("DEVTOOLS inspector NO disponible");
    }

    let log_delete = log.clone();
    window.connect_delete_event(move |_, _| {
        log_delete.event("VENTANA cerrar solicitado");
        gtk::main_quit();
        glib::Propagation::Proceed
    });

    let log_destroy = log.clone();
    window.connect_destroy(move |_| {
        log_destroy.event("VENTANA destruida");
        gtk::main_quit();
    });

    let fullscreen = Rc::new(Cell::new(opts.fullscreen));

    // Pantalla completa HTML5 (p. ej. botón de YouTube) -> ventana completa.
    let window_fs_enter = window.clone();
    let fs_enter_flag = fullscreen.clone();
    let log_fs_enter = log.clone();
    web_view.connect_enter_fullscreen(move |_| {
        window_fs_enter.fullscreen();
        fs_enter_flag.set(true);
        log_fs_enter.event("HTML_FULLSCREEN on");
        true
    });
    let window_fs_leave = window.clone();
    let fs_leave_flag = fullscreen.clone();
    let log_fs_leave = log.clone();
    web_view.connect_leave_fullscreen(move |_| {
        window_fs_leave.unfullscreen();
        fs_leave_flag.set(false);
        log_fs_leave.event("HTML_FULLSCREEN off");
        true
    });

    // Eventos de carga para log y título de ventana.
    let log_load = log.clone();
    let window_load = window.clone();
    let media_probe = opts.media_probe;
    let media_probe_started = Rc::new(Cell::new(false));
    web_view.connect_load_changed(move |view, event| {
        match event {
            LoadEvent::Started => {
                log_load.event(&format!("LOAD_STARTED uri={}", uri_of(view)));
            }
            LoadEvent::Redirected => {
                log_load.event(&format!("LOAD_REDIRECTED uri={}", uri_of(view)));
            }
            LoadEvent::Committed => {
                log_load.event(&format!("LOAD_COMMITTED uri={}", uri_of(view)));
            }
            LoadEvent::Finished => {
                let uri = uri_of(view);
                let title = view
                    .title()
                    .map(|title| title.to_string())
                    .unwrap_or_default();
                window_load.set_title(&format!("{title} - Jupiter WebKitGTK PoC"));
                log_load.event(&format!("LOAD_FINISHED uri={uri} title={title:?}"));
                // En la fixture interna, volcar las sondas JS (códecs/EME/WebGL/cosméticos)
                // al log cuando terminen los promises (mediaCapabilities/EME).
                if uri.contains("jupiter-poc.local/fixture.html") {
                    let view_probe = view.clone();
                    let log_probe = log_load.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(1800), move || {
                        let script = r#"(function(){var out=[];document.querySelectorAll('[id^="st-"]').forEach(function(el){out.push(el.id+'='+el.textContent)});return out.join(' | ');})()"#;
                        view_probe.run_javascript(script, None::<&webkit2gtk::gio::Cancellable>, move |res| {
                            match res {
                                Ok(result) => {
                                    if let Some(value) = result.js_value() {
                                        log_probe.event(&format!("PROBES {value}"));
                                    }
                                }
                                Err(err) => log_probe.event(&format!("PROBES_ERROR {err}")),
                            }
                        });
                    });
                }
                // Sonda periódica de <video> para YouTube y otras páginas con reproductor.
                if media_probe && !media_probe_started.get() {
                    media_probe_started.set(true);
                    let view_media = view.clone();
                    let log_media = log_load.clone();
                    let samples = Rc::new(Cell::new(0u32));
                    glib::timeout_add_seconds_local(2, move || {
                        let n = samples.get();
                        if n >= 25 {
                            return glib::ControlFlow::Break;
                        }
                        samples.set(n + 1);
                        let script = MEDIA_PROBE_JS;
                        let log_sample = log_media.clone();
                        view_media.run_javascript(
                            script,
                            None::<&webkit2gtk::gio::Cancellable>,
                            move |res| match res {
                                Ok(result) => {
                                    if let Some(value) = result.js_value() {
                                        log_sample.event(&format!("MEDIA sample={} {value}", n + 1));
                                    }
                                }
                                Err(err) => log_sample.event(&format!("MEDIA_ERROR {err}")),
                            },
                        );
                        glib::ControlFlow::Continue
                    });
                }
            }
            _ => {}
        }
    });

    let log_failed = log.clone();
    web_view.connect_load_failed(move |_, _event, failing_uri, error| {
        log_failed.event(&format!("LOAD_FAILED uri={failing_uri} error={error}"));
        false
    });

    // Ventanas emergentes (window.open / target=_blank): abrir en la misma vista.
    let log_policy = log.clone();
    web_view.connect_decide_policy(move |view, decision, decision_type| {
        if decision_type != PolicyDecisionType::NewWindowAction {
            return false;
        }
        if let Some(nav) = decision.downcast_ref::<NavigationPolicyDecision>() {
            if let Some(request) = nav.request() {
                if let Some(uri) = request.uri() {
                    let uri = uri.to_string();
                    log_policy.event(&format!("POPUP_SAME_TAB uri={uri}"));
                    decision.ignore();
                    view.load_uri(&uri);
                    return true;
                }
            }
        }
        decision.ignore();
        true
    });

    // Atajos de teclado sobre la ventana (F5, F11, F12, Alt+Izq/Der, Ctrl+Q).
    let window_keys = window.clone();
    let webview_keys = web_view.clone();
    let log_keys = log.clone();
    let fs_keys = fullscreen.clone();
    let inspector_keys = inspector_open.clone();
    window.connect_key_press_event(move |_widget, event| {
        let key = event.keyval();
        let state = event.state();
        let alt = state.contains(gdk::ModifierType::MOD1_MASK);
        let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);

        if key == gdk::keys::constants::F5 {
            log_keys.event("KEY F5 recargar");
            webview_keys.reload();
            return glib::Propagation::Stop;
        }
        if key == gdk::keys::constants::F11 {
            if fs_keys.get() {
                window_keys.unfullscreen();
                fs_keys.set(false);
                log_keys.event("KEY F11 salir de pantalla completa");
            } else {
                window_keys.fullscreen();
                fs_keys.set(true);
                log_keys.event("KEY F11 pantalla completa");
            }
            return glib::Propagation::Stop;
        }
        if key == gdk::keys::constants::F12 {
            if let Some(inspector) = webview_keys.inspector() {
                if inspector_keys.get() {
                    inspector.close();
                    inspector_keys.set(false);
                    log_keys.event("KEY F12 cerrar DevTools");
                } else {
                    inspector.show();
                    inspector_keys.set(true);
                    log_keys.event("KEY F12 abrir DevTools");
                }
            } else {
                log_keys.event("KEY F12 inspector no disponible");
            }
            return glib::Propagation::Stop;
        }
        if alt && key == gdk::keys::constants::Left {
            log_keys.event("KEY Alt+Izq atrás");
            webview_keys.go_back();
            return glib::Propagation::Stop;
        }
        if alt && key == gdk::keys::constants::Right {
            log_keys.event("KEY Alt+Der adelante");
            webview_keys.go_forward();
            return glib::Propagation::Stop;
        }
        if ctrl && key == gdk::keys::constants::q {
            log_keys.event("KEY Ctrl+Q salir");
            gtk::main_quit();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });

    window.show_all();
    if opts.maximized {
        window.maximize();
    }
    if opts.fullscreen {
        window.fullscreen();
    }
    log.event(&format!(
        "VENTANA visible maximized={} fullscreen={}",
        opts.maximized, opts.fullscreen
    ));

    if let Some(seconds) = opts.smoke {
        let log_smoke = log.clone();
        log_smoke.event(&format!("SMOKE autocierre programado segundos={seconds}"));
        glib::timeout_add_seconds_local_once(seconds, move || {
            log_smoke.event("SMOKE_TIMEOUT autocierre");
            gtk::main_quit();
        });
    }

    match &opts.url {
        Some(url) => {
            log.event(&format!("NAVEGAR uri={url}"));
            web_view.load_uri(url);
        }
        None => {
            log.event("NAVEGAR fixture interno (load_html)");
            web_view.load_html(
                include_str!("../pages/fixture.html"),
                Some("http://jupiter-poc.local/fixture.html"),
            );
        }
    }

    gtk::main();
    log.event("SALIDA");
}

fn uri_of(view: &WebView) -> String {
    view.uri()
        .map(|uri| uri.to_string())
        .unwrap_or_else(|| "(sin uri)".to_string())
}
