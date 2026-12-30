# 110 — V3 : bornes projetées de `ld_water` pendant le zoom P55

Suite de [90](90-ocean.md), [91-couches.md](91-couches.md) et
[91-camera.md](91-camera.md). Calcul seul, aucune capture. `libiceage.so`
ARM64, adresses Ghidra (ELF + `0x100000`).

## 1. Position monde de l'entrée

| Étape | Source | Valeur |
|---|---|---|
| Ligne de carte | `amz/start.data` ligne 505 | `ld_water 16 -24 0 0 0 -1` |
| Bornes de la carte | `start.data` ligne 1 | `0 0 11000 11000` → décalage nul |
| Modèle `21_001` | jointure par nom | `type 2`, `sous-type 5`, sprite **606**, anim 0, `w = 5`, `h = 5` |
| Décalage de taille | `0073d0ec` (+288 = `+13c`, +28c = `+13a`) | `+0x288 = 5`, `+0x28c = 5` |
| Projection isométrique | `0073c23c`, `0065bfe4`, `0065c014` | `(16+5 − (−24+5)) × 24`, `(16+5 + −24+5) × 12` |

Monde : **`(960, 24)`**.

## 2. Chaîne de projection à l'écran

- `00869bcc` : `écran = (monde − caméra) × zoom + ancre`. L'ancre est
  `cam[0x14]`, soit la demi-largeur d'écran : la ligne 230278 du dump
  inverse la formule par `cam.x + (x − DAT_01986960/2) / DAT_019ac320`.
- `UI+0x11e50` vaut **1,0** partout : seules deux écritures existent dans le
  dump (lignes 240570 et 283307, `0x3f800000`), aucune autre valeur. Le
  facteur d'échelle du canevas n'entre donc pas dans la projection : le
  canevas de référence 955 × 522 donne `1170 × 640`, ancre `(585, 320)`.
- Échelle de l'entrée : `004c78b8` (scène) `0,5` × facteur du sprite
  `006e21f8("/58", 6)` = `0,5` (branche `01986044 = 1`) `× 2,0`
  (`0x40000000`) = **`zoom`**.
- Les deltas d'image de la frame 0 de `58_006` (animation 0, 16 aframes,
  aframe 0 → frame 0, 49 fmodules) s'étendent de `(−510, −109)` à
  `(498, 143)` px d'atlas. La boîte `bounds` de la frame
  (`−510, −109, 1008 × 252`) est exactement cette union.

## 3. Bornes à l'écran (référence 1170 × 640)

`Passage::sample` : attente 1000 ms, puis zoom linéaire 1 → 2,2 sur
1000 ms (`007367f0` : `a·t + c·(1−t)`, `00869948` pose `[0xf]` = zoom
demandé et `[0x10]` = zoom courant, donc départ = zoom courant).
Caméra `(−56, 147)` (`004c51dc`, `01658680`).

| t (ms depuis le début du passage) | zoom | gauche | droite | haut | bas | visible |
|---|---|---|---|---|---|---|
| 0 – 1000 (attente) | 1,000 | 1091,0 | 2099,0 | 88,0 | 340,0 | **79 px de large** |
| 1080 | 1,096 | 1139,6 | 2224,2 | 59,2 | 344,0 | 30 px |
| 1130 | 1,156 | 1170,0 | 2335,4 | 51,8 | 343,1 | **sortie** |
| 1500 | 1,600 | 1394,6 | 2890,6 | −35,2 | 361,8 | non |
| 2000 | 2,200 | 1698,2 | 3915,8 | −190,4 | 364,0 | non |

Le bord gauche franchit le bord droit du canevas quand
`506·z + 585 = 1170`, soit **z = 1,156**, c'est-à-dire **130 ms** après le
début de l'interpolation. L'entrée est donc à l'écran pendant **toute
l'attente de 1000 ms** et la première fraction du zoom ; elle est
entièrement sortie pour le reste.

Le test `water_bounds_leave_the_reference_canvas_during_the_zoom`
(`crates/reborn-app/src/loading/village.rs`) fixe ces quatre bornes et
l'instant de sortie.

## 4. Les autres entrées d'eau à l'écran au zoom 1

Même chaîne, facteur `1,33` (groupe /58 indices hors 6) pour le sprite 600 :

| Entrée | sprite | x | y |
|---|---|---|---|
| `ld_water_r` | 600 | −157 .. 82 | 387 .. 512 |
| `ld_water_t` | 600 | −201 .. 36 | 93 .. 224 |
| `ld_water_t_r` | 600 | −81 .. 34 | 165 .. 296 |
| `ld_water_t_r` | 600 | −81 .. 34 | 285 .. 416 |
| `ld_water_tr_corner` | 600 | −78 .. 30 | 261 .. 343 |
| `ld_water_l` | 600 | 944 .. 1210 | 43 .. 189 |
| `ld_water_b_l` | 600 | 934 .. 1090 | 121 .. 288 |
| `ld_water_b` | 600 | 977 .. 1202 | 223 .. 344 |
| `ld_water_t_l` | 600 | 1069 .. 1413 | 29 .. 136 |
| `ld_water_b_r` | 600 | 1086 .. 1403 | 289 .. 370 |

Douze objets seulement tombent dans le canevas au zoom 1, dont dix de la
famille `ld_water*` et `fun_stonedrawingwall` (sprite 200). Au zoom 2,2 il
ne reste que ce dernier : la vue finale du tutoriel est le carré de neige
autour des deux parcelles (`(0,0)` et `(7,0)`).

## 5. Conclusion

- **La table de carte du profil neuf est hors de cause** : `start.data`
  est le seul fichier du cache à porter l'entrée `ld_water` exacte, sa
  ligne et les bornes de la carte donnent `(960, 24)` sans décalage, et la
  jointure `21_001` donne le sprite 606 déjà établi.
- **Aucune condition de visibilité ne l'exclut** : `0073bc40` (filtre
  `0073bc64`) contourne le test d'écran (`±400` et `±700` fois
  `DAT_019ac320 × UI+0x11e50`) dès que `+0x141` est non nul. `0066545c`
  écrit 0 puis 1 sous une condition dont les opérandes sont les registres
  laissés par `00475988`, qui ne renvoie rien (`void`) : le résultat n'est
  pas un test de nom exploitable, et dans tous les cas `+0x141` est le
  marqueur déjà établi pour `ld_water`.
  `00551f60` ne saute que `panorama`, `ld_fish*`, `ld_ice*`, `dino_tree*`,
  `rocks*`, `river*` et seulement sous `param_5` non nul ou le drapeau
  `+0x1204f` ; le mode du dessin direct est 0 (`91-couches`). Le chemin de
  dessin `0073be98`–`0073c094` n'est pas décompilé (trou entre
  `FUN_0073bdf4` et `FUN_0073c1b0`) : rien n'y montre de rejet non plus.
- **Le seul maillon non établi est l'état de la caméra au début du nœud
  P55.** `00869888` recopie le centre courant dans `[2],[3]` et
  `00869948` recopie le zoom courant `[0xe]` dans `[0x10]` : l'interpolation
  part de la caméra **courante**, pas de la cible. Le client force les
  deux au point visé (`Pan::new(CENTER)`, `last_zoom = 1,0`). Le
  constructeur de caméra `0086974c(x, y, zoom)` n'a **aucun appelant**
  dans le dump : ses arguments restent inconnus.

Conséquence : avec la caméra à `(−56, 147)` et le zoom 1, l'eau occupe
79 px de large sur 1170 au bord droit ; il suffirait d'un centre de caméra
de `x < −135` (ou d'un zoom initial ≥ 1,16) pour que l'entrée reste hors
écran. C'est donc un défaut de **caméra de départ**, pas de dessin de
l'eau : aucune modification du sprite n'est sourcée, aucune n'est faite.
