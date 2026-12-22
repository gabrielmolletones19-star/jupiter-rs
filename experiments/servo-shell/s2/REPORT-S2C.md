# Hito S2c — Memory Saver (`page_state`) y Escudos reales en shell Servo 0.9.0

> Fecha: 2026-12-21/22 (UTC) · Worktree: `/tmp/opencode/wt-servo2` (rama `experiments/servo-shell`,
> base `4bd3920`; sin merge ni push) · Laboratorio `experiments/servo-shell/s2/`
> (`servo-s2-shell`).
>
> **Resultado:** S2c implementado y verificado en Xvfb aislado con `xdotool` y marcador
> `JUPITER_S2C_TEST=1`:
> - **Memory Saver real con `jupiter_core::page_state`**: captura con `snapshot_script()`,
>   validación con `sanitize_snapshot()`, liberación de la `WebView` de pestañas inactivas
>   (con `--sleep-after-secs N`, `--no-sleep`, `memory_saver=1`, `sleep_after_secs`,
>   `sleep_never`, `min_free_mb`/LRU), marca visual en el título de ventana y log, y
>   recreación con `WebViewBuilder` + `restore_script()` tras `LoadStatus::Complete`
>   restaurando formulario y scroll de verdad.
> - **Escudos reales**: bloqueo de red con `WebViewDelegate::load_web_resource` +
>   `Shields::should_block` + `WebResourceLoad::intercept(...).cancel()`, contadores reales
>   visibles en `jupiter://shields`, allowlist por sitio aplicada al instante (comprobada
>   con y sin allowlist contra un servidor local), cosméticos/aviso de cookies/scriptlets
>   con `Shields::page_injection` inyectados al `HeadParsed`, y `youtube::YT_ADBLOCK_SCRIPT`
>   conectado (vía `UserContentManager` con guarda de host + evaluación en `HeadParsed`),
>   con prueba funcional del script en fixture local.
> - **Paleta**: acciones `activate` y `newtab` ejecutadas por puente de consola
>   (`S2C_PALETTE_ACTION`); `bookmarks-bar` se documenta como no soportada (no hay barra
>   persistente todavía).
> - **Descargas nativas: bloqueadas por API** — Servo 0.9.0 no expone callback/API pública
>   de descargas (ni en `WebViewDelegate`, ni en `ServoDelegate`, ni en `embedder_traits`).
>   `jupiter://downloads` sigue renderizando `jupiter_core::downloads`; no se falsifica una
>   descarga nativa.
>
> **Números, checks y salida de build:** ver secciones 4–6 de este informe.

## 1. APIs reales investigadas en `servo = "=0.9.0"`

Registro de Cargo (`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`):

- **`servo-0.9.0/webview.rs` / `webview_delegate.rs`**
  - `WebView` es un `Rc<RefCell<WebViewInner>>`; documentación literal:
    *"Once the last handle is dropped, Servo considers that the webview has closed and will
    clean up all associated resources related to this webview."* En S1/S2b ya se comprobó
    que soltar el último handle cierra la `WebView` (`CloseWebView`/`remove_webview`).
  - `WebViewDelegate` expone `notify_url_changed`, `notify_page_title_changed`,
    `notify_history_changed` (lista de URLs + índice), `notify_load_status_changed`
    (`LoadStatus::{Started, HeadParsed, Complete, Stopped}`), `notify_new_frame_ready`,
    `notify_closed`, `notify_crashed`, `show_console_message`,
    `request_create_new`, `show_embedder_control`, `request_authentication`, permisos,
    diálogos, etc.
  - **`WebViewDelegate::load_web_resource(&self, webview: WebView, load: WebResourceLoad)`**
    existe y se llama para **todas las peticiones HTTP** (`servo.rs` maneja
    `NetToEmbedderMsg::WebResourceRequested` y crea `WebResourceLoad`; si el embebedor no
    hace nada, `AutomaticResponder` envía `DoNotIntercept` al soltarlo).
    - `load.request()` da `WebResourceRequest { method, headers, url: ServoUrl,
      destination: Destination, referrer_url: Option<ServoUrl>, is_for_main_frame,
      is_redirect }`.
    - `load.intercept(WebResourceResponse::new(url)).cancel()` envía
      `Start` + `CancelLoad`; en `servo-net-0.9.0/request_interceptor.rs` eso sustituye la
      respuesta por `Response::network_error(NetworkError::LoadCancelled)` **antes** de ir a
      la red (el test oficial `test_web_resource_load` cubre esta secuencia). `finish()` /
      `cancel()` cierran la intercepción; `Drop` sin `intercept` envía `DoNotIntercept`.
    - `WebResourceResponse` permite respuesta sintética (`status_code`, `headers`,
      `status_message`) y `InterceptedWebResourceLoad::{send_body_data, finish, cancel}`.
  - **`UserContentManager`** (`servo-0.9.0/user_content_manager.rs`,
    `servo-embedder-traits-0.9.0/user_contents.rs`): `add_script`/`add_stylesheet` con
    `UserScript::new`/`From<String>`; se asigna con `WebViewBuilder::user_content_manager`.
    Documentación: *"Any updates to the UserContentManager will take effect only after the
    page is reloaded"*; en `servo-script/.../userscripts.rs` los scripts de usuario se
    ejecutan como tarea diferida al enlazarse `<head>` al árbol (temprano, pero sin
    garantía absoluta frente a scripts inline del parser). No tiene reglas de match por
    URL: se usó una guarda de hostname en el script.
  - `WebView::evaluate_javascript(script, callback)` devuelve `Result<JSValue,
    JavaScriptEvaluationError>` por callback; `JSValue::String` permite devolver el JSON del
    snapshot sin depender de mensajes de consola.
  - `WebView::{load, reload, can_go_back, go_back, can_go_forward, go_forward,
    clear_session_history}`: **no hay API pública para inyectar/reconstruir la pila de
    historial de sesión** de una `WebView` recreada. Solo `notify_history_changed` la
    reporta. Por eso se conservan los **metadatos** (URLs + índice) por pestaña y se
    documenta que el atrás/adelante nativo de Servo no se rehidrata tras dormir.
  - `WebView::paint`, `take_screenshot`, `show/hide`, `set_focused`, `resize` siguen igual.
- **`servo-0.9.0/servo.rs` / `servo_delegate.rs`**: `ServoDelegate::load_web_resource`
  para peticiones sin `webview_id`; no se usó (el shell no necesita interceptar peticiones
  globales fuera de pestañas). No hay ningún callback de `download`/`before_download`.
- **`servo-embedder-traits-0.9.0/lib.rs`**: `WebResourceRequest`, `WebResourceResponse`,
  `WebResourceResponseMsg`, `LoadStatus`; `Destination` viene de
  `content-security-policy-0.9.0` y se mapea por `Debug` a los tipos que espera
  `Shields::should_block` (`main_frame`, `script`, `image`, `stylesheet`, `sub_frame`,
  `media`, `font_resource`, `object`, `xhr`, `other`).
- **`servo-net-0.9.0/fetch/methods.rs:558` + `request_interceptor.rs`**: confirma que la
  intercepción ocurre antes del envío HTTP real; por eso las peticiones bloqueadas no
  llegan al servidor local (verificado en el smoke por los hits del servidor).
- **Búsqueda de descargas:** `grep -rin "download"` en `servo-0.9.0/*.rs`,
  `servo-embedder-traits-0.9.0/*.rs`, `servo-constellation-traits-0.9.0/lib.rs` y
  `servo-net-0.9.0/*.rs`: **0 coincidencias de API pública de descargas**. `jupiter-core`
  ya tiene `downloads::begin_download/update_download/render_page`, pero Servo 0.9.0 no
  ofrece el gancho de red/UI para alimentarlo; queda bloqueado y documentado.

## 2. Cambios en `s2/src/main.rs`

### 2.1 Memory Saver / `page_state`

- `Tab` pasa a tener `webview: Option<WebView>` (None = dormida), `url`, `title`,
  `sleeping`, `sleep_pending`, `last_active: Instant`, `snapshot: Option<String>`,
  `restore_pending: Option<String>`, `suppress_history_once`, `keep_awake`,
  `history_entries/history_index` (metadatos vivos) y `sleep_history` (copia para
  despertar/log).
- **Disparo** (`check_sleep_timers` en `UserEvent::SleepTick`, hilo temporizador cada
  250 ms): respeta `--sleep-after-secs N` (`Some(N)`), `--no-sleep` (`Some(0)`), y si no hay
  override la config de `jupiter-core`: `memory_saver`, `sleep_after_secs`, `sleep_never`
  y `min_free_mb` (presión: `memory::available_mb()` por debajo del umbral duerme inactivas
  en orden LRU). Nunca duerme la pestaña activa, ni `jupiter://`/`data:`, ni `keep_awake`
  (sesión), ni dominios en `sleep_never`.
- **Captura**: evalúa un wrapper que reutiliza literalmente
  `jupiter_core::page_state::snapshot_script()` interceptando `console.log` para devolver
  la cadena `__JUPITER_SLEEP_STATE__:...` como `JSValue::String`; la valida con
  `page_state::sanitize_snapshot()` (límite 32 KiB, objeto JSON) y la guarda.
- **Dormir**: guarda URL/título e historial, toma `webview.take()` y suelta el último
  handle (cierre real de Servo); la pestaña permanece en la lista con `sleeping=true`,
  `snapshot_bytes`, y `sync_runtime_tabs` actualiza la ventana (`Jupiter Servo S2 · N
  dormidas`), la paleta (`palette::TabItem { sleeping: true }` → distintivo `◌ Dormida`)
  y `S2_EVENT tab_sleep_begin/tab_sleep/tab_sleep_cancel`.
- **Despertar** (`activate_index` → `wake_tab`): recrea la `WebView` con `WebViewBuilder`
  (misma `UserContentManager`, delegate, hidpi y tamaño), deja `restore_pending` con el
  snapshot y `suppress_history_once` (para no duplicar `history::record`), y en
  `LoadStatus::Complete` evalúa `page_state::restore_script(&snapshot)` (scroll + inputs +
  eventos `input`/`change`; el `setTimeout(...,120)` del core se espera en el smoke).
  Emite `S2_EVENT tab_wake` con `snapshot`, `snapshot_bytes`, `saved_history_len/index` y
  `history_restore=metadata_only`, `S2_EVENT tab_restore`, `S2_EVAL tab=N restore ...`.
- **Sesión e índice activo**: `save_session` usa `Tab::current_url()` (también para
  dormidas), conserva `keep_awake` y el índice activo remapeado; `--restore-session`
  reabre las 3 pestañas. `emit_state` (`F10`) incorpora `sleeping`, `sleep_pending`,
  `load:"Sleeping"`, `snapshot_bytes`, `history_len/index`, `keep_awake`.
- **Ventana**: título base `Jupiter Servo S2`; con N dormidas pasa a
  `Jupiter Servo S2 · N dormidas` (marca visual comprobada con `xdotool getwindowname`).

### 2.2 Escudos reales

- `sync_shields_from_config(&cfg)` inicializa el singleton `SHIELDS` con la config real y
  sincroniza `shields_enabled`, allowlist, `cosmetic_filters`, `scriptlets`,
  `cookie_notices` al arrancar, al guardar ajustes y al actuar en `jupiter://shields`.
- **Bloqueo de red**: `WebViewDelegate::load_web_resource` mapea `Destination` y llama a
  `SHIELDS.should_block(url, source, resource_type, method)` (con `referrer_url` o la URL
  actual como `source`); si bloquea, emite
  `S2_EVENT shields_block tab=.. type=.. url=.. site=.. total=..` y hace
  `load.intercept(WebResourceResponse::new(url)).cancel()`; si no, deja caer `load`
  (`DoNotIntercept`). Los contadores reales son los de `jupiter_core::shields` y se ven en
  `jupiter://shields` (total, por sitio, desglose por tipo).
- **Inyección al cargar**: en `LoadStatus::HeadParsed` de URLs http(s), evalúa
  `SHIELDS.page_injection(url)` con `evaluate_javascript` (CSS cosmético
  `#jup-shields-cosmetic`, scriptlets de la lista, barrido de avisos de cookies
  `data-jupiter-cookie="hidden"` con `MutationObserver`/shadow DOM, y escaneo genérico).
  `show_console_message` atiende `__JUPITER_COSMETIC__:` → `Shields::generic_hide_css` +
  `shields::build_apply_css_js` si la lista proporciona selectores genéricos.
- **YouTube**: `youtube::YT_ADBLOCK_SCRIPT` se añade a un `UserContentManager` compartido
  envuelto en guarda de hostname (`youtube.com`/`youtube-nocookie.com` y subdominios) y
  además se evalúa en `HeadParsed` para URLs de YouTube (idempotente por
  `window.__jrsAdblock`). Queda `S2_EVENT shields_youtube` / `_done`. La fixture local
  demuestra la poda real del script (ver smoke), no se probó contra YouTube real por no
  depender de red externa en Xvfb.

### 2.3 Paleta y descargas

- `PAGE_SHIM_JS`: las acciones `activate <tab>`, `newtab` y `bookmarks-bar` ya no emiten
  `S2B_PALETTE_UNSUPPORTED`; emiten `console.log('S2C_PALETTE_ACTION ...')`. En
  `show_console_message`, solo si la URL es `jupiter://palette`, se reenvía como
  `UserEvent::PaletteAction`. `activate` busca el id de pestaña (aunque esté dormida) y
  llama a `activate_index` (la despierta); `newtab` crea una pestaña nueva
  `jupiter://newtab`; `bookmarks-bar` registra
  `S2_EVENT palette_action action=bookmarks-bar ok=false reason=sin_barra_marcadores`
  (no hay barra persistente que alternar).
- **Descargas**: sin API pública en Servo 0.9.0; no se añadió una descarga simulada.
  `jupiter://downloads` se mantiene con `jupiter_core::downloads`.

## 3. Aislamiento y scripts

- `s2/scripts/smoke_s2c.py` reutiliza la infraestructura de `smoke_s2b.py` (Run, Xdo,
  Checks, Xvfb, `measure.py`) redefiniendo `TEST_MARKER=JUPITER_S2C_TEST=1`,
  `HOME/XDG` bajo `/tmp/opencode/s2c-home` y display libre desde `:86`. Solo limpia
  grupos propios (`start_new_session`/`terminate_group`) y detecta huérfanos por
  `/proc/<pid>/environ` + ejecutable `servo-s2-shell`; no toca `DISPLAY=:0.0`.
- Fixtures nuevas: `s2/pages/s2c-memory-fixture.html` (página alta con input/textarea/
  select/checkbox y contador de eventos) y `s2/pages/s2c-shields-fixture.html` (aviso de
  cookies `#cookie-banner`, banner `.ad-banner`, `/ads/banner_s2c.js` y
  `/ad-banner-s2c.png` servidos por un HTTP local con registro de hits).
- `SNAPSHOT_JS` (F9) amplía la instantánea con `formValues`, `probeStyles` y `fixtures`
  (estilo de Escudos, `window.__jupShieldsUrl`, `window.__s2cAdScript`, `window.__s2cShields`)
  sin cambiar claves previas usadas por S2a/S2b.

## 4. Build

Comando usado (env limpio de `scripts/build.sh`: clang 18.1.3, `PKG_CONFIG=/usr/bin/pkg-config`,
`LIBCLANG_PATH=/usr/lib/llvm-18/lib`, `CARGO_BUILD_JOBS=2`, target propio, `--locked`):

```bash
cd experiments/servo-shell/s2
S2_BUILD_LOG="$PWD/results-s2c/build-s2c.log" S2_BUILD_TIMEOUT_SECS=1800 ./scripts/build.sh
python3 scripts/summarize_build.py --log results-s2c/build-s2c.log   --binary target/release/servo-s2-shell --target-dir target   --out results-s2c/build.json --rc 0 --note "..."
```

- **`cargo build --release --locked` OK, 0 warnings**, `rc=0`. La compilación registrada
  (`results-s2c/build.json`, log `results-s2c/build-s2c.log`) tardó **6:32,90 (392,9 s)** y
  recompiló `servo-script`/`servo-layout`/`servo`/`servo-s2-shell` porque en esta sesión se
  había ejecutado antes un `cargo check --release` sobre el mismo `target` (metadatos de
  check que invalidaron artefactos release); no es un build limpio desde cero. La
  verificación posterior sin cambios (`results-s2c/build-verify.json`,
  `build-verify.log`) fue **no-op en 2,03 s**, `rc=0`, 0 warnings.
- Binario final `target/release/servo-s2-shell`: **162 175 584 bytes (154,66 MiB)**, no
  stripped, SHA-256 `4f670602a1d663603d604672fec0b377a675ea16419a59c092c09cdb60ceca44`.
  `target/` ocupa 3761,0 MiB (incluye los artefactos de `cargo check` de la sesión).
- `Cargo.toml`/`Cargo.lock` sin cambios respecto a S2b (solo se tocó `s2/src/main.rs`,
  fixtures y scripts); `--locked` compila.

## 5. Smoke Xvfb aislado (`smoke_s2c.py`)

Comando final:

```bash
cd experiments/servo-shell/s2
python3 scripts/smoke_s2c.py --scenario all --out-dir results-s2c --measure-repeats 2
```

Aislamiento: Xvfb en display libre desde `:86`, `HOME`/`XDG_*` temporales bajo
`/tmp/opencode/s2c-home`, marcador `JUPITER_S2C_TEST=1`; limpieza solo por grupo propio y
detección de huérfanos por `/proc/<pid>/environ` + binario `servo-s2-shell`. **No se tocó
`DISPLAY=:0.0` ni procesos reales del usuario.** Resultado global: **128/128 checks OK**,
0 huérfanos, 0 crashes y logs sin `S2_ERROR`/`S2_WARN`/panics (JSON crudos en
`results-s2c/*.result.json` y logs por ejecución):

| Escenario | Checks | xdotool | Salida/servidores | Evidencia clave |
|---|---:|---:|---|---|
| `s2c` (mono) | **22/22** | 36 | Ctrl+Q rc=0 (2 arranques) | 3 pestañas fixture; tab 2 `gato` + scroll `1216px` → dormida → despierta `gato`/`1216px`; tab 3 `perro` + `760px` → `perro`/`760px`; `snapshot_bytes=255`; `tab_wake ... saved_history_len=1 history_restore=metadata_only`; título `Jupiter Servo S2 · 2 dormidas`; `session.txt` con 3 `tab=` (también dormidas) `active=0`; `--restore-session --no-sleep` reabre 3/activa 1 y 0 `tab_sleep` en 2,6 s |
| `s2c-mp` | **22/22** | 31 | rc=0 (2 arranques) | Igual con `--multiprocess` (`--sleep-after-secs 5` para que la carga inicial de 3 procesos no llegue a dormir antes del estado inicial) |
| `shields` (mono) | **21/21** | 33 | rc=0 (2 arranques) | 3 `shields_block` reales (script + imagen pedida 2 veces), 0 hits de anuncios en servidor; `#cookie-banner` `display:none` + `data-jupiter-cookie=hidden` + `<style id="jup-shields-cosmetic">`; `jupiter://shields` muestra `127.0.0.1`, `3bloqueados en este sitio`, `Scripts 1`,`Imágenes 2`; allowlist ON → `shields_allowlist=127.0.0.1` en config y anuncios SÍ llegan/cargan; allowlist OFF → vuelve a bloquear; `YT_ADBLOCK_SCRIPT` de `jupiter-core` poda `adPlacements`/`playerAds` y `JSON.parse` (`adSlots`) en fixture local |
| `shields-mp` | **21/21** | 33 | rc=0 (2 arranques) | Mismo flujo con `--multiprocess` |
| `palette` | **8/8** | 22 | rc=0 | `activate&tab=2` cambia a tab 2 (`palette_action ... ok=true`), `newtab` crea tab 3 `jupiter://newtab` (`reason=palette_newtab`, activa 3), `bookmarks-bar` registra `ok=false reason=sin_barra_marcadores`; 0 `S2B_PALETTE_UNSUPPORTED` |
| `measure-sleep` | **16/16** | — | Ctrl+Q rc=0 | 2 repeticiones con 3 pestañas, 8 s de inactividad; métricas abajo; despertar tab 2 restaura `gato`/`1216px` |
| `measure-sleep-mp` | **18/18** | — | Ctrl+Q rc=0 | 2 repeticiones con `--multiprocess`; 4→2 procesos; despertar restaura `gato`/`1216px` |

Notas literales del smoke:
- Cada `S2_EVENT tab_sleep` incluye `sleeping=true snapshot=true snapshot_bytes=255
  history_len=1 history_index=0 reason=memory_saver`; `S2_EVENT tab_restore` incluye
  `snapshot_bytes=255 script_bytes=1083` y `S2_EVAL tab=N restore undefined`.
- En `s2c`/`s2c-mp` se deja una pestaña dormida al salir con Ctrl+Q y `session.txt` la
  incluye; `--restore-session` la reabre (3 pestañas, activa 1). El historial nativo de
  atrás/adelante de la `WebView` no se rehidrata (solo metadatos; ver §1).
- Fixture de Escudos: el script `/ads/banner_s2c.js` y la imagen `/ad-banner-s2c.png`
  coinciden con `/ads/banner_` y `/ad-banner-` de la lista básica integrada; el `should_block`
  se llamó por duplicado para la imagen (2 peticiones reales contadas, `total=3`), y el
  servidor solo recibió `/s2c-shields-fixture.html` y `/favicon.ico`. La allowlist se probó
  con acciones reales de `jupiter://shields?...&site_toggle=1` y persistencia en
  `config.txt`.
- `YT_ADBLOCK_SCRIPT` se probó pasando el texto real extraído de
  `crates/jupiter-core/src/youtube.rs` vía `--post-load-js` en una fixture local (no hay
  red externa en Xvfb): `S2C_YT_INITIAL {"formats":[{"itag":18}]}` y
  `S2C_YT_PARSE {"formats":[{"itag":22}]}` sin `adPlacements`/`playerAds`/`adSlots`. La
  ruta de inyección temprana para hosts YouTube (`UserContentManager` + `HeadParsed`) está
  conectada pero no se navegó a YouTube real en esta sesión.

## 6. Mediciones Memory Saver (3 pestañas vs 2 dormidas)

Protocolo `measure.py` (mismo que S0/S1/S2a/S2b): ventana 1024×768 en Xvfb 1280×800,
llvmpipe, fixture local `s2c-memory-fixture.html` (página alta con input/textarea/select y
scroll), 3 pestañas (`--tabs 3 --sleep-after-secs 8`), formulario+scroll sembrados con
`xdotool` real en las pestañas 2 y 3, activa la 1; ventana de medida 2 s despiertas y 3 s
tras dormir las 2 inactivas. Cada modo se repitió 2 veces en arranques independientes.

| Modo / estado | Procs | Hilos | PSS | RSS | Privada | CPU (1 núcleo) |
|---|---:|---:|---:|---:|---:|---:|
| **Mono, 3 despiertas** (rep1) | 1 | 49 | **251,42 MiB** | 280,72 MiB | 231,46 MiB | 0,0 % |
| **Mono, 2 dormidas** (rep1) | 1 | 47 | **249,84 MiB** | 277,30 MiB | 230,15 MiB | 0,0 % |
| Δ rep1 | 0 | −2 | **−1,58 MiB (−0,63 %)** | −3,42 MiB | −1,31 MiB | — |
| Mono rep2 (despiertas → dormidas) | 1→1 | 49→47 | 252,83 → 251,26 (**−1,57**) | 281,96 → 278,85 | 232,88 → 231,54 | 0,0 → 0,0 % |
| **MP, 3 despiertas** (rep1) | 4 | 84 | **270,32 MiB** | 424,66 MiB | 198,54 MiB | 0,0 % |
| **MP, 2 dormidas** (rep1) | 2 | 54 | **248,20 MiB** | 296,11 MiB | 211,71 MiB | 0,33 % |
| Δ rep1 | **−2 (−50 %)** | **−30 (−35,7 %)** | **−22,12 MiB (−8,18 %)** | −128,55 MiB (−30,3 %) | +13,17 MiB | ruidosa |
| MP rep2 (despiertas → dormidas) | 4→2 | 84→54 | 269,03 → 247,01 (**−22,02**) | 424,34 → 295,26 | 196,41 → 210,26 | 0,5 → 0,33 % |

- **Lectura:** en monoproceso dormir 2 pestañas libera 2 hilos y ~1,6 MiB PSS por
  repetición (misma tendencia en ambas; RSS ~−3,1–3,4 MiB, privada ~−1,3 MiB): el proceso
  único y el asignador retienen parte de las páginas de las WebView cerradas de una fixture
  diminuta, así que el ahorro de PSS en mono es modesto y honesto. En `--multiprocess` el
  cierre de las 2 WebView dormidas **mata sus 2 procesos de contenido** y baja de 4 a 2
  procesos, 84→54 hilos, PSS −22,0–22,1 MiB (−8,2 %) y RSS −129 MiB; la privada sube
  ~+13 MiB porque el proceso raíz/activo pasa a contabilizar páginas compartidas que antes
  se repartían entre 4 procesos (PSS es la métrica justa).
- **Referencia CEF Memory Saver v3 en Xvfb (aportada en el encargo, no remedida aquí):**
  9 procs/503,7 MiB PSS → 7 procs/462,6 MiB PSS (−2 procs, −41,1 MiB, −8,2 %). El
  multiproceso de Servo S2c muestra el mismo patrón relativo de −2 procesos y −8,2 % de PSS,
  partiendo de una base mucho menor (4/270 MiB → 2/248 MiB) y con un shell mínimo sin
  medios/GPU real/chrome: **no es una comparación 1:1**.
- La restauración tras medir (despertar tab 2 con Ctrl+2) recuperó `gato` y `scrollY=1216`
  en ambas repeticiones y en ambos modos.

## 7. Pendiente / siguientes pasos

- Chrome persistente / barra de pestañas y de marcadores (permitiría `bookmarks-bar`).
- Descargas nativas: esperar API de descargas en Servo o implementar manejo con
  `load_web_resource` para respuestas `Content-Disposition: attachment` (hoy no se toca;
  requeriría reescribir la carga y guardar cuerpo, fuera del alcance de S2c).
- Rehidratación del historial nativo de `WebView` tras dormir (no hay API pública; solo
  metadatos conservados) y BFCache/session restore de Servo si aparece en versiones
  futuras.
- Popups persistentes/animación/timers, importación nativa de marcadores/CSV, lista de
  filtros descargada en segundo plano (`Shields::start_lists_update` no se lanza en el
  arranque del shell para no depender de red externa en pruebas) y matriz S3 de webs
  reales.
