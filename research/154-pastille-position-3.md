# 154 — pastille « production prête » : le point de pose et la hauteur `h`

Lot `pastille-position-3`. Le propriétaire (essai du 30 décembre) : « **la bulle
est toujours trop basse**, peut-être que **le point de pose de l'habitat est mal
estimé aussi** ». Le lot [150](150-pastille-position-2.md) avait chiffré
l'écart (`h × DAT_019ac320 × zoom`, vertical) sans le résoudre.

Toutes les valeurs viennent du binaire privé (`~/apks/iav_work/lib/arm64-v8a/
libiceage.so`, désassemblé par `llvm-objdump`, base Ghidra = ELF + `0x100000`),
de la table `21_001` et des blobs du cache local. Aucune capture.

## 1. Le point de pose : le coin bas de l'empreinte, déjà correct

`0073c23c` (ELF `63c23c`) écrit le point monde de l'objet :

```c
*(short *)(objet + 0xe0) = (short)case_x;      /* +0xe2 = case_y */
fVar2 = case_x + [+0x288];  fVar3 = case_y + [+0x28c];
+0x240 = 0065bfe4(fVar2, fVar3);    /* (x − y) × 24 */
+0x244 = 0065c014(fVar2, fVar3);    /* (x + y) × 12 */
```

L'empreinte `+0x288/+0x28c` :

| écrivain | +0x288 | +0x28c |
|---|---|---|
| `0073d0ec` (bâtiments de carte, `+0xf1 == 0`) | `modèle+0x13c` (**`height`**) | `modèle+0x13a` (**`width`**) |
| `00714304` (aperçu du panneau, `+0xf1 == 0`) | `modèle+0x13c` | `modèle+0x13a` |
| `0073b304` (acteur, sans modèle) | `1` | `1` |

L'habitat **arrivé** (`00709928`, vtable `01933b30`) passe par
`004bac50 … → 0049814c` (création) puis `0073c23c(objet, case)` : même
formule. L'aperçu `00714304` est posé de la même façon par `004d5a1c`
(`0073c23c(plVar15, iVar7, iVar9)` après `00714304`).

Le client (`prepare`, désormais `pose_world`) fait `project(x + model.height,
y + model.width)` : **identique au binaire**. Le relevé de `21_001` pour
`ani_sloth` donne `width = 4, height = 4` (339 modèles 4 × 4, 108 en 1 × 1).

Conséquence chiffrée à l'échelle monde 1 :

- `project(case)` → `project(case + (4, 4))` = **+96 px en `y`**, 0 en `x`
  (`project(4,7) = [-72, 132]`, `project(8,11) = [-72, 228]`) ;
- `project(case)` → `project(case + (1, 1))` = **+24 px en `y`** : c'est
  l'écart des acteurs (empreinte 1 × 1), déjà appliqué par `walkers::teleport`
  (lot `v1-positions`, Sid et Manny validés) ;
- la pastille (`0070d28c`) appelle **`0073c1b0` sur le même objet** que le
  corps (`0071025c`) : elle partage son point, il n'y a donc **aucun** écart
  de pose entre la bulle et l'habitat. **Le point de pose n'est pas la cause du
  « trop bas ».**

## 2. Le signe de `h` : négatif, la pastille doit monter

`h = [objet+0x350]` est écrit par `0070bdd0` (fin) :

```c
0078baac(sprite_du_corps, glyphe, 0, &rect, 0);   /* local_6c = rect.y      */
m0      = 0078b8e8(font, glyphe, 0);              /* métrique y, ligne 1    */
m1      = 0078b8e8(font, glyphe, 1);              /* métrique y, ligne 2    */
lignes  = 0078b638(font, glyphe);                 /* nombre de lignes       */
m_last  = 0078b8e8(font, glyphe, 1 < lignes);
iVar1   = m_last + m0;   if (local_6c <= iVar1) iVar1 = local_6c;
iVar6   = m_last + m1;   if (iVar1 <= iVar6)    iVar6  = iVar1;
*(float *)(objet + 0x350) = (float)iVar6;
```

`0078b8e8` (ELF `68b8e8`) rend `trunc(métrique × font+0x254)` et lit, drapeau
`0x2c1` bit 2 levé (c'est le cas : l'en-tête du blob porte `0x28090d39`, donc
`0x2c1 = 0x0d`), la table `u16` **signée** `font+0x210`, indexée par
`font+0x1f0[glyphe] + k` :

```asm
68b8e8  ldr  x8, [x0, #0x1f0]         ; index du glyphe
68b8f0  ldrsh x8, [x8, w1, sxtw #1]
68b8fc  tbnz w9, #0x2, 0x68b914       ; 0x2c1 bit 2 → table u16
68b914  ldr  x9, [x0, #0x210]
68b918  ldrsh w8, [x9, x8, lsl #1]    ; métrique signée
68b91c  ldr  s1, [x0, #0x254]
68b924  fmul s0, s0, s1
68b928  fcvtms w0, s0
```

## 3. La valeur de `h` : hauteur de ligne de la police, décodée du blob

Les blobs de police du cache commencent par `df 05` (`0x5df`, le test de
`00788b44`) : `1_000` … `1_006` et `1_009` (1_007 et 1_008 sont des
ressources vides de 63 octets).

La chaîne de lecture est séquentielle : `00788b44` → `00788d1c` (table des
glyphes, enregistrements de taille variable) → `00789b74` (métriques :
`u16` compte puis enregistrements de 6 octets `[u8, u16 x, u16 y, u8]`) →
`0078a11c` (table d'index `0x1f0` : `u16` compte puis enregistrements de 4
octets `[u8, u8, u16 index]`) → `0078a770` → `0078ac2c`.

Repérage dans `blobs/1_000.bin` (les deux sections se suivent) :

- `0078a11c` : offset **6726**, 312 enregistrements (index croissants 0, 3, 5,
  7, … 761) ;
- `00789b74` : offset **2146**, 763 enregistrements (`2146 + 2 + 6 × 763 =
  6726`).

Contrôle du décodage : le premier `u16` de chaque enregistrement est
**l'avance** du glyphe — `i` = 6, `I` = 5, `l` = 6, `W` = 21, `m` = 20,
`@` = 19, `M` = 18, `.` = 5 : les largeurs ASCII attendues. L'alignement est
donc bon.

Le second `u16` est la **métrique `y`**, négative (vers le haut) et constante
par famille : `0` à l'indice `k = 0`, `-22` à `k = 1` pour `1_000` (`-25`
`1_001`, `-28` `1_002`, `-40` `1_003`, `-11` `1_004`, `-21` `1_005`, `-23`
`1_006`, `-8` `1_009`).

Une étiquette d'une ligne (`lignes = 1`, donc `m_last = m0 = 0`) donne
`h = min(rect.y, 0 + 0, 0 + (-22)) = -22` (le `rect.y` du corps, positif, ne
l'emporte pas).

Vérification du signe par un second usage du même terme : `0070ce1c` (texte
« +gain » volant) fait `param_2 + h × DAT_019ac320 × zoom` avec le **même**
`[objet+0x350]` ; un terme positif poserait le texte volant dans le sol.

**Écart chiffré** au pivot de test (`[320, 480]`, échelle 1) :

| | point de la pastille | bulle (module 221, 60 × 61) |
|---|---|---|
| obtenu (lot 150, `h = 0`) | `[320, 446]` | origine `[291, 416]` |
| attendu (`h = -22`) | `[320, 424]` | origine `[291, 394]` |

Soit **22 px plus haut** à l'échelle 1, **15,4 px** en boutique (`× 0,7`), et
`22 × zoom` en zoom caméra. Le lot applique ce terme.

## 4. Reste ouvert

- **Le glyphe exact** : `0070bdd0` lit `0078b9a0(font, [+0x132] + 2, 0)`, qui
  rend un glyphe **emballé** (`u8` de `font+0xf8` + 2 bits de `font+0x118`
  indexés par `font+0x230`) ; l'index de métrique n'est donc pas le glyphe nu.
  La hauteur de ligne, elle, est la même pour tous les glyphes latins testés.
- **La police de l'étiquette** : `00665f6c` rend `+0x130` (8 pour `ani_sloth`,
  400 pour les dinosaures) et `006e1f58` charge la police `taille % 100` — soit
  l'indice 8, dont le blob `1_008` est vide. La correspondance
  indice → blob n'est pas établie ; `-22` est la valeur de la police ASCII de
  base `1_000` (table lue ci-dessus).
- L'étiquette de nom n'est pas dessinée par le client : la pastille flotte
  seule au-dessus de l'habitat.
- Le fondu `UI+0xacd` de `0070d28c`.

## 5. Commandes

```bash
python3 tools/cases.py --addr 0x73c23c --show
python3 tools/cases.py --addr 0x714304 --show
python3 tools/cases.py --addr 0x70bdd0 --show --lines 300
python3 tools/cases.py --addr 0x78baac --show
python3 tools/cases.py --addr 0x78b8e8 --show
python3 tools/cases.py --addr 0x78b8a0 --show
/usr/bin/llvm-objdump -d --start-address=0x68b8e8 --stop-address=0x68b930 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so
python3 tools/appels.py ~/tmp/reborn-exports 0x73c23c
# décodage des blobs de police (sections 00789b74 / 0078a11c) : hors dépôt
cargo test --locked -p reborn-app loading::village
```
