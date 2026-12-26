# E6 — Finaliser le round-trip des tables restantes

- **Identifiant** : E6 (worktree `agent/roundtrip-complet`)
- **Objectif** : couvrir les tables laissées hors round-trip strict par E5
  (`21_003`, `21_010`, `21_017`, `21_018` et les cas limites) : corriger les
  parseurs/encodeurs, ajouter tests et rapport des éventuelles impossibilités.
- **Priorité** : P1
- **Dépendances** : E5, `~/iav-cache/tables/` en lecture seule.
- **Fichiers autorisés** : `crates/reborn-formats/src/**` (tables),
  `crates/reborn-formats/src/table_roundtrip.rs`, tests, `research/49-roundtrip-complet.md`,
  `docs/progress/roundtrip-complet.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : round-trip octet pour octet sur les tables
  couvertes, limites documentées, tests synthétiques, aucune table réelle dans Git.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-formats` ;
  `./dev agent check`.
- **Livrables** : code/tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
