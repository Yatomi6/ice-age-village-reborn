# Q2 — Intégration app : économie E1 et interface I1

- **Identifiant** : Q2 (worktree `agent/app-economie`)
- **Objectif** : brancher dans `reborn-app` les données désormais décodées :
  multiplicateurs/prix/progression (E1), indices d'écrans et libellés (I1),
  récompenses de quêtes (Q1) ; supprimer les valeurs codées en dur remplacées
  par les parseurs. L'agent est autorisé à modifier `crates/reborn-app/src/main.rs`
  pour cette tâche (aucun autre agent n'y écrit).
- **Priorité** : P1
- **Dépendances** : E1, Q1, I1 (fusionnées).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `docs/progress/app-economie.md`, `research/30-interface-1to1.md` (notes
  d'intégration uniquement).
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : le jeu démarre, les valeurs proviennent des tables
  décodées, tests et `./dev check` OK, captures de vérification locales hors Git.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : modifications app + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
