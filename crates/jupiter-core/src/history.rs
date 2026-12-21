//! Historial de navegación en Rust (persistente en disco) y página interna `Ctrl+H`.
//!
//! Archivo: `<data_dir>/history.txt`, una línea por visita:
//!   `segundos_unix<TAB>url<TAB>título`
//! Se guardan como máximo las últimas `MAX_ENTRIES` visitas. La página del historial es
//! HTML autocontenido (sin servidor ni red) con búsqueda instantánea en el propio JS.

use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::{self, Config};

const MAX_ENTRIES: usize = 500;
const TITLE: &str = "Historial";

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
    let mut html = String::with_capacity(4096 + entries.len() * 260);
    html.push_str(&crate::page_theme::page_start_config(TITLE, PAGE_STYLE, cfg));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str("<header class=\"page-head\"><div><p class=\"eyebrow\">Actividad</p><h1>");
    html.push_str(TITLE);
    html.push_str("</h1><p class=\"subtitle\">");
    if entries.is_empty() {
        html.push_str("Tus últimas visitas aparecerán aquí.");
    } else if entries.len() == 1 {
        html.push_str("1 visita guardada");
    } else {
        html.push_str(&format!("{} visitas guardadas", entries.len()));
    }
    html.push_str("</p></div><div class=\"search\">");
    html.push_str(crate::page_theme::search_icon());
    html.push_str("<input id=\"q\" type=\"search\" autofocus autocomplete=\"off\" placeholder=\"Buscar por título o URL\"></div></header>");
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
        "Aún no hay historial."
    } else {
        "Sin resultados."
    });
    html.push_str("</span></div></section></main><script>");
    html.push_str(
        r#"
const input = document.getElementById('q');
const items = Array.from(document.querySelectorAll('.entry'));
const empty = document.getElementById('empty');
const emptyMsg = document.getElementById('empty-msg');
for (const t of document.querySelectorAll('time[data-ts]')) {
  const d = new Date(Number(t.dataset.ts) * 1000);
  t.textContent = d.toLocaleString('es-ES', { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit' });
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
  emptyMsg.textContent = items.length ? 'Sin resultados.' : 'Aún no hay historial.';
}
input.addEventListener('input', filter);
filter();
"#,
    );
    html.push_str("</script></body></html>");
    html
}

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
        let mut cfg = Config::default();
        cfg.accent = "rose".to_string();
        cfg.page_theme = "ocean".to_string();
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
}
