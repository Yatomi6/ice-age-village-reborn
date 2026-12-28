# E4 — Décoder et exposer les 8 tables sans parseur

- **Identifiant** : E4 (worktree `agent/tables-restantes`)
- **Objectif** : décoder et exposer les tables `21_006`, `21_007`, `21_008`,
  `21_020`, `21_021`, `21_026`, `21_027`, `21_028` (schémas identifiés comme
  non couverts par Q3) : champs, structure, provenance Ghidra/table, parseurs
  data-driven et tests.
- **Priorité** : P1
- **Dépendances** : copie privée du projet Ghidra (lecture seule) ;
  `~/iav-cache/tables/` en lecture seule ; Q3.
- **Fichiers autorisés** : `research/08-tables.md` (compléments),
  `research/40-tables-restantes.md`, `crates/reborn-formats/src/tables_extra.rs`
  (nouveau), `crates/reborn-formats/src/lib.rs`, tests `reborn-formats`,
  `docs/progress/tables-restantes.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : chaque table couverte ou explicitement déclarée
  non décodable (avec raison), provenance et confiance, parseurs sans valeurs
  codées en dur, tests synthétiques, limites documentées.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-formats` ;
  `./dev agent check`.
- **Livrables** : doc + parseurs/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
