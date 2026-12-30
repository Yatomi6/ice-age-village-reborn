# 163 — pastille « production prête » : les trois pistes, et `h` vaut −88

Lot `pastille-position-5`. Retour du propriétaire (essai du 30 décembre) :
« **c'est toujours bien trop bas** », après trois tours qui n'ont bougé que
`h` (`−22` au lot 154, `−44` au lot 160).

Sources : `~/apks/iav_work/lib/arm64-v8a/libiceage.so` (désassemblage brut
`llvm-objdump`, base Ghidra = ELF + `0x100000`), dump des 20 233 fonctions,
blobs et tables du cache local, et **captures de l'original hors dépôt**
(`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`). Aucune
capture du client n'a été prise : le propriétaire juge l'écran.

## 1. Résumé chiffré

| piste | ce qui a été mesuré | écart obtenu / attendu |
|---|---|---|
| **A** facteur de feuille `+0x254` | feuille de la pastille = `/24` ; `007933ac` initialise `+0x254` à **1,0**, seules les feuilles `/30`, `/36`, `/28` (`006e1844`) et `/46`…`/68` (`006e21f8`) l'écrasent | **0 px** : l'aframe reste `(0, −34)`, les décalages du module 221 restent `(−29, −30)`, `h` n'est pas multiplié |
| **B** ancrage du sprite | `0078c64c` pose le quad en `origine + décalage_fmodule × échelle` (aucun `− w/2`) | **0 px** : le client ancre déjà en coin haut-gauche + décalage, comme l'original |
| **C** ce que mesure `h` | `lignes` = 2 ✔ ; `m_0` / `m_1` viennent d'une **autre** police (`m_1 = −40`) ; `rect.y` n'est **jamais écrit** | **h attendu = −88** (mesuré) contre **−44** obtenu : **44 px** à l'échelle 1, **30,8 px** en boutique |

Le correctif ne touche donc que `BADGE_LABEL_HEIGHT` : `−44` → `−88`.

## 2. Piste A — le facteur de feuille de `/24` vaut 1,0

`0070fa8c` crée le sprite de la pastille (`+0x128`) :

```c
FUN_00457c9c(local_50, &DAT_0165c6d1, 3);      /* 3 octets à 0x165c6d1 = "/24" */
puVar6 = FUN_006e1844(uVar5, local_50, 4);     /* archive /24, entrée 4 -> 24_004 */
```

`00457c9c(dst, src, n)` est une copie de `n` octets (`memcpy`) : les trois
comparaisons de `006e1844` (`FUN_00457c9c(local_98, &DAT_0165cea8, 3)`,
`… &DAT_0165ceb4 …`, `… &DAT_0165c6cd …`) portent donc sur `"/30"`,
`"/36"` et `"/28"` — **jamais sur `"/24"`**. Idem pour `006e21f8`, qui ne
traite que `/46`, `/48`, `/50`, `/52`, `/54`, `/56`, `/58`, `/60`, `/62`,
`/64`, `/66`, `/68`.

Le seul autre écrivain de `sheet+0x254` est le constructeur `007933ac`
(ELF `7933ac`, appelé par `004bfba0` juste après `operator_new(0x368)`) :

```asm
auVar5 = NEON_fmov(0x3f800000, 4)        ; quatre flottants 1,0
*(long *)(param_1 + 0x250) = auVar5._8_8_  ; +0x250 et +0x254 = 1,0
```

Pour la feuille `/24`, `+0x254` reste donc **1,0** :

- `00856964` → `0078bdb4` : `position = pivot + facteur × aframe × échelle`
  = `pivot + 1,0 × (0, −34) × 1,0` → **l'aframe ne change pas** ;
- `0078c64c` : `quad = (décalage_fmodule × échelle)` → le module 221 garde
  `(−29, −30)` et 60 × 61 ;
- `h` n'est jamais multiplié par ce facteur (il ne l'est que par
  `DAT_019ac320 × UI+0x11e50` dans `0070d28c`).

**Écart : 0 px.** La piste A est écartée.

## 3. Piste B — l'ancrage est un coin haut-gauche décalé

`0078bf88` ne fait que choisir l'image puis appeler `0078c64c`. Le corps de
`0078c64c` (ELF `68c64c`, ligne `68bb30` du désassemblage) :

```c
fVar5 = (float)*(char *)(*(long *)(sheet + 0xc8) + fmodule);   /* décalage x */
param_1 = scaleX * fVar5 + param_1;                            /* + */
iVar4  = (int)*(char *)(*(long *)(sheet + 0xd0) + fmodule);    /* décalage y */
param_2 = scaleY * (float)iVar4 + param_2;                     /* + */
FUN_0078c814(param_1, param_2, …);                             /* taille = module × échelle */
```

et `0078c814` garde `fVar20 = param_1`, `fVar19 = param_2` : aucun
`− w/2`. Le point de pose est donc le **coin haut-gauche du module**, décalé
de `(−29, −30)` pour la bulle et `(−18, −19)` pour la pièce — exactement ce
que `compose` fait déjà (`module_placement`), et ce que `research/32` avait
validé. Un centrage aurait de plus décalé **aussi** l'axe horizontal, ce que
le propriétaire n'a jamais signalé.

**Écart : 0 px.** La piste B est écartée.

## 4. Piste C — `h` : `m_1 = −40`, et `rect.y` n'est pas lisible

### 4.1 `lignes` est bien le nombre de lignes

`0078a11c` remplit `font+0x98` avec `rec[0]` et `font+0x1f0` avec
`*(u16 *)(rec + 2)`, les enregistrements d'index de 4 octets commençant à
l'octet **6728** du blob `1_000` (compte `u16` = 312 à 6726) :

```
03 00 00 00  02 00 03 00  02 00 05 00  02 00 07 00 …   -> lignes = 2, base = 2p + 1
```

`1 < 2` est vrai pour tous les glyphes ordinaires → `m_dernière = y(k = 1)`
(lot 160 : confirmé).

### 4.2 `m_0` / `m_1` viennent d'une **autre** police

`0070bdd0` lit `m_0` et `m_1` avec `006660c8(def)` (famille) et
`00665f6c(def)` (taille) — la police **de la définition**, pas celle de
l'étiquette (`def+0xb8` + `def+0x12c`). Pour `ani_sloth`, `21_001` donne
`v12c = 100`, `v12e = 0` (étiquette) et `v130 = 8`, `v132 = 4` (valeur).
Métriques `y(k = 0) = 0` dans **toutes** les tables ; `y(k = 1)` des huit
polices latines du cache, décodées ici (section des métriques = compte `u16`
puis 6 octets par entrée, section d'index = compte `u16` puis 4 octets) :

| police | `k = 1` (modal) | min | police | `k = 1` (modal) | min |
|---|---|---|---|---|---|
| `1_000` | −22 | −25 | `1_004` | −11 | −11 |
| `1_001` | −25 | −30 | `1_005` | −21 | −24 |
| `1_002` | −28 | −29 | `1_006` | −23 | −24 |
| **`1_003`** | **−40** | −41 | `1_009` | −8 | −9 |

`−40` est le minimum atteignable ; c'est la borne basse que le lot 160 avait
déjà écrite (« h reste entre −30 et −62 »). Le lot 160 prenait `m_1 =
m_dernière = −22` (`h = −44`) : c'est faux, les deux candidats ne viennent pas
de la même police.

```text
m_dernière = −22,  m_0 = 0,  m_1 = −40
h = min(rect.y, −22 + 0, −22 − 40) = min(rect.y, −22, −62) = −62
```

### 4.3 Le premier candidat n'existe pas : `rect.y` est une pile non initialisée

ELF `68bab0` (`0078baac`) :

```asm
68bab0  ldr  x8, [x0, #0x200]
68bab4  cbz  x8, 0x68bb2c        ; retour sans écrire ni param_4[0] ni param_4[1]
```

La table de plages `font+0x200` n'est construite par `0078a11c` que si
`*(char *)(font + 0x2c1) < 0`. L'en-tête des polices du cache est
`0x28090d39` (`+0x2c0`) → `+0x2c1 = 0x0d > 0` : la table n'est **jamais**
allouée (`007933ac` met `+0x1b0`…`+0x247` à zéro, donc `+0x200 = 0`).

Le désassemblage brut de `0070bdd0` ne contient, pour ce rectangle, que
`add x3, sp, #0x60` (ELF `60c0dc`, l'argument de `0078baac`) et
`ldr w8, [sp, #0x64]` (ELF `60c39c`, le `csel` du minimum) : **`sp + 0x64`
n'est écrit nulle part avant d'être lu**. `h = min(pile, −22, −62)`.

**La valeur que le jeu obtient ne se déduit donc pas du binaire ; elle se
mesure sur l'original.** C'est ce que fait le §5.

## 5. Mesure sur les captures de l'original

`screenshot-2026-12-26_22-03-58` (1168 × 730), habitat « plateforme du
zèbre » et sa bulle bleue :

| grandeur | valeur |
|---|---|
| canevas du jeu | 960 × 600 (la bulle, module 221 de 60 px, mesure **73 px** sur la capture : 1168 / 960 = 1,2167) |
| centre de la pièce (donc le point de pose) | `y ≈ 251` |
| coin bas de l'empreinte (pied de la plateforme) | `y ≈ 380` |
| écart | **129 px de capture = 106 px de canevas** |
| dans le repère du client (640 / 600) | **113 px** |

```text
34 (aframe) + |h| = 113   ->   h = -79
```

(avec le pivot au bord du **dessus** de la plateforme : `h = −95` ; la valeur
retenue **−88** tombe entre les deux, et c'est aussi le double de la valeur
du lot 160).

### 5.1 Contrôle indépendant, par masques de couleur

Reprise de la même capture par script (PPM, masque `b > 235 ∧ 170 < g < 215 ∧
30 < r < 100` pour l'anneau bleu, `r > 150 ∧ b < 120` pour la pièce ; coordonnées
ramenées au canevas 960 × 600, `× 960 / 1168`) :

| pastille (anneau bleu, canevas) | centre de la pièce (canevas) |
|---|---|
| `(602,115)-(646,150)` | `(622,3 ; 136,2)` |
| `(422,140)-(466,175)` | `(442,2 ; 160,6)` |
| `(511,144)-(556,178)` | `(532,4 ; 164,2)` |
| `(332,151)-(376,187)` | `(352,6 ; 172,0)` |
| `(602,189)-(646,225)` | `(622,3 ; 209,9)` |
| `(511,245)-(556,279)` | `(532,5 ; 265,5)` |
| `(489,379)-(533,414)` | `(509,6 ; 399,7)` |
| `(376,399)-(420,435)` | `(397,5 ; 420,1)` |

Le centroïde de la pièce de la pastille mesurée (`622,3 ; 209,9`) tombe 5 px
plus bas que le milieu de son anneau (`207`) : le relevé du §5 prenait le
milieu de l'anneau. Le **pied** de la plateforme, lui, n'a pas de bord net :
la colonne `x = 623` passe du tambour peint au sol de neige entre `y = 331` et
`y = 337` selon la colonne voisine.

Bornes de `|h|` sur ce même relevé (le point de pose est le centre de la
pièce) :

```text
pied au bord de l'anneau (y = 312)  ->  109 - 34 =  75
pied au bas du tambour  (y = 337)   ->  136 - 34 = 102
```

La valeur retenue `|h| = 88` tombe **au milieu de la plage mesurable**
(75 à 102), soit 114 px de canevas — et non à mi-chemin de deux lectures
arbitraires. La largeur de la plage (`±13 px` de canevas) est la précision
réelle de cette méthode : le pied de l'empreinte est peint, pas vectoriel.

| | lot 160 (`h = −44`) | ce lot (`h = −88`) |
|---|---|---|
| point de la pastille, échelle 1 | `[320, 402]` | `[320, 358]` |
| bulle 60 × 61 (origine) | `[291, 372]` | `[291, 328]` |
| pièce 39 × 38 (origine) | `[302, 383]` | `[302, 339]` |
| point en boutique (`× 0,7`) | `[320, 415,2]` | `[320, 384,4]` |
| point à zoom caméra 2,2 | `[320, 349,2]` | `[320, 252,4]` |

Écart : **44 px** à l'échelle 1, **30,8 px** en boutique, `44 × zoom` en zoom
caméra — vertical seulement.

## 6. Fichiers touchés

- `crates/reborn-app/src/loading/village.rs` :
  - `VALUE_METRIC_Y = -40.` (nouvelle constante, métrique `k = 1` de la
    police de la définition) ;
  - `BADGE_LABEL_HEIGHT = -88.` avec la démonstration des trois candidats,
    la preuve que `rect.y` n'est pas écrit, et la mesure de la §5 ;
  - tests `the_label_height_is_the_last_line_plus_the_second_metric`
    (`-22`, `-62`, `-88`, et la mesure 113 ± 9) et
    `the_ready_badge_rises_by_the_label_height_at_the_world_scale`
    (`[320, 358]`, 61,6 px en boutique, 193,6 px à zoom 2,2).
- `research/163-pastille-position-5.md`, ce fichier ;
  `docs/progress/relais-pastille-position-5.md`.

**Non modifié** : l'aframe `(0, −34)`, l'ancrage des modules, le point de
pose (`0073c23c`), `quest::SCALE`, `walkers.rs`, `hud.rs`.

## 7. Commandes

```bash
python3 tools/cases.py --addr 0x70fa8c --show            # "/24" index 4
python3 tools/cases.py --addr 0x7933ac --show            # +0x254 = 1,0
python3 tools/cases.py --addr 0x6e1844 --show --lines 120 # noms /30, /36, /28
/usr/bin/llvm-objdump -d --start-address=0x60bdd0 --stop-address=0x60c3d8 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so | grep 'sp, #0x6'
/usr/bin/llvm-objdump -d --start-address=0x68baac --stop-address=0x68bb40 …
/usr/bin/llvm-objdump -d --start-address=0x68c64c --stop-address=0x68c814 …
# décodage des huit polices 1_0xx (métriques / index) hors dépôt
cargo test --locked -p reborn-app loading::village
```

## 8. Ce qui reste ouvert

- **`rect.y` est une pile non initialisée** dans l'original : les deux
  candidats lisibles bornent `h` à `−62` ; la valeur mesurée (`−79` à `−95`)
  n'est atteignable que par ce créneau. Si le propriétaire voit la pastille
  maintenant trop haute, la borne des métriques est `−62`.
- La police exacte de `006660c8(def)` n'est pas établie (`−40` retenu : le
  minimum des huit tables) ; la table code → glyphe (`font+0x230`) des blobs
  de police est **vide** (compte `u16` nul à l'octet 10474), donc le glyphe
  de `def+0x12e + 2` n'est pas résolu.
- Le fondu `UI+0xacd` de `0070d28c` reste non reproduit.
