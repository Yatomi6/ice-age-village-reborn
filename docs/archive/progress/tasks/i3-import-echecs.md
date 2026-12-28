# I3 — Traiter les échecs de conversion de l'import

- **Identifiant** : I3 (worktree `agent/import-echecs`)
- **Objectif** : analyser et corriger les ~131 échecs de conversion signalés
  lors de l'import réel de l'APK (P3), avec tests synthétiques et rapport des
  formats restants.
- **Priorité** : P1
- **Dépendances** : I2, P3 ; APK possédé et cache temporaire hors dépôt.
- **Fichiers autorisés** : `crates/reborn-import/src/**`, tests
  `reborn-import`, `docs/import.md`, `docs/progress/import-echecs.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : échecs réduits ou expliqués catégorie par
  catégorie, aucune régression de l'import, sortie hors dépôt.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-import` ;
  `./dev agent check`.
- **Livrables** : code/tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
