# T1 — Collections, succès et événements dans `reborn-core`

- **Identifiant** : T1 (worktree `agent/collections-core`)
- **Objectif** : intégrer dans `reborn-core` les règles décodées en K1 :
  collections, succès et événements datés (états, déclencheurs, récompenses,
  fenêtres de dates) avec temps injecté et tests déterministes.
- **Priorité** : P1
- **Dépendances** : K1 (fusionnée).
- **Fichiers autorisés** : `crates/reborn-core/src/collections.rs` (nouveau),
  `crates/reborn-core/src/lib.rs`, tests `reborn-core`,
  `research/31-collections-evenements.md` (précisions),
  `docs/progress/collections-core.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles sourcées, aucune valeur inventée, temps
  injecté, tests déterministes, limites explicites.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : module/tests, note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
