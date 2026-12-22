# Changelog / Novedades

Todas las versiones relevantes de Jupiter Rust. Formato basado en
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y versionado
[semver](https://semver.org/lang/es/).

## [0.2.0] — 2026-12-22

Segunda release pública; `master` estable CEF con las funciones añadidas desde v0.1.0:

### Añadido

- **Importar historial** de Chrome/Chromium/Edge/Brave/Firefox (SQLite, solo lectura o copia
  temporal) desde la página Historial (PR #78).
- **Doom offline** en la página Juegos: raycaster propio en canvas (PR #79).
- **Privacidad**: página para borrar historial, cookies CEF, caché (en caliente +
  `clear-cache.flag` al arrancar) y lista de descargas, con «Borrar todo» (PR #80).
- **Descargas**: Abrir / Abrir PDF con el visor del sistema, Abrir carpeta y Vaciar lista
  (PR #80).
- **Reordenar pestañas** con `Ctrl+Mayús+Pág.Arriba/Abajo` o desde la paleta (PR #81).
- **Modo incógnito real** con `RequestContext` CEF en memoria (`Ctrl+Mayús+N` o paleta), sin
  historial/sesión/contraseñas, con aviso visible en la nueva pestaña (PR #82 y #84).
- **Instancia única en Linux/macOS** mediante socket Unix (PR #83; validado en compilación y
  tests vía CI en Linux).
- **Exportar/Importar ajustes** con diálogos nativos y validación de `config.txt` (PR #85).
- **Solo HTTPS (HTTPS-only)** opt-in en Escudos: reescribe `http://` público a `https://`
  respetando localhost/redes locales (PR #86).
- **Accesibilidad básica**: foco visible global, `prefers-reduced-motion` y `aria-label` en
  buscadores (PR #87).
- **CI GitHub Actions** para Windows MSVC y Linux x64 con tests y build release (PR #88).
- **Jupiter Rust Attribution License 1.0**: uso comercial y derivados permitidos con
  **atribución visible obligatoria** a Jupiter Rust / Gabriel Molletones; avisos de terceros,
  política de seguridad, plantillas de issues/PR y documentación de comunidad (PR #89 y #92).
- **Release automática** para tags `v*`: tests, build, Inno Setup, portable + instalador,
  `SHA256SUMS.txt`, artifact y GitHub Release (PR #90).

### Cambiado

- `Cargo.toml` y `crates/jupiter-core` pasan a versión `0.2.0`; instalador por defecto `0.2.0`.
- README con capturas, secciones de comunidad/licencia/CI/release y badges.

### Limitaciones conocidas

- H.264/AAC y DRM/Widevine no están en el CEF oficial; extensiones de Chrome no son posibles
  en CEF 158; PDF con visor externo; arrastrar pestañas con ratón pendiente; binarios sin firma
  de código (SmartScreen puede avisar; verifica `SHA256SUMS.txt`).

## [0.1.0] — 2026-12-22

Primera release pública (portable e instalador Inno Setup): navegador Rust + CEF con interfaz
nativa, Escudos, Memory Saver, descargas nativas, historial, marcadores, paleta `Ctrl+K`,
juegos 2048/Serpiente, perfiles, bóveda de contraseñas y aplicador de actualizaciones.
