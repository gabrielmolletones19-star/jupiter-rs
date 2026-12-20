#!/usr/bin/env bash
# Build release "limpio" de S0 en un CARGO_TARGET_DIR propio, sin los
# workarounds de s0/scripts/build.sh (sin shim fontconfig, sin CPATH/CFLAGS de
# libz-sys, sin RUST_FONTCONFIG_DLOPEN).
#
# Uso típico:
#   cd experiments/servo-shell/clean-build
#   ./scripts/build-clean.sh
#
# Variables:
#   CLEAN_TARGET_DIR        (defecto: <clean-build>/target; se canonicaliza)
#   CLEAN_TIMEOUT_SECS      (defecto: 1800)
#   CLEAN_JOBS              (defecto: 2)
#   CLEAN_LOG_FILE          (defecto: <clean-build>/results/build-clean.log)
#   CLEAN_MOZJS_FROM_SOURCE (1 = exporta MOZJS_FROM_SOURCE=1)
#   CLEAN_PKG_CONFIG        (p. ej. /usr/bin/pkg-config; si se omite, usa el
#                            pkg-config que aparezca en PATH)
#   CLEAN_CC                (defecto: clang; p. ej. clang-19)
#   CLEAN_CXX               (defecto: clang++; p. ej. clang++-19)
#   CLEAN_LIBCLANG_PATH     (defecto: /usr/lib/llvm-18/lib; p. ej. /usr/lib/llvm-19/lib)
#   CLEAN_PROJECT_DIR       (defecto: ../s0)
#
# Nota: el script arranca cargo con `env -i` (solo HOME, PATH, LANG, CC, CXX,
# LIBCLANG_PATH, CARGO_BUILD_JOBS, CARGO_TARGET_DIR, CARGO_NET_RETRY y, si se
# piden, MOZJS_FROM_SOURCE/PKG_CONFIG). No hereda CPATH, CFLAGS, CXXFLAGS,
# LDFLAGS, LIBRARY_PATH, PKG_CONFIG_PATH/LIBDIR ni shims de s0/s1.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
CLEAN_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"

PROJECT_DIR="${CLEAN_PROJECT_DIR:-${CLEAN_DIR}/../s0}"
PROJECT_DIR="$(cd -- "${PROJECT_DIR}" && pwd)"

if [ -z "${CLEAN_TARGET_DIR:-}" ]; then
    CLEAN_TARGET_DIR="${CLEAN_DIR}/target"
fi
mkdir -p "${CLEAN_TARGET_DIR}"
CLEAN_TARGET_DIR="$(cd -- "${CLEAN_TARGET_DIR}" && pwd)"

TIMEOUT_SECS="${CLEAN_TIMEOUT_SECS:-1800}"
JOBS="${CLEAN_JOBS:-2}"
CC_BIN="${CLEAN_CC:-clang}"
CXX_BIN="${CLEAN_CXX:-clang++}"
LIBCLANG_DIR="${CLEAN_LIBCLANG_PATH:-/usr/lib/llvm-18/lib}"
LOG_FILE="${CLEAN_LOG_FILE:-${CLEAN_DIR}/results/build-clean.log}"
mkdir -p "$(dirname -- "${LOG_FILE}")"

PATH_CLEAN="${HOME}/.cargo/bin:${HOME}/.local/share/mamba/envs/rust-build/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"

ENV_ARGS=(
    "HOME=${HOME}"
    "PATH=${PATH_CLEAN}"
    "LANG=C.UTF-8"
    "CC=${CC_BIN}"
    "CXX=${CXX_BIN}"
    "LIBCLANG_PATH=${LIBCLANG_DIR}"
    "CARGO_BUILD_JOBS=${JOBS}"
    "CARGO_TARGET_DIR=${CLEAN_TARGET_DIR}"
    "CARGO_NET_RETRY=3"
)
if [ "${CLEAN_MOZJS_FROM_SOURCE:-0}" = "1" ]; then
    ENV_ARGS+=("MOZJS_FROM_SOURCE=1")
fi
if [ -n "${CLEAN_PKG_CONFIG:-}" ]; then
    ENV_ARGS+=("PKG_CONFIG=${CLEAN_PKG_CONFIG}")
fi

echo "== build-clean.sh =="
echo "proyecto: ${PROJECT_DIR}"
echo "target:   ${CLEAN_TARGET_DIR}"
echo "log:      ${LOG_FILE}"
echo "timeout:  ${TIMEOUT_SECS}s"
echo "jobs:     ${JOBS}"
echo "mozjs_from_source: ${CLEAN_MOZJS_FROM_SOURCE:-0}"
echo "PKG_CONFIG: ${CLEAN_PKG_CONFIG:-(PATH)}"
echo "CC: ${CC_BIN} · CXX: ${CXX_BIN} · LIBCLANG_PATH: ${LIBCLANG_DIR}"
env -i "${ENV_ARGS[@]}" bash -c 'rustc --version; cargo --version; "$1" --version | head -1; "$2" --version | head -1; cmake --version | head -1; command -v pkg-config' _ "${CC_BIN}" "${CXX_BIN}"

set +e
(
    cd "${PROJECT_DIR}"
    env -i "${ENV_ARGS[@]}" /usr/bin/time -v \
        timeout --kill-after=20s "${TIMEOUT_SECS}" \
        cargo build --release --locked
) >"${LOG_FILE}" 2>&1
rc=$?
set -e

echo "código de salida: ${rc}"
if [ "${rc}" -eq 124 ] || [ "${rc}" -eq 137 ]; then
    echo "AVISO: build cortado por timeout (${TIMEOUT_SECS}s)." >&2
fi
tail -n 30 "${LOG_FILE}" >&2 || true

if [ "${rc}" -eq 0 ]; then
    BIN="${CLEAN_TARGET_DIR}/release/servo-s0-shell"
    if [ -f "${BIN}" ]; then
        echo "binario: ${BIN}"
        echo "bytes:   $(stat -c '%s' "${BIN}")"
        echo "sha256:  $(sha256sum "${BIN}" | awk '{print $1}')"
    fi
fi
exit "${rc}"
