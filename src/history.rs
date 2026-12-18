//! Historial de navegación en Rust (persistente en disco) y página interna `Ctrl+H`.
//!
//! Archivo: `<data_dir>/history.txt`, una línea por visita:
//!   `segundos_unix<TAB>url<TAB>título`
//! Se guardan como máximo las últimas `MAX_ENTRIES` visitas. La página del historial es
//! HTML autocontenido (sin servidor ni red) con búsqueda instantánea en el propio JS.

use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config;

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

/// URL `data:` de la página interna del historial.
pub fn page_url() -> String {
    crate::state::html_data_url(&render_page(&recent()))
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
*{box-sizing:border-box}
html,body{margin:0;min-height:100%}
body{background:radial-gradient(1100px 650px at 50% -10%,#1d2440 0%,#0f1117 55%);color:#eef1f6;font-family:'Segoe UI',system-ui,sans-serif}
main{max-width:920px;margin:0 auto;padding:44px 24px 64px}
header{display:flex;align-items:center;gap:16px;flex-wrap:wrap;margin-bottom:22px}
h1{margin:0;font-size:32px;letter-spacing:.01em;background:linear-gradient(120deg,#fff,#b7adff 60%,#8fb6ff);-webkit-background-clip:text;background-clip:text;color:transparent}
.search{flex:1;min-width:220px}
input[type=search]{width:100%;height:44px;border-radius:22px;border:1px solid rgba(255,255,255,.14);background:rgba(13,16,23,.85);color:#eef1f6;font-size:15px;padding:0 20px;outline:none}
input[type=search]:focus{border-color:#7c6cff;box-shadow:0 0 0 4px rgba(124,108,255,.2)}
.card{padding:8px 18px;border:1px solid rgba(255,255,255,.09);border-radius:16px;background:rgba(19,23,33,.78);box-shadow:0 18px 55px rgba(0,0,0,.35)}
.entry{display:flex;align-items:center;gap:16px;padding:12px 4px;border-top:1px solid rgba(255,255,255,.07)}
.entry:first-child{border-top:none}
.entry a{flex:1;min-width:0;display:flex;flex-direction:column;gap:3px;text-decoration:none;color:#eef1f6}
.entry a:hover .title{color:#b7adff;text-decoration:underline}
.title{font-weight:600;font-size:15px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
.url{color:#8f98a8;font-size:12.5px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
time{flex-shrink:0;color:#7f8898;font-size:12px;font-variant-numeric:tabular-nums}
.empty{padding:34px 12px;text-align:center;color:#8f98a8}
[hidden]{display:none !important}
"#;

/// Genera el HTML del historial (función pura para pruebas).
pub fn render_page(entries: &[HistoryEntry]) -> String {
    let mut html = String::with_capacity(4096 + entries.len() * 220);
    html.push_str("<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\">");
    html.push_str("<title>");
    html.push_str(TITLE);
    html.push_str("</title><style>");
    html.push_str(PAGE_STYLE);
    html.push_str("</style></head><body><main><header><h1>");
    html.push_str(TITLE);
    html.push_str("</h1><div class=\"search\"><input id=\"q\" type=\"search\" autofocus autocomplete=\"off\" placeholder=\"Buscar en el historial\"></div></header><section class=\"card\"><ul id=\"list\" style=\"list-style:none;margin:0;padding:0\">");
    for entry in entries {
        let url = escape_html(&entry.url);
        let title = if entry.title.trim().is_empty() {
            host_of(&entry.url)
        } else {
            entry.title.trim().to_string()
        };
        let title = escape_html(&title);
        let search = escape_html(&format!("{} {}", title, entry.url).to_lowercase());
        html.push_str(&format!(
            "<li class=\"entry\" data-search=\"{search}\"><a href=\"{url}\" title=\"{url}\"><span class=\"title\">{title}</span><span class=\"url\">{url}</span></a><time data-ts=\"{}\"></time></li>",
            entry.visited_at
        ));
    }
    html.push_str("</ul><div id=\"empty\" class=\"empty\">");
    html.push_str(if entries.is_empty() {
        "Aún no hay historial."
    } else {
        "Sin resultados."
    });
    html.push_str("</div></section></main><script>");
    html.push_str(
        r#"
const input = document.getElementById('q');
const items = Array.from(document.querySelectorAll('.entry'));
const empty = document.getElementById('empty');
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
  empty.textContent = items.length ? 'Sin resultados.' : 'Aún no hay historial.';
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

    #[test]
    fn render_escapes_html_and_uses_host_when_title_empty() {
        let html = render_page(&sample());
        assert!(html.contains("https://example.com/a?x=1&amp;y=2"));
        assert!(html.contains("Ejemplo &amp; Cía"));
        assert!(html.contains(">example.org<"));
        assert!(!html.contains("<script>alert"));
    }

    #[test]
    fn render_shows_empty_message_without_entries() {
        let html = render_page(&[]);
        assert!(html.contains("Aún no hay historial."));
        assert!(!html.contains("class=\"entry\""));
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
