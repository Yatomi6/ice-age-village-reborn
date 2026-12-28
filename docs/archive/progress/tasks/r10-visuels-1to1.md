# R10 — Finalisation visuelle 1:1 : menus, boutons, écrans et transitions

- **Identifiant** : R10 (worktree `agent/visuels-1to1`)
- **Objectif** : rendre l'interface visuellement conforme à l'original : menus
  et écrans complets, boutons/icônes/textures d'origine aux bonnes positions,
  états et libellés, transitions et sons ; traiter les écarts des rapports
  V9/V10.
- **Priorité** : P0
- **Dépendances** : R6, R7, R8, R9, V9, V10 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/**`,
  `crates/reborn-render/src/scenes/**`, tests associés,
  `docs/progress/visuels-1to1.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : écrans et menus navigables complets, boutons avec
  textures/positions d'origine, aucune régression gameplay, tests/build verts,
  limites documentées.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
