# C15 — Tutoriel de première partie (UI Reborn)

- **Identifiant** : C15 (worktree `agent/tutoriel-reborn`) — **attribuée à
  Copilot** le 27 décembre 2026.
- **Objectif** : rendre le tutoriel original jouable au démarrage d'une
  nouvelle partie :
  - décoder en lecture seule (Ghidra, projet `/tmp/ghidra_proj`, base
    `0x100000`) le déclenchement et l'ordre des étapes (`TutorialsTutorial_*`,
    54+ clés `.LANG`, `IceAgeFirstAction` non décodé) ; documenter la
    provenance et la confiance dans `research/55-tutoriel.md` ;
  - lecture/écriture du fichier `IceAgeFirstAction` si le format est établi
    (`reborn-formats`) ; sinon documenter le blocage ;
  - étapes guidées dans le client : masque/highlight sur l'élément cible,
    texte `.LANG`, bouton suivant/fermer, sortie propre, pas de rejouer une
    fois terminé ;
  - tutoriels de mini-jeux (Kung Fu Scrat `Minigame_KungFuScrat_Tuto_*`,
    Sid's Egg Rescue `TutorialsUP13_SidDiving_Popup1..6`) : au moins le
    premier écran de règles si les clés et la mise en page sont sourcées ;
  - tests déterministes (sans cache réel quand possible) et note
    `docs/progress/tutoriel-reborn.md`.
- **Priorité** : P1
- **Dépendances** : C14 intégrée, C9 intégrée ; Ghidra exclusif (aucune autre
  session Ghidra en parallèle ; Codex C17, FreeBuff Q4 et FreePi R20 n'utilisent
  pas Ghidra).
- **Concurrence** : Codex C17 travaille aussi sur `crates/reborn-app/src/main.rs`
  et les modules UI. Copilot garde tout le tutoriel dans
  `crates/reborn-app/src/ui_tutorial.rs` (nouveau) et ne fait dans `main.rs`
  que le **câblage minimal** (module, état, appels dessin/entrée), en commit
  dédié, sans reformater ni réordonner les blocs existants. Ne pas modifier
  `scene_ui.rs`, `ui_reborn.rs`, `ui_shop.rs`, `ui_nursery.rs`, `ui_quests.rs`,
  `ui_minigames.rs`, `textures.rs`, `menu.rs` (Codex C17) ni `reborn-core/**`
  (FreeBuff Q4).
- **Fichiers autorisés** : `crates/reborn-app/src/ui_tutorial.rs` (nouveau),
  `crates/reborn-app/src/main.rs` (câblage minimal uniquement),
  `crates/reborn-formats/src/**` (+ tests), `research/55-tutoriel.md`,
  `docs/progress/tutoriel-reborn.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.*` racine,
  `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, `crates/reborn-core/**`, modules UI C17, assets,
  sauvegardes, secrets.
- **Critère de fin** : tutoriel de première partie jouable ou limites
  documentées avec preuves ; tests verts ; `./dev agent finish` et SHA
  complet.
