# 160 — pastille « production prête » : `h` vaut −44, pas −22

Lot `pastille-position-4`. Retour du propriétaire (essai du 30 décembre) :
« **c'est toujours trop bas** », après que le lot [154](154-pastille-position-3.md)
a appliqué `h = −22` (la métrique `y` `k = 1` d'un glyphe latin de la police de
l'étiquette).

Toutes les valeurs viennent du binaire privé (`~/apks/iav_work/lib/arm64-v8a/
libiceage.so`, désassemblé par `llvm-objdump`, base Ghidra = ELF + `0x100000`),
de la table `21_001` et des blobs du cache local. Aucune capture.

## 1. Le décalage, en une ligne

`h = [objet+0x350]` **vaut −44 px de police** (deux hauteurs de ligne) et non
−22 : `0070bdd0` prend le minimum de trois candidats, et son troisième candidat
`m_dernière + m_1` utilise `m_dernière` au créneau **`k = 1`**, pas `k = 0`.

| | lot 154 (`h = −22`) | ce lot (`h = −44`) |
|---|---|---|
| point de la pastille, échelle 1 | `[320, 424]` | `[320, 402]` |
| bulle 60 × 61 (origine) | `[291, 394]` | `[291, 372]` |
| pièce 39 × 38 (origine) | `[302, 405]` | `[302, 383]` |
| point en boutique (`× 0,7`) | `[320, 430,6]` | `[320, 415,2]` |
| point à zoom caméra 2,2 | `[320, 397,6]` | `[320, 349,2]` |

Soit **22 px de plus** à l'échelle 1 (15,4 px en boutique, `22 × zoom` en zoom
caméra). La pastille se pose donc à `34 + 44 = 78` px au-dessus du point de
pose à l'échelle 1, contre `34 + 22 = 56` px au lot 154.

## 2. Ce que fait `0070bdd0` (fin) — les trois candidats

`0070bdd0` (lignes `0070c068`–`0070c470`) écrit `*(float *)(objet + 0x350)` :

```c
/* rect du glyphe du sprite +0x110 : 0078baac(sprite, glyphe, 0, rect, 0) */
local_6c = rect[1];

/* m_0 et m_1 : glyphe de def+0x132 (00666220), police def+0xd0 / def+0x130 */
iVar6 = 0078b8e8(font_D, glyphe_D, 0);
iVar7 = 0078b8e8(font_D, glyphe_D, 1);

/* m_dernière : glyphe def+0x12e + 2, police de l'étiquette (def+0xb8) */
iVar8 = 0078b638(font_L, glyphe_L);          /* nombre de lignes           */
iVar8 = 0078b8e8(font_L, glyphe_L, 1 < iVar8);

iVar1 = iVar8 + iVar6;  if (local_6c <= iVar1) iVar1 = local_6c;
iVar6 = iVar8 + iVar7;  if (iVar1 <= iVar6)    iVar6  = iVar1;
*(float *)(objet + 0x350) = (float)iVar6;
```

`0078b8e8(font, glyphe, k)` (ELF `68b8e8`) :

```asm
68b8e8  ldr   x8, [x0, #0x1f0]      ; table d'index des glyphes
68b8f0  ldrsh x8, [x8, w1, sxtw #1] ; x8 = table_1f0[glyphe]   (w1 = glyphe)
68b8f4  ldrb  w9, [x0, #0x2c1]      ; drapeau : 0x0d → bit 2 levé
68b8f8  add   x8, x8, w2, sxtw      ; x8 += k                    (w2 = k)
68b918  ldrsh w8, [x9, x8, lsl #1]  ; métrique signée 0x210[x8]
68b91c  ldr   s1, [x0, #0x254]
68b924  fmul  s0, s0, s1
68b928  fcvtms w0, s0               ; troncature
```

`k` est donc bien un **créneau** dans l'enregistrement du glyphe (`base + k`), et
la constance `0x2c1 = 0x0d` (en-tête `0x28090d39`) confirme la table `u16`
signée de `font+0x210`.

## 3. Pourquoi `k = 1` : `lignes` vaut 2

`0078b638` (ELF `78b638`) est une lecture d'octet :

```c
return *(undefined1 *)(*(long *)(font + 0x98) + glyphe);
```

`font+0x98` est rempli par `0078a11c` (ELF `78a11c`), section d'index :
`count u16`, puis des enregistrements **`[u8 lignes, u16 base]`** (4 octets,
`0x2c1` négatif → 5 octets, ce n'est pas le cas ici), puis `u16 + 0x58 ×
count×4` (les boîtes englobantes des glyphes).

```c
*(undefined1 *)(*(long *)(param_1 + 0x98) + lVar9) = *(undefined1 *)(param_3 + iVar11);
*(undefined2 *)(*(long *)(param_1 + 0x1f0) + lVar9 * 2) = *(undefined2 *)(param_3 + iVar11 + 2);
```

Décodage du blob `blobs/1_000.bin` (police de l'étiquette : `def+0xb8` famille,
`def+0x12c` = 100 → `006e1f58` = `100 % 100 = 0` + `(46 × 100 − 4600) / 2` = créneau 0
de l'archive 46) :

| section | octet | contenu |
|---|---|---|
| `00789b74` métriques | **2146** | 763 × `[u8, u16 x, u16 y, u8]` (6 o.) |
| `0078a11c` index | **6726** | 312 × `[u8 lignes, u16 base]` (4 o.) |
| tableau `+0x58` | **7976** | 312 × 4 `u16` (boîtes), fin à 10472 |
| images | **10472** | en-tête `0x4444` à 10476 |

Premier octet des enregistrements d'index : **3** pour le glyphe 0, **2** pour
tous les glyphes ordinaires (0 et 4 pour quelques-uns). Donc `lignes = 2`,
`1 < 2` est **vrai**, et `m_dernière = 0078b8e8(font_L, glyphe_L, 1)`.

Métriques `y` de ces enregistrements (`base = 2p + 1`, sauf p = 0) :

| glyphe (position) | `k = 0` | `k = 1` |
|---|---|---|
| 3 | 0 | −22 |
| 5 | 0 | −22 |
| 6 | 0 | −24 |
| 7 | 0 | −22 |
| 8 | 0 | −22 |

Sur 312 glyphes : `y(k = 0) = 0` pour **311** d'entre eux, `y(k = 1) = −22` pour
**175** (le reste : −17 × 91, −24 × 7, −25 × 6, −23 × 5, −21 × 5, …). Le lot 154
avait retenu −22 pour `m_1` — c'est bien la valeur modale — mais il croyait
`m_dernière = y(k = 0) = 0`.

## 4. Le calcul

```
m_dernière = y(k = 1) = -22
m_0        = y(k = 0) = 0
m_1        = y(k = 1) = -22
rect.y     = position dans l'atlas (0078baac, font+0x1f8, positive)

h = min(rect.y, -22 + 0, -22 + (-22)) = min(rect.y, -22, -44) = -44
```

`rect.y` est la position du glyphe **dans l'atlas** du feuillet (`font+0x1f8`,
deux `i16` par glyphe `[x, y, w, h]`, × `font+0x254`), donc toujours positive :
elle ne l'emporte jamais (c'est aussi ce que dit le lot 154).

**h = −44 px de police**, soit deux hauteurs de ligne : `-34` (aframe) + `-44`
(hauteur) = **78 px** au-dessus du point de pose à l'échelle 1, 54,6 px en
boutique, `78 × zoom` en zoom caméra.

## 5. Pistes écartées

1. **`h` ≠ −22** : c'est la cause, et pas par le glyphe : par le **créneau**.
   Le glyphe exact (`def+0x132` = 4 pour `ani_sloth`, `def+0x12e + 2` = 2)
   change la valeur de `m_1` (−22 → −25 pour le glyphe 4, +13 pour le glyphe 2)
   mais c'est le créneau `k = 1` de `m_dernière` qui double le terme.
2. **Aucun second `fadd` dans `0070d28c`** : le désassemblage brut de
   l'ELF `60d28c`–`60d3fb` ne contient qu'un seul `fadd` (`60d350`,
   `fadd s1, s9, s0`), suivi de `mov v0.16b, v8.16b` pour l'abscisse. Le terme
   est `y' = y_projeté + [objet+0x350] × [monde+0x38] × [UI+0x11e50]`,
   point. La hauteur du module 221 (60 × 61) n'entre pas dans ce calcul : elle
   est posée par les offsets du fmodule (`−29, −30`), déjà appliqués par
   `compose`.
3. **L'ancrage du sprite** : le client pose la bulle comme l'original — le
   module 221 est dessiné à `(−29, −30)` du point (`compose`, `module_placement`,
   validé en `research/32`). Pas de demi-hauteur à ajouter.
4. **Le texte du nom** n'est pas dessiné par le client ; sa position, elle, est
   déjà calculée par `0070c830` (sprite `+0x328`…`+0x340`, `DAT × zoom`).

## 6. Ce que le lot change

`crates/reborn-app/src/loading/village.rs` :

- `LABEL_METRIC_Y = -22.` : la métrique `y` du créneau `k = 1`, avec la
  provenance (blob `1_000`, sections 2146 / 6726) ;
- `BADGE_LABEL_HEIGHT = 2. * LABEL_METRIC_Y` = **−44** : `m_dernière + m_1`
  avec `m_dernière = y(k = 1)` (le nombre de lignes de `0078b638` vaut 2) ;
- la documentation de `badge_point` porte le relevé du désassemblage brut
  (un seul `fadd`) ;
- test `the_label_height_is_the_last_line_plus_the_second_metric` (les trois
  candidats du `min`, `-22 + 0` et `-22 + (-22)`), et
  `the_ready_badge_rises_by_the_label_height_at_the_world_scale` mis à jour
  (`[320, 402]`, 30,8 px en boutique, 96,8 px à zoom 2,2).

**Non modifié** : l'aframe `(0, −34)`, le point de pose (`project(x + height,
y + width)`, `0073c23c`) et `walkers.rs`.

## 7. Ce qui reste non vérifié

- Aucune comparaison visuelle : le propriétaire juge l'écran.
- Les tables `+0x230` (code → glyphe) et `+0xf8` / `+0x118` (codes et drapeaux
  des glyphes) sont **vides** à leur place attendue dans les blobs `1_00x` du
  cache (compteur 0 juste avant le bloc d'images à `0x4444`) : le glyphe
  **emballé** rendu par `0078b9a0` n'est donc pas résolu. −22 reste la valeur
  modale du créneau `k = 1` (175 / 312 glyphes).
- La police de `m_0` / `m_1` (`def+0xd0`, taille `def+0x130` = 8 pour
  `ani_sloth`, créneau 8) : `1_008` est une ressource vide de 63 octets. La
  famille exacte de `def+0xd0` n'est pas établie ; toutes les polices latines
  décodées ont `y(k = 0) = 0` et `y(k = 1)` entre −8 et −40, ce qui laisse
  `h = m_dernière + m_1` entre −30 et −62.
- Le fondu `UI+0xacd` de `0070d28c`.

## 8. Commandes

```bash
/usr/bin/llvm-objdump -d --start-address=0x60d28c --stop-address=0x60d420 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so     # 0070d28c : un seul fadd
/usr/bin/llvm-objdump -d --start-address=0x68b8e8 --stop-address=0x68b930 …  # 0078b8e8
python3 tools/cases.py --addr 0x70bdd0 --show --lines 300
python3 tools/cases.py --addr 0x78b638 --show
python3 tools/cases.py --addr 0x78a11c --show --lines 330
# décodage du blob 1_000 (sections 2146 / 6726 / 7976), hors dépôt
cargo test --locked -p reborn-app loading::village
```
