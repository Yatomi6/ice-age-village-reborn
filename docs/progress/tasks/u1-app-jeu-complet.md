# U1 — Intégration app : façade de jeu, collections et mini-jeux

- **Identifiant** : U1 (worktree `agent/app-integration`)
- **Objectif** : brancher dans `reborn-app` la façade `reborn-core::game` (G2)
  et les modules collections/mini-jeux : boucle de jeu, sauvegarde/reprise,
  écrans associés, en réutilisant les données décodées. L'agent est autorisé
  à modifier `crates/reborn-app/src/main.rs`.
- **Priorité** : P1
- **Dépendances** : G2, T1, W1, D2, Q2 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `docs/progress/app-integration.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : le client démarre, sauvegarde/reprise via le
  format original, aucun crash, valeurs issues des tables, tests et
  `./dev check` OK, vérification visuelle locale hors Git.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : modifications app + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
