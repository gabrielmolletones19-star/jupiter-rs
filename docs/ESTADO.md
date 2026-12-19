# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable está en `master`; los experimentos viven en `experiments/...`.

## Último punto estable
- `master` = merge del PR #13 (**Descargas nativas**) sobre el PR #12 (**Memory Saver v3**) +
  documentación consolidada; incluye los PRs #8–#13 (base anterior: PR #7 `Ctrl+K`).
  **73 pruebas unitarias OK** y release Linux sin warnings. **No se ha compilado/probado
  todavía en Windows/MSVC** (Mica, audio real, atajos DevTools, descargas y estimación de RAM en
  Windows quedan pendientes de Victus).
- **Plan vigente**: [`docs/PLAN-RAMAS.md`](PLAN-RAMAS.md) (main CEF + WebView2 Windows +
  laboratorio `experiments/servo-shell`, reglas, hitos y puertas de medición).

## Integrado en `master` (PRs #8–#13, 2026-12-19)
- **#8 — Inicio con widgets, acentos/fondos y Mica** (`newtab.rs`, `page_theme.rs`,
  `config.rs`, `settings.rs`, `native_ui.rs`, `win_chrome.rs`): reloj (minutos; clic = segundos),
  Pomodoro, 4 sonidos Web Audio locales, 6 accesos, fondos aurora/OLED/océano/atardecer,
  5 acentos, tarjeta Apariencia y Mica best-effort Windows (`mica=1`). 61 tests; Linux/Xvfb
  457 MiB PSS / 3,0 % CPU; pendiente audio real/Mica en Victus. Capturas
  `despues-inicio-widgets.png`, `despues-inicio-acento.png`, `despues-ajustes-apariencia.png`.
- **#9 — DevTools integrado + CDP opt-in** (`shortcuts.rs`, `browser.rs`, `client.rs`,
  `main.rs`): F12 / Ctrl+Mayús+I alternan DevTools; Ctrl+Mayús+J abre/enfoca; clic derecho →
  «Inspeccionar elemento» (`panel=elements`); `DevToolsClient` y fix `use_default_window` en
  `on_before_dev_tools_popup` (fallo CEF #15); CDP apagado por defecto (`JUPITER_CDP_PORT`
  opt-in). Linux/Xvfb: cerrado 439,5 MiB PSS → abierto 625,4 MiB PSS (7 procs). Capturas
  `despues-devtools.png`, `despues-menu-inspeccionar.png`.
- **#10 — Juegos offline** (`games.rs`, `palette.rs`, `browser.rs`): 2048 y Serpiente en página
  interna (`Ctrl+K` → Juegos), sin red ni procesos extra; Serpiente pausa su temporizador al
  pausar/cambiar/ocultar. Linux/Xvfb: 6 procs; 2048 idle 0,6 % CPU. Capturas
  `despues-juegos-2048.png`, `despues-juegos-serpiente.png`.
- **#11 — Plan de ramas y laboratorio** (`docs/PLAN-RAMAS.md`, MAPA/ESTADO/README).
- **#12 — Memory Saver v3** (`page_state.rs`, `config.rs`, `browser.rs`, `memory.rs`,
  `native_ui.rs`, `settings.rs`): `sleep_never` por sitio (Ajustes con chips/formulario), archivo
  único `paging.bin` gzip (lee formato antiguo), snapshot de formularios/scroll (sin
  `password`/`file`/`hidden`, `JSON.parse` escapado) y botón nativo `◌ N · ~X MB`. Linux/Xvfb:
  3 pestañas 9 procs / 503,7 MiB PSS → 2 dormidas 7 procs / 462,6 MiB (−41,1) y 0,60 % CPU;
  `paging.bin` 277 B/2 registros; formulario y scroll restaurados. Captura
  `despues-memory-saver-v3.png`. Detalle en `docs/BENCHMARK.md`.
- **#13 — Descargas nativas** (`downloads.rs`, `client.rs`, `native_ui.rs`, `palette.rs`,
  `browser.rs`, `state.rs`): `TabDownloadHandler` (`can_download` → 1, `on_before_download`
  guarda en `~/Downloads` / `%USERPROFILE%\Downloads` sin diálogo, `on_download_updated` lleva
  progreso/estado), nombre saneado/único (` (1)`…), permiso `MULTIPLE_DOWNLOADS` aceptado en
  `TabPermissionHandler`; botón nativo `↓ N` (progreso/tooltip) y página `Descargas` con acción
  `Ctrl+K → Descargas`/`Action::Downloads`. Linux/Xvfb: 3 descargas (duplicado + traversal
  saneado), botón, tooltip y página validados con `xdotool`/CDP; sin procesos extra (7 procs,
  466,2 MiB PSS vs 465,8 en nueva pestaña, 0,9 % CPU). Captura `despues-descargas.png`; fallos
  CEF #18 y #19 en README. Detalle en `docs/BENCHMARK.md`.

## Ramas y laboratorio
- `experiments/servo-shell` (creada y subida, **sin merge**): README con línea base CEF a batir,
  hitos S0–S4 (shell mínimo/medición, navegación, núcleo Rust compartido, matriz de webs,
  medios/GPU) y riesgos. Servo sigue activo (v0.9.0 dic-2026); Verso archivado; SpiderMonkey C++;
  política upstream “No AI”. Próximo hito: **S0**.
- `experiments/egui-shell` (antigua): spike OSR descartado por RAM/CPU en 4K.
- Ramas `feat/...` de #8–#13 ya mergeadas; se pueden borrar en remoto cuando se quiera.

## Siguiente bloque propuesto
1. **Validar en Windows/Victus** (`gabriel-windows`): `scripts\build.cmd test --release` sobre
   `master`, Mica en Win11, audio real, teclado DevTools/inspección, indicador de RAM de MSv3 y
   descargas (`%USERPROFILE%\Downloads`, nombre único y permisos de descargas múltiples).
2. **Main CEF**: capa de motor agnóstica (`EngineBackend` con backend CEF actual), ajustes de
   procesos/GPU medidos y PoC **WebView2** en Windows (runtime compartido; solo Windows).
3. **Laboratorio Servo**: hito S0 en `experiments/servo-shell` (Servo 0.9.x + shell mínimo +
   primera medición) sin tocar `master`.
4. Fase 8 restante: clima opcional con permiso, updater/instaladores y Doom offline.

## Bloques anteriores (ya en `master`)
- **Fase 8a-1 — paleta `Ctrl+K`** (PR #7): página con pestañas/acciones/marcadores/historial,
  filtro sin acentos, teclado y Abrir URL/Buscar; 54 tests; capturas `despues-paleta-*.png`.
- **Arranque dormido + favicons** (PR #6): pestañas de fondo nacen dormidas; favicons 16/32 px;
  4 pestañas 8/477 MiB → 5/278 MiB.
- **Fase 7b** (PR #5): cosméticos, scriptlets y avisos de cookies; 45 tests.
- **Fase 7a** (PR #4): Escudos por sitio, allowlist, stats por tipo y página de Escudos; 43 tests.
- **Rediseño visual CEF Views**: barra nativa oscura, DWM Win11 y páginas internas con
  `page_theme.rs`.
- **Memory Saver v2 / Fase 6** (PR #2): audio-aware, LRU, gzip, autocompletado, Ctrl+F,
  ajustes; 37 tests.
- **Spike egui + CEF OSR** descartado: 334 MiB vs 293 en reposo; 0,84 vs 0,24 núcleo en 4K.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/PLAN-RAMAS.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con la validación Windows de
> `master`, la capa de motor agnóstica/WebView2 o el hito S0 de `experiments/servo-shell`.
