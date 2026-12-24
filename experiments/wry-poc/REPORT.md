# Informe — PoC `wry` + `tao` para Jupiter

Fecha: 23-dic-2026 · Rama `experiments/wry-tauri` (worktree `jupiter-rs-experiments\wry`).
Todo lo medido es en **Windows 10/11 x64**, release, con la PC en uso normal (16 GB RAM).

## 1. Versiones investigadas y usadas

Consulta a crates.io (23-dic-2026): última estable **`wry` 0.58.2** (26-nov-2026),
**`tao` 0.38.0** (24-nov-2026) y **`tauri` 2.13.1** (existe `3.0.0-alpha.7`).
`Cargo.lock` fija: `wry 0.58.2`, `tao 0.38.0`, `gtk 0.19.0` (Linux),
`webkit2gtk 3.1.0` (Linux), `webview2-com 0.39.1` (Windows). `wry` usa la feature
`devtools` (necesaria para `open_devtools()` en release).

`wry` 0.58 monta el webview con `WebViewBuilder::build_as_child(&window)` en Windows
(ventana hija del HWND de `tao`) y con `WebViewBuilderExtUnix::build_gtk(&gtk::Fixed)`
en Linux. `WebContext::new(Some(dir))` fija el directorio de datos; un mismo contexto
se comparte entre todas las WebViews.

## 2. Compilación en Windows

- **Resultado: compila y ejecuta.** `scripts\build.cmd build --release --manifest-path
  experiments\wry-poc\Cargo.toml` con `CARGO_BUILD_JOBS=2`, sin CEF ni CMake/Ninja.
- **Tamaño del `.exe` release** (opt-level `s`, LTO thin, strip): **569.856 bytes
  (≈ 557 KB / 0,56 MB)**. No incluye el runtime WebView2: usa el del sistema.
- Tiempo: la primera compilación (dependencias + crate) no se cronometró con precisión;
  recompilar solo el crate tras cambios tardó **10,6–15,1 s**. No se hizo `cargo clean`.
- Rust `1.100.1` del entorno MSVC que prepara `scripts\build.cmd`.

## 3. Arranque, cierre y funcionamiento (v1 + N pestañas)

`--smoke` / `--close-after-ms N` autocierran y loguean por stderr. Primeras mediciones
con página de inicio interna (v1, 2 pestañas):

| Ejecución | Ventana `tao` | Barra lista | 1ª carga de contenido | 3 WebViews creadas | Salida limpia |
|---|---:|---:|---:|---:|---:|
| Inicio local #1 | 42,2 ms | 414,4 ms | 474,1 ms | 499,4 ms | 4356,6 ms (autocierre 4308,0) |
| Inicio local #2 | 36,8 ms | 370,9 ms | 429,6 ms | 457,4 ms | 4286,9 ms (autocierre 4258,0) |
| Inicio local #3 | 27,1 ms | 389,5 ms | 455,7 ms | 482,3 ms | 4308,0 ms (autocierre 4282,8) |
| Remoto `example.com` | 29,0 ms | 389,1 ms | **733,8 ms** | 477,4 ms | 4309,6 ms (autocierre 4277,9) |

Con las fixtures locales nuevas (`--tabs N`, 500 tarjetas, sin red), en tres lanzamientos
sueltos (uno por N, con ruido de arranque de la máquina):

| `--tabs` | Ventana | Barra lista | 1ª carga de contenido | N WebViews + barra creadas | Cierre limpio tras autocierre |
|---:|---:|---:|---:|---:|---:|
| 1 | 89,6 ms | 636,6 ms | 774,1 ms | 705,8 ms | ~30 ms |
| 3 | 176,8 ms | 813,0 ms | 972,4 ms | 1108,5 ms | ~30 ms |
| 5 | 49,3 ms | 756,9 ms | 925,6 ms | 1352,8 ms | ~30 ms |

Lectura:

- La ventana nativa aparece en **~30–180 ms**; WebView2 tarda **~0,4–0,8 s** en tener la
  barra lista y la primera página. Con 5 pestañas el alta completa fue **~1,16–1,38 s**
  (crear 6 WebViews en secuencia). `example.com` remoto cargó en **734 ms**.
- Cierre limpio: **~25–49 ms** desde `ControlFlow::Exit` hasta fin del proceso; no
  quedan `jupiter-wry-poc` ni `msedgewebview2.exe` con el perfil de la PoC.
- La captura `docs/captura-windows.png` valida el render con **5 pestañas fixture**,
  barra dinámica, URL y WebView2 hijo escalado a 125 % de DPI.
- No se hizo prueba manual interactiva de todos los atajos (F5, F12/DevTools, clic en
  pestañas); sí se validó automáticamente el cambio de pestaña con `--cycle-tabs`.

## 4. Avance 2: N pestañas, memoria y descarte de pestañas ocultas

### Cómo se mide

- Fixture local determinista (`fixture_html()` en `src/main.rs`): 500 tarjetas,
  `about:poc-fixture-N`, sin red; se carga con `with_html` (salvo que se pase URL).
- `--tabs N` crea N pestañas (1..9) en el mismo `WebContext` y perfil temporal.
- `--policy hide`: pestañas inactivas ocultas con `set_visible(false)`, vivas.
- `--policy discard`: a los 1,6 s (`--discard-delay-ms`) se hace `drop` de las N−1
  WebViews ocultas; al activar una pestaña se recrea su WebView con el spec guardado.
  Al cambiar de pestaña, la saliente se oculta y se libera; la entrante se recrea.
- `scripts/medir-memoria.ps1`: lanza la PoC con perfil único, a los `SampleMs` recorre
  el árbol de procesos (`Win32_Process`), suma Working Set (≈RSS en Windows) y
  `PrivatePageCount` (privada), cuenta `msedgewebview2.exe`, espera el cierre y
  verifica que no queden procesos del perfil.
- Muestreo: **`SampleMs=4200`, `CloseMs=5200`** (el descarte inicial ocurre ~2,2–2,8 s
  desde el lanzamiento; la muestra queda ~1,4 s después del descarte). Una ejecución
  por celda; los valores fluctúan ±10–15 MB entre corridas.

### Resultados (Working Set / privada / procesos)

| Pestañas | Política | Procs árbol | `msedgewebview2` | Working Set | Privada | `poc.exe` WS | WebView2 WS | conhost |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | hide | 10* | 7 | 413,4 MB | 221,7 MB | 20,2 MB | 370,0 MB | 10 MB |
| 3 | hide | 11 | 9 | 515,3 MB | 280,1 MB | 20,2 MB | 485,1 MB | 10 MB |
| 5 | hide | 13 | 11 | **631,8 MB** | **342,3 MB** | 20,3 MB | 601,5 MB | 10 MB |
| 1 | discard | 9 | 7 | 397,4 MB | 214,0 MB | 20,2 MB | 367,1 MB | 10 MB |
| 3 | discard | 9 | 7 | 407,1 MB | 228,1 MB | 20,4 MB | 376,7 MB | 10 MB |
| 5 | discard | 9 | 7 | **408,5 MB** | **226,0 MB** | 20,4 MB | 378,0 MB | 10 MB |

\* En la muestra de 1 pestaña `hide` apareció un proceso hijo auxiliar transitorio de
~13 MB (además de `poc`, `conhost` y los 7 de WebView2); en las demás el árbol fue
`poc` + `conhost` + `msedgewebview2`. El `conhost` (~10 MB) es de la consola de prueba;
sin él, restar ~10 MB a los totales.

### Qué significan los números

- Con `hide`, cada pestaña adicional oculta cuesta **~51–58 MB de Working Set** y
  **~29–31 MB privados**, más 2 procesos `msedgewebview2` (paso 1→3: +102 MB WS /
  +58 MB priv.; paso 3→5: +116 MB WS / +62 MB priv.). Con 5 pestañas se llega a
  **632 MB WS / 342 MB privada** y **13 procesos** (1 exe + conhost + 11 WebView2).
- Con `discard`, 1, 3 y 5 pestañas quedan prácticamente iguales: **397–409 MB WS /
  214–228 MB privada** y **7 WebView2** (solo siguen vivos barra + pestaña activa).
  Ahorro con 5 pestañas frente a `hide`: **223,3 MB WS (35 %)** y **116,3 MB privada
  (34 %)**, 4 procesos WebView2 menos. Con 3 pestañas: 108,2 MB WS / 52,0 MB privada.
- **La liberación es asíncrona**: en una muestra más temprana a los 2,8 s (≈0,6 s
  después de soltar las WebViews) con 5 pestañas `discard` aún había 8 procesos
  WebView2 y 461,8 MB WS; a los ~1,4 s posteriores ya eran 7 procesos y 408,5 MB.
  Los `msedgewebview2.exe` tardan ~1 s o más en terminar tras el `drop` de su WebView;
  el script espera hasta 3 s tras el cierre para comprobar que no queden restos (0 en
  todas las corridas).
- **Recreación validada**: `--tabs 5 --policy discard --cycle-tabs --close-after-ms 8000`
  descartó las pestañas 2–5 al inicio y luego recorrió 2→3→4→5→1 recreando cada
  WebView nueva (`pestaña N recreada`, `pestaña activa -> N`), con la anterior
  descartada al ocultar; salida limpia y 0 procesos restantes. Cambios cada 650 ms
  (`--cycle-ms`) aguantaron sin fallos.
- **Coste del descarte**: al recrear se pierde estado JS/scroll/ formularios y hay que
  recargar la URL (en fixtures locales la recarga es inmediata; en páginas reales
  habría que medir latencia y red). El descarte inicial solo toca pestañas ocultas;
  la activa nunca se descarta. En `discard` el `set_bounds`/`set_visible` no aplica a
  pestañas sin WebView y el resize solo recorre las vivas.

## 5. wry directo vs Tauri (sin compilar Tauri en esta sesión)

No se construyó una app Tauri mínima: habría que añadir `tauri` + `tauri-build` +
`tauri-codegen` + runtime async/IPC y su bundler, con una compilación bastante más
pesada, y **el motor y la memoria por pestaña serían los mismos** (Tauri 2 usa `wry`
y `tao` por debajo). Queda como siguiente paso si se quiere medir el delta exacto de
tamaño/arranque/empaquetado. Lo que aporta cada capa:

| | **wry + tao directo (esta PoC)** | **Tauri 2** |
|---|---|---|
| Núcleo | WebView2 / WebKitGTK + ventana nativa | Envuelve wry/tao |
| Tamaño binario | ~0,56 MB de exe | Exe más grande (runtime Tauri, IPC/serde, plugins) + runtime del sistema |
| Lo que ya trae | Solo WebView + ventana + eventos | CLI (`tauri dev/build`), IPC tipado y comandos, eventos/canales, plugins (dialog, fs, shell, updater, single-instance…), menús/tray, config de permisos/capabilities, bundler MSI/NSIS/deb/AppImage/dmg |
| UI | Tú eliges: HTML (como aquí), egui/iced/slint, o nativa por SO | Frontend web (HTML/JS/framework) + ventana nativa |
| Multipestaña / descarte | A mano (como esta PoC) | También a mano: Tauri no gestiona pestañas de navegador; habría que replicar `discard`/recreate y el IPC de la barra |
| Adblock / intercepción de red | No; bajar a WebView2 COM / WebKitGTK | Igual (mismos límites de wry; plugins/HTTP propio aparte) |
| Empaquetado Linux | Depende de WebKitGTK/GTK3 del sistema | Bundler (deb/AppImage/rpm) con esas dependencias del sistema |
| Cuándo conviene | PoC, shell mínimo, control total del proceso y tamaño | App de producto con updater, plugins, permisos, menús y empaquetado; ahorra meses de infraestructura |

Conclusión de esta comparación: para **medir el motor** (peso, arranque, memoria por
pestaña, descarte) `wry` directo es lo correcto y no añade ruido; si la PoC se
convirtiera en producto, Tauri evitaría rehacer empaquetado, updater, IPC y plugins,
pero no resolvería por sí solo multipestaña, adblock ni DRM.

## 6. Limitaciones encontradas / honestidad

- **Windows validado; Linux no**. El camino Linux (`gtk::Fixed` + `build_gtk`,
  `gtk 0.19` + `webkit2gtk 3.x`) está escrito según la API y resuelto en `Cargo.lock`,
  pero no se compiló ni ejecutó: validar en Linux antes de concluir.
- **Dos motores, dos comportamientos**: WebView2 (Chromium) en Windows y WebKitGTK en
  Linux; atajos, foco, IPC, códecs, filtros de red y CSS/JS varían por SO. CEF es un
  solo código.
- **Hallazgo de `with_html` en Windows**: una página cargada con `with_html`
  (`NavigateToString`) **no ejecuta sus `<script>` inline**. Los scripts inyectados con
  `with_initialization_script` sí (por eso `chrome.js` va inyectado; `window.setChrome`
  no existía con el `<script>` en `chrome.html`). Para páginas internas con JS hay que
  usar initialization scripts, protocolo custom o `load_url` a un recurso servido.
- **DRM/códecs**: WebView2 no trae Widevine (streaming con DRM no estándar) y hereda
  códecs de Edge; WebKitGTK depende de plugins GStreamer del sistema. CEF permite
  decidir el build de códecs.
- **Adblock/Escudos**: `wry` no ofrece intercepción de red genérica como CEF
  (`CefResourceRequestHandler`); habría que bajar a `webview2-com`
  (`WebResourceRequested`) en Windows y a WebKitGTK en Linux: dos implementaciones para
  el bloqueo de Jupiter (`adblock-rust`, YouTube, snapshot de Memory Saver).
- **Multipestaña**: funciona con WebViews hijas; `hide` gasta ~55 MB WS por pestaña
  oculta; `discard` recupera casi todo pero pierde estado JS y la liberación de
  procesos WebView2 tarda ~1 s+ en completarse. `tao` no trae widgets: la barra es otra
  WebView HTML.
- **Atajos**: el HWND de WebView2 no siempre manda teclado al bucle de `tao`; se
  resolvió con listener JS + IPC. Replicar y revisar en WebKitGTK.
- **DevTools**: compilado con feature `devtools` y `with_devtools(true)`; no se abrió
  la ventana interactivamente en la prueba automática.
- **WebView2 Runtime**: viene en Windows 11/10 actualizado; sin él o sin internet hay
  que distribuir bootstrapper o Fixed Version Runtime (~100+ MB).

## 7. Recomendación

**No migrar el navegador Jupiter completo de CEF a wry/Tauri como reemplazo directo.**
Pese a que el descarte de pestañas se puede emular y ahorra mucho (5 pestañas: 632→409
MB WS con `discard`), siguen en pie los costes estructurales: dos motores/plataformas,
adblock/intercepción de red a reimplementar por SO, DRM/códecs dependientes del sistema
y UI nativa/widgets a rehacer.

**Sí vale la pena acotado** para un shell ligero o herramienta aparte: exe de ~0,56 MB,
arranque ~0,5 s por pestaña, `discard` funcional y multi-pestaña real. Próximos pasos
si se sigue: (1) compilar/ejecutar la PoC en Linux con WebKitGTK; (2) medir `discard`
con páginas reales y latencia de recreación; (3) probar `WebResourceRequested` vía
`webview2-com` para un adblock mínimo; (4) si se piensa en producto, armar la app
Tauri mínima para medir binario/empaquetado; (5) recién entonces decidir frente a CEF
para una app concreta, no para el navegador entero.

## 6. Validación real en Linux (2026-12-24, Xvfb/llvmpipe)

Se compiló en **Linux Mint 22.2 x86_64** con Rust 1.100.1, `wry 0.58.2`, `tao 0.38.0`,
`gtk 0.19.0` y `webkit2gtk 3.1.0` contra WebKitGTK 2.52.6 + GTK 3.24.41 del sistema.
El entorno no tenía los headers `-dev` ni `sudo`; se usó un sysroot local extraído de
paquetes `.deb` con `PKG_CONFIG_PATH` (en una máquina normal basta con
`libgtk-3-dev` + `libwebkit2gtk-4.1-dev`). **Compila sin cambios en el código** y el
binario release pesa **923 504 B** (sin runtime WebKitGTK, que es del sistema).

Ejecución bajo Xvfb (`:99`, 1280×860, OpenGL llvmpipe, `HOME`/`XDG_RUNTIME_DIR`
temporales, `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1`, perfil `--profile` temporal):

### Arranque y navegación

| Prueba | Ventana | Ventana + barra + WebViews | Barra lista | 1ª carga | Cierre |
|---|---:|---:|---:|---:|---|
| `https://example.com` (2 pestañas, hide) | 179,1 ms | 291,8 ms | 749,7 ms | 938,4 ms | `rc=0`, limpio |
| 3 pestañas fixture, `discard` + `--cycle-tabs` | 188,6 ms | 276,2 ms | 737,5 ms | 842,4 ms | `rc=0`, limpio |
| Medición 1/3/5 (6 celdas) | 179–206 ms | 276–353 ms | 738–893 ms | 842–950 ms | `rc=0` en todas |

- `example.com` carga y el ciclo `discard` recrea pestañas 2 y 3 al activarlas
  (`pestaña N recreada`, `pestaña activa -> N`), igual que en Windows.
- Los `WebKitWebProcess` pueden tardar ~1–3 s en salir tras un cierre inmediato
  (`--close-after-ms`); a los 1 s de `app.wait()` el script contó **0 vivos** en todas
  las celdas y en la prueba manual no quedó ninguno a los 3 s.

### Memoria y CPU (`scripts/medir-memoria-linux.py`)

Muestra a los ~4,2 s del lanzamiento, CPU en ventana de 2 s (desde ~2,2 s), autocierre
a los 7 s; una corrida por celda (valores ±5–15 MiB entre corridas):

| Pestañas | Política | Procs árbol | WebKit* | PSS (MiB) | RSS sumado (MiB) | Privada (MiB) | CPU (% 1 núcleo) | Vivos tras cerrar |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | hide | 4 | 3 | 243,7 | 569,4 | 150,9 | 25,8 % | 0 |
| 1 | discard | 4 | 3 | 227,0 | 551,0 | 135,3 | 29,6 % | 0 |
| 3 | hide | 6 | 5 | 292,5 | 852,2 | 192,5 | 19,4 % | 0 |
| 3 | discard | 4 | 3 | 226,9 | 552,0 | 134,6 | 21,8 % | 0 |
| 5 | hide | 8 | 7 | 356,5 | 1153,9 | 251,8 | 19,9 % | 0 |
| 5 | discard | 4 | 3 | 227,0 | 552,3 | 134,6 | 23,8 % | 0 |

- El árbol incluye `jupiter-wry-poc` + 1 `WebKitNetworkProcess` + N `WebKitWebProcess`
  (uno de ellos es la barra HTML `chrome.html`; con 1 pestaña hay 2 WebKitWebProcess:
  barra + pestaña activa).
- **`hide`**: cada pestaña oculta añade ~1 `WebKitWebProcess` y ~+32–65 MiB PSS
  (1→3: +48,8; 3→5: +64,0); con 5 pestañas llega a 8 procesos / 356,5 MiB PSS /
  1153,9 MiB RSS.
- **`discard`**: 1, 3 y 5 pestañas quedan planas en **4 procesos / ~227 MiB PSS /
  ~552 MiB RSS**. Con 5 pestañas ahorra **129,5 MiB PSS (36 %)** y **601,6 MiB RSS**
  frente a `hide`, con 4 procesos menos; con 3 pestañas ahorra 65,6 MiB PSS (22 %).
- La celda de 1 pestaña `discard` (227,0) frente a `hide` (243,7) no implica descarte
  (no hay ocultas): es variación de carga/GC entre corridas.
- **CPU alto (~20–30 % de un núcleo) es de llvmpipe/Xvfb** (compositing software sin
  GPU); no es comparable con el 0,7 % de CEF en escritorio real. Faltan GPU real,
  VA-API y escritorio X11/Wayland.
- Comparación con la PoC WebKitGTK directa (`experiments/webkitgtk-linux`, misma
  máquina y Xvfb): fixture 3 procs / 186,4 MiB PSS; `wry` añade la barra HTML y su
  WebKitWebProcess → 4 procs / ~227 MiB PSS de base.

### Límites observados

- **EME/DRM:** la PoC WebKitGTK de esta misma máquina no expone
  `navigator.requestMediaKeySystemAccess` (ni Widevine ni ClearKey); `wry` usa el
  mismo motor, así que DRM queda fuera. H.264/AAC/VP9/AV1/HEVC sí están soportados vía
  plugins GStreamer del sistema (ver `experiments/webkitgtk-linux/RESULTADOS-LINUX.md`).
- **Adblock/intercepción:** `wry` no ofrece el mismo control de red que WebView2 COM o
  WebKitGTK directo; habría que bajar a la API del motor.
- **UI:** la barra es HTML en otra WebView (coste de 1 proceso y ~40 MiB PSS extra);
  para un navegador real habría que rehacer pestañas/atajos/permisos y el
  empaquetado depende de GTK3/WebKitGTK del sistema.
- **Sin captura Linux todavía** (solo logs; la captura existente es de Windows).

**Conclusión:** `wry` + `tao` funciona también en Linux y el patrón `discard`
(memoria plana con N pestañas) se reproduce igual que con WebView2 en Windows. La RAM
base es mayor que la PoC WebKitGTK directa por la barra HTML, pero mucho menor que CEF
en reposo. Sigue siendo laboratorio: sin DRM, sin adblock propio y sin paridad de
navegador; no se mergea a `master`.
