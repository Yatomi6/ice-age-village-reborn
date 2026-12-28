# R2 — Crate `reborn-render` : couche de rendu 1:1

- **Identifiant** : R2 (worktree `agent/rendu-1to1`)
- **Objectif** : créer une crate `reborn-render` (bibliothèque pure, testable)
  qui compose les écrans 1:1 à partir des données déjà décodées : repères d'écrans
  I1, mapping glyphes F1/F2, atlas/animations R1, calques, échelle et
  transitions. Le client `reborn-app` pourra consommer cette couche.
- **Priorité** : P1
- **Dépendances** : I1, F1/F2, R1, D2 (fusionnés) ; cache local en lecture seule.
- **Fichiers autorisés** : `crates/reborn-render/` (nouvelle crate),
  `Cargo.toml` racine (membre du workspace uniquement),
  `research/37-reborn-render.md`, `docs/progress/rendu-1to1.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-app/src/main.rs`,
  assets, sauvegardes, secrets.
- **Critères de réussite** : API déterministe sans état global, tests unitaires
  sur dispositions/textes/animations, aucun asset propriétaire dans le dépôt,
  documentation des limites.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-render` ;
  `./dev agent check`.
- **Livrables** : crate + tests + docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
