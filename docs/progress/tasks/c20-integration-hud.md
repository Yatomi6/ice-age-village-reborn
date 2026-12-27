# C20 — Intégrer le HUD décodé C19 dans le client

- **Identifiant** : C20 (worktree `agent/integration-hud`) — attribuée à
  **Codex** le 27 décembre 2026. Prompt :
  `docs/prompts/c20-integration-hud.md`.
- **Objectif** : rendre visible dans le client Linux le travail de décodage
  C19 (`research/63-hud-code.md`) sans réinventer les valeurs non
  confirmées :
  - style de texte HUD : ombre noire (+1, +1) à 1/3 d'intensité puis texte ;
  - nom du joueur tronqué à 7 unités + `...` (`5a9cb0`) ;
  - barre XP : découpage horizontal `tronc(L × R)`, pourcentage à
    `x + tronc(L/2) + 5, Y + 2`, masquage niveau 1 et niveau 2 à 0 % ;
  - GOALS (`MessageHUD_Quest`) et STUFF (`MessageHUD_Tools`) avec les
    échelles C19 ;
  - colonne d'actions : cinq clés `.LANG` décodées
    (`MessageHUD_Tools_Shop`, `_Breeding`, `_Collection`, `_Menu`,
    `_Social`), destinations existantes, clip et zones cliquables avec marge
    ±2 px et extension +10 px de la branche par défaut ;
  - boutons `+` : les deux vers la boutique, sans attribuer les modes 0/1
    aux devises sans preuve.
- **Priorité** : P0 (changements visibles demandés par le propriétaire)
- **Dépendances** : C19 intégrée (`fefc81d`, fusion `25a1293`), C17/C6/C15/Q4
  intégrées ; base `79e9ae5abed1af6eee773434da209ed38fae5fe2`.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_reborn.rs`,
  `crates/reborn-app/src/scene_ui.rs`, `crates/reborn-app/src/main.rs`
  (câblage minimal HUD uniquement), tests dans ces fichiers,
  `docs/progress/integration-hud.md`, `research/63-hud-code.md`
  (corrections factuelles sourcées uniquement).
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, `docs/prompts/**`, `docs/progress/tasks/**`,
  `research/**` autre que 63, `crates/reborn-core/**`,
  `crates/reborn-formats/**`, `crates/reborn-render/**` sauf blocage
  strictement nécessaire et documenté, `ui_pause.rs`, `ui_tutorial.rs`,
  autres modules UI, assets, captures, sauvegardes, secrets.
- **Hors périmètre** : zoom ±, plein écran, avatar, ancrages des soldes et
  pied XP distinct (non attribués par C19) ; écran Social (C12) ; nouvelles
  règles de gameplay ; nouvelles ressources graphiques.
- **Critère de fin** : changements visibles du HUD (ou limites écran
  explicites), tests ciblés et `./dev agent check` verts, captures locales
  hors dépôt si possible, note `docs/progress/integration-hud.md`, branche
  propre avec `./dev agent finish` et SHA complet.
