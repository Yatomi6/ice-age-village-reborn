# C34 — Préparation de l'implémentation du panneau P=30 Collections

- **Identifiant** : C34 (worktree `agent/preparation-p30`) — attribuée à
  **FreePi-2** le 27 décembre 2026. Prompt :
  `docs/prompts/c34-preparation-p30.md`.
- **Objectif** : préparer, **sans Ghidra et sans modifier de code Rust**,
  l'implémentation 1:1 du panneau **P=30 Collections** (priorité 4 de C21,
  dont le dossier Ghidra C33 est en cours) :
  - inventaire de l'existant : écrans/collections actuels (main.rs,
    ui_reborn.rs, ui_achievements.rs, ui_unlocks.rs, ui_completion.rs,
    ui_shop.rs, scene_ui.rs — lecture seule), succès, collections, entrées
    et câblage ;
  - cache local en lecture seule (`~/iav-cache`) : tables de collections
    (tables 21_0xx concernées), sprites/textures potentiels, noms de clés
    `.LANG` seulement ;
  - écarts existant ↔ cible 1:1, dépendances vers C33
    (`research/73-panneau-p30.md`), risques, recommandation de module et de
    découpage pour la tâche d'implémentation.
- **Priorité** : P1 (prépare l'implémentation après C33)
- **Dépendances** : C21/C23/C27/C31/C32 intégrées ; lecture seule de
  `~/iav-cache` ; aucune session Ghidra ; aucun conflit avec C28
  (`ui_hud.rs`/`main.rs`) ni C33 (`research/73-panneau-p30.md`, Ghidra).
- **Fichiers autorisés** : `research/74-p30-preparation.md`,
  `docs/progress/preparation-p30.md`.
- **Fichiers interdits** : `crates/**`, `tools/ghidra/**`, `research/**`
  (sauf création de `74-p30-preparation.md` et lecture), `docs/prompts/**`,
  `docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
  `PROGRESS.md`, `ROADMAP.md`, `Cargo.*`, `.github/`, `tools/check.sh`,
  assets, captures, sauvegardes, secrets.
- **Critère de fin** : notes complètes et sourcées (provenance + confiance),
  aucun contenu propriétaire dans Git, `./dev agent check` vert, branche
  propre, SHA complet communiqué.
