# H3 — Validation automatique en CI

- **Identifiant** : H3 (worktree `agent/ci-validation`)
- **Objectif** : intégrer dans GitHub Actions les vérifications d'infrastructure
  et de validation : tests Python `tools/test_infra*.py`, scénarios comparatifs
  H2/V3 lorsque les données locales sont absentes (tests synthétiques ou skip
  explicite), audit données et contrôle des formats.
- **Priorité** : P1
- **Dépendances** : H2, V3, Q3, E5 (fusionnés).
- **Fichiers autorisés** : `.github/workflows/**`, `tools/infra/**`,
  `docs/progress/ci-validation.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : CI verte sans cache utilisateur, jobs clairs,
  aucune régression de `./dev check`.
- **Tests** : `bash tools/check.sh` ; `./dev agent check`.
- **Livrables** : workflows/outils + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
