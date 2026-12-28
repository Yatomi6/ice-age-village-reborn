# N2 — Modèle audio déterministe (`reborn-core::audio`)

- **Identifiant** : N2 (worktree `agent/audio-core`)
- **Objectif** : modéliser dans `reborn-core` l'état audio du jeu à partir de N1 :
  musique par écran/état, ambiances, déclenchements `sfx_*`, priorités et
  transitions, avec temps injecté et tests déterministes (sans lecture audio).
- **Priorité** : P1
- **Dépendances** : N1 (intégrée).
- **Fichiers autorisés** : `crates/reborn-core/src/audio.rs` (nouveau),
  `crates/reborn-core/src/lib.rs`, tests `reborn-core`,
  `research/34-audio-jeu.md` (précisions), `docs/progress/audio-core.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : règles sourcées par N1, aucune valeur inventée,
  temps injecté, tests synthétiques, limites explicites.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-core` ;
  `./dev agent check`.
- **Livrables** : module/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
