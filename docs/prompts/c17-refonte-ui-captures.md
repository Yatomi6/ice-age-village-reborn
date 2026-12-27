# Prompt Codex — C17 « Refonte visuelle complète de l'UI Reborn »

Tu es l'agent **Codex** de la tâche C17 (worktree `agent/refonte-ui-captures`,
branche `agent/refonte-ui-captures`). Tu travailles sous la coordination de
l'orchestrateur. N'intègre rien dans `main` toi-même.

## Mission

Refaire et corriger **toute l'interface du client Reborn** à partir des
**28 captures originales** du jeu, hors dépôt :

`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`

Ces PNG sont la référence visuelle. Ne les copie jamais dans le dépôt, ne
commite aucun asset, aucune capture, aucun diff d'image. Les captures et
mesures locales restent dans `~/iav-validation/ui-captures/` (hors dépôt).

Objectif : que chaque écran Reborn retrouve la structure, les proportions, les
couleurs, la typographie, la hiérarchie, les composants, les états et l'ordre
d'empilement des captures, tout en restant **data-driven** (libellés `.LANG`,
valeurs de jeu issues des tables) et sans régression de gameplay.

Ce n'est pas un pixel-diff bloquant : c'est une refonte Reborn fidèle aux
captures, avec les tolérances de mise en page du canvas en pourcentages. La
capture prime sur un document de design si les deux diffèrent.

## Documents à lire d'abord

Dans cet ordre, dans le worktree :

1. `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
   `docs/prompts/worker.md`, `docs/progress/board.md`.
2. `docs/progress/tasks/c17-refonte-ui-captures.md` (ta fiche).
3. `docs/design/ui-reborn.md` (R12 : palette, typographie, composants,
   géométrie mesurée), `docs/design/inventaire-captures.md` (R12 : tableau des
   28 captures #1 à #28), `docs/design/ui-reborn-ecrans.md` (R14 : écrans
   secondaires, états, interactions), `docs/design/ui-reborn-libelles.md`
   (R18 : libellés `.LANG`), `docs/design/ui-reborn-audit-langues.md` (R17).
4. `research/58-references-originales.md`, `research/59-captures-animations.md`,
   `research/30-interface-1to1.md` (contexte captures/animation).
5. Le code UI actuel :
   - `crates/reborn-app/src/ui_reborn.rs` : kit (`Bounds`, `HudLayout`,
     `ButtonState`, `panel`, `button`, `tab`, `grid`, `focus`, `draw_hud`,
     `localized`, `with_alpha`, icônes HUD) ;
   - `crates/reborn-app/src/ui_shop.rs` : boutique STUFF, inventaire,
     collections ;
   - `crates/reborn-app/src/ui_nursery.rs` : nurserie et nids ;
   - `crates/reborn-app/src/ui_quests.rs` : GOALS, dialogues guidés, popups de
     quête ;
   - `crates/reborn-app/src/ui_minigames.rs` : menu, partie, pause, résultat ;
   - `crates/reborn-app/src/scene_ui.rs` : pages secondaires (VIP, options,
     aide, statut, événements) et `draw_page` ;
   - `crates/reborn-app/src/textures.rs`, `menu.rs` : atlas UI et menus ;
   - `crates/reborn-app/src/main.rs` : câblage des panneaux, HUD, écran titre,
     chargement, popups de complétion/succès/déblocages, entrées clavier/souris ;
   - `crates/reborn-app/src/ui_tutorial.rs` : **réservé à C15 (Copilot)**, ne
     pas y toucher.
6. `docs/joueur.md` pour les touches et le lancement.

Vérifie `git status -sb` et `./dev agent conflicts --mine` avant de commencer.

## Concurrence pendant cette session

- **Copilot (C15)** ajoute `ui_tutorial.rs` et un câblage minimal dans
  `main.rs` (module, état, appel dessin/entrée). Ne touche pas à ce fichier et
  ne supprime/renomme pas les symboles `ui_tutorial`. Limite tes propres
  modifications de `main.rs` à des commits ciblés, sans reformatage massif.
- **FreeBuff (Q4)** travaille dans `crates/reborn-core/**` et
  `crates/reborn-formats/**` : n'y touche pas.
- **FreePi (R20)** écrit `tools/ui_capture_matrix.py` et
  `docs/design/ui-reborn-controle-captures.md` : tu peux les lire s'ils
  apparaissent, ne les modifie pas.

## Méthode imposée

### 1. Audit mesuré avant correction

Pour chacune des 28 captures :

- ouvre/regarde l'image (outil image ou inspection Python/`magick`) et note
  l'écran Reborn correspondant, le raccourci qui l'ouvre, les variantes
  d'état ;
- mesure les couleurs (aplats, bordures, textes), boîtes englobantes des
  panneaux/onglets/fiches/boutons/X rouge, proportions et marges ;
- compare à l'implémentation actuelle (code + capture locale de l'écran) ;
- classe les écarts : **P0** (élément clé absent/caché, chevauchement,
  illisible, mauvaise famille de panneau, hitbox décalée, libellé brut),
  **P1** (couleur/proportion/typo/taille/icône/état visibles),
  **P2** (finition, micro-espacement, transition non observable).

Consigne l'audit dans `docs/validation/rapport-c17.md` (tableau
capture # ↔ écran ↔ raccourci ↔ écarts ↔ preuve). Les captures locales de
référence de l'état actuel vont dans `~/iav-validation/ui-captures/avant/`,
les après dans `.../apres/`.

### 2. Correction par le kit et les modules

- Centralise les tokens manquants (couleurs, tailles, rayons, épaisseurs,
  styles de titres, bouton X rouge, bouton vert/orange, onglets, cartes
  blanches) dans `ui_reborn.rs` plutôt que de dupliquer des constantes.
- Reproduis les **quatre familles de panneaux** mesurées (orange boutique/
  inventaire, bleu nurserie/dialogue/mini-jeu, vert quête/confirmation,
  violet VIP), les onglets verticaux bleus, les fiches blanches, les boutons
  verts/orange, le X rouge en haut à droite, les bandeaux d'objectif, les
  compteurs de devises et les pieds de panneau.
- Utilise les textures/atlas UI d'origine du cache local quand elles sont
  disponibles et stables (voir `docs/design/ui-reborn.md` §7 et
  `textures.rs`), avec repli propre si le cache n'a pas la texture ; ne
  commite aucune texture.
- Respecte le **z-order** observé (scène → illustration/personnage en débord →
  panneau → fiches/onglets → boutons → X rouge → HUD persistant → modales).
- Garde la cohérence **clavier + souris** : toute géométrie déplacée doit
  mettre à jour les layouts et donc les hitboxes (tests de layout 938×522 et
  1280×720), le survol, l'appui, le focus clavier, la molette, `Échap`,
  `Entrée`/`Espace`, le curseur main et une cible confortable (≥ 44 px).
- Ne code aucun texte en dur nouveau : passe par les clés `.LANG` existantes
  (`ui_reborn::localized`, `format_lang`) avec repli documenté. Ne code aucune
  valeur de gameplay (prix, durées, seuils, récompenses) : elles viennent des
  tables/sauvegardes.
- Corrige aussi les états visibles dans les captures : onglet actif/inactif,
  fiche verrouillée/cadenas, quantités « xN », coche verte, compte à rebours
  (`until ready`, `before leaving`), boutons `FREE`, `Instant Finish`,
  `Get a Baby`, `Unlock`, `Place`, `Move`/`Put Away`, `Practice`/`Play`,
  `Let's Go`/`Go There!`/`Skip`, `Not Now`/`Yes`, etc.
- Les écrans non capturés (options détaillées, succès, événements, carte si
  absente) suivent R14 sans invention de valeur ; si un écran manque
  complètement, note-le comme limite (ne crée pas une nouvelle fonctionnalité
  hors périmètre).

### 3. Vérification visuelle réelle

- Compile et lance le client dans ton worktree avec un **profil isolé**
  (`bash tools/agent.sh env ...`, cache `~/iav-cache` en lecture seule). Ne
  tue pas une instance `reborn-app` déjà lancée par le propriétaire.
- Capture chaque écran Reborn atteignable en **1280×720** et **938×522**
  (outil `grim` si Hyprland est disponible, sinon outil local existant ou
  capture/Xvfb ; garde tout hors dépôt).
- Compare visuellement aux captures originales correspondantes et itère jusqu'à
  ce que les écarts P0/P1 soient fermés ou explicitement documentés.
- Si l'environnement ne permet pas de capturer un écran, dis-le clairement
  dans le rapport (pas de « vérifié » sans capture observée).

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/main.rs`, `scene_ui.rs`, `textures.rs`,
`menu.rs`, `ui_reborn.rs`, `ui_shop.rs`, `ui_nursery.rs`, `ui_quests.rs`,
`ui_minigames.rs`, `crates/reborn-render/src/**` (strictement nécessaire),
`docs/validation/rapport-c17.md`, `research/61-refonte-ui-captures.md`,
`docs/progress/refonte-ui-captures.md`, et les tests dans ces modules.

Interdits : `crates/reborn-app/src/ui_tutorial.rs`, `crates/reborn-core/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `AGENTS.md`,
`PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`,
`tools/check.sh`, `crates/*/AGENTS.md`, `docs/progress/board.md`, captures,
assets, sauvegardes, secrets, tout fichier créé par Q4/R20.

## Tests et commandes

- Tests ciblés d'abord :
  `bash tools/agent.sh env cargo test -p reborn-app --locked`
- Suite de remise :
  `bash tools/agent.sh env ./dev agent check`
- `rustfmt` sur les modules retouchés (pas de reformatage global de
  `main.rs` pour ne pas masquer le diff existant).
- Ajoute/mets à jour des tests de layout/tokens/hitboxes pour chaque écran
  modifié, sans dépendre du cache utilisateur réel.

## Livrables

1. Le code et les tests de la refonte.
2. `docs/validation/rapport-c17.md` : tableau des 28 captures, états
   avant/après, écarts fermés/restants, limites, chemins des captures locales
   hors dépôt, provenance/confiance des mesures.
3. `docs/progress/refonte-ui-captures.md` : résumé, commandes exécutées,
   tests réellement passés, limites, prochaine vérification.
4. Commits courts par responsabilité (kit/tokens, HUD, boutique, nurserie,
   quêtes, mini-jeux, pages, câblage, tests, docs).
5. Termine par `./dev agent finish` et rends : le **SHA complet**, les chemins
   touchés, les tests exécutés et ce qui n'a pas pu être vérifié à l'écran.

N'invente ni valeurs de gameplay ni captures. Si un blocage empêche un écran,
documente-le au lieu de déclarer l'écran terminé.
