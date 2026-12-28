# C18 — HUD du village exact d'après captures adb du jeu original

- **Identifiant** : C18 (worktree `agent/hud-original-adb`) — attribuée à
  **Codex** le 27 décembre 2026.
- **Objectif** :
  - prendre des captures **adb** fraîches du jeu original réel (Waydroid ou
    appareil/émulateur connecté) : village hiver, village jungle si accessible,
    HUD au-dessus d'un panneau, états utiles du HUD ; conserver les PNG et les
    sorties `wm size`/`wm density` **hors dépôt** ;
  - mesurer le HUD original depuis ces captures (barre supérieure, avatar,
    niveau, VIP, pièces, glands, boutons `+`, menu, GOALS + badge, STUFF,
    colonne d'actions, zoom/plein écran, pied XP) : pixels, pourcentages,
    couleurs, polices, espacements, z-order et zones cliquables ;
  - modifier le HUD Reborn (`ui_reborn.rs`, `main.rs`, `scene_ui.rs`,
    `textures.rs`) pour qu'il soit **exactement pareil** que l'original,
    textures/sprites/polices du cache local et libellés `.LANG` uniquement ;
  - documenter chaque valeur reprise (capture, coordonnées, provenance,
    confiance) dans `research/62-hud-original-adb.md`, les écarts résiduels
    dans `docs/validation/rapport-c18.md`, et la note de tâche dans
    `docs/progress/hud-original-adb.md`.
- **Priorité** : P0
- **Dépendances** : C17 intégrée ; R20 intégrée ; Waydroid + adb doivent être
  actifs au moment de l'exécution (Waydroid était `STOPPED` à la préparation) ;
  cache local et sauvegarde du jeu original hors dépôt.
- **Concurrence** : Codex est l'écrivain principal du HUD (`ui_reborn.rs`,
  `main.rs`, `scene_ui.rs`, `textures.rs`). FreeBuff C6 travaille dans
  `ui_vip.rs` + câblage additif `main.rs` ; C5 (reprise) travaille dans
  `ui_pause.rs` + câblage additif `main.rs`. Ne pas modifier `ui_vip.rs`,
  `ui_pause.rs`, `ui_tutorial.rs`, `ui_shop.rs`, `ui_nursery.rs`,
  `ui_quests.rs`, `ui_minigames.rs`, `reborn-core/**`, `reborn-formats/**`.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_reborn.rs`,
  `crates/reborn-app/src/scene_ui.rs`, `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/src/textures.rs` (+ tests dans ces fichiers),
  `research/62-hud-original-adb.md`, `docs/validation/rapport-c18.md`,
  `docs/progress/hud-original-adb.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, `docs/design/**`, modules UI d'une autre tâche,
  `crates/reborn-core/**`, `crates/reborn-formats/**`, captures, assets,
  sauvegardes, secrets.
- **Critère de fin** : captures adb originales obtenues et mesurées, HUD Reborn
  aligné sur ces mesures et vérifié à l'écran aux deux tailles, écarts
  résiduels documentés avec preuves, tests verts, `./dev agent finish` et SHA
  complet. Si adb est indisponible ou bloqué, arrêter sans inventer et
  documenter le blocage exact.
