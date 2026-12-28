# V11 — Validation après R9 : scènes, menus et boutons

- **Identifiant** : V11 (worktree `agent/validation-post-r9`)
- **Objectif** : valider l'intégration des scènes R9 : captures, navigation
  réelle dans les menus (clic/clavier), cohérence des boutons et transitions,
  rapport des écarts 1:1 restants.
- **Priorité** : P1
- **Dépendances** : R9 (fusionné), V10.
- **Fichiers autorisés** : `docs/validation/**`, `research/52-validation-post-r9.md`,
  `docs/progress/validation-post-r9.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : captures locales hors Git, rapport priorisé, aucune
  régression non documentée.
- **Tests** : `./dev agent check`.
- **Livrables** : rapports + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
