# Captures d'écran des agents — méthode qui marche (écran virtuel)

**Règle absolue : rien ne doit apparaître sur l'écran du propriétaire.** On
travaille dans un **écran X virtuel** (`Xvnc`), invisible.

## A. Écran virtuel (méthode normale)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # exporte DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png          # capture de l'écran virtuel
xdotool mousemove 640 360 click 1          # clic (coordonnées de l'écran virtuel)
bash tools/infra/ecran-virtuel.sh stop     # à la fin
```

`tools/infra/ecran-virtuel.sh` démarre `Xvnc :97 -geometry 1280x720 -depth 24`
(sans mot de passe, partagé) et exporte `DISPLAY`. Tout ce qui tourne dans ce
`DISPLAY` — le client, `import`, `xdotool` — reste **invisible**.

L'écran `:97` est **partagé entre agents** : un autre lot qui appelle
`ecran-virtuel.sh stop` tue la connexion du client en cours (`X connection to
:97 broken`, code de sortie 1). Relancer `ecran-virtuel.sh start` juste avant
chaque action et refaire la séquence si elle tombe.

Pour un panneau de surimpression comme le menu de debug :

```bash
REBORN_DEBUG_MENU=open REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 14
xdotool mousemove 285 368 click 1     # bouton « Sauter » du panneau
import -window root /tmp/menu-debug.png
```

Vérifié le 31 décembre 2026 : le client s'y lance, `import -window root` rend un
PNG 1280 × 720 du jeu.

## B. Hors écran, par un test (le plus fiable)

Quand la fenêtre ne peut pas être pilotée (scène longue, clic fragile), on rend
l'écran directement dans un test ignoré, en PNG — c'est ce qui a débloqué la
montée de niveau (`niveau-montee-ecran-2`).

```bash
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/shot.png \
  bash tools/agent.sh env cargo test --locked -p reborn-app <nom_du_test> -- --ignored --nocapture
```

Modèle : `level_up_capture` dans `crates/reborn-app/src/loading/level_up.rs`
(`macroquad::Window::from_config`, dessiner, `get_screen_data()`, écrire le PNG).

## C. À éviter : la fenêtre réelle sur Hyprland

`bash tools/infra/fenetre-jeu.sh` (flottant + 1280 × 720 + `grim`) existe encore
et fonctionne, mais **elle affiche la fenêtre sur l'écran du propriétaire** :
ne l'utiliser que si l'écran virtuel est impossible (et le signaler).

## Règles

- Les captures restent **hors dépôt** (`/tmp`, `.freepi/…`, `~/Pictures`) : rien
  de propriétaire ne rentre dans Git.
- Une capture de **l'original** fournie par le propriétaire est une **mesure** :
  cite le chemin dans la note et donne les boîtes en px (± n px).
- Un lot finit par une comparaison chiffrée : `élément → référence → chez nous →
  écart px`.
