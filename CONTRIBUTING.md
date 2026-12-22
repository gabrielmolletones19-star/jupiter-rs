# Contrato de trabajo del equipo — Jupiter Rust

Repositorio público: https://github.com/gabrielmolletones19-star/jupiter-rs
Objetivo común: un navegador **completo y real** escrito en Rust (shell + lógica) usando CEF/Chromium
como motor, **Windows y Linux**, con foco obsesivo en **RAM, CPU y GPU**, buena experiencia de
usuario, adblock incluido y código mantenible por varias personas.

> Este archivo es el trato entre nosotros. Si algo no está claro, se discute en un issue, se acuerda
> y se actualiza este documento. Todos los cambios a las reglas van por PR.

## 0. Comunidad, licencia y feedback

- **Licencia**: Jupiter Rust usa la **Jupiter Rust Attribution License 1.0** (`LICENSE`): permite
  uso comercial y derivados, pero exige atribución visible a Jupiter Rust / Gabriel Molletones
  («Basado en Jupiter Rust — © 2026 Gabriel Molletones» en «Acerca de»/«Créditos», docs o
  marketing). Al contribuir con un PR aceptas que tu aporte se publique bajo esa licencia y que
  el mantenedor pueda redistribuirlo bajo ella. Los avisos de terceros (CEF/Chromium BSD-3-Clause,
  crates, filtros de EasyList, herramienta opcional Sculta) están en `THIRD-PARTY-NOTICES.md`.
  No se copia código GPL-3.0 (ytm-rs, Sculta, etc.).
- **Bugs e ideas**: usa las plantillas de `.github/ISSUE_TEMPLATE/` (error o propuesta) con
  versión/commit, SO, instalación y pasos. Antes mira los límites conocidos de `README.md` y
  `docs/MAPA.md`. **Seguridad**: reporte privado según `SECURITY.md`, nunca en un issue público.
- **CI**: `.github/workflows/ci.yml` ejecuta tests (`--release --locked`) y build release en
  **Windows MSVC** (`scripts\build.cmd`) y **Linux x64** (`bash scripts/build.sh`) en cada PR;
  cualquier PR debe pasar ambos jobs.
- **Feedback de comunidad**: los issues con etiqueta `bug`/`enhancement` se priorizan según
  impacto; los PRs pequeños con un solo tema se revisan antes. No hace falta ser del equipo para
  proponer o implementar una mejora.

## 1. Quién hace qué (dueños por área)

Cada área tiene un **dueño** (quien responde y revisa) y un **archivo de referencia**. Si algo falla,
se pregunta primero al dueño del área; si no está disponible, se abre un issue con la etiqueta del
área. Al tomar una tarea, el dueño actual se actualiza en esta tabla con un PR.

| Área | Archivos principales | Dueño | A quién preguntar |
|---|---|---|---|
| Núcleo: ventana, pestañas, navegación, cierre, capa de motor | `src/browser.rs`, `src/client.rs`, `src/engine.rs`, `src/main.rs`, `src/app.rs` | Gabriel (`@gabrielmolletones19-star`) | Gabriel |
| Interfaz nativa Rust (CEF Views), iconos y atajos | `src/native_ui.rs`, `src/icons.rs`, `src/shortcuts.rs`, `src/state.rs` | Gabriel | Gabriel |
| Escudos / adblock / bloqueo YouTube | `src/shields.rs`, `src/youtube.rs`, `resources/filters.txt` | Gabriel | Gabriel |
| Núcleo compartido sin CEF (`jupiter-core`) | `crates/jupiter-core/` (`config`, `page_state`; futuros `page_theme`, historial, marcadores, Escudos) | Gabriel | Gabriel |
| Memory Saver / paginación a disco / config | `src/browser.rs`, `src/config.rs` (re-export), `crates/jupiter-core/src/config.rs`, `src/state.rs`, `src/memory.rs`, `src/page_state.rs` (re-export) | Gabriel | Gabriel |
| Descargas nativas (carpeta, nombres, página, botón `↓ N`) | `src/downloads.rs`, `src/client.rs` (handlers de descarga/permiso), `src/native_ui.rs`, `src/palette.rs` | Gabriel | Gabriel |
| Historial / marcadores / sesión persistente | `src/history.rs`, `src/bookmarks.rs`, `src/config.rs` (sesión), `src/browser.rs` (guardar/restaurar) | Gabriel | Gabriel |
| Build Windows (MSVC + CMake + Ninja) | `scripts/build.cmd` | Gabriel | Gabriel |
| Build Linux, VA-API, medición CPU/GPU en Linux | `scripts/build.sh`, flags Linux en `src/app.rs` | **Yeison** (usuario GitHub pendiente) | Yeison |
| Funciones por asignar (extensiones, updater, historial/marcadores, ajustes…) | según fase en `docs/MAPA.md` | por definir | Gabriel por ahora |
| Documentación y roadmap | `docs/MAPA.md`, `docs/PLAN-EJECUCION.md`, `docs/PLAN-RAMAS.md`, `README.md`, `CONTRIBUTING.md` | Gabriel (todos proponen con PR) | Gabriel |

- **Gabriel** (`@gabrielmolletones19-star`): mantiene `master`, integra PRs y decide prioridades. Trabaja en Windows y Linux con **dos identidades de commit/reporte**:
  - **`gabriel-linux`**: sesión de esta máquina Linux (build, pruebas y mediciones Linux).
  - **`gabriel-windows`**: sesión de la Victus (build Windows y mediciones Windows).
  Cada commit/reporte indica desde qué equipo se hizo; no mezclar mediciones de un SO con el otro.
- **Tarek** (`@tbarreto`): colaborador con permiso de escritura; irá tomando áreas de la tabla (avisar cuál para anotarlo). Usará su identidad cuando acepte la invitación.
- **Yeison**: Linux + rendimiento/VA-API + benchmarking; cuando acepte la invitación se le anota arriba. Usará su identidad cuando acepte la invitación.

## 2. Reglas de oro del proyecto (no negociables)

1. **La barra del navegador es nativa en Rust** (`native_ui.rs` + widgets CEF Views). No se vuelve a
   meter un renderer web fijo solo para pestañas/barra. Las páginas internas ricas (ajustes, inicio,
   historial, paleta…) se renderizan bajo demanda en una pestaña y se liberan al cerrarla.
2. **Cada feature nueva se mide** (RAM, procesos y, si aplica, CPU/GPU) antes de entrar. Si empeora
   de forma injustificada, no entra. Los números se anotan en `docs/MAPA.md`.
3. **Nada de binarios/secretos** en el repo (tokens, contraseñas, claves). CEF se descarga solo al
   compilar.
4. **`master` siempre compila** en Windows y Linux (si no pudiste probar un SO, dilo en el PR).
5. **Las cosas de CEF que duelen se documentan** en el README (sección de fallos de CEF/cef-rs) al
   descubrirlas, para que no vuelvan a morder a otro.
6. **Nada se borra sin avisar** si es de otra área; primero issue/aviso al dueño.

## 3. Cómo se trabaja (git, issues, PRs)

1. **Pull antes de tocar**: `git pull --rebase origin master`.
2. **Una rama por tarea**: `feat/<tema>-<tu-nombre>` o `fix/<tema>-<tu-nombre>` (ej. `feat/atajos-tarek`).
3. **Commits chicos y seguidos**, en español e imperativo: `Añade atajos Ctrl+T/W/L en páginas`.
   No mezcles refactors grandes con features en el mismo PR.
4. **Push a tu rama** y **Pull Request** a `master` (excepto cambios triviales de docs del propio
   dueño). El PR debe decir:
   - Qué hace y por qué; qué archivos toca (dueño del área).
   - Cómo se probó (pasos manuales y SO).
   - Medición antes/después si toca rendimiento (comandos en el README).
5. **Issues** para bugs, ideas y tareas pendientes: usa `docs/MAPA.md` para ver qué falta y abre un
   issue con etiqueta del área (`core`, `ui`, `escudos`, `memory-saver`, `linux`, `docs`, `benchmark`).
   Un bug debe traer: qué pasó, pasos para reproducir, SO, y si es de rendimiento los números.
6. **Al terminar una tarea**, actualiza `docs/PLAN-EJECUCION.md` (avances, pendientes y bitácora),
   `docs/MAPA.md` (estado ✅/🟡/⬜ y mediciones) y el README si cambia el comportamiento o la
   config. **Definición de terminado**: compila, probado, documentado, medido (si aplica), sin
   warnings nuevos sin justificar.

## 4. Si algo falla, ¿a quién le pregunto?

1. Mira `docs/MAPA.md` y esta tabla de dueños.
2. Si el fallo es de **Linux/VA-API/rendimiento de vídeo** → Yeison (o issue `linux`).
3. **Ventana, pestañas, UI nativa, Escudos, Memory Saver, build Windows** → Gabriel.
4. **Área asignada a Tarek** (cuando elija) → Tarek (`@tbarreto`).
5. Si no se sabe de quién es: abre issue describiendo el fallo con pasos y SO; el dueño lo reclama.
   No arregles código de otra área sin avisar en el issue/PR.

## 5. Convenciones técnicas

- Rust edición 2024; comentarios y documentación en español; módulos con un `//!` arriba explicando
  qué hacen.
- Switches de rendimiento/GPU: `src/app.rs` (`on_before_command_line_processing`). Cualquier switch
  nuevo se justifica con medición.
- Bloqueo por red: `src/shields.rs` (`adblock-rust`). Inyecciones JS a páginas: `src/youtube.rs`
  (documentar si se añade otra).
- Estado y UI nativa: todo lo compartido vive en `src/state.rs` (`AppState`); la UI nunca se toca
  desde hilos que no sean el hilo UI de CEF (`post_task(ThreadId::UI, ...)` para el ticker).
- El historial atrás/adelante es propio (Rust) para sobrevivir a dormir pestañas; no volver a
  depender de `browser.go_back()`.
- Datos de usuario (`<data_dir>`): `%LOCALAPPDATA%\JupiterRust` en Windows y
  `$XDG_DATA_HOME/JupiterRust` o `~/.local/share/JupiterRust` en Linux/Unix. No usar `/tmp` como
  carpeta principal en Linux.
- Temas predefinidos: `crates/jupiter-core/assets/themes/presets.json` embebido con
  `include_str!` (10 presets propios; validar ids únicos/colores en tests). Selección en
  `config.txt` (`theme_preset=<id>`, vacío = ninguno); precedencia `theme.conf` > preset >
  `accent`/`page_theme` base. Añadir presets sin tocar JSON de terceros (ytm-rs es GPL-3.0).
- Páginas de pestañas dormidas: `<data_dir>/paging.bin` (gzip con registros por pestaña: título,
  URL, índice del historial, URLs y última línea opcional `#snapshot:<json>` con formularios/scroll;
  nunca contraseñas/file/hidden). Cabecera interna `JPG1` + `[id u32][len u32][texto]` por registro.
  Se siguen leyendo los antiguos `paging/tab-<id>.page` (gzip o texto plano). No cambiar sin
  actualizar `config.rs`/`page_state.rs` y sus pruebas.
- Config de usuario: `<data_dir>/config.txt` (`memory_saver`, `sleep_after_secs`, `min_free_mb`,
  `sleep_never`, `show_bookmarks_bar`, `search_engine`, `shields_enabled`, `shields_allowlist`,
  `cosmetic_filters`, `scriptlets`, `cookie_notices`, `accent`, `page_theme`, `mica`; ver
  `src/config.rs`).
- Páginas internas: HTML autocontenido (`data:`) en una pestaña bajo demanda, sin servidor ni red;
  los enlaces a `https://jupiter.invalid/...` se interceptan en `client.rs` y aplican cambios de
  config/acciones. El tema común (acento/fondo) vive en `src/page_theme.rs` y `config.txt`.
- Sesión: `<data_dir>/session.txt` (`active=N` + líneas `tab=<0|1>\t<url>`, 1 = fijada; solo
  `http(s)://` y `file://`). Se autoguarda cada 5 s y al cerrar; se restaura al arrancar.
- Historial: `<data_dir>/history.txt` (`segundos_unix\turl\ttítulo`, máx. 500 visitas). No cambiar
  el formato sin actualizar `history.rs` y sus pruebas.
- Marcadores: `<data_dir>/bookmarks.txt` (`segundos_unix\turl\ttítulo`, máx. 1000, sin URLs
  duplicadas; solo http/https). No cambiar el formato sin actualizar `bookmarks.rs` y sus pruebas.
- Descargas: se guardan automáticamente en `<Downloads del usuario>/<nombre saneado>` (sin rutas,
  controles, caracteres inválidos ni reservados de Windows) con sufijo ` (1)`, ` (2)`… si el
  nombre ya existe o está reservado en la sesión; nunca se abre diálogo «Guardar como». El estado
  vive en memoria para la sesión y se muestra en la página interna `Descargas` y en el botón
  nativo `↓ N` (tooltip/progreso). `TabDownloadHandler` (fallo CEF #18) y
  `TabPermissionHandler` para `MULTIPLE_DOWNLOADS` (fallo CEF #19) no deben quitarse.

## 6. Cómo medir (resumen; detalle en README)

- **RAM/procesos**: `Get-Process -Name jupiter-rs | Measure-Object WorkingSet64 -Sum` y
  `Get-CimInstance Win32_Process -Filter "Name='jupiter-rs.exe'"` (ver tipos: browser, gpu-process,
  renderer, utility).
- **CPU**: delta de la propiedad `CPU` de todos los procesos `jupiter-rs` en 10 s con el mismo vídeo
  y calidad forzada (4K) vs Firefox/Chromium; ojo: el % del Administrador de tareas es sobre todos
  los hilos (1 % de 12 hilos = 0,12 de un núcleo).
- **Vídeo**: `video.getVideoPlaybackQuality()` (frames perdidos) y `movie_player.getStatsForNerds()`
  (códec/resolución). Todo lo medido se anota en `docs/MAPA.md`.
