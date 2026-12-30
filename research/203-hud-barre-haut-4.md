# 203 · HUD, barre supérieure : visibilité au niveau 1 et agencement

1. **Visibilité** : la condition `level >= 2` de `crates/reborn-app/src/loading/hud.rs`
   (`BAR_FIRST_LEVEL`) reposait sur `FUN_004b4e48` (research/183), réfuté par le
   lot `hud-barre-haut-3` : ces fonctions vident `UI+0x8e0` et annulent des
   travaux asynchrones, elles ne retirent aucune fiche de P0. La seule source de
   visibilité reste le mot 10 du blob de `19_000`, dont `BAR_ROWS` porte déjà la
   liste (dix fiches visibles du groupe 103) : la barre est donc peinte dès le
   niveau 1. Test renommé `the_top_bar_shows_from_level_one`, qui vérifie
   `bar_visible(1)`.
2. **Agencement, mesure non faite** : aucune capture du village avec la barre
   n'a pu être trouvée. `screenshots/` à la racine ne contient que quatre
   captures Waydroid du 30 décembre, dont deux montrent l'écran boutique `SHOP`
   (barre de portefeuille de P19 : 5 000 pièces, 20 glands, 0 cœur) et non la
   barre de P0 ; `~/Pictures/Screenshots/` ne contient aucune capture du jeu
   (280 fichiers, autres applications). Aucune position n'a donc été modifiée :
   `bar_position`, `bar_amount_center` et l'ancre du groupe (fiche 7) restent
   ceux du blob. La mesure des six éléments (plaque, étoile de niveau, deux
   montants, bouton +, VIP, avatar) en px du canevas reste à faire, avec la
   glissade `x·w/960 − x` de la racine 7 (U048).
3. **Rien d'autre n'a changé** : panneau 0xb au-dessus de P0, dialogue de Sid,
   marche et caméra intacts.
