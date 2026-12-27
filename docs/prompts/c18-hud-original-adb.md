# Prompt Codex — C18 « HUD exact d'après captures adb du jeu original »

Tu es l'agent **Codex** de la tâche C18 (worktree `agent/hud-original-adb`,
branche `agent/hud-original-adb`), sous la coordination de l'orchestrateur.
Ne lance pas d'orchestration et n'intègre pas dans `main`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c18-hud-original-adb.md`,
`docs/progress/board.md`, `docs/design/ui-reborn.md`,
`docs/design/ui-reborn-ecrans.md`, `docs/design/ui-reborn-libelles.md`,
`docs/design/ui-reborn-controle-captures.md` (R20),
`docs/validation/rapport-c17.md`, `research/58-references-originales.md`,
`research/60-captures-adb-suite.md` (méthode adb/motionevent),
et les modules HUD `crates/reborn-app/src/ui_reborn.rs`, `scene_ui.rs`,
`main.rs`, `textures.rs`.
Vérifie `git status -sb` et `./dev agent conflicts --mine`.

## Captures originales par adb

Waydroid était `STOPPED` et `adb devices` vide à la préparation (27 déc. 2026).
Vérifie d'abord :
```sh
waydroid status
adb devices -l
timeout 8 adb shell wm size
timeout 8 adb shell wm density
timeout 8 adb shell echo ok
```
Si l'appareil/le jeu original n'est pas accessible, **ne fabrique aucune
capture et n'invente aucune mesure** : note le blocage exact (commandes,
sorties, codes) dans `research/62-hud-original-adb.md` et
`docs/progress/hud-original-adb.md`, puis rends la branche propre.

Si adb répond :
- le jeu original tourne dans Waydroid (APK moddé, session rootée ; le
  propriétaire autorise la navigation et les captures ; ne pas réinitialiser
  la sauvegarde sans nécessité) ;
- capture avec `adb exec-out screencap -p > fichier.png` ou
  `adb shell screencap -p /sdcard/x.png` puis `adb pull` ; si `input tap`
  échoue, utiliser `input motionevent DOWN/UP` (méthode C8/R19) ;
- range toutes les captures **hors du dépôt** dans
  `~/iav-validation/hud-original-adb/` avec un manifeste (nom, commande,
  taille, densité, écran, heure, dimensions du PNG) ;
- vise au minimum : village hiver, village jungle si accessible, HUD avec un
  panneau ouvert (boutique/nurserie) pour vérifier le z-order, et si possible
  une autre taille d'affichage ; ne copie aucune image ni texte propriétaire
  dans Git.

## Mesure et correction du HUD

1. Mesure sur les captures adb les éléments du HUD : barre supérieure, badge
   niveau/avatar, VIP, pastilles pièces et glands, boutons `+`, bouton menu,
   GOALS + badge, STUFF, colonne d'actions droite, zoom ±/plein écran, pied XP.
   Relève boîtes en pixels et en % (référence de capture), couleurs, tailles
   de police, espacements, z-order et zones cliquables. Consigne chaque valeur
   avec sa capture, sa provenance et sa confiance dans
   `research/62-hud-original-adb.md`.
2. Modifie le HUD dans `ui_reborn.rs` (`HudLayout`, `draw_hud` et composants),
   avec le câblage nécessaire dans `main.rs`, `scene_ui.rs`, `textures.rs` :
   positions, tailles, couleurs, icônes, textes localisés `.LANG`, états
   survol/appui/focus et hitboxes alignés sur l'original. Utilise les
   textures/sprites/polices du cache local quand elles existent ; aucun
   libellé en dur, aucune valeur de gameplay en dur.
3. Vérifie le rendu Reborn sur un profil isolé **hors dépôt**, en 1280×720 et
   938×522, avec captures avant/après hors dépôt ; compare aux captures adb et
   note les écarts résiduels (assets manquants, résolution, scène) dans
   `docs/validation/rapport-c18.md`. Ajoute/adapte les tests de layout
   (bornes, chevauchements, tailles) dans les fichiers autorisés.
4. Consigne résultat, commandes, tests et limites dans
   `docs/progress/hud-original-adb.md`.

## Concurrence à respecter

- FreeBuff C6 travaille dans `ui_vip.rs` + câblage additif `main.rs`.
- C5 (reprise) travaille dans `ui_pause.rs` + câblage additif `main.rs`.
- Ne modifie pas `ui_vip.rs`, `ui_pause.rs`, `ui_tutorial.rs`, `ui_shop.rs`,
  `ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `reborn-core/**`,
  `reborn-formats/**` ni les docs d'autres tâches.

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/ui_reborn.rs`,
`crates/reborn-app/src/scene_ui.rs`, `crates/reborn-app/src/main.rs`,
`crates/reborn-app/src/textures.rs` (+ tests dans ces fichiers),
`research/62-hud-original-adb.md`, `docs/validation/rapport-c18.md`,
`docs/progress/hud-original-adb.md`.

Interdits : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
`docs/progress/board.md`, `docs/design/**`, modules UI d'une autre tâche,
`crates/reborn-core/**`, `crates/reborn-formats/**`, captures, assets,
sauvegardes, secrets.

## Tests et remise

- `bash tools/agent.sh env cargo test -p reborn-app --locked`
- `bash tools/agent.sh env ./dev agent check`
- `rustfmt` limité aux blocs touchés (pas de reformatage global de `main.rs`).
- Commits courts par responsabilité. Termine par `./dev agent finish` et donne
  le SHA complet, les chemins touchés, les tests exécutés, les chemins des
  captures hors dépôt et les limites (notamment ce qui n'a pas pu être vérifié
  à l'écran).
