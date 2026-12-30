# Relais · lot `ocean-zoom-initial-2` (écart V3, suite)

Worktree `agent/ocean-zoom-initial-2`, base `main` = `bd84b8b`. Sujet unique :
**V3 — aucun océan visible au zoom initial du tutoriel** (retour du propriétaire
du 30 décembre : « On voit toujours l'océan au début du tuto, juste après les
dialogues »).

## 1. Tirage instrumenté (journal temporaire, retiré depuis)

Un journal `eprintln` a été posé dans `Projection::draw`, sous la variable
d'environnement `REBORN_OZI2`, imprimant pour chaque élément dont le bord droit
dépasse `largeur − 120` : `elapsed`, `zoom`, `canvas`, `anchor`, `id`, `world`
et le rectangle écran. Session : `REBORN_OZI2=1 REBORN_P55_LANG=1` sur
`/var/tmp/reborn-p55.qVWSpREh`, P55 fermé par clics (`xdotool`), fenêtre mesurée
**475 × 522** → canevas **582 × 640**, ancre `(291 ; 320)`.

Ce que le tirage montre à `t = 1001 ms` (ouverture du zoom), `zoom = 1,001` :

| `id` | `world` | rectangle écran |
|---|---|---|
| 606 (`ld_water`, nappe) | (960, 24) | **797,6 ; 87,7 ; 1009,2 ; 252,3** |
| 606 (second exemplaire) | (1368, 1284) | 1206,1 ; 1349,2 ; 1009,2 ; 252,3 |
| 600 (`ld_water_b_l`) | (960, −96) | 1309,6 ; 78,0 ; 0 ; 0 |
| 1001 | (1416, −180) | — |
| 602 | — | — |

Conclusion du tirage : **l'élément d'eau est bien la nappe `ld_water`
(sprite 606, animation 0, modèle 5 × 5) de `start.data`**, exactement l'entrée
déjà identifiée par le lot `ocean-zoom-initial` (research/191). Sur la fenêtre
du propriétaire (1280 × 720, canevas **1137 × 640** dérivé du rapport d'aspect
par `FUN_00743f98`, ancre `(568,5 ; 320)` de `FUN_004878e8`), son bord gauche
tombe à **1074,5** : **62,5 px de nappe à l'écran** de `t = 0` jusqu'à
`zoom = 1,156`.

## 2. Cause : le zoom d'ouverture du passage, pas la projection

Le calcul de research/191 était juste (aucune pièce d'eau n'entre dans le
canevas **une fois le zoom à 2,2**) ; il ne portait que sur le zoom final. Le
passage P55 partait du zoom **1,0** (`003c9e58`), valeur qui appartient au
**banc de projection du fichier initial** (research/79) et non au zoom courant
de la scène. Or `00869948` copie dans `[0x10]` le **zoom courant** du village
au moment où P55 se ferme, et `007367f0` interpole de ce zoom courant vers
`[0xf]` = 2,2 (`a·t + c·(1 − t)`).

Ce zoom courant est mesuré dans l'original : **1,884 ± 0,012**
(research/166, pas de 45,0 px sur 24 mailles). Avec 1,884 comme point de
départ, le bord gauche de la nappe vaut `506·z + 568,5` = **1521,8** — hors du
canevas 1137 dès la première image, et il s'en éloigne (`1593,2` à `z = 2,2`).
La pièce de berge la plus proche (`ld_water_b_l`, (360, 84)) tombe de même
à 1225,7 : hors écran aussi.

## 3. Correction

`crates/reborn-app/src/loading/village.rs` :

- nouvelle constante `VILLAGE_ZOOM: f32 = 1.884`, avec sa provenance
  (`00869948` [0x10] = zoom courant, mesure de research/166 ; `003c9e58`
  = banc du fichier initial) ;
- `Passage::begin` part de `VILLAGE_ZOOM` au lieu de `1.0` ; la cible 2,2 de
  `007367f0` et toute la suite (attente 1000 ms, durée 1000 ms, `AFTER`) sont
  inchangées, ainsi que le cadrage final (2,2), donc les lots validés sur le
  village ne bougent pas ;
- journal `REBORN_OZI2` retiré.

## 4. Tests déterministes (module `tests` de `village.rs`)

- `the_ocean_sprite_rect_follows_the_initial_zoom_without_collapsing` : mis à
  jour sur les cinq instants du nouveau zoom `2,2 t + 1,884 (1 − t)`, avec les
  rectangles attendus `(1433,3 ; −117,1 ; 1899,1 ; 474,8)` →
  `(1593,2 ; −190,4 ; 2217,6 ; 554,4)`.
- `the_nearest_bank_piece_leaves_the_screen_during_the_zoom` : même échelle de
  zoom, la berge reste hors canevas à chaque instant.
- **nouveau** `no_ocean_piece_enters_the_screen_at_the_passage_opening_zoom` :
  sur la fenêtre du propriétaire (canevas 1137 × 640, ancre 568,5 / 320),
  aucune des deux pièces d'eau (nappe `ld_water` et berge `ld_water_b_l`)
  n'intersecte l'écran à aucun des cinq instants.
- **nouveau** `the_previous_opening_zoom_put_the_ocean_on_screen` : fige
  l'écart V3 (bord gauche 1074,5, soit 62,5 px visibles à zoom 1,0).

## 5. Vérifications

- `cargo test --locked -p reborn-app loading::village` : **70 passed**, 0 failed.
- `./dev check` : **exit 0** (garde-fous, liens, format, build, tests, Clippy,
  tests Python — 85 tests Python OK).
- Session graphique relancée avec le correctif sur
  `/var/tmp/reborn-p55.qVWSpREh` : P55 se ferme, le village s'affiche, **aucune
  eau à l'écran** (captures dans `.freepi/ozi2/shot7.png`, `shot8.png`, hors
  dépôt) ; le canevas local (582 × 640) ne permet pas de voir la bande de 62 px
  qui n'existait qu'à 1280 × 720.

## 6. Limites et points ouverts

- La fenêtre de test fait 475 × 522 (Hyprland refuse le redimensionnement
  demandé par `xdotool`/`hyprctl`) : la preuve visuelle de la disparition des
  62 px repose sur le calcul et sur les tests, pas sur une capture 1280 × 720.
- La valeur 1,884 vient d'une **mesure sur capture de l'original**
  (research/166), pas d'une constante de table : c'est la seule valeur
  chiffrée disponible pour le zoom courant du village. À confirmer par le
  propriétaire (entrée UNKNOWNS proposée ci-dessous).
- Le canevas suit le rapport d'aspect (`FUN_00743f98`), donc le cadrage dépend
  de la fenêtre du propriétaire ; rien n'a été forcé.
