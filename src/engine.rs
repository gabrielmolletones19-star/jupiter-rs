//! Capa de motor agnóstica (`EngineBackend`) y backend CEF actual.
//!
//! La interfaz no expone tipos de CEF: las operaciones se identifican por el id de pestaña
//! (`u32`) y datos Rust (`&str`, `bool`, `Option<f64>`). El núcleo conserva su propia
//! lógica de pestañas, historial, Memory Saver, sesión y atajos; el backend solo ejecuta
//! acciones sobre el renderer/navegador correspondiente a cada pestaña.
//!
//! Regla para evitar deadlocks: nunca llamar a un método del backend con el Mutex de
//! `state()` bloqueado, porque `CefBackend` vuelve a consultar `AppState` para localizar el
//! `Browser` de la pestaña. Los call sites copian el id/datos bajo el Mutex, lo sueltan y
//! después invocan al backend.

use cef::*;

use crate::state::state;

/// Operaciones de pestaña independientes del motor web.
pub trait EngineBackend {
    /// Carga `url` en la pestaña `tab_id`.
    fn navigate(&self, tab_id: u32, url: &str) -> bool;

    /// Recarga la página actual de la pestaña.
    fn reload(&self, tab_id: u32) -> bool;

    /// Atrás en el historial nativo del motor.
    ///
    /// Jupiter mantiene su propio historial por pestaña (sobrevive a Memory Saver) y navega
    /// con `navigate`; se expone para paridad con otros motores y usos futuros.
    #[allow(dead_code)]
    fn go_back(&self, tab_id: u32) -> bool;

    /// Adelante en el historial nativo del motor.
    #[allow(dead_code)]
    fn go_forward(&self, tab_id: u32) -> bool;

    /// Detiene la carga en curso (aún sin botón/atajo en la UI principal).
    #[allow(dead_code)]
    fn stop(&self, tab_id: u32) -> bool;

    /// Devuelve el foco del teclado al contenido web de la pestaña.
    fn focus(&self, tab_id: u32) -> bool;

    /// Aplica un paso de zoom relativo (`Some(delta)`) o restablece al 100 % (`None`).
    fn zoom(&self, tab_id: u32, step: Option<f64>) -> bool;

    /// Busca `query` en la página. `next` continúa desde la coincidencia actual;
    /// si es `false`, inicia una búsqueda nueva.
    fn find(&self, tab_id: u32, query: &str, forward: bool, next: bool) -> bool;

    /// Cierra la búsqueda en página y limpia el resaltado.
    fn stop_find(&self, tab_id: u32) -> bool;

    /// Ejecuta JavaScript en el frame principal con `source` como URL de origen.
    fn execute_script(&self, tab_id: u32, source: &str, script_url: &str) -> bool;
}

/// Nivel de zoom resultante tras un paso relativo (`Some(delta)`) o un reinicio (`None`).
///
/// CEF usa niveles logarítmicos; la UI maneja pasos de 0.5 y el rango se limita a
/// `[-3.0, 4.0]` cuantizando a medios niveles. Función pura para poder probarla sin CEF.
pub fn next_zoom_level(current: f64, step: Option<f64>) -> f64 {
    match step {
        Some(delta) => ((current + delta).clamp(-3.0, 4.0) * 2.0).round() / 2.0,
        None => 0.0,
    }
}

/// Backend CEF actual: una pestaña viva tiene un `Browser`/`BrowserView` con su renderer.
pub struct CefBackend;

impl CefBackend {
    /// Localiza el `Browser` vivo de una pestaña y suelta el Mutex antes de tocar CEF.
    fn browser_for(tab_id: u32) -> Option<Browser> {
        let st = state().lock().ok()?;
        let idx = st.tab_index(tab_id)?;
        let tab = &st.tabs[idx];
        tab.browser
            .clone()
            .or_else(|| tab.view.as_ref().and_then(|v| v.browser()))
    }
}

static CEF_BACKEND: CefBackend = CefBackend;

/// Backend activo del navegador. De momento siempre CEF; los call sites pasan por aquí para
/// poder enchufar WebView2 (Windows) o Servo (laboratorio) sin tocar la lógica de la UI.
pub fn backend() -> &'static dyn EngineBackend {
    &CEF_BACKEND
}

impl EngineBackend for CefBackend {
    fn navigate(&self, tab_id: u32, url: &str) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(frame) = browser.main_frame() else {
            return false;
        };
        let u = CefString::from(url);
        frame.load_url(Some(&u));
        true
    }

    fn reload(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        browser.reload();
        true
    }

    fn go_back(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        browser.go_back();
        true
    }

    fn go_forward(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        browser.go_forward();
        true
    }

    fn stop(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        browser.stop_load();
        true
    }

    fn focus(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        host.set_focus(1);
        true
    }

    fn zoom(&self, tab_id: u32, step: Option<f64>) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        let level = next_zoom_level(host.zoom_level(), step);
        host.set_zoom_level(level);
        true
    }

    fn find(&self, tab_id: u32, query: &str, forward: bool, next: bool) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        let text = CefString::from(query);
        host.find(
            Some(&text),
            if forward { 1 } else { 0 },
            0,
            if next { 1 } else { 0 },
        );
        true
    }

    fn stop_find(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        host.stop_finding(1);
        true
    }

    fn execute_script(&self, tab_id: u32, source: &str, script_url: &str) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(frame) = browser.main_frame() else {
            return false;
        };
        let code = CefString::from(source);
        let src = CefString::from(script_url);
        frame.execute_java_script(Some(&code), Some(&src), 0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Debug, Clone, PartialEq)]
    enum Call {
        Navigate(u32, String),
        Reload(u32),
        GoBack(u32),
        GoForward(u32),
        Stop(u32),
        Focus(u32),
        Zoom(u32, Option<f64>),
        Find(u32, String, bool, bool),
        StopFind(u32),
        ExecuteScript(u32, String, String),
    }

    /// Backend falso que registra las operaciones sin depender de CEF ni del estado global.
    #[derive(Default)]
    struct FakeBackend {
        calls: RefCell<Vec<Call>>,
    }

    impl FakeBackend {
        fn record(&self, call: Call) -> bool {
            self.calls.borrow_mut().push(call);
            true
        }
    }

    impl EngineBackend for FakeBackend {
        fn navigate(&self, tab_id: u32, url: &str) -> bool {
            self.record(Call::Navigate(tab_id, url.to_string()))
        }

        fn reload(&self, tab_id: u32) -> bool {
            self.record(Call::Reload(tab_id))
        }

        fn go_back(&self, tab_id: u32) -> bool {
            self.record(Call::GoBack(tab_id))
        }

        fn go_forward(&self, tab_id: u32) -> bool {
            self.record(Call::GoForward(tab_id))
        }

        fn stop(&self, tab_id: u32) -> bool {
            self.record(Call::Stop(tab_id))
        }

        fn focus(&self, tab_id: u32) -> bool {
            self.record(Call::Focus(tab_id))
        }

        fn zoom(&self, tab_id: u32, step: Option<f64>) -> bool {
            self.record(Call::Zoom(tab_id, step))
        }

        fn find(&self, tab_id: u32, query: &str, forward: bool, next: bool) -> bool {
            self.record(Call::Find(tab_id, query.to_string(), forward, next))
        }

        fn stop_find(&self, tab_id: u32) -> bool {
            self.record(Call::StopFind(tab_id))
        }

        fn execute_script(&self, tab_id: u32, source: &str, script_url: &str) -> bool {
            self.record(Call::ExecuteScript(
                tab_id,
                source.to_string(),
                script_url.to_string(),
            ))
        }
    }

    #[test]
    fn backend_trait_dispatches_tab_operations_without_cef_types() {
        let fake = FakeBackend::default();
        let engine: &dyn EngineBackend = &fake;

        assert!(engine.navigate(7, "https://example.com"));
        assert!(engine.reload(7));
        assert!(engine.go_back(7));
        assert!(engine.go_forward(7));
        assert!(engine.stop(7));
        assert!(engine.focus(7));
        assert!(engine.zoom(7, Some(0.5)));
        assert!(engine.zoom(7, None));
        assert!(engine.find(7, "gato", true, false));
        assert!(engine.stop_find(7));
        assert!(engine.execute_script(7, "1 + 1", "jupiter://test.js"));

        assert_eq!(
            fake.calls.borrow().as_slice(),
            &[
                Call::Navigate(7, "https://example.com".into()),
                Call::Reload(7),
                Call::GoBack(7),
                Call::GoForward(7),
                Call::Stop(7),
                Call::Focus(7),
                Call::Zoom(7, Some(0.5)),
                Call::Zoom(7, None),
                Call::Find(7, "gato".into(), true, false),
                Call::StopFind(7),
                Call::ExecuteScript(7, "1 + 1".into(), "jupiter://test.js".into()),
            ]
        );
    }

    #[test]
    fn zoom_steps_are_clamped_and_quantized() {
        assert_eq!(next_zoom_level(0.0, Some(0.5)), 0.5);
        assert_eq!(next_zoom_level(0.5, Some(0.5)), 1.0);
        assert_eq!(next_zoom_level(0.0, Some(-0.5)), -0.5);
        // El paso se cuantiza a medios niveles tras aplicar el delta.
        assert_eq!(next_zoom_level(1.2, Some(0.1)), 1.5);
        assert_eq!(next_zoom_level(4.0, Some(0.5)), 4.0);
        assert_eq!(next_zoom_level(-3.0, Some(-0.5)), -3.0);
        assert_eq!(next_zoom_level(2.0, None), 0.0);
    }
}
