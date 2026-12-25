//! Aviso in-page para medios que el motor no puede reproducir.
//!
//! El CEF oficial no incluye H.264/AAC/HEVC ni DRM: cuando un `<video>`/`<audio>` falla con
//! error de códec, el script de observación avisa por consola y el binario inyecta este aviso
//! discreto con un botón para abrir la página en el navegador del sistema (fallback de
//! compatibilidad; ver `docs/CODECS.md`). Sin red, sin peticiones y sin modificar la página.

use crate::i18n::{self, Lang};

/// URL interna (interceptada en `on_before_browse`) que dispara «Abrir en el navegador del
/// sistema» para la pestaña activa. No existe en la red.
pub const OPEN_SYSTEM_URL: &str = "https://jupiter.invalid/open-system";

/// `true` si `url` es la acción interna de abrir la página en el navegador del sistema.
pub fn is_open_system_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(OPEN_SYSTEM_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with(['/', '?', '#'])
}

const TEMPLATE: &str = r#"(function(){
if (window.__JUPITER_MEDIA_HELP_SHOWN__) return;
window.__JUPITER_MEDIA_HELP_SHOWN__ = 1;
function build(){
  if (document.getElementById('jup-media-help')) return;
  var box = document.createElement('div');
  box.id = 'jup-media-help';
  box.setAttribute('role', 'status');
  box.setAttribute('aria-live', 'polite');
  box.style.cssText = 'position:fixed;right:16px;bottom:16px;z-index:2147483647;max-width:360px;display:flex;flex-direction:column;gap:10px;padding:12px 14px;border-radius:10px;border:1px solid #3a2f26;background:#1b1713;color:#faf4ea;font:13px/1.45 system-ui,-apple-system,Segoe UI,sans-serif;box-shadow:0 6px 24px rgba(0,0,0,.45);';
  var text = document.createElement('div');
  text.textContent = __JUP_NOTICE__;
  var row = document.createElement('div');
  row.style.cssText = 'display:flex;gap:8px;align-items:center;justify-content:flex-end;';
  var closeBtn = document.createElement('button');
  closeBtn.type = 'button';
  closeBtn.textContent = __JUP_CLOSE__;
  closeBtn.style.cssText = 'cursor:pointer;border:0;background:transparent;color:#c9b8a6;font:inherit;padding:6px 8px;border-radius:8px;';
  closeBtn.addEventListener('click', function(){ box.remove(); });
  var openBtn = document.createElement('button');
  openBtn.type = 'button';
  openBtn.textContent = __JUP_OPEN__;
  openBtn.style.cssText = 'cursor:pointer;border:0;background:#c0714b;color:#17110d;font:600 13px/1.2 system-ui,-apple-system,Segoe UI,sans-serif;padding:8px 12px;border-radius:8px;';
  openBtn.addEventListener('click', function(){ window.location.href = __JUP_OPEN_URL__; });
  row.appendChild(closeBtn);
  row.appendChild(openBtn);
  box.appendChild(text);
  box.appendChild(row);
  (document.body || document.documentElement).appendChild(box);
}
if (document.body) build(); else document.addEventListener('DOMContentLoaded', build, { once: true });
})();"#;

/// Script autocontenido que muestra el aviso en la página con los textos del idioma dado.
/// Es idempotente por página (`window.__JUPITER_MEDIA_HELP_SHOWN__` y `#jup-media-help`).
pub fn notice_script(lang: Lang) -> String {
    TEMPLATE
        .replace(
            "__JUP_NOTICE__",
            &i18n::js_string(i18n::t(lang, "media_unsupported.notice")),
        )
        .replace(
            "__JUP_OPEN__",
            &i18n::js_string(i18n::t(lang, "media_unsupported.open_system")),
        )
        .replace(
            "__JUP_CLOSE__",
            &i18n::js_string(i18n::t(lang, "media_unsupported.close")),
        )
        .replace("__JUP_OPEN_URL__", &i18n::js_string(OPEN_SYSTEM_URL))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_system_url_matches_only_its_route() {
        assert!(is_open_system_url(OPEN_SYSTEM_URL));
        assert!(is_open_system_url("https://jupiter.invalid/open-system?x=1"));
        assert!(is_open_system_url("https://jupiter.invalid/open-system/"));
        assert!(!is_open_system_url("https://jupiter.invalid/open-system-evil"));
        assert!(!is_open_system_url("https://jupiter.invalid/settings"));
        assert!(!is_open_system_url("https://example.com/open-system"));
    }

    #[test]
    fn notice_script_is_localized_and_leaves_no_placeholders() {
        let es = notice_script(i18n::spanish());
        assert!(es.contains("navegador del sistema"));
        assert!(es.contains("Cerrar aviso"));
        assert!(es.contains(OPEN_SYSTEM_URL));
        assert!(!es.contains("__JUP_"));
        let en = notice_script(i18n::english());
        assert!(en.contains("system browser"));
        assert!(en.contains("Dismiss notice"));
        let ru = i18n::by_code("ru").expect("ruso");
        let ru_script = notice_script(ru);
        assert!(ru_script.contains("системном браузере"));
        assert!(ru_script.contains("Закрыть уведомление"));
        assert!(!ru_script.contains("__JUP_"));
    }
}
