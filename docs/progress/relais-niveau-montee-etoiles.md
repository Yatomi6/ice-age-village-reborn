# Relais — lot `niveau-montee-etoiles` (2e passe, 30 décembre 2026)

## Correction du lot précédent

- L'émetteur du bleu « trouvé » (`FUN_0073de04`) est en réalité le **halo d'un
  widget** : la cible de `FUN_00721d20` est un widget (`*obj = PTR_FUN_01935ae8`,
  constructeur ligne 510990), avec **deux** pavés de quads (`+0x110` halo, `+0x128`
  corps) et une teinte RGB en `+0x250/+0x254/+0x258`.
- `FUN_0073de04` trace **huit** quads (4 diagonales + 4 cardinales) de côté égal au
  décalage `f = 2 × DAT_019ac320 × f32[UI+0x11e50]`, `UI+0x11e50 = 1,0`.
- `FUN_00721d20` : `0x23` = écart de **position en pixels** (< 35 px) et méthode
  virtuelle `+200 == 2`, ou bien widget `== *(UI+0x710)` avec bit 0 de
  `FUN_004954a4(UI, 7)`. **Ce n'est donc pas** le fond du panneau `0xb` : le bleu
  mesuré n'est qu'une coïncidence de teinte.
- Fausse piste écartée explicitement : `+0x248/+0x24c` (ligne 575435, balise `\1`)
  et `FUN_0078e550(0x3e24dd2f, …)` (ligne 292831) sont des couleurs de **texte
  riche**, pas le bleu du panneau.

## Ce qui reste ouvert (UNKNOWNS à ajouter)

1. **Émetteur du fond bleu du panneau `0xb`** : inconnu (ce n'est pas
   `FUN_0073de04`). À chercher dans le constructeur du panneau : widget crée avec
   teinte `+0x258` bleue et pavé `+0x128` de `1424 × 605`.
2. **Valeur de `DAT_019ac320`** à l'ouverture de `0xb` (8 écrivains ; 283149 :
   `(iVar6/iVar5) × DAT_019ac340`).
3. **Fichier de la texture `UI+0xb60`** (ligne 227938 : `*(UI+0xb60) = param_2`) —
   le quad du halo tire sa texture de ce global.

## Code

- `crates/reborn-app/src/loading/level_up.rs` : commentaires corrigés (halo de
  widget, pas fond du panneau) + test déterministe
  `level_up_measured_stars_sit_inside_the_blue_interior` (les deux boîtes
  d'étincelles mesurées tombent dans l'intérieur bleu mesuré). **Aucune géométrie
  du panneau, du fond, des cartes, du titre ou du bouton n'a été touchée**, aucun
  dessin d'étoile ajouté faute de source.

## 3e passe : les étoiles bleues sont peintes

- Le pixel `(272, 455)` de la capture — **centre de l'étincelle mesurée** — vaut
  `(41, 172, 254)` (`research/208`) : les étincelles sont **bleues** et leur teinte
  est exactement celle que pose `FUN_0073de04`.
- `level_up.rs` : les fiches 62 à 72 de `19_011` (les onze étincelles) sont
  désormais teintées `SPARKLE_TINT` (`0x3e23d70a`, `0x3f2d9168`, `0x3f800000`) via
  `draw_sprite_tinted`, au lieu du blanc. Nouveau test
  `level_up_sparkles_are_painted_blue`. Géométrie du panneau, fond, cartes, titre
  et bouton **inchangés**.
- Toujours ouverts : `f` / `DAT_019ac320`, forme exacte des huit quads, texture
  `UI+0xb60`, émetteur du fond bleu.

## 4e passe : les étoiles bleues du fond sont dessinées

- La capture du 30 décembre (`~/Pictures/Screenshots/screenshot-2026-12-30_22-47-44-waydroid.png`)
  montre le fond **couvert d'étoiles bleues à cinq branches** autour du panneau.
- `36_004` anims **9, 10, 11** (19 frames, `83 × 77` → `47 × 46`) : ce sont elles.
  **14 étoiles** mesurées sur la capture → `MEASURED_RISING`.
- `level_up.rs` : le fond dessine les 14 étoiles avant le panneau (frame animée,
  échelle et centre pris dans la boîte mesurée). Test
  `level_up_blue_stars_stay_inside_the_screen`.
- **Annulé** : la teinte bleue des étincelles 62..72 (le propriétaire a dit non).
- Ouvert : nombre total et **vitesse de montée** de l'original, répartition.
