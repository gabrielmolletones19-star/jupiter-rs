# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable está en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = `0523dd5` (merge del PR #11: plan de ramas/laboratorio Servo; antes `1643179`
  paleta `Ctrl+K`). Antes: `ddeb450` (arranque dormido + favicons).
- **Plan vigente**: [`docs/PLAN-RAMAS.md`](PLAN-RAMAS.md) (main CEF + WebView2 Windows +
  laboratorio `experiments/servo-shell`, orden de PRs y puertas de medición).

## En curso / ramas abiertas (2026-12-19)
- **PR #8** `feat/fase8a-widgets-temas-gabriel-linux`: widgets de inicio, acentos/fondos y
  Mica experimental; 61 tests; integrando en `master` (validación Windows pendiente).
- **PR #9** `feat/devtools-gabriel-linux`: DevTools F12/Ctrl+Mayús+I/J, «Inspeccionar
  elemento», CDP opt-in (`JUPITER_CDP_PORT`) y fix CEF Views #15; 55 tests.
- **PR #10** `feat/juegos-offline-gabriel-linux`: página Juegos offline (2048 + Serpiente) y
  acción en la paleta; 56 tests.
- **PR #12** `feat/memory-saver-v3-gabriel-linux`: política `sleep_never` por sitio, archivo
  único `paging.bin`, snapshot de formularios/scroll e indicador de RAM liberada; 60 tests.
- **`experiments/servo-shell`**: rama de laboratorio creada con README/plan S0–S4; sin merge a
  `master`; empezar por S0 (shell mínimo + medición) cuando toque.

## Bloque en rama (pendiente de PR/merge): Fase 8a entrega 2 — inicio con widgets + temas
Rama `feat/fase8a-widgets-temas-gabriel-linux` (base `master` `1643179`). Compila release en
Linux sin warnings y **61 pruebas unitarias** pasan (`cargo test --release`). **No se ha compilado
todavía en Windows/MSVC** (el código nuevo de Mica está bajo `cfg(target_os = "windows")`; hay que
pasarlo por Victus y validar visualmente Mica y el audio real). Incluye:
- **`src/newtab.rs`** (nuevo; la página de nueva pestaña sale de `state.rs`): HTML autocontenido
  con buscador (motor configurado) y 6 accesos rápidos; **Reloj** (HH:MM alineado al minuto; clic
  en el reloj muestra/oculta segundos), **Pomodoro** (Enfoque 25 / Descanso 5 / Largo 15,
  iniciar/pausar/reanudar/reiniciar, barra de progreso, campana y ciclo automático), **Sonidos**
  ambientales sintetizados con Web Audio (lluvia, ruido marrón, oleaje, viento; volumen y detener;
  se paran al ocultar la pestaña) y **selector de fondo** (Aurora / Negro OLED / Océano /
  Atardecer). Los fondos se guardan con `https://jupiter.invalid/newtab?bg=...` interceptado en
  `client.rs` y recargando la pestaña. Hook de pruebas `window.__jupiterWidgets`.
- **`src/page_theme.rs`**: paletas `ACCENTS` (violeta, azul, esmeralda, ámbar, rosa) y `BACKGROUNDS`
  (aurora, black, ocean, sunset); `theme_css()` inyecta tokens CSS (`--accent*`, `--bg*`) en todas
  las páginas internas (`page_start_config` / `page_start`) sin tocar red. Se sustituyeron los
  violetas fijos en `settings.rs`, `shields_page.rs`, `palette.rs`, `history.rs` y `newtab.rs`.
- **`src/config.rs`**: nuevas claves `accent=violet|blue|emerald|amber|rose`,
  `page_theme=aurora|black|ocean|sunset`, `mica=0|1`; alias en español y validación;
  `format_config`/`parse_config` con pruebas.
- **Ajustes (`src/settings.rs`)**: nueva tarjeta **Apariencia** (5 acentos, 4 fondos, Mica
  Windows 11 experimental). Aplica y guarda al instante; llama a `native_ui::apply_window_theme()`.
- **Barra nativa (`src/native_ui.rs`)**: el acento configurado colorea pestaña activa, estrella de
  marcador, Escudos y sugerencia seleccionada; `window_background()` deja la ventana transparente
  con Mica en Windows; `apply_window_theme()` reaplica fondo + DWM.
- **Mica (`src/win_chrome.rs`)**: `DWMWA_SYSTEMBACKDROP_TYPE=38` (2 Mica / 1 None) y
  `DWMWA_MICA_EFFECT=1029`, best-effort; en Linux es no-op. Las vistas CEF siguen siendo opacas:
  el efecto real está pendiente de validar en Windows/Victus.
- **Documentación**: README (features, config, estructura, tabla de rendimiento, fallos CEF #15 y
  #16, pendientes), `docs/MAPA.md`, `docs/BENCHMARK.md`, `CONTRIBUTING.md` y este archivo.
- **Medición Linux/Xvfb aislado** (release, reposo, 6 procesos; antes/después con ventana de 10 s):
  `master` 434,5 MiB PSS / 313,9 privada / 3,70 % de un núcleo → **457,2 / 333,3 / 3,00 %**
  (Δ +22,7 MiB PSS y +19,4 privada en el renderer existente, sin procesos extra permanentes).
  El prototipo con segundos cada segundo gastaba 6,3 % de un núcleo en Xvfb; el reloj de minutos
  volvió a 3,0 % (segundos solo al hacer clic). A los 16 s aparece un 7.º proceso transitorio
  idéntico en el baseline (desaparece solo).
- **Validación en vivo por CDP** (Xvfb + perfil temporal): reloj minutos/segundos con clic,
  Pomodoro (cambio de modo, marcha 04:59, pausa, reset), 4 sonidos (alternancia, volumen 55→80 %,
  detener; `AudioContext` creado, en Xvfb `suspended` por falta de dispositivo de audio), fondo
  océano guardado en `config.txt`, Ajustes con acento azul, fondos negro OLED/atardecer, Mica=1,
  restablecer a defaults y nueva pestaña reflejando cada cambio. Capturas:
  `docs/capturas/despues-inicio-widgets.png`, `despues-inicio-acento.png`,
  `despues-ajustes-apariencia.png`.

## Bloques anteriores (ya en `master`)
- **Fase 8a entrega 1 — paleta `Ctrl+K`** (`1643179`, PR #7): `palette.rs`, acciones por
  `jupiter.invalid/palette?...`, filtro, teclado, marcadores/historial; 54 tests; reposo 5 procs /
  320 MB WS / 0,02 núcleo; capturas `despues-paleta-ctrl-k.png` y `despues-paleta-filtro.png`.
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

## Siguiente bloque propuesto (Fase 8 restante)
- **Validar en Windows/Victus** (`gabriel-windows`): compilación release, prueba de Mica en Win11,
  audio real de los sonidos y benchmark de la nueva pestaña (WS/privada/CPU) para completar
  `docs/BENCHMARK.md`.
- **Fase 8 restante**: clima opcional con permiso en el inicio (sin red obligatoria), juegos
  offline, updater/instaladores y Memory Saver v3 (política por sitio, archivo único, formularios).

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master` o la rama del PR
> de Fase 8a entrega 2). Cuenta GitHub personal: `gabrielmolletones19-star` (no preguntar; no
> tocar `mi-navegador/`; no registrar en SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`,
> `CONTRIBUTING.md`, `docs/MAPA.md`, `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con
> la validación Windows del PR de widgets/temas o el bloque que priorice Gabriel.
