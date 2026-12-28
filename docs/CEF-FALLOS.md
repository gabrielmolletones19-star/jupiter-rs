# Fallos de CEF/cef-rs ya resueltos (para que no vuelvan a morder)

> Extraído del README el 2026-12-25. **Léelo antes de tocar handlers/delegados CEF.**
> Si descubres un fallo nuevo, añádelo con el número siguiente (24, 25…) en el mismo PR
> que lo resuelve; no borres entradas sin causa. Los números se citan en comentarios del código.


1. **Varias BrowserViews en una ventana**: usar `RuntimeStyle::ALLOY` (el estilo CHROME solo
   permite una). En BoxLayout vertical, `cross_axis_alignment: STRETCH` para que las barras y la
   página ocupen todo el ancho.
2. **RenderProcessHandler efímero** (cuando había Message Router): el router del renderer tenía
   que vivir en una estática; ya no aplica al no haber IPC para la UI.
3. **`wrap_window_delegate!` / `wrap_textfield_delegate!`** con `struct X;` generan código que no
   compila en cef-rs 158; usar `struct X {}`.
4. **`ureq` 3** necesita la feature `rustls` para https (con `native-tls` hace panic).
5. **`adblock-rust`** sin la feature `single-thread` para que `Engine` sea `Send + Sync`.
6. **Cierre de ventana**: cerrar todos los navegadores en `can_close` y en `on_window_destroyed`
   llamar `close_all_browsers()` + `quit_message_loop()` (si no, quedan procesos huérfanos).
7. **GPU AMD + DirectComposition (Chromium 158)**: crash en bucle; `--disable-direct-composition`
   lo evita manteniendo la decodificación por hardware.
8. **Enter en el Textfield nativo**: en CEF Views puede llegar como `RAWKEYDOWN`/`CHAR`, no solo
   `KEYDOWN`; comprobar `windows_key_code == 13 || character == 13` y tipo != `KEYUP`.
9. **Cerrar una pestaña (Alloy) sin fugar su proceso**: `LifeSpanHandler::do_close` de la pestaña
   debe devolver `1`. Si devuelve `0`, CEF manda el cierre al `can_close` de la ventana principal y
   el `Browser`/renderer queda vivo. `close_tab` quita la `BrowserView` y llama `close_browser(1)`;
   con `do_close = 1` se destruye el proceso (probado en Xvfb: 2→1 páginas y 7→6 procesos).
10. **Atajos con el foco en un `<input>`**: `Ctrl+W` lo consume Blink en campos editables antes de
   llegar a `OnKeyEvent`. Atender atajos en `KeyboardHandler::on_pre_key_event` (antes del
   renderer) y en `TextfieldDelegate::on_keyboard_event` / `WindowDelegate::on_keyboard_event`
   para los widgets nativos.
11. **VA-API en Linux (CEF 158)**: la feature vigente es `AcceleratedVideoDecodeLinuxGL`
   (renombrada en Chromium 131); `VaapiVideoDecodeLinuxGL` ya no existe en `libcef.so`. Aun con el
   flag nuevo, en Intel HD 520 Skylake `vainfo` no expone VP9/AV1 y el CEF oficial no trae H264;
   YouTube va por software (`docs/BENCHMARK.md`).
12. **Fondos oscuros en CEF Views**: `View::set_background_color` se resetea solo con
   `ViewDelegate::on_theme_changed`. Reaplicar el color en ese callback (paneles, ventana y
   botones); si no, el tema claro pinta fondo blanco bajo iconos/textos claros.
13. **Favicons**: CEF no descarga el icono; `DisplayHandler::on_favicon_urlchange` solo entrega una
    `CefStringList` de URLs (a veces primero `/favicon.ico` y luego el `<link rel=icon>`). Se
    descarga con `ureq` en un hilo, se decodifica con `image` y se pinta con `Image::add_bitmap`
    (1.0/2.0) en el `LabelButton` de la pestaña; imagen y texto conviven sin tocar el layout.
14. **Acciones de la paleta desde páginas `data:`**: los enlaces a
    `https://jupiter.invalid/palette?...` se interceptan en `RequestHandler::on_before_browse`
    (devolver 1 cancela la navegación) y se posponen con `post_task(ThreadId::UI)` antes de
    cerrar/activar pestañas o llamar `frame.load_url`, para no destruir el `Browser` dentro de su
    propio callback.
15. **DevTools con CEF Views (`ShowDevTools`)**: con pestañas en `CefBrowserView` hay que pasar un
    `CefClient` no nulo (si no, CEF avisa “Creating a chrome browser without a client” y falla) y,
    si el `LifeSpanHandler` de la pestaña está implementado, marcar
    `use_default_window = true` en `LifeSpanHandler::on_before_dev_tools_popup`; de lo contrario
    CEF intenta un popup Views-hosted sin `BrowserView` y crashea en
    `CefBrowserPlatformDelegateChromeViews::NotifyBrowserCreated`. `DevToolsClient` en
    `client.rs` aporta cliente + `do_close = 1` + atajos para cerrar/evitar DevTools anidados.
    Con `show_dev_tools(..., Some(Point{x,y}))` se abre directamente inspeccionando el elemento.
16. **Widgets en páginas internas `data:`**: el origen es opaco (no hay `localStorage` fiable),
    así que el fondo/acento viven en `config.txt` vía acciones `jupiter.invalid/newtab?bg=...` y
    `jupiter.invalid/set?...`. Además, actualizar el reloj cada segundo repinta toda la página
    bajo compositing software (~3 % de un núcleo en Xvfb); el reloj se actualiza al minuto y los
    segundos solo se activan con clic (`newtab.rs`). Los sonidos se sintetizan con Web Audio y se
    detienen al ocultar la pestaña para no pelear con Memory Saver.
17. **Mica en Windows con CEF Views**: `win_chrome.rs` aplica `DWMWA_SYSTEMBACKDROP_TYPE` (38) y
    `DWMWA_MICA_EFFECT` (1029) best-effort, y `native_ui::window_background()` deja la ventana
    transparente cuando `mica=1`. **Validado en Victus (Win11 26H2 build 26300, 2026-12-21)**:
    DWM acepta 20 (oscuro), 33 (esquinas) y 38 (2 con Mica ↔ 1 sin Mica), pero las capturas de
    ventana on/off sobre la misma página son idénticas (0 píxeles de diferencia) porque las
    vistas hijas de CEF Views pintan su propio fondo opaco; los atributos 34–36 y 1029 devuelven
    `0x80070057` en esa build (se ignoran). Se mantiene opt-in (`mica=0` por defecto) y sin
    promocionar como efecto visual; en Linux es no-op.
18. **Descargas en cef-rs 158 (`DownloadHandler`)**: `ImplDownloadHandler::can_download` devuelve
    `false` por defecto en el wrapper Rust (aunque el C++ base devuelve `true`); si solo se
    implementa `on_before_download`, CEF cancela la descarga antes de llamarlo. Sobrescribir
    `can_download` devolviendo `1`; en `on_before_download` llamar
    `BeforeDownloadCallback::cont(path, 0)` (sin diálogo «Guardar como») y devolver `1`.
19. **Descargas múltiples**: a partir de la segunda descarga del mismo sitio Chromium pide el
    permiso `CEF_PERMISSION_TYPE_MULTIPLE_DOWNLOADS` (`OnShowPermissionPrompt`); sin manejador
    CEF lo ignora (`CEF_PERMISSION_RESULT_IGNORE`) y el archivo no se guarda aunque el servidor
    responda. `TabPermissionHandler` acepta ese permiso (`PermissionRequestResult::ACCEPT`) y
    deja los demás permisos en el flujo por defecto.
20. **`PermissionRequestTypes::get_raw()` depende del SO en cef-rs 158**: en los bindings de
    Windows devuelve `i32` y en Linux `u32`, mientras `on_show_permission_prompt` recibe
    `requested_permissions: u32`. Sin normalizar (`get_raw() as u32`) el bit a bit no compila en
    Windows/MSVC (detectado al validar #13 el 2026-12-21).
21. **Ventana no redimensionable ni minimizable (cef-rs 158)**: `ImplWindowDelegate` trae
    `can_resize`, `can_maximize` y `can_minimize` con `Default::default()` = 0; si
    `MainWindowDelegate` no los sobrescribe devolviendo 1, la ventana nace con
    `WS_CAPTION|WS_SYSMENU` pero sin `WS_THICKFRAME`/`WS_MINIMIZEBOX`/`WS_MAXIMIZEBOX`, y el
    marco solo muestra cerrar (no se arrastran bordes ni minimiza). Implementados en
    `client.rs` (PR #62).
22. **Clicar una pestaña o su × cerraba el navegador (CEF Views)**: `on_button_pressed` se
    ejecutaba en el mismo callback del botón; activar/cerrar pestaña reconstruye o elimina los
    botones de la barra (incluido el pulsado) y destruir un `LabelButton` de CEF Views a mitad de
    su evento de clic tumbaba el proceso. Las acciones de `ActionButton` se despachan ahora con
    `post_task(ThreadId::UI, DeferredAction)` para ejecutarse en el siguiente ciclo del hilo UI
    (PR #64).
23. **Client Hints de CEF sin «Google Chrome» (WhatsApp/Meta, PR #99)**: `cef-rs 158` envía
    `Sec-CH-UA: "Not.A/Brand";v="24", "Chromium";v="158"` y
    `navigator.userAgentData.brands` sin la marca «Google Chrome» (aunque el `User-Agent` ya es
    `Chrome/158.0.0.0`). Meta/WhatsApp puede leer eso como navegador no reconocido (en Electron
    pasa algo parecido con su token `Electron/`). Se reescriben `Sec-CH-UA` y
    `Sec-CH-UA-Full-Version-List` en `AdblockHandler::on_before_resource_load` (`client.rs`,
    `set_header_by_name` solo si la cabecera ya existe) con la marca Google Chrome y se inyecta
    `CHROME_UA_DATA_SCRIPT` en `on_context_created` (`app.rs`) para sobrescribir
    `navigator.userAgentData` (brands, platform, mobile, `getHighEntropyValues`/`toJSON`) usando
    la versión del `User-Agent`. La constante `CHROME_MAJOR` de `client.rs` se actualiza junto
    con el major de `cef` en `Cargo.toml`.

24. **CEF Views 158 no expone arrastre de ratón sobre hijos (issue #108)**: `ViewDelegate` solo
    trae layout/foco/tema y `ButtonDelegate` solo `on_button_pressed`/`on_button_state_changed`;
    `WindowDelegate` no recibe eventos de ratón. No hay API portable para detectar pulsación +
    movimiento + soltar sobre los botones de pestaña de la barra nativa ( `set_draggable_regions`
    es solo para arrastrar la ventana). Implementar arrastre de pestañas exigiría hooks nativos
    por SO (subclass de WndProc en Win32 y eventos X11/Wayland en Linux), fuera de la capa CEF
    Views. Se deja el reordenado por teclado (`Ctrl+Mayús+Pág.Arriba/Abajo`) y paleta como
    solución oficial; documentado en #108.
