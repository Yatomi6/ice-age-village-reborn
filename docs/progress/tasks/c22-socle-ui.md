# C22 — Socle UI 1:1 et références locales

- **Identifiant** : C22 (worktree `agent/socle-ui`) — attribuée à
  **FreeBuff** le 27 décembre 2026. Prompt :
  `docs/prompts/c22-socle-ui.md`.
- **Objectif** : préparer la méthode UI 1:1 sans Ghidra et sans changement
  visuel :
  - inventorier les écrans/panneaux actuels, leurs modules, câblages,
    tests et correspondances connues avec les identifiants de panneaux
    (`P=0`, `0x0d`, `0x13`, `0x1e`, `0x0c`, etc. — confiance marquée) ;
  - extraire le HUD C20 de `ui_reborn.rs` vers `ui_hud.rs` (gabarit de
    module par panneau), sans changer les dessins ni les hitboxes ;
  - documenter les conventions : un panneau = un module, constantes avec
    provenance Ghidra, libellés `.LANG`, pas de pseudocode dans Git,
    câblage `main.rs` réservé à l'intégrateur ;
  - prendre des captures locales de référence hors dépôt à 1280×720 et
    938×522 si l'écran virtuel le permet.
- **Priorité** : P0 (socle de la méthode UI 1:1)
- **Dépendances** : C20 intégrée (`c7a99eb`, fusion `5a6abc9`) ; aucune
  session Ghidra (C21 l'utilise en exclusivité).
- **Fichiers autorisés** : `crates/reborn-app/src/ui_hud.rs` (nouveau),
  `crates/reborn-app/src/ui_reborn.rs`,
  `crates/reborn-app/src/scene_ui.rs`,
  `crates/reborn-app/src/main.rs` (câblage minimal),
  `research/65-ui-socle.md`, `docs/progress/socle-ui.md`.
- **Fichiers interdits** : `tools/ghidra/**`, autre `research/**`,
  `docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
  `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-core/**`,
  `crates/reborn-formats/**`, `crates/reborn-render/**` sauf blocage
  strictement nécessaire et documenté, `ui_pause.rs`, `ui_tutorial.rs`,
  autres modules UI, assets, captures, sauvegardes, secrets.
- **Critère de fin** : module HUD dédié et conventions documentées, aucun
  changement visuel, 100 tests app + `./dev agent check` verts, captures
  locales hors dépôt si possible, note `docs/progress/socle-ui.md`, branche
  propre, `./dev agent finish` et SHA complet.
