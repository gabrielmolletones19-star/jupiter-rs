//! Privacidad: página interna `https://jupiter.invalid/privacy` para borrar datos de
//! navegación (historial, cookies, caché y lista de descargas) y limpieza diferida de la
//! caché de disco de CEF.
//!
//! La caché del perfil CEF vive en `<data_dir>/cef/cache`. Además de pedir a CEF que limpie
//! la caché en caliente (`RequestContext::clear_http_cache`), se escribe el marcador
//! `clear-cache.flag` en la carpeta de datos; en el siguiente arranque, antes de inicializar
//! CEF, `apply_startup_cleanup()` borra `<data_dir>/cef/cache` y el propio marcador.

use std::path::{Path, PathBuf};

use crate::config::{self, Config};

/// Título de la página interna.
pub const TITLE: &str = "Privacidad";
/// URL interna que abre la página de privacidad.
pub const OPEN_URL: &str = "https://jupiter.invalid/privacy";
/// Base de las acciones de borrado (`?what=history|downloads|cache|cookies|all`).
pub const CLEAR_URL: &str = "https://jupiter.invalid/privacy/clear";
/// Nombre del archivo marcador que pide borrar la caché CEF en el próximo arranque.
pub const CACHE_CLEAR_FLAG: &str = "clear-cache.flag";

/// Qué conjunto de datos se pide borrar desde la página de privacidad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearKind {
    History,
    Downloads,
    Cache,
    Cookies,
    All,
}

impl ClearKind {
    pub fn id(self) -> &'static str {
        match self {
            ClearKind::History => "history",
            ClearKind::Downloads => "downloads",
            ClearKind::Cache => "cache",
            ClearKind::Cookies => "cookies",
            ClearKind::All => "all",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "history" => Some(ClearKind::History),
            "downloads" => Some(ClearKind::Downloads),
            "cache" => Some(ClearKind::Cache),
            "cookies" => Some(ClearKind::Cookies),
            "all" => Some(ClearKind::All),
            _ => None,
        }
    }
}

fn query_value<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

/// `Some(kind)` si la URL es una acción de borrado reconocida.
pub fn clear_kind_from_url(url: &str) -> Option<ClearKind> {
    let rest = url.strip_prefix(CLEAR_URL)?.strip_prefix('?')?;
    let what = query_value(rest, "what")?;
    ClearKind::from_id(what)
}

/// `true` si la URL es la página de privacidad o una de sus acciones de borrado.
pub fn is_page_action(url: &str) -> bool {
    if let Some(rest) = url.strip_prefix(OPEN_URL)
        && (rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')) {
            return true;
        }
    if let Some(rest) = url.strip_prefix(CLEAR_URL)
        && rest.starts_with('?') {
            return true;
        }
    false
}

/// Ruta del marcador dentro de una carpeta de datos dada.
pub fn cache_flag_path_in(base: &Path) -> PathBuf {
    base.join(CACHE_CLEAR_FLAG)
}

/// Marca la caché para borrar en el próximo arranque dentro de `base`.
pub fn mark_cache_clear_in(base: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(base)?;
    std::fs::write(cache_flag_path_in(base), b"1\n")
}

/// Marca la caché del perfil activo para borrar en el próximo arranque.
pub fn mark_cache_clear() -> bool {
    mark_cache_clear_in(&config::data_dir()).is_ok()
}

/// Si existe el marcador de borrado de caché, borra `<base>/cef/cache` y el marcador.
/// Devuelve `true` si había algo pendiente (aunque la carpeta de caché no existiera).
pub fn apply_startup_cleanup_in(base: &Path) -> bool {
    let flag = cache_flag_path_in(base);
    if !flag.is_file() {
        return false;
    }
    let cache = base.join("cef").join("cache");
    if cache.is_dir() {
        let _ = std::fs::remove_dir_all(&cache);
    }
    let _ = std::fs::remove_file(&flag);
    true
}

/// Aplica la limpieza pendiente de la carpeta de datos activa (se llama antes de CEF).
pub fn apply_startup_cleanup() -> bool {
    apply_startup_cleanup_in(&config::data_dir())
}

/// Resumen de lo que hay ahora mismo en el perfil activo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PrivacyStats {
    pub history: usize,
    pub downloads: usize,
    pub cache_pending: bool,
}

/// Resumen del perfil activo (lee historial, descargas de la sesión y marcador de caché).
pub fn current_stats() -> PrivacyStats {
    let base = config::data_dir();
    PrivacyStats {
        history: crate::history::recent().len(),
        downloads: crate::downloads::list().len(),
        cache_pending: cache_flag_path_in(&base).is_file(),
    }
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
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

const PAGE_CSS: &str = r#"
.shell{max-width:900px}
.card{padding:18px 20px;margin-bottom:14px}
.notice{margin:0 0 14px;padding:11px 14px;border-radius:9px;border:1px solid rgba(142,199,164,.28);background:rgba(142,199,164,.08);color:var(--success);font-size:12.5px;font-weight:600}
.lead{display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap;padding:4px 0 14px}
.lead p{margin:0;color:var(--muted);font-size:13px;line-height:1.5;max-width:520px}
.item{display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap;padding:14px 0;border-top:1px solid var(--border)}
.item:first-of-type{border-top:none;margin-top:6px}
.item-info{display:flex;flex-direction:column;gap:2px;min-width:220px;flex:1}
.item-info strong{font-size:14px;font-weight:650;color:var(--text-strong)}
.item-info small{font-size:12px;color:var(--muted)}
.btn{display:inline-flex;align-items:center;gap:7px;height:34px;padding:0 14px;border-radius:10px;font-size:12px;font-weight:700;text-decoration:none;color:var(--accent-text);background:rgba(var(--accent-rgb),.10);border:1px solid rgba(var(--accent-rgb),.32);transition:background .15s,border-color .15s}
.btn:hover{background:rgba(var(--accent-rgb),.16);border-color:rgba(var(--accent-rgb),.5)}
.btn.danger{color:#ffdada;background:rgba(255,139,139,.10);border-color:rgba(255,139,139,.32)}
.btn.danger:hover{background:rgba(255,139,139,.18);border-color:rgba(255,139,139,.55)}
.btn.ghost{color:var(--muted);background:var(--surface-2);border-color:var(--border)}
.btn.ghost:hover{color:var(--text-strong)}
.chip{display:inline-flex;align-items:center;padding:4px 9px;border-radius:999px;font-size:11px;font-weight:650;color:var(--warning);background:rgba(255,210,138,.08);border:1px solid rgba(255,210,138,.24)}
.foot-hint{margin:8px 0 0;color:var(--muted);font-size:12px;line-height:1.55}
"#;

/// Genera el HTML de la página de Privacidad (función pura para pruebas).
pub fn render_page(
    stats: PrivacyStats,
    cfg: &Config,
    brand_tag: &str,
    notice: Option<&str>,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let mut html = String::with_capacity(4096);
    html.push_str(&crate::page_theme::page_start_config(
        tr("privacy.title"),
        PAGE_CSS,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str(&format!(
        "<header class=\"page-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">{}</p></div></header>",
        escape_html(tr("privacy.eyebrow")),
        escape_html(tr("privacy.title")),
        escape_html(tr("privacy.subtitle"))
    ));
    if let Some(text) = notice.filter(|t| !t.trim().is_empty()) {
        html.push_str("<p class=\"notice\" role=\"status\">");
        html.push_str(&escape_html(text.trim()));
        html.push_str("</p>");
    }

    let history_desc = if stats.history == 0 {
        tr("privacy.history_empty").to_string()
    } else {
        let key = if stats.history == 1 {
            "privacy.history_one"
        } else {
            "privacy.history_many"
        };
        tf(key, &[&stats.history.to_string()])
    };
    let downloads_desc = if stats.downloads == 0 {
        tr("privacy.downloads_empty").to_string()
    } else {
        let key = if stats.downloads == 1 {
            "privacy.downloads_one"
        } else {
            "privacy.downloads_many"
        };
        tf(key, &[&stats.downloads.to_string()])
    };
    let cache_desc = if stats.cache_pending {
        tr("privacy.cache_desc_pending").to_string()
    } else {
        tr("privacy.cache_desc").to_string()
    };
    let cache_chip = if stats.cache_pending {
        format!(
            " <span class=\"chip\">{}</span>",
            escape_html(tr("privacy.cache_pending_chip"))
        )
    } else {
        String::new()
    };

    html.push_str(&format!(
        "<section class=\"card\"><div class=\"lead\"><p>{}</p><a class=\"btn danger\" href=\"{CLEAR_URL}?what=all\">{}</a></div>",
        escape_html(tr("privacy.lead")),
        escape_html(tr("privacy.clear_all"))
    ));

    html.push_str(&format!(
        "<div class=\"item\"><div class=\"item-info\"><strong>{}</strong><small>{}</small></div><a class=\"btn\" href=\"{}?what=history\">{}</a></div>",
        escape_html(tr("privacy.history_title")),
        escape_html(&history_desc),
        CLEAR_URL,
        escape_html(tr("privacy.history_btn"))
    ));
    html.push_str(&format!(
        "<div class=\"item\"><div class=\"item-info\"><strong>{}</strong><small>{}</small></div><a class=\"btn\" href=\"{}?what=cookies\">{}</a></div>",
        escape_html(tr("privacy.cookies_title")),
        escape_html(tr("privacy.cookies_desc")),
        CLEAR_URL,
        escape_html(tr("privacy.cookies_btn"))
    ));
    html.push_str(&format!(
        "<div class=\"item\"><div class=\"item-info\"><strong>{}{cache_chip}</strong><small>{}</small></div><a class=\"btn\" href=\"{}?what=cache\">{}</a></div>",
        escape_html(tr("privacy.cache_title")),
        escape_html(&cache_desc),
        CLEAR_URL,
        escape_html(tr("privacy.cache_btn"))
    ));
    html.push_str(&format!(
        "<div class=\"item\"><div class=\"item-info\"><strong>{}</strong><small>{}</small></div><a class=\"btn\" href=\"{}?what=downloads\">{}</a></div>",
        escape_html(tr("privacy.downloads_title")),
        escape_html(&downloads_desc),
        CLEAR_URL,
        escape_html(tr("privacy.downloads_btn"))
    ));
    html.push_str("</section>");
    html.push_str(&format!(
        "<p class=\"foot-hint\">{}</p>",
        escape_html(tr("privacy.foot_hint"))
    ));
    html.push_str("</main></body></html>");
    html
}

/// URL `data:` de la página de Privacidad con el tema y la marca indicados.
pub fn page_url(cfg: &Config, brand_tag: &str, notice: Option<&str>) -> String {
    let stats = current_stats();
    crate::html::data_url(&render_page(stats, cfg, brand_tag, notice))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_clear_flag_is_applied_once_on_temp_base() {
        let base = std::env::temp_dir().join(format!("jupiter-privacy-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let cache = base.join("cef").join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("blob"), b"x").unwrap();
        // Sin marcador no se toca nada.
        assert!(!apply_startup_cleanup_in(&base));
        assert!(cache.is_dir());
        // Con marcador se borra la caché y el marcador; la segunda llamada ya no hace nada.
        mark_cache_clear_in(&base).unwrap();
        assert!(cache_flag_path_in(&base).is_file());
        assert!(apply_startup_cleanup_in(&base));
        assert!(!cache.exists());
        assert!(!cache_flag_path_in(&base).exists());
        assert!(!apply_startup_cleanup_in(&base));
        // Un marcador sin carpeta de caché también se limpia.
        mark_cache_clear_in(&base).unwrap();
        assert!(apply_startup_cleanup_in(&base));
        assert!(!cache_flag_path_in(&base).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn clear_action_parsing_is_strict() {
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear?what=history"),
            Some(ClearKind::History)
        );
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear?what=cache"),
            Some(ClearKind::Cache)
        );
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear?what=cookies"),
            Some(ClearKind::Cookies)
        );
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear?what=downloads"),
            Some(ClearKind::Downloads)
        );
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear?what=all"),
            Some(ClearKind::All)
        );
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear?what=all&x=1"),
            Some(ClearKind::All)
        );
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear?x=1&what=cache"),
            Some(ClearKind::Cache)
        );
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear?what=other"),
            None
        );
        assert_eq!(
            clear_kind_from_url("https://jupiter.invalid/privacy/clear"),
            None
        );
        assert_eq!(
            clear_kind_from_url("https://example.com/privacy/clear?what=all"),
            None
        );
        for (id, kind) in [
            ("history", ClearKind::History),
            ("downloads", ClearKind::Downloads),
            ("cache", ClearKind::Cache),
            ("cookies", ClearKind::Cookies),
            ("all", ClearKind::All),
        ] {
            assert_eq!(ClearKind::from_id(id), Some(kind));
            assert_eq!(kind.id(), id);
        }
        assert_eq!(ClearKind::from_id("nope"), None);
    }

    #[test]
    fn page_action_matches_page_and_clear_actions_only() {
        assert!(is_page_action("https://jupiter.invalid/privacy"));
        assert!(is_page_action("https://jupiter.invalid/privacy?x=1"));
        assert!(is_page_action("https://jupiter.invalid/privacy#arriba"));
        assert!(is_page_action(
            "https://jupiter.invalid/privacy/clear?what=history"
        ));
        assert!(!is_page_action("https://jupiter.invalid/privacy/clear"));
        assert!(!is_page_action("https://jupiter.invalid/privacy/other"));
        assert!(!is_page_action("https://jupiter.invalid/privacyx"));
        assert!(!is_page_action("https://example.com/privacy"));
    }

    #[test]
    fn render_shows_counts_actions_and_escapes_notice() {
        let stats = PrivacyStats {
            history: 3,
            downloads: 1,
            cache_pending: false,
        };
        let html = render_page(
            stats,
            &Config::default(),
            "Rust · CEF",
            Some("Borrado <todo> & 1"),
        );
        assert!(html.contains("<title>Privacidad</title>"));
        assert!(html.contains("3 visitas guardadas"));
        assert!(html.contains("1 descarga en la lista"));
        assert!(html.contains("https://jupiter.invalid/privacy/clear?what=all"));
        assert!(html.contains("https://jupiter.invalid/privacy/clear?what=history"));
        assert!(html.contains("https://jupiter.invalid/privacy/clear?what=cookies"));
        assert!(html.contains("https://jupiter.invalid/privacy/clear?what=cache"));
        assert!(html.contains("https://jupiter.invalid/privacy/clear?what=downloads"));
        assert!(html.contains("Borrado &lt;todo&gt; &amp; 1"));
        assert!(!html.contains("Borrado <todo>"));
        assert!(html.contains("Rust · CEF"));
        assert!(html.contains("No borra marcadores"));
        assert!(!html.contains("Limpieza pendiente al reiniciar"));

        let pending = PrivacyStats {
            history: 0,
            downloads: 0,
            cache_pending: true,
        };
        let html = render_page(pending, &Config::default(), "CEF", None);
        assert!(html.contains("No hay visitas guardadas."));
        assert!(html.contains("No hay descargas registradas en esta sesión."));
        assert!(html.contains("Limpieza pendiente al reiniciar"));
        assert!(!html.contains("role=\"status\""));

        let en_cfg = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let en = render_page(
            PrivacyStats {
                history: 3,
                downloads: 0,
                cache_pending: false,
            },
            &en_cfg,
            "CEF",
            None,
        );
        assert!(en.contains("<title>Privacy</title>"));
        assert!(en.contains("3 saved visits"));
        assert!(en.contains("Clear history"));
        assert!(en.contains("No downloads recorded in this session."));
        let ru_cfg = Config {
            language: "ru".to_string(),
            ..Config::default()
        };
        let ru = render_page(pending, &ru_cfg, "CEF", None);
        assert!(ru.contains("<title>Приватность</title>"));
        assert!(ru.contains("Очистить историю"));
        assert!(ru.contains("Очистка при следующем запуске"));
        assert!(html.contains("CEF"));
        assert!(!html.contains("Rust · CEF"));
    }
}
