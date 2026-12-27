# 72 — Préparation de l'implémentation du panneau P=13 « Boutique »

Synthèse documentaire de la tâche C32 (27 décembre 2026), **sans Ghidra** et
**sans changement de code**. Base : `main` après C30, worktree
`agent/preparation-p13`. Sources : code de `crates/reborn-app/src/`
(lecture seule), [64](64-ui-panneaux.md) (C21, ligne P=13 et §5),
[66](66-panneau-ui.md) (C23, cadre commun des panneaux),
[68](68-hud-1to1.md) (C27, fiches et ressources du cache),
[65-ui-socle.md](65-ui-socle.md) §2 (inventaire et conventions),
`docs/design/ui-reborn-ecrans.md` §1/§9, cache local `~/iav-cache` en
lecture seule (recettes Python éphémères hors dépôt
`~/tmp/c32/{lang_keys.py,cache_inv.py}`). `research/71-panneau-p13.md`
(C31) **n'existait pas** au moment de cette note : aucune valeur de layout
décodée n'est donc avancée ici, et rien ci-dessous ne doit être recopié
comme position 1:1 tant que C31 n'a pas tranché.

Niveau de confiance : **élevée** = lu dans le code ou une table ; **M** =
association logique ; **B** = piste. Aucun texte `.LANG` n'est recopié :
seuls des **noms de clés** et leur présence/section sont indiqués. Aucun
panneau ne reçoit de coordonnées : les fiches de P=13 viendront du dossier
C31 et de l'asset APK `19` (voir §2.3).

## 1. Faits C21 sur P=13 (à ne pas extrapoler)

Extraits de [64 §2/§3/§4/§5](64-ui-panneaux.md) :

| Fait | Valeur | Confiance |
|---|---|---|
| Identifiant | `P = 13` (`0x0d`), rôle « Boutique (Mainstore) » | élevée |
| Entrée de dispatch | `560a84` (`table 1659640[13]`, adresse Ghidra = vaddr ELF + `0x100000`) | élevée |
| Corps | 250 instructions atteignables, 2 bras de sous-table | élevée (parcours) |
| Ouverture | `497640(ui, 0x0d, 0, 1)` depuis le callback HUD **i=83** (`4945ec`, suffixe `Shop`) | élevée |
| Fermeture | `4bcc38` cas `0x0d` → `552ddc(ui, 0)` (famille boutique, partagé avec P=21/0x15 et P=29/0x1d) | élevée |
| Aperçu article | fonction **hors FDE `61cda4`** : clés/identifiants cités `MessagePlace`, `ani_sloth`, `deco_sign` | élevée (code) / moyenne (contenu) |
| API appelées | `61cda4` (aperçu), `683f84`, `664c70`/`664c94` (états de bouton), `4db290` | élevée |
| Constantes spéciales | P=13 et P=45 passent par le test de masque `55e96c`–`55e98c` (bit 13) et reçoivent `w23=0x0a4cb7ff`, `w24=0x05265c00` avant dispatch (sémantique non interprétée par C21) | élevée (assemblage) / basse (sens) |
| Clés `Mainstore_category_*` | **aucune référence** de la chaîne complète dans le binaire : clé construite ou suffixée à l'exécution ; C21 renvoie aux tables `21_002` et aux appels `6e1844`/`6e17c8` | élevée (absence) / basse (construction exacte) |
| Priorité | 3ᵉ de la file [64 §5], après P=0 et P=12 | décision d'orchestration |

Le même identifiant `0x0d` apparaît dans [30 §3] via `4bcc38` :
`0x0d`/`0x15`/`0x1d` → `552ddc(ui, 0)` — trois panneaux partageant un nettoyage
« famille boutique ». Le HUD dispose aussi de deux boutons `+` (fiches 6/11 de
P=0, C27 §5) qui ouvriraient la boutique par une autre voie (`4945ec` pour
l'action 1).

Faits dérivés utiles, décodés hors C21 mais sourcés :

- **Sons d'ouverture** : `sfx_ui_open` est joué par le callback HUD `4945ec`
  (Shop) — [68 §9](68-hud-1to1.md), élevée pour l'appel, attribué depuis le
  HUD et non depuis le corps de P=13.
- **Chargeurs de ressource** : `6e1844(…)` à `499200` charge la ressource
  « /24 » entrée 4 = sprite `24_004` (C27 §8). Pour P=13, C21 cite les
  appels `6e1844`/`6e17c8` sans en donner les arguments : ce sont des accès
  archives (récupération d'images/fiches) ; le panneau **référence
  probablement une archive de fiches** comme `4a00bc(ui, "/19")` pour
  P=0 ; l'entrée exacte visée est à attendre de C31. **B** pour le lien
  P=13 ↔ asset `19` (chaque panneau y a un bloc indexé [68 §2]) ; **M**
  à confirmer par C31.

## 2. Cadre commun des panneaux décodés (C23/C27), applicable à P=13

Tous relevés sur P=12/P=0 ; P=13 suit le même FDE et le même cadre
([66 §2](66-panneau-ui.md), [68](68-hud-1to1.md)). Ce sont des mécanismes,
pas des valeurs de layout.

### 2.1 Boucle de dessin et fiches

- `55e500(UI, P, …)` parcourt les fiches par **indice croissant** (`i = 0 …
  UI+11b0[P]-1`, table de pointeurs `UI+1190[P]`) et aiguille sur `fiche[0]`
  (i16) : type 1 = sprite/bouton via `54313c` (si `fiche[0x14] != 0`),
  type 2 = élément animé via `5df2ec`, type 4 = autre via `5df108`,
  type 7 = texte/libellé via `55e820` ; C23 cite un unique cas spécial hors
  P=12 : « `P=0x13, i=0x85` découpe via `73f004` » (glScissor), où `0x13` =
  **P=19 en décimal** : ce découpage appartient à la nurserie, PAS à
  P=13 (M, lecture de C23 §2).
- Fondus et glissement d'ouverture : `UI+0x818`/`UI+0x81c` réglés avant la
  boucle ; sommet de pile + `UI+8f4 == 1` → glissement vertical (`Y +=
  hauteurÉcran + hauteurÉcran*t/-300`), `UI+8f4 == 2` → fondu
  (`UI+0x81c = t/DAT_165ba00`), sinon 1.0. Confiance élevée sur le mécanisme,
  durée `DAT_165ba00` **non résolue** (variable d'exécution).
- Boutons : liaison `5e0850(UI, P)` → `6563b4(bouton+0xc0, UI, callback, 0)` ;
  visibilité `4e3c54(UI,P,i)` / masquage `4cbf70(UI,P,i)` écrits dans
  `fiche[0x14]` ; états 3/4 (survol/maintien) via `664c70`/`664c94`, états 5/6
  (relâchement) via `6649bc` — ces deux dernières sont **exactement les API
  citées par C21 pour P=13** (`664c70`/`664c94`).
- Zones tactiles de texte (type 7) : `5f1340(UI,P)` enregistre le rectangle
  `(x + L/2, Y3 + H/2, L, H)` avec le booléen `fiche[0x1c] != 0` et la clé
  `"<P>/<i>"` quand `fiche[0x1a] != 0`.

### 2.2 Format d'une fiche (chargées par `4c135c`)

Voir [68 §3] pour la table complète des offsets (`+0x00` type, `+0x02` id,
`+0x04/+0x06` x/y, `+0x08` k mots, `+0x0a` sprite|largeur, `+0x0c` frame|
hauteur, `+0x0e` animation|état, `+0x10` halo, `+0x12` handlers (bouton si
>0), `+0x14` visible, `+0x16` liaison, `+0x28` variante, `+0x2e` rang
bouton, `+0x38` drapeaux d'échelle). Ces fiches ne sont **pas dans le
binaire** : elles viennent des données de panneau chargées à l'exécution.

### 2.3 Source des fiches : archive AuroraX `19` (M pour P=13)

Pour P=0, C27 a prouvé que les fiches de panneau sont stockées dans l'asset
APK `/19` (113 entrées, bloc par panneau, LZMA1 si tête ≥ `0x7f`, chargeur
`4a00bc`/`4afc18`/`49f9fc`, rejoué par `4c135c`). Aucun fait équivalent
n'existe pour P=13 : C31 devra (a) vérifier si le bloc d'index 13 de `19`
contient bien les fiches de la boutique, (b) sinon retrouver l'archive
référencée par `6e1844`/`6e17c8` dans le corps de P=13. La présomption est
forte car le même chargeur sert tous les panneaux (M).

Conséquence de méthode pour l'implémentation : le client doit lire les
fiches du **cache local** (extraction du bloc P=13), jamais en dur —
exactement la politique du HUD 1:1 (C20/C27) et la règle data-driven
d'AGENTS.md.

### 2.4 Repère logique

Repère logique hauteur **640** (exceptions 768/720 par `743f98`), largeur
logique `W × 640 / H`, conversion `× H/640` sur les deux axes, ancrage à
droite décalé de `largeur_logique − 960` (**M**, C27 §1) — même repère que
P=0/P=12, donc présumé pour P=13 jusqu'à preuve contraire (M).

## 3. Existant client — `ui_shop.rs` et son câblage

Module de 1566 lignes issu de C10 (Boutique, inventaire, collections UI
Reborn), gabarit « pourcentages de la fenêtre + kit `ui_reborn` »
([65 §2](65-ui-socle.md), « écran Reborn à remplacer »). Aucun ratio
ci-dessous n'est une valeur 1:1 : ce sont des constantes client
(`Bounds::percent`),ρούν à remplacer par les fiches C31.

### 3.1 Structure du module (élevée : lecture directe)

| Bloc | Contenu |
|---|---|
| Constantes | `SHOP_PAGE = 6` (3×2), `SHOP_COLUMNS = 3`, `StoreTab::{Inventory, Collections}` avec `toggled()` |
| Layouts | `ShopLayout` (titre, colonne d'onglets à 4 slots + chevrons, panneau central, grille 6 cellules, scrollbar, détail, confirmation), `ShopCardLayout` (nom/miellage art/prix/info/badge), `StoreFrame`, `InventoryLayout` (8 fiches 4×2), `CollectionsLayout` (5 lignes + détail + barre de récompense) |
| Helpers | `scroll_to_show`, `scroll_by`, `unlocked_counter` (compose `MarketUnlocked`), `lock_badge` (`MarketItemUnlockLevel`), `item_description` (`MainItem_World`), `collection_label`, `inventory_items` (tri par nom, depuis `Simulation::stock`), `category_unlocked` (compteur par `shop_category`/`shop_unlock_refusal`) |
| Dessin | `draw_shop` (titre `MessageHUD_Tools_Shop`, soldes `ui_reborn::balances`, onglets défilants + chevrons, grilles de cartes avec `preview()` d'animation d'élément, prix avec séparateur de milliers `shop_price_label`, badge cadenas + niveau, détail localisé, modale de confirmation `MessageCoppa_Confirm`/`MessageCashConfirmYes`/`MessageCashConfirmCancel`), `draw_store_tabs`, `draw_collections` (inventaire avec bouton `MainLottery_Button_Place`, collections avec progression/coche/cadenas/récompense) |
| Infradesign | `preview()` : projection d'animation atlas centrée (proportions préservées, origines négatives), `preview_transform` ; `text_in`/`fit_text`/`hud_label_scale` (troncature), `hovered_state`, `draw_button/check/lock/info/chevron/currency` |
| Debug | ligne `[C10] boutique cat=…` si `debug` (F2) |

### 3.2 Câblage `main.rs` (élevée, lignes relevées le 27/12)

| Emplacement | Rôle |
|---|---|
| `main.rs` l. 1390–1441 `enum Panel` (l. 1407 `Panel::Shop`), `SHOP_CATEGORY_KEYS` (9 entrées), `shop_category_labels`, `shop_category` | catégories et onglets : l'ordre du client = sections `.LANG` 0…8 (§5.2) ; l'affectation onglet-élément est déduite du **préfixe du nom** (`ani_`, `deco_`, `fun_`, `hab_`, `dino_`, `vip`, `spe_`), confiance déclarée **moyenne** dans le code (le champ `category` de `21_002` est un palier 0…90, pas l'onglet) |
| l. 1986/2802 `parse_market_prices(21_002)` | prix effectifs (`price2` sinon `price`, [24 §1.1]) dans `shop_prices` + log E3 |
| l. 3151–3156 états | `shop_labels`, `shop_cat`, `shop_idx`, `shop_scroll`, `shop_detail`, `shop_confirm` (`PurchaseConfirm`, PC-11 : premier appui arme, second achète) |
| l. 1591 `toggle_panel`, l. 1614 `close_panel` | ouverture/fermeture `sfx_ui_open`/`close`/`back`, `panel_fade` |
| l. 3639 molette | `scroll_by` pendant `Panel::Shop` |
| l. 3683 `panel_target(pressed)` + `SHORTCUTS` (`scene_ui` l.411 : `(P, Panel::Shop)`) | raccourci clavier **P** |
| l. 3695 `toggle_panel(target)` | ouverture du panneau |
| l. 3717–3741 `Échap` | annule `shop_confirm`, puis ferme `shop_detail`, sinon autres sous-états, sinon `close_panel`, sinon ouvre `Panel::Help` |
| l. 3782–3870 navigation clavier du panneau | catégorie ±/ligne ± (`scroll_to_show`), bas/haut par catégorie, `I` toggle `shop_detail`, `Entrée` → `confirm_shop_purchase` (PC-11) |
| l. 4817 `Panel::Shop => ui_shop::draw_shop(...)` et l. 4855 `draw_collections` | dessin sous `panel_fade` avec verrou `Rows::new(panel == … && !popup && …)` |
| l. 4910–5006 `Selection::{Category,Row,Info,Buy,TabUp,TabDown,Close,DetailClose,Confirm,Cancel}` | gestion des clics boutique (reset de détail + confirmation au changement) |
| l. 5054/5096 `Panel::Collections` | onglets inventaire/collections, pose d'un objet (`Selection::Place` → `place_inventory_item`) |
| l. 5371 `Panel::Shop` + `controls.enable("confirm", …)` | bouton « Acheter » activé si déblocage + solde |
| l. 5402 exclusion `controls.draw` | Shop/Collections/Quests/Nursery/Vip/Events/Help dessinent leurs propres hitboxes |
| l. 1754 `confirm_shop_purchase` → `attempt_buy` | achat : pose au curseur (`place_cursor`), `event!` journalisés, toast `MessageCoppa_Confirm : <élément>` |
| `scene_ui.rs` l. 111 `HUD_ACTIONS`, l. 132–136 | clic HUD : `MessageHUD_Tools_Shop` → `Screen::Shop` sur l'action 1, mais aussi `hud.coins_plus`, `hud.acorns_plus`, `hud.stuff` → `Screen::Shop` (conventions client à réconcilier avec l'original, cf. §5.2) |
| `scene_ui.rs` l. 52/322 `Controls::read` | retourne `None` pour `Screen::Shop` (le panneau gère ses rows) |
| `scene_ui.rs` l. 491 `(P, Panel::Shop)` | `SHORTCUTS[0]` : la voie `Action::Open(Screen::Shop)` du HUD est convertie en `key()` = `P` puis `panel_target` |

### 3.3 Conforme / provisoire / manquant

**Conforme aux faits existants** (élevée) :
- Ouverture cohérente avec les faits HUD (action 1 Shop, clé
  `MessageHUD_Tools_Shop`) et le raccourci clavier ; sons
  `sfx_ui_open`/`close`/`back`/`select` via
  labels audio ; panneau unique non modal avec fade ; achat en 2 temps.
- Data-driven : prix depuis `21_002` (E1/E3), éléments depuis `21_001`,
  libellés via `.LANG` + `format_lang`, aucune valeur inventée de jeu.
- Déblocage par niveau (`shop_unlock_refusal`, `ProgressionTables`), compteur
  `X/Y Unlocked` composé, badge `MarketItemUnlockLevel`.

**Provisoire (UI Reborn, à remplacer par C31)** :
- tout le **layout en pourcentages** (titre, onglets, panneau, grille, détail,
  confirmation) — aucune fiche originale ;
- l'**affectation onglet ↔ élément par préfixe** (M) et l'**ordre/définition
  des 9 onglets** tiré des clés `.LANG` du client ;
- la **grille 3×2** et la pagination 6 par page (aucune provenance) ;
- la **modal de confirmation** construite sur `MessageCoppa_Confirm` (PC-11,
  gabarit #24) : gabarit de design, pas le flux original ;
- les dessins vectoriels (boutons, cadenas, coche, pastille `i`, devises)
  au lieu des sprites originaux ;
- le repère client 938×522 instancié à `Ui{w:938,h:522}` au lieu du repère
  logique 640 des fiches.

**Manquant / non décodé** :
- le flux d'achat original 1:1 (à attendre de C31 : message, boutons,
  placement automatique ou manuel, sons du panneau) ;
- l'**aperçu article** `61cda4` (comparé au client : un bouton « i » ouvre un
  détail localisé mais pas de preview selon le modèle original inconnu) ;
- la responsabilité de `MessagePlace` (clé présente dans `.LANG`, section 8) ;
- l'interface avec P=90 (IAP, atteignable depuis la boutique selon C21 §5) et
  P=103 (VIP) : aucune cible câblée dans le client.

### 3.4 Tests existants (noms, relevés le 27/12)

Dans `ui_shop.rs` (6) :
`preview_preserves_aspect_and_centers_negative_origins`,
`shop_layout_fits_reference_and_window_sizes`,
`store_layout_fits_reference_and_window_sizes`,
`labels_come_from_lang_without_technical_or_bracket_markers`,
`shop_prices_use_thousands_separator_and_drop_brackets`,
`shop_scroll_keeps_selection_visible_and_clamps`.

Dans `main.rs` (liés direct ou prompts partagés, 6) :
`shop_price_distinguishes_unavailable_from_free`,
`shop_categories_follow_table_keys_and_name_prefixes`,
`fit_text_truncates_to_panel_width`,
`shop_purchase_requires_a_distinct_confirmation`,
`shop_gate_blocks_below_required_level`,
`empty_ground_click_has_no_effect` (PC-06 : aucun achat implicite).

Transverses à préserver : `scene_ui::all_views_reachable_and_actions_bound`
(exige un raccourci pour chaque écran ouvert — touche `P` du Shop),
`hud_action_keys_click_margins_and_keyboard_agree` (HUD_ACTIONS Shop),
`hud_priority_and_back_preserve_focus` (passe par `Panel::Shop`),
`secondary_close_matches_escape`, `rows_select_the_visible_index_…`,
`actions_win_over_the_card_beneath_them`,
`localized_controls_and_hud_numbers`, `lang_format_…`,
`missing_loc_key_uses_generic_localized_label`,
`fade_uses_reborn_render_panel_transition`.

## 4. Cache local (lecture seule) — tables, éléments, sprites

Inventaire fait le 27 décembre 2026 par des scripts Python éphémères hors
`~/tmp/c32/` (`cache_inv.py`, `lang_keys.py`) : lecteurs réutilisant les
schémas `reborn_formats::tables::parse_elements` (21_001) et
`reborn_formats::shop::parse_market_prices` (21_002, layout court). Aucun
fichier du cache n'a été modifié ; aucun contenu binaire ni texte n'est
recopié ici.

### 4.1 Tables `21_0xx`

| Table | Présence | Contenu vérifié | Parseur Rust | Usage boutique |
|---|---|---|---|---|
| `21_002.bin` | présente | **621 enregistrements** (layout court) | `reborn_formats::shop::parse_market_prices` | prix effectif (`price2` sinon `price`), devise (`flags`), palier `category` 0…90 ; déjà lu par le client (`main.rs` l. 1986/2802) — [24 §1.1] |
| `21_001.bin` | présente | **768 éléments** (`name`, `loc_key`, `sprite_id`, `anim`, largeur/hauteur) | `reborn_formats::tables::parse_elements` | catalogue vendu, aperçus animés |
| `21_000…21_030` | les 31 présentes | — | selon parseur | aucune table ne contient de layout d'écran [30 §2] ; C31 jugera si P=13 se sert d'une autre table |

Le champ `category` de `21_002` compte 77 valeurs distinctes (454/621 à 0) :
c'est un **palier de prix ou de niveau**, PAS un index d'onglet (répartition
vérifiée, sémantique moyenne [24 §1.1]). L'affectation onglet par préfixe du
client (`shop_category`) est donc une approximation à retrancher par C31.

### 4.2 Éléments cités par C21 pour l'aperçu `61cda4`

| Élément | `21_001` | `21_002` | `loc_key` | clé loc dans `.LANG` (EN) | sprite → blob | Présent en cache |
|---|---|---|---|---|---|---|
| `ani_sloth` | oui | oui | `ElementName_Ani_Sloth` | oui | 8 → `46_008.bin` (anim 4) | oui (textures/ et meta/) |
| `deco_sign` | oui | oui | `ElementName_Deco_Sign` | oui | 1001 → `66_001.bin` (anim 1) | oui (textures/ et meta/) |

`MessagePlace` est une **clé `.LANG`** (pas un élément) : présente, section 8
(§5.1). Interprétation (M) : l'aperçu `61cda4` dresse une fiche produit avec
mention « Place » (poser), dont `ani_sloth` (un animal) et `deco_sign` (une
décoration) seraient exemples par défaut — à confirmer par C31 sur le
pseudocode de `61cda4`.

### 4.3 Sprites/textures potentiellement liés (noms de fichiers uniquement)

- Les 621 éléments de `21_002` utilisent **28 blobs `NN_MMM.bin`** distincts
  (règle `sprite_archive` : archive `46 + 2×(id/100)`, slot `id % 100`) ;
  archives touchées : 46, 48, 50, 52, 54, 56, 60, 66. 10 blobs sont déjà
  dans `~/iav-cache/{textures,meta}/` ; les 18 autres existent sous la forme
  `NN.pak_MMM.bin` dans `~/iav-extracted/` (le client les résout via
  `find_blob`, `main.rs` l. 411). **Tous les aperçus d'articles sont donc
  disponibles** sans nouvel import (élevée, inventaire du cache).
- L'atlas HUD `24_004` (C27) porte les icônes du HUD, dont la frame 51
  « Shop » (fiche 87 de P=0) et sa variante 318 : hors panneau P=13, utile
  au HUD (traité par C28).
- **Aucun sprite d'interface de la boutique** (fond, onglets, boutons de
  fiche) n'est identifié : C21 ne cite pas d'atlas pour P=13 et les appels
  `6e1844`/`6e17c8` n'ont pas d'argument lisible hors décompilation.
  À attendre de C31 (B).

## 5. Clés `.LANG` liées à la boutique (noms seulement)

Vérifiées par `~/tmp/c32/lang_keys.py` sur `lang/22.pak_000.bin` (anglais)
et `22.pak_001.bin` (français) — 13 784 clés chacun. Présence + section
seulement ; aucun texte.

### 5.1 Clés présentes (EN et FR, sections .LANG)

| Groupe | Clés (section) |
|---|---|
| Onglets boutique (C21 : absentes du binaire → clé construite) | `Mainstore_category_decoration` (0), `…_special` (1), `…_new` (2), `…_animals` (3), `…_fun` (4), `…_social` (5), `…_habitat` (6), `…_holiday` (7), `…_vip` (8) — **9 clés, sections 0…8** |
| Marché | `MarketBuyWithCoins` (13), `MarketBuyWithCash` (15), `MarketBuyWithHearts` (14), `MarketNeedMoreCoins` (3), `MarketNeedMoreCash` (4), `MarketItemUnlockLevel` (2), `MarketItemSoldOut` (7), `MarketUnlocked` (12), `MarketDecoration_Desc_Line2` (1), `MarketBusiness_Desc_Line2` (0), `MarketCollectionReward` (5), `MarketCollectionReward_Reward` (6), `MarketKungFuScratReward` (8), `Marketbonus_collectfever` (9), `MarketHoliday_NotEnoughTokens` (11), `MarketHoliday_TimeLeft` (10) — usage boutique vs autres panneaux : M pour la plupart |
| Ponte/nurserie voisines (M) | `MarketHatch_OneMoreBaby` (16), `…_MoreFamily` (17), `…_OpenNestFill` (18), `…_RetrieveIce` (19), `…_RetrieveDino` (20), `…_RetrieveBoth` (21), `…_BeforeLost` (22) — plutôt P=19 |
| Aperçu `61cda4` | `MessagePlace` (8) |
| Achat / confirmation | `MainMiscBuy` (36), `MessageAcornCost` (681), `MessageCoppa_Confirm` (458), `MessageCashConfirmYes` (6), `MessageCashConfirmCancel` (5), `MessageSell` (9), `MessagePutAway` (7) — les 2 derniers partagés avec P=33 |
| En-têtes déjà utilisés par le client | `MessageHUD_Tools_Shop` (293), `MessageHUD_Tools_Customize` (299), `MessageInventory_Title` (248), `MessageCollection_Title` (249), `MessageCollectionItemLocked` (633) |
| IAP voisines | 78 clés `MessageIAP_*`, `IOS_IAPL_*`, `Android_IAP*` (noms vérifiés, non listés ici) — cibles probables de P=90/P=41, hors P=13 |

### 5.2 Remarques utiles pour C31 et l'implémentation

1. **Sections 0…8 des `Mainstore_category_*`** = l'ordre que le client donne
   à ses onglets (`SHOP_CATEGORY_KEYS`). Association section ↔ onglet affiché : **M**
   (la section est un index de groupe fonctionnel du `.LANG` ; l'ordre réel
   des onglets à l'écran reste à confirmer par C31 ou capture).
2. **Clés absentes** (à ne pas utiliser comme repli) : `MainMiscSell`,
   `MessageCashConfirm` (le client compense avec `MessageCoppa_Confirm` +
   `MessageCashConfirmYes/Cancel`). Aucune autre clé attendue par C21 ne manque.
3. Le compte de clés identique EN/FR (13 784) confirme l'indexation par
   section — même constat que C26 (§3.1 de [67]).

## 6. Écarts existant ↔ cible 1:1, et inconnues dépendantes de C31

| Sujet | Client actuel | Attendu 1:1 (source) | Confiance actuelle |
|---|---|---|---|
| Fiches et positions | Layout client en % | Fiches du bloc P=13 (asset `19` ou autre archive) + repère logique 640 [68 §1/§2] | B sur l'existence du bloc ; tout positionnement attendu de C31 |
| Ouverture | touche `P` + clic HUD (3 zones client) + `toggle_panel` | `497640(ui,0x0d,0,1)` depuis `4945ec`, `sfx_ui_open` [64 §4], [68 §9] | élevée sur le chemin, à vérifier à l'écran |
| Fermeture | `Échap`/`X` → `close_panel` | `4bcc38(ui,0x0d,0)` → `552ddc(ui,0)` (famille 0x0d/0x15/0x1d) | élevée sur l'appel, conditions inconnues |
| Onglets | 9 clés client, 4 slots visibles + chevrons | Nombre/ordre/états d'onglets décodés ; clé construite `Mainstore_category_*` | élevée sur les 9 clés `.LANG` ; inconnu pour le rendu |
| Contenu des onglets | `shop_category` par préfixe | Association produit ↔ onglet décodée (C31) | client M ; cible inconnue |
| Grille d'articles | 3×2 par page | Disposition originale — les panneaux à grille P=35 (16 items) et P=80 (33 items) [64 §3] ne sont pas identifiés ; attendu de C31 | inconnu |
| Aperçu article | détail localisé (bouton « i ») | `61cda4` : `MessagePlace`, `ani_sloth`, `deco_sign` (§1/§4.2) | élevée sur la fonction, contenu à décoder |
| Achat | 2 temps (PC-11) + pose au curseur | Flux original (popup ? pose directe ? sons ?) | inconnu |
| Prix | `item_cost` + `shop_prices` (21_002, `price2` sinon `price`) | idem + devise selon `flags` (0 pièces / 1 alternatif) [24 §1.1] | élevée (table) ; devise M |
| Verrous | `shop_unlock_refusal` (niveau) | `21_002.category` lu comme niveau minimum (`is_available`, code confiance moyenne) | M |
| Sprites UI | dessins vectoriels `ui_reborn` | Atlas original à identifier | B |
| Textes | clés `.LANG` via `format_lang` | mêmes clés + éventuelles oubliées (§5) | élevée |

**À vérifier à l'écran** (derrière C31, en jeu ou captures hors dépôt) :
ordre des onglets vs sections 0…8 ; pagination et sens de défilement des
articles ; comportement du bouton d'achat (entre confirmation et pose au sol) ;
compteur `X/Y Unlocked` sous l'onglet (captures #6/#8/#9 de R12) ; états
appuyé des boutons d'onglet (`664c70`/`664c94`) ; sons du panneau ; lien
vers IAP/VIP ; la barre de soldes du panneau montre **3 devises** (pièces,
glands, cœurs — captures #6–#9 R12), alors que le client n'en dessine que
2 (`ui_reborn::balances`).

## 7. Recommandation d'implémentation (aucun code modifié ici)

### 7.1 Module et stratégie

Suivre la convention C22 ([65 §1]) : **un panneau décodé = un module**. Deux
options pour P=13 :

1. **Transformer `ui_shop.rs` en module `P=13`** (recommandé) : garder le nom
   et les points de câblage (`Panel::Shop`, `ui_shop::draw_shop`,
   `Selection::*` déjà exhaustifs dans `main.rs`), remplacer les layouts
   pourcentages par les fiches C31 (repère logique 640), et extraire au fil
   de l'eau les sous-écrans non-P13 :
   - `StoreTab::Inventory` → panneau P=21 (0x15) quand il sera décodé ;
   - `StoreTab::Collections` + `CollectionCardLayout` → panneau P=30 (0x1e) ;
   - `draw_store_tabs`/`StoreFrame` sont communs aux trois — les maintenir
     dans un helper partagé plutôt que dupliqué.
   Avantage : aucune réécriture de câblage `main.rs` (l'objet du conflit
   éventuel avec C28), les tests d'interactions restent valables.
2. **Créer `ui_store.rs` neuf** et déconnecter l'écran Reborn : plus propre
   théoriquement (parallèle à `ui_menu.rs` pour P=12) mais double le travail
   de câblage `main.rs`/`scene_ui.rs` et multiplie les conflits avec C28/C5.

Recommandation = option 1, avec à la reprise de C31 : un fichier de fiches
extrait une fois (bloc P=13) consommé par un lecteur de type
`reborn_formats` (ou JSON intermédiaire dans le cache local), exactement
comme le HUD (C20/C27).

### 7.2 Découpage en lots

| Lot | Contenu | Fichiers | Dépend de |
|---|---|---|---|
| L1 — Données | extraction bloc P=13 hors dépôt, lecteur de fiches + tests du lecteur | `reborn-formats` ou outil Python + `~/iav-cache` | C31 (fiches, atlas) |
| L2 — Layout/dessin | structure `ShopPanel` (repère 640), dessin des fiches (sprites de l'atlas identifié par C31), onglets, grille, aperçu `61cda4` (identifiants cités par C21 : `MessagePlace`, `ani_sloth`, `deco_sign`) | `ui_shop.rs` | L1 |
| L3 — Interaction | ouverture/fermeture (`sfx_ui_open`, conditions `4bcc38`), onglets (clés construites `Mainstore_category_*` si C31 le confirme), défilement, achat selon le flux décodé, états de bouton (`664c70`/`664c94`) | `ui_shop.rs` + câblage `main.rs` minimal (soumis à revue intégrateur, [65 §1.6]) | L2 + C31 |
| L4 — Textes & tests | clés manquantes, tests ciblés (§7.4), vérification 938×522 et 1280×720, captures hors dépôt | `ui_shop.rs` | L3 |

Ordre par rapport aux autres tâches : après intégration de **C28** (HUD 1:1
réécrit les ouvertures) et de **C31** (le dossier). C32 (cette préparation)
ne bloque rien.

### 7.3 Risques de conflit et vigilances

| Risque | Détail | Parade |
|---|---|---|
| `main.rs` partagé avec C28 (ui_hud 1:1) | les points l. 3683 `panel_target`, l. 4682–4700 HUD hover, l. 4817 dessin, l. 5402 exclusion | lot L3 ne touche `main.rs` qu'après intégration C28 ; sinon un commit ciblé `ui_shop.rs` seul, câblage soumis à l'intégrateur |
| touche `P` du Shop | `(P, Panel::Shop)` dans `SHORTCUTS` peut entrer en conflit si C5/C28 ou la tâche P=13 attribuent `P` ailleurs | trancher après C28 (C23 a constaté que `Échap` n'ouvre pas P=12) |
| test `all_views_reachable_and_actions_bound` | donne le raccourci pour chaque écran — tout changement de `Panel::Shop` de la chaîne `Open(Screen::Shop)` → `P` est fragile | garder ce couplage ou étendre le test ; le signaler dans la note de transmission |
| 3 zones HUD client pointent Shop (`coins_plus`, `acorns_plus`, `stuff`) | dans l'original, seul le bouton Shop de la colonne d'action (et les `+` de devise ?) ouvre P=13 | réduire après C28/captures (M) ; ne pas amener un 4ᵉ déclencheur sans donnée |
| `Screen::Shop` est aussi la cible des boutons du menu Aide client | réorganisation C24/P=12 pourrait déplacer ces liens | cohérence à valider au passage de C24/C28 uniquement |
| repère 640 vs fenêtres non 16:9 | ancrage à droite `Δ = largeur_logique − 960` (M, C27 §1) | vérifier P=13 avec les mêmes résolutions que C27, à document dans le lot L2 |
| clé construite `Mainstore_category_*` | aucune référence binaire : méthode exacte inconnue (concat, table, index ?) | attendre C31 ; ne pas inventer un autre mapping onglet |
| contenu propriétaire | fiches et atlas restent au cache local ; ne committer ni PNG ni `.LANG` ni dump | respecter `.gitignore`/`guard.py`, sorties brutes dans `~/tmp/c32/` |

### 7.4 Tests ciblés à écrire (proposition)

1. **Lecteur de fiches P=13** : nombre de fiches attendu de C31, champs
   `type/x/y/L/H/anim/visibilité/handlers` décodés sans cache (fixtures
   générées, sans données originales) ; échec propre si l'archive manque.
2. **Conversion repère** : `x_px = x_log × H/640` (et l'ancrage à droite si
   prouvé par C31) — tests aux résolutions 938×522 et 1280×720.
3. **Onglets** : présence des 9 clés `Mainstore_category_*` + sections 0…8
   (fixture `.LANG` synthétique, jamais le vrai fichier) ; ordre/défaut
   du repli anglais seulement si clé absente.
4. **Prix et devises** : prix effectif `price2` sinon `price`, devise par
   `flags`, séparateur de milliers, masquage des prix sans donnée —
   déjà couverts par les tests `shop_price_*` existants, à conserver.
5. **Interaction** : achat en deux temps (PC-11) reste testable sans cache
   (`shop_purchase_requires_a_distinct_confirmation`) ; adapter au flux C31
   si différent.
6. **Clés** : relire `labels_come_from_lang_without_technical_or_bracket_markers`
   (fixtures synthétiques : aucune propagation de texte original).
7. **Sons** : jeux de labels `sfx_ui_{open,close,back,select}` attendus par
   état (M, aligné C23/C27), test de type `audio_labels_cover_panel_states`.

### 7.5 Piste de répartition pour le prochain agent

- **Avant la réprise** : attendre l'intégration C31 (`research/71-panneau
-p13.md`) et C28 (HUD 1:1). Relire cette note + [67] (méthode déjà
validée pour P=12) et [66] (cadre commun).
- **Première passe** : extraire le bloc P=13 hors dépôt (`~/tmp/c32/` ou
`~/iav-reverse/`), produire un dump de fiches comparable à
`/home/yatomi/tmp/c27/p0_records.txt`, puis implémenter L1.
- **Toujours** : un seul lot intégré à la fois, commits courts,
`bash tools/agent.sh env ./dev agent check` avant remise.

## 8. Tableau de correspondance écran actuel → éléments décodés attendus

| Élément actuel (C10) | Fait C21/source | Attendu pour l'implémentation (fourni par C31) | Confiance actuelle |
|---|---|---|---|
| `Panel::Shop` ouvert via touche `P`/clic HUD | P=13, `497640(ui,0x0d)` depuis HUD i=83 (`4945ec`) | même unique chemin + `sfx_ui_open` | élevée sur l'ID ; le reste à vérifier à l'écran |
| Titre `MessageHUD_Tools_Shop` en haut gauche | non cité par C21 pour P=13 | fiche texte du panneau (clé réelle) | client R12 ; original à voir |
| Colonne d'onglets à 4 slots + chevrons | 2 bras de sous-table [64 §3] | liste réelle d'onglets et états (masquage `4cbf70` si applicable) | inconnu |
| 9 onglets = sections `.LANG` 0…8 | clé construite `Mainstore_category_*` (§1, §5.2) | méthode de construction et ordre réel | M sur la présence en section ; B sur la construction |
| Grille 3×2 + scrollbar | corps 250 instructions, sous-tables à résoudre | fiches d'articles réelles (pagination, taille de cellule) | inconnu |
| Cartes article (nom/aperçu/prix/badge/info) | aperçu hors FDE `61cda4` (`MessagePlace`, `ani_sloth`, `deco_sign`) | modèle de fiche article + contenu `61cda4` | élevée sur l'existence de la fonction ; contenu à décoder |
| Prix = `item_cost` ou `shop_prices` (21_002) | `21_002` présent, 621 records (§4.1) | même table + devise (`flags`) + palier (`category`) | élevée (table) |
| Badge cadenas `MarketItemUnlockLevel` | `21_002.category` palier (M) | lecture originale du verrouillage | M |
| Modale confirmation `MessageCoppa_Confirm` (PC-11) | non citée pour P=13 (achat confirmé en jeu) | flux d'achat original (chemins 5 et 6 du corps) | inconnu |
| Détail bouton « i » + `MainItem_World` | — | présence/rôle dans P=13 (textes cliquables `5f1340` [66 §8]) | B |
| `Échap` → fermeture, X rouge | `4bcc38(ui,0x0d,0)` → `552ddc(ui,0)` | conditions de ce cas + retour pile | élevée sur l'appel |
| Debug `[C10] boutique cat=…` (F2) | hors 1:1 | supprimer ou rendre invisible d'après la règle client (« hors 1:1 » note C22) | décision client |
| Soldes `ui_reborn::balances` (2 devises) | captures #6–#9 : 3 devises (pièces/glands/cœurs) | barre de soldes du panneau original (sprites exacts) | M (captures), sprites B |

