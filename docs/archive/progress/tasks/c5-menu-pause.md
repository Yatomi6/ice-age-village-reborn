# C5 — Menu pause, options, langue, aide, crédits, contact (PC-02, PC-13)

- **Identifiant** : C5 (worktree `agent/menu-pause`) — **attribuée à
  Copilot** le 27 décembre 2026.
- **Objectif** : implémenter le menu/pause original et ses entrées :
  - `Échap` met en pause ; panneaux et entrées : reprendre, aide, options,
    langue, à propos/crédits (`21_021`), réglages, sons, notifications, connexion,
    réinitialiser, quitter ; clés `.LANG` `MainResume`, `MainHelp`, `MainOptions`,
    `MainLanguage`, `MainAbout`, `MainSettings`, `MainSounds`,
    `MainNotifications`, `MainConnect`, `MainReset`, `MainQuit`, `MainHelp_*`,
    `MainCredits_Title`, `Contact_Contact_Menu_Title/Address/Email` ;
  - tables `21_021` (crédits), `21_027` (contacts), `21_026` (aide) ;
  - pile de retour conforme à `FUN_0049e844` / `FUN_004bcc38` (PC-13) ;
  - sons `sfx_ui_open`/`close`/`back`/`select`/`confirm`/`denied`, `m_title`
    au retour titre ;
  - remise à faux du focus sur fermeture/`Échap`, ordre de focus visuel.
  - Mettre à jour la checklist `docs/validation/08-menu-aide.md`.
- **Priorité** : P0
- **Dépendances** : C1 et C9 intégrées, R12 (design system UI Reborn), C15
  intégrée ; tables `.LANG`/`21_026` (champs numériques en confiance basse,
  ne pas figer).
- **Concurrence** : Codex C17 travaille aussi sur `main.rs` et les modules UI.
  Copilot garde le menu dans `crates/reborn-app/src/ui_pause.rs` (nouveau) et
  ne fait dans `main.rs` qu'un câblage minimal additif, en commit dédié, sans
  reformater ni réordonner les blocs existants. Ne pas modifier `scene_ui.rs`,
  `ui_reborn.rs`, `ui_shop.rs`, `ui_nursery.rs`, `ui_quests.rs`,
  `ui_minigames.rs`, `ui_tutorial.rs`, `textures.rs`, `menu.rs` (Codex C17) ni
  `reborn-core/**`.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_pause.rs` (nouveau),
  `crates/reborn-app/src/main.rs` (câblage minimal additif uniquement),
  `crates/reborn-formats/src/**` (+ tests) si un parseur de table est
  strictement nécessaire, `crates/reborn-render/src/**` si strictement
  nécessaire, `docs/validation/08-menu-aide.md`, `research/54-menu-pause.md`,
  `docs/progress/menu-pause.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`,
  `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, `docs/progress/board.md`, `crates/reborn-core/**`,
  modules UI C17, assets, sauvegardes, secrets.
- **Critères de réussite** : menu pause accessible, entrées fonctionnelles ou
  documentées comme non disponibles sans invention, pile de retour correcte,
  focus remis à zéro, tests ajoutés, captures locales de validation (hors dépôt).
- **Tests** : `cargo test -p reborn-app --locked` ciblé puis `./dev agent check`.
- **Livrables** : code + tests + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
