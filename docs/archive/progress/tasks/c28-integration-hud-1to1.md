# C28 — Intégrer le HUD du village 1:1 décodé (P=0)

- **Identifiant** : C28 (worktree `agent/integration-hud-1to1`) — attribuée à
  **FreeBuff** le 27 décembre 2026, prête après C27. Prompt :
  `docs/prompts/c28-integration-hud-1to1.md`.
- **Objectif** : remplacer le HUD actuel (non conforme) par l'implémentation
  1:1 issue du dossier C27 (`research/68-hud-1to1.md`) :
  - positions/boîtes absolues, clips, sprites/frames du cache, textes `.LANG`,
    polices/échelles/couleurs, ombres, fondus ;
  - barre haute, barre XP, badge, tiroirs GOALS/STUFF, colonne d'actions,
    états et hitboxes exacts, callbacks/cibles décodés ;
  - ordre de dessin, transitions et visibilité ;
  - tests ciblés, captures locales hors dépôt, note
    `docs/progress/integration-hud-1to1.md`.
- **Priorité** : P0 (HUD 1:1 visible)
- **Dépendances** : C27 intégrée (`research/68-hud-1to1.md`), C22/C25
  intégrées ; **aucune session Ghidra** (FreePi peut préparer le panneau
  suivant en parallèle).
- **Fichiers autorisés** : `crates/reborn-app/src/ui_hud.rs`,
  `crates/reborn-app/src/scene_ui.rs` (hitboxes/navigation HUD),
  `crates/reborn-app/src/main.rs` (câblage minimal),
  `crates/reborn-app/src/ui_reborn.rs` (helpers strictement nécessaires),
  `crates/reborn-app/src/textures.rs` (accès aux sprites/frames du cache
  strictement nécessaire), `docs/progress/integration-hud-1to1.md`, tests
  dans ces fichiers.
- **Fichiers interdits** : `tools/ghidra/**`, `research/**` (lecture seule),
  `docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
  `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.*` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-core/**`,
  `crates/reborn-formats/**`, `crates/reborn-render/**` sauf blocage
  strictement nécessaire et documenté, autres modules UI, assets, captures,
  sauvegardes, secrets.
- **Critère de fin** : HUD décodé rendu et fonctionnel, tests ciblés et
  `./dev agent check` verts, captures locales hors dépôt si possible, note
  `docs/progress/integration-hud-1to1.md`, branche propre,
  `./dev agent finish` et SHA complet.
