//! Núcleo Rust compartido de Jupiter, sin dependencias de CEF ni de la UI.
//!
//! Contiene módulos puros reutilizables por el navegador CEF, el laboratorio
//! Servo y la futura capa WebView2.

pub mod autocomplete;
pub mod bookmarks;
pub mod config;
pub mod downloads;
pub mod favicon;
pub mod games;
pub mod history;
pub mod history_import;
pub mod html;
pub mod i18n;
pub mod media_notice;
pub mod memory;
pub mod newtab;
pub mod page_state;
pub mod palette;
pub mod page_theme;
pub mod passwords;
pub mod privacy;
pub mod profiles;
pub mod settings;
pub mod shields;
pub mod shields_page;
pub mod shortcuts;
pub mod update;
pub mod youtube;
