# C13 — Mini-jeux en UI Reborn

- **Identifiant** : C13 (worktree `agent/minijeux-reborn`)
- **Objectif** : refaire les écrans de mini-jeux avec le kit `ui_reborn.rs`
  d'après les captures originales (menu Kung Fu Scrat / `Slice Piranhas`,
  `Play for 1`, écran de résultat `+3`, plateau de jeu) :
  - menu de mini-jeux (cartes illustrées, coût, bouton jouer, retour) ;
  - boucle de jeu et écran de résultat (score, récompense issue des tables
    locales, rejouer/retour) ; aucun barème inventé (cf. PC-20 : si une valeur
    n'est pas décodée, la masquer/noter « à confirmer ») ;
  - HUD de partie lisible, pause, focus clavier + souris, aucun doublon
    texte/boutons (`[1]`/`[2]` supprimés) ;
  - tests de layout et de logique de résultat.
- **Priorité** : P2
- **Dépendances** : C9, C10, C11 intégrées ; A1/A2 et W1/M1 (noyaux mini-jeux) intégrés ; C4 (barèmes, PC-20). Constat R16 (`research/59-captures-animations.md`) : les écrans de mini-jeux n'ont pas été atteints en jeu via adb, donc se fier aux captures et aux tables locales.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_minigames.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  tests de `crates/reborn-app/`, `docs/progress/minijeux-reborn.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, assets, sauvegardes, secrets, cache utilisateur.
- **Critères de réussite** : écrans navigables ; récompenses non inventées ;
  tests verts ; suite verte.
- **Tests** : tests ciblés `reborn-app` puis `./dev agent check`.
- **Livrables** : module + écrans + tests + note
  `docs/progress/minijeux-reborn.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
