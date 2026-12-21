//! Favicons de pestañas: candidatos, descarga con `ureq`, decodificación con `image`
//! y dos tamaños RGBA premultiplicado listos para la UI (`CefImage`, WebView2, Servo;
//! escala 1.0 y 2.0).
//!
//! Se descarga en un hilo aparte y nunca sale de la URL del propio sitio (o de un
//! `data:` que entregue CEF): no se consultan servicios de terceros.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

/// Icono ya decodificado: 16x16 (escala 1.0) y 32x32 (escala 2.0), RGBA premultiplicado.
pub struct FaviconData {
    pub id: u64,
    pub px16: Vec<u8>,
    pub px32: Vec<u8>,
}

const MAX_BYTES: u64 = 512 * 1024;
const MAX_CANDIDATES: usize = 4;
const FETCH_TIMEOUT: Duration = Duration::from_secs(6);

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<FaviconData>>>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, Option<Arc<FaviconData>>>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Origen `esquema://autoridad` de una URL http(s), para el respaldo `/favicon.ico`.
fn origin_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        return None;
    }
    Some(format!("{scheme}://{authority}"))
}

/// Lista de URLs a probar: las que reporta CEF (http/https/`data:image`) sin duplicados
/// y, como respaldo, `/favicon.ico` del origen de la página.
pub fn candidates(urls: &[String], page_url: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |u: &str| {
        let u = u.trim();
        if u.is_empty()
            || out.len() >= MAX_CANDIDATES
            || out.iter().any(|x| x == u)
            || !(u.starts_with("http://") || u.starts_with("https://") || u.starts_with("data:image/"))
        {
            return;
        }
        out.push(u.to_string());
    };
    for u in urls {
        push(u);
    }
    if let Some(origin) = origin_of(page_url) {
        push(&format!("{origin}/favicon.ico"));
    }
    out
}

fn data_url_bytes(url: &str) -> Option<Vec<u8>> {
    let rest = url.strip_prefix("data:image/")?;
    let (meta, payload) = rest.split_once(',')?;
    if !meta.contains(";base64") {
        return None; // SVG/urlencoded: no soportado
    }
    let bytes = B64.decode(payload.trim()).ok()?;
    if bytes.len() as u64 > MAX_BYTES {
        return None;
    }
    Some(bytes)
}

fn fetch_bytes(url: &str) -> Option<Vec<u8>> {
    if url.starts_with("data:") {
        return data_url_bytes(url);
    }
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(FETCH_TIMEOUT))
        .max_redirects(4)
        .build();
    let agent: ureq::Agent = config.into();
    let mut res = agent
        .get(url)
        .header("User-Agent", "JupiterRust/0.1 (prototipo)")
        .header(
            "Accept",
            "image/avif,image/webp,image/png,image/svg+xml,image/*,*/*;q=0.8",
        )
        .call()
        .ok()?;
    res.body_mut()
        .with_config()
        .limit(MAX_BYTES)
        .read_to_vec()
        .ok()
}

/// Decodifica una imagen (ICO, PNG, JPEG, GIF, WebP) a los dos tamaños RGBA premultiplicado.
pub fn decode_icon(bytes: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let img = image::load_from_memory(bytes).ok()?;
    let rgba = img.to_rgba8();
    if rgba.width() == 0 || rgba.height() == 0 || rgba.width() > 2048 || rgba.height() > 2048 {
        return None;
    }
    let big = image::imageops::resize(&rgba, 32, 32, image::imageops::FilterType::Triangle);
    let small = image::imageops::resize(&rgba, 16, 16, image::imageops::FilterType::Triangle);
    Some((premultiply(&small.into_raw()), premultiply(&big.into_raw())))
}

fn premultiply(rgba: &[u8]) -> Vec<u8> {
    let mut out = rgba.to_vec();
    for px in out.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a < 255 {
            px[0] = ((px[0] as u32 * a + 127) / 255) as u8;
            px[1] = ((px[1] as u32 * a + 127) / 255) as u8;
            px[2] = ((px[2] as u32 * a + 127) / 255) as u8;
        }
    }
    out
}

/// Descarga (con caché por URL principal) el primer candidato que decodifique como icono.
pub fn fetch(candidates: &[String]) -> Option<Arc<FaviconData>> {
    let key = candidates.first()?.clone();
    if let Ok(map) = cache().lock() {
        if let Some(hit) = map.get(&key) {
            return hit.clone();
        }
    }
    let mut found = None;
    for url in candidates {
        if let Some(bytes) = fetch_bytes(url) {
            if let Some((px16, px32)) = decode_icon(&bytes) {
                found = Some(Arc::new(FaviconData {
                    id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
                    px16,
                    px32,
                }));
                break;
            }
        }
    }
    if let Ok(mut map) = cache().lock() {
        map.insert(key, found.clone());
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_filter_dedupe_and_fallback() {
        let urls = vec![
            " https://a.test/icon.png ".to_string(),
            "chrome://favicon/".to_string(),
            "https://a.test/icon.png".to_string(),
            "data:image/png;base64,AAAA".to_string(),
        ];
        let c = candidates(&urls, "https://example.com/ruta?x=1");
        assert_eq!(
            c,
            vec![
                "https://a.test/icon.png".to_string(),
                "data:image/png;base64,AAAA".to_string(),
                "https://example.com/favicon.ico".to_string(),
            ]
        );
        assert!(candidates(&[], "about:blank").is_empty());
        assert_eq!(
            candidates(&[], "http://127.0.0.1:8765/"),
            vec!["http://127.0.0.1:8765/favicon.ico".to_string()]
        );
    }

    #[test]
    fn premultiply_scales_rgb_by_alpha() {
        let out = premultiply(&[200, 100, 50, 128, 10, 20, 30, 255]);
        assert_eq!(&out[0..4], &[100, 50, 25, 128]);
        assert_eq!(&out[4..8], &[10, 20, 30, 255]);
    }

    #[test]
    fn data_url_png_decodes_to_16_and_32() {
        let mut img = image::RgbaImage::new(4, 4);
        img.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let url = format!("data:image/png;base64,{}", B64.encode(&png));
        let bytes = data_url_bytes(&url).unwrap();
        let (px16, px32) = decode_icon(&bytes).unwrap();
        assert_eq!(px16.len(), 16 * 16 * 4);
        assert_eq!(px32.len(), 32 * 32 * 4);
        assert!(px16.chunks_exact(4).any(|p| p[0] > 200 && p[3] == 255));
    }

    #[test]
    fn decode_rejects_garbage_and_svg() {
        assert!(decode_icon(b"no es una imagen").is_none());
        assert!(data_url_bytes("data:image/svg+xml,%3Csvg%3E").is_none());
    }
}
