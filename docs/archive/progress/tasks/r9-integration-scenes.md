# R9 — Intégrer le système de scènes et finaliser les écrans

- **Identifiant** : R9 (worktree `agent/integration-scenes`)
- **Objectif** : brancher `reborn-render::scenes` (R5) dans le client et
  finaliser les écrans du jeu : navigation/focus, interactions, transitions,
  sons, textures originales R7, alignement sur les référentiels V4/V9.
- **Priorité** : P0
- **Dépendances** : R5, R6, R7, R8, V9 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/**`,
  `crates/reborn-render/src/scenes/**`, tests associés,
  `docs/progress/integration-scenes.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : les 13 vues sont accessibles et interactives via
  le système de scènes, les fonctionnalités existantes sont conservées, tests
  et build verts, limites documentées.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
