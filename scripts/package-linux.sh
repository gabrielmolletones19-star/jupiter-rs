#!/usr/bin/env bash
# Empaqueta Jupiter Rust para Linux x64 en un tar.gz portable con el runtime de CEF.
# Uso: scripts/package-linux.sh [--skip-build]
# Salida: dist/JupiterRust-<version>-linux-x64.tar.gz y dist/SHA256SUMS-linux.txt
set -euo pipefail
cd "$(dirname "$0")/.."

SKIP_BUILD=0
for arg in "$@"; do
  case "$arg" in
    --skip-build) SKIP_BUILD=1 ;;
    -h|--help) echo "Uso: scripts/package-linux.sh [--skip-build]"; exit 0 ;;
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
SUMS="dist/SHA256SUMS-linux.txt"
mkdir -p dist
rm -rf "$STAGE" "$TARBALL" "$SUMS"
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
(
  cd dist
  sha256sum "$NAME.tar.gz" > "$(basename "$SUMS")"
)
SIZE=$(stat -c '%s' "$TARBALL")
DIRSIZE=$(du -sh "$STAGE" | cut -f1)
echo "Portable Linux listo: $TARBALL ($SIZE B; $DIRSIZE descomprimido)"
cat "$SUMS"
