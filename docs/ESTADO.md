# Estado actual — Jupiter Rust

> Foto del proyecto al **2026-12-25**. No es bitácora: el histórico está en
> [`docs/historial/`](historial/). Reglas: [`AGENTS.md`](../AGENTS.md) · Backlog:
> [`docs/ROADMAP.md`](ROADMAP.md).

## Foto rápida

- **Versión**: `0.2.3` — última release pública
  [v0.2.3](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3)
  (2026-12-24), Windows + Linux.
- **Rama estable**: `master` (CEF/Chromium 158.1.1, `cef = 158.1.1`).
- **Tests**: **187** OK (17 bin + 170 `jupiter-core`) — lo verifica `bash scripts/verify.sh`.
- **CI**: GitHub Actions Windows MSVC + Linux x64 (tests `--release --locked`, clippy
  `-D warnings` en Linux, build release; Linux comprueba que `libcef.so` precede a `libc.so.6`
  en `DT_NEEDED`).
- **Artefactos v0.2.3**: setup Windows 144,7 MB, portable Windows 199,0 MB, Linux `.tar.gz`
  388,0 MB, Linux `.deb` 271,3 MB (con `.desktop` e icono). Hashes en `SHA256SUMS*.txt`.
- **Motor**: CEF oficial. Sin H.264/AAC/HEVC ni DRM/Widevine/PlayReady (ver límites).
- **Licencia**: Jupiter Rust Attribution License 1.0 (JRAL-1.0, atribución visible).

## Qué hay en `master` (resumen)

- **UI nativa en Rust** (CEF Views): pestañas, barra, campo de direcciones con autocompletado,
  búsqueda en página, barra de marcadores, menú ☰, popup nativo de Escudos, pantalla completa
  HTML, i18n es/en/ru con auto-detección.
- **Navegación**: pestañas (abrir/cerrar/reordenar por teclado y paleta), sesión persistente,
  arranque dormido, historial y marcadores propios, importar historial
  (Chrome/Edge/Brave/Firefox) y marcadores HTML, zoom, atajos completos, paleta `Ctrl+K`.
- **Memoria**: Memory Saver v3 (`paging.bin` gzip, snapshot de formularios/scroll,
  `sleep_never`, audio-aware, LRU por presión de RAM, indicador `◌ N · ~X MB`) y arranque con
  pestañas de fondo dormidas.
- **Privacidad**: Escudos (`adblock-rust` + EasyList/EasyPrivacy/uBO, cosméticos, scriptlets,
  avisos de cookies, YouTube), allowlist por sitio, Solo HTTPS opt-in, modo incógnito real
  (`RequestContext` en memoria), página Privacidad para borrar historial/cookies/caché/lista.
- **Compatibilidad**: fallback «Abrir en el navegador del sistema» en el menú ☰ y aviso
  automático in-page cuando un `<video>`/`<audio>` falla por códec no soportado
  (H.264/AAC/DRM), con botón para abrir la página en el navegador del sistema y cerrar el aviso.
- **Datos**: bóveda local de contraseñas AES-256-GCM + autollenado/guardado, perfiles múltiples,
  perfil aislado/portable, instancia única (named pipe / socket Unix).
- **Descargas**: nativas a `~/Downloads` con nombre saneado/único, pausar/reanudar/cancelar,
  abrir/abrir PDF/carpeta/vaciar lista.
- **Extras**: páginas internas (Ajustes, Historial, Marcadores, Contraseñas, Perfiles,
  Actualizaciones, Juegos 2048/Serpiente/Doom, Nueva pestaña con widgets, Clima opt-in, Paleta),
  actualizador nativo, release automática, `.deb` + `.desktop`, DevTools integrado y CDP opt-in
  (`JUPITER_CDP_PORT>0`).
- **Arquitectura**: núcleo puro en `crates/jupiter-core` y capa neutral `EngineBackend`
  (`src/engine.rs`) con `CefBackend`; UI aún ligada a CEF Views.

## Decisión de motor (resumen)

`master` sigue en **CEF**. Puerta para promover otro motor: ≥30 % menos RAM/PSS y procesos que
CEF en la misma máquina, CPU/1080p no peor y paridad en la matriz de webs/formularios/login.
Ningún candidato la ha pasado todavía con paridad (detalle y cifras en
[`EXPERIMENTOS.md`](EXPERIMENTOS.md) y [`BENCHMARK.md`](BENCHMARK.md)). Para la decisión de
códecs/DRM (#106) hay guía de prueba en [`CODECS-DECISION.md`](CODECS-DECISION.md), sonda
interactiva en [`pruebas/codecs.html`](pruebas/codecs.html) y **sonda Windows 2026-12-28**:
CEF 158 sin H.264/AAC/HEVC/EME; WebView2 159 con H.264/AAC/VP9/AV1 HW y EME
Widevine/PlayReady/ClearKey (HEVC no); en reproducción local real MP4 H.264/AAC, CEF da error 4
y muestra el aviso automático, Edge 159 reproduce, y la PoC WebView2 quedó en `stalled` con su
interceptor (revisar); falta matriz de servicios reales con cuentas:

| Candidato | Resultado medido | Estado |
|---|---|---|
| **WebView2** (Windows) | Exe 409 KB; H.264/AAC/HEVC/AV1/VP9 HW y DRM; reposo 7 procs/327 MiB WS vs CEF 5/307; 4K60 AV1 1103 MiB/0,42 núcleo vs CEF 1289/0,24–0,25; arranque ~608 vs ~1663 ms | Laboratorio; candidato a **canal "full" Windows** (decisión #106) |
| **WebKitGTK** (Linux) | Reposo 3 procs/186 MiB PSS vs CEF 8/423; YouTube 1080p60 VP9 1102,6 PSS (CEF 1146); con H.264+VA-API 953,1 PSS/159,1 % CPU (CEF VP9 123,6 %); sin EME; UI nueva | Laboratorio; candidato a **modo ligero Linux** |
| **wry/Tauri** | Binario 923 KB; `discard` 4 procs/~227 MiB PSS planos con 1/3/5 pestañas; sin intercepción de red ni DRM; shell sobre WebKitGTK/WebView2 | No es un motor; opción de shell ligero |
| **Servo 0.9** | S0–S5: sin MSE/YouTube, APIs faltantes, sin VA-API ni DRM | Congelado en laboratorio |
| **Flags CEF** | `SitePerProcess` off / límite de renderers: ~−3,4 % PSS como máximo | No promocionado |
| Gecko/Firefox | Sin API de embedding de escritorio | Descartado |

## Límites conocidos

- **H.264/AAC/HEVC y DRM** no están en el CEF oficial: YouTube va con VP9/AV1, pero webs solo
  H.264/MP4 y streaming con DRM fallan. Fallback manual: menú ☰ → «Abrir en el navegador del
  sistema». Decisión en issue #106 / [`CODECS.md`](CODECS.md).
- **Extensiones de Chrome**: API eliminada en Chromium M128; imposibles en CEF 158.
- **PDF**: se abre con el visor externo del sistema (no hay visor integrado).
- **Arrastrar pestañas con ratón**: pendiente (#108); sí se reordenan con teclado/paleta.
- **Accesibilidad**: nombres accesibles UIA y foco corregidos; falta validación con lector de
  pantalla real (#109); CEF `LabelButton` no expone rol/estado checked (va en el nombre).
- **Windows**: instalador y portable sin firma de código (SmartScreen avisa; #105).
- **Linux**: GUI validada en Xvfb; falta prueba en escritorio real X11/Wayland, HiDPI y VA-API
  con GPU compatible (#107). Paquetes: `.deb` y `.tar.gz`; opcional rpm/AppImage (#126).
- **Sin sincronización** entre dispositivos.
- **Mica** en Windows: DWM acepta los atributos pero las vistas CEF Views son opacas; queda
  experimental y apagado (`mica=0`).

## Frentes abiertos

Ver [`ROADMAP.md`](ROADMAP.md) e issues abiertos:
[#105](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/105) firma,
[#106](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/106) códecs/DRM,
[#107](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/107) Linux real,
[#108](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/108) arrastrar pestañas,
[#109](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/109) lector de pantalla,
[#126](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/126) empaquetado Linux.

## Cómo se verifica

`bash scripts/verify.sh` ejecuta tests `--release --locked`, clippy `-D warnings`, `git diff
--check`, comprobación de enlaces internos y compara el número de tests con este archivo.
El CI de GitHub ejecuta el equivalente en Windows y Linux.

## Histórico

- [`historial/ESTADO-2026-12.md`](historial/ESTADO-2026-12.md): estado/bitácora hasta 2026-12-24.
- [`historial/PLAN-EJECUCION-2026-12.md`](historial/PLAN-EJECUCION-2026-12.md): plan y bitácora operativa.
- [`historial/PLAN-RAMAS-2026-12.md`](historial/PLAN-RAMAS-2026-12.md), [`historial/MAPA-2026-12.md`](historial/MAPA-2026-12.md),
  [`historial/BENCHMARK-2026-12.md`](historial/BENCHMARK-2026-12.md), [`historial/README-2026-12.md`](historial/README-2026-12.md).
