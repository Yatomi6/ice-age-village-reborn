# SRC06 — Ressources de boutique et collections (remise)

Enquête et recette uniquement, **sans Ghidra et sans capture**. Aucun code
Rust, manifeste, CI, fiche, `board.md`, `PROGRESS.md` ni `research/**` n'a été
modifié. Écriture unique : ce fichier.

- **Base** : `c37d67e9bab81ed96e650e070a44c7c8e0465df8`
- **Branche / worktree** : `agent/ui-src06` —
  `/home/yatomi/code/perso/ice-age-village-reborn-agents/ui-src06`
- **Périmètre lu** : `crates/reborn-app/src/ui_shop.rs`,
  `crates/reborn-formats/src/tables.rs`, `crates/reborn-formats/src/shop.rs`,
  notes `research/33`, `71`, `74`, `75`, plus les points d'appel de
  `main.rs` / `scene_ui.rs` en lecture seule.

Niveaux de confiance : **élevée** = lu dans le code ou mesuré sur table
locale ; **moyenne** = faisceau d'indices ; **basse** = piste non vérifiée.
Aucun contenu propriétaire (nom d'élément, texte `.LANG`, image, table brute)
n'est recopié : seuls des noms de clés, compteurs et noms de fonctions figurent
ici.

## 1. Décisions

1. **Trois ensembles de données déjà distincts, un seul module de dessin.**
   Le catalogue d'articles lit la liste `shop` (`21_001` filtré + `21_002`),
   l'inventaire lit `Commerce::stock` + `Catalog`, la galerie lit
   `CollectionLog` (`21_012` + `IceAgeCollections`). Les sources sont déjà
   séparées dans le client ; c'est le **module** `ui_shop.rs` qui porte à la
   fois `draw_shop` (catalogue) et `draw_collections` (inventaire + galerie),
   et `Panel::Collections` qui mélange inventaire et galerie sous `StoreTab`.
   Aucune modification n'est autorisée ici : la séparation est décrite au §6
   pour l'intégrateur.
2. **P30 est réservé à la nurserie / éclosion.** Les notes 73/74 établissent
   que le contenu de P30 relève de la nurserie (`MessageBreedingMenu_*`,
   `MarketHatch_*`, `MessageOpenNest`, cue `Nursery`) et que la galerie des
   32 collections de `21_012` n'est pas P30. La galerie reste donc
   `Panel::Collections` (`ui_shop::draw_collections`) et la nurserie reste
   `Panel::Nursery` (`ui_nursery::draw_nursery`, mêmes clés
   `MessageBreedingMenu_*`). P30 n'est **jamais** employé comme preuve de la
   galerie.
3. **Correspondance des routes laissée ouverte.** Le commentaire de
   `scene_ui.rs` (l. 121-122) et `research/64` §4 donnent deux associations
   différentes des fiches HUD 83/85/87 aux panneaux `0x0d`/`0x13`/`0x1e`
   (§4.2). Sans relevé supplémentaire, aucune des deux n'est déclarée
   correcte ; la table du §4.2 expose le conflit.
4. **Contenu d'une offre ≠ apparence de sa carte.** Le contenu (devis, solde,
   devise, verrouillage, capacité) vient de `entry_status`,
   `purchase_summary`, `item_cost` et `shop_unlock_refusal` ; l'apparence
   (rectangles, badge, cadenas, pictogramme de repli, ombres) vient de
   `ShopLayout` / `ShopCardLayout` / `draw_shop`. Le seul point où l'apparence
   touche au contenu est le **tarif indicatif** `21_002` affiché quand le devis
   du cœur manque : il ne facture jamais. Ce point est isolé au §4.3.
5. **Source absente laisse le point ouvert** : cache non lisible, table non
   décodée, police non mappée ou fichier de fiches de panneau absent restent
   listés en inconnues (§5) sans verdict.

## 2. Fichiers lus

- `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/developpement.md`,
  `docs/orchestration.md`, `docs/progress/board.md`,
  `docs/progress/tasks/ui/COORDINATION.md`, `docs/progress/tasks/ui-src06.md`.
- `research/75-audit-dossiers-ui.md`, `research/33-boutique-inventaire.md`,
  `research/71-panneau-p13.md`, `research/74-p30-preparation.md`,
  `research/64-ui-panneaux.md` (§4, lignes HUD).
- Extrait par extrait : `crates/reborn-app/src/ui_shop.rs` (3444 l.),
  `crates/reborn-formats/src/tables.rs` (`ElementDef`, `ShopEntry`,
  `parse_shop_entries`), `crates/reborn-formats/src/shop.rs`
  (`ShopCurrency`, `ShopItemExtended`, `is_available`, `sell_refund_coins`).
- Points d'appel, lecture seule : `crates/reborn-app/src/main.rs`
  (`Panel` l. 1370, `SHOP_CATEGORY_KEYS`, `shop_category_labels`,
  `shop_category` l. 1410, `element_label`, `shop_price`,
  `shop_unlock_refusal` l. 2462, `item_cost` l. 2542, `place_inventory_item`
  l. 1892, `shop_prices` l. 3052, construction de `shop` l. 3408-3430,
  `draw_shop` l. 5497, `draw_collections` l. 5535, clics l. 5809-5867),
  `crates/reborn-app/src/scene_ui.rs` (`HUD_ACTIONS` l. 112-118,
  commentaire l. 121-122, `SHORTCUTS`), `crates/reborn-app/src/ui_completion.rs`
  (`CollectionsState`, `collection_progress`, `RewardStatus`),
  `crates/reborn-core/src/collections.rs` (`is_complete`, `complete_at`).
- `.gitignore` et `tools/infra/guard.py` (relus avant indexation).
- Cache local en **lecture seule** (`~/iav-cache/tables/21_002.bin`), par un
  script Python éphémère hors dépôt : seuls des compteurs ont été imprimés.

## 3. Commandes réellement exécutées

| Commande | Résultat mesuré |
|---|---|
| `git status --short` | vide (arbre propre) |
| `git rev-parse HEAD` | `c37d67e9bab81ed96e650e070a44c7c8e0465df8` |
| `./dev agent conflicts --mine` | `0 shared path(s)` (code de sortie 0) |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `265 passed; 0 failed; 1 ignored` (dont les 29 tests `ui_shop::tests::*`) |
| `./dev guard` | OK avant commit (index ne contient que cette note) |
| comptage `21_002.bin` (script éphémère hors dépôt) | 621 entrées ; flags `{0:215, 1:387, 2:1, 3:18}` ; préfixes `deco_` 227, `ani_` 209, `fun_` 89, `hab_` 42, `env_` 36, `spe_` 13, `dino_` 5 ; `category` 0..90, 77 valeurs distinctes ; `ani_`+`deco_` = 436 |

Aucun `./dev build` ni `./dev smoke` : aucune modification du client.

## 4. Constats

### 4.1 Séparation catalogue / inventaire / galerie

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| C1 | `Panel::Shop` (clic HUD `MessageHUD_Tools_Shop`, touche `P`) | `main.rs` l. 5497 ; `scene_ui::HUD_ACTIONS[0]` | `ui_shop::draw_shop` | liste `shop` construite l. 3408-3430 (`21_001` filtré `ani_`/`deco_` + prix `21_002` + sprite résolu), `shop_prices` (`21_002`, l. 3052), 9 libellés `Mainstore_category_*` | catalogue d'articles séparé de l'inventaire | catalogue rendu par `draw_shop`, 9 onglets, grille 3×2 = 6 fiches/page (`SHOP_PAGE`, `SHOP_COLUMNS`), défilement paginé | élevée (code) |
| C2 | onglets du catalogue | idem | `shop_category`, `category_items`, `shop_tabs_cover_every_category_in_order` | préfixe du nom (`deco_`/`env_`→0, `ani_`→3, `fun_`→4, `hab_`/`spe_home`→6, `dino_`→7, `vip`→8, autre→1) | un onglet par famille d'articles | la liste `shop` n'accepte que `ani_`/`deco_` (l. 3415) ; sur `21_002` mesuré, 7 des 9 onglets (1,2,4,5,6,7,8) n'ont aucun candidat possible (`fun_` 89, `hab_` 42, `env_` 36, `spe_` 13, `dino_` 5, aucun `vip`) ; `env_` est pourtant routé vers l'onglet 0 | élevée (code + mesure) |
| C3 | `Panel::Collections` onglet Inventaire | `main.rs` l. 5535 ; `scene_ui::HUD_ACTIONS[2]` | `ui_shop::draw_collections(StoreTab::Inventory)` | `inventory_items(sim, catalog)` = `Commerce::stock` > 0 croisé `Catalog.elements` | inventaire séparé de la galerie | 8 cartes (4×2), quantité `xN`, bouton `MainLottery_Button_Place` ; n'affiche que le stock, pas les objets placés | élevée (code) |
| C4 | `Panel::Collections` onglet Collections | idem | `draw_collections(StoreTab::Collections)` | `CollectionLog::defs/def`, `21_012` + `IceAgeCollections` | galerie séparée de l'inventaire | liste 5 lignes + détail 4 cartes + barre de récompense ; aucun panneau P=30 ni fiches `19_030` lus | élevée (code) |
| C5 | inventaire : modèle de vente | — (aucun appelant en production) | `inventory_entries`, `InventorySelection`, `sale_offer`, `SaleState` (tous `#[allow(dead_code)]`) | `Commerce::stock` + `Game::objects` + `sell_refund_coins` (`21_001 ints[3]`) | inventaire complet (placés + vendables) | modèle et tests présents (`sale_cancel_confirm_once_and_reopen_after_save`, …), **jamais appelé** par `draw_collections` ni par `main.rs` ; l'écran n'expose ni les exemplaires placés ni la vente | élevée (code) |
| C6 | inventaire vide | clic onglet Inventaire, stock vide | `draw_collections` l. 1896-1900 | `MessageInventory_Title` | libellé de liste vide localisé (comme la boutique via `empty_list_label`) | affiche le titre d'onglet suivi de `(0)` ; n'utilise pas `empty_list_label` (`MessageCollectionItemLocked`) ; aucun test | élevée (code) |
| C7 | bouton « placer » d'une carte inventaire | clic `Selection::Place(i)` | `draw_collections` l. 1936 (`draw_button(..., true, true, …)` puis `hits.add(…)`) ; `main.rs` `place_inventory_item` l. 1892 | `placement_capacity` existe pour la boutique mais n'est pas consulté ici | bouton actif seulement si une place existe | zone de touche et bouton toujours actifs, quelle que soit la capacité ou l'éligibilité ; le refus arrive après le clic | élevée (code) |
| C8 | refus de placement | échec `place_from_stock` | `main.rs::place_inventory_item` l. 1933 | aucune clé `.LANG` | motif localisé | **chaîne française codée en dur** dans `main.rs` (fichier partagé, propriétaire intégrateur) | élevée (code) |

### 4.2 Routes et panneaux (correspondance laissée ouverte)

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| R1 | bouton HUD « Collection » | `main.rs` clic HUD → `Panel::Collections` | `toggle_panel` (l. 1579) puis `draw_collections` | `HUD_ACTIONS[2]` = `MessageHUD_Tools_Collection` → `Screen::Collections` | route à établir d'après `research/64` §4 : fiche HUD 85 « Collection » → **P=30**, contenu nurserie/éclosion (notes 73/74) | le client ouvre la galerie `21_012` (`Panel::Collections`) ; aucune preuve que `21_012` soit P=30 | élevée (client) / **route ouverte** (cible) |
| R2 | bouton HUD « Breeding » | `Panel::Nursery` | `ui_nursery::draw_nursery` | `HUD_ACTIONS[1]` = `MessageHUD_Tools_Breeding` → `Screen::Nursery` ; clés `MessageBreedingMenu_*` | P=30 content = nurserie ; `research/64` §4 route « Breeding » vers P=19 | le client met le contenu nurserie sous le bouton Breeding et laisse P=30 hors périmètre ; l'association P=19/P=30 reste ouverte | élevée (client) / **route ouverte** |
| R3 | bouton HUD « Shop » | `Panel::Shop` | `draw_shop` | `HUD_ACTIONS[0]` → `Screen::Shop` | `research/64` §4 : fiche HUD 83 « Shop » → P=13 ; `research/71` : P=13 porte les onglets Inventaire/Collections et 12 fiches | le client sépare catalogue (9 onglets) et inventaire/galerie (2 onglets) dans deux panneaux, alors que P=13 réunit cartes d'articles + onglets Inventaire/Collections | élevée (code) / **route ouverte** |
| R4 | commentaire de routage HUD | lecture seule | `scene_ui.rs` l. 123-124 | commentaire client | cohérent avec `research/64` §4 (83→`0x0d`, 85→`0x1e`, 87→`0x13`, 91→`0x0c`) | le commentaire écrit `83/85/87/91 → 0x1e/0x13/0x0d/0x0c`, soit un décalage de trois lignes ; **défaut documentaire** à corriger par le propriétaire de `scene_ui.rs` (SRC01/intégrateur) | élevée (comparaison de deux textes) |
| R5 | onglet boutique 2 (`Collections`) | clic HUD `Selection::CollectionsTab` | `draw_store_tabs` (l. 1815) | `MessageCollection_Title` / `MessageInventory_Title` | dans P=13, l'onglet droit (fiche 52) **quitte** P=13 et ouvre P=21 par `49409c` (`research/71` §7.1) | le client change d'onglet **dans le même panneau** ; aucune ouverture de P=21 | élevée (client) / élevée (cible C31) |
| R6 | raccourci clavier de la galerie | touche `O` | `scene_ui::SHORTCUTS` | clé `O` → `Panel::Collections` | aucun raccourci original documenté pour P=30/P=13 | raccourci client, convention propre | élevée (client) |

### 4.3 Contenu d'une offre et apparence de sa carte

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| O1 | état d'une carte boutique | `draw_shop` | `entry_status(lang, ql, refusal, quote, listed)` | `shop_unlock_refusal` (`21_002.category`, `ProgressionTables`), `item_cost`/`sim.quote` (cœur), `shop_prices` (`21_002`) | contenu = prix, verrou, motif ; apparence = rectangles/badge/cadenas | `ShopEntryStatus { price, locked, reason }` est bien la seule source de contenu ; `locked` commande aussi l'absence de zone d'achat (`draw_shop`), le badge et l'état du bouton | élevée (code) |
| O2 | prix affiché sans devis | carte boutique, `sim.quote` en échec | `shop_price_label(quote, listed, locked)` (`main.rs` l. 2548) | `21_002.price`/`price2` (tarif indicatif) | ne jamais facturer un tarif indicatif | le prix indicatif est affiché sur la carte quand le devis manque ; `purchase_summary` refuse `can_buy` sans `quote` — la facturation reste protégée, mais **l'apparence montre un prix que le contenu n'a pas** | élevée (code) ; test `shop_price_distinguishes_unavailable_from_free` |
| O3 | devise de la carte | `draw_shop` | `item_cost` appelé deux fois (une fois pour `quote`, une fois pour `acorn`) | cœur (`sim.quote`) | une seule lecture du devis par carte | deux lectures par carte et par passe ; aucune mise en cache ; cohérent par construction car même source | élevée (code) |
| O4 | pictogramme de carte | `card_preview` | `preview` puis repli vectoriel (`draw_rectangle_lines`, `draw_triangle`, `draw_line`) | sprite résolu (`World::resolve` + atlas) sinon dessin client | apparence d'article pilotée par la ressource | repli vectoriel client quand l'animation est vide ; ne représente pas une ressource vérifiée | élevée (code) |
| O5 | cadenas / coche / devise | `draw_shop`, `draw_collections` | `draw_lock`, `draw_check`, `draw_currency`, `draw_info`, `draw_chevron` | formes et couleurs codées dans le client | décor 1:1 inconnu (pas de capture) | dessins vectoriels, aucune preuve qu'ils correspondent aux sprites d'origine | élevée (code) / cible inconnue |
| O6 | résumé de confirmation | détail/confirmation boutique | `purchase_summary` / `purchase_summary_for` | `entry_status`, `currency_label`, `insufficient_label`, `capacity_label`, `balance` du cœur | contenu du devis distinct de l'écran | `PurchaseSummary` porte coût, solde, devise, capacité, motif et `can_buy` ; la modale ne fait que l'afficher | élevée (code) ; tests `purchase_summary_shows_cost_balance_currency_capacity_and_reason`, `exact_balance_purchase_commits_once_and_debits_once` |
| O7 | achat en deux temps | clic `Selection::Buy`/`Confirm` | `PurchaseState::request` | `PurchaseOffer` du cœur (slot, montant, solde, placeable, locked) | aucune double transaction | commit unique après revalidation prix/devise/capacité ; tests `double_activation_commits_exactly_one_transaction`, `price_change_requires_a_new_confirmation_and_debits_nothing` | élevée (code) |

### 4.4 Défauts reproductibles (à transmettre aux propriétaires)

1. **`ui_shop.rs`** (propriétaire : sérialisation BOUT/COL/INV) — un module
   et un panneau pour trois ressources ; `Panel::Collections` mélange
   inventaire et galerie, le catalogue vit dans `Panel::Shop` (C1–C4).
2. **`ui_shop.rs`** — onglets de catalogue inatteignables : la liste `shop`
   exclut `fun_`/`hab_`/`env_`/`spe_`/`dino_` et 7 onglets sur 9 n'ont aucun
   candidat (C2).
3. **`ui_shop.rs`** — inventaire limité au stock : les objets placés
   disparaissent de l'écran, la vente et `InventoryEntry` ne sont pas câblés,
   le bouton de pose n'est jamais désactivé (C5, C7).
4. **`ui_shop.rs`** — libellé d'inventaire vide incohérent avec la boutique
   (C6).
5. **`main.rs`** (intégrateur) — motif de refus de placement codé en dur (C8),
   conflit de commentaire de routage (R4), onglet Collections qui ne quitte pas
   le panneau vers P=21 (R5).

## 5. Inconnues des notes 71 à 74 rattachées

« Test » = test existant qui couvre le point ou test à ajouter (nom proposé) ;
« question » = question documentaire précise à trancher hors lot.

| Source | Inconnue | Rattachement |
|---|---|---|
| 71 §11.1 | contenu de `UI+0x1050` (12 articles chargés à l'exécution) | **question** : relever l'écriture de `UI+0x1050`/`UI+0x1068` ; côté client, test à ajouter `shop_list_covers_every_documented_card_source` (comparer la liste `shop` aux clés de `21_001`/`21_002`) |
| 71 §11.2 | prix/monnaie non lus par `61cda4` | **test** `shop_price_distinguishes_unavailable_from_free`, `purchase_summary_shows_cost_balance_currency_capacity_and_reason` ; **question** : quel texte de prix P=13 affiche sous la carte (format `x%i` seulement si `count > 1` et `item+0x30 != 0`) |
| 71 §11.3 | onglet 51 sans délégué (actif ou non lié) | **test** `inventory_tabs_are_distinct_and_labelled` (côté client l'onglet actif reste cliquable) ; **question** : confirmer que la fiche 51 est l'onglet actif non cliquable |
| 71 §11.4 | bouton 48, texte/icône | **test** `secondary_close_matches_escape` (fermeture) ; **question** : texte/icône du bouton 48 (aucune clé `.LANG` relevée) |
| 71 §11.5 | curseur 59 quand la grille est défilée | **question** : position du curseur quand `UI+0x864 != 0` |
| 71 §11.6 | écriture de `UI+0x864` (défilement horizontal) et amplitude | **question** : localiser l'écriture et la borne de défilement |
| 71 §11.7 | sprite 606, famille `/34` sous-index 6 absent du cache | **question** : confirmer la correspondance sprite 606 ↔ fichier de cache |
| 71 §11.8 | taille exacte des hitboxes (frame 58 + marges 5,5) | **question** : bornes de frame de `28_000` frame 58 |
| 71 §11.9 | durée du fondu `DAT_165ba00` | **question** : valeur initialisée à l'exécution |
| 71 §11.10 | `item+0x30` autres valeurs que 0/2 | **question** : énumérer les valeurs du champ |
| 71 §11.11 | fiche 55 (T7 909×461, `vis=0`) jamais dessinée | **question** : vérifier qu'aucun code n'active la fiche 55 |
| 71 §11.12 | `7a4cb4`/`7a4b74` (ambiance sonore) | **question** : confirmer par écoute / table audio ; côté client test à ajouter sur le cue `Nursery` |
| 71 §11.13 | `4cfef0(UI)` après ouverture de P=21 | **question** : décompiler `4cfef0` hors lot Ghidra |
| 71 §11.14 | constantes `w23`/`w24` mortes | **question** : confirmer l'absence d'utilisation |
| 74 §1.3 | réconciliation P=13 / P=19 / P=30 | **question** : relever les entrées HUD (fiches 83/85/87) et leurs cibles ; le conflit R4 est le point précis à trancher |
| 74 §3.1 | aucune table de familles / coûts d'accélération | **question** : identifier les tables de familles ; côté client `nursery` garde un compteur `-` (constat existant) |
| 74 §3.4 | ids `.LANG` dynamiques 23/24 | **question** : relever `*(UI+0x4d8)+0x18/+4` |
| 74 §3.5 | lecteur de fiches de panneau (`19_030`) absent de Rust | **test** à ajouter (module `reborn-formats::panel` proposé en 74 §4.1) ; couvert par compilation seulement |
| 74 §4.2 | objet `643ad8()` (états 0…5, compteurs, clés) | **question** : sémantique de `643ad8()` et lien avec `IceAgeBreeding` ; côté client `slot_state` reste provisoire (confiance basse) |
| 74 §5.1 cas 4 | libellé bouton état 0 (`Unlock` vs client `Breed`) | **test** à ajouter dans `ui_nursery.rs` ; écart établi (`slot_states_cover_empty_progress_ready_and_locked`) |
| 74 §5.1 cas 5 | 6 états de libellé `165ac5c` | **test** à ajouter (côté client 4 états) |
| 74 §5.1 cas 6/7 | échéances et sémantique « malade » | **test** `countdown_and_hints_come_from_local_tables_and_lang` ; **question** sur le sens de `state` |
| 74 §5.1 cas 9 | image `36_003` et nom du petit | **question** : appariement frame/état ; test de non-régression à écrire après mapping |
| 74 §5.1 cas 10 | compteurs `Info1`/`Info2` (aucune table) | **question** : source des compteurs `+0xb0/+0xb4` |
| 74 §5.1 cas 11 | messages d'état 28/29/30 | **test** à ajouter (`header_hint_key` partiel) |
| 74 §5.1 cas 12 | polices `0x51a..0x520` non mappées | **question** : correspondance identifiant → fichier de police |
| 74 §5.1 cas 13/14/17/18 | en-têtes 23/24, badges `UI+0x12005/6`, `Échap`, boutons 5…10 | **question** documentaire pour chacun (aucune source) |
| 74 §5.1 cas 15/19/20 | boutons 18/22 → P=29, durée du fondu, sons/cue `Nursery` | **question** P=29 ; **question** durée ; **test** à ajouter sur les libellés audio |
| 74 §5.2 B1 | famille inconnue | **test** `unknown_family_uses_generic_localized_label_not_raw_identifier`, `missing_loc_key_uses_generic_localized_label` |
| 74 §5.2 B2/B3/B4 | groupe vide / partiel / complet | **test** `collection_rows_match_core_for_unknown_empty_partial_and_complete`, `completed_collection_queues_reward_once_and_matches_core`, `collection_progress_keeps_main_and_core_rules` |
| 74 §5.2 B5 | changement d'onglet et son de clic | **test** `tab_switch_and_inventory_link_keep_selection` ; son de clic non vérifié (question) |
| 74 §5.2 B6 | cohérence compteur `present/total` vs `is_complete` | **test** `collection_progress_counts_complete_slots` ; **question** : vérifier l'alignement `animals` non contigus sur les 32 entrées de `21_012` |
| 74 §5.2 B7 | état « récompense déjà créditée » | **test** `acknowledged_reward_never_returns`, `completion_texts_follow_core_reward_availability` ; l'affichage de la galerie ne porte pas cet état (écart) |
| 74 §5.2 B8/B9/B10 | sauvegarde absente, illisible, cache absent | **test** `staged_save_blocks_decode_in_original_formats`, `default_nursery_matches_free_first_slot` ; **test** à ajouter pour cache `21_012` absent |
| 74 §5.2 B11–B14 | popup OK / Partager / Échap / récompense | **test** `back_acknowledges_one_window_and_keeps_the_queue_order`, `share_target_only_for_collection_front_and_one_ack_per_press`, `completion_reward_line_keeps_original_format` |
| 74 §5.3 T1/T2 | états souris 3/4/5/6, tactile | **question** (pas de simulation tactile dans le worktree) |
| 74 §5.3 T4 | horloge injectée pour les échéances | **question** ; côté client `format_countdown` sur champ brut (écart) |
| 74 §5.3 T5 | repère logique 640 et résolutions | **test** `shop_layout_fits_reference_and_window_sizes`, `store_layout_fits_reference_and_window_sizes` (boîtes dans l'écran seulement ; géométrie 1:1 non prouvée) |
| 74 §5.3 T6 | multilingue et clés manquantes | **test** `labels_come_from_lang_without_technical_or_bracket_markers`, `sale_labels_come_from_lang_without_hardcoded_text` |
| 33 §8 | `21_002.category` = niveau minimum (moyenne) | **test** `shop_gate_blocks_below_required_level`, `shop_tab_is_distinct_from_the_price_tier` ; **question** : la comparaison `player.level >= category` n'est pas décompilée |
| 33 §8 | fenêtre temporelle `IceAgeMarketPrices` et `visible` | **question** : le client n'utilise pas `ShopItemExtended::is_available` (rejet du marqueur `1_000_000` dans `parse_shop_entries`) ; test à ajouter sur table synthétique étendue |
| 75 §Couverture | correspondance `19`/`113` entrées et carte 64 | **question** : aucun rapprochement automatique par ordinal (règle déjà posée) |

## 6. Branchements `main.rs` attendus (pour l'intégrateur)

Aucun n'est appliqué ici (lecture seule). Chaque proposition donne fonction,
signature, site d'appel et test attendu.

| # | Fonction proposée | Signature | Site d'appel | Test attendu |
|---|---|---|---|---|
| P1 | `ui_shop::draw_inventory` (extraire la branche Inventaire de `draw_collections`) | `pub(super) fn draw_inventory(hits: &mut Rows, ui: &Ui<'_, '_>, sess: &Session, world: &mut World, catalog: &Catalog, inv_sel: usize, fx: Effect, debug: bool)` | `main.rs` l. 5535, branche `Panel::Collections` si `collections.tab() == CollectionsTab::Inventory` | `inventory_tab_lists_stock_entries_and_place_is_gated` (fixture synthétique) |
| P2 | `ui_shop::draw_collection_gallery` (branche Collections) | `pub(super) fn draw_collection_gallery(hits: &mut Rows, ui: &Ui<'_, '_>, sess: &Session, world: &mut World, catalog: &Catalog, coll_sel: usize, fx: Effect, debug: bool)` | `main.rs` l. 5535, onglet `CollectionsTab::Collections` | `collection_gallery_rows_match_core_after_reward_credit` |
| P3 | `ui_shop::inventory_items` remplacé par `inventory_entries` (stock + placés + vendable) | `pub(super) fn inventory_entries(sim: &Simulation<'_>, catalog: &Catalog) -> Vec<InventoryEntry>` (existe déjà) | `main.rs` l. 4457 (navigation) et l. 5856 (`Selection::Place`) ; `ui_shop::draw_inventory` | `inventory_tab_shows_placed_items_after_placing` |
| P4 | `ui_shop::empty_list_label` réutilisé pour l'inventaire | `pub(super) fn empty_list_label(lang: &HashMap<String, String>) -> String` (existe) | `ui_shop::draw_inventory` (branche vide) | `inventory_empty_uses_localized_placeholder` |
| P5 | `main.rs::place_inventory_item` avec message localisé | ajouter `lang: &HashMap<String, String>` ; motif via une clé `.LANG` (clé à confirmer, sinon `ui_shop::unavailable_label(lang)`) | `main.rs` l. 5854 `Selection::Place` | `place_refusal_uses_lang_not_hardcoded_text` |
| P6 | `scene_ui::hud_panel_route` (table unique des cibles HUD) | `pub(crate) fn hud_panel_route(index: usize) -> Option<Panel>` | `scene_ui.rs` `village_controls` ; commentaire l. 123-124 et `main.rs` `Panel` | `hud_action_route_matches_documented_callbacks` (vérifie l'alignement avec `research/64` §4, point R4) |
| P7 | ouverture de P=21 depuis l'onglet Collections (route à confirmer) | `Panel::Inventory` (variante à ajouter) + `open_panel(Panel::Inventory)` | `main.rs` clic `Selection::CollectionsTab` l. 5812, si la route R5 est confirmée | `collections_tab_opens_inventory_panel` |

Deux modifications touchent des fichiers partagés (`main.rs`, `scene_ui.rs`) :
elles restent à l'intégrateur, hors de ce lot.

## 7. Limites et prochaine vérification

- **Aucune coordination avec Ghidra**, aucune capture, aucune mesure visuelle ;
  les verdicts 1:1 restent ouverts.
- **Cache local** lu pour un seul comptage (`21_002.bin`) ; `21_001.bin` n'a
  pas été parcouru, donc le nombre exact de cartes éligibles dans la liste
  `shop` n'est pas mesuré (seule la borne 436/621 est établie).
- **Routes non tranchées** : P=13 / P=19 / P=21 / P=29 / P=30 et le conflit de
  commentaire R4. Toute décision de déplacement d'écran attend un relevé.
- **Tests** : la suite `reborn-app` passe (265 OK, 1 ignoré) ; aucun test
  nouveau n'a été écrit (périmètre lecture seule). Les tests proposés
  ci-dessus restent à implémenter par les propriétaires (`ui_shop.rs`,
  `ui_nursery.rs`, `scene_ui.rs`, `main.rs`).
- **Prochain contrôle** : trancher la route HUD 83/85/87 → `0x0d`/`0x13`/`0x1e`
  (question documentaire §5), puis implémenter P1–P5 dans un lot
  d'implémentation dédié (`ui_shop.rs` sérialisé), et rejouer
  `bash tools/agent.sh env cargo test --locked -p reborn-app` puis
  `./dev agent check` après câblage.

## 8. Remise

- Commit unique par chemin : `docs/progress/ui-src06.md`.
- `./dev guard` : OK (index limité à cette note).
- `./dev agent conflicts --mine` : `0 shared path(s)`.
- `./dev agent finish` : **bloqué** par un défaut antérieur à ce lot, hors
  périmètre : `python3 tools/infra/links.py` signale
  `PROGRESS.md: missing local link '../../dev/null'` (lien déjà présent sur la
  base `c37d67e`). Ce fichier est réservé à l'orchestrateur ; aucune
  modification n'a été faite. Le garde, le statut propre et l'absence de
  chevauchement sont vérifiés ; le SHA de remise est celui du commit de cette
  note, transmis au coordinateur.
