# D8 — Notes de version et cohérence du CHANGELOG

- **Identifiant** : D8 (worktree `agent/notes-version`)
- **Objectif** : rédiger les notes de version de la prochaine release (Linux et
  Android), vérifier `./dev changelog` et la cohérence avec `docs/release.md`.
- **Priorité** : P2 (tâche documentaire légère)
- **Dépendances** : L4, H6, D5 (fusionnés).
- **Fichiers autorisés** : `CHANGELOG.md`, `docs/notes-version.md`,
  `docs/progress/notes-version.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : notes exactes et vérifiables, liens valides,
  aucune promesse non testée.
- **Tests** : `./dev agent check` ; `./dev changelog`.
- **Livrables** : docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
