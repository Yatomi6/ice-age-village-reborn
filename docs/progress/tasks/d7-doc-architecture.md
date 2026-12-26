# D7 — Mise à jour de la documentation d'architecture et de design

- **Identifiant** : D7 (worktree `agent/doc-architecture`)
- **Objectif** : actualiser `docs/ARCHITECTURE.md`, `docs/GAME_DESIGN.md` et
  `docs/REFERENCE.md` pour refléter l'état réel du workspace (crates, modules,
  flux de données, formats, outils) après R5/R6/R7/E7.
- **Priorité** : P2 (tâche documentaire, sans conflit avec le code)
- **Dépendances** : R5/R6/R7/E7 (fusionnés).
- **Fichiers autorisés** : `docs/ARCHITECTURE.md`, `docs/GAME_DESIGN.md`,
  `docs/REFERENCE.md`, `docs/progress/doc-architecture.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : documentation exacte, liens valides, aucune
  information obsolète.
- **Tests** : `./dev agent check`.
- **Livrables** : docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
