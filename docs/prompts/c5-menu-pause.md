# Prompt Copilot — C5 « Menu pause, options, langue, aide, crédits, contact » (UI Reborn)

Tu es l'agent **Copilot** de la tâche C5 (worktree `agent/menu-pause`,
branche `agent/menu-pause`), sous la coordination de l'orchestrateur.
Ne lance pas d'orchestration et n'intègre pas dans `main`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c5-menu-pause.md`,
`docs/progress/board.md`, `docs/design/ui-reborn.md`,
`docs/design/ui-reborn-ecrans.md`, `docs/design/ui-reborn-libelles.md`,
`crates/reborn-app/src/ui_reborn.rs` (kit, lecture seule) et les modules UI
existants pour le style (`ui_quests.rs`, `ui_nursery.rs`).
Vérifie `git status -sb` et `./dev agent conflicts --mine`.

Captures de référence en lecture seule, hors dépôt, ne rien y copier :
`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`.
Cache local utilisable en lecture seule : `~/iav-cache`.

## Objectif

Exécute C5 d'après la fiche, avec le kit `ui_reborn.rs` (UI Reborn, pas de
pixel-diff) :

1. `Échap` met en pause en jeu ; panneau pause avec reprise, aide, options,
   langue, à propos/crédits, réglages, sons, notifications, connexion,
   réinitialiser, quitter.
2. Clés `.LANG` : `MainResume`, `MainHelp`, `MainOptions`, `MainLanguage`,
   `MainAbout`, `MainSettings`, `MainSounds`, `MainNotifications`,
   `MainConnect`, `MainReset`, `MainQuit`, `MainHelp_*`,
   `MainCredits_Title`, `Contact_Contact_Menu_Title/Address/Email`.
   Aucun texte en dur, aucun libellé de diagnostic.
3. Tables `21_021` (crédits), `21_027` (contacts), `21_026` (aide) lues depuis
   le cache local ; ne fige aucun champ numérique non décodé, note-le
   « à confirmer ».
4. Pile de retour conforme à `FUN_0049e844` / `FUN_004bcc38` (PC-13) ; sons
   `sfx_ui_open`/`close`/`back`/`select`/`confirm`/`denied` ; `m_title` au
   retour titre.
5. Focus remis à faux sur fermeture/`Échap`, ordre de focus visuel,
   survol/appui, hitbox 44 px, clavier + souris.
6. Chaque entrée est fonctionnelle ou documentée comme non disponible sans
   invention. Mets à jour `docs/validation/08-menu-aide.md` et consigne
   résultat, commandes, tests et limites dans
   `docs/progress/menu-pause.md`.

## Concurrence à respecter

- **Codex C17** refait toute l'UI dans `ui_reborn.rs`, `ui_shop.rs`,
  `ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `scene_ui.rs`,
  `textures.rs`, `menu.rs` et `main.rs`. Ne modifie aucun de ces fichiers,
  sauf le **câblage minimal additif** dans `main.rs` décrit ci-dessous.
- **FreeBuff Q4** et **FreePi R20** travaillent hors de tes fichiers.
- **Ghidra** : aucune autre session ne l'utilise ; si tu en as besoin, projet
  `/tmp/ghidra_proj` en `-readOnly`, base `0x100000`. Sinon n'y touche pas.

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/ui_pause.rs` (nouveau),
`crates/reborn-app/src/main.rs` (câblage minimal additif uniquement, en commit
dédié, sans reformater ni réordonner les blocs existants),
`crates/reborn-formats/src/**` (+ tests) si un parseur de table est strictement
nécessaire, `crates/reborn-render/src/**` si strictement nécessaire,
`docs/validation/08-menu-aide.md`, `research/54-menu-pause.md`,
`docs/progress/menu-pause.md`.

Interdits : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
`docs/progress/board.md`, `crates/reborn-core/**`, `scene_ui.rs`,
`ui_reborn.rs`, `ui_shop.rs`, `ui_nursery.rs`, `ui_quests.rs`,
`ui_minigames.rs`, `ui_tutorial.rs`, `textures.rs`, `menu.rs`, assets,
sauvegardes, secrets.

## Tests et remise

- `bash tools/agent.sh env cargo test -p reborn-app --locked`
- `bash tools/agent.sh env ./dev agent check`
- `rustfmt` sur `ui_pause.rs` (pas de reformatage global de `main.rs`).
- Commits courts par responsabilité. Termine par `./dev agent finish` et donne
  le SHA complet, les chemins touchés, les tests exécutés et les limites
  (notamment ce qui n'a pas pu être vérifié à l'écran).

Si une dépendance manque, note le blocage dans
`docs/progress/menu-pause.md`, livre ce qui est sourcé/testé et laisse la
branche propre.
