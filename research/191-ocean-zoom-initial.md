# 191 — Alignement écran de l'eau pendant le zoom initial

Suite de [90](90-ocean.md) et [91](91-camera.md). Lot `ocean-zoom-initial`,
écart V3 : « aucun océan n'est visible au zoom initial du tutoriel ».
Calculs refaits sur le cache du propriétaire (`/var/tmp/reborn-p55.qVWSpREh`),
hors dépôt ; aucune capture, aucun jugement visuel.

## Chaîne de projection (rappel sourcé)

`0073c23c` pose le point de pose en `[élément+0x240/0x244]` =
`0065bfe4(x + [élément+0x288], y + [élément+0x28c])` et `0065c014` — soit
`(x − y) × 24` et `(x + y) × 12`. `0073d0ec` écrit en `+0x288/+0x28c` la
hauteur puis la largeur du modèle quand `+0xf1` est nul. `00869bcc` applique
la caméra : `(monde − ancre) × zoom + [banc+0x14]` ; `008699d4` recopie le
centre caméra, `008699e0` fixe la taille.

## `ld_water`, l'entrée de `start.data`

- `ld_water` est en `(16, −24)` ; dans `21_001` c'est le modèle (2, 5) de
  **5 × 5** cases, **sprite 606**, animation 0. `0073c23c` projette donc le
  coin (16 + 5, −24 + 5) = (21, −19) → **(960, 24)** ; la case de grille de
  ce point est **`[21, −19]`** (`IsoGrid::cell`, `full` = 48 × 24).
- L'image 0 de l'animation 0 de `58_006` porte les bornes
  **(−510, −109, 1008, 252)** ; `006e21f8` donne le facteur **2,0** à `/58`
  entrée 6 et `004c78b8` l'échelle **0,5** : l'échelle de dessin vaut le
  zoom. `0073beac–0073c094` applique l'ensemble.

## Rectangle écran sur les cinq instants du zoom P55

Canevas de référence 960 × 640, ancre (480, 320), centre (−56, 147) :

| t (ms) | zoom | point de pose | rectangle écran (x, y, l, h) |
|---|---|---|---|
| 0 | 1,0 | (1496,0 ; 197,0) | (986,0 ; 88,0 ; 1008,0 ; 252,0) |
| 250 | 1,3 | (1800,8 ; 160,1) | (1137,8 ; 18,4 ; 1310,4 ; 327,6) |
| 500 | 1,6 | (2105,6 ; 123,2) | (1289,6 ; −51,2 ; 1612,8 ; 403,2) |
| 750 | 1,9 | (2410,4 ; 86,3) | (1441,4 ; −120,8 ; 1915,2 ; 478,8) |
| 1000 | 2,2 | (2715,2 ; 49,4) | (1593,2 ; −190,4 ; 2217,6 ; 554,4) |

**Le bord gauche du sprite (986) dépasse déjà la largeur du canevas (960) au
premier instant et s'en éloigne ensuite** : la nappe animée est entièrement
hors écran pendant tout le zoom, à n'importe quelle taille de fenêtre
plausible (une fenêtre 955 × 522 porte le canevas à 1171 et laisse 185 px
visibles à t = 0 seulement).

## Pièce d'eau la plus proche du cadrage

Les 76 entrées `ld_water*` de `start.data` occupent x −43..117, y −34..53 en
cases ; la plus proche de l'ancre est `ld_water_b_l` (6, −9), sprite 600
(`58_000`, facteur 1,33), bornes (−101, −205, 235, 252), posée en
**(360, 84)**. Son rectangle est `(828,8 ; 120,7 ; 156,3 ; 167,6)` au zoom 1
— 131 px visibles au bord droit — et il sort du canevas entre 1,3 et 1,6.
Les 75 autres pièces sont à plus de 1000 px du centre caméra.

## Conclusion : la cause est le cadrage, pas le filtre

- **Filtre** : rien n'exclut l'eau. `0073b304`/`00713ee8` donnent la priorité
  1 aux trois nappes `ld_water`, `ld_water_left`, `ld_water_right_bottom` et 2
  aux berges ; `drawn()` ne retire que l'habitat du panneau ; aucune liste de
  noms exclus ne cite l'eau (`91-couches`). Les 76 pièces entrent bien dans
  `Projection::objects`.
- **Ordre des couches** : la nappe passe avant les berges, elles-mêmes avant
  les arbres ; les tuiles et les parcelles sont dessinées avant la liste
  triée, donc l'eau n'est recouverte par rien.
- **Échelle** : cohérente — le pas des tuiles vaut 336 px et le module 17_000
  (680 × 344 à l'échelle 0,5) fait 340 px.
- **Projection** : c'est elle qui explique l'écart. À zoom 1 le canevas de
  référence couvre 960 px d'un monde large de 4700 px ; la nappe animée est à
  1057 px du centre caméra (`00869bcc`) et n'y entre jamais.

Aucune valeur de la chaîne (centre −56,147, zoom 1 → 2,2, échelle 0,5,
facteur 2,0, bornes de l'image) n'est démentie par la source : il n'y a donc
**rien à corriger sans inventer**. Ce qui manque est le cadrage de P55 dans
l'original : la source ne dit pas si la caméra du tutoriel doit rester en
(−56, 147) du début à la fin du zoom. Voir l'entrée `UNKNOWNS` du relais.

## Tests ajoutés

`loading::village::tests::the_ocean_sprite_rect_follows_the_initial_zoom_without_collapsing`
(les cinq instants, valeurs exactes, rectangle jamais vide) et
`the_nearest_bank_piece_leaves_the_screen_during_the_zoom` (la pièce la plus
proche quitte le canevas entre 1,3 et 1,6). `element_rect` (0073beac–0073c094)
factorise le calcul, `marker_rect` s'appuie dessus.
