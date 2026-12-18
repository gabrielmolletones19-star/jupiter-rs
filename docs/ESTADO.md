# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable vive en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/rediseno-cef-views` (rediseño visual CEF Views cerrado; ver
  `git log -1` en `master`). Antes: `ce19fc5` (Fase 6 + Memory Saver v2).

## Bloque cerrado: rediseño visual CEF Views (`feat/rediseno-cef-views`)
Compila release en Windows/Victus y **38 pruebas unitarias** pasan (`scripts\build.cmd test
--release`). Incluye:
- **Barra nativa pulida** (`native_ui.rs`): paleta oscura OpenCode/ytm-rs (fondo #0B0D12, superficies
  #11131B / #191D28, borde #2B3040, acento violeta #7C6CFF), hover/pressed en botones, chip de
  Escudos, más aire (42 / 54 / 34 px), pestaña activa en violeta claro y barra de marcadores
  integrada.
- **Marco de ventana Windows** (`win_chrome.rs`): `DwmSetWindowAttribute` para título oscuro
  (20/19), esquinas Win11 (33 = 2) y colores de borde/caption/texto (34–36); best-effort, en
  Windows 10 cae sin error. En Linux es no-op.
- **Páginas internas rediseñadas** con tokens comunes (`page_theme.rs`):
  - Nueva pestaña (`state.rs`): tarjetas de accesos (YouTube, Wikipedia, GitHub, X, Reddit, MDN),
    buscador que usa el motor configurado (`search_url()`), chips de atajos y look oscuro aurora.
  - Historial (`history.rs`) y marcadores (`bookmarks.rs`): título/eyebrow, contador, búsqueda
    instantánea con lupa, badges por inicial, filas tipo tarjeta y estados vacíos con icono SVG.
  - Ajustes (`settings.rs`): tarjetas con icono (Memory Saver, Navegación y apariencia, Escudos),
    descripciones por opción, pills segmentadas con estado activo degradado y pie con reset.
  - Tema `page_theme=black` oculta los degradados/aurora (`body::before/after`).
- **Capturas** en `docs/capturas/`: `antes-cef-views.png`, `despues-nueva-pestana.png`,
  `despues-historial.png`, `despues-marcadores.png`, `despues-ajustes.png`.

### Medición (Windows/Victus, release)
| Escenario | Procesos | WS | Privada | CPU (núcleo) |
|---|---:|---:|---:|---:|
| Reposo rediseño, 1 pestaña nueva | 5 | 304 MiB | 200 MiB | 0,01 |
| Antes (Fase 6, misma máquina) | 5 | 293 MiB | 184 MiB | 0,02 |

Mismos procesos y CPU igual o menor; +11 MiB WS por la página interna nueva. Configuración y
datos de usuario originales restaurados; app cerrada con 0 procesos.

## Spike egui + CEF OSR (descartado, rama `experiments/egui-shell`)
Rama `experiments/egui-shell` (no se mergea): `eframe/egui 0.38.1` + `modern-egui 0.3.0` +
`egui-phosphor 0.15` + CEF 158 windowless/OSR. Funciona (render, clic, rueda, teclado) y el
aspecto gusta, pero medido en Windows/Victus: reposo 334 MiB WS / 228 privada (vs 293/184) y
YouTube 4K60 AV1 **0,84 núcleo** (vs 0,23–0,25) con 8 procesos (vs 7), 13,33 s de CPU en el
browser process por la copia OSR + textura egui. Decisión: **no migrar a OSR software**; seguir
con CEF Views + páginas internas. Detalle en `experiments/egui-shell/README.md`,
`docs/BENCHMARK.md` y `docs/UI-EGUI.md`.

## Siguiente bloque propuesto
- Fase 7 de `docs/MAPA.md`: Escudos completos (por sitio, allowlist, avisos de cookies,
  cosméticos/scriptlets, stats) y/o lo que priorice Gabriel. Mantener el rediseño en capturas
  actualizado si se toca UI.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con el siguiente bloque acordado.
