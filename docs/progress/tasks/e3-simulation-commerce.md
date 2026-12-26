# E3 — Simulation complète commerce, inventaire et production

- **Identifiant** : E3 (worktree `agent/economie-simulation`)
- **Objectif** : étendre la simulation déterministe (`reborn-core::simulation`)
  avec les règles décodées en E1/B2 : prix et achats/ventes, inventaire,
  décorations et bâtiments fun, VIP, production hors ligne et collecte, en
  s'appuyant sur `reborn-formats::shop` et les tables 21_0xx.
- **Priorité** : P1
- **Dépendances** : E1, J1, B2 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-core/src/simulation.rs`,
  `crates/reborn-core/src/lib.rs`, `crates/reborn-formats/src/shop.rs`
  (exposition/API seulement), tests `reborn-core`,
  `docs/progress/economie-simulation.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles sourcées (aucune valeur inventée), temps
  injecté, scénarios reproductibles testés (achat/vente, stock, production
  hors ligne, VIP, refus sans effet de bord), limites documentées.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
