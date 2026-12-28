# V1 — Règles du village (grille, collisions, placement)

- **Identifiant** : V1 (worktree `agent/village-regles`)
- **Objectif** : décoder les règles de grille, collisions, occupation, placement
  et tri d'affichage du village original ; les documenter et préparer une API
  `reborn-core` testable.
- **Priorité** : P1
- **Dépendances** : projet Ghidra (accès exclusif) ; `tile.data`/`collision.data`.
- **Fichiers autorisés** : `research/07-amz-data.md`, `research/26-village-rules.md`,
  `crates/reborn-core/src/village.rs` (nouveau si besoin), tests core,
  `docs/progress/village-regles.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles sourcées, tests déterministes (temps injecté,
  aucune dépendance rendu), limites documentées.
- **Tests** : `cargo test --locked -p reborn-core` ; cas synthétiques limites ;
  `./dev agent check`.
- **Livrables** : `research/26-village-rules.md`, module/tests éventuels,
  note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
