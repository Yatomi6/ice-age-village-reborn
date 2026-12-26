# L4 — Release Linux vérifiée et installation sur machine vierge

- **Identifiant** : L4 (worktree `agent/release-linux`)
- **Objectif** : finaliser la distribution Linux : construire l'archive/paquet,
  vérifier son contenu, tester l'installation et le lancement dans un
  environnement propre, corriger les scripts `packaging/linux/` et compléter
  `docs/linux.md`.
- **Priorité** : P1
- **Dépendances** : L1, R6, R7, R8 (fusionnés).
- **Fichiers autorisés** : `packaging/linux/**`, `docs/linux.md`,
  `docs/progress/release-linux.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : artefact construit hors dépôt, installation testée
  ou limite expliquée, commandes documentées et reproductibles.
- **Tests** : `bash tools/agent.sh env ./dev agent check` ; scripts
  `packaging/linux/package.sh` en mode test.
- **Livrables** : scripts/docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
