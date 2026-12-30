# 153 — La case de Manny : les parcelles ouvertes descendent à y = 13

Lot `v1-manny`. Sources : `libiceage.so` ARM64 privé (adresses Ghidra =
ELF + 0x100000), dump `~/tmp/reborn-exports/all.txt`, cache privé
`/var/tmp/reborn-p55.qVWSpREh`, [142](142-h1-emplacement-4.md). Aucune
capture, aucune vérification visuelle.

## 1. Ce que le lot précédent avait manqué

[125](125-v1-positions.md) rejouait `0065d4f0` sur une grille où seules les
deux parcelles `7 × 7` de `004bba68` étaient rouvertes (`y ≤ 6`). Il en
sortait `(10,6)` pour Sid et `(4,6)` pour Manny (route `0x802`). Le retour
du propriétaire est pourtant : Manny doit être plus bas à gauche, Sid semble
bien.

La grille réelle du village n'est pas celle-là : le chargeur rouvre ensuite
chaque parcelle sur **`7 × 14`**. La zone ouverte couvre `x ∈ [0, 13]`,
`y ∈ [0, 13]` pour les deux parcelles de `start.data`, `(0,0)` et `(7,0)`.

## 2. La chaîne établie par le binaire

| Étape | Source | Effet |
| --- | --- | --- |
| 1 | `004bba68` (boucle des parcelles) | `0065cf68(grille, x, y, 7, 7, 0x400)`, puis un `land_lock` par parcelle avec `+0xe4 = 1` (`004bbe6c`/`004bbe70`, `004bbee8`) ; pose ensuite les objets de `start.data` |
| 2 | `004c743c` (appelée par `00536708`, `005060c8` et `00537514`) | pour chaque `land_lock` de type `99` avec `+0xe4 == 1` : `0065cf68(grille, x, y, modèle+0x13c, modèle+0x13a, 0x400)` |
| 3 | `004bd1a8` → `0068455c` | crée le modèle (99,0) `land_lock` avec `+0x13c = 7` (largeur) et `+0x13a = 14` (hauteur) ; `0065cf68` boucle `x` sur `param_4` et `y` sur `param_5` |
| 4 | `005060c8` | ordre exact : `004ba4fc`, `004bb754` (`0065bdbc` remet `0x401`, puis `004bba68`), `004c743c`, puis `006cc45c` (création des acteurs), puis `006c57b8` |
| 5 | `006cc798` | recherche `0065d37c` avec le masque `0x801` depuis les origines |
| 6 | `0071ee64` (`LAB_0071f0bc`) | `0071f2d8` : `0x001` est franchissable → ni `0065d4f0` ni `0073c23c` |

`0073cdfc`, appelée par `006cd254` juste après la recherche, écrit le monde
`0065bfd0`/`0065c000` = `project(cell)` dans `+0x240/+0x244` (pas de
`+24`). `0073c23c` n'ajoute `project(cell + 1) = project(cell) + (0,24)` que
dans le téléportement qui suit `0065d4f0` sur une case non franchissable ;
il s'applique de la même façon aux deux acteurs.

Sur la grille réelle, les deux origines sont libres :

| Acteur | Origine `006cc798` | Cellule après `004c743c` | `0071f2d8` | `0065d4f0` |
| --- | --- | --- | --- | --- |
| 0 Sid (slot 5, `46_005`) | `(10,7)` | `0x001` | franchissable | jamais appelé |
| 1 Manny (slot 3, `46_003`) | `(4,13)` | `0x001` | franchissable | jamais appelé |

Les objets posés hors des `7 × 7` gardent leur masque après `004c743c`
(ex. l'arbre `(0,10)` devient `0x046`, la route `(4,6)` reste `0x802`). Sur
le cache, la sonde de rejeu a rendu :

- avant `004c743c` (grille `7 × 7`) : `first_free(10,7) = (10,6)` et
  `first_free(4,13) = (4,6)` — l'ancien résultat ;
- après `004c743c` : `(10,7) = 0x001`, `(4,13) = 0x001`, `(10,14) = 0x401` ;
  Sid reste `(10,7)` monde `[72, 204]`, cible `[48, 228]` (voisine `(10,8)`),
  anim `6` ; Manny reste `(4,13)` monde `[-216, 204]`, cible `[-192, 228]`
  (voisine `(5,13)`), anim `5`.

Manny passe ainsi de `(-48, 144)` à `(-216, 204)` : `x+y` de `10` à `17`
(plus bas) et `x−y` de `-2` à `-9` (plus à gauche), exactement le décalage
signalé par le propriétaire.

## 3. Sid

Le binaire ne distingue pas les deux parcelles : `004bba68` met `+0xe4 = 1`
sur les deux `land_lock` de `start.data`, et `004c743c` rouvre donc `7 × 14`
pour `(0,0)` **et** `(7,0)`. L'origine `(10,7)` de Sid est libre elle aussi :
Sid passe de `(10,6)` / `(96, 216)` à `(10,7)` / `(72, 204)`, soit un pas
`(x+1, y+1)` de plus (monde `(-24, -12)`), cible `(10,8)`. Le changement est
faible à l'écran et ne contredit pas le « Sid semble bien » du propriétaire ;
conserver `(10,6)` aurait exigé une ouverture asymétrique des parcelles
qu'aucune source ne porte.

## 4. Ce que chaque point de la consigne devient

1. **Case finale de Manny** : `(4,6)` n'est jamais atteinte ; l'origine
   `(4,13)` est libre avec la grille réelle (`004c743c`), donc `0065d4f0`
   n'est pas appelée. Le balayage sur route `0x802` de l'ancien lot était
   l'effet de l'ouverture `7 × 7` incomplète.
2. **Décalage plus bas à gauche** : `(4,13)` satisfait `x+y` plus grand et
   `x−y` plus petit que `(4,6)` ; aucune autre case n'était nécessaire.
3. **Origine de Manny** : le tableau `[ (10,7), (4,13), (7,9) ]` est indexé
   par `+0x340` ; l'acteur 1 (Manny) prend bien l'indice 1, `(4,13)`.
4. **Projection `+ (0,24)`** : `0073c23c` l'applique identiquement aux deux
   acteurs, mais seulement au téléportement (`0065d4f0` sur case non
   franchissable). Au chargement, `006cc798` → `006cd254` → `0073cdfc` pose
   `project(cell)` pour les deux, sans `+24`.

## 5. Changements

- `crates/reborn-app/src/loading/walkers.rs` :
  - `village_cells` ajoute la passe `004c743c` : `release(7 × 14, 0x400)`
    sur chaque parcelle de `map.plots`, après les `occupy` des objets ;
  - le test `actors_start_on_their_first_free_cells_and_world` devient
    `actors_stay_on_their_free_origins_once_parcels_expand_to_y13` : il
    vérifie d'abord que la grille `7 × 7` rendait `(10,6)` / `(4,6)`, puis
    que la grille `7 × 14` laisse les deux origines libres, intactes après
    `update(0)` (Sid `(10,7)` monde `[72, 204]` cible `[48, 228]` anim `6` ;
    Manny `(4,13)` monde `[-216, 204]` cible `[-192, 228]` anim `5`), avec
    route et mur conservés.
- `cargo test --locked -p reborn-app` : 106 réussis.

## 6. Inconnues

Aucune nouvelle valeur sans source. Aucun changement dans `UNKNOWNS.md`
(fichier réservé à l'intégrateur).
