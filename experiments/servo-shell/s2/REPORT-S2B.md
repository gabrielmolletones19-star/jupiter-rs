# Hito S2b — Núcleo ampliado `jupiter-core` reutilizado de verdad en shell Servo 0.9.0

> Fecha: 2026-12-21 (UTC) · Worktree: `/tmp/opencode/wt-servo2` (rama `experiments/servo-shell`,
> sincronizada con `master` `93da9c4`/PR #75 en commit de merge `5d292ca`; sin merge ni push) ·
> Máquina: ThinkPad X270 (Linux Mint 22.2, 4 hilos, 7,6 GiB RAM, Intel HD 520 / Skylake, X11) ·
> Laboratorio `experiments/servo-shell/s2/` (`servo-s2-shell`).
>
> **Resultado:** S2b conseguido y verificado en Xvfb aislado con `xdotool`: las páginas internas
> `jupiter://` se renderizan con los módulos compartidos de `jupiter-core` (newtab, settings,
> history, bookmarks, downloads, games, palette y además shields/passwords/profiles/updates),
> con marca `RUST · SERVO` y `page_theme` compartido; la config, el historial y los marcadores
> se leen/escriben de verdad en el data dir temporal, la paleta recibe las pestañas abiertas
> como `TabItem`, y se conservan/verifican sesión, `--restore-session`, atajos S1/S2a y
> `--multiprocess`. Se mantiene `s2/REPORT.md` y `s2/results/` como histórico de S2a y los
> resultados nuevos viven en `s2/results-s2b/`.

## 1. Diseño y cambios

- Se evoluciona `s2/` (`servo-s2-shell`) sin romper las capacidades de S2a: `Cargo.toml` fija
  las mismas dependencias (`servo = "=0.9.0"`, `winit 0.30.13`, `euclid 0.22.14`, `url 2.5.9`,
  `rustls 0.23.36`, `http 1.6.0`, `jupiter-core` por path). `Cargo.lock` se actualizó para
  reflejar las dependencias ya presentes en el `Cargo.toml` ampliado de `jupiter-core`
  (`adblock`, `addr`, `flatbuffers`, `psl`, `psl-types`, `seahash`, `ureq`, `ureq-proto`,
  `utf8-zero`; `cargo build --release --locked`).
- **Módulos de `jupiter-core` reutilizados en el shell** (`src/main.rs` ya no tiene plantillas
  HTML propias de newtab/settings):
  - `config`: `load`/`save`, `data_dir`/`base_data_dir`, sesión `Session`/`read_session`/
    `write_session`, `normalize_*`, `search_url()`.
  - `newtab::render_page(&cfg, "RUST · SERVO")` + `newtab::apply_action_to` para `bg=...`.
  - `settings::render_page(&cfg, "RUST · SERVO")` + `settings::apply_query_to` (todos los
    ajustes de config, incluidas allowlist/sleep_never/clima/reset) + `config::save`.
  - `history::render_page(&history::recent(), &cfg, tag)` y registro real con
    `history::record` al `LoadStatus::Complete` de URLs http(s) y `history::update_title` al
    cambio de título.
  - `bookmarks::render_page(&bookmarks::all(), &cfg, tag)` /
    `render_page_with_notice` y `bookmarks::toggle` desde el atajo `Ctrl+D` (más
    `bookmarks::update_title` al cambiar el título).
  - `downloads::render_page(&downloads::list(), download_dir, &cfg, tag)`.
  - `games::render_page(&cfg, tag)`.
  - `palette::render_page(&tabs, &bookmarks, &history, engine, &cfg)` con las pestañas
    abiertas convertidas en `palette::TabItem` desde una instantánea compartida
    (`JupiterRuntime` con `Mutex<Vec<RuntimeTab>>`) que el `AppState` mantiene al día al
    crear/cerrar/cambiar de pestaña, cambiar URL o título.
  - Extras opcionales: `shields_page::render_page` + `shields_page::apply_action_to` +
    `shields::Shields` (instancia estática con lista básica integrada, estado y allowlist
    sincronizados con `config`; sin red ni bloqueo real todavía), `passwords::render_page` +
    `passwords::apply_action`, `profiles::render_page` + `profiles::apply_action`,
    `update::render_page`.
  - `page_theme::page_start_config`/`brand` para la página 404; `html::data_url` sustituye al
    percent-encoding manual del overlay de dirección Ctrl+L.
  - Se neutralizaron dos textos visibles de `jupiter-core` que mencionaban “CEF” en páginas
    renderizadas (`settings.rs` descripción de Mica y `profiles.rs` subtítulo) para que las
    páginas generadas no arrastren CEF.
- **Rutas `jupiter://` implementadas** (handler `JupiterProtocol` con
  `ProtocolRegistry`/`ProtocolHandler` de Servo 0.9.0):
  - `jupiter://newtab` (default al arrancar y tras Ctrl+T; también tras `--restore-session` si
    no hay sesión);
  - `jupiter://settings` (query `apply_query_to`/`save`/recarga);
  - `jupiter://history`, `jupiter://bookmarks`, `jupiter://downloads`, `jupiter://games`,
    `jupiter://palette`;
  - `jupiter://shields`, `jupiter://passwords`, `jupiter://profiles`, `jupiter://updates`
    (extras; `updates` renderiza la página compartida que consulta GitHub al abrirse, no se
    usa en el smoke);
  - ruta desconocida → 404 con `page_theme` compartido.
- **Shim JS común inyectado en cada página servida** (`inject_page_assets` inserta antes de
  `</body>` los metadatos `window.__jupiterInfo` de la config y `PAGE_SHIM_JS`):
  - reescribe enlaces `https://jupiter.invalid/...` de las páginas de `jupiter-core` al
    esquema `jupiter://` (`/set` → `jupiter://settings`, `/newtab` → `jupiter://newtab`,
    `/palette` → `jupiter://palette`, `/bookmarks`, `/history`, `/downloads`, `/games`,
    `/shields`, `/passwords`, `/profiles`, `/update`), además de `form[action]` y
    `[data-base]` de la paleta;
  - intercepta clics y `submit` para navegar por `location.href` a `jupiter://...` (necesario
    porque el submit GET nativo a esquema propio no dispara el `ProtocolHandler` en Servo
    0.9.0, hallazgo ya documentado en S2a);
  - resuelve en JS las acciones de navegación de la paleta (`go` con URL o buscador de config,
    `close` con `history.back()`, y páginas internas); `activate`, `newtab` como pestaña y
    `bookmarks-bar` quedan documentados como no ejecutados por el shell (el botón de la barra
    de marcadores no existe aún); `Escape` se captura antes que el listener de la paleta.
- **Atajos nuevos además de los S1/S2a:** `Ctrl+D` (añadir/quitar marcador de la pestaña
  actual con `bookmarks::toggle`), `Ctrl+H` (`jupiter://history`), `Ctrl+Shift+O`
  (`jupiter://bookmarks`), `Ctrl+K` (`jupiter://palette`), `Ctrl+,` (`jupiter://settings`).
  Se mantienen Ctrl+L/T/W/Tab/1..9/R/Q, Alt+Izq/Der, F5, F9 y F10. `Ctrl+L` acepta
  `jupiter://...` y el overlay `data:` usa `jupiter_core::html::data_url`.
- **Persistencia real en el data dir aislado:** `config.txt` (load/save/apply_query_to),
  `history.txt` (`history::record`/`update_title` en cada carga http(s) completada y título),
  `bookmarks.txt` (`bookmarks::toggle` en Ctrl+D), `session.txt` (`load`/`write_session` al
  salir y `--restore-session`; siguen excluyéndose `jupiter://` y `data:` de la sesión).
- **Sesión y multiproceso:** sin cambios en el formato de `session.txt`; se sigue filtrando
  http(s)/file y remapeando el índice activo. `--multiprocess` se prueba con el flujo completo
  S2b (`s2b-mp`).

## 2. Hallazgos API de Servo 0.9.0 / núcleo

- El `ProtocolHandler` de `jupiter://` corre en el proceso de recursos del embedder y puede
  leer el estado compartido (`Arc<JupiterRuntime>` con `Mutex`) que actualiza `AppState`; así
  `jupiter://palette` recibe los `TabItem` reales sin IPC adicional.
- Las páginas de `jupiter-core` están diseñadas con enlaces/formularios a
  `https://jupiter.invalid/...` (dominio que nunca sale a la red en CEF). En Servo no hay un
  hook `on_before_browse` equivalente en esta API: se resolvió con un shim JS inyectado que
  mapea esas URLs al esquema propio `jupiter://` y navega con `location.href`; los enlaces
  quedan además reescritos en el DOM (verificado en el snapshot: ningún `href` con
  `jupiter.invalid` en settings).
- El formulario de settings (`apply_query_to`) funciona con clics reales en los enlaces
  `opt` y recarga la página en la misma URL con query; `Ctrl+R` vuelve a leer `config.txt` y
  refleja los valores persistidos (el atajo `F5` se mantiene en el handler).
- Para hacer clic real en opciones que quedan fuera del viewport de 1024×768 (el settings de
  `jupiter-core` es más largo que el de S2a), el smoke usa rueda real de `xdotool` (botones
  X11 4/5 → `WheelEvent` de winit) y recalcula coordenadas tras cada scroll.
- `history::record`/`bookmarks::toggle` usan estado en memoria con `OnceLock<Mutex<...>>`
  inicializado desde disco; en mono y multiproceso el handler y `AppState` comparten proceso,
  por lo que las páginas ven los cambios al instante y persisten en `history.txt`/
  `bookmarks.txt`.
- `Ctrl+D` obtiene título/URL de la `WebView` activa y llama a `bookmarks::toggle`; se emite
  `S2_EVENT bookmark_toggle ... marked=... changed=... count=...` para el smoke. El historial
  emite `S2_EVENT history_record`/`history_title`.

## 3. Build limpio normal (clang 18, target propio)

Comando:

```bash
cd experiments/servo-shell/s2
S2_BUILD_LOG="$PWD/results-s2b/build.log" S2_BUILD_TIMEOUT_SECS=2400 ./scripts/build.sh
python3 scripts/summarize_build.py --log results-s2b/build.log \
  --binary target/release/servo-s2-shell --target-dir target \
  --out results-s2b/build.json --rc 0 --note "S2b: ..."
```

`scripts/build.sh` usa `env -i` (solo `HOME`, `PATH` mínimo, `LANG`, `CC=clang`,
`CXX=clang++`, `LIBCLANG_PATH=/usr/lib/llvm-18/lib`, `CARGO_BUILD_JOBS=2`,
`CARGO_TARGET_DIR=<s2>/target` canonicalizado, `CARGO_NET_RETRY=3`,
`PKG_CONFIG=/usr/bin/pkg-config`), sin shims de fontconfig ni `CPATH` de libz-sys y con
`cargo build --release --locked`. Resultado real (`results-s2b/build.json`, log en
`results-s2b/build.log`):

- **34:37,37 de pared** (`2077,37 s`, user 3834,26 s, sys 178,55 s, 193 % CPU, RSS máx
  3 878 104 kB), target propio **3 362 780 738 B (3207,0 MiB / 3,13 GiB)**, **0 warnings**,
  `rc=0` a la primera con clang 18.1.3 / rustc 1.100.1 / cargo 1.100.1.
- `Cargo.lock` actualizado (+9 paquetes: `adblock`, `addr`, `flatbuffers`, `psl`,
  `psl-types`, `seahash`, `ureq`, `ureq-proto`, `utf8-zero`; el resto de deps del núcleo
  ya estaban en el lock de Servo) y `--locked` compila sin tocar la red de crates.
- Binario final `target/release/servo-s2-shell`: **161 830 768 bytes (154,33 MiB)**, no
  stripped, SHA-256 `07ca8fe7aec1877185d99561fe076efee070cf0ffc4dbef59df22c2163cdc01c`.
- Frente a S2a (`24:39,32`, target 3151,5 MiB, binario 152,51 MiB) el build limpio sube
  ~+9:58 y +55,5 MiB de target / +1,82 MiB de binario por las dependencias del núcleo
  ampliado (`adblock`/`ureq`/…) y por compilar desde un target propio vacío; 0 warnings
  nuevos.

## 4. Smoke real en Xvfb aislado con `xdotool`

Comando final reproducido (4 escenarios, ~2 min; JSON crudos en `results-s2b/`):

```bash
cd experiments/servo-shell/s2
python3 scripts/smoke_s2b.py --scenario all --out-dir results-s2b --measure-repeats 2
```

Aislamiento: Xvfb en display libre desde `:87`, `HOME`/`XDG_*` temporales bajo
`/tmp/opencode/s2b-home`, marcador `JUPITER_S2B_TEST=1`, procesos en su propia sesión
(`start_new_session`) y limpieza únicamente por grupo propio; los huérfanos se detectan
solo con marcador + ejecutable `servo-s2-shell` en `/proc/<pid>/environ`+`cmdline`/`exe`.
No se usan `pkill`/`killall` ni ventanas reales. Servidor HTTP local efímero para las
fixtures B/C y fixture `file://` A.

Salida real resumida (stdout canónico):

```text
{"scenario": "s2b", "ok": true, "exit_code_run1": 0, "exit_code_run2": 0, "window_ready_seconds_run1": 0.169, "load_complete_seconds_run1": 0.241, "window_ready_seconds_run2": 0.137, "failed_checks": [], "checks_total": 47, "checks_ok": 47}
{"scenario": "s2b-mp", "ok": true, "exit_code_run1": 0, "exit_code_run2": 0, "window_ready_seconds_run1": 0.223, "load_complete_seconds_run1": 0.264, "window_ready_seconds_run2": 0.182, "failed_checks": [], "checks_total": 47, "checks_ok": 47}
```

- **`s2b` y `s2b-mp`: 47/47 comprobaciones OK cada uno**, 144 llamadas `xdotool` reales,
  34 probes (snapshots/estados) por escenario, salida 0 en los dos arranques, `orphans=[]`
  (run1/run2 y limpieza final) y logs sin `S2_ERROR`/`S2_WARN`/panics/crashes ni
  `S2_CONSOLE`. En run1: 74 títulos, 82 cargas, 19 eventos `jupiter_page` (routes newtab,
  settings, history, bookmarks, games, downloads, palette, shields, passwords, profiles),
  3 `config_saved`, 2 `history_record` y 3 `bookmark_toggle`; run2: 18 títulos, 21 cargas,
  4 `jupiter_page` y 1 `history_record` (restauración HTTP C). `s2b-mp` repite todo el
  flujo con `--multiprocess`.
- **`jupiter://newtab` con el núcleo:** snapshot JS real:
  `title=Nueva pestaña`, `url=jupiter://newtab`, `page=newtab`, `h1=Jupiter`,
  `brandTag=RUST · SERVO`, `accent=violet`, `pageTheme=aurora`,
  `searchEngine=google`, `searchBase=https://www.google.com/search?q=`,
  `accentColor=#7c6cff`, `bgToken=#0b0d12`, `hasSearchInput=true`, `hasShim=true`,
  `hooks.widgets=object`, formulario `GET` al buscador de core y `bodyText` sin “CEF”;
  `config::load()` creó `config.txt` en el data dir temporal con defaults.
- **`jupiter://settings` y cambios reales:** el snapshot inicial muestra
  `settings::render_page` con `title/h1=Ajustes`, `brandTag=RUST · SERVO`, opciones
  activas `jupiter://settings?accent=violet&page_theme=aurora&search_engine=google`,
  enlaces ya reescritos (ningún `jupiter.invalid` en el DOM) y formularios `GET` con
  `action=jupiter://settings`. Con scroll real de rueda (`xdotool` botones 4/5) y clics
  reales en los enlaces: Azul `(670,630)` → `config_saved accent=blue ... reason=settings`
  (recarga y `accentColor=#3f8cff`); Océano `(798,699)` → `config_saved ... page_theme=ocean`
  (`bgToken=#06111a`); DuckDuckGo `(812,714)` → `config_saved ... search_engine=duckduckgo`
  (`searchBase=https://duckduckgo.com/?q=`). `config.txt` queda con
  `accent=blue`, `page_theme=ocean`, `search_engine=duckduckgo`.
  `Ctrl+R` recarga desde disco y la página sigue mostrando `blue/ocean/duckduckgo`.
- **Historial real:** Ctrl+L en tab 3 a `http://127.0.0.1:<puerto>/s2-page-b.html` y
  `.../s2-page-c.html` emite `S2_EVENT history_record` con títulos
  `Página B · fixture S2` / `Página C · fixture S2b`; `history.txt` contiene exactamente
  esas 2 líneas (`ts<TAB>url<TAB>título`). `jupiter://history` (tab 1) muestra
  `title/h1=Historial`, marca `RUST · SERVO` y las 2 entradas reales con título/URL
  (`"2 visitas guardadas"`).
- **Marcadores reales con Ctrl+D:** en HTTP C, `Ctrl+D` emite
  `bookmark_toggle ... marked=true changed=true count=1` y `bookmarks.txt` guarda
  `ts<TAB>url<TAB>Página C · fixture S2b`; `jupiter://bookmarks` muestra 1 entrada y
  `"1 enlace guardado"`. Volviendo a HTTP C, segundo `Ctrl+D` → `marked=false count=0`
  y `bookmarks.txt` vacío; `Ctrl+R` en `jupiter://bookmarks` muestra el estado vacío
  (`Aún no tienes marcadores…`). Tercer `Ctrl+D` → `marked=true count=1` y persiste;
  recarga de la página vuelve a mostrar C.
- **Resto de páginas internas:** `jupiter://games` (`title/h1=Juegos`, marca, hook
  `__jupiterGames=object`, texto 2048/Serpiente); `jupiter://downloads`
  (`title/h1=Descargas`, estado vacío “Aún no hay descargas…” y carpeta
  `<HOME temporal>/Downloads`); opcionales `jupiter://shields` (`Escudos`, allowlist y
  lista básica integrada), `jupiter://passwords` (`Contraseñas`, “Crear bóveda”) y
  `jupiter://profiles` (`Perfiles`, “Principal”, sin “CEF”). `Ctrl+K` abre
  `jupiter://palette`: `title=Paleta`, `Pestañas abiertas`, `Acciones`, 3 `TabItem`
  enlazados (`action=activate&tab=…`, títulos Página A/C) y clic real en la acción
  **Historial** navega a `jupiter://history` con las entradas reales. Las acciones
  `activate`/`newtab`/`bookmarks-bar` no se ejecutan (documentado/`S2B_PALETTE_UNSUPPORTED`).
- **3 pestañas y sesión:** tras el flujo quedan tab1 interna (`jupiter://history`),
  tab2 `file://.../s2-page-a.html` y tab3 `http://.../s2-page-c.html`; `F10` confirma
  3 vivas `Complete` y activa tab2 (`fixture-a`). `Ctrl+Q` sale 0 y `session.txt` guarda
  solo las 2 pestañas http(s)/file (`active=0`, sin `jupiter://` ni `data:`).
- **Reinicio `--restore-session`:** `window_ready ... tabs=2 restore_session=true`,
  `session_restore tabs=2 active=0`; se reabren file A y HTTP C con títulos/`Complete`,
  activa la 1 (`fixture-a`). `Ctrl+T` abre tab 3 `jupiter://newtab` con la config
  persistida (`blue/ocean/duckduckgo`, `#3f8cff`, `#06111a`); `jupiter://settings`
  persiste `blue/ocean/duckduckgo`; `jupiter://bookmarks` sigue mostrando C;
  `jupiter://history` conserva B y C de la sesión anterior. Al salir `Ctrl+Q` (activa
  interna) `session.txt` queda `tabs=2 active=1` (remapeo documentado), salida 0 y 0
  huérfanos.
- Logs y resultados: `s2/results-s2b/{s2b,s2b-mp}.result.json`,
  `results-s2b/measure-newtab*.result.json`, `results-s2b/*.metrics.json`,
  `results-s2b/build.json`, `results-s2b/_summary.json`; logs `*.log` locales (ignorados).

## 5. Mediciones (`jupiter://newtab` con `jupiter-core`)

Protocolo: `scripts/smoke_s2b.py --scenario measure-newtab[-mp] --measure-repeats 2`
→ Xvfb 1280×800 aislado, ventana 1024×768, `LIBGL_ALWAYS_SOFTWARE=1` (llvmpipe),
arranque sin URL en `jupiter://newtab` (render de `jupiter-core`), `--exit-after-seconds 12`;
2 s de espera tras `load Complete` y ventana de 4 s con `scripts/measure.py`; dos
repeticiones independientes por modo (`.metrics.json` y `*-rep2.metrics.json`).

| Escenario S2b | Procesos | Hilos | PSS | RSS sumado | Privada | Compartida limpia | CPU (% 1 núcleo) | Arranque (window_ready / load Complete) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `jupiter://newtab` core canónico | 1 | 47 | **257,02 MiB** | 287,57 MiB | 236,25 MiB | 51,32 MiB | **0,0 %** | 0,175 s / 0,225 s |
| `jupiter://newtab` core repetición | 1 | 47 | **254,87 MiB** | 285,41 MiB | 234,12 MiB | 51,29 MiB | **0,0 %** | 0,172 s / 0,244 s |
| `jupiter://newtab` core `--multiprocess` canónico | 2 | 54 | **261,40 MiB** | 312,03 MiB | 224,27 MiB | 87,76 MiB | **3,98 %*** | 0,180 s / 0,240 s |
| `jupiter://newtab` core `--multiprocess` repetición | 2 | 54 | **261,44 MiB** | 311,55 MiB | 224,88 MiB | 86,67 MiB | **0,0 %*** | 0,185 s / 0,242 s |

\* CPU Xvfb ruidosa: la repetición 1 de `--multiprocess` marcó 3,98 % y la 2 dio 0,0 %
(en una pasada previa ambas dieron 0,0 %); en mono ambas 0,0 %. La ventana de 4 s puede
capturar ticks de arranque/limpieza; no interpretar como coste sostenido.

- **Comparado con S2a (misma máquina/Xvfb/protocolo):** mono PSS 241,02 → **257,02 MiB**
  (+16,00 MiB, +6,6 %), privada 227,59 → 236,25 MiB (+8,66), RSS 280,62 → 287,57 MiB,
  hilos 47 y CPU 0,0 % iguales; mp PSS 244,99 → **261,40 MiB** (+16,41 MiB, +6,7 %),
  privada 215,18 → 224,27 MiB (+9,09), RSS 304,69 → 312,03 MiB, 2 procesos/54 hilos y CPU
  0–3,98 % ruidosa. El sobrecoste (~+16 MiB PSS en ambas variantes) es coherente con el
  binario +1,82 MiB y el núcleo ampliado enlazado/recursos de `jupiter-core` (~filtros
  integrados, `ureq`/`ring`/`image` ya en el binario y página newtab compartida más rica
  en DOM/CSS/JS/widgets que la plantilla mínima de S2a), no con un proceso extra ni más
  hilos (1/47 mono, 2/54 mp).
- Arranque: `window_ready` 0,172–0,175 s / `load Complete` 0,225–0,244 s en mono y
  0,180–0,185 s / 0,240–0,242 s en mp en la pasada final; en una pasada previa mono midió
  0,228–0,548 / 0,261–0,684 s (arranque Xvfb/disco ruidoso). PSS entre pasadas:
  mono 254,87–259,15 MiB, mp 260,03–265,80 MiB (~±2–6 MiB).
- Sigue sin ser comparable 1:1 con CEF (sin medios/GPU real, Xvfb llvmpipe, página
  interna, sin chrome persistente).

## 6. Limitaciones y siguiente paso (S2c/S3)

- **Escudos:** la página `jupiter://shields` renderiza con `shields_page` y sincroniza estado/
  allowlist/filtros con `config.txt`, pero **no hay bloqueo real de peticiones** en Servo
  (falta interceptar red/subrecursos y la inyección cosmética/scriptlets en páginas; la lista
  básica integrada se carga sin red y no se llama a `start_lists_update`).
- **Descargas:** `jupiter://downloads` renderiza con el formato compartido y
  `downloads::list()` vacío, pero falta el handler nativo de descargas de Servo
  (`downloads::begin_download`/`update_download`).
- **Contraseñas/perfiles/updates:** las páginas existen y usan los módulos puros, pero la
  importación CSV/marcadores requiere diálogo nativo (no implementado), cambiar de perfil
  requiere relanzar el proceso (se guarda `profiles.txt` y se emite `profile_restart
  pending=true`, sin relanzar) y la instalación de actualizaciones nativa queda para CEF.
- **Paleta:** renderiza pestañas reales como `TabItem`, acciones, marcadores e historial; las
  acciones de navegación y `go` funcionan con clic/JS, pero activar/cerrar pestaña o abrir
  nueva pestaña desde la paleta y alternar la barra de marcadores quedan pendientes (el shell
  no tiene barra persistente; se documenta `S2B_PALETTE_UNSUPPORTED`).
- **`page_state`/Memory Saver, chrome persistente, animación/timers y popups:** siguen
  pendientes para S2c; la barra de dirección es overlay `data:` y no hay pestañas clicables.
  No hay `EngineBackend` común ni matriz de webs reales (S3), ni medios/GPU real/Windows; la
  comparación con CEF no es 1:1.
- **Siguiente paso S2c:** bloqueo real de Escudos (red/subrecursos), descargas nativas,
  `page_state`/Memory Saver con `jupiter://`, chrome persistente mínimo (pestañas/botones) y
  ejecución real de acciones de paleta; después S3 (matriz de compatibilidad web).
