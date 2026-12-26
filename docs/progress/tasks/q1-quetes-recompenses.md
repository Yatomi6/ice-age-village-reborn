# Q1 — Quêtes : `state`, `reward_a/b/c`, 52 `TaskKinds`

- **Identifiant** : Q1 (worktree `agent/quetes-recompenses`)
- **Objectif** : confirmer par Ghidra la sémantique de `state` et des récompenses
  `reward_a/b/c` de `21_003`, et la correspondance complète des 52 `TaskKinds`
  de `21_004` avec leur progression/déclenchement.
- **Priorité** : P0
- **Dépendances** : projet Ghidra (accès exclusif) ; tables déjà extraites dans
  `~/iav-cache/tables/` (lecture seule).
- **Fichiers autorisés** : `crates/reborn-formats/src/quests.rs`,
  `crates/reborn-core/src/quest.rs`, `research/12-quests.md`,
  `research/23-quest-rewards.md`, tests des deux crates, `docs/progress/quetes-recompenses.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-app/src/main.rs`,
  assets/sauvegardes/secrets.
- **Critères de réussite** : chaque valeur sourcée (table + adresse Ghidra ou
  capture) avec confiance ; récompenses et transitions d'état justifiées ;
  incohérences documentées plutôt qu'inventées.
- **Tests** : `cargo test --locked -p reborn-formats -p reborn-core` ; cas
  synthétiques de progression pour chaque famille de `kind` ; `./dev agent check`.
- **Livrables** : code/tests éventuels + `research/23-quest-rewards.md` (table
  complète) + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet,
  pas de chevauchement avec G1/E1.
