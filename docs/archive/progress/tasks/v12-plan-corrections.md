# V12 — Plan de correction 1:1 priorisé

- **Identifiant** : V12 (worktree `agent/plan-corrections`)
- **Objectif** : consolider V9/V10/V11 en un plan de correction 1:1 unique,
  priorisé et actionnable (écran, écart, preuve, correction attendue, effort),
  sans modifier le code.
- **Priorité** : P1
- **Dépendances** : V9/V10/V11 (fusionnés).
- **Fichiers autorisés** : `docs/validation/plan-corrections-1to1.md`,
  `research/53-plan-corrections.md`, `docs/progress/plan-corrections.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, `crates/**`,
  assets, sauvegardes, secrets.
- **Critères de réussite** : plan unique dédupliqué, priorisé P0/P1/P2, chaque
  item sourcé et vérifiable.
- **Tests** : `./dev agent check`.
- **Livrables** : plan + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
