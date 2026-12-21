//! Utilidades HTML compartidas por las páginas internas.
//!
//! Sin red ni servidor: las páginas se sirven como URL `data:` autocontenidas.

/// URL `data:` autocontenida para una página interna (sin red ni servidor local).
/// El tema (fondo y acento) ya va inyectado en el CSS de la propia página.
pub fn data_url(html: &str) -> String {
    let mut out = String::with_capacity(html.len() * 2 + 32);
    out.push_str("data:text/html;charset=utf-8,");
    for b in html.bytes() {
        match b {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_url_keeps_unreserved_and_encodes_the_rest() {
        let url = data_url("<p>Hola & adiós</p>");
        assert!(url.starts_with("data:text/html;charset=utf-8,"));
        assert!(url.contains("%3Cp%3E"));
        assert!(url.contains("Hola%20%26%20adi%C3%B3s"));
        assert!(url.ends_with("%3C%2Fp%3E"));
    }

    #[test]
    fn data_url_leaves_safe_html_characters_unescaped() {
        let url = data_url("<a href='x'>hola-mundo_1.2!(ok)*~</a>");
        assert!(url.contains("%3Ca%20href%3D'x'%3Ehola-mundo_1.2!(ok)*~%3C%2Fa%3E"));
    }
}
