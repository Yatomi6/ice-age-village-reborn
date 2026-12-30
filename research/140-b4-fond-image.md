# 140 — B4 : l'image de fond derrière la boutique (P19)

Suite de [133](133-b4-fond-boutique.md). Provenance unique : `libiceage.so`
ARM64 de l'APK (`~/apks/iav_work/lib/arm64-v8a/libiceage.so`, adresses Ghidra =
vaddr ELF + `0x100000`), dump `~/tmp/reborn-exports/all.txt`, tables du cache
privé (`blobs/19_019.bin`, `meta/26_002.bin`, `meta/58.pak_006.bin`).
Aucune capture.

## 1. La fiche 0 de `19_019` n'est pas une image

| Fait | Preuve |
|---|---|
| fiche 0 : `type 1`, `id 95`, `(469, 320)`, sprite `102` → `26_002`, frame **4**, `+0x14 = 0`, ancre 3 | `blobs/19_019.bin`, relevé des 233 fiches |
| frame 4 de `26_002` = **un seul module, `MD_5_BYTES` (tag `0xF7`)** | `meta/26_002.bin` : module 0 = `FiveBytes`, fmodule 14 = `(0, −480, −320)` |
| `26_002` ne porte **aucune image plein écran** | modules de l'atlas : 580×212, 155×62, 52×42 seulement |

`26_002` frame 4 est donc un **repère** de 962 × 640 sans bitmap : même
visible, elle ne peindrait pas de fond (c'est le « repère de type FiveBytes »
de [92](92-boutique.md)). Le commentaire `MD_5_BYTES` de
`crates/reborn-formats/src/bsprite.rs` le confirme.

Aucun écrivain de `+0x14` pour la **fiche 0** de P19 : les 7 sites du dump qui
écrivent `+0x14` sans indice passent par `**(long **)(UI+0x1190)` =
`panneaux[0]` → **fiche 19 de P0** (lignes 234320, 234326, 234339, 251896,
252301, 309825, 342297) ; les sites qui visent P19
(`*(long *)(*(long *)(UI+0x1190) + 0x98)`) n'écrivent que les indices ≥ 133
(`+0x428`, `+0x430`, `+0x4e8`, `+0x4f8`, `+0x550`…`+0x6f8`). La fiche 0 reste
cachée : ce n'est pas un état, c'est la donnée.

## 2. Aucune autre image plein écran dans P19

Balayage des `meta/*.bin` (78 frames ≥ 900 × 500) croisé avec les 233 fiches
de `19_019` : les seules surfaces opaques visibles de P19 restent la fiche 83
(`36_002` frame 0, `(14, 57)`, 924 × 555, module `fill` + 34 images) et les
bandeaux 2 et 231 (`26_002` frames 0 et 1). Les vrais fonds plein écran du jeu
(`30_009` frame 0 et `36_000` frame 11, 960 × 640) n'apparaissent que dans
`19_005` fiche 0 et `19_009` fiche 0, jamais dans `19_019`.

## 3. Ce que l'original dessine vraiment en boutique

`0052adb0` (dessin du monde) teste d'abord :

```
if ((*(char *)(UI + 0x1204f) == 0) || (*(char *)(UI + 0x11fe8) != 0)) { …monde complet… }
else { 0052b70c(…); }
```

- `UI+0x1204f` : drapeau levé par `00552ddc(UI, 1)` (tête du cas `0x13` de
  `005e0850`, donc à l'ouverture de P19) — [133 §2](133-b4-fond-boutique.md).
- `UI+0x11fe8` : monde dino ([127](127-h1-emplacement.md)) ; nul en monde
  glace, c'est notre profil.

Bras « boutique » (asm `42af0c`–`42af5c`, `bl 0x42b70c` après `00662980` et
`00663794`) : **le village n'est pas dessiné du tout** — ni les 14 lignes de
tuiles de `0066338c`, ni `0052ba68` (parcelles blanches de [126](126-parcelles-blanc.md)
et décor de type 99), ni `0052b988`. À la place :

| Élément | Source |
|---|---|
| texture `UI+0x1d80` | `004c8c90` : `006e1f58("/58", 6)` → **`58_006`** (sprite 606), `00856494`, `0085664c(obj, 2, −1, 0)` |
| fonction de remplissage | `0052b70c` : boucle `x` par `0078b830(sprite, 0x20) × scale` et `y` par `0078b868(sprite, 0x20) × scale`, bornée à l'écran (`param_7 & 1`) |
| pas de tuile | `0078b830/0078b868` = module du fmodule `0x20` de `58_006` = **168 × 42** |
| échelle | `DAT_019ac320 × UI+0x11e50` = **0,7 × 1,0** : c'est le même 0,7 que le reste du monde, `00552ddc` le pose avant |
| frame peinte | anim **2**, aframe **0** de `58_006` = **frame 32** : deux bandes d'eau de 168 × 42 empilées (168 × 84), donc un pas de 42 en `y` recouvre la moitié |
| rectangle couvert | coins de `00662980` et `00663794` : cellules `(−48, 18)` et `(105, 18)` en monde glace → `0065bfd0/0065c000` donnent `(−1584, −360)` et `(2088, 1476)`, projetés par `00869bcc` |

Le fond de la boutique est donc **l'eau (`58_006` frame 32) répétée sur tout
l'écran à l'échelle 0,7**, avec la liste triée `0052bde0` → `00551f60`
(bâtiments, marcheurs, objets) par-dessus, puis le monde passif, puis
`005f68d0` (P0 puis P19). En monde glace, `00551f60` ne saute par ailleurs
aucun des objets de `start.data` (la liste `panorama`, `ld_fish*`, `ld_ice*`,
`dino_tree*`, `rocks*`, `river*` est vide ici, `ld_water*` n'y figure pas).

## 4. Le « monde à 0,7 » du lot précédent

`DAT_019ac320` reste bien le facteur d'échelle du monde (`00552ddc` le porte à
`0x3f333333` = 0,7 à l'ouverture, rend la valeur mémorisée `UI+0x11e6c` à la
fermeture). Mais il ne s'applique pas au village : en boutique le village
n'est plus dessiné, et ce 0,7 multiplie les tuiles d'eau (`param_1` de
`0052b70c`) et la projection des objets (`00869bcc`). Le facteur était donc
juste, la couche qu'il échelle non.

## 5. Correctif et limites

`crates/reborn-app/src/loading/village.rs` :

- `SHOP_BACKDROP_SPRITE` (606), `SHOP_BACKDROP_FRAME` (32),
  `SHOP_BACKDROP_TILE` (168 × 42), `SHOP_BACKDROP_CORNERS` (`(−48,18)` et
  `(105,18)`), `shop_backdrop_tiles` (0052b70c) ;
- à l'étape `Market` seule : les tuiles du village et les parcelles ne sont
  plus poussées, la grille d'eau les remplace avant la liste des objets ;
- `sheets` reçoit `606` explicitement (004c8c90) et la frame 32 est validée au
  chargement ;
- test déterministe `the_shop_backdrop_tiles_the_water_sprite_over_the_screen` :
  pas 117,6 × 29,4, phase du coin projeté, canevas 960 × 640 couvert.

Non reproduit, sans effet visible connu : la borne `+3 × DAT_01986848` de
`00663794` en `y` (la grille s'arrête au coin projeté, très au-delà de
l'écran), et l'exclusion des six familles de noms de `00551f60`.
