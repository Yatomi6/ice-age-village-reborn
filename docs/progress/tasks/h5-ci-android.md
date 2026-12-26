# H5 — Build Android automatique en CI

- **Identifiant** : H5 (worktree `agent/ci-android`)
- **Objectif** : ajouter un job GitHub Actions qui compile l'APK Android
  (client + import), exécute les vérifications statiques et publie l'artefact
  sans aucun asset propriétaire.
- **Priorité** : P1
- **Dépendances** : P5, P6 (fusionnés).
- **Fichiers autorisés** : `.github/workflows/**`, `packaging/android/**`,
  `docs/android.md`, `docs/progress/ci-android.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : job reproductible sans données locales, artefact
  vérifié, aucune ressource propriétaire publiée.
- **Tests** : `bash tools/check.sh` ; `./dev agent check`.
- **Livrables** : workflows/scripts + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
