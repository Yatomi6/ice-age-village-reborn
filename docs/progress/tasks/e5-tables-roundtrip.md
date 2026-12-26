# E5 — Round-trip et validation des tables `21_0xx`

- **Identifiant** : E5 (worktree `agent/tables-roundtrip`)
- **Objectif** : démontrer et outiller la compatibilité aller-retour des tables
  `21_0xx` (Q3 note 0/31 round-trip) : encodeurs pour les structures déjà
  décodées, tests de ré-encodage identique sur les tables du cache local, et
  rapport des tables non couvertes.
- **Priorité** : P1
- **Dépendances** : `~/iav-cache/tables/` en lecture seule ; Q3, E4.
- **Fichiers autorisés** : `crates/reborn-formats/src/table_roundtrip.rs`
  (nouveau), `crates/reborn-formats/src/lib.rs`, tests `reborn-formats`,
  `research/43-tables-roundtrip.md`, `docs/progress/tables-roundtrip.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : round-trip octet pour octet sur au moins les tables
  dont le schéma est complet, tests synthétiques, rapport clair des tables non
  couvertes et limites, aucune table réelle dans Git.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-formats` ;
  `./dev agent check`.
- **Livrables** : code/tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
