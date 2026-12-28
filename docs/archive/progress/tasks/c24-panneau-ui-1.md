# C24 — Implémenter le premier panneau UI décodé

- **Identifiant** : C24 (worktree `agent/panneau-ui-1`) — attribuée à
  **FreeBuff** le 27 décembre 2026. Prompt :
  `docs/prompts/c24-panneau-ui-1.md`.
- **Objectif** : implémenter en Rust le panneau décrit par le dossier C23
  (`research/66-panneau-ui.md`), dans un module UI dédié, et remplacer
  l'écran approximatif correspondant :
  - layout, boîtes, clips, textes/clés `.LANG`, polices, couleurs, états,
    hitboxes et callbacks issus du dossier, avec adresse Ghidra et confiance
    en commentaire ;
  - câblage minimal dans `main.rs`/`scene_ui.rs` sans régression des autres
    panneaux ;
  - tests ciblés, essai local avec captures hors dépôt si possible ;
  - note `docs/progress/panneau-ui-1.md`.
- **Priorité** : P0 (premier panneau UI 1:1)
- **Dépendances** : C23 intégrée (`research/66-panneau-ui.md`), C22 de
  préférence intégrée ; **aucune session Ghidra** (FreePi peut préparer le
  panneau suivant en parallèle).
- **Fichiers autorisés** : module UI dédié au panneau cible (nouveau
  `crates/reborn-app/src/ui_<nom>.rs` ou module existant du panneau),
  `crates/reborn-app/src/main.rs` (câblage minimal),
  `crates/reborn-app/src/scene_ui.rs` (câblage minimal si nécessaire),
  `crates/reborn-app/src/ui_reborn.rs` (helpers strictement nécessaires),
  `docs/progress/panneau-ui-1.md`, tests dans ces fichiers.
- **Fichiers interdits** : `tools/ghidra/**`, `research/**` (sauf lecture),
  `docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
  `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-core/**`,
  `crates/reborn-formats/**`, `crates/reborn-render/**` sauf blocage
  strictement nécessaire et documenté, autres modules UI, assets, captures,
  sauvegardes, secrets.
- **Hors périmètre** : décodage Ghidra, nouvelle règle de gameplay, panneaux
  autres que le panneau cible.
- **Critère de fin** : panneau cible décodé et fonctionnel, tests ciblés et
  `./dev agent check` verts, captures locales hors dépôt si possible, note
  `docs/progress/panneau-ui-1.md`, branche propre, `./dev agent finish` et
  SHA complet.
