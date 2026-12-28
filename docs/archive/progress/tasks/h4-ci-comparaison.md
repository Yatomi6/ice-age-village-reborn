# H4 — Scénarios de comparaison V6 dans la CI et suivi de tendance

- **Identifiant** : H4 (worktree `agent/ci-comparaison`)
- **Objectif** : brancher les profils, résumés Markdown/JSON et scénarios V6
  dans la CI (avec skip propre sans données locales) et produire un résumé de
  tendance lisible.
- **Priorité** : P1
- **Dépendances** : H3, V6 (fusionnés).
- **Fichiers autorisés** : `.github/workflows/**`, `tools/infra/**`,
  `docs/progress/ci-comparaison.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : CI verte sans cache, rapport Markdown généré,
  aucune capture propriétaire dans Git.
- **Tests** : `bash tools/check.sh` ; `./dev agent check`.
- **Livrables** : workflows/outils + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
