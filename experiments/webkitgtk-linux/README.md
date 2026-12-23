# Jupiter WebKitGTK PoC (Linux, experimental)

PoC mínima de navegador en **Rust + WebKitGTK 4.1 (GTK3)** para evaluar WebKitGTK/WPE
como motor alternativo más ligero que CEF en Linux. Rama experimental
`experiments/webkitgtk-linux`; **no se mergea a `master`**.

> **Estado: NO COMPILADO NI EJECUTADO EN WINDOWS.** Este crate se escribió en el
> equipo Windows (Victus) sin acceso a las librerías de WebKitGTK/GTK. El `Cargo.toml`,
> el `Cargo.lock` y las APIs se contrastaron con el código fuente publicado de
> `webkit2gtk 2.0.2` y `gtk 0.18.2`, y la sintaxis del `.rs` se comprobó con `rustc`
> (sin enlazar crates); **falta compilarlo y validarlo en el Linux real (ThinkPad X270 /
> Linux Mint Xfce)**. Ver «[Posibles ajustes en Linux](#posibles-ajustes-en-linux)».

## Qué demuestra

- Ventana GTK3 con un `WebView` de WebKitGTK ocupando toda la ventana (tamaño 1280×860,
  opción `--maximized` / `--fullscreen`).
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
| `src/main.rs` | Toda la PoC (~520 líneas comentadas en español). |
| `pages/fixture.html` | Fixture local autónoma de anuncios/cookies + sondas de códecs/EME/WebGL. |
| `scripts/measure.sh` | Medición Linux: procesos, PSS/RSS/privada, CPU y arranque. |
| `REPORT.md` | Hipótesis y evaluación previa (distribución, códecs, DRM, compatibilidad, shell). |

## Dependencias del sistema

La PoC enlaza contra **`webkit2gtk-4.1`** (GTK3 + libsoup3) y **GTK3**. No funciona con
`libwebkit2gtk-4.0-dev` (libsoup2). Rust ≥ 1.70 (edición 2021); `pkg-config` debe
encontrar `webkit2gtk-4.1` y `gtk+-3.0`.

### Debian / Ubuntu / Linux Mint

```bash
sudo apt update
sudo apt install build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev

# Códecs/medios vía GStreamer (recomendado para YouTube y H.264/AAC)
sudo apt install gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
                 gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly \
                 gstreamer1.0-libav gstreamer1.0-vaapi

# Medición (opcional)
sudo apt install procps psmisc sysstat time
```

- En Linux Mint 21 / Ubuntu 22.04 comprueba que exista `libwebkit2gtk-4.1-dev`; si el
  repo solo trae `4.0`, añade una fuente con `4.1` o usa Mint 22 / Ubuntu 24.04. El
  paquete `4.1` está en Ubuntu desde 22.04 (actualizado) y en 24.04 de serie.
- Comprueba versiones antes de compilar:

```bash
pkg-config --modversion webkit2gtk-4.1   # esperado >= 2.36 (Mint 22 suele traer 2.44/2.48)
pkg-config --modversion gtk+-3.0
```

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

Atajos: `F5` recargar · `F11` pantalla completa · `F12` abrir/cerrar DevTools ·
`Alt+←` atrás · `Alt+→` adelante · `Ctrl+Q` salir.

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
10. **`scripts/measure.sh`**: si `awk`/`sed` o `ls /proc/[0-9]*` fallan en tu shell,
    usa las instrucciones manuales; el cálculo de PSS/CPU es el mismo.

## Cómo reportar la validación

Al probar en Linux, adjunta al PR/nota:

- `uname -a`, distro, versión de `webkit2gtk-4.1` (`pkg-config --modversion`),
  versión de Rust, `gst-inspect-1.0` filtrado (códecs) y `glxinfo -B`/GPU.
- Salida de `scripts/measure.sh` para fixture, `example.com`, YouTube 1080p60 y 4K60,
  y comparación con CEF en la misma máquina.
- Captura/valores de la fixture (cosméticos ocultos, códecs, EME, WebGL).
- Correcciones de API si el build falló, antes de valorar resultados.

Ver la hipótesis, evaluación previa y criterios de promoción en **[`REPORT.md`](REPORT.md)**.
