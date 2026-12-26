# K1 — Collections, succès et événements datés

- **Identifiant** : K1 (worktree `agent/collections-evenements`)
- **Objectif** : décompiler et documenter les collections, succès et événements
  datés du jeu original : déclencheurs, barèmes, récompenses, dates/fenêtres,
  tables de référence et clés `.LANG`.
- **Priorité** : P1
- **Dépendances** : copie privée du projet Ghidra (lecture seule) ;
  `~/iav-cache` en lecture seule.
- **Fichiers autorisés** : `research/14-collections.md`,
  `research/31-collections-evenements.md`,
  `crates/reborn-formats/src/collections.rs` + tests formats,
  `docs/progress/collections-evenements.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles et tables sourcées (adresse Ghidra +
  table), provenance et niveau de confiance, limites explicites.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-formats` ;
  `./dev agent check`.
- **Livrables** : documentation, parseurs/tests éventuels, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
