# Hito S1 — Navegación real en shell Servo 0.9.0

> Fecha: 2026-12-19/20 (UTC) · Worktree: `/tmp/opencode/wt-servo` (rama `experiments/servo-shell`,
> sin merge ni push) · Máquina: ThinkPad X270 (Linux Mint 22.2, 4 hilos, 7,6 GiB RAM,
> Intel HD 520 / Skylake, X11) · Laboratorio `experiments/servo-shell/s1/`.
>
> **Resultado:** S1 conseguido y verificado de verdad en Xvfb aislado con `xdotool`: varias
> WebViews/pestañas vivas simultáneamente (3 en el smoke y en las mediciones), crear/cerrar/
> cambiar pestaña, atrás/adelante/recargar, barra de dirección con Ctrl+L sobre overlay
> interno `data:`, teclado/ratón/rueda/foco, páginas `file://`, HTTP local `127.0.0.1` y
> páginas internas `data:`. Cierre limpio con código 0 y 0 procesos huérfanos, también con
> `--multiprocess`. Todas las salidas crudas están en `results/*.json` (los logs locales
> `results/*.log` están ignorados por `.gitignore` como en S0).

## 1. API real de Servo 0.9.0 usada para multitab/navegación

Leída en el registro de Cargo (`~/.cargo/registry/src/*/servo-0.9.0/` y `servo-paint-0.9.0/`):

- **Multitab natural con varias `WebView`:** `WebViewBuilder::new(&servo, rendering_context)`
  puede llamarse N veces con el mismo `Rc<WindowRenderingContext>`. `servo-paint` deduplica el
  painter por `Rc::ptr_eq` (`Paint::register_rendering_context`), mantiene un
  `webview_renderers` por `WebViewId` y compone en el display list raíz **todas las WebView no
  ocultas** como iframes de pantalla completa; no hay API pública de rectángulo/posición por
  WebView (solo `resize`, `show`, `hide`). `WebView::paint()` pinta la escena completa del
  painter compartido.
- **Pestaña visible/activa:** `WebView::show()` / `WebView::hide()`
  (`Paint::show_webview` / `hide_webview` → `Painter::set_webview_hidden`);
  `WebView::set_focused(bool)` envía `SetWebViewHasSystemFocus` a la constelación;
  `WebView::focused()`. Todas las WebViews nacen visibles y con foco verdadero
  (`focused: true`), así que el embedder debe ocultar y quitar foco explícitamente a las
  inactivas.
- **Navegación por WebView:** `load(Url)`, `load_request(UrlRequest)`, `reload()`,
  `can_go_back()`, `go_back(amount) -> TraversalId`, `can_go_forward()`,
  `go_forward(amount) -> TraversalId`, `clear_session_history()`, `url() -> Option<Url>`,
  `load_status() -> LoadStatus`, `page_title() -> Option<String>`. El historial interno
  (`back_forward_list`, índice) se actualiza por `ConstellationToEmbedderMsg::HistoryChanged`
  y `notify_history_changed(entries, current)`; `notify_traversal_complete(traversal_id)`
  avisa del fin de un `go_back`/`go_forward`. En la prueba real, volver atrás a una página ya
  visitada **restauró el documento desde el historial** (misma instancia con `scrollY=760` e
  `input=hola`) sin emitir un nuevo `LoadStatus::Complete`; hay que esperar a
  `notify_history_changed`/URL/título, no solo a un load nuevo.
- **Cierre de pestaña:** no hay método `close()` explícito; al soltar el último handle
  `WebView` (último `Rc` de `WebViewInner`) su `Drop` envía `CloseWebView` y llama a
  `Paint::remove_webview` (libera pipelines del scene y quita el painter si era la última).
  `WebViewDelegate::notify_closed` existe para `window.close()` desde contenido; S1 lo
  registra en log (`S1_EVENT webview_closed`), pero no lo usa para cerrar la pestaña
  automáticamente (pendiente S2).
- **Nuevas ventanas/popups desde contenido:** `WebViewDelegate::request_create_new(parent,
  CreateNewWebViewRequest)` permite construir una WebView auxiliar con
  `request.builder(rendering_context).delegate(parent.delegate()).build()` (como en
  `tests/webview.rs` y `tests/user_content_manager.rs`). S1 la encola y la adopta como
  pestaña nueva (`window.open`); no tiene caso fixture en el smoke automático de S1.
- **Controles de navegador:** la API de embedding 0.9.0 **no trae** barra de direcciones,
  pestañas ni chrome. El anfitrión winit debe gestionar atajos y foco. S1 implementa la
  barra como **modo overlay visible**: Ctrl+L crea una `WebView` interna `data:text/html`
  con un `<input>` real (autofocus/select; si la URL actual es un `data:` enorme se deja
  vacío con placeholder) pintada a pantalla completa; Enter/Escape se devuelven al embedder
  mediante `document.title` (`S1_ADDR_SUBMIT <texto>` / `S1_ADDR_CANCEL`), que
  `notify_page_title_changed` convierte en `UserEvent` del event loop para no soltar/mutar
  WebViews dentro de un callback de Servo. Al enviar se destruye el overlay, se vuelve a
  mostrar/enfocar la pestaña activa y se llama a `load(url)`; se aceptan URLs con esquema
  (`http:`, `https:`, `file:`, `data:`, `about:`, `jupiter:`) y rutas locales (`/ruta`,
  relativas, `~/...`). Un error de parseo se registra como `S1_EVENT addr_error` y vuelve a
  la página (no hay UI de error dentro de la barra; mínimo asumido).
- **Páginas internas:** S1 usa URLs `data:text/html;charset=utf-8,...` para la nueva pestaña
  (`Nueva pestaña S1`) y para el overlay de dirección. La API sí permite esquema propio:
  `ProtocolRegistry::with_internal_protocols()` incluye `data`/`blob`/`file`;
  `ProtocolRegistry::register(scheme, ProtocolHandler)` (vía
  `ServoBuilder::protocol_registry`) rechaza solo `http`, `https`, `chrome` y `about`
  (`FORBIDDEN_SCHEMES`); implementar `ProtocolHandler::load` exige construir
  `Response`/`ResponseBody` y el canal asíncrono (`DoneChannel`/`FetchContext`). En S1 se
  eligió `data:` para no duplicar ese handler; queda documentado como extensible para S2
  (p. ej. esquema `jupiter:` de páginas internas).
- **Cierre limpio:** persiste la regla de S0: cada `WebView` guarda `Rc<AppState>` como
  delegate y `AppState` guarda las `WebView` (ciclo). `ApplicationHandler::exiting` vacía
  `address`, `pending_tabs` y `tabs` antes de destruir `Servo`; además cerrar una pestaña
  suelta su `WebView` en caliente y `close_active_tab` la elimina del `Vec`. `--multiprocess`
  sigue siendo viable: el binario detecta `--content-process <token>` y llama a
  `servo::run_content_process(token)`.
- **Atajos implementados (winit → API):** Ctrl+L dirección, Ctrl+T nueva pestaña `data:`,
  Ctrl+W cerrar pestaña (si era la última, sale), Ctrl+Tab / Ctrl+Shift+Tab
  siguiente/anterior, Ctrl+1..9 ir a pestaña, Ctrl+R / F5 `reload()`, Alt+Izquierda/Derecha
  `go_back`/`go_forward`, Ctrl+Q salir. F9 evalúa un snapshot JS en la pestaña activa
  (`S1_EVAL`) y F10 vuelca el estado de pestañas (`S1_STATE`) como sondas de depuración para
  las pruebas. En modo dirección, todo el teclado se reenvía al overlay (Ctrl+A/BackSpace/
  texto/Enter/Escape los procesa la página interna).

## 2. Diseño S1 y compatibilidad con S0

- Directorio nuevo `s1/` (crate `servo-s1-shell`) para no tocar `s0/` ni sus resultados.
  Misma versión fijada `servo = "=0.9.0"` y mismas dependencias directas (`winit 0.30.13`,
  `euclid 0.22.14`, `url 2.5.9`, `rustls 0.23` con `aws-lc-rs`); `Cargo.lock` es el de S0 con
  solo el nombre del paquete raíz cambiado.
- `scripts/build.sh` reutiliza `CARGO_TARGET_DIR=../s0/target` **canonicalizado** y el
  sysroot `s0-sysroot` de S0; los workarounds (zlib de `libz-sys`, shim `fontconfig.pc`,
  mozjs precompilado) son los mismos.
- `src/main.rs`: una ventana winit, un `WindowRenderingContext`, `tabs: RefCell<Vec<Tab>>`
  con `{id, webview}`, `active: Cell<Option<usize>>`, `address: RefCell<Option<WebView>>`,
  `pending_tabs` para `window.open`; reenvía teclado/IME/ratón/rueda/redimensionado a la
  WebView visible y foco a la activa. Logs `S1_EVENT ...`/`S1_STATE`/`S1_EVAL`.
- Fixtures: `pages/s1-page-a.html` (input, botón, 2600 px de scroll, título con
  scroll/input/clicks) y `pages/s1-page-b.html` (misma instrumentación, 1200 px, usada en
  HTTP y local) para comprobar navegación, recarga y foco. El servidor HTTP local del smoke
  sirve `pages/` en `127.0.0.1:<puerto aleatorio>`.
- En el shell S1 **3 pestañas son 3 WebViews vivas simultáneas** (no ventanas separadas):
  la activa está `show()`/`set_focused(true)` y las otras `hide()`/`set_focused(false)`,
  todas cargadas y con historial propio.

## 3. Automatización y scripts

- `scripts/build.sh`: build release `--locked` con `CARGO_TARGET_DIR` de S0 canonicalizado,
  log `/usr/bin/time -v`, workarounds locales.
- `scripts/measure.py`: copia del medidor de S0 (PSS/RSS/privada por `smaps_rollup` de todos
  los descendientes, hilos, CPU por ticks de `/proc/<pid>/stat` en % de 1 núcleo).
- `scripts/smoke.py`: Xvfb aislado (display libre, `HOME`/`XDG_*` temporales,
  `LIBGL_ALWAYS_SOFTWARE=1`), servidor HTTP local, `xdotool`, limpieza por grupo de procesos y
  comprobación de huérfanos (solo procesos cuyo ejecutable real es `servo-s1-shell`).
  Escenarios: `nav`, `nav-mp`, `measure-1`, `measure-3`, `measure-1-mp`, `measure-3-mp`;
  salida JSON por escenario + `_summary.json`.

## 4. Build: comandos, incidencia real y tiempos

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"
cd experiments/servo-shell/s1
S1_SKIP_FETCH=1 ./scripts/build.sh          # release --locked, CARGO_TARGET_DIR=../s0/target
```

Incidencia real al reutilizar la caché de S0: la primera versión de `build.sh` pasaba
`CARGO_TARGET_DIR="${PROJECT_DIR}/../s0/target"` (con `..`). Eso cambiaba `PKG_CONFIG_PATH` y
las rutas de salida respecto a la caché de S0; Cargo invalidó `libz-sys` y cascada de
dependencias (mozjs_sys/servo-*) y recompiló de más. Se cortaron dos intentos con timeout de
300 s y se corrigió `scripts/build.sh` canonicalizando con `cd -- ... && pwd`:

| Intento | Qué pasó | Tiempo pared | RSS máx | Estado |
|---|---|---:|---:|---|
| 1 | primer build con ruta `..` | 5:00.04 | 736 080 kB | timeout 124 (user 519,50 s) |
| 2 | segundo intento (aún cascada de deps) | 5:00.04 | 736 480 kB | timeout 124 (user 487,50 s) |
| 3 | build completo tras canonicalizar `CARGO_TARGET_DIR` | **11:19.47** | 3 706 104 kB | **rc 0**, 191 % CPU, user 1263,09 s, 0 warnings |
| 4 | incremental raíz tras editar `main.rs` | 0:10.47 | 994 416 kB | rc 0 |
| 5 | incremental raíz tras editar `main.rs` | 0:10.29 | 993 280 kB | rc 0 |
| 6 | no-op final (`Fresh`) | 0:00.65 | 132 168 kB | rc 0 (`Finished` en 0.59 s) |

No se hizo un build limpio único desde cero; los tiempos anteriores incluyen la caché de S0
y la recompilación provocada por la incidencia de la ruta. Sin ella, los cambios de la raíz
S1 tardan ~10 s y un no-op <1 s. Logs resumidos: `results/build.json`.

Binario final (`../s0/target/release/servo-s1-shell`): **159 929 872 bytes (152,52 MiB)**,
no stripped, SHA-256 `a16cbfe11d59aaff1a31c35db5f61d3be434a4ebd489f576dce8ecac07e68735`
(≈5 KB menos que S0). Features por defecto de `servo = "=0.9.0"` (sin `media-gstreamer`).

## 5. Smoke funcional con xdotool (Xvfb aislado)

Comando final reproducible (los 6 escenarios, ~1 min):

```bash
cd experiments/servo-shell/s1
python3 scripts/smoke.py --scenario all
```

Salida real resumida (stdout de la ejecución canónica; JSON completo en `results/`):

```text
{"scenario": "nav", "ok": true, "exit_code": 0, "window_ready_seconds": 0.127, "load_complete_seconds": 0.176}
{"scenario": "nav-mp", "ok": true, "exit_code": 0, "window_ready_seconds": 0.137, "load_complete_seconds": 0.199}
{"scenario": "measure-1", "ok": true, "exit_code": 0, "window_ready_seconds": 0.122, "load_complete_seconds": 0.172, "metrics": {"process_count": 1, "thread_count": 47, "pss_mib": 236.78, "rss_mib": 263.4, "private_mib": 216.28, "cpu_pct_one_core": 1.49}}
{"scenario": "measure-3", "ok": true, "exit_code": 0, "window_ready_seconds": 0.128, "load_complete_seconds": 0.207, "metrics": {"process_count": 1, "thread_count": 49, "pss_mib": 243.63, "rss_mib": 271.64, "private_mib": 222.75, "cpu_pct_one_core": 0.75}}
{"scenario": "measure-1-mp", "ok": true, "exit_code": 0, "window_ready_seconds": 0.132, "load_complete_seconds": 0.198, "metrics": {"process_count": 2, "thread_count": 54, "pss_mib": 241.93, "rss_mib": 288.24, "private_mib": 205.19, "cpu_pct_one_core": 3.24}}
{"scenario": "measure-3-mp", "ok": true, "exit_code": 0, "window_ready_seconds": 0.127, "load_complete_seconds": 0.216, "metrics": {"process_count": 4, "thread_count": 84, "pss_mib": 261.02, "rss_mib": 405.07, "private_mib": 194.21, "cpu_pct_one_core": 0.0}}
```

`nav` y `nav-mp`: **31/31 comprobaciones OK** cada uno, `exit_code=0`, `orphans=[]`, sin
`S1_ERROR`/`S1_WARN`/panics/crashes, 54 llamadas `xdotool`, ~10,66–10,68 s de escena. Logs
verificados: 63 eventos de título, 20 de carga, 11 de URL/historial, 9 snapshots JS F9 y 12
volcados F10. Resumen de lo ejercitado en ambos:

1. **Local `file://` página A**: arranque `window_ready` 0,127 s / `load Complete` 0,176 s
   (`nav`); F10: 1 pestaña `Complete`, `can_back/can_forward=false`; F9: `page=A`,
   `input=""`, `scrollY=0`, centros de input/botón. Clic real en input + tecleo `hola`
   (títulos `key:h`… `input=hola`), clic en botón (`clicks=1`), 5 clics de rueda
   (`scroll=152…760`) y snapshot final `scrollY=760 input=hola clicks=1`.
2. **Barra de dirección (Ctrl+L)**: overlay interno `data:` visible con `<input>`; al cargar
   emite `S1_EVENT addr_ready`; se limpia el campo con Ctrl+A/BackSpace, se teclea
   `http://127.0.0.1:<puerto>/s1-page-b.html` y Enter → `addr_submit tab=1 url=http://…`,
   `load Complete`, título `S1-B…`, snapshot `page=B`, F10 `can_back=true`. Prueba de que el
   overlay recibe teclado real y el puente Enter→`document.title`→embedder funciona.
3. **Atrás / adelante**: `Alt+Left` → `history current=0`, URL local A, título `S1-A
   scroll=760 input=hola clicks=1 scroll` (restauración de historial, sin `Complete` nuevo);
   F10 `can_back=false, can_forward=true`. `Alt+Right` → `history current=1`, URL HTTP B,
   título `S1-B…`; F10 `can_back=true, can_forward=false`.
4. **Recarga**: en B se teclea `xyz` (`input=xyz`), `Ctrl+R` → `reload tab=1 url=http://…`,
   `HeadParsed` → `Complete`, título reiniciado `S1-B scroll=0 input= clicks=0 load` y
   snapshot con `input=""`, `clicks=0`.
5. **Cancelar dirección**: Ctrl+L → `addr_ready`; `Escape` → `addr_cancel tab=1`; F10
   `address_active=false` y la página B sigue intacta.
6. **Ctrl+T (pestaña 2, página interna `data:`)**: `tab_new id=2 url=data:…`, título
   `Nueva pestaña S1`, snapshot `page=newtab`, F10 2 pestañas vivas.
7. **Ctrl+T (pestaña 3) + barra a ruta local**: pestaña 3 nace `data:`; Ctrl+L, se teclea la
   ruta absoluta `/tmp/opencode/wt-servo/experiments/servo-shell/s1/pages/s1-page-b.html` →
   `addr_submit tab=3 url=file:///…/s1-page-b.html`, `Complete`, `page=B`. F10 con **3
   pestañas vivas simultáneas** y `Complete`: id 1 = HTTP B, id 2 = `data:` nueva pestaña,
   id 3 = `file://` B.
8. **Cambio de pestaña y foco**: `Ctrl+Tab` 3→1, `Ctrl+Shift+Tab` 1→3, y con la pestaña 3
   activa se hace clic en su input y se teclea `foco` → título `tab=3 input=foco`; la
   pestaña 1 no lo recibe; F9 snapshot `page=B input=foco`. `Ctrl+2` activa la pestaña 2
   (`Nueva pestaña S1`).
9. **Cierre y salida**: `Ctrl+W` cierra pestaña 2 (`tab_close id=2 remaining=2`, pasa a
   id 3); `Ctrl+W` cierra pestaña 3 (`remaining=1`, pasa a id 1). En `nav` se sale con
   `Ctrl+Q` (código 0); en `nav-mp` con `Ctrl+W` sobre la última pestaña
   (`tab_close id=1 remaining=0`, `tabs_empty exit=true`, código 0). En ambos, 0 huérfanos y
   sin procesos del binario tras limpiar Xvfb/servidor HTTP. `nav-mp` usa `--multiprocess`
   y también lanza procesos `--content-process`.

Resultados crudos: `results/nav.result.json`, `results/nav-mp.result.json`,
`results/_summary.json`; logs `results/nav.log`, `results/nav-mp.log` (ignorados por git).

## 6. Mediciones 1 vs 3 pestañas (mismo protocolo que S0)

Protocolo: `scripts/smoke.py --scenario all` → Xvfb 1280×800 aislado, ventana 1024×768,
`LIBGL_ALWAYS_SOFTWARE=1` (llvmpipe), fixture local `s1-page-a.html` abierta en N pestañas
vivas (`--tabs N`; en 3 pestañas, 1 visible y 2 ocultas con `hide()` pero cargadas y con
`Complete`), `--post-load-js` snapshot, 2 s de espera tras todas las cargas, ventana de
medición de 4 s con `scripts/measure.py`, salida natural con `--exit-after-seconds 12`.
Canónico: `results/measure-*.metrics.json` y `results/measure-*.result.json`; repetición
independiente para varianza: `results/repeats.json`.

| Escenario S1 | Procesos | Hilos | PSS | RSS sumado | Privada | Compartida limpia | CPU (% 1 núcleo) | Arranque (window_ready / load Complete) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| **1 pestaña** | 1 | 47 | **236,78 MiB** | 263,40 MiB | 216,28 MiB | 47,12 MiB | **1,49 %** | 0,122 s / 0,172 s |
| **3 pestañas** | 1 | 49 | **243,63 MiB** | 271,64 MiB | 222,75 MiB | 48,89 MiB | **0,75 %** | 0,128 s / 0,207 s |
| **1 pestaña `--multiprocess`** | 2 | 54 | **241,93 MiB** | 288,24 MiB | 205,19 MiB | 83,05 MiB | **3,24 %** | 0,132 s / 0,198 s |
| **3 pestañas `--multiprocess`** | 4 | 84 | **261,02 MiB** | 405,07 MiB | 194,21 MiB | 210,86 MiB | **0,0 %** | 0,127 s / 0,216 s |

Desglose y deltas reales:

- **3 pestañas vs 1 pestaña (un proceso)**: +6,85 MiB PSS (+2,9 %), +6,47 MiB privada,
  +8,24 MiB RSS sumado, +2 hilos, mismo 1 proceso; las 3 WebViews están vivas y la carga de
  la última termina en 0,207 s (vs 0,172 s). El coste marginal de una pestaña oculta simple
  es ~7 MiB PSS en este modo.
- **1 pestaña multiproceso**: raíz 39 hilos / 194,22 MiB PSS / 166,05 MiB privada; proceso
  `--content-process` 15 hilos / 47,70 MiB PSS / 39,14 MiB privada.
- **3 pestañas multiproceso**: raíz 39 hilos / 191,94 MiB PSS / 167,87 MiB privada + **3
  procesos de contenido** (15 hilos cada uno, PSS 24,73 / 22,15 / 22,19 MiB, privada
  10,54 / 7,90 / 7,91 MiB): 4 procesos y 84 hilos. Frente a 1 pestaña mp: +3 procesos, +30
  hilos, +19,09 MiB PSS, +116,83 MiB RSS sumado; la privada sumada baja (194,21 vs 205,19)
  porque aumenta la memoria compartida contabilizada (210,86 vs 83,05 MiB de `Shared_Clean`:
  cada proceso de contenido mapea bibliotecas/mozjs compartidas que PSS reparte). En este
  experimento Servo creó un proceso de contenido por pestaña en `--multiprocess`.
- **Repetición real** (`results/repeats.json`, segunda ejecución de las 4 medidas): entre la
  canónica y la repetición, PSS 1p 236,78–236,87 / 3p 243,63–244,89 (mp 1p 241,93–243,08 /
  mp 3p 260,74–261,02); privada 1p 216,28–216,34 / 3p 222,75–223,92 (mp 1p 205,19–206,32 /
  mp 3p 192,09–194,21); CPU 1p 1,49–5,98 % / 3p 0,75–2,24 % (mp 1p 2,74–3,24 % / mp 3p
  0,0–2,98 %); arranque `window_ready` 0,121–0,151 s y `load Complete` 0,172–0,249 s. La
  CPU en Xvfb es ruidosa (cursor/repintados y carga de la máquina; una ejecución extra con
  contención externa tuvo un arranque aislado de 2,38 s que no se usó como canónico).
  Números de PSS/privada son estables en ±~2 MiB.
- Todos los escenarios de medida terminaron con **código 0**, `S1_EVAL` post-carga y 0
  huérfanos; sin errores/panics/crashes en log.

## 7. Comparación honesta con S0 y con CEF

- **Frente a S0 (1 pestaña, misma máquina/Xvfb)**: S0 local midió 1 proceso / 47 hilos /
  235,62 MiB PSS / 215,58 MiB privada / 4,73 % CPU / 0,187 s load; S1 1 pestaña mide 236,78
  MiB PSS (+1,16 MiB, +0,5 %), 216,28 privada (+0,7 MiB), 47 hilos, 1,49 % CPU canónico
  (rango 1,49–5,98 %) y 0,172 s load. La shell multitab/navegación cuesta prácticamente lo
  mismo que el shell mínimo S0 con una pestaña.
- **Frente a la línea base CEF Linux/Xvfb de `docs/BENCHMARK.md`** (misma máquina, CEF
  158.1.1):

  | Escenario | Procesos | PSS | Privada | Fuente |
  |---|---:|---:|---:|---|
  | CEF nueva pestaña Linux | 6 | ~430–480 MiB | ~314–333 MiB | S0/CEF, Xvfb |
  | CEF 3 pestañas despiertas Linux | 9 | 503,7 MiB | 338,9 MiB | Memory Saver v3, Xvfb |
  | **Servo S1 1 pestaña** | **1** | **236,8 MiB** | **216,3 MiB** | esta medición |
  | **Servo S1 3 pestañas (1 proceso)** | **1** | **243,6 MiB** | **222,8 MiB** | esta medición |
  | **Servo S1 3 pestañas (`--multiprocess`)** | **4** | **261,0 MiB** | **194,2 MiB** | esta medición |

  S1 3 pestañas en un proceso usa −51,6 % PSS y −34,3 % privada que el dato CEF de 3
  pestañas despiertas; en multiproceso −48,2 % PSS y −42,7 % privada, con 4 procesos frente
  a 9 (1 raíz + 3 de contenido). **No es una comparación 1:1**: el shell S1 es mínimo (sin
  medios/GStreamer, WebGL/WebGPU, extensiones, GPU real: llvmpipe software, chrome propio
  con overlay `data:` en vez de UI nativa), las páginas son fixtures estáticas simples, los
  datos CEF son de mediciones anteriores de la misma máquina/Xvfb (no se re-midió CEF en
  esta sesión) y la CPU de Xvfb no representa display real ni vídeo 1080p. Es una base
  reproducible de laboratorio, no una promoción a motor principal.

## 8. Bloqueos/limitaciones y siguiente paso S2

- **Chrome/UI**: la API 0.9.0 no ofrece pestañas, barra de dirección ni posicionamiento de
  WebViews dentro del rendering context. S1 resuelve la barra como overlay WebView `data:`
  a pantalla completa activado con Ctrl+L; no hay barra persistente, pestañas clicables,
  autocompletado, historial desplegable ni edición avanzada de texto en la barra. El error
  de dirección se registra en log y cierra el modo, sin UI de error.
- **Cierre/popups**: cerrar pestaña = soltar la WebView (no hay `close()`); `notify_closed`
  (`window.close()`) solo se registra, no elimina la pestaña. `request_create_new`
  (`window.open`) está implementado pero **no tiene prueba automática** en el smoke S1.
- **Esquema propio**: `data:` cubre las páginas internas; `ProtocolRegistry` permite
  registrar un esquema no reservado, pero S1 no implementa `ProtocolHandler` para
  `jupiter:`. Las URLs `data:` enormes se abrevian en logs (`abbrev_url`) y el overlay las
  muestra vacías con placeholder.
- **Ciclo de render/animación**: no se implementa `notify_animating_changed` ni un bucle de
  `spin_event_loop` temporizado; las fixtures son estáticas. Timers/animaciones/CSS
  continuos, `select`/diálogos/permisos/context menus, accesibilidad, IME con composición
  (solo `ImeEvent::Commit` como S0), zoom, búsqueda o descargas no están cubiertos en S1.
- **Multiproceso**: viable y limpio (sin huérfanos en `nav-mp` y `measure-3-mp`), pero en
  esta prueba cada pestaña añadió un proceso de contenido (4 procesos/84 hilos para 3
  pestañas frente a 1/49 en mono). El coste por pestaña multiproceso fue ~22–25 MiB PSS.
  No se investigó si Servo 0.9.0 permite compartir proceso entre WebViews ni estrategias de
  hibernación/descarte de pestañas.
- **Entorno/build**: siguen los bloqueos de S0 (sin `clang/libclang` ni `-dev`; mozjs
  precompilado; sin build limpio desde cero ni SpiderMonkey desde fuente) y se añade que
  `CARGO_TARGET_DIR` debe ser ruta canónica para no invalidar la caché (ya corregido en
  `build.sh`). CPU de Xvfb ruidosa (0–6 %); pendiente medir en display real/1080p con
  medios. Windows no se ha probado.
- **Siguiente paso S2 (núcleo Rust compartido)**: crear la interfaz `EngineBackend` fuera de
  CEF y backend Servo reutilizando `config`, `session`, `history`, `bookmarks`, `shields`
  (`adblock-rust`), `page_state`, `page_theme`, paleta y páginas internas; implementar
  `ProtocolHandler`/`jupiter:` con `ProtocolRegistry` en vez de HTML inline `data:`;
  conectar pestañas/ventanas/popups/`notify_closed` y persistencia real; añadir UI de chrome
  (barra/pestañas) y bucle de animación/Spin; y después S3 (matriz de compatibilidad de webs
  reales) antes de cualquier promoción.
