# N4 — Intégration audio dans le client

- **Identifiant** : N4 (worktree `agent/audio-app`)
- **Objectif** : brancher la lecture audio dans `reborn-app` à partir du modèle
  `reborn-core::audio` (N2), des règles N1 et de la couverture N3 : musiques,
  ambiances et effets déclenchés par les événements du jeu, volume et coupure
  propres, avec repli silencieux si le cache audio est absent.
- **Priorité** : P1
- **Dépendances** : N1, N2, N3, R3 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/Cargo.toml` (si nécessaire), `docs/progress/audio-app.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, assets,
  sauvegardes, secrets.
- **Critères de réussite** : lecture effective des sons/musiques du cache local,
  déclenchements conformes à N1/N2, absence de crash sans audio, tests/build OK.
- **Tests** : `bash tools/agent.sh env cargo test --workspace` ;
  `./dev agent check`.
- **Livrables** : code/tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
