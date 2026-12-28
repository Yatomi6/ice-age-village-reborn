#!/usr/bin/env bash
# Private X server only. Never capture the desktop.
set -euo pipefail
umask 077
virtual="$HOME/.local/share/reborn/visual/usr"
if [[ -x "$virtual/bin/Xvfb" ]]; then
  export PATH="$virtual/bin:$PATH" LD_LIBRARY_PATH="$virtual/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
cd "$(dirname "$0")/../.."
screen=${1:?usage: visual.sh screen [reference.png]}
case "$screen" in
  shop) key=p;; quests) key=g;; nursery) key=n;; collections) key=o;;
  achievements) key=k;; help) key=h;; guide) key=F1;; options) key=F7;;
  vip) key=v;; events) key=e;; status) key=b;; unlocks) key=l;;
  *) exit 2;;
esac
for cmd in Xvfb xvfb-run xauth xdotool magick; do command -v "$cmd" >/dev/null || exit 2; done
out=$(mktemp -d /tmp/reborn-ui.XXXXXXXX)
echo "$out"
git rev-parse HEAD > "$out/revision"
git status --short >> "$out/revision"
mkdir "$out/save"
cp "$HOME"/iav-save/IceAge* "$out/save/"
test -s "$out/save/IceAgeMap"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET REBORN_MODE REBORN_BENCH_FRAMES
export REBORN_EXTRACTED="$HOME/iav-extracted" REBORN_NO_AUDIO=1 LIBGL_ALWAYS_SOFTWARE=1
export REBORN_SAVE="$out/save/IceAgeMap" REBORN_LOG_FILE="$out/client.log"
trap 'rm -rf "$out/save"' EXIT
timeout 60 xvfb-run -a -s '-screen 0 1280x720x24 -nolisten tcp' bash -eu -c '
  export HOME="$1"
  target/debug/reborn-app "$2" >"$1/run.log" 2>&1 &
  pid=$!
  trap "kill $pid 2>/dev/null || true" EXIT
  win=$(xdotool search --sync --onlyvisible --name "Ice Age Village" | head -1)
  xdotool windowfocus "$win"
  sleep 5
  xdotool mousemove --window "$win" 640 405 click 1
  sleep 3
  grep -q "leave main menu" "$1/client.log"
  kill -0 "$pid"
  magick import -window "$win" "$1/start.png"
  xdotool key --delay 120 "$3"
  sleep 2
  kill -0 "$pid"
  magick import -window "$win" "$1/$4.png"
' _ "$out" "$HOME/iav-cache" "$key" "$screen"
actual="$out/$screen.png"
test "$(magick identify -format '%wx%h' "$actual")" = 1280x720
test "$(magick "$actual" -format '%k' info:)" -gt 1
if magick compare -metric AE "$out/start.png" "$actual" null: 2>"$out/change"; then
  echo "Écran inchangé" >&2
  exit 1
fi
if [[ -z ${2:-} ]]; then echo "Référence absente, contrôle incomplet" >&2; exit 2; fi
test "$(magick identify -format '%wx%h' "$2")" = 1280x720
magick compare -metric AE "$2" "$actual" "$out/diff.png" 2>"$out/pixels" || {
  cat "$out/pixels" >&2
  exit 1
}
echo "Pixels identiques pour cette image"
