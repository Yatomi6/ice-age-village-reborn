# 116 — V1 : les occupants marchent sur l'habitat posé

Retour du propriétaire (essai du 30 décembre) : « les entités qui marchent vont
sur des emplacements **où il y a des bâtiments fixes** ». Le lot
[113](113-v1-collision.md) avait montré que la grille est correctement lue par
`0071f2d8` ; ce lot cherche donc du côté des masques et de l'ordre de pose.

**Conclusion : les trois suspects de la consigne sont fidèles au binaire.**
L'écart est un **appel manquant** : quand l'effet d'arrivée de l'habitat
commence, `0070bdd0` occupe la grille par `0070f130` → `0073bdf4` →
`0065ced4`. Le client pose l'habitat, lance son effet et ses occupants, mais
n'écrit jamais la grille : les marcheurs traversent le bâtiment.

Sources : dump privé (`~/tmp/reborn-exports/all.txt`) pour tout ce qui suit ;
tables de fonctions virtuelles relues dans les `.rela.dyn` de `libiceage.so`
(`~/apks/iav_work/lib/arm64-v8a`, base d'image `0x100000`) ; cache de contrôle
`/var/tmp/reborn-p55.qVWSpREh`.

## 1. Le masque `2` de la table `(2, _)` : de l'eau, et aucune case atteinte

`0073b570` (dump) :

```c
iVar1 = 00665054(*(short *)(modele + 0x30), *(int *)(modele + 0x30) >> 16);
if (iVar1 == 0x5e)      uVar2 = 0x802;   // (2, 2) : route
else if (iVar1 == 0x5d) uVar2 = 0x400;   // (99, 0)
else if (iVar1 == 2)    uVar2 = 0065e390(*(char *)(modele + 0x144));
else                    uVar2 = 0x46;
```

`0065e390` lit la table `01665c40` = `0x46, 0x44, 2, 6, 0x46, 0x46, 0x46,
0x200`, indexée par l'octet **signé** `+0x144`. Notre
`[0x46, 0x44, 2, 6, 0x46, 0x46, 0x46, 0x200]` est exacte.

Éléments de `start.data` (profil neuf, 759 objets) par `(type, sous-type,
v144)` :

| (type, sous-type, v144) | Nombre | Masque | Élément |
|---|---|---|---|
| (2, 1, 0) | 670 | `0x46` | arbres, rochers, décor |
| (2, 2, 2) | 11 | `0x802` | `env_road` 1 × 1 (branche `0x5e` prioritaire) |
| (2, 5, 2) | 76 | **`2`** | `ld_water*` 5 × 5 |
| (2, 4, 0) | 1 | `0x46` | `deco_entrance` 5 × 2 |
| (1, 0, 0) | 1 | `0x46` | `fun_stonedrawingwall` 3 × 3 |

Les **seuls** éléments qui prennent le `2` sont donc les 76 tuiles d'eau
`ld_water`, `ld_water_t`, `ld_water_b`, `ld_water_r`, `ld_water_l`,
`ld_water_t_l`, `ld_water_t_r`, `ld_water_b_l`, `ld_water_b_r`,
`ld_water_tl_corner`, `ld_water_tr_corner`, `ld_water_bl_corner`,
`ld_water_br_corner`, `ld_water_left`, `ld_water_right_bottom` : **aucun
bâtiment**. Le `cmp w0, #0x2` de `0071f2d8` est bien réel, un `2` est
franchissable dans le binaire ; le retirer ou le remplacer par `0x46`
fermerait l'eau à tort.

Et sur le profil neuf, **aucune case ne vaut `2`** : `0065ce10` fait
`mot |= masque` puis retire le bit vide `0x01` si le résultat dépasse 1.
Les 76 tuiles sont hors des deux parcelles `7 × 7`, donc leur case passe de
`0x401` à `0x402`, que `tst w0, #0x400` de `0071f2d8` ferme. Rejeu complet de
la grille `98 × 98` : `0x001` × 76, `0x46` × 11, `0x401` × 8 620,
`0x402` × 420, `0x446` × 466, `0x802` × 11 — **pas un seul `2`**.

## 2. L'empreinte inversée est le sens du binaire

`00714304` (classe de l'aperçu d'habitat, vtable `019341a0`) :

```c
if (*(char *)(objet + 0xf1) == 1) { +0x288 = modele+0x13a;  +0x28c = modele+0x13c; }
else                              { +0x288 = modele+0x13c;  +0x28c = modele+0x13a; }
```

Le même couple revient dans `0073d0ec`, méthode `+0x48` de la vtable
`01934070` (objets de la carte, classe `00713e80`), appelée par le
constructeur `0073b144`. Or `006658e4` lit `modèle+0x13a` **puis**
`modèle+0x13c` : c'est notre `model.width` puis `model.height`. Donc
`+0x288` (étendue en x) vaut `model.height` et `+0x28c` (en y)
`model.width` : `width: model.height, height: model.width` est exact.

`0073c23c` projette le pivot en `(x + +0x288, y + +0x28c)`, soit
`[x + model.height, y + model.width]` : notre `prepare` fait déjà ce calcul.

Trois objets seulement ne sont pas carrés sur `start.data` :
`deco_entrance` 5 × 2 en (−2, 4) (empreinte hors grille, `clip` vide dans les
deux sens), `deco_scratinice` 2 × 1 en (5, 17) et `deco_ufoinice` 4 × 3 en
(12, 30) — aucun dans les parcelles, où marchent les acteurs.

## 3. L'ordre parcelles → libération → objets est celui du chargeur

`004bba68` (lecture de `start.data`) fait, dans cet ordre :

1. parcelles : `004c801c` puis `0065cf68(grille, x, y, 7, 7, 0x400)` pour
   chacune (effacement, zéro remplacé par 1) ;
2. objets : création `0049814c`, puis `0073c23c`.

Aucune libération postérieure : un objet posé sur une parcelle garde son
masque (`0x446`, `0x402`). Notre `village_cells` suit le même ordre.

## 4. L'écart : `0070bdd0` occupe la grille, le client non

Deux classes distinctes portent un habitat :

- l'**aperçu** du panneau (`004d5a1c`, `00498d84` → constructeur `00714304`,
  vtable `019341a0`) : il règle son empreinte mais **n'appelle ni
  `0073bdf4` ni `0065ced4`**. Un aperçu ne réserve donc pas le terrain ;
- l'**habitat arrivé** (constructeur `00709928`, vtable `01933b30`), dont la
  méthode `+0x18` est `0070bdd0` — le début de l'effet d'arrivée. Elle
  appelle `0070f130` sur **tous** ses chemins (`LAB_0070c068`) :

```c
FUN_0073bdf4(param_1);                       // 0065ced4(grille, x, y, +0x288, +0x28c, +0x290)
FUN_0065cffc(grille, x, y, +0x288, +0x28c, 0x40);  // anneau du pied, 0065ce74
FUN_0067618c(..., param_1, 1);
```

`+0x290` est écrit par `0073b304` : `0073b570(modèle, 0)`, soit `0x46` pour
un type 0. L'habitat occupe donc son empreinte **à partir du début de son
effet d'arrivée**, et pas avant.

Le client fait tout sauf cette écriture : `begin_arrival` pose l'effet et ses
occupants (`draw_residents`) sans toucher la grille du `Herd`. Sur le cache,
avec l'habitat proposé en `(8, 3)` par `first_habitat_anchor` (`ani_sloth`,
4 × 4, masque `0x46`) :

| État | Cases visitées en 15 000 images | Images dans l'empreinte `(8..11, 3..6)` |
|---|---|---|
| avant (client d'hier) | 84 (73 × `0x001`, 11 × `0x802`) | **16** |
| après `0073bdf4` | 71 | **0** |

Les 16 cases de l'empreinte sont exactement les cases libres des parcelles que
les deux acteurs parcourent : c'est mot pour mot « ils marchent là où il y a
un bâtiment fixe ».

## 5. Ce qui a été changé

- `crates/reborn-app/src/loading/walkers.rs` : `Herd::occupy` (0073bdf4 puis
  0065ced4, cases hors grille ignorées, bit vide retiré, aucun compteur) et
  `mask(&ElementDef)` (0073b304 et 0073b570) ; test
  `a_placed_habitat_occupies_the_grid_and_stops_the_step`.
- `crates/reborn-app/src/loading/village.rs` : `Footprint` (empreinte
  `modèle+0x13c` × `modèle+0x13a`, masque `0073b570`) retenue au chargement de
  la scène, et `begin_arrival` l'applique **une fois** (0070f130 n'est appelé
  qu'au début de l'effet). L'aperçu seul reste hors grille, comme dans le
  binaire.

## 6. Ce qui reste ouvert

- La méthode `+0x48` de la vtable `01933b30` (habitat arrivé) est `00709c38`,
  une fonction absente du dump : le chemin qui porte son empreinte à
  `modèle+0x13c` × `modèle+0x13a` n'est donc pas relu pour cette classe
  précise. On applique la règle de `00714304`/`0073d0ec`, déjà utilisée
  partout ailleurs et cohérente avec la position `(8, 3)` rejouée en 97.
- `0065cffc` (anneau `0x40` autour du pied) n'a pas d'effet ici : aucun masque
  d'habitat ne porte `0x40`.
- Le retrait d'un habitat (revente, démolition) n'est pas traité : le client
  n'a pas encore ce parcours.

## Commandes

```bash
python3 tools/cases.py --addr 0x70bdd0 --show          # effet d'arrivée
python3 tools/cases.py --addr 0x70f130 --show          # 0073bdf4 + 0065cffc
python3 tools/cases.py --addr 0x73bdf4 --show          # 0065ced4(grille, x, y, +0x288, +0x28c, +0x290)
python3 tools/cases.py --addr 0x714304 --show          # empreinte de l'aperçu
python3 tools/cases.py --addr 0x73d0ec --show          # même règle, objets de carte
python3 tools/cases.py --addr 0x73b304 --show          # +0x290 = 0073b570(modèle, 0)
python3 tools/cases.py --addr 0x73b570 --show          # masque du modèle
cargo test --locked -p reborn-app loading::
./dev check
```

Lecture des vtables (`019341a0`, `01934070`, `01933b30`) : entrées
`R_AARCH64_RELATIVE` de `.rela.dyn` dans `libiceage.so`, addends comparés aux
adresses Ghidra (`addend + 0x100000`).
