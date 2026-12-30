# Relais `h1-emplacement` — écart H1 (habitat au mauvais endroit)

**Corrigé : la case proposée passe de `(8, 3)` à `(10, 3)`.** La cause
n'était pas le filtre de création mais la **case de départ** : `00497504`
lit le centre caméra `DAT_019ac348`, que l'initialiseur statique construit
avec la projection de la case `(49, 49)` (le milieu de la carte). Le client
lui passait l'ancre `(-56, 147)` écrite en `004c51dc`, d'où un départ en
`(4, 7)` et une proposition décalée.

Sources : [127-h1-emplacement.md](../../research/127-h1-emplacement.md).

## Commandes exactes

```bash
git status -sb
cargo test --locked -p reborn-core static_map
cargo test --locked -p reborn-core placement_tests
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_BENCH_FRAMES=10 REBORN_MODE=0 \
  LIBGL_ALWAYS_SOFTWARE=1 ./target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
```

Sortie du diagnostic : `Contrôle P19 depuis [49, 49] vers (10,3), sans achat.`

## Ce qui a été fait

1. **Relecture de `004c4278`** (absente du dump) en `llvm-objdump`
   (`0x3c4278`–`0x3c54f8`, adresse Ghidra = adresse fichier `+0x100000`).
2. **U034 fermée.** `w20 = 0` dans tous les cas (`00832968` écrit
   `~isHDPlusData & 1` dans `UI+0xe8`, relu par `00832a3c` ; `004c4584` ou
   `csel` à `004c457c`). Le filtre de `004bba68` n'est actif que si
   `004ba74c` rend un `IceAgeMap` non vide ; sans fichier, `004c4628`
   appelle `004bba68` avec `param_3 = 0`.
3. **U035 fermée.** `004c6014` n'a qu'un appelant (`004c474c`, branche
   `w20 == 2`), inatteignable depuis cette étape.
4. **La cause réelle : le centre caméra.**
   - `00497504` lit `DAT_019ac348`/`DAT_019ac34c` ; l'ancre est
     `DAT_019ac2e8` (deux structures distinctes).
   - L'initialiseur statique (`0x2c9e7c`) appelle `0086974c` avec
     `0065bfd0(49, 49)`, `0065c000(49, 49)` et le zoom `1.0` → centre
     caméra `(0, 1176)`.
   - `00498d84` pose le pixel au centre de l'écran : le terme en pixels de
     `00497504` est nul, il reste `(int)centre caméra` → case `(49, 49)`.
   - Aucun écrivain du centre caméra avant le panneau : seul le pincement
     (`00552ddc`) le recopie depuis l'ancre.
5. **Correctif** dans `crates/reborn-app/src/loading/village.rs` :
   `CAMERA_CELL = [49, 49]` et
   `let cell = GRID.cell(GRID.project(CAMERA_CELL))?;` à la place de
   `GRID.cell(CENTER)`. `CENTER` (l'ancre) reste l'origine du rendu.
6. **Filtre de création implanté** : `tutorial::static_map_creates`
   (004bba68, `004bc028`–`004bc144`), `tutorial::first_habitat_anchor_filtered`,
   `tutorial::CELLS`. Depuis `(49, 49)`, la branche filtrée et la branche
   du profil neuf rendent toutes deux `(10, 3)`.
7. **Tests déterministes** : `village::placement_tests::fresh_profile_replay_proposes_10_3`
   (départ `(49, 49)`) et
   `tutorial::tests::static_map_creation_filter_uses_the_four_thresholds`.

## Rejeu mesuré (cache `/var/tmp/reborn-p55.qVWSpREh`)

| Départ | Filtre | Proposition |
|---|---|---|
| `(4, 7)` (ancre, ancien) | non | `(8, 3)` |
| `(4, 7)` | oui (41/55/69/97) | `(4, 3)` |
| `(49, 49)` (centre caméra) | non | **`(10, 3)`** |
| `(49, 49)` | oui (41/55/69/97) | **`(10, 3)`** |

## Ce qui reste ouvert

- **U037** — présence d'un `IceAgeMap` au tout premier chargement : sans
  effet désormais, les deux branches rendent `(10, 3)` depuis `(49, 49)`.
  `004b5114` est appelée en `004c4760`, à la fin de la même étape de
  chargement, donc le fichier existe dès la deuxième entrée.
- **U036** — case attendue par l'original : plus de valeur chiffrée
  consignée, c'est l'essai du propriétaire qui tranche.
- L'essai du propriétaire et la comparaison visuelle.

## Interface attendue côté client

`tutorial::first_habitat_anchor` garde sa signature ; seule la case de
départ change dans `loading/village.rs`. Le journal affiche désormais
`Contrôle P19 depuis [49, 49] vers (10,3), sans achat.`
