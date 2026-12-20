#!/usr/bin/env bash
# Comprueba el entorno para compilar/ejecutar Servo 0.9.0 embebido (hito S0).
# No instala nada ni modifica el sistema; solo lee versiones y capacidades.
set -u

export PATH="${HOME}/.cargo/bin:${HOME}/.local/share/mamba/envs/rust-build/bin:${PATH}"

echo "== Fecha (UTC) =="
date -u +%FT%TZ
echo

echo "== SO / kernel =="
. /etc/os-release 2>/dev/null || true
echo "${PRETTY_NAME:-desconocido}"
uname -srmo
echo

echo "== Herramientas =="
for tool in rustc cargo gcc g++ clang clang++ cmake ninja make python3 pkg-config git curl strip ar Xvfb xdotool; do
    if path="$(command -v "$tool" 2>/dev/null)"; then
        printf '%-12s %s\n' "$tool" "$path"
    else
        printf '%-12s FALTA\n' "$tool"
    fi
done
echo
rustc --version 2>&1 || true
cargo --version 2>&1 || true
gcc --version 2>&1 | head -1 || true
g++ --version 2>&1 | head -1 || true
if command -v clang >/dev/null 2>&1; then clang --version | head -1; fi
if command -v cmake >/dev/null 2>&1; then cmake --version | head -1; fi
if command -v ninja >/dev/null 2>&1; then ninja --version | head -1; fi
if command -v make >/dev/null 2>&1; then make --version | head -1; fi
python3 --version 2>&1 || true
pkg-config --version 2>&1 || true
echo

echo "== Servo 0.9.0: requisitos y estado =="
echo "-- crates.io:"
timeout 20 cargo search servo --limit 3 2>&1 | head -5 || echo "sin red/cargo search falló"
echo "-- libclang (solo necesario si se compila SpiderMonkey desde fuente):"
if command -v ldconfig >/dev/null 2>&1; then
    ldconfig -p 2>/dev/null | grep -i 'libclang' || echo "no hay libclang.so en ldconfig"
fi
find /usr/lib /lib -maxdepth 4 -name 'libclang*.so*' 2>/dev/null | head -5 || true
echo "-- librerías de desarrollo (pkg-config):"
for pkg in fontconfig freetype2 glib-2.0 gtk+-3.0 gstreamer-1.0 libxml-2.0 x11 xcb egl gl wayland-client openssl sqlite3 zlib; do
    if pkg-config --exists "$pkg" 2>/dev/null; then
        printf '%-16s %s\n' "$pkg" "$(pkg-config --modversion "$pkg" 2>/dev/null)"
    else
        printf '%-16s FALTA (.pc)\n' "$pkg"
    fi
done
echo "-- bibliotecas runtime relevantes:"
if command -v ldconfig >/dev/null 2>&1; then
    for lib in libfontconfig.so.1 libfreetype.so.6 libGL.so.1 libEGL.so.1 libX11.so.6 libxcb.so.1 libgstreamer-1.0.so.0; do
        if ldconfig -p 2>/dev/null | grep -q "$lib"; then
            printf '%-26s OK\n' "$lib"
        else
            printf '%-26s FALTA\n' "$lib"
        fi
    done
fi
echo "-- cabeceras C/C++ clave:"
for hdr in /usr/include/X11/Xlib.h /usr/include/fontconfig/fontconfig.h /usr/include/GL/gl.h /usr/include/EGL/egl.h /usr/include/sqlite3.h; do
    if [ -e "$hdr" ]; then echo "OK   $hdr"; else echo "FALTA $hdr"; fi
done
echo

echo "== Espacio en disco =="
df -h / /tmp "${HOME}" 2>/dev/null | awk '!seen[$0]++'
echo

echo "== Memoria / CPU =="
free -h
echo "nproc: $(nproc 2>/dev/null || echo '?')"
lscpu 2>/dev/null | grep -E 'Model name|CPU\(s\):' | head -3 || true
echo

echo "== Red =="
for url in https://crates.io https://github.com https://github.com/servo/mozjs/releases; do
    code="$(timeout 10 curl -sS -o /dev/null -w '%{http_code}' -L "$url" 2>/dev/null || echo ERR)"
    printf '%-50s %s\n' "$url" "$code"
done
echo

echo "== Display / GPU =="
echo "DISPLAY=${DISPLAY:-<vacío>}"
if command -v glxinfo >/dev/null 2>&1 && [ -n "${DISPLAY:-}" ]; then
    glxinfo -B 2>&1 | grep -E 'OpenGL renderer|OpenGL version|direct rendering' | head -4 || true
else
    echo "glxinfo no disponible o sin DISPLAY"
fi
echo

echo "== Notas del laboratorio =="
cat <<'EOF'
- Servo 0.9.0 fija rust-version = 1.88.0; aquí hay rustc 1.100.1.
- mozjs_sys 153.8.0-0 intenta descargar un archivo precompilado de
  https://github.com/servo/mozjs/releases (libmozjs-x86_64-unknown-linux-gnu.tar.gz,
  ~19 MB) cuando las features intl+jit están activas; si falla, compila
  SpiderMonkey desde fuente y necesita clang/libclang, make y bastante disco/RAM.
- servo-fonts usa fontconfig vía pkg-config. Sin libfontconfig-dev se puede
  compilar con RUST_FONTCONFIG_DLOPEN=1 (carga libfontconfig.so.1 en runtime).
- freetype, sqlite y zlib se compilan "bundled" con las features por defecto.
EOF
