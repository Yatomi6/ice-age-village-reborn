# 125 — Position et direction de départ de Manny et Sid

Lot `v1-positions`. Sources : `libiceage.so` ARM64 privé (adresses Ghidra =
ELF + 0x100000), dump `tools/cases.py`, cache privé
`/var/tmp/reborn-p55.qVWSpREh` (textures `46_003`, `46_005`, `start.data`,
`21_000`, `21_001`). Aucune capture, aucune valeur sans source.

## 1. Qui est Manny, qui est Sid

| Acteur `+0x340` | Slot `/46` (`005328a4`) | Archive | Personnage |
| --- | --- | --- | --- |
| 0 | 5 (`case 0`) | `46_005` | **Sid** (paresseux) |
| 1 | 3 (`case 1`) | `46_003` | **Manny** (mammouth) |
| 2 | 4 (`case 2`, inactif) | `46_004` | — |

`006cc45c` construit trois QuestNPC (`0071e1f8`) avec `+0x340 = 0, 1, 2` dans
cet ordre ; `005328a4` affecte les indices 5, 3, 4 et met `+0x354 = 1` pour
les acteurs 0 et 1 seulement. L'archive `46_003` contient le mammouth,
`46_005` le paresseux (images des blobs du cache, frames 0 et 41).

## 2. Cases de départ après 0065d4f0

`006cc798` cherche depuis les origines connues (acteur 0 `(10,7)`, acteur 1
`(4,13)`) avec le masque `0x801`. Sur `start.data`, ces cases portent `0x401`
(bit `0x01` du masque) : `0065d37c` rend l'origine elle-même. Au premier
`0071ee64`, la case `(10,7)` ou `(4,13)` n'est pas franchissable
(`0071f2d8` : bit `0x400`), d'où `0065d4f0` (masque `0x6f0`, surcharge
`0x6f4`, limite 100) puis `0073c23c` :

| Acteur | Origine | Case libre (`0065d4f0`) | Cellule |
| --- | --- | --- | --- |
| 0 Sid | `(10,7)` | **`(10,6)`** (`0x001`) | parcelle libre |
| 1 Manny | `(4,13)` | **`(4,6)`** (`0x802`) | route |

La boîte 14 × 7 du cache (y = 6 : `0x802` en x 0..7, `0x001` en x 8..13 ;
rocher `0x46` en (4,3..5) ; y ≥ 7 : `0x401`) donne le même résultat ;
`first_free` de `reborn-core` relit exactement l'ordre de sonde de
`0065d4f0`. Le test `actors_start_on_their_first_free_cells_and_world`
rejoue cette grille.

## 3. Le monde de 0073c23c : la case augmentée de l'emprise

Assembleur `0073c23c` (`0x63c23c`) :

- `+0xe0 = x`, `+0xe2 = y` ;
- `w8 = +0x288 + x`, `w9 = +0x28c + y`, puis `0065bfe4`/`0065c014`
  (projection `24·(x−y)`, `12·(x+y)`) → `+0x240`/`+0x244`.

Pour un acteur, `0073b144` (appelé par le constructeur `0071b018`) pose
`+0x288 = +0x28c = 1` (`0073b304`), puis appelle le virtuel `+0x48`
(`0073d0ec`). `0073d0ec` ne modifie l'emprise que si `0073b5fc` rend un
modèle ; le nom d'un acteur est vide (`00458174`), donc `0073b5fc` rend 0 et
l'emprise reste 1 × 1. Ainsi `0073c23c` projette **`(x + 1, y + 1)`**, le coin
bas de la case, soit `project(x, y) + (0, 24)` (le même décalage que les
objets fixes, `village.rs` projette déjà `x + model.height`,
`y + model.width`).

Le client posait `project(cell)` : 24 px trop haut. Conséquence visible : les
deux acteurs semblent sur la case au-dessus ; et surtout, avec une cible
`0065c044` = `project(case) + (0, 12)` (centre de la case), le premier pas
partait avec un vecteur faux (horizontal ou vers le bas) au lieu du vecteur
diagonal de la direction. C'est la cause du « sens du déplacement » signalé.

Correctif `walkers.rs` `teleport` : `project(cell + ACTOR_SIZE)`.

## 4. Table direction → écran (repère incliné, y vers le bas)

Déplacement de `0071b508` (assembleur et décompilation) :

| Direction | `0071b70c` (case voisine) | `0071b508` (Δ monde) | Δ écran (`00869bcc`, y bas) |
| --- | --- | --- | --- |
| 1 | `(x−1, y)` | `(−24, −12)` | **haut-gauche** |
| 2 | `(x+1, y)` | `(+24, +12)` | **bas-droite** |
| 3 | `(x, y+1)` | `(−24, +12)` | **bas-gauche** |
| 4 | `(x, y−1)` | `(+24, −12)` | **haut-droite** |

`00869bcc` = `(monde − origine) × zoom + ancre`, sur x et y, sans négation :
l'écran (Android, egui) a y vers le bas. **« Haut à droite » est donc la
direction 4 = `(x+1, y−1)`, pas `y+1`** (`y+1` = direction 3 = bas-gauche).
Le client (`next_cell`, `advance`, `set_target`) emploie déjà ces quatre
vecteurs ; le test `screen_frame_directions_follow_the_projection` les fixe.

## 5. Direction posée au chargement et animation d'arrêt

`0071b45c` (décompilé et relu à l'assembleur) : marche 1→3, 2→0 (cas 2 :
met 0 puis `+ 9 × variante`), 3→1, 4→2 ; arrêt (direction 0) :
précédente 3→6, 2→5, 1→8, sinon (0/4)→7 ; plus `9 × variante` (0 pour les
acteurs 0 et 1, `005328a4`).

`006cc798` : `006cd254` puis `0071ed54(acteur, 3 si acteur 0 sinon 2)` puis
`0071ed8c(acteur, 0)` qui remet `+0x2b8` à 0 en gardant l'animation d'arrêt
de la direction précédente :

| Acteur | Direction posée | Arrêt final | AFrame flags | Sens du sprite |
| --- | --- | --- | --- | --- |
| 0 Sid | 3 | **6** | 0 | tête à gauche → bas-gauche |
| 1 Manny | 2 | **5** | 1 (`flip_x`) | tête à droite → haut-droite apparent |

Les frames de base (`46_003` frame 0, `46_005` frame 41) montrent la tête à
gauche ; l'AFrame de l'animation 5 porte `flags = 1`, appliqué par
`Pose::placement` (XOR du quartet bas, research/32). Le mammouth de
l'animation 5 se lit donc tourné vers la droite, Sid de l'animation 6 vers la
gauche : c'est **la direction initiale de l'original** (celle décrite par le
propriétaire). Le client posait déjà `animation(0, 3/2, 0)` = 6/5 et
`direction = 0` ; il ne manquait que le monde de `0073c23c`.

`0071ed54` appelle aussi `0071b7f4` (`0071b70c(acteur, 1)`) : la cible
`0071b24c` (centre de la case d'origine) est remplacée par la voisine si elle
est franchissable. Aux origines `(10,7)`/`(4,13)` les voisines
`(10,8)`/`(5,13)` sont `0x401`, donc la cible ne change pas ; `load` applique
désormais la règle.

## 6. Le sens de marche : premier tirage, pas la direction initiale

Après `0xfa1 = 4001 ms` (`+0x320` posé par `0071ed8c`), `0071ee64` appelle
`0071ed0c` → `0071bbb4(acteur, 0)`. Le tirage (assembleur
`0x61bbb4..0x61c04c`, table de saut à `0x15745c4` vérifiée) :

- tirage d'entrée `0072ac14` : `rang = tirage % 5` ;
- jusqu'à 10 tirages `d = tirage % 4` ; `d = 0` teste `(x,y−1),(x,y−2)`
  et rend **1** ; `d = 1` teste `(x,y+1),(x,y+2)` et rend **2** ; `d = 2`
  teste `(x−1,y),(x−2,y)` et rend **3** ; `d = 3` teste `(x+1,y),(x+2,y)`
  et rend **4**. La direction rendue est donc **perpendiculaire** à l'axe
  testé (quirk du binaire, déjà reproduit par `choose`) ;
- 10 échecs : `0065d6cc` puis `0073c23c` (repli, non reproduit : `choose`
  rend 0).

Sur la grille réelle, Manny en `(4,6)` ne peut rendre que 3 (bas-gauche) ou
4 (haut-droite) ; Sid en `(10,6)` que 1 (haut-gauche), 3 (bas-gauche) ou
4 (haut-droite). Les directions observées par le propriétaire dans
l'original (mammouth en haut à droite = 4, Sid en bas à gauche = 3) sont
des résultats du **premier tirage**, pas la direction initiale (3/2).

Tirages consommés au chargement (RNG `007297f4`/`0072ac14`, LCG
`state × 1664525 + 1013904223`, `% 0x7fffffff`, état semé sur l'horloge ms
`00729820`) : `0071e1f8` tire une fois par acteur créé (3 acteurs, même
inactif) ; `006cc798` est appelé deux fois (`006cc45c`, puis `006c57b8`) et
chaque passage appelle pour les acteurs 0 et 1 `006cd254` → `0071ed8c`
(tirage) puis `0071ed54`, puis `0071ed8c` (tirage) : 2 + 2 tirages par
acteur par passage. Total **11 tirages** avant le premier `0071bbb4` ; la
durée `+0x330` finale de chaque acteur est son second tirage du deuxième
passage (`% 4000 + 8000`). Le client n'en consommait qu'un par acteur ;
`load_walks` reproduit l'ordre.

## 7. Correctif et tests

- `crates/reborn-app/src/loading/walkers.rs` :
  - `teleport` : `project(cell + ACTOR_SIZE)` (`0073c23c`, `+0x288/+0x28c`
    = 1 × 1) ;
  - `load` : `load_walks` (11 tirages, ordre ci-dessus), `0071b7f4` après
    la direction initiale, `cell_target` partagé avec `world_of` ;
  - tests : `actors_start_on_their_first_free_cells_and_world`,
    `screen_frame_directions_follow_the_projection`,
    `load_consumes_eleven_draws_before_the_first_direction`.
- Aucun changement de `village.rs` ni de `reborn-core/src/village.rs`.

## 8. Inconnues proposées (UNKNOWNS, fichier de l'intégrateur)

- **Repli de `0071bbb4` après 10 échecs** : `0065d6cc` puis `0073c23c`,
  paramètres non décodés ; `choose` rend 0 (acteur immobile jusqu'au tic
  suivant). Aucune valeur inventée.
