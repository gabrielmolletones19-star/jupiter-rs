//! Página interna de ajustes (`Ctrl+,`) y acciones que aplica.
//!
//! Es HTML autocontenido (`data:`), sin servidor ni IPC: cada opción es un enlace a
//! `https://jupiter.invalid/set?...` que `RequestHandler::on_before_browse` intercepta,
//! actualiza `config.txt` y recarga la página para reflejar el estado nuevo.

use crate::config::{self, Config};
use crate::state::{html_data_url, state};

/// Prefijo de las acciones de ajustes (dominio `.invalid`: nunca sale a la red).
pub const ACTION_PREFIX: &str = "https://jupiter.invalid/set?";

fn current_config() -> Config {
    let Ok(st) = state().lock() else {
        return Config::default();
    };
    st.config.clone()
}

/// URL `data:` de la página de ajustes con el estado actual.
pub fn page_url() -> String {
    html_data_url(&render_page(&current_config()))
}

/// Aplica una acción `https://jupiter.invalid/set?...`. Devuelve `true` si era nuestra.
pub fn handle_action(url: &str) -> bool {
    let Some(query) = url.strip_prefix(ACTION_PREFIX) else {
        return false;
    };
    let mut cfg = current_config();
    if apply_query_to(&mut cfg, query) {
        {
            let mut st = state().lock().unwrap();
            st.config = cfg.clone();
            st.shields.set_enabled(cfg.shields_enabled);
        }
        let _ = config::save(&cfg);
        crate::native_ui::refresh_all();
    }
    true
}

/// Aplica los parámetros (`clave=valor&...`) a la config. Devuelve si cambió algo.
pub fn apply_query_to(cfg: &mut Config, query: &str) -> bool {
    let mut changed = false;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        match key {
            "reset" => {
                *cfg = Config::default();
                changed = true;
            }
            "memory_saver" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.memory_saver != v {
                    cfg.memory_saver = v;
                    changed = true;
                }
            }
            "sleep_after_secs" => {
                if let Ok(n) = value.parse::<u64>() {
                    if cfg.sleep_after_secs != n {
                        cfg.sleep_after_secs = n;
                        changed = true;
                    }
                }
            }
            "min_free_mb" => {
                if let Ok(n) = value.parse::<u64>() {
                    if cfg.min_free_mb != n {
                        cfg.min_free_mb = n;
                        changed = true;
                    }
                }
            }
            "search_engine" => {
                let v = match value {
                    "google" | "duckduckgo" | "bing" => value,
                    _ => continue,
                };
                if cfg.search_engine != v {
                    cfg.search_engine = v.to_string();
                    changed = true;
                }
            }
            "shields_enabled" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.shields_enabled != v {
                    cfg.shields_enabled = v;
                    changed = true;
                }
            }
            "show_bookmarks_bar" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.show_bookmarks_bar != v {
                    cfg.show_bookmarks_bar = v;
                    changed = true;
                }
            }
            "page_theme" => {
                let v = match value {
                    "aurora" | "black" => value,
                    _ => continue,
                };
                if cfg.page_theme != v {
                    cfg.page_theme = v.to_string();
                    changed = true;
                }
            }
            _ => {}
        }
    }
    changed
}

fn opt(label: &str, active: bool, query: &str) -> String {
    let cls = if active { "opt on" } else { "opt" };
    format!("<a class=\"{cls}\" href=\"{ACTION_PREFIX}{query}\">{label}</a>")
}

fn row(title: &str, options: &str) -> String {
    format!("<div class=\"row\"><span class=\"label\">{title}</span><span class=\"opts\">{options}</span></div>")
}

const PAGE_STYLE: &str = r#"
*{box-sizing:border-box}
html,body{margin:0;min-height:100%}
body{background:radial-gradient(1100px 650px at 50% -10%,#1d2440 0%,#0f1117 55%);color:#eef1f6;font-family:'Segoe UI',system-ui,sans-serif}
main{max-width:860px;margin:0 auto;padding:44px 24px 64px}
h1{margin:0 0 20px;font-size:32px;letter-spacing:.01em;background:linear-gradient(120deg,#fff,#b7adff 60%,#8fb6ff);-webkit-background-clip:text;background-clip:text;color:transparent}
h2{margin:0 0 12px;font-size:15px;letter-spacing:.05em;text-transform:uppercase;color:#9aa3b2;font-weight:700}
.card{padding:18px 20px;border:1px solid rgba(255,255,255,.09);border-radius:16px;background:rgba(19,23,33,.78);box-shadow:0 18px 55px rgba(0,0,0,.35);margin-bottom:16px}
.row{display:flex;align-items:center;justify-content:space-between;gap:16px;padding:10px 0;border-top:1px solid rgba(255,255,255,.07);flex-wrap:wrap}
.row:first-of-type{border-top:none}
.label{font-size:14.5px;font-weight:600;color:#eef1f6}
.opts{display:flex;gap:6px;flex-wrap:wrap}
.opt{display:inline-block;padding:6px 12px;border-radius:10px;font-size:12.5px;font-weight:600;text-decoration:none;color:#9aa3b2;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.08)}
.opt:hover{color:#fff;border-color:rgba(124,108,255,.5)}
.opt.on{color:#141824;background:linear-gradient(120deg,#cfc8ff,#9fb8ff);border-color:transparent}
.hint{color:#7f8898;font-size:12.5px;margin-top:8px}
.reset{display:inline-block;margin-top:4px;padding:8px 14px;border-radius:10px;font-size:13px;font-weight:600;text-decoration:none;color:#ffd28a;background:rgba(255,210,138,.08);border:1px solid rgba(255,210,138,.25)}
"#;

/// Genera el HTML de ajustes a partir de la config (función pura para pruebas).
pub fn render_page(cfg: &Config) -> String {
    let mut html = String::with_capacity(4096);
    html.push_str("<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\"><title>Ajustes</title><style>");
    html.push_str(PAGE_STYLE);
    html.push_str("</style></head><body><main><h1>Ajustes</h1>");

    html.push_str("<section class=\"card\"><h2>Memory Saver</h2>");
    html.push_str(&row(
        "Ahorro de memoria (dormir pestañas inactivas)",
        &format!(
            "{}{}",
            opt("Activado", cfg.memory_saver, "memory_saver=1"),
            opt("Desactivado", !cfg.memory_saver, "memory_saver=0")
        ),
    ));
    let secs = [(60, "1 min"), (300, "5 min"), (900, "15 min"), (1800, "30 min"), (0, "Nunca")];
    let sleep_opts: String = secs
        .iter()
        .map(|(n, label)| opt(label, cfg.sleep_after_secs == *n, &format!("sleep_after_secs={n}")))
        .collect();
    html.push_str(&row("Dormir tras inactividad", &sleep_opts));
    let ram = [(0, "No"), (256, "256 MB"), (512, "512 MB"), (1024, "1 GB"), (2048, "2 GB")];
    let ram_opts: String = ram
        .iter()
        .map(|(n, label)| opt(label, cfg.min_free_mb == *n, &format!("min_free_mb={n}")))
        .collect();
    html.push_str(&row("Dormir si la RAM libre baja de", &ram_opts));
    html.push_str("</section>");

    html.push_str("<section class=\"card\"><h2>Navegación y apariencia</h2>");
    let engines = [("google", "Google"), ("duckduckgo", "DuckDuckGo"), ("bing", "Bing")];
    let engine_opts: String = engines
        .iter()
        .map(|(id, label)| opt(label, cfg.search_engine == *id, &format!("search_engine={id}")))
        .collect();
    html.push_str(&row("Buscador de la barra", &engine_opts));
    html.push_str(&row(
        "Barra de marcadores",
        &format!(
            "{}{}",
            opt("Mostrar", cfg.show_bookmarks_bar, "show_bookmarks_bar=1"),
            opt("Ocultar", !cfg.show_bookmarks_bar, "show_bookmarks_bar=0")
        ),
    ));
    html.push_str(&row(
        "Fondo de páginas internas",
        &format!(
            "{}{}",
            opt("Aurora", cfg.page_theme == "aurora", "page_theme=aurora"),
            opt("Negro OLED", cfg.page_theme == "black", "page_theme=black")
        ),
    ));
    html.push_str("</section>");

    html.push_str("<section class=\"card\"><h2>Escudos</h2>");
    html.push_str(&row(
        "Bloqueo de anuncios y rastreadores",
        &format!(
            "{}{}",
            opt("Activados", cfg.shields_enabled, "shields_enabled=1"),
            opt("Desactivados", !cfg.shields_enabled, "shields_enabled=0")
        ),
    ));
    html.push_str("</section>");

    html.push_str("<a class=\"reset\" href=\"");
    html.push_str(ACTION_PREFIX);
    html.push_str("reset=1\">Restablecer ajustes</a>");
    html.push_str("<p class=\"hint\">Los cambios se aplican al instante y se guardan en config.txt.</p>");
    html.push_str("</main></body></html>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_updates_valid_fields_only() {
        let mut cfg = Config::default();
        assert!(apply_query_to(&mut cfg, "memory_saver=0&search_engine=bing&min_free_mb=1024"));
        assert!(!cfg.memory_saver);
        assert_eq!(cfg.search_engine, "bing");
        assert_eq!(cfg.min_free_mb, 1024);
        assert!(!apply_query_to(&mut cfg, "search_engine=yahoo&min_free_mb=x&nada=1"));
        assert_eq!(cfg.search_engine, "bing");
        assert_eq!(cfg.min_free_mb, 1024);
    }

    #[test]
    fn reset_restores_defaults() {
        let mut cfg = Config::default();
        cfg.memory_saver = false;
        cfg.page_theme = "black".to_string();
        assert!(apply_query_to(&mut cfg, "reset=1"));
        assert!(cfg.memory_saver);
        assert_eq!(cfg.page_theme, "aurora");
    }

    #[test]
    fn page_marks_active_options_and_escapes_nothing_dynamic() {
        let mut cfg = Config::default();
        cfg.page_theme = "black".to_string();
        cfg.search_engine = "duckduckgo".to_string();
        let html = render_page(&cfg);
        assert!(html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?page_theme=black\""));
        assert!(html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?search_engine=duckduckgo\""));
        assert!(html.contains("reset=1"));
        assert!(html.contains("Memory Saver"));
        assert!(!html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?page_theme=aurora\""));
    }
}
