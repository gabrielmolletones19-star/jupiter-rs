# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable está en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/fase8a-paleta-ctrl-k` (Fase 8a, entrega 1: paleta `Ctrl+K`;
  ver `git log -1` en `master`). Antes: `ddeb450` (arranque dormido + favicons).

## Bloque en rama: Juegos offline (2048 + Serpiente)
Rama `feat/juegos-offline-gabriel-linux` (base `master` = `1643179`). **56 pruebas unitarias**
pasan y compila release en Linux sin warnings (**pendiente compilar en Windows/MSVC**). Incluye:
- **`src/games.rs`** (nuevo): página interna HTML/CSS/JS autocontenida (`data:`) con dos juegos:
  - **2048**: tablero 4×4, flechas/WASD, puntos y récord de sesión, «Nuevo juego», detección de
    victoria (2048) y fin de partida; lógica `slideLine` + `hasMoves2048` dirigida por eventos.
  - **Serpiente**: canvas 20×20 (420 px lógicos), flechas/WASD, Espacio pausa/reanuda, reiniciar,
    comida y colisiones; el temporizador (`setInterval` 130 ms) solo existe mientras corre y se
    detiene al pausar, terminar, cambiar de juego o pasar la pestaña a segundo plano.
  - Pestañas 2048/Serpiente, estética `page_theme.rs`, sin red ni recursos externos; hook de solo
    lectura `window.__jupiterGames` para pruebas.
- **Paleta/browser**: `Action::Games` (`action=games`), entrada «Juegos» en `palette.rs` (icono
  mando) y `run_palette_action` navega la pestaña de la paleta a `games::page_url()`.
- **Medición Linux/Xvfb** (release, 6 procesos siempre): nueva pestaña 448,8 MiB PSS / 323,1
  privada / 4,0 % de un núcleo → página Juegos (2048 idle) 459,5 / 333,2 / **0,6 %** → Serpiente
  pausada 480,3 / 353,3 / **0,5 %**. Sin procesos extra; CPU baja porque no hay temporizador y la
  nueva pestaña tiene el cursor parpadeando en el buscador bajo Xvfb.
- **Validación en vivo** (Xvfb + `xdotool`/CDP): `Ctrl+K` → «juegos» → Enter abre `Juegos`;
  flechas reales en 2048 (puntos 28), 200 movimientos lógicos sin errores (puntos 368, récord
  3096), «Nuevo juego» deja 2 fichas; Serpiente inicia, gira con Down/Left, Espacio pausa
  («Reanudar»/«En pausa»), reanuda y al cambiar a 2048 queda pausada. Capturas
  `docs/capturas/despues-juegos-2048.png` y `despues-juegos-serpiente.png`.
- **Documentación**: README (feature, estructura, paleta), `docs/MAPA.md`, `docs/BENCHMARK.md`.

> Nota: hay dos PRs abiertos en paralelo (#8 widgets/temas+Mica y #9 DevTools+CDP opt-in). Al
> integrar el segundo habrá que resolver conflictos de docs; este bloque es independiente.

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
- **Validar en Windows/Victus** (`gabriel-windows`): compilar/probar las ramas abiertas
  (`feat/devtools-gabriel-linux`, `feat/fase8a-widgets-temas-gabriel-linux`,
  `feat/juegos-offline-gabriel-linux`).
- **Inicio con widgets** (PR #8): página de nueva pestaña con reloj, Pomodoro, sonidos locales,
  accesos rápidos y fondos; temas/acento/Mica.
- Después Fase 8b (clima opcional, Doom/descargas, updater e instaladores) y Memory Saver v3.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con la Fase 8a (inicio con widgets y
> temas) o el bloque que priorice Gabriel.
