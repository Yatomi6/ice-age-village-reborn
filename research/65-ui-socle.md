# 65 — Socle UI 1:1 : inventaire et conventions des panneaux (C22)

Analyse du 27 décembre 2026 (tâche C22), sans Ghidra et sans changement
visuel. Sources : code de `crates/reborn-app/src/`, [30](30-interface-1to1.md),
[63](63-hud-code.md), [61](61-suivi-taches-quetes.md) et les notes
`docs/progress/*.md` / `docs/design/ui-reborn-*.md`.

Niveau de confiance :

- **élevée** : lu dans le code, une note décodée ou une table ;
- **moyenne** : association logique (nom de bouton, capture, voisinage) ;
- **basse** : hypothèse ou identifiant non rapproché.

## 1. Conventions pour un panneau 1:1

Règle simple pour chaque nouveau panneau décodé (gabarit : `ui_hud.rs`).

1. **Un panneau = un module Rust dédié** : `crates/reborn-app/src/ui_<nom>.rs`
   (exemple : `ui_hud.rs` pour le panneau `P=0`). Le module contient son
   layout, son dessin, ses helpers et ses tests. Le kit commun (`Bounds`,
   `draw_panel`, `button`, `tab`, `action`, `focus`, `toast`, `localized`,
   couleurs, `TARGET`) reste dans `ui_reborn.rs` ; on ne le duplique pas.
2. **Constantes de layout avec provenance** : chaque constante ou groupe de
   constantes porte en commentaire l'adresse Ghidra (adresse Ghidra =
   vaddr ELF + `0x100000`), la fonction ou la branche, et la confiance
   (`élevée`, `M` moyenne, `B` basse). Une valeur de capture indique la
   résolution et « capture ».
3. **Libellés uniquement via `.LANG`** : aucune chaîne visible codée en dur ;
   clé `.LANG` + `localized`/`format_lang`. Un repli anglais n'est toléré
   que si la clé manque et reste hors du chemin normal.
4. **Pas de pseudocode brut dans le dépôt** : les dossiers Ghidra et les
   sorties de décompilation vivent dans le cache local hors dépôt
   (`~/iav-reverse/`, `~/tmp/...`). Le dépôt ne contient que des faits
   reformulés, des adresses et des niveaux de confiance.
5. **Tests ciblés** : tester le layout aux résolutions de référence
   (938×522, 1280×720), les bornes/hitboxes, l'absence de texte brut ou de
   marqueur `[...]`, et les transitions de logique (sans affichage).
6. **Câblage `main.rs` réservé à l'intégrateur** : l'agent d'un panneau
   expose des fonctions `pub(crate)` et des tests dans son module. Toute
   modification de `main.rs` (module, appel, entrée, état) est minimale et
   revue par l'intégrateur. Quand `main.rs` est en cours d'édition par un
   autre agent, le module peut être déclaré puis réexporté depuis un module
   déjà appelé par `main.rs` (cas de `ui_hud` ci-dessous). Le temps et l'état
   passent en paramètres.
7. **Aucun changement de rendu implicite** : une extraction ou un refactor
   conserve exactement les dessins et les hitboxes existants ; un changement
   visible est une tâche décodée dédiée, validée sur captures locales hors
   dépôt.
8. **Captures et cache hors Git** : captures de référence dans
   `/home/yatomi/tmp/<tache>/`, cache `~/iav-cache` en lecture seule, profil
   isolé. Aucun asset, `.LANG`, sauvegarde ni capture dans le dépôt.

## 2. Inventaire des écrans et modules UI

État au 27 décembre 2026 dans le worktree `agent/socle-ui` (base
`ad7cdd1` + C20). Les identifiants de panneaux viennent de C19
([63](63-hud-code.md)) ; la cartographie complète des 116 panneaux est le
livrable C21 (`research/64-ui-panneaux.md`, non disponible au moment de
cette note). Une correspondance non prouvée est marquée **(M)** ou **(B)**.

| Écran / panneau | Module et fonctions | Câblage `main.rs` / `scene_ui.rs` | Tests | Approximatif / limites | ID panneau connu |
|---|---|---|---|---|---|
| Chargement | `scene_ui::intro(true)` ; `textures::Skin::loading_background` | `main.rs` branche titre/chargement (début de boucle) ; clés `MainMiscLoading`, `MainMiscTapToCont`, `MessageLoadingScreenHint1` | `scene_ui::intro_accepts_taps_and_confirmation` | Barre de progression et bannière client, non décodées | non établi |
| Titre | `scene_ui::intro(false)` ; `textures::Skin::title` ; `draw_title_backdrop` (`main.rs`) | `main.rs` `scene_ui::advance`, `main.rs` constantes `MAIN_MENU_PANELS = [0x0c, 0x12]` ; clés `SNS_Game_Title`, `MainContinue` | `scene_ui` (intro, all_views) | Fond d'art et invitation à 58 % du viewport (R7), placements client | `0x0c`, `0x12` (M pour le rôle titre/menu ; appel musique `m_title` élevé, 30 §3.1) |
| HUD village (+ tiroirs) | **`ui_hud.rs`** : `HudLayout`, `draw_hud`, `draw_hud_text`, `hud_text_passes`, `hud_name`, `xp_bar`, `drawer_style`, `action_clip`, `action_icon` ; `textures::Skin::{bar, plate, badge, button, currency}` ; `scene_ui::HUD_ACTIONS` | `main.rs` appelle `ui_hud::draw_hud` (vers l. 4854), `ui_hud::HudLayout::new(938, 522)` ; `scene_ui::layout(Village)` pose les hitboxes ; clés `MessageHUD_*`, `VIP_Title_VIP` | 7 tests dans `ui_hud.rs` (ombres, nom, XP, clés, hitboxes, projection, bornes) + tests `hud_*` de `scene_ui.rs` et `main.rs` | Pourcentages des fiches non validés ; identité de 7/16/17 (niveau, VIP, avatar, menu) non établie ; zoom ±, plein écran, infobulle et pied XP non attribués dans C19 ; Social mappe Succès (C12) ; compteur de quêtes en confiance M | **`P=0`** (élevée) |
| Bandeau de quête (surcouche village) | `main.rs` inline (l. ~4900) ; `ui_reborn::localized` | `main.rs`, après le HUD ; clés `MessageHUD_Quest`, `Quest_Task_*` | aucun test dédié | Panneau client (fond noir 430 px), pas décodé | inconnu |
| Bulles de collecte et marqueur au sol | `main.rs` inline (`skin.currency`, `draw_poly_lines`) | `main.rs` boucle village | aucun test dédié | Positions isométriques client | hors HUD fixe |
| Boutique / Stuff | `ui_shop.rs` : `ShopLayout`, `ShopCardLayout`, `StoreFrame`, `draw_shop`, `scroll_*`, `unlocked_counter`, `lock_badge`, `item_description` | `main.rs` `Panel::Shop` → `ui_shop::draw_shop` ; clics `Selection::{Category,Row,Info,Buy,TabUp,TabDown,Close,DetailClose,Confirm,Cancel}` ; 9 onglets `Mainstore_category_*` ; `21_002`/`21_001` | 6 tests `ui_shop` | Fiche détail, confirmation d'achat et états verrouillés à confirmer ; correspondance onglet par préfixe (M) | **`0x0d`** (élevée : callback 83 → `4945ec` → panneau `0x0d`, 63 ; écran Reborn à remplacer) |
| Inventaire | `ui_shop.rs` : `StoreTab::Inventory`, `InventoryLayout`, `InventoryCardLayout`, `draw_collections` | `main.rs` `Panel::Collections` + `coll_tab` ; `Selection::{InventoryTab,CollectionsTab,Row,Place,Close}` | tests `ui_shop` (dont `store_layout_*`) | Onglets, grille et bouton Place client ; `Place` agit sur le monde | **`0x1e`** (élevée : callback 85 → `4cc148` → panneau `0x1e`, 63) |
| Collections | `ui_shop.rs` : `CollectionsLayout`, `CollectionCardLayout`, `draw_collections` ; table `21_012` | même câblage que l'inventaire ; clés `MessageCollection_*`, `Collection_Collect_*`, `MessageCollectionItemLocked` | tests `ui_shop` | Carrousel horizontal et barre Reward approximatifs ; jetons saisonniers non affichés | **`0x1e`** (élevée, panneau commun inventaire/collections à confirmer) |
| Quêtes / Objectifs (GOALS) | `ui_quests.rs` : `GoalsLayout`, `draw_goals`, `task_views`, `reward_entries`, `prereq_rows`, `lock_reason`, `skip_label`, `primary_action` | `main.rs` `Panel::Quests` → `ui_quests::draw_goals` ; `scene_ui::key` ; clés `Quest_*` / `Quest2_*` / `Quest3_*` ; table `21_004` | 6 tests `ui_quests` | Skip masqué tant que le prix n'est pas décodé ; destination et flux partiels | non établi |
| Dialogues / quêtes guidées | `ui_quests.rs` : `QuestFlow`, `IntroLayout`, `ObjectiveLayout`, `DestinationLayout`, `CompleteLayout`, `draw_flow`, `next_flow`, `flow_click` | `main.rs` `quest_flow`, `apply_quest_flow_input`, `quest_panel_action` ; clavier Entrée/Espace/Échap ; clés `Quest_*`, `MainOKLabel`, `MessageCashConfirm*` | tests `ui_quests` (flux, layout) | Chronologie et sons de dialogue non décodés | non établi |
| Nurserie / élevage | `ui_nursery.rs` : `draw_nursery`, `draw_detail`, `slot_state`, `stage_key`, `action_key`, `timer_text`, `family_reward` ; `NurseryLayout`, `NurseryCardLayout` | `main.rs` `Panel::Nursery` → `ui_nursery::draw_nursery`, `nursery_activate` ; clés `MessageBreedingMenu_*` ; `IceAgeBreeding` | 5 tests `ui_nursery` | Actions accélération/abandon partiellement câblées ; familles en placeholder localisé | **`0x13`** (élevée : callback 87 → `494228` → panneau `0x13`, 63) |
| Succès | `main.rs` `draw_achievements_panel` (inline) ; table `21_005` | `main.rs` `Panel::Achievements` ; clés `Achievement_*` ; entrée par l'action Social du HUD (C12) | tests `main.rs` (collection/achievements) | Pas de module dédié ; pas de capture de référence ; inline | non établi |
| Déblocages | `main.rs` `draw_unlocks_panel` (inline) ; `ProgressionTables` | `main.rs` `Panel::Unlocks` ; raccourci `L` | aucun test dédié | Panneau client, liste de paliers | non établi |
| Statut du village | `scene_ui::draw_page` (page générique) ; `scene_ui::layout(VillageStatus)` | `main.rs` `Panel::Status` ; clé `MessageVillageStatus_Title` ; avatar du HUD | tests `scene_ui` | Contenu en texte client (`Niveau`, `Pieces`, `Objets`) ; pas d'écran dédié (C7) | non établi |
| Menu / Aide | `scene_ui::layout(Help)`, `scene_ui::draw_page` ; `ui_reborn::close_disc` | `main.rs` `Panel::Help` ; clé `MessageHUD_Tools_Menu` ; bouton menu du HUD | tests `scene_ui` (secondary_close, all_views) | Grille de raccourcis client ; `MainHelp_*` non utilisé ici | `0x0c` (M : menu principal/pause) ; `0x55`/`0x6d` possibles (B, 30 §3.2) |
| Guide / Aide | `scene_ui::draw_page` + `menu.rs` `Menu::guide` (`MainHelp_*_Content`, table `21_026`) | `main.rs` `Panel::Guide` ; raccourci `F1` | `scene_ui` | Pagination et mise en page client | non établi |
| Options | `scene_ui::draw_page` + `menu.rs` (`audio`, `language`) | `main.rs` `Panel::Options` ; commandes `minus`/`mute`/`plus`/`language` ; clés `MainOptions`, `MainSounds`, `MainLanguage` | `scene_ui` | Volume et langue en texte client ; C5 (`ui_pause.rs`) hors de ce worktree | `0x0c` (M) |
| VIP | `ui_vip.rs` : `VipData`, `VipScreen`, `VipTab`, `VipLayout`, `draw`, `vip_view` ; tables `21_022`–`21_025` | `main.rs` `Panel::Vip` → `ui_vip::draw`, `on_wheel`, `on_click` ; clés `VIP_*` | tests `ui_vip` (layout, libellés, onglets) | Progression liée à `Game::acorns` (à confirmer) ; IAP sans paiement réel | non établi |
| IAP (pièces/glands) | `ui_vip.rs` : `IapLayout`, onglets IAP | inclus dans `ui_vip::draw` ; clés `MessageIAP_*` | tests `ui_vip` (libellés IAP) | Quantités des packs non décodées ; aucun crédit | non établi |
| Bonus quotidien | `ui_vip.rs` : `DailyLayout`, `daily_day_key`, sidecar `IceAgeDailyBonus.reborn.json` | inclus dans `ui_vip::draw` ; clés `DailyBonus_*`, `MessageDaily*` | `ui_vip::daily_state_roundtrips_through_atomic_sidecar` | Cycle 5 jours déduit (M) ; récompenses affichées `?` | non établi |
| Événements | `ui_vip.rs` : `ListLayout`, `event_rows`, `vip_view` ; tables `21_014`/`21_016`/`21_017` | `main.rs` `Panel::Events` → `ui_vip::draw` ; clés `MainLiveOps*`, `MainComm*` | `ui_vip::events_use_localized_titles_and_skip_unknown_themes` | Fenêtres datées LiveOps non locales ; titres mappés (M) | non établi |
| Mini-jeux (menu, partie, pause, résultat) | `ui_minigames.rs` : `draw_menu`, `draw_play`, `draw_pause`, `draw_result`, `*Layout`, `hud_entries`, `result_rows`, `unlock_level` | `main.rs` `arcade_open`, `Selection::Minigame*`, `start_minigame_practice`, `abort_minigame_run` ; clés `Minigame_*`, `Lottery_*` ; table `21_018` | 6 tests `ui_minigames` | Partie payante désactivée (coût non décodé, PC-20) ; entraînement seulement | non établi |
| Tutoriel | `ui_tutorial.rs` : `TutorialState::draw`, `handle_input`, `start_village`/`start_kung_fu_scrat`/`start_sid_egg_rescue` | `main.rs` l. 3072, `tutorial.handle_input()` / `tutorial.draw(&lang)` (fin de boucle) ; clés `TutorialsTutorial*` | 6 tests `ui_tutorial` | Déclencheurs de démarrage limités aux sources connues | non établi |
| Popup de succès / complétion | `main.rs` `draw_completion` | `main.rs` `completion`, file d'attente ; clé `Achievement_Popup_Complete` | tests `main.rs` | Inline, non décodé | non établi |
| Notices, sauvegarde, F2 debug | `main.rs` inline | `notice`, `save_flash_*`, `show_debug_hud` | aucun test dédié | Messages client (`Sauvegarde OK`, `[F2] ...`), hors 1:1 | hors panneau |
| Carte du monde / social / voisins | absent (C12 bloquée, C7) ; `Screen::WorldMap` non atteint | `scene_ui::HUD_ACTIONS[3]` ouvre Succès | — | Non implémenté | non établi |
| Pause / options (C5) | `ui_pause.rs` absent de ce worktree (branche `agent/menu-pause`) | à intégrer | — | Travail concurrent, ne pas modifier ici | `6` (menu/pause probable, M, 30 §3.2) |

Autres identifiants cités par 30/63 sans écran Reborn associé : `0x2f`, `0x56`,
`0x67`, `0x6d`, `0x55` (pile retour et `sfx_ui_snap`), `0x33` (callback 7),
`0x59` (clavier virtuel), `0x4e` (`sfx_ui_back`). Correspondances non
confirmées.

## 3. Module HUD extrait (`ui_hud.rs`)

- Contenu extrait de `ui_reborn.rs` : `HudLayout` (+ `new`, `controls`),
  `draw_hud`, `draw_hud_text`, `hud_text_passes`, `hud_name`, `xp_bar`,
  `drawer_style`, `action_clip`, `action_icon`, `screen_rect`,
  `draw_localized`, `GOALS_KEY`/`STUFF_KEY`, et les 7 tests HUD.
- Resté dans `ui_reborn.rs` : `Bounds` (`pen` rendu `pub(super)`), kit commun,
  `color` rendu `pub(super)`, `localized`, tests du kit.
- Déclaration : `#[path = "ui_hud.rs"] mod ui_hud;` + réexport
  `pub(crate) use ui_hud::{draw_hud, HudLayout};` dans `ui_reborn.rs`. Les
  appels existants `ui_reborn::{HudLayout, draw_hud}` de `main.rs` et
  `scene_ui.rs` restent inchangés : aucun autre fichier modifié, ce qui
  évite le chevauchement concurrent avec `agent/menu-pause` sur `main.rs`.
  Hitboxes et dessins inchangés.

## 4. Limites

- La carte des panneaux C21 (`research/64-ui-panneaux.md`) n'était pas encore
  disponible : les identifiants non listés dans 30/63 restent « non établis ».
- Les identifiants `P` désignent des fiches de panneau ; ils ne sont pas des
  index d'écrans Reborn ni des clés `.LANG`.
- Aucun essai visuel 1:1 contre l'original n'est fait dans cette tâche ;
  seules des captures locales avant/après du client sont prises si
  l'environnement le permet (voir `docs/progress/socle-ui.md`).
