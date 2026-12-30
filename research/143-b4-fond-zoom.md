# 143 — B4 : le pas du pavage de la boutique et les acteurs de la liste 0

Suite de [140](140-b4-fond-image.md) et [133](133-b4-fond-boutique.md).
Provenance unique : `libiceage.so` ARM64 de l'APK
(`~/apks/iav_work/lib/arm64-v8a/libiceage.so`, adresses Ghidra = vaddr ELF +
`0x100000`), dump `~/tmp/reborn-exports/all.txt` et, pour les seuls décomptes
d'offset, le désassemblage `llvm-objdump` de la même bibliothèque. Tables du
cache privé (`meta/58.pak_006.bin`, `meta/36_002.bin`). Aucune capture.

## 1. Le pas de `0052b70c` : 235,2 × 58,8, pas 117,6

`0052b70c` reçoit un seul facteur, `param_1 = DAT_019ac320 × UI+0x11e50`
(0,7 × 1,0 en boutique), et l'emploie deux fois :

| Emploi | Source |
|---|---|
| pas en x et en y | `fVar3 = 0078b830(sheet, 0x20) × param_1`, `fVar4 = 0078b868(sheet, 0x20) × param_1` |
| échelle de dessin | `008565e4(param_1, UI+0x1d80)` avant `00856964` (`008565e4` écrit `param_1` en `+0x10` **et** `+0x14` du lecteur) |

Or `0078b830` et `0078b868` ne rendent pas la taille brute du fmodule : les
deux multiplient par le facteur de la feuille, `*(float *)(sheet + 0x254)` :

```
fVar2 = (float)taille_du_fmodule;      /* +0xa0 ou +0x58, index (fm << 2 | 2/3) */
return fVar2 * *(float *)(param_1 + 0x254);
```

Pour `/58` entrée 6 (sprite 606), ce facteur vaut **2,0** :
`006e21f8` comparé à `/58` avec l'indice 6 pose `0x40000000`
(`LAB_006e24b4`, branche `DAT_01986044 == 1`), valeur écrite en `+0x254` par
`004bfba0`. Le fmodule `0x20` de `58.pak_006` mesure 168 × 42 dans l'atlas
(image `x 525, y 243`), d'où :

| Grandeur | Calcul | Valeur |
|---|---|---|
| pas en x | 168 × 2,0 × 0,7 | **235,2** |
| pas en y | 42 × 2,0 × 0,7 | **58,8** |
| tuile peinte | 168 × 2,0 × 0,7 | **235,2 × 58,8** |
| bandes de la frame 32 | 42 × 2,0 × 0,7 d'écart | **58,8** (une bande par pas) |

La tuile peinte a donc exactement la taille du pas : c'est ce qui ferme le
motif. La frame 32 empile deux fmodules de 168 × 42 aux décalages `(0, 0)` et
`(0, 42)` (`meta/58.pak_006.bin`) ; multipliés par 2,0 puis par 0,7, les
deux bandes sont à 58,8 l'une de l'autre, soit un pas. Une tuile de 117,6
laisserait entre deux pas un vide de 117,6 sur 58,8 : c'est le défaut
« l'image de fond n'est pas zoomée correctement ».

`004c78b8` (0,5) n'entre pas dans ce bras : `0052adb0` passe directement
`DAT_019ac320 * *(float *)(UI+0x11e50)` à `0052b70c` (asm 42af2c–42af5c), et
`0052b70c` ne l'appelle nulle part. Le lot précédent l'avait ajouté par
analogie avec le décor `0078bf54` : c'est ce 0,5 qui rapetissait le pavé de
moitié.

### Écart relevé dans le client

`crates/reborn-app/src/loading/village.rs` calculait
`scale = zoom × 0,5 × sheet.factor` = 0,7 au lieu de `zoom × sheet.factor`
= 1,4, donc un pas de 117,6 × 29,4.

## 2. Les acteurs : aucune garde de boutique dans l'APK

L'offset `UI+0x1204f` a été relevé de façon exhaustive dans le `.text` de la
bibliothèque : l'immédiat `#0x1204f` n'apparaît que dans **7 instructions**,
réparties dans quatre fonctions.

| Adresse | Fonction | Emploi du drapeau |
|---|---|---|
| `004c52f0` | init de l'UI | écrit 0 |
| `0052adb0` | dessin du monde | choisit le bras (village ou `0052b70c`) |
| `00551f60` | liste triée, couche `param_2` | **filtre par nom** seulement |
| `00552ddc` | bascule P19 | écrit 1 ou 0 |
| `0073be30` | dessin d'un modèle `0x10063` | choisit `0052c620` au lieu de `0052bf0c` |

Dans `00551f60` (asm 451fc4–452158), le drapeau ne commande que la
comparaison de chaînes : `strcmp(nom, "panorama")`, puis `strncmp` sur
`ld_fish`, `ld_ice`, `dino_tree`, `rocks`, `river`. Le nom d'un acteur est
vide (`00458174`, `0073b5fc` rend 0) : il n'est jamais sauté. Le reste du
chemin — `(**(code **)(*obj + 0x60))(obj)`, puis les slots `+0x90` et
`+0x80` sous la garde `UI+0xf56` et `UI+0x11f14` — ne dépend pas du drapeau.

Les deux dessins d'acteur ne le lisent pas davantage :

- marcheur : `0071c050` ne teste que `+0x2a0` (caché), puis projette par
  `0073c1b0` et dessine l'échelle `DAT_019ac320 × UI+0x11e50 × 0,75` ;
- critter (oiseaux) : `00713b44` teste le type `+0x2cc`, `+0x2ac`, le
  monde dino `UI+0x11fe8` (type 2 seulement), puis la projection `0073c1b0`
  et l'échelle `zoom × UI+0x11e50`.

Enfin les deux familles sont bien dans la **couche 0** que `0052bde0`
parcourt dans les deux bras de `0052adb0` : `00497fc8` insère en tête de
`*(long *)(UI+0x1de8) + 0 * 8` (asm 498010–498014), pour les marcheurs
(`006cc45c`) comme pour les critters (`00676b04`).

Conclusion : en boutique, l'original redessine la liste triée **entière**,
marcheurs et oiseaux compris, par-dessus l'eau et sous la pile
`005f68d0` (P0 puis P19). Le client fait déjà exactement cela. Il n'existe
aucune ligne à recopier pour les retirer.

## 3. Ce que la boutique change vraiment (hors correctif)

`00552ddc(UI, 1)` mémorise la paire de caméra (`DAT_019ac2e8` → `DAT_019ac348`
et `UI+0x1e28`) puis pose `(DAT_019acfa4, DAT_019acfb0)` =
(−159 × `DAT_019860d0`, −370 × `DAT_019860d0`). `DAT_019860d0` vaut 0,5 hors
profil HD (`004a6240`, `0052f40c` : 2,0 seulement au-delà de 2047 pixels) :
soit **(−79,5, −185)**. `00552ddc(UI, 0)` rend la paire mémorisée.

Conséquence géométrique : `0052b70c` part du coin projeté et n'a pas de
tuile au-dessus. Avec cette caméra le coin tombe à
`(−360 + 185) × 0,7 + 320 = 197,5` : le haut du canevas 640 ne serait plus
couvert. Le client garde donc `CENTER` (−56, 147), seul cas où le pavage
couvre 1170 × 640 (`(−360 − 147) × 0,7 + 320 = −34,9`). Trancher entre la
paire écrite par `00552ddc` et un recentrage postérieur demande une source
qui n'est pas dans le dump : entrée `UNKNOWNS` proposée ci-dessous.

## 4. Correctif et limites

`crates/reborn-app/src/loading/village.rs` :

- étape `Market` : `let scale = zoom * sheet.factor;` (le 0,5 de `004c78b8`
  disparaît). `Item::scale` vaut donc 1,4 : la tuile peinte et le pas valent
  235,2 × 58,8 ;
- constantes et commentaires reprennent la chaîne complète
  `0078b830(0x20) → × 2,0 (+0x254) → × 0,7` ;
- test `the_shop_backdrop_tiles_the_water_sprite_over_the_screen` :
  pas 235,2 × 58,8, phase du coin projeté, canevas 960 × 640 **et**
  1170 × 640 couverts, aucune tuile hors écran poussée ;
- test `the_shop_scales_the_world_and_the_close_restores_it` inchangé : le
  village revient à son échelle hors de `Market`.

Non modifié faute de source : les marcheurs et les oiseaux restent dessinés
en boutique (point 2), et la caméra reste `CENTER` (point 3).

Entrées proposées pour `UNKNOWNS.md` (fichier réservé à l'intégrateur) :

> **U-B4-2 — acteurs visibles en boutique.** `UI+0x1204f` n'est lu que par
> `0052adb0`, `00551f60` (filtre par nom), `00552ddc` et `0073be30` (modèle
> `0x10063`) : aucune garde ne retire les marcheurs (`0071c050`) ni les
> critters (`00713b44`) de la couche 0. Le client est conforme à l'APK ;
> il manque une source pour les masquer.
>
> **U-B4-3 — caméra de la boutique.** `00552ddc(UI, 1)` pose
> (−159 × `DAT_019860d0`, −370 × `DAT_019860d0`) = (−79,5, −185), mais avec
> cette origine le pavage de `0052b70c` ne couvre plus que
> `y ≥ 197,5`. Le client garde `CENTER` (−56, 147). Il manque l'écrivain
> postérieur de la caméra (ou la preuve que la paire tient).
