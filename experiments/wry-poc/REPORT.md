# Informe — PoC `wry` + `tao` para Jupiter

Fecha: 23-dic-2026 · Rama `experiments/wry-tauri` (worktree `jupiter-rs-experiments\wry`).
Todo lo medido es en **Windows 10/11 x64**, release, con la PC en uso normal (16 GB RAM).

## 1. Versiones investigadas y usadas

Consulta a crates.io (23-dic-2026): última estable **`wry` 0.58.2** (26-nov-2026) y
**`tao` 0.38.0** (24-nov-2026). `Cargo.lock` fija: `wry 0.58.2`, `tao 0.38.0`,
`gtk 0.19.0` (Linux), `webkit2gtk 3.1.0` (Linux), `webview2-com 0.39.1` (Windows).
`wry` se usa con la feature `devtools` (necesaria para `open_devtools()` en release).

`wry` 0.58 monta el webview con `WebViewBuilder::build_as_child(&window)` en Windows
(ventana hija del HWND de `tao`) y con `WebViewBuilderExtUnix::build_gtk(&gtk::Fixed)`
en Linux. `WebContext::new(Some(dir))` fija el directorio de datos; un mismo contexto
se comparte entre todas las WebViews.

## 2. Compilación en Windows

- **Resultado: compila y ejecuta.** `scripts\build.cmd build --release --manifest-path
  experiments\wry-poc\Cargo.toml` con `CARGO_BUILD_JOBS=2`, sin CEF ni CMake/Ninja.
- **Tamaño del `.exe` release** (opt-level `s`, LTO thin, strip): **569.856 bytes
  (≈ 557 KB / 0,56 MB)**. No incluye el runtime WebView2: usa el instalado en el
  sistema.
- Tiempo de compilación: la primera compilación (dependencias + crate) terminó dentro
  de la sesión pero no se cronometró con precisión; recompilar solo el crate tras
  cambios tardó **10,6–11,8 s**. No se hizo `cargo clean` para medir el total desde cero.
- La build se hizo con el `rustc 1.100.1` del entorno MSVC que prepara `scripts\build.cmd`.

## 3. Arranque, cierre y funcionamiento medidos

`jupiter-wry-poc.exe --smoke` autocierra a los 3,8 s y loguea por stderr. Tres
ejecuciones con la página de inicio interna y una con `https://example.com`:

| Ejecución | Ventana `tao` | Barra (chrome) lista | 1ª carga de contenido | 3 WebViews creadas | Salida limpia |
|---|---:|---:|---:|---:|---:|
| Inicio local #1 | 42,2 ms | 414,4 ms | 474,1 ms | 499,4 ms | 4356,6 ms (autocierre 4308,0) |
| Inicio local #2 | 36,8 ms | 370,9 ms | 429,6 ms | 457,4 ms | 4286,9 ms (autocierre 4258,0) |
| Inicio local #3 | 27,1 ms | 389,5 ms | 455,7 ms | 482,3 ms | 4308,0 ms (autocierre 4282,8) |
| Remoto `example.com` | 29,0 ms | 389,1 ms | **733,8 ms** | 477,4 ms | 4309,6 ms (autocierre 4277,9) |

Lectura:

- La ventana nativa aparece en **~30–45 ms**; WebView2 tarda **~370–440 ms** en tener
  la barra lista y **~430–520 ms** la primera página local (la carga remota a
  `example.com` fue **734 ms**, incluye red/TLS).
- Cierre limpio: **~25–49 ms** desde `ControlFlow::Exit` hasta fin del proceso.
  Tras cerrar se comprobó que **no quedan procesos** `jupiter-wry-poc` ni
  `msedgewebview2.exe` con el perfil de la PoC; el total de `msedgewebview2` del
  sistema volvió al valor previo (13, de otras apps).
- La captura `docs/captura-windows.png` valida el render: barra con 2 pestañas, URL y
  botones; página de inicio; WebView2 hijo escalado correctamente a 125 % de DPI.
- No se hizo prueba manual interactiva de todos los atajos (F5, F12/DevTools, cambio
  de pestaña, URL bar); el código existe y compila, pero conviene probarlos a mano.

## 4. Memoria (a los ~2,5 s de arrancada, 3 WebViews: barra + 2 pestañas, una oculta)

Árbol de procesos medido con `Win32_Process` (WorkingSet y PrivatePageCount):

| Proceso | Working Set |
|---|---:|
| `jupiter-wry-poc.exe` | 20,2 MB |
| `conhost.exe` (consola de la prueba) | 10,1 MB |
| 8 × `msedgewebview2.exe` (browser, gpu, renderers, utility…) | 384,8 MB (99,8 / 72,8 / 51,7 / 49,9 / 46,5 / 34,2 / 20,1 / 9,8) |
| **Total** | **415,2 MB WS · 208,8 MB privado** |

- Es **una sola muestra** (no promedio); en uso real fluctúa.
- Sin el `conhost` de la prueba serían ~405 MB WS.
- Clave: **3 WebViews = 8 procesos de WebView2**. La pestaña oculta con
  `set_visible(false)` **sigue consumiendo** (~50 MB WS su renderer). `wry` no tiene
  descarte de pestañas: Memory Saver habría que implementarlo destruyendo y
  recreando la WebView (con pérdida de estado JS).
- No se comparó en igualdad de condiciones con el Jupiter CEF actual (no se ejecutó
  el binario principal para no cargar la PC); como referencia, el README de Jupiter
  reporta instalador Windows 144,7 MB, portable 199 MB, Linux 388 MB: ahí el runtime
  CEF va empaquetado, aquí se usa el runtime del sistema.

## 5. Comparación: wry vs Tauri vs WebView2 crudo vs CEF

| Criterio | **wry** (esta PoC) | **Tauri v2** | **WebView2 crudo** (COM/WinRT) | **CEF** (Jupiter actual) |
|---|---|---|---|---|
| Qué es | Capa Rust fina sobre WebView2 (Win), WebKitGTK (Linux), WKWebView (mac) | Framework de apps sobre `wry`/`tao` (+ CLIs, IPC, plugins) | Control Edge embebido usando `webview2-com` directo | Chromium completo embebido, controlado por Rust |
| Peso del binario | **~0,56 MB** de exe | Unos pocos MB de exe | ~0,3–1 MB de exe | 144,7 MB instalador / 199 MB portable / 388 MB Linux |
| Runtime | WebView2 Runtime del sistema (Win) / WebKitGTK+GTK del sistema (Linux) | Igual que wry | WebView2 Runtime | CEF empaquetado (~150–380 MB) |
| Motor / actualización | Edge Evergreen en Windows; WebKitGTK varía por distro | Igual | Edge Evergreen | Versión fijada por nosotros (cef 158.1.1) |
| Arranque | ~0,45–0,52 s local (medido) | Similar + capa app | Similar | Mayor por runtime propio (no medido aquí) |
| Memoria | 415 MB WS con 3 WebViews / 2 pestañas | Similar (usa wry) | Similar (mismo motor) | Depende de runtime + pestañas; controlable con Memory Saver |
| Multipestaña | Sí: una WebView hija por pestaña; ocultar no libera | Igual; hay que gestionarla a mano | Sí, varios controllers | Sí, `BrowserView` por pestaña + paginación a disco |
| UI de barra | No hay widgets en `tao`/`wry`: HTML (como esta PoC) o toolkit nativo aparte | HTML del frontend Tauri | Win32/WinUI propia | CEF Views (UI nativa propia) |
| Adblock / interceptar red | **No** en `wry`; bajar a WebView2 COM en Win y a WebKitGTK en Linux (dos códigos) | Plugins/HTTP propio o igual que wry | `WebResourceRequested` (solo Windows) | `CefRequestHandler`/`CefResourceRequestHandler` único, cross-platform |
| Códecs / DRM | WebView2: códecs de Edge; **sin Widevine** (DRM tipo Netflix no estándar). WebKitGTK: según GStreamer del sistema (H.264/AAC suelen faltar) | Igual | Igual que wry en Windows | Controlable al compilar CEF (propietary codecs) |
| Empaquetado / despliegue | Exe mínimo; en Win depende de WebView2 Runtime; en Linux dependencias GTK3/WebKitGTK | Bundler propio (MSI/NSIS/deb/AppImage) con dependencias | Solo Windows | Autocontenido, runtime propio |
| Toolkits por SO | Windows: Win32/WebView2 · Linux: GTK3/WebKitGTK · mac: Cocoa/WKWebView | Igual | Win32/WinUI | CEF Views (misma API en Win/Linux/mac) |
| Madurez / riesgo | wry 0.58 activo (Tauri); API joven y cambios frecuentes; Linux de este PoC sin validar | Más baterías incluidas (plugins, updater, tray, menús) | APIs COM de bajo nivel, más trabajo | Proyecto grande y pesado, pero es lo que Jupiter ya tiene funcionando |

## 6. Limitaciones encontradas / honestidad

- **Windows validado; Linux no**. El camino Linux (`gtk::Fixed` + `build_gtk`, con
  `gtk 0.19` y `webkit2gtk 3.x`) está escrito según la API de `wry` 0.58 y resuelto
  en `Cargo.lock`, pero no se compiló ni ejecutó: puede requerir ajustes de versiones
  de paquetes del sistema (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`) o del código de
  montaje. Hay que validarlo en una máquina Linux antes de sacar conclusiones.
- **Dos motores, dos comportamientos**: WebView2 (Chromium) en Windows y WebKitGTK en
  Linux. Cualquier cosa fina (atajos, foco, IPC en iframes, códecs, filtros de red,
  CSS/JS moderno) se comporta distinto por SO, y el código específico de red/DevTools
  también. En CEF lo sería una vez.
- **DRM**: WebView2 no trae Widevine; servicios de streaming con DRM no funcionan de
  forma estándar. En WebKitGTK el soporte multimedia depende de plugins GStreamer
  instalados. CEF al menos permite decidir el build de códecs.
- **Adblock/Escudos**: `wry` no ofrece intercepción de red genérica como CEF; el
  bloqueo actual de Jupiter (`adblock-rust` enganchado en `ResourceRequestHandler`,
  inyección en YouTube, snapshot de Memory Saver) no se traslada directo.
- **Multipestaña**: funciona con WebViews hijas, pero cada pestaña cuesta procesos y
  RAM y no hay descarte automático. Además `tao` no trae widgets: la barra de la PoC
  es una WebView HTML extra, no UI nativa Win32/GTK.
- **Atajos**: el HWND de WebView2 no siempre manda el teclado al bucle de `tao`; se
  resolvió inyectando un listener JS + IPC. Es un parche que habría que replicar y
  revisar en WebKitGTK.
- **DevTools**: compilado con feature `devtools` y `with_devtools(true)`; no se abrió
  la ventana de DevTools interactivamente en la prueba automática.
- **WebView2 Runtime**: en Windows 11/10 actualizado está; para equipos sin él o sin
  internet hay que distribuir bootstrapper o Fixed Version Runtime (~100+ MB), lo que
  come parte de la ventaja de tamaño.

## 7. Recomendación

**No migrar el navegador Jupiter de CEF a wry/Tauri como reemplazo directo.** Para un
navegador completo (pestañas, Escudos/adblock, Memory Saver, DRM/códecs, historial,
descargas, atajos, UI nativa ya hecha) `wry` obligaría a reimplementar en dos motores
y dos SO cosas que hoy CEF resuelve en un solo código, y cambiaría CEF (autocontenido)
por dependencias del sistema (WebView2/WebKitGTK) con códecs y DRM más pobres.

**Sí vale la pena acotado** como tecnología para un **shell ligero** o herramienta
aparte: el exe es de **~0,56 MB**, arranca en **~0,5 s** y montar 2 pestañas con barra
funcionó en Windows en una tarde. Si se quiere seguir, los siguientes pasos serían,
en orden: (1) compilar y ejecutar esta PoC en Linux con WebKitGTK; (2) medir memoria de
10 pestañas y el coste de destruir/recrear WebViews; (3) probar `WebResourceRequested`
vía `webview2-com` para ver si un adblock decente es viable en Windows; (4) recién
entonces evaluar Tauri (plugins, updater, empaquetado) frente a CEF para una app
concreta, no para el navegador entero.
