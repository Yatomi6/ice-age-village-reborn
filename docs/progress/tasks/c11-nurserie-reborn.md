# C11 — Nurserie et élevage en UI Reborn

- **Identifiant** : C11 (worktree `agent/nurserie-reborn`)
- **Objectif** : refaire l'écran Nurserie avec le kit `ui_reborn.rs` d'après
  les captures originales (nids `EMPTY NEST`, `Get a Baby` / `Unlock`,
  progression `X temps restant`, familles complétées/disponibles, éclosion
  `Hatch your babies…`) :
  - grille des nids avec état (vide, bébé en cours + compte à rebours,
    verrouillé + condition), actions contextuelles, panneau de famille
    (animal, stade, récompense) ;
  - libellés `.LANG`/tables locales, aucune valeur de gameplay inventée
    (durées/coûts issus des tables locales) ;
  - icônes/états au lieu de marqueurs texte ; survol/appui/focus ; molette ;
  - tests de layout et d'état (nid vide, en cours, verrouillé).
- **Priorité** : P1
- **Dépendances** : C9 intégrée, C1 intégrée ; logique élevage existante
  (`reborn-core` A1/A2), aucune nouvelle règle de jeu.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_nursery.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  tests de `crates/reborn-app/`, `docs/progress/nurserie-reborn.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, assets, sauvegardes, secrets, cache utilisateur.
- **Critères de réussite** : écran navigable souris + clavier ; tests verts ;
  suite verte.
- **Tests** : tests ciblés `reborn-app` puis `./dev agent check`.
- **Livrables** : module + écran + tests + note
  `docs/progress/nurserie-reborn.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
