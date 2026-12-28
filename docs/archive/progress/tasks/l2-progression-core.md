# L2 — Progression, niveaux et déblocages (`reborn-core::progression`)

- **Identifiant** : L2 (worktree `agent/progression-core`)
- **Objectif** : modéliser dans `reborn-core` la progression du joueur et de la
  ville à partir des règles décodées (E1, tables `21_011`, `21_023`, `21_025`,
  prérequis de quêtes Q1) : seuils d'XP, niveaux, récompenses de niveau,
  déblocages d'éléments et conditions associées, avec temps injecté.
- **Priorité** : P1
- **Dépendances** : E1, Q1, G2 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-core/src/progression.rs` (nouveau),
  `crates/reborn-core/src/lib.rs`, tests `reborn-core`,
  `docs/progress/progression-core.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : valeurs et formules sourcées (E1/Q1), aucune valeur
  inventée, tests déterministes (montées de niveau, récompenses, déblocages,
  refus), limites explicites.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : module/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
