# Relais `v1-superposition` — occupants et bâtiments, deux superpositions

**Résultat : le bâtiment manquait dans la liste triée** (il était dessiné hors
liste, donc toujours au-dessus des marcheurs), et **la seule règle de distance
du binaire** (0071b84c / 0071b9b8 / 0071b910 dans 0071ee64) n'était pas
portée fidèlement (rayon sans l'emprise 1 × 1, horloge sociale de l'autre
ignorée, branche sociale qui figeait l'acteur pour de bon).

Sources : [118-v1-superposition.md](../../research/118-v1-superposition.md).

## 1. Les bâtiments recouvrent les occupants — tranché

1. **Priorité réelle du marcheur : 3.** `+0x284 = 3` par `0073b304`, appelée
   par `0073b144` ← `0071b018` (constructeur de la classe `01934c40`, la
   vtable du QuestNPC). Aucun autre écrivain sur ce circuit ; les `5` de
   `0071f4fc` / `0071f820` sont d'autres classes (ResourceElement).
2. **Valeur `y` de la clé : la position monde `+0x244`.** `0071c298`
   (slot `+0xa8` de `01934c40`, relocation `1834ce8`) fait
   `(3 << 24) + ((int)+0x244 << 12) + (((int)+0x240 + 0x80) >> 8)`. Ce n'est
   ni la ligne de base du sprite, ni `+0x274` (clé mémorisée du re-tri).
   `+0x244` vient de `0073cdfc`/`0071b508` ; à la pose, `0065c000` donne
   `12·(x+y)`, puis `0065c044` ajoute le demi-pas `DAT_01986854 = 12`.
3. **Aucun décalage supplémentaire.** La clé d'un bâtiment (0073dd6c, slot
   `+0xa8` des vtables `01933ca0`, `01934b00`, `01934d90`, `01934ee0`,
   `01934070`, et de l'aperçu `019341a0` / de l'habitat arrivé `01933b30`)
   prend `+0x248`/`+0x24c` = moitié de l'empreinte (`0073d0ec`), donc le
   **centre** de l'empreinte : `u = x + H/2`, `v = y + W/2`,
   `X = (int)((u−v)·24)`, `Y = (int)((u+v)·12)`. La hauteur de module et les
   extents `+0x288`/`+0x28c` n'entrent nulle part ailleurs : le tri par clé
   seule décide, du plus petit au plus grand (`00551f60`), `00537468`
   recalculant la clé de chaque élément à chaque image.
4. **L'écart** : `004d5a1c` insère l'aperçu dans la liste de la couche 0
   (`00497fc8` → `0052fd10`) puis le retrie (`0073b768`) ; l'habitat arrivé
   suit le même chemin. Le client le dessinait hors liste (`extra`), donc
   par-dessus les marcheurs.

Correctif (`village.rs`) : clé `building_key(3, (x, y), (H/2, W/2),
GRID.half)` et insertion triée de l'habitat, occupants et effet poussés juste
après son entrée (`Placement::residents`). ani_sloth 4 × 4 en (8, 3) :
clé `0x030b4000`, entre un marcheur derrière (`0x03084001`, case (8, 2)) et
un marcheur devant (`0x030cc001`, case (12, 4)).

## 2. Deux occupants sur la même case — la distance, et sa limite

- `0071bbb4` (choix de direction, « deux cases libres dans l'axe ») et
  `0071b70c` (case cible) ne consultent **que la grille** (slot `+0xf8` =
  `0071f2d8`, décompilé : `(case & 1) || (case & 0x800) || case == 2`, puis
  `(case & 0x400) == 0`). Aucun chemin d'acteur n'écrit la grille
  (appelants de `0065ced4`, `0065cffc`, `0065cf68` relevés). Ce ne sont donc
  pas ces deux pistes.
- La seule règle entre acteurs est une **distance minimale** : dans
  `0071ee64` (slot `+0x10`, décompilé), `0071b84c` / `0071b9b8` comptent un
  autre acteur dont l'horloge sociale `+0x2c8` a expiré (`0071b970`,
  `60000` ms) et dont l'emprise recouvre la nôtre élargie du rayon `0xc1 = 2`
  (`0071b910` ; emprise d'un acteur = `1 × 1` par `0073b304`, donc
  `|dx| ≤ 2`, `|dy| ≤ 2`). Effets : arrêt d'un marcheur quand un autre
  marcheur est à deux cases, au plus une fois par `0x1389` = 5001 ms ; et
  branche sociale tous les 60000 ms (`0071e660` / `00721f44` : arrêt,
  animation `variante × 9 + 4`, remise de `+0x2c8` et de `+0x330`).
- **Aucune de ces règles n'interdit deux acteurs sur une même case** : un
  acteur arrêté n'est pas vu par `0071b9b8(param, 1)` et une horloge sociale
  fraîche retire l'acteur du compte pendant 60 s. Mesure sur la grille réelle
  du cache, 300 000 images (80 min) : 4 521 images sur une même case (1,5 %),
  dont 758 les deux arrêtés. Le client reproduit maintenant le mécanisme tel
  quel ; il ne fige plus les acteurs (l'ancienne branche sociale sautait la
  machine d'état sans remettre `+0x2c8` à l'heure).

Correctif (`walkers.rs`) : `HALF = [24, 12]` (DAT_01986850/54 relus à
`0x1986850`/`0x1986854`, le facteur 2 de `CELL = [12, 6]` disparaît), rayon
d'arrivée `DAT_0198684c >> 2` = 6 (0071b508 et 0071c0fc), `overlaps()` avec
l'emprise 1 × 1 (`0071b910`), `social_expired()` (`0071b970`),
`neighbour(index, now, walking)` (`0071b84c` / `0071b9b8`), branche sociale
`0071e660`/`00721f44`.

## Contrôles

- `cargo test --locked -p reborn-app loading::` : 53 tests, 0 échec.
- Application lancée sur le cache (`REBORN_HUD_PREVIEW=market
  REBORN_P55_LANG=1`), 12 s sans erreur : « 762 placements dont 2 marcheurs
  actifs » (l'habitat entre désormais dans la liste).
- Sonde temporaire de simulation (retirée) : 300 000 images, chiffres du § 2.
- Aucune capture (consigne) : le propriétaire juge l'écran.

## Ce qui reste ouvert / `UNKNOWNS` proposés (intégrateur)

1. `0071b84c` compte aussi les éléments de couche `+0x2b0` 0 et 1
   (`0071ba80`, `0071bb18`) : la valeur de cette couche n'est écrite nulle part
   pour nos objets de `start.data` ni pour l'habitat dans le dump. Le test de
   voisinage reste limité aux acteurs ; la salutation aux bâtiments n'est pas
   reproduite.
2. La salutation est tirée par `004a4470(UI, 0, 100)` (générateur horodaté
   `007298d4`, pas le LCG 0072ac14) : le client salue à chaque branche
   sociale au lieu des seuils `0x13`/`0x14`/`0x27`.
3. Le repli de `0071bbb4` après dix tirages (`0065d6cc` + `0073c23c`) reste
   non reproduit.
4. `0071ee64` saute tout pour un acteur dont `+0x310` est nul ; le client
   n'a pas ce drapeau (les acteurs sont toujours actifs, comme après
   006c57b8).
5. Le symptôme « deux occupants sur la même case » persiste à 1,5 % des
   images dans le binaire lui-même : à confronter à une capture de l'original
   avant d'inventer une règle qui n'y est pas.

## Commandes

```bash
cargo test --locked -p reborn-app loading::
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
