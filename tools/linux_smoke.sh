#!/usr/bin/env bash
# Opens the real window with the example lesson, checks it stays and draws, then closes it.
# Usage: xvfb-run -a -s "-screen 0 1280x1024x24" bash tools/linux_smoke.sh path/to/fio [screenshot.png]
# Needs openbox, xdotool, wmctrl and ImageMagick.
set -euo pipefail

binary=$(realpath "$1")
shot=${2:-smoke.png}
log=$(mktemp)
fail() { echo "smoke test failed: $1" >&2; exit 1; }

openbox >/dev/null 2>&1 &
wm=$!
sleep 1
FIO_DEMO=1 "$binary" >"$log" 2>&1 &
app=$!
trap 'kill "$app" "$wm" 2>/dev/null || true; echo "--- app output"; cat "$log"' EXIT

window=
for _ in $(seq 60); do
  kill -0 "$app" 2>/dev/null || fail "the app ended before showing a window"
  window=$(xdotool search --onlyvisible --name '^Fio$' 2>/dev/null | head -n 1) && [ -n "$window" ] && break
  sleep 0.5
done
[ -n "$window" ] || fail "no visible window titled Fio"

sleep 10
kill -0 "$app" 2>/dev/null || fail "the app did not stay open"
# A window that never drew is one flat colour.
import -window "$window" "$shot"
spread=$(identify -format '%[fx:standard_deviation]' "$shot")
awk -v s="$spread" 'BEGIN { exit !(s > 0.01) }' || fail "the window is blank (spread $spread)"

# Ask the window manager to close it, as the user's close button does.
wmctrl -i -c "$window"
for _ in $(seq 30); do
  kill -0 "$app" 2>/dev/null || break
  sleep 0.5
done
kill -0 "$app" 2>/dev/null && fail "the app did not quit after its window closed"
wait "$app" || fail "the app quit with an error"
echo "ok: window Fio stayed open, drew (spread $spread) and closed"
