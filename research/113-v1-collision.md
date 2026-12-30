# 113 — V1 : les occupants ne traversent pas les éléments

Retour du propriétaire (essai du 30 décembre) : « les entités passent à travers
des éléments sur la carte, comme les habitats ». Le suspect désigné était
`passable()` et le masque `0x802` de `collision()` dans
`crates/reborn-app/src/loading/walkers.rs`. Les trois questions posées sont
tranchées ci-dessous : **le code de collision était fidèle au binaire**. La
cause visible est le **tri de dessin**, `0073b768`, resté ouvert au lot
précédent (V1-f).

Sources : dump privé (`~/tmp/reborn-exports/all.txt`) sauf `0071f2d8`, relue
en assembleur et en décompilation dans une copie jetable du projet Ghidra
(`/home/yatomi/tmp/ghidra_proj_v1coll`, `-noanalysis`) ; valeurs des tables
lues avec `MemVal.java` sur la même copie. Cache de contrôle :
`/var/tmp/reborn-p55.qVWSpREh`.

## 1. Le bit `0x800` de `0071f2d8` : un bit « franchissable »

`0071f2d8` (slot `+0xf8`, absente du dump) :

```c
bool fn_71f2d8(void *acteur, int x, int y)
{
    case = 0065ca88(*(UI + 0x458), x, y);
    if ((case & 1) == 0 && ((case >> 0xb) & 1) == 0 && case != 2) return false;
    return (case & 0x400) == 0;
}
```

L'assembleur (`0x71f2d8`–`0x71f360`) confirme que les quatre appels à
`0065ca88` relisent la **même** case `(x, y)` (Ghidra n'affichait pas les
arguments du premier) : `tbnz w0,#0x0`, `tbnz w0,#0xb` (bit `0x800`),
`cmp w0,#0x2`, puis `tst w0,#0x400`.

Le bit `0x800` est donc bien un bit **franchissable**, écrit par `0073b570`
pour le type `0x5e`. Ce n'est ni un décor, ni une occupation d'acteur. Notre
`passable()` recopie la fonction.

## 2. Le masque `0x802` de `(2, 2)` est le bon

- `00665054(2, 2)` rend `0x5e` ; `0073b570` associe `0x5e → 0x802`.
  Vérifié en lecture : `0073b570` (dump) et `00665054` (dump).
- Table `01665c40` (`0065e390`), lue à l'adresse : `0x46, 0x44, 2, 6, 0x46,
  0x46, 0x46, 0x200` — notre table `[0x46, 0x44, 2, 6, 0x46, 0x46, 0x46,
  0x200]` est exacte.
- Sur le cache du propriétaire, les **seuls** éléments `(2, 2)` sont les 11
  `env_road` 1 × 1 (routes) : `Projection::load` refuse tout autre modèle
  `(2, 2)`. Un habitat `ani_*` est de type `(0, 0)` → masque `0x46`, et
  `0x46` n'est **pas** franchissable par `0071f2d8`.
- Mettre `0x46` à la place de `0x802` fermerait les 11 cases de route
  (`x = 7`, `y = 3..6` et `y = 6`, `x = 0..7`) que le binaire laisse
  franchir. Ce serait un écart, pas un correctif.

## 3. `0071b508` et `0071bbb4` ne consultent que la cellule

- `0071b508` (le pas) appelle `0071b70c(param_1, 0)` → slot `+0xf8` sur la
  case voisine, puis `+0xf8` sur la case de la nouvelle position. Rien
  d'autre : pas de liste d'éléments, pas d'emprise d'objet.
- `0071bbb4` (choix de direction) n'appelle que le slot `+0xf8` sur les
  cases voisines, plus le repli `0065d6cc` (case libre tirée au hasard,
  masque `0x6f0`) quand les dix tirages échouent.
- Conclusion : la grille de cases *est* toute la collision, pour l'acteur
  comme pour nous.

## 4. La cause réelle : la liste triée n'était pas réordonnée (V1-f)

`0071ee64`, après `0071c0fc` (le pas) — `LAB_0071f080`, déjà cité en 111 :

```c
iVar2 = *(int *)(param_1 + 0x274);            // clé courante de l'élément
iVar3 = (**(*param_1 + 0xa8))(param_1);       // 0071c298 : clé recalculée
if (iVar2 != iVar3) FUN_0073b768(param_1);    // retrait puis réinsertion
```

`0073b768` retire l'élément (`0073b6c8`) puis le réinsère par `0052fd10`,
c'est-à-dire dans la **liste triée des éléments du village**. Or c'est cette
liste que `00551f60` parcourt pour dessiner : son ordre **est** l'ordre de
dessin. `0071c298` (slot `+0xa8`) calcule la clé à partir de `+0x240`/
`+0x244`, donc du monde courant du marcheur : la clé change à chaque pas.

Notre client ne réordonnait rien : un marcheur gardait la clé de sa case de
chargement — `(10, 7)` pour l'acteur 0, `(4, 13)` pour l'acteur 1 — pendant
toute sa marche. Le rocher et les arbres de `start.data` ont des clés plus
petites (par exemple `y = 156` pour le rocher 3 × 3 en `(4, 3)`), donc les
deux marcheurs étaient dessinés **devant** tous les éléments qu'ils
longent : vus de l'écran, ils passent à travers l'arbre, le rocher et le
bord de l'habitat. C'est mot pour mot le retour du propriétaire.

## 5. Ce qui a été changé

- `crates/reborn-app/src/loading/walkers.rs` : commentaires de `passable()`
  et `collision()` appuyés sur l'assembleur et les tables ; deux tests :
  `a_habitat_blocks_the_step_and_a_road_does_not` (habitat `(0, 0)` → `0x46`
  posé sur une parcelle libérée reste non franchissable ; route `(2, 2)` →
  `0x802` reste franchissable ; eau → `2`) et
  `a_habitat_on_the_way_stops_the_step` (`0071b508` refuse le pas sur une
  empreinte d'habitat, accepte la case libre du même axe).
- `crates/reborn-app/src/loading/village.rs` : `Placement` porte la clé
  `+0x274` de l'élément fixe ; `draw` trie les placements par la clé
  courante (`draw_order`, 0073b768) — celle du `Walker` pour un marcheur —
  au lieu de garder l'ordre du chargement. Test
  `the_drawn_order_follows_the_walker_key`.

## 6. Ce qui reste ouvert

- **l'aperçu d'habitat** (`004d5a1c`, point d'entrée `0x4d68c0`) crée son
  objet, l'insère dans la liste triée (`0073b768`) et appelle la méthode
  virtuelle `+0x50` de la vtable `019341a0` (`0073b7a4`, chargement de
  sprite) : il **n'occupe pas** la grille (`0073bdf4`/`0065ced4` absents du
  chemin). Les marcheurs passent donc sur ses cases dans l'original aussi ;
  seul l'ordre de dessin les masque. Le client laisse l'aperçu hors de la
  liste triée (`extra`, dessiné en dernier) : à rapprocher de 0073b768 si un
  essai le montre encore.
- Le reste de V1-f (réinsertion exacte « devant les clés égales » plutôt
  qu'un tri stable) n'a pas d'effet visible ici : les clés diffèrent d'au
  moins 1 sur la colonne.
