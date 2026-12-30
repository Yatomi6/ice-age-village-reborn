# 133 — B4 : le fond derrière la boutique (P19)

Provenance unique : `libiceage.so` ARM64 de l'APK que possède le
propriétaire (adresses Ghidra = adresse ELF + `0x100000`), dump des fonctions
décompilées `~/tmp/reborn-exports/all.txt`, et tables du cache privé
(`blobs/19_019.bin`, `meta/26_002.bin`). Aucune capture, aucune valeur de
portefeuille.

## 1. L'image fixe cherchée

La table `19_019` (panneau 19 = `0x13`) compte 233 fiches. Sa **racine**
(fiche 0, `parent = -1` en `+0x36`) porte :

| Champ | Valeur |
|---|---|
| type | 1 (image) |
| id | 95 |
| `x`, `y` | `469`, `320` |
| sprite (`+0x0a`) | `102` → `26_002` (`24 + 2 × (102 >> 100)`, `102 % 100`) |
| frame (`+0x0c`) | `4` |
| visible (`+0x14`) | **0** |
| ancre (`+0x38`) | `3` (x et y proportionnels) |

`meta/26_002.bin`, frame 4 : bornes `(-480, -320, 962, 640)`, un seul module.
Placée en `(469, 320)` avec l'ancre, l'image couvre `-11…951 × 0…640`, soit
tout le canevas de référence `960 × 640`.

**Mais le mot `+0x14` vaut 0.** `0055e500` (boucle de dessin d'un panneau,
par indice croissant) n'appelle `0054313c` que si `fiche[0x14] != 0` : la
racine n'est donc pas peinte. Aucune écriture de `+0x14` pour la fiche 0 de
P19 n'existe dans le dump (les écritures du cas `0x13` de `005e0850` visent
les fiches `>= 170`, les cartes runtime). C'est la même conclusion que pour
P13 ([71 §2](71-panneau-p13.md), fiche 0 « non dessiné (caché) ») : la
grande image `26_002` frame 4 est un fond déclaré mais masqué.

Les seules fiches `26_002` visibles de P19 sont des bandeaux de bas de
décor : fiche 2 (frame 0, `(475, 560)`) et fiche 231 (frame 1, `(424, 616)`),
déjà peintes par le client (`STATIC_ROWS`). Le cadre `36_002` frame 0
(fiche 83, `(14, 57)`, `924 × 555`) laisse donc, à l'écran `960 × 640`, de
minces marges où le **monde** reste visible.

Conclusion du point 1 : il n'y a **pas** d'image de boutique dédiée peinte
derrière P19. Le seul fond plein écran candidat est masqué par la donnée.

## 2. Ce qui change réellement : le drapeau `UI+0x1204f` et l'échelle du monde

`005e0850` (initialisation d'un panneau, appelée par `00497640` au premier
empilement) commence, cas `0x13`, par `FUN_00552ddc(param_1, 1)`.

`00552ddc(UI, 1)` :

- incrémente le compteur `UI+0x11fe0` ;
- mémorise `DAT_019ac320` dans `UI+0x11e6c` ;
- pose `DAT_019ac320 = 0x3f333333` (**0,7**) si `UI+0x11fe8 == 0`, sinon
  `0x3fd9999a` (1,7) ;
- lève `UI+0x1204f = 1`.

`00552ddc(UI, 0)` (décrément, à zéro) rend `DAT_019ac320` depuis `UI+0x11e6c`
et abaisse `UI+0x1204f`. C'est le seul écrivain de ces trois champs : **la
bascule est un drapeau, pas un état de panneau au sommet**.

`DAT_019ac320` est le facteur d'échelle du monde : `00485…`/`0052f…`
convertissent écran → monde en divisant par lui, et `0052adb0` l'applique au
dessin :

| Cible | Appel |
|---|---|
| sol (tuiles) | `FUN_0052b70c(DAT_019ac320 × UI+0x11e50, …)` |
| décor de la liste 0 | `FUN_0078bf54(…, DAT_019ac320 × UI+0x11e50, …, 6/7/8/0x10/0x11/0xb…)` |
| objets / marcheurs | `0073beac–0073c094` (`DAT_019ac320`, `UI+0x11e50`) |

Quand `UI+0x1204f` est levé et `UI+0x11fe8 == 0`, `0052adb0` prend l'autre
bras : il saute le bloc de dessin complet du monde (tuiles `0066338c` en 27
rangées, décors, `0052b988`) et passe par `0052b70c`. `0052ba68` (décor
`type 99`, `+0x30 & 0xffff == 99`) n'est plus appelé. Enfin `00551f60`, qui
parcourt la liste triée, saute alors les éléments nommés `panorama`,
`ld_fish*`, `ld_ice*`, `dino_tree*`, `rocks*` et `river*` (`00552014`
contourné). `start.data` n'en porte aucun (noms relevés : `env_tree_*`,
`env_road`, `ld_water*`, `env_rock1`, `deco_*`, `fun_stonedrawingwall`) :
cette exclusion est sans effet sur le profil neuf.

Conclusion du point 2 : la bascule est le drapeau **`UI+0x1204f`**, posé par
`00552ddc(UI, 1)` en tête de `005e0850` cas `0x13` (donc à l'ouverture de
P19 par `00497640`) ; la couche qui la porte est le **dessin du monde**
(`0052adb0`, et `00551f60` pour la liste triée). Son effet visible est
l'échelle du monde : **0,7 au lieu de 1,0**.

## 3. Ordre de dessin

- `005f68d0` (rendu du cadre, appelé par `004a5bb0` en `param_2 == 2`) parcourt
  la pile `UI+0x238…+0x240` du bas vers le haut : P0 (HUD, `19_000`) puis
  P19. Le monde n'est pas une fiche : il est peint par `0052adb0` avant ce
  parcours.
- Dans un panneau, `0055e500` dessine les fiches par **indice croissant**
  ([71 §2](71-panneau-p13.md), [117 §3](117-p6-croix.md)) : l'éventuel fond
  serait donc devant le monde et derrière le reste. Ici la fiche 0 est masquée
  (point 1) ; les fiches 2 et 231 (bas de décor) et 83 (cadre) restent les
  seules surfaces opaques.
- **Aucun voile** pour `0x13` : le `switch` de `005f68d0` ne pose un rectangle
  plein écran (`0x66ffffff`) que pour `0x1e`, `0x2c` et `0x39`, et un voile
  final `0xaf110000` seulement si `00496fc4` est vrai. `0x13` tombe dans les
  cas nus (`break`).

## 4. Le cas inverse : la fermeture

`004bcc38` (fermeture d'un panneau, 125 appelants) traite le cas `0x13` :

```
case 0x13:
  FUN_00552ddc(param_1, 0);
  *(undefined1 *)(param_1 + 0x1200e) = 0;
```

`00552ddc(UI, 0)` rend `DAT_019ac320` depuis `UI+0x11e6c` et remet
`UI+0x1204f` à 0 : le monde retrouve son échelle et ses décors. La bascule
est donc réversible par construction (un compteur et une valeur mémorisée).

## 5. Correctif et limites

- `crates/reborn-app/src/loading/village.rs` : `world_zoom(stage, zoom)`
  multiplie le zoom du passage par `SHOP_WORLD_SCALE = 0.7` (constante
  documentée : `0x3f333333`) pendant `Stage::Market` seule, étape où P19 est
  ouvert (`006faf54`, `0049437c`). Hors de cette étape — donc à la fermeture —
  le zoom du passage revient tel quel.
- Test déterministe : `the_shop_scales_the_world_and_the_close_restores_it`.
- Non implémenté faute d'effet sur `start.data` : l'exclusion des six noms
  (`00551f60`) et le saut de `0052ba68`. Le facteur `0.7` ne s'applique
  qu'au monde ; le HUD P0 n'est pas concerné.
- **Ouvert** : l'image plein écran `26_002` frame 4 (fiche 0 de `19_019`,
  `visible = 0`) existe dans la table mais n'est peinte par aucune branche
  relue. Si le propriétaire attend cette image plutôt que le village à 0,7,
  c'est un **écart de donnée** à trancher : proposition d'entrée `UNKNOWNS`
  dans [le relais](../docs/progress/relais-b4-fond-boutique.md).
