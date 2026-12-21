//! Utilidades HTML compartidas por las páginas internas.
//!
//! Sin red ni servidor: las páginas se sirven como URL `data:` autocontenidas.

/// URL `data:` autocontenida para una página interna (sin red ni servidor local).
/// El tema (fondo y acento) ya va inyectado en el CSS de la propia página.
pub fn data_url(html: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    // Peor caso: 3 bytes por cada byte de entrada; así no hay realocaciones.
    let mut out = String::with_capacity(html.len() * 3 + 32);
    out.push_str("data:text/html;charset=utf-8,");
    for &b in html.as_bytes() {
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
            _ => {
                out.push('%');
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0x0F) as usize] as char);
            }
        }
    }
    out
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Decodifica una query de formulario GET (`application/x-www-form-urlencoded`: `+` → espacio
/// y `%XX` → byte UTF-8). Compartida por las páginas internas que reciben acciones.
pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(high), Some(low)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push(high * 16 + low);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parsea `clave=valor&...` con `percent_decode` en claves y valores.
pub fn parse_query(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| match pair.split_once('=') {
            Some((key, value)) => (percent_decode(key), percent_decode(value)),
            None => (percent_decode(pair), String::new()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_decode_and_parse_query_handle_utf8_and_plus() {
        assert_eq!(percent_decode("a+b%26c%C3%B1%2B"), "a b&cñ+");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%ZZ"), "%ZZ");
        let pairs = parse_query("master=a+b%26c%C3%B1&add=1&site=ex%40mple.com&flag");
        assert_eq!(pairs[0], ("master".to_string(), "a b&cñ".to_string()));
        assert_eq!(pairs[1], ("add".to_string(), "1".to_string()));
        assert_eq!(pairs[2], ("site".to_string(), "ex@mple.com".to_string()));
        assert_eq!(pairs[3], ("flag".to_string(), String::new()));
    }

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
