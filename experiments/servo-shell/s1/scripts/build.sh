#!/usr/bin/env bash
# Compila el shell S1 en release con el entorno y los workarounds de S0.
# Reutiliza por defecto la caché de compilación de S0 (CARGO_TARGET_DIR).
# Variables:
#   BUILD_TIMEOUT_SECS (defecto 1800)
#   CARGO_BUILD_JOBS   (defecto 2, para limitar RAM en equipos de 8 GiB)
#   CARGO_TARGET_DIR   (defecto ../s0/target para no recompilar Servo)
#   MOZJS_FROM_SOURCE=1 fuerza compilar SpiderMonkey desde fuente (no recomendado aquí).
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
cd "${PROJECT_DIR}"

export PATH="${HOME}/.cargo/bin:${HOME}/.local/share/mamba/envs/rust-build/bin:${PATH}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR="${PROJECT_DIR}/../s0/target"
fi
mkdir -p "${CARGO_TARGET_DIR}"
CARGO_TARGET_DIR="$(cd -- "${CARGO_TARGET_DIR}" && pwd)"
export CARGO_TARGET_DIR
export CARGO_NET_RETRY="${CARGO_NET_RETRY:-3}"

# Asegurar fuentes descargadas/extraídas antes de localizar zlib.h de libz-sys
# (en un checkout limpio el registro de Cargo puede no tenerlas todavía).
if [ "${S1_SKIP_FETCH:-0}" != "1" ]; then
    cargo fetch --locked >>"${BUILD_LOG_FILE:-/dev/null}" 2>&1 || cargo fetch --locked
fi

# NO usar RUST_FONTCONFIG_DLOPEN=1: yeslogic-fontconfig-sys con la feature dlopen
# oculta los símbolos Fc* que servo-fonts importa directamente (rompe servo-fonts).
unset RUST_FONTCONFIG_DLOPEN

# Workaround para freetype-sys 0.23.0: su build.rs incluye "libz-sys/src/zlib"
# (ruta que no existe dentro del crate publicado), así que libpng no encuentra
# zlib.h sin libz-dev del sistema. Usamos las cabeceras del propio libz-sys.
LIBZ_HEADER="$(find "${HOME}/.cargo/registry/src" -path '*/libz-sys-*/src/zlib/zlib.h' -print -quit 2>/dev/null || true)"
if [ -n "${LIBZ_HEADER}" ]; then
    LIBZ_INCLUDE="$(dirname -- "${LIBZ_HEADER}")"
    export CPATH="${LIBZ_INCLUDE}${CPATH:+:${CPATH}}"
    export CFLAGS="${CFLAGS:+${CFLAGS} }-I${LIBZ_INCLUDE}"
    echo "zlib.h (libz-sys): ${LIBZ_INCLUDE}"
else
    echo "AVISO: no se encontró zlib.h de libz-sys; hará falta libz-dev del sistema" >&2
fi

# Workaround para fontconfig sin libfontconfig-dev: servo-fonts enlaza con
# -lfontconfig (no usa dlopen). Reutilizamos el sysroot local de S0 dentro de
# CARGO_TARGET_DIR con un fontconfig.pc mínimo y un symlink al runtime.
if ! pkg-config --exists fontconfig 2>/dev/null; then
    FONTCONFIG_RUNTIME="$(ldconfig -p 2>/dev/null | awk '/libfontconfig\.so\.1 /{print $NF; exit}')"
    if [ -z "${FONTCONFIG_RUNTIME}" ]; then
        for candidate in /usr/lib/x86_64-linux-gnu/libfontconfig.so.1 /lib/x86_64-linux-gnu/libfontconfig.so.1; do
            if [ -e "${candidate}" ]; then FONTCONFIG_RUNTIME="${candidate}"; break; fi
        done
    fi
    if [ -z "${FONTCONFIG_RUNTIME}" ]; then
        echo "ERROR: falta fontconfig.pc y no se encontró libfontconfig.so.1 en runtime" >&2
        exit 1
    fi
    SYSROOT="${CARGO_TARGET_DIR}/s0-sysroot"
    mkdir -p "${SYSROOT}/lib/pkgconfig"
    # Idempotente: yeslogic-fontconfig-sys registra rerun-if-changed sobre el
    # directorio ${SYSROOT}/lib; recrear el symlink en cada build cambiaría su
    # mtime y forzaría recompilar servo-fonts y todo su árbol.
    if [ ! -e "${SYSROOT}/lib/libfontconfig.so" ] ||
        [ "$(readlink -f "${SYSROOT}/lib/libfontconfig.so")" != "$(readlink -f "${FONTCONFIG_RUNTIME}")" ]; then
        ln -sfn "${FONTCONFIG_RUNTIME}" "${SYSROOT}/lib/libfontconfig.so"
    fi
    PC_FILE="${SYSROOT}/lib/pkgconfig/fontconfig.pc"
    if [ ! -f "${PC_FILE}" ] ||
        ! grep -qxF "Libs: -L${SYSROOT}/lib -lfontconfig" "${PC_FILE}"; then
        cat >"${PC_FILE}" <<EOF
prefix=/usr
exec_prefix=\${prefix}
libdir=/usr/lib/x86_64-linux-gnu
includedir=/usr/include
Name: Fontconfig
Description: Fontconfig shim local para laboratorio S1 (sin -dev, reutiliza S0)
Version: 2.15.0
Libs: -L${SYSROOT}/lib -lfontconfig
Cflags:
EOF
    fi
    export PKG_CONFIG_PATH="${SYSROOT}/lib/pkgconfig${PKG_CONFIG_PATH:+:${PKG_CONFIG_PATH}}"
    export LIBRARY_PATH="${SYSROOT}/lib${LIBRARY_PATH:+:${LIBRARY_PATH}}"
    echo "fontconfig shim: ${SYSROOT} -> ${FONTCONFIG_RUNTIME}"
fi

TIMEOUT_SECS="${BUILD_TIMEOUT_SECS:-1800}"
LOG_FILE="${BUILD_LOG_FILE:-${PROJECT_DIR}/build.log}"

echo "== build.sh (S1) =="
echo "proyecto: ${PROJECT_DIR}"
echo "target:   ${CARGO_TARGET_DIR}"
echo "rustc:    $(rustc --version)"
echo "jobs:     ${CARGO_BUILD_JOBS}"
echo "timeout:  ${TIMEOUT_SECS}s"
echo "log:      ${LOG_FILE}"

set +e
if command -v /usr/bin/time >/dev/null 2>&1; then
    /usr/bin/time -v timeout --kill-after=20s "${TIMEOUT_SECS}" \
        cargo build --release --locked >"${LOG_FILE}" 2>&1
else
    start="$(date +%s)"
    timeout --kill-after=20s "${TIMEOUT_SECS}" \
        cargo build --release --locked >"${LOG_FILE}" 2>&1
    echo "elapsed_seconds=$(( $(date +%s) - start ))" >>"${LOG_FILE}"
fi
rc=$?
set -e

echo "código de salida: ${rc}"
if [ "${rc}" -eq 124 ] || [ "${rc}" -eq 137 ]; then
    echo "AVISO: build cortado por timeout (${TIMEOUT_SECS}s). Últimas líneas:" >&2
elif [ "${rc}" -ne 0 ]; then
    echo "AVISO: build falló (rc=${rc}). Últimas líneas:" >&2
fi
tail -n 40 "${LOG_FILE}" >&2 || true
if [ "${rc}" -eq 0 ]; then
    BIN="${CARGO_TARGET_DIR}/release/servo-s1-shell"
    if [ -f "${BIN}" ]; then
        echo "binario: ${BIN} ($(stat -c '%s' "${BIN}") bytes)"
    fi
fi
exit "${rc}"
