# ART03 — Pivots, rotations et symétries

Remise du 28 décembre 2026, base `42dfe8f77775378d6790cce5a39576352365af5c`,
branche `agent/ui-lot-art03-vil01`, worktree isolé. Écriture limitée à
`crates/reborn-render/src/lib.rs` et à cette note. Travail sans Ghidra, sans
capture et sans cache local : les tests utilisent des atlas synthétiques.

## Décision

Audit de la composition « transformations du parent × transformations du module
enfant » dans `reborn_render::compose` : `Item.flags` et `AFrame.flags` forment
le parent, `FModule.flags & 15` le module enfant.

1. **Règles du client confirmées** (aucun changement de comportement) :
   - `module_placement` (0x78c64c, `research/32 §Transformations`) place le
     rectangle local avec les seuls masques du **parent** ; le quartet bas du
     `FModule` n'est combiné qu'ensuite par XOR (0x78bec8–d0, 0x78c7f0).
   - `Pose::placement` applique le déplacement `AFrame` par axe, multiplié par
     l'échelle de l'axe, sans échange d'axes, puis inverse le signe si le parent
     réfléchit cet axe ; les flags combinés sont `parent XOR (AFrame & 15)`.
   - La taille destination suit le quart de tour **composé** (`research/37` :
     « dimensions déjà permutées pour le quart de tour »), ce qui reste cohérent
     avec `flush_draws` (`main.rs`), qui dé-permute sur `flags & 4`.
   - Les bits 4–5 de `FModule.flags` n'atteignent pas l'orientation ; les bits
     6–7 servent seulement à l'indice compact (ART01).
2. **Tests ajoutés** dans `crates/reborn-render/src/lib.rs` (`mod
   transform_tests`, 5 tests, jeux synthétiques sans cache). Aucune logique de
   placement n'est modifiée : le test existant
   `tests::slide_before_projection_and_rotation` fixe déjà l'ancrage du quart de
   tour propre au module, et il est en lecture seule dans ce lot.
3. **Point laissé ouvert et transmis à l'intégrateur** (voir plus bas) : un
   module portant **son propre** quart de tour garde l'ancre placée par le
   parent avec une taille permutée. La source ne tranche pas le rendu natif
   exact ; `flush_draws` (client) tourne autour du centre de cette boîte, ce qui
   décale la boîte visible de `((w−h)/2, (h−w)/2)` par rapport à une rotation
   autour du pivot. Aucune correction n'est appliquée ici car elle exige de
   modifier un test hors périmètre (`src/tests.rs`).

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | `parent` 0..16 × `module` 0..16 × bruit `0x10/0x20/0x30` | `compose` → `Painter::frame` | `module_placement`, XOR des flags | `Item.flags`, `FModule.flags` synthétiques | `Draw.flags = parent XOR module`, bruit ignoré | 1024 combinaisons conformes | Élevée (`research/32`, test) |
| 2 | Module non carré (5×7), décalages `FModule` négatifs (−6,−3), origine négative (−13.5,−7.25), échelle par axe (2, 0.5), 256 couples de drapeaux | `compose` | `module_placement` + `Painter::frame` | En-tête BSPRITE synthétique | Boîte = image du rectangle local : réflexions du parent autour du pivot, quart de tour parent, permutation de taille sur quart de tour composé, puis échelle par axe et translation | Concordance à 1e-4 sur origine et taille pour les 256 couples | Élevée sur la géométrie (`research/32`, `research/37`) |
| 3 | Réflexions/rotation du parent sur module (1,−1,5,7) | `compose` | `module_placement` | Synthétique | X : (−6,−1) ; Y : (1,−6) ; X+Y : (−6,−6) ; quart de tour : (−6,1) taille (7,5) ; X+quart : (−6,−6) | Conforme, pivot conservé | Élevée |
| 4 | Module portant son propre quart de tour (`FModule.flags = 4`), parent 0 | `compose` → `Painter::frame` | `module_placement` (placement avant XOR) | Synthétique | Convention client : ancre (1,−1) et taille (7,5) | (1,−1) / (7,5) ; une rotation autour du pivot donnerait (−6,1) | Moyenne : convention du client (`research/32`), rendu natif non prouvé |
| 5 | Même module, parent 4 (deux quarts de tour) | `compose` | `module_placement` | Synthétique | XOR client : aucun quart de tour résiduel, ancre tournée par le parent | `flags = 0`, origine (−6,1), taille (5,7) | Moyenne : l'algèbre du client est XOR, pas la composition D4 exacte (deux quarts de tour = 180° euclidien) |
| 6 | `AFrame` (x −4, y 2, flags 1) + item (flags 2, échelle 3/1) + module flags 4 | `compose` → `Timeline::sample` → `Pose::placement` → `Painter::frame` | `Pose::placement`, `module_placement` | Tables synthétiques | Parent module = 1 XOR 2 = 3 ; flags = 7 ; origine = (−22, 3) + décalage réfléchi | Boîte conforme à la référence indépendante | Élevée |

## Fichiers modifiés

- `crates/reborn-render/src/lib.rs` : commentaire de composition
  parent × module dans `Painter::frame` ; module `transform_tests` (5 tests de
  régression). `cargo fmt` a réordonné une ligne de modules déjà non conforme
  sur la base (`mod layout;` / `pub mod scenes;`).
- `docs/progress/ui-art03.md` : cette note.

## Commandes réellement exécutées

- `git status -sb`, `git rev-parse HEAD` → branche propre, base
  `42dfe8f77775378d6790cce5a39576352365af5c`.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-render` (avant) →
  23 passed, 0 failed.
- `bash tools/agent.sh env cargo test --locked -p reborn-render` (après) →
  28 passed, 0 failed (23 + 5 nouveaux).
- `bash tools/agent.sh env cargo clippy --locked -p reborn-render --all-targets`
  → 1 avertissement préexistant (`svg.rs:234`), rien sur `lib.rs`.
- `cargo fmt -p reborn-render -- --check` → conforme.

## Limites

- Pas de Ghidra ni de capture : le rendu natif du quart de tour porté par le
  module n'est pas établi. Les sources (`research/32`) s'arrêtent à la
  combinaison XOR des flags ; « les UV finaux, les palettes et le filtrage ne
  sont pas modélisés ».
- Aucun atlas réel du cache n'a été recomposé dans ce lot.
- Le rendu SVG (`svg.rs`) et le client (`main.rs`, `textures.rs`) n'ont pas été
  modifiés ; leurs tests restent inchangés.

## Branchement attendu côté intégrateur (hors périmètre)

**Fonction** : `Painter::frame` (`crates/reborn-render/src/lib.rs`, site
`let (delta, flags) = module_placement(fm, [w, h], parent);`).

**Défaut** : la taille destination est permutée sur le quart de tour **composé**
mais l'origine ne l'est que sur le quart de tour du **parent**. Pour un module
portant son propre bit 4, la boîte n'est donc pas la boîte tournée autour du
pivot ; `flush_draws` (`main.rs`) tournant autour du centre de cette boîte, le
rendu se décale de `((w−h)/2, (h−w)/2)` par rapport au pivot.

**Signature proposée** (aucune API publique ne change) :

```rust
let flags = parent ^ (fm.flags & 15);
let (delta, _) = module_placement(
    FModule { module: fm.module, x: fm.x, y: fm.y, flags: 0 },
    [w, h],
    (parent & 3) | (flags & 4),
);
```

**Test attendu** : `crates/reborn-render/src/tests.rs`,
`slide_before_projection_and_rotation` — l'origine destination passe de
`[1., 270.]` à `[-6., 272.]` (taille `[7., 5.]` inchangée) ; et dans
`transform_tests::module_quarter_turn_swaps_the_size_at_the_parent_anchor`,
l'origine du cas parent 0 / module 4 passe de `[1., -1.]` à `[-6., 1.]`.
Le second cas (parent 4 + module 4) reste `[-6., 1.]` avec une taille `[5., 7.]`.

**Points à trancher avant ce branchement** : la convention du client est XOR
(deux quarts de tour s'annulent), pas la composition D4 (180°) ; et le rendu
natif du quart de tour porté par le module reste sans preuve. Le propriétaire de
la suite est l'intégrateur (`main.rs` + `tests.rs`).

## Prochain contrôle

- Intégrateur : trancher le point ci-dessus (garder la convention actuelle ou
  aligner la boîte sur la rotation autour du pivot) puis relancer
  `cargo test --locked -p reborn-render` et `./dev smoke`.
- Coordinateur : `./dev agent integrate ui-art03 <SHA>` après revue, puis
  reporter dans `PROGRESS.md` et débloquer FAU02, VIL04 (avec VIL01).
