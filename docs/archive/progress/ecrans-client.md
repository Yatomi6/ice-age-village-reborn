# R6 — Finalisation des écrans du client

- **Branche** : `agent/ecrans-client`
- **Base** : `084f0d6` (Intègre L3, attribue R6)
- **Périmètre** : `crates/reborn-app/src/main.rs`,
  `docs/progress/ecrans-client.md`.
- **Référentiel** : `docs/validation/01-titre-chargement.md` à
  `06-collections.md`, `research/30-interface-1to1.md` §4–§7,
  `research/36-campagne-captures.md` (écarts V3).

## Résultat

### Écran titre et chargement (checklist 01)

- Phase de chargement `MainMiscLoading` (texte `.LANG`) avec curseur animé
  (points), invite `MainMiscTapToCont`, puis écran titre `SNS_Game_Title` +
  invite `MainContinue`. `Entree`/`Espace` passent chargement → titre →
  village (fondu `Transition::PANEL`, `sfx_ui_confirm`, `m_title` arrêté par
  `transition_screen(0x0c)`, IDs `MAIN_MENU_PANELS`).
- Fond de remplacement (bandes dégradées, écart V3 P0) remplacé par l'art
  d'origine du village (`draw_title_backdrop` : sprites `21_001`/`start.data`
  du cache, assombris) avec repli aplat sombre si aucune scène.

### HUD village (checklist 02)

- Libellés : `MessageHUD_Quest` pour GOALS, `MessageHUD_Tools` pour STUFF
  (clé 292, remplace `MessageHUD_Tools_Shop` sur ce bouton),
  `MessageHUD_Tools_Social` pour l'accès social, `MessageHUD_Name` comme nom
  de repli.
- Pastille VIP violette sur la boîte mesurée `Hud::Vip` (282,7–400,37) et
  accès social en haut à droite ; GOALS/STUFF/badge de niveau conservent les
  boîtes mesurées 938×522.
- Barre basse de 58 px supprimée (elle recouvrait GOALS/STUFF et coupait les
  textes : écarts V3 P1) ; ligne compacte niveau/XP à gauche du badge, message
  contextuel au centre, sauvegarde au-dessus.
- Libellés de diagnostic retirés des captures : les crochets `[P]`, `[O]`,
  `[K]`, `[L]` et la ligne d'aide ne sont plus dessinés que si `F2` active
  `show_debug_hud`.
- Sons ajoutés : `sfx_ui_select` sur sélection d'entité, `sfx_ui_sell` /
  `sfx_ui_denied` à la vente, `sfx_put_away` au rangement (`Z`),
  `sfx_ui_quest_update` / `sfx_ui_quest_complete` sur progression de quête.

### Boutique / Stuff (checklist 03)

- Panneau plein écran (`P`) avec les 9 onglets `Mainstore_category_*`
  (décoration, spécial, nouveautés, animaux, attractions, amis, habitats,
  holiday, VIP ; libellés `.LANG` sections 0..8), liste filtrée par onglet,
  fiche détail (nom localisé, prix `21_002` effectif et devise, production,
  état verrouillé L3, bouton `MainMiscBuy`), état de solde et info (`I`).
- Sons : `sfx_ui_open`/`sfx_ui_close`, `sfx_ui_select` (onglets/objets),
  `sfx_ia_shop_info_button`, `sfx_shop_object_locked`, `sfx_shop_object_buy`,
  `sfx_ui_buy`, `sfx_ui_denied`, `sfx_ui_sell`, `sfx_put_away`,
  `sfx_ui_back`.
- Les achats passent par `attempt_buy` (même chemin pour `Entree` et le clic
  village) et peuvent ouvrir le popup de collection complète.
- Textes tronqués par `fit_text` (largeur mesurée par la police bitmap) pour
  éviter les débordements hors panneau (écart V3 P1).

### Quêtes (checklist 04)

- Panneau plein écran (`G`) : liste des quêtes `21_003` (fenêtre autour de la
  sélection, quête active pré-sélectionnée, marqueurs `[x]`/`>`), détail
  (titre, intro, tâches avec compteur fait/non fait, prérequis L3, récompenses
  `reward_coins()`/`reward_xp()`), boutons localisés `Quest_AcceptBTN`,
  `Quest_GoToBTN`, `Quest_SkipBTN`.
- Sons : `sfx_ui_open`/`sfx_ui_close`, `sfx_ui_select`,
  `sfx_ui_confirm` + `sfx_ui_quest_new`, `sfx_ui_denied`,
  `sfx_ui_quest_update`, `sfx_ui_quest_complete`, `sfx_ui_back`.

### Nurserie (checklist 05)

- Nouveau panneau (`N`) : titre `MessageBreedingMenu_Title`, description
  `_Desc`, infos `_Info1`/`_Info2`, 3 emplacements `IceAgeBreeding` avec état
  (libre, œuf, malade, verrouillé), espèce localisée, minuterie brute, boutons
  `_Button_Breed`, `_Button_Unlock`, `_Button_Place`, `_Instant` grisés selon
  l'emplacement et le solde, messages `_Full` et `_GotSick2`.
- Sons : `sfx_ui_open`/`sfx_ui_close`, `sfx_ui_select`,
  `sfx_ui_animal_heal`, `sfx_ui_denied`, `sfx_ui_back`.

### Collections (checklist 06)

- Panneau (`O`) : 32 collections `21_012` avec compteurs `(n/4)` et récompense,
  détail (nom, description, 4 animaux localisés avec état, récompense pièces +
  glands, bonus) et texte `MessageCollectionItemLocked` pour les éléments
  manquants.
- Popup de complétion : titre `MessageCollectionComplete_Title`, description
  `_Desc` avec `%s` remplacé par le nom localisé, `_Reward`, boutons `_Button_OK`
  (`Entree`) et `_Button_Share` (`T`, journalisé).
- Sons : `sfx_ui_open`/`sfx_ui_close`, `sfx_ui_select`,
  `sfx_ui_collection_complete`, `sfx_ui_confirm`, `sfx_ui_back`.

### Panneaux Succès / Déblocages

- Passés dans le même cadre de panneau (`K`, `L`), même transition
  `Transition::PANEL` + `sfx_ui_open`/`sfx_ui_close`/`sfx_ui_back`, sans
  libellé de diagnostic hors `F2`.

## Décisions et provenance

- Clés `.LANG` relues dans le cache local (hors dépôt) :
  `Mainstore_category_decoration/special/new/animals/fun/social/habitat/
  holiday/vip`, `MainMiscLoading`, `MainMiscTapToCont`, `MainMiscBuy`,
  `MainContinue`, `SNS_Game_Title`, `MessageHUD_Quest`, `MessageHUD_Tools`,
  `MessageHUD_Tools_Social`, `MessageHUD_Name`, `MessageBreedingMenu_*`,
  `MessageCollectionComplete_*` (les clés réelles sont
  `MessageCollectionComplete_*`, pas `MessageCollection_Complete_*` comme
  abrégé dans la checklist), `MessageCollectionItemLocked`, `Quest_Reward`,
  `Quest_AcceptBTN`, `Quest_GoToBTN`, `Quest_SkipBTN`. Le repli anglais/français
  codé en dur n'est utilisé que si la clé manque.
- `21_002.category` est un palier de prix (0..90), pas un onglet : la
  correspondance onglet ↔ élément est déduite du préfixe du nom
  (`ani_`→3, `deco_`/`env_`→0, `fun_`→4, `hab_`/`spe_home`→6, `dino_`→7,
  `*vip*`→8, reste→1). **Confiance moyenne**, à confirmer par capture du
  panneau original.
- États de nurserie : `state = 1` libre (élevé, `FUN_00670858`), emplacement
  vide non libre verrouillé (capture par défaut), espèce + `state = 0` = œuf,
  `state >= 2` = malade/parti (inférence basse, `_GotSick2`).
- Positions des panneaux = constantes client (aucune table de layout,
  recherche/30 §2) ; transition `Transition::PANEL` (220 ms, fondu +
  glissement 40 px, confiance basse) ; sons `sfx_*` selon recherche/30 §7
  (xréfs élevées, contexte moyen).

## Commandes et tests exécutés

```bash
bash tools/agent.sh env cargo build -p reborn-app
bash tools/agent.sh env cargo test --workspace
bash tools/agent.sh env cargo clippy -p reborn-app --all-targets
./dev agent check
```

Nouveaux tests unitaires (sans cache) dans `ui_tests` :
`shop_categories_follow_table_keys_and_name_prefixes`,
`fit_text_truncates_to_panel_width`,
`nursery_slot_states_follow_iceagebreeding_fields`,
`collection_progress_counts_complete_slots`,
`quest_detail_uses_rewards_and_localized_tasks`.

## Limites et points à confirmer

- **Pas de vérification visuelle** : aucune capture navigateur/Xvfb dans cette
  session ; les panneaux sont vérifiés par compilation, tests unitaires des
  helpers et revue de code. Les positions restent des constantes client à
  comparer à l'original (aucune paire 1:1 à résolution égale n'existe, V3).
- **Quêtes** : `Session::simulation()` expose `QuestLog` en lecture seule
  (pas d'API accepter/passer dans `reborn-core::game`) ; `Quest_AcceptBTN`
  journalise et joue `sfx_ui_confirm`/`sfx_ui_quest_new` sans changer l'état.
  `Quest_GoToBTN`/`Quest_SkipBTN` sont affichés/localisés mais non câblés au
  modèle. Une API `reborn-core` serait nécessaire (hors périmètre R6).
- **Nurserie** : aucune table de familles/espèces adoptables décodée ; le
  bouton `_Button_Breed` affiche `MessageBreedingMenu_NoFamilies` et joue
  `sfx_ui_denied` au lieu d'inventer un bébé. Déblocage/instantané dépendent
  de prix non décodés (refus `sfx_ui_denied`).
- **Partage** (`_Button_Share`) : pas d'API de partage Linux ; l'action est
  journalisée et confirmée par son (`sfx_ui_confirm`), repli documenté.
- **Onglets boutique** : correspondance préfixe → onglet à confirmer ;
  l'onglet « nouveautés » n'a pas de règle déduite et reste vide si aucun
  élément ne s'y classe.
- Ordre et sons de fermeture de la pile retour (`FUN_0049e844`,
  IDs `6`, `0x6d`, `7`, `0x2f`, `0x67`, `0x55`, `0x56`) toujours non
  établis ; un seul panneau est ouvert à la fois, `Echap` joue `sfx_ui_back`.

## Prochaine vérification

- Capturer l'écran original et le client à une même résolution (938×522 ou
  1280×720) sur titre, HUD, boutique (onglet animaux), quêtes, nurserie et
  collections, puis renseigner `~/iav-validation/suite.json` et exécuter
  `tools/playthrough_scenarios.py` (seuils stricts de départ).

## Remise

- Commit : `8521fed` (puis commit de note).
- `bash tools/agent.sh env cargo test --workspace` et `./dev agent check` :
  réussis (EXIT 0).
- `./dev agent finish` : refusé par `tools/infra/agents.py` pour
  chevauchement déclaré sur `crates/reborn-app/src/main.rs` avec les branches
  `main`, `agent/android-app`, `agent/roundtrip-complet`,
  `agent/textures-originales` et `agent/validation-post-r7` (5 chemins
  partagés). Branche propre, aucun fichier non suivi hors note ; remise à
  intégrer par le coordinateur (SHA communiqué dans le rapport de session).
