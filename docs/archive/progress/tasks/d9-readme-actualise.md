# D9 — Actualisation de la page GitHub et des diagrammes

- **Identifiant** : D9 (worktree `agent/readme-actualise`)
- **Objectif** : actualiser README.md et les diagrammes (architecture, workflow)
  pour refléter l'état intégré (R9/R10b, Android, release, validation) et
  ajouter une section « état visuel actuel » honnête.
- **Priorité** : P2
- **Dépendances** : README/CONTRIBUTING, R10b, P7, H6 (fusionnés).
- **Fichiers autorisés** : `README.md`, `images/architecture.svg`,
  `images/workflow.svg`, `docs/progress/readme-actualise.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, `crates/**`,
  assets, sauvegardes, secrets.
- **Critères de réussite** : informations exactes et vérifiables, liens valides,
  SVG sans texte tronqué.
- **Tests** : `./dev agent check`.
- **Livrables** : docs/images + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
