# E7 — Finalisation extraction, formats et données de jeu (objectif 100 %)

- **Identifiant** : E7 (worktree `agent/finalisation-donnees`)
- **Objectif** : clôturer tous les écarts restants d'extraction, de formats et
  de données de jeu, avec preuve pour chaque point : décodé + testé, ou
  explicitement prouvé absent/indécodable.
- **Priorité** : P0
- **Dépendances** : I3, E4, E5, E6, Q3, N3 ; copie privée Ghidra en lecture
  seule ; `~/iav-cache` et APK local en lecture seule.
- **Fichiers autorisés** : `crates/reborn-formats/src/**`,
  `crates/reborn-import/src/**`, `tools/audit_donnees.py`,
  `tools/audio_coverage.py`, `research/**`, `docs/import.md`,
  `docs/progress/finalisation-donnees.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : matrice finale exhaustive, aucun point « ouvert »
  sans justification, tests verts, aucune donnée propriétaire dans Git.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `python3 -m unittest discover -s tools -p 'test_infra*.py'` ;
  `./dev agent check`.
- **Livrables** : code/tests + docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
