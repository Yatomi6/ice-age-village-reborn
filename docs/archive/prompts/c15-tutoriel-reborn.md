# Prompt Copilot — C15 « Tutoriel de première partie (UI Reborn) »

Tu es l'agent **Copilot** de la tâche C15 (worktree `agent/tutoriel-reborn`,
branche `agent/tutoriel-reborn`), sous la coordination de l'orchestrateur.
Ne lance pas d'orchestration et n'intègre pas dans `main`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c15-tutoriel-reborn.md`,
`docs/progress/board.md`, `docs/design/ui-reborn.md`,
`docs/design/ui-reborn-ecrans.md`, `docs/design/ui-reborn-libelles.md`,
`research/21-savestates-and-breeding.md`, `research/30-interface-1to1.md`,
`research/28-mini-jeux-dino.md`, `research/58-references-originales.md`,
`research/59-captures-animations.md`, et les modules UI existants pour le style
(`ui_reborn.rs`, `ui_quests.rs`, `ui_minigames.rs`).

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

## Accès Ghidra (exclusif)

Aucune autre session Ghidra ne tourne (Codex C17, FreeBuff Q4 et FreePi R20
n'utilisent pas Ghidra). Projet `/tmp/ghidra_proj` en lecture seule
(`-readOnly`), base d'image `0x100000`. Si le projet est absent ou illisible,
arrête la partie Ghidra, documente le blocage et n'invente rien.

Captures de référence en lecture seule, hors dépôt, ne rien y copier :
`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`. Le tutoriel
n'y figure pas : dire « à confirmer » quand la capture manque. Cache local
utilisable en lecture seule : `~/iav-cache` (dont `lang/`).

## Objectif

Exécute C15 d'après la fiche :

1. Décoder en lecture seule le déclenchement et l'ordre des étapes
   (`TutorialsTutorial_*`, 54+ clés `.LANG`, `IceAgeFirstAction`), les
   conditions de fin et ce qui est persisté. Documente dans
   `research/55-tutoriel.md` : provenance (fichier/adresse/fonction Ghidra,
   clé `.LANG`, capture ou absence de capture) et niveau de confiance pour
   chaque valeur. N'invente aucune étape, aucun texte, aucune règle.
2. Si le format `IceAgeFirstAction` est établi avec preuve, ajoute son
   parseur/encodeur dans `reborn-formats` avec tests synthétiques ; sinon
   documente le blocage dans `research/55-tutoriel.md`.
3. Implémente le tutoriel dans un **nouveau module autonome**
   `crates/reborn-app/src/ui_tutorial.rs` (état, étapes, masque/highlight de
   la cible, texte `.LANG`, bouton suivant/fermer, clavier + souris, sortie
   propre, ne rejoue pas une fois terminé). Suis les tokens du kit
   `ui_reborn.rs` sans modifier ce fichier.
4. Tutoriels de mini-jeux (Kung Fu Scrat `Minigame_KungFuScrat_Tuto_*`,
   Sid's Egg Rescue `TutorialsUP13_SidDiving_Popup1..6`) : au moins le premier
   écran de règles si les clés et la mise en page sont sourcées, dans
   `ui_tutorial.rs` (sans modifier `ui_minigames.rs`).
5. Câble le tutoriel dans le client (nouvelle partie / démarrage village,
   dessin overlay, entrée, persistance si établie) par un **câblage minimal**
   dans `crates/reborn-app/src/main.rs` : ajout du module, de l'état, des
   appels nécessaires. Fais-le dans un commit dédié, sans reformater ni
   réordonner `main.rs`, et sans supprimer les blocs existants.
6. Ajoute des tests déterministes (sans cache réel quand possible) dans
   `ui_tutorial.rs` et `reborn-formats` : transitions d'étapes, bornes,
   clavier/souris, pas de rejeu après fin, aller-retour `IceAgeFirstAction`
   si établi. Consigne résultat, commandes, tests et limites dans
   `docs/progress/tutoriel-reborn.md`.

## Concurrence à respecter

- **Codex C17** refait toute l'UI dans `ui_reborn.rs`, `ui_shop.rs`,
  `ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `scene_ui.rs`,
  `textures.rs`, `menu.rs` et `main.rs`. Ne modifie aucun de ces fichiers sauf
  le câblage minimal dans `main.rs` décrit ci-dessus.
- **FreeBuff Q4** travaille dans `crates/reborn-core/**` : ne touche pas cette
  crate. Garde la logique du tutoriel dans `ui_tutorial.rs` et
  `reborn-formats`.
- **FreePi R20** écrit outillage/doc hors code Rust : ne le modifie pas.

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/ui_tutorial.rs` (nouveau),
`crates/reborn-app/src/main.rs` (câblage minimal uniquement),
`crates/reborn-formats/src/**` (+ tests), `research/55-tutoriel.md`,
`docs/progress/tutoriel-reborn.md`.

Interdits : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
`docs/progress/board.md`, `crates/reborn-core/**`, `scene_ui.rs`, `ui_reborn.rs`,
`ui_shop.rs`, `ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `textures.rs`,
`menu.rs`, `ui_tutorial.rs` d'une autre branche, assets, sauvegardes, secrets.

## Tests et remise

- `bash tools/agent.sh env cargo test -p reborn-formats --locked`
- `bash tools/agent.sh env cargo test -p reborn-app --locked`
- `bash tools/agent.sh env ./dev agent check`
- `rustfmt` sur `ui_tutorial.rs` (pas de reformatage global de `main.rs`).
- Commits courts par responsabilité. Termine par `./dev agent finish` et rends
  le SHA complet, les chemins touchés, les tests exécutés et les limites
  (notamment ce qui n'a pas pu être vérifié à l'écran).

Si une dépendance manque (Ghidra indisponible, étape non sourcée), note le
blocage dans `research/55-tutoriel.md` et `docs/progress/tutoriel-reborn.md`,
livre ce qui est sourcé/testé et laisse la branche propre.
