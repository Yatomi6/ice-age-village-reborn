# R11 — Refonte 1:1 de l'interface : atlas UI original, alignement, rendu

- **Identifiant** : R11 (worktree `agent/ui-1to1`)
- **Objectif** : corriger l'aspect « moche / difforme / pixelisé » des menus,
  boutons et HUD en consommant réellement les atlas UI originaux du cache
  (panneaux, boutons, icônes, barres), avec 9-slice/ancrages, filtrage adapté
  et mise en page alignée sur la référence 938×522.
- **Priorité** : P0
- **Dépendances** : R7, R9, R10b, V10 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/**`,
  `crates/reborn-render/src/**`, tests associés,
  `docs/progress/ui-1to1.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : menus/HUD/boutons dessinés avec les vraies
  textures originales aux positions/tailles de référence, filtrage sans
  pixelisation excessive, alignements corrigés, tests/build verts, limites
  documentées.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
