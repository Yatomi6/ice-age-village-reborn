# R8 — Lot de petits correctifs bloquants du client

- **Identifiant** : R8 (worktree `agent/correctifs-bloquants`)
- **Objectif** : corriger une série de petits bugs bloquants du client,
  chacun dans un commit dédié et vérifiable :
  1. menu mini-jeux (`M`) qui s'ouvre puis se referme dans la même image ;
  2. prix boutique à `0` pour les entrées indisponibles (`unwrap_or(0)` /
     sémantique `is_available`) ;
  3. recouvrements/troncatures HUD aux résolutions 1280×720 et 938×522 ;
  4. libellés techniques visibles (`[P]`, `[O]`, `[K]`, identifiant brut
     `ani_aardvark2`, aide clavier dans le HUD) ;
  5. test de non-régression des glyphes (clé magenta) si absent.
- **Priorité** : P0/P1
- **Dépendances** : R6, R7 (fusionnés), rapports V5/V9.
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/src/textures.rs` (si nécessaire),
  `docs/progress/correctifs-bloquants.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : chaque point corrigé ou explicitement justifié,
  un commit par correctif, tests/build OK.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
