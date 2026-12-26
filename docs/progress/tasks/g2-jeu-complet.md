# G2 — Façade de jeu complète et sauvegarde unifiée (`reborn-core`)

- **Identifiant** : G2 (worktree `agent/jeu-complet`)
- **Objectif** : construire dans `reborn-core` une façade de jeu unifiant les
  sous-systèmes déjà décodés (simulation E3, quêtes, village, élevage,
  collections T1, mini-jeux W1) autour de la sauvegarde au format original :
  chargement, actions déterministes, état cohérent, re-sérialisation
  (round-trip) et scénarios reproductibles.
- **Priorité** : P1
- **Dépendances** : E3, T1, W1, J1, Q1, G1, S1 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-core/src/game.rs` (nouveau),
  `crates/reborn-core/src/lib.rs`, exposition d'API minimale dans les modules
  `reborn-core` existants, tests `reborn-core`,
  `docs/progress/jeu-complet.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : temps injecté, aucune dépendance rendu, scénarios
  de bout en bout testés (chargement de sauvegarde, actions, sauvegarde,
  rechargement identique), aucune règle inventée, limites documentées.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : module/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
