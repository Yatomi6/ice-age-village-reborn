# P5 — APK Android complet : activité, cache privé et client jouable

- **Identifiant** : P5 (worktree `agent/android-app`)
- **Objectif** : transformer la sonde Android en application réelle : activité
  Android lançant le client compilé, accès au cache privé de l'application,
  flux d'import local depuis un APK possédé, packaging et vérification de
  l'APK ; documenter les limites matérielles.
- **Priorité** : P0
- **Dépendances** : P3, P4, I2, I3, R7 (fusionnés).
- **Fichiers autorisés** : `packaging/android/**`, `docs/android.md`,
  `docs/progress/android-app.md`, nouveaux fichiers Android sous
  `crates/reborn-app/src/android/` (si nécessaire).
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : APK contenant le client et une activité de
  lancement, build reproductible documenté, vérification APK, limites réelles
  explicitées, aucun asset propriétaire dans Git.
- **Tests** : `bash packaging/android/build.sh --verify` ;
  `./dev agent check`.
- **Livrables** : scripts/docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
