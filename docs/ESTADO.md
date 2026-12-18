# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable vive en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/memory-saver-v2-fase6` (Fase 6 + Memory Saver v2 cerrados;
  ver `git log -1` en `master`). Antes: `6ce5905` (Fase 5 + inicio Fase 6 + scripts de benchmark).

## Bloque cerrado: Memory Saver v2 / Fase 6 (`feat/memory-saver-v2-fase6`)
Compila release en Windows/Victus, **37 pruebas unitarias** (`scripts\build.cmd test --release`).
Incluye:
- **Memory Saver v2**:
  - **Audio-aware**: script inyectado (`MEDIA_WATCH_SCRIPT` en `app.rs`) reporta por
    `console.log('__JUPITER_MEDIA__:1|0')`; `TabDisplayHandler::on_console_message` llama a
    `browser::update_tab_media`; marca `♪` en la pestaña y `sleep_tick` no la duerme mientras
    reproduce.
  - **Dormir por presión de memoria (LRU)**: `src/memory.rs` (`available_mb` Win32/Linux,
    `lru_order`, `under_pressure`). Si la RAM libre < `min_free_mb` (512 por defecto; 0 = no),
    duerme la pestaña elegible menos usada, una por tick de 5 s.
  - **Paginación gzip** con `flate2` (`config.rs`: `encode_page`/`decode_page`,
    `write_page`/`read_page`); sigue leyendo el formato de texto plano antiguo.
- **Fase 6 completa**:
  - Autocompletado de barra (`src/autocomplete.rs` + panel nativo): historial + marcadores, ★,
    flechas arriba/abajo, Enter/clic acepta, buscador configurable (Google/DuckDuckGo/Bing).
  - Búsqueda en página Ctrl+F (`FindHandler`, barra nativa con contador, anterior/siguiente,
    Enter/Mayús+Enter/Esc).
  - Página de ajustes Ctrl+, (`src/settings.rs`; enlaces `https://jupiter.invalid/set?...`
    interceptados en `RequestHandler::on_before_browse`): Memory Saver, tiempo, umbral RAM,
    buscador, barra de marcadores, tema de páginas (aurora/negro OLED), Escudos y reset.
  - Extras: `shields_enabled`, `page_theme`, icono `Gear`, atajos Ctrl+F y Ctrl+, `♪` en
    `tab_label`.

### Validación en vivo (Windows/Victus, release)
- **Audio-aware**: `flower.webm` en bucle, `sleep_after_secs=5`, `min_free_mb=0`; a los 9 s la
  pestaña del vídeo seguía despierta (`♪` visible en captura y target CDP vivo) mientras
  `example.org` se durmió en `tab-3.page` (66 B, gzip).
- **LRU**: `min_free_mb=999999`, `sleep_after_secs=0`, 3 pestañas de fondo abiertas con
  `JUPITER_OPEN_TABS`; cayeron una por tick de 5 s (`tab-2` a t=10 s, `tab-3` a t=15 s,
  `tab-4` a t=20 s; empate de inactividad resuelto por id).
- Configuración original de `%LOCALAPPDATA%\JupiterRust\config.txt` restaurada y app cerrada
  con 0 procesos.

### Benchmark (Windows/Victus, release; `scripts\bench.ps1`)
| Escenario | Procesos | WS | Privada | CPU (núcleo) |
|---|---:|---:|---:|---:|
| Reposo, 1 pestaña nueva | 5 | 293 MiB | 184 MiB | 0,02 |
| 3 pestañas despiertas | 7 | 419 MiB | 248 MiB | 0,01 |
| 3 pestañas, 2 dormidas (gzip 66–67 B) | 5 | 306 MiB | 189 MiB | 0,02 |
| YouTube 4K60 AV1 forzado por CDP | 7 | 1289–1295 MiB | 1137–1148 MiB | 0,23–0,25 |

- Decodificación HW en Windows confirmada: `mediaCapabilities` AV1 4K `powerEfficient=true`,
  `smooth=true`; VP9 4K `powerEfficient=false`; H.264 `supported=false`.
- `scripts\bench.ps1` corregido: BOM UTF-8 para Windows PowerShell 5.1 y detalle de CPU por
  proceso (clave `[int]` del PID).
- Detalle en `docs/BENCHMARK.md` (secciones Linux y Windows) y `docs/MAPA.md`.

## Siguiente bloque: rediseño visual / spike egui + CEF OSR
- Ver **`docs/UI-EGUI.md`**: objetivo look OpenCode/ytm-rs; spike `experiments/egui-shell` (rama
  `experiments/egui-shell`, sin tocar `master`) con eframe/egui 0.38 + CEF OSR + `modern-egui`
  0.3; medir RAM/CPU/YouTube 4K antes de migrar; si no convence, CEF Views + pulir páginas
  internas. Enseñar capturas antes/después a Gabriel al terminar.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `experiments/egui-shell`
> si existe; si no, crear desde `master`). Cuenta GitHub personal:
> `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en SAM Horas).
> Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con el spike egui + CEF OSR con
> mediciones y capturas; enseña resultados antes de decidir migración.
