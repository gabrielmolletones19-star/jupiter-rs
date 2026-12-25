# Códecs, DRM y compatibilidad de vídeo — seguimiento

Última revisión: **2026-12-22** · Issue de seguimiento:
[#106](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/106).

Este documento registra qué reproduce Jupiter Rust hoy, por qué faltan códecs y qué alternativas
gratuitas hay para mejorar la compatibilidad sin romper la ligereza ni la portabilidad.
**Plan de prueba y decisión (#106)**: [`CODECS-DECISION.md`](CODECS-DECISION.md) ·
**sonda interactiva**: [`pruebas/codecs.html`](pruebas/codecs.html).

## Estado actual (CEF 158 oficial)

| Capacidad | Estado | Notas |
|---|---|---|
| AV1 / VP9 / VP8, Opus / Vorbis, MP3 | ✅ | YouTube 4K va con AV1/VP9 y decodificación por hardware (D3D11 en Windows, VA-API en Linux con GPU compatible) |
| H.264 (AVC) y AAC | ❌ | El build oficial de CEF no incluye códecs propietarios |
| HEVC (H.265) | ❌ | Igual que H.264 |
| DRM Widevine | ❌ | CEF oficial no incluye el CDM; requiere acuerdo con Google y no es redistribuible libremente |
| DRM PlayReady | ❌ en CEF | WebView2/Edge sí lo trae con el runtime de Edge |
| PDF nativo | ❌ | Se abre con el visor externo del sistema (decisión actual) |

**Qué se nota al navegar:**

- YouTube y webs con VP9/AV1: ✅.
- Webs que solo sirven MP4 H.264/AAC (X, Instagram, TikTok, vídeo antiguo, cursos, algunas
  videollamadas): ❌ sin vídeo o sin audio.
- Netflix, Spotify Web, Disney+ y similares (DRM): ❌.

## Alternativas gratuitas (ordenadas por viabilidad)

### 1. WebView2 / Edge en Windows (gratis, ya hay PoC)

WebView2 usa el runtime de Microsoft Edge ya presente en Windows 10/11: trae **H.264/AAC**,
**AV1/VP9 con hardware**, PlayReady (DRM de Edge; Widevine de Edge en el runtime compartido, con
limitaciones conocidas en runtime fijo) y se actualiza con Windows/Edge.

- **PoC existente**: `experiments/webview2-windows` (sin merge).
- **Pros**: compatibilidad de códecs/DRM casi total en Windows, sin compilar nada, tamaño de
  distribución mucho menor (no empaqueta CEF).
- **Contras**: solo Windows; en la PoC usa más procesos/RAM en reposo y ~75 % más CPU en 4K que
  CEF; depende de Edge instalado (hoy casi universal en Windows 10/11).
- **Línea de trabajo**: probar la PoC con YouTube 4K, X, Instagram, una videollamada y un
  servicio con DRM; medir RAM/CPU/arranque; valorar un **modo de motor WebView2** o una build
  Windows "full" junto a la build CEF ligera. Es la vía más rápida para compatibilidad total en
  Windows.

### 2. CEF con decodificación del sistema (propuesta upstream)

El issue [chromiumembedded/cef#3559](https://github.com/chromiumembedded/cef/issues/3559)
propone habilitar códecs propietarios usando **decodificadores del sistema operativo** (Media
Foundation en Windows, GStreamer/VA-API en Linux) sin incrustar FFmpeg propietario. Si CEF lo
implementa, sería la mejor solución para seguir con CEF sin engordar el binario.

- **Seguimiento**: revisar el issue al actualizar el major de CEF.

### 3. Builds de CEF de terceros con códecs (gratis, no oficiales)

Existen builds/scripts de la comunidad con H.264/AAC (y HEVC): por ejemplo
[`amenophis/cef-codecs`](https://github.com/amenophis/cef-codecs) y
[`psmux/godwinmix-cef`](https://github.com/psmux/godwinmix-cef). Son builds no oficiales.

- **Riesgo**: procedencia/reproducibilidad, actualización con cada CEF nuevo y **patentes**
  H.264/AAC/HEVC al redistribuir. No meter binarios de terceros sin auditar cómo se compilan
  (idealmente compilarlos nosotros en CI/VM y revisar los flags).
- **Ventaja**: mantiene CEF (incluida la paridad Windows/Linux) y añade H.264/AAC.

### 4. Compilar CEF/Chromium propio con códecs

Compilar Chromium/CEF con `proprietary_codecs=true` y `ffmpeg_branding=Chrome` da H.264/AAC,
pero exige mucha máquina/tiempo (decenas de GB y horas), mantenimiento en cada actualización y
revisar las licencias de patentes (por eso CEF oficial no lo distribuye). No es viable en la PC
actual de 16 GB; sería cosa de CI grande o una VM potente.

### 5. Fallback «Abrir en el navegador del sistema» (ya disponible)

En el menú ☰ → **Abrir en el navegador del sistema**: abre la URL de la pestaña activa en el
navegador predeterminado de Windows (Edge/Chrome), que ya trae códecs y DRM. Es gratis,
inmediato y no cambia el motor; sirve como parche de compatibilidad para webs concretas
(Netflix, videollamadas H.264, etc.) mientras se decide una solución de fondo.

**Aviso automático (2026-12-25)**: si un `<video>`/`<audio>` del marco principal falla con
error de códec 3/4 (`MEDIA_ERR_DECODE`/`MEDIA_ERR_SRC_NOT_SUPPORTED`), el script inyectado
avisa por consola y se muestra en la página un aviso discreto con «Abrir en el navegador del
sistema» y «Cerrar aviso» (textos es/en/ru; `crates/jupiter-core/src/media_notice.rs`). El
botón navega a `https://jupiter.invalid/open-system`, interceptado en `client.rs` (sin red, sin
procesos extra). Limitación: si la web falla por DRM sin disparar error de medio (p. ej. un
mensaje propio de la web), el aviso no aparece y sigue estando el fallback del menú ☰.

### 6. Servo / GStreamer (largo plazo)

Servo es experimental y no tiene DRM; en Linux podría usar los códecs de GStreamer del sistema si
madura su stack de medios. No es una alternativa hoy.

## ¿Y si hacemos nuestro propio decodificador?

H.264 y AAC son estándares enormes y con carteras de patentes; escribir un decodificador desde
cero no es realista y tampoco resuelve las patentes. Lo que sí se puede hacer es reutilizar
decodificadores libres y poner la capa propia alrededor:

- **FFmpeg (LGPL)**: ya trae decodificadores H.264 y AAC y aceleración por hardware
  (D3D11VA/NVDEC/VA-API). El problema no es el código: CEF/Chromium oficial no lo compila con
  `proprietary_codecs=true` por patentes. Dos caminos:
  - compilar CEF con `proprietary_codecs=true` y `ffmpeg_branding=Chrome` (es un flag de build,
    no un códec nuevo) o usar una build auditada;
  - hacer un **reproductor nativo propio** (ventana aparte o popup) con FFmpeg/libavcodec para
    MP4 H.264/AAC cuando la web no pueda reproducir, con D3D11VA/VA-API. Integrarlo dentro de
    `<video>` de Chromium no tiene API pública de plugins de códecs, así que sería un fallback
    tipo «Abrir vídeo con el reproductor de Jupiter» o abrir el enlace.
- **OpenH264 (Cisco, BSD)**: binario H.264 que Cisco distribuye gratis y cubre las patentes de
  H.264 para sus binarios (lo usa Firefox para WebRTC). No cubre AAC ni es un plugin de códecs
  para `<video>` en Chromium; podría servir para un reproductor propio H.264.
- **AV1/VP9**: ya los decodifica Chromium (dav1d/libvpx) con hardware; no hace falta nada.
- **AAC**: decodificador en FFmpeg (LGPL) o fdk-aac (licencia de patentes aparte). No hay un
  «OpenAAC» con patentes cubiertas equivalente a OpenH264.

Conclusión: si se quiere una solución «propia» y gratis, lo realista es un reproductor nativo
con FFmpeg (LGPL) como fallback o una build de CEF con códecs; escribir H.264/AAC a mano no.
Revisar avisos LGPL/patentes antes de distribuir.

## DRM (Widevine / PlayReady)

- **Widevine** no está en CEF oficial: el CDM es binario, requiere licencia/acuerdo con Google y
  no se puede redistribuir libremente. Descartado para la build CEF.
- **PlayReady** viene con Edge/WebView2 en Windows (DRM de Microsoft). El runtime fijo de
  WebView2 tiene limitaciones con PlayReady (issue de WebView2Feedback #4632); el runtime
  compartido de Edge es la opción natural.
- Mientras tanto, el fallback «Abrir en el navegador del sistema» cubre Netflix/Spotify Web/etc.

## Licencias (nota, no asesoría legal)

H.264/AAC/HEVC tienen carteras de patentes (Via LA, Access Advance, etc.). Distribuir un build
propio con esos códecs puede requerir licencia según el uso/país; los navegadores comerciales
pagan y por eso CEF oficial no los incluye. WebView2/Edge delega en el runtime de Microsoft, que
ya los licencia. Antes de publicar una build con códecs propios o de terceros, revisar el tema.

## Rutina de seguimiento

Revisar cada ~2 meses o al subir el major de CEF / Edge. Antes de decidir #106, ejecutar la
[guía de prueba y decisión](CODECS-DECISION.md) y pegar la sonda en el issue:

- [ ] Estado del issue CEF #3559 (códecs con decoders del sistema).
- [ ] Builds de CEF con códecs de terceros (versiones, cambios, si son reproducibles).
- [ ] Novedades de WebView2 en Windows (runtime, DRM, rendimiento) y si aparece algo similar en
      Linux.
- [ ] Probar la matriz real: YouTube 4K, X, Instagram, una videollamada y un servicio con DRM.
- [ ] Si cambia el motor o se añade códec, medir RAM/CPU/arranque y actualizar
      `docs/BENCHMARK.md`, `docs/MAPA.md` y este documento.
