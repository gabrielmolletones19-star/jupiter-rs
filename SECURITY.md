# Seguridad

## Versiones soportadas

La rama `master` y la última release publicada (`v0.1.x` en
[GitHub Releases](https://github.com/gabrielmolletones19-star/jupiter-rs/releases)) reciben
correcciones de seguridad. Las ramas `experiments/*` y el código de laboratorio (por ejemplo
`experiments/servo-shell`) no son estables ni tienen soporte de seguridad.

## Cómo reportar una vulnerabilidad

**No abras un issue público** con detalles de explotación, contraseñas, cookies, tokens ni datos
de tu perfil.

Usa el **Report a vulnerability** de GitHub: pestaña **Security → Advisories → Report a
vulnerability** del repositorio
(https://github.com/gabrielmolletones19-star/jupiter-rs/security/advisories/new). Si no puedes
usarlo, abre un issue mínimo indicando solo que tienes un reporte de seguridad y el mantenedor
te contactará por privado.

Incluye si es posible:

- Versión (`v0.1.x` o commit de `master`) y sistema operativo (Windows/Linux y versión).
- Tipo de instalación: instalador Inno Setup, portable `.zip`, `portable.txt` o compilado local.
- Pasos para reproducir y el impacto que crees que tiene.
- PoC mínima o captura sin datos sensibles/secretos.

El proyecto es mantenido por voluntarios: se agradece la divulgación responsable y se intentará
confirmar el reporte y publicar un parche lo antes posible; no hay programa de recompensas.

## Alcance y notas de seguridad del diseño

- **Perfil local**: cookies, caché, historial, marcadores y sesión viven sin cifrar en la carpeta
  de datos del usuario (`%LOCALAPPDATA%\JupiterRust` en Windows, `~/.local/share/JupiterRust` o
  `~/.config`/XDG en Linux; `<exe>/data` en modo portable). No hay sincronización en la nube.
- **Bóveda de contraseñas** (`vault.bin`): AES-256-GCM con clave derivada por PBKDF2-HMAC-SHA256
  (210 000 iteraciones) y salt aleatorio; la clave maestra solo vive en memoria hasta bloquear.
  La fuerza depende de la contraseña maestra elegida. El autollenado solo actúa en el host
  guardado o sus subdominios.
- **Modo incógnito**: usa un `RequestContext` CEF en memoria (sin `cache_path` ni cookies
  persistentes) y no guarda historial/sesión; las descargas sí se escriben en disco y los
  archivos ya descargados no se borran.
- **Actualizaciones**: el aplicador nativo descarga solo desde `github.com` y verifica el
  digest SHA-256 publicado por GitHub antes de ejecutar el instalador. Los binarios **no están
  firmados con certificado de código** todavía (SmartScreen puede avisar), así que verifica
  siempre el SHA-256 que publica el mantenedor.
- **Motor y códecs**: los parches de seguridad de Chromium dependen de actualizar el runtime CEF
  y Rust. H.264/AAC y DRM/Widevine no se incluyen en el CEF oficial; los plugins/extensiones de
  Chrome no son compatibles con CEF 158.
- **Límites conocidos** (`docs/MAPA.md` §2.3): HTTPS-only es opt-in, no hay bloqueo de huella ni
  proxy, la caché/cookies se borran en caliente + carpeta de caché al reiniciar, y el proyecto
  no es un navegador endurecido tipo Tor. Los fallos de seguridad reales se tratan con prioridad.
