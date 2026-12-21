//! Estado de página para Memory Saver: captura y restauración de formularios y scroll.
//!
//! Antes de dormir una pestaña se inyecta un JS que serializa los controles visibles
//! (sin `password`, `file` ni `hidden` por seguridad) y la posición de scroll; el
//! resultado se envía por consola con `SNAPSHOT_PREFIX` y se guarda junto a la página.
//! Al despertar se ejecuta el JS de restauración tras `on_load_end`.
//!
//! No usa APIs privilegiadas ni red: solo DOM estándar.

/// Prefijo del mensaje de consola con el snapshot JSON de la página.
pub const SNAPSHOT_PREFIX: &str = "__JUPITER_SLEEP_STATE__:";
/// Límite de tamaño del snapshot aceptado desde consola (bytes).
pub const MAX_SNAPSHOT_BYTES: usize = 32 * 1024;

/// JS que captura scroll + valores de formulario y los emite por consola.
pub fn snapshot_script() -> &'static str {
    r#"(function(){try{
var controls=document.querySelectorAll('input,textarea,select');
var out=[];
for(var i=0;i<controls.length&&out.length<120;i++){
  var el=controls[i];
  var tag=el.tagName?el.tagName.toLowerCase():'';
  var type=(el.type||'').toLowerCase();
  if(type==='password'||type==='file'||type==='hidden')continue;
  var item={i:i,tag:tag,type:type};
  if(type==='checkbox'||type==='radio'){item.checked=!!el.checked;}
  else if(tag==='select'){item.index=el.selectedIndex;}
  else{item.value=String(el.value||'').slice(0,2000);}
  out.push(item);
}
var data={scrollX:Math.round(window.scrollX||0),scrollY:Math.round(window.scrollY||0),controls:out};
console.log('__JUPITER_SLEEP_STATE__:'+JSON.stringify(data));
}catch(e){console.log('__JUPITER_SLEEP_STATE__:{}');}})();"#
}

/// Escapa un texto como literal de cadena JS (comillas dobles, ASCII imprimible).
fn js_string_literal(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// JS que restaura scroll y controles desde el snapshot JSON de una pestaña dormida.
/// El JSON se pasa como cadena escapada a `JSON.parse` (no se inyecta como código).
pub fn restore_script(snapshot: &str) -> String {
    let literal = js_string_literal(snapshot);
    format!(
        r#"(function(){{try{{
var d=JSON.parse({literal});
var els=document.querySelectorAll('input,textarea,select');
for(var j=0;j<d.controls.length;j++){{
  var c=d.controls[j];
  var el=els[c.i];
  if(!el)continue;
  var type=(el.type||'').toLowerCase();
  if(type==='password'||type==='file'||type==='hidden')continue;
  if(c.type==='checkbox'||c.type==='radio'){{el.checked=!!c.checked;}}
  else if(c.tag==='select'){{if(typeof c.index==='number')el.selectedIndex=c.index;}}
  else if(typeof c.value==='string'){{
    el.value=c.value;
    el.dispatchEvent(new Event('input',{{bubbles:true}}));
    el.dispatchEvent(new Event('change',{{bubbles:true}}));
  }}
}}
window.scrollTo(d.scrollX||0,d.scrollY||0);
setTimeout(function(){{window.scrollTo(d.scrollX||0,d.scrollY||0);}},120);
}}catch(e){{}}}})();"#
    )
}

/// Acepta solo snapshots que parezcan un objeto JSON acotado en tamaño.
pub fn sanitize_snapshot(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_SNAPSHOT_BYTES
        || !trimmed.starts_with('{')
        || !trimmed.ends_with('}')
    {
        return None;
    }
    Some(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_script_serializes_controls_but_skips_passwords() {
        let js = snapshot_script();
        assert!(js.contains(SNAPSHOT_PREFIX));
        assert!(js.contains("password"));
        assert!(js.contains("checkbox"));
        assert!(js.contains("scrollY"));
    }

    #[test]
    fn snapshot_is_bounded_and_requires_object() {
        assert_eq!(sanitize_snapshot(" {} "), Some("{}".to_string()));
        assert_eq!(sanitize_snapshot("[]"), None);
        assert_eq!(sanitize_snapshot(""), None);
        assert_eq!(
            sanitize_snapshot(&format!("{{{}}}", "x".repeat(MAX_SNAPSHOT_BYTES))),
            None
        );
    }

    #[test]
    fn restore_script_escapes_malicious_snapshot_as_json_string() {
        let evil = "{}; alert(1); //\"</script>";
        let js = restore_script(evil);
        assert!(js.contains("JSON.parse(\"{}; alert(1); //\\\"</script>\""));
        assert!(!js.contains("var d={}; alert(1)"));
        let ok = restore_script(r#"{"scrollY":123,"controls":[]}"#);
        assert!(ok.contains("JSON.parse(\"{\\\"scrollY\\\":123,\\\"controls\\\":[]}\")"));
        assert!(ok.contains("scrollTo"));
    }
}
