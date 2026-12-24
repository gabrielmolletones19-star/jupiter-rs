# Informe — PoC WebKitGTK/WPE en Linux (experimental, 2026-12-23)

Rama `experiments/webkitgtk-linux` (sin merge a `master`; basada en `master` `e3475ba`).
Crate `experiments/webkitgtk-linux` (`jupiter-webkitgtk-poc`, edición 2021,
`webkit2gtk = "=2.0.2"` + `gtk = "0.18"`).

> **Estado honesto: hipótesis + PoC lista para Linux, SIN compilar ni medir todavía.**
> Se escribió en Windows (Victus), donde no hay GTK3/WebKitGTK. La API se verificó
> leyendo el código fuente de los crates descargados (`webkit2gtk 2.0.2`,
> `gtk 0.18.2`, `gdk 0.18.2`, `glib 0.18.5`), el manifiesto y el `Cargo.lock` se
> generaron con Cargo y la sintaxis de `main.rs` se comprobó con `rustc` (sin enlazar
> crates); `rustfmt` no estaba instalado en el toolchain Windows, así que el formato es
> manual. **La compilación real, las mediciones y la matriz de webs quedan pendientes de
> que Gabriel lo pruebe en el ThinkPad X270 (Linux Mint Xfce, Intel HD 520, 4 hilos,
> 7,8 GiB)**. No hay conclusiones numéricas inventadas aquí.

## 1. Hipótesis

En Linux, CEF/Chromium es el grueso del peso de Jupiter Rust (≈435 MB de runtime CEF
oficial en Windows; en Linux se descarga al compilar y también es grande) y una fuente
importante de RAM/CPU. **WebKitGTK** usa un motor WebKit mantenido (el de Epiphany/GNOME
Web y de las apps Tauri en Linux) enlazado dinámicamente contra librerías del sistema
(`libwebkit2gtk-4.1`, GTK3, GStreamer) y multiproceso (`WebKitWebProcess`,
`WebKitNetworkProcess`).

Hipótesis a validar: para un navegador ligero en Linux, WebKitGTK podría dar:

1. **Distribución mucho menor** (binario de pocos MB + librerías del sistema, sin
   empaquetar Chromium/CEF).
2. **Menos RAM/procesos en reposo** que CEF, manteniendo YouTube y webs modernas
   aceptables.
3. **Códecs H.264/AAC vía GStreamer del sistema** sin depender de un build CEF con
   códecs propietarios, aunque con coste de dependencias y patentes.

Costes/sospechas que pueden tumbar la hipótesis: DRM/Widevine limitado, dependencia de
plugins GStreamer, diferencias de compatibilidad con webs que asumen Chromium, y sobre
todo **el coste de rehacer la UI nativa**: CEF Views no existe fuera de CEF.

## 2. Qué hace la PoC y qué se contrastó con el código fuente

`src/main.rs`:

| Pieza | API usada (verificada en `webkit2gtk 2.0.2`) |
|---|---|
| Ventana + shell | `gtk::init()`, `gtk::Window::new(WindowType::Toplevel)`, `add(&web_view)`, `show_all`, `maximize`, `fullscreen`/`unfullscreen`. |
| WebView + contexto | `WebView::new_with_context_and_user_content_manager(&context, &ucm)` (`WebViewExtManual`), `web_view.settings()`. |
| Perfil | Temporal: `WebContext::new_ephemeral()` (`v2_16`). Persistente: `WebsiteDataManager::builder().base_data_directory(..).base_cache_directory(..).build()` + `WebContext::with_website_data_manager(&manager)`. |
| Ajustes | `set_enable_developer_extras`, `set_enable_webgl|webaudio|media|mediasource|media_capabilities|encrypted_media|media_stream|fullscreen`, `set_hardware_acceleration_policy(OnDemand|Always|Never)`, `set_media_playback_requires_user_gesture(false)`, `set_enable_write_console_messages_to_stdout(true)`. |
| Script de usuario | `UserContentManager::new()`, `UserScript::new(source, AllFrames, Start, &[], &[])`, `ucm.add_script(&script)`. |
| Navegación | `load_uri`, `load_html` (fixture embebida), `reload`, `go_back`, `go_forward`. |
| Eventos | `connect_load_changed` (`Started/Redirected/Committed/Finished`), `connect_load_failed`, `connect_decide_policy` (`NewWindowAction` → `ignore()` + `load_uri` en la misma vista), `connect_enter_fullscreen`/`connect_leave_fullscreen`. |
| DevTools | `web_view.inspector()` + `WebInspectorExt::{show, close}`, `connect_closed`; `F12`. |
| Teclado | `window.connect_key_press_event` + `gdk::keys::constants::{F5,F11,F12,Left,Right,q}`, `ModifierType::{MOD1_MASK,CONTROL_MASK}`. |
| Log/arranque | `Instant` desde el inicio de `main`, `--log`; líneas `INICIO … LOAD_FINISHED`. |

`pages/fixture.html` replica el papel de la fixture de WebView2: `#AC_ad`,
`.ad-slot` y `#cookie-banner` (que el script cosmético debe ocultar), formulario +
`localStorage`, enlaces `target=_blank` a `example.com` y YouTube, y sondas en vivo de
`MediaSource.isTypeSupported` (H.264/AAC/VP9/AV1/HEVC), `mediaCapabilities`,
`requestMediaKeySystemAccess` (Widevine y ClearKey) y WebGL.

`scripts/measure.sh` mide con el mismo criterio que las mediciones CEF/Servo del repo:
PSS de `/proc/<pid>/smaps_rollup` sumado por árbol de PPid, RSS sumado, privada
(`Private_Clean + Private_Dirty`), CPU como delta de ticks de `/proc/<pid>/stat` en % de
un núcleo, número de procesos, arranque interno `INICIO → LOAD_FINISHED` y cierre limpio.

## 3. Evaluación previa (hipótesis por punto)

### 3.1 Peso de distribución

- **CEF**: runtime propietario de facto (~435 MB / 243 archivos en Windows; en Linux el
  paquete de CEF/Chromium distribuido con la app es del mismo orden). Hay que
  descargarlo/empaquetarlo y actualizarlo con cada versión.
- **WebKitGTK**:
  - El ejecutable de esta PoC debería pesar **pocos MB** (Rust release + enlaces
    dinámicos; estimado < 2 MB, pendiente medir con `ls -lh target/release/`).
  - No empaqueta motor: enlaza `libwebkit2gtk-4.1`, `libjavascriptcoregtk-4.1`,
    `libgtk-3`, `libsoup-3`, GStreamer, etc. **Son librerías del sistema**; en muchas
    distros con escritorio GNOME/Xfce ya están instaladas (Epiphany, Evolution, apps
    Tauri las usan), pero hay que declararlas como dependencia (`Depends:` en `.deb`,
    `webkit2gtk4.1` en Arch, `webkit2gtk4.1` en Fedora).
  - Tamaño aproximado a comprobar en Linux: `dpkg -L libwebkit2gtk-4.1-0 | xargs du -ch`
    / `du -sh /usr/lib/x86_64-linux-gnu/libwebkit2gtk-4.1.so* /usr/lib/x86_64-linux-gnu/libjavascriptcoregtk-4.1.so*`
    + plugins GStreamer usados (suele ser un orden de magnitud menor que empaquetar
    CEF, pero no cero).
  - Si se quisiera distribuir como **Flatpak/AppImage** autónomo, habría que empaquetar
    WebKitGTK + GTK + GStreamer (~150–300 MB estimados); seguiría siendo ventaja frente
    a CEF solo si el sistema no las tiene. En `.deb`/`.rpm` aprovechando el sistema es
    donde más se nota.
- **Riesgo**: depender de la versión del sistema (Mint 21 con WebKitGTK 2.36 vs Mint 22
  con 2.44/2.48); APIs y códecs pueden variar. La PoC fija features hasta `v2_26` y
  exige `webkit2gtk-4.1` ≥ 2.26; si el sistema es más viejo no compila.

### 3.2 Códecs: H.264/AAC y GStreamer

WebKitGTK **no trae códecs propios**: delega en el backend de medios **GStreamer** del
sistema. Consecuencias:

- **H.264 (AVC) y AAC** funcionan si el sistema tiene plugins que los decodifiquen;
  en Debian/Ubuntu/Mint suele ser `gstreamer1.0-libav` (avisos/patentes) y/o
  `gstreamer1.0-plugins-bad`/`ugly` (`openh264` en Fedora). Si faltan, YouTube y webs
  con MP4 H.264/AAC se quedan sin imagen/sonido. La fixture muestra si están disponibles.
- **VP9/VP8/Opus/Vorbis** suelen estar en `plugins-good`/`bad`; **AV1** con
  `plugins-bad`/`dav1d`/`rs` según distro; **HEVC** es irregular (libav/ugly con
  patentes).
- **Aceleración por hardware**: vía VA-API (`gstreamer1.0-vaapi` / `gst-plugin-va`).
  El X270 (Intel HD 520 / Skylake) decodifica por hardware H.264, VP8 y VP9 8-bit;
  **AV1 no** por hardware (caería a software si hay plugin AV1); 4K60 VP9/AV1 en ese
  equipo ya era exigente en CEF (276 % de un núcleo en VP9 4K60), así que la comparación
  real será con 1080p60 AV1/VP9 y, si se puede, 4K.
- **Ventaja frente a CEF oficial**: no hace falta un build CEF con
  `proprietary_codecs`; el sistema ya trae los decodificadores que el usuario haya
  instalado. **Inconveniente**: la disponibilidad depende de paquetes de terceros
  (RPM Fusion, `libav`, patentes H.264/AAC/HEVC) y de que el usuario los instale; no es
  "out of the box" en todas las distros.
- Nota WebRTC/videollamadas: los códecs de WebRTC dependen también de GStreamer y de
  la implementación de WebKitGTK; validar Google Meet/Teams aparte (no entra en la PoC).

### 3.3 DRM / Widevine

- La PoC activa `set_enable_encrypted_media(true)` y sondea EME en la fixture
  (`com.widevine.alpha` y `org.w3.clearkey`).
- **ClearKey** (`org.w3.clearkey`) suele estar disponible (DRM de laboratorio, no sirve
  para servicios comerciales).
- **Widevine**: no viene incluido en WebKitGTK ni en esta PoC. Requiere un CDM
  propietario de Google y un plugin/instalación específica; no hay un camino oficial
  sencillo comparable al de Chrome/Edge/Firefox. **PlayReady** no aplica en Linux.
- Por tanto, **Netflix, Disney+, Spotify Web, HBO Max y similares probablemente no
  funcionarán** de fábrica; Telegram Web/WhatsApp Web y otras webs sin DRM son el caso
  a validar. Esto es una limitación estructural, no un bug de la PoC.
- Mitigación posible (fuera de alcance): botón «Abrir en el navegador del sistema»
  (ya existe en Jupiter) o un modo híbrido. No se propone bundling de Widevine por
  licencias.

### 3.4 Compatibilidad con webs modernas

- WebKitGTK 4.1 (2.44–2.50) es un motor moderno con ES2023+, WebGL2, WASM, MSE,
  WebRTC, Service Workers, etc. La fixture sirve para ver WebGL, MSE y EME.
- **Riesgos reales a probar**: UA tipo Safari (`Version/… Safari/605.1.15`), ausencia
  de `navigator.userAgentData` (Chromium-only; Jupiter ya reescribe cabeceras para
  WhatsApp en CEF) y sitios que detectan Chromium; diferencias en APIs de captura de
  pantalla/WebRTC, notificaciones, Passkeys/WebAuthn (según versión), PWA/instalación,
  descargas/visor PDF, y reproducción en webs con H.264/AAC/DRM. Webs de prueba
  sugeridas (misma matriz que Servo/CEF): `example.com`, Wikipedia, GitHub,
  Hacker News, YouTube 1080p60 y 4K, X/Twitter, Instagram, WhatsApp Web, html5test
  y una videollamada.
- **Escudos/adblock**: el script de usuario de la PoC cubre cosméticos y marca de
  inicialización, pero `webkit2gtk 2.0.2` no expone `UserContentFilter` (el binding de
  `add_filter` está ignorado). El bloqueo real de peticiones de Escudos requeriría
  FFI a `webkit_user_content_manager_add_filter` / `UserContentFilterStore` (reglas
  Safari Content Blocker) o una WebExtension. Es trabajo adicional estimable, no
  bloqueante para medir el motor.
- **`window.open`/pestañas**: la PoC abre popups en la misma vista; un Jupiter real
  necesitaría múltiples `WebView` (una por pestaña) compartiendo `WebContext` o vistas
  relacionadas, más el modelo de pestañas de `jupiter-core`.

### 3.5 Por qué implicaría cambiar CEF Views por GTK (u otro shell)

- La UI nativa actual (`src/native_ui.rs`, barra de pestañas/toolbar/menú, popup de
  Escudos, páginas internas) está construida sobre **CEF Views**: es una API de CEF,
  no de GTK/WebKitGTK. **No se puede reutilizar `native_ui.rs` con WebKitGTK.**
- Con WebKitGTK el shell natural es **GTK3** (ventana + `GtkHeaderBar`/toolbar, o
  widgets propios) o, si se quiere evitar GTK, otra ventana nativa (p. ej. `winit`/
  `egui` como en `experiments/egui-shell`/`servo-shell`) con el `WebView` embebido;
  WebKitGTK siempre necesita GTK para su widget aunque el shell sea otro.
- `EngineBackend` (`src/engine.rs`) está diseñado para backends alternativos: la PoC
  demuestra las costuras principales y un backend WebKitGTK tendría que implementar:

  | `EngineBackend` | WebKitGTK |
  |---|---|
  | `navigate`, `reload`, `go_back/forward`, `stop` | `WebViewExt::{load_uri, reload, go_back, go_forward, stop_loading}` |
  | `zoom` | `set_zoom_level` / `zoom_level` |
  | `find`, `stop_find` | `FindController` (`web_view.find_controller()`) |
  | `execute_script` | `evaluate_javascript` (2.40+) / `run_javascript` |
  | `show_dev_tools` / `toggle_dev_tools` | `web_view.inspector()` (`show`/`close`) |
  | `inject_shields` / `inject_password_helper` / snapshot | `UserScript` en `UserContentManager` + `register_script_message_handler` para el canal `__JUPITER_PW_SAVE__` |
  | `attach_view`/`show_view`/`detach_view` | `gtk::Fixed`/contenedor + `show`/`hide`/`web_view.destroy()`; una `WebView` por pestaña |
  | `create_main_window`/`set_window_title`/`quit` | `gtk::Window` + `gtk::main_quit()` |
  | Descargas | `connect_decide_policy` (`download`) + `Download` de WebKit (`connect_decide_destination`) |
  | Permisos/`allow_permission` | `connect_permission_request` + `PermissionRequestExt` |
  | Páginas internas (`https://jupiter.invalid/...`) | `WebContext::connect_handle_uri_scheme` / URIs `data:`/`file:` o esquema propio |
  | Búsqueda/pestañas/ajustes/historial/Memory Saver | Reutilizar `crates/jupiter-core` sin cambios (es Rust puro) |

- `wry` (Tauri) como alternativa: envuelve WebKitGTK en Linux y simplifica ventana +
  webview, pero oculta parte del control (settings, user scripts, inspector, filtros
  de contenido, perfiles efímeros) y añade una capa que Jupiter no necesita para una
  PoC; además un backend real necesitaría igualmente GTK para la barra/pestañas.
  Por eso se usó `webkit2gtk` directo. Para el futuro, `webkitgtk-6.0` + GTK4
  (`webkit2gtk 3.x`/crate `webkit6`) es la línea nueva de WebKitGTK; GTK3 sigue siendo
  la API `webkit2gtk-4.1` vigente y más compatible con sistemas viejos como el X270.
- Esfuerzo estimado si el motor convence: **alto** (shell GTK + backend `EngineBackend`
  + Escudos reales + descargas/permisos/atajos + empaquetado `.deb`/`.rpm` con deps de
  GStreamer). No es un cambio de una tarde; la PoC sirve para decidir si compensa.

## 4. Plan de validación y criterios de promoción

1. **Compilar y smoke** en el X270 con `scripts/run-linux.sh --fixture` (hace
   `cargo build --release --locked`, prueba con `--temp-profile --smoke N` bajo
   `timeout` y guarda el resumen en `RESULTADOS-LINUX.md`); corregir lo que falle
   (anotar diff de API si lo hay). Confirmar `ls -lh` del binario y `ldd` (librerías
   del sistema usadas).
2. **Fixture**: abrir sin URL y comprobar marca `__JUPITER_WK_INIT__ = sí (1)`,
   `#AC_ad`/`#cookie-banner` en `display: none`, y sondas de códecs/EME/WebGL. Repetir
   con `--no-cosmetic` para ver la diferencia.
3. **Medir** con `scripts/measure.sh` (misma máquina y sesión, perfil temporal):
   - fixture interno / `example.com` en reposo (PSS, RSS, privada, procesos, CPU,
     arranque);
   - YouTube 1080p60 y 4K60 (anotar códec real y frames perdidos/uso de CPU);
   - comparar contra CEF Linux del repo (referencia X270: reposo 8 proc / 423 MiB PSS /
     0,7 % CPU; 1080p60 AV1 8 proc / 1058 MiB PSS / 162,6 % CPU; 4K60 VP9 1380 MiB /
     276,1 % CPU).
4. **Matriz web**: example.com, Wikipedia, GitHub, HN, YouTube, X/Instagram, WhatsApp
   Web, html5test, videollamada y un servicio con DRM (esperado: fallo).
5. **Cierre limpio y estabilidad**: 0 procesos huérfanos tras cerrar, sin crashes de
   `WebKitWebProcess`, F5/F11/F12/Alt+←/→ funcionando, `--temp-profile` sin escribir en
   disco.

Criterio de promoción propuesto (alineado con la puerta del laboratorio del repo):
WebKitGTK pasaría a considerarse como **modo ligero Linux** (no reemplazo inmediato de
CEF) si:

- reduce **≥30 % el PSS y los procesos** frente a CEF en reposo y con YouTube 1080p60;
- YouTube 1080p60 y `example.com`/webs habituales funcionan de forma usable (con códec
  y audio correctos);
- la UI GTK + backend `EngineBackend` encaja sin reescribir `jupiter-core` y sin
  bloquear Escudos/descargas;
- el coste de dependencias (GStreamer/códecs, `.deb`/.rpm) es aceptable para el
  usuario de Linux objetivo.

Si no baja de forma clara la RAM/procesos o la compatibilidad/DRM/UI sale demasiado
cara, se queda como laboratorio documentado (como Servo y WebView2) y no se mergea.

## 5. Limitaciones conocidas de esta entrega

- **No compilada en Windows** ni ejecutada en Linux todavía: pueden aparecer errores
  menores de API/imports o de versiones del sistema; ver README «Posibles ajustes».
- Solo cosméticos por script de usuario; **sin bloqueo de red real** (la API de
  `UserContentFilter` no está generada en `webkit2gtk 2.0.2`).
- Sin múltiples pestañas, barra de direcciones, historial, descargas, contraseñas ni
  `jupiter-core`: es una PoC de motor, no un navegador completo.
- DRM: solo se sondea; Widevine/PlayReady no están integrados ni se empaquetan.
- `measure.sh` no se ha ejecutado en bash Linux; si algún `awk`/`sed` varía, el README
  incluye los comandos manuales equivalentes.
- Sin merge ni release; todo queda en la rama `experiments/webkitgtk-linux`.

## 6. Referencias consultadas

- Crate `webkit2gtk 2.0.2` (tauri-apps/webkit2gtk-rs) y `webkit2gtk-sys 2.0.2`:
  features `v2_26`, enlace a `webkit2gtk-4.1`, API de `WebContext`, `WebView`,
  `UserScript`, `Settings`, `WebInspector`, `PolicyDecision`.
- Crate `gtk 0.18.2` / `gdk 0.18.2` / `glib 0.18.5`: `Window`, eventos de teclado
  (`EventKey::keyval/state`, `Propagation`), `ModifierType`, `keys::constants`.
- WebKitGTK: guía de migración a WebKitGTK 6.0/GTK4 y documentación de `Settings`
  (`hardware-acceleration-policy`, `enable-developer-extras`).
- Estado del repo: `docs/BENCHMARK.md` (línea base CEF Linux X270), `docs/CODECS.md`,
  `src/engine.rs` (`EngineBackend`), rama `experiments/webview2-windows` (PoC análoga
  en Windows y formato de medición).


## Validación real en Linux (2026-12-24, Xvfb/llvmpipe)

Se compiló en Linux Mint 22.2 (x86_64) con WebKitGTK 2.52.6, GTK 3.24.41 y Rust
1.100.1. Único ajuste de compilación: `web_view.settings()` era ambiguo entre
`WebViewExt` y `WidgetExt`; se desambiguó a `WebViewExt::settings(&web_view)`.
Queda un warning de API obsoleta (`NavigationPolicyDecisionExt::request`).

| Escenario (Xvfb, perfil temporal) | Procesos | PSS | RSS sumado | Privada | CPU (% 1 núcleo) | Arranque | Cierre |
|---|---:|---:|---:|---:|---:|---:|---|
| Fixture interno en reposo | 3 | 186,4 MiB | 383,2 MiB | 133,4 MiB | 3,6 % | 1063 ms | 0 vivos |
| `https://example.com/` | 3 | 188,2 MiB | 395,9 MiB | 132,3 MiB | 0,0 % | 1154 ms | 0 vivos |
| YouTube (carga de página, sin verificar playback) | 4 | 789,9 MiB | 1076,8 MiB | 705,1 MiB | 19,3 % | 9735 ms | 0 vivos |

- Binario release: **678 784 B**; enlaza WebKitGTK/GTK del sistema (no empaqueta motor).
- Entorno sin GPU real: OpenGL llvmpipe (Mesa 25.2.8) y Xvfb; el CPU de la fixture
  (3,6 %) incluye compositing software. Los códecs GStreamer detectados incluyen
  `avdec_h264`, `avdec_aac`, `vp9dec`, `av1dec`, `vaapidecodebin`, `vah264dec`.
- Referencia CEF de la misma máquina en `docs/BENCHMARK.md` (reposo nueva pestaña):
  8 procesos / 423 MiB PSS / 0,7 % de un núcleo. WebKitGTK PoC se ve mucho más ligero
  en reposo (3 proc / ~186–188 MiB), pero **no es aún una comparación justa**: falta
  reproducir YouTube de verdad, probar WebGL/códecs/DRM y escritorio con GPU real.
- Conclusión provisional: la hipótesis de peso/RAM se sostiene en reposo; la
  integración con la UI nativa CEF Views (que no existe en WebKitGTK) y la paridad de
  webs/medios siguen siendo el coste grande. Se mantiene como laboratorio Linux.

### Sondas JS de la fixture (2026-12-24, Xvfb/llvmpipe)

La fixture volcó sus resultados al log (`PROBES ...`) a los ~1,8 s de `LOAD_FINISHED`:

- **Cosméticos/script de usuario:** `__JUPITER_WK_INIT__ = 1`, `#AC_ad` y
  `#cookie-banner` en `display: none`, `<style>` cosmético presente.
- **`MediaSource.isTypeSupported`:** H.264 (`avc1.640028`) **sí**, AAC (`mp4a.40.2`)
  **sí**, VP9 (`vp09.00.51.08`) **sí**, AV1 (`av01.0.13M.08`) **sí**, HEVC
  (`hvc1.1.6.L93.B0`) **sí** (plugins GStreamer del sistema: `avdec_h264`, `avdec_aac`,
  `vp9dec`, `av1dec`, `vah265dec`…).
- **`mediaCapabilities`:** H.264 1080p60 `supported=true smooth=true
  powerEfficient=true`; AV1 4K60 `supported=true smooth=true powerEfficient=false`.
- **EME:** Widevine y ClearKey → **`EME no disponible`**
  (`navigator.requestMediaKeySystemAccess` no existe en este WebKitGTK 2.52.6 de
  Ubuntu; el build no trae EME, aunque el setting `eme=true` esté activo).
- **WebGL:** `WebGL2` operativo con renderer de software (`Apple GPU` reportado por
  WebKit; Mesa llvmpipe 25.2.8 por debajo).
- **Pendiente:** reproducción real de vídeo (YouTube 1080p60/4K60 con VA-API/GPU real),
  atajos, `--no-cosmetic` y webs reales.

### Reproducción real de YouTube (2026-12-24, Xvfb/llvmpipe)

Con `--media-probe` (estado de `<video>` + `getStatsForNerds()` cada 2 s) y un gesto
real de usuario con `xdotool` (clic en el centro del vídeo; a veces espacio para
play/pause), la PoC **reproduce YouTube de verdad**:

- **Big Buck Bunny 4K60** (`aqz-KE-bpKQ`): VP9 (`vp09.00.51.08`) + audio Opus o
  E-AC-3 según la ejecución; `playerState=1`; `currentTime` avanzando; **0 frames
  perdidos** (330 frames en 5,5 s a 720p60; 183 en 6 s a 720p30; 284 en 9,4 s a
  480p30). ABR de YouTube eligió 480p30–720p60 en Xvfb, no 1080p/4K.
- **Medición durante reproducción** (`yt-bbb2`, 480p30, ventana 1280×860):
  **4 procesos** (app + 2 WebKitWebProcess + Network), **859,3 MiB PSS / 1151,9 MiB
  RSS sumado / 773,8 MiB privada**, **94,4 % de un núcleo** y **0 procesos vivos** al
  cerrar (`rc=0`, `SALIDA` limpia). La CPU es con decodificación + pintado software
  llvmpipe sin GPU/VA-API; no representa escritorio con aceleración.
- **Audio**: se negoció `ec-3` (E-AC-3) o `opus` (hay `avdec_eac3`/`opusdec` en
  GStreamer), pero no se verificó sonido audible: el entorno aislado no tiene servidor
  de audio (`[ALSOFT] Failed to connect PipeWire`, `GStreamer-Audio-WARNING Invalid
  channel positions`).
- **Fiabilidad**: algunas cargas anónimas seguidas devolvieron
  `videoData.errorCode = "auth"` (bot-check de YouTube) y no iniciaron el reproductor;
  reintentar lo resolvió. El atajo espacio de YouTube funciona al enviarlo con
  `xdotool`; faltan F5/F11/F12/Alt+←/→/Ctrl+Q y webs reales.

Script reproducible: `scripts/test-youtube-linux.py <url> <W> <H> <label> [smoke_s]`.

### Display real X11: 1080p60 (2026-12-24, ThinkPad X270)

Midiendo en el escritorio real (perfil persistente, calidad 1080p elegida en YouTube,
mismo vídeo Big Buck Bunny 4K60) durante 8 s de reproducción:

- **4 procesos**, **1102,6 MiB PSS** / 1439,8 MiB RSS sumado / 999,9 MiB privada,
  **165,7 % de un núcleo**, **1 frame perdido de 503**, VP9 (`vp09...303`) + E-AC-3,
  `currentTime` avanzando, 0 vivos al cerrar.
- Desglose: `WebKitWebProcess` del vídeo 956,8 MiB PSS (919,1 privada); app 49,9;
  otro `WebKitWebProcess` 62,5; `WebKitNetworkProcess` 33,3.
- **Frente a CEF `master` en la misma máquina** (`docs/BENCHMARK.md`): 1080p60 VP9 CEF
  1146 MiB PSS / 123,6 % CPU (8 procs); 1080p60 AV1 CEF 1058 MiB PSS / 162,6 % CPU;
  reposo CEF 423 MiB PSS. En 1080p60 el PSS queda prácticamente empatado (−43 MiB vs
  VP9, +45 MiB vs AV1); la ventaja de WebKitGTK está en reposo (~186–227 MiB vs 423 MiB).
  El CPU de WebKitGTK es mayor (165,7 % vs 123,6 % con VP9); comparación no 1:1 (CEF es
  navegador completo; WebKitGTK es PoC mínima; no se verificó uso de VA-API).

### Optimización H.264 + VA-API (`--force-h264`, 2026-12-24)

En el X270 (Intel HD 520, Skylake) `vainfo` (iHD e i965) **no expone VA-API para VP9
ni AV1** (sí H.264, HEVC y VP8); `msdkvp9dec` tiene rank `none` y falla, y el plugin
`va` de GStreamer no trae `vavp9dec`. VP9 se decodifica por software (`vp9dec`), mientras
que H.264 usa `vah264dec` (confirmado con `GST_DEBUG=GST_ELEMENT_FACTORY:5`).

`--force-h264` inyecta un `UserScript` que rechaza VP9/AV1/HEVC en
`MediaSource.isTypeSupported` y `mediaCapabilities.decodingInfo`; YouTube elige `avc1`:

| Variante (display real X11) | Procs | PSS | RSS sumado | Privada | CPU (% 1 núcleo) | Códec / frames |
|---|---:|---:|---:|---:|---:|---|
| VP9 (sin flag) | 4 | 1102,6 MiB | 1439,8 MiB | 999,9 MiB | 165,7 % | VP9 + E-AC-3; 1 perdido de 503 |
| **H.264 VA-API (`--force-h264`)** | 4 | **953,1 MiB** | 1291,9 MiB | 849,5 MiB | **159,1 %** | `avc1.64002A` + E-AC-3; 0 de 537 |
| Vídeo local H.264 1080p60 | 3 | 197,2 MiB | 387,6 MiB | 136,4 MiB | 31,7 % | `avc1` local; 0 de 212 |

- Ahorro frente a VP9: **−149,5 MiB PSS (−13,6 %)**, −147,9 MiB RSS, −150,4 MiB privada;
  CPU −6,6 puntos; **0 frames perdidos**.
- Frente a CEF `master` (misma máquina): CEF 1080p60 VP9 1146 MiB PSS / 123,6 % CPU; AV1
  1058 MiB PSS / 162,6 % CPU. WebKitGTK H.264 queda ~105–193 MiB por debajo en PSS y con
  CPU similar a CEF AV1; la comparación no es 1:1 (CEF es navegador completo).
- El vídeo local H.264 1080p60 (sin YouTube) gasta solo 197,2 MiB PSS / 31,7 % CPU: el
  pipeline VA-API es ligero; el peso de YouTube es la página JS/DOM + búfer MSE (~48 s)
  + compositor.
- `--hw-accel always` fue peor (1011,0 MiB PSS / 175,3 % CPU, ABR bajó a 480p60 en esa
  corrida); se mantiene `on-demand`. Trade-off: H.264 comprime peor que VP9/AV1; en GPUs
  con VA-API para VP9/AV1 conviene usar esos códecs. Audio E-AC-3 reproducido; no se
  verificó sonido audible en entorno aislado.
