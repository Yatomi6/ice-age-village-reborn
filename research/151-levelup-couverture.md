# 151 — Panneau 0xb : couverture du fond et état des animations

Reprise du lot `levelup-finition` ([146](146-levelup-finition.md)) après le
retour propriétaire du 30 décembre :

> « C'est bon pour les **étincelles**, mais **l'UI ne couvre pas comme il
> faut**, et **il n'y a pas toutes les autres animations**. »

Sources : dump `~/tmp/reborn-exports/all.txt` (`0054313c`, `0055e1c8`,
`0055e500`, `00553e64`, `005f68d0`, `004c135c`, `00497640`), table
`19_011.bin` du cache local (74 fiches), têtes binaire `meta/30_001.bin`,
`meta/24_001.bin`. Aucune capture.

## 1. La couverture : `word[28]` étire le sprite sur le canevas logique

`FUN_0054313c` (ligne 291992) calcule l'échelle d'une fiche avant de dessiner :

```
fVar11 = 1.0; fVar10 = 1.0;
if ((word[28] & 1) != 0) fVar10 = *(float *)(UI + 0x824) / DAT_019860d0;
if ((word[28] >> 1) & 1) fVar11 = *(float *)(UI + 0x828) / DAT_019860d0;
```

`FUN_004c135c` (ligne 248671, fin) pose ces deux champs à chaque chargement de
table :

| Champ | Formule | Valeur (1280 × 720) |
|---|---|---|
| `UI+0x824` | `DAT_01986960 / 960` | `1137 / 960 = 1,184` |
| `UI+0x828` | `DAT_0198695c / 640` | `640 / 640 = 1,0` |

`DAT_01986960` / `DAT_0198695c` sont le canevas logique
(`FUN_00743f98`, ligne 516884 : `DAT_01986960 = largeur * (hauteur_logique /
hauteur)`), ceux que `Hud::draw` calcule déjà (`w`, `640`). `DAT_019860d0` vaut
`1,0` hors profil compact (`004a62…`, ligne 240879 : `0,5` si
`min(dim) < 0x141`, `2,0` si `max(dim) > 0x7ff`) ; `Hud::draw` refuse déjà le
profil bas (`LOW_PROFILE_EDGE`).

Dans `19_011.bin`, **une seule fiche porte ces bits** :

| fiche | rôle | `word[28]` | taille de frame |
|---|---|---|---|
| **0** | fond `30_001` frame 0 (`(480, 319)`) | **3** (`1|2`) | `783 × 591` |
| 9 | planche `28_002` frame 183 | 0 | — |
| 10, 12, 15, 17, 19, 21 | boutons `28_000` | 0 | — |
| 62–72 | étincelles `24_001` | 0 | — |

Le fond est donc le sprite étiré : `783 × (w / 960)` et `591 × (h / 640)`, le
reste du panneau gardant l'échelle logique `1,0` (les enfants reçoivent
seulement le déplacement de leur parent par `0055332c`, déjà reproduit par
`anchor()`).

Conséquence chiffrée sur un écran 16:9 (1920 × 1080, `w = 1137`,
`unit = 1,6887`) :

| | largeur à l'écran | part de l'écran |
|---|---|---|
| avant (fonds à l'échelle 1) | `783 × 1,6887 = 1322 px` | 68,9 % |
| avec l'étirement `0054313c` | `1322 × 1,184 = 1565 px` | 81,5 % |

Sur un canevas 960 × 640 (4:3), le facteur vaut `1,0` : l'étirement est neutre.

### Ce n'est pas un voile ni l'image de P19

- `FUN_005f68d0` (ligne 319217) : le rectangle plein écran `0x66ffffff`
  n'est posé que pour `0x1e`, `0x2c`, `0x39` ; le voile `0xaf110000` couvre
  les cas `0x53+`, `0x12`, `0xc`. Le repérage du panneau « nu » passe par le
  masque `0x10141 >> (id − 0xd)` = `0xd`, `0x13`, `0x14`, `0x1d` (+ `0x5a`).
  **`0xb` tombe dans le groupe `break` : aucun voile, aucune pose** (confirmé
  par [133 §3](133-b4-fond-boutique.md) pour `0x13`).
- P19 (`19_019`) : son image plein écran `26_002` frame 4 (`962 × 640`,
  fiche 0) a `word[10] = 0`, elle n'est peinte par aucune branche
  ([133 §1](133-b4-fond-boutique.md)). Le panneau 0xb n'a pas non plus de
  `26_002` : sa seule surface opaque est `30_001` frame 0.

## 2. Les animations : onze fiches, une seule famille

Après relecture de `004c135c` et `00553e64`, la sémantique exacte est :

1. au chargement (`004c135c`), pour toute fiche de type 1 dont `word[7] >= 0`,
   **`word[6]` (frame) est remis à 0** : le champ devient l'**indice d'aframe**
   dans l'animation ;
2. `00553e64` avance cet indice quand `word[13]` a dépassé
   `aframe.time × 0x28` (40 ms par unité) ;
3. `0054313c` dessine alors avec `FUN_0078bdb4(x, y, …, anim = word[7],
   frame = word[6])`, qui résout `aframes[first_aframe + word[6]].frame`
   (`0078bdb4`, ligne 571296 : `lVar1 = *(short *)(sprite + 0x230 +
   anim * 2) + frame`).

`level_up.rs` fait la même chose en mode direct : `anim_frame()` échantillonne
`aframes` à 40 ms par unité (le test `level_up_anim_frame_loops_at_40ms_per_unit`
et le nouveau `level_up_sparkle_cycle_crosses_the_empty_rest_frame` le
vérifient sur l'anim 2 réelle : `5×8, 24, 22×4, 23×2, 24, 5×40` → cycle
2240 ms, la frame vide 5 étant traversée sans arrêter la boucle).

`word[24]` (mode de fin, `00553e64`) vaut **1** pour les onze fiches → boucle
infinie ; les modes 2 et 3 (arrêt sur une frame / extinction) ne s'appliquent
pas.

### Les onze fiches reçoivent bien leur animation

`19_011.bin` fiches 62 à 72, toutes `sprite 1` (`24_001`), `word[10] = 1` :

| fiche | x, y | anim (`word[7]`) | frame de table |
|---|---|---|---|
| 62 | 644, 138 | 2 | 22 |
| 63 | 85, 289 | 3 | 23 |
| 64 | 543, 474 | 4 | 24 |
| 65 | 365, 206 | 5 | 24 |
| 66 | 257, 139 | 6 | 23 |
| 67 | 395, 398 | 6 | 23 |
| 68 | 581, 209 | 2 | 24 |
| 69 | 294, 474 | 3 | 24 |
| 70 | 418, 400 | 4 | 24 |
| 71 | 529, 469 | 6 | 22 |
| 72 | 661, 424 | 6 | 23 |

Les aframes des anims 2 à 6 ont `x = y = 0` : aucun décalage de frame à
appliquer. Test ajouté : `level_up_every_sparkle_fichier_gets_its_animation`.

### Les autres fiches n'ont pas d'animation dans la source

| fiche | sprite | `word[7]` | animation |
|---|---|---|---|
| 0 fond | `30_001` (0 anim) | −1 | aucune |
| 4–7 titre et chiffres | `36_004` (21 anims dans le sprite) | −1 | aucune |
| 9 planche | `28_002` (0 anim) | −1 | aucune |
| 10, 12, 15, 17, 19, 21 boutons | `28_000` (1 anim dans le sprite) | −1 | aucune |
| 26–32 bordures de récompense | `24_004` | −1 | aucune |

Aucune écriture de `word[7]` pour ces fiches dans `005e0850` cas `0xb`
(ligne 310767) : le cas ne pose que des `word[10]` (visibilité), des `word[6]`
(frames 0x207 / 0xb7) et l'enregistrement de callbacks (`006563b4`).

`word[9] > 0` (fiches 10, 12, 15, 17, 19, 21 et 26–32) crée un **objet
d'interface** par fiche dans `FUN_0055e1c8` (ligne 308380), mais ces objets ne
portent pas d'animation : `word[7] = -1`, donc `00553e64` ne les touche pas ;
`word[20]` (523 pour les bordures, 28/3 pour les boutons) n'est lu par
`0054313c` que dans la branche `param_5 & 1`, et `0055e500` appelle toujours
`0054313c` avec `param_3 = 0` (`005f68d0`, ligne 319512 :
`FUN_0055e500(param_1, uVar7, 0, 0, 0)`).

Conclusion : le panneau 0xb ne porte **que** les onze étincelles comme
animation, plus le fondu d'ouverture de 350 ms. S'il manque des animations à
l'écran, elles ne viennent pas des données de `19_011` — proposition d'entrée
`UNKNOWNS` (l'intégrateur tient le registre) : « animations d'entrée ou de
récompense du panneau 0xb autres que les fiches 62–72 : aucune source dans
`19_011`, `005e0850` cas 0xb, `0054313c` ni `0055e1c8` ».

## 3. Correctif

`crates/reborn-app/src/loading/level_up.rs` :

- nouvelle fonction `stretch(rows, i, width, height)` : `word[28]` bit 0 →
  `width / 960`, bit 1 → `height / 640` (source `0054313c` + `004c135c`), et
  son application dans `LevelUp::draw` pour les pièces `Image` et `Digit` :
  `scale = unit * stretch(...)`. Les offsets de fmodule suivent l'échelle
  comme dans `FUN_0078bdb4`/`0078bf88`, donc le fond reste centré sur son
  ancre (`x = 480 * w / 960`) et s'élargit autour d'elle.
- tests : `level_up_background_stretches_to_the_logical_canvas`,
  `level_up_every_sparkle_fichier_gets_its_animation`,
  `level_up_sparkle_cycle_crosses_the_empty_rest_frame`.

## 4. Limites

- Aucune vérification visuelle de ce lot (consigne) : la couverture est
  calculée sur les bornes `783 × 591` et les facteurs `UI+0x824/0x828`.
- Les textes du panneau ne reçoivent toujours pas `UI+0x81c` : la chaîne de
  `0053f500` ne cite pas `0x81c` ([146 §reste ouvert](146-levelup-finition.md)).
- `table_ratio` (`004bfe7c`) des paquets `24`, `28`, `30`, `36` toujours non
  extrait (U038).
