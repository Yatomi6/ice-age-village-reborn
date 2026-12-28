# C34 — Préparation des collections (P=30 Collections)

Note de transmission de la tâche C34. Base commune
`f30df8cd789a6c2cac31f99da3fdc7a97e766981`, branche
`agent/c34-collections`, worktree
`/home/yatomi/code/perso/ice-age-village-reborn-agents/c34-collections`.
Rapport sourcé complet : [research/74-p30-preparation.md](../../../research/74-p30-preparation.md).

## Résultat

Livré : `research/74-p30-preparation.md` (9 sections) et cette note.
Aucun changement du client, aucune session Ghidra, aucun contenu
propriétaire dans Git.

Points clés :

1. **P=30 (C33)** = panneau « Collections » du HUD mais contenu
   **nurserie / éclosion** : entrée `561f40`, 50 fiches du bloc `P=30`
   de l'asset `19`, 3 colonnes, clés `MessageBreedingMenu_*` /
   `MarketHatch_*` / `MessageOpenNest`, cue `Nursery`, boutons 3 (fermer),
   18/22 (→ P=29 modes 0/1), 5…10 sans délégué. Aucun clip, fondu
   `UI+0x8f4=2`, durée inconnue.
2. **Réconciliation critique** : C31 a montré que **P=13** porte
   `MessageInventory_Title` / `MessageCollection_Title` / `MessagePlace`
   (galerie des captures #15/#16), et **P=19** est ouverte par le bouton
   HUD *Breeding*. Or le client actuel mappe le bouton HUD *Collection*
   vers la galerie `21_012` (`ui_shop::draw_collections`) et *Breeding*
   vers `ui_nursery`. Le mapping capture ↔ panneau P=13/P=19/P=30 est
   marqué **M** et à trancher à l'écran ; ne pas déplacer P=30 dans C43
   sans preuve (recommandation §7 du rapport).
3. **Existant inventorié** (lecture seule) : `ui_nursery.rs` (5 tests),
   `ui_shop.rs` `draw_collections` (6 tests), `ui_completion.rs` (2),
   `ui_achievements.rs` (1), `ui_unlocks.rs`, `ui_reborn.rs`,
   `scene_ui.rs` (`HUD_ACTIONS`, `SHORTCUTS`, `Selection`), `main.rs`
   (chargement `21_012`/`21_005`/`21_014`, sauvegardes XOR32, état,
   entrées, dessin, clics, popup de complétion, tests) ; `reborn-core`
   `CollectionLog`/`AchievementLog`, `reborn-formats` `collections`/
   `breeding`. Conforme : règles cœur, clés `.LANG`, sauvegardes.
   Provisoire : géométrie en %, dessins vectoriels, 4 états de libellé au
   lieu de 6, `Info1` en placeholder `-`, popup fixe. Manquant : lecteur
   de fiches de panneau, sprites `36_003`/`24_004`/`28_0xx` non utilisés
   par P=30, P=29, polices, état `643ad8()`, clés dynamiques 23/24,
   badges.
4. **Cache local (lecture seule)** : `21_012` = 32 collections (104
   emplacements remplis, 24 vides, 82 éléments distincts tous dans
   `21_001`, 8 bonus, 3 collections déco) ; `21_005` = 37 succès
   (`kind` 24/12/1) ; `21_014` = 7 thèmes ; `21_001` = 768 éléments ;
   `19_030.bin` déjà extrait hors dépôt dans `~/iav-extracted` (2384 o,
   premier enregistrement T1 id 29 à 481,360). 8 sprites présents dans
   `meta/` et `textures/` avec frames bornées (`24_004` : 674 frames,
   f495 vide 0×0 ; `28_000` f12 54×54, f53 214×55 ; `28_001` f9/f33 ;
   `28_002` f12 563×479 ; `30_003` f0 ; `34_000` f58 ; `36_000` f27 ;
   `36_003` f0…4). `.LANG` EN/FR (13 784 clés) : toutes les clés P=30 du
   dossier présentes ; `MessageCollection_Desc` / `_Reward` /
   `_Complete_Title` **absentes** (noms obsolètes dans
   `docs/validation/06-collections.md` ; les vraies clés sont
   `MessageCollectionComplete_*`). Aucun texte recopié.
5. **Interfaces Rust à prévoir** (§4 du rapport) : `reborn-formats::panel`
   (`PanelFiche`, `parse_panel_records`, conversion repère 640,
   `button_rect`), view-model d'état de couvée dans `reborn-core`
   (manquant : `643ad8()` non modélisé), méthodes cœur proposées
   `CollectionLog::reward_status` / `progress` pour C43, point de
   branchement `ui_p30::draw` / `P30State` / `Selection::P30*` /
   `Panel::…` avec signatures, erreurs et tests de bout en bout.
6. **Tableau des cas de recette** (§5 du rapport) : 20 cas P=30 (C33) +
   14 cas galerie `21_012`/progression (périmètre C43) + 6 transverses,
   chacun avec chemin, état, action, attendu, observé, source, confiance,
   verdict **individuel** et test reproductible. Verdicts dominants :
   **différent** (mapping HUD, libellés 6 états, `Info1`, sprites,
   fermeture, sons, état « récompense créditée »), **inconnu** (états
   `643ad8`, badges, en-têtes 23/24, boutons 5…10, P=29), **bloqué**
   (polices, durée de fondu, cible si cache absent), **vérifié (code)**
   pour les règles cœur `21_012`/sauvegardes/générique `MessageQuestionMark`.
   Aucune concordance 1:1 n'est déclarée : pas de capture P=30 appariée.

## Décisions

- Ne pas implémenter P=30 ici (interdit par la fiche) ; livrer seulement
  les faits, l'inventaire et les interfaces proposées.
- Ne pas toucher `main.rs`, `ui_nursery.rs`, `ui_shop.rs`,
  `ui_completion.rs` ni `scene_ui.rs` : C43 est limité à
  `ui_completion.rs` ; le lot P=30 est recommandé séparé, après C37.
- Garder le mapping `Panel::Collections` actuel = galerie `21_012` tant
  que la réconciliation P=13/P=19/P=30 ↔ captures n'est pas tranchée à
  l'écran ; le signaler dans C43.
- Données : charger les fiches `19_030.bin` et les tables depuis le cache
  local à l'exécution ; jamais dans Git.

## Tableau des cas (résumé ; détail et preuves dans research/74 §5)

| Famille | Cas | Verdict |
|---|---|---|
| P=30 | ouverture HUD Collection, clavier, nominal 3 cases, états 0/1…6, œuf, malade, bébé, Info1/Info2, messages 28/29, titre, 23/24, badges 19/20, boutons 18/22, fermeture X/Échap, boutons 5…10, fondu, sons | différent / inconnu / bloqué selon cas |
| Galerie `21_012` (C43) | famille inconnue (B1), groupe vide (B2), partiel (B3), complet (B4), onglets (B5), compteurs (B6), récompense (B7), sauvegarde absente/illisible (B8/B9), cache absent (B10), popup OK/Partage/Échap (B11–B13), montants (B14) | vérifié (code) sauf B6 inconnu, B7 différent (affichage), B10 bloqué |
| Transverse | souris/tactile, retour, horloge, résolutions 1280×720 / 938×522 / large, multilingue | inconnu / différent / non vérifié (visuel) |

## Commandes réellement lancées

- `git status --short`, `git rev-parse HEAD`, `git branch --show-current`,
  `./dev agent conflicts --mine` (0 chemin partagé), `./dev agent status`.
- Lectures seules : `AGENTS.md`, `crates/reborn-app/AGENTS.md`,
  `docs/developpement.md`, `docs/progress/board.md`,
  `docs/progress/tasks/c34-preparation-p30.md`, `docs/progress/tasks/ui/C34.md`,
  `docs/progress/tasks/ui/C43.md`, `docs/progress/tasks/ui/README.md`,
  `research/{64,65,68,71,72,73,31,22,14}.md`, `docs/validation/README.md`,
  `docs/validation/06-collections.md`, `docs/design/inventaire-captures.md`,
  `docs/design/ui-reborn-ecrans.md`, `docs/progress/{dossier-p30,dossier-p13,preparation-p13}.md`,
  `crates/reborn-app/src/*.rs` (ciblé), `crates/reborn-core/src/{collections,breeding,game,simulation}.rs`,
  `crates/reborn-formats/src/{collections,breeding,bsprite,aurora}.rs`,
  `tools/infra/{guard,links}.py`, `.gitignore`, `tools/lang_extract.py`,
  `tools/bsprite_extract.py`, `tools/ui_capture_matrix.py --list-captures`.
- Scripts Python éphémères (console seulement, hors dépôt) : noms + sections
  `.LANG` EN/FR (`tools/lang_extract.parse_lang`), comptage/structure
  `21_012`/`21_005`/`21_001`, en-têtes BSPRITE des 8 sprites (frames et
  bornes), test de présence des clés P=30 et collections.
- `python3 tools/infra/links.py` (après indexation) ; `./dev agent check` ;
  `./dev guard` ; `git diff --cached` relu ; commit par responsabilité ;
  `./dev agent finish`.

## Échecs / limites

- Aucune session Ghidra, aucun lancement graphique (`./dev build`/`smoke`
  non exécutés : aucun code d'affichage modifié) → **aucune validation
  visuelle 1:1** ; tous les cas visuels restent « non vérifié ».
- État `643ad8()` (cases 0…5, compteurs, clés d'objet) et sa relation
  avec `IceAgeBreeding` **non décodés** → tout futur mapping d'états P=30
  reste provisoire (M/B).
- Polices `0x51a…0x520`, ids `.LANG` dynamiques 23/24, drapeaux
  `UI+0x12005/6`, durée du fondu `DAT_165ba00`, table P=29 : bloqués tant
  qu'aucune nouvelle mesure/capture n'est faite.
- `21_012` : aucune collection vide (donc B2 est vérifié sur le cœur mais
  pas sur une donnée réelle) ; cohérence fin des 32 entrées entre
  `collection_progress` et `is_complete` (B6) à couvrir par test dans C43.
- Aucun contenu propriétaire dans Git ; le bloc `19_030.bin` et les
  sorties C33 restent hors dépôt (`~/iav-extracted`, `~/tmp/c33`).

## Prochaine vérification

1. Capturer l'original (action HUD *Collection*, *Breeding*, boutique P=13)
   à 938×522 et 1280×720, EN/FR, profils neuf et couvée en cours, hors
   dépôt ; comparer au client (protocole §5.4 du rapport) et trancher
   §1.3.
2. Dans C43 (une fois C34/C37 intégrées) : relire `research/74`, ajouter
   les tests B1–B14 dans `ui_completion.rs` (fixtures synthétiques), ne
   pas déplacer P=30 ; vérifier `counters`/`is_complete`/récompense unique
   avec `reborn-core`.
3. Lot P=30 séparé : `reborn-formats::panel` + `ui_p30` + sprites déjà en
   cache + sons `sfx_ui_open/close/denied` + cue `Nursery`, câblage
   `main.rs` soumis à l'intégrateur.
