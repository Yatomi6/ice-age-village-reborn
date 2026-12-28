# C30 — Contrôle et finition du panneau P=12 (C24)

- **Identifiant** : C30 (worktree `agent/p12-controle`) — attribuée à
  **FreeBuff** le 27 décembre 2026, en attendant C27. Prompt :
  `docs/prompts/c30-p12-controle.md`.
- **Objectif** : vérifier à l'écran le panneau P=12 Menu/pause implémenté par
  C24 (`ui_menu.rs`) et le finir sans changer son périmètre :
  - captures du client en 938×522 et 1280×720, hors dépôt
    (`/home/yatomi/tmp/c30/`) ;
  - comparaison fiche par fiche avec `research/66-panneau-ui.md` (boîtes,
    hitboxes, polices, couleurs, ombre, ordre, états, visibilités) ;
  - correctifs ciblés dans `ui_menu.rs`, câblage minimal dans `main.rs` /
    `scene_ui.rs` si nécessaire ;
  - tests ciblés (`cargo test -p reborn-app --locked`) ;
  - livrables `docs/progress/p12-controle.md` et, si utile,
    `research/70-p12-controle.md`.
- **Priorité** : P0 (UI 1:1, suite de C24)
- **Dépendances** : C24 intégrée (`e3964e1`) ; aucune session Ghidra ;
  indépendant de C27 (FreePi) tant que `ui_hud.rs` n'est pas touché.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_menu.rs` (principal),
  `crates/reborn-app/src/main.rs` et `scene_ui.rs` (câblage minimal),
  `crates/reborn-app/src/ui_reborn.rs` (si strictly nécessaire),
  `docs/progress/p12-controle.md`, `research/70-p12-controle.md`.
- **Fichiers interdits** : `crates/reborn-app/src/ui_hud.rs`,
  `docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
  `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.*`, `.github/`, autres
  `research/**`, assets, captures, sauvegardes, secrets.
- **Critère de fin** : écarts constatés et corrigés documentés, captures
  locales hors dépôt, `./dev agent check` vert, branche propre,
  `./dev agent finish` et SHA complet.
