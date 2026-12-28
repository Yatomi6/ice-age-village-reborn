# C16 — Animations scénarisées de déblocage (Buck/Dino World, bateau pirate)

- **Identifiant** : C16 (worktree `agent/animations-deblocage`)
- **Objectif** : identifier puis restituer les animations scénarisées de
  déblocage/passage :
  - **Buck et la glace (Dino World)** : montée de niveau 25/35 (`21_018`
    `DINO_WORLD`, `DINO_WORLD_UNLOCK`), `FUN_00526f88`, dialogues
    `DinoWorldUnlockPrompt`, `Dialog_DinoWorldDialog0_1..5`, `_Dialog1_*`,
    `_Dialog1a_*`, `_Dialog2_*`, `MessageToDinoWorld` ; trouver dans
    `libiceage.so` (Ghidra lecture seule, base `0x100000`) et les BSPRITE les
    sprites/animations et sons (candidat `sfx_buck_expand`) utilisés, puis
    les jouer dans le client au bon déclencheur ;
  - **bateau pirate** : déblocage niveau 11 (`21_018` `PIRATE_SHIP`,
    `MainLevelDescPirateShip`), accès à Sid's Egg Rescue, quest
    `PirateShipProduction` (kind 51) ; identifier l'animation de mise en
    place et les sons associés et la jouer ;
  - documenter chaque valeur (provenance, confiance) dans
    `research/56-animations-deblocage.md` ; aucune valeur inventée ; si une
    animation n'est pas retrouvée, le dire explicitement.
- **Priorité** : P2
- **Dépendances** : C9 intégrée ; Ghidra exclusif ; à lancer après la file UI
  (même fichier `main.rs` que C10..C15).
- **Fichiers autorisés** : `crates/reborn-app/src/**`, `crates/reborn-core/src/**`,
  `crates/reborn-formats/src/**` (+ tests), `research/56-animations-deblocage.md`,
  `docs/progress/animations-deblocage.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, assets, sauvegardes, secrets.
- **Critère de fin** : déclencheurs et animations documentés avec preuves ;
  rendu dans le client ou limite documentée ; tests verts ; `./dev agent
  finish` et SHA complet.
