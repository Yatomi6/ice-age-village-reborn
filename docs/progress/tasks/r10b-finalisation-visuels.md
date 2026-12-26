# R10b — Reprise et finition visuelle 1:1

- **Identifiant** : R10b (worktree `agent/finalisation-visuels`, base
  `agent/visuels-1to1` commit `81daa1ab`)
- **Objectif** : reprendre le travail partiel R10 (états des commandes, focus,
  transitions, collections/succès, VIP) et terminer la mise en conformité
  visuelle des menus, boutons et écrans avec les textures originales.
- **Priorité** : P0
- **Dépendances** : R6/R7/R8/R9/V10 ; branche partielle `agent/visuels-1to1`.
- **Fichiers autorisés** : `crates/reborn-app/src/**`,
  `crates/reborn-render/src/scenes/**`, tests associés,
  `docs/progress/finalisation-visuels.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : code R10 compilé et testé, écrans/menus/boutons
  alignés sur les référentiels, aucune régression gameplay, limites documentées.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
