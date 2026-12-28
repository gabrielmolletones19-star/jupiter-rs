# Jupiter WebView2 PoC (Windows, experimental)

PoC mínima de navegador en **Rust + WebView2** (runtime Chromium/Edge ya instalado en
Windows) para medir si conviene como backend alternativo a CEF en Windows. **No se mergea a
`master`**: es el laboratorio `experiments/webview2-windows`.

- Dependencias fijadas: `webview2-com = "=0.39.1"`, `windows = "0.62"` (resuelto `0.62.2`),
  `WebView2LoaderStatic` enlazado estáticamente; Rust 1.100.1, edición 2024.
- Runtime usado: **Microsoft Edge WebView2 Runtime 159.0.4402.72** (instalado en el sistema).
- Binario release: **474 624 B** (~463 KB), sin DLLs propias de CEF.

## Qué demuestra

- Ventana Win32 mínima con uno o **varios `ICoreWebView2Controller` emparentados al mismo
  HWND** (pestañas reales, una WebView2 por pestaña; ver avance 2026-12-23 en `REPORT.md`).
- **Barra de pestañas nativa GDI** (34 DIP de alto, 43 px a 125 %): título de cada pestaña,
  `×` por pestaña, botón `+`, pestaña activa resaltada. Clic en una pestaña la selecciona,
  clic en `×` la cierra y clic en `+` abre una nueva. La ventana crece en la altura de la
  barra para conservar el mismo viewport de página (1582×942 físicos = 1266×754 CSS).
- **Atajos propios** vía `add_AcceleratorKeyPressed` (+ `GetKeyState` para Ctrl/Shift):
  - `Ctrl+T` nueva pestaña, `Ctrl+W` cerrar activa, `Ctrl+Tab` / `Ctrl+Shift+Tab` siguiente/anterior,
    `Ctrl+1..8` ir a pestaña, `Ctrl+9` última; cerrar la última cierra la ventana.
  - `F5` / `Ctrl+R` recargar, `Alt+←/→` atrás/adelante, `F12` DevTools (DevTools de la pestaña activa).
  - Al crear o cambiar de pestaña se aplica `SetBounds` + `SetIsVisible` (solo la activa visible),
    foco con `SetFocus(hwnd)` + `MoveFocus(PROGRAMMATIC)` y título de ventana con `[n/N]`.
  - **Suspensión de pestañas ocultas**: al ocultar una pestaña ya activada se pone
    `SetIsVisible(false)`, se baja `ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW)` y se
    llama a `ICoreWebView2_3::TrySuspend`; al reactivarla se hace `Resume()`, nivel `NORMAL`
    y `SetIsVisible(true)`. Se registra `MEM_LEVEL`, `SUSPEND_DONE`, `SUSPEND`, `RESUME` y se
    comprueba con `IsSuspended`. Flag `--no-suspend` para medir A/B sin suspensión.
  - **Descarte completo** (`--tab-mode discard`): al ocultar una pestaña ya activada se
    destruye su `ICoreWebView2Controller`/WebView (`controller.Close()`, `DISCARD [tN]`) y
    solo se guardan título y URL (actualizada con `NavigationStarting` y `SourceChanged`). Al
    volver a esa pestaña se recrea el controller con la URL guardada y se reenganchan script
    de inicio, bloqueador, título y atajos (`TAB_RESTORE` / `TAB_RESTORED`). Modo por
    defecto: `hide` (suspensión); `--tab-mode hide|discard`.
- Página de inicio interna (`data:text/html`) con buscador, accesos y estética Jupiter; las
  pestañas nuevas (`Ctrl+T` / `+`) abren esa misma página.
- Script de inicialización (`AddScriptToExecuteOnDocumentCreated`) por pestaña antes de los
  scripts de la página (marca `window.__JUPITER_WV2_INIT__` y oculta cosméticos
  `#AC_ad`/`#cookie-banner`).
- Bloqueo de recursos por pestaña con `AddWebResourceRequestedFilter` +
  `add_WebResourceRequested` (responde 403 a `/ad.png` y dominios de anuncios; el servidor ni
  recibe la petición).
- Título de cada pestaña con `add_DocumentTitleChanged` (también en pestañas ocultas).
- `window.open` / `NewWindowRequested`: `SetHandled(true)`, encola la URL y abre una
  **pestaña nueva activa** (`POPUP_NEW_TAB`, `POPUP_OPEN_TAB`, `TAB_CREATE`).
- CDP opt-in solo si se define `JUPITER_WV2_CDP_PORT` (se pasa como
  `--remote-debugging-port=N --remote-allow-origins=*` al entorno WebView2). Cada pestaña
  aparece como su propio target `page` en `/json/list`.
- Log de marcas de tiempo en `--log <archivo>` (o `%TEMP%\jupiter-wv2-poc.log`) con
  `[tN]` por pestaña (`TAB_CREATE`, `TAB_READY`, `TAB_SELECT`, `TAB_CLOSE`, `CLICK ...`,
  `KEY ...`, `NAV_START/NAV_DONE`, `SOURCE`, `TITLE`, `BLOCKED`, `TAB_MODE`,
  `SUSPEND_SETTING`, `MEM_LEVEL`, `SUSPEND_DONE`, `SUSPEND`, `RESUME`, `DISCARD`,
  `TAB_RESTORE`, `TAB_RESTORED`, `POPUP_NEW_TAB`, `LAST_TAB_CLOSED`, `EXIT`).

## Uso

```powershell
scripts\build.cmd build --release --manifest-path experiments\webview2-windows\Cargo.toml

# Inicio normal (una pestaña con la página interna)
experiments\webview2-windows\target\release\jupiter-webview2-poc.exe `
  --user-data "$env:TEMP\wv2-userdata" --log "$env:TEMP\wv2.log"

# Varias pestañas al arrancar (la primera es la página interna; --tab repetible)
experiments\webview2-windows\target\release\jupiter-webview2-poc.exe `
  --user-data "$env:TEMP\wv2-userdata" --log "$env:TEMP\wv2.log" `
  --tab "https://example.com/" --tab "https://example.org/"

# URL inicial y CDP opt-in para automatización
$env:JUPITER_WV2_CDP_PORT = '9222'
experiments\webview2-windows\target\release\jupiter-webview2-poc.exe `
  --url "http://127.0.0.1:8799/wv2test" --user-data "$env:TEMP\wv2-userdata2" --log "$env:TEMP\wv2.log"

# Descarte completo de pestañas ocultas (en vez de suspenderlas)
experiments\webview2-windows\target\release\jupiter-webview2-poc.exe `
  --tab-mode discard --user-data "$env:TEMP\wv2-userdata" --log "$env:TEMP\wv2.log"
```

Prueba manual de multipestaña: abrir con la página interna, pulsar `+` o `Ctrl+T` dos veces,
alternar con `Ctrl+Tab`/`Ctrl+Shift+Tab`/`Ctrl+2`/clic en pestaña, cerrar con `×` o `Ctrl+W`
(incluida la última, que cierra la ventana). Al cambiar de pestaña deben aparecer en el log
`MEM_LEVEL [tN] LOW readback=1`, `SUSPEND_DONE completed=true`, `SUSPEND [tN]
suspended=true` para la oculta y `RESUME [tN] suspended_after=false` al volver; `F5`
funciona tras reanudar. Un `window.open` desde la página abre pestaña nueva
(`POPUP_NEW_TAB`). Con `--tab-mode discard`, cada cambio de pestaña deja `DISCARD [tN]` en la
oculta y `TAB_RESTORE`/`TAB_RESTORED`/`NAV_DONE` al volver; con CDP `/json/list` solo aparece
la pestaña activa (los controllers ocultos se destruyen). Comprobar `TAB_CREATE`,
`TAB_READY`, `TAB_SELECT`, `TAB_CLOSE`, `LAST_TAB_CLOSED`, `EXIT` y que no quedan procesos
`jupiter-webview2-poc` ni `msedgewebview2` con ese `--user-data-dir`.

Medición A/B de suspensión (misma secuencia de clics en `+`; `--no-suspend` desactiva la
suspensión y deja las ocultas cargadas):

```powershell
powershell -File experiments\webview2-windows\bench.ps1 -Seconds 8 -UserDataPattern "wv2-bench-susp" -Nota "3 tabs"
```

Medición de procesos (incluye los `msedgewebview2.exe` cuyo `--user-data-dir` contiene el
patrón indicado):

```powershell
powershell -File experiments\webview2-windows\bench.ps1 -Seconds 15 -UserDataPattern "wv2-bench" -Nota "reposo"
```

## Límites conocidos de la multipestaña

- No hay arrastrar/reordenar ni scroll horizontal de pestañas: con muchas pestañas se
  reparten el ancho (mínimo visual ~el ancho disponible/n) y el título se elide.
- Sin favicons, spinner de carga ni restauración de sesión; la barra es GDI y no reacciona a
  `WM_DPICHANGED` (DPI fijado al crear la ventana).
- Cada pestaña es una WebView2 completa (renderer propio). La suspensión (`TrySuspend` +
  `MemoryUsageTargetLevel LOW`) recorta el working set de las ocultas (~66 MiB con 2
  ocultas) pero **no mata renderers ni baja la memoria privada**; para eso está el descarte
  completo (`--tab-mode discard`), que deja memoria casi plana con N pestañas (1 renderer
  activo) a cambio de perder estado en memoria al volver (scroll, JS, formularios, historial
  atrás/adelante): se recarga la URL actual guardada. Las pestañas `--tab` iniciales no se
  suspenden/descartan hasta el primer cambio de pestaña.
- Sin menú contextual de pestaña; `window.open` ignora features/tamaño de ventana y abre
  pestaña nueva en la misma ventana.

## Resultado y decisión

Ver **[`REPORT.md`](REPORT.md)** y `docs/BENCHMARK.md`. Resumen: gana en distribución
(~450 KB vs ~435 MB de CEF), arranque (~0,6 s vs ~1,7 s) y códecs (H.264/AAC + AV1/VP9 4K
con `powerEfficient=true`), pero en reposo usa **7 procesos / 327 MiB WS vs 5 / 307 MiB** de
CEF y en YouTube 4K60 AV1 gasta **0,42 de un núcleo vs 0,24** (aunque con ~15 % menos WS y
~26 % menos memoria privada). En reposo con pestañas = página interna (8 s, perfil temporal):

| Pestañas (reposo) | Procesos | WS | Privada |
|---|---:|---:|---:|
| 1 pestaña | 7 | 335 MiB | 161 MiB |
| 3 · `hide` (2 suspendidas) | 9 | 401 MiB | 246 MiB |
| 3 · `discard` (2 descartadas) | 7 | 338 MiB | 164 MiB |
| 5 · `hide` (4 suspendidas) | 11 | 428 MiB | 317 MiB |
| 5 · `discard` (4 descartadas) | 7 | 338 MiB | 167 MiB |

Con `discard` la memoria queda plana (~1 pestaña) sin importar el número de pestañas
(~−142 MiB WS y ~−150 MiB privada frente a `hide` con 5 pestañas, y −4 procesos).
**No supera la puerta** (≥30 % menos RAM y procesos): se queda como laboratorio/posible modo
ligero Windows, no como backend principal. Captura multipestaña:
`docs/capturas/despues-webview2-pestanas-windows.png`.
