# Relais · lot `ocean-zoom-initial` (écart V3)

Worktree `agent/ocean-zoom-initial`, base `main` = `07de9d0`. Un seul écart
traité : **V3 — aucun océan visible au zoom initial du tutoriel**.

## Ce qui a été fait

1. **Le calcul d'alignement est fait et testé** ([191](../../research/191-ocean-zoom-initial.md)).
   `ld_water` (entrée `start.data` en (16, −24), modèle 5 × 5 de `21_001`,
   sprite 606, animation 0) : `0073c23c` projette son coin (21, −19) →
   **(960, 24)**, case de grille **`[21, −19]`** ; l'image 0 de `58_006`
   animation 0 porte les bornes (−510, −109, 1008, 252), facteur 2,0 de
   `006e21f8` et échelle 0,5 de `004c78b8`.
2. **Rectangle écran aux cinq instants** (canevas 960 × 640, ancre 480/320,
   centre −56,147, zoom `2,2 t + (1 − t)` de `007367f0`) :
   `(986, 88, 1008, 252)` · `(1137,8 ; 18,4 ; 1310,4 ; 327,6)` ·
   `(1289,6 ; −51,2 ; 1612,8 ; 403,2)` · `(1441,4 ; −120,8 ; 1915,2 ; 478,8)` ·
   `(1593,2 ; −190,4 ; 2217,6 ; 554,4)`.
3. **Cause : la projection, pas le filtre ni l'ordre.** Le bord gauche du
   sprite (986) dépasse la largeur du canevas dès t = 0 et s'en éloigne : la
   nappe animée n'entre jamais dans l'écran. La pièce `ld_water*` la plus
   proche, `ld_water_b_l` (6, −9), est posée en (360, 84) : 131 px visibles au
   bord droit au zoom 1 seulement, hors canevas entre 1,3 et 1,6. Les 76
   pièces d'eau sont bien dans `Projection::objects` (priorité 1 pour les
   trois nappes par `0073b304`/`00713ee8`, 2 pour les berges), dessinées après
   les tuiles et les parcelles, et l'échelle est cohérente (pas de tuile
   336 px pour un module 17_000 de 680 px à 0,5).
4. **Rien n'a été retiré, masqué ni redimensionné** : aucune valeur de la
   chaîne n'est démentie par la source. Le code ne gagne qu'une factorisation
   `element_rect` (0073beac–0073c094, réutilisée par `marker_rect`) et deux
   tests déterministes ci-dessous.

## Zones touchées dans les fichiers partagés

- `crates/reborn-app/src/loading/village.rs` : uniquement `marker_rect` /
  `element_rect` (~l. 312-330) et la fin du module `tests` (~l. 2858-2939).
  Aucune ligne de la marche, de la caméra, de l'achat du bébé, du panneau ni
  du rendu n'a été modifiée.
- Aucun autre fichier du dépôt modifié ; ni `UNKNOWNS.md` ni `board.md`
  (à l'intégrateur).

## Tests

```
cargo test --locked -p reborn-app loading::village      # 68 passed
./dev check                                             # une seule fois, en fin de lot
```

- `the_ocean_sprite_rect_follows_the_initial_zoom_without_collapsing` —
  valeurs exactes des cinq instants, rectangle jamais vide.
- `the_nearest_bank_piece_leaves_the_screen_during_the_zoom` — la pièce la
  plus proche quitte le canevas entre 1,3 et 1,6.

## Entrées `UNKNOWNS` à ajouter (par l'intégrateur)

1. **Cadrage du zoom P55 dans l'original.** Les sources donnent le zoom
   (1 → 2,2 en 1000 ms, `00869888`/`00869948`/`008699fc`/`007367f0`) et le
   centre (−56, 147) à l'ouverture (`004c51dc`, `01658680`), mais aucune ne
   montre un second mouvement de caméra pendant ce zoom. Avec ces seules
   valeurs, la nappe `ld_water` a son bord gauche à x = 986 pour un canevas de
   960 : elle est hors écran aux cinq instants. Ce qu'il manque : l'écriture de
   l'ancre de projection (`banc+0x14`, taille écran) ou du centre caméra
   (DAT_019ac348) pendant `006f45e4`/`006f47b8`, ou la preuve qu'un canevas
   plus large ou un zoom plus faible s'applique au tutoriel sur l'original.
2. **Facteur de feuille de `58_000` (id 600).** Le facteur 1,33 appliqué en
   `Sheet::load` (branche `8 | 200 | 600 | 1001`) porte le sprite des berges ;
   `006e21f8` est établi pour `/58` entrée 6 (606 → 2,0) mais pas pour
   l'entrée 0. Une erreur ici ne changerait que la taille du sprite, pas son
   hors-cadre.
3. **Canevas de référence 960 × 640.** La valeur 640 (`REFERENCE_HEIGHT`) et
   l'ancre (largeur/2, 320) restent non chiffrées par la source ; le calcul
   ci-dessus les utilise pour donner un repère. Fenêtre 955 × 522
   (`banc+0x14` = 585) : 185 px d'eau visibles au bord droit à t = 0
   seulement.

## Limites

- Aucune comparaison visuelle avec l'original n'a été faite (pas de capture
  privée de l'étape P55 pour ce lot) : le constat est un calcul, pas une image.
- `./dev check` n'a pas été relancé après le dernier commit de documentation.

## Étape suivante suggérée

Retrouver l'écriture de `banc+0x14` / du centre caméra pendant `006f45e4`
(ou l'appel à `008699d4` dans la branche du tutoriel) pour chiffrer le cadrage
exact de P55 ; sans cela, aucune correction de l'eau n'est sourcée.
