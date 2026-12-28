# Informe — PoC WebView2 en Windows (2026-12-21)

Rama experimental `experiments/webview2-windows` (sin merge a `master`). Equipo: HP Victus 15
(AMD Ryzen 5 7535HS, 6 núcleos/12 hilos, 16 GB RAM, Radeon RX 6550M + Radeon Graphics, Windows
11 Pro 26H2 build 26300, pantalla 1920×1080 a 125 %). Build **release**, Rust 1.100.1.

- Crate: `jupiter-webview2-poc` (edición 2024).
- Dependencias fijadas: `webview2-com = "=0.39.1"`, `windows = "0.62.2"` (Cargo.lock incluido).
  `WebView2LoaderStatic` se enlaza estáticamente (sin DLL extra).
- Runtime del sistema: **Microsoft Edge WebView2 Runtime 159.0.4402.72**
  (`C:\Program Files (x86)\Microsoft\EdgeWebView\Application\159.0.4402.72`, 921 archivos,
  1143 MB compartidos con Edge; no lo empaqueta la PoC).
- Ejecutable release: **409 088 B** (≈0,4 MB), frente a los ~435 MB / 243 archivos del runtime
  CEF en `target\release` (solo `libcef.dll` pesa 288,5 MB). Es la ventaja de distribución.

## Implementación

`src/main.rs` (~600 líneas) crea una ventana Win32 (`WS_OVERLAPPEDWINDOW`) y un
`ICoreWebView2Controller` con `CoreWebView2EnvironmentOptions`:

- `--url <url>` / primer argumento: URL inicial; por defecto una página interna `data:` con
  buscador, cuatro accesos y estética Jupiter. El viewport cliente se ajusta a 1582×942
  físicos para igualar 1266×754 CSS a 125 % (el mismo viewport que CEF en 1280×860).
- `--user-data <dir>` (por defecto `%LOCALAPPDATA%\JupiterRustWebView2Poc`): carpeta de perfil
  aislada; permite identificar los `msedgewebview2.exe` de la PoC en `bench.ps1`.
- `--log <archivo>`: marcas de tiempo (inicio, ventana, entorno, controlador, script de inicio,
  bloqueador, navegación, título, `NAV_DONE`, teclas, bloqueos, salida).
- `JUPITER_WV2_CDP_PORT`: opt-in que añade `--remote-debugging-port=N --remote-allow-origins=*`
  al navegador WebView2 (solo para automatización).
- `AddScriptToExecuteOnDocumentCreated`: script de inicio (`window.__JUPITER_WV2_INIT__ = 1` y
  `<style>` que oculta `#AC_ad`/`#cookie-banner`, equivalente a cosméticos de Escudos).
- `AddWebResourceRequestedFilter("*", ALL)` + `add_WebResourceRequested`: responde 403 con
  `CreateWebResourceResponse` a URLs que contengan `/ad.png`, `doubleclick.net` o
  `googlesyndication.com` (sustituto mínimo de `adblock-rust`/`ResourceRequestHandler`).
- `add_AcceleratorKeyPressed` + `WM_SETFOCUS` → `MoveFocus(PROGRAMMATIC)`: `F5` (recargar),
  `Alt+←/→` (atrás/adelante), `F12` (DevTools); `window.open` → `NewWindowRequested` se
  redirigía a la misma vista (`POPUP_SAME_TAB`; desde el avance de suspensión abre pestaña
  nueva con `POPUP_NEW_TAB`).
- `add_DocumentTitleChanged` actualiza el título de la ventana y lo registra.

No usa `jupiter-core` todavía (queda como siguiente paso reutilizar `config`/`page_state` y
`adblock-rust`); la PoC mide el coste del runtime y valida las costuras técnicas.

## Mediciones (Windows/Victus, release, ventana real, perfil temporal aislado)

`bench.ps1` suma la app `jupiter-webview2-poc.exe` más los `msedgewebview2.exe` cuyo
`--user-data-dir` contiene el patrón; ventana de 15 s tras 8 s de reposo; CDP apagado.
CPU como delta de tiempos de CPU de todos los procesos en % de los 12 hilos y equivalente en
núcleos. Referencia CEF Windows (misma máquina, `master` con #8–#18, medición 2026-12-21):

| Escenario (reposo) | Procesos | WS | Privada | CPU (% total 12 hilos) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| CEF · nueva pestaña (referencia Windows) | 5 | 307 MiB | 198 MiB | 0,14 % | 0,02 |
| WebView2 159 · nueva pestaña interna | 7 | 327 MiB | **159 MiB** | 0,19 % | 0,02 |
| WebView2 159 · `https://example.com/` limpio | 7 | 338 MiB | 160 MiB | 0,03 % | 0,00 |
| CEF · YouTube 4K60 AV1 (referencia Windows) | 7 | 1289 MiB | 1147 MiB | 1,89–2,09 % | 0,23–0,25 |
| WebView2 159 · YouTube 1080p60 AV1 | 8 | 979 MiB | 686 MiB | 1,74 % | 0,21 |
| WebView2 159 · YouTube 4K60 AV1 (2ª ventana) | 8 | **1103 MiB** | **844 MiB** | 3,53 % | **0,42** |

Detalle de nueva pestaña WebView2 (7 procesos): `poc` 19 MB WS / 3 priv, `browser` 105/31,
`gpu-process` 81/82, `renderer` 53/21, `utility` 40/11, `utility` 20/8,
`crashpad-handler` 10/3. En 4K60 AV1: renderer 443/377 + GPU 373/372 + browser 155/45 +
utilities 49/27/21 + poc 20/3 + crashpad 13/3; **1 frame perdido en 15 s** (12→13 de
2068→3059) tras asentar la calidad, códec `av01.0.13M.08 (401) / opus (251)`, 3840×2160@60.
En 1080p60: `av01.0.09M.08 (399) / opus (251)`, 1920×1080@60, 0 frames perdidos en la
comprobación a los 5 s.

- **Arranque**: WebView2 nueva pestaña `NAV_DONE` interno a 439 ms; externo (reloj desde
  `Start-Process` hasta `NAV_DONE` en log, perfil nuevo) **608 ms**; con `example.com`
  **886 ms** (806 ms interno). CEF externo hasta título `Nueva pestaña - Jupiter Rust` en
  perfil temporal nuevo: **1663 ms** (señales de listo distintas: título nativo vs
  `NavigationCompleted`; comparación aproximada, misma máquina y perfil nuevo).
- **Distribución**: 409 KB de exe propio frente a ~435 MB de runtime CEF; el runtime Edge
  WebView2 (1143 MB / 921 archivos) ya está en el sistema y se comparte con Edge/otras apps.
- **Δ WebView2 vs CEF en reposo**: +2 procesos, +20 MiB WS (+6,5 %), −39 MiB privada (−20 %),
  misma CPU (~0,02 núcleo) → no cumple la puerta de ≥30 % menos RAM y procesos.
- **Δ en YouTube 4K**: −15 % WS, −26 % privada, +1 proceso y **~1,75× CPU** (0,42 vs
  0,24 de un núcleo) en esta máquina con los flags por defecto; mantiene 60 fps con 1 frame
  perdido en 15 s.

## Matriz de compatibilidad y capacidades (en vivo)

| Prueba | Resultado |
|---|---|
| Página interna `data:` nueva pestaña | OK; viewport 1266×754 CSS / DPR 1,25; UA `Chrome/159.0.0.0 Edg/159.0.0.0` |
| Script de inicio + cosméticos | `window.__JUPITER_WV2_INIT__=1`; `#cookie-banner` y `#AC_ad` con `display:none` |
| Bloqueo local `/ad.png` | 403 antes de red; servidor **no recibe** `/ad.png`; `/ok.svg` carga (`naturalWidth=10`); `BLOCKED` en log |
| Formulario y `localStorage` locales | Inputs editables (texto/password), `localStorage` OK |
| `example.com` | 0,7 s, título `Example Domain`, 1 enlace |
| `es.wikipedia.org/wiki/Wikipedia:Portada` | 1,2 s, 368 enlaces, título correcto |
| `github.com` | 2,5 s, título correcto en español (`?locale=es-419`) |
| `news.ycombinator.com` | 0,8 s, 199 enlaces |
| YouTube 1080p60 y 4K60 AV1 | Reproducción real por CDP; 4K con 1 frame perdido/15 s |
| Códecs `mediaCapabilities.decodingInfo` | **H.264 1080p60 `powerEfficient=true`**, **AV1 4K60 `powerEfficient=true`**, **VP9 4K60 `powerEfficient=true`**; `MediaSource.isTypeSupported`: H.264/AV1/VP9 `true` |
| Teclado propia (`F5`, `Alt+←/→`, `F12`) | `F5` recarga (marca JS borrada), `Alt+←` vuelve a nueva pestaña, `Alt+→` avanza a la fixture (requiere foco en el WebView tras `WM_SETFOCUS`) |
| Cierre limpio | 0 procesos `jupiter-webview2-poc` y 0 `msedgewebview2.exe` de la PoC tras cerrar |
| CDP opt-in | `http://127.0.0.1:9222/json` sirve el target de la página; `Page.captureScreenshot` y `Runtime.evaluate` OK |

Nota: al navegar desde YouTube a `example.com` en la **misma vista**, el renderer retuvo
~300 MB privados del vídeo (9 procesos / 908 MB WS); en un proceso nuevo `example.com` queda en
7 procesos / 338 MB WS. CEF también retiene caché tras 4K, pero aquí se hace explícito que el
PoC no tiene aún Memory Saver/paginación ni chrome nativa.

## Avance 2026-12-23 — multipestaña real en la PoC

Rama `experiments/webview2-windows-avances` (sobre `origin/experiments/webview2-windows`).
`src/main.rs` pasa de una única vista a **N `ICoreWebView2Controller` emparentados al mismo
HWND** (una WebView2 completa por pestaña):

- Estructura `Tab { id, controller, webview, title, url }` en `Vec` con índice activo;
  `SetBounds`/`SetIsVisible` dejan visible solo la activa, que ocupa el área bajo la barra.
- Barra de pestañas nativa **GDI** (`WM_PAINT`): título (elidido), `×` por pestaña, botón `+`,
  pestaña activa con fondo y subrayado acento; hit-test en `WM_LBUTTONDOWN`. Alto = 34 DIP
  (43 px a 125 %); se suma a la altura de la ventana para que el viewport de página siga
  siendo 1582×942 físicos (1266×754 CSS).
- Cada pestaña registra su propio script de inicio, bloqueador `WebResourceRequested`,
  `DocumentTitleChanged`, `NavigationStarting/Completed`, `NewWindowRequested` y
  `AcceleratorKeyPressed`; los logs y el título de ventana llevan `[tN]` / `[n/N]`.
- Atajos (en `AcceleratorKeyPressed`, con `GetKeyState`): `Ctrl+T`, `Ctrl+W`, `Ctrl+Tab`,
  `Ctrl+Shift+Tab`, `Ctrl+1..8`, `Ctrl+9`, `Ctrl+R`/`F5`, `Alt+←/→`, `F12`. Cerrar la última
  pestaña cierra la ventana.
- Foco al cambiar/crear pestaña: `SetFocus(hwnd)` + `MoveFocus(PROGRAMMATIC)`. Sin ello, tras
  crear una pestaña las teclas se perdían en el HWND principal.
- Nueva opción `--tab <url>` repetible (abre pestañas extra en segundo plano al arrancar) y
  botón `+`/`Ctrl+T` abren la página interna. `/json/list` de CDP expone **un target `page`
  por pestaña** (comprobado con 4 pestañas).
- Release: **440 320 B** (~430 KB, +31 KB frente a la PoC de una vista).

Prueba automatizada (teclado real con `keybd_event` y clics por `PostMessage` en la ventana):
abrir con clic en `+` (2 pestañas), clic en pestaña, `Ctrl+T` ×2 (hasta 3-4), `Ctrl+Tab`,
`Ctrl+Shift+Tab`, `Ctrl+2`, `Ctrl+9`, `F5` (recarga con `NAV_START/NAV_DONE`), clic en `×`,
`Ctrl+W` hasta vaciar pestañas → `LAST_TAB_CLOSED` + `EXIT`, proceso cerrado y **0**
`msedgewebview2.exe` restantes con ese perfil. Nota: la sesión de prueba debe poner la
ventana realmente en primer plano (`AttachThreadInput` + `SetForegroundWindow`); si no,
`keybd_event` va a otra ventana. Captura verificada con `PrintWindow`:
`docs/capturas/despues-webview2-pestanas-windows.png`.

Medición rápida con `bench.ps1` (release, perfil temporal nuevo, ventana real, 8 s tras 4-6 s
de reposo, CDP apagado, pestañas = página interna):

| Escenario (reposo) | Procesos | WS | Privada | CPU (% total 12 hilos) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| WebView2 · 1 pestaña inicio | 7 | 327 MiB | 160 MiB | 0,11 % | 0,01 |
| WebView2 · 3 pestañas inicio (2 ocultas) | 9 | 439 MiB | 232 MiB | 0,05 % | 0,01 |

Cada pestaña oculta extra en la página interna añade **~1 renderer (proceso), ~56 MiB WS y
~36 MiB privada** (2 renderers extra: 53+52 MiB WS; GPU +~31 MiB privada; browser +4 MiB).
En este primer corte no había suspensión/descarte de pestañas ocultas (ver abajo).

Límites y siguientes pasos de esta iteración:
1. Sin menú/arrastrar pestañas, overflow horizontal, favicons/spinner ni restauración de
   sesión.
2. Barra GDI sin `WM_DPICHANGED`; temas claro/oscuro fijos y alto 34 DIP.
3. Medir la misma matriz de pestañas contra CEF en Windows (1/3/5 pestañas inicio y webs
   reales) y probar suspensión/descarte de WebView2 inactivas.
4. Validar DRM/Widevine, login real y la matriz S3 antes de decidir si merece canal opcional.

## Avance 2026-12-23 (2) — suspensión de pestañas ocultas y `window.open` en pestaña nueva

Mismo crate release; el binario pasa a **459 776 B** (~449 KB, +19 KB sobre el corte
anterior por la lógica de suspensión y popups). Al ocultar una pestaña que ya estuvo activa
se aplica, en este orden:

1. `ICoreWebView2Controller::SetIsVisible(false)` y `ICoreWebView2Controller::IsVisible`
   conceptualmente oculta la vista.
2. `ICoreWebView2_19::SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW)`
   con lectura de verificación (`readback=1` en el runtime 159); al reactivar se pone
   `NORMAL` (`readback=0`).
3. `ICoreWebView2_3::TrySuspend` (completado con `TrySuspendCompletedHandler`, se registra
   `SUSPEND_DONE completed=true` y se comprueba `ICoreWebView2_3::IsSuspended`).

Al activar una pestaña suspendida se llama primero a `ICoreWebView2_3::Resume()`
(`suspended_after=false`), se devuelve el nivel de memoria a `NORMAL`, se hace visible, se
restaura el foco y se comprueba con `F5` que la página reanudada sigue navegando. Las
pestañas nuevas abiertas en segundo plano (`--tab`) no se suspenden hasta que se cambia de
pestaña por primera vez (así cargan su URL). Flag `--no-suspend` para A/B y depuración; log
`SUSPEND_SETTING enabled=...`.

`NewWindowRequested` / `window.open`: ahora responde `SetHandled(true)`, encola la URL en
`PENDING_POPUPS` y publica `WM_APP_NEW_TAB_URL`; el bucle abre una pestaña nueva activa
(`POPUP_NEW_TAB [tN]` → `POPUP_OPEN_TAB` → `TAB_CREATE`/`TAB_READY`) y suspende la anterior.
Probado con CDP `Runtime.evaluate("window.open('data:text/html,<title>PopupTab</title>…')")`:
creó `t4`, `TITLE [t4] PopupTab`, `NAV_DONE success=true`.

Medición con `bench.ps1` (release, perfil temporal nuevo, ventana real 1582×942, 8 s tras 4 s
de reposo, CDP apagado, pestañas = página interna creadas con clic en `+`):

| Escenario (reposo) | Procesos | WS | Privada | CPU (% total 12 hilos) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| 1 pestaña (normal) | 7 | 328 MiB | 159 MiB | 0,18 % | 0,02 |
| 3 pestañas, `--no-suspend` (2 ocultas activas) | 9 | 444 MiB | 237 MiB | 0,07 % | 0,01 |
| 3 pestañas, con suspensión (2 ocultas suspendidas) | 9 | **378 MiB** | 244 MiB | 0,03 % | ~0,00 |

Δ con 2 pestañas ocultas suspendidas frente a no suspendidas: **−66 MiB WS (−15 %)**; los
dos renderers suspendidos bajan de ~53 MiB WS cada uno a 15–16 MiB WS. **No baja el número
de procesos** (siguen 9: los renderers no se matan) y la memoria privada queda igual (~244
vs 237 MiB, dentro del ruido/overhead de `MemoryUsageTargetLevel LOW` y del muestreo): la
suspensión recorta sobre todo working set/renderizado, no libera commit privado. El
renderer activo sigue en ~54 MiB WS / 21 MiB privada. `TrySuspend` tarda ~5–15 ms según log;
cambiar de pestaña y recargar `F5` tras `Resume` funciona, y cerrar la activa reanuda la
oculta que queda. Cierre limpio: 0 procesos `jupiter-webview2-poc` y 0 `msedgewebview2`
del perfil tras cerrar la ventana.

Límites actuales de la suspensión:
- Solo se suspenden pestañas ocultas que ya fueron activas; las `--tab` iniciales cargan
  completas hasta el primer cambio. No se suspende la pestaña activa.
- No hay descarte completo (destruir el controller y recrearlo al volver): suspender mantiene
  renderer y commit privado. Siguiente paso si se quiere bajar más: probar descarte/recarga
  al reactivar (perdiendo estado JS/scroll) o hibernación con snapshot.
- Si `TrySuspend` devuelve `completed=false` (p. ej. diálogo/DevTools/descarga activos) la
  pestaña sigue viva y se registra `SUSPEND [tN] suspended=false`; se reintenta en el
  siguiente cambio.
- `MemoryUsageTargetLevel LOW` depende de `ICoreWebView2_19`; si el runtime no lo expone se
  registra `MEM_LEVEL_UNAVAILABLE` y se continúa con `TrySuspend`.

## Avance 2026-12-28 — descarte completo de pestañas ocultas (`--tab-mode discard`)

Se añade modo de ciclo de vida por flag `--tab-mode hide|discard` (por defecto `hide`, el
comportamiento anterior de `SetIsVisible(false)` + `TrySuspend`/`MemoryUsageTargetLevel LOW`).
En `discard`, al ocultar una pestaña que ya fue activa:

- Se toma su `ICoreWebView2Controller`/`ICoreWebView2`, se llama a `controller.Close()` y se
  sueltan las referencias (`DISCARD [tN] oculta`). El `Tab` queda como metadato con `id`,
  `title`, `url` y `controller=None`; el proceso renderer asociado termina.
- La URL se mantiene al día no solo en `NavigationStarting`, sino con `SourceChanged`
  (`SOURCE [tN]`), y la URL inicial se guarda ya en `Tab.url` desde la creación.
- Al volver a la pestaña, `apply_layout` detecta `controller=None` y recrea controller y
  WebView2 con el mismo `id` (`TAB_RESTORE [tN] url=...`), reengancha todos los handlers
  (script de inicio, bloqueador, título, `SourceChanged`, `NavigationCompleted`,
  `NewWindowRequested`, atajos) y navega a la URL guardada (`TAB_RESTORED`, `NAV_DONE`).
  El título guardado se conserva en la barra hasta que llega el nuevo `DocumentTitleChanged`.
- Cerrar la pestaña activa con las demás descartadas reanuda la siguiente recreándola; cerrar
  la última cierra la ventana. Las pestañas `--tab` iniciales (nunca activadas) siguen cargando
  completas hasta el primer cambio de pestaña. En modo `discard`, `--no-suspend` no aplica.

Prueba funcional (solo clics por `PostMessage` y CDP; sin controlar el foco de otras
ventanas): arranque con `--url https://example.com/` (t1), dos clics en `+` (t2/t3), clic en
t1 → `TAB_RESTORE [t1] url=https://example.com/`, `TITLE [t1] Example Domain`,
`NAV_DONE [t1] success=true` y `DISCARD [t3]`; alternar t1↔t2 varias veces; `window.open`
desde CDP creó `t4` con título `Popup` y descartó `t1`; cerrar t4→t3, t3→t2, t2→t1 y t1 cerró
la ventana (`LAST_TAB_CLOSED`, `EXIT`) con **0** `msedgewebview2.exe` restantes del perfil.
Durante todo el ciclo `/json/list` de CDP muestra solo la pestaña activa (1 target): los
controllers ocultos ya no existen. Release actual: **474 624 B** (~463 KB).

Medición en reposo (`bench.ps1`, release, perfil temporal nuevo, ventana real, 8 s tras 4 s de
reposo, CDP apagado, pestañas = página interna abiertas con clic en `+`; 1 pestaña no tiene
pestañas ocultas, así que `hide` y `discard` coinciden):

| Escenario (reposo) | Procesos | WS | Privada | CPU (% total 12 hilos) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| 1 pestaña | 7 | 335 MiB | 161 MiB | 0,05 % | 0,01 |
| 3 pestañas · `hide` (2 ocultas suspendidas) | 9 | 401 MiB | 246 MiB | 0,39 % | 0,05 |
| 3 pestañas · `discard` (2 ocultas descartadas) | **7** | **338 MiB** | **164 MiB** | 0,03 % | ~0,00 |
| 5 pestañas · `hide` (4 ocultas suspendidas) | 11 | 428 MiB | 317 MiB | 0,05 % | 0,01 |
| 5 pestañas · `discard` (4 ocultas descartadas) | **7** | **338 MiB** | **167 MiB** | 0 % | 0,00 |

Resumen: con `discard` la memoria y procesos quedan planos (~1 pestaña: 7 procesos, ~338 MiB
WS, ~165 MiB privada) aunque haya 3 o 5 pestañas; frente a `hide`, con 3 pestañas ahorra
2 procesos / 63 MiB WS / 82 MiB privada y con 5 pestañas 4 procesos / 90 MiB WS / 150 MiB
privada. En `hide` cada pestaña oculta suspendida añade ~1 renderer y ~+25–45 MiB WS y
~+39–52 MiB privada (los renderers suspendidos retienen ~20 MiB privados cada uno). El coste
de `discard`: al volver se recarga la página (~0,1–0,3 s en `example.com`/página interna en el
log; se pierde scroll, estado JS, formularios e historial atrás/adelante, y no hay caché de
pestaña hibernada).

Comparación con CEF en esta máquina: no se midieron 3/5 pestañas contra el `.exe` de Jupiter
CEF porque la app no tiene un modo CLI/harness para abrir N pestañas y habría que controlar
la ventana real del escritorio (prohibido por `AGENTS.md`); queda como referencia externa:
CEF Windows 1 pestaña nueva = **5 procesos / 307 MiB WS / 198 MiB privada** (misma máquina,
medición 2026-12-21 de `REPORT.md`), y CEF Linux/Xvfb S1 3 pestañas vivas = 9 procesos /
503,7 MiB PSS / 338,9 MiB privada (`docs/BENCHMARK.md`, otro SO/entorno). Aun con `discard`,
WebView2 sigue en **7 procesos y ~338 MiB WS** con 1 pestaña activa frente a 5 / 307 MiB de
CEF Windows: no cumple la puerta de ≥30 % menos RAM/procesos; el descarte sí hace que el
coste marginal por pestaña sea casi nulo.

Límites de `discard` y siguientes pasos:
- Pierde estado vivo de la pestaña (scroll, DOM/JS, formularios sin enviar, historial
  atrás/adelante y sesión de página); solo restaura la URL actual. Para producto haría falta
  snapshot/scroll/form state o un modo híbrido (mantener N activas y descartar el resto).
- El trabajo de recrear controller/navegar es síncrono para el cambio de pestaña (~100–300 ms
  medidos en log local); se podría solapar con un splash/miniatura o hacer un pool.
- No se descartan las pestañas `--tab` iniciales hasta el primer cambio; no hay umbral por
  memoria/tiempo ni botón de "hibernar todas".
- Siguiente: medir con webs reales (YouTube/GitHub) y CEF multi-pestaña vía harness aislado;
  probar restauración de formulario/scroll si se quiere UX sin pérdida.

## Decisión y siguientes pasos

**No se promociona a backend principal de Windows ni se mergea a `master`.** La puerta pedía
≥30 % menos RAM/PSS y procesos que CEF en la misma máquina: en reposo la PoC usa 7 procesos y
327 MiB WS frente a 5 / 307 MiB de CEF, y en 4K60 gasta 0,42 vs 0,24 de un núcleo. Sí gana
claramente en **tamaño de distribución** (409 KB vs 435 MB), **arranque** (~1 s menos) y
**códecs/medios** (H.264/AAC y VP9/AV1 con `powerEfficient=true`, que el build oficial de CEF
no ofrece), y reduce ~26 % la memoria privada en 4K.

Se queda como **laboratorio Windows** (posible «modo ligero» o backend opcional futuro si se
acepta el runtime de Edge y se valida una matriz más amplia). Si se continúa:

1. Reutilizar `jupiter-core` (`config`/`page_state`) y `adblock-rust` en `WebResourceRequested`
   en vez de la lista de bloqueo mínima de la PoC; perfil y ajustes en `<data_dir>`.
2. Probar flags de rendimiento en `CoreWebView2EnvironmentOptions` (p. ej.
   `--disable-direct-composition`, límites de procesos/GPU) para ver si baja el 0,42 núcleo en
   4K sin romper hardware decode.
3. Añadir chrome/tabs nativas (avances 2026-12-23 y 2026-12-28: multipestaña con barra GDI,
   atajos, suspensión y descarte completo `--tab-mode discard` ya en la PoC) y medir arranque/
   memoria con varias pestañas, formularios/login reales, DRM/Widevine y política de
   actualizaciones del runtime Edge.
4. Repetir la matriz S3 (10 webs representativas) y decidir si merece un canal opcional; no
   sustituye a CEF en Linux ni es Rust puro (Blink/V8/Edge).
