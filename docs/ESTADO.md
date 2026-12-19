# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable está en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/fase8a-paleta-ctrl-k` (Fase 8a, entrega 1: paleta `Ctrl+K`;
  ver `git log -1` en `master`). Antes: `ddeb450` (arranque dormido + favicons).

## Bloque en rama: Memory Saver v3
Rama `feat/memory-saver-v3-gabriel-linux` (base `master` = `1643179`). **60 pruebas unitarias**
pasan y compila release Linux sin warnings (**pendiente Windows/MSVC**). Incluye:
- **`page_state.rs`** (nuevo): script de snapshot de formularios/scroll antes de dormir (emite
  `__JUPITER_SLEEP_STATE__:<json>` por consola, excluye `password`, `file` y `hidden`, máx.
  120 controles/32 KB) y script de restauración con `JSON.parse` sobre cadena escapada tras
  `on_load_end`; `sanitize_snapshot`.
- **`config.rs`**: `sleep_never` (dominios y subdominios exentos del sueño automático;
  `url_in_domains`), `<data_dir>/paging.bin` gzip único (`JPG1` + `[id u32][len u32][texto]`
  por registro; lee formato antiguo `paging/tab-<id>.page` gzip/plano), snapshot en última
  línea `#snapshot:<json>`; `clear_pages()`.
- **`browser.rs`**: `sleep_tab` pide snapshot con timeout 450 ms; `on_sleep_snapshot` completa;
  `finish_sleep` escribe `paging.bin` con snapshot, cierra renderer, incrementa `sleeps` y mide
  RAM liberada (PSS total de procesos a 0,5/1,2 s, o variación de RAM disponible); cancela
  sueño pendiente si el usuario activa la pestaña; `sleep_tick` respeta `sleep_never` y
  `sleep_pending`; `wake_tab` lee snapshot y se restaura en `TabLoadHandler::on_load_end`.
- **`memory.rs`**: `total_footprint_mb()` (suma PSS `/proc/*/smaps_rollup` en Linux; `None`
  fuera), `indicator_text()` (`◌ N · ~X MB`).
- **`native_ui.rs`/`state.rs`**: botón nativo `memory_btn` en la barra (abre Ajustes; tooltip
  con pestañas dormidas y RAM estimada); `AppState.sleeps/freed_mb/measuring_freed`.
- **`settings.rs`**: card Memory Saver con chips de `sleep_never` (quitar) y formulario
  “Añadir sitio” (`action=.../set`, `sleep_never_add`/`sleep_never_remove`, percent-decode).
- **Medición Linux/Xvfb** (release): 3 pestañas despiertas 9 procs / 503,7 MiB PSS / 338,9
  privada → 2 dormidas 7 procs / 462,6 MiB PSS / 316,3 privada (−41,1 MiB PSS) y 0,60 % CPU de
  un núcleo en reposo. En vivo: `sleep_never=localhost` bloqueó el sueño (2 páginas/10 s, sin
  `paging.bin`); Ajustes añadió `example.com` y quitó `localhost`; al quitar durmieron form +
  newtab al siguiente tick (1 página; `paging.bin` 277 B gzip; sin carpeta `paging/`); snapshot
  con nombre/notas/scroll/select y **sin** contraseña ni hidden; Ctrl+Tab restauró controles y
  scroll. Indicador capturado `◌ 2 · ~22 MB` (estimación conservadora; ΔPSS externo 41,1 MiB).
- **Documentación**: README, `CONTRIBUTING.md` (config y formato `paging.bin`), `docs/MAPA.md`,
  `docs/BENCHMARK.md` y captura `docs/capturas/despues-memory-saver-v3.png`.

## Bloque cerrado: Fase 8a (entrega 1) — paleta de comandos `Ctrl+K`
Compila release en Windows/Victus y **54 pruebas unitarias** pasan (`scripts\build.cmd test
--release`). Incluye:
- **`src/palette.rs`** (nuevo): página interna HTML autocontenida (`data:`), título `Paleta`,
  centrada con la estética de `page_theme.rs`. Secciones: **Pestañas abiertas** (con pastillas
  «Anterior» y «◌ Dormida»), **Acciones** (Nueva pestaña, Historial, Marcadores, Escudos, Ajustes,
  Alternar barra de marcadores, Cerrar paleta), **Marcadores** (40 recientes, invertidos) e
  **Historial reciente** (40 sin duplicados). Filtro en JS normalizando acentos; navegación
  ↑/↓/Enter/Esc y clic; contador de resultados. Fila dinámica «Abrir URL» / «Buscar «texto» en
  <motor>» que envía `action=go&q=…`.
- **`parse_action`** (pura, testeada): `activate&tab=id`, `close`, `newtab`, `history`,
  `bookmarks`, `settings`, `shields`, `bookmarks-bar`, `go&q=…` (percent-decode).
- **Rust** (`shortcuts.rs`, `browser.rs`, `client.rs`, `main.rs`):
  - `Ctrl+K` → `Command::Palette` → `browser::open_palette()`; si la pestaña activa ya es
    `Paleta` solo devuelve el foco; si no, abre pestaña nueva con `palette::page_url()`.
  - En `TabRequestHandler::on_before_browse`, las URLs `https://jupiter.invalid/palette?...` se
    interceptan (devolver 1) y se encolan con `post_task(ThreadId::UI)` (`PaletteTask`) para:
    activar/despertar otra pestaña y cerrar la paleta, cerrar la paleta (si era la última abre
    nueva pestaña), navegar la pestaña de la paleta (`navigate_tab`) a nueva pestaña/historial/
    marcadores/ajustes/Escudos o a `state::normalize_input(q)`, o alternar barra de marcadores y
    cerrar.
- **Documentación**: README (atajo, feature, estructura, tabla de rendimiento y fallo CEF #14),
  `docs/MAPA.md` y `docs/BENCHMARK.md`.
- **Medición** (reposo, nueva pestaña, 15 s): 5 procesos / 320 MiB WS / 217 MiB privada /
  0,02 núcleo (GPU 97 MiB; rango habitual 293–322 MiB, sin procesos extra). En vivo: Ctrl+K,
  Ctrl+K sin duplicar, filtro «ajustes» + Enter → Ajustes, Esc → vuelve a Ajustes, «127.0.0.1:8765/b»
  + Enter → Página B, y activar la pestaña dormida «localhost» la despierta. Capturas
  `docs/capturas/despues-paleta-ctrl-k.png` y `docs/capturas/despues-paleta-filtro.png`.

## Bloques anteriores (ya en `master`)
- **Arranque dormido + favicons** (`ddeb450`, PR #6): pestañas de fondo restauradas sin
  `BrowserView` y favicons descargados/decodificados a 16/32 px; 50 tests; 4 pestañas 8/477 MiB
  → 5/278 MiB.
- **Fase 7b** (`6282e75`, PR #5): cosméticos, scriptlets y avisos de cookies; 45 tests.
- **Fase 7a** (`daa20ab`, PR #4): Escudos por sitio, allowlist persistente, stats globales/sitio
  por tipo, página de Escudos y fix de origen en `ResourceRequestHandler`; 43 tests.
- **Rediseño visual CEF Views** (`cf7c81a`): barra nativa, DWM oscuro/esquinas Win11, páginas
  internas con `page_theme.rs` y capturas antes/después.
- **Memory Saver v2 / Fase 6** (`ce19fc5`, PR #2): audio-aware, LRU, gzip, autocompletado, Ctrl+F,
  ajustes; 37 tests.
- **Spike egui + CEF OSR** descartado (rama `experiments/egui-shell`, no mergeada): 334 MiB vs
  293 en reposo y 0,84 vs 0,23–0,25 núcleo en YouTube 4K.

## Siguiente bloque propuesto (Fase 8a, entregas 2+)
- **Validar en Windows/Victus**: Memory Saver v3 (indicador/teclado) y las ramas abiertas
  (widgets/temas/Mica #8, DevTools #9, juegos #10).
- **Inicio con widgets** (PR #8): página de nueva pestaña con reloj, Pomodoro, sonidos locales,
  accesos rápidos y fondos; temas/acento/Mica.
- Después Fase 8b (clima opcional, WebView2 Windows, juegos offline/Doom, updater e instaladores)
  y laboratorio Servo (`docs/PLAN-RAMAS.md` en su PR).

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con la Fase 8a (inicio con widgets y
> temas) o el bloque que priorice Gabriel.
