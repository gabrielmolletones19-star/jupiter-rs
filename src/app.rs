//! CefApp y CefRenderProcessHandler: puente del Message Router en cada proceso
//! e inyección temprana del bloqueador de anuncios de YouTube.

use cef::wrapper::message_router::{
    MessageRouterConfig, MessageRouterRendererSide, MessageRouterRendererSideHandlerCallbacks,
    RendererSideRouter,
};
use cef::*;
use std::sync::{Arc, OnceLock};

use crate::youtube::YT_ADBLOCK_SCRIPT;

/// CEF pide `render_process_handler()` varias veces y los handlers que devuelve son
/// efímeros: el router del renderer debe vivir en una estática del proceso para que
/// las funciones JS (`cefQuery`) sigan teniendo a quién enlazarse.
static RENDER_ROUTER: OnceLock<Arc<RendererSideRouter>> = OnceLock::new();

wrap_browser_process_handler! {
    pub struct JupiterBrowserProcessHandler;
    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            crate::browser::init();
        }
    }
}

wrap_render_process_handler! {
    struct JupiterRenderProcessHandler {
        router: Arc<RendererSideRouter>,
    }
    impl RenderProcessHandler {
        fn on_context_created(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            context: Option<&mut V8Context>,
        ) {
            // Bloqueo de anuncios de YouTube: ejecutar el script en el contexto recién creado
            // (antes de que corran los scripts de la página) solo en el marco principal.
            let is_main = frame.as_ref().map(|f| (**f).is_main() != 0).unwrap_or(false);
            if is_main {
                let url = frame
                    .as_ref()
                    .map(|f| CefString::from(&(**f).url()).to_string())
                    .unwrap_or_default();
                if url.contains("youtube.com/") || url.contains("youtube-nocookie.com/") {
                    if let Some(ctx) = context.as_ref() {
                        let code = CefString::from(YT_ADBLOCK_SCRIPT);
                        let script_url = CefString::from("jupiter://adblock/youtube.js");
                        let mut retval: Option<V8Value> = None;
                        let mut exception: Option<V8Exception> = None;
                        let _ok = ctx.eval(
                            Some(&code),
                            Some(&script_url),
                            0,
                            Some(&mut retval),
                            Some(&mut exception),
                        );
                        #[cfg(debug_assertions)]
                        eprintln!("[adblock] script de YouTube inyectado ok={_ok} url={url}");
                    }
                }
            }

            self.router
                .on_context_created(browser.cloned(), frame.cloned(), context.cloned());
        }

        fn on_context_released(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            context: Option<&mut V8Context>,
        ) {
            self.router
                .on_context_released(browser.cloned(), frame.cloned(), context.cloned());
        }

        fn on_process_message_received(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            source_process: ProcessId,
            message: Option<&mut ProcessMessage>,
        ) -> i32 {
            if self.router.on_process_message_received(
                browser.cloned(),
                frame.cloned(),
                Some(source_process),
                message.cloned(),
            ) {
                1
            } else {
                0
            }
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

            // En esta PC el proceso GPU de Chromium 158 se cae en bucle con DirectComposition
            // (AMD VideoProcessorGetOutputExtension -> 0x80070057). Sin DirectComposition el
            // proceso GPU vive y la decodificación por hardware (AV1/VP9) y el vídeo van bien.
            append_switch_if_missing(cmd, "disable-direct-composition");

            // Menos procesos y menos trabajo de fondo (ver README, sección Rendimiento):
            // - sin renderer "spare" ocioso,
            // - servicio de audio dentro del proceso browser (un utility menos),
            // - sin servicios de fondo de Google (actualizaciones de componentes, etc.).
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
            let router = RENDER_ROUTER
                .get_or_init(|| RendererSideRouter::new(MessageRouterConfig::default()))
                .clone();
            Some(JupiterRenderProcessHandler::new(router))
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
    let name = CefString::from("disable-features");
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
