# A2 — Familles, accélération et collecte d'élevage

- **Identifiant** : A2 (worktree `agent/familles-elevage`)
- **Objectif** : décompiler et documenter les règles restantes de l'élevage :
  familles (mâle/femelle/bébé), bonus de famille, croissance, accélération,
  nourrissage, collecte et coûts/durées d'adoption.
- **Priorité** : P1
- **Dépendances** : G1, A1 (mergés) ; copie privée du projet Ghidra
  (`cp -a /tmp/ghidra_proj /tmp/ghidra_proj_a2`, analyzeHeadless -readOnly).
- **Fichiers autorisés** : `research/22-breeding.md` (compléments),
  `research/29-familles-elevage.md`, `crates/reborn-core/src/breeding.rs`,
  tests `reborn-core`, `docs/progress/familles-elevage.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles et valeurs sourcées (adresse Ghidra + table),
  provenance et confiance indiquées, aucune valeur codée en dur non documentée.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : documentation, code/tests éventuels, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
