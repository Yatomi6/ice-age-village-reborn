# C6 — VIP, IAP, bonus quotidien et événements (PC-03, PC-07)

- **Identifiant** : C6 (worktree `agent/vip-evenements`) — **attribuée à
  FreeBuff** le 27 décembre 2026.
- **Objectif** :
  - remplacer l'affichage brut `V` / `E` / `Info` (PC-07) : mapper
    `VIP_*` (52), `MessageIAP_*` (46), `MessageDaily*` (29), `MainComm*`,
    `MainLiveOps*` vers les clés `.LANG` ou des libellés localisés documentés
    (provenance/confiance) ; description localisée dans `Info` (nom/description
    `21_001`/`21_002`, pas `ani_*` sprite/anim) ;
  - écran VIP avec niveau joueur déduit, paliers et progression (tables `21_022`,
    `21_023`, `21_024`, `21_025`, `21_019`) ;
  - états IAP distincts (achat, annulé, terminé, échec connexion) sans paiement
    réel inventé ;
  - bonus quotidien réclamé/non réclamé persisté (`IceAgeDailyBonus`) ;
  - événements localisés (`21_014`/`21_016`/`21_017`), titre et description.
  - Ne figer aucun champ numérique non décodé ; le noter « à confirmer ».
- **Priorité** : P0
- **Dépendances** : C1, C9, C15 et Q4 intégrées, R12, PC-07.
- **Concurrence** : Codex C17 travaille aussi sur `main.rs` et les modules UI ;
  Copilot C5 travaille dans `ui_pause.rs` et `main.rs` (câblage additif).
  FreeBuff garde tout l'écran dans `crates/reborn-app/src/ui_vip.rs`
  (nouveau) et ne fait dans `main.rs` qu'un câblage minimal additif, en commit
  dédié, sans reformater ni réordonner les blocs existants. Ne pas modifier
  `scene_ui.rs`, `ui_reborn.rs`, `ui_shop.rs`, `ui_nursery.rs`,
  `ui_quests.rs`, `ui_minigames.rs`, `ui_pause.rs`, `ui_tutorial.rs`,
  `textures.rs`, `menu.rs`.
- **Fichiers autorisés** : `crates/reborn-app/src/ui_vip.rs` (nouveau),
  `crates/reborn-app/src/main.rs` (câblage minimal additif uniquement),
  `crates/reborn-core/src/**`, `crates/reborn-formats/src/**` (+ tests),
  `crates/reborn-render/src/**` si strictement nécessaire,
  `docs/validation/09-vip-iap-evenements.md`, `research/30-interface-1to1.md`,
  `research/54-vip-evenements.md`, `docs/progress/vip-evenements.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`,
  `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, `docs/progress/board.md`, modules UI C17/C5/C15,
  assets, sauvegardes, secrets.
- **Critères de réussite** : plus d'identifiants bruts VIP/Événements/Info,
  écrans VIP/événements fonctionnels sur profil de test hors dépôt, bonus
  quotidien persisté, tests ajoutés.
- **Tests** : tests ciblés par crate puis `./dev agent check`.
- **Livrables** : code + tests + notes.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
