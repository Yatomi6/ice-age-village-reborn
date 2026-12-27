# Prompt FreeBuff — C6 « VIP, IAP, bonus quotidien et événements » (UI Reborn)

Tu es l'agent **FreeBuff** de la tâche C6 (worktree `agent/vip-evenements`,
branche `agent/vip-evenements`), sous la coordination de l'orchestrateur.
Ne lance pas d'orchestration et n'intègre pas dans `main`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c6-vip-evenements.md`,
`docs/progress/board.md`, `docs/design/ui-reborn.md`,
`docs/design/ui-reborn-ecrans.md`, `docs/design/ui-reborn-libelles.md`,
`crates/reborn-app/src/ui_reborn.rs` (kit, lecture seule), les modules UI
existants pour le style (`ui_quests.rs`, `ui_nursery.rs`),
`research/30-interface-1to1.md`, `research/54-vip-evenements.md`.
Vérifie `git status -sb` et `./dev agent conflicts --mine`.

Captures de référence en lecture seule, hors dépôt, ne rien y copier :
`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`.
Cache local utilisable en lecture seule : `~/iav-cache`.

## Objectif

Exécute C6 d'après la fiche, avec le kit `ui_reborn.rs` (UI Reborn, pas de
pixel-diff) :

1. Remplacer l'affichage brut `V` / `E` / `Info` (PC-07) : mapper `VIP_*`
   (52), `MessageIAP_*` (46), `MessageDaily*` (29), `MainComm*`,
   `MainLiveOps*` vers les clés `.LANG` ou des libellés localisés documentés
   (provenance/confiance). Description localisée dans `Info` (nom/description
   `21_001`/`21_002`, pas `ani_*` sprite/anim).
2. Écran VIP : niveau joueur déduit, paliers et progression (tables `21_022`,
   `21_023`, `21_024`, `21_025`, `21_019`).
3. États IAP distincts (achat, annulé, terminé, échec connexion), sans
   paiement réel inventé.
4. Bonus quotidien réclamé/non réclamé persisté (`IceAgeDailyBonus`).
5. Événements localisés (`21_014`/`21_016`/`21_017`), titre et description.
6. Survol/appui/focus, hitbox 44 px, molette si liste. Ne fige aucun champ
   numérique non décodé : note-le « à confirmer ».
7. Mets à jour `docs/validation/09-vip-iap-evenements.md`, `research/54-vip-evenements.md`
   si tu ajoutes des faits sourcés, et consigne résultat, commandes, tests et
   limites dans `docs/progress/vip-evenements.md`.

## Concurrence à respecter

- **Codex C17** refait toute l'UI dans `ui_reborn.rs`, `ui_shop.rs`,
  `ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `scene_ui.rs`,
  `textures.rs`, `menu.rs` et `main.rs`. Ne modifie aucun de ces fichiers,
  sauf le **câblage minimal additif** dans `main.rs` décrit ci-dessous.
- **Copilot C5** travaille dans `ui_pause.rs` et fait aussi un câblage
  minimal additif dans `main.rs`. Reste dans `ui_vip.rs` ; ne touche pas
  `ui_pause.rs` ni `ui_tutorial.rs`.
- **FreePi R20** travaille hors code Rust : ne le modifie pas.
- **Ghidra** : ne l'utilise pas (aucune session Ghidra requise pour C6) ;
  travaille depuis la recherche et le cache local en lecture seule.

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/ui_vip.rs` (nouveau),
`crates/reborn-app/src/main.rs` (câblage minimal additif uniquement, en commit
dédié, sans reformater ni réordonner les blocs existants),
`crates/reborn-core/src/**`, `crates/reborn-formats/src/**` (+ tests),
`crates/reborn-render/src/**` si strictement nécessaire,
`docs/validation/09-vip-iap-evenements.md`, `research/30-interface-1to1.md`,
`research/54-vip-evenements.md`, `docs/progress/vip-evenements.md`.

Interdits : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
`docs/progress/board.md`, `scene_ui.rs`, `ui_reborn.rs`, `ui_shop.rs`,
`ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `ui_pause.rs`,
`ui_tutorial.rs`, `textures.rs`, `menu.rs`, assets, sauvegardes, secrets.

## Tests et remise

- `bash tools/agent.sh env cargo test -p reborn-core --locked`
- `bash tools/agent.sh env cargo test -p reborn-formats --locked`
- `bash tools/agent.sh env cargo test -p reborn-app --locked`
- `bash tools/agent.sh env ./dev agent check`
- `rustfmt` sur `ui_vip.rs` (pas de reformatage global de `main.rs`).
- Commits courts par responsabilité. Termine par `./dev agent finish` et donne
  le SHA complet, les chemins touchés, les tests exécutés et les limites
  (notamment ce qui n'a pas pu être vérifié à l'écran).

Si une dépendance manque, note le blocage dans
`docs/progress/vip-evenements.md`, livre ce qui est sourcé/testé et laisse la
branche propre.
