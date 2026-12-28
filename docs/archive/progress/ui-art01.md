# ART01 — Validation des index de modules

Remise du 28 décembre 2026, base `76fc0bb4116340028b8e16974102859d60fd61c1`,
branche agent/ui-lot-art01-fau01, worktree isolé. Écriture limitée à
`crates/reborn-formats/src/bsprite.rs` et à cette note. Travail sans Ghidra,
sans capture et sans cache propriétaire en test.

## Décisions

1. **Indice compact FModule/AFrame** — appliquer la règle documentée
   (`research/05` §Lecture à l’exécution, `research/32` §Du fichier aux tables) :
   `octet | ((flags >> 6) << 8)`. Les bits 6–7 de `flags` deviennent les bits
   8–9 ; les bits 4–5 sont ignorés. Nouveaux helpers publics
   `fmodule_index(&FModule)` et `aframe_index(&AFrame)`.
2. **Octet 255** — ce n’est pas une sentinelle : l’ancien `continue` sur
   `fm.module == 255` supprimait une vraie entrée et ignorait les bits hauts.
   Le couple `(255, 0xC0)` donne l’indice 1023, résolu s’il existe dans
   `modules`, sinon ignoré par le bornage.
3. **Bornes** — toutes les lectures de `fmodules`, `frames` et `modules`
   passent par `get`/`saturating_add` ; une référence hors plage ou une liste
   vide ne panique pas et ne produit aucun pixel. La référence hors plage
   n’est pas confondue avec une corruption de l’en-tête, qui reste rejetée par
   le parseur (`None`).
4. **Compteurs sur disque** — les préfixes `Frame.fmodule_count` et
   `Anim.aframe_count` sur deux octets sont réduits à l’octet bas, comme le
   lecteur client (`0x78a524`, `0x78ad74`, `research/32`). Les octets hauts non
   nuls ne multiplient plus les boucles.
5. **Exception polices** — la règle `(frame - 1) % 1024` de `research/25`
   reste circonscrite aux polices séquentielles (marqueur + avance + image,
   index court désactivé, nombre de frames = modules + 1). Son accès au premier
   FModule est désormais borné.
6. **Sans branchement `main.rs`** — `compose_frame` et `anim_first_frame`
   restent les points d’entrée existants ; l’application utilise déjà
   `compose_frame` pour les polices et les exemples. Aucun site `main.rs` à
   modifier.

## Constats et mesures

| Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|
| FModule `(module = 255, flags = 0xC0)`, 1024 modules | `compose_frame` | `fmodule_index` + bornage `modules.get` | En-tête BSPRITE synthétique | Indice 1023, pixels du module 1023 | Pixels bleus du module 1023, pas de saut sentinelle | Élevée (règle documentée + test) |
| FModule `(255, 0)` avec 1024 modules | `compose_frame` | `fmodule_index` | En-tête synthétique | Indice 255 | Pixels rouges du module 255 | Élevée |
| FModule `(255, 0xC0)` avec 4 modules | `compose_frame` | `modules.get` | En-tête synthétique | Hors bornes ignoré, sortie transparente | `None` de module, 4 octets à zéro, aucun panique | Élevée |
| Listes vides (`modules` vide, `fmodules` vide, `fmodule_count = 0`) | `compose_frame` | boucle bornée | En-tête synthétique | Aucun pixel, pas d’erreur | Sortie transparente | Élevée |
| AFrame `(frame = 255, flags = 0xC0)` | `anim_first_frame` | `aframe_index` | En-tête synthétique 1024 frames | Indice 1023 | Frame 1023 composée | Élevée |
| AFrame hors bornes | `anim_first_frame` | `frames.get` via `compose_frame` | En-tête synthétique tronqué à 4 frames | Aucune frame produite | `None` | Élevée |
| Compteur `0x0102` / `0x0203` en `u16` | `parse_bsprite_header` | lecture préfixe | En-tête synthétique | Octet bas seulement (2 / 3) | `fmodule_count = 2`, `aframe_count = 3` | Élevée |
| Module Image tronqué après le tag | `parse_bsprite_header` | `Reader` | En-tête synthétique | Rejet | `None` | Élevée |
| Variante BMP (`0x4444`) tronquée à chaque longueur | `parse_bsprite_header` | `Reader` | En-tête synthétique | Rejet tant que l’en-tête est incomplet | `None` pour toutes les coupures < 17 octets | Élevée |
| Données valides complètes | `parse_bsprite_header` | `Reader` | En-tête BMP 1×1 | En-tête accepté | `Some`, format `0x4444` | Élevée |

La sentinelle documentée retenue ici est le **marqueur de police** (module 0 et
règle `frame - 1`), pas l’octet 255. Une référence hors bornes est une donnée
valide du fichier qui ne désigne aucune entrée locale (destination effective
inconnue, `research/05`) ; une coupe ou un tag inconnu est une corruption et
fait échouer le parseur. Les points laissés ouverts : destination effective des
références hors plage (remappage éventuel) et signification du couple
`(255, 0xC0)` dans les atlas réels.

## Fichiers modifiés

- `crates/reborn-formats/src/bsprite.rs` : helpers `fmodule_index` /
  `aframe_index`, lecture d’octet bas des compteurs, bornage des accès,
  suppression du faux traitement 255 comme sentinelle, tests `index_tests`.
- `docs/progress/ui-art01.md` : cette note.

## Commandes réellement exécutées

- `git status -sb` → branche `agent/ui-lot-art01-fau01` propre au départ.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-formats bsprite` →
  6 passed, 0 failed.
- `bash tools/agent.sh env cargo test --locked -p reborn-formats` →
  72 passed, 0 failed, 1 ignored (test local optionnel `IAV_CACHE`).

## Limites

- Pas de Ghidra ni de comparaison de captures ; aucune ressource propriétaire
  n’est lue par les tests.
- Les atlas réels du cache n’ont pas été recomposés dans ce lot ; le
  comportement de la destination des références hors plage reste inconnu.
- Aucune modification du client : `./dev build` et `./dev smoke` ne sont pas
  requis par la fiche.

## Prochain contrôle

`ART03` (pivots, rotations, symétries) peut s’appuyer sur `fmodule_index` et
`aframe_index` ; `VIL01` et `ART08` devront distinguer une référence hors
bornes d’une archive absente ou corrompue côté client.
