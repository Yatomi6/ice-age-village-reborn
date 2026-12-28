# W1 — Mini-jeux et Dino World dans `reborn-core`

- **Identifiant** : W1 (worktree `agent/mini-jeux-core`)
- **Objectif** : modéliser dans `reborn-core` les états, scores, barèmes,
  récompenses et progression des mini-jeux (Kung Fu Scrat, Sid's Egg Rescue) et
  du Dino World à partir de M1, avec temps injecté et tests déterministes.
- **Priorité** : P1
- **Dépendances** : M1 (fusionnée).
- **Fichiers autorisés** : `crates/reborn-core/src/minigames.rs` (nouveau),
  `crates/reborn-core/src/lib.rs`, tests `reborn-core`,
  `research/28-mini-jeux-dino.md` (précisions),
  `docs/progress/mini-jeux-core.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles sourcées par M1, aucune valeur inventée,
  temps injecté, tests synthétiques, limites explicites.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : module/tests, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
