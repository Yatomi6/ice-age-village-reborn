# Relais — `levelup-etoiles-6`

[Mesure et sources](../../research/214-levelup-etoiles-6.md).

Le lot -5 avait établi la mesure sans la peindre. Ce lot **peint la mesure** :
la géométrie du modèle (81,56 % × 92,34 % centré, fond `30_001` étiré) est
remplacée par les boîtes relevées sur la capture du 30 décembre.

## Changements

`crates/reborn-app/src/loading/level_up.rs` seulement :

- constantes `MEASURED_TITLE_WORD`, `MEASURED_TITLE_DIGIT`, `MEASURED_CARD_COUNT`,
  `MEASURED_STARS` (en plus des `MEASURED_*` du lot -5) ;
- `measured_px` (fractions → pixels écran), `measured_box` (fiche → boîte
  mesurée, `None` si la capture ne la donne pas), `fit_frame` (frame du sprite
  posée dans la boîte) ;
- `paint_measured_backdrop` : intérieur **bleu `(41,172,255)`** (`FUN_0073de04`)
  sur 1424 × 605, puis les **5** cartes blanches de 178 × 166 au pas de 202 px,
  peint après le panneau et avant tout le reste ;
- `draw` : `Piece::Image` et `Piece::Digit` passent par la mesure quand elle
  existe (panneau ancré en bas, titre, chiffres, bouton, planche) et retombent
  sur `anchor` / `stretch` sinon (décor `14`, bandeau `23`) ;
- `hit` : la zone cliquable suit la boîte mesurée du bouton `CONTINUE` ;
- nouveau test `level_up_peint_le_fond_mesure`.

Intact : panneau `0xb` par-dessus P0, barre du HUD, réplique de Sid, marche,
caméra, achat du bébé (aucun de ces modules n'est touché).

`cargo test --locked -p reborn-app level_up` : 27 passés, 0 échec.

## Étoiles bleues animées : pas encore peintes

Émetteur établi (`FUN_0073de04`, appelé par `FUN_00721d20`) : quatre branches,
couleur `(41,172,255)`, centre `(int[param_1+0x264], int[param_1+0x268])`,
décalage `f = (DAT_019ac320 × f32[UI+0x11e50]) × 2`. Il manque la **valeur de
`f`** (aucun écrivain propre à la mise à niveau), la **taille des quads** et la
fiche porteuse : rien n'est dessiné, les deux boîtes mesurées sont enregistrées
dans `MEASURED_STARS`.

## UNKNOWNS à ajouter

- **U-nouveau** — étoiles bleues à quatre branches du panneau `0xb` : émetteur
  `FUN_0073de04` établi (couleur `0x29ACFF`, 6 quads `FUN_008565dc`), mais
  `f = (DAT_019ac320 × f32[UI+0x11e50]) × 2` non chiffré, taille des quads
  inconnue, fiche porteuse non rattachée (seuil `0x23` de `FUN_00721d20`).
  Boîtes mesurées : `80 × 108` à `(255,400)..(335,508)` et `58 × 94` à
  `(621,723)..(679,817)`.
- **U-nouveau** — boîte mesurée d'une fiche : la capture ne donne que le panneau,
  le titre, les chiffres, le bouton et les cartes ; décor `14` et bandeau `23`
  restent au modèle, écart non mesuré.
- **U-nouveau** — niveau à deux chiffres : la mesure ne porte qu'un chiffre
  (`x 1248..1349`) ; les places 0 et 2 se posent sur la même boîte tant qu'une
  seconde position n'est pas relevée.
