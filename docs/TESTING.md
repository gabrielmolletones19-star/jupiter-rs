# Probar la beta de Jupiter Rust

Gracias por probar la beta. Jupiter Rust está en **desarrollo activo y es experimental**:
buscamos testers que lo usen un rato en situaciones reales y nos cuenten qué funciona y qué no.

> **Antes de empezar**
> - **No lo uses como único navegador** ni para banca, trabajo crítico o cuentas importantes.
> - La **bóveda de contraseñas y el autollenado son experimentales**: prueba solo con
>   credenciales falsas.
> - Windows va **sin firma de código**: es normal que SmartScreen muestre «Windows protegió tu
>   PC». Pulsa **Más información → Ejecutar de todas formas** solo si descargaste el archivo de
>   la [release oficial](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3)
>   y verificaste su SHA-256.
> - No envíes cookies, tokens, contraseñas ni capturas con datos personales en issues o
>   discussions.

## Descargar y arrancar

- **Windows 10/11 x64**: `JupiterRust-setup-0.2.3.exe` (instalador) o
  `JupiterRust-0.2.3-portable.zip` (descomprimir y ejecutar `jupiter-rs.exe`; datos en `data\`).
- **Linux x64**: `JupiterRust-0.2.3-linux-x64.tar.gz` (verifica con `sha256sum -c
  SHA256SUMS-linux.txt`, extrae y ejecuta `./jupiter-rs.sh`; incluye `portable.txt` con datos
  en `./data`, bórralo para usar `~/.local/share/JupiterRust`) o el paquete
  `JupiterRust-0.2.3-linux-x64.deb` (`sudo apt install ./JupiterRust-0.2.3-linux-x64.deb`;
  crea lanzador, `.desktop` e icono). Dependencias de sistema en el README.
- **Fedora / openSUSE x64** (si la release incluye el `.rpm`, generado con `rpmbuild`):
  `sudo dnf install ./JupiterRust-0.2.3-linux-x64.rpm` (Fedora) o
  `sudo zypper install ./JupiterRust-0.2.3-linux-x64.rpm` (openSUSE); instala el mismo árbol que
  el `.deb` en `/usr/lib/jupiter-rs` y crea el lanzador `.desktop`. Para probarlo desde fuentes:
  `bash scripts/package-linux.sh --skip-build` con `rpm-build` instalado (`--no-rpm` lo omite).
- Verifica los hashes con `SHA256SUMS.txt` / `SHA256SUMS-linux.txt` (Windows:
  `certutil -hashfile <archivo> SHA256`; Linux: `sha256sum`).

## Prueba de 10–15 minutos

Marca lo que vayas probando y anota lo raro (no hace falta hacerlo todo):

- [ ] **Arranque**: abre la nueva pestaña, se ve el tema y responde la barra.
- [ ] **Navegación diaria**: escribe una URL, busca algo, usa atrás/adelante/recargar y zoom
      (`Ctrl+=` / `Ctrl+-` / `Ctrl+0`).
- [ ] **Webs que uses a diario**: correo, mensajería web (p. ej. WhatsApp Web), una web con
      PDF, compras o una web con vídeo. Anota si algo no carga o se ve mal.
- [ ] **Vídeo**: YouTube (AV1/VP9) y, si puedes, una web con MP4 H.264/AAC (sabemos que esas
      fallan; reporta solo si es un caso distinto).
- [ ] **Pestañas**: abre varias (`Ctrl+T`), cambia (`Ctrl+Tab`), mueve con
      `Ctrl+Mayús+Pág.Arriba/Abajo`, cierra y reabre (`Ctrl+Mayús+T`).
- [ ] **Incógnito** (`Ctrl+Mayús+N`): comprueba el aviso y que no guarda historial.
- [ ] **Escudos**: bloqueo de anuncios en una web conocida y página de Escudos.
- [ ] **Memory Saver**: deja pestañas de fondo y mira el indicador `◌` / Ajustes → Memory Saver.
- [ ] **Descargas**: descarga un archivo, pausa/reanuda/cancela y abre la página Descargas.
- [ ] **Ajustes** (`Ctrl+,`): buscador, barra lateral, cambio de tema (miniaturas), exportar e
      importar ajustes.
- [ ] **Perfiles y contraseñas**: crea un perfil y una bóveda con una contraseña **falsa**;
      prueba añadir una entrada y mostrar/copiar.
- [ ] **Paleta** (`Ctrl+K`), marcadores (`Ctrl+D`, `Ctrl+Mayús+O`) e historial (`Ctrl+H`).
- [ ] **Instancia única** (Linux/Windows): con la app abierta, ejecuta
      `jupiter-rs https://example.com` (o `./jupiter-rs.sh https://example.com`); debe abrir una
      pestaña en la instancia viva y el segundo proceso terminar.
- [ ] **Linux**: indica si usas X11 o Wayland (XWayland), GPU/driver y si `VA-API` acelera
      vídeo; prueba también con `./jupiter-rs.sh`.

## Cómo reportar

- **Bug concreto**: abre un
  [issue con la plantilla](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/new/choose)
  indicando: versión (`v0.2.3`), SO y versión, X11/Wayland o Windows, GPU/driver si aplica,
  pasos exactos, resultado esperado y real. Si puedes, adjunta captura **sin datos personales**.
- **Experiencia general / dudas / ideas**: usa
  [GitHub Discussions](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions) o la
  discusión de bienvenida
  [#103](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions/103).
- **Fallo de seguridad**: no lo publiques; sigue [`SECURITY.md`](../SECURITY.md).

## Límites conocidos (no hace falta reportarlos como bug)

- H.264/AAC/HEVC y DRM (Widevine/PlayReady) no están en el CEF oficial: algunas webs de vídeo
  no reproducen o van sin audio. YouTube funciona con AV1/VP9; hay **Abrir en el navegador del
  sistema** en el menú ☰ como parche.
- Extensiones de Chrome no son posibles en CEF 158; el PDF se abre con el visor externo.
- El instalador/ejecutable Windows no está firmado (SmartScreen avisa).
- Arrastrar pestañas con el ratón aún no está implementado (sí reordenar por teclado/paleta).
- Linux está validado en Xvfb y con el portable; escritorio real/Wayland/VA-API con hardware
  compatible sigue pendiente de testers (issue
  [#107](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/107)).
- La licencia es JRAL-1.0 (atribución visible obligatoria, uso comercial permitido; no es una
  licencia OSI).

## ¿Quieres aportar código o docs?

Lee [`CONTRIBUTING.md`](../CONTRIBUTING.md). Buenas primeras tareas: probar el `.rpm` en
Fedora/openSUSE y el empaquetado Linux (`.deb`/`.rpm`/`.desktop`), pruebas en Wayland/VA-API, accesibilidad
([#109](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/109)), arrastrar pestañas
([#108](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/108)), tests, i18n y
documentación. Los experimentos de motor alternativo viven en ramas `experiments/*` y no bloquean
la beta.
