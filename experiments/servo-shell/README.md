# Laboratorio Servo (`experiments/servo-shell`)

> Rama experimental, **no se mergea a `master`**. Plan general: [`docs/PLAN-RAMAS.md`](../../docs/PLAN-RAMAS.md).
> Estado: **2026-12-22 — S0–S4b y S5 (evaluación/puerta) completados; veredicto: se queda en
> laboratorio, no se promociona a `master`** (S2 sigue `[ ]`: quedan `EngineBackend`, chrome
> persistente/popups/animación y descargas nativas sin API de Servo 0.9.0; **S4/S4b: playback
> local y H.264 remoto progresivo real, WebGL1/2 y WebGPU operativos, YouTube 1080p sigue
> bloqueado porque `MediaSource`/MSE no existe en Servo 0.9.0; VA-API eliminado y audio solo
> verificado contra sink nulo aislado**; S5 completo en [`s5/REPORT.md`](s5/REPORT.md)).
> (shell mínimo en [`s0/`](s0/REPORT.md), navegación multitab en [`s1/`](s1/REPORT.md),
> S2a en [`s2/REPORT.md`](s2/REPORT.md), S2b en [`s2/REPORT-S2B.md`](s2/REPORT-S2B.md),
> S2c en [`s2/REPORT-S2C.md`](s2/REPORT-S2C.md), S3 en [`s3/REPORT.md`](s3/REPORT.md),
> S4 en [`s4/REPORT.md`](s4/REPORT.md), S4b+S2d en [`s4b/REPORT.md`](s4b/REPORT.md) y
> S5 en [`s5/REPORT.md`](s5/REPORT.md);
> mediciones reales en Xvfb; sin integración con la UI de `master` todavía; build limpio y
> SpiderMonkey desde fuente en [`clean-build/REPORT.md`](clean-build/REPORT.md)).

## Objetivo

Probar un backend de motor **Servo** en Rust sin frenar el Jupiter principal (CEF/Chromium) ni
prometer compatibilidad que todavía no tiene. Sirve para:

- medir de verdad cuánta RAM/CPU/arranque/tamaño ahorra un shell Rust + Servo frente a CEF;
- preparar la capa de motor agnóstica y reutilizar el núcleo Rust (config, sesión, historial,
  marcadores, Escudos con `adblock-rust`, Memory Saver/`page_state`, páginas internas);
- aprender qué le falta a Servo para nuestras webs críticas.

## Contexto (dic-2026)

- **Servo está activo**: `servo/servo`, releases mensuales (v0.7 oct, v0.8 nov, **v0.9.0
  11-dic-2026**); mejoras recientes de Embedding API/WebDriver, Google Docs ya carga.
- **Verso archivado** (oct-2025): no se usa como base; sus aportes están en Servo.
- Servo **no es 100 % Rust**: SpiderMonkey (JS) es C++; códecs/GPU/drivers son del sistema.
- Servo tiene política upstream **“No AI”** para contribuciones; usar Servo como dependencia
  es otra cosa, pero no mandar parches generados por IA a su repo.
- Otros activos para seguir, no integrar aún: Blitz (HTML/CSS Rust), Nova (JS Rust),
  Ladybird (navegador independiente).

## Línea base a batir (CEF actual)

| Escenario CEF | Procesos | Memoria | CPU | Fuente |
|---|---:|---:|---:|---|
| Linux/Xvfb nueva pestaña (reposo) | 6 | ~430–480 MiB PSS / ~314–333 privada | 0,5–4 % de 1 núcleo* | `docs/BENCHMARK.md` |
| Windows/Victus nueva pestaña (reposo) | 5 | ~293–320 MB WS / 184–217 privada | 0,02 de un núcleo | `docs/BENCHMARK.md` |
| DevTools abierto (CEF) | +1 | +~120–186 MiB PSS | — | `docs/BENCHMARK.md` |

\* En Xvfb el cursor parpadeante del buscador de la nueva pestaña pesa varios puntos; la
página Juegos en reposo midió 0,5–0,6 %. No comparar CPU Xvfb con display real.

Objetivo orientativo de la puerta a “modo ligero”: **≥30 % menos RAM/PSS y procesos** que CEF
en la misma máquina, sin empeorar CPU/1080p, y pasar la matriz de webs de lectura/docs.

## Hallazgos S0 (2026-12-19)

- **Versión fijada:** crate `servo = "=0.9.0"` (publicado 2026-12-10, `rust-version = 1.88`,
  tag `v0.9.0`) con sus features por defecto (`aws-lc-rs`, `bundled`, `clipboard`, `devtools`,
  `js_jit`, `multiprocess`, `harfrust`; sin `media-gstreamer`). Dependencia JS:
  `mozjs 0.28.0` / `mozjs_sys 153.8.0-0`.
- **API de embedding (lo aprendido):** `ServoBuilder` + `EventLoopWaker` +
  `spin_event_loop()`; `WindowRenderingContext::new(display_handle, window_handle, size)` con
  `winit 0.30`; `WebViewBuilder::new(&servo, rc).url(url).hidpi_scale_factor(...).delegate(...)`;
  `WebView::notify_input_event(InputEvent)` con `Keyboard`, `MouseMove`, `MouseButton`, `Wheel`
  e `Ime` (`ImeEvent::Commit` inserta texto; `Key::Character` también dispara `input`),
  `notify_scroll_event`, `evaluate_javascript`, `page_title()`, `url()`, `load_status()`.
  `WebViewDelegate` notifica URL, título, `LoadStatus` y frames nuevos. Multiproceso =
  `Opts.multiprocess = true` + despachar `--content-process <token>` llamando a
  `servo::run_content_process(token)`. **Cierre limpio:** hay que romper el ciclo
  `AppState ↔ WebViewDelegate` (limpiando `webviews` en `ApplicationHandler::exiting`) para
  que `ServoInner::drop` se ejecute; si no, al salir el proceso da SIGSEGV en destructores de
  SpiderMonkey.
- **Build en esta máquina:** factible sin instalar paquetes del sistema, pero con workarounds
  en `s0/scripts/build.sh`: (1) `mozjs_sys` descarga su archivo estático precompilado oficial
  de GitHub Releases (~19 MB) y **no** hace falta clang/libclang; (2) `freetype-sys 0.23.0`
  busca mal `zlib.h`, se resuelve con `CPATH`/`CFLAGS` al `libz-sys` del registro;
  (3) sin `libfontconfig-dev`, se crea un `fontconfig.pc` + symlink local idempotente en
  `target/s0-sysroot/` (NO usar `RUST_FONTCONFIG_DLOPEN=1`: rompe `servo-fonts`). Binario
  release: **159 934 864 bytes (~152,5 MiB)**, no stripped; incremental ~10 s, no-op ~2 s.
  No se midió un build limpio único desde cero ni se compiló SpiderMonkey desde fuente
  (faltan `clang`/`libclang` y `sudo` sin contraseña); los tiempos reales de los intentos
  están en `s0/REPORT.md`. **Actualización 2026-12-20:** build limpio sí validado en
  [`clean-build/REPORT.md`](clean-build/REPORT.md) (25:13.36 con clang 18 y sin workarounds;
  `MOZJS_FROM_SOURCE=1` sigue bloqueado por exigir clang ≥ 19).
- **Primera medición (Xvfb aislado 1280×800, llvmpipe, ventana 1024×768, fixture estática):**
  `file://` y `http://127.0.0.1` cargan en ~0,18–0,20 s (`Load Complete`), **1 proceso / 47
  hilos, ~236 MiB PSS, ~216 MiB privada** (RSS sumado ~264 MiB), CPU en reposo **3,2–4,7 % de
  1 núcleo**; con `--multiprocess`: **2 procesos / 54 hilos, ~242 MiB PSS, ~206 MiB privada**.
  Título, scroll (rueda `xdotool` hasta 760 px), entrada real (`hola`), clic en botón
  (`clicks=1`) y el self-test sintético (rueda + IME `motor`, `scrollY=600`) funcionan; salida
  código 0 y sin procesos huérfanos. Frente a CEF en la misma máquina/Xvfb (6 procesos,
  ~430–480 MiB PSS) es una base prometedora, pero **no comparable 1:1 todavía** (shell mínimo,
  sin medios/WebGL, render software; CEF no se re-midió en esta sesión).
- Detalle completo, comandos, errores literales y tablas: [`s0/REPORT.md`](s0/REPORT.md);
  resumen numérico en [`docs/BENCHMARK.md`](../../docs/BENCHMARK.md#servo-090-embebido--s0-linuxxvfb-2026-12-19-experimental).

## Hallazgos S1 (2026-12-19/20)

- **Multitab con la API 0.9.0:** varias `WebView` comparten el mismo
  `WindowRenderingContext`; `servo-paint` deduplica el painter y compone como iframes de
  pantalla completa todas las WebViews no ocultas. No hay chrome ni rectángulo/posición por
  WebView en la API pública: la shell gestiona pestañas con `show()`/`hide()` +
  `set_focused()` y solo la activa recibe entrada. Navegación por WebView: `load()`,
  `reload()`, `can_go_back()/go_back(n)`, `can_go_forward()/go_forward(n)`,
  `notify_history_changed`, `notify_url_changed`, `notify_page_title_changed`,
  `notify_load_status_changed`; cerrar = soltar el último handle `WebView` (su `Drop` envía
  `CloseWebView` y `remove_webview`); `notify_closed` (`window.close()`) y
  `request_create_new` (`window.open`, constructor `CreateNewWebViewRequest::builder`) existen
  (popup implementado pero sin fixture dedicado en el smoke S1).
- **Barra de dirección decidida:** overlay visible interno `data:text/html` con `<input>`
  real (Ctrl+L); Enter/Escape se comunican al embedder por `document.title`
  (`S1_ADDR_SUBMIT`/`S1_ADDR_CANCEL`) y se procesan como `UserEvent` fuera del callback de
  Servo. Acepta URLs con esquema (`http`, `https`, `file`, `data`, `about`, `jupiter`) y rutas
  locales. Páginas internas con `data:` (nueva pestaña y overlay); `ProtocolRegistry` permite
  esquema propio no reservado (`http/https/chrome/about` prohibidos), pendiente de implementar
  `jupiter:` en S2.
- **Smoke real en Xvfb aislado con `xdotool`** (`s1/scripts/smoke.py --scenario all`): 6
  escenarios OK (`nav`, `nav-mp`, `measure-1`, `measure-3`, `measure-1-mp`, `measure-3-mp`),
  31/31 comprobaciones en `nav` y `nav-mp`, salida 0 y 0 huérfanos. Verifica `file://`, HTTP
  `127.0.0.1`, `data:` interna, Ctrl+L a HTTP y a ruta local, atrás/adelante (restauración de
  historial), Ctrl+R, Escape en barra, tecleo/clic/rueda (`input=hola`, `clicks=1`,
  `scrollY=760`), 3 pestañas vivas simultáneas (HTTP + `data:` + `file://`), Ctrl+T/W/Tab/
  Shift+Tab/Ctrl+2 con foco en la activa tras cambiar, Ctrl+Q y cierre de la última pestaña.
- **Mediciones 1 vs 3 pestañas (misma máquina/Xvfb/llvmpipe, protocolo S0; canónico):**
  - 1 pestaña: 1 proceso / 47 hilos / **236,78 MiB PSS** / 216,28 privada / CPU 1,49 % /
    load 0,172 s.
  - 3 pestañas: 1 proceso / 49 hilos / **243,63 MiB PSS** (+6,85 MiB, +2,9 %) / 222,75
    privada / CPU 0,75 % (rango repet. 0,75–2,24) / load 0,207 s.
  - 1 pestaña `--multiprocess`: 2 procesos / 54 hilos / 241,93 MiB PSS / 205,19 privada /
    0,198 s. 3 pestañas `--multiprocess`: **4 procesos** (raíz + 1 contenido de ~22–25 MiB PSS
    por pestaña) / 84 hilos / **261,02 MiB PSS** / 194,21 privada / 210,86 compartida /
    0,216 s. Salida 0 y 0 huérfanos en todos. CPU Xvfb ruidosa (rango 0–5,98 % en
    repeticiones; `s1/results/repeats.json`).
  - Frente a S0 1 pestaña el sobrecoste es ~+1 MiB PSS; frente a CEF Linux/Xvfb (3 pestañas
    despiertas: 9 procesos, 503,7 MiB PSS, 338,9 privada) S1 da −51,6 % PSS en mono y −48,2 %
    en multiproceso, **no comparable 1:1** (shell mínimo sin medios/WebGL/GPU real, fixtures
    estáticas, CEF no re-medido en esta sesión).
- **Build S1:** binario `servo-s1-shell` de **159 929 872 bytes (152,52 MiB)**, sha256
  `a16cbfe1…e68735`, reutilizando la caché de `s0/target`; incidencia real: `CARGO_TARGET_DIR`
  con `..` invalidó fingerprints de S0 y recompiló deps (2 timeouts de 300 s; build completo
  posterior 11:19.47, 0 warnings; incremental de raíz ~10 s, no-op 0,59 s). Espacio de build
  resumido en `s1/results/build.json`; build limpio único/mozjs desde fuente pendientes en
  ese momento: build limpio medido después en [`clean-build/REPORT.md`](clean-build/REPORT.md),
  y SpiderMonkey desde fuente superado con clang-19 (`MOZJS_FROM_SOURCE=1` OK).
- Detalle completo, comandos y salidas reales: [`s1/REPORT.md`](s1/REPORT.md); resumen
  numérico en [`docs/BENCHMARK.md`](../../docs/BENCHMARK.md#servo-090-embebido--s1-navegación-linuxxvfb-2026-12-1920-experimental).

## Hallazgos S2a (2026-12-20)

- **Crate `s2/` (`servo-s2-shell`) y `jupiter-core`:** parte de S1 con `Cargo.lock` de S1
  actualizado mínimamente y añade `jupiter-core = { path = "../../../crates/jupiter-core" }`
  + `http = "1.6.0"`. `config::load()` al arrancar (respeta `XDG_DATA_HOME`/`HOME`),
  `config::save()` desde settings, `normalize_accent`/`normalize_page_theme` y
  `normalize_search_engine` (helper público nuevo en `crates/jupiter-core/src/config.rs`,
  reutilizado por `parse_config`), `Config::search_url()`, y
  `Session`/`read_session`/`write_session` de `jupiter_core::config`; sin lógica de config
  copiada. `page_state` queda pendiente para S2b.
- **API de protocolo propia en Servo 0.9.0 (registro Cargo):** `servo::protocol_handler`
  reexporta `ProtocolHandler`/`ProtocolRegistry`/`Request`/`Response`/`ResponseBody`/
  `DoneChannel`/`FetchContext`/`HttpStatus`/`NetworkError`/`ResourceFetchTiming`.
  `ProtocolRegistry::with_internal_protocols()` trae `data`/`blob`/`file`;
  `register(scheme, handler)` permite esquemas no reservados (`http`, `https`, `chrome`,
  `about` prohibidos) y `ServoBuilder::protocol_registry(registry)` lo fusiona en
  `Servo::new`. `ProtocolHandler::load` devuelve
  `Pin<Box<dyn Future<Output = Response> + Send + 'a>>` (basta
  `Box::pin(std::future::ready(response))`); la respuesta se construye con
  `Response::new(request.current_url(), ResourceFetchTiming::new(request.timing_type()))`,
  `status` (`HttpStatus::default()` = 200; `HttpStatus::new_raw(404, ...)`),
  `headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"))` y
  `*response.body.lock() = ResponseBody::Done(bytes)`; `request.current_url()` da un
  `ServoUrl` (`as_str()`) que se parsea con `url::Url` para host/ruta/`query_pairs()`.
- **`jupiter://newtab` y `jupiter://settings`:** `newtab` sirve HTML/CSS/JS propio con
  buscador cuyo `action` y envío usan `search_url()` y tema/acento derivados de
  `Config`; `settings` sirve formulario GET con radios de `accent`, `page_theme` y
  `search_engine`, actualiza con las funciones de `jupiter-core`, guarda con
  `config::save()` y recarga. Sin URL posicional arranca en `jupiter://newtab`; Ctrl+T
  también, y Ctrl+L acepta `jupiter://...`. **Hallazgo real:** el envío GET nativo de
  `<form action="jupiter://settings">` no llegó a disparar el `ProtocolHandler` en Servo
  0.9.0 (el clic en Guardar sí se recibía); el formulario mantiene action/method GET y un
  listener `submit` navega con `location.href` a la misma URL
  `jupiter://settings?accent=...&page_theme=...&search_engine=...`, que sí persiste y
  recarga.
- **Sesión (`session.txt`) con `--restore-session`:** al salir (`exiting`: Ctrl+Q, Ctrl+W
  última pestaña, cierre de ventana o `--exit-after-seconds`) se guardan solo URLs
  `http://`/`https://`/`file://` (se excluyen `jupiter://` y `data:`) con
  `active=N` y `tab=0\tURL` por pestaña; el índice activo se remapea a la lista filtrada
  (si la activa era interna, última incluida anterior o 0). `--restore-session` reabre las
  pestañas y su activa; si no hay sesión cae a la URL posicional o a `jupiter://newtab`.
  `<url>` posicional sigue funcionando como en S1.
- **Smoke real en Xvfb aislado con `xdotool`** (`s2/scripts/smoke.py --scenario all`, HOME/
  XDG temporales bajo `/tmp/opencode/s2-home`, marcador `JUPITER_S2_TEST=1`, display libre
  desde `:87`, limpieza solo por grupo propio): `s2a` y `s2a-mp` **27/27 checks OK** cada
  uno, 43 llamadas `xdotool`, salida 0 y 0 huérfanos; `measure-newtab` y
  `measure-newtab-mp` OK. Verifica `jupiter://newtab` por defecto (título/DOM/buscador),
  Ctrl+L a `jupiter://settings`, cambio de acento/fondo/buscador con clics reales en
  radios + Guardar, `config.txt` en el data dir temporal
  (`accent=blue`, `page_theme=ocean`, `search_engine=duckduckgo`), persistencia tras
  reinicio (newtab y formulario), 3 pestañas vivas (interna + file:// + HTTP), Ctrl+Q con
  `session.txt` (2 pestañas file/http sin internas) y `--restore-session` reabriendo ambas
  con su activa; también con `--multiprocess`.
- **Build limpio normal S2a (target propio):** clang 18, `env -i`, `CC=clang`,
  `CXX=clang++`, `LIBCLANG_PATH=/usr/lib/llvm-18/lib`, `PKG_CONFIG=/usr/bin/pkg-config`,
  `CARGO_BUILD_JOBS=2`, `cargo build --release --locked`, sin shims: **24:39,32** de pared
  (RSS máx 3 915 136 kB), `target/` 3151,5 MiB (3,08 GiB), binario
  `servo-s2-shell` **159 918 920 bytes (152,51 MiB)**, sha256 `6d21157e…c1d8c613`,
  0 warnings (primera compilación OK; tras añadir el listener JS de settings se recompiló
  solo la raíz en 12,17 s).
- **Medición 1 pestaña `jupiter://newtab` (mismo protocolo S0/S1):** 1 proceso / 47
  hilos / **241,02 MiB PSS** / 227,59 privada / 53,03 compartida / **0,0 % CPU** / arranque
  0,165 s `window_ready` y 0,171 s `load Complete` (repetición: 239,27 PSS / 225,79
  privada); `--multiprocess`: 2 procesos / 54 hilos / **244,99 MiB PSS** / 215,18 privada
  / 0,0 % CPU / 0,168 y 0,202 s. Frente a S1 (+~2–4 MiB PSS), sin cambios de fondo en
  medios/GPU llvmpipe; no comparable 1:1 con CEF.
- Detalle, comandos y salidas reales: [`s2/REPORT.md`](s2/REPORT.md),
  `s2/results/*.json`; resumen numérico en
  [`docs/BENCHMARK.md`](../../docs/BENCHMARK.md#servo-090-embebido--s2a-núcleo-compartido-jupiter-core-linuxxvfb-2026-12-20-experimental).

## Hallazgos S2b (2026-12-21)

- **Núcleo ampliado reutilizado de verdad en `s2/` (`servo-s2-shell`):** las plantillas HTML
  propias de newtab/settings se sustituyeron por `jupiter_core`:
  `newtab::render_page`, `settings::render_page` + `settings::apply_query_to` +
  `config::save`, `history::render_page` + `history::record`/`update_title`,
  `bookmarks::render_page` + `bookmarks::toggle` (`Ctrl+D`), `downloads::render_page`,
  `games::render_page` y `palette::render_page` (pestañas reales como `palette::TabItem`
  desde una instantánea `Arc<JupiterRuntime>` compartida con el handler). Además
  `jupiter://shields`, `passwords`, `profiles` y `updates` renderizan con sus módulos;
  `page_theme` compartido en todas las páginas, `html::data_url` en la barra Ctrl+L y marca
  `RUST · SERVO` (sin arrastrar “CEF” en el HTML servido). Solo se neutralizaron dos textos
  visibles de `jupiter-core` que mencionaban CEF (Mica en settings y subtítulo de profiles).
- **Persistencia real:** `config.txt` (load/save/apply_query_to), `history.txt` (registro al
  `LoadStatus::Complete` de URLs http(s) y `update_title` al título), `bookmarks.txt`
  (`bookmarks::toggle` con `Ctrl+D`, alta/baja/alta) y `session.txt` (formato S2a intacto:
  solo http(s)/file, `--restore-session` con índice activo remapeado). `Cargo.lock`
  actualizado para las dependencias del `jupiter-core` ampliado (`adblock`, `ureq`, etc.);
  `--locked` compila.
- **Hallazgo API de Servo 0.9.0 / shim:** las páginas de `jupiter-core` usan enlaces y
  formularios `https://jupiter.invalid/...` (dominio que nunca sale a la red en CEF); en
  Servo 0.9.0 no hay `on_before_browse`, así que se inyecta antes de `</body>` un shim JS
  común (`window.__jupiterInfo` + `PAGE_SHIM_JS`) que reescribe enlaces/`form[action]`/
  `[data-base]` al esquema `jupiter://` y navega con `location.href` (el submit nativo a
  esquema propio sigue sin disparar el handler, como en S2a). Para acciones de paleta el
  shim resuelve `go` (URL o buscador de config), `close` y navegación a páginas internas;
  `activate`/`newtab`/`bookmarks-bar` quedan pendientes y se registran como
  `S2B_PALETTE_UNSUPPORTED`. Las opciones de settings que quedan fuera del viewport se
  pulsan tras scroll real con rueda `xdotool` (botones 4/5) en el smoke.
- **Atajos nuevos:** `Ctrl+D` marcador, `Ctrl+H` historial, `Ctrl+Shift+O` marcadores,
  `Ctrl+K` paleta y `Ctrl+,` ajustes; se mantienen Ctrl+L/T/W/Tab/1..9/R/Q, Alt+Izq/Der,
  F5, F9 y F10.
- **Build y smoke S2b:** **clang 18.1.3, `env -i`, `PKG_CONFIG=/usr/bin/pkg-config`, `--locked`, target propio: 34:37,37 de pared, target 3207,0 MiB (3,13 GiB), binario 154,33 MiB (161 830 768 B), sha256 `07ca8fe7…c01c`, 0 warnings** (+9:58 y +1,82 MiB sobre S2a por las dependencias del núcleo ampliado) · smoke en Xvfb aislado (`s2/scripts/smoke_s2b.py`,
  HOME/XDG bajo `/tmp/opencode/s2b-home`, marcador `JUPITER_S2B_TEST=1`):
  **`s2b` y `s2b-mp`: 47/47 checks cada uno**, 144 llamadas `xdotool`, 0 huérfanos, salida 0 en ambos arranques; config/history/bookmarks/sesión, Ctrl+D alta-baja-alta, paleta con `TabItem` reales y páginas extras OK · medición `jupiter://newtab` con core: 1 proceso/47 hilos/**257,02 MiB PSS**/236,25 privada/0,0 % CPU/0,175–0,225 s (repetición 254,87 MiB; +~16 MiB PSS vs S2a); `--multiprocess` 2 procesos/54 hilos/**261,40 MiB PSS**/224,27 privada (repetición 261,44 MiB; CPU 0–3,98 % ruidosa).
  Detalle completo en [`s2/REPORT-S2B.md`](s2/REPORT-S2B.md) y `s2/results-s2b/*.json`.
- **Pendiente S2c/S3:** bloqueo real de Escudos en peticiones/subrecursos (la página ya
  sincroniza config/allowlist, sin lista actualizada ni inyección), handler nativo de
  descargas, importación nativa de marcadores/CSV, `page_state`/Memory Saver, chrome
  persistente/animación/popups, ejecución completa de acciones de paleta y después S3
  (matriz de webs reales).

## Hallazgos S2c (2026-12-21/22)

- **Memory Saver / `page_state` real en `s2/`:** `Tab.webview` pasa a `Option<WebView>`;
  las pestañas inactivas se duermen con `--sleep-after-secs N`/`--no-sleep` o la config de
  `jupiter-core` (`memory_saver`, `sleep_after_secs`, `sleep_never`, `min_free_mb`/LRU;
  nunca la activa, `jupiter://`/`data:` ni `keep_awake`). Antes de dormir se evalúa
  `page_state::snapshot_script()` (wrapper que captura la salida por `console.log` y la
  devuelve como `JSValue::String`), se valida con `sanitize_snapshot()` y se suelta la
  última referencia de la `WebView` (cierre real de Servo). Al activar se recrea con
  `WebViewBuilder` (mismo `UserContentManager`, delegate y tamaño), se aplica
  `page_state::restore_script()` en `LoadStatus::Complete` (scroll + inputs + eventos
  `input`/`change`, respetando el `setTimeout` de 120 ms) y se conservan URL/título,
  índice activo, `session.txt` (también pestañas dormidas) y metadatos de historial por
  pestaña (`history_restore=metadata_only`; la pila atrás/adelante nativa de Servo no
  tiene API pública para rehidratarse). Marca visual en el título de ventana
  (`Jupiter Servo S2 · N dormidas`), `sleeping` en `palette::TabItem` (`◌ Dormida`) y
  eventos `tab_sleep_begin/tab_sleep/tab_wake/tab_restore`.
- **Escudos reales con `adblock-rust` en `jupiter-core`:** el bloqueo de red usa el
  hook público `WebViewDelegate::load_web_resource` de Servo 0.9.0: mapea
  `Destination` a tipo de recurso, llama a `Shields::should_block()` con URL/fuente/método
  y hace `WebResourceLoad::intercept(WebResourceResponse::new(url)).cancel()` (la
  petición termina en `NetworkError::LoadCancelled` antes de salir a la red;
  `servo-net-0.9.0/request_interceptor.rs`). Los contadores reales se ven en
  `jupiter://shields` y la allowlist se aplica al instante desde la propia página.
  En `LoadStatus::HeadParsed` se inyecta `Shields::page_injection()` (CSS cosmético
  `#jup-shields-cosmetic`, scriptlets de las listas, barrido de avisos de cookies con
  `data-jupiter-cookie="hidden"` y escaneo genérico `__JUPITER_COSMETIC__:` →
  `generic_hide_css`/`build_apply_css_js`) y `youtube::YT_ADBLOCK_SCRIPT` para hosts de
  YouTube (además de un `UserContentManager` compartido con guarda de hostname; Servo
  ejecuta sus scripts como tarea diferida al enlazar `<head>`, sin garantía frente a
  scripts inline del parser). **Límite:** la lista activa es la básica integrada (no se
  lanza `Shields::start_lists_update` para no depender de red externa en las pruebas);
  cosméticos genéricos/scriptlets de uBO solo aparecen cuando hay listas cargadas.
- **Descargas nativas: bloqueadas por API de Servo 0.9.0.** No existe callback
  `download`/`before_download` en `WebViewDelegate`, `ServoDelegate` ni
  `servo-embedder-traits` (búsqueda `download` en los crates de Servo: 0 resultados).
  `jupiter://downloads` sigue renderizando `jupiter_core::downloads`; no se simuló una
  descarga. Importación nativa de marcadores/CSV tampoco tiene diálogo de archivo aún.
- **Paleta:** `activate` (por id, despierta si está dormida) y `newtab` se ejecutan por
  puente de consola (`S2C_PALETTE_ACTION` → `UserEvent::PaletteAction`); `bookmarks-bar`
  registra `ok=false reason=sin_barra_marcadores` porque no hay barra persistente. Se
  eliminó `S2B_PALETTE_UNSUPPORTED`.
- **Build y smoke S2c:** build release `--locked` con clang 18.1.3, `env -i`, 0 warnings,
  binario **162 175 584 B (154,66 MiB)** sha256 `4f670602…ca44` (log de 6:32,90 tras
  invalidar artefactos release con un `cargo check` previo en el mismo target; no-op
  posterior 2,03 s) · smoke Xvfb aislado (`s2/scripts/smoke_s2c.py --scenario all`,
  HOME/XDG bajo `/tmp/opencode/s2c-home`, marcador `JUPITER_S2C_TEST=1`, display libre
  desde `:86`): **`s2c` 22/22, `s2c-mp` 22/22, `shields` 21/21, `shields-mp` 21/21,
  `palette` 8/8, `measure-sleep` 16/16, `measure-sleep-mp` 18/18 → 128/128 checks**,
  0 huérfanos, 0 crashes, salida 0; restauración real de `gato`/`1216px` y
  `perro`/`760px`, allowlist on/off con hits del servidor local y script de YouTube podando
  `adPlacements`/`adSlots` en fixture; `session.txt` con 3 pestañas (una dormida) y
  `--restore-session --no-sleep`.
  - **Medición 3 pestañas despiertas vs 2 dormidas (`measure.py`):** mono 1 proc/49
    hilos/251,42 MiB PSS → 1/47/249,84 MiB (−1,58 MiB, −0,63 %; RSS 280,72→277,30;
    privada 231,46→230,15; rep2 252,83→251,26); `--multiprocess` 4 procs/84 hilos/270,32
    MiB PSS → 2 procs/54 hilos/248,20 MiB (−2 procs, −30 hilos, **−22,12 MiB PSS −8,18 %**;
    RSS 424,66→296,11; rep2 269,03→247,01). Referencia CEF Memory Saver v3 (no remedida,
    no 1:1): 9 procs/503,7 MiB → 7 procs/462,6 MiB (−2 procs, −41,1 MiB, −8,2 % PSS).
- Detalle completo, APIs literales, comandos y tablas: [`s2/REPORT-S2C.md`](s2/REPORT-S2C.md),
  `s2/results-s2c/*.json` y [`docs/BENCHMARK.md`](../../docs/BENCHMARK.md#servo-090--s2c-memory-saver-y-escudos-reales-linuxxvfb-2026-12-21-experimental).

## Hallazgos S3 (2026-12-22)

- **Matriz reproducible en `s3/`:** 15 escenarios en Xvfb aislado (:85, `HOME`/XDG bajo
  `/tmp/opencode/s3-home`, marcador `JUPITER_S3_TEST=1`; no toca `DISPLAY=:0.0`), con
  `s3/scripts/matrix.py`, `fixture_server.py`, `measure.py` adaptado de S2, páginas de
  fixture, resultados JSON (`s3/results/*.json`, `_summary.json`) y 15 capturas
  (`s3/screenshots/*.png`, ~1,8 MiB). Shell S2 sin cambios de Rust (binario S2c
  `4f670602…ca44`); `--exit-after-seconds`, `--no-sleep`, `--post-load-js` y
  `--multiprocess` en `local-heavy-mp`; 0 crashes, 0 huérfanos, salidas 0; limpieza por
  grupo propio + marcador en `/proc/<pid>/environ`.
- **Resultado real (sin prometer paridad):** **OK** `jupiter://newtab` (0,204 s),
  `local-heavy` (0,302 s; 1200 nodos JS, canvas, fetch; 86 561 chars),
  `local-heavy-mp` (2 procs/55 hilos/254,49 MiB PSS), Hacker News (2,509 s; 230,11 MiB
  PSS), Wikipedia ES `/wiki/Rust` (2,167 s; 288,93 MiB PSS; 2 warns
  `IntersectionObserver`), MercadoLibre Argentina (5,381 s; 549,47 MiB PSS; render
  completo sin captcha, 3 errores/3 warns) y OpenStreetMap (mapa real con teselas;
  `Complete` 1,140/2,906 s; 338,23 MiB PSS). **Parcial** Google Docs (redirige a login
  público de Google, 4,059 s, 340,87 MiB PSS; app sin probar), Excalidraw (UI y canvas
  cargan en 3,953 s, 340,35 MiB PSS, pero `indexedDB` no existe y la persistencia local
  falla), AliExpress (7,548 s, 581,68 MiB PSS, render con huecos de imágenes y 132
  errores JS de `PerformanceNavigationTiming.fetchStart`), Reddit (challenge JS resuelto;
  `Complete` 0,536 y 3,639 s, feed real + imágenes, 340,88 MiB PSS, 15 errores
  `IntersectionObserver`), YouTube (página `Complete` en 8,145 s, 566,95 MiB PSS, pero
  `<video>` sigue en `readyState=0`/`networkState=0`/`error=null`/`src=""`/0×0 tras 7 s;
  el reproductor muestra «No puedes reproducir este video en tu navegador», coherente con
  el build sin `media-gstreamer`; 5 bloqueos de Escudos) y GitHub (**timeout**: solo
  `HeadParsed` en 20 s y en la repetición de 30 s; cabecera/footer visibles pero hero
  central en blanco, 3 errores `IntersectionObserver`, 461,01 MiB PSS, sin crash).
  **Fallo** Mastodon (`Complete` 1,996 s pero pantalla de error de compatibilidad;
  `indexedDB`/`IntersectionObserver` ausentes; 309,38 MiB PSS).
- **Login local real (`local-login`):** `xdotool` real rellena `s3user` /
  `s3pass-correcta` (clic+teclado; `formValues` intermedio verificado), clic en Entrar a
  los 2,837 s → `POST /login` con cuerpo exacto → `303` a `/welcome` + `Set-Cookie
  s3_session=…; HttpOnly` → `/welcome` autorizado y título «S3 Login OK», sonda
  `fetch('/api/client-probe')` recibida con `cookieVisible=""`; 6 peticiones registradas y
  todas las comprobaciones OK (0 errores consola; 241,77 MiB PSS).
- **Causas dominantes:** APIs ausentes de Servo 0.9.0 (`IntersectionObserver` en
  Wikipedia/GitHub/Reddit/OSM/MercadoLibre/Mastodon/YouTube; `indexedDB` en
  Mastodon/Excalidraw; `ResizeObserver` en MercadoLibre; `fetchStart` en AliExpress);
  `--post-load-js` solo una vez por navegación (Reddit/OSM capturaron el primer estado y el
  F9/captura muestran el final); sin HAR/CDP. Detalle, tabla completa y comandos en
  [`s3/REPORT.md`](s3/REPORT.md) y [`docs/BENCHMARK.md`](../../docs/BENCHMARK.md#servo-090--s3-matriz-de-webs-reales-linuxxvfb-2026-12-22-experimental).
- **Qué falta para S4 (medios/GPU):** recompilar con `media-gstreamer`/FFmpeg y códecs
  (probar YouTube H.264/AAC y VP9/AV1, `readyState`/`videoWidth`/audio reales), GPU/VA-API
  real y WebGL/WebGPU (hoy llvmpipe); evaluar cobertura de APIs ausentes (IntersectionObserver,
  IndexedDB, ResizeObserver, PerformanceNavigationTiming) y DRM/Widevine fuera de alcance.
  Sigue pendiente S2d de shell (chrome persistente, popups/animación, `EngineBackend`,
  descargas sin API).

## Hallazgos S4 (2026-12-22)

- **Feature `media-gstreamer` y build:** `s2/Cargo.toml` usa
  `servo = { version = "=0.9.0", features = ["media-gstreamer"] }` conservando defaults;
  `Cargo.lock` suma **39 crates** (`gstreamer` 0.25.4 + `-sys`/módulos, `glib` 0.22.11,
  `servo-media-gstreamer{,-render,-render-unix,-render-android}` 0.9.0, `system-deps`...).
  Build release `--locked` con clang 18 (`env -i`, `CC=clang`, `CXX=clang++`,
  `PKG_CONFIG=/usr/bin/pkg-config`, jobs=2, target existente): **17:32.36**, RSS máx
  3 893 652 kB, **0 warnings/0 errores**; binario **163 257 648 B (155,69 MiB)**, sha256
  `4b5c26b9…a41f63`, **+1,03 MiB (+0,67 %)** frente a S2c; `s2/target` **5,08 GiB**
  (+1,5 GB). GStreamer del sistema **1.24.2** con plugins base/good/bad/ugly/libav
  (`avdec_h264`, `avdec_aac`, `avdec_vp9`, `vp9dec`, `av1dec`, `vaapih264dec`, `x264enc`,
  `openh264enc`, `avenc_aac`, `vp8enc`, `vp9enc`, `opusenc`, `vorbisenc`, etc.; no
  `vaapivp9dec`/`vaapiav1dec` en el Skylake HD 520). Detalle: [`s4/REPORT.md`](s4/REPORT.md)
  y [`s4/results/build.json`](s4/results/build.json).
- **Playback local real (clips GStreamer deterministas, HTTP Range/206, Xvfb aislado :84,
  `JUPITER_S4_TEST=1`, `measure.py`):** WebM **VP9+Opus**, WebM **VP8+Vorbis** y MP4
  **H.264 Constrained Baseline+AAC** reproducen de verdad en `<video controls autoplay
  muted>`: `readyState=4`, `networkState=1`, `videoWidth×Height=320×240`,
  `duration=4,011–4,032 s`, `currentTime` avanzando (p. ej. VP9+Opus 0→1,003→3,509 s),
  `paused=false`, `error=null`, `playErrors=[]`, eventos
  `loadedmetadata/loadeddata/canplay/canplaythrough/play/playing`; capturas con barras SMPTE
  reales (`s4/screenshots/local-*.png`). Con `autoplay=0` y **clic real `xdotool`** sobre el
  botón, `local-vp8-click` (VP8+Vorbis muted) y `local-vp9-unmuted` (VP9+Opus `muted=false`)
  pasan de `paused=true,currentTime=0` a `paused=false,currentTime=0,502→3,008 s`
  (`clicks=1`, `playResolved=1`), 11/11 checks OK; los 3 autoplay 9/9 OK. Línea base S3 sin
  medios: `readyState=0`, `duration=null`, 0×0, `currentTime=0`, sin avance. Clips
  (`s4/fixtures/*.{webm,mp4}`) ignorados por git; se regeneran con
  `s4/scripts/make_fixtures.sh` (hashes en `s4/fixtures/SHA256SUMS`).
- **Audio en Xvfb:** sin Pulse/ALSA/PipeWire; el shell emite
  `[ALSOFT] (EE) Failed to connect PipeWire event context (errno: 112)` y al cerrar
  `GStreamer-CRITICAL ... gst_bus_set_flushing ...` (no fatal, salida 0). `gst-launch`
  muestra `Failed to connect: Connection refused` de `pulsesink` y cae a `fake-audio-sink`;
  `GST_AUDIO_SINK=fakesink` no evita el intento de Pulse (`autoaudiosink` no lo consulta).
  `muted=true` y `muted=false` reproducen sin `playErrors`, pero **no hay audio audible
  verificable en Xvfb**; falta probar sink real en escritorio.
- **YouTube real (`watch?v=YE7VzlLtp-4`):** la página llega a `Complete` en 5,445 s
  (línea base 8,327 s), pero **sigue sin reproducir**: `<video>` único con `readyState=0`,
  `networkState=0`, `error=null`, `src=""`/`currentSrc=""`, `paused=true`, `currentTime=0`,
  `duration=null`, 0×0, `videoWidth/Height=0`, `videoCount=1`, antes y después de 2 clics
  reales en `(344,248)`; texto literal **«No puedes reproducir este video en tu navegador.
  Más información 0:00 / 9:57»**; 18 mensajes consola (5 Log, 1 Info, **11 Error** repetidos
  de `ytmainappweb.base_module_set:2427:116 ki`), 5 bloqueos de Escudos; captura
  `s4/screenshots/youtube.png`. La sonda de APIs muestra `typeof MediaSource === "undefined"`,
  `ManagedMediaSource` y `navigator.mediaCapabilities` `undefined`, y `canPlayType`
  devolviendo `"probably"` para VP9/VP8/H.264/AV1+AAC; los códecs locales funcionan, el
  bloqueo es del player/MSE (no hay error de `<video>` ni evidencia de DRM). Recursos:
  614,30 MiB PSS / 78 hilos / CPU 18,54 % 3 s (carga) y 620,75 MiB PSS / 76 hilos /
  1,65 % (3 s tras clic; no hubo 10 s de reproducción porque no arrancó), frente a
  570,16 / 53 / 21,43 % y 576,18 / 52 / 1,98 % del binario sin medios.
- **WebGL/WebGPU/GPU y VA-API:** `canvas.getContext("webgl")`/`"webgl2"`/`"webgpu"` →
  `null`; `navigator.gpu` `undefined`; `webgl.available=false`, `webgl2.available=false`
  (features `webgl`/`webgpu` de `servo` 0.9.0 no activadas en los defaults; S4 solo añadió
  `media-gstreamer`). Aunque se habilitaran, Xvfb usa **llvmpipe** (software). Además
  `servo-media-gstreamer` 0.9.0 **elimina explícitamente los plugins `va` y `vaapi`** en
  Linux (`registry.remove_plugin`), así que **VA-API no se expone**; CPU ~95–98 % de un
  núcleo durante 2 s de vídeo 320×240@15 confirma decodificación/render por software. No se
  asume aceleración por hardware y no se midió 1080p ni GPU real.
- **Coste comparado (antes S3 sin media → después S4 con media, mismo runner/Xvfb):**
  `jupiter://newtab` 253,75 → **258,42 MiB PSS** (+4,67 MiB, +1,84 %) / 241,99 privada /
  **48 vs 47 hilos** / carga 0,358 → 0,237 s / `window_ready` 0,220 → 0,141 s (arranque sin
  regresión en esta pasada); `local-*` sin medios ~250,72–253,50 MiB PSS / 47 hilos /
  CPU ~6,9–7,4 % → con playback **272,98–276,04 MiB PSS** (VP8/VP9) y **308,73 MiB**
  (H.264+AAC), 63–66 hilos, CPU **95,19–98,44 %** de 1 núcleo en la ventana de 2 s; página
  de medios `Complete` ~2,8 s (vs ~0,26 s; incluye init/escaneo GStreamer y precarga,
  varió 0,95–3,10 s en pasadas exploratorias). `gpu` 210,36 → 215,44 MiB PSS, 47→48 hilos.
  Regresión: S2b `47/47` ×2, S2c `s2c-mp 22/22`, `shields` 21/21 ×2, `palette 8/8`, `s2c`
  mono 22/22 en reintento (1 check transitorio en la primera pasada); 0 crashes/0 huérfanos.
  S2a `smoke.py` espera el título viejo «Nueva pestaña — Jupiter» y falla igual con el
  binario S3 (pre-existente, no regresión).
- **Conclusión S4/promoción:** primer slice **logrado con salvedades** (playback local real
  medido); **no promocionar** como sustituto de CEF: YouTube 1080p sigue bloqueado por
  MSE/API del motor (no por códecs), WebGL/WebGPU no están habilitados, VA-API está
  desactivado por `servo-media-gstreamer` 0.9.0 y el audio real/DRM quedan pendientes.
  Próximos pasos: habilitar/probar `webgl`/`webgpu`, resolver `MediaSource`/MSE para YouTube,
  audio real en escritorio, decidir sobre VA-API y seguir S2d. Detalle completo, tablas y
  comandos en [`s4/REPORT.md`](s4/REPORT.md) y resumen en
  [`docs/BENCHMARK.md`](../../docs/BENCHMARK.md#servo-090--s4-mediosgpu-linuxxvfb-2026-12-22-experimental).

## Hallazgos S4b y S2d (2026-12-22)

- **Features y build:** `s2/Cargo.toml` usa
  `servo = { version = "=0.9.0", features = ["media-gstreamer", "webgl", "webgpu"] }`
  (`dom_webgl2_enabled`/`dom_webgpu_enabled=true` en `Preferences`); `Cargo.lock` suma
  **31 crates únicos nuevos** (`mozangle` 0.7.1, `servo-webgl`/`servo-webgpu` 0.9.0,
  `wgpu-core/hal/types/naga-*` 30.0.2, `ash`, `spirv`, `khronos-egl`, `gpu-allocator`…).
  Build release `--locked` clang 18: 24:59,84 de dependencias (RSS máx 4 265,5 MiB) +
  16,16 s de raíz tras corregir un error de tipos propio = **~25:16**, **0 warnings**;
  binario **174,30 MiB** (`f2fd3bc3…74dd2`), **+18,60 MiB (+11,95 %)** frente a S4a;
  `target/` **6,93 GiB** (+1,85 GiB). Detalle: [`s4b/REPORT.md`](s4b/REPORT.md) y
  [`s4b/results/build.json`](s4b/results/build.json).
- **WebGL/WebGL2/WebGPU reales (Xvfb `:83`, llvmpipe, `s4b/results/gpu.json`):**
  `getContext('webgl')` y `getContext('webgl2')` devuelven contexto real;
  `RENDERER="Mozilla/Servo"`, `UNMASKED_RENDERER_WEBGL="llvmpipe (LLVM 20.1.2, 256 bits)"`
  (Mesa); clear → `[26,128,230,255]`; triángulo `drawArrays` GLSL ES 1.00/3.00 →
  centro `[255,0,0,255]`, esquina `[26,128,230,255]`, `glError=0` (el PNG
  `s4b/screenshots/gpu.png` contiene los canvas dibujados). WebGPU:
  `navigator.gpu` objeto, `getContext('webgpu')` real, `requestAdapter()` →
  `Intel(R) HD Graphics 520 (SKL GT2)` y `requestDevice()` OK (solo contexto/adaptador/
  dispositivo, sin benchmark ni 1080p). Línea base S4a: `null`/`undefined`. Nota:
  `navigator.gpu` se vio `undefined` en `jupiter://newtab` y objeto en `http://127.0.0.1`.
- **MSE/YouTube:** investigación en `servo-script-bindings-0.9.0/webidls/HTMLMediaElement.webidl`
  (`typedef (MediaStream /*or MediaSource */ or Blob)`) y `servo-script-0.9.0`
  (`queue_dedicated_media_source_failure_steps`, TODO en `htmlmediaelement.rs:1869`):
  **no existe `MediaSource`, `ManagedMediaSource` ni `MediaCapabilities`**, sin feature/
  pref/flag que lo active. YouTube real (`watch?v=YE7VzlLtp-4`) sigue igual:
  `readyState=0`, `src=""`, `error=null`, `play()` pendiente, mensaje «No puedes
  reproducir este video en tu navegador» tras 2 clics reales y 2 intentos `play()`;
  18 mensajes consola, 5 bloqueos Escudos. En cambio el **H.264 progresivo remoto**
  (MDN `flower.mp4`, 960×540, 5,055 s) sí reproduce de verdad (`readyState=4`,
  `currentTime` 0→3,005 s, 9/9 checks), igual que el playback local VP9+Opus/H.264+AAC.
  El fallo de YouTube es MSE/API del motor, no de códecs/red.
- **Audio aislado:** `pulseaudio` no está instalado; sí `pipewire`/`pipewire-pulse`/
  `wireplumber`/`aplay`/`pactl` y sinks GStreamer `pulsesink`/`pipewiresink`/`alsasink`/
  `fakesink`. Sin tocar el sink del escritorio, el runner levanta dbus-daemon + PipeWire +
  pipewire-pulse + WirePlumber en `XDG_RUNTIME_DIR` temporal con un sink nulo
  `s4b-null-sink` (`s4b/scripts/audio/pipewire-null.conf`). Con el shell unmuted y clic
  real (`local-vp9-unmuted-audio`, 12/12 checks) hay un `sink-input` activo
  (`Pausado: no`, 100 %, `Destino: 16=s4b-null-sink RUNNING`, `application.name=servo-s2-shell`):
  GStreamer conecta y envía audio al sink nulo aislado; **no se verificó sonido audible en
  altavoces**. Sin servidor, `pulsesink` da `Failed to connect: Conexión rechazada`; ALSA
  `type null` aislado deja colgado el playback y se descartó.
- **S2d — historial propio por pestaña:** pila `Vec<String>` + índice por pestaña en
  `Tab`, actualizada en `notify_url_changed` (SPA/hash con página `Complete`) y
  `notify_load_status_changed(Complete)` (URL final, sin duplicar redirecciones); atrás/
  adelante con `WebView::load(url)` y fallback a `go_back`/`go_forward` si la pila está
  vacía; sync de índice con `notify_history_changed` solo si coincide exactamente; pila
  conservada al dormir (`history_restore=own_stack`) y persistida en sidecar
  `<data_dir>/session-history.txt` para `--restore-session`. Pruebas en Xvfb aislado:
  `history-s2d` **14/14** (A→B→C, atrás/adelante antes y después de dormir/despertar con
  `--sleep-after-secs 2`, Ctrl+Q, `--restore-session` con pila e índice restaurados) y
  `history-redirect` **2/2** (302 sin entrada duplicada). Limitación: `jupiter://`/`data:`
  fuera del sidecar de sesión (como `session.txt`), cargas abortadas no se añaden.
- **Recursos S4b vs S4a (mismo runner/Xvfb, 9+6 escenarios, 0 crashes/0 huérfanos):**
  control `jupiter://newtab` 257,41→**275,54 MiB PSS** (+18,13 MiB, +7,04 %), 48→49 hilos,
  `window_ready` 0,181→0,177 s; `gpu` 221,88→**282,89 MiB** (+61,01), 48→53 hilos;
  `local-vp9-opus` 271,37→277,99 MiB (+6,62), CPU 98,30→98,45 %; audio 265,27→273,64 MiB
  (+8,37); `remote-progressive` 340,92→349,66 MiB (+8,74); YouTube carga
  602,60→649,86 MiB (+47,26, 77→81 hilos) y tras clics 606,57→664,12 MiB (+57,55,
  75→79 hilos). Regresión: S2b 47/47, S2c-mp 22/22, shields 21/21, palette 8/8 y S2c
  mono 22/22 en tercer intento (transitorio pre-existente «3 pestañas despiertas al
  inicio» por la carrera F10/~2 s vs `tab_sleep`/~2,13 s, reproducida con S4a y S4b).
- **Conclusión S4b/S2d:** slice logrado y medido; **no promocionar** a `master`: MSE/
  YouTube sigue bloqueado estructuralmente en Servo 0.9.0, WebGL en Xvfb es software y
  WebGPU sin benchmark/1080p, audio solo contra sink nulo aislado, VA-API eliminado por
  `servo-media-gstreamer` 0.9.0 y DRM fuera de alcance. Detalle completo, comandos y
  capturas en [`s4b/REPORT.md`](s4b/REPORT.md) y
  [`docs/BENCHMARK.md`](../../docs/BENCHMARK.md#servo-090--s4b-y-s2d-webglwebgpu-audio-aislado-e-historial-propio-linuxxvfb-2026-12-22-experimental).

## Hallazgos build limpio (2026-12-20)

- **Build limpio normal de S0: viable y medido desde `target/` vacío** con el toolchain C++
  del sistema (`CC=clang`/`CXX=clang++` 18.1.3, `LIBCLANG_PATH=/usr/lib/llvm-18/lib`,
  `CARGO_BUILD_JOBS=2`, `cargo build --release --locked` directo, sin shim de fontconfig ni
  `CPATH` de libz-sys ni `RUST_FONTCONFIG_DLOPEN`): **25:13.36** de pared, `target/` 2,93 GiB,
  binario `servo-s0-shell` de **159 773 272 bytes (152,37 MiB)** sha256 `bd649d5e…077757`,
  smoke `local` en Xvfb aislado OK (código 0, 0 huérfanos, `input=hola`/`clicks=1`/`scroll=760`,
  1 proceso/47 hilos). Único ajuste: `PKG_CONFIG=/usr/bin/pkg-config`, porque el wrapper de
  `pkg-config` de mamba en `PATH` no busca `/usr/lib/x86_64-linux-gnu/pkgconfig` y
  `yeslogic-fontconfig-sys` no encuentra `fontconfig.pc`; no es un shim.
- **`MOZJS_FROM_SOURCE=1` con clang 18.1.3: bloqueado por versión.** SpiderMonkey 153 exige
  clang/llvm ≥ 19.0; con clang 18.1.3 falla en 4,18 s (`rc=101`) con
  `ERROR: Only clang/llvm 19.0 or newer is supported (found version 18.1.3).` y el panic de
  `mozjs_sys/build.rs:289`; no se compiló SpiderMonkey. En aquel intento el candidato
  `clang-19` / `llvm-19-dev` / `libclang-19-dev` 19.1.1 estaba en apt sin instalar (`sudo`
  pedía contraseña); se instaló después y el bloqueo se resolvió en el punto siguiente. El
  build normal con `mozjs_sys` precompilado sigue usando el archivo estático oficial
  (19 042 151 bytes).
- **Clang-19 instalado → build limpio completo con `MOZJS_FROM_SOURCE=1`: ÉXITO.** Con
  `clang-19`/`clang++-19` 19.1.1, `LIBCLANG_PATH=/usr/lib/llvm-19/lib`,
  `PKG_CONFIG=/usr/bin/pkg-config`, `CARGO_BUILD_JOBS=2` y `target-mozjs-src/` vacío:
  **46:42.07** de pared, `target-mozjs-src/` 4,24 GiB, binario **158 760 032 bytes
  (151,41 MiB)** sha256 `72ca92e6…4623b86`. SpiderMonkey compilado desde fuente de verdad
  (`libjs_static.a` ~488 MiB, sin tarball precompilado). Smoke `all` en Xvfb aislado: local,
  HTTP y self-test OK (código 0, 0 huérfanos; local 238,13 MiB PSS / 219,10 privada, HTTP
  239,71 / 219,43, 1 proceso). `build-clean.sh` acepta `CLEAN_CC`/`CLEAN_CXX`/
  `CLEAN_LIBCLANG_PATH` (por defecto clang 18).
- Scripts y evidencia: [`clean-build/scripts/build-clean.sh`](clean-build/scripts/build-clean.sh)
  (cargo bajo `env -i`), [`clean-build/scripts/smoke.py`](clean-build/scripts/smoke.py) (reutiliza
  `s0/scripts/smoke.py` sin tocarlo), [`clean-build/results/build.json`](clean-build/results/build.json),
  [`clean-build/results/build-mozjs-src-clang19.json`](clean-build/results/build-mozjs-src-clang19.json),
  [`clean-build/results/mozjs-src/`](clean-build/results/mozjs-src/) y
  [`clean-build/REPORT.md`](clean-build/REPORT.md).

## S5 — Evaluación y puerta de promoción (2026-12-22)

Informe completo: [`s5/REPORT.md`](s5/REPORT.md).

**Veredicto: el laboratorio se queda en `experiments/servo-shell`; no se promociona a
`master` ni se ofrece como navegador principal o “modo ligero” público con el estado S4b.**

- **A favor**: `jupiter-core` reutilizado de verdad en 11 páginas/rutas `jupiter://`,
  config/sesión/historial/marcadores/ajustes; memoria y procesos muy por debajo de CEF en
  shell mínimo (S2b newtab 1 proc/257,02 MiB PSS vs CEF 6/448,8 MiB PSS; S2c Memory Saver mp
  3 pestañas 270,32→248,20 MiB PSS, −2 procs), WebGL1/2 reales con llvmpipe, WebGPU
  adapter/device, playback local GStreamer VP9/VP8/H.264+AAC y H.264 progresivo remoto,
  Escudos con bloqueo de red real, historial propio que sobrevive a dormir/restaurar.
- **Bloqueos estructurales**: `MediaSource`/MSE y `MediaCapabilities` no existen en Servo
  0.9.0 → **YouTube 1080p/4K no reproduce** (el fallo es del motor, no de códecs/red);
  faltan `IntersectionObserver`, `indexedDB`, `ResizeObserver`, `fetchStart` (GitHub, Docs,
  Reddit, Mastodon, AliExpress parciales/fallo); `servo-media-gstreamer 0.9.0` elimina
  plugins VA-API en Linux; WebGPU solo adapter/device y WebGL por software; audio solo
  verificado contra sink nulo (sin altavoces reales); **sin API de descargas nativas**; sin
  chrome/popups persistentes; DRM/Widevine fuera de alcance; +18,6 MiB binario y +18–61 MiB
  PSS tras WebGL/WebGPU; API de embedding joven/cambiante y política upstream “No AI”.
- **Puerta**: no cumple “≥30 % menos recursos **con paridad funcional** + sin empeorar
  CPU/1080p + matriz de webs/formularios/login”. Los ahorros medidos son de un shell mínimo
  sin paridad 1:1; el playback local consume 95–98 % de un núcleo por software y YouTube no
  arranca.
- **Qué hacer**: congelar S4b como referencia reproducible; revisar releases mensuales de
  Servo y reabrir solo si aparecen MSE/APIs/medios/VA-API; en `master` seguir con CEF y
  `jupiter-core` (instalador Windows/ISCC + firma/release, H.264/AAC, presets de tema ya
  hechos, i18n/CI). WebView2 sigue igual: PoC Windows no promocionada.

## Hitos

- [x] **S0 — Entorno y shell mínimo (Linux)** — *2026-12-19, completado con salvedades*
  - Compilar Servo 0.9.x embebido y documentar build/versión: hecho con `servo = "=0.9.0"` y
    el archivo estático precompilado oficial de `mozjs_sys` (SpiderMonkey desde fuente
    bloqueado con clang 18 < 19; superado después con clang-19 en `clean-build/REPORT.md`).
  - Abrir ventana con página local y HTTP (`127.0.0.1`), título/scroll/entrada básica: hecho
    y verificado con `xdotool` real en Xvfb aislado y con `--self-test` de la API.
  - Medir tiempo de build (intentos reales en `s0/REPORT.md`; build limpio posterior en
    `clean-build/REPORT.md`), tamaño binario, arranque, procesos, PSS/privada y CPU en
    reposo: hecho en `s0/REPORT.md` y `docs/BENCHMARK.md`.
  - Salida: `s0/Cargo.toml`, `s0/Cargo.lock`, `s0/src/main.rs`, `s0/pages/s0-fixture.html`,
    `s0/scripts/{check-env,build}.sh`, `s0/scripts/{measure,smoke}.py`, `s0/results/*.json`
    y `s0/REPORT.md`.
- [x] **S1 — Navegación** — *2026-12-19/20, completado con salvedades*
  - Varias pestañas/WebViews vivas (3 verificadas en smoke y medición), crear/cerrar/cambiar,
    atrás/adelante/recargar, barra de dirección mínima Ctrl+L (overlay `data:` con `<input>`
    real y puente Enter/Escape por `document.title`), teclado/scroll/foco, `file://`, HTTP
    `127.0.0.1` y páginas internas `data:`: hecho y verificado con `xdotool` real en Xvfb
    aislado (`s1/scripts/smoke.py`, 6 escenarios OK, 31 checks por nav, código 0, 0 huérfanos,
    también con `--multiprocess`).
  - Medido 1 vs 3 pestañas (mono y `--multiprocess`): 1 pestaña 236,78 MiB PSS / 47 hilos /
    1 proceso; 3 pestañas 243,63 MiB PSS / 49 hilos / 1 proceso; mp 1p 241,93 MiB/2 procs y
    3p 261,02 MiB/4 procs. Detalle en `s1/REPORT.md`, `s1/results/*.json` y
    `docs/BENCHMARK.md`.
  - Salida: `s1/Cargo.toml`, `s1/Cargo.lock`, `s1/src/main.rs`, `s1/pages/s1-page-{a,b}.html`,
    `s1/scripts/{build.sh,measure.py,smoke.py}`, `s1/results/*.json` y `s1/REPORT.md`.
- [x] **Validación de build limpio C++ (Linux)** — *2026-12-20*
  - Sin workarounds de fontconfig/libz-sys: build limpio real desde target vacío 25:13.36,
    2,93 GiB de `target/`, binario 152,37 MiB, smoke local OK sin huérfanos. Único ajuste:
    `PKG_CONFIG=/usr/bin/pkg-config` (wrapper de mamba no ve los `.pc` del sistema).
  - `MOZJS_FROM_SOURCE=1` con clang 18.1.3 falló en 4,18 s porque SpiderMonkey 153 exige
    clang ≥ 19; instalado `clang-19`/`libclang-19-dev`/`llvm-19-dev`, el build limpio con
    `MOZJS_FROM_SOURCE=1` y clang 19.1.1 completó en **46:42.07** (target 4,24 GiB, binario
    151,41 MiB) y pasó smoke local/http/self-test (3/3 OK, 0 huérfanos).
  - Salida: `clean-build/scripts/{build-clean.sh,smoke.py}`, `clean-build/results/*.json`,
    `clean-build/results/mozjs-src/*.json` y `clean-build/REPORT.md`.
- [ ] **S2 — Núcleo Rust compartido** — *S2a, S2b y S2c hechos (2026-12-20/21/22); quedan
      `EngineBackend`, chrome persistente/popups/animación y descargas nativas sin API en
      Servo 0.9.0*
  - [x] **S2a — Primer slice real (`s2/`, `servo-s2-shell`)**: dependencia path
    `jupiter-core`; `config::load/save`, `Session`/`read_session`/`write_session` y
    validación reutilizados; esquema `jupiter://` con `ProtocolRegistry`/`ProtocolHandler`
    (`newtab` + `settings` GET por formulario que guarda y recarga); sesión `session.txt`
    con `--restore-session`; smoke Xvfb aislado 27/27 checks en mono y `--multiprocess`;
    build limpio 24:39,32 y medición 1 pestaña newtab. Detalle en [`s2/REPORT.md`](s2/REPORT.md).
  - [x] **S2b — Núcleo ampliado en el shell (`s2/`)**: `newtab`/`settings`/`history`/
    `bookmarks`/`downloads`/`games`/`palette` (y extras `shields`/`passwords`/`profiles`/
    `updates`) con render de `jupiter-core` y marca `RUST · SERVO`; config/history/bookmarks/
    sesión persistentes con core; shim `jupiter.invalid` → `jupiter://`; Ctrl+D/H/K/Shift+O/
    coma; smoke Xvfb `s2b` y `s2b-mp`; medición newtab con core. Pendiente para S2c:
    bloqueo real de Escudos, descargas nativas, importación nativa, `page_state`/Memory
    Saver, chrome persistente, popups y animación/timers.
  - [x] **S2c — Memory Saver (`page_state`) y Escudos reales (`s2/`)**: captura/restauración
    de formulario+scroll al dormir/despertar pestañas (`--sleep-after-secs`/`--no-sleep`,
    `snapshot_script`/`sanitize_snapshot`/`restore_script`), sesión con pestañas dormidas,
    bloqueo de red real vía `WebViewDelegate::load_web_resource` + `Shields::should_block`
    + `intercept(...).cancel()`, contadores/allowlist en `jupiter://shields`, inyección
    cosmética/cookies/YouTube al `HeadParsed`, acciones de paleta `activate`/`newtab` por
    consola; descargas nativas bloqueadas por API de Servo 0.9.0 (documentado); smoke
    Xvfb 128/128 checks (mono/mp) y mediciones 3 vs 2 dormidas. Detalle en
    [`s2/REPORT-S2C.md`](s2/REPORT-S2C.md).
  - [x] **S2d — Historial propio por pestaña (primer slice, `s2/`)**: pila
    `Vec<String>` + índice por pestaña (actualizada en `notify_url_changed`/`Complete`),
    atrás/adelante con `WebView::load(url)`, supervivencia a dormir/despertar
    (`history_restore=own_stack`) y a `--restore-session` mediante sidecar
    `session-history.txt`; `history-s2d` 14/14 y `history-redirect` 2/2 en Xvfb aislado
    (`s4b/REPORT.md`). Quedan `EngineBackend`, chrome persistente/popups/animación y
    descargas nativas sin API de Servo 0.9.0.
  - [ ] Interfaz de motor (`EngineBackend`) fuera de CEF y backend Servo.
- [x] **S3 — Matriz de compatibilidad** — *2026-12-22, completado con fallos reales
      documentados; hito experimental, sin prometer paridad*
  - 15 escenarios en Xvfb aislado (`s3/scripts/matrix.py`, servidor fixture local y
    `measure.py` adaptado): control `jupiter://newtab`, `local-heavy` (mono y
    `--multiprocess`), login local real con `xdotool` (POST+303+cookie HttpOnly), Wikipedia
    ES, GitHub, Hacker News, Google Docs (solo login), YouTube Big Buck Bunny, MercadoLibre,
    AliExpress, Reddit, Mastodon, OpenStreetMap y Excalidraw.
  - Resultados: OK en local/control/Wikipedia/HN/MercadoLibre/OSM; parcial en GitHub
    (timeout 30 s sin `Complete`, hero en blanco), Google Docs (login), YouTube (página
    carga, `<video>` readyState 0 sin medios), Reddit, AliExpress y Excalidraw; fallo en
    Mastodon (pantalla de error por `indexedDB`/`IntersectionObserver`). 0 crashes/0
    huérfanos; causa dominante: APIs web ausentes en Servo 0.9.0 y falta de backend de
    medios. Detalle y capturas en [`s3/REPORT.md`](s3/REPORT.md) y
    `s3/results/*.json`/`s3/screenshots/*.png`.
- [x] **S4 — Medios/GPU** — *2026-12-22, primer slice real medido con salvedades*
  - Activada `media-gstreamer` en `s2/Cargo.toml` (39 crates nuevos en `Cargo.lock`);
    build release `--locked` clang 18: 17:32.36, 0 warnings, binario 155,69 MiB
    (+1,03 MiB), `target/` 5,08 GiB. GStreamer del sistema 1.24.2.
  - Playback local real en Xvfb aislado con clips deterministas (VP9+Opus, VP8+Vorbis,
    H.264 Constrained Baseline+AAC): `readyState=4`, 320×240, `duration≈4,01–4,03 s`,
    `currentTime` avanzando, `paused=false`, `error=null`; clic real `xdotool` desde pausa OK
    (muted y unmuted). Audio: se usa `fake-audio-sink` en Xvfb sin error fatal, sin audio
    audible verificable. Detalle en [`s4/REPORT.md`](s4/REPORT.md), `s4/results/*.json`,
    `s4/screenshots/*.png`.
  - YouTube real sigue sin reproducir: `<video>` `readyState=0`, sin `src`, `error=null`,
    mensaje «No puedes reproducir este video en tu navegador»; `MediaSource`/
    `MediaCapabilities` `undefined` (causa MSE/API, no códecs); 11 errores consola y 5
    bloqueos de Escudos. WebGL/WebGL2/WebGPU: `null`/`undefined` en este build (features no
    activadas; llvmpipe en Xvfb); `servo-media-gstreamer` 0.9.0 elimina plugins VA-API en
    Linux; sin aceleración por hardware. Recursos: +~4,7 MiB PSS en reposo, +19–58 MiB PSS /
    95–98 % de 1 núcleo al reproducir 320×240@15 en software; S2b/S2c sin regresiones.
  - Pendiente para completar S4/medios: `MediaSource`/MSE para YouTube 1080p, habilitar y
    probar `webgl`/`webgpu`, audio real con Pulse/PipeWire/ALSA, VA-API/GPU hardware,
    1080p/AV1, Windows/Media Foundation y DRM/Widevine (probablemente fuera de alcance).
    **No promocionar** el shell a `master` como sustituto de CEF todavía.
- [x] **S4b — WebGL/WebGPU reales, audio aislado y MSE investigado** — *2026-12-22,
  logrado con salvedades; no promocionar*
  - `servo` con features `media-gstreamer`, `webgl` y `webgpu` (+31 crates únicos,
    `mozangle`, `wgpu-*` 30) y prefs `dom_webgl2_enabled`/`dom_webgpu_enabled`: build
    `--locked` ~25:16 con 0 warnings, binario 174,30 MiB (+18,60 MiB, +11,95 %),
    `target/` 6,93 GiB (+1,85 GiB).
  - WebGL1/WebGL2 reales en Xvfb/llvmpipe (renderer `Mozilla/Servo` /
    `UNMASKED_RENDERER_WEBGL=Mesa llvmpipe (LLVM 20.1.2, 256 bits)`, clear+triángulo
    +`readPixels` con centro rojo/esquina azul y `glError=0`) y WebGPU con
    `navigator.gpu`/`getContext('webgpu')` reales, adaptador Intel HD 520 y `requestDevice` OK.
  - MSE sigue ausente en el código/WebIDL de Servo 0.9.0 (sin feature/pref); YouTube
    Big Buck Bunny sigue sin `src` y con «No puedes reproducir este video en tu navegador»
    (`play()` pendiente); H.264 progresivo remoto (MDN `flower.mp4`) y playback local
    VP9/VP8/H.264 OK, delimitando el fallo a MSE/API.
  - Audio: pila aislada dbus+PipeWire+pipewire-pulse+WirePlumber con sink nulo
    `s4b-null-sink` (sin tocar el audio del escritorio); el shell unmuted con clic real
    envía un `sink-input` activo 100 % RUNNING al sink nulo; sin verificación audible real.
  - Recursos vs S4a: control +18,13 MiB PSS/+1 hilo, `gpu` +61,01 MiB/+5 hilos,
    medios +6,6–8,7 MiB, YouTube +47–58 MiB/+4 hilos. Regresión S2b 47/47, S2c-mp 22/22,
    shields 21/21, palette 8/8, S2c mono 22/22 en tercer intento (transitorio
    pre-existente). Detalle en [`s4b/REPORT.md`](s4b/REPORT.md), `s4b/results/*.json`,
    `s4b/screenshots/*.png` y `docs/BENCHMARK.md`.

## Diseño previsto

- **No** reescribir la UI nativa de `master` todavía: primero aislar lógica y medir.
- Shell del lab: ventana mínima (winit + egui/Slint/GTK o shell de Servo) y más adelante
  evaluar tema oscuro/tarjetas; el spike `experiments/egui-shell` dejó claro que OSR software
  con CEF es caro, pero aquí no habría CEF.
- Núcleo compartido en Rust; datos de usuario en `<data_dir>` (`config.txt`, `history.txt`,
  `bookmarks.txt`, `lists-v2.txt`/`shields`) con los mismos formatos documentados.
- Medición y pruebas con el protocolo de `docs/PLAN-RAMAS.md` §6 (Xvfb aislado para UI).

## Riesgos / límites

- Compatibilidad web real (Blink/V8 es el estándar de facto), DRM/Widevine, códecs,
  YouTube, DevTools/CDP limitado, accesibilidad/IME, sandbox multiproceso.
- Extensiones Chrome siguen siendo imposibles (igual que en CEF 158).
- Cambios de API mensuales de Servo → fijar versión y mantener el backend aislado.
- **Actualización 2026-12-19/20:** se instalaron con `apt` `clang` 18, `libclang-dev`,
  `llvm-dev`, `cmake`, `ninja` y cabeceras `-dev` (fontconfig/freetype/X11/XCB/GL/EGL/XKB/
  Wayland/SQLite/zlib). **Actualización 2026-12-20:** con ello el build limpio de S0 ya no
  necesita shim de fontconfig ni `CPATH` de libz-sys; solo hay que usar
  `PKG_CONFIG=/usr/bin/pkg-config` (el `pkg-config` de mamba no ve el `.pc` del sistema).
  `MOZJS_FROM_SOURCE=1` exige `clang` ≥ 19: ya está instalado `clang-19` 19.1.1 junto a
  `libclang-19-dev`/`llvm-19-dev`, y el build limpio con SpiderMonkey desde fuente está
  validado (46:42.07); el `clang` por defecto sigue siendo 18.1.3, así que hay que pasar
  `CLEAN_CC=clang-19 CLEAN_CXX=clang++-19 CLEAN_LIBCLANG_PATH=/usr/lib/llvm-19/lib` (el
  binario normal con `mozjs_sys` precompilado sigue funcionando con clang 18). En S1 y
  clean-build, `CARGO_TARGET_DIR` debe ser una ruta canónica (sin `..`) para no invalidar la
  caché.
- No se compila/probará en Windows hasta que Linux S0–S3 estén estables.

## Bitácora

- **2026-12-19**: rama creada desde `docs/plan-ramas-servo`; plan y línea base definidos.
  Próximo paso: S0 (entorno Servo 0.9.x + shell mínimo + primera medición).
- **2026-12-19/20 — S0 ejecutado:** `servo = "=0.9.0"` fijado; shell winit+Servo mínimo en
  `s0/` con página local/HTTP, título, teclado/IME/ratón/rueda, `--multiprocess`,
  `--self-test` y scripts reproducibles. Build release viable con gcc 13/cmake/make y
  workarounds locales (mozjs precompilado, shim fontconfig, `CPATH` libz-sys); binario
  152,5 MiB. Medido en Xvfb aislado: 1 proceso / ~236 MiB PSS / ~216 MiB privada / 3–5 % CPU
  en reposo (2 procesos / ~242 MiB PSS con multiproceso), arranque ~0,19 s; entrada real,
  clic y scroll verificados; salida limpia sin procesos huérfanos. S0 marcado `[x]` con
  salvedades (sin compilar SpiderMonkey desde fuente ni build limpio único; siguientes pasos
  concretos en `s0/REPORT.md` §6). Siguiente hito: **S1 — Navegación**.
- **2026-12-19/20 — S1 ejecutado:** shell `s1/` con 1–3 `WebView` por pestaña compartiendo
  rendering context (`show`/`hide`/`set_focused`), `load`/`reload`/`go_back`/`go_forward` e
  historial, barra de dirección Ctrl+L (overlay interno `data:` + `<input>`; Enter/Escape vía
  `document.title`), atajos Ctrl+T/W/Tab/1-9/R/Q y Alt+Izq/Der, páginas internas `data:`,
  `window.open` encolado y cierre limpio rompiendo ciclos en `exiting`. Smoke real en Xvfb
  con `xdotool`: 6 escenarios OK, 3 pestañas vivas simultáneas (HTTP + `data:` + `file://`),
  atrás/adelante/recarga/cancelación, foco/teclado/rueda y salida 0 sin huérfanos (también
  `--multiprocess`). Medición: 1 pestaña 236,78 MiB PSS / 47 hilos / 1 proceso; 3 pestañas
  243,63 MiB PSS / 49 hilos / 1 proceso (+6,85 MiB); multiproceso 1p 241,93 MiB / 2 procs y
  3p 261,02 MiB / 4 procs (un contenido por pestaña). Build 152,52 MiB; incidencia de
  `CARGO_TARGET_DIR` con `..` documentada y corregida canonicalizando la ruta. S1 marcado
  `[x]` con salvedades (sin chrome persistente/pestañas clicables, `request_create_new` sin
  fixture en smoke, sin `ProtocolHandler` `jupiter:`, sin animación/timers). Siguiente hito:
  **S2 — Núcleo Rust compartido** (`EngineBackend`, config/sesión/historial/marcadores/
  Escudos/páginas internas).
- **2026-12-19/20 — toolchain C++ instalado:** `apt` instaló `clang` 18, `libclang-dev`,
  `llvm-dev` y cabeceras `-dev`; ya no deberían hacer falta los workarounds de fontconfig/zlib
  ni el `mozjs_sys` precompilado. Pendiente: build limpio único de S0/S1 y
  `MOZJS_FROM_SOURCE=1` en una rama/copia de laboratorio (no invalidar las mediciones S0/S1
  ya registradas).
- **2026-12-20 — build limpio validado:** en la rama
  `experiments/servo-clean-build-gabriel-linux`, `clean-build/` compiló S0 desde `target/`
  vacío con `env -i`, clang/clang++ 18.1.3 y `PKG_CONFIG=/usr/bin/pkg-config` (el wrapper de
  pkg-config de mamba no ve `/usr/lib/x86_64-linux-gnu/pkgconfig`): **25:13.36** pared,
  `target/` 2,93 GiB, binario 159 773 272 bytes (152,37 MiB), smoke local OK (código 0, 0
  huérfanos). `MOZJS_FROM_SOURCE=1` falló en 4,18 s por exigir SpiderMonkey 153 clang ≥ 19
  (`found version 18.1.3`); `clang-19`/`libclang-19-dev`/`llvm-19-dev` disponibles en apt
  pero no instalados por falta de `sudo`. Detalle en
  [`clean-build/REPORT.md`](clean-build/REPORT.md). Siguiente: S2 (`EngineBackend`/núcleo
  compartido) o reintentar SpiderMonkey desde fuente tras instalar clang 19.
- **2026-12-20 — `MOZJS_FROM_SOURCE=1` validado con clang 19:** instalados `clang-19`,
  `clang++-19` (19.1.1), `libclang-19-dev` y `llvm-19-dev`; `build-clean.sh` acepta
  `CLEAN_CC`/`CLEAN_CXX`/`CLEAN_LIBCLANG_PATH` y se compiló S0 desde `target-mozjs-src/`
  vacío con `MOZJS_FROM_SOURCE=1`, `PKG_CONFIG=/usr/bin/pkg-config` y `CLEAN_JOBS=2`:
  **46:42.07** pared, target 4,24 GiB, binario 158 760 032 bytes (151,41 MiB) sha256
  `72ca92e6…4623b86`, SpiderMonkey 153 compilado desde fuente (`libjs_static.a` ~488 MiB) y
  smoke `all` en Xvfb OK (local/http/self-test, código 0, 0 huérfanos). Se mantiene el build
  normal con mozjs precompilado (25:13.36 con clang 18) y los workarounds históricos de
  fontconfig/libz-sys quedan innecesarios; único ajuste real: `PKG_CONFIG=/usr/bin/pkg-config`.
  Detalle en [`clean-build/REPORT.md`](clean-build/REPORT.md) y
  [`clean-build/results/build-mozjs-src-clang19.json`](clean-build/results/build-mozjs-src-clang19.json).
  Siguiente hito: **S2 — Núcleo Rust compartido**.
- **2026-12-20 — S2a ejecutado:** nuevo `s2/` (`servo-s2-shell`) con dependencia path
  `crates/jupiter-core`; `config::load()` al arrancar, `config::save()` desde el formulario
  GET de `jupiter://settings`, `normalize_*`/`search_url` y sesión
  `Session`/`read_session`/`write_session` reutilizados sin copiar lógica (helper
  `normalize_search_engine` añadido a `jupiter-core` con test). Esquema `jupiter://`
  registrado con `ProtocolRegistry`/`ProtocolHandler` (`ProtocolHandler::load` +
  `Response`/`ResponseBody::Done`): `jupiter://newtab` (buscador con `search_url()`,
  acento/tema del config) y `jupiter://settings` (radios + Guardar, GET con listener JS
  porque el submit nativo a esquema propio no disparó el handler en Servo 0.9.0). Sesión
  `session.txt` solo con http(s)/file (excluye `jupiter://`/`data:`) y `--restore-session`
  con remapeo de activa; `<url>` posicional se mantiene. Build limpio normal con target
  propio (clang 18, `env -i`, `PKG_CONFIG=/usr/bin/pkg-config`, jobs=2): **24:39,32**,
  target 3151,5 MiB, binario **152,51 MiB** sha256 `6d21157e…c1d8c613`, 0 warnings.
  Smoke Xvfb aislado con `xdotool` (HOME/XDG bajo `/tmp/opencode/s2-home`, marcador
  `JUPITER_S2_TEST=1`): `s2a` y `s2a-mp` **27/27 checks** cada uno, config/settings/
  persistencia/3 pestañas/`session.txt`/`--restore-session` OK, salida 0 y 0 huérfanos;
  medición 1 pestaña newtab 1 proc/47 hilos/241,02 MiB PSS/227,59 privada/0,0 % CPU/
  0,165–0,171 s (mp 2 procs/54 hilos/244,99 MiB PSS). S2 sigue `[ ]`: **S2a hecho; falta
  S2b** (`page_theme` compartido, history/bookmarks/shields/palette/juegos,
  `page_state`/Memory Saver, chrome, popups/cierre, animación). Detalle en
  [`s2/REPORT.md`](s2/REPORT.md), `s2/results/*.json` y `docs/BENCHMARK.md`.
- **2026-12-21 — S2b ejecutado:** `s2/` sustituye sus plantillas HTML por los módulos de
  `jupiter-core` (`newtab`, `settings`, `history`, `bookmarks`, `downloads`, `games`,
  `palette` y extras `shields`/`passwords`/`profiles`/`updates`), con `page_theme` y marca
  `RUST · SERVO`; registra historial real, `Ctrl+D` con `bookmarks::toggle`, config con
  `apply_query_to`+`config::save`, paleta con `TabItem` reales y sesión/restore S2a. El shim
  JS común traduce `https://jupiter.invalid/...` a `jupiter://...` y el smoke real en Xvfb
  aislado con `xdotool` (`s2b` y `s2b-mp`) verifica clics con scroll, persistencia y 0
  huérfanos: **34:37,37** de build, binario 154,33 MiB/0 warnings; `s2b` y `s2b-mp` **47/47** checks cada uno, salida 0 y 0 huérfanos; `jupiter://newtab` 257,02 MiB PSS/47 hilos (mp 261,40 MiB/54 hilos); +~16 MiB PSS frente a S2a. Detalle en
  [`s2/REPORT-S2B.md`](s2/REPORT-S2B.md), `s2/results-s2b/*.json` y `docs/BENCHMARK.md`.
  Siguiente: **S2c** (bloqueo real de Escudos/descargas nativas/`page_state`/chrome
  persistente) y **S3** (matriz de compatibilidad).
- **2026-12-21/22 — S2c ejecutado:** `s2/` añade Memory Saver real con `page_state`
  (snapshot/dormir/soltar `WebView`/recrear/restore+scroll, opciones
  `--sleep-after-secs`/`--no-sleep` y config de core), Escudos reales con
  `load_web_resource` + `Shields::should_block` + `intercept(...).cancel()` (3 bloqueos
  reales sin hits en servidor local, contadores en `jupiter://shields`, allowlist on/off),
  inyección `HeadParsed` de cosméticos/cookies/`YT_ADBLOCK_SCRIPT`, y acciones de paleta
  `activate`/`newtab`; descargas nativas quedan bloqueadas por falta de API en Servo 0.9.0.
  Build `--locked` 0 warnings, binario 154,66 MiB/`4f670602…ca44`; smoke Xvfb aislado
  (`smoke_s2c.py`, marcador `JUPITER_S2C_TEST=1`): `s2c`/`s2c-mp` 22/22, `shields`/
  `shields-mp` 21/21, `palette` 8/8, `measure-sleep` 16/16 y `measure-sleep-mp` 18/18
  (128/128, 0 huérfanos, 0 crashes); 3 vs 2 dormidas: mono PSS 251,42→249,84 MiB (−2
  hilos), mp 4→2 procs/84→54 hilos/270,32→248,20 MiB PSS (−22,12 MiB, −8,18 %). S2 sigue
  `[ ]` por `EngineBackend`, chrome persistente, descargas sin API y S3. Detalle en
  [`s2/REPORT-S2C.md`](s2/REPORT-S2C.md), `s2/results-s2c/*.json` y `docs/BENCHMARK.md`.

- **2026-12-22 — S3 ejecutado:** `s3/` añade la matriz reproducible de webs reales en
  Servo 0.9.0 con el shell S2 sin cambios (`scripts/matrix.py`, `fixture_server.py`,
  `measure.py` adaptado, páginas fixture, resultados JSON y 15 capturas en Xvfb aislado con
  marcador `JUPITER_S3_TEST=1` y limpieza por grupo/marcador). 15 escenarios: OK en
  control/local/logins/Wikipedia/HN/MercadoLibre/OSM; parcial en GitHub (timeout 30 s sin
  `Complete`, hero en blanco), Google Docs (solo login), YouTube (página carga pero
  `<video>` readyState 0, sin reproducción por build sin `media-gstreamer`), Reddit (JS
  challenge + errores), AliExpress (132 errores Performance API) y Excalidraw (UI carga,
  IndexedDB ausente); fallo en Mastodon (pantalla de error de compatibilidad). 0 crashes,
  0 huérfanos, 15/15 salidas 0. Login local con `xdotool` real: POST correcto, 303+Set-Cookie
  HttpOnly, `/welcome` autorizado y sonda post-login. Detalle en
  [`s3/REPORT.md`](s3/REPORT.md), y resumen en `docs/BENCHMARK.md`. Siguiente hito:
  **S4 — Medios/GPU** (GStreamer/FFmpeg/VA-API, YouTube real, WebGL/WebGPU) y después S2d
  (chrome/popups/animación/`EngineBackend`).
- **2026-12-22 — S4 ejecutado (primer slice de medios/GPU):** `s2/` compila con
  `servo = { version = "=0.9.0", features = ["media-gstreamer"] }` (39 crates nuevos,
  GStreamer del sistema 1.24.2) en 17:32.36 con 0 warnings; binario 155,69 MiB (+1,03 MiB).
  En Xvfb aislado (`s4/scripts/run_s4.py`, `JUPITER_S4_TEST=1`, display :84): playback local
  real VP9+Opus, VP8+Vorbis y H.264+AAC (`readyState=4`, 320×240, `currentTime` avanzando,
  clic real `xdotool` OK en muted/unmuted), con audio en `fake-audio-sink` sin salida audible
  y aviso `[ALSOFT]`; YouTube Big Buck Bunny sigue mostrando «No puedes reproducir este video
  en tu navegador» (`<video>` readyState 0, sin src, error null; `MediaSource`/
  `MediaCapabilities` undefined; 11 errores consola; 5 bloqueos Escudos), pese a que los
  códecs funcionan localmente; WebGL/WebGL2/WebGPU no disponibles en este build y VA-API
  eliminado explícitamente por `servo-media-gstreamer` 0.9.0. Recursos: reposo +4,7 MiB PSS
  y +1 hilo; playback local +19–58 MiB PSS, 63–66 hilos, 95–98 % de 1 núcleo (llvmpipe);
  YouTube 614–621 MiB PSS / 76–78 hilos (vs 570–576 / 52–53). S2b 47/47 ×2 y S2c OK sin
  regresiones; 0 crashes/0 huérfanos. Conclusión: primer slice logrado con salvedades; **no
  promocionar** a `master` como sustituto de CEF. Detalle en
  [`s4/REPORT.md`](s4/REPORT.md) y `docs/BENCHMARK.md`.
- **2026-12-22 — S4b + S2d (primer slice) ejecutados:** `s2/` activa `webgl` y `webgpu`
  (prefs `dom_webgl2_enabled`/`dom_webgpu_enabled`) y añade historial propio por pestaña
  con `WebView::load` y sidecar `session-history.txt`. Build ~25:16 con 0 warnings,
  binario 174,30 MiB (+18,60 MiB), `target/` 6,93 GiB. En Xvfb aislado (`s4b/scripts/run_s4b.py`,
  `JUPITER_S4B_TEST=1`, display :83, 9 escenarios S4b + 6 baseline S4a, 0 crashes/0
  huérfanos): WebGL1/WebGL2 reales con renderer llvmpipe y triángulo/readPixels OK
  (`[255,0,0,255]`/`[26,128,230,255]`), WebGPU real (`navigator.gpu`, `getContext('webgpu')`,
  adapter Intel HD 520, device OK); MSE sigue sin existir en Servo 0.9.0 (YouTube sin
  `src`, `readyState=0`, `play()` pendiente, mensaje de incompatibilidad) pero el H.264
  progresivo remoto (MDN `flower.mp4`, 960×540) y el playback local VP9/H.264 funcionan;
  audio aislado con dbus+PipeWire+pipewire-pulse+WirePlumber y sink nulo `s4b-null-sink`
  muestra un `sink-input` RUNNING al 100 % desde `servo-s2-shell` (sin audio audible real);
  historial propio 14/14 (A→B→C, atrás/adelante, dormir/despertar `history_restore=own_stack`,
  `--restore-session` con pila/índice) y redirect 2/2. Recursos vs S4a: control +18,13 MiB
  PSS/+1 hilo, `gpu` +61,01 MiB/+5 hilos, YouTube +47–58 MiB/+4 hilos. Regresión S2b
  47/47, S2c-mp 22/22, shields 21/21, palette 8/8, S2c mono 22/22 en tercer intento
  (transitorio pre-existente). **No promocionar** a `master`: MSE/YouTube bloqueado por
  el motor, WebGL software en Xvfb, WebGPU sin benchmark/1080p, audio solo contra sink
  nulo aislado, VA-API eliminado y DRM fuera de alcance. Detalle en
  [`s4b/REPORT.md`](s4b/REPORT.md) y `docs/BENCHMARK.md`.
