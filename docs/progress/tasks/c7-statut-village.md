# C7 — Statut du village, nom du village et social (PC-04)

- **Identifiant** : C7 (worktree `agent/statut-village`)
- **Objectif** :
  - panneau de statut complet avec titre `MessageVillageStatus_Title` et les
    catégories `.LANG` (Animal, Safety, FunBuilding, Size, Reputation,
    Decoration) et valeurs réelles de l'état du village ; brancher la page
    `VillageStatus` de `reborn-render::scenes` ;
  - écran de nom du village (`MessageVillageName_*`) avec champ/valider/annuler
    et persistance `IceAgeVillage` (sémantique des champs à confirmer et
    documentée, confiance moyenne) ;
  - panneau social (`MessageHUD_Tools_Social`) avec liste/actions ou repli
    documenté (aucun backend, `server/` vide) si aucune fonctionnalité n'est
    sourcée ;
  - sons `sfx_ui_confirm`/`denied`/`open`/`close` ; mettre à jour la
    checklist `docs/validation/10-statut-village.md`.
- **Priorité** : P0
- **Dépendances** : **C1 et C9 intégrées** (même fichier `main.rs`), R12 ; champs
  `IceAgeVillage` à confirmer (`research/22`-`research/30`).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/src/scene_ui.rs`, `crates/reborn-render/src/**`,
  `crates/reborn-formats/src/**` (+ tests), `docs/validation/10-statut-village.md`,
  `research/30-interface-1to1.md`, `research/54-statut-village.md`,
  `docs/progress/statut-village.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`,
  `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, `docs/progress/board.md`, assets, sauvegardes, secrets.
- **Critères de réussite** : statut complet affiché, nom du village saisissable
  et persisté (ou limites documentées), social présent ou repli documenté,
  tests ajoutés.
- **Tests** : tests ciblés par crate puis `./dev agent check`.
- **Livrables** : code + tests + notes.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
