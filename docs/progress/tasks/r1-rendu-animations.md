# R1 — Rendu et animations exacts (BSPRITE + logique du binaire)

- **Identifiant** : R1 (worktree `agent/rendu-animations`)
- **Objectif** : décompiler et documenter le pipeline d'animation/rendu original
  (timelines, cadence, boucle, flips/rotation, sélection de frame, tri de
  profondeur, transformations iso/caméra) puis modéliser la partie déterministe
  dans `reborn-core` (`anim.rs`) sans dépendance de rendu.
- **Priorité** : P1
- **Dépendances** : copie privée du projet Ghidra (lecture seule) ;
  `research/05-bsprite-v5.md`, `research/25-glyph-mapping.md`, V1.
- **Fichiers autorisés** : `research/05-bsprite-v5.md`,
  `research/32-rendu-animations.md`, `crates/reborn-core/src/anim.rs` (nouveau),
  `crates/reborn-core/src/lib.rs`, tests `reborn-core`,
  `docs/progress/rendu-animations.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles sourcées (adresse Ghidra + structure),
  chronologie déterministe testée (temps injecté), limites explicites.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : doc, module/tests, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
