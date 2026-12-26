# V9 — Validation après R7 : textures originales et P0

- **Identifiant** : V9 (worktree `agent/validation-post-r7`)
- **Objectif** : refaire la passe de validation V4/V5 sur le client intégrant
  R7 (textures originales) et l'audio : mesurer l'amélioration H2, vérifier
  les P0 (glyphes magenta, menu mini-jeux, prix boutique) et produire un
  rapport avant/après priorisé.
- **Priorité** : P1
- **Dépendances** : R7, V5, V8 (fusionnés).
- **Fichiers autorisés** : `docs/validation/**`, `research/50-validation-post-r7.md`,
  `docs/progress/validation-post-r7.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : captures locales hors Git, mesures H2 avant/après,
  statut des P0, liste priorisée des écarts restants.
- **Tests** : `./dev agent check`.
- **Livrables** : rapports + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
