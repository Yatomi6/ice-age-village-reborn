# V5 — Première passe de validation des écrans

- **Identifiant** : V5 (worktree `agent/validation-ecrans`)
- **Objectif** : exécuter la checklist V4 sur le client actuel (après R3/N4),
  capturer les écrans, comparer avec l'original via le harnais H2 et produire
  un rapport priorisé des écarts.
- **Priorité** : P1
- **Dépendances** : V4, R3, N4 (fusionnés).
- **Fichiers autorisés** : `docs/validation/**` (rapports),
  `docs/progress/validation-ecrans.md`, `research/45-validation-ecrans.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : rapport par écran avec captures locales hors Git,
  écarts classés, aucune régression non documentée.
- **Tests** : `./dev agent check`.
- **Livrables** : rapports + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
