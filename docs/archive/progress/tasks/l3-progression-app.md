# L3 — Intégration progression et déblocages dans le client

- **Identifiant** : L3 (worktree `agent/progression-app`)
- **Objectif** : brancher `reborn-core::progression` (L2) dans `reborn-app` :
  affichage du niveau/XP, récompenses de niveau, déblocages d'éléments et
  conditions de déblocage dans les écrans concernés, sauvegarde/reprise.
- **Priorité** : P1
- **Dépendances** : L2, R3, N4 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/Cargo.toml` (si nécessaire), `docs/progress/progression-app.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : niveau/XP et déblocages visibles et persistants,
  aucun crash sans cache, tests/build OK.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
