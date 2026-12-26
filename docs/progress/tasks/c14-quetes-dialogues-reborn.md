# C14 — Quêtes, dialogues guidés et popups en UI Reborn

- **Identifiant** : C14 (worktree `agent/quetes-dialogues-reborn`)
- **Objectif** : refaire en UI Reborn le parcours de quête d'après les captures
  originales (#4 popup « GLORIOUS FOOD », #22–23 dialogue à étapes
  « CRYSTALS ARE A MOTH'S BEST FRIEND », #24 confirmation de destination) :
  - panneau GOALS (liste, détail, tâches avec compteurs, récompenses,
    prérequis), libellés `.LANG`, icônes d'état à la place des `[x]`/`[ ]` ;
  - popup de nouvelle quête et de complétion (illustration, titre, tâche,
    bouton d'action) ;
  - dialogues guidés à étapes : `Let's Go` → objectif (`1 / 2 — ...`) +
    `Go There!` / `Skip for N` / fermeture, sans valeur inventée (masquer
    `Skip` si le prix n'est pas décodé, cf. PC-08) ;
  - confirmation de destination (« Would you like to go to ...? ») et
    branchement sur la carte/biome ;
  - accepter une quête change réellement l'état actif ; suivre au moins les
    types de tâches déjà décodés (ne pas en inventer) ;
  - sons `sfx_ui_quest_new/update/complete`, `sfx_character_popup`,
    `sfx_ui_confirm/denied/open/close` ;
  - tests de layout et de logique (1280×720, 938×522), `docs/validation/04-quetes.md`
    mis à jour.
- **Priorité** : P0
- **Dépendances** : C9 intégrée (kit `ui_reborn.rs`), C1 intégrée ; R14 pour
  la géométrie si disponible.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_quests.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  `crates/reborn-core/src/quests.rs` (+ tests), `docs/validation/04-quetes.md`,
  `docs/progress/quetes-dialogues-reborn.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, assets, sauvegardes, secrets.
- **Critère de fin** : parcours de quête complet et lisible, aucune action
  factice, tests verts, `./dev agent finish` et SHA complet.
