//! CefApp y CefRenderProcessHandler: arranque del navegador, switches de
//! rendimiento/GPU e inyección temprana del bloqueador de anuncios de YouTube.

use cef::*;

use crate::youtube::YT_ADBLOCK_SCRIPT;

/// Script mínimo inyectado en cada página (marco principal) para saber si reproduce
/// audio/vídeo. No hay Message Router: avisa por `console.log` con un prefijo que
/// `TabDisplayHandler::on_console_message` convierte en `browser::update_tab_media`.
const MEDIA_WATCH_SCRIPT: &str = r#"(function(){
if (window.__jupMediaWatch) return; window.__jupMediaWatch = 1;
var last = null;
function playing(){
  var m = document.querySelectorAll('video,audio');
  for (var i = 0; i < m.length; i++) {
    var e = m[i];
    if (!e.paused && !e.ended && e.readyState > 2) return true;
  }
  return false;
}
function report(){
  var now = playing() ? 1 : 0;
  if (now !== last) { last = now; try { console.log('__JUPITER_MEDIA__:' + now); } catch (e) {} }
}
document.addEventListener('play', report, true);
document.addEventListener('playing', report, true);
document.addEventListener('pause', report, true);
document.addEventListener('ended', report, true);
document.addEventListener('emptied', report, true);
document.addEventListener('loadeddata', report, true);
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', report);
setInterval(report, 2000);
report();
})();"#;

wrap_browser_process_handler! {
    pub struct JupiterBrowserProcessHandler;
    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            crate::browser::init();
        }
    }
}

wrap_render_process_handler! {
    struct JupiterRenderProcessHandler;
    impl RenderProcessHandler {
        fn on_context_created(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            context: Option<&mut V8Context>,
        ) {
            // Bloqueo de anuncios de YouTube: ejecutar el script en el contexto recién creado
            // (antes de que corran los scripts de la página) solo en el marco principal.
            let is_main = frame.as_ref().map(|f| (**f).is_main() != 0).unwrap_or(false);
            if !is_main {
                return;
            }
            let Some(ctx) = context.as_ref() else { return };
            let url = frame
                .as_ref()
                .map(|f| CefString::from(&(**f).url()).to_string())
                .unwrap_or_default();
            let mut retval: Option<V8Value> = None;
            let mut exception: Option<V8Exception> = None;
            if url.contains("youtube.com/") || url.contains("youtube-nocookie.com/") {
                let code = CefString::from(YT_ADBLOCK_SCRIPT);
                let script_url = CefString::from("jupiter://adblock/youtube.js");
                let _ = ctx.eval(
                    Some(&code),
                    Some(&script_url),
                    0,
                    Some(&mut retval),
                    Some(&mut exception),
                );
            }
            // Aviso de audio/vídeo reproduciéndose para Memory Saver (en todas las páginas).
            let code = CefString::from(MEDIA_WATCH_SCRIPT);
            let script_url = CefString::from("jupiter://media/watch.js");
            let _ = ctx.eval(
                Some(&code),
                Some(&script_url),
                0,
                Some(&mut retval),
                Some(&mut exception),
            );
        }
    }
}

wrap_app! {
    pub struct JupiterApp;
    impl App {
        fn on_before_command_line_processing(
            &self,
            _process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            let Some(cmd) = command_line else { return };

            // Workaround (Windows): en esta PC el proceso GPU de Chromium 158 se cae en bucle con
            // DirectComposition (AMD VideoProcessorGetOutputExtension). Sin DirectComposition
            // el GPU vive y la decodificación por hardware (AV1/VP9/4K) va bien.
            #[cfg(target_os = "windows")]
            append_switch_if_missing(cmd, "disable-direct-composition");

            // Linux: decodificación de vídeo por hardware con VA-API (Intel/AMD) y ignorar
            // la lista negra de drivers, para que un vídeo 4K gaste lo mínimo de CPU.
            // Desde Chromium 131 la feature se llama AcceleratedVideoDecodeLinuxGL
            // (el nombre viejo VaapiVideoDecodeLinuxGL ya no existe en CEF 158).
            #[cfg(target_os = "linux")]
            {
                add_enabled_feature(cmd, "AcceleratedVideoDecodeLinuxGL");
                add_enabled_feature(cmd, "VaapiIgnoreDriverChecks");
                append_switch_if_missing(cmd, "ignore-gpu-blocklist");
            }

            // Menos procesos y menos trabajo de fondo:
            // - sin renderer "spare" ocioso,
            // - servicio de audio dentro del proceso browser,
            // - sin servicios de fondo de Google (componentes, sync, pings).
            add_disabled_feature(cmd, "SpareRendererForSitePerProcess");
            add_disabled_feature(cmd, "AudioServiceOutOfProcess");
            append_switch_if_missing(cmd, "disable-background-networking");
            append_switch_if_missing(cmd, "disable-component-update");
            append_switch_if_missing(cmd, "disable-sync");
            append_switch_if_missing(cmd, "no-pings");
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(JupiterBrowserProcessHandler::new())
        }

        fn render_process_handler(&self) -> Option<RenderProcessHandler> {
            Some(JupiterRenderProcessHandler::new())
        }
    }
}

fn append_switch_if_missing(cmd: &CommandLine, name: &str) {
    let cname = CefString::from(name);
    if cmd.has_switch(Some(&cname)) == 0 {
        cmd.append_switch(Some(&cname));
    }
}

/// Añade una feature a `--disable-features` conservando las que ya trae CEF/Chromium.
fn add_disabled_feature(cmd: &CommandLine, feature: &str) {
    add_feature(cmd, "disable-features", feature);
}

/// Añade una feature a `--enable-features` conservando las que ya trae CEF/Chromium.
#[allow(dead_code)]
fn add_enabled_feature(cmd: &CommandLine, feature: &str) {
    add_feature(cmd, "enable-features", feature);
}

fn add_feature(cmd: &CommandLine, switch: &str, feature: &str) {
    let name = CefString::from(switch);
    let existing = CefString::from(&cmd.switch_value(Some(&name))).to_string();
    if existing.split(',').any(|f| f == feature) {
        return;
    }
    let combined = if existing.is_empty() {
        feature.to_string()
    } else {
        format!("{existing},{feature}")
    };
    if cmd.has_switch(Some(&name)) != 0 {
        cmd.remove_switch(Some(&name));
    }
    let value = CefString::from(combined.as_str());
    cmd.append_switch_with_value(Some(&name), Some(&value));
}
