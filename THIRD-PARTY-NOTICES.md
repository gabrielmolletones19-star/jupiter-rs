# Avisos de terceros (Third-Party Notices)

Jupiter Rust (el código y recursos propios de este repositorio) se publica bajo la
**Jupiter Rust Attribution License 1.0** de [`LICENSE`](LICENSE): permite uso comercial pero
exige **atribución visible** a Jupiter Rust / Gabriel Molletones (p. ej. en «Acerca de» o
«Créditos» de la app, o en la documentación del producto). Este documento resume los componentes
de terceros que usa o empaqueta y sus licencias; **no sustituye** a los textos completos que
acompañan a cada componente y esas licencias de terceros no cambian.

## Runtime CEF / Chromium

- **CEF (Chromium Embedded Framework)** — runtime `libcef` y binarios auxiliares que se descargan
  al compilar (no están versionados en este repo) y se empaquetan en el portable/instalador:
  licencia **BSD-3-Clause** de CEF y las licencias de código abierto de Chromium y sus
  dependencias. El paquete generado incluye `CREDITS.html` con los avisos completos; al
  redistribuir un portable/instalador debe conservarse.
- Crate `cef` / `cef-dll-sys` / `download-cef`: **Apache-2.0 OR MIT** (ver `Cargo.lock`).

## Crates de Rust (Cargo.lock)

El árbol de dependencias usa mayoritariamente licencias permisivas compatibles con MIT
(**MIT OR Apache-2.0** y variantes). Resumen por familia (consultar el `Cargo.toml` de cada crate
para el texto exacto):

- **MIT OR Apache-2.0** (y `Apache-2.0 OR MIT`, `MIT/Apache-2.0`, `Apache-2.0 WITH LLVM-exception
  OR Apache-2.0 OR MIT`, `MIT OR Apache-2.0 OR Zlib`, etc.): `cef`, `ureq`, `serde_json`,
  `image`, `flate2`, `base64`, `toml`/`serde` transitivos, `clap`/`anyhow` de build, etc.
- **MPL-2.0**: `adblock` (adblock-rust 0.13.7), usado por los Escudos; su código fuente está en
  el crate y cualquier modificación a sus archivos debe respetar MPL-2.0.
- **Apache-2.0 AND ISC** / **ISC**: `ring` 0.17 (`ring` incluye código OpenSSL con licencia
  ISC/Apache-2.0), `rustls`, `rustls-webpki`, `untrusted`, `libloading`, `aws-lc-rs`/`aws-lc-sys`
  (ISC + Apache-2.0 + OpenSSL + MIT/BSD).
- **MIT**: `rusqlite`/`rusqlite-vfs`, `libsqlite3-sys` (SQLite 3 es de dominio público; el
  binding Rust es MIT), `bytes`, `console`, `indicatif`, `objc2*`, etc.
- **BSD-3-Clause**: `subtle`, `sha1_smol`, `moxcms`/`pxfm` (BSD-3-Clause OR Apache-2.0).
- **Unicode-3.0**: `icu_*`, `litemap`, `yoke`, etc. (datos Unicode).
- **CDLA-Permissive-2.0**: `webpki-roots`.
- **Zlib / Zlib OR Apache-2.0 OR MIT**: `zlib-rs`, `foldhash`, `bytemuck`.
- **Unlicense OR MIT**: `aho-corasick`, `memchr`, `byteorder-lite`.
- **MIT OR Apache-2.0 OR LGPL-2.1-or-later**: `r-efi` (solo target UEFI, no usado en Windows/Linux
  de escritorio).
- **bzip2-1.0.6**: `libbz2-rs-sys` (transitiva de `flate2`/`zip`).

Para regenerar la lista exacta usa `cargo metadata --format-version 1 --locked` (campo `license`)
o una herramienta como `cargo-license`/`cargo-deny`.

## Filtros de Escudos

- `crates/jupiter-core/resources/filters.txt` es un subconjunto de reglas comunes de
  **EasyList** (https://easylist.to), usada como lista de respaldo integrada. EasyList/EasyPrivacy
  se publican bajo **CC BY-SA 3.0 / GPLv3** (dual); ese archivo conserva la atribución y su
  licencia, y no se reclama bajo MIT. La lista completa se descarga en tiempo de ejecución
  desde `easylist.to` y `ublockorigin.github.io` (https://github.com/gorhill/uBlock, GPLv3) y no
  se empaqueta en el binario.

## Icono y herramientas de diseño

- El icono (`assets/icon.sculta`, `assets/icon-source.png`, `assets/icon.png`, `assets/icon.ico`)
  es diseño propio del proyecto (bajo `LICENSE`, Jupiter Rust Attribution License 1.0).
- `scripts/render-icon-sculta.mjs` usa opcionalmente el paquete npm `sculta-3d`
  ([Sculta](https://github.com/wrong-nebula/sculta), **GPL-3.0-or-later**) como **herramienta de
  desarrollo** para regenerar el PNG del icono; no es dependencia de Jupiter ni se enlaza en el
  ejecutable. No se ha copiado código de Sculta al repositorio; ver
  [`docs/REFERENCIA-YTM-RS.md`](docs/REFERENCIA-YTM-RS.md).
- `scripts/make-icon.ps1` y el resto de scripts propios están bajo la licencia del proyecto
  (`LICENSE`, Jupiter Rust Attribution License 1.0).

## Marcas

Los nombres y logos de terceros (Chromium, CEF, GitHub, EasyList, YouTube, etc.) pertenecen a
sus respectivos dueños y solo se mencionan con fines descriptivos o de interoperabilidad. Jupiter
Rust no está afiliado a Google/Chromium, al proyecto CEF ni a los mantenedores de EasyList.
