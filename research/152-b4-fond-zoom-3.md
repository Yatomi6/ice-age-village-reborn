# 152 — B4 ter : le cadrage de P19 reste appliqué, l'eau a la taille du pas

Suite de [147](147-b4-fond-zoom-2.md), [140](140-b4-fond-image.md) et
[133](133-b4-fond-boutique.md). Provenance unique : `libiceage.so` ARM64 de
l'APK (`~/apks/iav_work/lib/arm64-v8a/libiceage.so`, adresses Ghidra = vaddr
ELF + `0x100000`), désassemblé avec `llvm-objdump`, et le dump
`~/tmp/reborn-exports/all.txt`. **Aucune capture** : le propriétaire juge
l'écran.

Le lot 147 a laissé deux erreurs derrière lui, toutes deux corrigées ici :

1. il a **retiré le cadrage** de P19 (`00552ddc(UI, 1)`, centre `(−159, −370)`)
   parce que la moitié haute de l'écran restait au fond d'effacement bleu ciel ;
2. il a conclu que le facteur de feuille `+0x254` (2,0) **n'entrait pas** dans
   la taille peinte de la bande d'eau (117,6 × 29,4), en croyant que
   `0078bf88` ne le lisait pas.

La source dit l'inverse sur les deux points.

## 1. Le cadrage de P19 est bien l'ancre du dessin

`005e0850` regroupe les cas `0xd`, `0x13` (P19), `0x15` et `0x1d` : tous
tombent sur `FUN_00552ddc(param_1, 1)` (dump l. 311571, 311814, 312945,
313423). `00552ddc(UI, 1)` :

- monte le compteur `UI+0x11fe0`, mémorise l'ancre courante en
  `DAT_019ac348` et dans `UI+0x1e28` ;
- mémorise `DAT_019ac320` en `UI+0x11e6c`, puis l'écrit à `0x3f333333` (0,7) ;
- copie `DAT_019acfa4/fb0 = DAT_019860d0 × (−159, −370)` dans l'ancre
  `DAT_019ac2e8` par `008699d4` (copie des deux premiers flottants) ;
- lève `UI+0x1204f`.

`DAT_019860d0` vaut **1,0** (`0000803f` dans la bibliothèque ; `0052f40c` ne la
passe à 2,0 qu'au-delà de 2047 px, `004a6240` à 0,5 sous 321 px). L'ancre du
dessin est donc `(−159, −370)` pendant toute la vie de P19 ; elle n'est rendue
qu'à la fermeture (`00552ddc(UI, 0)`), où `DAT_019ac320` reprend la valeur de
`UI+0x11e6c`.

Aucun autre écrivain de l'ancre ne la remet à `CENTER` pendant la boutique :
les sept écrivains du dump sont les ouvertures/fermetures de panneaux
(`00552ddc`), les changements de caméra du tutoriel et des panneaux habitat
(`00498d84`, `00499958`, `004bb754`, `004d1118`, `004d5a1c`, `0050bf6c`,
`00529818`), et le garde-fou de caméra `0052f2b8` — qui, cible nulle
(`UI+0x11f88/0x11f98` à zéro), réécrit l'ancre à l'identique
(`(ancre − 0) = ancre`).

## 2. `0052b70c` projette les **deux** coins par l'ancre

Le décompilé de `0052b70c` est trompeur parce que `00869bcc` rend une paire de
flottants dans `s0/s1` (le C de Ghidra n'en garde qu'un `float`). Le
désassemblé (0x42b810–0x42b85c) est sans ambiguïté :

```
s0,s1 = (param_3, param_4)        // coin A (x, y)
s2,s3 = (param_5, param_6)        // coin B (x, y)
call 0x769bcc(anchor, A) -> s0,s1 // A projeté
call 0x769bcc(anchor, B) -> s0,s1 // B projeté
```

et `00869bcc` (0x769bcc) projette **les deux axes** :

```
ldp s0, s1, [x1]        // point
ldp s2, s3, [x0]        // centre caméra (ancre [0], [1])
ldr s4, [x0, #0x38]     // ancre [0xe] = DAT_019ac320 = zoom
ldp s2, s3, [x0, #0x50] // ancre [0x14], [0x15] = (largeur/2, hauteur/2)
s0 = (x - centre.x) * zoom + ancre.x
s1 = (y - centre.y) * zoom + ancre.y
```

`DAT_019ac338/33c` = `(float)DAT_01986960 × 0,5` et `(float)DAT_0198695c × 0,5`
(l. 220777) : l'ancre écran est bien le milieu de l'écran.

Appelant (`0052adb0`, asm `42af0c`–`42af5c`) :

```
00662980(map) -> (A.x, A.y) = (−1584, −360)      // cellule (−48, 18)
00663794(map) -> (B.x, B.y) = (2232, 1548)       // (105, 18) + 3 × (48, 24)
param_1 = ancre[0xe] × UI+0x11e50 = 0,7 × 1,0
0052b70c(param_1, UI, A.x, A.y, B.x, B.y, 1)
```

La décompilation de `00663794` cache l'ajout de fin :

```
adrp x8, 0x1884000 ; ldr x8, [x8, #0x3c0] ; ldr w8, [x8]   // DAT_01986848 = 48
adrp x9, 0x1884000 ; ldr x9, [x9, #0x288] ; ldr w9, [x9]   // DAT_0198684c = 24
w8 = w8 + (w8 << 1)  // ×3 ; w9 = w9 + (w9 << 1)  // ×3
s0 = s8 + float(3 × 48) = 2088 + 144 = 2232
s1 = s1 + float(3 × 24) = 1476 + 72  = 1548
```

`DAT_01986848` et `DAT_0198684c` sont les côtés d'une cellule entière (48 et
24 dans `.data`, `0052f40c`) : `00663794` étend le coin de fin de trois
cellules. Les relocations `.rela.dyn` de `0x18831c8` / `0x1883e90` donnent
`0x1886960` = 1280 (largeur) et `0x188695c` = 640 (hauteur), les bornes de
`0052b70c`.

Avec l'ancre `(−159, −370)`, à l'échelle 0,7, sur le canevas 960 × 640
(ancre écran `480, 320`) :

| Coin | Monde | Écran |
|---|---|---|
| A `00662980` | (−1584, −360) | **(−517,5 ; 327)** |
| B `00663794` | (2232, 1548) | (2153,7 ; 1662,6) |

La boucle `0052b70c` part de A projeté (`y = 327`) et **ne remonte jamais**
avant son origine (elle ajoute le pas `+58,8` à chaque rangée) : le dessus de
l'écran, `y < 327`, reste le fond d'effacement. Ce fond est le bleu ciel de
`0073f208` (`glClearColor(0x3e24a4a5, 0x3f2dadae, 1, 1)` + `glClear(0x4000)`,
l. 513813), appelé en tête de chaque image. Le bleu ciel est donc **le ciel du
décor** : ce n'est pas un défaut, c'est la bande que laisse la carte d'eau
au-dessus de son coin haut.

## 3. Le facteur `+0x254` entre aussi dans la taille peinte

Le lot 147 affirmait que `0078bf88` ne lisait jamais `+0x254`. C'est faux :
dans `0078bf88` (0x68c248–0x68c294 du désassemblé) :

```
ldr s2, [x23, #0x254]        // x23 = feuille ; s2 = 2,0 pour /58 entrée 6
fmul s10, s1, s2             // scaleY × 2,0
fmul s11, s0, s2             // scaleX × 2,0
...
mov v4.16b, v10.16b          // 4e argument de 0078c64c
mov v5.16b, v11.16b
bl  0x68c64c
```

`0078c64c` garde `fVar7/fVar9 = (v4, v5)` et les transmet à `0078c814`, qui
peint chaque module à `taille_module (+0x1d0/+0x1d8) × fVar7/fVar9`.

Chaîne complète pour la boutique :

| Étape | Valeur |
|---|---|
| `008565e4(param_1)` | échelle du lecteur = 0,7 (x et y) |
| `0078bf88` | × `+0x254` = 2,0 → **1,4** |
| module 4/5 (`168 × 42`) | **235,2 × 58,8** |
| frame 32 : deux fmodules `(0, 0)` et `(0, 42)` | offsets × 1,4 → 0 et **58,8** |
| pas de `0052b70c` (`0078b830/0078b868 × 0,7`) | **235,2 × 58,8** |

La bande peinte a donc la taille du pas : le fond d'eau est **continu**, sans
bande de ciel entre les colonnes. Chaque tuile couvre 235,2 × 117,6 (deux
bandes empilées) alors que les rangées avancent de 58,8 : chaque bande est
peinte deux fois (modules opaques, sans effet). Le lot 147, en retirant le
facteur de l'échelle de dessin, peignait des bandes de 117,6 de large au pas de
235,2 : la moitié de chaque pas restait au bleu ciel, d'où les rayures que le
propriétaire a vues.

## 4. Composition attendue en boutique

Canevas de référence 960 × 640 (fenêtre 955 × 522 → 1170 × 640, même Y).

| Zone | Contenu | Source |
|---|---|---|
| `y` 0 → 327 | **bleu ciel** RVB (41, 173, 255), plein écran | `0073f208` (clear) ; aucune tuile avant `y = 327` |
| `y` 327 → 640 | **eau** : `58_006` frame 32 (deux bandes de 168 × 42), modules peints 235,2 × 58,8, pas 235,2 × 58,8, phase du coin projeté (première colonne à x = −47,1) | `0052b70c`, `0078bf88`, `0078c814` |
| `y` 57 → 612, `x` 14 → 938 | **panneau P19** par-dessus : `36_002` frame 0 (fiche 83), 924 × 555 | `19_019` (research 140) |
| marges laissées par P19 | haut 0 → 57 : ciel ; gauche/droite 14 px : ciel jusqu'à 327, eau ensuite ; bas 612 → 640 : eau | — |

Les acteurs (couche 0, `0052bde0` → `00551f60` sans filtre) sont projetés avec
la même ancre : ils glissent de +361,9 px en y par rapport à `CENTER`
(`(−56, 147)`). Les deux acteurs actifs partent des cases `(10, 7)` et
`(4, 13)` (`006cc798`, `006cc45c`) → `y = 721,8`, sous l'écran. Les objets
fixes de `start.data` qui dépassent encore sous P19 sont cinq décors dans les
28 px du bas (`env_road` (0,6) et (1,6), `fun_stonedrawingwall` (4,3),
`env_tree_snow_m` (9,−2), `ld_water_tr_corner` (−13,18)) ; aucun acteur.

## 5. Correctif client

`crates/reborn-app/src/loading/village.rs` :

- `SHOP_CENTER = [-159., -370.]` (provenance `00552ddc`) ;
- au tirage, `Stage::Market` prend `SHOP_CENTER` comme centre caméra (les
  autres étapes gardent `CENTER`, l'habitat son panoramique) ;
- `shop_backdrop_corners` applique le décalage `3 × SHOP_BACKDROP_CELL`
  (`[48, 24]` = `GRID.full`) au coin de fin (`00663794`) ;
- l'échelle de dessin du fond redevient `zoom × sheet.factor` = 1,4
  (`0078bf88`), le pas reste `tile × zoom × 2,0` ;
- `clear_background(SKY)` inchangé (bleu ciel 41, 173, 255).

Tests mis à jour (`cargo test --locked -p reborn-app`) :

- `the_shop_backdrop_tiles_the_water_sprite_over_the_screen` : coins projetés
  `(−517,5 ; 327)` et `(2153,7 ; 1662,6)`, échelle 1,4, bande = pas
  (235,2 × 58,8), aucune tuile avant `y = 327`, eau continue sous 327 sur
  960 × 640 comme sur 1170 × 640 ;
- `the_shop_cadrage_pushes_the_actors_below_the_screen` : `SHOP_CENTER`, les
  deux origines d'acteurs à `y = 721,8` (hors écran), toute case de somme ≥ 8
  sous l'écran, les cases de somme ≤ 3 dans la bande de P19.

## 6. Limites

- Le rendu n'est pas vérifié par capture (consigne) : le propriétaire compare
  l'écran à la composition du §4.
- L'écart de zoom du passage (1 → 2,2) reste hors périmètre (research 107 §5).
