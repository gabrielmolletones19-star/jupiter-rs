#!/usr/bin/env bash
# Genera los clips de medios deterministas de S4 con GStreamer (sin red).
# Uso: ./scripts/make_fixtures.sh [directorio_salida]
set -euo pipefail
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
OUT_DIR="${1:-${SCRIPT_DIR}/../fixtures}"
mkdir -p "${OUT_DIR}"
command -v gst-launch-1.0 >/dev/null || { echo "falta gst-launch-1.0" >&2; exit 1; }

GST="gst-launch-1.0 -q -e"
VIDEO="videotestsrc num-buffers=60 pattern=smpte ! videoconvert ! video/x-raw,format=I420,width=320,height=240,framerate=(fraction)15/1"
AUDIO="audiotestsrc num-buffers=188 wave=sine freq=440 ! audio/x-raw,rate=48000,channels=2"

# VP9 + Opus en WebM (4 s, 320x240@15)
${GST} ${VIDEO} ! vp9enc deadline=1 cpu-used=8 ! webmmux name=mux \
    ! filesink location="${OUT_DIR}/vp9-opus.webm" \
    ${AUDIO} ! opusenc ! mux.

# VP8 + Vorbis en WebM (4 s, 320x240@15)
${GST} ${VIDEO} ! vp8enc deadline=1 cpu-used=8 ! webmmux name=mux \
    ! filesink location="${OUT_DIR}/vp8-vorbis.webm" \
    ${AUDIO} ! audioconvert ! vorbisenc ! mux.

# H.264 Constrained Baseline + AAC en MP4 (4 s, 320x240@15)
${GST} ${VIDEO} ! x264enc tune=zerolatency speed-preset=ultrafast bitrate=200 \
    ! h264parse ! mp4mux name=mux \
    ! filesink location="${OUT_DIR}/h264-aac.mp4" \
    ${AUDIO} ! audioconvert ! avenc_aac ! aacparse ! mux.

sha256sum "${OUT_DIR}"/vp9-opus.webm "${OUT_DIR}"/vp8-vorbis.webm "${OUT_DIR}"/h264-aac.mp4 \
    > "${OUT_DIR}/SHA256SUMS"
ls -lh "${OUT_DIR}"/vp9-opus.webm "${OUT_DIR}"/vp8-vorbis.webm "${OUT_DIR}"/h264-aac.mp4
