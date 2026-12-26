# J1 — Simulation déterministe intégrée (`reborn-core`)

- **Identifiant** : J1 (worktree `agent/simulation-core`)
- **Objectif** : construire dans `reborn-core` une simulation déterministe qui
  relie les briques déjà décodées — économie/progression (E1), quêtes (Q1),
  règles de village (V1) et nurserie/élevage (A1) — avec un temps injecté et
  des scénarios reproductibles (démarrage, production/collecte, quête,
  placement/occupation, adoption, sauvegarde/rechargement).
- **Priorité** : P1
- **Dépendances** : G1, Q1, E1, V1, A1 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-core/src/simulation.rs` (nouveau),
  `crates/reborn-core/src/lib.rs`, modules `reborn-core/src/quests.rs`,
  `village.rs`, `breeding.rs` (exposition d'API seulement), tests
  `reborn-core`, `docs/progress/simulation-core.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : simulation sans rendu, temps injecté, scénarios
  de bout en bout testés, valeurs sourcées (aucune règle inventée), limites
  documentées.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : module + tests de scénarios + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
