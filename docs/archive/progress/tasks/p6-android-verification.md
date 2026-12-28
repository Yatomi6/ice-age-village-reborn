# P6 — Vérification Android : lancement, cache et rendu

- **Identifiant** : P6 (worktree `agent/android-verification`)
- **Objectif** : rendre le contrôle Android reproductible et outillé : script de
  vérification de l'APK (contenu, signature, activité, bibliothèques), lancement
  sur émulateur/appareil si disponible, journal des erreurs, rapport des
  limites.
- **Priorité** : P1
- **Dépendances** : P5, P4 (fusionnés).
- **Fichiers autorisés** : `packaging/android/**`, `docs/android.md`,
  `docs/progress/android-verification.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : script de vérification reproductible, rapport clair,
  aucune ressource propriétaire dans Git.
- **Tests** : `bash packaging/android/build.sh --verify` ; `./dev agent check`.
- **Livrables** : scripts/docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
