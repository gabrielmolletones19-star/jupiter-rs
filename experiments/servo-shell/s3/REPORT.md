# Hito S3 — Matriz de compatibilidad de webs reales en Servo 0.9.0 (experimental)

> Fecha: 2026-12-22 (UTC) · Rama `experiments/servo-shell` (base `965e3e2`, sin merge ni push)
> · Worktree `/tmp/opencode/wt-servo2` · Binario usado:
> `s2/target/release/servo-s2-shell` (162 175 584 B, sha256
> `4f670602a1d663603d604672fec0b377a675ea16419a59c092c09cdb60ceca44`, sin recompilar Rust)
> · **15 escenarios**, Xvfb aislado, **0 crashes, 0 huérfanos, 0 procesos colgados**.

**Resumen:** la matriz mide qué webs reales cargan y se pintan de verdad en el shell S2
(Servo 0.9.0, sin medios/GPU real). Resultado honesto: **lectura/HTML/JS básico y login
local funcionan** (Wikipedia, Hacker News, MercadoLibre, OSM con teselas, Excalidraw UI,
Reddit tras challenge JS, Google Docs solo login); **fallan o quedan parciales** GitHub
(sin `Load Complete` y hero en blanco), YouTube (la página carga pero el `<video>` no
reproduce), Mastodon (pantalla de error de compatibilidad), AliExpress (muchos errores
de rendimiento y huecos de imágenes), Google Docs como app (requiere login) y las APIs
faltantes de Servo (`IntersectionObserver`, `indexedDB`, `ResizeObserver`,
`PerformanceNavigationTiming.fetchStart`). **No se promete paridad con CEF/Chromium.**

## 1. Metodología y aislamiento

- **Aislamiento:** Xvfb propio en el primer display libre desde `:85` (`:85` en esta
  ejecución, `1280×800x24`, GLX/llvmpipe), `HOME`/`XDG_*` temporales bajo
  `/tmp/opencode/s3-home/<escenario>-*`, marcador de entorno **`JUPITER_S3_TEST=1`** en
  todos los procesos propios. **No se tocó `DISPLAY=:0.0`** ni ventanas/procesos ajenos.
- **Limpieza:** cada shell se lanza con `start_new_session=True`; al terminar se cierra
  con `Ctrl+Q` (vía `xdotool` sobre la ventana aislada) y, como red de seguridad, solo se
  termina el grupo propio o procesos con `JUPITER_S3_TEST=1` en `/proc/<pid>/environ` y
  ejecutable `servo-s2-shell`. No se usa `pkill`/`killall`/`pgrep`. `_summary.json` deja
  `cleanup: {"xvfb_stopped": true, "killed_leftovers": [], "remaining_servo_marked": []}`.
- **Opciones del shell S2 usadas:** `--width 1024 --height 768`, `--no-sleep`,
  `--post-load-js <sonda JSON>` y `--exit-after-seconds N` como guarda (18–46 s según
  escenario). `local-heavy-mp` usa además `--multiprocess`. El guard no hizo falta para
  cortar: todos los procesos salieron con `Ctrl+Q` y código 0.
- **Timebox:** 20 s para webs remotas (30 s en GitHub para confirmar el timeout); 6–10 s
  para locales/control. Al cumplirse el timebox sin `Complete`/`Stopped` se mide, se toma
  snapshot F9 y captura, y se cierra el shell.
- **Sonda `--post-load-js`:** devuelve `JSON.stringify` con `document.readyState`,
  `location.href`, `document.title`, `document.body.innerText.length`, `scripts`,
  `images`, `iframes`, `links`, `stylesheets`, `canvases`, `resourceCount`,
  `videoCount` y por cada `<video>`: `readyState`, `networkState`, `error`,
  `errorMessage`, `src`, `paused`, `videoWidth/Height`, `duration`. En YouTube se programa
  además una segunda sonda a los **7 s** (`setTimeout`) que escribe el mismo JSON en
  `document.title` y en un `<script type="application/json" id="s3-delayed-probe">`; se
  lee con `F9` sin modificar el binario.
- **Estado de página:** además de la sonda se pulsa `F9` (snapshot JS interno del shell:
  título, URL, texto visible, enlaces, formularios, `formValues`, `[data-probe]`), se
  registran todos los eventos `S2_EVENT url/title/load` con marcas de tiempo y se
  recolectan consola (`S2_CONSOLE`), errores/panics/crashes y bloqueos de Escudos.
- **Recursos:** `scripts/measure.py` (adaptado de `s2/scripts/measure.py`, mismo protocolo
  `/proc/<pid>/smaps_rollup` + `/proc/<pid>/stat`) mide el árbol del shell durante **3 s**
  tras 1 s de settle desde `Complete` (o al final del timebox si no hubo `Complete`).
  **La CPU es de una ventana corta inmediatamente tras cargar**, con animaciones/timers de
  la página aún activos y Xvfb llvmpipe; no es comparable con la CPU en reposo de S0/S2a
  ni con CEF.
- **Captura:** `PIL.ImageGrab.grab(xdisplay=":85")` recortando la ventana de 1024×768
  (proporción: `screenshots/<escenario>.png`, 15 capturas, ~1,8 MiB). Los PNG de páginas
  en blanco se detectan además por bytes/rango de gris.
- **Fixture local:** `scripts/fixture_server.py` sirve `/heavy` (1200 nodos generados por
  JS, reloj, `fetch('/api/data')`, canvas, 2 imágenes), `/login` (formulario POST) y
  `/welcome` (exige cookie `s3_session` `HttpOnly`, Set-Cookie en 303). Credenciales
  ficticias `s3user` / `s3pass-correcta`; no se usan datos reales.

## 2. Tabla resumen de la matriz

| # | Escenario / sitio | Categoría | Carga | `LoadStatus` observado (t desde lanzamiento) | Tiempo a `Complete` | Recursos tras cargar (procs / hilos / PSS / privada / CPU 3 s) | Notas / causa |
|---:|---|---|---|---|---:|---|---|
| 1 | `jupiter://newtab` (control) | control interno | **OK** | `HeadParsed@0.179` → `Complete@0.204` | 0,204 s | 1 / 47 / 255,75 MiB / 235,06 MiB / 78,3 %* | Control del shell; render y sonda OK; CPU ruidosa/animaciones de newtab en ventana corta |
| 2 | `local-heavy` | local JS | **OK** | `HeadParsed@0.162` → `Complete@0.302` | 0,302 s | 1 / 48 / 241,50 MiB / 219,62 MiB / 231,3 % | 1200 nodos JS, canvas, reloj, `fetch ok`, `innerText` 86 561; 0 errores consola (3 Log) |
| 3 | `local-heavy-mp` | local JS (multiproceso) | **OK** | `HeadParsed@0.158` → `Complete@0.300` | 0,300 s | **2 procesos** / 55 / 254,49 MiB / 216,64 MiB / 230,8 % | Mismo fixture con `--multiprocess`; hijo de contenido ~64,7 MiB PSS; sonda idéntica |
| 4 | `local-login` | formulario/login | **OK** | `HeadParsed@0.160` → `Complete@0.160`; `Started@2.909` → `HeadParsed@2.910` → `Complete@2.915` | form 0,160 s; `/welcome` 2,915 s | 1 / 48 / 241,77 MiB / 221,13 MiB / 0,0 % | `xdotool` real: clic+tecleo+clic Entrar; POST correcto, 303+cookie HttpOnly, `/welcome` autorizado y sonda post-login (ver §3) |
| 5 | Wikipedia ES (`/wiki/Rust`) | referencia | **OK** | `HeadParsed@0.484` → `Complete@2.167` | 2,167 s | 1 / 51 / 288,93 MiB / 268,32 MiB / 193,8 % | Artículo desambiguación «Rust» visible, 107 enlaces, 15 scripts, 6 imágenes; 2 warns `IntersectionObserver is not defined`; `readyState=interactive` en Complete |
| 6 | GitHub (`github.com`) | desarrollo | **parcial** | solo `HeadParsed@0.560`; **sin `Complete` en 30 s** | timeout 30 s (proceso cerrado a 33,6 s) | 1 / 48 / 461,01 MiB / 437,73 MiB / 218,0 % | Cabecera/franja/footer visibles pero **hero principal en blanco**; sin sonda `post_load` (nunca hubo Complete/Stopped); 3 errores `IntersectionObserver is not defined`; DOM con 143 enlaces en F9; repetido con timebox 30 s para confirmar |
| 7 | Hacker News | noticias | **OK** | `HeadParsed@0.831` → `Complete@2.509` | 2,509 s | 1 / 48 / 230,11 MiB / 209,59 MiB / 0,0 % | Portada completa, 199 enlaces, 3937 chars, 1 script, 2 imágenes; sin errores; captura 124 KB |
| 8 | Google Docs (`docs.google.com`) | productividad | **parcial** (solo login) | `HeadParsed@0.939` → `Complete@4.059` | 4,059 s | 1 / 75 / 340,87 MiB / 319,92 MiB / 6,6 % | Redirige a `accounts.google.com/v3/signin/...`; página pública de login renderiza limpia (título «Acceso: Cuentas de Google», 0 errores); **no se probó el editor Docs** sin cuenta |
| 9 | YouTube (`watch?v=YE7VzlLtp-4`) | medios | **parcial** (página sí, vídeo no) | `HeadParsed@1.260` → `Complete@8.145` | 8,145 s | 1 / 53 / 566,95 MiB / 546,11 MiB / 54,6 % | Big Buck Bunny: título y UI cargan; `<video>`: `readyState=0`, `networkState=0`, `error=null`, `src=""`, 0×0, `duration=null` a los 7 s; texto del reproductor «No puedes reproducir este video en tu navegador.»; 11 errores consola; 5 bloqueos Escudos; 175 recursos (ver §4) |
| 10 | MercadoLibre Argentina | comercio | **OK** (con salvedades) | `HeadParsed@1.661` → `Complete@5.381` | 5,381 s | 1 / 146 / 549,47 MiB / 528,09 MiB / 88,1 % | Portada completa con imágenes y banner; 4777 chars, 85 scripts, 74 imágenes, 263 enlaces; **sin captcha**; 3 errores/3 warns (`IntersectionObserver`, `ResizeObserver`, popup Google One Tap); 1 bloqueo Escudos (hotjar). Nota: `curl` UA por defecto recibió 403, el UA de Servo cargó la web |
| 11 | AliExpress | comercio | **parcial** | `HeadParsed@2.329` → `Complete@7.548` | 7,548 s | 1 / 64 / 581,68 MiB / 559,85 MiB / 180,6 % | Redirige a `es.aliexpress.com/?gatewayAdapt=glo2esp`; cabecera/banner/ofertas visibles pero imágenes de producto en hueco; 132 errores JS (mayoría `OperationError: fetchStart hasn't been implemented` de Performance API), 12 warns, 4 bloqueos Escudos |
| 12 | Reddit | red social | **parcial** | challenge: `HeadParsed@0.536` → `Complete@0.536`; `Started@1.676` → `HeadParsed@1.893` → `Complete@3.639` | 0,536 s (challenge) y 3,639 s (feed) | 1 / 68 / 340,88 MiB / 320,23 MiB / 148,8 % | Resuelve el challenge JS y acaba mostrando el feed real con imágenes (captura 283 KB); el `post_load_probe` se evaluó en el primer Complete (cuerpo vacío) y el F9 final muestra `Reddit - el corazón de la conversación`; 15 errores `IntersectionObserver is not defined`; sin captcha bloqueante |
| 13 | Mastodon | red social (alternativa) | **fallo** | `HeadParsed@0.641` → `Complete@1.996` | 1,996 s | 1 / 50 / 309,38 MiB / 288,66 MiB / 52,1 % | `Complete` no implica app usable: página de error «Debido a un error en nuestro código o a un problema de compatibilidad con el navegador…» (`/explore`); 4× `indexedDB is not defined` + `IntersectionObserver is not defined`; captura 24 KB |
| 14 | OpenStreetMap | web app JS / mapa | **OK** | `HeadParsed@1.045` → `Complete@1.140`; segunda carga `HeadParsed@1.164` → `Complete@2.906` | 1,140 s (inicial) y 2,906 s (mapa) | 1 / 69 / 338,23 MiB / 317,49 MiB / 128,6 % | Mapa Leaflet real con teselas de Venezuela/Guyana y panel de bienvenida (captura 419 KB); URL final `#map=6/6.45/-66.58`; la sonda `post_load` cayó en el primer Complete (esqueleto `loading`), el F9 final confirma mapa/DOM; 2 errores `IntersectionObserver` de Turbo |
| 15 | Excalidraw | web app JS / canvas | **parcial** | `HeadParsed@0.541` → `Complete@3.953` | 3,953 s | 1 / 59 / 340,35 MiB / 319,90 MiB / 0,0 % | UI completa (barra de herramientas, 2 canvas, menú inicial, 317 chars) pero **persistencia local rota**: 7× `indexedDB is not defined` + `TypeError: n.add is not a function`; 8 errores consola; no se probó dibujo |

\* CPU de 3 s posteriores a la carga con timers/animaciones/Xvfb; úsese solo como orden de
magnitud. **Ningún escenario produjo crash, panic, señal ni salida distinta de 0.** El
`Started`/`HeadParsed`/`Complete` de nuevas navegaciones (login, Reddit, OSM) se ve en el
JSON; en la carga inicial de una `WebView` Servo emite `HeadParsed`→`Complete` sin
`Started` visible. No se observó `Stopped` en esta matriz.

Resultados completos por escenario: [`results/<escenario>.json`](results/) (incluye
`post_load_evals`, sonda, `delayed_probe`, `snapshot_summary`, `console`, `metrics`,
`login`, `server`, `screenshot`); resumen agregado en
[`results/_summary.json`](results/_summary.json). Los logs completos
`results/<escenario>.log` se regeneran y están ignorados por git.

## 3. Prueba específica de formulario/login local (`local-login`)

Fixture local `http://127.0.0.1:36581/login` (servidor HTTP propio, credenciales ficticias):

1. Carga del formulario en **0,160 s** (`HeadParsed`→`Complete`), sonda `post_load` con
   `readyState=complete`, `bodyTextLen=93`, `forms=[{id:"login-form", action:"/login",
   method:"post"}]`.
2. Snapshot F9 localiza los `[data-probe]` (`user` 512,196; `pass` 512,281; `submit`
   512,350). Con **`xdotool` real** (19 llamadas): clic en usuario, `type s3user`; clic en
   contraseña, `type s3pass-correcta`; clic en **Entrar** (sin usar JS para rellenar ni
   enviar). El snapshot intermedio confirma `formValues.username.value="s3user"` y
   `formValues.password.value="s3pass-correcta"` (`typed_ok=true`).
3. **Submit real a los 2,837 s** → petición `POST /login` con cuerpo exacto
   `username=s3user&password=s3pass-correcta` (servidor registró `posts[0]`), respuesta
   **303 See Other** con `Location: /welcome` y
   `Set-Cookie: s3_session=s3-session-token-fixture; Path=/; HttpOnly; SameSite=Lax`.
4. Nueva navegación `Started@2.909` → `HeadParsed@2.910` → `Complete@2.915`; `/welcome`
   recibe la cookie (`welcome_authorized=true`), título **«S3 Login OK»**, texto
   «Bienvenido, s3user / Cookie de sesión recibida por el servidor local (HttpOnly)».
5. La propia página de bienvenida hace `fetch('/api/client-probe')` y el servidor lo
   registra: `{readyState:"loading", href:".../welcome", title:"S3 Login OK",
   bodyTextLen:125, cookieVisible:"", scripts:1, ...}` — `cookieVisible=""` confirma que la
   cookie `HttpOnly` no es legible por JS.
6. Comprobaciones finales (`login.all_checks_ok=true`): `post_received`,
   `post_fields_ok`, `cookie_set`, `welcome_authorized`, `client_probe_received`,
   `typed_ok`; peticiones registradas: `/login` ×2 (GET+POST), `/favicon.ico` ×2,
   `/welcome` ×1, `/api/client-probe` ×1. Captura:
   [`screenshots/local-login.png`](screenshots/local-login.png).

## 4. Prueba específica de YouTube (`youtube`)

URL `https://www.youtube.com/watch?v=YE7VzlLtp-4` (Big Buck Bunny, oEmbed verificado
«Big Buck Bunny» de Blender), ventana 1024×768, timebox 20 s:

- **La página sí carga:** `HeadParsed@1,260 s` → `Complete@8,145 s`; título
  `Big Buck Bunny - YouTube`; `readyState=interactive`; 52 scripts, 4 imágenes, 1 iframe,
  16 enlaces, 49 recursos en la sonda inicial (175 recursos en la diferida); consola 17
  mensajes (11 `Error` de su player JS, todos con `IntersectionObserver is not defined`).
- **El vídeo no se carga ni decodifica:** `<video>` único con
  `readyState=0`, `networkState=0`, `error=null`, `errorMessage=""`, `src=""`, `paused=true`,
  `videoWidth=0`, `videoHeight=0`, `duration=null`, sin `autoplay`/`controls`. La sonda
  diferida a los **7 s** repite exactamente el mismo estado (`delayed_probe`), con
  `bodyTextLen=105` y texto visible del reproductor: **«No puedes reproducir este video en
  tu navegador. Más información 0:00 / 9:57»** (captura
  [`screenshots/youtube.png`](screenshots/youtube.png)).
- **Causa real:** el crate `servo = "=0.9.0"` de S0/S1/S2 está compilado con las features
  por defecto **sin `media-gstreamer`** (se usa `servo-media-dummy`; ver `s0/REPORT.md`);
  no hay backend de medios/códecs en el binario. No es un fallo de red (175 recursos
  descargados) ni un crash; YouTube detecta la falta de reproducción y muestra su error.
  **No se afirma reproducción alguna.**
- **Coste:** 1 proceso / 53 hilos / **566,95 MiB PSS** / 546,11 MiB privada / 54,6 % CPU
  (3 s); 5 peticiones bloqueadas por Escudos (`YT_ADBLOCK_SCRIPT`/lista básica; p. ej.
  `static.doubleclick.net/instream/ad_status.js`). Sin crash ni salida anómala.

## 5. Fallos, causas y hallazgos transversales

- **APIs web ausentes en Servo 0.9.0 (causa repetida):**
  - `IntersectionObserver is not defined`: Wikipedia (2 warns), GitHub (3 errors, y el
    `LoadStatus` se queda en `HeadParsed`), Reddit (15), OSM (2), MercadoLibre (1),
    Mastodon (1), YouTube (11). Es la causa dominante de errores JS.
  - `indexedDB is not defined`: Mastodon (4 + `IntersectionObserver`) rompe la app y
    muestra su página de error; Excalidraw (7) deja sin persistencia local; no hay
    pestaña/almacén de sesión utilizable.
  - `ResizeObserver loop completed with undelivered notifications`: MercadoLibre (2).
  - `PerformanceNavigationTiming.fetchStart` no implementado (`OperationError: fetchStart
    hasn't been implemented`): AliExpress (132 errores, imágenes de producto sin cargar).
- **GitHub (timeout real, confirmado):** con 20 s y con 30 s de timebox nunca llega
  `LoadStatus::Complete` (solo `HeadParsed@0,560 s`). El DOM existe (F9: título, 143
  enlaces, formularios) y la cabecera/franja/footer se pintan, pero el hero principal está
  en blanco y no se evalúa `--post-load-js` porque solo se dispara en `Complete`/`Stopped`.
  Sin crash. Causa observada: error JS `IntersectionObserver` + recursos que no cierran la
  carga.
- **Mastodon (`fallo` con `Complete`):** `Complete@1,996 s` pero la app muestra su pantalla
  de error de compatibilidad; `LoadStatus Complete` no equivale a web usable.
- **Reddit y OSM (doble navegación):** `--post-load-js` solo se dispara una vez en el
  primer `Complete`; Reddit capturó el challenge JS vacío y OSM el esqueleto `loading`.
  El `F9` final y las capturas muestran el contenido real (feed de Reddit, mapa OSM). Es
  una limitación del protocolo de sonda, no de la web.
- **Google Docs:** sin login redirige limpiamente a la página pública de acceso de Google
  (render correcto, 0 errores); no se verificó el editor Docs ni drive.
- **MercadoLibre:** no hubo captcha/bloqueo en Servo (sí portada completa; `curl` con UA
  por defecto devolvía 403, probablemente por UA/bot check). Persisten errores de
  observers y un popup de Google One Tap; captura 240 KB.
- **Escudos:** bloqueos reales contados en YouTube (5), AliExpress (4), MercadoLibre (1);
  no se investigó cada URL, están en los logs `S2_EVENT shields_block`.
- **Red/entorno:** todos los dominios elegidos resolvieron y respondieron; no hubo fallos
  de DNS/TLS que obligaran a sustituir escenarios. `docs.google.com` redirige por diseño;
  Reddit hace challenge JS por diseño. No hubo crashes de proceso ni necesidad de repetir
  ningún escenario por crash.
- **Caveat de comparación:** Xvfb + llvmpipe, ventana 1024×768, shell mínimo sin chrome
  persistente ni medios/GPU reales; PSS/CPU de una sola pasada de 3 s y no comparables 1:1
  con CEF ni con las mediciones en reposo de S0/S2a.

## 6. Reproducción

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"
cd /tmp/opencode/wt-servo2

# Listar escenarios y ejecutar la matriz completa (Xvfb aislado desde :85,
# HOME/XDG en /tmp/opencode/s3-home, marcador JUPITER_S3_TEST=1):
python3 experiments/servo-shell/s3/scripts/matrix.py --list
python3 experiments/servo-shell/s3/scripts/matrix.py

# Repetir uno o varios escenarios (fusiona _summary.json conservando el resto):
python3 experiments/servo-shell/s3/scripts/matrix.py --only local-login,youtube

# Fixture local standalone (para probar el formulario a mano):
python3 experiments/servo-shell/s3/scripts/fixture_server.py --port 8123

# Medir recursos de un shell en marcha:
python3 experiments/servo-shell/s3/scripts/measure.py --pid <PID> --interval 3
```

- **Scripts:** [`scripts/matrix.py`](scripts/matrix.py) (orquestador + sonda + captura +
  limpieza), [`scripts/fixture_server.py`](scripts/fixture_server.py) (servidor local
  `/heavy`, `/login`, `/welcome`, `/api/data`, `/api/client-probe`),
  [`scripts/measure.py`](scripts/measure.py) (adaptado de S2). Páginas:
  [`pages/s3-heavy.html`](pages/s3-heavy.html), `s3-heavy.js`, `s3-heavy.css`,
  `s3-login.html`, `s3-login-welcome.html`.
- **Salida:** `results/<escenario>.json`, `results/_summary.json` y
  `screenshots/<escenario>.png`. Los `.log` completos van a `results/` (ignorados por
  git; se regeneran en cada ejecución). `s3/.gitignore` ignora `results/*.log`,
  `__pycache__/` y `*.pyc`.
- **Duración observada:** 2 min 15 s para los 15 escenarios (más 34 s del reintento de
  GitHub con timebox 30 s).
- **No se tocó Rust:** S2a/S2b/S2c permanecen intactos; S3 solo añade scripts, páginas de
  fixture, resultados, capturas e informe.

## 7. Limitaciones de esta matriz

- No sustituye pruebas funcionales profundas (no se probaron compras, edición de Docs,
  subida/descarga, login OAuth real, votos/comentarios, arrastrar en Excalidraw, etc.).
- `--post-load-js` solo se evalúa una vez por navegación (`Complete`/`Stopped`), no en cada
  redirección/SPA; por eso Reddit/OSM tienen `post_load_probe` del primer estado y el
  estado final se obtiene con `F9` + captura.
- Sin HAR/DevTools/waterfall de red; los diagnósticos de causa salen de consola, estado
  DOM/sonda y logs del motor. No se abrió CDP/DevTools de Servo.
- Una sola medición por escenario y CPU de ventana corta; sin repeticiones estadísticas
  salvo el reintento de GitHub. Las páginas con animaciones/timers (local-heavy, YouTube,
  MercadoLibre, AliExpress, Wikipedia) muestran CPU alta en esa ventana.
- Sin medios ni GPU hardware (llvmpipe); YouTube se midió con el binario sin GStreamer.
  DRM/Widevine queda fuera de alcance.
- No se usaron cuentas ni datos reales; el login se validó solo contra el fixture local.

## 8. Qué queda para S4 (medios/GPU) y siguientes pasos

- **S4 — Medios/GPU:** recompilar el shell con la feature de medios de Servo
  (`media-gstreamer` y/o FFmpeg) y plugins/códecs del sistema; repetir YouTube/Big Buck
  Bunny midiendo si `<video>` pasa de `readyState=0` a `>=2`, `videoWidth/Height > 0`,
  `duration`, reproducción real y audio; probar H.264/AAC vs VP9/AV1, y evaluar VA-API/GPU
  real (hoy llvmpipe) y WebGL/WebGPU. DRM/Widevine probablemente seguido fuera de alcance.
- **APIs web faltantes (upstream/parches o polyfills):** `IntersectionObserver`,
  `IndexedDB`, `ResizeObserver` fiable y
  `PerformanceNavigationTiming` (`fetchStart`) explican gran parte de los fallos de
  GitHub/YouTube/Reddit/Mastodon/AliExpress/Excalidraw/MercadoLibre; conviene priorizar su
  impacto antes de prometer compatibilidad.
- **S2d — chrome/popups/animación:** sigue pendiente el chrome persistente, popups,
  animación/timers, `EngineBackend` fuera de CEF y descargas nativas (bloqueadas por falta
  de API en Servo 0.9.0). Para una shell usable en escritorio, S2d es el siguiente trabajo
  de shell; para la puerta de compatibilidad web, **S4 (medios/GPU)** es el siguiente
  hito con más impacto según esta matriz.
