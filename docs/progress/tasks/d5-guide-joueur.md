# D5 — Guide du joueur et FAQ

- **Identifiant** : D5 (worktree `agent/guide-joueur`)
- **Objectif** : rédiger un guide utilisateur clair (installation Linux, import
  de l'APK possédé, lancement, commandes clavier, sauvegardes, dépannage) et
  une FAQ à partir de la documentation existante.
- **Priorité** : P2 (tâche légère, non bloquante)
- **Dépendances** : L1, I2, docs existantes.
- **Fichiers autorisés** : `docs/joueur.md`, `docs/faq.md`,
  `docs/progress/guide-joueur.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : documentation exacte, liens relatifs valides,
  aucune promesse non vérifiée.
- **Tests** : `./dev agent check`.
- **Livrables** : docs + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
