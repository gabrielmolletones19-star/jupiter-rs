#!/usr/bin/env bash
# Empaqueta Jupiter Rust para Linux x64:
#   - dist/JupiterRust-<version>-linux-x64.tar.gz  (portable con runtime CEF)
#   - dist/JupiterRust-<version>-linux-x64.deb     (si hay dpkg-deb; integra .desktop e icono)
#   - dist/SHA256SUMS-linux.txt
# Uso: scripts/package-linux.sh [--skip-build] [--no-deb]
set -euo pipefail
cd "$(dirname "$0")/.."

SKIP_BUILD=0
BUILD_DEB=1
for arg in "$@"; do
  case "$arg" in
    --skip-build) SKIP_BUILD=1 ;;
    --no-deb) BUILD_DEB=0 ;;
    -h|--help) echo "Uso: scripts/package-linux.sh [--skip-build] [--no-deb]"; exit 0 ;;
    *) echo "Argumento no reconocido: $arg" >&2; exit 2 ;;
  esac
done

if [ "$SKIP_BUILD" -eq 0 ]; then
  bash scripts/build.sh build --release --locked
fi

VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
if [ -z "$VERSION" ]; then
  echo "No se pudo leer la versión de Cargo.toml" >&2
  exit 1
fi

TARGET=target/release
RUNTIME_FILES=(
  jupiter-rs
  libcef.so
  chrome-sandbox
  chrome_100_percent.pak
  chrome_200_percent.pak
  resources.pak
  icudtl.dat
  v8_context_snapshot.bin
  libvk_swiftshader.so
  libvulkan.so.1
  vk_swiftshader_icd.json
  CREDITS.html
)
for f in "${RUNTIME_FILES[@]}"; do
  if [ ! -e "$TARGET/$f" ]; then
    echo "Falta $f en target/release (compila antes con scripts/build.sh build --release)" >&2
    exit 1
  fi
done
if [ ! -d "$TARGET/locales" ]; then
  echo "Falta locales/ en target/release" >&2
  exit 1
fi

NAME="JupiterRust-$VERSION-linux-x64"
STAGE="dist/$NAME"
TARBALL="dist/$NAME.tar.gz"
DEB="dist/$NAME.deb"
SUMS="dist/SHA256SUMS-linux.txt"
mkdir -p dist
rm -rf "$STAGE" "$TARBALL" "$DEB" "$SUMS"
mkdir -p "$STAGE/locales"

for f in "${RUNTIME_FILES[@]}"; do
  cp -a "$TARGET/$f" "$STAGE/$f"
done
cp -a "$TARGET/locales/." "$STAGE/locales/"
cp -a README.md LICENSE THIRD-PARTY-NOTICES.md "$STAGE/"
cp -a assets/icon.png "$STAGE/icon.png"
# Portable: datos en ./data junto al ejecutable (borra portable.txt para usar ~/.local/share).
: > "$STAGE/portable.txt"
cat > "$STAGE/jupiter-rs.sh" <<'LAUNCH'
#!/usr/bin/env bash
# Lanzador del portable Linux: hace que libcef.so se encuentre junto al ejecutable.
set -euo pipefail
HERE="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
export LD_LIBRARY_PATH="$HERE${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$HERE/jupiter-rs" "$@"
LAUNCH
chmod +x "$STAGE/jupiter-rs.sh" "$STAGE/jupiter-rs" "$STAGE/chrome-sandbox" 2>/dev/null || true

echo "Comprimiendo $TARBALL (puede tardar por libcef.so)..."
tar -C dist -czf "$TARBALL" "$NAME"
SIZE=$(stat -c '%s' "$TARBALL")
DIRSIZE=$(du -sh "$STAGE" | cut -f1)
echo "Portable Linux listo: $TARBALL ($SIZE B; $DIRSIZE descomprimido)"

if [ "$BUILD_DEB" -eq 1 ]; then
  if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "AVISO: dpkg-deb no está instalado; se omite el .deb" >&2
    BUILD_DEB=0
  fi
fi

if [ "$BUILD_DEB" -eq 1 ]; then
  DEBROOT="dist/deb-root"
  rm -rf "$DEBROOT"
  mkdir -p "$DEBROOT/DEBIAN" \
    "$DEBROOT/usr/bin" \
    "$DEBROOT/usr/lib/jupiter-rs/locales" \
    "$DEBROOT/usr/share/applications" \
    "$DEBROOT/usr/share/icons/hicolor/256x256/apps" \
    "$DEBROOT/usr/share/doc/jupiter-rs"

  for f in "${RUNTIME_FILES[@]}"; do
    cp -a "$TARGET/$f" "$DEBROOT/usr/lib/jupiter-rs/$f"
  done
  cp -a "$TARGET/locales/." "$DEBROOT/usr/lib/jupiter-rs/locales/"
  chmod +x "$DEBROOT/usr/lib/jupiter-rs/jupiter-rs" "$DEBROOT/usr/lib/jupiter-rs/chrome-sandbox" 2>/dev/null || true

  cat > "$DEBROOT/usr/bin/jupiter-rs" <<'WRAPPER'
#!/usr/bin/env bash
# Lanzador instalado: localiza el runtime en /usr/lib/jupiter-rs (o ../lib junto al wrapper).
set -euo pipefail
BIN_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
LIB_DIR="$BIN_DIR/../lib/jupiter-rs"
if [ ! -x "$LIB_DIR/jupiter-rs" ]; then
  LIB_DIR="/usr/lib/jupiter-rs"
fi
export LD_LIBRARY_PATH="$LIB_DIR${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$LIB_DIR/jupiter-rs" "$@"
WRAPPER
  chmod 755 "$DEBROOT/usr/bin/jupiter-rs"
  cp -a assets/jupiter-rs.desktop "$DEBROOT/usr/share/applications/jupiter-rs.desktop"
  cp -a assets/icon.png "$DEBROOT/usr/share/icons/hicolor/256x256/apps/jupiter-rs.png"
  cp -a README.md LICENSE THIRD-PARTY-NOTICES.md assets/icon.png "$DEBROOT/usr/share/doc/jupiter-rs/"
  chmod 644 "$DEBROOT/usr/share/applications/jupiter-rs.desktop" "$DEBROOT/usr/share/icons/hicolor/256x256/apps/jupiter-rs.png" "$DEBROOT/usr/share/doc/jupiter-rs/"*

  INSTALLED_SIZE=$(du -sk "$DEBROOT/usr" | cut -f1)
  cat > "$DEBROOT/DEBIAN/control" <<CONTROL
Package: jupiter-rs
Version: $VERSION
Section: web
Priority: optional
Architecture: amd64
Installed-Size: $INSTALLED_SIZE
Maintainer: Gabriel Molletones <gabrielmolletones19-star@users.noreply.github.com>
Homepage: https://github.com/gabrielmolletones19-star/jupiter-rs
Depends: libc6, libgcc-s1, libasound2 | libasound2t64, libatk1.0-0 | libatk1.0-0t64, libatk-bridge2.0-0 | libatk-bridge2.0-0t64, libatspi2.0-0 | libatspi2.0-0t64, libcairo2, libcups2 | libcups2t64, libdbus-1-3, libdrm2, libexpat1, libfontconfig1, libfreetype6, libgbm1, libglib2.0-0 | libglib2.0-0t64, libgobject-2.0-0, libnspr4, libnss3, libpango-1.0-0, libpng16-16 | libpng16-16t64, libsystemd0, libudev1, libx11-6, libxcb1, libxcomposite1, libxdamage1, libxext6, libxfixes3, libxkbcommon0, libxrandr2
Description: Navegador de escritorio experimental con UI Rust y CEF/Chromium
 Jupiter Rust es un navegador de escritorio con interfaz nativa en Rust (CEF Views)
 y motor web CEF/Chromium. Beta experimental.
CONTROL
  chmod 644 "$DEBROOT/DEBIAN/control"
  (
    cd "$DEBROOT"
    find usr -type f -print0 | sort -z | xargs -0 md5sum > DEBIAN/md5sums
  )
  chmod 644 "$DEBROOT/DEBIAN/md5sums"

  echo "Empaquetando $DEB (xz; puede tardar por libcef.so)..."
  dpkg-deb --root-owner-group -Zxz -z6 --build "$DEBROOT" "$DEB" >/dev/null
  rm -rf "$DEBROOT"
  DEBSIZE=$(stat -c '%s' "$DEB")
  echo "Paquete Debian listo: $DEB ($DEBSIZE B)"
fi

(
  cd dist
  sha256sum "$NAME.tar.gz" > "$(basename "$SUMS")"
  if [ -f "$NAME.deb" ]; then
    sha256sum "$NAME.deb" >> "$(basename "$SUMS")"
  fi
)
cat "$SUMS"
