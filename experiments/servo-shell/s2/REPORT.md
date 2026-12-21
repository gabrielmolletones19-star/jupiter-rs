# Hito S2a — Primer slice del núcleo Rust compartido en shell Servo 0.9.0

> Fecha: 2026-12-20 (UTC) · Worktree: `/tmp/opencode/wt-servo2` (rama `experiments/servo-shell`,
> sincronizada con `master` `21107ba`/PR #17, sin merge ni push) · Máquina: ThinkPad X270
> (Linux Mint 22.2, 4 hilos, 7,6 GiB RAM, Intel HD 520 / Skylake, X11) · Laboratorio
> `experiments/servo-shell/s2/`.
>
> **Resultado:** S2a conseguido y verificado en Xvfb aislado con `xdotool`: `servo-s2-shell`
> depende de `jupiter-core` por path y usa de verdad `config` (config.txt, sesión,
> validación), registra el esquema `jupiter://` con `ProtocolRegistry`/`ProtocolHandler`
> de Servo 0.9.0 (`jupiter://newtab` y `jupiter://settings` con formulario GET que guarda
> y recarga) y persiste/restaura la sesión (`session.txt`, `--restore-session`). Se mantiene
> S2 como `[ ]` en el README porque **S2b** (page_theme compartido, historial, marcadores,
> Escudos, paleta, juegos, `page_state`, chrome) queda pendiente.

## 1. Diseño y cambios

- Directorio nuevo `s2/` (crate `servo-s2-shell`) partiendo de `s1/` para no tocar S0/S1.
  Misma versión fijada `servo = "=0.9.0"`, `winit 0.30.13`, `euclid 0.22.14`, `url 2.5.9`,
  `rustls 0.23` y ahora además `http = "1.6.0"` (headers de `Response`) y
  `jupiter-core = { path = "../../../crates/jupiter-core" }`. `Cargo.lock` es el de S1
  actualizado mínimamente (añade `jupiter-core` y el nombre/deps del paquete raíz).
- **`jupiter_core::config` integrado sin copiar lógica:**
  - Al arrancar se llama a `config::load()` (respeta `XDG_DATA_HOME`/`HOME`; crea
    `<data_dir>/config.txt` si no existe) y se registra `S2_EVENT config_loaded ...`.
  - El handler de `jupiter://settings` lee `config::load()`, normaliza con
    `normalize_accent`/`normalize_page_theme`/`normalize_search_engine`, aplica los cambios y
    persiste con `config::save()`; emite `S2_EVENT config_saved ...`.
  - `jupiter://newtab` usa `Config::search_url()` para el `action` del formulario y para el
    envío JS; los colores de acento/fondo se derivan de los identificadores ya validados de
    `Config` (`accent`, `page_theme`).
  - Se añadió a `crates/jupiter-core/src/config.rs` el helper público
    `normalize_search_engine` (con prueba) para que el handler no duplique la validación de
    `search_engine`; `parse_config` lo reutiliza.
- **Esquema `jupiter://` con la API real de Servo 0.9.0** (documentada en §2):
  - `ProtocolRegistry::with_internal_protocols()` (`data`, `blob`, `file`) +
    `protocols.register("jupiter", JupiterProtocol)` y
    `ServoBuilder::protocol_registry(protocols)`.
  - `jupiter://newtab`: página HTML/CSS/JS propia mínima con `<form id="search-form">`
    (`action` = `search_url()`), `<input id="q">`, botón y datos de config expuestos en
    `body[data-*]`/`window.__jupiterInfo`; el envío usa `search_url() + encodeURIComponent`.
  - `jupiter://settings`: formulario GET (`action="jupiter://settings"`) con radios para
    `accent` (`violet|blue|emerald|amber|rose`), `page_theme`
    (`aurora|black|ocean|sunset`) y `search_engine` (`google|duckduckgo|bing`), más botón
    `Guardar ajustes`. Al recibir query, el handler actualiza/guarda y devuelve la página
    recargada con los valores nuevos. Incluye `data-probe` para clics reales en el smoke.
    **Hallazgo API:** en Servo 0.9.0 el envío GET nativo de un
    `<form action="jupiter://settings">` no llegó a disparar el `ProtocolHandler` (el clic
    en Guardar sí se recibía); se mantiene el formulario/GET y un listener `submit` hace
    `preventDefault()` + construye la misma URL GET
    `jupiter://settings?accent=...&page_theme=...&search_engine=...` con `location.href`,
    que sí llega al handler y persiste/recarga.
  - Ruta desconocida devuelve 404 HTML mínimo; método distinto de GET devuelve
    `NetworkError::InvalidMethod`.
- **URL inicial y barra Ctrl+L:** sin URL posicional arranca en `jupiter://newtab`;
  `--tabs N` sigue abriendo N pestañas con la URL inicial (o N newtabs). Ctrl+L acepta
  `jupiter://newtab` y `jupiter://settings` además de http/https/file/data/about y rutas
  locales (el overlay de dirección sigue siendo `data:` interno).
- **Sesión con `jupiter_core::config`:**
  - Al salir (`ApplicationHandler::exiting`, incluido Ctrl+Q, Ctrl+W en la última pestaña,
    cierre de ventana y `--exit-after-seconds`) se llama a `write_session(&Session)` con las
    pestañas cuyo `WebView::url()` es `http://`, `https://` o `file://` (las internas
    `jupiter://` y `data:` se excluyen; mismo filtro que `parse_session`). El índice activo
    se remapea a la lista filtrada (si la activa era interna, se usa la última incluida
    anterior o 0). `keep_awake=false`. Formato real en `session.txt`:
    ```text
    # Jupiter Rust - sesion
    active=0
    tab=0	file:///.../s2/pages/s2-page-a.html
    tab=0	http://127.0.0.1:<puerto>/s2-page-b.html
    ```
  - `--restore-session` llama a `read_session()` y abre esas pestañas con su índice activo;
    si no hay sesión (o está vacía/corrupta) cae a la URL posicional si se dio o a
    `jupiter://newtab`. Sin `--restore-session`, `<url>` posicional mantiene la
    compatibilidad de S1.
- **`page_state`:** no se integra en S2a (riesgo/alcance); queda documentado para S2b.

## 2. API de `ProtocolHandler`/`ProtocolRegistry` en Servo 0.9.0 (investigada en registro Cargo)

- Viven en `servo::protocol_handler`: reexporta `ProtocolHandler`, `ProtocolRegistry`,
  `Request`, `Response`, `ResponseBody`, `DoneChannel`, `FetchContext`, `HttpStatus`,
  `NetworkError`, `ResourceFetchTiming`, etc. (`servo-net-0.9.0/protocols/mod.rs`).
- `ProtocolRegistry::with_internal_protocols()` registra `data`, `blob` y `file`.
  `register(scheme, impl ProtocolHandler + 'static)` rechaza solo los esquemas reservados
  `http`, `https`, `chrome`, `about` (`FORBIDDEN_SCHEMES`). `Servo::new` fusiona el registro
  del builder con los internos (`protocols.merge(builder.protocol_registry)`).
- `trait ProtocolHandler: Send + Sync`:
  - `fn load<'a>(&'a self, request: &'a mut Request, done_chan: &mut DoneChannel,
    context: &FetchContext) -> Pin<Box<dyn Future<Output = Response> + Send + 'a>>;`
    (para respuestas síncronas basta `Box::pin(std::future::ready(response))`).
  - `is_fetchable(&self) -> bool` (se implementó `true`), `is_secure`, y
    `privileged_paths()`.
- Construcción de respuesta (como `DataProtocolHander`/`FileProtocolHander`):
  `Response::new(request.current_url(), ResourceFetchTiming::new(request.timing_type()))`,
  `response.status = HttpStatus::default()` (200) o `HttpStatus::new_raw(404, ...)`,
  `response.headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"))`
  y `*response.body.lock() = ResponseBody::Done(bytes)`. `request.current_url()` devuelve
  `ServoUrl` (`as_str()`); se parsea con `url::Url` para leer host/ruta/query
  (`query_pairs()`), y se rechazan métodos != GET con `NetworkError::InvalidMethod`.
- Verificado en la práctica con `--multiprocess` también: Servo resuelve `jupiter://` en
  ambos modos.

## 3. Build limpio normal (clang 18, target propio)

Comando:

```bash
cd experiments/servo-shell/s2
./scripts/build.sh
```

`scripts/build.sh` usa `env -i` (solo `HOME`, `PATH` mínimo, `LANG`, `CC=clang`,
`CXX=clang++`, `LIBCLANG_PATH=/usr/lib/llvm-18/lib`, `CARGO_BUILD_JOBS=2`,
`CARGO_TARGET_DIR=<s2>/target` canonicalizado, `CARGO_NET_RETRY=3`,
`PKG_CONFIG=/usr/bin/pkg-config`), sin shims de fontconfig ni `CPATH` de libz-sys y con
`cargo build --release --locked`.

- `scripts/build.sh` usa `env -i` (solo `HOME`, `PATH` mínimo, `LANG`, `CC=clang`,
  `CXX=clang++`, `LIBCLANG_PATH=/usr/lib/llvm-18/lib`, `CARGO_BUILD_JOBS=2`,
  `CARGO_TARGET_DIR=<s2>/target` canonicalizado, `CARGO_NET_RETRY=3`,
  `PKG_CONFIG=/usr/bin/pkg-config`), sin shims de fontconfig ni `CPATH` de libz-sys y con
  `cargo build --release --locked`. Resultado real (`results/build.json`, log en
  `results/build.log`):
  - **24:39.32 de pared** (`1479.32 s`, user 2813.98 s, sys 129.25 s, 198 % CPU,
    RSS máx 3 915 136 kB), target propio 3 304 565 074 B (**3151,5 MiB / 3,08 GiB**),
    **0 warnings**, `rc=0` a la primera.
  - Binario final `target/release/servo-s2-shell`: **159 918 920 bytes (152,51 MiB)**,
    no stripped, SHA-256 `6d21157e6a6e542dfb2e8846c02af73ad3de2e50115332db9644c42ec1d8c613`.
  - Tras el smoke inicial se añadió el listener JS del formulario settings y se recompiló
    solo la raíz: **12,17 s** (`results/rebuild-settings-js.log`, `--locked`, mismo target);
    el binario final es el de esa recompilación incremental.

## 4. Smoke real en Xvfb aislado con xdotool

Comando:

```bash
cd experiments/servo-shell/s2
python3 scripts/smoke.py --scenario all
```

Aislamiento: Xvfb en display libre desde `:87`, `HOME`/`XDG_*` temporales bajo
`/tmp/opencode/s2-home/<escenario>-*`, marcador `JUPITER_S2_TEST=1`, procesos en su propia
sesión (`start_new_session`) y limpieza únicamente por grupo propio; los huérfanos se
detectan solo con marcador + ejecutable `servo-s2-shell`. No se usan `pkill`/`killall` ni
ventanas reales.

Comando final reproducido (4 escenarios, ~1 min; JSON crudos en `results/`):

```bash
cd experiments/servo-shell/s2
python3 scripts/smoke.py --scenario all --out-dir results
```

Salida real resumida (stdout canónico):

```text
{"scenario": "s2a", "ok": true, "exit_code_run1": 0, "exit_code_run2": 0, "window_ready_seconds_run1": 0.166, "load_complete_seconds_run1": 0.169, "window_ready_seconds_run2": 0.127, "failed_checks": []}
{"scenario": "s2a-mp", "ok": true, "exit_code_run1": 0, "exit_code_run2": 0, "window_ready_seconds_run1": 0.164, "load_complete_seconds_run1": 0.182, "window_ready_seconds_run2": 0.123, "failed_checks": []}
{"scenario": "measure-newtab", "ok": true, "exit_code": 0, "window_ready_seconds": 0.165, "load_complete_seconds": 0.171, "failed_checks": [], "metrics": {"process_count": 1, "thread_count": 47, "pss_mib": 241.02, "rss_mib": 280.62, "private_mib": 227.59, "cpu_pct_one_core": 0.0}}
{"scenario": "measure-newtab-mp", "ok": true, "exit_code": 0, "window_ready_seconds": 0.168, "load_complete_seconds": 0.202, "failed_checks": [], "metrics": {"process_count": 2, "thread_count": 54, "pss_mib": 244.99, "rss_mib": 304.69, "private_mib": 215.18, "cpu_pct_one_core": 0.0}}
```

- **`s2a` y `s2a-mp`: 27/27 comprobaciones OK cada uno**, 43 llamadas `xdotool` reales,
  salida 0 en los dos arranques, `orphans=[]` (procesos propios con marcador
  `JUPITER_S2_TEST=1`), logs sin `S2_ERROR`/`S2_WARN`/panics/crashes (run1: 21 títulos,
  24 cargas; run2: 10 títulos, 11 cargas). `s2a-mp` repite el flujo completo con
  `--multiprocess` (incluido `jupiter://` y restauración de sesión).
- **`jupiter://newtab` por defecto (sin URL):** snapshot JS real:
  `title=Nueva pestaña — Jupiter`, `url=jupiter://newtab`, `page=newtab`,
  `hasSearchInput=true`, `searchBase=https://www.google.com/search?q=`,
  `accent=violet`, `pageTheme=aurora`, `bg=rgb(26, 22, 53)`, `accentColor=#8b5cf6`,
  `h1="Nueva pestaña · Jupiter Servo"`, `bodyText` visible con "Buscar" y
  "jupiter://settings"; `config::load()` creó `config.txt` en
  `/tmp/opencode/s2-home/<run>/data/JupiterRust/config.txt` con defaults.
- **Ctrl+L → `jupiter://settings` + formulario GET por UI:** el overlay recibe `jupiter://settings`,
  carga `Ajustes — Jupiter`; snapshot inicial con `hasSettingsForm=true`, radios
  `accent=violet`, `page_theme=aurora`, `search_engine=google` y `bodyText` con
  "Guardar ajustes". Tres clics reales en los radios (`accent-blue`,
  `page_theme-ocean`, `search_engine-duckduckgo`) dejan `checked={accent:blue,
  page_theme:ocean, search_engine:duckduckgo}` sin tocar `config.txt`; clic real en
  `Guardar ajustes` emite
  `S2_EVENT config_saved accent=blue page_theme=ocean search_engine=duckduckgo path=/tmp/opencode/s2-home/s2a-.../data/JupiterRust/config.txt`,
  recarga la página y el snapshot ve `accent=blue`, `pageTheme=ocean`,
  `searchEngine=duckduckgo`, `bg=rgb(6, 43, 61)`, `accentColor=#3b82f6` y los radios
  marcados. `config.txt` contiene:
  `search_engine=duckduckgo`, `accent=blue`, `page_theme=ocean`.
- **Nueva pestaña con config nueva:** Ctrl+T abre `jupiter://newtab` (id 2) con
  `searchBase=https://duckduckgo.com/?q=`, `accent=blue`, `pageTheme=ocean`,
  `bg=rgb(6, 43, 61)`, `accentColor=#3b82f6` (el formulario usa `search_url()`).
- **3 pestañas y sesión:** tab 1 `jupiter://settings`, tab 2 `file://.../pages/s2-page-a.html`
  (vía Ctrl+L), tab 3 `http://127.0.0.1:<puerto>/s2-page-b.html` (vía Ctrl+L); F10 con 3
  pestañas `Complete` y activa tab 2. Ctrl+Q sale con código 0; log
  `S2_EVENT session_saved tabs=2 active=0 ... reason=exit`; `session.txt` exacto:
  ```text
  # Jupiter Rust - sesion
  active=0
  tab=0	file:///tmp/opencode/wt-servo2/experiments/servo-shell/s2/pages/s2-page-a.html
  tab=0	http://127.0.0.1:44687/s2-page-b.html
  ```
  (sin `jupiter://` ni `data:`; mismo texto en `results/s2a.result.json` →
  `session_txt_after_run1`).
- **Reinicio con `--restore-session` (mismo HOME/XDG):** `window_ready ... tabs=2
  restore_session=true`, `S2_EVENT session_restore tabs=2 active=0`; se reabren las 2
  pestañas con `load Complete` y títulos `Página A · fixture S2` / `Página B · fixture S2`,
  activa la 1 (`file://`), snapshot `page=fixture-a`. Ctrl+T abre id 3 `jupiter://newtab`
  con `searchBase=https://duckduckgo.com/?q=`, `accentColor=#3b82f6`,
  `bg=rgb(6, 43, 61)` (config persistida tras reinicio); Ctrl+L a `jupiter://settings`
  muestra `checked={accent:blue, page_theme:ocean, search_engine:duckduckgo}`. Al salir,
  como la activa era interna y quedaban file+HTTP, la sesión guarda `tabs=2 active=1`
  (remapeo documentado). Salida 0 y 0 huérfanos en ambos arranques.
- Logs y resultados: `results/s2a.result.json`, `results/s2a-mp.result.json`,
  `results/measure-newtab*.result.json`, `results/_summary.json`, `results/repeats.json`;
  logs `*.log` locales (ignorados por git).

## 5. Mediciones (1 pestaña `jupiter://newtab`, mismo protocolo que S0/S1)

Protocolo: `scripts/smoke.py --scenario measure-newtab[-mp]` → Xvfb 1280×800 aislado,
ventana 1024×768, `LIBGL_ALWAYS_SOFTWARE=1` (llvmpipe), arranque sin URL en
`jupiter://newtab`, `--exit-after-seconds 12`; 2 s de espera tras `load Complete` y ventana
de 4 s con `s2/scripts/measure.py`; repetición independiente (`results/repeats.json`).

| Escenario S2a | Procesos | Hilos | PSS | RSS sumado | Privada | Compartida limpia | CPU (% 1 núcleo) | Arranque (window_ready / load Complete) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `jupiter://newtab` canónico | 1 | 47 | **241,02 MiB** | 280,62 MiB | 227,59 MiB | 53,03 MiB | **0,0 %** | 0,165 s / 0,171 s |
| `jupiter://newtab` repetición | 1 | 47 | 239,27 MiB | 279,00 MiB | 225,79 MiB | 53,21 MiB | 0,0 % | 0,169 s / 0,198 s |
| `jupiter://newtab` `--multiprocess` canónico | 2 | 54 | **244,99 MiB** | 304,69 MiB | 215,18 MiB | 89,50 MiB | **0,0 %** | 0,168 s / 0,202 s |
| `jupiter://newtab` `--multiprocess` repetición | 2 | 54 | 243,59 MiB | 303,02 MiB | 214,00 MiB | 89,02 MiB | 0,0 % | 0,164 s / 0,192 s |

- Frente a S1 (1 pestaña local: 236,78 MiB PSS / 216,28 privada / 47 hilos; mp 241,93 /
  205,19 / 2 procs), newtab S2a añade ~+2–4 MiB PSS por la página interna servida por
  `jupiter://` y la config/sesión en Rust; sigue en 1 proceso / 47 hilos en mono y
  2 procesos / 54 hilos con `--multiprocess`. La CPU medida fue 0,0 % (0 ticks en ambas
  repeticiones de 4 s; la página es estática y sin animaciones). Sigue sin ser comparable
  1:1 con CEF (sin medios/GPU real, Xvfb llvmpipe, página interna mínima).
- Smoke `s2a` y `s2a-mp`: 27/27 checks, 3 pestañas vivas, config/settings/persistencia/
  sesión/restauración OK, salida 0 y 0 huérfanos; arranque `window_ready` 0,164–0,166 s y
  `load Complete` 0,169–0,182 s (run1), 0,123–0,127 s (run2 restaurada).

## 6. Limitaciones y siguiente paso S2b

- **S2a es solo el primer slice**: `page_theme` sigue sin extraerse a `jupiter-core`
  (el HTML de S2a mapea `page_theme` a colores propios mínimos); historial, marcadores,
  Escudos (`adblock-rust`), paleta, juegos, descargas y `page_state`/Memory Saver no están
  integrados todavía.
- `page_state::snapshot_script()` no se usa aún; queda como pendiente S2b junto con
  restauración de formularios/scroll al despertar/restaurar.
- El formulario de settings devuelve la página directamente en la misma URL con query (sin
  redirect 303); la barra Ctrl+L sigue siendo overlay `data:` sin chrome persistente y el
  cierre de pestañas por `window.close()`/popups persistentes y la animación/timers siguen
  pendientes de S2b.
- Sin medios/GStreamer, WebGL/GPU real (llvmpipe en Xvfb) ni Windows; no comparable 1:1 con
  CEF todavía. No se ha medido la matriz de webs reales (S3).
- **Siguiente paso S2b:** extraer `page_theme` (y luego `history`/`bookmarks`) a
  `jupiter-core`; integrar `page_state`/Memory Saver con `jupiter://` y sesión; Escudos,
  paleta, juegos y chrome mínimo; después S3 (matriz de compatibilidad).
