#!/usr/bin/env bash
# Build release S2a con el protocolo "build limpio normal" validado en clean-build:
# clang 18, env -i, sin shims de fontconfig ni CPATH de libz-sys, solo
# PKG_CONFIG=/usr/bin/pkg-config, CARGO_TARGET_DIR propio canonicalizado y
# CARGO_BUILD_JOBS=2. La caché es propia de s2/ (no se reutiliza s0/s1).
#
# Variables:
#   S2_TARGET_DIR       (defecto: <s2>/target; se canonicaliza)
#   S2_BUILD_TIMEOUT_SECS (defecto: 2700)
#   S2_BUILD_JOBS       (defecto: 2)
#   S2_BUILD_LOG        (defecto: <s2>/results/build.log)
#   S2_CC / S2_CXX      (defecto: clang / clang++)
#   S2_LIBCLANG_PATH    (defecto: /usr/lib/llvm-18/lib)
#   S2_PKG_CONFIG       (defecto: /usr/bin/pkg-config)
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"

if [ -z "${S2_TARGET_DIR:-}" ]; then
    S2_TARGET_DIR="${PROJECT_DIR}/target"
fi
mkdir -p "${S2_TARGET_DIR}"
S2_TARGET_DIR="$(cd -- "${S2_TARGET_DIR}" && pwd)"

TIMEOUT_SECS="${S2_BUILD_TIMEOUT_SECS:-2700}"
JOBS="${S2_BUILD_JOBS:-2}"
CC_BIN="${S2_CC:-clang}"
CXX_BIN="${S2_CXX:-clang++}"
LIBCLANG_DIR="${S2_LIBCLANG_PATH:-/usr/lib/llvm-18/lib}"
PKG_CONFIG_BIN="${S2_PKG_CONFIG:-/usr/bin/pkg-config}"
LOG_FILE="${S2_BUILD_LOG:-${PROJECT_DIR}/results/build.log}"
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
    "CARGO_TARGET_DIR=${S2_TARGET_DIR}"
    "CARGO_NET_RETRY=3"
    "PKG_CONFIG=${PKG_CONFIG_BIN}"
)

echo "== build.sh (S2a, build limpio normal) =="
echo "proyecto: ${PROJECT_DIR}"
echo "target:   ${S2_TARGET_DIR}"
echo "log:      ${LOG_FILE}"
echo "timeout:  ${TIMEOUT_SECS}s"
echo "jobs:     ${JOBS}"
echo "CC: ${CC_BIN} · CXX: ${CXX_BIN} · LIBCLANG_PATH: ${LIBCLANG_DIR} · PKG_CONFIG: ${PKG_CONFIG_BIN}"
env -i "${ENV_ARGS[@]}" bash -c 'rustc --version; cargo --version; "$1" --version | head -1; "$2" --version | head -1; command -v pkg-config' _ "${CC_BIN}" "${CXX_BIN}"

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
elif [ "${rc}" -ne 0 ]; then
    echo "AVISO: build falló (rc=${rc})." >&2
fi
tail -n 40 "${LOG_FILE}" >&2 || true

if [ "${rc}" -eq 0 ]; then
    BIN="${S2_TARGET_DIR}/release/servo-s2-shell"
    if [ -f "${BIN}" ]; then
        echo "binario: ${BIN}"
        echo "bytes:   $(stat -c '%s' "${BIN}")"
        echo "sha256:  $(sha256sum "${BIN}" | awk '{print $1}')"
    fi
fi
exit "${rc}"
