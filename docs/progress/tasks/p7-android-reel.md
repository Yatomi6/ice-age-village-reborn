# P7 — Test Android réel : émulateur ou appareil

- **Identifiant** : P7 (worktree `agent/android-reel`)
- **Objectif** : exécuter le test Android réel sur émulateur/appareil si
  disponible : installation de l'APK, lancement, import du cache privé,
  affichage du village, collecte des logs et rapport des limites.
- **Priorité** : P1
- **Dépendances** : P5, P6, H5 (fusionnés).
- **Fichiers autorisés** : `packaging/android/**`, `docs/android.md`,
  `docs/progress/android-reel.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : test exécuté si matériel disponible, sinon rapport
  clair des prérequis manquants et script prêt ; aucune ressource propriétaire
  dans Git.
- **Tests** : `bash packaging/android/build.sh --verify` ;
  `bash packaging/android/device-test.sh` si applicable ; `./dev agent check`.
- **Livrables** : scripts/docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
