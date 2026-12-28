# R1 — Rendu et animations

Branche `agent/rendu-animations`, base `9c1705d029f09c3c65fa97224745d1801ca53bb7`.

- 0ff3ee1 — [pipeline](../../../research/32-rendu-animations.md) et
  [format](../../../research/05-bsprite-v5.md). Copie privée Ghidra,
  Info/ListFns/DecompAt/DecompXrefs en lecture seule, recoupement AArch64
  et comptage sur 148 métadonnées locales. Aucun contenu propriétaire ajouté.
- ddf7d89 — `crates/reborn-core/src/anim.rs`, export dans `src/lib.rs`
  et `tests/anim.rs` de la même crate. Timeline emprunte les AFrames et
  reçoit durée du tick, temps écoulé et nombre de passages. Reprise sans
  horloge ni rendu. Les cibles absentes conservent leur temps. Projection
  et caméra paramétrées. Réutiliser les clés et l’insertion de village.

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-core` réussi,
  22 tests unitaires, 4 animation et 8 village.
- rustfmt --check sur les deux nouveaux fichiers Rust et git diff --check
  réussis. `./dev agent check` réussi (tools/check.sh, workspace verrouillé,
  Clippy avec avertissements existants hors nouveaux fichiers, 24 tests
  d’infrastructure).
- `./dev agent finish` bloqué par le chemin partagé
  `crates/reborn-core/src/lib.rs` avec `agent/mini-jeux-core`. Simulation
  git merge-file -p depuis la base commune réussie, les déclarations
  anim avant breeding et minigames après breeding coexistent. Aucune
  modification du worktree tiers. Coordonner ce chemin et relancer finish.

## Suite

Comparer sur appareil le temps des changements de pose et le cadrage.
Identifier le remappage des références hors plage, les UV et l’ordre
entre couches. Le lecteur secondaire à 40 unités est documenté uniquement.
Aucune intégration client ou fusion dans main.
