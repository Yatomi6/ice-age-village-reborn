# 149 — position de la pastille « production prête »

Retour du propriétaire (essai du 30 décembre) : « **la pastille n'est pas bien
positionnée.** » Le lot [130](130-production-prete.md) l'avait dessinée au
pivot de l'habitat, sans le déplacement de son aframe. Toutes les valeurs
viennent du binaire (`libiceage.so` ARM64 privé, dump des 20 233 fonctions) et
de `meta/24_004.bin` ; aucune vérification visuelle n'a été faite.

## 1. Le décalage manquant : l'aframe

`0070d28c` pose la position du sprite `+0x128` (`008565dc`), puis cette
position est consommée au dessin par le joueur d'animation :

- `0085664c(sprite, 0x2e, 0, 0)` (dans `0070fd9c`) : c'est **l'animation**
  `0x2e` de `24_004`, pas une image fixe ;
- `00856964` ajoute à la position du sprite le déplacement de l'aframe
  courante (`0078bdb4` avec pivot nul, `research/32` §Transformations) :
  `position += aframe.x × échelle × facteur du sprite`.

Lecture de `meta/24_004.bin` (en-tête `0x284d8d31`, 545 modules, 1 828
fmodules, 674 images, 177 animations) :

| animation | aframes | image | durée | x | y | flags |
|---|---|---|---|---|---|---|
| `0x2e` (pastille) | 157 | 185 | 64 | 0 | **−34** | 0 |
| `0x2f` (état 3) | 158 | 160 | 32 | 0 | **−34** | 0 |
| `0x30` (bulle de quête) | 159 | 70 | 1 | 0 | 0 | 0 |

La pastille monte donc de **34 px** au-dessus du pivot. Le lot 130 lisait
l'image de l'aframe (`header.aframes[...].frame`) mais jetait ses `x`/`y` en
dessinant un `Content::Frame` : la bulle était 34 px trop bas. La bulle de
quête (`0x30`) a un déplacement nul, ce qui explique que la bulle des acteurs
(`0073c2bc`) n'ait jamais eu besoin de ce terme.

## 2. Les cinq questions

### 2.1 `[objet+0x350]`

Un seul écrivain, `0070bdd0` (fin de la fonction, sous
`if (*(long *)(param_1 + 0x128) != 0)` : le sprite de la pastille existe) :

```c
/* 0070bdd0, fin : mesure de l'étiquette de nom */
0078baac(font, glyphe, 0, &rect, 0);      /* rect y → local_6c */
iVar6 = 0078b8e8(font, glyphe, 0);        /* métrique signée × +0x254 */
iVar7 = 0078b8e8(font, glyphe, 1);
iVar8 = 0078b8e8(font, glyphe, 1 < iVar8);
iVar1 = iVar8 + iVar6; if (local_6c <= iVar1) iVar1 = local_6c;
iVar6 = iVar8 + iVar7; if (iVar1 <= iVar6)   iVar6 = iVar1;
*(float *)(param_1 + 0x350) = (float)iVar6;
```

C'est la **hauteur mesurée de l'étiquette de nom** de l'objet, dans la police
de sa définition (`006660c8` = police, `00665f6c` / `00666220` = glyphes,
`0078b8e8` = table de métriques signées `font+0xd0`, `0078baac` = rectangle du
texte). Sa valeur pour un habitat du profil neuf n'est **pas** déductible du
dump : il faut la police de l'étiquette et ses tables de métriques, qui ne
sont pas dans le cache local (`fonts/` n'a que `glyph-map.json`). Le terme
n'est donc pas reproduit (voir la proposition d'`UNKNOWNS` du relais).

### 2.2 Le signe et le facteur

`0070d28c` (adresses ELF = Ghidra − 0x100000, la base du dump est 0x100000) :

```asm
60d314  mov x0, x19
60d318  bl  0073c1b0            ; (v0, v1) = x_projeté, y_projeté
60d324  mov v8.16b, v0.16b      ; garde x
60d328  mov v9.16b, v1.16b      ; garde y
60d32c  ldr s10, [x8, #0x38]    ; DAT_019ac320 (0x19ac2e8 + 0x38)
60d330  bl  00486d00 ; ldr s0, [x0, #0x1e50]   ; UI+0x11e50 = zoom
60d340  ldr s1, [x19, #0x350]
60d348  fmul s0, s10, s0        ; DAT × zoom
60d34c  fmul s0, s0, s1         ; × [objet+0x350]
60d350  fadd s1, s9, s0         ; y' = y_projeté + terme
60d354  mov v0.16b, v8.16b      ; x inchangé
60d358  bl  008565dc            ; position du sprite
```

- **Le signe est un PLUS** (`fadd s1, s9, s0`), sans négation : l'axe `y`
  écran croît vers le bas (`(monde − origine) × zoom + ancre`, `00869bcc` /
  `00869bf8`, `research/32`). Un terme `[+0x350]` **positif** descend la
  pastille. Son signe réel dépend de la table de métriques signées
  (`int8`), que le dump ne donne pas.
- **`DAT_019ac320` est bien dans le produit** (et le zoom aussi) : deux `fmul`
  enchaînés. Le pointeur de `.got` à `0x1882358` vaut `0x18ac2e8` (fichier),
  soit `0x19ac2e8` en base Ghidra, en `.bss` : `DAT_019ac320 = *(float *)
  (param_1 + 0x8c8)` (lignes 231894 et 255259 du dump), l'échelle du monde
  (0,7 en boutique, 1 ailleurs — valeur du lot 130, non revérifiée ici).
- Même produit dans le « +gain » volant `0070ce1c` :
  `param_2 + fVar11 * DAT_019ac320 * zoom`, `fVar11 = [objet+0x350]`.

### 2.3 Le point de référence

`0073c1b0` projette `[objet+0x240]`/`[objet+0x244]` par `00869bcc` (la
transformation monde → écran de la caméra). `0071025c` (slot `+0x60`, le
**corps**) appelle exactement la même fonction (`bl 0073c1b0` à `610298`) et
range le résultat dans `+0x264`/`+0x268` avant de blitter `+0x110` : la
pastille et le corps partagent le même point d'ancrage, comme
`screen(obj.world, center, zoom, anchor)` côté client. Le point n'est ni le
centre ni le bord du sprite : c'est le pivot que la sprite des deux objets
prend pour origine.

### 2.4 Les bornes de l'image 185

L'image 185 porte deux modules, déjà centrés sur l'ancre :

| module | source | découpe | décalage |
|---|---|---|---|
| 221 (bulle) | `1766, 612` | 60 × 61 | `−29, −30` |
| 79 (pièce) | `3, 859` | 39 × 38 | `−18, −19` |

Le rectangle de bornes `(−29, −30, 60 × 61)` est la boîte de la bulle, pas un
décalage à appliquer : `0073cb08` ne s'en sert que pour la zone cliquable de la
bulle de quête, et les métriques de texte pour la mesure. Le client applique
les décalages des fmodules (`module_placement`), comme l'original : **aucun
décalage constant de 29/30 px**.

### 2.5 L'échelle

`60d378 fmov s0, #1.0` puis `008565e4` : l'échelle est **1,0 sur les deux
axes**, sans le zoom de la caméra (`UI+0x11e50`) ni le facteur 0,5 de `004c78b8`
(réservé aux marcheurs). Le facteur propre de la ressource (`+0x254`) de
`24_004` vaut 1,0 : `quest::SCALE = 1.` et `Sheet::named(cache, "24_004", 1.)`
côté client. Seul le **déplacement** de l'aframe s'ajoute, multiplié par cette
échelle de 1,0.

## 3. Le correctif

`crates/reborn-app/src/loading/village.rs` :

- `badge_frame` devient `badge_pose` : l'image **et** le déplacement de
  l'aframe (`packed_index(frame, flags)`, `[x, y]`) ;
- `badge_point(pivot, offset)` applique `offset × quest::SCALE` au point de
  `0073c1b0`, comme `00856964` ;
- dans `draw`, la pastille est poussée à `badge_point(pivot, offset)`.

Tests (sans cache) :

- `the_ready_badge_only_exists_when_production_is_over` : `None` à 1 ms de la
  fin, `Some((185, [0., -34.]))` à 0 et en dessous ;
- `the_ready_badge_sits_above_the_habitat_pivot` : au pivot `[320, 480]` le
  point vaut `[320, 446]` et `compose` place la bulle en `[291, 416]`
  (60 × 61, soit 64 px au-dessus du pivot) et la pièce en `[302, 427]`
  (39 × 38).

## 4. Ce qui reste ouvert

- **Le terme `DAT_019ac320 × zoom × [objet+0x350]`** (hauteur de l'étiquette de
  nom mesurée par `0070bdd0`) n'est pas reproduit : ni sa valeur pour un
  habitat du profil neuf, ni le signe de la métrique ne sont démontrables sans
  la police de l'étiquette. Il déplace la pastille verticalement (vers le bas
  si positif) de `métrique × zoom` pixels. À reprendre avec l'étiquette de nom
  des objets.
- Le fondu `UI+0xacd` (`UI+0xcc0`) reste non reproduit (pastille opaque).
- Aucune comparaison visuelle : le propriétaire juge l'écran.
