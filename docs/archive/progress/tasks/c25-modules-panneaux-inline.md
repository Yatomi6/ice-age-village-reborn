# C25 — Modules dédiés pour les panneaux inline (Succès, Déblocages, complétion)

- **Identifiant** : C25 (worktree `agent/panneaux-inline-ui`) — attribuée à
  **FreeBuff** le 27 décembre 2026. Prompt :
  `docs/prompts/c25-modules-panneaux-inline.md`.
- **Objectif** : appliquer la règle « un panneau = un module » de C22 aux
  trois écrans encore dessinés dans `main.rs`, **sans aucun changement
  visuel** :
  - `draw_achievements_panel` → `crates/reborn-app/src/ui_achievements.rs` ;
  - `draw_unlocks_panel` → `crates/reborn-app/src/ui_unlocks.rs` ;
  - `draw_completion` et `enum Completion` → `crates/reborn-app/src/ui_completion.rs` ;
  - câblage minimal dans `main.rs` (`mod`, appels, visibilités
    `pub(crate)`/`pub(super)` strictement nécessaires), helpers déplacés
    avec leur panneau ;
  - tests ciblés dans les nouveaux modules, mêmes sorties et mêmes clés
    `.LANG` qu'avant ; captures locales hors dépôt si possible.
- **Priorité** : P1 (préparation des panneaux 1:1, sans Ghidra)
- **Dépendances** : C22 intégrée (`09bd040`, fusion `bf70180`) ; **aucune
  session Ghidra** (FreePi garde C21/C23 en exclusivité).
- **Fichiers autorisés** : `crates/reborn-app/src/ui_achievements.rs` (nouveau),
  `crates/reborn-app/src/ui_unlocks.rs` (nouveau),
  `crates/reborn-app/src/ui_completion.rs` (nouveau),
  `crates/reborn-app/src/main.rs` (câblage minimal),
  `crates/reborn-app/src/ui_reborn.rs` (helpers strictement nécessaires),
  `docs/progress/panneaux-inline-ui.md`, tests dans ces fichiers.
- **Fichiers interdits** : `tools/ghidra/**`, `research/**` (lecture seule),
  `docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
  `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-core/**`,
  `crates/reborn-formats/**`, `crates/reborn-render/**`, autres modules UI
  (`ui_hud.rs`, `ui_shop.rs`, `ui_vip.rs`, `ui_quests.rs`, `ui_nursery.rs`,
  `ui_minigames.rs`, `ui_tutorial.rs`, `scene_ui.rs` sauf blocage
  strictement nécessaire et documenté), assets, captures, sauvegardes,
  secrets.
- **Critère de fin** : trois modules dédiés, aucun changement de rendu ni de
  clés, 100 tests app existants verts + tests des modules, `./dev agent check`
  vert, note `docs/progress/panneaux-inline-ui.md`, branche propre,
  `./dev agent finish` et SHA complet.
