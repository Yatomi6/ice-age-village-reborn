#!/usr/bin/env bash
# Rendre la fenêtre du jeu utilisable sur Hyprland (tuilage) : flottant + taille
# exacte, puis imprime sa géométrie (x,y) et sa taille.
#
#   ./dev run <cache> &   puis   bash tools/infra/fenetre-jeu.sh [1280x720]
#   grim -g "x,y WxH" /tmp/shot.png
#
# Sans root : utilise hyprctl (n'installe rien, ne modifie aucune config).
set -euo pipefail

size="${1:-1280x720}"
w="${size%x*}"
h="${size#*x}"

addr=$(hyprctl clients -j | python3 -c '
import json, sys
for c in json.load(sys.stdin):
    if "Reborn" in c.get("title", "") or c.get("class") == "miniquad-application":
        print(c["address"]); break
')
if [ -z "${addr}" ]; then
    echo "fenetre du jeu introuvable : lancer ./dev run d'abord" >&2
    exit 2
fi

hyprctl dispatch "hl.dsp.window.float({ window = \"address:${addr}\" })" >/dev/null
sleep 0.5
hyprctl dispatch "hl.dsp.window.resize({ window = \"address:${addr}\", x = ${w}, y = ${h} })" >/dev/null
sleep 0.7

hyprctl clients -j | python3 -c '
import json, sys
for c in json.load(sys.stdin):
    if "Reborn" in c.get("title", "") or c.get("class") == "miniquad-application":
        x, y = c["at"]; w, h = c["size"]
        print(f"{x},{y} {w}x{h}")
        break
'
