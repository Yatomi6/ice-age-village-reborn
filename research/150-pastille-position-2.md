# 150 — position de la pastille « production prête », reprise du terme `[objet+0x350]`

Lot `pastille-position-2`. Le lot [149](149-pastille-position.md) a ajouté le
déplacement de l'aframe (`−34 px`, animation `0x2e` de `24_004`). Le
propriétaire (essai du 30 décembre) : « **la pastille n'est toujours pas au bon
endroit.** »

Tout vient du binaire privé (`~/apks/iav_work/lib/arm64-v8a/libiceage.so`,
désassemblé avec `llvm-objdump`, base Ghidra = ELF + `0x100000`) et des tables
du cache local. Aucune vérification visuelle.

## 1. `0070d28c` de bout en bout (ELF `60d28c`)

```asm
60d2a4  ldrb w20, [x19, #0x2a6]      ; drapeau de la pastille
60d2a8  bl   0x60f604                ; 0070f604 : condition (restant, état)
60d2ac  and  w8, w0, #0x1
60d2b0  tbnz w8, #0, 0x60d3e8        ; rien à faire
        ; 60d2b4–60d2e0 : animation 0x5e / 0x41 finie → +0x2a6 = 0
60d304  ldr  x8, [x19, #0x128]       ; sprite de la pastille
60d308  cbz  x8, 0x60d3e8
60d30c  ldrb w8, [x19, #0x2a6]
60d310  cbz  w8, 0x60d3e8
60d314  mov  x0, x19
60d318  bl   0x63c1b0                ; 0073c1b0 → (v0, v1) = (x_projeté, y_projeté)
60d31c  adrp x8, 0x1882000
60d320  ldr  x8, [x8, #0x358]        ; 0x19ac2e8 = le monde
60d324  mov  v8.16b, v0.16b          ; garde x
60d328  mov  v9.16b, v1.16b          ; garde y
60d32c  ldr  s10, [x8, #0x38]        ; DAT_019ac320
60d330  bl   0x386d00                ; 00486d00 : UI
60d334  mov  w8, #0x10000
60d338  movk w8, #0x1e50             ; w8 = 0x11e50
60d33c  ldr  s0, [x0, x8]            ; UI+0x11e50 = zoom
60d340  ldr  s1, [x19, #0x350]       ; [objet+0x350] = hauteur de l'étiquette de nom
60d344  ldr  x0, [x19, #0x128]
60d348  fmul s0, s10, s0             ; DAT × zoom
60d34c  fmul s0, s0, s1              ; × [objet+0x350]
60d350  fadd s1, s9, s0              ; y' = y_projeté + terme  (PLUS, sans négation)
60d354  mov  v0.16b, v8.16b          ; x inchangé
60d358  bl   0x7565dc                ; 008565dc : position du sprite (v0, v1, x0)
60d360  orr  w1, wzr, #0xff ; 008565f4 : alpha 255
60d36c  mov  w1, wzr        ; 0085686c : état 0
60d378  fmov s0, #1.0       ; 008565e4 : échelle 1,0 sur les deux axes
60d380–60d3a4 : couleur +0x250/+0x254/+0x258 (groupe ≠ soit-même)
60d3bc  ldrb w8, [x0, #0xacd] ; fondu UI+0xacd (non reproduit)
```

Trois faits confirmés par l'assembleur, pas par le pseudo-code :

1. **Ordre des termes** : `fmul (DAT × zoom)`, `fmul (× hauteur)`,
   `fadd s1, s9, s0`. Le terme s'ajoute à `y_projeté` **en plus** ; aucune
   négation, donc un terme positif **descend** (l'axe `y` croît vers le bas).
2. **`x` n'est jamais touché** (`mov v0.16b, v8.16b`) : l'écart éventuel est
   purement vertical.
3. **`DAT_019ac320`** est `[monde+0x38]`, c'est-à-dire la **échelle de la
   projection elle-même** : `00869bcc` (ELF `769bcc`) fait
   `(pos − origine) × [monde+0x38] + [monde+0x50]` :

```asm
769bcc  ldp s0, s1, [x1]        ; position monde
769bd0  ldp s2, s3, [x0]        ; origine du monde
769bd4  ldr s4, [x0, #0x38]     ; DAT_019ac320
769bd8  fsub s0, s0, s2
769bdc  fsub s1, s1, s3
769be0  ldp s2, s3, [x0, #0x50] ; ancre écran
769be4  fmul s0, s0, s4
769be8  fmul s1, s4, s1
769bec  fadd s0, s0, s2
769bf0  fadd s1, s3, s1
```

Le terme de la pastille est donc dans la même unité monde → écran que la
projection, multiplié une seconde fois par `UI+0x11e50` (le zoom caméra). Le
produit `DAT_019ac320 × UI+0x11e50` est exactement l'échelle d'affichage de
l'étiquette de nom : `0070c830` pose l'étiquette avec
`FUN_008565e4(DAT_019ac320 × UI+0x11e50)`. La pastille se place donc à
l'**aplomb du bord haut de l'étiquette**, à la même échelle qu'elle.

## 2. Le point : `0073c1b0` et le corps (`0071025c`)

`0073c1b0` (ELF `63c1b0`) projette la paire `[objet+0x240]/[objet+0x244]` par
`00869bcc` (monde `[0x1882358]` → `0x19ac2e8`) :

```asm
63c1bc  ldr x8, [x0, #0x240]
63c1c8  lsr x9, x8, #32
63c1cc  stp w8, w9, [sp, #0x8]
63c1d0  ldr x0, [x0, #0x358]  ; le monde
63c1d4  bl  0x769bcc          ; 00869bcc
```

Le corps (`0071025c`, slot `+0x60`, ELF `61025c`) appelle **la même** fonction
et n'ajoute **rien** :

```asm
610294  mov x0, x19
610298  bl  0x63c1b0          ; même point projeté
61029c  fcvtzs w8, s0
6102a0  fcvtzs w9, s1
6102a4  str w8, [x19, #0x264] ; point entier (tests de clic)
6102a8  str w9, [x19, #0x268]
6102f4  ldr x0, [x19, #0x110]
6102f8  bl  0x75662c          ; 0085662c : blit du sprite du corps
```

**Conclusion** : corps et pastille partagent le même point projeté ; la seule
différence de position est le terme vertical de `0070d28c` (plus le déplacement
d'aframe de chaque sprite, identique dans son principe).

`00856964` → `0078bdb4` (ELF `756964` → `78bdb4`) ajoute le déplacement de
l'aframe : `position = sprite + (−facteur_feuille × aframe × échelle)` sous
`flags & 2 == 0`, soit `pivot − 34` pour l'aframe 157 `(0, −34)` de `24_004`,
facteur 1,0 et échelle 1,0. C'est bien ce que fait le client (lot 149).

## 3. `[objet+0x350]` : non nulle sur le profil neuf, valeur non calculable

- **Écrivain unique** : `0070bdd0`, qui est le **slot `+0x18` de la vtable
  `01933b30`** (relevé dans `.rela.dyn` : `+0x10` = `00709fec` lignes
  d'étiquette, `+0x18` = `0070bdd0`, `+0x60` = `0071025c` corps,
  `+0x80` = `0070d28c` pastille, `+0x90` = `0070d5fc` occupants,
  `+0xd0` = `0070fa8c` création de `+0x128`, `+0xd8` = `0070dbb8`).
- **La garde est satisfaite dès la construction** : le constructeur `00709928`
  appelle `0070fa8c`, qui crée le sprite `+0x128` (ressource `/24`,
  `DAT_0165c6d1`) s'il est nul. `0070bdd0` teste `+0x128 != 0` : sur un profil
  neuf, **la pastille existe, donc la hauteur est mesurée**.
- **Ce qu'elle mesure** (`0070bdd0`, fin) : la hauteur de l'étiquette de nom de
  la définition (`0073b5fc`), dans la police de cette définition
  (`006660c8` = nom de police, `00665f6c` = taille, `006e1f58` = ressource),
  glyphe `0078b9a0` :

```c
0078baac(font, glyphe, 0, &rect, 0);      /* local_6c = rect.y             */
iVar6 = 0078b8e8(font, glyphe, 0);        /* métrique y, ligne 1           */
iVar7 = 0078b8e8(font, glyphe, 1);        /* métrique y, ligne 2           */
iVar8 = 0078b638(font, glyphe) > 1;       /* octet de style du glyphe      */
iVar8 = 0078b8e8(font, glyphe, iVar8);    /* métrique y de la dernière ligne */
iVar1 = iVar8 + iVar6;  if (local_6c <= iVar1) iVar1 = local_6c;
iVar6 = iVar8 + iVar7;  if (iVar1  <= iVar6)  iVar6 = iVar1;
*(float *)(objet + 0x350) = (float)iVar6;
```

- `0078b8e8` (ELF `78b8e8`) lit `font+0xd0` (octets **signés**), indexé par
  `*(short *)(font+0x1f0) + glyphe*2 + k`, et multiplie par l'échelle propre de
  la police `font+0x254`. `0078b8a0` fait de même sur `font+0xc8` pour `x`.
- **Valeur** : les tables `0x98 / 0xb0 / 0xc8 / 0xd0 / 0x1f0 / 0x200 / 0x210 /
  0x254` appartiennent à la ressource de police, absente du cache local
  (`fonts/` n'a que `glyph-map.json`). La hauteur n'est donc **pas** calculable
  ici. Seule une valeur nulle est exclue par le code tant que la police fournit
  ses métriques (`0078b8e8` rend 0 si `font+0x1f0 == 0`, `0078baac` si
  `font+0x200 == 0`).
- **Signe attendu** : négatif (étiquette au-dessus du pivot). La même table, en
  `x`, sert au centrage des lignes (`0070b34c` : `x + DAT×zoom×métrique`, et par
  le miroir `-1 - métrique` quand `+0xf1` est levé : `m = −largeur/2 < 0`). Le
  `min(...)` de `0070bdd0` est un bord **haut**. Ce n'est pas une preuve stricte
  — sans les tables, le signe reste une hypothèse motivée.

## 4. Écart attendu / obtenu

| | point de pose de la pastille | bulle 60 × 61 (module 221) | pièce 39 × 38 (module 79) |
|---|---|---|---|
| **obtenu** (client actuel) | `(x_proj, y_proj − 34)` | origine `(x_proj − 29, y_proj − 64)` | origine `(x_proj − 18, y_proj − 53)` |
| **attendu** (`0070d28c`) | `(x_proj, y_proj − 34 + h·DAT×zoom)` | origine `(x_proj − 29, y_proj − 64 + h·DAT×zoom)` | origine `(x_proj − 18, y_proj − 53 + h·DAT×zoom)` |

- **Écart** : `h·DAT_019ac320·(UI+0x11e50)` pixels, **vertical uniquement**.
  Avec `h < 0` (hypothèse ci-dessus) le client est **trop bas** de
  `|h|·DAT×zoom` px ; avec `h > 0` il est trop haut de la même quantité.
- **Le facteur** : `DAT_019ac320` est l'échelle du monde (`[monde+0x38]`, celle
  de `00869bcc`) et `UI+0x11e50` le zoom caméra. Le client applique déjà ce
  produit pour l'affichage (`world_zoom(stage, zoom)` : `× 0,7` en boutique,
  `× 1` ailleurs). **L'écart grandit donc avec le zoom** et varie avec l'étape
  (30 % plus petit en boutique) : c'est le même facteur que l'échelle de
  l'étiquette de nom (`0070c830`), pas une constante.
- Exemple au point de test du client (`pivot = [320, 480]`, échelle 1) :
  obtenu `[320, 446]`, attendu `[320, 446 + h]`.

## 5. Ce que le lot change

`crates/reborn-app/src/loading/village.rs` :

- `badge_point(pivot, offset, label_height)` : le troisième terme est le terme
  vertical manquant, documenté avec son adresse (`fadd s1, s9, s0`) et son
  échelle (`DAT_019ac320 × UI+0x11e50`). `draw` passe `0.` : la hauteur n'est
  pas démontrable et le client ne dessine pas l'étiquette de nom.
- Test `the_ready_badge_point_moves_vertically_with_the_label_height` : le terme
  ne touche que `y`, positif = descend, négatif = monte.

Aucun décalage n'est inventé : le comportement à l'écran est inchangé par
rapport au lot 149 (`−34 px`), et l'écart restant est chiffré ci-dessus.

## 6. Reste ouvert

- La hauteur `[objet+0x350]` (tables de métriques de la police de l'étiquette) :
  UNKNOWNS proposée dans le relais.
- L'étiquette de nom des habitats n'est pas dessinée par le client : même avec
  la hauteur, la pastille serait seule au-dessus du pivot.
- Le fondu `UI+0xacd` de `0070d28c` (alpha modulé par `UI+0xcc0`), non reproduit.
