# Jupiter WebKitGTK PoC (Linux, experimental)

PoC mínima de navegador en **Rust + WebKitGTK 4.1 (GTK3)** para evaluar WebKitGTK/WPE
como motor alternativo más ligero que CEF en Linux. Rama experimental
`experiments/webkitgtk-linux`; **no se mergea a `master`**.

> **Estado: COMPILADO Y MEDIDO EN LINUX (2026-12-24, Xvfb/llvmpipe).** La PoC se
> escribió inicialmente en Windows (Victus) sin GTK3/WebKitGTK; el 2026-12-24 se
> compiló en Linux Mint 22.2 con WebKitGTK 2.52.6 + GTK 3.24.41 (corregido
> `WebViewExt::settings` ambiguo) y se ejecutó bajo Xvfb: fixture y `example.com`
> cargan y cierran limpios, y **YouTube reproduce vídeo real** (VP9 + Opus/E-AC-3,
> frames avanzando y 0 perdidos con `--media-probe` + gesto real de `xdotool`). YouTube
> eligió 480p30–720p60 por ABR en Xvfb (no 1080p/4K); algunas cargas anónimas seguidas
> devolvieron `errorCode: "auth"` (bot-check) y se resolvió reintentando. Sondas JS de
> la fixture: `MediaSource` sí para H.264/AAC/VP9/AV1/HEVC, `mediaCapabilities`
> H.264/AV1 soportadas, WebGL2 operativo (llvmpipe), cosméticos OK y **EME no
> disponible** (ni Widevine ni ClearKey: este build de WebKitGTK no expone
> `requestMediaKeySystemAccess`). En esta GPU Skylake no hay VA-API para VP9/AV1; con
> `--force-h264` YouTube usa **H.264 + VA-API (`vah264dec`)** y el PSS a 1080p60 baja de
> 1102,6 a **953,1 MiB** (−13,6 %), por debajo de CEF `master` (1058–1146 MiB). Sin
> sonido audible verificado y pendientes atajos/webs reales. Ver
> [`RESULTADOS-LINUX.md`](RESULTADOS-LINUX.md).
>
> **Resumen medido (Xvfb, perfil temporal):** binario **701 528 B**; fixture **3 proc /
> 186,4 MiB PSS / 3,6 % de un núcleo / arranque 1063 ms**; `example.com` **3 proc /
> 188,2 MiB PSS / 0,0 % / 1154 ms**; YouTube cargando página **4 proc / 789,9 MiB PSS /
> 19,3 % / 9735 ms**; YouTube reproduciendo en Xvfb (480p30 VP9) **4 proc / 859,3 MiB
> PSS / 94,4 % de un núcleo con llvmpipe / 0 frames perdidos**; YouTube 1080p60 VP9 en
> display real X11 **4 proc / 1102,6 MiB PSS / 1439,8 MiB RSS / 165,7 % de un núcleo /
> 1 frame perdido de 503**; con `--force-h264` + VA-API **4 proc / 953,1 MiB PSS /
> 1291,9 MiB RSS / 159,1 % de un núcleo / 0 perdidos de 537** (vídeo local H.264 1080p60:
> 197,2 MiB PSS / 31,7 % CPU); vs CEF `master` 1080p60: 1146 MiB PSS VP9 o 1058 MiB PSS
> AV1 en la misma máquina; en reposo CEF 423 MiB vs WebKitGTK ~186–227 MiB); **0 procesos
> huérfanos** al cerrar. No es comparable 1:1 todavía (CEF es el navegador completo y
> WebKitGTK una PoC mínima; falta verificar sonido).

## Prueba en Linux en un comando

Desde `experiments/webkitgtk-linux` (instala antes las dependencias de abajo):

```bash
chmod +x scripts/run-linux.sh scripts/measure.sh
./scripts/run-linux.sh --fixture --label "reposo fixture" --smoke 15 --seconds 10
```

`run-linux.sh` hace todo el ciclo: `cargo build --release --locked`, smoke test con
perfil temporal, `--smoke N` (autocierre limpio) y `timeout` externo, llama a
`scripts/measure.sh` (procesos, PSS/RSS/privada, CPU, arranque y cierre) y **añade el
resumen con fecha y entorno a [`RESULTADOS-LINUX.md`](RESULTADOS-LINUX.md)**. Para
YouTube:

```bash
./scripts/run-linux.sh --url "https://www.youtube.com/watch?v=aqz-KE-bpKQ" \
  --label "YouTube 1080p60" --smoke 25 --seconds 15 --settle 8
# Reproducción real (clic de usuario con xdotool + sonda de vídeo + medición):
python3 scripts/test-youtube-linux.py "https://www.youtube.com/watch?v=aqz-KE-bpKQ" 1280 860 youtube 45
```

Si solo quieres probar a mano sin medir: `./target/release/jupiter-webkitgtk-poc
--temp-profile --smoke 15 --url https://example.com/ --log /tmp/wk.log`.

## Qué demuestra

- Ventana GTK3 con un `WebView` de WebKitGTK ocupando toda la ventana (tamaño 1280×860,
  opciones `--window-size WxH`, `--maximized` / `--fullscreen`).
- **Sonda de vídeo** (`--media-probe`): cada 2 s vuelca al log el estado de `<video>` y,
  en YouTube, `getStatsForNerds()` (resolución, códecs, frames perdidos) con
  `MEDIA sample=N {...}`.
- Carga de URL por argumento (`--url` o posicional): YouTube 1080p/4K, `example.com`,
  fixture local con anuncios y cookie banner, o cualquier URL.
- Sin URL abre una **fixture interna** (`pages/fixture.html`, embebida con `include_str!`)
  con `#AC_ad`, `.ad-slot` y `#cookie-banner`, que además muestra en pantalla:
  marca del script de usuario, `display` calculado de los cosméticos, UA, soporte de
  códecs (`MediaSource.isTypeSupported` + `mediaCapabilities`), EME (Widevine/ClearKey)
  y WebGL.
- **Script de usuario** inyectado al inicio del documento (`UserScript` en
  `UserContentManager`): deja `window.__JUPITER_WK_INIT__ = 1` y añade
  `style#jupiter-wk-cosmetic` con `#AC_ad, #cookie-banner, .ad-slot { display: none !important }`
  (equivalente al cosmético de Escudos y a la PoC de WebView2). Se desactiva con
  `--no-cosmetic`.
- **Perfil temporal** (`--temp-profile` → `WebContext::new_ephemeral()`, sin datos en
  disco) o persistente (`--user-data <DIR>` / `~/.local/share/jupiter-webkitgtk-poc`).
- **Atajos**: `F5` recargar, `F11` pantalla completa, `F12` DevTools (WebInspector),
  `Alt+←/→` atrás/adelante, `Ctrl+Q` salir. También `enter-fullscreen`/`leave-fullscreen`
  de HTML5 (p. ej. botón de pantalla completa de YouTube).
- `window.open` / `target=_blank` se abren en la misma vista (`POPUP_SAME_TAB` en el log).
- **Log con marcas de tiempo** (`--log <archivo>`): `INICIO`, `GTK_INIT_OK`, `CONTEXTO`,
  `SCRIPT`, `WEBVIEW`, `USER_AGENT`, `VENTANA`, `NAVEGAR`, `LOAD_STARTED/COMMITTED/FINISHED`,
  `KEY ...`, `SALIDA`. El `LOAD_FINISHED` sirve para medir arranque.

No integra todavía `jupiter-core` ni Escudos reales (adblock); mide el coste del runtime,
el peso de distribución, códecs y la viabilidad técnica del shell GTK.

## Archivos

| Archivo | Qué es |
|---|---|
| `Cargo.toml` | Crate independiente (`[workspace]` propio), `webkit2gtk = "=2.0.2"` (features `v2_26`) y `gtk = "0.18"`. |
| `Cargo.lock` | Lockfile generado con `cargo generate-lockfile` (mismas versiones de crates en Linux). |
| `src/main.rs` | Toda la PoC (~690 líneas comentadas en español). |
| `pages/fixture.html` | Fixture local autónoma de anuncios/cookies + sondas de códecs/EME/WebGL. |
| `scripts/run-linux.sh` | Comando único Linux: build + smoke con `--smoke`/`timeout` + `measure.sh` + resumen en `RESULTADOS-LINUX.md`. |
| `scripts/measure.sh` | Medición Linux: procesos, PSS/RSS/privada, CPU y arranque. |
| `scripts/test-youtube-linux.py` | Prueba de reproducción real de YouTube bajo Xvfb con `xdotool` y `--media-probe`; mide PSS/RSS/privada y CPU durante la reproducción. |
| `RESULTADOS-LINUX.md` | Resultados reales en Linux: tabla, matriz funcional, reproducción YouTube y ejecuciones registradas. |
| `REPORT.md` | Hipótesis, evaluación previa y validación real en Linux (incluye reproducción YouTube). |

## Dependencias del sistema

La PoC enlaza contra **`webkit2gtk-4.1`** (GTK3 + libsoup3) y **GTK3**. No funciona con
`libwebkit2gtk-4.0-dev` (libsoup2). Rust ≥ 1.70 (edición 2021); `pkg-config` debe
encontrar `webkit2gtk-4.1` y `gtk+-3.0`.

### Linux Mint / Debian / Ubuntu (paquetes exactos)

Para **Linux Mint 22 (base Ubuntu 24.04)** / **Debian 12+** / **Ubuntu 24.04+**:

```bash
sudo apt update
sudo apt install -y \
  build-essential pkg-config \
  libgtk-3-dev libwebkit2gtk-4.1-dev \
  gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
  gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly \
  gstreamer1.0-libav gstreamer1.0-vaapi \
  procps psmisc sysstat time
```

Qué aporta cada grupo:

| Paquete(s) | Para qué |
|---|---|
| `build-essential pkg-config` | Enlazar Rust y detectar `webkit2gtk-4.1`/`gtk+-3.0`. |
| `libgtk-3-dev libwebkit2gtk-4.1-dev` | Cabeceras y `.pc` de GTK3 y WebKitGTK 4.1 (libsoup3). **No sirve `libwebkit2gtk-4.0-dev`** (libsoup2). |
| `gstreamer1.0-plugins-base/good/bad/ugly` + `gstreamer1.0-libav` | Medios: VP9/AV1/Opus según plugins, **H.264/AAC con `libav`** y `vaapi`. |
| `gstreamer1.0-vaapi` | Decodificación por hardware VA-API (Intel HD 520: H.264/VP8/VP9; AV1 no por HW). |
| `procps psmisc sysstat time` | `ps`/`pgrep`, `ps_mem`, `pidstat`, `time` para medir. |

- **Linux Mint 21 / Ubuntu 22.04**: comprueba antes si existe `libwebkit2gtk-4.1-dev`
  (`apt-cache policy libwebkit2gtk-4.1-dev`). Si solo hay `libwebkit2gtk-4.0-dev`
  (API 4.0, libsoup2), este crate no compila tal cual; usa **Mint 22 / Ubuntu 24.04** o
  una fuente/backport con `4.1`. En Ubuntu 22.04 actualizado suele estar `4.1`, pero
  conviene verificarlo.
- **H.264/AAC**: si la fixture dice `no` o YouTube no reproduce, instala
  `gstreamer1.0-libav` y/o `gstreamer1.0-plugins-ugly` y comprueba con
  `gst-inspect-1.0 | grep -E 'avdec_h264|avdec_aac|openh264'`. En Debian, `libav` está
  en `main`; las patentes H.264/AAC son responsabilidad del usuario/distro.
- Comprueba versiones antes de compilar:

```bash
pkg-config --modversion webkit2gtk-4.1   # esperado >= 2.36 (Mint 22 suele traer 2.44/2.48)
pkg-config --modversion gtk+-3.0
gst-inspect-1.0 | grep -E 'avdec_h264|avdec_aac|vp9dec|av1dec|dav1d|vaapidecodebin'
```

Si falta algún paquete de cabeceras, el error de Cargo sale del `build.rs` de
`webkit2gtk-sys` (`pkg-config` no encuentra `webkit2gtk-4.1` o `gtk+-3.0`).

### Fedora

```bash
sudo dnf install gcc pkgconf-pkg-config gtk3-devel webkit2gtk4.1-devel
sudo dnf install gstreamer1-plugins-base gstreamer1-plugins-good \
                 gstreamer1-plugins-bad-free gstreamer1-plugins-ugly-free \
                 gstreamer1-libav
# H.264/AAC en Fedora suele requerir RPM Fusion:
#   sudo dnf install gstreamer1-plugins-bad-freeworld gstreamer1-plugins-ugly
#   (y gstreamer1-plugin-openh264 si está disponible)
sudo dnf install procps-ng psmisc sysstat time
```

### Arch Linux

```bash
sudo pacman -S --needed base-devel pkgconf gtk3 webkit2gtk-4.1
sudo pacman -S --needed gst-plugins-base gst-plugins-good gst-plugins-bad \
                       gst-plugins-ugly gst-libav gst-plugin-va
sudo pacman -S --needed procps-ng psmisc sysstat time
```

### Verificar códecs instalados (GStreamer)

```bash
gst-inspect-1.0 | grep -E 'avdec_h264|avdec_aac|openh264|vp9dec|av1dec|dav1d|vaapidecodebin|vah264dec|vavp9dec'
```

## Compilar

Desde la raíz del repo (el crate tiene `[workspace]` propio, no interfiere con el
workspace raíz de Jupiter Rust):

```bash
cd experiments/webkitgtk-linux
cargo build --release --locked

# o desde la raíz:
cargo build --release --locked --manifest-path experiments/webkitgtk-linux/Cargo.toml
```

Binario esperado: `experiments/webkitgtk-linux/target/release/jupiter-webkitgtk-poc`.

> Si `--locked` falla porque el `Cargo.lock` no encaja con tu Cargo, ejecuta
> `cargo build --release` una vez y revisa el diff antes de commitear.
> Si falla la compilación por API, ver «Posibles ajustes en Linux».

## Ejecutar

```bash
BIN=./target/release/jupiter-webkitgtk-poc

# 1) Fixture interno (anuncios/cookie banner; debe verse todo oculto y las sondas en verde)
"$BIN" --temp-profile --log /tmp/wk-fixture.log

# 2) Fixture local servida por HTTP (para probar cookies/localStorage como web real)
python3 -m http.server 8799 --directory pages &
"$BIN" --temp-profile --url http://127.0.0.1:8799/fixture.html --log /tmp/wk-http.log

# 3) Web moderna
"$BIN" --temp-profile --url https://example.com/ --log /tmp/wk-example.log
"$BIN" --temp-profile --url "https://www.youtube.com/watch?v=aqz-KE-bpKQ" --log /tmp/wk-yt.log

# 4) Perfil persistente, hardware acceleration y pantalla completa
"$BIN" --user-data ~/wk-profile --hw-accel always --url https://example.com/
"$BIN" --url https://www.youtube.com/watch?v=aqz-KE-bpKQ --fullscreen
"$BIN" --url https://example.com/ --maximized
```

Opciones (`--help`):

| Opción | Efecto |
|---|---|
| `URL` / `--url <URL>` | URL inicial. Sin URL: fixture interno. |
| `--user-data <DIR>` | Perfil persistente en `DIR` (data + `DIR/cache`). |
| `--temp-profile` (`--perfil-temporal`) | Contexto efímero en memoria (`WebContext::new_ephemeral()`), sin datos en disco. |
| `--log <ARCHIVO>` | Añade líneas `[+  NNN ms] evento` al archivo (también salen por stderr). |
| `--maximized` / `--fullscreen` | Arranca maximizada / pantalla completa. |
| `--hw-accel auto\|always\|never` | Política de aceleración de WebKit (`OnDemand` por defecto). |
| `--no-cosmetic` | No inyecta el script cosmético (para comparar en la fixture). |
| `--window-size <WxH>` | Tamaño inicial de ventana (por defecto `1280x860`). |
| `--force-h264` | Oculta VP9/AV1/HEVC a `MediaSource`/`mediaCapabilities` para que YouTube use H.264 y VA-API (`vah264dec`); baja el PSS ~14 % a 1080p en esta GPU. |
| `--media-probe` | Sondea cada 2 s el `<video>` y, en YouTube, `getStatsForNerds()` (`MEDIA sample=...`). |
| `--smoke <SEGUNDOS>` (`--auto-close`) | Autocierre limpio tras N segundos (1..3600); deja `SMOKE_TIMEOUT` y `SALIDA` en el log. Lo usa `run-linux.sh`. |

Atajos: `F5` recargar · `F11` pantalla completa · `F12` abrir/cerrar DevTools ·
`Alt+←` atrás · `Alt+→` adelante · `Ctrl+Q` salir.

### Qué mirar al probar en Linux (checklist)

1. **Fixture** (`./scripts/run-linux.sh --fixture` o sin URL): debe salir
   `window.__JUPITER_WK_INIT__ = sí (1)`, `#AC_ad` y `#cookie-banner` en
   `display: none`, y `style#jupiter-wk-cosmetic = presente`. Con `--no-cosmetic`
   tienen que verse el anuncio y el banner (comprueba que el script hace algo).
2. **H.264/AAC y códecs**: en la fixture mira `MediaSource` H.264 (avc1), AAC (mp4a),
   VP9, AV1, HEVC y `mediaCapabilities` H.264 1080p60 / AV1 4K60. Un «sí» en
   `isTypeSupported` es buena señal, pero lo definitivo es que YouTube reproduzca con
   audio; si H.264/AAC salen «no», faltan plugins GStreamer (`gstreamer1.0-libav`/`ugly`).
3. **YouTube 1080p y 4K**: prueba
   `https://www.youtube.com/watch?v=aqz-KE-bpKQ` (Big Buck Bunny 4K60). En «Estadísticas
   para nerds» anota códec (`av01`/`vp09`/`avc1`), resolución/60 fps, frames perdidos y
   si el audio suena. En el X270 (HD 520) el 4K cae a software o va justo; compara sobre
   todo 1080p60 y anota el 4K como limitación/éxito.
4. **RAM / CPU / procesos**: usa la salida de `measure.sh` (PSS/RSS/privada, nº de
   procesos, CPU en % de 1 núcleo) y compárala con CEF en la misma máquina/sesión
   (referencia `docs/BENCHMARK.md`: 8 proc / 423 MiB PSS / 0,7 % en reposo; YouTube
   1080p60 AV1 1058 MiB / 162,6 %; 4K60 VP9 1380 MiB / 276,1 %).
5. **Arranque**: `INICIO → LOAD_FINISHED` en el log (ms) y `/usr/bin/time -f '%e'` de
   pared con perfil temporal nuevo; espera ~4–8 s tras `LOAD_FINISHED` antes de medir.
6. **Cierre limpio**: `--smoke` o `Ctrl+Q`/cerrar ventana; deben quedar **0 procesos**
   (`procesos vivos tras cerrar: 0` en `measure.sh`; `pgrep -af 'jupiter-webkitgtk-poc|WebKitWebProcess|WebKitNetworkProcess'` vacío).
7. **Estabilidad y atajos**: F5 recarga, F11 pantalla completa, F12 abre/cierra
   DevTools, Alt+←/→ navegan, enlaces `target=_blank` se abren en la misma vista
   (`POPUP_SAME_TAB`), `--fullscreen` oculta la barra. Sin caídas de `WebKitWebProcess`.
8. **DRM**: se espera Widevine «no» y ClearKey «sí»; anótalo, no es un fallo de la PoC.
9. **Otras webs**: `example.com`, Wikipedia, GitHub, HN, X/Instagram, WhatsApp Web…
   anota fallos y si el UA de WebKit obliga a parchear cabeceras como en CEF.
10. **Resultados**: `run-linux.sh` ya añade el bloque a `RESULTADOS-LINUX.md`; copia el
    resumen a la tabla de la plantilla si quieres la vista compacta. Sin ejecución real
    en Linux, todo sigue «pendiente».

Variables de entorno útiles:

```bash
# Forzar render software / evitar problemas de DMABUF en Xvfb o VMs sin GPU:
WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 "$BIN" --temp-profile
LIBGL_ALWAYS_SOFTWARE=1 "$BIN" --temp-profile

# Ver logs internos de WebKit/GStreamer:
WEBKIT_DEBUG=Network,Loader GST_DEBUG=2 "$BIN" --temp-profile --log /tmp/wk.log
```

## Cómo medir

La app se puede medir de dos formas: con `scripts/measure.sh` (recomendado, mismo
criterio que las mediciones CEF/Servo del repo: PSS de `/proc/<pid>/smaps_rollup`, CPU
sobre 1 núcleo) o a mano.

### Automático

```bash
chmod +x scripts/measure.sh
./scripts/measure.sh --label "reposo fixture" --seconds 10
./scripts/measure.sh --label "example.com" --url https://example.com/ --seconds 10
./scripts/measure.sh --label "YouTube 1080p60 AV1" \
  --url "https://www.youtube.com/watch?v=aqz-KE-bpKQ" --seconds 15
./scripts/measure.sh --label "YouTube 4K60" \
  --url "https://www.youtube.com/watch?v=aqz-KE-bpKQ" --seconds 15 --settle 10
```

El script lanza el binario con `--temp-profile --log`, espera a `LOAD_FINISHED` en el
log, mide **procesos** (árbol de PPid en `/proc`, porque los procesos WebKit no llevan
el perfil en `cmdline`), **PSS/RSS/privada** de `smaps_rollup`, **CPU** (delta de ticks
de `/proc/<pid>/stat` en `utime+stime`, en % de un núcleo) y **arranque interno**
(`INICIO → LOAD_FINISHED`, ms del log). Variable `CLK_TCK` se obtiene con
`getconf CLK_TCK`. Cierra con `SIGTERM` y cuenta procesos vivos restantes.

### Manual

```bash
# Arranque de pared (incluye carga de proceso y GTK); usar perfil nuevo/temporal:
/usr/bin/time -f "pared=%es rss_max=%MKB" \
  ./target/release/jupiter-webkitgtk-poc --temp-profile --url https://example.com/ --log /tmp/wk.log
grep -E 'INICIO|LOAD_FINISHED' /tmp/wk.log   # arranque interno en ms

# Procesos: app + hijos (WebKitWebProcess, NetworkProcess, etc.)
pgrep -a -f jupiter-webkitgtk-poc
ps -eo pid,ppid,rss,comm,args --forest | grep -E 'jupiter-webkitgtk-poc|WebKit' | grep -v grep

# PSS (reparte memoria compartida; el RSS sumado sobreestima):
for p in $(pgrep -f jupiter-webkitgtk-poc) $(pgrep -f WebKitWebProcess) $(pgrep -f WebKitNetworkProcess); do
  echo -n "$p "; awk '/^Pss:/{print $2 " kB PSS"}' /proc/$p/smaps_rollup
done

# ps_mem (si está instalado):
ps_mem -p $(pgrep -d, -f 'jupiter-webkitgtk-poc|WebKit')

# CPU con pidstat (sysstat): % de un núcleo; sumar todos los PIDs de la app y sus hijos
pidstat -u -p $(pgrep -d, -f 'jupiter-webkitgtk-poc|WebKit') 2 10

# CPU con top: top -b -d 5 -n 3 -p $(pgrep -d, -f 'jupiter-webkitgtk-poc|WebKit')
```

Recomendaciones para comparar con CEF (referencia Linux X270 en `docs/BENCHMARK.md`:
reposo 8 procesos / 423 MiB PSS / 0,7 % CPU de un núcleo; YouTube 1080p60 AV1 1058 MiB
PSS / 162,6 %; 4K60 VP9 1380 MiB / 276,1 %):

- Mismo equipo, misma sesión, ventana visible, perfil temporal aislado.
- Anotar procesos, PSS, RSS sumado, privada, CPU (% de 1 núcleo), arranque y
  `title`/`uri` del log; esperar ~4–8 s de asentamiento tras `LOAD_FINISHED`.
- Para vídeo, anotar qué códec está reproduciendo YouTube (menú «Estadísticas para
  nerds» o `MediaSource`/`mediaCapabilities` de la fixture) y si cae a software.
- Comprobar cierre limpio: tras `Ctrl+Q`/cerrar deben quedar 0 procesos (el script lo
  muestra como `procesos vivos tras cerrar`).
- No usar `--no-cosmetic` para la medición estándar (el script no lo activa).

## Revisión de API (docs.rs / crates.io / fuente 2.0.2)

Como en Windows no se puede compilar contra GTK/WebKit, se revisó `src/main.rs` llamada
por llamada contra el código fuente de `webkit2gtk 2.0.2`, `gtk 0.18.2`, `gdk 0.18.2`,
`glib 0.18.5` descargados de crates.io, y contra docs.rs/crates.io (docs.rs no pudo
generar la doc de 2.0.2; se contrastó con la 3.1.0 y la doc alternativa
`tauri-webkit2gtk`, mismos nombres de método donde aplica):

- **Rasgos de extensión importados explícitamente** (si falta uno, el método no existe
  aunque el tipo sí): `SettingsExt`, `WebViewExt`, `WebViewExtManual`,
  `UserContentManagerExt`, `NavigationPolicyDecisionExt`, `PolicyDecisionExt`,
  **`URIRequestExt`** (necesario para `request.uri()` en `decide-policy`),
  `WebInspectorExt`.
- Constructores/estado: `WebView::new_with_context_and_user_content_manager` (rasgo
  `WebViewExtManual`), `web_view.settings()` → `Option<Settings>`,
  `UserContentManager::new` + `UserScript::new(.., AllFrames, Start, &[], &[])`,
  `WebContext::new_ephemeral` (v2_16), `WebsiteDataManager::builder()
  .base_data_directory(..).base_cache_directory(..).build()` +
  `WebContext::with_website_data_manager` (v2_10).
- Settings con `features = ["v2_26"]`: `set_enable_media` (v2_26),
  `set_enable_media_capabilities` (v2_22), `set_enable_encrypted_media` (v2_20),
  `set_enable_mediasource|media_stream` (v2_4), `set_enable_write_console_messages_to_stdout`
  (v2_2, entra por v2_4), `set_enable_developer_extras`, `set_enable_fullscreen`,
  `set_enable_webgl`, `set_enable_webaudio`, `set_media_playback_requires_user_gesture`,
  `set_enable_smooth_scrolling`, `set_hardware_acceleration_policy(OnDemand|Always|Never)`.
- Señales GTK 0.18: `connect_delete_event`/`connect_key_press_event` devuelven
  `glib::Propagation` (no `Inhibit`), `gdk::EventKey::keyval()` devuelve `gdk::keys::Key`
  (se compara con `gdk::keys::constants::{F5,F11,F12,Left,Right,q}`) y `state()` devuelve
  `gdk::ModifierType` con `contains(MOD1_MASK|CONTROL_MASK)`.
- `WebViewExt::connect_enter_fullscreen|connect_leave_fullscreen` devuelven `bool`; el
  closure devuelve `true`; `inspector()` → `Option<WebInspector>` con
  `show`/`close`/`connect_closed`.
- `--smoke`: `glib::timeout_add_seconds_local_once(u32, FnOnce)` existe en glib 0.18.5
  (verificado en `source.rs`); se programa tras mostrar la ventana y llama a
  `gtk::main_quit()` dejando `SMOKE_TIMEOUT` y `SALIDA` en el log.
- `Cargo.lock` generado con Cargo (79 paquetes; una sola versión de `glib`/`gtk`/`gdk`,
  compatible entre `gtk 0.18` y `webkit2gtk 2.0.2`). La sintaxis de `main.rs` se comprobó
  con `rustc` (solo errores esperados de crates no enlazados; sin errores de sintaxis).

Aun así, si en Linux aparece un error de compilación de API, anótalo en
`RESULTADOS-LINUX.md` y corrígelo allí; este README no puede sustituir al compilador real.

## Posibles ajustes en Linux

Puntos a revisar si la compilación o ejecución difieren (no verificados en Windows):

1. **`pkg-config` no encuentra `webkit2gtk-4.1`**: instala `libwebkit2gtk-4.1-dev`
   (Debian/Ubuntu/Mint) o `webkit2gtk4.1-devel` (Fedora) o `webkit2gtk-4.1` (Arch).
   Si solo tienes `4.0`, este crate no vale tal cual (deps `soup3`/4.1); actualiza el
   sistema o cambia de distro/versión.
2. **Rust viejo / dependencias**: `webkit2gtk 2.0.2` pide MSRV 1.70 (gtk 0.18). Si tu
   Rust es muy nuevo no hay problema; si `--locked` se queja, borra `Cargo.lock` y
   recompila, y anota el diff. Existe `webkit2gtk 3.x` (gtk 0.19 / glib 0.22, MSRV 1.92)
   como alternativa más nueva, pero exige toolchain reciente.
3. **`UserContentManager`/`UserScript`**: este crate usa `features = ["v2_26"]`; con
   `webkit2gtk-4.1` 2.36+ debería sobrar. Si cambiases a una versión 4.0 antigua, los
   símbolos de 2.16/2.20/2.26 (contexto efímero, EME, `set_enable_media`) no enlazan.
4. **`WebContext::new_ephemeral()` / `WebsiteDataManager::builder()`**: verificados en
   el fuente de `webkit2gtk 2.0.2` (features `v2_16`/`v2_10`); si el compilador se
   queja de rasgos, importa `webkit2gtk::WebContextExt` o `WebsiteDataManagerExt`.
5. **`connect_enter_fullscreen`/`connect_leave_fullscreen`**: si tu versión de crate no
   los expone (raro en 2.0.2), comenta esos dos bloques; `F11` y `--fullscreen` siguen
   funcionando.
6. **DevTools (F12)**: `inspector.show()` abre la ventana del WebInspector (requiere
   `enable-developer-extras`, ya activado). En algunas versiones el inspector solo
   aparece tras la primera carga; si F12 no hace nada, prueba tras `LOAD_FINISHED`.
7. **Vídeo sin imagen/audio**: casi siempre faltan plugins GStreamer (ver
   `gst-inspect-1.0`), no es fallo de la PoC. H.264/AAC requieren `gstreamer1.0-libav`
   y/o `gstreamer1.0-plugins-ugly`/`bad`; VA-API requiere `gstreamer1.0-vaapi` y GPU
   compatible (Intel HD 520 del X270: H.264/VP8/VP9; sin AV1 por hardware).
8. **Pantalla negra o crash en Wayland/Xvfb**: prueba
   `WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_COMPOSITING_MODE=1` y
   `--hw-accel never`; en Xvfb usar `LIBGL_ALWAYS_SOFTWARE=1`.
9. **Bloqueo de red de anuncios**: la PoC solo hace cosméticos con `UserScript`.
   `webkit2gtk 2.0.2` no genera `UserContentFilter`/`add_filter` (aparece ignorado en
   el binding); para bloquear peticiones reales haría falta FFI a
   `webkit_user_content_manager_add_filter`/`UserContentFilterStore` o una WebExtension.
10. **`scripts/measure.sh` / `scripts/run-linux.sh`**: si `awk`/`sed` o `ls /proc/[0-9]*`
    fallan en tu shell, usa las instrucciones manuales; el cálculo de PSS/CPU es el
    mismo. `run-linux.sh` requiere `timeout` (GNU coreutils, ya en Mint/Debian) y
    `python3` solo si usas `--http-fixture`; `--fixture` (por defecto) no necesita
    red. Si un script se queda colgado, `Ctrl+C` limpia el servidor HTTP temporal y el
    perfil temporal (`trap EXIT`).
11. **`RESULTADOS-LINUX.md`**: `run-linux.sh` **añade** bloques al final; no borra la
    plantilla ni ejecuciones anteriores. Revisa el bloque generado antes de darlo por
    bueno (sobre todo si el smoke salió `REVISAR`).

## Cómo reportar la validación

Al probar en Linux, adjunta al PR/nota:

- `uname -a`, distro, versión de `webkit2gtk-4.1` (`pkg-config --modversion`),
  versión de Rust, `gst-inspect-1.0` filtrado (códecs) y `glxinfo -B`/GPU.
- Salida de `scripts/run-linux.sh` / `scripts/measure.sh` para fixture, `example.com`,
  YouTube 1080p60 y 4K60, y comparación con CEF en la misma máquina.
- Captura/valores de la fixture (cosméticos ocultos, códecs, EME, WebGL).
- Correcciones de API si el build falló, antes de valorar resultados.

Ver la hipótesis, evaluación previa y criterios de promoción en **[`REPORT.md`](REPORT.md)**
y los resultados reales (pendientes) en **[`RESULTADOS-LINUX.md`](RESULTADOS-LINUX.md)**.
