# Jupiter WebView2 PoC (Windows, experimental)

PoC mínima de navegador en **Rust + WebView2** (runtime Chromium/Edge ya instalado en
Windows) para medir si conviene como backend alternativo a CEF en Windows. **No se mergea a
`master`**: es el laboratorio `experiments/webview2-windows`.

- Dependencias fijadas: `webview2-com = "=0.39.1"`, `windows = "0.62"` (resuelto `0.62.2`),
  `WebView2LoaderStatic` enlazado estáticamente; Rust 1.100.1, edición 2024.
- Runtime usado: **Microsoft Edge WebView2 Runtime 159.0.4402.72** (instalado en el sistema).
- Binario release: **409 088 B** (~400 KB), sin DLLs propias de CEF.

## Qué demuestra

- Ventana Win32 mínima con un `ICoreWebView2Controller` ocupando el área cliente
  (viewport 1582×942 físicos = 1266×754 CSS a 125 %, igual que la vista de CEF).
- Página de inicio interna (`data:text/html`) con buscador, accesos y estética de Jupiter.
- Script de inicialización (`AddScriptToExecuteOnDocumentCreated`) antes de los scripts de la
  página (marca `window.__JUPITER_WV2_INIT__` y oculta cosméticos `#AC_ad`/`#cookie-banner`).
- Bloqueo de recursos con `AddWebResourceRequestedFilter` + `add_WebResourceRequested`
  (responde 403 a `/ad.png` y dominios de anuncios; el servidor ni recibe la petición).
- Atajos propios con `add_AcceleratorKeyPressed`: `F5`, `Alt+←/→`, `F12` (DevTools); foco al
  WebView en `WM_SETFOCUS`; `window.open` se abre en la misma vista (PoC de una vista).
- CDP opt-in solo si se define `JUPITER_WV2_CDP_PORT` (se pasa como
  `--remote-debugging-port=N --remote-allow-origins=*` al entorno WebView2).
- Log de marcas de tiempo en `--log <archivo>` (o `%TEMP%\jupiter-wv2-poc.log`).

## Uso

```powershell
scripts\build.cmd build --release --manifest-path experiments\webview2-windows\Cargo.toml

# Inicio normal (página interna)
experiments\webview2-windows\target\release\jupiter-webview2-poc.exe `
  --user-data "$env:TEMP\wv2-userdata" --log "$env:TEMP\wv2.log"

# URL inicial y CDP opt-in para automatización
$env:JUPITER_WV2_CDP_PORT = '9222'
experiments\webview2-windows\target\release\jupiter-webview2-poc.exe `
  --url "http://127.0.0.1:8799/wv2test" --user-data "$env:TEMP\wv2-userdata2" --log "$env:TEMP\wv2.log"
```

Medición de procesos (incluye los `msedgewebview2.exe` cuyo `--user-data-dir` contiene el
patrón indicado):

```powershell
powershell -File experiments\webview2-windows\bench.ps1 -Seconds 15 -UserDataPattern "wv2-bench" -Nota "reposo"
```

## Resultado y decisión

Ver **[`REPORT.md`](REPORT.md)** y `docs/BENCHMARK.md`. Resumen: gana en distribución
(409 KB vs ~435 MB de CEF), arranque (~0,6 s vs ~1,7 s) y códecs (H.264/AAC + AV1/VP9 4K con
`powerEfficient=true`), pero en reposo usa **7 procesos / 327 MiB WS vs 5 / 307 MiB** de CEF y
en YouTube 4K60 AV1 gasta **0,42 de un núcleo vs 0,24** (aunque con ~15 % menos WS y ~26 %
menos memoria privada). **No supera la puerta** (≥30 % menos RAM y procesos): se queda como
laboratorio/posible modo ligero Windows, no como backend principal. Captura:
`docs/capturas/despues-webview2-poc-windows.png`.
