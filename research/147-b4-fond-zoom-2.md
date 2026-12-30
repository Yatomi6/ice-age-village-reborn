# 147 — B4 bis : le facteur de feuille est une métrique, pas une échelle de dessin

Suite de [143](143-b4-fond-zoom.md), [140](140-b4-fond-image.md) et
[107](107-v1-taille.md). Provenance unique : `libiceage.so` ARM64 de l'APK via
le dump `~/tmp/reborn-exports/all.txt` (numéros de ligne cités) et les tables
du cache privé (`meta/58.pak_006.bin`, `textures/58.pak_006.png`). **Aucune
capture** : le propriétaire juge l'écran.

Le lot 143 avait conclu que « la tuile peinte a la même taille que le pas » et
que « aucune garde ne masque les acteurs ». Les deux conclusions sont
reprises ici : la première est **fausse**, la seconde est **confirmée** (et
prouvée ligne à ligne).

## 1. Le pas et la bande peinte n'ont pas la même taille

`0052b70c` (l. 281396) reçoit `param_1 = DAT_019ac320 × UI+0x11e50` = 0,7 et
l'emploie deux fois, mais pas pour la même grandeur.

| Emploi | Code | Valeur |
|---|---|---|
| pas de la boucle | `fVar3 = 0078b830(sheet, 0x20) × param_1`, `fVar4 = 0078b868(sheet, 0x20) × param_1` | 336 × 0,7 = **235,2** en x ; 84 × 0,7 = **58,8** en y |
| échelle de dessin | `008565e4(param_1, sprite)` → `+0x10` et `+0x14` du lecteur | **0,7** seul |

`0078b830` / `0078b868` (l. 570959 / 570986) rendent la **métrique** du
fmodule : `taille_du_fmodule × *(float *)(sheet + 0x254)`. Le facteur `+0x254`
de la feuille `/58` entrée 6 vaut 2,0 (`006e21f8` compare `"/58"` avec
l'indice 6 et passe `0x40000000` à `00795324`, branche
`DAT_01986044 == 1`, c'est-à-dire le cas des textures de l'APK, `0052fad0`).
Il n'entre **que** dans la métrique.

La taille peinte vient d'un autre chemin, et il ne lit jamais `+0x254` :

```
008565e4(0,7)        -> +0x10/+0x14 du lecteur (échelle X et Y)
00856964(sprite)     -> 0078bdb4(x, y, 0, 0, scaleX, scaleY, sheet, ...)
0078bdb4 (l. 571296) -> fVar5 = +0x254 = 2,0 ; 0078bf88(x + fVar5×w×s, y + fVar5×h×s,
                                              -fVar5×w×s, -fVar5×h×s, s, s, ...)
0078bf88             -> 0078c64c puis 0078c814, une fois par module du fmodule
0078c814 (l. 572023) -> fVar21 = module_width[+0x1d0], fVar22 = module_height[+0x1d8]
                        quad = (fVar23 * param_3, fVar24 * param_4)
```

`+0x1d0` / `+0x1d8` sont les tailles **brutes** des modules de l'atlas,
remplies par `00788d1c` (l. 520 et 546 : `*(undefined2 *)(param_3 + uVar24)`,
divisée par deux seulement sous la condition `+0x31b`). Pour le module 4 de
`58.pak_006` : **168 × 42**. `param_3` de `0078c814` est l'échelle du lecteur
(`fVar7 = param_5._0_4_` de `0078c64c`), soit 0,7.

| Grandeur | Calcul | Valeur |
|---|---|---|
| pas en x | 168 × 2,0 × 0,7 | **235,2** |
| pas en y | 42 × 2,0 × 0,7 | **58,8** |
| bande peinte | 168 × 0,7 sur 42 × 0,7 | **117,6 × 29,4** |
| écart des deux bandes de la frame 32 | 42 × 0,7 | **29,4** |

Les deux bandes de la frame 32 (fmodules 1938 `(0, 0)` et 1939 `(0, 42)`,
modules 4 et 5, tous deux 168 × 42 **opaques**, alpha 255 vérifié sur la
planche `textures/58.pak_006.png`) se suivent donc verticalement
(29,4 + 29,4 = 58,8 = le pas en y) : le motif est **continu en y** et laisse
en x, entre deux bandes, la moitié du pas au fond uni que `0052adb0` peint
avant (`0073f004`, puis `00740224` avec `0xfff8ead9` quand `DAT_019ac29a` est
levé). Le raisonnement du lot 143 — « une tuile de 117,6 laisserait un vide de
117,6, donc la tuile vaut le pas » — oubliait ce fond et appliquait le facteur
de feuille au dessin.

C'est **exactement la confusion des marcheurs** de [107](107-v1-taille.md §2) :
`+0x254` (2,0 pour `/46` indices 3 à 7) est une métrique, `0071c050` ne le lit
pas et le dessin vaut `168 × zoom × 0,75`. Le même facteur ne doit pas être
appliqué deux fois : au pas seulement.

## 2. Correctif client

`crates/reborn-app/src/loading/village.rs`, étape `Market` :

```rust
let scale = zoom;                                                     // 0,7
let step = SHOP_BACKDROP_TILE.map(|v| v * zoom * SHOP_BACKDROP_METRIC); // 235,2 × 58,8
```

`SHOP_BACKDROP_METRIC = 2.` porte la provenance `006e21f8 → 00795324 → +0x254`.
`shop_backdrop_tiles` prend désormais le **pas** au lieu de l'échelle, comme
`0052b70c` qui calcule son pas avant la boucle.

Le test `the_shop_backdrop_tiles_the_water_sprite_over_the_screen` vérifie :

- le pas 235,2 × 58,8 et la bande 117,6 × 29,4 ;
- que deux bandes ferment le pas en y (`2 × 29,4 = 58,8`) et qu'il reste
  exactement la moitié du pas en x (`2 × 117,6 = 235,2`) ;
- que la phase reste celle du coin projeté et que 960 × 640 comme 1170 × 640
  restent couverts (5 colonnes de 235,2 = 1176, 11 rangées de 58,8 = 646,8).

`the_shop_scales_the_world_and_the_close_restores_it` est inchangé : le
village revient à son échelle hors de `Market`.

## 3. Les acteurs en boutique : dessinés par l'APK, prouvé

L'ordre exact du bras « boutique » de `0052adb0` (l. 281133) est maintenant
relevé instruction par instruction :

```
0052b70c(DAT_019ac320 × UI+0x11e50, UI, x0, y0, x1, y1, 1)   /* l'eau */
LAB_0052b48c : if (UI+0x1204f == 0) 0052ba68(UI)             /* parcelles : sauté */
              0052bde0(UI, 0)                                /* liste triée, couche 0 */
              (**(code **)(*DAT_019af810 + 8))()             /* pile de panneaux */
```

`0052bde0` (l. 281701) appelle `00551f60(UI, 0, 0, 0, 0)` dès que `UI+0x1be0`
est nul. Le cinquième argument de `00551f60` vaut **0** : le filtre par
`0073dae4` ne s'applique pas (`if (param_5 == 0) goto LAB_00552014`), donc
tous les objets de la couche 0 sont dessinés. Le seul tri qui reste est le
filtre par nom sous `UI+0x1204f` (`panorama`, `ld_fish*`, `ld_ice*`,
`dino_tree*`, `rocks*`, `river*`), que le nom vide d'un acteur ne rencontre
jamais.

Le dessin du marcheur `0071c050` (l. 490272) ne teste que `+0x2a0` (caché),
positionné par `0073d254` et par les créations d'animaux (`00718d70`,
`00718e20`, `0071ad3c`, `0071af68`) — aucun de ces sites n'est sur le chemin
de P19. La mise à jour de la marche (`+0x90` de la vtable, appelée juste après
le dessin dans `00551f60`) n'est sautée que par `UI+0xf56` (pause) ou
`UI+0x11f14 ≥ 1`, pas par `UI+0x1204f`.

**Conclusion : le lot 143 avait raison sur ce point.** Il n'existe aucune
garde de boutique pour les acteurs ; écrire une ligne qui les retire serait
une invention.

## 4. Le cadrage de la boutique : (−159, −370), pas le centre du village

L'essai du propriétaire dit que l'image reste « mal mise ». Le cadrage
n'était pas appliqué : le client gardait `CENTER` (−56, 147).

`00552ddc(UI, 1)` (l. 301473, ouvert par le cas `0x13` de `005e0850`, donc à
l'ouverture de P19) mémorise l'ancre courante en `DAT_019ac348` puis écrit
`(DAT_019acfa4, DAT_019acfb0) = (DAT_019860d0 × −159, DAT_019860d0 × −370)`
et les recopie dans l'ancre par `008699d4(&DAT_019ac2e8, …)`, qui est une
simple copie des deux premiers flottants (`*param_1 = *param_2`, l. 710023) —
c'est-à-dire le **centre caméra** lu par `00869bcc` (`(*pt − *msg) × msg[0xe]
+ msg[0x14]`).

`DAT_019860d0` vaut **1,0** dans notre cas : sa valeur initiale dans la
bibliothèque est `0000803f` (octet 0x18760d0 du fichier), `004a6240` ne la
passe à 0,5 que sous 321 px de côté et la branche `0x7ff` à 2,0 au-delà de
2047 px. Une fenêtre 1170 × 640 garde donc **(−159, −370)**.

Conséquences sur la projection à 0,7 :

| Coin | Monde | Écran (ancre 480, 320) |
|---|---|---|
| haut-gauche `00662980` | (−1584, −360) | (−517,5 ; **327**) |
| bas-droit `00663794` | (2088, 1476) | (2052,9 ; 1612,2) |

Le pavage de `0052b70c` part de ce coin et ne remonte jamais : avec ce cadrage
la première rangée d'eau tombe à **y = 327**.

**Essayé puis retiré.** Le propriétaire a vu deux fois le résultat : « il y a
une bande noire en haut », puis, le fond d'effacement rétabli, « maintenant il
y a une bande bleue, ce n'est pas mieux ». Il n'y a donc **pas** de bande
aucune dans le jeu : l'eau couvre le haut de l'écran, ce qui veut dire que le
monde reste projeté autour de `CENTER` (−56, 147) — coin à `(−589,6 ; −34,9) —
ou qu'un autre écrivain de l'ancre passe avant le dessin. Le client garde
`CENTER` : le cadrage (−159, −370) ne doit pas être appliqué.

Le même cadrage déplacerait tout le monde, acteurs compris, de +72 px en x et
+156 px en y (un marcheur du centre du village tombait à `y = 681`, sous
l'écran) : c'est une piste pour la disparition des acteurs, mais elle
contredit l'absence de bande, donc elle est écartée elle aussi.

### Le haut de l'écran : bleu ciel, pas noir

L'image est effacée à chaque tour en **bleu ciel** : `glClearColor(0x3e24a4a5,
0x3f2dadae, 0x3f800000, 0x3f800000)` puis `glClear(0x4000)` (l. 513813), soit
(0,1608 ; 0,6784 ; 1,0) = RVB (41, 173, 255). Le client effaçait en
(18, 22, 28) ; `Projection::draw` appelle désormais `clear_background(SKY)`.
C'est le fond que voit le joueur là où rien n'est peint — notamment la moitié
droite du pas que la bande de 117,6 laisse libre.

## 5. Ce qui les cache vraiment : le panneau

`19_019` fiche 83 = `36_002` frame 0, à `(14, 57)`, **924 × 555** (module
`fill` + 34 images, [140 §2](140-b4-fond-image.md)) : sur le canevas de
référence 960 × 640, il ne reste que 14 px à gauche et à droite, 57 px en haut
et 28 px en bas. Les acteurs, dessinés **avant** la pile de panneaux
(`0052bde0` puis `DAT_019af810`), sont donc recouverts.

Le client dessine la même chose, dans le même ordre. Ce que le propriétaire
voyait marcher était donc dans la marge laissée par P19 — et surtout au
mauvais endroit puisque le cadrage de la boutique n'était pas appliqué (voir
§4). Avec `SHOP_CENTER`, les acteurs passent sous le panneau et sous l'écran.

Entrée proposée pour `UNKNOWNS.md` (fichier réservé à l'intégrateur) :

> **U-B4-4 — haut de l'écran en boutique.** Avec le cadrage que
> `00552ddc(UI, 1)` pose dans l'ancre, `0052b70c` ne peint l'eau qu'à partir
> de `y = 327` (coin projeté de la cellule (−48, 18) à 0,7) : la boucle ne
> remonte jamais avant son origine. Ce qui couvre `y < 327` dans l'original
> (fond uni de `00740224`, décor, bandeaux de P19) n'est pas établi : le
> remplissage n'est appelé que si `DAT_019ac29a` est levé, ce qui n'est pas
> le cas d'une installation normale.
