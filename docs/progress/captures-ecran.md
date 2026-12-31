# Captures d'écran des agents — méthode qui marche

Beaucoup de lots se sont arrêtés sur « impossible de capturer : Hyprland réduit la
fenêtre du jeu à 235 px ». Voici la méthode validée (31 décembre 2026, sans root,
sans rien installer) et le repli hors écran.

## A. Fenêtre réelle sur Hyprland (tuilage)

Hyprland tuile la fenêtre du jeu (`miniquad-application`, 475 × 259). Il faut la
passer **en flottant** puis la **redimensionner** — `hyprctl` accepte la syntaxe
Lua depuis Hyprland 0.57 :

```bash
# 1. lancer le jeu en arrière-plan (chemin de cache du propriétaire ou REBORN_TEST_CACHE)
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 8

# 2. fenêtre flottante à 1280x720, et géométrie en sortie ("x,y WxH")
GEOM=$(bash tools/infra/fenetre-jeu.sh 1280x720)   # ex. 1159,62 1280x720

# 3. capture exacte de cette fenêtre
grim -g "$GEOM" /tmp/shot.png
```

`tools/infra/fenetre-jeu.sh` fait le repérage (`hyprctl clients -j`), le
`hl.dsp.window.float`, le `hl.dsp.window.resize` et imprime la géométrie.

`magick import -window root` photographie tout l'écran : à éviter si les autres
fenêtres gênent, mais utile quand on veut tout voir (c'est alors `-crop` qui
isole la fenêtre).

## B. Hors écran, par un test (le plus fiable)

Quand la fenêtre ne peut pas être pilotée (pas d'affichage, pas de clic, scène
trop longue à atteindre), on rend l'écran directement dans un test ignoré, en
PNG — c'est ce qui a débloqué la montée de niveau (lot `niveau-montee-ecran-2`).

Le motif existe déjà : `REBORN_TEST_CACHE=<cache>` et
`REBORN_TEST_CAPTURE=/tmp/shot.png`, puis

```bash
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/shot.png \
  bash tools/agent.sh env cargo test --locked -p reborn-app <nom_du_test> -- --ignored --nocapture
```

Le test construit la scène (ou le panneau) et écrit le tampon graphique dans le
fichier indiqué. Voir `level_up_capture` dans
`crates/reborn-app/src/loading/level_up.rs` (test ignoré) comme modèle : appeler
`macroquad::Window::from_config`, dessiner l'écran voulu, `get_screen_data()`
puis écrire le PNG.

## C. Règles

- Les captures restent **hors dépôt** (`/tmp`, `~/Pictures`, `.freepi/…`) : rien
  de propriétaire ne rentre dans Git.
- Une capture de **l'original** fournie par le propriétaire est une **mesure** :
  cite le chemin dans la note et donne les boîtes en px (± n px).
- Un lot doit **toujours** finir par une comparaison chiffrée : `élément →
  référence → chez nous → écart px`.
