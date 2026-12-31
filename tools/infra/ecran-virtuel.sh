#!/usr/bin/env bash
# Écran X virtuel invisible (Xvnc) pour les tests et captures des agents :
# aucune fenêtre n'apparaît sur l'écran du propriétaire.
#
#   eval "$(bash tools/infra/ecran-virtuel.sh start)"   # exporte DISPLAY=:97
#   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run <cache> &
#   sleep 10
#   import -window root /tmp/shot.png                   # capture (DISPLAY exporté)
#   xdotool mousemove 640 360 click 1                   # clic si besoin
#   bash tools/infra/ecran-virtuel.sh stop
#
# Taille de l'écran : premier argument (défaut 1280x720).
set -euo pipefail

action="${1:-start}"
size="${2:-1280x720}"
n=97
display=":${n}"
sock="/tmp/.X11-unix/X${n}"

case "${action}" in
  start)
    if [ ! -S "${sock}" ]; then
      Xvnc "${display}" -geometry "${size}" -depth 24 -SecurityTypes None \
        -AlwaysShared -rfbport "$((5900 + n))" >/tmp/xvnc.log 2>&1 &
      for _ in $(seq 1 40); do [ -S "${sock}" ] && break; sleep 0.1; done
    fi
    echo "export DISPLAY=${display}"
    ;;
  stop)
    pkill -f "Xvnc ${display} " 2>/dev/null || true
    echo "écran virtuel ${display} arrêté"
    ;;
  *)
    echo "usage: $0 start|stop [1280x720]" >&2
    exit 2
    ;;
esac
