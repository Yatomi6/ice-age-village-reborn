# Relais `suite-niveau2` — sortie du tutoriel, niveau 2, second dialogue

Branche `agent/suite-niveau2`, base main `2c9bbd4`. Preuves détaillées dans
[research/99-suite-niveau2.md](../../research/99-suite-niveau2.md).

## Résultat

- **Déclencheur de la suite** : la fin de file `006f6aac` ne lance pas le
  niveau 2. Si `UI+0xa30 == 0`, elle écrit `UI+0xa30 = 1`, appelle `004cc21c`
  (qui arme `UI+0x11ff6` si le niveau `< 2` et ferme P3) puis `004b5114`
  (sauvegarde conditionnelle), et remet l'index à `-1`.
- **Passage au niveau 2** : dans la boucle `004a9328`, ELF `0x3aca24`
  (Ghidra `004aca24`) appelle `00510318(UI, 1, 1)` quand le sommet de pile
  de panneaux vaut P0, que `UI+0x11ff6 != 0` et que le bit 1 de `UI+0xcd1`
  est non nul. `00510318` ajoute 1 XP à `UI+0x4d0→+0x328→+0x284` ; le seuil
  `21_011` niveau 1→2 vaut 1 ; `006ed124` déclenche alors `00526f88`.
  `00526f88` incrémente `player+0x280` (niveau 2), remet l'XP à 0, calcule
  titre/icône (`UI+0x9ec/+0x9f0`) et récompense, crédite le portefeuille,
  ouvre le panneau `0xb` (`00497640`), joue `sfx_ui_level_up`, traite la
  quête de type 3, et si `UI+0x11ff6` était armé écrit `UI+0xa23 = 0`,
  `UI+0x11ff6 = 0`, `UI+0x11ff7 = 1`.
- **Fermeture du panneau `0xb` et second dialogue** : `004bcc38(UI, 0xb, 0)`
  pose `UI+0xabe = 0x100` ; les handlers de fermeture UI (`004d1708`,
  `004ca7b4`, `00531cf0`, `0049cf14`, `006da8cc`) effacent `UI+0xabe` et
  appellent `004d1858`, qui appelle `004e7784(UI, str, niveau)`. Le cas 2
  (`004e77c0`) récupère les acteurs 0/1, repositionne le premier en (8, 7)
  par `0073cdfc(0065bfd0(8, 7), 0065c000(8, 7), acteur0)`, règle les
  directions 3 (acteur 0) et 2 (acteur 1) via `0071ed54`, attend 1000 ms
  (`006f3c24`), saute le dialogue si `UI+0xb34 != 0`, sinon enfile les sept
  répliques `Dialog_NewStoryDialog_2_1..4,6..8` (type 4, fond 303, côtés
  1/0 alternés), puis appelle `0050b734(UI, 2, 0)` si `UI+0x17f2 == 0`.
- **Fin réelle** : la sortie de la file locale n'est pas la fin du tutoriel ;
  elle arme l'XP de sortie. La bascule réelle est la montée au niveau 2 :
  `UI+0x11ff6` → `UI+0x11ff7`, `UI+0xa23 = 0`, panneau `0xb` puis second
  dialogue. La sémantique visuelle de `UI+0x11ff7` et `UI+0xa23` reste à
  établir.

Code ajouté dans `crates/reborn-core/src/tutorial.rs` :

- `TUTORIAL_EXIT_XP`, `LEVEL_UP_PANEL`, `SECOND_STORY_WAIT_MS`,
  `SECOND_STORY_POSITION_ACTOR0`, `SECOND_STORY_DIRECTIONS`,
  `SECOND_STORY_DIALOGUE_TYPE`, `SECOND_STORY_BACKGROUND`,
  `SECOND_STORY_LINES` ;
- `SecondDialogue` / `SecondStory` (`open`, `update`, `state`, `lines`,
  `activate_line`, `done`, `calls_level_step_tail`) ;
- `TutorialExit` (`at_queue_exhausted`, `award_exit_xp`, `close_panel`,
  `after_level_panel_close`, `second_story`, `second_story_mut`).

Le temps est injecté par `now: u64` dans `SecondStory::open`/`update`
(équivalent du `now_fn` de la coquille) ; aucun accès horloge interne.

## Commandes exactes

```bash
cargo test -p reborn-core tutorial -- --nocapture
# 7 passed; 0 failed (dont 4 nouveaux tests du lot)
./dev check
```

La commande de reproduction `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1
./dev run /var/tmp/reborn-p55.qVWSpREh` n'a pas été rejouée à l'écran : le
cache existe, mais le parcours interactif jusqu'à `Exhausted` n'a pas été
refait dans ce lot. Les tests unitaires couvrent la chaîne sourcée.

## Parcouru à l'écran

Rien dans ce lot. Aucune capture, aucun clic, aucune comparaison visuelle ;
la coquille `reborn-app` n'est pas modifiée (fichiers interdits au lot).

## Non vérifié et limites

- Valeur de `UI+0xcd1` bit 1 sur profil neuf (condition nécessaire à
  l'appel `004aca24`).
- Résultat des gardes de `004b5114` sur profil standard (`Breeding1`,
  `UI+0xaba`) : sauvegarde non prouvée.
- `UI+0xb34` (posé par `005269b8` avec ajout d'XP massif), `UI+0x17f2`,
  `player+0x2e4/+0x2e8`, `UI+0x11ff7`.
- **U030 non validé** : apparition des deux occupants, orientation, effets
  de pose et raccords du sol ne sont ni affichés ni contrôlés par ce lot.
- Aucun câblage dans le client : la machine à états n'est pas encore
  consommée par `loading/hud.rs`, `loading/village.rs` ou `loading/intro.rs`.

## Entrées `UNKNOWNS` proposées

- **U031** — Drapeaux de la sortie du tutoriel : signification exacte de
  `UI+0xb34`, `UI+0x17f2`, `UI+0x11ff7`, `player+0x2e4/+0x2e8`, valeur de
  `UI+0xcd1` bit 1 et issue des gardes de sauvegarde de `004b5114` sur le
  profil standard. Source : `research/99-suite-niveau2.md` §6–7. Ouvert.
- Mise à jour de **U030** : retirer « Relier la montée de niveau à
  004e7784 » (chaîne statique désormais établie dans `research/99`), mais
  conserver ouverts les contrôles visuels (occupants, orientation, effets
  de pose, raccords du sol) et la suite vers la nurserie.

## Changements souhaités ailleurs (intégrateur)

1. `crates/reborn-app/src/loading/hud.rs` (ou propriétaire de la boucle de
   jeu) : après `Stage::Exhausted`, créer `TutorialExit::at_queue_exhausted`
   et, à chaque image, tenter `award_exit_xp(Some(0), cd1_bit1, game)` avec
   le panneau P0 au sommet et l'état courant de `UI+0xcd1`. Sur retour vrai,
   afficher le panneau `0xb` (niveau 2) ; sur fermeture de `0xb`, appeler
   `close_panel(0xb)` puis `after_level_panel_close(now, ui_b34, ui_17f2)`.
2. `crates/reborn-app/src/loading/village.rs` : lors de l'entrée dans
   `SecondStory`, appliquer au premier acteur la position de grille (8, 7)
   (via la projection `0065bfd0`/`0065c000` et `0073cdfc`) et les directions
   `SECOND_STORY_DIRECTIONS[0] = 3` / `[1] = 2` via `0071ed54`, puis les
   rappels `0071b24c` et `0071ed8c(.., 1)`.
3. `crates/reborn-app/src/loading/intro.rs` : réutiliser
   `tutorial::SECOND_STORY_LINES` à la place de `SECOND_LINES` (mêmes 7
   clés/côtés) et autoriser l'ouverture hors `REBORN_HUD_PREVIEW=story2`
   quand `TutorialExit` passe à `SecondStory`. Appeler
   `SecondStory::update(now)` pour l'attente de 1000 ms, avancer sur
   `activate_line()` à chaque relâchement, puis exécuter
   `calls_level_step_tail()` (appel `0050b734`) seulement à `done()`.
4. `crates/reborn-core/src/simulation.rs` : `Simulation` n'expose que
   `game(&self)` en lecture ; si l'intégrateur veut piloter la montée de
   niveau dans `Session` (`game.rs`), un accès mutable ou une méthode
   dédiée doit être ajouté hors de ce lot.
5. `UNKNOWNS.md` : ajouter U031 et ajuster U030 comme ci-dessus.

## Proposition de mise à jour de `docs/progress/board.md`

Remplacer, dans la ligne de la tranche 1, la fin :

> Restent le verso, les autres cartes, les soldes, la position proposée, le
> complément de P6, le rivage au zoom, l’apparition dès le clic, les
> [marcheurs](../../research/92-marcheurs.md), le niveau 2, déclencheur du
> dialogue et suite.

par :

> Restent le verso, les autres cartes, les soldes, la position proposée, le
> complément de P6, le rivage au zoom, l’apparition dès le clic, les
> [marcheurs](../../research/92-marcheurs.md). Chaîne statique sortie de
> file → XP de sortie `004aca24` → niveau 2 `00526f88` → panneau `0xb` →
> `004d1858` → second dialogue `004e7784` cas 2 établie dans
> [recherche 99](../../research/99-suite-niveau2.md), avec machine à états
> et tests dans `tutorial.rs` ; pas encore câblée au client ni comparée à
> l'écran, U030 non validé.

Ajouter aussi U031 dans la colonne « Blocages / inconnues » de la ligne 1
(ou garder U014–U030 et mentionner U031 dans le texte).

## État `./dev check`

`./dev check` échoue **avant** notre code, sur le contrôle `links.py` :

```
docs/prompts/relais-suite-niveau2.md: missing local link '84-suite-dialogue.md'
```

Ce lien cassé est déjà présent dans la base `2c9bbd4` (ligne 39 du prompt),
qui n'est pas dans les fichiers autorisés du lot et n'a pas été modifié.
Correctif proposé à l'intégrateur : remplacer `[84](84-suite-dialogue.md)`
par `[84](../../research/84-suite-dialogue.md)` dans
`docs/prompts/relais-suite-niveau2.md`.

Tous les autres contrôles de `tools/check.sh` passent séparément :

- `python3 tools/infra/guard.py` : OK ;
- `python3 tools/infra/links.py` : seul le lien ci-dessus échoue (aucun lien
  de nos deux fichiers) ;
- `cargo build --workspace --locked` : OK ;
- `cargo test --workspace --locked` : OK (tous les tests, dont les 4
  nouveaux tests `tutorial`) ;
- `cargo clippy --workspace --all-targets --locked` : OK (avertissements
  existants uniquement) ;
- `python3 -m unittest discover -s tools -p 'test_infra*.py'` : 73 tests OK.
