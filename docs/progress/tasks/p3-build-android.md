# P3 — Build Android réel et vérification APK

- **Identifiant** : P3 (worktree `agent/build-android`)
- **Objectif** : rendre le build Android reproductible : scripts de
  cross-compilation, prérequis NDK/SDK, vérification de l'APK produit, test
  d'import des assets depuis l'APK possédé, documentation des limites.
- **Priorité** : P1
- **Dépendances** : P2, I2 (fusionnés).
- **Fichiers autorisés** : `packaging/android/` , `docs/android.md`,
  `docs/progress/build-android.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : commandes documentées et testées, APK ou échec
  expliqué avec prérequis manquants, aucune ressource propriétaire dans Git.
- **Tests** : `./dev agent check` ; script de packaging en mode vérification.
- **Livrables** : scripts/docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
