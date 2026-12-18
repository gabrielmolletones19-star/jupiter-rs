//! Autocompletado de la barra de direcciones: mezcla historial reciente y marcadores.
//! Lógica pura (sin CEF) para poder probarla; la UI nativa queda en `native_ui.rs`.

use std::collections::HashSet;

use crate::bookmarks::Bookmark;
use crate::history::HistoryEntry;

pub const MAX_SUGGESTIONS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub url: String,
    pub title: String,
    /// `true` si viene de marcadores (se muestra con ★ y tiene prioridad).
    pub bookmark: bool,
}

fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    rest.split('/')
        .next()
        .unwrap_or(rest)
        .trim_start_matches("www.")
        .to_string()
}

fn display_title(url: &str, title: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        host_of(url)
    } else {
        title.to_string()
    }
}

/// Puntuación de coincidencia (`None` si no casa).
fn match_score(query: &str, url: &str, title: &str) -> Option<u32> {
    let url_l = url.to_lowercase();
    let host_l = host_of(url).to_lowercase();
    let title_l = title.trim().to_lowercase();

    if query.contains(char::is_whitespace) {
        let hay = format!("{title_l} {url_l}");
        let all = query.split_whitespace().all(|tok| hay.contains(tok));
        return all.then_some(35);
    }
    if host_l.starts_with(query) {
        Some(100)
    } else if title_l.starts_with(query) {
        Some(90)
    } else if url_l.starts_with(query) {
        Some(80)
    } else if host_l.contains(query) {
        Some(60)
    } else if title_l.contains(query) {
        Some(50)
    } else if url_l.contains(query) {
        Some(40)
    } else {
        None
    }
}

/// Sugerencias para lo que se escribió en la barra: marcadores primero (con bonus),
/// luego historial por coincidencia y recencia; sin URLs duplicadas.
pub fn suggestions(
    query: &str,
    history: &[HistoryEntry],
    bookmarks: &[Bookmark],
    limit: usize,
) -> Vec<Suggestion> {
    let q = query.trim().to_lowercase();
    if q.is_empty() || limit == 0 {
        return Vec::new();
    }
    let mut scored: Vec<(u32, usize, Suggestion)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for (rank, bookmark) in bookmarks.iter().enumerate() {
        if let Some(base) = match_score(&q, &bookmark.url, &bookmark.title) {
            seen.insert(bookmark.url.clone());
            scored.push((
                base + 20,
                rank,
                Suggestion {
                    url: bookmark.url.clone(),
                    title: display_title(&bookmark.url, &bookmark.title),
                    bookmark: true,
                },
            ));
        }
    }
    for (rank, entry) in history.iter().enumerate() {
        if seen.contains(&entry.url) {
            continue;
        }
        if let Some(base) = match_score(&q, &entry.url, &entry.title) {
            seen.insert(entry.url.clone());
            let recency = 10usize.saturating_sub(rank) as u32;
            scored.push((
                base + recency,
                rank,
                Suggestion {
                    url: entry.url.clone(),
                    title: display_title(&entry.url, &entry.title),
                    bookmark: false,
                },
            ));
        }
    }
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(a.1.cmp(&b.1))
            .then(a.2.url.cmp(&b.2.url))
    });
    scored.truncate(limit);
    scored.into_iter().map(|(_, _, s)| s).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(url: &str, title: &str) -> HistoryEntry {
        HistoryEntry {
            url: url.to_string(),
            title: title.to_string(),
            visited_at: 1,
        }
    }

    fn b(url: &str, title: &str) -> Bookmark {
        Bookmark {
            url: url.to_string(),
            title: title.to_string(),
            added_at: 1,
        }
    }

    #[test]
    fn empty_query_has_no_suggestions() {
        let hist = vec![h("https://example.com/", "Ejemplo")];
        assert!(suggestions("   ", &hist, &[], MAX_SUGGESTIONS).is_empty());
    }

    #[test]
    fn prefers_bookmarks_and_dedups_history() {
        let hist = vec![
            h("https://youtube.com/", "YouTube"),
            h("https://example.com/", "Ejemplo"),
        ];
        let marks = vec![b("https://youtube.com/", "YouTube")];
        let out = suggestions("you", &hist, &marks, MAX_SUGGESTIONS);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].url, "https://youtube.com/");
        assert!(out[0].bookmark);
    }

    #[test]
    fn ranks_prefix_over_contains_and_respects_limit() {
        let hist = vec![
            h("https://a.com/", "Mi wikipedia"),
            h("https://wikipedia.org/", "Wikipedia"),
            h("https://es.wikipedia.org/", "Wikipedia ES"),
        ];
        let out = suggestions("wiki", &hist, &[], 2);
        assert_eq!(out.len(), 2);
        assert!(out[0].url.contains("wikipedia.org"));
    }

    #[test]
    fn multiword_matches_title_and_url() {
        let hist = vec![
            h("https://example.com/ruta", "Documentación de Rust"),
            h("https://other.org/", "Otra cosa"),
        ];
        let out = suggestions("doc rust", &hist, &[], MAX_SUGGESTIONS);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].url, "https://example.com/ruta");
    }

    #[test]
    fn uses_host_when_title_is_empty() {
        let hist = vec![h("https://www.example.com/x", "")];
        let out = suggestions("example", &hist, &[], MAX_SUGGESTIONS);
        assert_eq!(out[0].title, "example.com");
    }
}
