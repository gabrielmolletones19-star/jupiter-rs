# Decisión de códecs y DRM (#106) — guía de prueba

> **Estado**: preparado el 2026-12-25 (sonda + guía + baseline CEF Linux). **Sonda Windows
> ejecutada el 2026-12-28** (CEF 158 y WebView2 159; JSON en `pruebas/`). **Falta la matriz
> de webs con cuentas/servicios reales** y decidir. Contexto técnico y alternativas:
> [`CODECS.md`](CODECS.md). Backlog: [`ROADMAP.md`](ROADMAP.md) (Ahora #2). Issue:
> [#106](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/106).

## 1. Sonda local (sin cuentas ni red)

Abre [`pruebas/codecs.html`](pruebas/codecs.html) en cada motor y copia el JSON del bloque
«Informe» como comentario en el issue #106. La página no hace peticiones de red: comprueba
`canPlayType`, `MediaSource.isTypeSupported`, `mediaCapabilities.decodingInfo` y
`requestMediaKeySystemAccess` (Widevine, PlayReady, ClearKey).

```bash
# Desde la raíz del repo (master), sirve la sonda en local:
python3 -m http.server 8799 --bind 127.0.0.1
# En otra terminal, abre la URL en el navegador que quieras probar:
#   http://127.0.0.1:8799/docs/pruebas/codecs.html
```

- **Jupiter CEF (master)**: `./jupiter-rs http://127.0.0.1:8799/docs/pruebas/codecs.html`
  (en Windows: `.\target\release\jupiter-rs.exe http://127.0.0.1:8799/docs/pruebas/codecs.html`).
- **WebView2 PoC (Windows)**, rama `experiments/webview2-windows-avances`:

  ```powershell
  git fetch origin
  git worktree add ..\jupiter-wv2 origin/experiments/webview2-windows-avances
  cd ..\jupiter-wv2
  scripts\build.cmd build --release --manifest-path experiments\webview2-windows\Cargo.toml
  experiments\webview2-windows\target\release\jupiter-webview2-poc.exe `
    --url "http://127.0.0.1:8799/docs/pruebas/codecs.html" `
    --user-data "$env:TEMP\wv2-codecs" --log "$env:TEMP\wv2-codecs.log"
  ```

  Usa el **runtime compartido de Edge** (no el fixed runtime) para DRM; anota la versión de
  Edge/runtime. Si el puerto 8799 no está accesible desde la PoC, sirve la sonda desde la raíz
  del worktree o usa `--url "file:///C:/ruta/al/repo/docs/pruebas/codecs.html"`.
- **WebKitGTK PoC (Linux)**, rama `experiments/webkitgtk-linux`:

  ```bash
  git worktree add ../jupiter-wk origin/experiments/webkitgtk-linux
  cd ../jupiter-wk/experiments/webkitgtk-linux
  cargo build --release --locked            # dependencias: ver README de la rama
  ./target/release/jupiter-webkitgtk-poc --temp-profile \
    --url "http://127.0.0.1:8799/docs/pruebas/codecs.html" --log /tmp/wk-codecs.log
  ```

- **Edge/Chrome** instalado (referencia): abre la misma URL y copia el JSON.

## 2. Baseline medido: CEF 158.1.1 en Linux (2026-12-25)

Sonda ejecutada en el X270 con Jupiter `master`, perfil temporal, Xvfb/llvmpipe
([JSON completo](pruebas/resultado-cef-158-linux-2026-12-25.json)):

| Capacidad | Resultado |
|---|---|
| H.264 (`avc1.42E01E` / `avc1.640028`) | ❌ `canPlayType=""`, `MediaSource=false`, `mediaCapabilities.supported=false` |
| AAC-LC (`mp4a.40.2`) | ❌ `canPlayType=""`, `MediaSource=false`, `mediaCapabilities.supported=false` |
| HEVC (`hvc1…`) | ❌ `canPlayType=""`, `MediaSource=false` |
| VP9 (WebM y MP4), AV1 1080p/4K, Opus, Vorbis, MP3 | ✅ `canPlayType="probably"`, `MediaSource=true` |
| `mediaCapabilities` VP9 4K60 / AV1 4K60 | `supported=true`, `smooth=true`, `powerEfficient=false`* |
| EME: `requestMediaKeySystemAccess` y `MediaKeys` | La API existe en el build |
| Widevine / PlayReady / PlayReady recommendation / ClearKey | ❌ `NotSupportedError` en los cuatro |
| `navigator.userAgentData` | Google Chrome 158 (inyectado por Jupiter; fallo CEF #23) |

\* En Xvfb/llvmpipe no hay GPU real, así que `powerEfficient` no informa de aceleración por
hardware; repetir la sonda en display real con GPU para ver ese dato. Referencia previa en
Windows/Victus (CEF 158): AV1 4K60 `powerEfficient=true`; ver [`EXPERIMENTOS.md`](EXPERIMENTOS.md)
y [`BENCHMARK.md`](BENCHMARK.md).

### Baseline medido: Windows 11 (Victus, AMD RX 6550M) — 2026-12-28

Misma sonda [`pruebas/codecs.html`](pruebas/codecs.html) con perfil temporal:
[CEF 158.1.1 (Jupiter master)](pruebas/resultado-cef-158-windows-2026-12-28.json) y
[WebView2 159 (runtime Edge compartido 159.0.4402.78)](pruebas/resultado-webview2-windows-2026-12-28.json).

| Capacidad | CEF 158.1.1 (Windows) | WebView2 159 (Windows) |
|---|---|---|
| H.264 (`avc1.42E01E` / `avc1.640028`) | ❌ `canPlayType=""`, `MediaSource=false`, `mediaCapabilities.supported=false` | ✅ `canPlayType="probably"`, `MediaSource=true`, `supported=true`, `smooth=true`, `powerEfficient=true` |
| AAC-LC (`mp4a.40.2`) | ❌ `canPlayType=""`, `MediaSource=false`, `supported=false` | ✅ `canPlayType="probably"`, `MediaSource=true`, `supported=true`, `smooth=true`, `powerEfficient=true` |
| HEVC (`hvc1.`) | ❌ `canPlayType=""`, `MediaSource=false` | ❌ `canPlayType=""`, `MediaSource=false` |
| VP9 (WebM y MP4) | ✅ `canPlayType="probably"`, `MediaSource=true`, 4K60 `supported=true`, `powerEfficient=false` | ✅ `canPlayType="probably"`, `MediaSource=true`, 4K60 `supported=true`, `powerEfficient=true` |
| AV1 1080p/4K | ✅ `canPlayType="probably"`, `MediaSource=true`, 4K60 `supported=true`, `powerEfficient=true` | ✅ `canPlayType="probably"`, `MediaSource=true`, 4K60 `supported=true`, `powerEfficient=true` |
| Opus / Vorbis / MP3 | ✅ `probably`, `MediaSource=true` | ✅ `probably`, `MediaSource=true` |
| EME `requestMediaKeySystemAccess` | `NotSupportedError` en Widevine, PlayReady, PlayReady recommendation y ClearKey | **Disponible** en los cuatro (`com.widevine.alpha`, `com.microsoft.playready`, `com.microsoft.playready.recommendation`, `org.w3.clearkey`) |
| `userAgentData` | Google Chrome 158 | Google Chrome 159 + `Edg/159` (runtime Edge) |

Lectura: CEF Windows repite el resultado de Linux (sin H.264/AAC/HEVC ni EME) y confirma que
AV1 4K60 usa aceleración hardware; WebView2 con el runtime compartido de Edge **sí** trae
H.264/AAC y EME con Widevine/PlayReady/ClearKey (HEVC no en esta máquina). Esto respalda la
opción **B (canal Windows "full" con WebView2)** si DRM/streaming con cuentas es requisito; la
decisión final sigue pendiente de la matriz de webs reales con cuentas de prueba.

### Reproducción local real de `<video>` (2026-12-28)

Fixture local (mismo Windows/Victus, página con dos `<video muted autoplay>`): un MP4 de 2 s
H.264 + AAC generado con `ffmpeg` (`libx264`+`aac`) y un WebM VP9 + Opus. Resultados JSON:
[CEF](pruebas/resultado-reproduccion-local-cef-windows-2026-12-28.json),
[Edge 159](pruebas/resultado-reproduccion-local-edge-windows-2026-12-28.json),
[PoC WebView2](pruebas/resultado-reproduccion-local-webview2-poc-windows-2026-12-28.json).

| Motor | MP4 H.264/AAC | WebM VP9/Opus | Aviso de vídeo no soportado |
|---|---|---|---|
| CEF 158.1.1 (Jupiter master) | ❌ error 4 (`DEMUXER_ERROR_NO_SUPPORTED_STREAMS`) | ✅ reproduce hasta `ended` | ✅ aparece el aviso automático con «Abrir en el navegador del sistema» y «Cerrar aviso» |
| Edge 159 (referencia headless) | ✅ reproduce hasta `ended` | ✅ reproduce hasta `ended` | n/d |
| PoC WebView2 159 (`webview2-windows-avances`) | ❌ `readyState=0`, `stalled` | ❌ `readyState=0`, `stalled` | n/d |

En la PoC WebView2 ambos vídeos quedaron atascados con el interceptor `WebResourceRequested`
de la PoC (la página sí cargó y la sonda de APIs de arriba confirma soporte de H.264/AAC); hay
que revisar/ajustar ese interceptor antes de usar la PoC como canal. Edge 159 reproduce ambos,
así que el runtime compartido de Edge sí decodifica H.264/AAC en esta máquina.

## 3. Matriz de webs (manual, con cuentas de prueba)

Anotar ✅/❌ + códec/error en cada celda (pegar en el issue #106). En YouTube, usar clic derecho
→ «Estadísticas para nerds» para confirmar códec/resolución. No usar cuentas principales ni
datos personales.

| Web / prueba | CEF Windows (.exe) | WebView2 PoC Windows | CEF Linux | WebKitGTK PoC Linux |
|---|---|---|---|---|
| YouTube 1080p60 (VP9/AV1) | | | | |
| YouTube 4K60 | | | | |
| X / Instagram / TikTok (MP4 H.264/AAC) | | | | |
| Videollamada (Jitsi Meet u otra) | | | | |
| Netflix (DRM) | | | | |
| Disney+ (DRM) | | | | |
| Spotify Web (DRM) | | | | |

Para cada fila anotar también: SO, máquina/GPU, runtime (CEF 158.1.1 / Edge WebView2
`<versión>` / WebKitGTK `<versión>`), y si hubo audio/vídeo real o solo pantalla de error.

## 4. Recursos a medir (misma máquina, mismo contexto)

Con los scripts existentes (`scripts/bench.ps1` en Windows, `scripts/bench.sh` en Linux) y
anotando en [`BENCHMARK.md`](BENCHMARK.md) (resumen) y en el issue:

- **Reposo**: procesos, WS o PSS, memoria privada, CPU (de un núcleo o % total).
- **Vídeo**: YouTube 1080p60 y 4K60 con el mismo códec/calidad forzada, frames perdidos,
  CPU de todos los procesos, RAM.
- **Arranque** y tamaño de distribución.
- Datos previos: CEF Windows 5 proc/307 MiB WS en reposo y 4K60 AV1 0,23–0,25 núcleo;
  WebView2 7/327 MiB WS y 4K60 0,42 núcleo (ver BENCHMARK). Repetir con la PoC
  `experiments/webview2-windows-avances` (suspensión de pestañas) si se evalúa como canal.

## 5. Opciones y criterios de decisión

| Opción | Qué da | Coste/riesgo | Cuándo elegirla |
|---|---|---|---|
| **A. Solo fallback (actual)** | CEF `master` + aviso automático de vídeo no soportado + «Abrir en el navegador del sistema» | Cero cambios de motor; no reproduce H.264/AAC integrado ni DRM | Si se prioriza un solo motor/una sola base y no es imprescindible streaming DRM |
| **B. Canal Windows «full» con WebView2** | H.264/AAC/HEVC/AV1/VP9 HW + PlayReady/Widevine del runtime compartido de Edge; exe ~409 KB | Solo Windows; más RAM/CPU en reposo y 4K (medido: +20 MiB WS reposo, +~75 % CPU 4K); hay que portar UI/estado y mantener dos backends; DRM depende del runtime de Edge | Si el objetivo es que Windows sea compatible con webs H.264/DRM sin tocar el `master` CEF |
| **C. Build de CEF con códecs** (propio o de terceros auditado) | Mantiene CEF/paridad Windows+Linux y añade H.264/AAC (+HEVC) | Licencias/patentes al redistribuir; build propio muy pesado; builds de terceros sin auditar no se meten; mantenimiento en cada CEF nuevo | Solo con revisión legal y una build reproducible/auditada en CI |
| **D. Reproductor nativo fallback** (FFmpeg/OpenH264) | Reproduce MP4 H.264/AAC fuera de `<video>` | Integración con la web limitada (abrir en reproductor/ventana aparte); no resuelve DRM; más superficie de dependencias | Si A no basta y B/C no se aceptan |

La puerta de sustitución de motor de `AGENTS.md` (≥30 % menos RAM/PSS y procesos, CPU/1080p
no peor, paridad) sigue aplicando a cualquier candidato que quiera ser el motor por defecto;
un canal «full» opcional en Windows (B) se decide por **compatibilidad**, con sus cifras
anotadas y sin degradar el canal CEF.

**Decisión esperada**:
- Si DRM/streaming con cuentas es requisito para el público objetivo → **B en Windows** (runtime
  compartido) + **A en Linux** (o WebKitGTK sin DRM no cubre el requisito).
- Si no lo es → **A** y dejar H.264/AAC documentado como limitación conocida; quizá **D** más
  adelante para vídeo incrustado.
- **C** solo si hay visto bueno legal y CI capaz de construir/verificar la build.

## 6. Checklist para cerrar #106

- [x] Sonda local en el issue: CEF Windows y WebView2 Windows (2026-12-28), CEF Linux
      (2026-12-25); WebKitGTK Linux: EME ausente según `EXPERIMENTOS.md` (falta JSON completo de
      la sonda si se quiere paridad de formato).
- [ ] Matriz de webs completada (con cuentas de prueba).
- [ ] Recursos y arranque medidos y anotados en `BENCHMARK.md`.
- [ ] Decisión escrita en `CODECS.md` + `ESTADO.md` y `ROADMAP.md` actualizado (items de
      seguimiento creados si toca).
