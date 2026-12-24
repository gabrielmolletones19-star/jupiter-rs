# Lanzamiento de la beta abierta (v0.2.3) — plan y textos

Estado a 2026-12-22:

- **v0.2.3 publicada** con Windows (`setup.exe` + portable `.zip`) y **Linux x64 portable**
  (`JupiterRust-0.2.1-linux-x64.tar.gz`) + checksums (`SHA256SUMS.txt`,
  `SHA256SUMS-linux.txt`).
- **Capturas nuevas del diseño Zen rústico** (v0.2.3):
  - Español: `docs/capturas/nuevo-inicio-rustico-windows.png`,
    `docs/capturas/nuevo-ajustes-apariencia-rustico-windows.png`,
    `docs/capturas/despues-inicio-widgets-linux.png` y
    `docs/capturas/despues-temas-miniaturas-linux.png`.
  - Inglés: `docs/capturas/despues-inicio-widgets-linux-en.png` y
    `docs/capturas/despues-temas-miniaturas-linux-en.png`.
  - Recomendadas para el post de Facebook (3): inicio Windows nuevo, ajustes/temas Linux nuevo y
    (opcional) `docs/capturas/despues-juegos-doom-windows.png` como sorpresa.
- **README tipo landing**: aviso de beta/experimental, «no es 100 % Rust ni motor propio»,
  descargas, captura real de temas en Linux/CEF, límites y cómo ayudar.
- **[`docs/TESTING.md`](../docs/TESTING.md)**: guía de pruebas de 10–15 min y cómo reportar.
- **GitHub Discussions** activadas con discusión de bienvenida
  [#103](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions/103).
- **Issues de roadmap**:
  - [#105](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/105) firmar
    instalador/ejecutable (SmartScreen) — `help wanted`
  - [#106](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/106) H.264/AAC y
    DRM/Widevine — decisión de producto
  - [#107](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/107) probar GUI en
    Linux en vivo (X11/Wayland, VA-API, diálogos) — `help wanted`
  - [#108](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/108) arrastrar
    pestañas con el ratón — `good first issue`
  - [#109](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/109) auditoría de
    accesibilidad con lector de pantalla — `good first issue`
  - #104 (i18n fase 4) cerrado al completarse en PRs #98–#115.
- Documentación limpiada de referencias a proyectos privados ajenos.

## Orden recomendado de canales

1. **GitHub**: release v0.2.3 + Discussion #103 + issues etiquetados (base de todo).
2. **Oleada 1 — amigos/contactos** (WhatsApp/Telegram/LinkedIn): pedir uso real en tareas
   cotidianas y reportar fricción; incluye no técnicos y sirve para pulir onboarding.
3. **Oleada 2 — comunidad técnica**: **r/rust** (inglés, el mejor para testers y
   contribuidores), **Mastodon/Fosstodon** y **X** con GIF/captura; comunidades hispanas de
   Rust/software libre (Discord/Telegram).
4. **Más adelante (2–4 semanas)**: **r/browsers**, **r/Windows**, **r/linux** (texto adaptado y
   empaquetado real), **Show HN** cuando el landing/GIF estén rodados y ojalá con firma Windows;
   enviar propuesta a *This Week in Rust*.

No publicar el mismo texto en cinco sitios el mismo día; leer reglas de autopromoción de cada
subreddit y responder a los comentarios. La firma de código y H.264/AAC/DRM pueden tardar
semanas o meses: no son bloqueantes para una beta si se avisan de entrada.

## Reglas de mensaje (importante)

- Decir siempre **beta experimental temprana**, no navegador estable ni «el más optimizado».
- **No decir «navegador en Rust» a secas**: es **UI nativa/shell en Rust + CEF/Chromium**
  (C++). No es 100 % Rust ni un motor propio.
- Avisar de límites antes de que pregunten: H.264/AAC/DRM ausentes (AV1/VP9 sí; fallback
  «Abrir en el navegador del sistema»), sin extensiones Chrome, PDF externo, Windows sin firma
  (SmartScreen), bóveda de contraseñas experimental (usar credenciales falsas), Linux validado
  en Xvfb pero falta escritorio real/Wayland/VA-API, arrastrar pestañas pendiente.
- Licencia **JRAL-1.0**: atribución visible obligatoria, uso comercial permitido, **no OSI**;
  decirlo para que nadie se sienta engañado.
- **Asistencia de IA**: decirlo con naturalidad («desarrollado en gran parte con asistencia
  intensiva de IA, con revisión/pruebas/CI humanos»); no poner «vibecoded» como bandera ni
  ocultarlo si preguntan.
- No pedir instalar como navegador principal; pedir 10–15 min de prueba y feedback honesto.

## Checklist antes de publicar

- [x] Release v0.2.3 con Windows + Linux, tamaños y SHA-256 verificados.
- [x] README landing con aviso beta, descargas, capturas, límites y cómo ayudar.
- [x] `docs/TESTING.md` con guía de prueba y reporte.
- [x] Discussions activadas + discusión de bienvenida (#103).
- [x] Issues de roadmap con etiquetas; #104 cerrado.
- [x] Aviso de SmartScreen y pasos en README/TESTING.
- [x] Seguridad de comunidad activada y `CODE_OF_CONDUCT.md`.
- [x] Documentación sin referencias a proyectos privados ajenos.
- [x] CI Windows MSVC + Linux en verde; assets Linux/Windows en la release.
- [ ] Grabar GIF de 15–25 s (pestañas, temas, incógnito, Doom al final) para X/Mastodon.
- [ ] Oleada 1 (amigos/contactos) y responder feedback.
- [ ] Oleada 2 (r/rust + Mastodon/X + comunidades hispanas).
- [ ] A los 3–7 días: revisar descargas, views y issues; agradecer y etiquetar contribuidores.

## Textos listos para copiar

### r/rust (inglés)

**Título:**

> Jupiter Rust – beta desktop browser with a native Rust + CEF Views UI (not a from-scratch engine); looking for testers and feedback

**Cuerpo:**

> Hi r/rust,
>
> I’m building Jupiter Rust, an early-beta desktop browser. I want to be upfront: **it is not
> 100% Rust and it is not a new browser engine**. The native shell, toolbar, tabs,
> settings/internal pages, Memory Saver, adblock integration, password vault and updater are
> written in Rust using CEF Views; web rendering and the web platform come from **CEF
> (Chromium Embedded Framework)**.
>
> It is experimental and still missing a lot: official CEF builds don’t include H.264/AAC/DRM
> (YouTube works via AV1/VP9, and there is an “Open in system browser” fallback), Chrome
> extensions aren’t supported, Windows binaries are unsigned (SmartScreen warns), Linux has a
> portable tar.gz but has mostly been tested under Xvfb (real X11/Wayland/VA-API testing is
> pending), and dragging tabs with the mouse isn’t implemented yet. The password vault/autofill
> is experimental — please use dummy credentials, not real ones. Don’t use it as your only
> browser.
>
> What’s in v0.2.3:
> - Native Rust UI on CEF Views (no React/Electron/Node UI layer)
> - Windows 10/11 installer + portable zip; Linux x64 portable tar.gz
> - Adblock, Memory Saver, real incognito, downloads (pause/resume/cancel),
>   history/bookmark import, profiles, themes, es/en/ru UI, internal pages (including Doom as a
>   break)
> - CI with tests + clippy on Windows MSVC and Linux; benchmarks and limitations documented in
>   the repo
>
> Release (beta, unsigned): https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3
> Source/docs/known issues: https://github.com/gabrielmolletones19-star/jupiter-rs
> Testing guide: https://github.com/gabrielmolletones19-star/jupiter-rs/blob/master/docs/TESTING.md
> Discussions: https://github.com/gabrielmolletones19-star/jupiter-rs/discussions
>
> I’m looking for:
> - Windows 10/11 and Linux testers: does it start, render your daily sites, download files,
>   and behave with your GPU/compositor?
> - Honest UX/performance feedback, especially on the native UI and settings/themes flow.
> - Contributors: Linux packaging/testing, accessibility, tests, docs, profiling, or
>   experiments with alternative engines (WebView2 and Servo PoCs live in separate branches;
>   CEF stays the main engine for now).
>
> Please use the issue template for bugs and include OS/version/steps; no cookies or personal
> data in logs.
>
> (Disclosure: personal project, developed with heavy AI assistance and human review/testing.
> License is JRAL-1.0, an attribution-required license, not OSI-approved; commercial use is
> allowed with visible credit — see LICENSE.)
>
> Thanks for reading — even “I tried it and X broke” is useful.

### Mastodon / X (español)

> 🪐 **Beta experimental de Jupiter Rust** — navegador de escritorio con **UI nativa en Rust
> sobre CEF/Chromium** (no es 100 % Rust ni un motor propio: el render lo pone CEF).
>
> v0.2.3 beta para Windows y Linux x64. Falta mucho: códecs H.264/AAC/DRM, extensiones, firma
> de código, arrastrar pestañas… No lo uses como navegador principal todavía; y si pruebas la
> bóveda de contraseñas, usa datos falsos.
>
> Busco testers y feedback honesto. También ayuda en packaging Linux, accesibilidad, tests o
> experimentos de motor en ramas aparte.
>
> ⬇️ https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3
> 🧪 https://github.com/gabrielmolletones19-star/jupiter-rs/blob/master/docs/TESTING.md
> 💬 https://github.com/gabrielmolletones19-star/jupiter-rs/discussions
>
> Licencia JRAL-1.0 (atribución visible, no OSI). #Rust #Linux #Windows #Desarrollo

Para X adjuntar GIF de 15–20 s; hilo de 2 posts: uno visual y otro técnico («qué es Rust, qué es
CEF, qué falta»).

### X (inglés, corto)

> Jupiter Rust v0.2.3 beta is out 🪐 — a desktop browser with a **native Rust UI on top of
> CEF/Chromium** (not 100% Rust, not a new engine). Windows + Linux x64.
>
> Early and experimental: no H.264/DRM yet, unsigned Windows build, many rough edges. Looking
> for testers and honest feedback, not daily-driver users yet.
>
> https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3

### LinkedIn (español)

> **Lancé la beta experimental de Jupiter Rust** — un navegador de escritorio con interfaz
> nativa en Rust sobre CEF/Chromium.
>
> Quiero ser claro: **no es 100 % Rust ni un motor propio**. La barra, pestañas, Escudos,
> Memory Saver, ajustes, perfiles, contraseñas, actualizador y páginas internas están en Rust;
> el renderizado web lo pone CEF/Chromium. Está en beta temprana y le falta bastante: códecs
> H.264/AAC y DRM, extensiones de Chrome, firma de código (SmartScreen avisa), arrastrar
> pestañas y pruebas en escritorio Linux real/Wayland.
>
> Ya están Windows (instalador y portable) y Linux x64 portable:
> https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3
>
> No lo uses como navegador principal todavía (y si pruebas la bóveda de contraseñas, usa datos
> falsos). Busco testers que lo prueben 10–15 minutos y cuenten qué falla o qué no se entiende,
> y gente que quiera aportar en packaging Linux, accesibilidad, tests o documentación. Guía de
> pruebas: https://github.com/gabrielmolletones19-star/jupiter-rs/blob/master/docs/TESTING.md
> Feedback: https://github.com/gabrielmolletones19-star/jupiter-rs/discussions
> Licencia JRAL-1.0 (atribución visible, no OSI). ¡Gracias! 🙌

### Mensaje corto para amigos (WhatsApp/Telegram)

> Epale, estoy probando la beta de un navegador que hice (Jupiter Rust): la interfaz está en
> Rust y el motor es CEF/Chromium, así que no es 100 % Rust ni un motor propio. Está
> experimental y le falta mucho (vídeos H.264/DRM, firma, etc.), así que no lo uses como tu
> navegador principal todavía.
>
> ¿Me lo instalas y lo usas un rato para probar (YouTube, WhatsApp Web, PDF, compras…)? Está
> para Windows y Linux:
> https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3
> En Windows va a decir «Windows protegió tu PC» porque aún no lo firmé: Más información →
> Ejecutar de todas formas (verifica el hash si quieres). Si la bóveda de contraseñas pide
> crear una, usa una contraseña falsa.
> Cualquier cosa rara o que no se entienda, me la dices o la abres aquí:
> https://github.com/gabrielmolletones19-star/jupiter-rs/issues ¡Gracias! 🙌

### Facebook (español, tono personal)

> Les cuento que llevo un tiempo haciendo **Jupiter Rust**, un navegador de escritorio con
> interfaz nativa en Rust sobre CEF/Chromium (no es 100 % Rust ni un motor propio). Ya está en
> beta experimental para Windows y Linux:
> https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3
>
> Tiene pestañas nativas, modo incógnito, bloqueo de anuncios, ahorro de memoria, descargas,
> perfiles, y español/inglés/ruso. Le falta bastante (vídeos H.264/DRM, extensión de Chrome,
> firma, etc.), así que no lo usen como navegador principal todavía. Si lo prueban, cualquier
> cosa que no se entienda o falle me la dicen o la abren aquí:
> https://github.com/gabrielmolletones19-star/jupiter-rs/issues ¡Gracias! 🙌

### Show HN (más adelante, cuando esté rodado el landing/GIF)

**Título:**

> Show HN: Jupiter Rust – A native Rust UI on top of CEF (early beta)

**Primer comentario:**

> Author here. Jupiter Rust is a desktop browser whose shell/UI (tabs, toolbar, settings,
> internal pages, Memory Saver, adblock integration, updater) is written in Rust using CEF
> Views, while rendering/web platform comes from CEF/Chromium. It’s not 100% Rust and not a
> new engine.
>
> It’s an early beta: Windows and Linux x64 builds are available (unsigned on Windows;
> SmartScreen warns). Known limits: official CEF builds lack H.264/AAC/DRM (YouTube works via
> AV1/VP9, and there’s an “open in system browser” fallback), no Chrome extensions, Linux
> tested mostly under Xvfb so real desktop/Wayland/VA-API reports are very welcome, password
> vault is experimental (use dummy credentials).
>
> What I’d like feedback on: native UI/UX, startup and RAM/CPU behavior, Linux packaging, and
> whether the honest beta framing is clear. Repo/docs/testing guide in the links; happy to
> answer technical questions.

### Notas para r/browsers, r/Windows y r/linux (más adelante)

- **r/browsers**: enfocar en el navegador y sus límites (H.264/DRM, extensiones, firma), no en
  «Rust»; pedir testers y feedback de UX; enlazar release y TESTING.
- **r/Windows**: instalador/portable, SmartScreen y qué falta de firma; pedir reportes en
  Windows 10/11 con GPU/driver.
- **r/linux**: portable Linux x64, dependencias, X11/Wayland/VA-API; pedir testers para #107 y
  proponer `.deb`/AppImage como contribución, dejando claro que es beta.
