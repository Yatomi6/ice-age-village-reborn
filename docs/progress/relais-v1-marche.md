# Relais `v1-marche` — V1, faire marcher les occupants

**Résultat : les deux QuestNPC marchent.** Le verrou du lot `v1-marcheurs`
(« qui écrit `+0x2b8` non nul ? ») est levé : `0071b45c` est le seul écrivain
du champ, et il est atteint non nul par `0071ed0c`, appelé par `0071ee64` —
la mise à jour QuestNPC, slot `+0x10` de la table `01934c40`, créée dans une
copie jetable du projet Ghidra. La marche est implémentée avec ses sources.

Sources : [108-v1-marche.md](../../research/108-v1-marche.md).

## Ce qui est établi

1. **`0071b45c` est le seul écrivain de `+0x2b8`** (ligne 489737 du dump) ;
   la valeur écrite est son second argument.
2. **`0071ed0c` a un appelant** : `0071ee64`, absent du dump, décompilé par
   `DecompNew.java` sur `/tmp/ghidra_proj_v1marche` (`-noanalysis`). C'est le
   slot `+0x10` (relocation `1834c50` → `61ee64`). L'hypothèse « slot
   virtuel » est donc **confirmée**, `0071ed0c` n'étant pas dans la table.
3. **Le déclencheur** : `0071ee64` n'appelle `0071ed0c` qu'après `0xfa1`
   (4001 ms) sans direction (`+0x320`, horodatage). Le parcours est
   `00551770` (éléments du village vivant, `UI+0xacd`) → slot `+0x10` →
   `0071ee64` → `0071ed0c` → `0071bbb4` (direction) → `0071b45c` (+0x2b8 ≠ 0)
   → `0071c0fc` → `0071b508` (le pas).
4. **`0071f2d8` (franchissable)** : `(case & 1) || (case & 0x800) || case == 2`
   et `(case & 0x400) == 0`. Les parcelles déverrouillées (`0x001`) sont
   franchissables, les cases `0x401` (verrou de parcelle, research/26) non.
5. **La sortie de l'impasse** : `LAB_0071f0bc` de `0071ee64` — hors d'une case
   franchissable, `0065d4f0` (masque `0x6f0`, surcharge `0x6f4`, limite 100)
   cherche la première case libre et `0073c23c` y pose l'acteur. Sans elle,
   les deux acteurs — posés sur des cases `0x401` — ne peuvent pas bouger :
   c'est ce que le damier de `start.data` montre (`(10,7)` et `(4,13)` valent
   1025, seul `(10,6)` vaut 1).
6. **Vitesses** (`0071b12c` → `0071e58c`, table `UI+0x728`) : 0,6 pour
   l'acteur 0 et 0,56 pour l'acteur 1, écrites en `+0x318 = vitesse × 24` et
   `+0x31c = vitesse × 12`.
7. **Durée d'un trajet** : `0071b7fc`, `rand % 4000 + 8000`.

## Ce qui a été fait

- `crates/reborn-app/src/loading/walkers.rs` : `Herd` (grille de collision,
  tirage `007297f4`, réglages `21_000` 0xc0 et 0xc1), `Walker` avec ses
  champs `+0x2b8`, `+0x2c8`…`+0x330`, puis `0071f2d8`, `0071bbb4`, `0071b45c`,
  `0071b70c`, `0071b508`, `0071c0fc`, `0071ee64` et `0065d4f0`/`0073c23c`.
- `crates/reborn-app/src/loading/village.rs` : `Herd` dans `Projection`
  (`RefCell`), mise à jour dans `draw` avant le tri, position et index
  d'animation vivants pour les acteurs.
- Sept tests déterministes dans `walkers.rs` : bits de franchissabilité,
  départ après 4001 ms, pas d'une seconde à la vitesse de la table, collage
  sur la cible devant une case fermée, arrêt sur l'animation d'arrêt, choix
  de direction (axe vérifié, direction rendue, repli à 0), voisinage.

## Commandes exactes

```bash
cp -a /home/yatomi/tmp/ghidra_proj_shop /tmp/ghidra_proj_v1marche
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /tmp/ghidra_proj_v1marche iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript DecompNew.java 0x71ee64 0x71f2d8
python3 tools/cases.py --addr 0x71b45c --show
python3 tools/cases.py --called-by 0x71b45c
python3 tools/cases.py --addr 0x71ee64 --show
cargo test --locked -p reborn-app walkers
cargo test --locked -p reborn-app
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Contrôle en marche (journal temporaire, retiré ensuite) : sur le cache du
propriétaire, l'acteur 0 part de `(10,7)`, rejoint `(10,6)` par
`0065d4f0`/`0073c23c`, puis parcourt `(9,6)`, `(9,5)`, `(9,3)`, `(9,0)`,
`(9,1)`, `(10,2)`, `(11,3)`… avec les directions 1 à 4 et les animations de
marche 0 à 3 ; l'acteur 1 suit le même cycle depuis `(4,13)`.

## Ce qui reste ouvert

- **Branche sociale** de `0071ee64` (`(now − +0x2c8) > 60 000` ms et un autre
  acteur à moins du réglage `21_000` 0xc1 = 2 cases) : elle joue une
  salutation (`0071e660`, `00721f44`, `0070c5a4`) avec l'emprise
  `+0x288`/`+0x28c` de l'acteur, non modélisée. Le test de voisinage est en
  place avec une emprise nulle ; quand il est vrai, la machine d'état est
  sautée comme dans le binaire, sans la salutation.
- **Tri en mouvement** : `0073b768` réinsère l'acteur dans la liste triée à
  chaque changement de case ; la clé est recalculée (`0071c298`) mais la
  liste des placements n'est pas réordonnée.
- **Échelle du monde** : la scène projette les cases en `half = [24, 12]`, le
  binaire en `DAT_01986850/54 = 12/6`. Cibles et vitesses suivent l'échelle
  de la scène ; l'écart lui-même appartient au lot `v1-taille`.
- **Repli `0065d6cc`** de `0071bbb4` (aucun axe libre après dix tirages) :
  l'acteur reste alors à l'arrêt.
- **`*PTR_DAT_01984190`** : le second test de la branche d'inactivité de
  `0071ee64` n'est pas levé ; le drapeau est supposé nul.

## Inconnues proposées pour `UNKNOWNS.md`

- **V1-e — salutation entre marcheurs** : `0071ee64` branche sociale
  (`0071e660`, `00721f44`, `0070c5a4`) et emprise `+0x288`/`+0x28c`, posée
  par le slot `+0x48` de `0073b144` ; non reproduite.
- **V1-f — tri dynamique des acteurs** : `0073b768` réinsère l'acteur après
  chaque case franchie ; la liste des placements garde l'ordre du chargement.
