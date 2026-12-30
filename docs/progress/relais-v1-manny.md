# Relais `v1-manny` — la case de Manny et Sid

Lot court sur la case de départ de Manny, sans changer Sid au-delà de ce que
le binaire impose. Sources : [153-v1-manny.md](../../research/153-v1-manny.md),
[142-h1-emplacement-4.md](../../research/142-h1-emplacement-4.md).

## Établi

1. La grille des marcheurs (`walkers::village_cells`) ne faisait que les
   `7 × 7` de `004bba68`. `004c743c` rouvre chaque `land_lock` (`+0xe4 = 1`)
   sur **`7 × 14`** avec le modèle (99,0) créé par `004bd1a8` → `0068455c`
   (`+0x13c = 7`, `+0x13a = 14`). La grille réelle couvre `y ∈ [0, 13]`.
2. `005060c8` enchaîne `004bba68`, `004c743c`, puis `006cc45c` : les acteurs
   sont créés après l'ouverture `7 × 14`.
3. Les origines `006cc798` `(10,7)` (Sid) et `(4,13)` (Manny) sont alors
   `0x001`, franchissables par `0071f2d8` (`0x001` et pas de `0x400`).
   `0065d4f0` et `0073c23c` ne sont donc pas appelés au premier tick ;
   `006cc798` → `006cd254` → `0073cdfc` pose `project(cell)` :
   - Sid : `(10,7)`, monde `[72, 204]`, cible `[48, 228]` (`(10,8)`), anim 6 ;
   - Manny : `(4,13)`, monde `[-216, 204]`, cible `[-192, 228]` (`(5,13)`),
     anim 5.
4. Manny est bien plus bas à gauche : `x+y` 17 > 10, `x−y` -9 < -2. Le
   balayage `0065d4f0` qui donnait `(4,6)` venait de l'ouverture `7 × 7`
   incomplète.
5. Le `+ (0,24)` de `0073c23c` reste identique pour les deux acteurs, mais
   n'intervient qu'au téléportement d'une case non franchissable ; au
   chargement, le monde est `project(cell)`.
6. Sid suit le même décalage d'une case : `(10,6)` → `(10,7)`, monde
   `(96,216)` → `(72,204)`. Aucune source ne distingue les deux parcelles :
   `004bba68` marque les deux `land_lock` et `004c743c` les rouvre toutes
   deux. Garder Sid à `(10,6)` aurait été une valeur sans source.

## Modifications

- `crates/reborn-app/src/loading/walkers.rs` :
  - `village_cells` : passe `004c743c` (`release 7 × 14, 0x400` par
    parcelle, après les objets) ;
  - test `actors_stay_on_their_free_origins_once_parcels_expand_to_y13`
    (remplace `actors_start_on_their_first_free_cells_and_world`) : prouve
    l'ancien `(10,6)`/`(4,6)` sur `7 × 7`, puis les origines libres et les
    positions finales sur `7 × 14`, route et mur conservés.
- `cargo test --locked -p reborn-app` : 106 réussis.
- Sonde temporaire retirée ; aucun autre fichier modifié.

## Limites

- Aucune vérification visuelle ni capture : le propriétaire juge l'écran.
- Le propriétaire dit « Sid semble bien » ; le binaire le place pourtant sur
  `(10,7)` et non `(10,6)`. C'est la seule valeur sourcée ; à confronter à
  l'essai.
