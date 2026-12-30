# Relais — lot `v3-ocean` (V3, océan visible au zoom du tutoriel)

Consigne : [`docs/prompts/relais-v3-ocean.md`](../prompts/relais-v3-ocean.md).
Digest : [`docs/evidence/V3-ocean.md`](../evidence/V3-ocean.md).
Note de calcul : [`research/110-v3-ocean.md`](../../research/110-v3-ocean.md).
Dump privé : `~/tmp/reborn-exports/all.txt`. Aucune capture (consigne).

## Résultat

**Aucun code de dessin modifié, aucune valeur inventée.** Le calcul demandé
place l'entrée à l'écran, avec des valeurs toutes sourcées ; le seul maillon
non établi est l'état de la **caméra de départ** au début du nœud P55.

| Question | Réponse sourcée |
| --- | --- |
| Où est `ld_water` ? | `start.data` l. 505 : `(16,-24)` ; modèle `21_001` `w=h=5` → `(960,24)` par `0073c23c`, `0065bfe4`, `0065c014`. |
| Quel facteur écran ? | `004c78b8` (0,5) × `006e21f8("/58", 6)` (2,0) × zoom = **zoom** ; `UI+0x11e50` = **1,0** (deux seules écritures, l. 240570 et 283307). |
| Quelles bornes à l'écran ? | Deltas d'image de la frame 0 : `(−510,−109)`..`(498,143)`. Canevas 955×522 → 1170×640, ancre `(585,320)`. Au zoom 1 : **1091..2099 × 88..340**, soit 79 px visibles. |
| Quand sort-elle ? | `506·z + 585 = 1170` → z = **1,156**, atteint **130 ms** après le début de l'interpolation. Toute l'attente de 1000 ms la montre. |
| Y a-t-il une condition de visibilité ? | **Non** : `0073bc40` contourne le test d'écran dès que `+0x141` est non nul et `0066545c` ne produit pas de test de nom exploitable (`00475988` est `void`). `00551f60` ne saute que `panorama`, `ld_fish*`, `ld_ice*`, `dino_tree*` `rocks*` `river*` et seulement sous `param_5` non nul. |
| Table de carte du profil neuf ? | **Hors de cause** : `start.data` est le seul fichier du cache portant l'entrée `ld_water` exacte (les `start_update*` n'ont que des `ld_water_*`). Décalage de carte nul (`0 0 11000 11000`). |
| Caméra de départ ? | `00869888` recopie le centre **courant** en `[2],[3]` et `00869948` recopie le zoom **courant** `[0xe]` en `[0x10]` : l'interpolation part de la caméra courante, pas de la cible. Le client force les deux au point visé. Le constructeur `0086974c(x,y,zoom)` n'a **aucun appelant** dans le dump. |

Douze entrées seulement tombent dans le canevas au zoom 1, dont dix de la
famille `ld_water*` (sprite 600) ; au zoom 2,2 il ne reste que
`fun_stonedrawingwall`. Détail chiffré dans la note.

## Modifications

- `crates/reborn-app/src/loading/village.rs` — **test seul** :
  `water_bounds_leave_the_reference_canvas_during_the_zoom` fixe les bornes
  projetées de l'entrée aux zooms 1, 1,156 et 2,2 et l'instant de sortie.
  Aucune ligne de production touchée.
- `research/110-v3-ocean.md` — la note de calcul.
- `docs/progress/relais-v3-ocean.md` — ce fichier.

Aucun autre fichier : `village.rs` reste par ailleurs intact pour le lot
`v1-marche`.

## Commandes lancées

```bash
python3 tools/cases.py --addr 0x73bc40 --show --lines 40   # filtre 0073bc64
python3 tools/cases.py --addr 0x66545c --show              # marqueur +0x141
python3 tools/cases.py --addr 0x551f60 --show --lines 90   # boucle de dessin
python3 tools/cases.py --addr 0x73c23c --show              # position monde
python3 tools/cases.py --addr 0x6e21f8 --show --lines 120   # facteur /58 indice 6
python3 tools/cases.py --addr 0x869bcc --show --lines 40    # projection écran
python3 tools/cases.py --addr 0x869948 --show --lines 40    # zoom courant → cible
python3 tools/cases.py --addr 0x8699fc --show --lines 60    # interpolation
python3 tools/cases.py --addr 0x86974c --show               # constructeur caméra
grep -n "0x11e50" ~/tmp/reborn-exports/all.txt              # 1,0 aux deux seuls sites
cargo test --locked -p reborn-app water_bounds              # 1 test, 0 échec
./dev check                                                 # en fin de lot
```

## Ce qui reste non vérifié

- **Aucune comparaison visuelle** : par consigne, le propriétaire juge l'écran
  avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
- Le chemin de dessin `0073be98`–`0073c094` est absent du dump (trou entre
  `FUN_0073bdf4` et `FUN_0073c1b0`) : l'application du zoom et de `UI+0x11e50`
  y est reprise du digest, pas relue ici.
- Un retrait ou un masquage du sprite reste **non sourcé** et n'a pas été fait.

## Inconnues proposées pour `UNKNOWNS.md`

- **U0xx — caméra de départ du village.** `FUN_0086974c(x, y, zoom)` n'a
  aucun appelant dans le dump ; on ne sait ni le centre ni le zoom courants
  au moment où le nœud P55 (`006f3e5c`) demande `(−56,147)` en 2,2. Or
  `00869888`/`00869948` interpolent **depuis la caméra courante**. Le client
  force `from = target = (−56,147)` et `zoom = 1,0`. Avec ces valeurs, l'eau
  entre de 79 px sur 1170 ; il suffirait d'un centre `x < −135` (ou d'un zoom
  initial ≥ 1,16) pour qu'elle reste hors écran. À trancher avant de
  corriger quoi que ce soit au bord du canevas.
