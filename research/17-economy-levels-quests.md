# 17 — Niveaux/XP et prérequis de quêtes (Ghidra)

Décodé le 26 décembre 2026 depuis `libiceage.so` (projet Ghidra analysé,
base d'image `0x100000` : adresse Ghidra = vaddr + `0x100000`).
Confiance **élevée** (code décompilé + données vérifiées sur les 1 320 quêtes).

## Niveaux / XP — table `21_011`

- Chargeur : `FUN_0049f9fc(manager, 0xb, &len)` (archive 21, blob 11),
  appelé par `FUN_007156e8` (`FUN_007156e8` relit le seuil du niveau courant).
- Format confirmé : `u32 count` (25), puis 25 × `(u32 level, u32 xp_to_next)`,
  `level` = contrôle séquentiel `1..25`, `xp_to_next` = XP nécessaires pour
  passer du niveau `level` au niveau `level + 1`.
  La lecture réelle seek à `(level << 3) | 4`, c.-à-d. l'enregistrement
  d'index `level` (le premier champ doit valoir `level + 1`), donc
  l'enregistrement 0 est inutilisé et les enregistrements 1..24 sont les
  seuils des niveaux 1..24 (niveau max 25).

Seuils lus (`xp_to_next`) :

```
niveau  1→2   2→3   3→4   4→5   5→6   6→7   7→8   8→9   9→10  10→11
XP         1     3     5    10    25    50    75   100   150    250
niveau 11→12 12→13 13→14 14→15 15→16 16→17 17→18 18→19 19→20 20→21
XP       350   500   750  1000  1750  2500  3000  4000  5000  6000
niveau 21→22 22→23 23→24 24→25
XP      7000  8500 10000 12000
```

- `FUN_0071590c` (level up) : `xp = max(0, xp - threshold)`, `level++`,
  puis relit le seuil du nouveau niveau. L'XP stockée dans `IceAgePlayerVO`
  est donc la progression **dans le niveau courant**, pas l'XP totale.
- Implémenté : `reborn_formats::tables::{parse_levels, level_steps}`,
  `reborn_core::Game::set_level_steps` / `add_xp` (report du reliquat),
  chargé par `reborn-app` depuis `~/iav-cache/tables/21_011.bin`
  (`progress::load_levels`). Exemple : `levels_check`.

## Prérequis de quêtes — `21_003`

Le parseur d'enregistrement (`FUN_0087108c`) lit, dans l'ordre :

1. `str name`
2. `u32 a`, `u32 b`
3. `u16 nprereq`, puis `nprereq` × `(u16 mode, str value, u16 extra, str quest)`
   (objet de 0x38 octets, `FUN_008bec80`) — **4 emplacements** dans la table livrée.
4. `u16 ntask`, `ntask` × `str task` (3 emplacements, vides inclus)
5. `u32 reward_a`, `reward_b`, `reward_c`
6. `str entity`, `str loc_intro`, `u32 intro_flag`
7. `str loc_title`, `str loc_hint`, `str loc_end`
8. `u32 quest_id`, `str condition`
9. `u32 flags[4]`
10. `u16 n_extra`, `n_extra` × `u16`, puis `u32`, `u32`

L'ancien parseur supposait 7 `u32` après `condition` : correct tant que
`n_extra <= 1` (1 318 quêtes), mais faux pour les 2 quêtes à `n_extra == 2`.
Le parseur séquentiel ci-dessus lit les 1 320 quêtes sans heuristique.

### Sémantique des prérequis (`FUN_006ca0c0`)

Tous les emplacements non ignorés sont combinés en **ET** :

| `mode` | Effet |
|---|---|
| 0 ou 3 | ignoré |
| 1 | la quête nommée dans `quest` doit être terminée |
| 2 | le niveau du joueur doit être ≥ `atoi(value)` |
| 4 | autre test (compare un champ de zone) — absent de la table |

Exemples : `Decoration1` (mode 0, `KungFuScrat1`, `Placement1`, vide),
`Placement1` (niveau 2 + `Breeding1`), `Breeding1` (niveau 2), `Aardvak1`
(niveau 17 + `Expansion3`).

Implémenté : `reborn_formats::quests::{Prereq, parse_quests}` avec
`Prereq::min_level()` / `required_quest()`.

### Remarques

- La signification de `a`, `b`, `reward_*`, des 4 `flags` et des deux `u32`
  de fin n'est pas encore confirmée en jeu (les récompenses XP/pièces restent
  une hypothèse à valider par playthrough).
- Les 212 `.mpc` absents de l'APK et les stubs BSPRITE restent hors périmètre.
