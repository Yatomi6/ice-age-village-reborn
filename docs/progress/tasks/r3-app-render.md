# R3 — Brancher `reborn-render` dans l'application

- **Identifiant** : R3 (worktree `agent/app-render`)
- **Objectif** : consommer la crate `reborn-render` (R2) dans `reborn-app` :
  composition des écrans, calques, texte Unicode via glyphes, poses
  BSPRITE, repère HUD et transitions, en remplaçant le rendu ad hoc restant.
  L'agent est autorisé à modifier `crates/reborn-app/src/main.rs`.
- **Priorité** : P1
- **Dépendances** : R2, D2, U1 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `docs/progress/app-render.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine (sauf ajout de dépendance reborn-render déjà présent au workspace),
  `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets, sauvegardes,
  secrets.
- **Critères de réussite** : le client démarre, le rendu passe par
  `reborn-render`, tests et `./dev check` OK, vérification visuelle locale
  (captures hors Git) documentée.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : modifications app + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
