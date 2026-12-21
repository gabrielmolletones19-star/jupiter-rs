//! Fachada CEF de la paleta de comandos compartida en `jupiter-core`.
//!
//! El render HTML, las acciones y el parseo viven en `jupiter_core::palette`; aquí solo se
//! recolectan las pestañas y la configuración del estado CEF y se llama al núcleo sin
//! retener el Mutex.

use jupiter_core::palette::TabItem;

pub use jupiter_core::palette::{Action, TITLE, parse_action};

/// URL `data:` de la paleta con las pestañas, marcadores e historial actuales.
pub fn page_url() -> String {
    let (tabs, search_engine, cfg) = {
        let Ok(st) = crate::state::state().lock() else {
            return jupiter_core::palette::page_url(
                &[],
                "Google",
                &crate::config::Config::default(),
            );
        };
        let tabs: Vec<TabItem> = st
            .tabs
            .iter()
            .map(|tab| TabItem {
                id: tab.id,
                title: tab.title.clone(),
                url: tab.url.clone(),
                active: st.active_id == Some(tab.id),
                sleeping: tab.sleeping,
            })
            .collect();
        let search_engine = st.config.search_engine.clone();
        let cfg = st.config.clone();
        (tabs, search_engine, cfg)
    };
    jupiter_core::palette::page_url(&tabs, &search_engine, &cfg)
}
