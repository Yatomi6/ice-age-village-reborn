# C13 — Mini-jeux en UI Reborn

- **Branche** : `agent/minijeux-reborn`
- **Base** : `4b5ed28` (C11 intégrée, C13 attribuée)
- **Périmètre** : `crates/reborn-app/src/ui_minigames.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  `docs/progress/minijeux-reborn.md`.

## Résultat

- Nouveau module `ui_minigames.rs` construit avec le kit `ui_reborn.rs`
  (`Bounds`, `ButtonState`, `localized`, `focus`) et d'après les captures
  #27 / `docs/design/ui-reborn-ecrans.md` §5 :
  - **Menu** : panneau bleu clair, deux cartes illustrées (Kung Fu Scrat,
    Sid's Egg Rescue) avec titre, règles, record, badge de déblocage
    `21_018` (`MarketItemUnlockLevel`), coût, boutons `Play`/`Practice`,
    bouton Retour et X rouge. Plus aucun `[1]`/`[2]` ; les raccourcis
    `game1`/`game2` sont retirés de `scene_ui::layout(Screen::MiniGames)`.
  - **Partie** : plateau plein cadre, HUD lisible (titre, score formaté
    `.LANG`, HIT/MISS/COMBO pour Kung Fu Scrat, bulles/profondeur à icônes
    pour Sid), bouton pause, piste de progression en bas (6–94 % / 93–97 %),
    rappel des touches en puces ; clic sur le plateau = même action que
    la touche principale (`minigame_board_click`).
  - **Pause** : modale centrée (`Minigame_KungFuScrat_Pause`), boutons
    Reprendre (`MainResume`) / Quitter (`MainQuit`), X rouge. Quitter
    termine proprement la partie en cours (`abort_minigame_run`) au lieu
    de laisser une session bloquée.
  - **Résultat** : modale centrée, titre `Minigame_KungFuScrat_Win_Title`,
    « New Record! » si applicable, stats W1 (hit count, max combo, score),
    récompense issue uniquement du `payout` de `RewardScale`, boutons
    Rejouer (`Minigame_KungFuScrat_Lose_Button_Rertry`) et Retour.
  - **Clavier + souris** : flèches/Tab changent le focus, Entrée/Espace
    activent, Échap ferme/revient ; survol, appui et focus visibles ;
    clics par `Selection::Minigame*`.
- **PC-20 / aucune valeur inventée** :
  - récompense : `RewardScale::default()` reste vide (C4 : aucun barème dans
    l'APK) ; `reward_lines` ne produit des lignes que depuis un payout
    fourni, sinon l'écran affiche `?` (`MessageQuestionMark`) ;
  - coût d'entrée : non décodé (réglages distants `FUN_004929b8`, C4 §2.2) ;
    `ENTRY_COST_DECODED = false`, le bouton `Play` payant reste inactif,
    le coût affiche `?`, et seul `Practice` (sans récompense, W1) lance
    une partie ;
  - barre de progression : piste vide (`bar_fraction` retourne `None`),
    aucune durée/cible inventée.
- Provenance des valeurs : niveaux de déblocage `21_018` (`UnlockRules`,
  confiance élevée) ; score/stats/record `reborn-core::minigames` (W1) ;
  libellés clés `.LANG` existantes (`Minigame_KungFuScrat_*`,
  `Minigame_SidDiving*`, `Minigame_Minigame_KungFuScrat_HighScoreText`,
  `MainResume`, `MainQuit`, `MainHelp_Button_Back`, `MessageQuestionMark`),
  inventaire `docs/design/ui-reborn-libelles.md` et cache local en lecture
  seule.

## Commandes exécutées

```bash
git status -sb
git log main -5 --oneline
./dev agent conflicts --mine
bash tools/agent.sh env cargo test --locked -p reborn-app ui_minigames
bash tools/agent.sh env cargo test --locked -p reborn-app scene_ui
bash tools/agent.sh env cargo test --locked -p reborn-app
rustfmt --edition 2021 crates/reborn-app/src/ui_minigames.rs crates/reborn-app/src/scene_ui.rs crates/reborn-app/src/main.rs
bash tools/agent.sh env ./dev agent check
```

## Tests

- `cargo test --locked -p reborn-app ui_minigames` — 6 tests OK :
  `layouts_fit_reference_and_window_sizes` (938×522 et 1280×720),
  `unlock_levels_come_from_21_018_rules`,
  `result_rows_use_run_stats_and_never_invent_a_reward`,
  `reward_lines_follow_the_local_payout_only`,
  `hud_entries_format_from_lang_and_run_stats`,
  `labels_are_lang_keys_without_duplicate_shortcuts`.
- `cargo test --locked -p reborn-app scene_ui` — 8 tests OK (test
  `minigame_scene_has_no_duplicate_shortcut_buttons` remplace l'ancien test
  `[1]`/`[2]`).
- `cargo test --locked -p reborn-app` — 71 tests OK.
- `./dev agent check` — OK (code 0) : build, tests et Clippy ; 2
  avertissements Clippy préexistants dans `main.rs` (hors périmètre) et 1
  dans l'exemple `reborn-formats` ; 88 tests Python OK ; 0 chemin partagé.

## Limites

- Aucun rendu graphique observé en exécution : les écrans sont vérifiés par
  les tests de layout/logique et le build, pas par une capture du client.
  Prochaine vérification : lancer le client, ouvrir `M`, vérifier le menu
  aux deux résolutions, une partie `Practice`, la pause et l'écran de
  résultat.
- Aucun coût d'entrée ni barème de récompense n'est décodé : `Play` payant
  reste inactif et la récompense affiche `?` (PC-20) ; à réactiver dès
  qu'un profil de réglages local/LiveOps est disponible.
- Les stats Sid « bulles » et « profondeur » n'ont pas de clé `.LANG`
  dédiée : elles sont affichées en HUD à icônes et non sur l'écran de
  résultat (seul le score y figure, avec `Win_Content3`).
- La barre de progression reste vide faute de durée/cible décodée.
- Captures R16 : les écrans de mini-jeux n'ont pas été atteints via adb ;
  géométrie issue des captures fixes #14/#27 et des décisions R14.
