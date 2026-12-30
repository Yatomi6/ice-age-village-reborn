# 118 — V1 : superposition des occupants et des bâtiments

Retour du propriétaire (essai du 30 décembre) : « Il y a toujours des problèmes
de superposition : **les entités qui marchent sur la même case**, et **les
bâtiments au premier plan qui les recouvrent**. » Deux questions distinctes.

Sources : dump privé (`~/tmp/reborn-exports/all.txt`, 20 233 fonctions) ;
relocations `R_AARCH64_RELATIVE` de `.rela.dyn` dans `libiceage.so`
(`~/apks/iav_work/lib/arm64-v8a`, addend + 0x100000 = adresse Ghidra) ;
valeurs de données relues dans le segment chargé de la même bibliothèque ;
deux fonctions absentes du dump décompilées sur une copie jetable du projet
Ghidra (`/tmp/ghidra_proj_v1sup`, `-noanalysis`, supprimée depuis) ;
cache de contrôle `/var/tmp/reborn-p55.qVWSpREh`. Aucune capture.

## 1. Les bâtiments recouvrent les occupants

### 1.1 La clé du marcheur (0071c298, slot `+0xa8`)

La vtable du QuestNPC (`01934c40`, relocations `1834c40` → `1934c40`) porte
`+0xa8` → `0071c298` (`1834ce8` → `61c298`), la même méthode que la vtable
`01935180` du Villager (research/26). Son corps :

```c
fVar3 = *(float *)(param_1 + 0x244);
iVar1 = *(int *)(param_1 + 0x284);
iVar2 = FUN_004a4cc8(*(undefined8 *)(param_1 + 0xf8), (int)*(float *)(param_1 + 0x240));
return iVar1 * 0x1000000 + (int)fVar3 * 0x1000 + iVar2;
```

Soit `(priorité << 24) + (y << 12) + colonne`, avec :

- **priorité** = `+0x284` : **3**. Posée par `0073b304`
  (`*(int *)(param_1 + 0x284) = 3`), appelée par `0073b144`, lui-même appelé
  par `0071b018` (constructeur de la classe `01934c40`). Aucun autre écrivain
  de `+0x284` sur ce circuit : `0071b018`, `0071e1f8`, `0071b12c` et
  `0071ed8c` n'y touchent pas. Les `+0x284 = 5` de `0071f4fc` / `0071f820`
  appartiennent aux classes `01934d90` / `01934d?` (ResourceElement, vtable
  `1934d90`), pas aux acteurs ; `0073b144` pose aussi `+0x284 = 0` puis
  `0073b304` le remplace par 3 ; `00497fc8` ne pose `2` que pour le modèle
  `+0x30 == 0x10063`.
- **y** = `(int)(float)+0x244`, la **position monde** de l'acteur (pas la
  ligne de base du sprite, pas `+0x274` qui n'est que la clé mémorisée).
  `0073cdfc` écrit `+0x240`/`+0x244` et `0071b508` les fait avancer ;
  `0065c030` et `0065c044` donnent la case :
  `X = DAT_01986850·(x−y)`, `Y = DAT_01986854 + DAT_01986854·(x+y)`.
- **colonne** = `((int)(float)+0x240 + 0x80) >> 8` (`004a4cc8`).

`DAT_01986850` et `DAT_01986854` valent **24** et **12** (lus à
`0x1986850` et `0x1986854` : `0x00000018` et `0x0000000c`), comme
`DAT_01986848/4c` = 48 et 24 (`0x1986848`, `0x198684c`). Le monde du binaire
est donc **à l'échelle 24/12 de la scène** : le commentaire « moitié de
24/12 » de research/108 §4 était faux, et le facteur 2 que `walkers.rs`
appliquait à `CELL = [12, 6]` était un artifice sans effet sur les positions
mais qui divisait par deux le rayon d'arrivée (`3` au lieu de
`DAT_0198684c >> 2` = 6, 0071b508 et 0071c0fc).

### 1.2 La clé des bâtiments (0073dd6c, slot `+0xa8`)

`0073dd6c` est le slot `+0xa8` de Building (`01933ca0`), Producer
(`01934b00`), ResourceElement (`01934d90`), Road (`01934ee0`), de la classe
des objets de `start.data` (`01934070`), de l'**aperçu** d'habitat
(`019341a0`, `00714304`) et de l'**habitat arrivé** (`01933b30`,
`00709928`) :

```c
u = *(float *)(param_1 + 0x248) + (float)(short)cell_x;
v = *(float *)(param_1 + 0x24c) + (float)(cell_y);
X = 0065bfe4(u, v);   // (int)((u − v) · 24)
Y = 0065c014(u, v);   // (int)((u + v) · 12)
clé = (+0x284) << 24 + Y << 12 + ((X + 0x80) >> 8)
```

`+0x248` et `+0x24c` sont la **moitié de l'empreinte** (`0073d0ec` :
`+0x248 = +0x288 · 0,5`, `+0x24c = +0x28c · 0,5`), donc la clé est prise au
**centre de l'empreinte**, sans décalage de hauteur de module. Les extents
`+0x288`/`+0x28c` n'entrent dans aucune autre partie de la clé : le tri par
clé seule décide. L'aperçu et l'habitat arrivé portent la priorité 3 de
`0073b304` (chaîne `00714304` / `00709928` → `0070ee54` → `0071dfd4` →
`0073b144` → `0073b304`).

### 1.3 L'écart : l'habitat n'était pas dans la liste triée

`004d5a1c` (panneau de la boutique) crée l'aperçu par `00714304`, le pose par
`0073c23c`, puis l'insère dans la **liste de la couche 0** (`00497fc8` →
`0052fd10`) et le retrie (`0073b768`). L'habitat arrivé (`00709928`) suit le
même chemin. Le rendu parcourt cette liste de la tête vers la queue
(`00551f60`, slot `+0x60`), du plus petit au plus grand, et `00537468`
recalcule la clé de chaque élément à chaque image (`+0x274` comparé au slot
`+0xa8`, puis `0073b6c8` + `0052fd10` qui insère **avant les égaux**).

Le client, lui, dessinait l'habitat **hors liste**, après tous les objets
(`extra`), donc toujours au-dessus des marcheurs — y compris ceux placés
devant lui. C'est le symptôme « les bâtiments recouvrent les occupants ».

### 1.4 Correctif

`crates/reborn-app/src/loading/village.rs` :

- `Placement` gagne `residents: bool` et devient `Copy` ;
- l'habitat (`candidate`) reçoit sa clé `building_key(3, (x, y), (hauteur/2,
  largeur/2), GRID.half)` et entre dans `keys`/`ordered` par `insert_sorted`
  (`0052fd10`, avant les égaux) ; il est ensuite dessiné à son rang ;
- `draw` ne chaîne plus `extra` : les occupants et l'effet de l'habitat
  (`draw_residents`, 0070c830/0070b34c) sont poussés juste après l'entrée de
  l'habitat. `extra` ne sert plus qu'à la caméra, à la flèche et au drapeau
  d'effet.

Sur le cache : ani_sloth 4 × 4 en (8, 3) → u = 10, v = 5, y = 180, colonne 0,
clé `0x030b4000`. Un marcheur derrière (case (8, 2), monde [144, 132]) vaut
`0x03084001`, un marcheur devant (case (12, 4), monde [192, 204]) vaut
`0x030cc001`.

## 2. Deux occupants sur la même case

### 2.1 Les deux premiers suspects : la grille seule

- `0071bbb4` (choix de direction) n'appelle que le slot `+0xf8` de l'objet
  (`0071f2d8`), jamais la liste des acteurs. Son repli d'échec
  (`0065d6cc` + `0073c23c`) consulte aussi la grille.
- `0071b70c` (case cible) fait de même : `(x, y)` décalé par la direction,
  test `+0xf8`, puis `0065c030`/`0065c044`.

`0071f2d8` (absent du dump, décompilé ici) :

```c
if (!(case & 1) && !(case & 0x800) && case != 2) return false;
return (case & 0x400) == 0;
```

avec quatre appels à `0065ca88` sur la **même** case : rien d'autre que la
grille. Et aucun chemin d'acteur n'écrit la grille : les seuls appelants de
`0065ced4` sont `004c6014`, `0073bdf0` et `0073bdf4` ; ceux de `0065cffc`
sont `0070f130` et `0071e0e8` (sans appelant, hors vtables) ; `0065cf68` n'a
que `004bba68`, `004c6014`, `004c743c`, `0050f44c`, `0073cff8`. La grille ne
porte donc que les éléments posés (habitat, décor, routes).

### 2.2 La troisième : une distance minimale entre acteurs

`0071ee64` (slot `+0x10` de `01934c40`, absent du dump, décompilé ici) est la
seule à consulter les autres acteurs :

```c
if (+0x310 == 0) goto cellules;                    // acteur inactif
if ((now − +0x2c8) > règle 0xc0 && 0071b84c(this)) {
    // branche sociale
    autre = 0071b9b8(this, 0);                     // acteur, horloge expirée
    if (autre == 0) { objet = 0071ba80(this); r = 004a4470(UI, 0, 100); ... }
    else { r = 004a4470(UI, 0, 100); if (r > 0x27) +0x2c8 = now; else { 0071e660(this); ... } }
} else {
    if (direction == 0) { ... 4001 ms ... 0071ed0c(this); }   // départ
    else {
        if ((now − +0x320) <= +0x330) {
            if ((now − +0x328) < 0x1389 || 0071b9b8(this, 1) == 0) goto pas;
            +0x328 = now;
        }
        0071b45c(this, 0); +0x320 = now; 0071b7fc(this);      // arrêt
    }
}
0071ec94(this); 0071c0fc(this);                            // marqueur, pas
if (+0x274 != slot +0xa8) 0073b768(this);                  // re-tri
if (!passable(case)) 0065d4f0 → 0073c23c;                  // remise sur une case libre
```

Les trois tests de voisinage (tous dans le dump) :

- `0071b84c` / `0071b9b8(param, walking)` : parcourent la liste de la couche
  0, retiennent un **autre acteur** (`+0x2b0 == 10`) dont l'horloge sociale
  `+0x2c8` a expiré (`0071b970` : `règle 0xc0 < now − +0x2c8`), en marche
  seulement si `walking`, et dont l'emprise recouvre la nôtre (`0071b910`) ;
- `0071b910(a, bx, by, bw, bh, r)` :
  `ax < bx + bw + r && bx − r < ax + aw && ay < by + bh + r && by − r < ay + ah` ;
  l'emprise d'un acteur est `+0x288 = +0x28c = 1` (`0073b304` ; `0073d0ec` ne
  la remplace pas : le nom d'un acteur est vide, `00458174`, donc `0073b5fc`
  rend 0), d'où `|dx| ≤ 2` et `|dy| ≤ 2` avec `r = règle 0xc1 = 2` ;
- `0071e660` / `00721f44` (saluer) : `+0x2c8 = now`, `0071b45c(this, 0)`,
  `+0x320 = now`, animation `variante · 9 + 4`, `0071b7fc` (+0x330).

Le client ne reproduisait rien de tout cela fidèlement : `neighbour()`
comptait `|dx| < 2` sans l'emprise 1 × 1, ignorait `0071b970`, et la branche
sociale sautait la machine d'état **sans jamais remettre `+0x2c8` à
l'heure** : un acteur à moins de deux cases d'un autre restait figé
indéfiniment après 60 s.

### 2.3 Ce qui reste : la superposition n'est pas interdite

Aucune des trois pistes n'interdit deux acteurs sur une même case : le test
de distance arrête un marcheur quand un **autre marcheur** est à deux cases
(et seulement tous les 0x1389 = 5001 ms), et la branche sociale l'arrête pour
saluer quand un voisin est à deux cases (tous les 60000 ms, avec un tirage). Un acteur arrêté n'est pas vu par `0071b9b8(param, 1)`, et une
horloge sociale fraîche retire l'acteur du compte pendant 60 s.

Mesure sur la grille réelle du cache (`/var/tmp/reborn-p55.qVWSpREh`, sonde
temporaire retirée), 300 000 images de 16 ms soit 80 min simulées, deux
acteurs : **4 521 images sur une même case (1,5 %), dont 758 les deux
arrêtés**, 189 888 et 197 555 images en marche. La superposition résiduelle
est donc le comportement du binaire tel qu'il est écrit ; le client le
reproduit désormais à l'identique. Deux entrées `UNKNOWNS` sont proposées à
l'intégrateur (voir le relais) : la couche `+0x2b0` 0/1 des objets comptés
par `0071b84c`/`0071ba80`/`0071bb18`, et le tirage `004a4470` de la
salutation.

## 3. Ce qui a changé

- `crates/reborn-app/src/loading/village.rs` : `HABITAT_PRIORITY = 3` ;
  `Placement::residents` ; clé 0073dd6c et insertion triée de l'habitat ;
  `draw` dessine les occupants juste après lui.
- `crates/reborn-app/src/loading/walkers.rs` : monde 24/12 sans facteur 2
  (`HALF`), rayon d'arrivée `DAT_0198684c >> 2` = 6 ; `0071b910` avec
  l'emprise 1 × 1, `0071b970`, `0071b9b8(walking)` ; branche sociale
  `0071e660`/`00721f44` (arrêt, animation `variante · 9 + 4`, remise de
  `+0x2c8` et de `+0x330`).
- Tests déterministes : `the_habitat_is_sorted_by_its_building_key`,
  `a_walker_key_uses_its_world_position`,
  `a_neighbour_is_counted_within_the_radius_and_its_social_clock`,
  `an_actor_keeps_its_one_cell_footprint`,
  `direction_and_target_tests_ignore_the_other_actors`,
  `a_walking_neighbour_stops_the_step`,
  `the_social_branch_greets_and_resets_the_social_clock`.

## Commandes

```bash
cp -a /home/yatomi/tmp/ghidra_proj_shop /tmp/ghidra_proj_v1sup
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /tmp/ghidra_proj_v1sup iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript DecompNew.java 0x71ee64 0x71f2d8
rm -rf /tmp/ghidra_proj_v1sup
cargo test --locked -p reborn-app loading::
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
