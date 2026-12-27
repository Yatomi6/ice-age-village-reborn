# 74 — Préparation de l'implémentation du panneau P=30 « Collections »

Synthèse documentaire de la tâche C34 (27 décembre 2026), **sans Ghidra** et
**sans changement de code**. Base Git commune `f30df8cd789a6c2cac31f99da3fdc7a97e766981`
(prérequis C21/C28/C33 intégrés), worktree `agent/c34-collections`.

Niveau de confiance : **élevée** = lu dans le code, une table ou un relevé
direct ; **M** = association logique ; **B** = piste ou hypothèse non
vérifiée. Aucun texte `.LANG`, aucune capture et aucun actif propriétaire
n'est recopié : seuls des **noms de clés**, des compteurs, des bornes de
frames et des adresses Ghidra (déjà publiées dans `research/`) figurent ici.

Sources principales : [73](73-panneau-p30.md) (C33, dossier Ghidra P=30),
[64](64-ui-panneaux.md) (C21, carte des panneaux), [65](65-ui-socle.md)
(conventions des panneaux), [68](68-hud-1to1.md) (C27, fiches asset `19` et
repère logique), [71](71-panneau-p13.md) (C31, P=13, même méthode),
[31](31-collections-evenements.md) (21_012/21_005/sauvegardes),
[22](22-breeding.md) (`IceAgeBreeding`), code de `crates/reborn-app/src/`
(lecture seule), `docs/validation/06-collections.md`,
`docs/design/inventaire-captures.md`, `docs/design/ui-reborn-ecrans.md` §2/§3,
cache local `~/iav-cache` et archive extraite `~/iav-extracted` (lecture
seule).

---

## 0. Résumé et points structurants

1. **Ce qu'est P=30 (C33).** Panneau entré par `561f40`, ouvert par
   `497640(UI, 0x1e, 0, 1)` depuis le callback HUD `493fcc` →
   `4cc148`, fermé par `4bcc38(UI, 0x1e, 0)` (`default`, son
   `sfx_ui_close` dans l'appelant `518bbc`). Il contient **50 fiches**
   extraites du bloc `P=30` de l'asset APK `19` (27 images, 23 textes) et
   affiche le contenu **nurserie / éclosion** : clés
   `MessageBreedingMenu_*`, `MarketHatch_*`, `MessageOpenNest`, cue audio
   `Nursery`, trois colonnes de cases (x logiques ≈ 368 / 585 / 800), deux
   boutons-onglets vers **P=29** (modes 0/1), un bouton de fermeture (fiche
   3), six boutons sans délégué (fiches 5…10). Confiance élevée (C33).
2. **Ce que P=30 n'est pas.** Ce n'est **pas** la galerie des 32 collections
   de `21_012` (onglets INVENTORY / COLLECTIONS des captures #15/#16) :
   C31 a relevé que **P=13** porte `MessageInventory_Title`,
   `MessageCollection_Title` et `MessagePlace`, et C21 l'appelait
   « Boutique ». Le mapping exact entre `Panel::Collections` (actuel
   `ui_shop::draw_collections`, données `21_012`), `Panel::Nursery`
   (`ui_nursery.rs`, clés `MessageBreedingMenu_*`) et les panneaux **P=13**
   (0x0d), **P=19** (0x13) et **P=30** (0x1e) doit être tranché à l'écran
   avant C43/C46 (voir §1.3). Confiance élevée sur les faits de code,
   **moyenne** sur l'attribution capture ↔ panneau.
3. **Écart central du client actuel.** Le bouton HUD `Collection`
   (`MessageHUD_Tools_Collection`, `HUD_ACTIONS[2]`) ouvre
   `Screen::Collections` → `Panel::Collections` → `ui_shop::draw_collections`
   (galerie `21_012` + onglet inventaire). Le bouton HUD `Breeding`
   (`MessageHUD_Tools_Breeding`, `HUD_ACTIONS[1]`) ouvre
   `Screen::Nursery` → `Panel::Nursery` → `ui_nursery::draw_nursery`.
   Aucun module n'implémente les 50 fiches, le repère logique 640, les
   sprites d'interface de P=30 ni les boutons 18/22 vers P=29.
4. **Présent dans le cache local** (lecture seule) : tables `21_012`,
   `21_005`, `21_014`, `21_001` ; sauvegardes `IceAgeCollections`,
   `IceAgeNewAchievements`, `IceAgeBreeding` (dialogue client existant) ;
   8 sprites concernés (`24_004`, `28_000`, `28_001`, `28_002`, `30_003`,
   `34_000`, `36_000`, `36_003`) avec leurs PNG ; bloc P=30 déjà extrait
   hors dépôt dans `~/iav-extracted/19_030.bin` (2384 o, 50 fiches).
   **Absent / non décodé** : lecteur de fiches de panneau en Rust,
   correspondance polices `0x51a…0x520` → fichiers, objet d'état
   `643ad8()` (états 0…5, compteurs, clés d'objet) et sa relation avec
   `IceAgeBreeding`, ids `.LANG` dynamiques des fiches 23/24, drapeaux
   `UI+0x12005`/`UI+0x12006`, table P=29, durée du fondu `DAT_165ba00`.
5. **Pour C43 (Collections et progression).** Le cœur (`reborn-core`)
   fournit déjà les règles (`CollectionLog::defs/def/slot_states/is_complete/
   on_event/take_rewards`, `AchievementLog`) ; le popup de complétion
   (`ui_completion.rs`) et l'écran `ui_shop::draw_collections` sont
   fonctionnels mais partiellement provisoires. Les cas « famille inconnue,
   groupe vide, partiel, complet, changement d'onglet, compteurs et
   récompense » sont traités au §5 (B) avec leurs verdicts et tests à
   ajouter. Aucun code n'est modifié ici.

---

## 1. Faits P=30 issus de C33 (à ne pas extrapoler)

### 1.1 Cycle de vie et entrée/sortie

| Élément | Valeur | Source | Confiance |
|---|---|---|---|
| `P` | 30 (`0x1e`) | [73 §1] | élevée |
| Entrée de branche | `561f40` (`table 1659640[30]`) | [73 §1] | élevée |
| Ouverture HUD | `493fcc` : garde `6f7e3c(world,0,0,0x55)`, `sfx_ui_open`, `4cc148` | [73 §1/§10] | élevée |
| `4cc148` | `7a4b74(audio,"Nursery")`, `497640(UI,0x1e,0,1)`, `6fada8(0xf)`, `645318()+0x1dc = 0`, `UI+0x1200c = 0` si `UI+0x1200b == 0`, `457600()+0x294 = 3` | [73 §1] | élevée |
| Ouverture `497640` cas `0x1e` | `UI+0x8f4 = 2`, `UI+0x8f8 = 0` (fondu), `UI+0xa48 = 825060()`, `FUN_007442f0(0)` | [73 §1/§9] | élevée |
| Initialisation | `55328c(UI,30)`, `5e0850(UI,30)` (liaisons boutons, `670304`, `4954b4(UI,1,1)` si `UI+0xa27 != 0`), `UI+0x17a0[30] = 1` | [73 §1] | élevée |
| Fermeture | `4bcc38(UI,0x1e,0)` : pas de cas dédié ; `UI+0x17a0[30] = 0`, `UI+0x1814[30] = 0`, dépile `0x1e` ; `sfx_ui_close` joué par l'appelant `518bbc` | [73 §1/§7.2] | élevée |
| Retour de clip / glissement | aucun clip (`73f004` absent) ; jamais `UI+0x8f4 == 1` | [73 §0/§9] | élevée |

### 1.2 Fiches et ressources

- **50 fiches** (index 0…49) dans le bloc `P=30` de l'asset `19`
  (AuroraX, 2384 o, offset `0x32bf`, LZMA1 clé `0x93`). Relevé de C33 :
  `/home/yatomi/tmp/c33/13-records.txt` (hors dépôt). Les 50 fiches sont
  reprises telles quelles dans [73 §3] : 3 colonnes centrées à x logiques
  ≈ 368 / 585 / 800 (nom/action `i=34+k`, image+nom `i=40+k`, échéance
  `i=31+k`, libellé bouton `i=37+k`), en-têtes `i=23/24`, titre `i=25`,
  info/compteurs `i=26/27`, messages d'état `i=28/29`, description `i=30`,
  bandeau `i=17`, boutons `i=3` (fermer), `i=18/22` (→ P=29 modes 0/1),
  badges `i=19/20`, boutons inertes `i=5…10`, fiches masquées
  `i=14…16`, `44…49`. Confiance élevée sur les données, **moyenne** sur la
  structuration 3 colonnes (à valider en capture).
- **Sprites/familles** (`66637c`, [73 §6]) : `4`→`24_004` ; `200`→`28_000` ;
  `201`→`28_001` ; `202`→`28_002` ; `500`→`34_000` ; `600`→`36_000` ;
  `603`→`36_003` ; `303`→`30_003` ; et `6e1844("/36",3)` = `36_003` pour
  l'image de petit (`i=40…42`).
- **Polices** : identifiants `0x51a` (info/compteurs/messages/image+noms),
  `0x51b` (en-têtes dynamiques 23/24), `0x51c` (compteurs 26/27),
  `0x51d` (titre 25), `0x51f` (échéances 31…33), `0x520` (libellés de
  bouton 37…39, nom/action 34…36). Correspondance fichier **non établie**
  ([73 §6.3], [73 §11.8]).
- **Textes** : 12 clés `.LANG` + 2 ids dynamiques (fiches 23/24 lus dans
  `UI+0x4d8`). Liste des clés au §3.4 ; aucun texte recopié.

### 1.3 Réconciliation P=13 / P=19 / P=30 / captures (point critique)

| Panneau | Entrée / ouverture | Clés / contenu prouvés | Panneau/capture probable | Confiance |
|---|---|---|---|---|
| P=13 (`0x0d`) | HUD i=83 `4945ec` → `497640(UI,0x0d,0,1)` | `MessageInventory_Title` (i=53), `MessageCollection_Title` (i=54), `MessagePlace` (`61cda4`), 12 slots de cartes, clip, onglets i=51/52 | Inventaire / collections des captures **#15/#16** ? C31 l'appelle « Boutique / inventaire » ; C21 « Boutique (Mainstore) » | élevée sur les clés ; **M** sur la capture |
| P=19 (`0x13`) | HUD i=87 `4d0708` → `494228` → `497640(UI,0x13,0,1)` | C21 : « Élevage / Nursery » ; chaînes partagées `MarketCancelLabel`, `MainLiveOps_HolidayStore`, `MessageHUD_Tools_Shop/Customize` ; sous-tables non détaillées en C33 | Écran « Breeding » ? | **M** |
| P=30 (`0x1e`) | HUD i=85 `493fcc` → `4cc148` → `497640(UI,0x1e,0,1)` | `MessageBreedingMenu_*`, `MarketHatch_*`, `MessageOpenNest`, cue `Nursery`, 3 colonnes « couvée » | « Collections » du HUD mais contenu nurserie/éclosion | élevée sur clés/ouverture ; **M** sur capture #10–#13 |
| P=29 (`0x1d`) | boutons 18/22 de P=30 via `4ce0c4(UI, mode)` | mode 0 liste `UI+0x2f8`, mode 1 liste `UI+0x310`, garde réseau `749c88`, popup `MainNoInternetConnection` | Choix d'achat/cible d'onglet ? | **B**, hors périmètre C34 |
| P=23 / P=37 | popups collection terminée (C21 §3) | `MessageCollectionComplete_*` | Popup de complétion des captures #16 ? | **M** |

Conséquence pour C43 et C46 : ne pas supposer que `Panel::Collections`
actuel correspond à P=30. La cible « C21 — 30 » de C43 et la capture
« — 16 » (galerie 21_012) désignent deux objets différents d'après C33.
Trancher par une capture 938×522/1280×720 de l'original (action HUD
*Collection* puis *Breeding*) avant de déplacer un écran.

---

## 2. Existant client (lecture seule)

### 2.1 Modules, entrées et sorties

| Module / symbole | Rôle actuel | Entrées | Sorties / effets | Lignes (27/12) |
|---|---|---|---|---|
| `ui_nursery.rs` `draw_nursery`, `NurseryLayout::new` | Écran « Nurserie » Reborn (3 nids, grille, pied, modale de famille) | `hits`, `ui`, `sess`, `catalog`, `selected`, `detail_open`, `keyboard_focus`, `fx`, `debug` | dessin + `Rows` (`NurseryDetail`, `NurseryAction`, `DetailClose`, `Close`) | 626 / 172 |
| `ui_nursery.rs` `slot_state`, `stage_key`, `action_key`, `timer_key`, `header_hint_key`, `families_available`, `families_completed_placeholder`, `format_countdown`, `timer_text`, `family_reward` | Projection états/Clés/labels/format | `NurserySlot`, `lang`, `Catalog` | états `Free/Egg/Sick/Locked`, clés `.LANG`, `HH:MM:SS`, récompense `production().coins` | 40–145 |
| `ui_shop.rs` `draw_collections`, `StoreTab::{Inventory,Collections}`, `CollectionsLayout`, `CollectionCardLayout`, `InventoryLayout`, `StoreFrame`, `draw_store_tabs` | Écran onglets INVENTORY / COLLECTIONS (`21_012`) | `hits`, `ui`, `sess`, `world`, `catalog`, `tab`, `coll_sel`, `inv_sel`, `fx`, `debug` | dessin + `Rows` (`InventoryTab`, `CollectionsTab`, `Row`, `Place`, `Close`), pose d'objet via `main.rs` | 1071 / 302 / 343 / 366 / 383 / 1019 |
| `ui_shop.rs` `collection_label`, `inventory_items`, `preview`, `draw_check`, `draw_lock`, `draw_currency` | Helpers galerie/inventaire | `lang`, `Simulation`, `Catalog`, `World` | libellés, aperçu animé | 261–310, 623–681 |
| `ui_completion.rs` `Completion::{Collection,Achievement}`, `draw_completion` | Popup de complétion | `ui`, `sess`, `item`, `fx` | dessin (titre, description, récompense, OK/Partager) | 14 / 26 |
| `ui_achievements.rs` `draw_achievements_panel` | Panneau Succès (`21_005`) | `ui`, `sess`, `start`, `fx`, `debug` | dessin texte | 26 |
| `ui_unlocks.rs` `draw_unlocks_panel` | Panneau Déblocages (`21_018`) | `ui`, `prog_tables`, `level`, `fx` | dessin texte | 52 |
| `ui_reborn.rs` `Bounds`, `draw_panel`, `draw_close`, `action`, `localized`, `balances`, couleurs | Kit commun (pourcentages, vectoriel) | `ui`, `lang`, `sess` | primitives | 1–386 |
| `scene_ui.rs` `HUD_ACTIONS` | 5 actions HUD : Shop→`Shop`, Breeding→`Nursery`, Collection→`Collections`, Social→`Achievements`, Menu→`Help` | — | `Action::Open(Screen)` | 112–118 |
| `scene_ui.rs` `SHORTCUTS` | `N`→`Panel::Nursery`, `O`→`Panel::Collections`, `K`→`Panel::Achievements`… | — | touche → panneau | 521–534 |
| `scene_ui.rs` `Selection` | `InventoryTab`, `CollectionsTab`, `NurseryAction(usize)`, `NurseryDetail(usize)`, `Row`, `Place`, `Close`… | — | identifiants de clic | 682+ |
| `reborn-core::collections` `CollectionLog`, `AchievementLog`, `EventCalendar` | Règles collections/succès/événements | tables + sauvegardes | `defs`, `def`, `slot_states`, `is_complete`, `on_event`, `take_rewards`, `is_unlocked`, `on_collection_completed`, `on_level` | `collections.rs` 134–575 |
| `reborn-formats::collections` `parse_collections`, `parse_collection_slots`, `parse_achievements`, sauvegardes | Parseurs tables/sauvegardes | octets | `CollectionDef`, `AchievementDef`, `CollectionsSave` | `collections.rs` 1–380 |
| `reborn-formats::breeding` `BreedingFile`, `NurserySlot` ; `reborn-core::breeding` `Nursery` | Sauvegarde 3 emplacements | octets `IceAgeBreeding` | 3 `NurserySlot` (`species`, `state`, `timer_or_value`, `flag`, `kind`, `baby_id`, `parent_a/b`) | 39–200 / 1–140 |

### 2.2 Câblage `main.rs` (relevé le 27/12)

| Emplacement | Rôle |
|---|---|
| `main.rs` l. 1368–1378 `enum Panel` | `Shop`, `Quests`, `Nursery`, `Collections`, `Achievements`, `Unlocks`, `Status`, `Vip`, `Events`, `Help`, `Guide`, `Options` |
| l. 2876–2908 chargement | `tables/21_012.bin` → `CollectionLog::from_plaintext` sinon `from_table` ; `tables/21_005.bin` → `AchievementLog` ; `IceAgeCollections` / `IceAgeNewAchievements` décodés XOR32 ; `IceAgeBreeding` → `default_nursery()` si absent |
| l. 3148–3192 état | `coll_tab = StoreTab::Collections`, `inv_sel`, `coll_sel`, `nursery_sel`, `nursery_detail`, `completion: VecDeque<Completion>` |
| l. 1558 `collection_progress` | `present/total` (emplacements `== 4` sur `animals.len()`), `total` borné 1…4 |
| l. 1582 `toggle_panel`, l. 1605 `close_panel` | ouverture/fermeture avec `sfx_ui_open` / `sfx_ui_close` / `sfx_ui_back` et `panel_fade` |
| l. 2619 `nursery_activate` | action d'un nid : `Free` → notice `MessageBreedingMenu_NoFamilies` + `sfx_ui_denied` ; `Locked` → `sfx_ui_denied` ; `Egg/Sick` → `sfx_ui_animal_heal` |
| l. 1786 `place_inventory_item` | pose un objet du stock, appelle `collection_event` et empile `Completion::Collection` + `sfx_ui_collection_complete` |
| l. 2304 `collection_event_args` | animal (`type_ == 0`) → `(0, 1)` ; autre → `(1, 4)` (M) |
| l. 3677–3690 molette | `Panel::Nursery` : `nursery_sel ±1` + `sfx_ui_select` |
| l. 3935–4050 clavier | `Nursery` : ←/→/Entrée ; `Collections` : `Tab` bascule l'onglet, ↑↓←→ + `Entrée` (pose en inventaire, complétion ou notice `MessageCollectionItemLocked` en collections) |
| l. 4878–4902 dessin | `Panel::Nursery` → `ui_nursery::draw_nursery` ; `Panel::Collections` → `ui_shop::draw_collections` ; `Panel::Achievements` → `ui_achievements::draw_achievements_panel` |
| l. 5069–5145 clics | `NurseryDetail/Action/DetailClose/Close` ; `InventoryTab/CollectionsTab/Row/Place/Close` ; `Achievements` non câblé ici (pas de `Selection` dédié) |
| l. 5165 `draw_completion` | popup au-dessus des panneaux ; OK/Partager (`Entrée`/`T`), `Échap` retire la file |
| l. 5429–5440 exclusion `controls.draw` | `Shop`, `Collections`, `Quests`, `Nursery`, `Vip`, `Events`, `Help` dessinent leurs propres hitboxes |
| l. 5790/5811/6323 tests `main.rs` | `nursery_slot_states_follow_iceagebreeding_fields`, `collection_progress_counts_complete_slots`, `default_nursery_matches_free_first_slot`, `staged_save_blocks_decode_in_original_formats`, `collection_event_args` (dans `grid_and_sites_cover_object_footprints`) |

### 2.3 Conforme / provisoire / manquant

**Conforme aux faits disponibles (élevée)**
- État du cœur : `21_012`/`21_005`/`21_014` lus du cache, sauvegardes
  XOR32 compatibles, règles `on_event`/`is_complete` avec emplacements `4`,
  plafond de devise, succès liés aux collections/niveaux.
- `ui_nursery` : 3 emplacements, clés `MessageBreedingMenu_*`,
  `MarketHatch_OpenNestFill`/`BeforeLost`, `MessageOpenNest`, compteur
  `Info2` = nids libres, `Info1` = `-` faute de table de familles ; aucun
  texte codé en dur, données de `21_001` pour la récompense.
- `ui_shop::draw_collections` : onglets `MessageInventory_Title` /
  `MessageCollection_Title`, progression et coche/cadenas, récompense
  `def.reward`/`def.acorns()` via `21_012`, aucun identifiant technique.

**Provisoire (UI Reborn, à remplacer par les fiches C33/C37)**
- Toutes les géométries en pourcentages (`Bounds::percent`) : aucun repère
  logique 640, aucun ancrage à droite, aucune fiche P=30.
- Dessins vectoriels (nids, œufs, cadenas, coche, boutons, devises) au lieu
  des sprites `28_000`/`28_001`/`28_002`/`24_004`/`36_003`/`30_003`/
  `34_000`/`36_000`.
- `slot_state` : `state >= 2` → `Sick` (inférence, confiance basse dans le
  code) ; `species.is_empty()` → `Locked` ; l'état réel de P=30 vient de
  l'objet `643ad8()` (`+0xc0+k*4`, `+0x2c+k*4`, 0…5) et non de
  `IceAgeBreeding` : correspondance **non décodée**.
- `action_key` : 4 états au lieu des 6 états de la table `165ac5c`
  (`Unlock`, `Breed`, `Instant`, `Place`, `Heal`, `Place`).
- Popup de complétion (`ui_completion.rs`) : taille/positions fixes,
  libellés de repli codés en dur, pas de temporel ni de sprites.
- Panneau Succès (`ui_achievements.rs`) : texte `[x]`/`[ ]`, titre
  `"Succès"` en dur, hors 1:1 ; Déblocages idem.

**Manquant / bloqué**
- Lecteur Rust des fiches de panneau (asset `19`, bloc P=30) et structure
  `P30Layout` (50 fiches, repère 640, marges boutons `±2`).
- Association frame ↔ boîte de sprite pour l'interface : bornes extraites
  du cache (§3.3) mais **mapping sprite/famille** à confirmer pour certaines.
- Sprites des boutons 3/18/22 (frame 12 de `28_000`, frame 45/99/134/454/495
  de `24_004`) et sprite `36_003` pour l'image de petit (aucun usage dans
  le client).
- Les 6 boutons sans délégué, les badges conditionnels, les 2 onglets vers
  P=29, les messages d'état 28/29 complets, les en-têtes dynamiques 23/24.
- Polices `0x51a…0x520` → fichiers ; durée du fondu ; ids dynamiques ;
  drapeaux `UI+0x12005/6` ; sémantique `643ad8()` ; P=29.

### 2.4 Tests existants (noms relevés)

- `ui_nursery.rs` (5) : `nursery_layout_fits_reference_and_window_sizes`,
  `slot_states_cover_empty_progress_ready_and_locked`,
  `countdown_and_hints_come_from_local_tables_and_lang`,
  `family_panel_data_uses_animal_label_and_production_table`,
  `nursery_labels_have_no_bracket_or_debug_markers`.
- `ui_shop.rs` (6) : `preview_preserves_aspect_and_centers_negative_origins`,
  `shop_layout_fits_reference_and_window_sizes`,
  `store_layout_fits_reference_and_window_sizes`,
  `labels_come_from_lang_without_technical_or_bracket_markers`,
  `shop_prices_use_thousands_separator_and_drop_brackets`,
  `shop_scroll_keeps_selection_visible_and_clamps`.
- `ui_completion.rs` (2) : `completion_reward_line_keeps_original_format`,
  `completion_variants_identify_popup_kind`.
- `ui_achievements.rs` (1) : `achievement_rows_and_lines_match_original_layout`.
- `main.rs` (liés) : `nursery_slot_states_follow_iceagebreeding_fields`,
  `collection_progress_counts_complete_slots`,
  `default_nursery_matches_free_first_slot`,
  `staged_save_blocks_decode_in_original_formats`,
  `grid_and_sites_cover_object_footprints` (partie `collection_event_args`),
  `missing_loc_key_uses_generic_localized_label`.
- `scene_ui.rs` transverses : `all_views_reachable_and_actions_bound`,
  `hud_action_keys_click_margins_and_keyboard_agree`,
  `hud_priority_and_back_preserve_focus`,
  `hud_actions_hidden_when_drawer_closed_and_priority_decoded`,
  `secondary_close_matches_escape`,
  `actions_win_over_the_card_beneath_them`,
  `rows_select_the_visible_index_and_ignore_gaps_and_modals`.

---

## 3. Cache local (lecture seule) — inventaire vérifié le 27/12

Scripts éphémères hors dépôt (aucun fichier du cache modifié, aucun
contenu binaire ou texte recopié). Commandes de reproduction au §8.

### 3.1 Tables `21_0xx`

| Table | Présence | Contenu vérifié | Parseur / usage |
|---|---|---|---|
| `21_012.bin` | oui (4616 o) | **32 collections** (`collect_01`…`collect_36`), 4 emplacements chacune (104 remplis, 24 vides), 8 collections avec bonus, 3 collections à décorations, 82 éléments distincts tous présents dans `21_001.bin` (768 éléments), 4 octets terminaux | `parse_collections` ; `CollectionLog` |
| `21_005.bin` | oui (4168 o) | **37 succès** : `kind 1` (collection) ×24, `kind 2` (niveau) ×12, `kind 0` ×1 (`dino_explorer`), 4 octets terminaux | `parse_achievements` ; `AchievementLog` |
| `21_014.bin` | oui | 7 thèmes saisonniers (sans date) | `EventCalendar` |
| `21_001.bin` | oui (250832 o) | 768 éléments (`name`, `loc_key`, sprite, production) | `Catalog` |
| `21_011`, `21_018` | oui | seuils XP / paliers de déblocage | `ProgressionTables` |
| tables de familles/couvée | **aucune identifiée** | aucune table de familles complétées ou de coûts d'accélération décodée | — |

Barèmes et contenu détaillés de `21_012` : [31 §1.2] (provenance table,
confiance élevée). Les sauvegardes `IceAgeCollections` (version
`Collections-Version:1.1.7`, `count`, `name` + 4×`u32`, 2 drapeaux monde),
`IceAgeNewAchievements` (`u32 count`, `name` + `u8`) et `IceAgeBreeding`
(3 × 37 o + chaîne) sont déjà lues/écrites par le client ([31 §1.4],
[22]).

### 3.2 Sauvegardes et reprise

- `IceAgeCollections` absent → `CollectionLog::from_table` (états 0).
- Version différente de `1.1.7` → rewind à 0 et
  `Collections-Version:Unkno` (`from_plaintext`, confiance élevée).
- `IceAgeBreeding` absent → `default_nursery()` (slot 0 libre `state=1`
  `flag=0`, slots 1/2 `state=0` `flag=1`), test
  `default_nursery_matches_free_first_slot`.
- Écriture par `stage_save_blocks` (XOR32, lot atomique
  `transaction::Session`) ; test `staged_save_blocks_decode_in_original_formats`.

### 3.3 Sprites/frames (cache `~/iav-cache/meta` et `textures`)

Bornes lues dans les en-têtes BSPRITE (format
`crates/reborn-formats/src/bsprite.rs`, `parse_bsprite_header`) ; mapping
sprite → fichier d'après [73 §6.2].

| Fichier | Modules / frames / anims | Frames utiles (bornes x,y,w,h) | PNG | Confiance |
|---|---|---|---|---|
| `24_004` | 545 / 674 / 177 | 45 : (−16,−17,33,34) ; 99 : (−197,0,398,57) ; 134 : (−21,−23,43,46) ; 454 : (−8,24,33,50) ; 495 : (0,0,0,0) vide ; 312 : (−16,−17,33,34) ; 311 : (−227,0,446,57) | oui | élevée (bornes) / M (usage) |
| `28_000` | 225 / 142 / 1 | 12 : (−27,−27,54,54) ; 53 : (−107,−28,214,55) | oui | élevée / M |
| `28_001` | 177 / 92 / 6 | 9 : (−107,−154,214,308) ; 33 : (−107,−155,214,310) | oui | élevée / M |
| `28_002` | 412 / 256 / 0 | 12 : (−281,−239,563,479) | oui | élevée / M |
| `30_003` | 5 / 2 / 0 | 0 : (−385,−289,768,577) | oui | élevée / M |
| `34_000` | 173 / 188 / 0 | 58 : (−18,−20,36,40) | oui | élevée / M |
| `36_000` | 33 / 29 / 1 | 27 : (−281,−72,562,198) | oui | élevée / M |
| `36_003` | 5 / 5 / 0 | 0 : (−426,−96,242,433) ; 1 : (−79,−60,183,136) ; 2 : (−79,−68,186,139) ; 3 : (−76,−72,183,145) ; 4 : (−79,−65,185,141) | oui | élevée / M |

Conséquences utiles :
- Les hitboxes de boutons se calculent avec les marges `5,5` de `6642c0`
  ([73 §7.1]) : `[x_frame − 2, x_frame + w_frame + 2]` etc. Exemple fiche 3
  (`28_000` frame 12, 54×54) → boîte logique 58×58 si la frame est bien
  celle référencée par la fiche (confiance **M** sur l'appariement).
- `24_004` frame 495 est vide (0×0) : cohérent avec les fiches masquées
  `i=44…46` (sprite `4 f495`, `v14=0`).
- Les animations (`anims`) existent pour `24_004`, `28_000`, `28_001`,
  `36_000`, non utilisées par P=30 (aucun clip, pas d'anim propre citée).
- **Absent** : aucun sprite d'interface P=30 hors cette liste ; les
  textures ne sont pas liées aux fiches dans le client (pas de `36_003`
  chargé par `ui_nursery`/`ui_shop`).

### 3.4 Clés `.LANG` (noms et sections seulement)

Relevé sur `~/iav-cache/lang/22.pak_000.bin` (EN) et `22.pak_001.bin`
(FR) — 13 784 clés chacun, comptes identiques ; aucune valeur affichée.

**Clés citées par P=30** ([73 §8]) — présentes EN et FR aux sections
indiquées :

| Clé | Section |
|---|---|
| `MessageBreedingMenu_Title` | 215 |
| `MessageBreedingMenu_Desc` | 216 |
| `MessageBreedingMenu_Info1` / `_Info2` | 217 / 218 |
| `MessageBreedingMenu_Button_Breed` | 219 |
| `MessageBreedingMenu_Button_Unlock` | 220 |
| `MessageBreedingMenu_Button_Place` | 221 |
| `MessageBreedingMenu_Instant` | 222 |
| `MessageBreedingMenu_Button_Heal` | 223 |
| `MessageBreedingMenu_TimeTilSick` / `_UntilRdy` | 229 / 230 |
| `MessageBreedingMenu_Baby` | 231 |
| `MessageOpenNest` | 622 |
| `MarketHatch_RetrieveBoth` / `_OneMoreBaby` / `_MoreFamily` | 21 / 16 / 17 |
| `MarketHatch_BeforeLost` / `_OpenNestFill` | 22 / 18 |
| `MarketHatch_RetrieveIce` / `_RetrieveDino` | 19 / 20 |

Autres clés présentes (familles citées par l'existant / C21) :
`MessageBreedingMenu_*` : 29 clés au total (dont `Abandon`, `AskInstant`,
`Available`, `Available`, `EggHatching_*`, `Families`, `Full/Full2`,
`GotSick/GotSick2`, `NeedAdult`, `NoFamilies`, `NoFamily`, `NoRoom`,
`Unlock1/Unlock2` ; sections 215–242 et 690) ; `MarketHatch_*` : 7 clés
(sections 16–22) ; `MessageCollectionComplete_Title/Desc/Reward/
Button_OK/Button_Share` (sections 250–254) ; `MessageCollection_Title`
(249) ; `MessageCollectionItemLocked` (633) ; `MessageHUD_Tools_Collection`
(295) ; `MessageHUD_Tools_Breeding` (298) ; `MessageHUD_Tools_Shop` (293) ;
`MarketCollectionReward` (5) ; `MarketCollectionReward_Reward` (6) ;
`Collection_Collect_*` : 80 clés (0…63 et promotionnelles, cf. [31 §1.2]) ;
`Achievement_*` : 75 clés ; `MessageQuestionMark` (527) ;
`MessageCollection_Complete_Title`, `MessageCollection_Desc`,
`MessageCollection_Reward` **absentes** — la checklist
`docs/validation/06-collections.md` cite d'anciens noms ; les clés réelles
sont `MessageCollectionComplete_*` (constat élevé).

**Ids dynamiques 23/24** : non résolus par C33 (piste : libellés
d'inventaire/collection lus dans `UI+0x4d8`, à relever à l'écran).

### 3.5 Bloc de fiches P=30

- Asset source : `/home/yatomi/apks/iav_assets/assets/19` (AuroraX
  113 entrées ; [73 §3]).
- Déjà extrait **hors dépôt** : `~/iav-extracted/19_030.bin` (2384 o) ;
  premier enregistrement = type 1, id 29, x 481, y 360 (conforme à la
  fiche 0 de [73 §3]). Relevé tabulé :
  `/home/yatomi/tmp/c33/13-records.txt` + `p30rec.py`.
- **Aucun code Rust du client ne lit ce bloc** : `grep` sur
  `crates/reborn-app/src/*.rs` ne trouve ni `19_030`, ni lecteur de fiches
  de panneau, ni `parse_bsprite_header` hors chargement d'atlas.
- Le fichier brut de l'asset n'est pas dans `~/iav-cache` ; l'extraction
  décompressée `19_030.bin` y est dans `~/iav-extracted` (lecture seule,
  hors dépôt). Pour C43, ne pas recopier les 50 fiches dans Git : les
  charger depuis le cache local, comme le HUD.

---

## 4. Interfaces Rust à prévoir (responsabilités)

Aucune de ces interfaces n'existe à ce jour ; elles sont proposées pour
que C43/C46 puissent être implémentés sans redécouverte. « à intégrer »
tant que le câblage réel n'existe pas.

### 4.1 Données de panneau (`reborn-formats`)

| Proposition | Entrée | Sortie | Erreur | Responsable |
|---|---|---|---|---|
| `pub struct PanelFiche { pub kind: i16, pub id: i16, pub x: i16, pub y: i16, pub k: i16, pub image_or_w: i16, pub frame_or_h: i16, pub anim_or_flag: i16, pub handlers: i16, pub visible: bool, pub variant: i16, pub rank: i16, pub touch: bool }` | — | — | — | `reborn-formats` (nouveau module `panel.rs` ou `panel_fiches.rs`) |
| `pub fn parse_panel_records(data: &[u8]) -> Option<Vec<PanelFiche>>` | bloc décompressé 19_030 (T1 = 60 o, T7 = 32 o ; [73 §3], `p30rec.py`) | 50 fiches | `None` si tronqué/type inconnu, ou nombre ≠ attendu | idem |
| `pub fn parse_meter` (repère) | x,y logiques ; `H_écran` | px = log × H/640 ; largeur logique `W×640/H` ([68 §1]) | — | `reborn-app` (helper) |
| `pub fn button_rect(fiche, frame_bounds) -> Rect` | fiche + bornes frame | `[x+fx−2, x+fx+fw+2] × [y+fy−2, y+fy+fh+2]` (marges 5,5 ; [73 §7.1]) | — | idem |

Tests attendus (fixtures synthétiques, jamais de données originales) :
lecture 50 fiches d'un fichier de test courts, rejet tronqué, bornes de
boutons inclusives, conversion 938×522/1280×720.

### 4.2 État de couvée / nurserie (`reborn-core`)

Le cœur actuel expose `Nursery` (`slots()`, `slot(index)`,
`from_plaintext`, `to_plaintext`, `adopt`, `tick`) et `NurserySlot`
(`species`, `state`, `timer_or_value`, `flag`, `kind`, `baby_id`,
`parent_a/b`). **Manquant** pour P=30 :
- un view-model dérivé des 3 cases : `{ etat_action: 0..5, etat_case:
  0..5, variante_couleur, cle_objet: Option<String>, compteur_a/b:
  u32, drapeaux_a/b: bool }` — l'objet `643ad8()` est un singleton
  d'exécution non décodé et sa relation avec `IceAgeBreeding` est inconnue
  ([73 §5/§11.9]) ;
- la table d'objets (`+0x48+k*0x18`) et les compteurs `+0xb0/+0xb4`
  (aucune table de familles trouvée, cf. §3.1) ;
- les actions réelles des fiches 5…10 (aucun délégué dans `5e0850`)
  restent **inconnues** : ne pas inventer de règle.

Tant que ces données manquent, toute implémentation P=30 doit mapper les
états à partir des champs disponibles (`NurserySlot`) en marquant la
correspondance « provisoire, confiance M/B », comme `ui_nursery` actuel.

### 4.3 Interface `ui_completion.rs` (périmètre C43)

Existant :
```rust
pub enum Completion { Collection(String), Achievement(String) }
pub fn draw_completion(ui: &Ui, sess: &Session, item: &Completion, fx: Effect)
```
Entrées disponibles (`sess: Session` = façade jeu) : `collections() ->
&CollectionLog` (`defs`, `def`, `slot_states`, `is_complete`,
`world_flags`, `rewards`, `take_rewards`), `achievements()`.
Sorties : dessin seul ; aucun crédit dans le rendu (le crédit est déjà fait
par `on_event` dans le cœur, cf. §4.4).

Interfaces à consolider pour les cas C43 :
- `CollectionLog::reward_status(&self, name: &str) -> RewardStatus`
  (proposé) : `Unavailable` (collection inconnue ou incomplète), `Due`
  (complète, drapeau monde `0`, pas encore créditée), `Granted` (déjà dans
  `rewards` ou drapeau monde `1`). Aujourd'hui `is_complete` ne dit pas
  si la récompense a été créditée ; `on_event` ne remet pas de récompense
  à une collection déjà complète (test à ajouter).
- `CollectionLog::progress(&self, name: &str) -> Option<(usize, usize)>` :
  nombre d'emplacements requis non vides vs complétés `==4`, cohérent avec
  `is_complete` (le client `collection_progress` compte `states[..total]`,
  ce qui peut différer si les emplacements ne sont pas contigus ou si
  `animals` contient des vides retirés par `parse_collections`).
- Aucune de ces méthodes ne modifie l'état : responsabilité `reborn-core`,
  jamais le rendu.

### 4.4 Branchements `main.rs` à réserver à l'intégrateur

Pour P=30 (C43/C46), chaque point devra être livré avec symbole, appelant,
signature, entrées/sorties, gestion d'erreur et test de bout en bout :

| Symbole proposé | Appelant | Signature / entrées | Sorties / erreurs | Test attendu |
|---|---|---|---|---|
| `mod ui_p30;` (ou réutilisation `ui_nursery`) | `main.rs` | — | — | compilation |
| `ui_p30::draw(&mut Rows, &Ui, &Session, &Catalog, P30State, Effect, bool)` | branche `Panel::…` de la boucle de dessin | état d'écran + session + catalogue | remplit `Rows` ; aucune erreur fatale | test de clic sur fiche 3/18/22 |
| `P30State { selected: usize, detail: bool }` | état de boucle `main.rs` | — | — | reprise après `Échap` |
| `Panel::CollectionsP30` (ou remap de `Panel::Collections`) | `scene_ui::HUD_ACTIONS[2]` | clic HUD -> `toggle_panel` | ouvre P=30 + cue `Nursery` + `sfx_ui_open` | `all_views_reachable_and_actions_bound` adapté |
| `Selection::{P30Close, P30Tab(u8), P30Card(usize)}` | `Rows`/`Selection` clics | coordonnées -> sélection | `Selection` ou `None` | `rows_select_…` |
| `nursery_activate` (existant) | clics/Entrée | `index` | notice/son | test positif + refus |

Règle : ne pas toucher `main.rs` en parallèle de C36/C37 ; un commit
`ui_p30.rs` seul + câblage soumis à revue est préférable ([65 §1.6]).

### 4.5 Répartition recommandée

- **C43 (périmètre autorisé : `ui_completion.rs`)** : consolider
  l'écran galerie/complétion `21_012` (cas §5 B), ajouter tests de
  non-régression sur famille inconnue, groupe vide, partiel, complet,
  onglets, compteurs/récompense cohérents avec le cœur. **Ne pas**
  déplacer P=30 dans ce lot sans décision documentée : la cible
  `Panel::Collections` actuelle lit `21_012`, alors que P=30 lit les
  fiches `19_030` et les clés `MessageBreedingMenu_*`.
- **Lot P=30 (après C37 pour les composants/images)** : nouveau module
  `ui_p30.rs` (ou évolution de `ui_nursery.rs` si l'écran est confirmé
  comme étant le même) + lecteur de fiches `reborn-formats::panel` +
  `P30Layout` repère 640 + sprites `24_004/28_000…/36_003` déjà en cache
  + sons `sfx_ui_open/close/denied` + cue `Nursery`.
- **C46 (Nurserie)** : `ui_nursery.rs` reste propriétaire des états
  `IceAgeBreeding` ; ne pas dupliquer `slot_state`.
- **C44 (popup complétion)** : `ui_completion.rs` + `21_012` ; s'appuie
  sur `MessageCollectionComplete_*` (5 clés présentes).

---

## 5. Tableau des cas de recette obligatoires

Verdicts : **vérifié** = comportement lu dans le code ou la table avec
preuve ; **différent** = écart établi entre client et cible décodée ;
**inconnu** = cible non décodée / non déterminable sans capture ;
**bloqué** = dépendance ou ressource absente ; **sans objet** = variante
inexistante. « Visuel » non vérifié sans capture appariée §5.4.

### 5.1 P=30 (C33)

| # | Cas | Chemin / état initial | Action | Attendu (source) | Observé (client) | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| 1 | Ouverture via HUD Collection | village, `Panel::Collections` fermé | clic `MessageHUD_Tools_Collection` | `493fcc` → `4cc148` → `497640(UI,0x1e,0,1)` + `sfx_ui_open` + cue `Nursery` ([73 §1/§10]) | ouvre `Panel::Collections` → `ui_shop::draw_collections` (galerie `21_012`), `sfx_ui_open`, pas de cue `Nursery` | élevée | **différent** | `scene_ui::hud_action_keys_click_margins_and_keyboard_agree` + inspection `HUD_ACTIONS[2]` |
| 2 | Ouverture clavier | village | `O` (et `N` pour Breeding) | P=30 non documenté par touche ; `O` absent des faits C33 | `O`→`Panel::Collections`, `N`→`Panel::Nursery` | élevée (client) / inconnue (cible) | **inconnu** (raccourci client) | `main.rs::SHORTCUTS` (`scene_ui.rs` l. 521) |
| 3 | État nominal 3 cases | sauvegarde `IceAgeBreeding` par défaut (slot 0 libre, 1/2 vides) | afficher P=30 | 3 colonnes fiches 31…42, icônes `36_003` frames état, libellés 6 états, 2 boutons P=29 ([73 §3/§4]) | `ui_nursery` autre écran ou galerie ; aucune fiche, aucun sprite `36_003` | élevée (faits) / M (rendu) | **différent** | comparaison visuelle à produire (§5.4) |
| 4 | Case libre / état 0 | case sans objet | libellé bouton | table `165ac5c` état 0 → `MessageBreedingMenu_Button_Unlock` ([73 §4.2]) | `action_key(Free)` → `MessageBreedingMenu_Button_Breed` ; pas de notion `643ad8` | élevée | **différent** | `ui_nursery::slot_states_cover…` |
| 5 | États 1…6 de libellé | cases occupées | libellé bouton | `Breed`/`Instant`/`Place`/`Heal`/`Place` selon `643ad8()+0x2c+k*4` 0…5 ([73 §4.2]) | 4 états seulement (`action_key`) ; mapping absent | élevée (cible) / B (source état) | **différent** | test synthétique à écrire |
| 6 | Œuf en cours | case `state=0`, espèce présente | échéance | état 2 → `MessageBreedingMenu_UntilRdy` + valeur formatée (`72cb8c`, échelle `.75` si `UI+0x11e84∈{5,0xc}`) ([73 §5 i=31-33]) | `timer_text` sur `timer_or_value` en `HH:MM:SS`, sans échelle conditionnelle ; unité du champ non confirmée ([22]) | M | **différent** (partiel) | `ui_nursery::countdown_and_hints_come_from_local_tables_and_lang` |
| 7 | Avant perte / malade | case état 3 ou 5 | échéance | clé `MessageBreedingMenu_TimeTilSick` + `(a − 825060()) + b + c` ([73 §5]) | `slot_state` classe `state>=2` en `Sick` et affiche `TimeTilSick` brut | M/B | **inconnu** (sémantique état) | test synthétique à écrire |
| 8 | Bébé prêt / nom | case état 1 | texte nom/action | état 1 → `MessageOpenNest` ; sinon `MessageBreedingMenu_Baby` + nom localisé de l'objet ([73 §5 i=34-36]) | `nest_name` : `MessageOpenNest` pour `Free`, nom d'élément pour œuf/prêt | M | **différent** | `ui_nursery::family_panel_data_…` |
| 9 | Image + nom du petit | cases 0…2 | image | `36_003` frames `2,3,4,3,4` selon état 2…6 sinon 1 + `MessageBreedingMenu_Baby` + nom ([73 §5 i=40-42]) | dessin vectoriel nid/œuf/cadenas, pas de `36_003` | élevée (cible) | **différent** | capture visuelle requise |
| 10 | Compteurs Info1/Info2 | 3 cases | afficher pied | `Info1` + `*(int*)(643ad8()+0xb0)` ; `Info2` + `+0xb4` ([73 §5 i=26/27]) | `Info2` = nids libres ; `Info1` = `-` (placeholder) | élevée (cible) / B (source) | **différent** (données) | `ui_nursery::countdown_and_hints…` |
| 11 | Messages d'état 28/29/30 | selon cases | afficher bandeau | `MarketHatch_RetrieveBoth` / `OneMoreBaby` / `MoreFamily` ; `BeforeLost` / `OpenNestFill` / `RetrieveIce/Dino` ; `MessageBreedingMenu_Desc` si aucun ([73 §5]) | `header_hint_key` ne gère que `OpenNestFill`, `BeforeLost`, `Desc` | élevée | **différent** | test synthétique à écrire |
| 12 | Titre | panneau ouvert | afficher | `MessageBreedingMenu_Title`, police `0x51d`, centrée, ombre ([73 §5 i=25]) | même clé, gras/échelle Reborn, sans mapping police | élevée (clé) / bloquée (police) | **bloqué** (police non mappée) | `ui_nursery::nursery_labels…` |
| 13 | En-têtes 23/24 | panneau ouvert | afficher | ids `.LANG` dynamiques `*(UI+0x4d8)+0x18/+4` (clés inconnues) ([73 §5]) | absents | M | **inconnu** | à relever à l'écran |
| 14 | Badges 19/20 | panneau ouvert | visibilité | `UI+0x12005`/`UI+0x12006` + visibilité fiches 18/22 ([73 §5 i=21]) | absents | élevée (condition) / inconnue (drapeaux) | **inconnu** | à relever à l'écran |
| 15 | Boutons onglets 18/22 | panneau ouvert | clic | `4ce0c4(UI,0/1)` → garde réseau + ouvre P=29 modes 0/1 ([73 §7.2]) | absents | élevée | **différent** (manquant) | test clic à écrire après P=29 |
| 16 | Fermeture X (fiche 3) | panneau ouvert | clic fiche 3 | `518bbc` : garde, `sfx_ui_close`, `4bcc38`, retire cue `Nursery` ([73 §7.2]) | `Selection::Close` → `close_panel` avec `sfx_ui_back`, pas de cue | élevée | **différent** | inspection `main.rs` l. 5088/5094 |
| 17 | Fermeture `Échap` | panneau ouvert | `Échap` | non documenté pour P=30 ; `518bbc` est le seul chemin relu | `close_panel` + `sfx_ui_back` | M | **inconnu** | `main.rs` l. 3745/3788 |
| 18 | Boutons 5…10 sans délégué | panneau ouvert | clic | objets boutons actifs, aucun `6563b4` cible → aucune action relue ([73 §7.3]) | absents | élevée (absence de délégué) | **inconnu** (rôle à confirmer) | à vérifier à l'écran |
| 19 | Fondu / pas de glissement | ouverture | transition | `UI+0x8f4=2` fondu, durée `DAT_165ba00` non résolue ; aucun clip ([73 §9]) | `panel_fade` générique (fondu client) | élevée (mécanisme) / B (durée) | **bloqué** (durée) | `main.rs::fade_uses_reborn_panel_transition` |
| 20 | Sons | ouverture/fermeture | audio | `sfx_ui_open`, `sfx_ui_close`, `sfx_ui_denied`, cue `Nursery`, `online_store` ([73 §10]) | `sfx_ui_open`/`sfx_ui_back` ; pas de cue `Nursery` | élevée | **différent** | `ui_nursery` tests + labels audio |

### 5.2 Galerie `21_012` / progression (périmètre C43)

| # | Cas | Chemin / état initial | Action | Attendu (source) | Observé (client) | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| B1 | Famille inconnue | élément d'une collection absent de `21_001` ou clé `.LANG` absente | afficher détail/cartes | libellé générique localisé `MessageQuestionMark`, jamais l'identifiant brut ; diagnostic journalisé (PC-18, `missing_name_label`) | `element_label` → `label(MessageQuestionMark, "?")` + `event!` ; `collection_label` → `label(MessageQuestionMark,"?")` | élevée | **vérifié (code)** ; visuel non vérifié | `missing_loc_key_uses_generic_localized_label`, `labels_come_from_lang…` |
| B2 | Groupe vide | collection sans animal requis (`animals` vide ou tous vides) | afficher progression | `is_complete` exige `slot0 == 4` et slots non vides `== 4` ; une collection vide ne peut pas être complète ; cœur sûr | `collection_progress(states, 0)` → `total = max(1)` ; `ui_shop` affiche `0/1` ; `is_complete` reste faux | élevée (règles) | **vérifié (code)** pour le cœur ; affichage à tester | `collection_progress_counts_complete_slots` (cas vide à ajouter) ; `21_012` n'a aucune collection vide (§3.1) |
| B3 | Groupe partiel | ex. états `[4,0,0,0]`, 3 animaux | afficher | `present = 1/3` ; `is_complete=false` ; pas de récompense | `collection_progress` → `(1,3)` côté `ui_shop` ; popup seulement si `is_complete` | élevée | **vérifié (code)** ; visuel non vérifié | `collection_progress_counts_complete_slots` ; `on_event` non complet → pas de récompense |
| B4 | Groupe complet | états `[4,4,…]` sur slots requis | afficher + `Entrée`/pose | `is_complete=true` ; coche verte ; récompense créditée une fois par `on_event` ; popup `Completion::Collection` | `ui_shop` coche `is_complete` ; `place_inventory_item` empile le popup ; `on_event` crédite et saute les collections complètes | élevée | **vérifié (code)** ; visuel non vérifié | `main.rs::staged_save_blocks…`, `collection_event_args` ; test à ajouter sur `on_event` double appel |
| B5 | Changer d'onglet puis revenir | `Panel::Collections`, onglet Inventaire/Collections | `Tab` ou clic onglet | conserver l'état de sélection ; son `sfx_ui_select` | `coll_tab.toggled()` sans perte de `inv_sel`/`coll_sel` ; clics `InventoryTab`/`CollectionsTab` ; `sfx_ui_select` au clavier seulement | élevée | **vérifié (code)** ; son clic absent à confirmer | test à ajouter dans `ui_completion.rs`/`ui_shop.rs` ; `rows_select_…` |
| B6 | Compteurs cohérents avec le cœur | `CollectionLog` chargé | comparer affichage | `present/total` du client = slots `==4` parmi `animals.len()` ; `is_complete` exige tous les slots requis | `collection_progress` compte `states[..total] == 4` ; si `animals` non contigu, écart possible (non observé sur `21_012` où les slots vides sont en fin ? à vérifier) | M | **inconnu** (cohérence à tester sur les 32 collections) | script/table `21_012` + test unitaire à ajouter |
| B7 | Disponibilité de récompense | collection complète + `world_flags` | afficher barre Reward / compléter | récompense créditée quand `flag == 0`, non re-créditée ; jetons `+0xc8` toujours 0 ; plafond `0x7ff89ec0` | `ui_shop` affiche `def.reward`/`def.acorns()` sans état « déjà créditée » ; `on_event` crédite sans marquer « vue » (drapeau monde) | M | **différent** (affichage) / **vérifié** (règles cœur) | test `on_event` + `world_flags` à ajouter ; `staged_save_blocks…` |
| B8 | Sauvegarde absente | pas de fichier `IceAgeCollections` | ouvrir collections | `from_table` : 32 defs, états 0 (aucune récompense) | même comportement | élevée | **vérifié (code)** | `main.rs` l. 2898–2902 ; test `CollectionLog::from_table` |
| B9 | Sauvegarde illisible / version inconnue | fichier corrompu ou version ≠ 1.1.7 | ouvrir | `from_plaintext` → `None` (corrompu) ou rewind 0 + `Collections-Version:Unkno` | client : `.and_then(...).or_else(from_table)` → réinitialise depuis la table ; version inconnue gérée par le cœur | élevée | **vérifié (code)** | tests `reborn-formats::collections` + `staged_save_blocks…` |
| B10 | Cache absent `21_012`/`21_005` | cache sans ces tables | ouvrir | aucune collection/succès affichable ; pas de panneau vide silencieux attendu (non décodé) | `from_table(&[])` → `None` ; `defs` vide, écran vide | élevée (client) / inconnue (cible) | **bloqué** (cible non décodée) | test à écrire dans `main.rs`/`ui_completion.rs` |
| B11 | Popup complétion : OK | `Completion::Collection` en tête | `Entrée`/`Espace` | ferme le popup, `sfx_ui_confirm` ; aucune re-créditation | `completion.pop_front()` + son | élevée | **vérifié (code)** | `ui_completion::completion_reward_line…` |
| B12 | Popup complétion : Partager | idem | `T` | action de partage (repli journalisé), `sfx_ui_confirm` | `event!("share collection")` + son ; aucun envoi externe | élevée | **vérifié (code)** | inspection `main.rs` l. 3792–3805 |
| B13 | Popup complétion : annulation | idem | `Échap` | ferme le popup, `sfx_ui_back` | `completion.pop_front()` + `sfx_ui_back` | élevée | **vérifié (code)** | inspection `main.rs` l. 3780 |
| B14 | Récompense affichée | `21_012` | afficher Reward | montants pièces/glands de `21_012` (devise 0/1), jetons `+0xc8` non lus | `draw_currency` pièces/glands via `scene_ui::counter` ; pas de jeton saisonnier (toujours 0 dans la table) | élevée | **vérifié (code)** | `ui_shop::shop_prices_…` (format), `ui_completion` |

### 5.3 Variantes et interactions transverses

| # | Cas | Attendu | Observé | Verdict |
|---|---|---|---|---|
| T1 | Souris : clic, relâchement hors cible, double activation | un seul changement d'état par clic (relâchement hors cible annulé par le moteur de boutons décodé `664c70/664c94`) | `hovered_state` + `is_mouse_button_down` dans `ui_nursery`/`ui_shop` ; pas de machine d'états 3/4/5/6 | **inconnu** pour P=30 ; non vérifié visuellement |
| T2 | Tactile | non testé (Linux/Android) | aucune simulation tactile dans le worktree | **non vérifié** |
| T3 | Retour / interruption | `Échap` ferme le panneau, sauvegarde inchangée | `close_panel` + `panel_fade` ; aucune écriture de sauvegarde dans le dessin | **vérifié (code)** ; pas de test de reprise P=30 |
| T4 | Horloge injectée | `825060()` pour les échéances ; aucun temps réel dans le rendu | `format_countdown` sur champ brut (pas d'horloge) | **différent** (pas de calcul d'échéance) |
| T5 | Résolutions 1280×720, 938×522, grand format | repère logique 640, `x_px = x_log × H/640`, ancrage à droite si applicable | layouts en `%` ; tests `*_fits_reference_and_window_sizes` seulement garantissent que les boîtes restent dans l'écran | **différent** (géométrie) ; visuel non vérifié |
| T6 | Multilingue | clés `.LANG` EN/FR présentes ; ids dynamiques inconnus | `format_lang` + repli `MessageQuestionMark` ; clés manquantes signalées §3.4 | **vérifié (code)** pour les clés listées ; **bloqué** pour 23/24 |

### 5.4 Protocole de vérification visuelle non exécuté

Aucune capture de P=30 n'existe dans le dépôt ni dans le matériel fourni
(`docs/design/inventaire-captures.md`) ; les captures #10–#13 (nurserie) et #15/#16
(galerie) ne sont pas attribuées à P=30 par C33. **Tout jugement 1:1 visuel
reste non vérifié.** Protocole minimal pour la prochaine vérification :

1. Capturer l'original (Waydroid/adb ou émulateur) à 938×522 et 1280×720,
   langue EN et FR, profil neuf puis profil avec une couvée en cours, en
   déclenchant le bouton HUD *Collection* (P=30) puis *Breeding* (P=19) et
   l'entrée boutique (P=13) ; conserver hors dépôt.
2. Comparer géométrie (repère 640), calques, textes, contraste, découpe,
   zones tactiles et réponse ; reporter les écarts en pixels et le
   protocole temporel (0,5 s après action minimum, durée du fondu inconnue).
3. Rejouer sur le client `./dev build` + `./dev smoke` et un scénario
   ciblé ; le smoke synthétique ne suffit pas.
4. Ne jamais étirer une référence manquante : sans capture appariée,
   marquer « non vérifié ».

---

## 6. Écarts, incertitudes et risques

| Sujet | Écart / incertitude | Gravité | Fichier responsable | Confiance |
|---|---|---|---|---|
| Identité du panneau | HUD Collection (P=30) mappe vers la galerie `21_012` au lieu des fiches `19_030` nurserie ; P=19/P=13 non réconciliés avec #10–#16 | P0 (C43/C46) | `scene_ui.rs` `HUD_ACTIONS`, `main.rs` `Panel`, `ui_shop.rs`, `ui_nursery.rs` | élevée (faits) / M (captures) |
| Fiches de panneau | aucun lecteur Rust ; 50 fiches non chargées | P0 | `reborn-formats` (absent), `main.rs` | élevée |
| État de couvée | objet `643ad8()` non modélisé ; correspondance `IceAgeBreeding` ↔ états 0…5 inconnue | P0 | `reborn-core::breeding`/`collections` | élevée (manque) / B (sens) |
| Compteurs familles | `Info1`/`Info2` : aucune table de familles ; placeholder `-` | P1 | `ui_nursery.rs`, cache | élevée |
| Sprites | mapping frame/fiche et atlas de P=30 non câblé ; `36_003` jamais dessiné | P1 | `ui_nursery.rs`, `textures.rs`/`main.rs` | élevée (bornes) / M (usage) |
| Polices | 6 identifiants `0x51a…0x520` sans fichier | P1 | `reborn-app` font | élevée |
| Textes dynamiques 23/24 | clés inconnues | P1 | `main.rs`/cache `.LANG` | M |
| Boutons 5…10 | sans délégué ; rôle inconnu | P1 | à trancher à l'écran | élevée (absence) |
| P=29 | mode 0/1 non décodé ; garde réseau/popup | P2 (bloqué par C21) | — | B |
| Fermeture | `sfx_ui_close` + cue `Nursery` attendus ; client `sfx_ui_back` | P1 | `main.rs` l. 5094 | élevée |
| Transitions | durée de fondu inconnue ; pas de clip | P2 | `main.rs` `Fade` | B |
| Galerie 21_012 | cohérence compteur `present/total` vs `is_complete` sur les 32 entrées non testée exhaustivement ; état « récompense déjà créditée » absent | P1 | `ui_shop.rs`, `reborn-core::collections` | M |
| Clés checklist 06 | `MessageCollection_Desc/Reward/_Complete_Title` obsolètes | P2 | `docs/validation/06-collections.md` (hors périmètre C34) | élevée |
| Résolutions | géométrie en % ; aucun test 938×522/1280×720/format large apparié | P1 | `ui_reborn.rs`, `ui_nursery.rs`, `ui_shop.rs` | élevée |

Risques de collision pour la suite : `main.rs` partagé (C36/C37/C43),
`ui_nursery.rs` (C46), `ui_completion.rs` (C43/C44), `scene_ui.rs`
(C36/C38), cache `19_030` à ne jamais committer.

---

## 7. Décisions et recommandation pour C43

1. **Ne pas déplacer P=30 dans C43 sans preuve écran.** C43 est limité à
   `ui_completion.rs` ; la cible `Panel::Collections` (galerie `21_012`)
   correspond aux captures #15/#16 et reste distincte de P=30 tant que la
   question §1.3 n'est pas tranchée. Consigner cette décision dans
   `docs/progress/ui-c43.md`.
2. **Consolider d'abord le cœur/affichage `21_012`** (cas B1–B14) :
   ajouter les tests manquants dans `ui_completion.rs` / helpers voisins
   (famille inconnue, groupe vide, partiel, complet, onglets, compteurs,
   récompense unique). Les tests doivent utiliser des tables synthétiques
   (aucun `21_012` réel dans Git).
3. **Préparer le lot P=30 séparé** : lecteur `reborn-formats::panel`,
   extraction hors dépôt `19_030.bin` lue à l'exécution, `ui_p30.rs`
   (repère 640, 50 fiches, sprites déjà en cache), sons/cue, tests
   synthétiques, câblage `main.rs` soumis à l'intégrateur.
4. **Dépendances à annoncer avant modification** : `reborn-core`
   (`reward_status`/`progress` proposés), `reborn-formats` (nouveau
   module fiches), `scene_ui` (`Panel`/`Selection`/`HUD_ACTIONS`),
   `ui_nursery` (si réutilisation), `ui_completion` (C43/C44).
5. **Ne jamais** recopier les 50 fiches, un PNG, un `.LANG`, une capture
   ou un extrait de code Gameloft dans Git ; charger depuis le cache local
   à l'exécution ; sorties brutes dans `~/tmp/c34/` (hors dépôt).

---

## 8. Commandes reproductible exécutées (le 27/12)

Depuis le worktree `agent/c34-collections` (base
`f30df8cd789a6c2cac31f99da3fdc7a97e766981`) :

```bash
git status --short
./dev agent conflicts --mine
./dev agent status
# inventaire code (lecture seule)
grep -n "Panel::Collections\|Panel::Nursery\|collection" crates/reborn-app/src/main.rs
grep -n "HUD_ACTIONS\|SHORTCUTS\|Selection" crates/reborn-app/src/scene_ui.rs
sed -n '1,200p' crates/reborn-core/src/collections.rs
# cache (scripts Python éphémères hors dépôt, sortie console seulement)
python3 - <<'PY'   # clés .LANG : noms + sections via tools/lang_extract.py
from tools.lang_extract import parse_lang
...
PY
python3 - <<'PY'   # 21_012 : 32 entrées ; 21_005 : 37 entrées (kinds 24/12/1)
...
PY
python3 - <<'PY'   # en-têtes BSPRITE 24_004/28_000/28_001/28_002/30_003/34_000/36_000/36_003
...                # frames et bornes (§3.3)
PY
ls -la ~/iav-cache/meta ~/iav-cache/textures ~/iav-extracted/19_030.bin
ls ~/iav-extracted/19_030.bin   # 2384 o, déjà extrait hors dépôt
# liens et garde
python3 tools/infra/links.py
./dev agent check
```

Constats de sortie (résumé) :
- `.LANG` : 13 784 clés en EN et FR ; toutes les clés P=30 du §3.4
  présentes ; `MessageCollection_Desc/Reward/_Complete_Title` absentes.
- `21_012` : 32 collections, 104 emplacements remplis, 24 vides, 82
  éléments distincts tous dans `21_001`, 4 octets finaux.
- `21_005` : 37 entrées, kinds `{1:24, 2:12, 0:1}`, 4 octets finaux.
- `19_030.bin` : 2384 o, premier enregistrement T1 id 29 (481,360),
  conforme à [73 §3].
- Sprites : 8/8 présents en `meta/` et `textures/` ; frames utiles bornées
  au §3.3 (`24_004` f495 vide 0×0).
- `./dev agent conflicts --mine` : 0 chemin partagé.

---

## 9. Provenance et limites

- **Ghidra** : aucune session lancée en C34. Tous les faits de code
  décodé viennent de [73] (C33), [64] (C21), [68] (C27), [71] (C31) et
  [63] (C19) ; les sorties brutes associées restent hors dépôt
  (`/home/yatomi/tmp/c33/…`, `…/c27/…`, `…/c31/…`).
- **Cache** : lecture seule ; aucun fichier de `~/iav-cache`,
  `~/iav-extracted` ou `~/apks` modifié ; aucun contenu propriétaire
  recopié dans Git.
- **Client** : aucun code Rust, manifeste, CI, `main.rs` ni `PROGRESS.md`
  modifié par C34 ; aucune capture ni session graphique exécutée.
- **Limites** : pas de validation visuelle 1:1 (aucune référence appariée
  pour P=30) ; sémantique de `643ad8()` et des états de case non résolue ;
  polices non mappées ; P=29 hors périmètre ; cohérence compteurs `21_012`
  à couvrir par test dans C43.
- **Prochaine vérification** : appliquer le protocole §5.4, puis pour C43
  exécuter `./dev agent check` et ajouter les tests B1–B14 dans
  `ui_completion.rs` (fixtures synthétiques).
