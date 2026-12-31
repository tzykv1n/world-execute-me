#!/usr/bin/env bash
# External recording launcher for WORLD.EXECUTE(ME) v0.22.0.
# Starts screen capture BEFORE command typing begins so the real shell prompt,
# character-by-character typing, Enter anticipation, desktop takeover, full
# performance, and desktop restoration are all recorded at native display rate.
set -euo pipefail

OUT="${1:-$HOME/Videos/world-execute-me-takeover-$(date +%s).mp4}"
AUDIO="${2:-$HOME/Downloads/Mili_-_world.execute_me.mp3}"
FPS=24
CMD_TEXT='world.execute(me) --no-record'

mkdir -p "$(dirname "$OUT")"

cleanup() {
    if [[ -n "${REC_PID:-}" ]] && kill -0 "$REC_PID" 2>/dev/null; then
        kill -INT "$REC_PID" 2>/dev/null || true
        wait "$REC_PID" 2>/dev/null || true
    fi
}
trap cleanup EXIT INT TERM

if command -v wf-recorder >/dev/null 2>&1; then
    wf-recorder -a -f "$OUT" >/dev/null 2>&1 &
    REC_PID=$!
    echo "[record] wf-recorder started -> $OUT"
elif command -v grim >/dev/null 2>&1 && command -v ffmpeg >/dev/null 2>&1; then
    (
        FF_ARGS=(-y -loglevel error -f image2pipe -framerate "$FPS" -c:v ppm -i -)
        if [[ -f "$AUDIO" ]]; then
            FF_ARGS+=(-i "$AUDIO" -map 0:v:0 -map 1:a:0 -c:a aac -b:a 192k -shortest)
        fi
        FF_ARGS+=(-c:v libopenh264 -pix_fmt yuv420p -b:v 6000k -movflags +faststart "$OUT")
        ffmpeg "${FF_ARGS[@]}" <&0
    ) < <(
        while true; do
            grim -t ppm - 2>/dev/null || true
            sleep "0.041"
        done
    ) >/dev/null 2>&1 &
    REC_PID=$!
    echo "[record] grim+ffmpeg started -> $OUT (native resolution, ~${FPS}fps)"
else
    echo "error: need wf-recorder OR (grim + ffmpeg)" >&2
    exit 1
fi

sleep 0.6

if command -v wtype >/dev/null 2>&1; then
    for (( i=0; i<${#CMD_TEXT}; i++ )); do
        ch="${CMD_TEXT:$i:1}"
        wtype -- "$ch"
        sleep "0.0$((5 + RANDOM % 6))"
    done
    sleep 0.35
    wtype -k Return
    echo "[record] typed command via wtype; press Ctrl+C after restoration to finish."
    wait "$REC_PID"
elif command -v ydotool >/dev/null 2>&1; then
    ydotool type --key-delay 65 "$CMD_TEXT"
    sleep 0.35
    ydotool key 28:1 28:0
    echo "[record] typed command via ydotool; press Ctrl+C after restoration to finish."
    wait "$REC_PID"
else
    cat <<EOF
[record] Recording is LIVE now (capture started before command entry).
[record] No synthetic Wayland typer (wtype/ydotool) is installed on this host.
[record] For auto-typing & smoother capture: sudo dnf install -y wf-recorder wtype
[record] Switch to your clean terminal and type:
    $CMD_TEXT
[record] Wait for the full takeover, song, rescue Enter, and restoration.
[record] Press Ctrl+C here when finished to finalize: $OUT
EOF
    wait "$REC_PID"
fi
