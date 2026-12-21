//! Marcadores persistentes en Rust y página interna (`Ctrl+Mayús+O`).
//!
//! Archivo: `<data_dir>/bookmarks.txt`, una línea por marcador:
//!   `segundos_unix<TAB>url<TAB>título`
//! La barra de herramientas usa la estrella (`Ctrl+D`) para añadir/quitar el marcador de la
//! pestaña activa. La página de marcadores es HTML autocontenido con búsqueda instantánea.

use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::{self, Config};

const MAX_BOOKMARKS: usize = 1000;
const TITLE: &str = "Marcadores";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    pub url: String,
    pub title: String,
    pub added_at: u64,
}

static BOOKMARKS: OnceLock<Mutex<Vec<Bookmark>>> = OnceLock::new();

fn bookmarks_lock() -> &'static Mutex<Vec<Bookmark>> {
    BOOKMARKS.get_or_init(|| Mutex::new(load_file()))
}

fn bookmarks_file() -> std::path::PathBuf {
    config::data_dir().join("bookmarks.txt")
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

fn load_file() -> Vec<Bookmark> {
    let Ok(text) = std::fs::read_to_string(bookmarks_file()) else {
        return Vec::new();
    };
    parse_bookmarks(&text)
}

fn save_locked(bookmarks: &[Bookmark]) {
    let dir = config::data_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = std::fs::write(bookmarks_file(), format_bookmarks(bookmarks));
}

fn clean_field(s: &str) -> String {
    s.replace(['\n', '\r', '\t'], " ")
}

fn format_bookmarks(bookmarks: &[Bookmark]) -> String {
    let mut out = String::new();
    for bookmark in bookmarks {
        out.push_str(&format!(
            "{}\t{}\t{}\n",
            bookmark.added_at,
            clean_field(&bookmark.url),
            clean_field(&bookmark.title)
        ));
    }
    out
}

fn parse_bookmarks(text: &str) -> Vec<Bookmark> {
    let mut bookmarks: Vec<Bookmark> = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(3, '\t');
        let Some(ts) = parts.next().and_then(|v| v.parse::<u64>().ok()) else {
            continue;
        };
        let Some(url) = parts.next().map(str::trim) else {
            continue;
        };
        if !is_web_url(url) || bookmarks.iter().any(|b| b.url == url) {
            continue;
        }
        let title = parts.next().unwrap_or("").trim();
        bookmarks.push(Bookmark {
            url: url.to_string(),
            title: title.to_string(),
            added_at: ts,
        });
    }
    if bookmarks.len() > MAX_BOOKMARKS {
        let excess = bookmarks.len() - MAX_BOOKMARKS;
        bookmarks.drain(0..excess);
    }
    bookmarks
}

/// Lista de marcadores en orden de inserción.
pub fn all() -> Vec<Bookmark> {
    let Ok(bookmarks) = bookmarks_lock().lock() else {
        return Vec::new();
    };
    bookmarks.clone()
}

/// ¿La URL está en marcadores?
pub fn contains(url: &str) -> bool {
    let Ok(bookmarks) = bookmarks_lock().lock() else {
        return false;
    };
    bookmarks.iter().any(|bookmark| bookmark.url == url)
}

/// Añade o quita un marcador. Devuelve si quedó marcado (`true`) o desmarcado (`false`).
pub fn toggle(url: &str, title: &str) -> bool {
    if !is_web_url(url) {
        return false;
    }
    let Ok(mut bookmarks) = bookmarks_lock().lock() else {
        return false;
    };
    if bookmarks.iter().any(|bookmark| bookmark.url == url) {
        bookmarks.retain(|bookmark| bookmark.url != url);
        save_locked(&bookmarks);
        return false;
    }
    bookmarks.push(Bookmark {
        url: url.to_string(),
        title: title.trim().to_string(),
        added_at: now_secs(),
    });
    if bookmarks.len() > MAX_BOOKMARKS {
        let excess = bookmarks.len() - MAX_BOOKMARKS;
        bookmarks.drain(0..excess);
    }
    save_locked(&bookmarks);
    true
}

/// Actualiza el título del marcador de una URL (cuando llega `on_title_change`).
pub fn update_title(url: &str, title: &str) {
    let title = title.trim();
    if title.is_empty() || !is_web_url(url) {
        return;
    }
    let Ok(mut bookmarks) = bookmarks_lock().lock() else {
        return;
    };
    let Some(bookmark) = bookmarks.iter_mut().find(|bookmark| bookmark.url == url) else {
        return;
    };
    if bookmark.title == title {
        return;
    }
    bookmark.title = title.to_string();
    save_locked(&bookmarks);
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
.entry{display:grid;grid-template-columns:36px minmax(0,1fr);align-items:center;gap:14px;padding:12px;border-radius:13px;border:1px solid transparent;transition:background .15s,border-color .15s}
.entry+.entry{margin-top:2px}
.entry:hover{background:rgba(255,255,255,.035);border-color:rgba(255,255,255,.06)}
.entry a{min-width:0;display:flex;flex-direction:column;gap:3px;text-decoration:none;color:var(--text)}
.entry a:hover .title{color:#ffe0ad}
.badge{width:34px;height:34px;border-radius:11px;display:grid;place-items:center;font-weight:750;font-size:13px;color:#2a1608;background:linear-gradient(135deg,#ffe0ad,#ff9d6c);box-shadow:0 5px 16px rgba(232,149,74,.20)}
.title{font-weight:650;font-size:14.5px;color:var(--text-strong);overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
.url{color:var(--muted);font-size:12.5px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
"#;

fn initial_of(text: &str) -> String {
    text.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_string())
}

/// Genera el HTML de la página de marcadores (función pura para pruebas).
pub fn render_page(bookmarks: &[Bookmark], cfg: &Config, brand_tag: &str) -> String {
    let mut html = String::with_capacity(2048 + bookmarks.len() * 260);
    html.push_str(&crate::page_theme::page_start_config(TITLE, PAGE_STYLE, cfg));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str("<header class=\"page-head\"><div><p class=\"eyebrow\">Colección</p><h1>");
    html.push_str(TITLE);
    html.push_str("</h1><p class=\"subtitle\">");
    if bookmarks.is_empty() {
        html.push_str("Guarda tus páginas favoritas para tenerlas a mano.");
    } else if bookmarks.len() == 1 {
        html.push_str("1 enlace guardado");
    } else {
        html.push_str(&format!("{} enlaces guardados", bookmarks.len()));
    }
    html.push_str("</p></div><div class=\"search\">");
    html.push_str(crate::page_theme::search_icon());
    html.push_str("<input id=\"q\" type=\"search\" autofocus autocomplete=\"off\" placeholder=\"Buscar en marcadores\"></div></header>");
    html.push_str("<p class=\"hint\"><span class=\"chip\">★ Ctrl+D</span> Añade o quita marcadores desde la estrella de la barra en cualquier página.</p>");
    html.push_str("<section class=\"card\"><ul id=\"list\" style=\"list-style:none;margin:0;padding:0\">");
    for bookmark in bookmarks {
        let url = escape_html(&bookmark.url);
        let raw_title = if bookmark.title.trim().is_empty() {
            host_of(&bookmark.url)
        } else {
            bookmark.title.trim().to_string()
        };
        let badge = escape_html(&initial_of(&raw_title));
        let title_escaped = escape_html(&raw_title);
        let search = escape_html(&format!("{raw_title} {}", bookmark.url).to_lowercase());
        html.push_str(&format!(
            "<li class=\"entry\" data-search=\"{search}\"><span class=\"badge\" aria-hidden=\"true\">{badge}</span><a href=\"{url}\" title=\"{url}\"><span class=\"title\">{title_escaped}</span><span class=\"url\">{url}</span></a></li>"
        ));
    }
    html.push_str("</ul><div id=\"empty\" class=\"empty\"");
    if !bookmarks.is_empty() {
        html.push_str(" hidden");
    }
    html.push_str("><span class=\"empty-icon\"><svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linejoin=\"round\"><path d=\"m12 3.5 2.6 5.4 5.9.8-4.3 4.2 1 5.9-5.2-2.8-5.2 2.8 1-5.9L3.5 9.7l5.9-.8L12 3.5z\"/></svg></span><span id=\"empty-msg\">");
    html.push_str(if bookmarks.is_empty() {
        "Aún no tienes marcadores. Pulsa la estrella o Ctrl+D en una página."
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
function filter() {
  const q = input.value.trim().toLowerCase();
  let shown = 0;
  for (const el of items) {
    const ok = !q || (el.dataset.search || '').includes(q);
    el.hidden = !ok;
    if (ok) shown++;
  }
  empty.hidden = shown > 0;
  emptyMsg.textContent = items.length ? 'Sin resultados.' : 'Aún no tienes marcadores. Pulsa la estrella o Ctrl+D en una página.';
}
input.addEventListener('input', filter);
filter();
"#,
    );
    html.push_str("</script></body></html>");
    html
}

/// URL `data:` de la página interna de marcadores con el tema e marca indicados.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page(&all(), cfg, brand_tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Bookmark> {
        vec![
            Bookmark {
                url: "https://example.com/".to_string(),
                title: "Ejemplo & Cía".to_string(),
                added_at: 1_700_000_000,
            },
            Bookmark {
                url: "https://example.org/ruta".to_string(),
                title: String::new(),
                added_at: 1_700_000_100,
            },
        ]
    }

    #[test]
    fn bookmarks_roundtrip() {
        let original = sample();
        assert_eq!(parse_bookmarks(&format_bookmarks(&original)), original);
    }

    #[test]
    fn invalid_and_duplicate_bookmarks_are_discarded() {
        let text = "1\thttps://example.com/\tUno\n2\thttps://example.com/\tDuplicado\n3\tjavascript:alert(1)\tMal\n4\thttps://example.org/\tDos\n";
        let parsed = parse_bookmarks(text);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].title, "Uno");
        assert_eq!(parsed[1].url, "https://example.org/");
    }

    fn render(bookmarks: &[Bookmark]) -> String {
        render_page(bookmarks, &Config::default(), "Rust · CEF")
    }

    #[test]
    fn render_escapes_and_uses_host_when_title_missing() {
        let html = render(&sample());
        assert!(html.contains("Ejemplo &amp; Cía"));
        assert!(html.contains(">example.org<"));
        assert!(html.contains("href=\"https://example.com/\""));
        assert!(!html.contains("<script>alert"));
    }

    #[test]
    fn render_empty_state() {
        let html = render(&[]);
        assert!(html.contains("Aún no tienes marcadores"));
        assert!(!html.contains("class=\"entry\""));
    }

    #[test]
    fn render_uses_config_theme_and_brand_tag() {
        let mut cfg = Config::default();
        cfg.accent = "blue".to_string();
        cfg.page_theme = "sunset".to_string();
        let html = render_page(&[], &cfg, "Servo");
        assert!(html.contains("--accent:#3f8cff"));
        assert!(html.contains("--bg:#17100e"));
        assert!(html.contains("<span class=\"tag\">Servo</span>"));
        assert!(!html.contains("Rust · CEF"));
    }

    #[test]
    fn clean_field_removes_control_separators() {
        let bookmark = Bookmark {
            url: "https://example.com/".to_string(),
            title: "Hola\ntab\taquí".to_string(),
            added_at: 1,
        };
        let text = format_bookmarks(&[bookmark]);
        assert_eq!(text.matches('\t').count(), 2);
        assert_eq!(parse_bookmarks(&text)[0].title, "Hola tab aquí");
    }
}
