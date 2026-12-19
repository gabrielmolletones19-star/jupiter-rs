# Mapa del proyecto (story time) — Jupiter Rust

Documento vivo para el equipo (Gabriel, Yeison, Musul…). Se amplía en cada fase.
Leyenda: ✅ hecho y probado · 🟡 en curso / parcial · ⬜ pendiente · 🔒 no se puede en Rust (o no depende de nosotros)

## 1. La historia hasta hoy

| Fase | Qué pasó | Resultado medido |
|---|---|---|
| 0. Decisión | Electron/Chromium no se puede "reescribir en Rust"; Firefox/Gecko no se deja embeber; Servo sigue experimental. Se elige **shell Rust + CEF (Chromium)**. | — |
| 1. Prototipo | Ventana CEF Views, pestañas (BrowserView por pestaña), UI React local, barra, Escudos `adblock-rust`, Message Router. | 9 procesos / ~510 MB |
| 2. Optimización + YouTube | Fix GPU (`--disable-direct-composition`; antes el GPU moría en bucle), decodificación HW 4K AV1 sin frames perdidos, adblock YouTube por inyección temprana (script en `youtube.rs`), listas EasyList+EasyPrivacy+uBO filters+quick-fixes, menos procesos (`SpareRendererForSitePerProcess`, `AudioServiceOutOfProcess`, networking de fondo off). | 6 procesos / ~393 MB; YouTube 4K AV1 OK; anuncio A/B: `adPlacements 1→0` |
| 3. Todo a Rust (interfaz nativa) | Fuera React, fuera HTTP local, fuera Message Router: widgets nativos CEF Views (`native_ui.rs`): pestañas, barra, dirección, botones. | **5 procesos / ~302–322 MB** (1 pestaña) |
| 4. Memory Saver + paginación | Dormir pestañas inactivas: página a disco (`paging/tab-<id>.page`), se destruye el renderer; clic despierta; `config.txt` (`memory_saver`, `sleep_after_secs`); botones `★ Fijar` / `Dormir`; marcas `● ○ ◌ ★`; **historial atrás/adelante propio que sobrevive a dormir**. | 3 pestañas: 7 procs/~421 MB → 2 dormidas: **5 procs/~339 MB** |
| 5. Experiencia | Iconos vectoriales conectados en la barra (`icons.rs`), página de nueva pestaña oscura con buscador/accesos, atajos globales (`src/shortcuts.rs`: Ctrl+T/W/L/R/H, Alt+←/→, Ctrl+Tab, F5, F11), foco/Escape en la barra, menú contextual estándar de CEF y cierre de pestaña sin fugar renderer (`do_close=1`). | ✅ Sin renderer fijo; Ctrl+W destruye el proceso (Xvfb: 2→1 páginas, 7→6 procesos) |
| 6. Datos, sesión y UX (Fase 6) + Memory Saver v2 | `config.rs` + `history.rs` + `bookmarks.rs`: `session.txt` (autoguardado y restauración), `history.txt` + página (`Ctrl+H`), `bookmarks.txt` + página (`Ctrl+Mayús+O`) + estrella/Ctrl+D + **barra de marcadores nativa** (`Ctrl+Mayús+B`), zoom, ajustes (`Ctrl+,`, `src/settings.rs`), autocompletado (`src/autocomplete.rs`: historial + marcadores, ★, flechas/Enter/clic), búsqueda en página (`Ctrl+F`), Escudos persistidos, buscador configurable y tema de páginas internas. **Memory Saver v2**: audio-aware (`♪` vía script inyectado), LRU por presión de RAM (`min_free_mb`, `src/memory.rs`), paginación gzip (`flate2`, 66–67 B; lee formato antiguo). | ✅ Windows/Victus release: reposo 5 procs/293 MB; 3 pestañas 7/419 MB → 2 dormidas 5/306 MB; audio-aware y LRU validados en vivo (`tab-2→3→4`, una por tick); YouTube 4K60 AV1 7/1289–1295 MB, 0,23–0,25 de un núcleo (`powerEfficient=true`); 37 pruebas unitarias |
| 6b. Rediseño visual (CEF Views) | Tras medir y descartar `egui + CEF OSR` (0,84 vs 0,24 de un núcleo en YouTube 4K), se pule CEF Views: paleta oscura OpenCode/ytm-rs, hover/botones/espaciado en la barra (`native_ui.rs`), DWM oscuro + esquinas Win11 (`win_chrome.rs`), y páginas internas rediseñadas con tokens comunes (`page_theme.rs`): nueva pestaña con tarjetas y buscador configurable, historial/marcadores con badges y búsqueda, ajustes con tarjetas/pills. | ✅ 38 tests; reposo 5 procs / 304 MB WS / 200 privada, 0,01 núcleo (antes 293/184/0,02; +11 MB por la página interna pero mismo proceso/CPU). Capturas antes/después en `docs/capturas/`. |
| 7a. Escudos por sitio (Fase 7, entrega 1) | `shields.rs`: allowlist persistente (`shields_allowlist` en `config.txt`, incluye subdominios), stats reales globales y por dominio con desglose por 8 tipos de recurso, reset de contadores; `shields_page.rs`: página interna con estado/stats del sitio, eximir/activar dominio, toggle global y gestión de allowlist; botón `Escudos · N` con contador del sitio y color de estado + refresco cada 5 s; corregido origen de petición con `first_party_for_cookies`/`referrer` en `ResourceRequestHandler`. | ✅ 43 tests; reposo 5 procs / 290 MB WS / 189 privada / 0,01 núcleo (sin regresión); en vivo: 2 bloqueos (script+imagen) contados por sitio, allowlist guardada y bloqueo desactivado al recargar. Captura `docs/capturas/despues-escudos.png`. |
| 7b. Escudos: cosméticos, scriptlets y cookies (Fase 7, entrega 2) | Inyección por página (`LoadHandler::on_load_start/end` + guard por URL): CSS cosmético de listas + base de avisos de cookies (CMP habituales) + scriptlets propios (`set`, `remove-attr/class`, `cookie-remover`, `no-fetch/xhr`, `nowoif`, `noeval`, `nowebrtc`, `aopr/aopw`, `set-local-storage-item`, catálogo en recursos de adblock); canal `__JUPITER_COSMETIC__` para selectores genéricos clase/id; toggles `cosmetic_filters`, `scriptlets`, `cookie_notices` en config y página de Escudos; scriptlet de limpieza con shadow DOM. | ✅ 45 tests; reposo 5 procs / 290 MB WS / 185 privada / 0,03 núcleo; en vivo: `#cookie-banner` oculto (`display:none`, `__jupiterCookieCleanup>0`), `#AC_ad` genérico oculto por escáner CSS, y toggle de avisos de cookies off/on comprobado recargando. Captura `docs/capturas/despues-escudos-filtros.png`. |

| Extra. Arranque dormido + favicons | Restauración de sesión: todas las pestañas nacen dormidas sin `BrowserView` y solo se despierta la activa (`restore_session` + `open_sleeping_tab`); las de fondo cargan al hacer clic. `favicon.rs`: descarga con `ureq` en un hilo (timeout 6 s, 512 KB, caché por URL), decodifica ICO/PNG/JPEG/GIF/WebP con `image` a 16/32 px RGBA premultiplicado y pinta el `LabelButton` vía `on_favicon_urlchange` (respaldo `/favicon.ico` y `data:`). | ✅ 50 tests; 4 pestañas restauradas: 8 procs / 477 MB WS / 249 privada → **5 procs / 278 MB WS / 149 privada** (1 renderer); favicons PNG e ICO (respaldo) validados en vivo. Capturas `docs/capturas/despues-arranque-dormido.png` y `despues-favicons.png`. |
| 8a-1. Paleta de comandos `Ctrl+K` (Fase 8a, entrega 1) | `palette.rs`: página interna HTML con pestañas abiertas (incluye dormidas, que despiertan al elegirla), 7 acciones (nueva pestaña, historial, marcadores, Escudos, ajustes, barra de marcadores, cerrar), marcadores e historial reciente; filtro JS sin acentos, ↑/↓/Enter/Esc y fila dinámica Abrir URL / Buscar (con `normalize_input`). Acciones `https://jupiter.invalid/palette?...` interceptadas en `on_before_browse` y despachadas al hilo UI (`PaletteTask`); `Ctrl+K` en `shortcuts.rs` y `browser::open_palette` (no duplica si ya está delante). | ✅ 54 tests; reposo 5 procs / 320 MB WS / 217 privada / 0,02 núcleo (sin procesos extra); en vivo con teclado real: Ctrl+K abre (1 renderer extra), filtro «ajustes» + Enter → Ajustes, Esc cierra y vuelve, «127.0.0.1:8765/b» + Enter navega, y activar la pestaña dormida desde la paleta la despierta. Capturas `docs/capturas/despues-paleta-ctrl-k.png` y `despues-paleta-filtro.png`. |
| 8a-2. Inicio con widgets + acento/fondos/Mica (Fase 8a, entrega 2) | `newtab.rs`: página de inicio HTML autocontenida con buscador, 6 accesos rápidos, reloj (minutos alineados al minuto; clic = segundos), Pomodoro (25/5/15, iniciar/pausar/reiniciar, progreso y aviso), sonidos ambientales locales con Web Audio (lluvia, ruido marrón, oleaje, viento; volumen/detener) y selector de fondo. `page_theme.rs`: paletas de acento (violeta, azul, esmeralda, ámbar, rosa) y fondos (aurora, negro OLED, océano, atardecer) inyectados como tokens CSS en todas las páginas internas y en detalles de la barra nativa. `config.rs`: `accent`, `page_theme` ampliado y `mica`; Ajustes gana tarjeta Apariencia. `win_chrome.rs`/`native_ui.rs`: Mica DWM best-effort en Windows 11 (experimental, pendiente validar en Victus). Reloj de segundos opcional para no repintar cada segundo. | ✅ 61 tests; Linux/Xvfb (release, reposo, 6 procs): 457 MiB PSS / 333 privada / 3,0 % de un núcleo vs 435 / 314 / 3,7 % del `master` anterior (+22 MiB PSS, mismo renderer; reloj con segundos subía a 6,3 %). En vivo por CDP: reloj, Pomodoro, 4 sonidos, volumen, fondo océano, Ajustes con acento azul/negro/atardecer/Mica y reset. Capturas `despues-inicio-widgets.png`, `despues-inicio-acento.png`, `despues-ajustes-apariencia.png`. Pendiente: audio real y Mica en Victus. |

Fases 2–6, rediseño visual (6b), Fase 7 completa (7a + 7b), arranque dormido + favicons y paleta `Ctrl+K` (8a-1) integrados en `master` vía PR; inicio con widgets/temas (8a-2) en rama `feat/fase8a-widgets-temas-gabriel-linux`, pendiente de PR/merge y de validación Windows.

## 2. Lo que falta pasar a Rust (de `mi-navegador/`, el Jupiter Electron)

Mapeo directo de los módulos actuales de Jupiter → destino en `jupiter-rs`:

| Jupiter Electron (TS/React) | Qué hace | Destino Rust | Estado |
|---|---|---|---|
| `src/main/index.ts` | Ventana, pestañas, atajos | `browser.rs`, `client.rs`, `shortcuts.rs` | ✅ ventana, pestañas y atajos |
| `src/main/store.ts` | Ajustes/sesión/fondos/marcadores en disco | `config.rs` + `bookmarks.rs` + `settings.rs` | 🟡 `config.txt`, `session.txt`, `bookmarks.txt`, ajustes, acentos y fondos de páginas hechos; faltan clima opcional y perfil |
| `src/main/history.ts` | Historial + sugerencias | `history.rs` + `autocomplete.rs` | ✅ historial en disco + página `Ctrl+H` + sugerencias en dirección |
| `src/main/adblock.ts` (Ghostery) | Escudos: listas, allowlist, cookies, stats | `shields.rs` + `shields_page.rs` (`adblock-rust`) | ✅ red + YouTube + allowlist + stats por sitio/tipo + cosméticos + scriptlets + avisos de cookies |
| `src/main/extensions.ts` | Extensiones Chrome descomprimidas | CEF `RequestContext::LoadExtension` | 🔒 API eliminada en Chromium M128; CEF 158 no trae LoadExtension ni CefExtensionHandler (tampoco Chrome Web Store) |
| `src/main/updater.ts` | Auto-update GitHub Releases | updater propio | ⬜ |
| `src/main/system.ts` | GPU/Mica/info sistema | `app.rs` + Win32 | 🟡 GPU flags hechos; Mica DWM best-effort implementado (`win_chrome.rs`), pendiente validar en Windows/Victus |
| `src/main/favicon.ts` | Favicons de pestañas | `favicon.rs` + `on_favicon_urlchange` + `CefImage` 16/32 px | ✅ icono real en pestañas (PNG/ICO/`data:`, caché; las dormidas lo cargan al despertar) |
| `src/main/games.ts` | Doom/arcade offline | páginas internas + descarga | ⬜ |
| `src/preload/*` | Puente `window.api` | **ya no hace falta** con UI nativa | ✅ eliminado |
| `src/renderer/*` (React: pestañas, barra, inicio, ajustes, widgets, historial, marcadores, paleta) | Toda la interfaz | Widgets nativos (barra) + **páginas internas HTML** (ajustes/inicio/historial/marcadores/paleta) renderizadas bajo demanda en una pestaña | 🟡 inicio con widgets, historial, marcadores, ajustes, paleta (`Ctrl+K`) y temas/acento hechos (`data:`); faltan juegos offline, updater/instaladores y clima opcional |
| `scripts/*`, `electron-builder.yml` | Iconos, instaladores | recursos + instalador | ⬜ |

## 3. Lo que NO está en Rust (y por qué nos limita)

- 🔒 **Chromium/CEF**: es C++ (Blink, V8, GPU, red). Nuestro código Rust es el shell + lógica; los procesos renderer/GPU/utility son Chromium. No hay forma realista de reescribirlo.
- 🔒 **Códecs H.264/AAC**: el build oficial de CEF no los trae. Salidas: build de CEF con códecs (fuente pesada o builds de comunidad tipo `godwinmix-cef`) o WebView2 (Edge) en Windows. Decisión pendiente.
- 🔒 **Gecko/Firefox**: sin API de embedding de escritorio; no se puede usar como librería. Servo/Verso (Rust) es el único motor alternativo embebible, aún experimental → track aparte para comparar.
- 🟡 **CEF Views**: los widgets (botones, panel, textfield, ventana) son C++ de Chromium; los controlamos desde Rust pero no podemos estilizarlos al 100 % como CSS (sin radios de esquina ni blur; por eso los iconos son imágenes generadas por nosotros). Sí se han pulido paleta, hover, tamaños/espaciado, iconos, el marco DWM (título oscuro y esquinas Win11) y Mica best-effort en Windows (el fondo de las vistas hijas sigue siendo opaco; validar en Victus).
- 🔒 **Extensiones Chrome**: CEF 158 (Chromium 158) ya no trae la API de extensiones (eliminada en Chromium M128). No se pueden cargar extensiones de Chrome Web Store ni descomprimidas; alternativas: Chrome/Edge externo, WebView2 en Windows o reimplementar funciones concretas de forma nativa (como Escudos).
- 🟡 **Contenido web**: HTML/JS/CSS de las páginas y de YouTube es lo que es; solo podemos bloquear/inyectar (Escudos, script YouTube).
- 🔒 **Drivers/VA-API/DirectComposition**: dependen de GPU y SO; nuestro trabajo es elegir flags y rutas de decodificación.

## 4. Cómo bajar aún más la RAM (backlog ordenado por impacto)

1. ✅ **Fase 5 terminada**: iconos + atajos + nueva pestaña, foco de dirección y menú contextual (sin costo de RAM en reposo).
2. ✅ **No dormir pestañas con audio + dormir por presión de memoria**: audio-aware con script inyectado (`♪`) y LRU con `min_free_mb` (`src/memory.rs`), una pestaña por tick; validado en vivo.
3. 🟡 **Paginación comprimida / archivo único**: gzip con `flate2` hecho y validado (66–67 B por página; lee el formato de texto antiguo); faltan archivo único e indicador de RAM liberada.
4. ✅ **Pestañas internas bajo demanda**: nueva pestaña con widgets, historial, marcadores, ajustes y paleta `Ctrl+K` ya son páginas HTML en pestaña (renderer solo mientras están abiertas) con tema común (`page_theme.rs`: acento y fondos configurables, también en detalles de la barra nativa). La barra sigue nativa. Medido en Linux/Xvfb: +22 MiB PSS en el renderer existente, sin procesos extra permanentes y sin subida de CPU (reloj al minuto).
5. ⬜ **Menos procesos Chromium**: medir `SitePerProcess` off (comparte renderer entre iframes; cuesta aislamiento de seguridad), límite de renderers, y medir `--disable-features` extra con benchmark (no tocar a ciegas).
6. 🟡 **Benchmark reproducible** RAM/CPU/GPU (YouTube 4K forzado): hecho en el ThinkPad Linux contra Firefox y en Windows/Victus (reposo, 3 pestañas/2 dormidas y YouTube 4K60 AV1 con decodificación HW; ver `docs/BENCHMARK.md`); falta comparativa formal contra Firefox/Chromium/Electron en la misma máquina Windows.
7. ✅ **Pestañas dormidas al arrancar**: la sesión se restaura con las de fondo dormidas sin `BrowserView` (solo la activa se carga) y despiertan al hacer clic; 4 pestañas: 8 procs / 477 MB → **5 procs / 278 MB WS**.
8. 🟡 **Caché/GPU**: en Linux HD 520 no hay perfiles VA-API VP9/AV1 y CEF oficial no trae H264 → YouTube 4K por software (Jupiter 4K60 ~276 % de un núcleo, 23 % frames perdidos; Firefox 4K60 ~247 % y peor fluidez). Corregido el nombre de feature `AcceleratedVideoDecodeLinuxGL`. En Windows/Victus verificado AV1 4K por hardware (`powerEfficient=true`, ~0,25 de un núcleo).

## 5. Qué falta de funcionalidad para "usuario promedio" (orden propuesto)

1. ✅ **Fase 5 completada**: iconos, atajos (Ctrl+T/W/L/R/H, Alt+←/→, F5, Ctrl+Tab, F11), nueva pestaña, foco de dirección y menú contextual estándar de CEF.
2. ✅ **Fase 6 completada**: historial (`Ctrl+H`), sesión persistente, marcadores (estrella/Ctrl+D + página `Ctrl+Mayús+O` + barra nativa con chips y Ctrl+Mayús+B), zoom, atajos (Ctrl+F buscar en página, Ctrl+, ajustes), autocompletado en dirección (historial + marcadores), búsqueda en página y página de ajustes (Memory Saver, buscador, barra de marcadores, tema de páginas, Escudos y reset).
2b. ✅ **Rediseño visual CEF Views**: barra nativa con nueva paleta/hover/DWM oscuro y esquinas Win11; páginas internas (nueva pestaña, historial, marcadores, ajustes) con el look OpenCode/ytm-rs, tarjetas, pills, badges y buscador con el motor configurado. Capturas en `docs/capturas/`.
3. ✅ **Fase 7 completada**: Escudos por sitio, allowlist persistente, stats globales/por sitio con tipos, página de Escudos, filtros cosméticos, scriptlets y avisos de cookies.
3b. ✅ **Arranque dormido + favicons**: pestañas de fondo restauradas sin cargar (despiertan al clic) y favicon real en cada pestaña (PNG/ICO/`data:`, 1x/2x).
3c. ✅ **Fase 8a (entrega 1)**: paleta de comandos `Ctrl+K` (`palette.rs`): pestañas abiertas (despierta dormidas), acciones, marcadores, historial, filtro instantáneo, teclado y Abrir URL / Buscar.
3d. ✅ **Fase 8a (entrega 2)**: inicio con widgets (`newtab.rs`: reloj, Pomodoro, sonidos locales, accesos, fondos), 5 acentos, 4 fondos y Mica experimental en Windows (`win_chrome.rs`); 61 tests. Pendiente validar audio real y Mica en Victus.
4. 🟡 **Fase 8 restante**: clima opcional con permiso en el inicio, juegos offline, updater/instaladores y Memory Saver v3. (Extensiones Chrome: 🔒 no posibles en CEF 158.)

## 6. Plan de trabajo: main CEF, WebView2 y laboratorio Servo

El plan completo (ramas activas, orden de merge, hitos del laboratorio, puertas de medición
y protocolo) vive en **[docs/PLAN-RAMAS.md](PLAN-RAMAS.md)**. Resumen:

- **Main (`master`, CEF)**: features y reducción de recursos ya validables en Linux/Windows.
  En curso: **Memory Saver v3** (política `sleep_never` por sitio, archivo único
  `paging.bin`, snapshot de formularios/scroll, indicador `◌ N · ~X MB` de RAM liberada).
  Después: ajustes de procesos CEF medidos y PoC **WebView2** en Windows (comparte runtime
  de Edge; no es Rust puro y solo aplica a Windows).
- **PRs abiertos pendientes de validación Windows**: #8 widgets/temas+Mica, #9 DevTools+CDP
  opt-in, #10 juegos offline. Orden recomendado de merge: #8 → #9 → #10, rebasando después
  las ramas siguientes y resolviendo conflictos de docs.
- **Laboratorio (`experiments/servo-shell`, sin merge)**: experimento paralelo con Servo
  (activo en dic-2026, releases mensuales v0.9.0; Verso archivado; ojo: SpiderMonkey es C++
  y Servo tiene política upstream “No AI”). Hitos S0 shell mínimo/medición, S1 navegación,
  S2 núcleo Rust compartido (`config`/sesión/historial/marcadores/Escudos/`page_state`),
  S3 matriz de webs, S4 medios/GPU. Solo se promueve si pasa benchmark y matriz; como mucho
  un “modo ligero” al principio.
- **Núcleo agnóstico**: antes de crecer con Servo, separar una interfaz de motor con backend
  CEF actual y futuro Servo, para no reescribir datos/lógica/UI.
- **Regla**: toda feature se mide (procesos, PSS/WS, CPU, 4K si aplica) y se documenta en
  `docs/BENCHMARK.md`; nada experimental entra directo a `master`.

## 7. Cómo contribuir (para amigos)

El contrato completo del equipo (dueños por área, flujo git, issues, PRs, definición de terminado,
a quién preguntar según el fallo y convenciones técnicas) está en **[CONTRIBUTING.md](../CONTRIBUTING.md)**.
Resumen:

- **Dueños**: Gabriel (`@gabrielmolletones19-star`) = núcleo, UI nativa, Escudos, Memory Saver y build Windows;
  Yeison (usuario pendiente) = build Linux, VA-API y benchmark CPU/GPU; Tarek (`@tbarreto`) = áreas por asignar (avisar para anotarlas);
  documentación = Gabriel con PRs de todos. La tabla de dueños vive en `CONTRIBUTING.md` y se actualiza con PR.
- **Flujo**: `git pull --rebase` → rama `feat/...` o `fix/...` → commits chicos en español → PR a `master` con qué/cómo se probó/medición; issues con etiqueta de área; `master` siempre compila en Windows y Linux.
- **Cada feature** se mide en RAM/CPU/GPU antes de entrar, se documenta en este mapa/README y no reintroduce un renderer permanente para la barra.
- `scripts/build.cmd` (Windows) / `scripts/build.sh` (Linux). Cerrar la app antes de recompilar en release en Windows.
- **Si algo falla**: mirar la tabla de dueños de `CONTRIBUTING.md` y preguntar al dueño del área; si no está claro, issue con pasos, SO y medición.
