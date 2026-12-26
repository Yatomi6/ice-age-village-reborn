# V8 — Validation des écrans restants et écarts détaillés

- **Identifiant** : V8 (worktree `agent/validation-restants`)
- **Objectif** : étendre la validation V4/V5 aux écrans non couverts
  (succès, aide, VIP/événements, statut du village, mini-jeux) : checklist
  exécutée, captures locales, écarts priorisés et corrections documentées.
- **Priorité** : P1
- **Dépendances** : V4, V5, R3, N4, L3 (fusionnés).
- **Fichiers autorisés** : `docs/validation/**`, `research/48-validation-restants.md`,
  `docs/progress/validation-restants.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : rapport priorisé par écran, captures hors Git,
  aucun asset dans Git.
- **Tests** : `./dev agent check`.
- **Livrables** : rapports + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
