# Estado actual y cómo retomar — Jupiter Rust

> Este archivo es la memoria corta del desarrollo en curso. Se actualiza en **cada commit**
> (o al cerrar sesión). Lo estable vive en `master`; lo que esté a medias vive en una rama.

## Último punto estable
- `master` = `6ce5905` (Fase 5 + inicio Fase 6 del PR #1 + scripts `scripts/bench.ps1` / `bench.sh`).
- `master` compila release en Windows y la app arranca en 5 procesos / ~300 MB.

## En curso (rama `feat/memory-saver-v2-fase6`)
Objetivo: **Memory Saver v2 + resto de Fase 6 + benchmark**.
Plan acordado con Gabriel:
1. Memory Saver v2:
   - No dormir pestañas con audio/vídeo reproduciendo (`media_playing`, marcador `♪`).
   - Dormir por presión de memoria: si RAM libre < `min_free_mb` (512 por defecto; 0 = no),
     dormir la pestaña elegible menos usada (LRU), una por tick de 5 s.
   - Paginación comprimida con gzip (`flate2`, ya en Cargo.lock); sigue leyendo el formato
     de texto viejo. Archivo `paging/tab-<id>.page`.
2. Fase 6 restante:
   - Autocompletado de la barra: historial + marcadores (`autocomplete.rs`, panel nativo).
   - Búsqueda en página Ctrl+F (`FindHandler` + barrita nativa).
   - Página de ajustes Ctrl+, (`settings.rs` + acciones `https://jupiter.invalid/set?...`
     interceptadas en `on_before_browse`): Memory Saver, buscador, Escudos, barra de marcadores,
     tema de páginas internas (aurora / negro OLED).
   - Persistencia de Escudos (`shields_enabled`) y buscador (`search_engine`).
3. Benchmark con `scripts/bench.ps1` (reposo, 3 pestañas con 2 dormidas, YouTube) y anotar
   en `docs/MAPA.md` + `docs/BENCHMARK.md`; actualizar `README.md`.

### Hecho en la rama (aún SIN compilar)
- `Cargo.toml`: dependencia directa `flate2 = "1"`.
- `src/config.rs`: campos nuevos (`min_free_mb`, `search_engine`, `shields_enabled`, `page_theme`),
  `parse_config`/`format_config`, `encode_page`/`decode_page` (gzip + compatibilidad texto plano),
  tests.
- `src/memory.rs` (nuevo): RAM disponible (Win32 `GlobalMemoryStatusEx`, Linux `/proc/meminfo`),
  `lru_order`, `under_pressure`, tests.
- `src/autocomplete.rs` (nuevo): sugerencias historial+marcadores con puntuación, tests.
- `src/settings.rs` (nuevo): HTML de ajustes + `handle_action`/`apply_query_to`, tests.
- `src/shields.rs`: `Shields::new(enabled)` y `set_enabled`.
- `src/state.rs`: `Tab.media_playing`, campos de sugerencias/find en `NativeUi`,
  `find_count`/`find_ordinal` en `AppState`, tema `black` en `html_data_url`,
  `normalize_input` con buscador configurable (`normalize_input_with_search`), tests.
- `src/icons.rs`: icono `Gear`.
- `src/shortcuts.rs`: Ctrl+F (`Find`) y Ctrl+, (`Settings`), tests.
- `src/browser.rs`: init con Escudos configurados, `sleep_tick` con audio-aware + LRU,
  `update_tab_media`, `accept_suggestion`, `open_settings`, `toggle_shields`, `open_find`,
  `find_update`, `find_next`, `on_find_result`, `close_find`, cierre de sugerencias/find al
  cambiar pestaña/foco, `navigate_from_input` cierra sugerencias.

### Falta para que compile (continuar aquí)
- `src/native_ui.rs`: panel de sugerencias (`suggest_panel`, botones, altura dinámica),
  barra de búsqueda (`find_bar`, input, label, botones), botón de ajustes, `Action`s nuevos,
  `AddressDelegate` (Down/Up/Enter/Esc + `on_after_user_action` -> `browser::update_suggestions`),
  `FindDelegate`, funciones públicas que usa `browser.rs`:
  `close_suggestions()`, `update_suggestions(&str)`, `show_find_bar()`, `hide_find_bar()`,
  `refresh_find_label()`, `find_query() -> String`.
- `src/client.rs`: `TabDisplayHandler::on_console_message` (prefijo `__JUPITER_MEDIA__:` ->
  `browser::update_tab_media`), `TabFindHandler` (`on_find_result`), `TabRequestHandler`
  (`on_before_browse` intercepta `settings::ACTION_PREFIX` -> `settings::handle_action` y
  recarga la página de ajustes), `TabClient::find_handler`.
- `src/app.rs`: inyectar `MEDIA_WATCH_SCRIPT` en `on_context_created` del marco principal
  (reporta por `console.log('__JUPITER_MEDIA__:1|0')` si hay `<video>/<audio>` reproduciendo).
- `src/main.rs`: `mod autocomplete; mod memory; mod settings;`.
- `src/native_ui.rs`: `Ajustes` -> `browser::open_settings`; Escudos -> `browser::toggle_shields`;
  marcar en `tab_label` el estado `♪` (reproduciendo) y colores.

### Después de compilar
- `cargo test` (unitarias de config/memory/autocomplete/settings/state/shortcuts/history/bookmarks).
- Compilar release (cerrar app antes): `scripts\build.cmd build --release`.
- Probar: Ctrl+, (ajustes y toggles), Ctrl+F, autocompletado con historial/marcadores,
  audio-aware durmiendo pestañas, presión de memoria simulando umbral alto, página comprimida
  (verificar gzip en `paging/`), cierre limpio.
- Benchmark `scripts\bench.ps1` (reposo / 3 pestañas con 2 dormidas / YouTube 4K si se puede)
  y anotar en `docs/MAPA.md` y `docs/BENCHMARK.md`.
- Actualizar `README.md` (nuevas funciones, config, estructura, Qué falta) y `docs/MAPA.md`.
- Commit + push; abrir PR de la rama a `master` y mergear.

## Siguiente bloque acordado: rediseño de interfaz (egui + CEF OSR, medido)
- Objetivo: look moderno estilo OpenCode / ytm-rs (referencia ytm-rs = Rust + egui + rodio).
- Enlaces de docs/MCP e instrucciones guardados en **`docs/UI-EGUI.md`**.
- Plan: spike en rama `experiments/egui-shell` con eframe/egui 0.38 + CEF OSR + `modern-egui`;
  medir RAM/CPU/YouTube 4K; si no mejora/iguala CEF Views, quedarse con CEF Views + pulir
  páginas internas y barra nativa.

## Cómo retomar en una sesión nueva (copiar/pegar)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `feat/memory-saver-v2-fase6`).
> Lee `docs/ESTADO.md`, `CONTRIBUTING.md`, `docs/MAPA.md` y `git status` + `git log -3`.
> Sigue exactamente por "Falta para que compile" de `docs/ESTADO.md`; luego compila, prueba,
> mide, actualiza docs y commit/push. No tocar `mi-navegador/`. No registrar en SAM Horas.
