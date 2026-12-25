> **Archivo histórico (congelado 2026-12-25).** No es fuente de verdad ni guía de trabajo actual.
> Documentos vivos: [`AGENTS.md`](../../AGENTS.md), [`docs/ESTADO.md`](../ESTADO.md) y
> [`docs/ROADMAP.md`](../ROADMAP.md). Los enlaces relativos de este archivo corresponden al
> momento de archivarse y pueden no resolver desde esta carpeta.

# Plan de ejecución y memoria de trabajo — Jupiter Rust

> Documento vivo para no perder el hilo aunque el contexto de una sesión se llene.
> **Si retomas en una sesión nueva, lee primero este archivo, `docs/ESTADO.md` y
> `docs/PLAN-RAMAS.md`**, y después `README.md`, `docs/MAPA.md`, `docs/BENCHMARK.md`,
> `CONTRIBUTING.md`, `git status`, `git branch -a` y `git worktree list`.
> Última actualización: **2026-12-24** (release v0.2.3 publicada con hashes/notas + WebKitGTK Linux compilado/medido en Xvfb PR #149; antes release v0.2.3: rediseño Zen rústico, barra nueva, popup Escudos, accesibilidad UIA y capturas nuevas PR #148; antes rama `feat/accesibilidad-auditoria-gabriel-windows`, issue #109: auditoría UIA nativa + mejoras de accesibilidad y i18n de diálogos; 185 tests; antes popup Escudos compacto + botones de estado configurables PR #136; antes popup nativo de Escudos PR #135; antes rework barra nativa PR #134; antes fix pantalla completa HTML/YouTube PR #133; antes pase visual Zen rústico fase 2 PR #132; antes fase 1 PR #131; antes release v0.2.2 con Windows+Linux tar.gz/.deb y job Linux publicado PR #130; antes i18n de presets/lang/capturas en inglés PR #128; antes `.deb`/`.desktop` PR #127; antes preparación del lanzamiento beta PR #125; antes release Linux x64 y job Linux PR #123; antes release v0.2.1 publicada + docs PR #120–#122, fix caché release #121, validación GUI Linux 11/11 páginas y socket; antes fix crítico Linux `libcef` antes que `libc` PR #119 y CI con clippy `-D warnings` PR #118; antes miniaturas ricas de temas PR #117; antes fix CI Windows PR #116; i18n fase 4 completada: Actualizaciones y Juegos PR #115; antes Contraseñas PR #114; antes Perfiles y textos Reddit/Facebook PR #113; antes seguimiento de códecs/DRM y fallback «Abrir en el navegador del sistema» PR #112; antes barra más cuidada e i18n fase 3 PR #102; antes UI tipo Brave: barra, menú ☰ y Ajustes con sidebar/buscador PR #101, i18n fase 2: Nueva pestaña y Paleta PR #100, identificación como Google Chrome para WhatsApp/Meta PR #99, i18n es/en/ru con auto-detección de variantes PR #98, puerta abierta a Yeison/Tarek PR #97, pausar/reanudar/cancelar descargas PR #96, release v0.2.0 publicada y docs PR #94; antes Autoría/citación PR #93, Licencia JRAL-1.0 PR #92, Versión 0.2.0 PR #91, Release automática PR #90, Comunidad PR #89, CI PR #88, Accesibilidad básica PR #87, Solo HTTPS opt-in PR #86, Exportar/importar ajustes PR #85, Aviso de incógnito PR #84, Socket Unix PR #83, Modo incógnito real PR #82, Reordenar pestañas PR #81, Privacidad/borrar datos + abrir descargas y PDF externo PR #80, Doom offline PR #79, importar historial de Chrome/Edge/Brave/Firefox PR #78, instalador Inno Setup compilado/probado + release v0.1.0 publicada + análisis Madify PR #77, presets de tema JSON PR #76 en `feat/temas-presets-json-gabriel-linux`, aplicador nativo de actualizaciones + script de release PR #75, autollenado y guardado de contraseñas en webs PR #74, perfiles múltiples con UI PR #73, bóveda local de contraseñas cifrada + importar CSV PR #72, importar marcadores HTML PR #71, docs cobertura usuario promedio PR #70, página de Actualizaciones PR #69, empaquetado portable e instalador PR #68, reabrir pestaña cerrada PR #67 `aeaa61f`, mapa de cobertura/optimización PR #66 `69904a4`, barra de título sin texto PR #65, botones diferidos/título fijo PR #64 `08809cb`, tema `theme.conf` PR #63 `7465a42`, ventana redimensionable/minimizable PR #62 `0af8d90`, instancia única/URLs PR #61 `b0565a9`, perfil/portable PR #60 `4de0b9c`, logo visible PR #59 `2791349`, icono/SegmentHeap/GUI PR #58 `3776a31`, clima opcional PR #57 `dd3731f`, rendimiento de nueva pestaña/`data:` PR #56 `b08c29c`, cargas internas PR #55 `b931ecc`, ventana/sesión PR #54 `03b434d`, ciclo de vida de vista/pestaña PR #53 `45b622c`, barra nativa más ostentosa PR #52 `9bfae4c`; YouTube y atajos puros en `jupiter-core`, PR #50 mergeado `15b951c`, `6d66cc7`; Descargas y permisos en `EngineBackend`, PR #48 mergeado `6c9c3d0`, `4abd391`; Inyección de Escudos y snapshot en `EngineBackend`, PR #46 mergeado `2cb67c2`, `8d76fd8`; Favicons en `jupiter-core`, PR #44 mergeado `9901b1c`, `549ddee`; Página de Escudos PR #42 `1437dc0`, `a22eb35`; Autocompletado PR #40 `2e191ea`, `13e4907`; Ajustes PR #38 `126b993`, `d67c2e5`; Nueva pestaña PR #36 `c1f5ad0`, `4b2b040`; Descargas PR #34 `c53c3f4`, `a71a01e`; Memoria PR #32 `0e3d54f`; DevTools/inspección PR #30 `c9032bf`; Paleta PR #28).

## 1. Cómo retomar en 60 segundos

- **Actualización 2026-12-22**: `master` = **PR #76 (presets de tema JSON, `545f9be`) + PR #77
  (Inno Setup 6.7.3, instalador `JupiterRust-setup-0.1.0.exe` probado y release `v0.1.0`
  publicada) + PR #78 (importar historial de Chrome/Edge/Brave/Firefox con SQLite) + PR #79
  (Doom offline en Juegos, raycaster propio) + PR #80 (Privacidad/borrar datos: historial,
  cookies, caché y lista de descargas; Descargas con Abrir/PDF externo/carpeta/vaciar lista)
  + PR #81 (reordenar pestañas con `Ctrl+Mayús+Pág.Arriba/Abajo` y paleta) + PR #82 (modo
  incógnito real, `Ctrl+Mayús+N`, `RequestContext` en memoria) + PR #83 (socket Unix para
  instancia única en Linux/macOS) + PR #84 (aviso «Modo incógnito» en la nueva pestaña) + PR #85
  (exportar/importar ajustes con diálogos nativos) + PR #86 (Solo HTTPS opt-in) + PR #87
  (accesibilidad básica: focus-visible, reduced-motion, aria-labels) + PR #88 (CI GitHub
  Actions Windows+Linux, run `51122122689` OK en ambos) + PR #89 (licencia MIT, avisos de
  terceros, seguridad, plantillas de issues/PR y secciones de comunidad) + PR #90 (workflow
  de release automática para tags `v*` + capturas en README) + PR #91 (versión 0.2.0 +
  CHANGELOG) + PR #92 (Jupiter Rust Attribution License 1.0 con atribución visible
  obligatoria) + PR #93 (AUTHORS/CITATION) + PR #94 (release **v0.2.0 publicada** con run
  `51131407741`, 6m24s; 159 tests OK)**. `experiments/servo-shell` =
  **`1558324` (S5 evaluación/puerta: se queda en laboratorio, no promocionar)**. Todo subido a
  origin.

- Repo principal: `jupiter-rs` (este repositorio; remoto `origin`).
- `master` = PR #75 (aplicador nativo de actualizaciones + script de release) sobre PR #74
  (autollenado y guardado de contraseñas en webs), PR #73 (perfiles múltiples con UI), PR #72
  (bóveda local de contraseñas cifrada + importar CSV), PR #71 (importar marcadores HTML),
  PR #70 (docs cobertura usuario promedio),
  PR #69 (página de Actualizaciones, GitHub Releases), PR #68 (empaquetado
  portable e instalador Windows), PR #67 (reabrir pestaña cerrada Ctrl+Mayús+T), PR #66 (mapa
  de migración/optimización), PR #65 (barra de título sin
  texto), PR #64 (botones diferidos y título fijo), PR #63 (tema `theme.conf`), PR #62
  (ventana redimensionable/minimizable), PR #61 (instancia única y URLs), PR #60 (perfil
  aislado y modo portable), PR #59 (logo visible), PR #58 (icono, manifest SegmentHeap y modo
  GUI Windows), PR #57 (clima opcional), PR #56 (caché y `data_url` rápida), PR #55 (cargas
  internas), PR #54 (ventana/sesión), PR #53 (ciclo de vida de vista/pestaña), PR #52 (barra
  nativa más ostentosa) y `15b951c` (PR #50, YouTube y atajos puros); incluye PRs #8–#18,
  #22, #24, #26, #28, #30, #32, #34, #36, #38, #40, #42, #44, #46, #48, #50, #52, #53, #54,
  #55, #56, #57, #58, #59, #60, #61, #62, #63, #64, #65, #66, #67, #68, #69, #70, #71, #72, #73,
  #74, #75, #76, #77, #78, #79, #80, #81, #82, #83, #84, #85, #86, #87, #88, #89, #90, #91 y
  #92, #93, #94, #95 y #96; limpio y subido.
  **159 tests OK** (14 bin + 145 core) en local y en CI; release sin warnings en Windows/MSVC
  y Linux x64.
- **No tocar** otros proyectos ajenos a este repositorio, ventanas reales del escritorio
  ni OpenCode. Pruebas de UI solo en Xvfb aislado (`xdotool`/CDP) o contra Jupiter.
- Toolchain:
  `export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"`.
- CDP es **opt-in**: solo se abre con `JUPITER_CDP_PORT>0` (apagado por defecto).
- Al retomar:
  1. `git fetch origin && git status --short --branch && git worktree list`
  2. `git log --oneline -8`
  3. Ver la sección **Trabajo en curso** de este archivo y el estado de las ramas.
  4. `cargo test --release` y, si hay cambios de UI, prueba en Xvfb siguiendo
     `docs/BENCHMARK.md`/README.
- Si una rama/worktree local no existe (p. ej. tras limpiar `/tmp`), comprobar el remoto
  con `git branch -a`; las ramas de features importantes deben subirse a GitHub.

## 2. Norte y reglas de decisión

Objetivo del proyecto: **reducir RAM/CPU/GPU sin perder compatibilidad para un usuario
promedio**, y experimentar con motores alternativos sin frenar el navegador estable.

1. **`master` (CEF/Chromium) es el navegador estable y completo.** No rebajar funciones del
   usuario promedio para forzar un experimento.
2. **Dos carriles**: main CEF estable + experimentos en ramas `experiments/...` sin merge.
   Un experimento puede ofrecerse como canal/modo ligero cuando pase las puertas.
3. **La métrica manda**: toda feature o flag se mide (procesos, PSS/WS, privada, CPU,
   arranque/tamaño y 4K si aplica) antes/después y se documenta en `docs/BENCHMARK.md`.
4. **Puerta orientativa para migrar motor**: ≥30 % menos RAM/PSS y procesos que CEF en la
   misma máquina, sin empeorar CPU/1080p, y pasar la matriz de webs/formularios/login.
5. **Servo**: apostar por Servo como laboratorio a largo plazo sí, pero aislado por una
   capa de motor; no es 100 % Rust (SpiderMonkey es C++, códecs/GPU del sistema), su API
   de embedding cambia y tiene política upstream **“No AI”** (usar como dependencia, no
   enviar parches generados por IA a su repo). Verso está archivado.
6. **WebView2** es solo Windows y sigue siendo Blink/V8; puede ganar runtime compartido,
   tamaño y compatibilidad, pero no es Rust puro ni sustituye a CEF en Linux.
7. **Blitz/Nova/Ladybird** se siguen, no se integran aún (no son un navegador completo
   embebible equivalente). `experiments/egui-shell` está descartado.
8. **Extensiones Chrome**: imposibles en CEF 158 (API eliminada en Chromium M128).
9. **Cada feature actualiza** `docs/MAPA.md`, README si cambia comportamiento,
   `docs/ESTADO.md`, `docs/BENCHMARK.md` si hay medición y, si cambia el plan,
   este archivo/`docs/PLAN-RAMAS.md` + `CONTRIBUTING.md` si toca reglas.
10. **Fallos CEF que no deben volver**: README #18 (`DownloadHandler::can_download` del
    wrapper Rust devuelve false por defecto) y #19 (aceptar permiso
    `MULTIPLE_DOWNLOADS`), más #1–#17.

## 3. Estado actual (cierre 2026-12-19)

### Hecho y en `master`

- **UI nativa 100 % Rust** (CEF Views) sin React/Electron/Node/servidor local.
- **Pestañas**, popups a pestaña, atajos, autocompletado, búsqueda en página, menú
  contextual, sesión persistente, favoritos/favicons, zoom.
- **Escudos** (`adblock-rust` + filtros/scriptlets/cookies + YouTube) y página de Escudos.
- **Inicio con widgets** (reloj, Pomodoro, 4 sonidos Web Audio, accesos, fondos), 5 acentos,
  4 fondos, **Mica** experimental Windows. Validado en vivo en Windows/Victus el 2026-12-21
  (audio `running`, sonidos/volumen/detener/parada al ocultar, fondos/acento/reset, atajos
  básicos; Mica: DWM acepta attr 38 pero sin cambio visual bajo vistas CEF Views opacas;
  reposo 5 procs / 307 MiB WS / 198 privada / 0,02 núcleo). Build/tests MSVC de #8–#18: 77 OK.
- **DevTools integrado** + CDP opt-in (PR #9), **Juegos offline** 2048/Serpiente (PR #10).
- **Memory Saver v3** (PR #12): `sleep_never`, `paging.bin` gzip único, snapshot de
  formularios/scroll, indicador nativo `◌ N · ~X MB`.
- **Descargas nativas** (PR #13; página y lógica movidas a `jupiter-core` en PR #34 mergeado): guardado automático en `~/Downloads`
  (`%USERPROFILE%\Downloads`), nombre saneado/único, botón `↓ N`, página `Descargas`,
  acción `Ctrl+K → Descargas`, handlers CEF de descarga/permiso, fallos CEF #18/#19. La
  lógica (`begin_download`/`update_download`/`page_url`/`render_page`) vive ya en
  `crates/jupiter-core/src/downloads.rs` con fachada CEF en `src/downloads.rs`; su
  integración en `EngineBackend` sigue pendiente.
- **Capa `EngineBackend` (primer slice + eventos)** (PR #15 y PR #16): `src/engine.rs` con
  trait neutral sin tipos CEF, `CefBackend`, `EngineEvent`/`EngineEventSink`/`CoreEventSink`
  y clasificación pura de consola; migrados navegación, recarga, atrás/adelante, foco, zoom,
  búsqueda, snapshot de Memory Saver y callbacks de título/URL/carga/favicon/consola/find/popup
  sin cambiar comportamiento; **77 tests** (4 nuevos) y smoke tests en Xvfb. **DevTools e
  inspección** añadidos en PR #30 (mergeado, `c9032bf`): `show_dev_tools`/`toggle_dev_tools`
  en el trait, `tab_id_for_browser` y call sites de `browser.rs`/`client.rs` migrados; **84
  tests OK** (44 bin + 40 core), release sin warnings. Quedan ciclo de
  vida de vista/pestaña, ventana/sesión y backends WebView2/Servo (inyección/snapshot en
  PR #46 y descargas/permisos en PR #48 mergeado).
- **Crate compartido `jupiter-core`** (PR #17 `9da5f15` + PR #18 `e02722b`): workspace con
  `crates/jupiter-core` (`config` y `page_state` movidos íntegros + helper público
  `normalize_search_engine`, solo `std`+`flate2`, sin CEF/UI); `jupiter-rs` depende de él y
  conserva call sites. **77 tests OK** (`--locked`), `cargo build`/`cargo run` OK. Siguiente:
  `page_theme`, `history`, `bookmarks`, `shields`.
- **Mediciones Linux/Xvfb** y documentación en `docs/BENCHMARK.md`; capturas en
  `docs/capturas/`.
- **Plan de ramas** en `docs/PLAN-RAMAS.md` y laboratorio Servo en `experiments/servo-shell`
  (`7b82022` en origin, sincronizado con `master`, sin merge):
  - **S0 completado** (`34d5fd0`): shell mínimo winit+Servo 0.9.0, página local/HTTP,
    teclado/ratón/rueda reales, scripts y medición Xvfb (1 proc, ~236 MiB PSS / ~216 privada /
    3–5 % CPU de 1 núcleo; binario ~152,5 MiB).
  - **S1 completado** (`c7d0f06`, `s1/`): 1–3 `WebView` por pestaña compartiendo rendering
    context, `show/hide/set_focused`, `load/reload/go_back/go_forward`, barra de dirección
    Ctrl+L (overlay interno `data:`), atajos Ctrl+T/W/Tab/R/Q y Alt+←/→, páginas `data:`,
    `--multiprocess`; smoke Xvfb 6/6 escenarios y 31/31 checks. Medido: 1 pestaña 236,78 MiB
    PSS / 47 hilos; 3 pestañas 243,63 MiB (+6,85 MiB) / 49 hilos en 1 proceso; multiproceso
    3 pestañas 4 procesos / 261,02 MiB PSS. Siguiente hito: **S2 — Núcleo Rust compartido**.
  - **Build limpio validado** (`ff4152f`, `7b82022`; `clean-build/`): sin shims de
    fontconfig/libz-sys, solo `PKG_CONFIG=/usr/bin/pkg-config`. Build normal (mozjs
    precompilado, clang 18) **25:13** pared, target 2,93 GiB, binario **152,37 MiB**, smoke
    local OK. **`MOZJS_FROM_SOURCE=1` con clang-19** (instalado junto a `libclang-19-dev`/
    `llvm-19-dev`; SpiderMonkey 153 exige clang ≥19): **46:42** pared, target 4,24 GiB,
    binario **151,41 MiB**, smoke 3/3 OK (local PSS 238,13/privada 219,10; http 239,71/219,43;
    selftest OK), 0 warnings/huérfanos. Para iterar usar build normal; el build desde fuente
    queda para CI/validación de toolchain.

### Pendiente crítico fuera de Linux

- **Validación Windows/MSVC de #8–#18** en Victus (`gabriel-windows`): ✅ **carril 0 cerrado**
  (2026-12-21; ver bitácora): build/tests 77 OK, workspace `jupiter-core`, inicio con
  widgets/audio/Mica/fondos/acentos/atajos, DevTools/inspección, Memory Saver v3
  (indicador/snapshot/sueño/despertar), descargas nativas (carpeta, duplicados, reservados,
  `MULTIPLE_DOWNLOADS`, progreso, tooltip, layout, página y `Ctrl+K`) y smoke de
  `EngineBackend` (navegación/recarga/atrás-adelante/zoom/find/eventos).

### Mapa de ramas/worktrees

| Rama | Estado | Contenido |
|---|---|---|
| `feat/accesibilidad-auditoria-gabriel-windows` | 🔊 issue #109 (2026-12-23, sin PR) | Auditoría UIA nativa: barra buscar oculta ausente del árbol UIA y enfocada al abrir, etiquetas/icono del popup de Escudos no enfocables, foco inicial en acción del popup y retorno con Esc, sugerencias con nombre accesible localizado y estado seleccionada/marcador, botones ocultos no enfocables (`set_btn_visible`), diálogos nativos y `sleeping_title` i18n; 185 tests (17 bin + 168 core), release sin avisos. Pendiente: rol/estado checked/selected de CEF LabelButton, prueba con lector de pantalla real y sugerencias en vivo con teclado. |
| `master` | estable, PR #75 | CEF completo + #8-#18 + docs PoC WebView2 + núcleo compartido ampliado (tema/historial/marcadores/html/Escudos/Juegos/Paleta/Memoria/Descargas/Nueva pestaña/Ajustes/Autocompletado/Página de Escudos/Favicons/YouTube/atajos puros/Actualizaciones + aplicador nativo/importar marcadores HTML/contraseñas/perfiles/autollenado + `EngineBackend` (DevTools/inspección, inyección de Escudos, snapshot, descargas y permisos, ciclo de vida de vista/pestaña, ventana/sesión y cargas internas) + barra nativa renovada + `new_tab_url` cacheada/`data_url` rápida + clima opcional + icono/SegmentHeap/GUI/logo visible + perfil aislado/portable + instancia única/URLs + ventana redimensionable/minimizable + tema `theme.conf` + botones diferidos/título sin texto + reabrir pestaña cerrada + empaquetado portable/instalador + página de Actualizaciones; 103 tests (13+90) |
| `feat/barra-i18n-fase3-gabriel-windows` | 🔄 PR #102 mergeado (2026-12-22) | Barra con gap de 7 px + línea divisoria de 1 px y padding 16/8; i18n fase 3: Privacidad, Escudos, Historial y Marcadores (páginas, categorías, importación, JS y avisos); **176 tests**; pendientes fase 4: Contraseñas, Perfiles, Actualizaciones y Juegos. |
| `feat/menu-ajustes-barra-gabriel-windows` | 🔄 PR #101 mergeado (2026-12-22) | UI tipo Brave: separación pestañas/toolbar (42+6+58 px), botón ☰ con menú nativo de acciones + Configuración/Imprimir/Salir, y Ajustes con sidebar de 7 secciones + buscador + secciones (recordando sección con `#view=…`); claves i18n; **173 tests**; smoke CDP y capturas revisadas. |
| `feat/i18n-fase2-newtab-paleta-gabriel-windows` | 🔄 PR #100 mergeado (2026-12-22) | i18n fase 2: Nueva pestaña (reloj/fecha localizada, Pomodoro, sonidos, clima, fondo y atajos) y Paleta `Ctrl+K` (16 acciones, grupos, pills, buscador y contador) en es/en/ru con `window.__JUPITER_I18N` (`js_bundle`), `accent_label`/`background_label` traducidos y tests de claves JS; **172 tests**; smoke CDP de Nueva pestaña en inglés y ruso. |
| `feat/identificacion-chrome-whatsapp-gabriel-windows` | 🔄 PR #99 mergeado (2026-12-22) | Identificación como Google Chrome (WhatsApp/Meta): cabeceras `Sec-CH-UA`/`Sec-CH-UA-Full-Version-List` con Google Chrome en `AdblockHandler::on_before_resource_load` y `navigator.userAgentData` sobrescrito antes de los scripts (`on_context_created`); verificado con echo server y WhatsApp Web (pantalla de login sin aviso de navegador no compatible); 167 tests. |
| `feat/i18n-es-en-ru-gabriel-windows` | 🔄 PR #98 mergeado (2026-12-22) | i18n escalable es/en/ru: `i18n.rs` + `locales/{es,en,ru}.txt`, mapeo de variantes del locale del sistema (`es-419`, `en_US.UTF-8`, `ru-RU`…), `language=auto|es|en|ru` en `config.txt`, selector en Ajustes, refresco de barra nativa; traducidos barra, menú contextual, Ajustes y Descargas; guía `docs/I18N.md`; **167 tests** (14 bin + 153 core); smoke CDP+UIA en en/ru/es. |
| `docs/bienvenida-colaboradores-gabriel-windows` | 🔄 PR #97 mergeado (2026-12-22) | Docs: puerta abierta a Yeison (`@Omegaiso`, colaborador con permiso de escritura) y Tarek (`@tbarreto`) como amigos del proyecto; se corrige el tono del PR #94 y se actualizan CONTRIBUTING, CODEOWNERS, MAPA y AUTHORS. Sin código Rust. |
| `feat/descargas-pausar-reanudar-cancelar-gabriel-windows` | 🔄 PR #96 mergeado (2026-12-22) | Descargas: pausar/reanudar/cancelar desde la página (estado `Paused`, acciones `pause/resume/cancel`, botones Pausar/Cancelar y Reanudar/Cancelar, `DownloadItemCallback` CEF por id en thread_local, `update_download(..., paused)`, toast/aviso y tooltip con pausadas); **160 tests** (14 bin + 146 core); smoke CDP con descarga lenta real (pausa congela 5 570 560 B, reanudar → 9 043 968 B, cancelar deja CANCELADA y borra parcial). |
| `feat/accesibilidad-barra-nativa-gabriel-windows` | 🔄 PR #95 mergeado (2026-12-22) | Nombres accesibles UIA en todos los botones nativos, pestañas/cerrar, marcadores y resultados (dinámicos en Memory Saver/Descargas/Escudos/marcador/búsqueda); smoke UIA con 14 botones; 159 tests. Verificada GPU HW activa en Victus con CDP `SystemInfo` (ANGLE D3D11 AMD, GraphiteDawnD3D11, sin `--disable-gpu`). |
| `docs/release-v0.2.0-gabriel-windows` | 🔄 PR #94 mergeado (2026-12-22) | Docs de release v0.2.0 publicada: dry-run `51128072629` (14m51s) y tag `v0.2.0`/run `51131407741` (6m24s), assets y SHA-256 verificados (`bc244b82…`, `af7a18fb…`), README/CHANGELOG/ESTADO/PLAN/MAPA/BENCHMARK; limpieza de CONTRIBUTING/CODEOWNERS/MAPA (mantenimiento actual: solo Gabriel; sin dueños Yeison/Tarek; se quita `@tbarreto` de CODEOWNERS). |
| `feat/autoria-citacion-gabriel-windows` | 🔄 PR #93 mergeado (2026-12-22) | `AUTHORS.md`, `CITATION.cff` (CFF 1.2.0) y línea de autor en README para portafolio/citación; sin código Rust (159 tests). |
| `feat/licencia-atribucion-gabriel-windows` | 🔄 PR #92 mergeado (2026-12-22) | Jupiter Rust Attribution License 1.0 (JRAL-1.0) con atribución visible obligatoria en lugar de MIT; `LICENSE` nuevo, `license-file` en ambos Cargo.toml, README/badge/secciones, `THIRD-PARTY-NOTICES.md`, `CONTRIBUTING.md`, plantilla PR, CHANGELOG, REFERENCIA y `package-windows.ps1` copia `LICENSE`+`THIRD-PARTY-NOTICES.md`; 159 tests. |
| `release/v0.2.0-gabriel-windows` | 🔄 PR #91 mergeado (2026-12-22) | Versión **0.2.0** en `Cargo.toml`, `crates/jupiter-core/Cargo.toml`, `Cargo.lock` e instalador; `CHANGELOG.md` (v0.2.0 y v0.1.0); badge de release en README; tests 159 (14 bin + 145 core); tag `v0.2.0` dispara `release.yml`. |
| `feat/release-automatica-gabriel-windows` | 🔄 PR #90 mergeado (2026-12-22) | Workflow de release automática (`.github/workflows/release.yml`): tags `v*`/`workflow_dispatch` (`tag` opcional, `publish` por defecto `false` dry-run), validación de tag contra `Cargo.toml`, tests + build, Inno Setup 6 (Chocolatey), `package-windows.ps1 -SkipBuild -Installer`, `SHA256SUMS.txt`, artifact 14 días y `gh release create --generate-notes` si `publish=true`; README con capturas y sección de release; sin código Rust (159 tests). |
| `feat/licencia-comunidad-gabriel-windows` | 🔄 PR #89 mergeado (2026-12-22) | Licencia MIT (`LICENSE`, `Cargo.toml`/`jupiter-core/Cargo.toml` con `license` y `repository`, `THIRD-PARTY-NOTICES.md`), `SECURITY.md`, plantillas de issues/PR en `.github/`, secciones de feedback/licencia + badges en README, comunidad en `CONTRIBUTING.md` y `REFERENCIA-YTM-RS.md` actualizado; sin código Rust (159 tests). `master` listo para feedback de comunidad vía Issues. |
| `feat/ci-github-actions-gabriel-windows` | 🔄 PR #88 mergeado (2026-12-22) | CI con GitHub Actions (`.github/workflows/ci.yml`): jobs Windows MSVC y Linux x64 con tests (`--release --locked`) y build release, caché por SO, concurrencia, timeout 60 min; run `51122122689` OK en ambos (Windows 2m27s, Linux 4m25s; 145+14 tests OK y build limpio); primer run Linux falló por bit ejecutable de `build.sh`, corregido con `bash`; valida el código `cfg(unix)` del PR #83 en Linux. |
| `feat/accesibilidad-basica-gabriel-windows` | 🔄 PR #87 mergeado (2026-12-22) | Accesibilidad básica: `focus-visible` global con `--accent-text`, `@media (prefers-reduced-motion: reduce)` y `aria-label` en buscadores (Historial, Marcadores, Nueva pestaña, Paleta) y allowlist de Escudos; +1 test; **159 tests** (14 bin + 145 core); smoke CDP de etiquetas/CSS. |
| `feat/https-only-gabriel-windows` | 🔄 PR #86 mergeado (2026-12-22) | Solo HTTPS opt-in (`Config::https_only`, `https_upgrade_url`, reescritura en `engine::navigate` y `client::on_before_browse`, toggle en Escudos, `https_only=1/0` en `config.txt` y `KNOWN_CONFIG_KEYS`); 2 tests nuevos; **158 tests** (14 bin + 144 core); smoke CDP (`example.com` http→https, `127.0.0.1` sigue http). |
| `feat/exportar-importar-ajustes-gabriel-windows` | 🔄 PR #85 mergeado (2026-12-22) | Exportar/importar ajustes: `EXPORT_URL`/`IMPORT_URL`, `parse_import_text` (≤32 KB, `clave=valor`, claves conocidas), `write_export_file`/`read_import_file`, `render_page_with_notice`/`page_url_with_notice`; fachada `src/settings.rs` con diálogos nativos Guardar/Abrir (`SettingsExportDialog`/`SettingsImportDialog`), `apply_config` y avisos; 3 tests nuevos; **156 tests** (14 bin + 142 core); smoke CDP con ambos diálogos `#32770` que abren/cierran y dejan Ajustes vivo. |
| `feat/aviso-incognito-nueva-pestana-gabriel-windows` | 🔄 PR #84 mergeado (2026-12-22) | Aviso «Modo incógnito» en la nueva pestaña privada (`newtab::render_page_with_mode`/`page_url_for_mode`, `state::new_tab_url_for(incognito)` con caché `priv`/`normal`, usado por `open_private_tab`, `Action::NewTab` y cambios de fondo); 2 tests nuevos/ampliados; **153 tests** (14 bin + 139 core); smoke CDP (solo la privada muestra `.private-banner`) y captura `despues-incognito-aviso-windows.png`. |
| `feat/instancia-unica-linux-socket-gabriel-windows` | 🔄 PR #83 mergeado (2026-12-22) | Socket Unix para instancia única en Linux/macOS (`UnixListener`/`UnixStream`, `jupiter-rs-<fnv1a>.sock` en `$XDG_RUNTIME_DIR` o temporal con permisos `0600`, `build_payload`/`enqueue_payload` compartidos, socket huérfano eliminado al arrancar, lectura 64 KB/timeout 500 ms); +1 test; **152 tests** (14 bin + 138 core); regresión Windows del pipe OK (41 ms, abre `Descargas`); `cfg(unix)` sin validar en máquina Linux. CI GitHub Actions bloqueado por token `gh` sin scope `workflow`. |
| `feat/modo-incognito-gabriel-windows` | 🔄 PR #82 mergeado (2026-12-22) | Modo incógnito real (`RequestContext` CEF en memoria en `AppState.incognito_ctx`, `Tab.incognito`): `browser_view_create` con contexto privado; sin historial/sesión/marcadores/Memory Saver/autollenado de contraseñas; popups heredan incógnito; contexto compartido entre privadas y soltado al cerrar la última; `Ctrl+Mayús+N` (`Command::NewPrivateTab`) y paleta (`Action::PrivateTab`, `?action=private`), marca `◐` y tooltip; **151 tests** (13 bin + 138 core; +1), smoke CDP real (aislamiento cookie/localStorage, historial/sesión solo normal, contexto limpio al reabrir) y captura `despues-incognito-windows.png`. |
| `feat/reordenar-pestanas-gabriel-windows` | 🔄 PR #81 mergeado (2026-12-22) | Reordenar pestañas con `Ctrl+Mayús+Pág.Arriba/Abajo` (`Command::MoveTabLeft`/`MoveTabRight` en `shortcuts.rs` + test) y desde la paleta (`Action::MoveTabLeft`/`MoveTabRight`, `?action=move-tab-left/right`, commands con iconos); `browser::move_active_tab(delta)` intercambia la activa con su vecina, refresca la barra y guarda `session.txt` al instante; **150 tests** (13 bin + 137 core; +1), smoke CDP con 3 pestañas y captura `despues-reordenar-pestanas-windows.png`. Pendiente: arrastrar con ratón. |
| `feat/privacidad-borrar-datos-gabriel-windows` | 🔄 PR #80 mergeado (2026-12-22) | Privacidad/borrar datos (`privacy.rs` + fachada CEF): página `https://jupiter.invalid/privacy` (Ajustes y paleta) que borra historial (`history::clear`), cookies (`delete_cookies("", "")`), caché (`clear_http_cache` + `clear-cache.flag` aplicado antes de CEF al arrancar) y lista de descargas (`downloads::clear_records`), con «Borrar todo»; Descargas añade `DownloadAction` (`open/folder/dir/clear`), `completed_path`/`is_pdf_path`/`open_with_system`, botones «Abrir»/«Abrir PDF»/«Abrir carpeta»/«Vaciar lista» y avisos; **149 tests** (13 bin + 136 core; +7), smoke CDP real con cookie/historial/descarga y limpieza de caché al reiniciar; capturas `despues-privacidad-borrar-datos-windows.png` y `despues-descargas-abrir-windows.png`. |
| `feat/doom-offline-gabriel-windows` | 🔄 PR #79 mergeado (2026-12-22) | Doom offline en Juegos (`games.rs`): raycaster propio en canvas 480×300, mapa 16×16, 5 demonios con IA y línea de visión, HUD vida/munición/puntos, disparo con cono/cooldown, sprites con z-buffer, minimapa, pausa/reinicio, bucle `setTimeout(16)` + `performance.now()` que se para al salir/ocultar; hooks `__jupiterDoom`/`__jupiterGames.show`; descripción de paleta actualizada; **142 tests** (sin cambio de conteo), release sin warnings; smoke CDP con reloj de página y captura `despues-juegos-doom-windows.png`. |
| `feat/importar-historial-gabriel-windows` | 🔄 PR #78 mergeado (2026-12-22) | Importar historial de Chrome/Chromium/Edge/Brave/Firefox (`history_import.rs`: `rusqlite` bundled, copia temp con `-wal`, `urls`/`moz_places`, timestamps, rutas Windows/Linux, base más reciente por navegador; `merge_history` por URL con la más reciente y tope 500; panel en Historial + diálogo nativo «Elegir archivo…»; `OPEN_URL` `/history`); **142 tests** (13 bin + 129 core; +7); release sin warnings; smoke real con `node:sqlite` y captura `despues-historial-importar-windows.png` |
| `feat/instalador-release-v0.1.0-gabriel-windows` | 🔄 PR #77 mergeado (2026-12-22) | Docs del instalador Inno Setup 6.7.3 compilado/probado (137,2 MB), release v0.1.0 publicada (setup + portable con digests SHA-256) y análisis Madify; ver `docs/BENCHMARK.md` |
| `feat/temas-presets-json-gabriel-linux` | 🔄 PR #76 mergeado (2026-12-22, otra sesión) | Presets de tema JSON embebidos (10 propios, `theme_preset`, Ajustes, precedencia `theme.conf` > preset > base); 135 tests (122 core + 13 bin) |
| `feat/aplicador-actualizaciones-gabriel-windows` | 🔄 PR #75 mergeado (2026-12-21) | Aplicador nativo de actualizaciones (`update.rs`: `parse_release` con `serde_json`, semver, selección de asset con URLs GitHub, descarga streaming + SHA-256 con `ring` y verificación de `digest`, `--apply-update`/`--after` en `main.rs` antes de CEF, páginas de progreso/resultado, botón «Instalar automáticamente») + `scripts/release-windows.ps1`; **128 tests** (13 bin + 115 core; +5); release sin warnings; smoke local con `JUPITER_UPDATE_API` (caso bueno con helper ejecutando `.cmd` y caso digest malo) |
| `feat/autollenado-contrasenas-gabriel-windows` | 🔄 PR #74 mergeado (2026-12-21) | Autollenado y guardado de contraseñas en webs: `passwords::build_login_helper_script`/`login_helper_script`/`site_matches`/`save_from_login`; `EngineBackend::inject_password_helper` en `on_load_end`; canal consola `__JUPITER_PW_SAVE__` → `ConsoleSignal::PasswordSave` → `EngineEvent::PasswordSave`; +2 tests; **123 tests** (13 bin + 110 core); smoke real con servidor local 127.0.0.1:8123 y CDP (rellena usuario+contraseña, actualiza sin duplicar al enviar). |
| `feat/perfiles-multiples-gabriel-windows` | 🔄 PR #73 mergeado (2026-12-21) | Perfiles múltiples (`jupiter-core/src/profiles.rs` + `src/profiles.rs`): `profiles.txt`, Principal en base y resto en `<base>/profiles/<id>`, `config::base_data_dir()`/`data_dir()` por perfil activo, crear/renombrar/eliminar/cambiar (guarda `active` + relanza + cierra ventana con `CloseWindowTask`), página `Perfiles`, `Action::Profiles` en paleta y enlace en Ajustes, `html::percent_decode`/`parse_query` compartidos, `scripts/shot-window.ps1` elige la ventana visible más grande; **121 tests** (13 bin + 108 core; +6); release sin warnings; smoke CDP real con perfil temporal (crear/cambiar/volver/renombrar/eliminar) y captura `despues-perfiles-windows.png`. |
| `feat/gestor-contrasenas-local-gabriel-windows` | 🔄 PR #72 mergeado (2026-12-21) | Bóveda local cifrada (`jupiter-core/src/passwords.rs` + `src/passwords.rs`): `vault.bin` AES-256-GCM + PBKDF2-HMAC-SHA256 210 000 (ring), crear/desbloquear/bloquear, añadir/eliminar/ver/copiar, importar CSV Chrome/Edge/Firefox por diálogo nativo, `Action::Passwords` en paleta y enlace en Ajustes; **115 tests** (13 bin + 102 core; +8); release sin warnings; smoke CDP completo con perfil temporal (crear, añadir, bloquear, master mala, desbloquear, persistir) y `vault.bin` sin texto plano; captura `despues-contrasenas-windows.png` |
| `feat/importar-marcadores-html-gabriel-windows` | 🔄 PR #71 mergeado (2026-12-21) | `jupiter-core/src/bookmarks.rs`: `IMPORT_URL`, `is_import_action`, `parse_netscape_html` (Chrome/Edge/Firefox; comillas, entidades, http/https, dedupe, tope 1000), `merge_imported`, `import_html`/`import_file` (8 MB), render con botón «Importar HTML» y aviso (`render_page_with_notice`); fachada `src/bookmarks.rs` con `BookmarkImportDialog` + `BrowserHost::run_file_dialog` e intercepción en `client.rs`; **107 tests** (13 bin + 94 core; +4); release sin warnings; smoke CDP del botón y diálogo nativo; captura `despues-marcadores-importar-windows.png` |
| `docs/cobertura-usuario-promedio-gabriel-windows` | ✅ PR #70 mergeado (2026-12-21) | Docs: `docs/MAPA.md` §2.3 con la medición honesta de «usuario promedio» (~65 %) y pasos A–E; sin cambios de código |
| `feat/actualizaciones-github-gabriel-windows` | 🔄 PR #69 mergeado (2026-12-21) | Página de Actualizaciones (`jupiter-core/src/update.rs` + fachada `src/update.rs`, acción `updates` en paleta, enlace en pie de Ajustes, `https://jupiter.invalid/update` en `on_before_browse`): consulta GitHub Releases al abrirse/pulsar, semver con pre-releases, notas/tamaño/SHA-256/enlace al instalador o portable, solo URLs GitHub https; manifest `PerMonitorV2`; **103 tests** (13 bin + 90 core; +3); release sin warnings; smoke CDP real (404 → sin releases) y mock v0.2.0; captura `despues-actualizaciones-windows.png` |
| `feat/empaquetado-portable-instalador-gabriel-windows` | 🔄 PR #68 mergeado (2026-12-21) | `scripts/package-windows.ps1` + `installer/jupiter-rs.iss` (Inno Setup 6): runtime CEF con lista blanca, `dist\payload`, portable `.zip` (188,2 MB / 428,5 MB) validado desde el zip extraído, `/dist` en `.gitignore`; `-Installer` busca ISCC (no instalado aquí: aviso); **100 tests** (sin cambio); release sin warnings; docs actualizadas |
| `feat/reabrir-pestana-cerrada-gabriel-windows` | 🔄 PR #67 mergeado (2026-12-21) | Ctrl+Mayús+T (`Command::ReopenClosedTab`); pila `closed_tabs` de 16 (`ClosedTab { url, keep_awake }`, `push_closed_tab`); `close_tab` apila y `reopen_closed_tab` reabre activa con `keep_awake`; tests de atajo y pila; **100 tests** (13 bin + 87 core; +2); release sin warnings; `aeaa61f`; smoke de arranque |
| `fix/barra-titulo-sin-texto-gabriel-windows` | 🔄 PR #65 mergeado (2026-12-21) | `on_window_created` fija `set_window_title("")`: barra de título solo con logo y botones — □ ✕; el título de página vive en su pestaña; `ProductName`/icono siguen en taskbar/alt-tab; **98 tests** (sin cambio); release sin warnings; captura `despues-barra-sin-titulo-windows.png` |
| `fix/click-pestana-cierra-navegador-gabriel-windows` | 🔄 PR #64 mergeado (2026-12-21) | `ActionButton::on_button_pressed` encola `DeferredAction` con `post_task(ThreadId::UI)` (evita destruir el botón pulsado durante su evento de clic: fallo CEF Views #22); título de ventana fijo `Jupiter Rust` sin repetir el de la pestaña; **98 tests** (sin cambio); release sin warnings; `08809cb`; smoke con pulsos directos al HWND (título estable, proceso vivo) |
| `feat/theme-conf-gabriel-windows` | 🔄 PR #63 mergeado (2026-12-21) | `theme.conf` opcional en la carpeta de datos (`accent`, `accent_2`, `accent_text`, `bg` `#RRGGBB`); `ThemeOverride`/`parse_theme_override`/`theme_css_for`/`ui_accent` en `page_theme` con derivación de tonos; `config::load` lee el archivo; `native_ui` usa `ui_accent`; nota en Ajustes; **98 tests** (12 bin + 86 core; +2); release sin warnings; `7465a42`; smoke visual naranja cálido (#ff7a1a / #140d0a) |
| `fix/ventana-redimensionable-gabriel-windows` | 🔄 PR #62 mergeado (2026-12-21) | `MainWindowDelegate` implementa `can_resize`/`can_maximize`/`can_minimize` → 1 (cef-rs por defecto 0); sin `WS_THICKFRAME`/`WS_MINIMIZEBOX`/`WS_MAXIMIZEBOX`; verificado estilo `0x16CF0000`, minimizar/maximizar/restaurar y botones en titlebar; fallo cef-rs #21 en README; **96 tests**; release sin warnings; `0af8d90`; captura `despues-ventana-botones-windows.png` |
| `feat/instancia-unica-urls-gabriel-windows` | 🔄 PR #61 mergeado (2026-12-21) | `src/single_instance.rs`: pipe por perfil (`\\.\pipe\jupiter-rs-<fnv1a>`), `forward_to_running` en `main` antes de CEF, servidor Windows (`CreateNamedPipeW`/`ConnectNamedPipe`/`ReadFile`), `PENDING` + tarea `FlushPending`, `focus_window()`; URLs de `argv` y de 2.ª instancia; no-op de forwarding en no-Windows; **96 tests** (12 bin + 84 core; +1); release sin warnings; `b0565a9`; smoke real 2.ª/3.ª instancia y cierre 0 procesos |
| `feat/perfil-portable-gabriel-windows` | 🔄 PR #60 mergeado (2026-12-21) | `config::data_dir()` con `portable.txt` → `<exe>/data` (`resolve_data_dir` puro + OnceLock), perfil CEF en `<datos>/cef` (`cache_path`/`root_cache_path`, `persist_session_cookies=1`); **95 tests** (11 bin + 84 core; +1); release sin warnings; `4de0b9c`; smoke normal/portable y cierre 0 procesos; docs actualizadas |
| `feat/logo-visible-gabriel-windows` | 🔄 PR #59 mergeado (2026-12-21) | `assets/icon-32.rgba`/`icon-64.rgba` (generados por `scripts/make-icon.ps1`) embebidos como logo 3D: botón de nueva pestaña 32×32, `Window::set_window_icon` (32/64) y `WM_SETICON` con `ExtractIconExW` del exe en Windows (`win_chrome.rs`); `premultiply_rgba` puro con test; **94 tests** (sin cambio de conteo); release sin warnings; `2791349`; smoke visual en Windows/Victus (logo en titlebar, barra y taskbar) |
| `feat/build-windows-icono-segmentheap-gabriel-windows` | 🔄 PR #58 mergeado (2026-12-21) | `build.rs` + `winresource 0.1.34` (solo Windows): icono `assets/icon.ico` (planeta 3D diseñado con Sculta en `assets/icon.sculta`, empaquetado con `scripts/make-icon.ps1`), `ProductName`/`FileDescription` y manifest `SegmentHeap`; `windows_subsystem = "windows"` en release; medición 3 webs de fondo WS 706→680,5 MiB y privada 444,5→415,5 MiB; **94 tests** (sin cambio de conteo); release sin warnings; `3776a31`; análisis en `docs/REFERENCIA-YTM-RS.md` |
| `feat/clima-opcional-inicio-gabriel-windows` | 🔄 PR #57 mergeado (2026-12-21) | Clima opt-in en el inicio: `Config::{weather_enabled,weather_place}` (+ `clean_place`), tarjeta Clima en Ajustes (toggle + ciudad), widget `Clima` con Open-Meteo solo si está activado (`WEATHER_SCRIPT` aparte; desactivado sin widget ni red), clave de caché de `new_tab_url` ampliada, tests nuevos y captura real; **94 tests** (11 bin + 83 core; +3); release sin warnings; `dd3731f`; smoke real Madrid 7° parcialmente nublado; docs actualizadas |
| `perf/newtab-url-cache-gabriel-windows` | 🔄 PR #56 mergeado (2026-12-21) | `state::new_tab_url` cachea por `search_engine`/`page_theme`/`accent` (`AppState::newtab_url`, `newtab_cache_key` puro + test) y `html::data_url` usa tabla hex y reserva 3× (`0,907` → `0,061 ms` por 30 KB); `client.rs` usa `new_tab_url()`; **91 tests** (11 bin + 80 core); release sin warnings; `b08c29c`; medido arranque/reposo Windows/Victus; docs actualizadas |
| `feat/engine-frame-nav-gabriel-windows` | 🔄 PR #55 mergeado (2026-12-21) | `client.rs::on_before_browse` resuelve el `tab_id` con `tab_id_for_browser` y las acciones internas de paleta, nueva pestaña, Ajustes y Escudos navegan con `engine::backend().navigate` (sin `frame.load_url` directo); sin cambios en la lógica de páginas ni en el trait; **90 tests** (10 bin + 80 core; sin cambio de conteo); release sin warnings; `b931ecc`; smoke real Windows/Victus con URL interna de Escudos y `Alt+F4` (0 procesos); docs actualizadas |
| `feat/engine-window-gabriel-windows` | 🔄 PR #54 mergeado (2026-12-21) | `EngineBackend`: `create_main_window() -> bool`, `set_window_title(title) -> bool` y `quit()`; `CefBackend` crea la ventana principal (`MainWindowDelegate`/UI nativa/sesión), actualiza el título (suelta el Mutex antes de CEF) y sale del bucle de mensajes; `browser.rs`/`client.rs` delegan; `FakeBackend` con `CreateMainWindow`/`SetWindowTitle`/`Quit`; **90 tests** (10 bin + 80 core; sin cambio de conteo); release sin warnings; `03b434d`; smoke real Windows/Victus con Ctrl+T y Alt+F4 (0 procesos restantes); docs actualizadas |
| `feat/engine-lifecycle-gabriel-windows` | 🔄 PR #53 mergeado (2026-12-21) | `EngineBackend`: `attach_view(tab_id, url) -> bool`, `show_view(tab_id) -> bool`, `detach_view(tab_id) -> bool` y `close_all_views() -> usize`; `CefBackend` encapsula crear/adjuntar `BrowserView`, visibilidad, cierre de renderer al dormir/cerrar y cierre de todos los navegadores; `browser.rs` delega y conserva estado/historial/Memory Saver/salida; `FakeBackend` con `AttachView`/`ShowView`/`DetachView`/`CloseAllViews`; **90 tests** (10 bin + 80 core; sin cambio de conteo); release sin warnings; `45b622c`; smoke real Windows/Victus con Ctrl+T/Ctrl+W; docs actualizadas |
| `feat/engine-backend-gabriel-linux` | ✅ PR #15 mergeado | `src/engine.rs` (`EngineBackend` + `CefBackend`), 2 tests nuevos + smoke Xvfb |
| `feat/engine-events-gabriel-linux` | ✅ PR #16 mergeado | `EngineEvent`/`EngineEventSink`/`CoreEventSink`, callbacks de `client.rs` migrados; 77 tests |
| `feat/core-compartido-gabriel-linux` | ✅ PR #17 mergeado | `crates/jupiter-core` (`config`, `page_state`), workspace; 77 tests (66+11) |
| `experiments/servo-shell` | S0–S5 ✅ (sin merge) | `1558324` en origin: **S5 evaluación/puerta** — se queda en laboratorio, no promocionar (MSE/YouTube, APIs ausentes, VA-API eliminado, audio solo sink nulo, sin chrome/downloads); `s5/REPORT.md` |
| `feat/core-normalize-engine-gabriel-linux` | ✅ PR #18 mergeado | helper `normalize_search_engine` público en `jupiter-core` (+ asserts); 77 tests |
| `feat/core-paginas-compartidas-gabriel-windows` | ✅ PR #22 mergeado | `jupiter-core`: `page_theme`, `history`, `bookmarks`, `html`; tema/marca parametrizables y fachadas CEF en `src/`; 82 tests (53+29) |
| `feat/core-shields-gabriel-windows` | ✅ PR #24 mergeado | `jupiter-core`: `shields` + `resources/filters.txt`; reexport `crate::shields`; `adblock`/`base64`/`ureq` en core; 82 tests (49+33) |
| `feat/core-games-gabriel-windows` | ✅ PR #26 mergeado | `jupiter-core`: `games` (2048/Serpiente) extraído; `render_page`/`page_url` con `Config` + `brand_tag`; fachada `src/games.rs`; 83 tests (47+36) |
| `feat/core-palette-gabriel-windows` | ✅ PR #28 mergeado (2026-12-21) | `jupiter-core`: `palette` (Ctrl+K) extraído (`d6e7e73`); `render_page`/`page_url` con `Config` y pestañas; fachada `src/palette.rs`; 84 tests (44+40) |
| `feat/engine-devtools-gabriel-windows` | ✅ PR #30 mergeado (2026-12-21) | `EngineBackend`: `show_dev_tools`/`toggle_dev_tools` (`38a0a0a`), `tab_id_for_browser`, `browser.rs`/`client.rs` migrados; 84 tests (44+40) |
| `feat/core-memory-gabriel-windows` | ✅ PR #32 mergeado (2026-12-21) | `jupiter-core`: `memory` movido a `crates/jupiter-core/src/memory.rs` y reexportado en `src/main.rs` (`c0490bf`); FFI/lógica/tests intactos; **84 tests** (41 bin + 43 core); docs actualizadas |
| `feat/core-downloads-gabriel-windows` | ✅ PR #34 mergeado (2026-12-21) | `jupiter-core`: `downloads` movido a `crates/jupiter-core/src/downloads.rs` (`pub mod downloads;`) con `render_page(records, dir, &Config, brand_tag)`/`page_url(&Config, brand_tag)` y fachada CEF `src/downloads.rs`; 3 tests movidos + 1 de tema/marca; retirado `page_start` sin uso de la fachada CEF; **85 tests** (38 bin + 47 core); `a71a01e`; docs actualizadas |
| `feat/core-newtab-gabriel-windows` | 🔄 PR #36 mergeado (2026-12-21) | `jupiter-core`: `newtab` (inicio con widgets, reloj, Pomodoro, sonidos, accesos, fondos, buscador) movido a `crates/jupiter-core/src/newtab.rs` con `render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)` y fachada CEF `src/newtab.rs`; 4 tests puros movidos + 1 de marca parametrizable; se retira `search_icon` sin uso de `src/page_theme.rs`; **86 tests** (34 bin + 52 core); `4b2b040`; docs actualizadas; sin merge |
| `feat/core-settings-gabriel-windows` | 🔄 PR #38 mergeado (2026-12-21) | `jupiter-core`: `settings` (página Ajustes `Ctrl+,`: Memory Saver/`sleep_never`, buscador, barra de marcadores, Apariencia con acentos/fondos/Mica, Escudos y reset) movido a `crates/jupiter-core/src/settings.rs` (`pub mod settings;`, entre `page_theme` y `shields`) con `render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)`, `apply_query_to` puro y fachada CEF `src/settings.rs`; 4 tests puros movidos + 1 de marca parametrizable; retirados `ACCENTS`/`BACKGROUNDS` sin uso de `src/page_theme.rs`; **87 tests** (30 bin + 57 core; master 86 = 34 bin + 52 core); `d67c2e5`; docs actualizadas; sin merge |
| `feat/core-autocomplete-gabriel-windows` | 🔄 PR #40 mergeado (2026-12-21) | `jupiter-core`: `autocomplete` (sugerencias de la barra: historial + marcadores, ★, dedupe y límite) movido a `crates/jupiter-core/src/autocomplete.rs` (`pub mod autocomplete;`, antes de `bookmarks`) y reexportado en `src/main.rs` (`autocomplete, config, memory, page_state, shields`); sin CEF/UI/estado ni dependencias nuevas; `Suggestion`/`MAX_SUGGESTIONS`/`suggestions`/helpers y 5 tests intactos; retirados `Bookmark`/`HistoryEntry` sin uso de `src/bookmarks.rs`/`src/history.rs`; **87 tests** (25 bin + 62 core; master 87 = 30 bin + 57 core), release sin warnings; `13e4907`; docs actualizadas; sin merge |
| `feat/core-shields-page-gabriel-windows` | 🔄 PR #42 mergeado (2026-12-21) | `jupiter-core`: `shields_page` (página interna de Escudos: sitio actual, stats, filtros, allowlist) movido a `crates/jupiter-core/src/shields_page.rs` (`pub mod shields_page;`, después de `shields`) con `parse_action`/`render_page`/`page_url`/`apply_action_to` puros y marca parametrizable; fachada CEF fina en `src/shields_page.rs` (`state`, `shields`, `config::save`, `native_ui::refresh_all`); 3 tests movidos + 1 puro de marca/`parse_action`; retirados `page_start_config`/`brand` sin uso de `src/page_theme.rs` y `html_data_url` sin uso de `src/state.rs`; **88 tests** (22 bin + 66 core; master 87 = 25 bin + 62 core), release sin warnings; `a22eb35`; docs actualizadas; pendiente de merge |
| `feat/core-favicon-gabriel-windows` | 🔄 PR #44 mergeado (2026-12-21) | `jupiter-core`: `favicon` (`FaviconData`, `candidates`, `decode_icon`, `premultiply`, `fetch` con caché y descarga `ureq`; 4 tests) movido a `crates/jupiter-core/src/favicon.rs` (`pub mod favicon;`, entre `downloads` y `games`) y reexportado en `src/main.rs` (`autocomplete, config, favicon, memory, page_state, shields`); `browser.rs`/`native_ui.rs`/`state.rs` sin cambios; `image` pasa al core y el binario queda solo con `cef` + `jupiter-core` (se retiran `image`/`base64`/`ureq`); **88 tests** (18 bin + 70 core; master 88 = 22 bin + 66 core), release sin warnings; `549ddee`; docs actualizadas; sin merge |
| `feat/engine-load-hooks-gabriel-windows` | 🔄 PR #46 mergeado (2026-12-21) | `EngineBackend`: `inject_shields(tab_id)` y `restore_snapshot(tab_id)` en el trait neutral; `CefBackend` suelta el Mutex de `state()` antes de tocar CEF; `TabLoadHandler` solo con `tab_id` (retirado `inject_shields_page` y `Arc<Shields>` del handler), `on_load_start`/`on_load_end` filtran frame principal y delegan en el backend (snapshot antes que Escudos); `FakeBackend` con `InjectShields`/`RestoreSnapshot`; **88 tests** (18 bin + 70 core; sin cambio de conteo); release sin warnings; `8d76fd8`; docs actualizadas; sin merge |
| `feat/engine-downloads-gabriel-windows` | 🔄 PR #48 mergeado (2026-12-21) | `EngineBackend`: `begin_download(tab_id, id, url, suggested) -> Option<String>`, `update_download(tab_id, id, url, suggested, received, total, percent, complete, canceled, interrupted)` y `allow_permission(tab_id, kind) -> bool`; `CefBackend` delega en `crate::downloads` y acepta solo `"multiple_downloads"`; `TabDownloadHandler`/`TabPermissionHandler` reciben `tab_id` y llaman al backend (cast `get_raw() as u32` intacto); `FakeBackend` con `BeginDownload`/`UpdateDownload`/`AllowPermission`; **88 tests** (18 bin + 70 core; sin cambio de conteo); release sin warnings; `4abd391`; docs actualizadas; sin merge |
| `feat/core-shortcuts-youtube-gabriel-windows` | 🔄 PR #50 mergeado (2026-12-21) | `jupiter-core`: `youtube` (`YT_ADBLOCK_SCRIPT` byte a byte movido de `src/youtube.rs`, `pub mod youtube;` tras `shields_page`, reexportado en `src/main.rs`; `app.rs` sigue usando `crate::youtube::YT_ADBLOCK_SCRIPT`) y parte pura de `shortcuts` (`Command`, `command_for`, constantes privadas y 10 tests puros en `crates/jupiter-core/src/shortcuts.rs`, `pub mod shortcuts;` entre `shields_page` y `youtube`); `src/shortcuts.rs` queda como fachada CEF con `pub use jupiter_core::shortcuts::{Command, command_for}`, `handle` (KEYUP/CHAR y `FLAG_IS_REPEAT`), `run` y su test; **88 tests** (18 bin + 70 core; sin cambio de conteo); release sin warnings; `git diff --check` limpio; `6d66cc7`; docs actualizadas; sin merge |
| `experiments/webview2-windows` | ✅ PoC medida (sin merge ni promoción) | `c8e0f45` en origin: `jupiter-webview2-poc` 409 KB, Edge WebView2 159, `webview2-com 0.39.1` + `windows 0.62.2`; 7 procs/327 MiB WS/159 priv vs CEF 5/307/198; 4K60 AV1 8/1103/844/0,42 núcleo vs CEF 7/1289/1147/0,24; H.264/AAC + AV1/VP9 HW; arranque 608 vs 1663 ms; no cumple puerta |
| `experiments/cef-flags-gabriel-linux` | ✅ medición (sin merge) | `9cc7431` en origin: benchmark flags CEF (A/B/C vs baseline, 3 reps); ninguno promocionado, `src/app.rs` intacto |
| `experiments/egui-shell` | archivada/descartada | spike egui + CEF OSR descartado |
| `feat/...` #8–#18 | mergeadas | se pueden borrar en remoto cuando se quiera |

> No hay subagentes en curso (2026-12-22). La rama `experiments/servo-shell` está en
> origin en `e5457ce` (sin merge a master); el worktree `/tmp/opencode/wt-servo2` conserva el
> `target/` compilado con GStreamer+WebGL+WebGPU (~6,9 GiB). GStreamer 1.24.2 dev/plugins
> instalados; pila PipeWire aislada documentada en `s4b/scripts/audio/`. Siguiente: S5
> evaluación/puerta o pulir pendientes (chrome/popups, MSE upstream, audio real).

## 4. Backlog por carriles

### Carril 0 — Validación Windows/Victus (prioridad inmediata)

- [x] `scripts\build.cmd test --release --locked` sobre `master` (`0fec0e4` + fix `get_raw`):
      **77 tests OK** (66 bin + 11 `jupiter-core`), release sin warnings (2026-12-21). Corregido
      `TabPermissionHandler`: `PermissionRequestTypes::get_raw()` es `i32` en Windows → `as u32`
      (README #20).
- [x] Inicio con widgets/acentos/fondos y sonidos Web Audio reales validados en vivo:
      `AudioContext` `running`, lluvia/marrón/oleaje/viento, volumen/detener, parada al ocultar
      pestaña, reloj/Pomodoro/campana, accesos y `Ctrl+,`/`Ctrl+T`/`Ctrl+W`; reposo 5 procs /
      307 MiB WS / 198 privada / 0,02 núcleo (capturas `*-windows.png`).
- [x] Mica en Windows 11 (2026-12-21): DWM acepta attr 38 (2↔1), 20=1 y 33=2; capturas
      on/off idénticas porque CEF Views pinta fondo opaco → se queda opt-in apagado sin
      promocionar (34–36/1029 devuelven `0x80070057` en Win11 26H2).
- [x] Atajos F12 / Ctrl+Mayús+I / Ctrl+Mayús+J, cierre de DevTools, clic derecho →
      Inspeccionar elemento (`panel=elements`): validado en vivo (ventana DevTools propia,
      `panel=elements` en URL, 5/319 WS → 6/589 abierto → 5/389 tras cerrar; captura
      `despues-devtools-windows.png`).
- [x] Indicador `◌ N · ~X MB` de Memory Saver v3 y sueño/despertar con snapshot en Windows:
      3 despiertas 7 procs/411 MiB WS/225 priv → 2 dormidas 5/324/209 (−87 WS, −16 priv),
      `paging.bin` 262 B/2 registros, `sleep_never=localhost` respetado, formulario+scroll
      restaurados sin password/hidden, indicador `◌ 2 · ~33 MB`
      (`despues-memory-saver-v3-windows.png`).
- [x] Descargas: `%USERPROFILE%\Downloads` temporal, duplicado `informe final (1).txt`,
      `MULTIPLE_DOWNLOADS`, `_.._evil.txt` y `_CON.txt` saneados, `lento.bin`/`lento (1).bin`
      320 KB con `↓ 6 · 40%`, tooltip y layout 125 % OK, clic abre `Descargas` (6 registros) y
      `Ctrl+K → Descargas` OK (`despues-descargas-windows.png`,
      `despues-descargas-pagina-windows.png`).
- [x] Smoke de Juegos offline (#10) en Windows: `palette?action=games` → página `Juegos` con
      pestañas 2048/Serpiente y canvas renderizado, sin red ni procesos extra.
- [x] Smoke de `EngineBackend` en Windows: `Ctrl+L` navegación + título/URL, `F5` reload,
      `Alt+←/→`, zoom `Ctrl++`/`Ctrl+0` (dpr 1,25→1,369→1,25), `Ctrl+F` `1/1` + Esc,
      `execute_script` vía snapshot MSv3 y `window.open` → `NewTabRequested`; sin procesos
      extra ni cambios de código.
- [x] Reportar resultados y actualizar `docs/ESTADO.md`/`docs/BENCHMARK.md`/`docs/MAPA.md`
      (identidad `gabriel-windows`, sin mezclar mediciones de SO).

### Carril 1 — Capa de motor agnóstica (`EngineBackend`)

**Por qué**: compartir núcleo Rust (config, sesión, historial, marcadores, Escudos,
descargas, Memory Saver/páginas internas) entre CEF, WebView2 y Servo sin reescribir todo,
y aislar APIs de motor que cambian.

**Estado: slices integrados en `master` (PR #15 `b0a6801` + PR #16 `54a274a`), DevTools/
inspección en PR #30 mergeado (`c9032bf`), inyección de Escudos/snapshot en PR #46 mergeado
(`8d76fd8`, rama `feat/engine-load-hooks-gabriel-windows`), descargas/permisos en PR #48
mergeado (`6c9c3d0`, `4abd391`, rama `feat/engine-downloads-gabriel-windows`), ciclo de vida
de vista/pestaña en PR #53 (`45b622c`, rama `feat/engine-lifecycle-gabriel-windows`) y
ventana/sesión en PR #54 (`03b434d`, rama `feat/engine-window-gabriel-windows`)**:
- `src/engine.rs` contiene `trait EngineBackend` sin tipos CEF (ids `u32` + datos Rust),
  `CefBackend`, backend global `backend()` y `next_zoom_level()` puro.
- Operaciones del trait: `navigate`, `reload`, `go_back`, `go_forward`, `stop`, `focus`,
  `zoom`, `find`, `stop_find`, `execute_script`, `show_dev_tools`, `toggle_dev_tools`,
  `inject_shields`, `restore_snapshot`, `begin_download`, `update_download`,
  `allow_permission`, `attach_view`, `show_view`, `detach_view`, `close_all_views`,
  `create_main_window`, `set_window_title` y `quit`.
- Migrados a la abstracción: navegación activa y de paleta, atrás/adelante con el historial
  propio, recarga, zoom, foco al activar pestaña/foco de página, búsqueda en página,
  snapshot de Memory Saver, DevTools/inspección, inyección de Escudos y restauración de
  snapshot en los load handlers (PR #46), descargas/permisos (PR #48), creación/adjuntado,
  visibilidad, cierre y suspensión de vistas de pestaña (PR #53) y creación de la ventana
  principal, título y salida del bucle (PR #54). `CefBackend` suelta
  el Mutex de `state()` antes de tocar CEF.
- **Ventana/sesión (PR #54, `03b434d`)**: `create_main_window()` crea la ventana principal con
  `MainWindowDelegate` (que construye la UI nativa y restaura la sesión o abre la primera
  pestaña); `set_window_title(title)` actualiza el título de la ventana resolviendo el
  `Window` bajo el Mutex y soltándolo antes de tocar CEF; `quit()` sale del bucle de mensajes.
  `browser.rs` delega en `init`, `activate_tab`, `finish_sleep`, `update_tab_title` y
  `close_all_browsers`; `client.rs::on_window_destroyed` llama `quit()`. La sesión
  (`save_session`/`restore_session`/`session_snapshot`) sigue en el núcleo sobre
  `config`/estado y usa el ciclo de vida de vistas del backend. `FakeBackend`/`Call` con
  `CreateMainWindow`/`SetWindowTitle`/`Quit`; **90 tests OK** (10 bin + 80 core), release sin
  warnings, smoke real Windows/Victus: `Ctrl+T` y `Alt+F4` con 0 procesos restantes.
- **Ciclo de vida de vista/pestaña (PR #53, `45b622c`)**: `attach_view(tab_id, url)` crea el
  `BrowserView` (cliente/delegado de pestaña) y lo adjunta oculto a la ventana/layout;
  `show_view(tab_id)` muestra la vista de esa pestaña y oculta las demás (devuelve si hay
  `Browser` vivo para enfocar); `detach_view(tab_id)` quita la vista de la ventana, la oculta y
  cierra su navegador, y `close_all_views()` cierra todas las vistas/navegadores y devuelve el
  `browser_count` previo. `browser.rs` ya no manipula vistas/navegadores directamente: `open_tab`,
  `wake_tab`, `activate_tab`, `finish_sleep`, `close_tab` y `close_all_browsers` delegan en el
  backend; el núcleo conserva el estado de pestañas, historial, Memory Saver y la decisión de
  salir (`quit_message_loop` si el conteo es 0). `FakeBackend`/`Call` ampliados y test de
  despacho; **90 tests OK** (10 bin + 80 core), release sin warnings, smoke real Windows/Victus
  con `Ctrl+T`/`Ctrl+W`.
- **Descargas y permisos (PR #48 mergeado, `6c9c3d0`, `4abd391`)**: `CefBackend::begin_download` delega en
  `crate::downloads::begin_download` y convierte la ruta a `String`; `update_download` delega en
  `crate::downloads::update_download`; `allow_permission` acepta solo `"multiple_downloads"`.
  `TabClient` pasa `self.tab_id` a `TabDownloadHandler`/`TabPermissionHandler`; los handlers
  llaman al backend (se conservan `can_download=1`, `cont(ruta, 0)`,
  `refresh_downloads_indicator()` y el cast `get_raw() as u32`); permisos no múltiples
  devuelven `0`. `FakeBackend`/`Call` con `BeginDownload`/`UpdateDownload`/`AllowPermission`
  y test de despacho ampliado. **88 tests OK** (18 bin + 70 core; sin cambio de conteo),
  release sin warnings, `git diff --check` limpio; sin smoke en vivo (refactor sin cambio de
  comportamiento).
- **Inyección de Escudos y snapshot (PR #46 mergeado, `2cb67c2`, `8d76fd8`)**: `CefBackend::inject_shields`
  resuelve `browser_for(tab_id)`, lee la URL del frame principal, clona `shields` de `state()`
  (suelta el Mutex) y ejecuta `page_injection` en el frame principal con origen
  `jupiter://shields/page.js` (devuelve `true` solo si ejecutó JS); `restore_snapshot` consume
  `take_restore_snapshot(tab_id)`, genera `restore_script(&snapshot)` y lo ejecuta vía
  `execute_script` con origen `jupiter://memory/restore.js` (`false` sin snapshot). `client.rs`:
  retirado `inject_shields_page`; `TabLoadHandler` solo con `tab_id` (sin `Arc<Shields>`;
  `TabClient` conserva `shields` para `TabRequestHandler`/`AdblockHandler`); `on_load_start`
  filtra frame principal y llama `inject_shields`; `on_load_end` filtra frame principal y
  llama primero `restore_snapshot` y después `inject_shields` (sin subframes). `FakeBackend`/
  `Call` con `InjectShields(u32)`/`RestoreSnapshot(u32)` y test de despacho ampliado.
  **88 tests OK** (18 bin + 70 core; sin cambio de conteo), release sin warnings,
  `git diff --check` limpio; sin smoke en vivo (refactor sin cambio de comportamiento).
- Tests: 4 nuevos en `engine.rs` (backend falso, zoom puro, colector de eventos y
  clasificación de consola) → **77 tests OK**; smoke tests en Xvfb (navegación, recarga,
  Ctrl+F, Alt+←/→, zoom; y dormir con snapshot/media-aware/sesión) OK.
- **Eventos neutrales (PR #16)**: `EngineEvent` (`TitleChanged`, `UrlChanged`,
  `LoadingChanged`, `FaviconUrlsChanged`, `FindResult`, `SleepSnapshot`,
  `MediaPlayingChanged`, `CosmeticProbe`, `NewTabRequested`), `EngineEventSink`,
  `CoreEventSink`, `dispatch_event`, `ConsoleSignal::classify_console_message`;
  `client.rs` traduce callbacks CEF a eventos y ya no llama directo a la lógica de
  `browser.rs` en título/URL/carga/favicon/consola/find/popup. `CosmeticProbe` suelta el
  Mutex antes de calcular CSS/ejecutar JS.
- **DevTools e inspección (PR #30 mergeado, `c9032bf`, `38a0a0a`)**: `show_dev_tools(tab_id,
  Option<(i32, i32)>)` y `toggle_dev_tools(tab_id)` en el trait; `CefBackend` resuelve
  `browser_for(tab_id)` y suelta el Mutex antes de tocar CEF, con helper `open_dev_tools`
  (`BrowserSettings`/`DevToolsClient`/`Point`); `tab_id_for_browser(&Browser)` en `browser.rs`
  consulta `browser_to_tab` bajo Mutex; `toggle_devtools`/`open_devtools` y el menú contextual
  («Inspeccionar elemento») delegan en el backend; retirados `show_dev_tools_for` y
  `active_browser`. Test de despacho de `FakeBackend` ampliado (`ShowDevTools` con
  `Some((12, 34))`/`None` y `ToggleDevTools`); **84 tests OK** (44 bin + 40 core), release sin
  warnings; sin smoke en vivo (refactor sin cambio de comportamiento).
- **Cargas internas (PR #55, `b931ecc`)**: `client.rs::on_before_browse` resuelve el `tab_id`
  con `tab_id_for_browser` y las acciones de paleta, nueva pestaña, Ajustes y Escudos navegan
  con `engine::backend().navigate(id, &next)` en vez de `frame.load_url`; ya no quedan cargas
  directas con `Frame` en handlers. **90 tests OK** (10 bin + 80 core), smoke real Windows: URL
  interna de Escudos → `Escudos - Jupiter Rust`.
- Quedan fuera solo los backends WebView2/Servo pendientes (ventana/sesión en PR #54; ciclo
  de vida de vista/pestaña en PR #53; inyección de Escudos/snapshot en PR #46; DevTools/
  inspección en PR #30; descargas/permisos en PR #48).

**Siguientes pasos**:
- [ ] Revisar el diseño del trait al añadir el segundo backend: mantener ids estables y
      evitar tipos CEF en la interfaz; sin deadlocks con `state()`; operaciones puras
      testeables con backend falso.
- [x] Mover creación/adjuntado/cierre y suspensión de pestañas al backend (interfaz de
      ciclo de vida + handles opacos o registro interno del backend; PR #53 mergeado,
      `45b622c`).
- [x] Inyección de Escudos y restauración de snapshot en los load handlers (`inject_shields`/
      `restore_snapshot`, PR #46 mergeado, `2cb67c2`, `8d76fd8`).
- [x] Descargas y permisos en `EngineBackend` (`begin_download`/`update_download`/
      `allow_permission`, PR #48 mergeado, `6c9c3d0`, `4abd391`).
- [x] Completar eventos/servicios: ciclo de vida de vista/pestaña (PR #53) y ventana/sesión
      (PR #54; la sesión sigue como lógica del núcleo sobre `config`/estado).
- [ ] Exponer en la interfaz las operaciones restantes: ciclo de vida/ventana/sesión
      (inyección de Escudos/YouTube, snapshot, DevTools y descargas/permisos ya en
      PR #46/#30/#48); conservar historial propio y Memory Saver como lógica del núcleo.
- [ ] Separar lo que sigue siendo específico de CEF Views (widgets de la ventana nativa)
      del contenido web; el shell de Servo/WebView2 podrá tener su propia UI nativa usando
      el mismo núcleo.
- [ ] Mantener CEF como implementación por defecto y `master` siempre compilando; añadir un
      backend falso/stub en tests que permita probar acciones de UI sin CEF.

### Carril 2 — Laboratorio Servo (`experiments/servo-shell`, sin merge)

**Estado**: rama `experiments/servo-shell` en origin `1558324` (sin merge a master;
`master` 93da9c4 fusionado en `5d292ca`). S0 `34d5fd0`, S1 `c7d0f06`, build limpio
`ff4152f`/`7b82022`, S2a `0aab5f1`, S2b `4bd3920`, S2c `965e3e2`, S3 `7f4e9a9`, S4a `45451ab`,
S4b/S2d `e5457ce` y **S5 `1558324` (evaluación/puerta: se queda en laboratorio; no
promocionar)**. `s5/REPORT.md` resume evidencia S0–S4b y bloqueos (MSE/YouTube, APIs web,
VA-API eliminado, audio solo sink nulo, sin chrome/descargas); worktree
`/tmp/opencode/wt-servo2` conserva target (~6,9 GiB).

- [x] **S0 — Entorno y shell mínimo (Linux)** *(completado con salvedades, 2026-12-19)*:
      `servo = "=0.9.0"` con `mozjs_sys` precompilado (sin clang/libclang), shell winit 0.30
      con página local/HTTP, título/scroll/teclado/ratón/rueda reales (`xdotool`) y self-test
      API; mediciones en Xvfb aislado: **1 proceso / 47 hilos / ~236 MiB PSS / ~216 MiB
      privada / 3,2–4,7 % CPU** (2 procesos / ~242 MiB PSS con `--multiprocess`), arranque
      ~0,19 s, binario ~152,5 MiB; salida limpia (romper ciclo `AppState ↔ WebViewDelegate`
      en `exiting` para que `ServoInner::drop` corra). Pendiente para un S0 “limpio” en
      máquina/CI con `clang`/`libclang` y `-dev`: build limpio único y `MOZJS_FROM_SOURCE=1`.
      Comandos y errores literales en `experiments/servo-shell/s0/REPORT.md`.
- [x] **S1 — Navegación** *(2026-12-19/20, completado con salvedades)*: `s1/` crate
      `servo-s1-shell`; 1–3 `WebView` vivas compartiendo ventana/rendering context
      (`show/hide/set_focused`), `load/reload/go_back/go_forward` + historial, barra de
      dirección Ctrl+L (overlay interno `data:` + `<input>`, Enter/Escape por `document.title`),
      atajos Ctrl+L/T/W/Tab/Shift+Tab/1-9/R/Q y Alt+←/→/F5, páginas `file://`/HTTP/`data:` y
      `--multiprocess` (`request_create_new` encolado, sin fixture smoke; sin
      `ProtocolHandler` `jupiter:` aún; sin chrome persistente/pestañas clicables). Smoke
      Xvfb real: 6/6 escenarios, 31/31 checks, salida 0 sin huérfanos. Medido: 1 p 236,78
      MiB PSS / 47 hilos; 3 p 243,63 MiB / 49 hilos (+6,85 MiB) en 1 proceso; mp 1 p 241,93
      MiB / 2 procs y mp 3 p 261,02 MiB / 4 procs (un contenido por pestaña); binario S1
      ~152,52 MiB. CPU Xvfb ruidosa (0,75–5,98 % de 1 núcleo). Detalle en
      `experiments/servo-shell/s1/REPORT.md`.
- [x] **S2a — `jupiter-core` + `jupiter://` + sesión** (`0aab5f1`, `s2/` `servo-s2-shell`):
      dependencia path a `jupiter-core`; `ProtocolRegistry`/`ProtocolHandler` para
      `jupiter://newtab` y `jupiter://settings` (acento/fondo/buscador persistidos con
      `config::save`), `normalize_search_engine`, sesión `session.txt` al salir y
      `--restore-session`; build limpio normal 24:39 (152,51 MiB, 0 warnings), smoke 27/27
      checks en mono y multiprocess, 0 huérfanos; newtab 241,02 MiB PSS/227,59 privada (mp
      244,99/215,18). **Hallazgo**: submit GET nativo a `jupiter://` no disparaba el handler;
      se resolvió con `location.href` desde JS al endpoint GET. Detalle en `s2/REPORT.md`.
- [x] **S2b — `jupiter-core` en páginas `jupiter://`** (`4bd3920`, sync master `5d292ca`):
      `newtab`, `settings` (`apply_query_to`+`save`), `history` (`record`/`update_title`),
      `bookmarks` (`toggle`), `downloads`, `games`, `palette` (`TabItem` reales),
      `page_theme`/`html::data_url`, y `shields`/`passwords`/`profiles`/`updates` (render/
      config); shim `jupiter.invalid`→`jupiter://`; Ctrl+D/H/Mayús+O/K/,; persistencia real.
      Build 34:37 (154,33 MiB, 0 warnings); smoke Xvfb **47/47 checks** mono/mp, 0 huérfanos;
      newtab 257,02 MiB PSS mono (mp 261,40), +~16 MiB vs S2a. Detalle en `s2/REPORT-S2B.md`.
- [x] **S2c — Memory Saver y Escudos reales** (`965e3e2`, sin merge): `page_state`
      (`--sleep-after-secs`/`--no-sleep`, config `memory_saver`/`sleep_after_secs`/
      `sleep_never`/`min_free_mb` LRU, snapshot/restore, cierre/recreación WebView, sesión con
      dormidas, `metadata_only` en historial nativo) + Escudos con bloqueo real
      (`load_web_resource` + `intercept().cancel()`, stats/allowlist, cosméticos/scriptlets/
      cookies y `YT_ADBLOCK_SCRIPT` al `HeadParsed`) + paleta `activate/newtab`. Build sin
      warnings 154,66 MiB; smoke Xvfb **128/128 checks** mono/mp, 0 huérfanos. Medido 3
      pestañas mono 251,42→249,84 MiB PSS (−1,58; −2 hilos), mp 270,32→248,20 MiB (−22,1,
      −2 procs, −30 hilos; +13 privada). **Sin API de descargas nativas en Servo 0.9.0**. Detalle
      en `s2/REPORT-S2C.md`.
- [ ] **S2d/S3 — restante**: chrome/barra de marcadores/popups persistentes, animación/timers,
      rehidratación de historial nativo, importación nativa de marcadores/CSV, **matriz S3 de
      webs reales** (Wikipedia, GitHub, Hacker News, Google Docs, YouTube 1080p/4K,
      formularios/login) y prueba YouTube real.
- [x] **S3 — Matriz de compatibilidad** (`7f4e9a9`, `s3/`): 15 escenarios en Xvfb aislado,
      15/15 salidas 0, 0 crashes/huérfanos. OK: control `jupiter://newtab`, `local-heavy`
      (y mp), `local-login` real (POST/303/HttpOnly cookie/welcome/fetch), Wikipedia ES,
      Hacker News, MercadoLibre (salvedades), OpenStreetMap (Leaflet real). Parciales: GitHub
      (timeout 30 s, `IntersectionObserver`), Google Docs (login), YouTube (página carga,
      `<video>` readyState=0 sin `src` → binario sin `media-gstreamer`), AliExpress (imágenes,
      132 `fetchStart`), Reddit (feed real, `IntersectionObserver`), Excalidraw (`indexedDB`).
      Fallo: Mastodon (pantalla incompatibilidad, `indexedDB`/`IntersectionObserver`). Scripts/
      JSON/15 capturas en `s3/`; detalle y causas en `s3/REPORT.md`.
- [x] **S4 — Medios/GPU (primer slice)** (`45451ab`, `s4/`): feature `media-gstreamer`
      (39 crates, GStreamer 1.24.2), build 17:32/0 warnings/155,69 MiB; playback local real
      VP9+Opus, VP8+Vorbis, H.264+AAC y clic real OK (`readyState=4`, `currentTime` avanza,
      9–11/11 checks); audio audible no verificable en Xvfb; **YouTube no reproduce**:
      `MediaSource`/`managedMediaSource`/`mediaCapabilities` undefined, `<video>` readyState 0;
      WebGL/WebGL2/WebGPU null y `navigator.gpu` undefined; `servo-media-gstreamer 0.9.0`
      elimina plugins `va`/`vaapi` → sin VA-API, CPU 95–98 % de 1 núcleo en 320×240.
      16/16 salidas 0, 0 crashes/huérfanos. **Conclusión: no promocionar** a master.
- [x] **S4b/S2d — WebGL/WebGPU, audio aislado, historial propio** (`e5457ce`, sin merge):
      `webgl`+`webgpu` (+31 crates, build 24:59+16 s, 174,30 MiB), WebGL1/2 reales con
      llvmpipe (draw/píxel verificado), WebGPU adapter/device `Intel HD Graphics 520`, audio
      aislado PipeWire sink nulo (`sink-input RUNNING`), MSE/YouTube investigado (sin
      `MediaSource` en Servo 0.9.0, fallo estructural), H.264 progresivo remoto OK; historial
      propio por pestaña 14/14 checks tras dormir/restore; 9/9 salidas 0, +18–61 MiB PSS según
      escenario. **No promocionar**. Detalle en `s4b/REPORT.md`.
- [x] **S5 — Evaluación/puerta de promoción** (`1558324`, `s5/REPORT.md`): **se queda en
      laboratorio, no se promociona** (no cumple ≥30 % recursos con paridad funcional +
      CPU/1080p no peor + matriz; MSE/YouTube, APIs web, VA-API, audio real, chrome,
      descargas y DRM pendientes). Congelar S4b como referencia y revisar releases mensuales
      de Servo; en `master` seguir con CEF + `jupiter-core` (instalador Windows/ISCC +
      firma/release, H.264/AAC, i18n/CI; presets JSON ya hechos en PR #76).

**Puerta para promover**: ≥30 % menos RAM/PSS y procesos que CEF en la misma máquina,
CPU/1080p no peor, matriz de webs/formularios superada y tamaño/arranque medidos. Si no,
se queda en `experiments/servo-shell` documentado. Actualizar Servo por versiones fijadas
y medir cada salto; no perseguir commits diarios.

### Carril 3 — WebView2 en Windows (PoC separada)

**Estado (2026-12-21)**: **PoC medida en `experiments/webview2-windows` (`c8e0f45`, sin merge
ni promoción)**. Runtime Edge WebView2 159.0.4402.72, Rust 1.100.1, `webview2-com = "=0.39.1"`,
`windows = "0.62.2"`; exe 409 KB (runtime del sistema compartido 1143 MB/921 archivos).

- [x] Crear rama `experiments/webview2-windows` con README/objetivo, versiones fijadas
      (`webview2-com`/`windows`), runtime Edge y captura
      `despues-webview2-poc-windows.png`.
- [x] PoC mínima: ventana Win32 + una vista, nueva pestaña `data:`, navegación/popups en la
      misma vista, `F5`/`Alt+←/→`/`F12`, script de inicio (cosméticos), bloqueo por
      `WebResourceRequested` (403 local sin red), formularios/`localStorage`, CDP opt-in
      (`JUPITER_WV2_CDP_PORT`). **No** está aún detrás de `EngineBackend` ni tiene pestañas/
      chrome nativa/Memory Saver/`adblock-rust` (siguientes pasos si se retoma).
- [x] Medir: reposo nueva pestaña 7 procs / 327 MiB WS / 159 priv / 0,02 núcleo vs CEF
      5 / 307 / 198 / 0,02; `example.com` 7/338/160/0; YouTube 1080p60 AV1 8/979/686/0,21;
      4K60 AV1 8/1103/844/0,42 con 1 frame perdido/15 s; arranque 608 ms vs 1663 ms;
      compatibilidad `example.com`/Wikipedia/GitHub/HN/YouTube; H.264 1080p, AV1 4K y VP9 4K
      con `powerEfficient=true`.
- [x] Comparar y decidir: **no promocionar** (no cumple ≥30 % menos RAM y procesos: +2
      procesos/+20 MiB WS en reposo; 4K +75 % CPU aunque −15 % WS/−26 % privada). Queda como
      laboratorio Windows / posible modo ligero; ver `REPORT.md` en la rama y
      `docs/BENCHMARK.md`.

### Carril 4 — Reducir recursos en CEF (medido, sin fe)

Flags actuales en `src/app.rs`: `disable-direct-composition` (Windows workaround GPU AMD),
Linux `AcceleratedVideoDecodeLinuxGL` + `VaapiIgnoreDriverChecks` + `ignore-gpu-blocklist`;
`disable-features` con `SpareRendererForSitePerProcess,AudioServiceOutOfProcess`; red de
fondo off (`disable-background-networking`, `disable-component-update`, `disable-sync`,
`no-pings`).

- [x] **Primera medición aislada (2026-12-19, rama `experiments/cef-flags-gabriel-linux`
      `9cc7431`, sin merge)**: benchmark reproducible de 3 pestañas/6 iframes cross-site en
      Xvfb; baseline 12 procs/6 renderers/155,7 hilos/584,65 MiB PSS/385,28 privada vs
      A (`SitePerProcess` off) 10/4/131,7/564,95 (−3,4 % PSS, −4,9 % privada), B
      (`--renderer-process-limit=2`) 10/4/131,3/575,49, C (A+B) 8/2/106,7/571,70. Todos
      3/3 reps y regresión 6/6 sin fallos. **Decisión: no promocionar ninguno** (ganancia
      modesta, A/C reducen aislamiento cross-site, C empeora privada; `src/app.rs` idéntico
      a master). Detalle y parches en `experiments/cef-flags/` y `docs/BENCHMARK.md`.
- [ ] Si se plantea **modo ligero opt-in**, validar A en Windows/Victus y con webs pesadas
      (SPAs/vídeo/formularios) manteniendo el default aislado; no activar flags sin nueva
      medición.
- [ ] Probar en el futuro límites/candidatos distintos solo con benchmark reproducible
      (misma fixture/ventana) y documentar en `docs/BENCHMARK.md` y `docs/MAPA.md`.
- [ ] Mantener Memory Saver v3 como base y medir cualquier cambio de política/arquitectura
      contra esa línea base.

### Carril 5 — Producto / funciones restantes

- [x] Clima opcional con permiso en el inicio (PR #57, `dd3731f`: opt-in explícito en Ajustes
      con ciudad; solo entonces se incluye el widget y hace `fetch` a Open-Meteo; desactivado
      no añade HTML ni peticiones).
- [x] Perfil persistente (PR #60, `4de0b9c`: perfil CEF aislado en `<datos>/cef` con cookies
      de sesión persistentes; `portable.txt` junto al exe manda todo a `<exe>/data`).
- ✅ Actualizador e instaladores: empaquetado (`scripts/package-windows.ps1` +
      `installer/jupiter-rs.iss`, PR #68), página **Actualizaciones** (PR #69), **aplicador nativo**
      (PR #75: descarga con Rust, verificación SHA-256 contra el digest de GitHub, helper
      `--apply-update`/`--after`, páginas de progreso y resultado, botón «Instalar automáticamente»),
      `scripts/release-windows.ps1`, **Inno Setup 6.7.3** instalado y **`JupiterRust-setup-0.1.0.exe`
      compilado (137,2 MB) y probado** en carpeta temporal, y **release `v0.1.0` publicada** con setup
      + portable y digests verificados (PR #77); **CI de tests/builds Windows+Linux** en GitHub
      Actions (PR #88, run `51122122689` OK). Quedan la **firma de código** (requiere
      certificado; SmartScreen avisa como «editor desconocido») y la publicación automática de
      releases (hoy `scripts/release-windows.ps1`).
- [x] Icono propio, metadatos, manifest `SegmentHeap` y modo GUI sin consola en Windows
      (PR #58, `3776a31`).
- ✅ Instancia única y URL por línea de comandos (PR #61, `b0565a9`: named pipe por perfil en
      Windows; 2.ª instancia reenvía URLs, abre pestañas y trae la ventana al frente) y
      **socket Unix por perfil para Linux/macOS** (PR #83; compilado y tests OK en Linux vía CI
      PR #88; falta prueba GUI en vivo de 2 instancias en Linux).
- ✅ Migración de datos del usuario (bloque 6 de MAPA §2.3): importar marcadores desde HTML
      (PR #71), bóveda local de contraseñas cifrada + importar CSV (PR #72), perfiles múltiples
      con UI (PR #73), autollenado/guardado de contraseñas en webs (PR #74) e **importar
      historial de Chrome/Chromium/Edge/Brave/Firefox vía SQLite** (PR #78). Solo queda la
      sincronización entre dispositivos (opcional, fuera de alcance por ahora).
- ✅ Doom offline (PR #79): raycaster propio en `crates/jupiter-core/src/games.rs` junto a 2048 y
      Serpiente (fachada `src/games.rs`); sin assets ni red.
- ✅ Borrar datos de navegación y PDF/descargas (PR #80): página Privacidad (historial, cookies,
      caché en caliente + `clear-cache.flag` al arrancar, lista de descargas, «Borrar todo»),
      tarjeta en Ajustes y comando en paleta; Descargas con Abrir/Abrir PDF externo/Abrir
      carpeta/Vaciar lista.
- ✅ Reordenar pestañas con teclado/paleta (PR #81): `Ctrl+Mayús+Pág.Arriba/Abajo` y comandos
      «Mover pestaña a la izquierda/derecha» en la paleta; `move_active_tab` + `session.txt`
      inmediato. Pendiente: arrastrar pestañas con el ratón.
- ✅ Modo incógnito real (PR #82): `Ctrl+Mayús+N` o paleta → pestaña con `RequestContext` CEF
      en memoria (`cache_path` vacío, sin cookies persistentes), aislada de cookies/
      `localStorage` normales, sin historial/sesión/marcadores/Memory Saver/contraseñas, popups
      privados y contexto recreado al cerrar la última; marca `◐` y tooltip. Pendiente:
      ventana privada separada (el aviso dentro de la nueva pestaña ya está en PR #84).
- ✅ Socket Unix de instancia única en Linux/macOS (PR #83): mismo protocolo que el named pipe
      de Windows, socket `jupiter-rs-<fnv1a>.sock` con permisos `0600`; +1 test; regresión
      Windows del pipe OK; **compila y pasa tests en Linux vía CI (PR #88)**. Pendiente: prueba
      GUI en vivo de 2 instancias en Linux.
- ✅ CI con GitHub Actions (PR #88): `.github/workflows/ci.yml` con Windows MSVC y Linux x64
      (`test` + `build --release --locked`), run `51122122689` OK en ambos; token de `gh` con
      scope `workflow` ya autorizado.
- ✅ Licencia MIT y lanzamiento a comunidad (PR #89): `LICENSE`, avisos de terceros
      (`THIRD-PARTY-NOTICES.md`), `SECURITY.md`, plantillas de issues/PR, badges y secciones
      de feedback/licencia en README; `master` listo para recibir reportes de errores y
      propuestas.
- ✅ Release automática para tags `v*` (PR #90): `.github/workflows/release.yml` con
      Windows MSVC, tests/build, Inno Setup 6, portable+instalador, `SHA256SUMS.txt`,
      artifact y publicación con `gh release create --generate-notes`; dry-run con
      `workflow_dispatch` sin tag. Pendientes: validar dry-run y publicar v0.2.0; firma y
      H.264/AAC/DRM siguen pendientes.
- ✅ Versión 0.2.0 + `CHANGELOG.md` (PR #91): bump en Cargo.toml/core/Cargo.lock e instalador,
      notas de v0.2.0/v0.1.0, badge de release. Siguiente paso tras merge: `git tag v0.2.0 &&
      git push origin v0.2.0` para que `release.yml` publique la release y anotar digests/run.
- ✅ Licencia de atribución visible JRAL-1.0 (PR #92): sustituye MIT por licencia personalizada
      que permite uso comercial/derivados con atribución visible obligatoria a Jupiter Rust /
      Gabriel Molletones; `license-file` en ambos Cargo.toml; paquete copia LICENSE y
      THIRD-PARTY-NOTICES. Pendiente: validar dry-run/v0.2.0 del workflow de release y publicar
      tag; si se busca adopción empresarial, revisar licencia con asesoría legal.
- ✅ Autoría y citación (PR #93): `AUTHORS.md` + `CITATION.cff` + línea de autor en README para
      portafolio y crédito académico/profesional; 159 tests.
- ✅ i18n fase 4 completada (Actualizaciones y Juegos, PR #115): páginas, JS, avisos y errores
      de Actualizaciones (incluido `src/update.rs`) y Juegos en es/en/ru; **180 tests**.
      Todas las superficies de la app están traducidas.
- ✅ i18n fase 4 parcial (Contraseñas, PR #114): bóveda completa (página, JS, avisos, errores e
      importación CSV) en es/en/ru; **178 tests**. Pendiente fase 4: Actualizaciones y Juegos.
- ✅ i18n fase 4 parcial (Perfiles, PR #113): página y avisos/errores de perfiles en es/en/ru;
      textos de lanzamiento para Reddit/Facebook en `docs/LANZAMIENTO.md`. **177 tests**.
      Pendiente fase 4: Contraseñas, Actualizaciones y Juegos.
- ✅ Seguimiento de códecs/DRM y fallback (PR #112): `docs/CODECS.md` (estado, alternativas
      gratuitas, licencias y rutina de seguimiento) y **Abrir en el navegador del sistema** en
      el menú ☰ para webs con H.264/AAC/DRM; issue #106 actualizado con el plan.
- ✅ Limpieza de ramas (2026-12-22): `delete_branch_on_merge=true` y 104 ramas de PRs
      mergeados borradas en GitHub; solo `master` + 5 `experiments/*` (no fusionadas).
- ✅ Código de conducta y seguridad de comunidad (PR #111, docs): `CODE_OF_CONDUCT.md`
      (Contributor Covenant 2.1) enlazado en README/CONTRIBUTING; activados en GitHub el
      reporte privado de vulnerabilidades, Dependabot alerts y security updates, secret
      scanning con push protection y security policy. Code scanning (CodeQL) pendiente.
- ✅ Preparación de lanzamiento beta (PR #110, docs): Discussions activas y enlazadas
      (bienvenida #103), issues de roadmap #104–#109, aviso SmartScreen en README, y plan y
      textos de lanzamiento en `docs/LANZAMIENTO.md` (oleada 1 amigos/contactos, oleada 2
      LinkedIn/X/comunidad Rust). Recomendación: lanzar ya en beta abierta, con avisos de
      SmartScreen y límites conocidos.
- ✅ Barra más cuidada e i18n fase 3 (PR #102): separación de 7 px + línea de 1 px entre
      pestañas y toolbar, padding 16/8; traducidos Privacidad, Escudos, Historial y Marcadores
      (incluidos avisos y JS); **176 tests**. Pendiente i18n fase 4: Contraseñas, Perfiles,
      Actualizaciones y Juegos.
- ✅ UI tipo Brave (PR #101): barra de pestañas separada de la barra de URL con más aire
      (42+6+58 px), menú principal ☰ nativo (navegación, páginas internas, buscar, imprimir,
      configuración, acerca de, salir) y Ajustes con barra lateral de secciones, buscador y
      sección activa persistida con `#view=…`; **173 tests**; smoke CDP y capturas revisadas.
- ✅ i18n fase 2 (PR #100): Nueva pestaña y Paleta traducidas a es/en/ru, incluidos los textos
      dinámicos de JavaScript vía `window.__JUPITER_I18N` (`js_string`/`js_bundle`) y las
      etiquetas de acentos/fondos (`accent_label`/`background_label`). **172 tests** (14 bin +
      158 core); smoke CDP de Nueva pestaña en inglés y ruso. Pendiente i18n: Historial,
      Marcadores, Escudos, Privacidad, Contraseñas, Perfiles, Actualizaciones y Juegos.
- ✅ Identificación como Google Chrome (PR #99): `User-Agent` ya era Chrome puro; se completan
      `Sec-CH-UA`/`Sec-CH-UA-Full-Version-List` en peticiones y `navigator.userAgentData` en JS
      con la marca Google Chrome. Verificado con servidor de eco y con la pantalla de inicio de
      sesión de WhatsApp Web (`Scan to log in`); sin login real con cuenta todavía.
- ✅ Idiomas es/en/ru escalables (PR #98): motor i18n en `jupiter-core` con catálogos
      `locales/{es,en,ru}.txt`, detección automática del locale del SO con mapeo de variantes,
      cascada de fallback, selector en Ajustes (`language=auto|es|en|ru`) y refresco en caliente
      de la barra; traducidos barra nativa, menú contextual, Ajustes y Descargas. **167 tests**
      (14 bin + 153 core). Pendiente (siguiente fase): migrar Nueva pestaña, Paleta, Historial,
      Marcadores, Escudos, Privacidad, Contraseñas, Perfiles, Actualizaciones y Juegos a claves;
      proceso en `docs/I18N.md`.
- ✅ Descargas: pausar, reanudar y cancelar (PR #96): `DownloadState::Paused`, acciones
      `pause|resume|cancel?id=N`, botones Pausar/Cancelar y Reanudar/Cancelar, barra de progreso
      en pausa, `DownloadItemCallback` de CEF por id en `thread_local` y `update_download(...,
      paused)`; tooltip con pausadas separadas de «en curso». Smoke real con descarga lenta:
      pausa congela el archivo, reanudar lo hace crecer y cancelar borra el parcial. **160
      tests** (14 bin + 146 core).
- ✅ Accesibilidad nativa UIA en la barra (PR #95): nombres legibles y dinámicos en todos los
      botones nativos, pestañas, cerrar pestaña, marcadores y resultados de búsqueda; smoke con
      UI Automation (14 botones); 159 tests. Confirmado GPU HW activo en Windows/Victus con CDP
      `SystemInfo` (AMD ANGLE D3D11; solo `--disable-direct-composition`, sin `--disable-gpu`).
- ✅ Aviso de modo incógnito en la nueva pestaña (PR #84): banner visible «Modo incógnito» en
      la página de nueva pestaña privada (y al cambiar de fondo), integrado con
      `new_tab_url_for(incognito)`; 153 tests OK.
- ✅ Exportar/importar ajustes (PR #85): botones en Ajustes con diálogos nativos Guardar/Abrir,
      validación `parse_import_text` (≤32 KB, `clave=valor`, claves conocidas), aviso escapado y
      guardado/aplicación al importar; 156 tests OK.
- ✅ Solo HTTPS (HTTPS-only) opt-in (PR #86): `Config::https_only` + `https_upgrade_url`
      (respeta localhost/redes locales), toggle en Escudos y reescritura en navegación; 158
      tests OK. Pendiente: bloqueo de huella/proxy y ventana privada separada.
- ✅ Accesibilidad básica (PR #87): `focus-visible` global, `prefers-reduced-motion` y
      `aria-label` en los buscadores y allowlist; 159 tests OK. Pendiente: auditoría completa
      con lector de pantalla, arrastrar pestañas con ratón y menú de navegador completo
      (la paleta ya busca entre pestañas abiertas).
- [ ] Decisión **H.264/AAC** (CEF oficial no los trae; build propio/comunidad, WebView2
      Windows o asumir limitación).
- 🔒 Extensiones Chrome: no posibles en CEF 158 (no reabrir sin cambio de motor/API).
- [ ] Validar/actualizar documentación y pruebas de todo lo anterior.

### Carril 6 — Ecosistema (vigilar, no integrar aún)

- **Servo**: releases mensuales (v0.9.0, 11-dic-2026); mejoras de embedding/WebDriver y
  compatibilidad; política upstream “No AI”.
- **Blitz** (DioxusLabs): HTML/CSS modular en Rust; posible experimento futuro de
  lector/documentos ligeros, no navegador completo.
- **Nova**: motor JS experimental en Rust; solo seguimiento.
- **Lumen** (`lucid-softworks/lumen`, lumenjs.org, jul-2026, ~445 estrellas en dic-2026, MIT):
  motor y runtime JavaScript desde cero en Rust (std-only, tres niveles intérprete/bytecode/JIT
  x86-64 y ARM64, ES modules/CommonJS, `fetch`/`URL`/`Response`, servidor HTTP, gestor
  npm/JSR); declara 100 % Test262 (53 400/53 400) y API para embeber. **No es un navegador**
  (sin HTML/CSS/DOM/layout/medios/sandbox). Vigilar para un futuro motor propio
  (p. ej. Blitz + Lumen) o herramientas; no sustituye a V8 dentro de CEF ni a SpiderMonkey en
  Servo sin DOM bindings/Web APIs/Wasm/seguridad y validación de producción. No integrar aún.
- **Ladybird**: navegador independiente activo, no embebible como CEF.
- **Madify** (`madriztra/Madify`, 21-dic-2026, ~307★): el repo principal es solo
  releases/README/CHANGELOG (`Madify-Setup.exe` ~1,5 MB, `language: null`, sin licencia); el
  código está en **`madriztra/Madify-Source`** (**MIT**, ~434 KB de Rust). UI nativa Rust
  (Win32 + GDI+, sin egui/CEF) y motor **WebView2** (`webview2-com 0.39` + `windows 0.62`, el
  mismo stack de nuestra PoC `experiments/webview2-windows`). La «trampa»: no es motor propio ni
  embute Chromium — el instalador pesa 1,5 MB porque **WebView2 ya viene en Windows 11** — y es
  Windows 10/11 only (sin Linux). Ideas aprovechables (sin copiar su código): extensiones CRX3
  de Chrome Web Store sobre WebView2, updater con SHA-256, DNS cifrado (DoH), pestañas privadas
  temporizadas, reader mode, pestañas verticales/grupos e importar marcadores. Confirma que el
  track WebView2 es viable como producto Windows-only, pero nuestra PoC midió más RAM/procesos
  y +75 % CPU en 4K que CEF → no cambiar de motor; no requiere prueba propia.
- **UI Rust**: egui, iced, gpui, slint, xilem, wgpu/WebRender; aprovechar avances para el
  shell del laboratorio, sin introducir renderer web fijo en la barra estable.

## 5. Protocolo de medición (para comparar CEF vs WebView2 vs Servo)

### Linux/Xvfb aislado

1. Matar procesos previos de prueba y crear `HOME`/`XDG_*` temporales bajo
   `/tmp/opencode/...` (no usar el home real).
2. Lanzar `Xvfb :N -screen 0 1280x860x24` y la app con
   `LD_LIBRARY_PATH="$PWD/target/release"` y `JUPITER_CDP_PORT` solo para automatización.
3. Medir con PSS/RSS/privada/CPU de todos los procesos del navegador en una ventana de
   10 s tras reposo estable (no justo tras arrancar; el arranque se reporta aparte).
4. Comparar siempre **misma máquina, misma sesión, mismo escenario**; anotar varianza y
   si Xvfb usa compositing software (el cursor parpadeante del buscador pesa en CPU).
5. Limpiar procesos y Xvfb al terminar. Para pruebas de UI usar `xdotool` dentro del Xvfb
   y/o CDP (`Runtime.evaluate` con `userGesture`, `Input.dispatchMouseEvent`).
6. Guardar capturas relevantes en `docs/capturas/despues-*.png` y cifras en
   `docs/BENCHMARK.md`, `docs/MAPA.md`, `docs/ESTADO.md`.

### Windows/Victus

- RAM: `Get-Process -Name jupiter-rs | Measure-Object WorkingSet64 -Sum` y privada por
  proceso (`Get-CimInstance Win32_Process`).
- CPU: delta de `CPU` de todos los procesos en 10 s, mismo vídeo/calidad; recordar que el
  % del Administrador de tareas es sobre todos los hilos (1 % de 12 hilos = 0,12 núcleo).
- Vídeo: `video.getVideoPlaybackQuality()` y `movie_player.getStatsForNerds()`.
- Reportar con identidad `gabriel-windows` y no mezclar con cifras Linux.

### Matriz común de motores (mínimo)

| Escenario | Qué medir |
|---|---|
| Reposo nueva pestaña | procesos, PSS/WS, privada, CPU 10 s, arranque |
| 10 webs reales | carga OK/fallos, procesos, RAM, CPU, tiempo de carga percibido |
| YouTube 1080p | frames perdidos, CPU, GPU/códec, RAM |
| Formularios/login | campos, envío, cookies/sesión, contraseñas no persistidas |
| Páginas internas | inicio, ajustes, historial, marcadores, Escudos, Descargas, paleta, juegos |
| Distribución | tamaño binario, runtime/dependencias, tiempo de build |

Registrar cada corrida con fecha, commit, SO, comando y resultado; no comparar números de
SO/entornos distintos como si fueran el mismo benchmark.

## 6. Fases de trabajo

- **Fase A (ahora, 2026-12-19)**:
  - [x] Documentar este plan y el estado operativo.
  - [x] Terminar/revisar primer slice de `EngineBackend` y mergearlo a `master` (PR #15,
        `b0a6801`; 75 tests) y eventos neutrales (PR #16, `54a274a`; 77 tests).
  - [x] Terminar S0 de Servo (completado, `34d5fd0` / rama `7b82022`; build limpio
        25:13 con clang 18 y `MOZJS_FROM_SOURCE=1` 46:42 con clang 19 OK).
  - [x] Terminar S1 de Servo (completado, `c7d0f06` / rama `7b82022`:
        navegación multitab + barra de dirección + mediciones 1/3 pestañas; siguiente S2).
  - [ ] En cuanto haya Victus: validación Windows de #8–#16.
- **Fase B**:
  - [x] Completar abstracción de ciclo de vida/eventos y núcleo compartido (eventos, ciclo de
        vida de vista/pestaña, ventana/sesión y cargas internas ya en `EngineBackend`; núcleo
        compartido completo).
  - [ ] Crear benchmark reproducible en repo para matriz de motores (carril 4 ya tiene uno).
  - [x] Medir flags CEF candidatos en ramas aisladas (carril 4: A/B/C medidos, ninguno
        promocionado; ver bitácora).
- **Fase C**:
  - [x] PoC WebView2 en Windows con benchmark (`c8e0f45`, rama `experiments/webview2-windows`,
      sin merge ni promoción; falta opcionalmente integrarla en `EngineBackend`, medir flags
      y validar matriz amplia); ver carril 3 y `docs/BENCHMARK.md`.
  - [x] Servo S2a (`0aab5f1`), S2b (`4bd3920`) y **S2c** (`965e3e2`: Memory Saver/Escudos
        reales/paleta, 128/128 checks mono/mp).
  - [x] Servo S3 (matriz de 15 escenarios reales, `7f4e9a9`; 0 crashes; APIs faltantes
        documentadas) → siguiente **S4 medios/GPU**.
  - [x] Servo S4a/S4b/S2d (`45451ab`, `e5457ce`): `media-gstreamer` (playback local
        VP9/VP8/H.264+AAC y H.264 progresivo remoto OK), WebGL1/2 reales con llvmpipe, WebGPU
        adapter/device, audio aislado PipeWire sink nulo, historial propio 14/14 tras dormir/
        restore; YouTube bloqueado por falta de `MediaSource`/MSE; **no promocionar**.
  - [ ] Servo **S5 evaluación/puerta** (y pulir pendientes si procede).
- **Fase D**:
  - [ ] Decisión “modo ligero” vs laboratorio con datos S0–S4b.
  - [ ] Funciones de producto restantes (clima/perfil/updater/Doom/H.264) según prioridad.
  - [ ] Revisión periódica de releases de Servo y ecosistema Rust.

## 7. Trabajo en curso y bitácora

### 2026-12-19

- Mergeado PR #13 (Descargas nativas) en `master` (`6da3137`); 73 tests OK; release Linux
  sin warnings; benchmark y captura `despues-descargas.png` documentados.
- Mergeado PR #14 (`f09f6aa`): creado este plan de ejecución y enlaces en
  ESTADO/PLAN-RAMAS/MAPA/README/CONTRIBUTING para conservar el mapa entre sesiones.
- Mergeado PR #15 (`b0a6801`): **EngineBackend primer slice** (`src/engine.rs` +
  `CefBackend`, 75 tests, release sin warnings, smoke test Xvfb con navegación, recarga,
  Ctrl+F, Alt+←/→ y zoom). Pendiente completar ciclo de vida/eventos y backends.
- Lanzados en paralelo dos subagentes (modelo `opencode-go/deepseek-v4.1-flash#max`):
  - **EngineBackend** (`/tmp/opencode/wt-engine`, rama
    `feat/engine-backend-gabriel-linux`): ✅ terminado, revisado e integrado en PR #15
    (`2d37d52` → rebase `ce2bfea` → merge `b0a6801`).
  - **Servo S0** (`/tmp/opencode/wt-servo`, rama `experiments/servo-shell`): ✅ terminado,
    revisado y subido. `34d5fd0 Completa hito S0 de Servo con shell mínimo y mediciones`;
    sincronizado con `master` en `f22f6f4`; sin merge a `master` (experimental).
    Resultados: `servo = "=0.9.0"` + `mozjs_sys` precompilado, shell winit 0.30 con
    local/HTTP, entrada/scroll reales y `--multiprocess`; 1 proceso / ~236 MiB PSS / ~216
    privada / 3,2–4,7 % CPU en Xvfb; binario ~152,5 MiB; build con workarounds locales
    (fontconfig shim, `CPATH` libz-sys) y sin build limpio único. Detalle en `s0/REPORT.md`.
    Siguiente hito: **S1 — Navegación** (ya hecho abajo).
- Documentada la medición S0 en `docs/BENCHMARK.md` (sección experimental con salvedades:
  no comparable 1:1 con CEF; sin medios/WebGL, llvmpipe, una sola vista). Rama
  `experiments/servo-shell` subida a origin (`f22f6f4`), worktree `/tmp/opencode/wt-servo`
  conservado con target compilado para S1.

- Mergeado PR #16 (`54a274a`): **eventos neutrales de `EngineBackend`** (`EngineEvent`,
  `EngineEventSink`, `CoreEventSink`, `ConsoleSignal`; callbacks de `client.rs` migrados).
  77 tests, build sin warnings, smoke Xvfb de título/URL/favicon/búsqueda y
  Memory Saver/media-aware/sesión. Worktree `/tmp/opencode/wt-engine2` limpiado.
- Instalado toolchain C++ que faltaba para S0/Servo (vía `sudo apt`): `clang` 18,
  `libclang-dev`, `llvm-dev`, `cmake`, `ninja` y cabeceras `-dev` de fontconfig, freetype,
  X11/XCB, GL/EGL, XKB, Wayland, SQLite y zlib (`clang-19` añadido el 2026-12-20; ver abajo
  la validación del build limpio y `MOZJS_FROM_SOURCE=1`).
- **Servo S1 — Navegación** (`/tmp/opencode/wt-servo`, rama `experiments/servo-shell`,
  modelo `opencode-go/deepseek-v4.1-flash#max`): ✅ terminado, revisado, sincronizado con
  `master` y subido (`c7d0f06` → merge `1bc26aa` → docs `d3ff659`; worktree conservado con
  targets compilados). `s1/` crate `servo-s1-shell`: 1–3 `WebView` vivas en un rendering
  context, barra de dirección Ctrl+L (overlay `data:`), atajos de pestañas/navegación,
  `file://`/HTTP/`data:`, `--multiprocess`; smoke Xvfb 6/6 escenarios y 31/31 checks, 0
  huérfanos. Medido: 1 p 236,78 MiB PSS / 47 hilos; 3 p 243,63 MiB (+6,85 MiB) / 49 hilos;
  mp 1 p 2 procs/241,93 MiB, mp 3 p 4 procs/261,02 MiB; binario ~152,52 MiB. Limitaciones:
  sin chrome persistente/pestañas clicables nativas, `request_create_new` sin fixture smoke,
  sin `ProtocolHandler`/`jupiter:`, sin animación/timers, sin medios/WebGL. Siguiente: **S2 —
  Núcleo Rust compartido**.
- **Flags CEF — carril 4 medido** (`9cc7431`, rama experimental `experiments/cef-flags-gabriel-linux`):
  3 pestañas + 6 iframes cross-site en Xvfb; baseline 12 procs/6 renderers/584,65 MiB PSS vs
  A `SitePerProcess` off 10/4/564,95 (−3,4 % PSS), B `renderer-process-limit=2`
  10/4/575,49, C A+B 8/2/571,70; regresión 6/6 OK. **Ninguno se promociona** (`src/app.rs`
  idéntico a master; ganancia modesta y A/C reducen aislamiento). `docs/BENCHMARK.md`
  actualizado y rama subida; worktree `/tmp/opencode/wt-cef-flags` eliminado.

### 2026-12-20

- **Crate `jupiter-core` integrado (PR #17, `9da5f15`)**: workspace con
  `crates/jupiter-core` (`config` + `page_state` íntegros R100, solo `std`/`flate2`, sin
  CEF/UI), `jupiter-rs` depende por path y conserva `crate::config`/`crate::page_state` vía
  re-export; `Cargo.lock` actualizado. `cargo test --release --locked`: **77 OK** (66 bin +
  11 core); `cargo build --release --locked` y `cargo run` OK sin warnings nuevos; worktree
  `wt-core` eliminado. Recomendación: seguir con `page_theme` (parametrizar `page_start`/
  `brand` CEF) y luego `history`/`bookmarks`/`shields`; S2 de Servo podrá depender de
  `jupiter-core`.
- **Build limpio Servo validado** (`experiments/servo-clean-build-gabriel-linux`, commits
  `ff4152f` y `7b82022`, fusionado en `experiments/servo-shell` `7b82022` y subido):
  - Build normal limpio con `clang` 18 (mozjs precompilado): **25:13** pared, `target/`
    2,93 GiB, binario **152,37 MiB**, smoke local OK; único ajuste
    `PKG_CONFIG=/usr/bin/pkg-config`, sin shims de fontconfig/libz-sys.
  - `MOZJS_FROM_SOURCE=1` con `clang-19`/`libclang-19-dev`/`llvm-19-dev` instalados
    (SpiderMonkey 153 exige clang ≥19; clang 18 falla en configure): **46:42** pared,
    target 4,24 GiB, binario **151,41 MiB**, SpiderMonkey real (`libjs_static.a` ~488 MiB),
    smoke 3/3 OK (local/http/selftest, 0 huérfanos; local 238,13 MiB PSS/219,10 privada;
    http 239,71/219,43).
  - Workarounds de fontconfig/libz-sys retirados. Para iterar usar build normal; el build
    desde fuente queda para CI/validación de toolchain. Worktree `wt-servo-clean` eliminado
    (targets liberados); detalle en `experiments/servo-shell/clean-build/REPORT.md`.
- **Si se retoma S2b**: worktree `/tmp/opencode/wt-servo2` (target compilado) o recrear desde
  `experiments/servo-shell` `0aab5f1`; recordar no matar ventanas reales del usuario
  (`DISPLAY=:0.0`) y usar Xvfb/marcador `JUPITER_*_TEST`.
- **PR #18 (`e02722b`)**: helper público `normalize_search_engine` en
  `crates/jupiter-core/src/config.rs` (+ asserts); 77 tests OK (`--locked`), build release
  sin warnings.
- **Servo S2a — `jupiter-core` + `jupiter://` + sesión** (`0aab5f1`, rama
  `experiments/servo-shell` subida en origin, sin merge): `s2/` (`servo-s2-shell`) depende
  de `jupiter-core`; `ProtocolRegistry`/`ProtocolHandler` sirven `jupiter://newtab` y
  `jupiter://settings` (acento/fondo/buscador persistidos con `config::save`); sesión
  `session.txt` al salir + `--restore-session`. Build limpio normal **24:39** (152,51 MiB,
  0 warnings, target 3,15 GiB); smoke Xvfb **27/27 checks** en mono y `--multiprocess`,
  0 huérfanos; newtab 1 proc/47 hilos/241,02 MiB PSS/227,59 privada (mp 2 procs/244,99/
  215,18), arranque ~0,17 s. Hallazgo: submit GET nativo a `jupiter://` no disparaba el
  handler; se usa `location.href` a endpoint GET. S2 sigue `[ ]` (falta S2b: reutilizar en
  Servo tema, historial, marcadores, Escudos, juegos y paleta desde `jupiter-core`, además de
  `page_state`, chrome persistente y popups). Worktree `/tmp/opencode/wt-servo2` conservado
  con target compilado.
- **No hay subagentes en curso.** Próximo bloque: S2b de Servo y/o siguiente extracción de
  `page_theme` a `jupiter-core` + ciclo de vida de pestaña en `EngineBackend`; validación
  Windows #8–#18 cuando haya Victus (incluye probar `jupiter-core`/workspace con MSVC).

### 2026-12-21

- **Validación Windows/Victus (rama `feat/fase8a-inicio-widgets`, sobre `master` `0fec0e4`)**:
  - `scripts\build.cmd test --release --locked`: 77 tests OK (66 bin + 11 `jupiter-core`);
    release y tests sin warnings (retirado `parse_page_text` sin usar). Corregido error
    de compilación Windows en `TabPermissionHandler` (`get_raw()` `i32` → `as u32`; README #20).
  - Medición en reposo (release, ventana real 1280×860 @125 %, `LOCALAPPDATA` temporal aislado,
    CDP apagado, 15 s tras 20 s): **5 procs / 307 MiB WS / 198 privada / 0,14 % total
    (0,02 núcleo)**; referencia #7 320/217/0,16 % — sin regresión.
  - En vivo: reloj (clic segundos), Pomodoro (modos/pausa/fin forzado/sesiones/campana),
    sonidos (`AudioContext` `running`, 4 sonidos/volumen/detener/parada con `visibilitychange`
    al `Ctrl+T`), acceso GitHub, fondos océano/atardecer/OLED/aurora, Ajustes/Apariencia
    (azul/esmeralda/océano/Mica/reset) y teclado real `Ctrl+,`/`Ctrl+W`.
  - Mica: DWM attr 38 alterna 2↔1, 20=1, 33=2; 34–36/1029 devuelven `0x80070057`; capturas
    on/off con 0 píxeles de diferencia (vistas CEF Views opacas) → opt-in apagado, sin
    promocionar. Capturas `despues-inicio-widgets-windows.png`,
    `despues-inicio-acento-windows.png`, `despues-ajustes-apariencia-windows.png`.
  - (En ese momento seguían pendientes en vivo: DevTools, Memory Saver v3, descargas y
    `EngineBackend`; cerrados en la entrada siguiente.)

- **Carril 0 cerrado en Windows/Victus (rama `feat/validacion-windows-gabriel-windows` sobre
  `master` `1ce3301`, 2026-12-21)**: sin cambios de código; solo documentación y capturas.
  - **DevTools**: F12 / Ctrl+Mayús+I / Ctrl+Mayús+J y cierre desde ventana DevTools; clic
    derecho → `End`+`Enter` abre con `panel=elements`; 5/319 WS → 6/589 abierto → 5/389 tras
    cerrar; `despues-devtools-windows.png`.
  - **Memory Saver v3**: `sleep_never=localhost`, 3 pestañas 7/411/225 → 2 dormidas 5/324/209
    (−87 WS, −16 priv, 0 CPU), `paging.bin` 262 B/2 registros, snapshot+restauración
    (scroll 900, Ada Lovelace, hola mundo, azul, checkbox/radio, sin password/hidden),
    indicador `◌ 2 · ~33 MB`; `despues-memory-saver-v3-windows.png`.
  - **Descargas**: `informe final.txt` + `(1)` (20 B, `MULTIPLE_DOWNLOADS`), `_.._evil.txt`
    (4 B) y `_CON.txt` (9 B) saneados dentro de Downloads temporal, `lento.bin` y `(1)` 320 KB
    con progreso `↓ 6 · 40%`, tooltip y layout 125 %, clic abre `Descargas` (6 registros) y
    `Ctrl+K → Descargas`; capturas `despues-descargas-windows.png` y
    `despues-descargas-pagina-windows.png`.
  - **EngineBackend**: navegación por barra, reload F5, historial Alt+←/→, zoom dpr
    1,25→1,369→1,25, find 1/1+Esc, `execute_script` (snapshot MSv3), popup → `NewTabRequested`;
    sin procesos extra.
  - **Juegos #10 (smoke Windows)**: `jupiter.invalid/palette?action=games` abre la página
    `Juegos` con pestañas 2048/Serpiente y canvas renderizado, sin red ni procesos extra.
  - **PoC WebView2 159 Windows (rama `experiments/webview2-windows`, `c8e0f45`, sin merge)**:
    `jupiter-webview2-poc` 409 KB con `webview2-com 0.39.1` + `windows 0.62.2` + runtime Edge
    159; nueva pestaña 7 procs / 327 MiB WS / 159 priv / 0,02 núcleo vs CEF 5/307/198/0,02;
    `example.com` 7/338/160/0; YouTube 1080p60 AV1 8/979/686/0,21; 4K60 AV1 8/1103/844/0,42
    (1 frame perdido/15 s); arranque 608 ms vs 1663 ms; H.264/AAC y AV1/VP9 HW
    `powerEfficient=true`; bloqueo local por `WebResourceRequested` 403 sin red, cosméticos
    por script de inicio, formulario/`localStorage`, atajos F5/Alt+←/→/F12. **Decisión: no
    promocionar** (falla puerta de RAM/procesos y +75 % CPU en 4K); queda como laboratorio
    Windows / posible modo ligero, sin tocar `master`.
  - **Núcleo compartido: tema, historial y marcadores (PR #22, `bf3dc00`, 2026-12-21)**:
    `crates/jupiter-core/src/{page_theme,history,bookmarks,html}.rs` concentran tokens/acentos/
    fondos, `page_start`/`brand(tag)` parametrizables (marca con escape), historial y marcadores
    con `render_page(..., &Config, etiqueta)` y generador `data:` común. Las fachadas CEF
    `src/page_theme.rs`, `src/history.rs` y `src/bookmarks.rs` inyectan la config activa y
    `BRAND_TAG="Rust · CEF"`; `state::html_data_url` delega en `jupiter_core::html::data_url`.
    Sin cambios de formato ni comportamiento; **82 tests OK** (53 bin + 29 core; antes
    77 = 66+11), release sin warnings. Siguiente núcleo compartido: `shields`; `cargo fmt` no
    está instalado en el toolchain.
  - **Escudos en `jupiter-core` (PR #24, `94e59cf`, 2026-12-21)**: `src/shields.rs` y
    `resources/filters.txt` se mueven a `crates/jupiter-core/src/shields.rs` y
    `crates/jupiter-core/resources/filters.txt`; `src/main.rs` reexporta `crates::shields`
    (`pub use jupiter_core::{config, page_state, shields}`), sin tocar llamadas de
    `browser.rs`/`client.rs`/`engine.rs`/`shields_page.rs`. `adblock`, `base64` y `ureq` pasan
    al core en `Cargo.toml`/`Cargo.lock` (el binario conserva `base64`/`ureq` para favicons);
    motor/allowlist/stats/cosméticos/scriptlets/cookies siguen igual y `Shields` es `Send+Sync`.
    **82 tests OK** (49 bin + 33 core; los 4 de Escudos se mueven al core), release sin
    warnings. `src/shields_page.rs` se queda en el binario por su dependencia de UI/estado.
  - **Juegos en `jupiter-core` (PR #26, `f10a937`, 2026-12-21)**: `src/games.rs` se mueve a
    `crates/jupiter-core/src/games.rs` (`pub mod games;`); `render_page(cfg: &Config,
    brand_tag: &str)` y `page_url(cfg, brand_tag)` usan `page_theme::page_start_config`/`brand`
    y `html::data_url`, sin CEF ni estado global. `src/games.rs` queda como fachada CEF fina
    que inyecta `current_config()` y `BRAND_TAG`; `browser.rs` no cambia. Se conservan
    `TITLE`, HTML/CSS/JS y los 2 tests existentes, y se añade 1 test puro de tema/marca.
    **83 tests OK** (47 bin + 36 core; antes 82 = 49+33), release sin warnings.
  - **Paleta en `jupiter-core` (PR #28, `d6e7e73`, 2026-12-21)**: `src/palette.rs` se mueve a
    `crates/jupiter-core/src/palette.rs` (`pub mod palette;`); `render_page(tabs, bookmarks,
    history, search_name, cfg)` usa `page_theme::page_start_config` y conserva la cabecera
    propia `Paleta · Ctrl+K`; `page_url(tabs, search_engine, cfg)` recolecta marcadores e
    historial reciente deduplicado y usa `engine_name` + `html::data_url`, sin CEF ni estado
    global. `src/palette.rs` queda como fachada CEF fina que copia pestañas y `Config` bajo
    el Mutex, lo suelta y llama al núcleo; `browser.rs`/`client.rs` no cambian. Se conservan
    `TITLE`, `ACTION_PREFIX`, `Action`, `TabItem`, `parse_action`, HTML/CSS/JS y los 3 tests
    existentes, más 1 test puro de tema/cabecera. **84 tests OK** (44 bin + 40 core; antes 83
    = 47+36), release sin warnings.
  - **DevTools e inspección en `EngineBackend` (PR #30 mergeado, `c9032bf`, `38a0a0a`, 2026-12-21)**:
    `src/engine.rs` añade al trait neutral `show_dev_tools(tab_id, Option<(i32, i32)>)` y
    `toggle_dev_tools(tab_id)`; `CefBackend` resuelve `browser_for(tab_id)` (Mutex suelto antes
    de CEF) y factoriza `open_dev_tools` con `BrowserSettings`/`DevToolsClient`/`Point`;
    `toggle_dev_tools` cierra con `close_dev_tools()` si `has_dev_tools() != 0` y si no abre.
    `src/browser.rs`: `tab_id_for_browser(&Browser)` consulta `st.browser_to_tab` bajo Mutex y
    lo suelta; `toggle_devtools`/`open_devtools` usan `active_tab_id()` y delegan en el backend;
    se retiran `show_dev_tools_for` y `active_browser` (se conserva `INSPECT_ELEMENT_MENU_ID`).
    `src/client.rs`: `TabContextMenuHandler::on_context_menu_command` resuelve el `tab_id` y
    llama `show_dev_tools(tab_id, Some((x, y)))`; si no hay pestaña asociada no hace nada.
    `FakeBackend`/`Call` ampliados con `ShowDevTools(u32, Option<(i32,i32)>)` y
    `ToggleDevTools(u32)`; test de despacho existente ampliado con `Some((12, 34))`, `None` y
    toggle. **84 tests OK** (44 bin + 40 core; antes 84 = 44+40, sin tests nuevos), release sin
    warnings, `git diff --check` limpio; sin smoke en vivo (refactor sin cambio de
    comportamiento). Pendientes del carril: ciclo de vida de vista/pestaña,
    inyección/descargas/permisos, ventana/sesión y backends WebView2/Servo. Mergeado en PR #30.
  - **Memoria en `jupiter-core` (PR #32 mergeado, `0e3d54f`, `c0490bf`, 2026-12-21)**: `src/memory.rs` se
    mueve a `crates/jupiter-core/src/memory.rs` (`pub mod memory;`, entre `html` y
    `page_state`); `src/main.rs` quita `mod memory;` y reexporta `memory` desde `jupiter_core`
    (`config, memory, page_state, shields`), así los call sites `crate::memory::*` de
    `browser.rs`/`native_ui.rs` compilan sin cambios. Sin CEF/UI ni dependencias nuevas; se
    conservan intactos FFI Windows (`GlobalMemoryStatusEx`), lectura `/proc` en Linux, lógica
    y los 3 tests existentes. **84 tests OK** (41 bin + 43 core; antes 84 = 44 bin + 40 core),
    release sin warnings, `git diff --check` limpio; sin cambio de rendimiento. Mergeado en
    PR #32.
  - **Descargas en `jupiter-core` (PR #34 mergeado, `c53c3f4`, `a71a01e`, 2026-12-21)**: `src/downloads.rs` se
    mueve a `crates/jupiter-core/src/downloads.rs` (`pub mod downloads;`, entre `config` y
    `games`), sin CEF ni estado global de CEF; `render_page(records, dir, cfg, brand_tag)` usa
    `page_theme::page_start_config`/`brand` y `page_url(cfg, brand_tag)` usa `html::data_url`.
    `src/downloads.rs` queda como fachada CEF fina que reexporta `begin_download`,
    `update_download`, `summary`, `indicator_text` y `tooltip_text`, e inyecta
    `page_theme::current_config()` + `BRAND_TAG`; `browser.rs`/`client.rs`/`native_ui.rs` no
    cambian. Se conservan `DownloadState`/`DownloadRecord`, textos, lógica y los 3 tests
    existentes, más 1 test puro de tema/marca; se retira `page_theme::page_start` de la fachada
    CEF por quedar sin uso (sin warnings). **85 tests OK** (38 bin + 47 core; antes 84 = 41 bin +
    43 core), release sin warnings, `git diff --check` limpio; sin smoke en vivo (refactor sin
    cambio de comportamiento). Pendientes reales: reutilizar el núcleo en Servo S2b,
    `EngineBackend` (ciclo de vida/inyección/permisos/ventana) y producto.
  - **Nueva pestaña en `jupiter-core` (PR #36 mergeado, `c1f5ad0`, `4b2b040`, 2026-12-21)**: `src/newtab.rs` se
    mueve a `crates/jupiter-core/src/newtab.rs` (`pub mod newtab;`, entre `memory` y
    `page_state`), sin CEF ni estado global; `render_page(cfg, brand_tag)` usa
    `page_theme::page_start_config`/`search_icon`/`BACKGROUNDS` y solo parametriza la etiqueta
    del `<span class="pill">` (`escape_attr(brand_tag)`), manteniendo el HTML/CSS/JS byte a byte
    igual con `"RUST · CEF VIEWS"`; `page_url(cfg, brand_tag)` usa `html::data_url` y
    `apply_action_to` queda puro. `src/newtab.rs` es fachada CEF fina que reexporta
    `ACTION_PREFIX`/`TITLE`/`apply_action_to`, conserva `PAGE_BRAND_TAG = "RUST · CEF VIEWS"`,
    `render_page(&Config)`, `page_url()` y `handle_action(url)` con `state::STATE`/`config::save`;
    `client.rs`/`state.rs`/`browser.rs` no cambian. Se retira `search_icon` sin uso de
    `src/page_theme.rs`. 4 tests puros movidos + 1 de marca parametrizable/escapada:
    **86 tests OK** (34 bin + 52 core; antes 85 = 38 bin + 47 core), release sin warnings,
    `git diff --check` limpio; sin smoke en vivo (refactor sin cambio de comportamiento).
    Pendientes reales sin cambios: reutilizar el núcleo en Servo S2b, `EngineBackend`
    (ciclo de vida/inyección/permisos/ventana) y producto.
  - **Ajustes en `jupiter-core` (PR #38 mergeado, `126b993`, `d67c2e5`, 2026-12-21)**: `src/settings.rs` se
    mueve a `crates/jupiter-core/src/settings.rs` (`pub mod settings;`, entre `page_theme` y
    `shields`), sin CEF ni estado global; `render_page(cfg, brand_tag)` usa
    `page_theme::page_start_config("Ajustes", PAGE_STYLE, cfg)` y `page_theme::brand(brand_tag)`
    (HTML/CSS/JS byte a byte igual con `"Rust · CEF"`), `page_url(cfg, brand_tag)` usa
    `html::data_url` y `apply_query_to` queda puro e intacto. `src/settings.rs` es fachada CEF
    fina con `page_url()` (`page_theme::current_config()` + `BRAND_TAG`) y
    `handle_action(url)` sobre `state::STATE`, `shields`, `config::save` y `native_ui`;
    `client.rs`/`browser.rs`/`state.rs` no cambian. Se retiran `ACCENTS`/`BACKGROUNDS` sin uso
    de `src/page_theme.rs`. 4 tests puros movidos + 1 de marca parametrizable: **87 tests OK**
    (30 bin + 57 core), release sin warnings,
    `git diff --check` limpio; sin smoke en vivo (refactor sin cambio de comportamiento).
    Pendientes reales sin cambios: reutilizar el núcleo en Servo S2b, `EngineBackend`
    (ciclo de vida/inyección/permisos/ventana) y producto.
  - **Autocompletado en `jupiter-core` (PR #40 mergeado, `2e191ea`, `13e4907`, 2026-12-21)**: `src/autocomplete.rs`
    se mueve a `crates/jupiter-core/src/autocomplete.rs` (`pub mod autocomplete;`, antes de
    `bookmarks`), sin CEF/UI/estado ni dependencias nuevas; los `use crate::bookmarks::Bookmark` y
    `crate::history::HistoryEntry` resuelven dentro del core. `src/main.rs` quita `mod autocomplete;`
    y reexporta `pub use jupiter_core::{autocomplete, config, memory, page_state, shields}`;
    `native_ui.rs`/`state.rs` siguen usando `crate::autocomplete::...` sin cambios. Se retiran los
    reexports `Bookmark`/`HistoryEntry` sin uso de `src/bookmarks.rs`/`src/history.rs`.
    `Suggestion`/`MAX_SUGGESTIONS`/`suggestions`/helpers y 5 tests quedan intactos: **87 tests OK**
    (25 bin + 62 core; antes 87 = 30 bin + 57 core), release sin warnings, `git diff --check` limpio;
    sin cambio de rendimiento. Pendientes reales sin cambios: reutilizar `autocomplete` y el resto
    del núcleo en Servo S2b, `EngineBackend` (ciclo de vida/inyección/permisos/ventana) y producto.
  - **Página de Escudos en `jupiter-core` (PR #42 mergeado, `1437dc0`, `a22eb35`, rama
    `feat/core-shields-page-gabriel-windows`, 2026-12-21)**: `src/shields_page.rs` se mueve a
    `crates/jupiter-core/src/shields_page.rs` (`pub mod shields_page;`, después de `shields`), sin
    CEF ni estado; `parse_action`, `render_page`, `page_url` y `apply_action_to` puros con marca
    parametrizable (`page_theme::brand(brand_tag)`; HTML/CSS/JS igual con `"Rust · CEF"`).
    `src/shields_page.rs` queda como fachada CEF fina: `page_url(site)` copia config/Shields bajo
    `state()`, suelta el Mutex antes de renderizar y usa `BRAND_TAG` + `html::data_url`;
    `handle_action(url)` usa `parse_action`, actualiza `STATE`/`shields` bajo lock, guarda
    `config.txt`, resetea stats y llama a `native_ui::refresh_all()` tras soltar el lock. Se
    retiran `page_start_config`/`brand` sin uso de `src/page_theme.rs` y `html_data_url` sin uso
    de `src/state.rs`; `browser.rs`/`client.rs`/`native_ui.rs` no cambian. Se mueven los 3 tests
    de Escudos y se añade 1 puro de marca/`parse_action`: **88 tests OK** (22 bin + 66 core; antes
    87 = 25 bin + 62 core), release sin warnings, `git diff --check` limpio; sin cambio de
    rendimiento. Pendientes reales: reutilizar `shields_page` y el resto del núcleo en Servo S2b,
    `EngineBackend` (ciclo de vida/inyección/permisos/ventana) y producto.
  - **Favicons en `jupiter-core` (PR #44 mergeado, `549ddee`, rama
    `feat/core-favicon-gabriel-windows`, 2026-12-21)**: `src/favicon.rs` se mueve a
    `crates/jupiter-core/src/favicon.rs` (`pub mod favicon;`, entre `downloads` y `games`) y
    `src/main.rs` reexporta `pub use jupiter_core::{autocomplete, config, favicon, memory,
    page_state, shields}`; `browser.rs`/`native_ui.rs`/`state.rs` siguen usando
    `crate::favicon::...` sin cambios. `image = { version = "0.25", default-features = false,
    features = ["ico", "png", "jpeg", "gif", "webp"] }` pasa a
    `crates/jupiter-core/Cargo.toml`; el binario queda solo con `cef` + `jupiter-core`
    (retirados `image`/`base64`/`ureq`, ya sin uso fuera del core); `Cargo.lock` actualizado.
    Quedan intactos `FaviconData`, `MAX_BYTES`/`MAX_CANDIDATES`/`FETCH_TIMEOUT`, `origin_of`,
    `candidates`, `data_url_bytes`, `fetch_bytes`, `decode_icon`, `premultiply`, `fetch`, caché,
    `User-Agent`, límites y los 4 tests; solo cambia el comentario de cabecera (listo para la UI:
    `CefImage`, WebView2, Servo). **88 tests OK** (18 bin + 70 core; antes 22 bin + 66 core),
    release sin warnings, `git diff --check` limpio; sin cambio de rendimiento. Pendientes reales:
    reutilizar todo el núcleo (incluido `favicon`) en Servo S2b, `EngineBackend` (ciclo de
    vida/inyección/permisos/ventana) y producto; en el binario quedan utilidades CEF
    (`browser.rs`, `client.rs`, `native_ui.rs`, `engine.rs`, `state.rs`, etc.) y ya no quedan
    módulos puros extraíbles evidentes.
  - **Inyección de Escudos y snapshot en `EngineBackend` (PR #46 mergeado, `2cb67c2`, `8d76fd8`, rama
    `feat/engine-load-hooks-gabriel-windows`, 2026-12-21)**: `EngineBackend` suma
    `inject_shields(tab_id)` y `restore_snapshot(tab_id)`; `CefBackend` lee la URL del frame
    principal y clona `shields` de `state()` soltando el Mutex antes de tocar CEF, y ejecuta
    `page_injection` con origen `jupiter://shields/page.js`; `restore_snapshot` consume
    `take_restore_snapshot(tab_id)`, genera `restore_script(&snapshot)` y lo ejecuta vía
    `execute_script` con origen `jupiter://memory/restore.js` (`false` sin snapshot).
    `client.rs`: retirado `inject_shields_page`; `TabLoadHandler` solo con `tab_id` (sin
    `Arc<Shields>`; `TabClient` conserva `shields` para `TabRequestHandler`/`AdblockHandler`),
    `on_load_start`/`on_load_end` filtran frame principal y delegan en el backend (en
    `on_load_end`, snapshot antes que Escudos; sin subframes). `FakeBackend`/`Call` con
    `InjectShields(u32)`/`RestoreSnapshot(u32)` y test de despacho ampliado. **88 tests OK**
    (18 bin + 70 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio;
    sin smoke en vivo (refactor sin cambio de comportamiento). Quedan en el carril:
    ciclo de vida de vista/pestaña, descargas/permisos, ventana/sesión y backends
    WebView2/Servo.
  - **Descargas y permisos en `EngineBackend` (PR #48 mergeado, `6c9c3d0`, `4abd391`, rama
    `feat/engine-downloads-gabriel-windows`, 2026-12-21)**: el trait neutral suma
    `begin_download(tab_id, id, url, suggested) -> Option<String>`,
    `update_download(tab_id, id, url, suggested, received, total, percent, complete, canceled,
    interrupted)` y `allow_permission(tab_id, kind) -> bool`. `CefBackend::begin_download` delega
    en `crate::downloads::begin_download` (ruta `PathBuf` → `String`); `update_download` delega
    en `crate::downloads::update_download`; `allow_permission` acepta solo
    `"multiple_downloads"`. `client.rs`: `TabClient` pasa `self.tab_id` a
    `TabDownloadHandler`/`TabPermissionHandler`; `TabDownloadHandler` usa el backend en
    `on_before_download`/`on_download_updated` conservando `can_download=1`, `cont(ruta, 0)` e
    `refresh_downloads_indicator()`; `TabPermissionHandler` consulta `allow_permission(tab_id,
    "multiple_downloads")` y conserva `get_raw() as u32`; permisos no múltiples devuelven `0`.
    `FakeBackend`/`Call` con `BeginDownload`/`UpdateDownload`/`AllowPermission` y test de
    despacho ampliado (incluye `"multiple_downloads"` y `"geolocation"`). **88 tests OK** (18 bin
    + 70 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio; sin smoke
    en vivo (refactor sin cambio de comportamiento). Quedan en el carril: ciclo de vida de
    vista/pestaña, ventana/sesión y backends WebView2/Servo.
  - **YouTube y atajos puros en `jupiter-core` (PR #50 mergeado, `15b951c`, `6d66cc7`, rama
    `feat/core-shortcuts-youtube-gabriel-windows`, 2026-12-21)**: `src/youtube.rs` se mueve a
    `crates/jupiter-core/src/youtube.rs` (`pub mod youtube;`, tras `shields_page`) con
    `YT_ADBLOCK_SCRIPT` y su comentario idénticos byte a byte; `src/main.rs` quita `mod youtube;`
    y reexporta `youtube` (`pub use jupiter_core::{autocomplete, config, favicon, memory,
    page_state, shields, youtube};`), así que `src/app.rs` sigue usando
    `crate::youtube::YT_ADBLOCK_SCRIPT` sin cambios. La parte pura de `shortcuts` pasa a
    `crates/jupiter-core/src/shortcuts.rs` (`pub mod shortcuts;`, entre `shields_page` y
    `youtube`): constantes privadas de modificadores/teclas virtuales, `Command` (mismos
    variantes) y `command_for` idénticos, con los 10 tests puros de `command_for`. `src/shortcuts.rs`
    queda como fachada CEF: `pub use jupiter_core::shortcuts::{Command, command_for};`,
    `handle` (filtra KEYUP/CHAR y `FLAG_IS_REPEAT`) y `run` con el mismo despacho a
    `browser`/`native_ui`, conservando solo el test de `handle`. Sin dependencias nuevas ni CEF
    en el core. **88 tests OK** (18 bin + 70 core; sin cambio de conteo: 10 tests de atajos pasan
    de la fachada al core), release sin warnings, `git diff --check` limpio; sin cambio de
    rendimiento. Pendientes reales: reutilizar todo el núcleo (ahora también `youtube` y la
    lógica pura de `shortcuts`) en Servo S2b, completar `EngineBackend` (ciclo de vida de
    vista/pestaña y ventana/sesión; inyección/snapshot/descargas/permisos/DevTools ya hechos) y
    producto.
  - **Barra nativa más ostentosa (PR #52, `feat/chrome-ostentoso-gabriel-windows`, código
    `9bfae4c`, 2026-12-21)**: rediseño visual de `native_ui.rs`/`icons.rs`/`win_chrome.rs`/`state.rs`/
    `browser.rs`: orbe de Jupiter 26×26 con gradiente, pestaña activa tipo pill tintada con el
    acento, barras 44/56 px, botones en chips oscuros, address bar más ancho, chips de
    Escudos/Memory/Descargas con azul profundo, sugerencias tintadas y DWM alineado; 2 tests
    nuevos (`orb_pixels`, `mix_color`). **90 tests OK** (10 bin + 80 core), build release sin
    warnings, `git diff --check` limpio; smoke visual en Windows/Victus (5 procesos, perfil
    temporal) con captura `docs/capturas/despues-barra-ostentosa-windows.png`. Sin cambio de
    rendimiento medido.
  - **Ciclo de vida de vista/pestaña en `EngineBackend` (PR #53, rama
    `feat/engine-lifecycle-gabriel-windows`, código `45b622c`, 2026-12-21)**: el trait neutral
    suma `attach_view(tab_id, url) -> bool`, `show_view(tab_id) -> bool`,
    `detach_view(tab_id) -> bool` y `close_all_views() -> usize`. `CefBackend` encapsula
    `browser_view_create` con `TabClient`/`TabBrowserViewDelegate` y lo adjunta oculto a
    ventana/layout; mostrar la vista activa y ocultar el resto; quitar la vista de la ventana,
    ocultarla y cerrar su navegador al dormir/cerrar; cerrar todos los navegadores y devolver
    `browser_count`. `browser.rs` delega en el backend (`open_tab`, `wake_tab`, `activate_tab`,
    `finish_sleep`, `close_tab`, `close_all_browsers`) y conserva el estado de pestañas,
    historial, Memory Saver y la decisión de salir. `close_tab` suelta la vista antes de quitar
    la pestaña del estado; `activate_tab` ya no toca `set_visible`. `FakeBackend`/`Call` con
    `AttachView`/`ShowView`/`DetachView`/`CloseAllViews` y test de despacho ampliado. **90 tests
    OK** (10 bin + 80 core; sin cambio de conteo), release sin warnings, `git diff --check`
    limpio; smoke en vivo Windows/Victus con ventana real (perfil temporal, 5 procesos):
    arranque + `Ctrl+T`/`Ctrl+W` sin crashes.
  - **Ventana/sesión en `EngineBackend` (PR #54, rama `feat/engine-window-gabriel-windows`,
    código `03b434d`, 2026-12-21)**: el trait neutral suma `create_main_window() -> bool`
    (crea la ventana principal con `MainWindowDelegate`, que construye la UI nativa y restaura
    la sesión o abre la primera pestaña), `set_window_title(title) -> bool` (resuelve el
    `Window` bajo el Mutex y lo suelta antes de tocar CEF) y `quit()` (salir del bucle de
    mensajes). `CefBackend` los implementa; `browser.rs` delega en `init`, `activate_tab`,
    `finish_sleep`, `update_tab_title` y `close_all_browsers`; `client.rs::on_window_destroyed`
    llama `quit()`. `FakeBackend`/`Call` con `CreateMainWindow`/`SetWindowTitle`/`Quit`.
    La sesión (`save_session`/`restore_session`/`session_snapshot`) sigue como lógica del núcleo
    sobre `config`/estado y usa el ciclo de vida de vistas del backend. **90 tests OK** (10 bin
    + 80 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio; smoke en
    vivo Windows/Victus con ventana real (perfil temporal): arranque, `Ctrl+T` y `Alt+F4` con
    0 procesos restantes.
  - **Cargas internas por el backend (PR #55, rama `feat/engine-frame-nav-gabriel-windows`,
    código `b931ecc`, 2026-12-21)**: `client.rs::on_before_browse` resuelve el `tab_id` una vez
    con `tab_id_for_browser` y mantiene `dispatch_palette_action(tab_id, action)`; las acciones
    de nueva pestaña, Ajustes y Escudos calculan la URL siguiente y llaman a
    `engine::backend().navigate(id, &next)` en lugar de `frame.load_url` directo. **90 tests OK**
    (10 bin + 80 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio;
    smoke en vivo Windows/Victus: URL interna `https://jupiter.invalid/shields?site=example.com`
    desde la barra carga `Escudos - Jupiter Rust` y `Alt+F4` deja 0 procesos restantes.
  - **Rendimiento de nueva pestaña/`data:` (PR #56, rama `perf/newtab-url-cache-gabriel-windows`,
    código `b08c29c`, 2026-12-21)**: `AppState` suma `newtab_url: Option<(String, String)>` con
    clave pura `newtab_cache_key` (`search_engine|page_theme|accent`); `state::new_tab_url()` la
    reutiliza mientras no cambie la config (se recalcula sola) y `html::data_url` percent-codifica
    con tabla hexadecimal y reserva 3× sin `format!` por byte. `client.rs` usa `new_tab_url()` al
    cerrar acciones de inicio; se sustituye `newtab::page_url` (sin uso) por `page_url_for(&Config)`.
    Microbench: HTML de inicio 30 348 B, render 0,013 ms, `data_url` 0,907 → 0,061 ms (~15×).
    Arranque Windows/Victus con `LOCALAPPDATA` temporal nuevo (3 reps): mediana 1408 → 635 ms
    (condicionado por caché de disco/OS; no es una mejora pura atribuible al código); reposo
    10 s: 5 procs / 312 MiB WS / 203 priv / 0,22 % total (0,03 núcleo) vs base 5/316/201/0,33 %.
    **91 tests OK** (11 bin + 80 core; +1 puro de clave), release sin warnings, `git diff --check`
    limpio.
  - **Clima opcional en el inicio (PR #57, rama `feat/clima-opcional-inicio-gabriel-windows`,
    código `dd3731f`, 2026-12-21)**: `Config` suma `weather_enabled: bool` (false por defecto)
    y `weather_place: String` con `clean_place` puro (sin controles, espacios colapsados, máx.
    64), parse/format y test; Ajustes añade tarjeta **Clima** con toggle y formulario GET de
    ciudad (escapada); `newtab.rs` añade widget `Clima` (temperatura, estado WMO, máx/mín,
    ciudad) solo si `weather_enabled` y un `WEATHER_SCRIPT` separado que consulta geocoding y
    forecast de Open-Meteo con `fetch` (estados de carga/error/sin conexión/sin ciudad);
    desactivado no incluye widget ni URLs de red. La clave de caché de `new_tab_url` incluye
    ambos campos. Tests nuevos en config/settings/newtab/clave. **94 tests OK** (11 bin + 83
    core; +3), release sin warnings, `git diff --check` limpio; smoke real Windows/Victus con
    perfil temporal: activar clima + Madrid en Ajustes → nueva pestaña muestra **7° ·
    Parcialmente nublado · máx 8° · mín 5° · Madrid · España**; captura
    `docs/capturas/despues-clima-inicio-windows.png`.
  - **Icono, manifest SegmentHeap y modo GUI Windows (PR #58, rama
    `feat/build-windows-icono-segmentheap-gabriel-windows`, código `3776a31`, 2026-12-21)**:
    `build.rs` con `winresource 0.1.34` (target-specific build-dependency) incrusta
    `assets/icon.ico`, `ProductName`/`FileDescription` = `Jupiter Rust` y manifest con
    `SegmentHeap` (también para los procesos hijo de CEF); `src/main.rs` añade
    `windows_subsystem = "windows"` en release. Icono 3D propio: `assets/icon.sculta`
    renderizado con Sculta (WASM) a `assets/icon-source.png` (`scripts/render-icon-sculta.mjs`)
    y empaquetado a `.ico` 16–256 + `icon.png` con `scripts/make-icon.ps1`. Verificado PE
    subsystem=2 (GUI), `ProductName`/`FileDescription` e icono extraído del exe. Medición
    Windows/Victus (nueva pestaña + 3 webs de fondo, 2 reps): WS 698/714 → **682/679 MiB** y
    privada 429/460 → **415/416 MiB** (8 procesos igual, CPU similar; salvedad de contenido web
    variable). **94 tests OK** (sin cambio de conteo), release sin warnings, `git diff --check`
    limpio. Análisis de ytm-rs/Sculta (GPL-3.0, solo ideas) en `docs/REFERENCIA-YTM-RS.md`.
  - **Logo visible en ventana y barra (PR #59, rama `feat/logo-visible-gabriel-windows`, código
    `2791349`, 2026-12-21)**: `scripts/make-icon.ps1` escribe además `assets/icon-32.rgba` y
    `assets/icon-64.rgba`; `icons.rs` los incrusta y añade `premultiply_rgba` puro (reemplaza
    el orbe 2D procedural); `native_ui.rs` pinta el logo 3D en el botón de nueva pestaña y lo
    aplica a la ventana con `Window::set_window_icon` (32/64 px); `win_chrome.rs` añade
    `WM_SETICON` con `ExtractIconExW` del propio exe para titlebar/alt-tab/taskbar (CEF Views
    ponía el icono azul genérico). **94 tests OK** (sin cambio de conteo), release sin
    warnings, `git diff --check` limpio; captura real Windows/Victus mostrando el logo en
    titlebar, barra de pestañas y taskbar.
  - **Perfil aislado y modo portable (PR #60, rama `feat/perfil-portable-gabriel-windows`,
    código `4de0b9c`, 2026-12-21)**: `config::data_dir()` se cachea en `OnceLock` y usa
    `<exe>/data` si hay `portable.txt` junto al ejecutable (`resolve_data_dir` puro con test:
    portable, Windows LOCALAPPDATA, XDG, HOME y temp); `main.rs` fija
    `Settings.cache_path = <datos>/cef/cache`, `root_cache_path = <datos>/cef` y
    `persist_session_cookies = 1`, separando cookies/caché/storage del `CEF\User Data` global.
    **95 tests OK** (11 bin + 84 core; +1), release sin warnings, `git diff --check` limpio;
    smoke real Windows/Victus: perfil normal en `JupiterRust\cef` temporal con
    `--user-data-dir` verificado; copia portable con `data\config.txt` y `data\cef` y nada en
    `LOCALAPPDATA`; cierre con 0 procesos. Dos instancias simultáneas con el mismo perfil no
    están soportadas aún (pendiente instancia única/deep links).
  - **Instancia única y URLs por línea de comandos (PR #61, rama
    `feat/instancia-unica-urls-gabriel-windows`, código `b0565a9`, 2026-12-21)**:
    `src/single_instance.rs` deriva un named pipe por perfil (`fnv1a` de `config::data_dir()`,
    portable e instalado conviven); `main` recoge URLs de `argv` (sin flags), si hay instancia
    viva le envía las líneas + `__SHOW__` y sale antes de inicializar CEF; la instancia viva
    escucha en un hilo con `CreateNamedPipeW`/`ConnectNamedPipe`/`ReadFile` (trata
    `ERROR_PIPE_CONNECTED`), encola en `PENDING` y postea `FlushPending` al hilo UI;
    `flush_pending` (también en `on_window_created`) abre las URLs con
    `normalize_input`/`open_tab` y llama a `focus_window()` (`show`+`activate`). En no-Windows
    el forwarding es no-op y las URLs de `argv` se abren igual. Test de helpers. **96 tests
    OK** (12 bin + 84 core; +1), release sin warnings, `git diff --check` limpio; smoke real
    Windows/Victus con copia portable: 1.ª instancia 6 procs/1 ventana; 2.ª con URL sale y la
    1.ª abre `Escudos - Jupiter Rust`; 3.ª sin args sale y trae la ventana al frente; cierre 0
    procesos.
  - **Ventana redimensionable, maximizable y minimizable (PR #62, rama
    `fix/ventana-redimensionable-gabriel-windows`, código `0af8d90`, 2026-12-21)**:
    `MainWindowDelegate` implementa `can_resize`, `can_maximize` y `can_minimize` devolviendo
    1; cef-rs dejaba esos callbacks en `Default::default()` (0) y la ventana nacía solo con
    `WS_CAPTION|WS_SYSMENU` (sin `WS_THICKFRAME`/`WS_MINIMIZEBOX`/`WS_MAXIMIZEBOX`).
    Verificado en vivo: estilo `0x16CF0000`, minimizar/maximizar/restaurar con `ShowWindow` OK
    y botones — □ ✕ visibles en la barra de título; captura
    `docs/capturas/despues-ventana-botones-windows.png`. Fallo cef-rs #21 añadido al README.
    **96 tests OK** (sin cambio de conteo), release sin warnings, `git diff --check` limpio.
  - **Tema personalizado `theme.conf` (PR #63, rama `feat/theme-conf-gabriel-windows`, código
    `7465a42`, 2026-12-21)**: `page_theme` añade `ThemeOverride`, `parse_theme_override`
    (`accent`, `accent_2`, `accent_text`, `bg` en `#RRGGBB`; ignora inválidos), `theme_css_for`
    y `ui_accent`, derivando `accent_2` (35 % blanco) y `accent_text` (65 % blanco) si solo se
    define `accent`; `config::load` lee `theme.conf` de la carpeta de datos (no se escribe en
    `config.txt`); `page_start_config` usa el tema efectivo; `native_ui` usa `ui_accent` en
    pestaña activa, sugerencias, marcador y Escudos; Ajustes muestra nota de tema personalizado.
    Tests nuevos de parseo/aplicación y nota. **98 tests OK** (12 bin + 86 core; +2), release
    sin warnings, `git diff --check` limpio; smoke visual Windows/Victus con
    `accent=#ff7a1a`, `bg=#140d0a`: barra e inicio con acento naranja cálido y fondo cálido.
  - **Click en pestaña/× y título de ventana (PR #64, rama
    `fix/click-pestana-cierra-navegador-gabriel-windows`, código `08809cb`, 2026-12-21)**:
    `ActionButton::on_button_pressed` encola `DeferredAction` con
    `post_task(ThreadId::UI, ...)` en vez de llamar a `on_action` dentro del callback: activar o
    cerrar pestaña reconstruye/elimina los botones de la barra (incluido el pulsado) y destruir
    un `LabelButton` de CEF Views en su evento de clic tumbaba el proceso (fallo CEF Views #22
    en README). El título de la ventana pasa a ser fijo `Jupiter Rust` (se elimina
    `window_title_for`; `on_window_created` lo fija; `update_tab_title` ya no toca la ventana),
    evitando repetir el título de la pestaña arriba y en la pestaña. **98 tests OK** (sin cambio
    de conteo), release sin warnings, `git diff --check` limpio; smoke con pulsos directos al
    HWND (sin tocar ratón/teclado del escritorio): título `Jupiter Rust` estable y el proceso
    sobrevive a clics en títulos y × de pestañas; en el build previo el mismo pulso tumbaba el
    proceso (crashpad).
  - **Barra de título sin texto (PR #65, rama `fix/barra-titulo-sin-texto-gabriel-windows`,
    2026-12-21)**: `client.rs::on_window_created` llama `set_window_title("")`; la barra de
    título de Windows queda solo con el logo y — □ ✕ (sin «Jupiter Rust» ni el título de la
    pestaña; taskbar/alt-tab conservan icono y `ProductName` del exe). **98 tests OK** (sin
    cambio de conteo), release sin warnings, `git diff --check` limpio; verificado
    `GetWindowText` vacío y captura `docs/capturas/despues-barra-sin-titulo-windows.png`.
  - **Cobertura funcional y palancas de optimización (docs, 2026-12-21)**:
    `docs/MAPA.md` actualiza la cobertura funcional, concreta pendientes (updater/instalador,
    Doom, socket Unix, decisión H.264/AAC, presets/i18n/CI) y añade la tabla de palancas para
    lo que no está en Rust (Chromium/CEF, CEF Views, códecs, extensiones, Gecko, contenido
    web, drivers): qué controla el shell, qué está aplicado y próximos pasos medibles. Docs
    only.
  - **Reabrir pestaña cerrada Ctrl+Mayús+T (PR #67, rama
    `feat/reabrir-pestana-cerrada-gabriel-windows`, código `aeaa61f`, 2026-12-21)**:
    `Command::ReopenClosedTab` en `shortcuts.rs` (+test); `AppState::closed_tabs` y
    `ClosedTab { url, keep_awake }` con `MAX_CLOSED_TABS = 16` y `push_closed_tab` puro
    (ignora vacías/`about:blank`, conserva las 16 últimas; +test); `close_tab` apila la
    pestaña web cerrada y `browser::reopen_closed_tab()` reabre la última activa restaurando
    `keep_awake`; `src/shortcuts.rs` despacha la orden. **100 tests OK** (13 bin + 87 core;
    +2), release sin warnings, `git diff --check` limpio; smoke de arranque con el binario
    final.
  - **Empaquetado portable e instalador Windows (PR #68, rama
    `feat/empaquetado-portable-instalador-gabriel-windows`, 2026-12-21)**:
    `scripts/package-windows.ps1` copia el runtime CEF (lista blanca de DLL/paks/datos +
    `locales/` + `CREDITS.html`) con README e `icon.ico` a `dist\payload` y
    `dist\JupiterRust-<versión>-portable` (con `portable.txt`) y comprime
    `dist\JupiterRust-<versión>-portable.zip` (188,2 MB comprimido / 428,5 MB descomprimido);
    `-Installer` busca `ISCC.exe` y compila `installer/jupiter-rs.iss` (Inno Setup 6 por
    usuario, LZMA2, accesos directos, desinstalador). `/dist` en `.gitignore`.
    **100 tests OK** (sin cambio de conteo), release sin warnings, `git diff --check` limpio;
    portable validado extrayendo el zip en carpeta temporal (arranca, crea `data\config.txt` y
    `data\cef` junto al exe, nada en `LOCALAPPDATA`, cierre 0 procesos); en esta PC no está
    ISCC (aviso y solo portable; `.iss` listo).
  - **Página de Actualizaciones (PR #69, rama `feat/actualizaciones-github-gabriel-windows`,
    2026-12-21)**: `crates/jupiter-core/src/update.rs` (`TITLE`, `OPEN_URL`, `RELEASES_API`,
    `RELEASES_PAGE`, `render_page(current_version, &Config, brand_tag)`, `page_url`; HTML/JS
    que consulta la API de GitHub Releases al abrirse o al pulsar el botón, compara semver
    (pre-releases incluidas), muestra notas/tamaño/SHA-256 y enlaza el instalador o portable
    con URLs https de GitHub; estados al día / 404 sin releases / error de red / etiqueta
    inválida) + 3 tests; fachada `src/update.rs` (`handle_action`, `page_url` con la versión
    del binario), intercepción `https://jupiter.invalid/update` en `client.rs`, enlace en el
    pie de Ajustes (+test), `Action::Updates` en la paleta con icono/comando (+tests) y
    despacho en `browser.rs`; manifest Windows con `PerMonitorV2`. **103 tests OK** (13 bin +
    90 core; +3), release sin warnings, `git diff --check` limpio; smoke CDP con el binario
    final (fetch real 404 → «Todavía no hay releases publicadas»; mock v0.2.0 → descarga de
    `JupiterRust-setup-0.2.0.exe (187,9 MB)` + SHA-256) y captura
    `docs/capturas/despues-actualizaciones-windows.png`.
  - **Cobertura «usuario promedio» (docs, 2026-12-21)**: nueva sección `docs/MAPA.md` §2.3 con
    ponderación honesta por bloques (definición de usuario promedio que viene de Chrome/Edge):
    **~65 % (rango 62–68 %)**, con los huecos concentrados en multimedia (H.264/AAC, DRM/Widevine,
    PDF), migración de datos/contraseñas/perfiles y distribución/actualización (instalador, release,
    updater aplicador, firma); tabla de pasos A–E hasta ~90 % y prioridad A (distribución) →
    B (importar datos + contraseñas + perfiles) → C/D (códecs/DRM) → E (pulido).
  - **Importar marcadores HTML (PR #71, rama `feat/importar-marcadores-html-gabriel-windows`,
    2026-12-21)**: `jupiter-core/src/bookmarks.rs` (parser Netscape/Chromium con entidades,
    fusión sin duplicados y tope, `import_file` máximo 8 MB, botón y aviso en la página) +
    fachada `src/bookmarks.rs` con diálogo nativo CEF (`run_file_dialog`); **107 tests OK**
    (13 bin + 94 core; +4), release sin warnings, `git diff --check` limpio; smoke CDP del
    botón y del diálogo (abre con título correcto y cierra sin tumbar la app); captura
    `despues-marcadores-importar-windows.png`. Siguiente dentro del bloque B: contraseñas
    locales cifradas + importar CSV y perfiles con UI.
  - **Bóveda local de contraseñas cifrada + importar CSV (PR #72, rama
    `feat/gestor-contrasenas-local-gabriel-windows`, 2026-12-21)**: `jupiter-core/src/passwords.rs`
    (PBKDF2-HMAC-SHA256 210 000 + AES-256-GCM con `ring`; `vault.bin` `JUPV1`; crear/desbloquear/
    bloquear, añadir/eliminar, CSV RFC 4180 Chrome/Edge/Firefox, acciones `?create/unlock/lock/
    add/del`, render por estados, 8 tests) + fachada `src/passwords.rs` (diálogo CSV nativo CEF),
    `Action::Passwords` en paleta, enlace en Ajustes, `ring` directa en `jupiter-core`
    (`Cargo.lock` +1). **115 tests OK** (13 bin + 102 core; +8), release sin warnings, `git diff
    --check` limpio; smoke CDP con perfil temporal (crear, añadir `https://www.Example.com/login`
    → `example.com` con `s3cr3t!<&`, bloquear, master mala, desbloquear, persistencia tras
    reinicio), `vault.bin` 125 B sin texto plano, diálogo CSV abierto/cerrado; captura
    `despues-contrasenas-windows.png`. Siguiente en el bloque B: perfiles con UI (y más adelante
    autollenado/guardar en webs).
  - **Perfiles múltiples con UI (PR #73, rama `feat/perfiles-multiples-gabriel-windows`,
    2026-12-21)**: `jupiter-core/src/profiles.rs` + fachada `src/profiles.rs` (`profiles.txt`,
    Principal en la carpeta base y resto en `<base>/profiles/<id>`, `config::base_data_dir()` y
    `data_dir()` por perfil activo, crear/renombrar/eliminar/cambiar con relanzamiento y cierre de
    ventana diferido, página `Perfiles`, `Action::Profiles` en paleta y enlace en Ajustes, 6 tests
    nuevos, `html::percent_decode`/`parse_query` compartidos); `scripts/shot-window.ps1` elige la
    ventana visible más grande. **121 tests OK** (13 bin + 108 core; +6), release sin warnings,
    `git diff --check` limpio; smoke CDP real con perfil temporal (crear «Trabajo», cambiar →
    proceso nuevo con carpetas propias, volver, renombrar, eliminar y borrar carpeta); captura
    `despues-perfiles-windows.png`. Siguiente del bloque 6: autollenado/guardar contraseñas en webs
    e importar historial.
  - **Autollenado y guardado de contraseñas en webs (PR #74, rama
    `feat/autollenado-contrasenas-gabriel-windows`, 2026-12-21)**: `passwords.rs` (filtrado por
    host/subdominio, script de autollenado y captura de `submit` con aviso por consola, guardado
    sin duplicar; 2 tests) + `EngineBackend::inject_password_helper` en `on_load_end` +
    `ConsoleSignal`/`EngineEvent::PasswordSave`; **123 tests OK** (13 bin + 110 core; +2), release
    sin warnings, `git diff --check` limpio; smoke real con servidor HTTP local (`127.0.0.1:8123`)
    y CDP: autollenado de usuario y contraseña, envío con contraseña nueva y actualización sin
    duplicar en la bóveda. Siguiente del bloque 6: importar historial/sync.
  - **Aplicador nativo de actualizaciones + script de release (PR #75, rama
    `feat/aplicador-actualizaciones-gabriel-windows`, 2026-12-21)**: `update.rs` (parseo release
    con `serde_json`, semver, selección de asset, descarga streaming + SHA-256 con `ring` y
    verificación de digest, args `--apply-update`/`--after`, páginas progreso/resultado, botón
    «Instalar automáticamente»; 5 tests) + `src/update.rs` (hilo + tarea UI + `apply_update_helper`)
    + `main.rs` (helper antes de CEF) + `client.rs` (intercepción) + `scripts/release-windows.ps1`.
    **128 tests OK** (13 bin + 115 core; +5), release sin warnings, `git diff --check` limpio;
    smoke con servidor local (`JUPITER_UPDATE_API`): descarga+SHA-256+helper ejecutando `.cmd`
    tras cerrar la app, y error controlado con digest incorrecto. Siguiente: ISCC/instalador y
    publicar la primera release.
  - **Conclusión**: #8-#18 validados en Windows/MSVC, PoC WebView2 medida (no promovida) y
    extracciones a `jupiter-core` al día (p. ej. #44 y #50), con barra nativa renovada,
    ciclo de vida de vistas, ventana/sesión y cargas internas en `EngineBackend`, primera
    optimización medida de nueva pestaña/`data:`, clima opcional en el inicio, icono/manifest
    SegmentHeap y logo visible en Windows, perfil aislado/portable, instancia única/URLs,
    ventana redimensionable/minimizable, tema personalizado `theme.conf`, acciones de botones
    diferidas, barra de título solo con logo/botones, mapa de cobertura/optimización al día,
    reabrir pestaña cerrada, empaquetado portable/instalador y página de Actualizaciones;
    siguientes bloques: aplicador nativo de actualizaciones (descarga + SHA-256 +
    `--apply-update`) y compilar instalador con ISCC, Doom offline, presets de tema JSON/i18n/CI
    (ytm-rs), reutilizar núcleo en Servo S2b, backends WebView2/Servo, más rendimiento real y
    producto restante (H.264-AAC; ideas de ytm-rs en `docs/REFERENCIA-YTM-RS.md`).

- **Servo S2b — `jupiter-core` en páginas `jupiter://`** (`4bd3920`, rama
  `experiments/servo-shell` en origin, sincronizada con master `93da9c4` vía merge
  `5d292ca`, sin merge): `servo-s2-shell` reutiliza `newtab`, `settings`, `history`,
  `bookmarks`, `downloads`, `games`, `palette`, `page_theme`/`html::data_url` y páginas
  `shields`/`passwords`/`profiles`/`updates`; shim `jupiter.invalid`→`jupiter://`; Ctrl+D/H/
  Mayús+O/K/,; persistencia real `config/history/bookmarks/session`. Build 34:37 (154,33
  MiB, 0 warnings); smoke Xvfb **47/47 checks** en `s2b`/`s2b-mp`, 0 huérfanos; newtab
  257,02 MiB PSS mono / 261,40 mp (+~16 MiB vs S2a). Worktree `/tmp/opencode/wt-servo2`
  conservado con target (~3,1 GiB). Siguiente: **S2c** (Escudos con bloqueo real, descargas
  nativas, `page_state`/Memory Saver, chrome/popups persistentes y acciones restantes). No
  hay subagentes en curso.

- **Servo S2c — Memory Saver y Escudos reales** (`965e3e2`, rama `experiments/servo-shell`
  en origin, sin merge): API `load_web_resource` + `intercept().cancel()` para bloqueo real,
  `UserContentManager` para inyección temprana, **sin API de descargas** en Servo 0.9.0.
  Memory Saver con `page_state` (`--sleep-after-secs`/`--no-sleep`, config/LRU, captura,
  cierre y recreación de WebView, restauración de formulario/scroll, sesión con dormidas,
  marca `N dormidas`, `history_restore=metadata_only`); Escudos reales con stats/allowlist,
  cosméticos/scriptlets/cookies y `YT_ADBLOCK_SCRIPT`; paleta `activate`/`newtab`. Build
  154,66 MiB, 0 warnings; smoke Xvfb **128/128 checks** mono/mp, 0 huérfanos. Medido 3
  pestañas: mono 251,42→249,84 MiB PSS (−1,58; −2 hilos); mp 270,32→248,20 MiB (−22,1,
  −2 procs, −30 hilos; +13 privada); referencia CEF MSv3 −41,1 MiB (no 1:1). Worktree
  `/tmp/opencode/wt-servo2` conservado con target; no hay subagentes en curso.
- **Servo S3 — matriz de webs reales** (`7f4e9a9`, rama `experiments/servo-shell` en
  origin, sin merge): 15 escenarios en Xvfb aislado `:85`, 15/15 salidas 0, **0 crashes/0
  huérfanos**. OK: control `jupiter://newtab`, `local-heavy` y mp, `local-login` real (POST/
  303/HttpOnly cookie/welcome/fetch), Wikipedia ES, Hacker News, MercadoLibre (salvedades),
  OpenStreetMap (Leaflet real). Parciales: GitHub (timeout 30 s), Google Docs (login),
  YouTube (página ok, `<video>` readyState=0 sin `src` porque S2 no incluye
  `media-gstreamer`), AliExpress (imágenes, 132 `fetchStart`), Reddit (feed real), Excalidraw
  (`indexedDB`). Fallo: Mastodon (`indexedDB`/`IntersectionObserver` ausentes). APIs
  faltantes documentadas; scripts/JSON/15 capturas en `s3/`, detalle en `s3/REPORT.md`.

- **Servo S4 — medios/GPU primer slice** (`45451ab`, rama `experiments/servo-shell` en
  origin, sin merge): feature `media-gstreamer` con GStreamer 1.24.2/plugins libav; build
  17:32, 0 warnings, binario 155,69 MiB (+1,03 MiB); playback local real VP9+Opus, VP8+Vorbis,
  H.264+AAC y clic real OK (`readyState=4`, `currentTime` avanza, 9–11/11 checks); audio
  audible no verificable en Xvfb (sin Pulse/ALSA). **YouTube no reproduce**: `MediaSource`/
  `managedMediaSource`/`mediaCapabilities` undefined, `<video>` readyState 0/0×0; WebGL/
  WebGL2/WebGPU null y `navigator.gpu` undefined; `servo-media-gstreamer 0.9.0` elimina
  plugins `va`/`vaapi` (sin VA-API), CPU 95–98 % de un núcleo en 320×240. 16/16 salidas 0,
  0 crashes/huérfanos. **No promocionar**. Worktree `/tmp/opencode/wt-servo2` conservado con
  target (~5,1 GiB); no hay subagentes en curso.

- **Servo S4b/S2d — WebGL/WebGPU, audio aislado e historial propio** (`e5457ce`, rama
  `experiments/servo-shell` en origin, sin merge): features `webgl`+`webgpu` (+31 crates,
  build ~25:16, binario 174,30 MiB, target 6,93 GiB); WebGL1/2 reales con `llvmpipe`
  (clear/triángulo/píxel OK), WebGPU `navigator.gpu`/adaptador `Intel HD Graphics 520`/
  device OK; MSE/YouTube investigado a fondo: `MediaSource` comentado/ausente en Servo 0.9.0
  (fallo estructural, no MSE activable); H.264 progresivo remoto reproduce (`readyState=4`,
  9/9); audio aislado con PipeWire sink nulo (`sink-input RUNNING`, 12/12; audible no
  verificable); historial propio por pestaña (`own_history`, 14/14 checks tras dormir/restore
  y redirects 2/2); 9/9 salidas 0, 0 crashes; +18–61 MiB PSS según escenario. **No
  promocionar**. Worktree `/tmp/opencode/wt-servo2` conservado con target; no hay subagentes
  en curso.

### Pendiente inmediato al retomar

- **Servo congelado en laboratorio (S5, `1558324`)**: no promocionar; revisar releases
  mensuales y reabrir solo si llegan MSE/`MediaSource`/`MediaCapabilities`, APIs web,
  VA-API/medios o un cambio que justifique nueva matriz y benchmark 1:1.
- **`master` (CEF + `jupiter-core`, 180 tests; miniaturas ricas de temas PR #117 y fix CI
  Windows PR #116)**: presets de tema JSON (PR #76), Inno Setup
  6.7.3 + instalador `JupiterRust-setup-0.1.0.exe` probado y **release `v0.1.0` publicada**
  (PR #77), importar historial de Chrome/Edge/Brave/Firefox (PR #78), Doom offline (PR #79),
  Privacidad/borrar datos + Descargas con Abrir/PDF externo (PR #80), reordenar pestañas
  (PR #81), modo incógnito real (PR #82), socket Unix de instancia única (PR #83), aviso de
  incógnito en la nueva pestaña (PR #84), exportar/importar ajustes (PR #85), Solo HTTPS
  opt-in (PR #86), accesibilidad básica (PR #87), **CI GitHub Actions Windows+Linux (PR #88,
  run `51122122689` OK)**, **comunidad (PR #89)**, **release automática para
  tags `v*` (PR #90)**, **versión 0.2.0 + CHANGELOG (PR #91)** y **licencia de atribución
  visible JRAL-1.0 (PR #92)**, **autoría/citación (PR #93)** y **release v0.2.0 publicada
  (PR #94, run `51131407741`)**: https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0
  con portable, instalador y `SHA256SUMS.txt`. `master` está listo para lanzarse a la
  comunidad y recibir feedback/errores. **Hecho tras #94**: i18n completo es/en/ru
  (#98–#115), fallback «Abrir en el navegador del sistema» y `docs/CODECS.md` (#112),
  miniaturas ricas de temas (#117), fix del test locale-dependiente que rompía CI Windows
  (#116), **CI con clippy `-D warnings` sin avisos** (#118; acciones a v7), **fix de arranque
  Linux con `ring`: `libcef.so` primer `DT_NEEDED`** (#119, build.rs + check en CI) y **prueba
  GUI real del socket Unix** (#119, Xvfb: 2ª instancia rc=0 → 2ª pestaña en la viva, socket
  600). Siguientes focos: **firma de código** (certificado, para SmartScreen), **decisión
  H.264/AAC** y arrastrar pestañas con el ratón.
- Histórico S5: **evaluación/puerta** →`s5/REPORT.md`; no cumple recursos con paridad +
  CPU/1080p no peor + matriz; bloqueos MSE/YouTube, APIs web, VA-API, audio audible, chrome/
  popups y descargas sin API.
- **Núcleo compartido**: `config`/`page_state` (PR #17), `page_theme`/`history`/`bookmarks`/`html`
  (PR #22), `shields` (PR #24), `games` (PR #26), `palette` (PR #28), `memory` (PR #32),
  `downloads` (PR #34 mergeado, `c53c3f4`, `a71a01e`), `newtab` (PR #36 mergeado, `c1f5ad0`, `4b2b040`),
  `settings` (PR #38 mergeado, `126b993`, `d67c2e5`), `autocomplete` (PR #40 mergeado, `2e191ea`, `13e4907`),
  `shields_page` (PR #42 mergeado, `1437dc0`, `a22eb35`), `favicon` (PR #44 mergeado, `549ddee`),
  `youtube` y la lógica pura de `shortcuts` (PR #50 mergeado, `15b951c`, `6d66cc7`)
  ya viven en `jupiter-core`; **98 tests** (12 bin + 86 core). En el binario quedan utilidades CEF (`browser.rs`, `client.rs`,
  `native_ui.rs`, `engine.rs`, `state.rs`, etc.) y ya no quedan módulos puros extraíbles
  evidentes; pendiente reutilizar todo el núcleo en Servo S2b, `EngineBackend` (backends
  WebView2/Servo; ciclo de vida de vista/pestaña en PR #53, ventana/sesión en PR #54, cargas
  internas en PR #55, inyección/snapshot, descargas/permisos y DevTools ya hechos),
  rendimiento real y producto.
- **Siguiente slice `EngineBackend`**: backends WebView2/Servo (ciclo de vida de vista/pestaña
  en PR #53, `45b622c`; ventana/sesión en PR #54, `03b434d`; cargas internas en PR #55,
  `b931ecc`; inyección de Escudos y restauración de snapshot en PR #46; DevTools/inspección en
  PR #30; descargas y permisos en PR #48 mergeado, `6c9c3d0`, `4abd391`; ver carril 1).
  Siguiente foco en `master`: presets de tema JSON/i18n/CI (ytm-rs), más rendimiento real
  (arranque/RAM/CPU; PR #56 caché de `new_tab_url` + `data_url` ~15× más rápida y PR #58
  `SegmentHeap` −3,6 % WS / −6,5 % privada tras picos) y producto restante (updater/
  instaladores/Doom/H.264-AAC; clima en PR #57, perfil/portable en PR #60, instancia
  única/URLs en PR #61, tema `theme.conf` en PR #63; ideas de ytm-rs en
  `docs/REFERENCIA-YTM-RS.md`).
- **Windows/Victus**: ✅ carril 0 completo (2026-12-21) y ✅ PoC WebView2 medida en
  `experiments/webview2-windows` (`c8e0f45`, sin merge, no promovida por RAM/procesos/CPU 4K);
  siguiente allí si se decide: integrarla en `EngineBackend`/probar flags o priorizar H.264/
  WebView2 como canal opcional, nunca sustituyendo a CEF en Linux.
- Mantener este documento/`docs/ESTADO.md` actualizados al cerrar cada bloque.

## 8. Checklist de recuperación de contexto

1. Leer `docs/PLAN-EJECUCION.md` (este archivo), `docs/ESTADO.md`, `docs/PLAN-RAMAS.md`.
2. `git log --oneline -8`, `git branch -a`, `git worktree list`, `git status`.
3. Revisar `docs/BENCHMARK.md` (últimas mediciones) y `README.md` (fallos CEF #1–#19).
4. Si hay worktrees en `/tmp/opencode`, mirar sus ramas/commits; si no, comprobar origin.
5. Seguir el primer checkbox sin terminar de la sección **Fases de trabajo** y actualizar
   este archivo al cerrar cada bloque.
6. Recordar: no tocar proyectos ajenos ni ventanas reales; pruebas UI solo en Xvfb
   aislado/contra Jupiter; CDP solo con `JUPITER_CDP_PORT>0`.

### 2026-12-22 — Miniaturas ricas de temas (PR #117) y fix CI Windows (PR #116)

- **PR #117**: `settings.rs` sustituye los swatches planos por miniaturas CSS de ventana con
  barra, puntos, título, líneas y pastilla en los colores del preset (`THEME_MINI`), brillo
  radial por preset y tarjetas de 238 px; funciona en temas claros y oscuros sin imágenes.
  Sin cambios de producto fuera de Ajustes; 180 tests OK; captura headless revisada.
- **PR #116**: test de acciones de contraseñas fijado a es/en con `apply_action_lang` para
  no depender del locale del runner; CI Linux+Windows de `master` en verde.

### 2026-12-22 — CI con clippy `-D warnings` (PR #118)

- 0 avisos en `cargo clippy --release --locked --all-targets -- -D warnings` (workspace
  completo). Limpieza mecánica verificada con 180 tests; CI Linux ejecuta Clippy antes de
  tests/build; `actions/checkout@v7` y `actions/upload-artifact@v7`.

### 2026-12-22 — Fix arranque Linux (libcef antes que libc) y prueba GUI socket Unix (PR #119)

- Causa raíz: `ring` (desde PR #72) → `libc` con `#[link]` emite `-lc -lm -lrt -lpthread`
  antes de `-lcef`; `libc.so.6` quedaba antes que `libcef.so` en `DT_NEEDED` y
  `CefInitialize` moría con «close symbol missing» (`dlsym(RTLD_NEXT, "close")`).
- Fix: `build.rs` adelanta `-lcef` en Linux; CI comprueba `readelf -d` que el primer NEEDED
  sea `libcef.so`. Validado con Xvfb aislado y release normal + instancia única Unix (2
  pestañas, rc=0 del segundo proceso, socket 0600, 0 huérfanos). 180 tests, clippy y build OK.

### 2026-12-22 — Release v0.2.1 y validación GUI Linux (PR #120–#122)

- **PR #120**: versión `0.2.1` en `Cargo.toml`, `jupiter-core`, `Cargo.lock` e instalador;
  `CHANGELOG.md` con todo lo añadido desde v0.2.0; 180 tests, clippy y build OK.
- **Dry-run release `51203652876`**: OK en 5m49s (portable + instalador + SHA256SUMS +
  artifact, sin publicar). **Primer run del tag `v0.2.1` (`51204744563`)**: falló en
  empaquetado por `libcef.dll` ausente; causa: `Swatinem/rust-cache` limpia archivos de runtime
  de `target/release` al guardar caché y el run siguiente restaura fingerprints frescos sin
  runtime. **PR #121**: `cache-targets: false` en release. **Run `51205208235`**: publicado
  en 9m43s con [v0.2.1](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.1):
  setup 144 714 833 B, portable 198 973 531 B, SHA256SUMS.txt; digests verificados.
- **Validación GUI Linux (Xvfb aislado, release 0.2.1)**: 11/11 páginas cargadas por segunda
  instancia (Nueva pestaña, HTTP local, Ajustes, Descargas, Historial, Privacidad, Perfiles,
  Contraseñas, Actualizaciones, Juegos y Escudos); Ajustes→Apariencia con 11 `.theme-mini`
  visibles en CEF (captura CDP); socket Unix 0600; 0 huérfanos. Issue #104 cerrado; #107
  comentado con resultados (faltan escritorio real/Wayland, VA-API hardware y diálogos).

### 2026-12-22 — Paquete y release Linux x64 (PR #123)

- `scripts/package-linux.sh`: `dist/JupiterRust-<v>-linux-x64.tar.gz` portable con runtime CEF,
  lanzador `jupiter-rs.sh`, `portable.txt`, metadatos y `SHA256SUMS-linux.txt`.
- Asset subido a v0.2.1: `JupiterRust-0.2.1-linux-x64.tar.gz` (387 959 860 B, SHA-256
  `94c7ffe313791ce0fbfff6b6c5e1c8dfcca88511d7b7fd8cb6e18ee462dd1666`).
- Workflow de release gana job `linux` (`needs: windows`) con tests, empaquetado, artifact y
  `gh release upload` del tar.gz + checksums (dry-run/tag futuros suben Linux y Windows).
- Validado desde el tar extraído en Xvfb aislado: arranque, portable `./data`, segunda
  instancia rc=0 → «Ajustes», 0 huérfanos.

### 2026-12-22 — Preparación del lanzamiento beta (PR #125)

- README landing: aviso de beta experimental (no 100 % Rust/motor propio), descargas Windows y
  Linux, captura real de temas en Linux/CEF, «¿Quieres ayudar?».
- `docs/TESTING.md`: guía de pruebas de 10–15 min, avisos (no navegador único, bóveda con
  credenciales falsas, sin datos personales), cómo reportar y límites conocidos.
- `docs/LANZAMIENTO.md`: orden de canales y posts finales ES/EN (r/rust, Mastodon/X, LinkedIn,
  WhatsApp/Telegram, Facebook y Show HN más adelante), sin sobrevender.

### 2026-12-22 — Paquete .deb Linux e integración de escritorio (PR #127)

- `assets/jupiter-rs.desktop` (categorías Network/WebBrowser, icono `jupiter-rs`, `%U`).
- `scripts/package-linux.sh` añade `.deb` (runtime en `/usr/lib/jupiter-rs`, wrapper
  `/usr/bin/jupiter-rs` que resuelve libs junto al wrapper o en `/usr/lib`, `.desktop`, icono,
  docs, `Depends`, `md5sums`, compresión xz) y actualiza `SHA256SUMS-linux.txt`.
- Job Linux de release sube `tar.gz`, `.deb` y checksums. Validado extrayendo el `.deb` y
  arrancando en Xvfb (sin `LD_LIBRARY_PATH` externo; datos en XDG; 0 huérfanos).

### 2026-12-22 — i18n de presets, `lang` del HTML y capturas en inglés (PR #128)

- `page_start_config` usa el código de idioma de `Config` en `<html lang="…">`; nombres y
  descripciones de los 10 presets traducidos en `es/en/ru` (`theme.<id>.name/description`) con
  respaldo al JSON; test en/ru; 181 tests OK.
- Capturas reales de CEF con `language=en` en `despues-inicio-widgets-linux-en.png` y
  `despues-temas-miniaturas-linux-en.png`; README añade «Cómo se hizo» (asistencia de IA con
  revisión/pruebas humanas) y enlaces a las capturas inglesas; `docs/LANZAMIENTO.md` añade la
  nota de transparencia de IA.

### 2026-12-22 — Release v0.2.2 (Windows + Linux tar.gz/.deb) (PR #129/#130)

- PR #129: bump 0.2.2, CHANGELOG, README/TESTING links actualizados; 181 tests OK.
- Run `51214987758`: Windows 12m25s + Linux 10m23s (primer release con job Linux; construye
  tar.gz + .deb, sube artifact y publica assets con `gh release upload`). Publicada
  [v0.2.2](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.2) con
  setup/portable + tar.gz/.deb + checksums; release notes humanas en PR #130 y docs
  actualizadas (tamaños, SHA-256, validación, enlaces de lanzamiento v0.2.2).

### 2026-12-23 — Pase visual Zen rústico, fase 1 (PR #131)

- Defaults nuevos: acento `rust` (Óxido, `#c0714b`/`#d99a73`/`#f0cfb8`) y fondo `tierra`
  (`#15120f`), con normalización (`oxido`, `terracota`, `earth`) y etiquetas es/en/ru.
- `page_theme.rs`: `BASE_CSS` plano y cálido (fondo sólido sin glows, títulos sin degradado,
  tarjetas y búsqueda planas, radios 12 px, sombras fuera; esquema claro con texto cálido).
- Nueva pestaña, Ajustes, Paleta, Descargas y Juegos: CSS plano/Zen (sin degradados ni brillos
  en botones/tarjetas; accesos rápidos neutros; barras de progreso y acentos con variables).
- Copy: subtítulo de inicio «Interfaz en Rust · motor Chromium · rápido y ligero»; README
  aclara desde arriba «Interfaz nativa en Rust sobre CEF/Chromium» y actualiza la sección de
  capturas con `nuevo-inicio-rustico-windows.png` y `nuevo-ajustes-apariencia-rustico-windows.png`
  (capturadas por CDP en Windows). 181 tests OK, release y clippy sin avisos.

### 2026-12-23 — Pase visual Zen rústico, fase 2 (PR #132)

- `src/native_ui.rs`: barra/menú con paleta cálida (ventana, tabstrip, toolbar, bookmarks,
  campo, chips, hover/pressed y textos crema/lino; divisor `#302820`; pestaña activa tintada con
  el acento al 22 %).
- Páginas internas restantes (`bookmarks.rs`, `history.rs`, `shields_page.rs`, `passwords.rs`,
  `profiles.rs`, `update.rs`, `privacy.rs`): fondo de entradas y tarjetas con `--surface`,
  inputs con `--surface-2`, botones primarios sólidos `--accent`/`--accent-contrast`, badges y
  barras planas, avisos con `--success`, radios 8–10 px y sin degradados/sombras.
- 181 tests OK, release y clippy sin avisos. Sin release ni anuncios todavía (probar antes).

### 2026-12-23 — Pantalla completa HTML/YouTube (PR #133)

- `TabDisplayHandler::on_fullscreen_mode_change` emite `EngineEvent::FullscreenChanged`.
- `native_ui::set_web_fullscreen` oculta barras nativas (pestañas, gap/divisor, toolbar,
  buscar, sugerencias, marcadores) y pasa la ventana a pantalla completa; al salir restaura
  visibilidad, `set_fullscreen(0)` y barra de marcadores.
- Verificado con gesto de ratón real por CDP: viewport 1266×752 → 1536×864 (pantalla
  completa) → 1266×752. 181 tests OK, release sin avisos.

### 2026-12-23 — Rework de la barra nativa (PR #134)

- Se elimina el botón de Ajustes duplicado (queda en el menú ☰ y el chip de Memory abre
  Ajustes) y el orbe de la barra de pestañas (duplicaba el logo del título y el «+»).
- Pestañas 38 px + línea 1 px + toolbar 46 px (antes 42+7+1+58); iconos fantasma sin chips,
  campo de dirección ancho, contadores compactos, iconos crema/taupe y hover/pressed cálidos.
- Caption/borde DWM cálidos; icono Gear retirado; menú anclado al nuevo alto.
- 181 tests OK, release sin avisos, captura PrintWindow revisada.

### 2026-12-23 — Popup nativo de Escudos (PR #135)

- El botón Escudos de la barra ya no abre una pestaña: despliega un overlay nativo bajo la
  toolbar con sitio y estado, bloqueados en el sitio, desglose por categoría, total global y
  acciones (activar/desactivar sitio, activar/desactivar global, ver página completa y
  reiniciar contadores). El menú ☰ sigue abriendo la página completa.
- Cierre con el propio botón, Esc, al abrir el menú/otra acción y al entrar en pantalla
  completa; las acciones recargan el popup con el estado nuevo.
- 181 tests OK, release sin avisos; UIA + PrintWindow verifican apertura, datos y cierre.

### 2026-12-23 — Popup de Escudos compacto y botones de estado configurables (PR #136)

- Popup de Escudos rediseñado en CEF Views: 344 px, borde cálido, cabecera con icono,
  tarjeta de estadísticas (total + desglose alineado), resumen global, botón principal del
  sitio y enlaces fantasma (global/reiniciar/ver página); altura más compacta y sin
  solapamientos ni recortes.
- `status_buttons=auto|always|never` (por defecto `auto`): Memory Saver y Descargas se
  ocultan si están vacíos y aparecen solo con actividad; elegible en Ajustes → Navegación
  (Automático / Siempre visibles / Ocultar).
- 182 tests OK, release sin avisos; capturas PrintWindow revisadas (barra limpia + popup).

### 2026-12-23 — Auditoría de accesibilidad nativa UIA (issue #109, rama `feat/accesibilidad-auditoria-gabriel-windows`)

- Auditoría con UI Automation sobre el exe release y perfil temporal: la barra de búsqueda
  oculta filtraba su `Edit` «Buscar en la página» al árbol UIA, el contador de resultados era
  un botón enfocable, el popup de Escudos exponía etiquetas e icono como botones enfocables y
  el foco no entraba al popup al abrirlo ni volvía a Escudos con Esc; sugerencias sin nombre
  accesible localizado; títulos/filtros de diálogos nativos y `sleeping_title` fijos en español.
- `native_ui.rs`: barra de búsqueda se quita de la ventana mientras está oculta y se readjunta
  en el índice 3 con `window.layout()` al mostrar (foco real en el campo); etiquetas/icono del
  popup y contador no enfocables; foco en el primer botón accionable del popup y
  `close_shields_popup_on_escape` (usado en `client.rs`); sugerencias con claves
  `nav.suggestion*` y estado seleccionada/marcador; `set_btn_visible` ajusta `set_focusable`;
  helpers puros `tab_accessible_name`, `suggestion_accessible_name` y `suggestion_title`.
- i18n: claves nuevas en es/en/ru para sugerencias y diálogos/filtros de exportar/importar
  ajustes, historial y marcadores; `settings.rs`/`history.rs`/`bookmarks.rs` las usan;
  `state.rs::sleeping_title` usa `nav.tab_new`; menú sin puntuación final.
- 185 tests OK (17 bin + 168 core), release sin avisos, `git diff --check` limpio; smoke UIA
  real (es/en). Pendiente: CEF LabelButton no expone rol ni estados checked/selected (se
  comunica en el nombre accesible), prueba con lector de pantalla real y sugerencias tecleadas
  en vivo (sin entrada sintética global); sin PR ni merge todavía.

### 2026-12-24 — Release v0.2.3 y capturas del rediseño (PR #148)

- Bump 0.2.3 + CHANGELOG con el rediseño Zen rústico (PR #131/#132), pantalla completa HTML
  (#133), rework barra nativa (#134), popup Escudos y `status_buttons` (#135/#136),
  accesibilidad UIA (#144), fixes CI (#146/#147) y experimentos documentados (#137–#143).
- Capturas Linux regeneradas con CEF real y `language=en/es` sobre el nuevo diseño
  (`despues-inicio-widgets-linux*.png`, `despues-temas-miniaturas-linux*.png`); README muestra
  tabla Windows + Linux y enlaces en inglés; LANZAMIENTO con capturas recomendadas.
- 185 tests, clippy `-D warnings` y build release OK.

### 2026-12-24 — Release v0.2.3 publicada y PoC WebKitGTK medida en Linux (PR #149 + rama experimental)

- Run `51594338838` OK: Windows 12m53s + Linux 6m54s; assets v0.2.3 (setup 144 724 489 B,
  portable 199 003 762 B, tar.gz 388 044 263 B, .deb 271 313 552 B) y checksums; notas humanas
  de release editadas.
- `experiments/webkitgtk-linux` (`94a2130`): compilada y medida en Linux Mint 22.2 (Xvfb,
  llvmpipe, WebKitGTK 2.52.6/GTK 3.24.41): fixture 3 procs/186,4 MiB PSS/3,6 % CPU/1063 ms;
  example.com 3/188,2 MiB/0,0 %/1154 ms; YouTube carga 4/789,9 MiB/19,3 % (playback sin
  verificar); 0 huérfanos; binario 678 784 B. Documentado en `docs/EXPERIMENTOS.md`.

### 2026-12-24 — Sondas WebKitGTK y validación de wry en Linux (PR #150)

- `experiments/webkitgtk-linux` (`1f2e31f`): sondas JS volcadas al log; H.264/AAC/VP9/AV1/HEVC
  OK vía GStreamer, mediaCapabilities H.264/AV1 OK, WebGL2 llvmpipe OK, cosméticos OK, EME no
  disponible (ni Widevine ni ClearKey). Reproducción YouTube real sigue pendiente.
- `experiments/wry-tauri` (`4912ab9`): compila y corre en Linux Mint 22.2 (WebKitGTK 2.52.6,
  Xvfb/llvmpipe), binario 923 504 B; `example.com` y `--cycle-tabs` rc=0. `hide` 1/3/5 =
  4/6/8 procs · 243,7/292,5/356,5 MiB PSS; `discard` 1/3/5 = 4 procs · ~227 MiB PSS ·
  ~552 MiB RSS (5 pestañas: −129,5 MiB PSS / 36 % y −4 procs); 0 vivos; nuevo
  `scripts/medir-memoria-linux.py`. Sin merge a `master`.

### 2026-12-24 — Reproducción real de YouTube en WebKitGTK (PR #151)

- `experiments/webkitgtk-linux` (`e4da38b`): añadidos `--media-probe`, `--window-size` y
  `scripts/test-youtube-linux.py`; YouTube Big Buck Bunny 4K60 reproduce VP9 + Opus/E-AC-3
  con 0 frames perdidos (720p60/720p30/480p30 elegidos por ABR; no 1080p/4K en Xvfb).
  Medición reproduciendo (480p30, 1280×860): 4 procs / 859,3 MiB PSS / 1151,9 MiB RSS /
  773,8 MiB privada / 94,4 % de un núcleo (llvmpipe) / 0 vivos. Sonido audible sin verificar;
  cargas anónimas repetidas pueden dar `errorCode="auth"` (bot-check de YouTube).

### 2026-12-24 — YouTube 1080p60 en display real y comparación con CEF (PR #152)

- `experiments/webkitgtk-linux` (`4119b08`): medición real 1080p60 en X270 (X11, perfil
  persistente): 4 procs / 1102,6 MiB PSS / 1439,8 MiB RSS / 999,9 MiB privada / 165,7 % de
  un núcleo / 1 frame perdido de 503, VP9 + E-AC-3, 0 vivos. Frente a CEF master
  (`docs/BENCHMARK.md`): 1146 MiB PSS VP9 (123,6 % CPU) y 1058 MiB PSS AV1 (162,6 % CPU);
  en 1080p el PSS queda empatado, la gran ventaja de WebKitGTK sigue en reposo.

### 2026-12-24 — WebKitGTK H.264 + VA-API (`--force-h264`, PR #153)

- `experiments/webkitgtk-linux` (`c05e1a5`): `--force-h264` fuerza H.264 en YouTube; en
  la HD 520 (Skylake) no hay VA-API VP9/AV1, pero H.264 usa `vah264dec`. A 1080p60:
  4 procs / 953,1 MiB PSS / 1291,9 MiB RSS / 849,5 MiB privada / 159,1 % CPU / 0 perdidos
  de 537, frente a VP9 1102,6 MiB PSS / 165,7 % (−149,5 MiB PSS, −13,6 %). Vídeo local
  H.264 1080p60: 197,2 MiB PSS / 31,7 % CPU. El peso restante de YouTube es su página +
  búfer MSE (~48 s). Frente a CEF master 1080p60 (VP9 1146 / AV1 1058 MiB PSS), WebKitGTK
  H.264 queda por debajo en PSS. Trade-off: H.264 comprime peor.
