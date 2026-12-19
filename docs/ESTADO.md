# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable está en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/fase8a-paleta-ctrl-k` (Fase 8a, entrega 1: paleta `Ctrl+K`;
  ver `git log -1` en `master`). Antes: `ddeb450` (arranque dormido + favicons).
- **Plan vigente**: [`docs/PLAN-RAMAS.md`](PLAN-RAMAS.md) (main CEF + WebView2 Windows +
  laboratorio `experiments/servo-shell`, orden de PRs y puertas de medición).

## En curso / ramas abiertas (2026-12-19)
- **PR #8** `feat/fase8a-widgets-temas-gabriel-linux`: widgets de inicio, acentos/fondos y
  Mica experimental; 61 tests; pendiente validar Windows/Mica/audio.
- **PR #9** `feat/devtools-gabriel-linux`: DevTools F12/Ctrl+Mayús+I/J, «Inspeccionar
  elemento», CDP opt-in (`JUPITER_CDP_PORT`) y fix CEF Views #15; 55 tests; pendiente Windows.
- **PR #10** `feat/juegos-offline-gabriel-linux`: página Juegos offline (2048 + Serpiente) y
  acción en la paleta; 56 tests; pendiente Windows.
- **WIP local** `feat/memory-saver-v3-gabriel-linux`: política `sleep_never` por sitio,
  archivo único `paging.bin`, snapshot de formularios/scroll y indicador de RAM liberada;
  código a medias (guardado en stash mientras se escribía el plan) — siguiente feature a
  terminar y PR.
- **`experiments/servo-shell`**: rama de laboratorio creada con README/plan; sin merge a
  `master`; empezar por S0 (shell mínimo + medición) tras cerrar Memory Saver v3.
- **Docs/plan**: rama `docs/plan-ramas-servo` con `docs/PLAN-RAMAS.md` y este estado.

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
- **Inicio con widgets**: página de nueva pestaña con reloj, Pomodoro, sonidos locales,
  accesos rápidos y fondos (todo Rust/HTML, sin red obligatoria; clima opcional con permiso).
- **Temas/acento/Mica**: ajuste de acento/tema y DWM Mica en Windows; después Fase 8b (juegos
  offline, updater e instaladores) y Memory Saver v3.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con la Fase 8a (inicio con widgets y
> temas) o el bloque que priorice Gabriel.
