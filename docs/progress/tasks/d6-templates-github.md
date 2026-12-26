# D6 — Templates GitHub et parcours de première contribution

- **Identifiant** : D6 (worktree `agent/templates-github`)
- **Objectif** : améliorer l'accueil des contributeurs : templates d'issues
  (bug, tâche, idée), template de pull request, `CITATION.cff` et section
  « bons premiers pas » avec quelques tâches simples.
- **Priorité** : P2
- **Dépendances** : README/CONTRIBUTING (fusionnés).
- **Fichiers autorisés** : `.github/ISSUE_TEMPLATE/**`,
  `.github/PULL_REQUEST_TEMPLATE.md`, `CITATION.cff`, `docs/bons-premiers-pas.md`,
  `docs/progress/templates-github.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/workflows/**`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : fichiers valides, liens vérifiés, aucune information
  inexacte.
- **Tests** : `./dev agent check`.
- **Livrables** : fichiers + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
