# C17 — Refonte visuelle complète de l'UI Reborn d'après les 28 captures

- **Identifiant** : C17 (worktree `agent/refonte-ui-captures`)
- **Objectif** : reprendre **toute** l'interface Reborn à partir des 28 captures
  originales de `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`
  (hors dépôt, lecture seule) : mesure, audit écran par écran, puis corrections
  de structure, palette, typographie, composants, états, z-order et hitboxes.
  Écrans visés : HUD village et tiroir (#1, #3, #5, #21), popups de bâtiment et
  de jeu (#2, #26), quêtes et dialogues (#4, #22–#24), boutique STUFF (#6–#9),
  inventaire et collections (#15–#16), nurserie (#10–#13), mini-jeux (#14,
  #27), VIP (#17), IAP pièces/glands (#18–#19), chargement (#20, #25), carte
  du monde (#28) si l'écran existe déjà (sinon limite documentée, C12).
- **Priorité** : P0 (qualité visuelle de la version jouable)
- **Dépendances** : C9..C14 intégrées ; captures locales hors dépôt ;
  `docs/design/ui-reborn.md`, `ui-reborn-ecrans.md`, `inventaire-captures.md`.
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/src/scene_ui.rs`, `crates/reborn-app/src/textures.rs`,
  `crates/reborn-app/src/menu.rs`, `crates/reborn-app/src/ui_reborn.rs`,
  `crates/reborn-app/src/ui_shop.rs`, `crates/reborn-app/src/ui_nursery.rs`,
  `crates/reborn-app/src/ui_quests.rs`, `crates/reborn-app/src/ui_minigames.rs`,
  `crates/reborn-render/src/**` (si strictement nécessaire), tests dans ces
  fichiers, `docs/validation/rapport-c17.md`, `research/61-refonte-ui-captures.md`,
  `docs/progress/refonte-ui-captures.md`.
- **Fichier réservé à C15 (Copilot)** : `crates/reborn-app/src/ui_tutorial.rs`
  (ne pas créer ni modifier) ; ne pas retirer les appels `ui_tutorial::*` que
  C15 ajoute dans `main.rs`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, `crates/reborn-core/**`, `crates/reborn-formats/**`,
  captures, assets, sauvegardes, secrets.
- **Critère de fin** : chaque écran capturé a été audité et corrigé ou son écart
  est documenté avec preuve ; captures locales avant/après hors dépôt en
  1280×720 et 938×522 ; tests verts ; `./dev agent finish` et SHA complet.
