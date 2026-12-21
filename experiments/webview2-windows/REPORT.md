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
  redirige a la misma vista (`POPUP_SAME_TAB`).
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
3. Añadir chrome/tabs nativas (o evaluar pestañas WebView2) y medir arranque/memoria con
   varias pestañas, formularios/login reales, DRM/Widevine y política de actualizaciones del
   runtime Edge.
4. Repetir la matriz S3 (10 webs representativas) y decidir si merece un canal opcional; no
   sustituye a CEF en Linux ni es Rust puro (Blink/V8/Edge).
