# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable vive en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = `6ce5905` (Fase 5 + inicio Fase 6 del PR #1 + scripts `scripts/bench.ps1` / `bench.sh`).

## Rama actual: `feat/memory-saver-v2-fase6` (commit `3649dcf`, pusheada)
Implementado, compilado release limpio y con **37 tests pasando**:
- **Memory Saver v2**:
  - No duerme pestañas reproduciendo audio/vídeo: script inyectado (`app.rs`,
    `MEDIA_WATCH_SCRIPT`) reporta por `console.log('__JUPITER_MEDIA__:1|0')`;
    `TabDisplayHandler::on_console_message` -> `browser::update_tab_media`; marca `♪` en la
    pestaña y se salta en `sleep_tick`.
  - Dormir por presión de memoria (LRU): `src/memory.rs` (`available_mb` Win32/Linux,
    `lru_order`, `under_pressure`). Si RAM libre < `min_free_mb` (512 por defecto; 0 = no),
    duerme la pestaña elegible menos usada, una por tick de 5 s.
  - Paginación comprimida gzip con `flate2` (`config.rs`: `encode_page`/`decode_page`,
    `write_page`/`read_page`); sigue leyendo el formato de texto plano antiguo.
    Probado en vivo: páginas dormidas pesan 66–67 bytes con cabecera `1F 8B`.
- **Fase 6 restante**:
  - Autocompletado barra (`src/autocomplete.rs` + panel nativo en `native_ui.rs`): historial +
    marcadores, ★ para marcadores, flechas arriba/abajo, Enter acepta, clic acepta. Probado.
  - Búsqueda en página Ctrl+F (`FindHandler`, barrita nativa con contador `1 / 2`, botones
    anterior/siguiente/cerrar, Enter/Mayús+Enter/Esc). Probado.
  - Página de ajustes Ctrl+, (`src/settings.rs`, enlaces `https://jupiter.invalid/set?...`
    interceptados en `RequestHandler::on_before_browse`): Memory Saver, tiempo, umbral RAM,
    buscador (Google/DuckDuckGo/Bing), barra de marcadores, tema de páginas internas
    (aurora/negro OLED), Escudos y reset. Probado click real: guarda `config.txt` y recarga.
  - Extras: Escudos persistidos (`shields_enabled`), buscador configurable (`normalize_input`
    usa `search_engine`), icono `Gear`, atajos Ctrl+F y Ctrl+, `tab_label` con `♪`.
- Docs en la rama: `docs/UI-EGUI.md` (plan de rediseño estilo OpenCode/ytm-rs + enlaces de
  docs/MCP egui guardados), este `docs/ESTADO.md`.

### Pendiente para cerrar este bloque (oneshot)
1. **Validar en vivo** audio-aware y LRU (sin tocar la cuenta de trabajo; app real):
   - Audio-aware: abrir vídeo reproduciendo (p.ej. `flower.webm` de MDN o YouTube), cambiar a
     otra pestaña, esperar > `sleep_after_secs` con `sleep_after_secs=5`: la pestaña del vídeo
     debe seguir despierta (`♪` en la barra y target CDP vivo); una pestaña normal de fondo
     debe dormirse.
   - LRU: con `min_free_mb` alto (p.ej. 999999) y varias pestañas de fondo, verificar que se
     duermen de una en una por tick, empezando por la menos usada (usar `JUPITER_OPEN_TABS` o
     pestañas abiertas y anotar cuál cae primero). Restaurar config al terminar.
   - (Nota: SendKeys/ratón fallan si otra ventana tapa la app; comprobar
     `GetForegroundWindow`/título antes de clic; usar CDP para páginas. Cerrar con
     `CloseMainWindow()` y verificar 0 procesos.)
2. **Benchmark** con `scripts\bench.ps1` (Windows):
   - reposo (1 pestaña nueva), 3 pestañas con 2 dormidas (config temporal
     `sleep_after_secs=5`, `JUPITER_OPEN_TABS="https://example.com|https://example.org"`),
     y si se puede YouTube 4K forzado por CDP.
   - Anotar números en `docs/MAPA.md` (tabla historia/fase) y `docs/BENCHMARK.md`
     (sección Windows/Victus) y actualizar README.
3. **Documentación**: actualizar `README.md` (nuevas funciones/config/estructura:
   `autocomplete.rs`, `memory.rs`, `settings.rs`, `flate2`, claves nuevas de `config.txt`,
   quitar de "Qué falta" lo hecho), `docs/MAPA.md` (Fase 6 ✅, backlog RAM actualizado).
   Actualizar `docs/ESTADO.md`.
4. **Commit + push** de la rama; abrir **PR a `master`** y mergear (cuenta personal
   `gabrielmolletones19-star`; sin preguntar). `master` debe quedar compilando.

### Después (siguiente bloque acordado): rediseño visual
- Ver **`docs/UI-EGUI.md`**: objetivo look OpenCode/ytm-rs; spike `experiments/egui-shell` con
  eframe/egui 0.38 + CEF OSR + `modern-egui` 0.3 (ojo: `egui-components` 0.3 usa egui 0.35, no
  0.38); medir RAM/CPU/YouTube 4K antes de migrar; si no, CEF Views + pulir páginas internas.
- Enseñar capturas antes/después a Gabriel al terminar.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `feat/memory-saver-v2-fase6`).
> Cuenta GitHub personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no
> registrar en SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`,
> `docs/MAPA.md`, `docs/BENCHMARK.md`, `git status` y `git log -3`.
> Haz un oneshot: cierra y valida el bloque Memory Saver v2 / Fase 6 (audio-aware, LRU,
> benchmark, actualizar README/MAPA/BENCHMARK, commit/push, PR y merge a `master`), y luego
> arranca el rediseño/spike egui + CEF OSR según `docs/UI-EGUI.md` con mediciones y capturas.
> Avísame del progreso por bloques.
