# R6 — Finalisation des écrans du client

- **Identifiant** : R6 (worktree `agent/ecrans-client`)
- **Objectif** : compléter et aligner les écrans principaux du client
  (`reborn-app`) avec le référentiel `docs/validation/` : titre/chargement,
  HUD village, boutique, quêtes, nurserie, collections — structure, textes,
  positions, boutons, transitions et sons associés.
- **Priorité** : P1
- **Dépendances** : R3, N4, L3, V4 (fusionnés) ; V5 (rapport en cours à
  consulter si disponible).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/Cargo.toml` (si nécessaire),
  `docs/progress/ecrans-client.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : écrans complets et navigables, aucune régression
  de jeu, tests/build OK, limites documentées.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
