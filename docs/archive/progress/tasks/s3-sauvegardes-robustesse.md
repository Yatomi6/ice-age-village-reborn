# S3 — Robustesse et compatibilité des sauvegardes originales

- **Identifiant** : S3 (worktree `agent/sauvegardes-robustesse`)
- **Objectif** : durcir la lecture/écriture des sauvegardes `iav_save.bin` :
  corpus synthétique, fuzzing des lecteurs, gestion des champs manquants ou
  inconnus, compatibilité ascendante/descendante, tests de non-régression.
- **Priorité** : P1
- **Dépendances** : S1 (format), J1 (simulation), `~/iav-cache` / captures
  locales en lecture seule.
- **Fichiers autorisés** : `crates/reborn-formats/src/` (modules sauvegarde),
  `crates/reborn-core/src/` (sérialisation si nécessaire), tests, `fuzz_`
  tests, `research/47-sauvegardes-robustesse.md`,
  `docs/progress/sauvegardes-robustesse.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes réelles, secrets.
- **Critères de réussite** : lecteurs sans panique sur entrées aléatoires,
  tests synthétiques complets, aucune régression des round-trips existants.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `REBORN_FUZZ_RUNS=100000 cargo test -p reborn-app fuzz_` si applicable ;
  `./dev agent check`.
- **Livrables** : code/tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
