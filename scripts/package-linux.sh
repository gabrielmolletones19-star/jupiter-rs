#!/usr/bin/env bash
# Empaqueta Jupiter Rust para Linux x64:
#   - dist/JupiterRust-<version>-linux-x64.tar.gz  (portable con runtime CEF)
#   - dist/JupiterRust-<version>-linux-x64.deb     (si hay dpkg-deb; integra .desktop e icono)
#   - dist/JupiterRust-<version>-linux-x64.rpm     (si hay rpmbuild; integra .desktop e icono)
#   - dist/SHA256SUMS-linux.txt
# Uso: scripts/package-linux.sh [--skip-build] [--no-deb] [--no-rpm]
set -euo pipefail
cd "$(dirname "$0")/.."

SKIP_BUILD=0
BUILD_DEB=1
BUILD_RPM=1
for arg in "$@"; do
  case "$arg" in
    --skip-build) SKIP_BUILD=1 ;;
    --no-deb) BUILD_DEB=0 ;;
    --no-rpm) BUILD_RPM=0 ;;
    -h|--help) echo "Uso: scripts/package-linux.sh [--skip-build] [--no-deb] [--no-rpm]"; exit 0 ;;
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
RPM="dist/$NAME.rpm"
SUMS="dist/SHA256SUMS-linux.txt"
mkdir -p dist
rm -rf "$STAGE" "$TARBALL" "$DEB" "$RPM" "$SUMS"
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

# Árbol instalado común para .deb y .rpm: runtime en /usr/lib/jupiter-rs,
# lanzador en /usr/bin/jupiter-rs, .desktop, icono y documentación.
stage_installed_tree() {
  local root="$1"
  mkdir -p "$root/usr/bin" \
    "$root/usr/lib/jupiter-rs/locales" \
    "$root/usr/share/applications" \
    "$root/usr/share/icons/hicolor/256x256/apps" \
    "$root/usr/share/doc/jupiter-rs"

  for f in "${RUNTIME_FILES[@]}"; do
    cp -a "$TARGET/$f" "$root/usr/lib/jupiter-rs/$f"
  done
  cp -a "$TARGET/locales/." "$root/usr/lib/jupiter-rs/locales/"
  chmod +x "$root/usr/lib/jupiter-rs/jupiter-rs" "$root/usr/lib/jupiter-rs/chrome-sandbox" 2>/dev/null || true

  cat > "$root/usr/bin/jupiter-rs" <<'WRAPPER'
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
  chmod 755 "$root/usr/bin/jupiter-rs"
  cp -a assets/jupiter-rs.desktop "$root/usr/share/applications/jupiter-rs.desktop"
  cp -a assets/icon.png "$root/usr/share/icons/hicolor/256x256/apps/jupiter-rs.png"
  cp -a README.md LICENSE THIRD-PARTY-NOTICES.md assets/icon.png "$root/usr/share/doc/jupiter-rs/"
  chmod 644 "$root/usr/share/applications/jupiter-rs.desktop" "$root/usr/share/icons/hicolor/256x256/apps/jupiter-rs.png" "$root/usr/share/doc/jupiter-rs/"*
}

if [ "$BUILD_DEB" -eq 1 ]; then
  if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "AVISO: dpkg-deb no está instalado; se omite el .deb" >&2
    BUILD_DEB=0
  fi
fi

if [ "$BUILD_DEB" -eq 1 ]; then
  DEBROOT="dist/deb-root"
  rm -rf "$DEBROOT"
  mkdir -p "$DEBROOT/DEBIAN"
  stage_installed_tree "$DEBROOT"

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

if [ "$BUILD_RPM" -eq 1 ]; then
  if ! command -v rpmbuild >/dev/null 2>&1; then
    echo "AVISO: rpmbuild no está instalado; se omite el .rpm" >&2
    BUILD_RPM=0
  fi
fi

if [ "$BUILD_RPM" -eq 1 ]; then
  # RPM no admite '-' en Version: se traduce a '~' (pre-release estándar de RPM).
  RPM_VERSION="${VERSION//-/~}"
  TOPDIR="$PWD/dist/rpmbuild"
  PAYLOAD="$TOPDIR/SOURCES/payload"
  SPEC="$TOPDIR/SPECS/jupiter-rs.spec"
  rm -rf "$TOPDIR"
  mkdir -p "$TOPDIR/BUILD" "$TOPDIR/RPMS" "$TOPDIR/SOURCES" "$TOPDIR/SPECS" "$TOPDIR/SRPMS"
  stage_installed_tree "$PAYLOAD"

  # __os_install_post vacío evita que rpmbuild reempaquete/stripee libcef.so o toque permisos.
  cat > "$SPEC" <<SPEC
%global debug_package %{nil}
%define __os_install_post %{nil}
%define _build_id_links none

Name: jupiter-rs
Version: $RPM_VERSION
Release: 1
Summary: Navegador de escritorio experimental con UI Rust y CEF/Chromium
License: JRAL-1.0
URL: https://github.com/gabrielmolletones19-star/jupiter-rs
BuildArch: x86_64

%description
Jupiter Rust es un navegador de escritorio con interfaz nativa en Rust (CEF Views)
y motor web CEF/Chromium. Beta experimental.

%install
mkdir -p "%{buildroot}"
cp -a "%{_topdir}/SOURCES/payload/." "%{buildroot}/"

%files
/usr/bin/jupiter-rs
/usr/lib/jupiter-rs
/usr/share/applications/jupiter-rs.desktop
/usr/share/icons/hicolor/256x256/apps/jupiter-rs.png
/usr/share/doc/jupiter-rs
SPEC

  echo "Empaquetando $RPM (xz; puede tardar por libcef.so)..."
  rpmbuild -bb --quiet \
    --define "_topdir $TOPDIR" \
    --define "_binary_payload w6.xzdio" \
    "$SPEC"
  BUILT_RPM=$(find "$TOPDIR/RPMS" -type f -name 'jupiter-rs-*.rpm' | head -1)
  if [ -z "$BUILT_RPM" ]; then
    echo "rpmbuild no generó ningún .rpm en $TOPDIR/RPMS" >&2
    exit 1
  fi
  cp -a "$BUILT_RPM" "$RPM"
  rm -rf "$TOPDIR"
  RPMSIZE=$(stat -c '%s' "$RPM")
  echo "Paquete RPM listo: $RPM ($RPMSIZE B)"
fi

(
  cd dist
  sha256sum "$NAME.tar.gz" > "$(basename "$SUMS")"
  if [ -f "$NAME.deb" ]; then
    sha256sum "$NAME.deb" >> "$(basename "$SUMS")"
  fi
  if [ -f "$NAME.rpm" ]; then
    sha256sum "$NAME.rpm" >> "$(basename "$SUMS")"
  fi
)
cat "$SUMS"
