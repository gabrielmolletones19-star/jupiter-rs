# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable está en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/fase8a-paleta-ctrl-k` (Fase 8a, entrega 1: paleta `Ctrl+K`;
  ver `git log -1` en `master`). Antes: `ddeb450` (arranque dormido + favicons).

## Bloque en rama: DevTools integrado + CDP opt-in
Rama `feat/devtools-gabriel-linux` (base `master` = `1643179`). **55 pruebas unitarias** pasan y
compila release en Linux sin warnings (**pendiente compilar/probar en Windows/MSVC**; código de
atajos de teclado tiene variantes `cfg` por plataforma). Incluye:
- **Atajos** (`shortcuts.rs` → `browser.rs`): `F12` y `Ctrl+Mayús+I` alternan DevTools de la
  pestaña activa (`BrowserHost::show_dev_tools` / `close_dev_tools` / `has_dev_tools`);
  `Ctrl+Mayús+J` abre o enfoca DevTools (la pestaña Console está dentro de DevTools; CEF no
  permite elegir panel al abrir).
- **«Inspeccionar elemento»** (`client.rs` `TabContextMenuHandler`): añade separador + ítem con
  id propio 26500 al menú estándar de CEF; al pulsarlo llama `show_dev_tools` con
  `Point{x,y}` del clic y DevTools abre en `panel=elements`.
- **`DevToolsClient`** (`client.rs`): cliente mínimo para la ventana propia de DevTools con
  `do_close = 1` y `DevToolsKeyboardHandler` (con foco en DevTools, F12 / Ctrl+Mayús+I la cierra y
  Ctrl+Mayús+J no anida otra ventana). En `TabLifeSpanHandler` se implementó
  `on_before_dev_tools_popup` con `use_default_window = true` para evitar el crash de
  `CefBrowserPlatformDelegateChromeViews::NotifyBrowserCreated` (CEF intentaba popup
  Views-hosted sin `BrowserView`); pasar un cliente no nulo también es obligatorio en CEF Views
  (si no: “Creating a chrome browser without a client”). Documentado como fallo CEF #15.
- **CDP apagado por defecto** (`main.rs`): `remote_debugging_port` queda en 0 salvo que se defina
  `JUPITER_CDP_PORT` con un puerto > 0 (antes 9222 estaba abierto siempre). Verificado: sin la
  variable los puertos 9222/9342 están cerrados y DevTools integrado funciona igual.
- **Medición Linux/Xvfb aislado** (release, reposo): DevTools cerrado 6 procs / 439,5 MiB PSS /
  314,1 privada / 4,0 % de un núcleo; abierto 7 procs / 625,4 PSS / 456,4 privada / 1,4 % CPU;
  tras cerrarlo vuelve a 6 procs (504,1 MiB PSS inmediato; el frontend deja caché y no se fuerza
  GC). En vivo con `xdotool` dentro de Xvfb: F12 abre/cierra, Ctrl+Mayús+I abre/cierra (también
  con foco en DevTools), Ctrl+Mayús+J abre y no anida, clic derecho → End+Enter abre con
  `panel=elements`, app viva en todos los casos. Capturas `docs/capturas/despues-devtools.png` y
  `despues-menu-inspeccionar.png`.
- **Documentación**: README (atajos, feature, CDP opt-in, fallo CEF #15), `docs/MAPA.md` y
  `docs/BENCHMARK.md`.

> Nota: el PR #8 (`feat/fase8a-widgets-temas-gabriel-linux`: inicio con widgets + acentos/fondos
> + Mica) sigue abierto en paralelo, pendiente de validación Windows/Mica; tocará resolver
> conflictos de docs al integrar el segundo.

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
- **Validar en Windows/Victus** (`gabriel-windows`): compilar y probar las ramas abiertas
  (`feat/devtools-gabriel-linux` y `feat/fase8a-widgets-temas-gabriel-linux`: Mica, audio).
- **Inicio con widgets** (PR #8): página de nueva pestaña con reloj, Pomodoro, sonidos locales,
  accesos rápidos y fondos; temas/acento/Mica.
- Después Fase 8b (clima opcional, juegos offline, updater e instaladores) y Memory Saver v3.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con la Fase 8a (inicio con widgets y
> temas) o el bloque que priorice Gabriel.
