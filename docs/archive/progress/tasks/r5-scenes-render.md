# R5 — Système de scènes et mise en page multi-écrans

- **Identifiant** : R5 (worktree `agent/scenes-render`)
- **Objectif** : fournir dans `reborn-render` un système déclaratif de scènes
  pour les écrans du jeu (titre, village/HUD, boutique, quêtes, nurserie,
  collections, succès, aide, VIP/événements, statut du village, mini-jeux) :
  arbre de mise en page, éléments interactifs/focus, transitions entre écrans,
  rendu SVG de contrôle et tests.
- **Priorité** : P1
- **Dépendances** : R2, R3, R4, V4 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-render/src/**`, tests
  `reborn-render`, `research/46-scenes-render.md`,
  `docs/progress/scenes-render.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets, sauvegardes, secrets.
- **Critères de réussite** : API claire, données de mise en page issues de
  `docs/validation/`/`research/`, sortie SVG déterministe pour chaque écran,
  tests unitaires, aucune valeur propriétaire dans Git.
- **Tests** : `bash tools/agent.sh env cargo test --locked -p reborn-render` ;
  `./dev agent check`.
- **Livrables** : code/tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
