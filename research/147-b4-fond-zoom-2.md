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

## 4. Ce qui les cache vraiment : le panneau

`19_019` fiche 83 = `36_002` frame 0, à `(14, 57)`, **924 × 555** (module
`fill` + 34 images, [140 §2](140-b4-fond-image.md)) : sur le canevas de
référence 960 × 640, il ne reste que 14 px à gauche et à droite, 57 px en haut
et 28 px en bas. Les acteurs, dessinés **avant** la pile de panneaux
(`0052bde0` puis `DAT_019af810`), sont donc recouverts.

Le client dessine la même chose, dans le même ordre. Ce que le propriétaire
voit marcher est donc visible **dans la marge** laissée par P19 (ou par le
décalage d'ancrage du HUD sur la fenêtre 1170 × 640 : `delta = 210` px). La
couverture du panneau ne se règle pas dans `village.rs` (c'est `market.rs` /
`hud.rs`, hors périmètre de ce lot) : entrée `UNKNOWNS` proposée ci-dessous.

Entrée proposée pour `UNKNOWNS.md` (fichier réservé à l'intégrateur) :

> **U-B4-4 — acteurs visibles en boutique.** `0052adb0` appelle `0052bde0`
> puis `00551f60(UI, 0, 0, 0, 0)` dans le bras « boutique » : tous les objets
> de la couche 0 (marcheurs `006cc45c`, oiseaux `00676b04`) sont dessinés,
> sans filtre (`param_5 = 0`). Ce qui les cache dans l'original est le panneau
> P19 lui-même (`19_019` fiche 83, `36_002` frame 0, 924 × 555 à `(14, 57)`).
> Il manque la source du placement du HUD sur une fenêtre plus large que le
> canevas de référence 960 × 640.
