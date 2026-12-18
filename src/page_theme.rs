//! Tema visual compartido por las páginas internas HTML (nueva pestaña, historial,
//! marcadores y ajustes): tokens, fondo aurora, tarjetas, pills, búsqueda y estados vacíos.
//!
//! Sin servidor ni recursos externos: solo CSS/HTML autocontenido al estilo OpenCode / ytm-rs.

/// Tokens y componentes base que comparten las páginas internas.
pub const BASE_CSS: &str = r#"
:root{
  --bg:#0b0d12;
  --surface:#11131b;
  --surface-2:#191d28;
  --surface-3:#1f2433;
  --border:rgba(255,255,255,.08);
  --border-strong:rgba(255,255,255,.14);
  --text:#eef1f7;
  --text-strong:#fbfcff;
  --muted:#8e96ac;
  --faint:#6f788c;
  --accent:#7c6cff;
  --accent-2:#9fb8ff;
  --accent-soft:rgba(124,108,255,.14);
  --success:#7ee2a8;
  --warning:#ffd28a;
  --danger:#ff8b8b;
  --shadow:0 24px 70px rgba(0,0,0,.38);
  --radius:18px;
}
*{box-sizing:border-box}
html,body{margin:0;min-height:100%}
html{color-scheme:dark}
body{
  background:
    radial-gradient(900px 520px at 12% -8%,rgba(124,108,255,.18),transparent 62%),
    radial-gradient(900px 560px at 92% 4%,rgba(159,184,255,.10),transparent 58%),
    var(--bg);
  color:var(--text);
  font-family:'Segoe UI Variable Text','Segoe UI',system-ui,-apple-system,sans-serif;
  line-height:1.45;
  -webkit-font-smoothing:antialiased;
}
::selection{background:rgba(124,108,255,.35);color:#fff}
::-webkit-scrollbar{width:12px;height:12px}
::-webkit-scrollbar-track{background:transparent}
::-webkit-scrollbar-thumb{background:#232838;border-radius:999px;border:3px solid var(--bg)}
::-webkit-scrollbar-thumb:hover{background:#30374d}
a{color:inherit}
.shell{max-width:980px;margin:0 auto;padding:22px 26px 72px}
.brand{display:flex;align-items:center;gap:10px;margin-bottom:34px;font-weight:700;letter-spacing:-.01em}
.orb{width:26px;height:26px;border-radius:50%;background:radial-gradient(circle at 34% 28%,#ffe2b0 0%,#f3a35c 42%,#c86f38 76%,#8f4a25 100%);box-shadow:0 0 22px rgba(232,149,74,.42);flex:0 0 auto}
.brand .tag{font-size:10px;letter-spacing:.10em;text-transform:uppercase;color:#c9c2ff;background:rgba(124,108,255,.12);border:1px solid rgba(124,108,255,.30);padding:4px 9px;border-radius:999px;font-weight:650}
.page-head{display:flex;align-items:flex-end;justify-content:space-between;gap:22px;flex-wrap:wrap;margin-bottom:22px}
.eyebrow{margin:0 0 7px;color:#b7adff;font-size:10.5px;font-weight:700;letter-spacing:.14em;text-transform:uppercase}
h1{margin:0;font-size:34px;line-height:1.08;letter-spacing:-.025em;background:linear-gradient(120deg,#ffffff 20%,#d6d0ff 62%,#9fb8ff);-webkit-background-clip:text;background-clip:text;color:transparent}
.subtitle{margin:8px 0 0;color:var(--muted);font-size:13.5px}
.search{position:relative;flex:1;min-width:250px;max-width:380px}
.search svg{position:absolute;left:15px;top:50%;transform:translateY(-50%);width:16px;height:16px;color:var(--muted);pointer-events:none}
.search input{width:100%;height:42px;border-radius:13px;border:1px solid var(--border);background:linear-gradient(180deg,rgba(25,29,40,.92),rgba(17,19,27,.92));color:var(--text-strong);font-size:13.5px;padding:0 16px 0 42px;outline:none;box-shadow:0 10px 30px rgba(0,0,0,.22);transition:border-color .15s,box-shadow .15s}
.search input::placeholder{color:var(--faint)}
.search input:focus{border-color:rgba(124,108,255,.85);box-shadow:0 0 0 4px rgba(124,108,255,.16),0 10px 30px rgba(0,0,0,.28)}
.card{padding:12px 14px;border:1px solid var(--border);border-radius:var(--radius);background:linear-gradient(180deg,rgba(25,29,40,.90),rgba(17,19,27,.90));box-shadow:var(--shadow)}
.hint{display:flex;align-items:center;gap:8px;flex-wrap:wrap;color:var(--muted);font-size:12.5px;margin:0 0 16px}
.chip{display:inline-flex;align-items:center;gap:6px;padding:5px 10px;border-radius:999px;background:rgba(255,255,255,.045);border:1px solid var(--border);color:#c9cfdd;font-size:11.5px;font-weight:600}
.empty{display:flex;flex-direction:column;align-items:center;gap:10px;padding:54px 20px;text-align:center;color:var(--muted);font-size:13.5px}
.empty-icon{width:44px;height:44px;border-radius:14px;display:grid;place-items:center;background:var(--accent-soft);border:1px solid rgba(124,108,255,.28);color:#cfc8ff}
.empty-icon svg{width:20px;height:20px}
[hidden]{display:none !important}
"#;

/// Abre el documento con los estilos base + los específicos de la página.
pub fn page_start(title: &str, extra_css: &str) -> String {
    let mut out = String::with_capacity(4096 + extra_css.len());
    out.push_str("<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\">");
    out.push_str("<meta name=\"color-scheme\" content=\"dark\">");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">");
    out.push_str("<title>");
    out.push_str(title);
    out.push_str("</title><style>");
    out.push_str(BASE_CSS);
    out.push_str(extra_css);
    out.push_str("</style></head>");
    out
}

/// Marca pequeña de la esquina superior en páginas internas.
pub fn brand() -> &'static str {
    "<div class=\"brand\"><span class=\"orb\"></span>Jupiter<span class=\"tag\">Rust · CEF</span></div>"
}

/// Icono SVG de lupa para las cajas de búsqueda.
pub fn search_icon() -> &'static str {
    "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\"><circle cx=\"11\" cy=\"11\" r=\"6.5\"/><path d=\"m20 20-3.6-3.6\"/></svg>"
}
