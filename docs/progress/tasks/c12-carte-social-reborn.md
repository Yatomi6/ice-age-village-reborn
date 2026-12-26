# C12 — Carte du monde, voisins et social en UI Reborn

- **Identifiant** : C12 (worktree `agent/carte-social-reborn`)
- **Objectif** : refaire l'écran Carte du monde / voisins / social avec le kit
  `ui_reborn.rs` d'après les captures originales (carte des villages, îles,
  `Visit New Village`, `Secret's Nook`, boutons d'action, badges) :
  - écran carte avec îles/villages visitables, position du village du joueur,
    bouton de visite, retour, zoom/déplacement ;
  - panneau social (liste des voisins / visite), état vide explicite et
    libellé localisé, aucune donnée réseau inventée (multijoueur reporté) ;
  - libellés `.LANG`/tables locales ; icônes et états au lieu de marqueurs ;
  - tests de layout et d'état (aucun voisin, village courant présent).
- **Priorité** : P2
- **Dépendances** : C9 intégrée, C7 (statut/nom/social) intégrée.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_world.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  tests de `crates/reborn-app/`, `docs/progress/carte-social-reborn.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, assets, sauvegardes, secrets, cache utilisateur.
- **Critères de réussite** : écran navigable ; aucun service réseau requis ;
  tests verts ; suite verte.
- **Tests** : tests ciblés `reborn-app` puis `./dev agent check`.
- **Livrables** : module + écran + tests + note
  `docs/progress/carte-social-reborn.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
