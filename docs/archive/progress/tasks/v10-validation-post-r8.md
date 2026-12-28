# V10 — Validation des correctifs R8 et écarts restants

- **Identifiant** : V10 (worktree `agent/validation-post-r8`)
- **Objectif** : vérifier après intégration de R8 la disparition des bugs P0/P1
  (menu mini-jeux, prix boutique, HUD, libellés techniques) et produire un
  rapport avant/après priorisé.
- **Priorité** : P1
- **Dépendances** : R8 (à intégrer), V9.
- **Fichiers autorisés** : `docs/validation/**`, `research/51-validation-post-r8.md`,
  `docs/progress/validation-post-r8.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : captures locales hors Git, statut de chaque bug,
  écarts restants classés.
- **Tests** : `./dev agent check`.
- **Livrables** : rapports + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
