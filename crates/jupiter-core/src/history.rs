//! Historial de navegación en Rust (persistente en disco) y página interna `Ctrl+H`.
//!
//! URL interna de la página: `https://jupiter.invalid/history` (y acciones de importación en
//! `history_import::IMPORT_URL`).
//!
//! Archivo: `<data_dir>/history.txt`, una línea por visita:
//!   `segundos_unix<TAB>url<TAB>título`
//! Se guardan como máximo las últimas `MAX_ENTRIES` visitas. La página del historial es
//! HTML autocontenido (sin servidor ni red) con búsqueda instantánea en el propio JS.

use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::{self, Config};
use crate::history_import::IMPORT_URL;

const MAX_ENTRIES: usize = 500;
pub const TITLE: &str = "Historial";
/// URL interna que abre la página del historial (`Ctrl+H` o enlace desde otra página).
pub const OPEN_URL: &str = "https://jupiter.invalid/history";

/// `true` si la URL es la acción interna que abre la página del historial (no `/history/import`).
pub fn is_page_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(OPEN_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visited_at: u64,
}

static ENTRIES: OnceLock<Mutex<Vec<HistoryEntry>>> = OnceLock::new();

fn entries_lock() -> &'static Mutex<Vec<HistoryEntry>> {
    ENTRIES.get_or_init(|| Mutex::new(load_file()))
}

fn history_file() -> std::path::PathBuf {
    config::data_dir().join("history.txt")
}

/// Registra una visita (solo URLs http/https).
pub fn record(url: &str, title: &str) {
    if !is_web_url(url) {
        return;
    }
    let entry = HistoryEntry {
        url: url.to_string(),
        title: title.trim().to_string(),
        visited_at: now_secs(),
    };
    let Ok(mut entries) = entries_lock().lock() else {
        return;
    };
    entries.push(entry);
    if entries.len() > MAX_ENTRIES {
        let excess = entries.len() - MAX_ENTRIES;
        entries.drain(0..excess);
    }
    save_locked(&entries);
}

/// Pone/actualiza el título de la visita más reciente a `url` cuando llega `on_title_change`.
pub fn update_title(url: &str, title: &str) {
    let title = title.trim();
    if title.is_empty() || !is_web_url(url) {
        return;
    }
    let Ok(mut entries) = entries_lock().lock() else {
        return;
    };
    let Some(entry) = entries.iter_mut().rev().find(|entry| entry.url == url) else {
        return;
    };
    if entry.title == title {
        return;
    }
    entry.title = title.to_string();
    save_locked(&entries);
}

/// Fusiona visitas importadas con las existentes (pura para pruebas): por URL conserva la más
/// reciente (y su título si viene informado), ordena de más antigua a más reciente (formato
/// interno) y recorta a `max`. Devuelve `(nuevas, ya existentes)`.
pub fn merge_history(
    entries: &mut Vec<HistoryEntry>,
    imported: Vec<HistoryEntry>,
    max: usize,
) -> (usize, usize) {
    let mut added = 0usize;
    let mut existing = 0usize;
    for entry in imported {
        let url = entry.url.trim();
        if !is_web_url(url) {
            continue;
        }
        let title = entry.title.trim();
        if let Some(current) = entries.iter_mut().find(|e| e.url == url) {
            existing += 1;
            if entry.visited_at > current.visited_at {
                current.visited_at = entry.visited_at;
                if !title.is_empty() {
                    current.title = title.to_string();
                }
            } else if current.title.is_empty() && !title.is_empty() {
                current.title = title.to_string();
            }
        } else {
            added += 1;
            entries.push(HistoryEntry {
                url: url.to_string(),
                title: title.to_string(),
                visited_at: entry.visited_at,
            });
        }
    }
    entries.sort_by_key(|e| e.visited_at);
    if entries.len() > max {
        let excess = entries.len() - max;
        entries.drain(0..excess);
    }
    (added, existing)
}

/// Importa visitas (p. ej. del historial de otro navegador) al historial de Jupiter y lo guarda.
/// Devuelve `(nuevas, ya existentes)`.
pub fn import_entries(imported: Vec<HistoryEntry>) -> (usize, usize) {
    let Ok(mut entries) = entries_lock().lock() else {
        return (0, imported.len());
    };
    let result = merge_history(&mut entries, imported, MAX_ENTRIES);
    save_locked(&entries);
    result
}

/// Borra todo el historial (memoria y `history.txt`). Devuelve cuántas visitas había.
pub fn clear() -> usize {
    let Ok(mut entries) = entries_lock().lock() else {
        return 0;
    };
    let count = entries.len();
    entries.clear();
    let _ = std::fs::remove_file(history_file());
    count
}

/// Entradas más recientes primero.
pub fn recent() -> Vec<HistoryEntry> {
    let Ok(mut entries) = entries_lock().lock() else {
        return Vec::new();
    };
    entries.reverse();
    entries.clone()
}

/// URL `data:` de la página interna del historial con el tema e marca indicados.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page(&recent(), cfg, brand_tag))
}

/// URL `data:` del historial con un aviso (resultado de importar).
pub fn page_url_with_notice(notice: &str, cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page_with_notice(&recent(), cfg, brand_tag, Some(notice)))
}

fn is_web_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn load_file() -> Vec<HistoryEntry> {
    let Ok(text) = std::fs::read_to_string(history_file()) else {
        return Vec::new();
    };
    parse_entries(&text)
}

fn save_locked(entries: &[HistoryEntry]) {
    let dir = config::data_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = std::fs::write(history_file(), format_entries(entries));
}

fn clean_field(s: &str) -> String {
    s.replace(['\n', '\r', '\t'], " ")
}

fn format_entries(entries: &[HistoryEntry]) -> String {
    let mut out = String::new();
    for entry in entries {
        out.push_str(&format!(
            "{}\t{}\t{}\n",
            entry.visited_at,
            clean_field(&entry.url),
            clean_field(&entry.title)
        ));
    }
    out
}

fn parse_entries(text: &str) -> Vec<HistoryEntry> {
    let mut entries = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(3, '\t');
        let Some(ts) = parts.next().and_then(|v| v.parse::<u64>().ok()) else {
            continue;
        };
        let Some(url) = parts.next().map(str::trim) else {
            continue;
        };
        if !is_web_url(url) {
            continue;
        }
        let title = parts.next().unwrap_or("").trim();
        entries.push(HistoryEntry {
            visited_at: ts,
            url: url.to_string(),
            title: title.to_string(),
        });
    }
    if entries.len() > MAX_ENTRIES {
        let excess = entries.len() - MAX_ENTRIES;
        entries.drain(0..excess);
    }
    entries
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

fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    rest.split('/')
        .next()
        .unwrap_or(rest)
        .trim_start_matches("www.")
        .to_string()
}

const PAGE_STYLE: &str = r#"
.entry{display:grid;grid-template-columns:36px minmax(0,1fr) auto;align-items:center;gap:14px;padding:12px;border-radius:13px;border:1px solid transparent;transition:background .15s,border-color .15s}
.entry+.entry{margin-top:2px}
.entry:hover{background:rgba(255,255,255,.035);border-color:rgba(255,255,255,.06)}
.entry a{min-width:0;display:flex;flex-direction:column;gap:3px;text-decoration:none;color:var(--text)}
.entry a:hover .title{color:var(--accent-text)}
.badge{width:34px;height:34px;border-radius:11px;display:grid;place-items:center;font-weight:750;font-size:13px;color:#10131c;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));box-shadow:0 5px 16px rgba(var(--accent-rgb),.18)}
.title{font-weight:650;font-size:14.5px;color:var(--text-strong);overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
.url{color:var(--muted);font-size:12.5px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
time{flex-shrink:0;color:var(--faint);font-size:11.5px;font-variant-numeric:tabular-nums;padding:5px 9px;border-radius:999px;background:rgba(255,255,255,.04);border:1px solid var(--border)}
.notice{margin:0 0 14px;padding:11px 14px;border-radius:12px;border:1px solid rgba(126,226,168,.28);background:rgba(126,226,168,.08);color:#c9f3da;font-size:12.5px;font-weight:600}
.import-box{margin:0 0 14px;padding:12px 14px;border-radius:13px;border:1px solid var(--border);background:rgba(255,255,255,.025)}
.import-box summary{cursor:pointer;font-weight:650;font-size:13px;color:var(--text-strong);list-style:none;display:flex;align-items:center;gap:8px}
.import-box summary::-webkit-details-marker{display:none}
.import-box summary::before{content:'+';display:inline-grid;place-items:center;width:20px;height:20px;border-radius:7px;background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.28);color:var(--accent-text);font-weight:800;font-size:12px}
.import-box[open] summary::before{content:'−'}
.import-actions{display:flex;gap:6px;flex-wrap:wrap;margin:10px 0 0}
.import-btn{display:inline-flex;align-items:center;height:32px;padding:0 13px;border-radius:10px;font-size:12px;font-weight:700;text-decoration:none;color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2))}
.import-btn.ghost{color:var(--accent-text);background:rgba(var(--accent-rgb),.10);border:1px solid rgba(var(--accent-rgb),.32)}
.import-btn:hover{filter:brightness(1.08)}
.import-hint{margin:10px 0 0;color:var(--muted);font-size:12px;line-height:1.55}
.import-hint code{font-family:ui-monospace,Consolas,monospace;font-size:11.5px}
@media(max-width:640px){.entry{grid-template-columns:34px minmax(0,1fr)} time{grid-column:2;justify-self:start}}
"#;

fn initial_of(text: &str) -> String {
    text.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_string())
}

/// Genera el HTML del historial (función pura para pruebas).
pub fn render_page(entries: &[HistoryEntry], cfg: &Config, brand_tag: &str) -> String {
    render_page_with_notice(entries, cfg, brand_tag, None)
}

/// Igual que `render_page` pero con un aviso opcional (p. ej. resultado de importar historial).
pub fn render_page_with_notice(
    entries: &[HistoryEntry],
    cfg: &Config,
    brand_tag: &str,
    notice: Option<&str>,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let mut html = String::with_capacity(4096 + entries.len() * 260);
    html.push_str(&crate::page_theme::page_start_config(
        tr("history.title"),
        PAGE_STYLE,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str(&format!(
        "<header class=\"page-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">",
        escape_html(tr("history.eyebrow")),
        escape_html(tr("history.title"))
    ));
    if entries.is_empty() {
        html.push_str(&escape_html(tr("history.subtitle_empty")));
    } else if entries.len() == 1 {
        html.push_str(&escape_html(&tf("history.subtitle_one", &["1"])));
    } else {
        html.push_str(&escape_html(&tf(
            "history.subtitle_many",
            &[&entries.len().to_string()],
        )));
    }
    html.push_str("</p></div><div class=\"search\">");
    html.push_str(crate::page_theme::search_icon());
    html.push_str(&format!(
        "<input id=\"q\" type=\"search\" autofocus autocomplete=\"off\" aria-label=\"{}\" placeholder=\"{}\"></div></header>",
        escape_html(tr("history.search_aria")),
        escape_html(tr("history.search_placeholder"))
    ));
    if let Some(text) = notice.filter(|t| !t.trim().is_empty()) {
        html.push_str("<p class=\"notice\" role=\"status\">");
        html.push_str(&escape_html(text.trim()));
        html.push_str("</p>");
    }
    html.push_str(&format!(
        "<details class=\"import-box\"><summary>{}</summary><div class=\"import-actions\">",
        escape_html(tr("history.import_summary"))
    ));
    for (id, label) in [
        ("chrome", "Chrome"),
        ("edge", "Edge"),
        ("brave", "Brave"),
        ("firefox", "Firefox"),
    ] {
        html.push_str(&format!(
            "<a class=\"import-btn\" href=\"{IMPORT_URL}?browser={id}\">{label}</a>"
        ));
    }
    html.push_str(&format!(
        "<a class=\"import-btn ghost\" href=\"{IMPORT_URL}/file\">{}</a></div><p class=\"import-hint\">{}</p></details>",
        escape_html(tr("history.import_pick")),
        tr("history.import_hint")
    ));
    html.push_str("<section class=\"card\"><ul id=\"list\" style=\"list-style:none;margin:0;padding:0\">");
    for entry in entries {
        let url = escape_html(&entry.url);
        let raw_title = if entry.title.trim().is_empty() {
            host_of(&entry.url)
        } else {
            entry.title.trim().to_string()
        };
        let badge = escape_html(&initial_of(&raw_title));
        let title = escape_html(&raw_title);
        let search = escape_html(&format!("{} {}", raw_title, entry.url).to_lowercase());
        html.push_str(&format!(
            "<li class=\"entry\" data-search=\"{search}\"><span class=\"badge\" aria-hidden=\"true\">{badge}</span><a href=\"{url}\" title=\"{url}\"><span class=\"title\">{title}</span><span class=\"url\">{url}</span></a><time data-ts=\"{}\"></time></li>",
            entry.visited_at
        ));
    }
    html.push_str("</ul><div id=\"empty\" class=\"empty\"");
    if !entries.is_empty() {
        html.push_str(" hidden");
    }
    html.push_str("><span class=\"empty-icon\"><svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\"><circle cx=\"12\" cy=\"12\" r=\"8.5\"/><path d=\"M12 7.5V12l3 2\"/></svg></span><span id=\"empty-msg\">");
    html.push_str(if entries.is_empty() {
        tr("history.empty_no_history")
    } else {
        tr("history.empty_no_results")
    });
    html.push_str("</span></div></section></main>");
    html.push_str(&crate::i18n::js_bundle(lang, HISTORY_JS_KEYS));
    html.push_str("<script>");
    html.push_str(
        r#"
const T = window.__JUPITER_I18N || {};
function tx(k, fb) { return T[k] || fb; }
const input = document.getElementById('q');
const items = Array.from(document.querySelectorAll('.entry'));
const empty = document.getElementById('empty');
const emptyMsg = document.getElementById('empty-msg');
for (const t of document.querySelectorAll('time[data-ts]')) {
  const d = new Date(Number(t.dataset.ts) * 1000);
  t.textContent = d.toLocaleString(tx('history.js_locale', 'es-ES'), { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit' });
}
function filter() {
  const q = input.value.trim().toLowerCase();
  let shown = 0;
  for (const el of items) {
    const ok = !q || (el.dataset.search || '').includes(q);
    el.hidden = !ok;
    if (ok) shown++;
  }
  empty.hidden = shown > 0;
  emptyMsg.textContent = items.length ? tx('history.empty_no_results', 'Sin resultados.') : tx('history.empty_no_history', 'Aún no hay historial.');
}
input.addEventListener('input', filter);
filter();
"#,
    );
    html.push_str("</script></body></html>");
    html
}

const HISTORY_JS_KEYS: &[&str] = &[
    "history.js_locale",
    "history.empty_no_results",
    "history.empty_no_history",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<HistoryEntry> {
        vec![
            HistoryEntry {
                url: "https://example.com/a?x=1&y=2".to_string(),
                title: "Ejemplo & Cía".to_string(),
                visited_at: 1_700_000_000,
            },
            HistoryEntry {
                url: "https://example.org/".to_string(),
                title: String::new(),
                visited_at: 1_700_000_100,
            },
        ]
    }

    #[test]
    fn entries_roundtrip() {
        let original = sample();
        assert_eq!(parse_entries(&format_entries(&original)), original);
    }

    #[test]
    fn invalid_lines_and_urls_are_ignored() {
        let text = "basura\n123\tjavascript:alert(1)\tmalo\n456\thttps://example.com/\tBien\n";
        let parsed = parse_entries(text);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].url, "https://example.com/");
    }

    fn render(entries: &[HistoryEntry]) -> String {
        render_page(entries, &Config::default(), "Rust · CEF")
    }

    #[test]
    fn render_escapes_html_and_uses_host_when_title_empty() {
        let html = render(&sample());
        assert!(html.contains("https://example.com/a?x=1&amp;y=2"));
        assert!(html.contains("Ejemplo &amp; Cía"));
        assert!(html.contains(">example.org<"));
        assert!(!html.contains("<script>alert"));
    }

    #[test]
    fn render_shows_empty_message_without_entries() {
        let html = render(&[]);
        assert!(html.contains("Aún no hay historial."));
        assert!(!html.contains("class=\"entry\""));
    }

    #[test]
    fn render_uses_config_theme_and_brand_tag() {
        let cfg = Config {
            accent: "rose".to_string(),
            page_theme: "ocean".to_string(),
            ..Config::default()
        };
        let html = render_page(&[], &cfg, "Servo");
        assert!(html.contains("--accent:#e65c8e"));
        assert!(html.contains("--bg:#06111a"));
        assert!(html.contains("<span class=\"tag\">Servo</span>"));
        assert!(!html.contains("Rust · CEF"));
    }

    #[test]
    fn clean_field_removes_tabs_and_newlines() {
        let entry = HistoryEntry {
            url: "https://example.com/".to_string(),
            title: "Hola\ntab\taquí".to_string(),
            visited_at: 1,
        };
        let text = format_entries(&[entry]);
        assert_eq!(text.matches('\n').count(), 1);
        assert_eq!(text.matches('\t').count(), 2);
        assert_eq!(parse_entries(&text)[0].title, "Hola tab aquí");
    }

    #[test]
    fn merge_history_keeps_newest_per_url_and_caps_oldest() {
        let mut entries = vec![
            HistoryEntry {
                url: "https://a.example/".to_string(),
                title: "A viejo".to_string(),
                visited_at: 100,
            },
            HistoryEntry {
                url: "https://b.example/".to_string(),
                title: String::new(),
                visited_at: 200,
            },
        ];
        let imported = vec![
            HistoryEntry {
                url: "https://a.example/".to_string(),
                title: "A nuevo".to_string(),
                visited_at: 300,
            },
            HistoryEntry {
                url: "https://b.example/".to_string(),
                title: "B antiguo".to_string(),
                visited_at: 150,
            },
            HistoryEntry {
                url: "https://c.example/".to_string(),
                title: "C".to_string(),
                visited_at: 400,
            },
            HistoryEntry {
                url: "ftp://no-web.example/".to_string(),
                title: "FTP".to_string(),
                visited_at: 500,
            },
        ];
        let (added, existing) = merge_history(&mut entries, imported, 2);
        assert_eq!((added, existing), (1, 2));
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].url, "https://a.example/");
        assert_eq!(entries[0].title, "A nuevo");
        assert_eq!(entries[0].visited_at, 300);
        assert_eq!(entries[1].url, "https://c.example/");
        assert_eq!(entries[1].visited_at, 400);
        // b conserva su visita más reciente (200) aunque la importada era más antigua.
        let mut entries = vec![HistoryEntry {
            url: "https://b.example/".to_string(),
            title: String::new(),
            visited_at: 200,
        }];
        merge_history(
            &mut entries,
            vec![HistoryEntry {
                url: "https://b.example/".to_string(),
                title: "B".to_string(),
                visited_at: 150,
            }],
            10,
        );
        assert_eq!(entries[0].visited_at, 200);
        assert_eq!(entries[0].title, "B");
    }

    #[test]
    fn render_has_import_panel_and_escaped_notice() {
        let html = render_page_with_notice(&sample(), &Config::default(), "CEF", Some("Importadas <3> & 1"));
        assert!(html.contains("Importar historial de otro navegador"));
        assert!(html.contains(&format!("href=\"{IMPORT_URL}?browser=chrome\"")));
        assert!(html.contains(&format!("href=\"{IMPORT_URL}?browser=edge\"")));
        assert!(html.contains(&format!("href=\"{IMPORT_URL}?browser=brave\"")));
        assert!(html.contains(&format!("href=\"{IMPORT_URL}?browser=firefox\"")));
        assert!(html.contains(&format!("href=\"{IMPORT_URL}/file\"")));
        assert!(html.contains("class=\"notice\" role=\"status\">Importadas &lt;3&gt; &amp; 1</p>"));
        assert!(html.contains("places.sqlite"));
        let plain = render(&sample());
        assert!(plain.contains("Importar historial de otro navegador"));
        assert!(!plain.contains("class=\"notice\""));
    }

    #[test]
    fn renders_translated_for_english_and_russian() {
        let cfg = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let html = render_page(&sample(), &cfg, "CEF");
        assert!(html.contains("<title>History</title>"));
        assert!(html.contains("Import history from another browser"));
        assert!(html.contains("Choose file…"));
        assert!(html.contains("\"history.js_locale\":\"en-US\""));
        let ru_cfg = Config {
            language: "ru".to_string(),
            ..Config::default()
        };
        let ru = render_page(&sample(), &ru_cfg, "CEF");
        assert!(ru.contains("<title>История</title>"));
        assert!(ru.contains("Импорт истории из другого браузера"));
        assert!(ru.contains("\"history.js_locale\":\"ru-RU\""));
        for lang in crate::i18n::LANGUAGES {
            let keys = crate::i18n::catalog_keys(lang.code);
            for key in HISTORY_JS_KEYS {
                assert!(keys.contains(*key), "falta {key} en {}", lang.code);
            }
        }
    }
}
