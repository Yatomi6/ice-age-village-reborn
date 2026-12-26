# P4 — Intégration du client de jeu dans l'APK Android

- **Identifiant** : P4 (worktree `agent/android-client`)
- **Objectif** : packager le client de jeu (binaire compilé pour Android) dans
  l'APK avec le mécanisme d'import du cache local, sans embarquer d'assets
  propriétaires dans Git ; documenter et vérifier l'APK produit.
- **Priorité** : P1
- **Dépendances** : P2, P3, I2, I3 (fusionnés).
- **Fichiers autorisés** : `packaging/android/**`, `docs/android.md`,
  `docs/progress/android-client.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : build reproductible documenté, APK vérifié ou
  limite expliquée, aucune ressource propriétaire dans Git.
- **Tests** : `bash packaging/android/build.sh --verify` ;
  `./dev agent check`.
- **Livrables** : scripts/docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
