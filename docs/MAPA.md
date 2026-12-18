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
| 6. Datos y sesión (inicio) | `config.rs` + `history.rs` + `bookmarks.rs`: `session.txt` (autoguardado cada 5 s y al cerrar; restaura pestañas web y fijadas), `history.txt` + página (`Ctrl+H`), `bookmarks.txt` + página (`Ctrl+Mayús+O`) + estrella/Ctrl+D + **barra de marcadores nativa** (chips clicables, Ctrl+Mayús+B, `show_bookmarks_bar`), zoom Ctrl+= / Ctrl+- / Ctrl+0, temas oscuros corregidos (`on_theme_changed`) y `data_dir` por SO. Faltan store de ajustes y página de ajustes. | 🟡 Sesión, historial, marcadores, barra y zoom probados en Xvfb; 23 pruebas unitarias |

Fases 2–5 completadas; Fase 6 iniciada. Todo en GitHub (`master`), con la integración pendiente vía PR.

## 2. Lo que falta pasar a Rust (de `mi-navegador/`, el Jupiter Electron)

Mapeo directo de los módulos actuales de Jupiter → destino en `jupiter-rs`:

| Jupiter Electron (TS/React) | Qué hace | Destino Rust | Estado |
|---|---|---|---|
| `src/main/index.ts` | Ventana, pestañas, atajos | `browser.rs`, `client.rs`, `shortcuts.rs` | ✅ ventana, pestañas y atajos |
| `src/main/store.ts` | Ajustes/sesión/fondos/marcadores en disco | `config.rs` + `bookmarks.rs` + nuevo `store.rs` | 🟡 `config.txt`, `session.txt`, `bookmarks.txt` y barra nativa hechos; faltan ajustes/fondos y página de ajustes |
| `src/main/history.ts` | Historial + sugerencias | `history.rs` | 🟡 historial en disco + página `Ctrl+H`; faltan sugerencias en dirección |
| `src/main/adblock.ts` (Ghostery) | Escudos: listas, allowlist, cookies, stats | `shields.rs` (`adblock-rust`) | 🟡 red + YouTube ok; faltan allowlist/cookies/stats |
| `src/main/extensions.ts` | Extensiones Chrome descomprimidas | CEF `RequestContext::LoadExtension` | 🔒 API eliminada en Chromium M128; CEF 158 no trae LoadExtension ni CefExtensionHandler (tampoco Chrome Web Store) |
| `src/main/updater.ts` | Auto-update GitHub Releases | updater propio | ⬜ |
| `src/main/system.ts` | GPU/Mica/info sistema | `app.rs` + Win32 | 🟡 GPU flags hechos; Mica ⬜ |
| `src/main/favicon.ts` | Favicons de pestañas | `icons.rs` + descarga/inyección | ⬜ |
| `src/main/games.ts` | Doom/arcade offline | páginas internas + descarga | ⬜ |
| `src/preload/*` | Puente `window.api` | **ya no hace falta** con UI nativa | ✅ eliminado |
| `src/renderer/*` (React: pestañas, barra, inicio, ajustes, widgets, historial, marcadores, paleta) | Toda la interfaz | Widgets nativos (barra) + **páginas internas HTML** (ajustes/inicio/historial/marcadores/paleta) renderizadas bajo demanda en una pestaña | 🟡 nueva pestaña, historial y marcadores hechos (`data:`); faltan ajustes/paleta |
| `scripts/*`, `electron-builder.yml` | Iconos, instaladores | recursos + instalador | ⬜ |

## 3. Lo que NO está en Rust (y por qué nos limita)

- 🔒 **Chromium/CEF**: es C++ (Blink, V8, GPU, red). Nuestro código Rust es el shell + lógica; los procesos renderer/GPU/utility son Chromium. No hay forma realista de reescribirlo.
- 🔒 **Códecs H.264/AAC**: el build oficial de CEF no los trae. Salidas: build de CEF con códecs (fuente pesada o builds de comunidad tipo `godwinmix-cef`) o WebView2 (Edge) en Windows. Decisión pendiente.
- 🔒 **Gecko/Firefox**: sin API de embedding de escritorio; no se puede usar como librería. Servo/Verso (Rust) es el único motor alternativo embebible, aún experimental → track aparte para comparar.
- 🟡 **CEF Views**: los widgets (botones, panel, textfield, ventana) son C++ de Chromium; los controlamos desde Rust pero no podemos estilizarlos al 100 % como CSS (por eso los iconos son imágenes generadas por nosotros).
- 🔒 **Extensiones Chrome**: CEF 158 (Chromium 158) ya no trae la API de extensiones (eliminada en Chromium M128). No se pueden cargar extensiones de Chrome Web Store ni descomprimidas; alternativas: Chrome/Edge externo, WebView2 en Windows o reimplementar funciones concretas de forma nativa (como Escudos).
- 🟡 **Contenido web**: HTML/JS/CSS de las páginas y de YouTube es lo que es; solo podemos bloquear/inyectar (Escudos, script YouTube).
- 🔒 **Drivers/VA-API/DirectComposition**: dependen de GPU y SO; nuestro trabajo es elegir flags y rutas de decodificación.

## 4. Cómo bajar aún más la RAM (backlog ordenado por impacto)

1. ✅ **Fase 5 terminada**: iconos + atajos + nueva pestaña, foco de dirección y menú contextual (sin costo de RAM en reposo).
2. ⬜ **No dormir pestañas con audio** (AudioHandler / detectar media) y **dormir por presión de memoria** (LRU si RAM libre baja de umbral, además del tiempo).
3. ⬜ **Paginación comprimida / archivo único** (`pagefile.bin` propio, p. ej. LZ4/zstd o RLE casero) + indicador de pestañas dormidas y RAM liberada.
4. 🟡 **Pestañas internas bajo demanda**: nueva pestaña, historial y marcadores ya son páginas HTML en pestaña (renderer solo mientras están abiertas); faltan ajustes y paleta. La barra sigue nativa.
5. ⬜ **Menos procesos Chromium**: medir `SitePerProcess` off (comparte renderer entre iframes; cuesta aislamiento de seguridad), límite de renderers, y medir `--disable-features` extra con benchmark (no tocar a ciegas).
6. 🟡 **Benchmark reproducible** RAM/CPU/GPU (YouTube 4K forzado): hecho en el ThinkPad Linux contra Firefox (ver `docs/BENCHMARK.md`); falta repetirlo en Windows/Victus con `gabriel-windows` (D3D11/DXVA) y, si se puede, con Chromium/Electron en la misma máquina.
7. 🟡 **Pestañas dormidas al arrancar**: la sesión ya se restaura (pestañas web y fijadas, `session.txt`); falta abrir dormidas las de fondo para arranque casi instantáneo y RAM mínima.
8. 🟡 **Caché/GPU**: en Linux HD 520 no hay perfiles VA-API VP9/AV1 y CEF oficial no trae H264 → YouTube 4K por software (Jupiter 4K60 ~276 % de un núcleo, 23 % frames perdidos; Firefox 4K60 ~247 % y peor fluidez). Corregido el nombre de feature `AcceleratedVideoDecodeLinuxGL`. Pendiente verificar hardware decode en Windows.

## 5. Qué falta de funcionalidad para "usuario promedio" (orden propuesto)

1. ✅ **Fase 5 completada**: iconos, atajos (Ctrl+T/W/L/R/H, Alt+←/→, F5, Ctrl+Tab, F11), nueva pestaña, foco de dirección y menú contextual estándar de CEF.
2. 🟡 **Fase 6 (iniciada)**: hechos historial (`Ctrl+H`), sesión persistente, marcadores (estrella/Ctrl+D + página `Ctrl+Mayús+O` + barra nativa con chips y Ctrl+Mayús+B), zoom y atajos; faltan store de ajustes, autocompletado en dirección, búsqueda en página y página de ajustes (tema, búsqueda, Escudos, Memory Saver).
3. **Fase 7**: Escudos completos (por sitio, allowlist, avisos cookies, cosméticos/scriptlets, stats).
4. **Fase 8**: lo diferencial de Jupiter: paleta Ctrl+K, página de inicio con widgets (reloj, clima, Pomodoro, sonidos, accesos, fondos), temas/acento/Mica, juegos offline, updater/instaladores. (Extensiones Chrome: 🔒 no posibles en CEF 158.)

## 6. Cómo contribuir (para amigos)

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
