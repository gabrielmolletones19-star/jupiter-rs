# Lanzamiento de la beta abierta (v0.2.0) — plan y textos

Estado a 2026-12-22:

- **v0.2.0 publicada** (instalador + portable + `SHA256SUMS.txt`).
- **GitHub Discussions activadas** (categorías Announcements, General, Ideas, Polls, Q&A,
  Show and tell) con la discusión de bienvenida
  [#103](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions/103).
- **Issues de roadmap abiertos** para que la comunidad tenga por dónde entrar:
  - [#104](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/104) i18n fase 4
    (Contraseñas, Perfiles, Actualizaciones, Juegos) — `good first issue`
  - [#105](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/105) firmar
    instalador/ejecutable (SmartScreen) — `help wanted`
  - [#106](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/106) H.264/AAC y
    DRM/Widevine — decisión de producto
  - [#107](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/107) probar GUI en
    Linux en vivo — `help wanted`
  - [#108](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/108) arrastrar
    pestañas con el ratón — `good first issue`
  - [#109](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/109) auditoría de
    accesibilidad con lector de pantalla
- README con aviso de SmartScreen y enlace a Discussions; plantilla de issues con acceso a
  Discussions.
- Señales actuales: 0 stars, 0 forks, 0 issues (antes de este roadmap), 5 views / 1 visitante
  único, 3 descargas de assets de la release. Los 1 582 clones / 359 «únicos» de Traffic son
  casi seguro bots/escáneres (0 referrers, ratio clones/visitas extremo).

## Recomendación

**Lanzar ya, en beta abierta y en dos oleadas**, sin esperar a la firma ni a H.264/AAC/DRM:

1. **Oleada 1 (amigos y contactos, incluidos no técnicos)**: pedirles que usen el instalador
   para tareas reales (correo, YouTube, banca, compras, PDF, WhatsApp Web) y que reporten en
   Issues/Discussions lo que no entiendan o falle. Es la mejor fuente de feedback de «usuario
   promedio» y no depende de la firma.
2. **Oleada 2 (público técnico: LinkedIn, X, comunidades de Rust)**: publicar el post de
   lanzamiento con el aviso de SmartScreen y los límites conocidos delante. Esperar unos días
   tras la oleada 1 para corregir la fricción más obvia antes de abrir a más gente.

No esperar a «tenerlo más completo»: el proyecto ya tiene instalador, portable, README con
capturas, CI, licencia, 3 idiomas, plantillas de issues y Discussions. La firma de código y los
códecs propietarios pueden tardar semanas o meses y están avisados como límites conocidos.

## Checklist antes de publicar

- [x] Release v0.2.0 con assets y `SHA256SUMS.txt`.
- [x] Discussions activadas + discusión de bienvenida (#103).
- [x] Issues de roadmap con etiquetas (#104–#108, #109).
- [x] Aviso de SmartScreen en README y en el texto de bienvenida.
- [x] Seguridad de comunidad activada: reporte privado de vulnerabilidades
      (`PUT /private-vulnerability-reporting`), Dependabot alerts y security updates, secret
      scanning con push protection y security policy. Code scanning (CodeQL) queda pendiente:
      con Rust + CEF el build es pesado; configurarlo con cuidado o más adelante.
- [x] `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1) enlazado en README y CONTRIBUTING para
      completar Community Standards.
- [x] Ramas limpias: `delete_branch_on_merge` activado y las 104 ramas de PRs mergeados
      borradas en GitHub; solo quedan `master` y las 5 `experiments/*` (trabajo no fusionado).
- [ ] Adjuntar 1 captura o GIF corto en el post de LinkedIn/X (opcional; las del README sirven).
- [ ] Publicar el post (los textos de abajo) y responder a los primeros comentarios.
- [ ] A los 3–7 días: mirar descargas de la release, views/referrers y issues nuevos.

## Textos listos para copiar

### LinkedIn (español)

> **Lancé Jupiter Rust: un navegador de escritorio escrito en Rust con CEF/Chromium** 🦀
>
> Llevo tiempo construyéndolo como proyecto de portafolio: interfaz nativa con CEF Views (sin
> Electron ni React en la barra), lógica en Rust, Escudos/adblock, Memory Saver, modo incógnito
> real, descargas, contraseñas con bóveda local, perfiles, paleta de comandos, menú ☰, ajustes
> con barra lateral y buscador, y español/inglés/ruso con detección automática.
>
> Acabo de publicar la **v0.2.0 en beta abierta** para Windows (instalador y portable):
> https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0
>
> Es un proyecto personal con licencia de atribución visible (JRAL-1.0) y necesito feedback
> real: bugs, cosas que no se entiendan, sugerencias. El instalador aún no está firmado, así
> que Windows puede avisar con SmartScreen (Más información → Ejecutar de todas formas); y
> H.264/AAC/DRM y extensiones de Chrome no son compatibles con el CEF oficial (YouTube y la
> mayoría de webs sí van).
>
> Si lo pruebas, cuéntame en GitHub Discussions o abre un issue. ¡Gracias! 🙌

### X / Twitter (español)

> Lancé **Jupiter Rust** v0.2.0 🦀: navegador de escritorio en Rust + CEF/Chromium, UI nativa,
> adblock, Memory Saver, incógnito, 3 idiomas (es/en/ru) y menú ☰. Beta abierta Windows
> (instalador/portable, sin firma aún: SmartScreen avisa). Feedback y bugs:
> https://github.com/gabrielmolletones19-star/jupiter-rs

### X / Twitter (inglés)

> Jupiter Rust v0.2.0 is out 🦀: a desktop browser built in Rust + CEF/Chromium with a native
> toolbar, adblock, Memory Saver, real incognito, es/en/ru UI and a ☰ menu. Open Windows beta
> (unsigned: SmartScreen may warn). Feedback/bugs:
> https://github.com/gabrielmolletones19-star/jupiter-rs

### Reddit (tentativo; leer reglas del subreddit antes)

Subreddits razonables: r/rust (mejor en el hilo periódico de *Show and tell* o con etiqueta
`Show and tell` si las reglas lo permiten), r/browsers, r/opensource, r/Windows. **No publiques el
mismo día en todos**: empieza por uno o dos, lee sus reglas de autopromoción y responde a los
comentarios (allí son muy directos con lo de «otro navegador»; lleva los límites conocidos por
delante).

Título:

> Jupiter Rust — a desktop browser written in Rust with a native CEF Views toolbar (open beta,
> Windows)

Cuerpo (inglés):

> Hi! I've been building **Jupiter Rust**, a desktop browser written in Rust that uses
> CEF/Chromium as the engine but keeps the toolbar/tabs native in Rust (no Electron, no React
> chrome). It's a personal portfolio project, now in **open beta**.
>
> What works: native tabs, real incognito, Shields/adblock, Memory Saver, downloads with
> pause/resume/cancel, history, bookmarks, passwords vault, profiles, Ctrl+K command palette,
> settings with sidebar + search, es/en/ru UI with auto-detection, ☰ menu, update checker.
>
> Known limits: the installer is **unsigned** (Windows SmartScreen may warn → More info → Run
> anyway; SHA-256 in `SHA256SUMS.txt`), no H.264/AAC/DRM in the official CEF build (YouTube
> works with AV1/VP9; some MP4/DRM sites don't), Chrome extensions not supported, Linux compiles
> in CI but the GUI is untested.
>
> Download: https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0
> Feedback/bugs: https://github.com/gabrielmolletones19-star/jupiter-rs/discussions and Issues.
> There's an "Open in system browser" fallback in the ☰ menu for sites that need codecs/DRM.
> Thanks for trying it!

### Facebook (español, tono personal)

> Les cuento que llevo un tiempo haciendo **Jupiter Rust**, un navegador de escritorio en Rust
> con motor CEF/Chromium. Ya está en **beta abierta** para Windows (instalador/portable):
> https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0
>
> Tiene pestañas nativas, modo incógnito, bloqueo de anuncios, ahorro de memoria, descargas,
> contraseñas, perfiles, español/inglés/ruso y un menú ☰ con las opciones. El instalador aún no
> está firmado, así que Windows va a mostrar un aviso (Más información → Ejecutar de todas
> formas). YouTube va bien; algunas webs con vídeo H.264/DRM no van todavía.
>
> Si lo prueban, cualquier cosa que no se entienda o falle me la dicen o la abren aquí:
> https://github.com/gabrielmolletones19-star/jupiter-rs/issues ¡Gracias! 🙌

### Mensaje corto para amigos (WhatsApp/Telegram)

> Epale, estoy probando un navegador que hice en Rust (Jupiter Rust). ¿Me lo instalas y lo usas
> un rato como tu navegador normal (YouTube, WhatsApp Web, PDF, compras…)? Está en:
> https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0
> Windows va a decir «Windows protegió tu PC» porque aún no lo firmé: Más información →
> Ejecutar de todas formas. Cualquier cosa rara o que no se entienda, me la dices o la abres
> aquí: https://github.com/gabrielmolletones19-star/jupiter-rs/issues
