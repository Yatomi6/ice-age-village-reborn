# Libellés `.LANG` de l'UI Reborn (R13, complété R18)

Relevé du 26 décembre 2026 (tâche R13, branche `agent/libelles-ui-reborn`),
**complété le 26 décembre 2026 (tâche R18, branche
`agent/libelles-ui-complets`)** avec les clés que le code client utilise
réellement (audit R17, [`ui-reborn-audit-langues.md`](ui-reborn-audit-langues.md)
§5).

Ce document inventorie, écran par écran, les clés de localisation `.LANG`
nécessaires à l'UI Reborn. Les gabarits visuels sont dans
[`ui-reborn.md`](ui-reborn.md) et les captures de référence dans
[`inventaire-captures.md`](inventaire-captures.md). **Aucune valeur de
gameplay** et **aucune clé inventée** : chaque clé listée est vérifiée dans
les blobs du cache local par `tools/ui_reborn_labels.py`.

> **Règle de contenu (R18)** : aucun texte `.LANG` du jeu original n'est
> recopié dans le dépôt, seules les clés et leur provenance figurent ici.
> Les lignes ajoutées en R18 portent donc `—` dans les colonnes EN/FR ; le
> texte reste dans le cache local hors dépôt (§1).

## 1. Sources, méthode et confiance

| Élément | Valeur | Provenance | Confiance |
|---|---|---|---|
| Blobs `.LANG` | `22.pak_000.bin` (EN), `22.pak_001.bin` (FR) | cache local hors dépôt `~/iav-cache/lang/` (lecture seule) | élevée (lecture directe) |
| Entrées par blob | 13784 (EN) / 13784 (FR) | décompte du parseur | élevée |
| Textes vides | 1414 (EN) / 1413 (FR) | décompte du parseur | élevée |
| Doublons de clés | 0 (EN) / 0 (FR) | décompte du parseur | élevée |
| Format `.LANG` | enregistrements `u16 id_len` + clé + `u16 text_len` + texte UTF-8 + `u32 section`, terminateur `00 00 00 1c` | `tools/lang_extract.py`, `research/02-assets-formats.md` | élevée |
| Outil d'inventaire | `tools/ui_reborn_labels.py` (stdlib uniquement) | ce dépôt | élevée (testé) |
| Rattachement clé → écran | déduit du libellé et des captures (R13), puis confronté à la fonction Rust englobante (audit R17, `tools/audit_ui_lang.py`) | ce document + code client `crates/reborn-app/src/*.rs` | élevée pour les 64 clés utilisées par le code, moyenne pour les autres |
| Couverture des écrans | 12 écrans, 320 clés (303 en R13 + 17 clés du code) | sortie de l'outil | élevée |

Conventions du document :

- **Provenance** : `22.pak_000 / 001` = clé trouvée avec un texte non vide
  dans les deux blobs ; `à confirmer` = clé absente d'un blob ou des deux.
- Les libellés recopiés en R13 sont **courts** (≤ 70 caractères, nécessaire
  pour identifier la clé) ; les textes plus longs restent dans le cache local
  et ne sont pas reproduits ici. Les lignes ajoutées en R18 ne recopient
  **aucun** texte `.LANG` (colonnes EN/FR à `—`). La sortie complète de
  l'outil (Markdown/JSON) reste locale et ne doit jamais être committée
  (textes du jeu original).
- Les sous-titres de section donnent les captures de
  [`inventaire-captures.md`](inventaire-captures.md) concernées.

## 2. Synthèse

- **12 écrans**, **320 clés** listées ;
  **320 présentes et non vides** en anglais et en français,
  **0 problème** (clé absente ou texte vide).
- Les 17 clés ajoutées en R18 sont celles que le client utilise et qui
  manquaient à l'inventaire R13 (voir §5 et §2.1). Le nombre de clés
  **encore inutilisées** par le code reste **256** (§4) : elles préparent les
  écrans C5–C7 et C12–C16 et ne sont **pas** supprimées.
- État après complétion (audit R18 sur le cache local, sortie hors dépôt) :
  le catalogue de `tools/ui_reborn_labels.py` couvre les 64 clés distinctes
  relevées dans le code (`used_not_listed` = 0).
- Vérification : `bash tools/agent.sh env python3 tools/ui_reborn_labels.py --strict`
  sort en code 0 sur le cache local (aucune clé manquante ni vide).
- Les textes vides des blobs sont concentrés hors UI : `Quest_Hint_*` (554
  en EN) et les familles `Quest2_*` / `Quest3_*` (quêtes non localisées).
  Aucune clé de cet inventaire n'est vide.
- Le vocabulaire localisé existe pour tous les écrans capturés ; les seuls
  libellés sans clé dédiée sont des **compteurs composés** (voir §4).

Répartition des clés par écran (état R18) :

| Écran | Identifiant outil | Clés | OK | Absentes | Vides | Utilisées par le code | À venir |
|---|---|---|---|---|---|---|---|
| HUD village | `hud_village` | 29 | 29 | 0 | 0 | 6 | 23 |
| Boutique (STUFF) | `boutique` | 29 | 29 | 0 | 0 | 14 | 15 |
| Inventaire | `inventaire` | 12 | 12 | 0 | 0 | 3 | 9 |
| Collections | `collections` | 13 | 13 | 0 | 0 | 8 | 5 |
| Nurserie | `nurserie` | 38 | 38 | 0 | 0 | 16 | 22 |
| Carte du monde / social | `carte_social` | 29 | 29 | 0 | 0 | 1 | 28 |
| Mini-jeux | `mini_jeux` | 31 | 31 | 0 | 0 | 0 | 31 |
| Pause / options | `pause_options` | 37 | 37 | 0 | 0 | 5 | 32 |
| VIP / achats en argent réel | `vip_iap` | 49 | 49 | 0 | 0 | 1 | 48 |
| Statut du village / dialogue | `statut_dialogue` | 46 | 46 | 0 | 0 | 3 | 43 |
| Écran titre / chargement | `titre_chargement` | 4 | 4 | 0 | 0 | 4 | 0 |
| Navigation et libellés génériques | `navigation` | 3 | 3 | 0 | 0 | 3 | 0 |
| **Total** | — | **320** | **320** | **0** | **0** | **64** | **256** |

### 2.1 Clés ajoutées en R18 (écart avec l'audit R17)

17 clés sont **utilisées par le code** et manquaient à l'inventaire R13
(audit R17 §5 : 16 clés, plus `MessageOpenNest` apparue avec C11 nurserie).
Elles existent déjà dans les blobs du cache local (statut `ok` en EN et FR) :
le vocabulaire n'est pas étendu, seule la spécification est complétée.

| Clé | Écran retenu | Code (fonction Rust) | Provenance |
|---|---|---|---|
| `Achievement_Popup_Complete` | `hud_village` | `ui_reborn::draw_hud` (tuile d'action), `main::draw_completion` (popup succès) | `22.pak_000 / 001` + code |
| `MainButtonPrevious` | `navigation` | `scene_ui::caption` (commandes `prev` / `left`) | `22.pak_000 / 001` + code |
| `MainContinue` | `titre_chargement` | `scene_ui::intro` (`Screen::Title`) | `22.pak_000 / 001` + code |
| `MainHelp_Button_Back` | `navigation` | `scene_ui::caption` (`Action::Back` hors `Help`) | `22.pak_000 / 001` + code |
| `MainHelp_Resources_Coins_Title` | `boutique` | `main::lang_icon_key` (`\[22]`), `main::quest_detail` | `22.pak_000 / 001` + code |
| `MainHelp_Resources_Cash_Title` | `boutique` | `main::lang_icon_key` (`\[29]`), `main::draw_completion` | `22.pak_000 / 001` + code |
| `MainHelp_Resources_Reputation_Title` | `boutique` | `main::lang_icon_key` (`\[50]`) | `22.pak_000 / 001` + code |
| `MainMiscLoading` | `titre_chargement` | `main::main` (écran de chargement) | `22.pak_000 / 001` + code |
| `MainMiscTapToCont` | `titre_chargement` | `scene_ui::intro` / `main::main` | `22.pak_000 / 001` + code |
| `MainSounds` | `pause_options` | `scene_ui::caption` (`Options`/`mute`), `scene_ui::draw_page` | `22.pak_000 / 001` + code |
| `MessageCollectionItemLocked` | `collections` | `main::main` (confirmation de collection), `ui_shop::draw_shop` (catégorie vide) | `22.pak_000 / 001` + code |
| `MessageCollection_Title` | `collections` | `scene_ui::caption`, `ui_reborn::draw_hud`, `ui_shop::draw_store_tabs` | `22.pak_000 / 001` + code |
| `MessageCoppa_Confirm` | `boutique` | `main::confirm_shop_purchase`, `ui_shop::draw_shop` | `22.pak_000 / 001` + code |
| `MessageOpenNest` | `nurserie` | `ui_nursery::stage_key` (nid libre) | `22.pak_000 / 001` + code |
| `MessageQuestionMark` | `navigation` | `main::missing_name_label`, `ui_shop::collection_label` | `22.pak_000 / 001` + code |
| `Quest_Reward` | `statut_dialogue` | `main::quest_detail` | `22.pak_000 / 001` + code |
| `SNS_Game_Title` | `titre_chargement` | `main::main` (écran titre) | `22.pak_000 / 001` + code |

### 2.2 Rattachements d'écran corrigés en R18

Le code client montre un autre écran que la déduction R13 :

| Clé | R13 | R18 | Preuve (code) |
|---|---|---|---|
| `MainHelp_Resources_Coins_Title` | `pause_options` (déduit du préfixe `MainHelp_`) | `boutique` | `main::lang_icon_key` / `main::quest_detail` : libellé de ressource substitué à l'icône `\[22]` dans les prix et les récompenses |
| `MainHelp_Resources_Cash_Title` | `pause_options` | `boutique` | idem, icône `\[29]` (glands) |
| `MainHelp_Resources_Reputation_Title` | `pause_options` | `boutique` | idem, icône `\[50]` (cœurs) |
| `MessageContextButtonBabyReady` | `hud_village` | `nurserie` | `ui_nursery::stage_key` (stade du nid) |
| `MessageContextButtonBabyBreedInProg` | `hud_village` | `nurserie` | `ui_nursery::stage_key` (stade du nid) |

Notes de rattachement conservées sans changement : `MainItem_World` reste
classé `inventaire` (description d'objet), mais `ui_shop::item_description`
l'utilise aussi dans la fiche boutique ; `MarketCollectionReward_Reward`
reste classé `collections` et sert aussi au détail d'un nid
(`ui_nursery::draw_detail`).

## 3. Inventaire par écran

Chaque tableau donne la clé `.LANG`, le libellé anglais et français quand
il est court, et la provenance. Les familles de clés agrégées (préfixes)
sont comptées sur le blob anglais complet : elles servent de repère pour
savoir ce qui existe autour de l'écran, sans être rattachées clé par clé.

### 3.1 HUD village (`hud_village`)

Captures : #1, #2, #3, #5, #21, #26.

Barre supérieure, colonne latérale, tiroir de filtre et popup de contexte.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `MessageHUD_Name` | Ice Age Village | L'Âge de Glace | `22.pak_000 / 001` |
| `MessageHUD_Quest` | GOALS | OBJECTIFS | `22.pak_000 / 001` |
| `MessageHUD_Tools` | STUFF | MENU | `22.pak_000 / 001` |
| `MessageHUD_Tools_Shop` | SHOP | BOUTIQUE | `22.pak_000 / 001` |
| `MessageHUD_Tools_Breeding` | NURSERY | NURSERIE | `22.pak_000 / 001` |
| `MessageHUD_Tools_Collection` | COLLECTION | COLLECTION | `22.pak_000 / 001` |
| `MessageHUD_Tools_Social` | FRIENDS | AMIS | `22.pak_000 / 001` |
| `MessageHUD_Tools_IGP` | Games | Jeux | `22.pak_000 / 001` |
| `MessageHUD_Tools_Customize` | Customize | Boutique | `22.pak_000 / 001` |
| `MessageHUD_Tools_Menu` | OPTIONS | OPTIONS | `22.pak_000 / 001` |
| `MessageHUD_Notification_New_Message` | New Message! | Nouveau message ! | `22.pak_000 / 001` |
| `MessageHUD_Notification_New_Neighbor` | New Neighbor! | Nouveau voisin ! | `22.pak_000 / 001` |
| `MainCollectButton` | Collect | Récupère des | `22.pak_000 / 001` |
| `MainCollect_From_All` | Collect from all | Récupère tout | `22.pak_000 / 001` |
| `MainRushCollectTimer` | Rush | Accélérer | `22.pak_000 / 001` |
| `MainRushAll` | Rush All | Accélérer tout | `22.pak_000 / 001` |
| `MainConfirmPayToSkip` | Would you like to pay %s to collect %s instantly? | Veux-tu dépenser %s pour obtenir %s instantanément ? | `22.pak_000 / 001` |
| `MainLostBaby_FindNow` | Find Now\n\[29]%d | Trouver\n\[29]%d | `22.pak_000 / 001` |
| `MessageContextButtonMove` | Move | Déplacer | `22.pak_000 / 001` |
| `MessageContextButtonPutAway` | Put Away | Enlever | `22.pak_000 / 001` |
| `MessageContextButtonBuy` | Get Companion | Trouver amie | `22.pak_000 / 001` |
| `MessageContextButtonCollection` | Collection | Collection | `22.pak_000 / 001` |
| `MessageContextButtonChangeHabitat` | Change Habitat | Changer d'habitat | `22.pak_000 / 001` |
| `MessageContextButtonBabyRecover` | Recover Baby | Récupérer bébé | `22.pak_000 / 001` |
| `MessageContextButtonMinigameKungFuScrat` | Play game! | Jouer ! | `22.pak_000 / 001` |
| `MessageContextButtonPlayMovie` | Play movies! | Regarde les films ! | `22.pak_000 / 001` |
| `MessageContextButtonComplete` | Baby: | Bébé : | `22.pak_000 / 001` |
| `MessageContextButtonTimer` | \[183]%s | \[183]%s | `22.pak_000 / 001` |
| `Achievement_Popup_Complete` | — | — | `22.pak_000 / 001` · code : `ui_reborn::draw_hud` (tuile d'action), `main::draw_completion` |

Familles disponibles dans le blob : `MessageHUD_` (12 clés EN, 0 absentes en FR, 0 vides en EN) ; `MessageContextButton` (12 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.2 Boutique (STUFF) (`boutique`)

Captures : #6, #7, #8, #9.

Onglets de catégories, prix, états verrouillé/soldé, extensions de terrain.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `Mainstore_category_new` | New | Nouveautés | `22.pak_000 / 001` |
| `Mainstore_category_animals` | Animals | Animaux | `22.pak_000 / 001` |
| `Mainstore_category_fun` | Fun Stuff | Attractions | `22.pak_000 / 001` |
| `Mainstore_category_decoration` | Decorations | Décorations | `22.pak_000 / 001` |
| `Mainstore_category_habitat` | Habitats | Habitats | `22.pak_000 / 001` |
| `Mainstore_category_holiday` | Soccer | Football | `22.pak_000 / 001` |
| `Mainstore_category_social` | Friends | Amis | `22.pak_000 / 001` |
| `Mainstore_category_special` | Special | Spécial | `22.pak_000 / 001` |
| `Mainstore_category_vip` | VIP | VIP | `22.pak_000 / 001` |
| `MarketBuyWithCoins` | Buy with \[22] | Acheter avec \[22] | `22.pak_000 / 001` |
| `MarketBuyWithCash` | Buy with \[29] | Acheter avec \[29] | `22.pak_000 / 001` |
| `MarketBuyWithHearts` | Buy with \[50] | Acheter avec \[50] | `22.pak_000 / 001` |
| `MarketNeedMoreCoins` | Need more \[22] | Plus de \[22] | `22.pak_000 / 001` |
| `MarketNeedMoreCash` | Need more \[29] | Plus de \[29] | `22.pak_000 / 001` |
| `MarketUnlocked` | Unlocked | débloqué(s) | `22.pak_000 / 001` |
| `MarketItemUnlockLevel` | Level %i | Niveau %i | `22.pak_000 / 001` |
| `MarketItemSoldOut` | Already Built | Déja construit | `22.pak_000 / 001` |
| `MarketDecoration_Desc_Line2` | BONUS +%s%% | BONUS + %s %% | `22.pak_000 / 001` |
| `MarketBusiness_Desc_Line2` | \[22]+%s/%s | \[22]+%s/%s | `22.pak_000 / 001` |
| `MarketHoliday_NotEnoughTokens` | Collect more %s to purchase this item! | Récupère plus de %s pour acheter cet item ! | `22.pak_000 / 001` |
| `MarketHoliday_TimeLeft` | %s items will be gone in %s! | Les items %s disparaîtront dans %s ! | `22.pak_000 / 001` |
| `MessageSocialCurrency_NeedMore` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MainMiscBuy` | Buy | Acheter | `22.pak_000 / 001` |
| `MessageLandExpansionConfirm` | Would you like to purchase this land expansion? | Acheter cet agrandissement ? | `22.pak_000 / 001` |
| `MainLand_Expansion_Confirmation` | Would you like to purchase this land expansion for %d \[29]? | Acheter cet agrandissement pour %d \[29] ? | `22.pak_000 / 001` |
| `MainHelp_Resources_Coins_Title` | — | — | `22.pak_000 / 001` · code : `main::lang_icon_key` (icône `\[22]`), `main::quest_detail` |
| `MainHelp_Resources_Cash_Title` | — | — | `22.pak_000 / 001` · code : `main::lang_icon_key` (icône `\[29]`), `main::draw_completion` |
| `MainHelp_Resources_Reputation_Title` | — | — | `22.pak_000 / 001` · code : `main::lang_icon_key` (icône `\[50]`) |
| `MessageCoppa_Confirm` | — | — | `22.pak_000 / 001` · code : `main::confirm_shop_purchase`, `ui_shop::draw_shop` |

Ces trois libellés de ressource sont des **corrections de rattachement** : R13 les
rangeait dans `pause_options` par leur préfixe `MainHelp_`, le code les utilise
comme libellés de devise (pièces, glands, cœurs) dans les prix et les
récompenses.

Familles disponibles dans le blob : `Mainstore_category_` (9 clés EN, 0 absentes en FR, 0 vides en EN) ; `Market` (23 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.3 Inventaire (`inventaire`)

Captures : #15.

Titre d'onglet, pose d'objet, vente, cadeaux reçus dans l'inventaire.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `MessageInventory_Title` | INVENTORY | INVENTAIRE | `22.pak_000 / 001` |
| `MessageGoto_Inventory` | Go to Inventory | Va dans l'inventaire ! | `22.pak_000 / 001` |
| `MainLottery_Button_Place` | Place | Place | `22.pak_000 / 001` |
| `MessageSell` | Sell | Vendre | `22.pak_000 / 001` |
| `MessageSellItemConfirm` | Are you sure you want to sell this item for %d coins? | Vendre cet item pour %d pièces ? | `22.pak_000 / 001` |
| `MainItem_World` | This is a(n) %s item. | Ceci est un item : %s | `22.pak_000 / 001` |
| `MainHolidayGift_InboxMessageInventory` | %s has left you a surprise in your inventory! | %s t'a laissé une surprise dans ton inventaire ! | `22.pak_000 / 001` |
| `MainHolidayGift_NotEnoughSpace` | There isn't enough space in the village to place this gift. | Il n'y a pas assez d'espace dans ton village pour placer ce cadeau. | `22.pak_000 / 001` |
| `MainHolidayGift_PlaceGiftHint` | Placing this gift will give your friend: %s. You will get: %s! | Placer ce cadeau offrira à ton ami : %s, et tu obtiendras : %s ! | `22.pak_000 / 001` |
| `MainHolidayGift_PlaceGiftRewardPopup` | Congratulations! You got: %s | Félicitations, tu obtiens : %s | `22.pak_000 / 001` |
| `MessageCashConfirmYes` | Yes | Oui | `22.pak_000 / 001` |
| `MessageCashConfirmCancel` | Not Now | Plus tard | `22.pak_000 / 001` |

Familles disponibles dans le blob : `MainHolidayGift_` (7 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.4 Collections (`collections`)

Captures : #16.

Onglet COLLECTIONS, récompenses et popup de collection terminée.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `Collection_Collect_01_Name` | Starter Pack | Pack de débutant | `22.pak_000 / 001` |
| `Collection_Collect_01_Desc` | Everybody's gotta start somewhere! | Faut bien commencer quelque part ! | `22.pak_000 / 001` |
| `Collection_Collect_02_Name` | Chomp Chomp | Scrounch scrounch | `22.pak_000 / 001` |
| `Collection_Collect_02_Desc` | For all you chewers out there! | Pour tous les petits mastiqueurs ! | `22.pak_000 / 001` |
| `MarketCollectionReward` | Collection Reward | Récomp. collection | `22.pak_000 / 001` |
| `MarketCollectionReward_Reward` | Reward | Récompense | `22.pak_000 / 001` |
| `MessageCollectionComplete_Title` | CONGRATULATIONS! | FÉLICITATIONS ! | `22.pak_000 / 001` |
| `MessageCollectionComplete_Desc` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageCollectionComplete_Reward` | REWARDS! | RÉCOMPENSES ! | `22.pak_000 / 001` |
| `MessageCollectionComplete_Button_OK` | OK | OK | `22.pak_000 / 001` |
| `MessageCollectionComplete_Button_Share` | SHARE | PARTAGER | `22.pak_000 / 001` |
| `MessageCollection_Title` | — | — | `22.pak_000 / 001` · code : `scene_ui::caption`, `ui_reborn::draw_hud`, `ui_shop::draw_store_tabs` |
| `MessageCollectionItemLocked` | — | — | `22.pak_000 / 001` · code : `main::main` (confirmation), `ui_shop::draw_shop` (catégorie vide) |

Familles disponibles dans le blob : `Collection_Collect_` (80 clés EN, 0 absentes en FR, 0 vides en EN) ; `MessageCollectionComplete_` (5 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.5 Nurserie (`nurserie`)

Captures : #10, #11, #12, #13.

Nids, compteurs de familles, minuteries, éclosion, bébés perdus.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `MessageBreedingMenu_Title` | NURSERY | NURSERIE | `22.pak_000 / 001` |
| `MessageBreedingMenu_Button_Breed` | Get a Baby | Obtenir un bébé | `22.pak_000 / 001` |
| `MessageBreedingMenu_Button_Place` | Get a Baby | Obtenir un bébé | `22.pak_000 / 001` |
| `MessageBreedingMenu_Button_Unlock` | Unlock | Débloquer | `22.pak_000 / 001` |
| `MessageBreedingMenu_Button_Heal` | Find Baby | Trouver bébé | `22.pak_000 / 001` |
| `MessageBreedingMenu_Info1` | Families Completed | Famille(s) complète(s) | `22.pak_000 / 001` |
| `MessageBreedingMenu_Info2` | Families Available | Famille(s) disponible(s) | `22.pak_000 / 001` |
| `MessageBreedingMenu_Families` | Families Completed: %i | %i famille(s) complète(s) | `22.pak_000 / 001` |
| `MessageBreedingMenu_Available` | Families Available: %i | %i famille(s) disponible(s) | `22.pak_000 / 001` |
| `MessageBreedingMenu_UntilRdy` | %s until ready | prêt dans %s | `22.pak_000 / 001` |
| `MessageBreedingMenu_TimeTilSick` | %s before leaving | %s avant départ | `22.pak_000 / 001` |
| `MessageBreedingMenu_Instant` | Instant Finish | Finir vite | `22.pak_000 / 001` |
| `MessageBreedingMenu_AskInstant` | Do you want your baby right away? Only %d \[29]! | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_Unlock1` | Would you like to unlock this nest? | Veux-tu débloquer ce nid ? | `22.pak_000 / 001` |
| `MessageBreedingMenu_Unlock2` | Would you like to unlock this nest for %d\[29]? | Veux-tu débloquer ce nid pour %d\[29] ? | `22.pak_000 / 001` |
| `MessageBreedingMenu_Abandon` | Do you really want to abandon this baby? | Abandonner ce bébé ? | `22.pak_000 / 001` |
| `MessageBreedingMenu_Full` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_Full2` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_NoFamilies` | There are no families available right now who can take in a baby. | Aucune famille n'est disponible actuellement pour élever un bébé. | `22.pak_000 / 001` |
| `MessageBreedingMenu_NoFamily` | There is no family available to care for this baby! | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_NoRoom` | There's no room for this baby! How did this happen? | Il n'y a pas de place pour ce bébé ! Comment ça se fait ? | `22.pak_000 / 001` |
| `MessageBreedingMenu_NeedAdult` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_Desc` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_GotSick` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_GotSick2` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_EggHatching_Info` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageBreedingMenu_EggHatching_Success` | Congratulations! Your egg hatched! | Félicitations ! Ton oeuf a éclos ! | `22.pak_000 / 001` |
| `MessageBreedingMenu_EggHatching_Success2` | Your egg hatched! | Ton oeuf a éclos ! | `22.pak_000 / 001` |
| `MarketHatch_BeforeLost` | Hatch your babies before they wander off and get lost! | Fais éclore tes bébés avant qu'ils ne partent et ne se perdent ! | `22.pak_000 / 001` |
| `MarketHatch_MoreFamily` | You have %s more families to complete! | Tu as %s autres familles à compléter ! | `22.pak_000 / 001` |
| `MarketHatch_OneMoreBaby` | You have 1 more family to complete! | Tu as 1 autre famille à compléter ! | `22.pak_000 / 001` |
| `MarketHatch_OpenNestFill` | There is an empty nest waiting to be filled! | Un nid vide attend que tu le remplisses ! | `22.pak_000 / 001` |
| `MarketHatch_RetrieveBoth` | You have a baby in both Ice World and Dino World! | Un bébé t'attend dans le monde de glace et le monde des dinosaures ! | `22.pak_000 / 001` |
| `MarketHatch_RetrieveDino` | To retrieve your Dino World baby, you need to go there! | Pour récupérer ton bébé du monde des dinosaures, tu dois t'y rendre ! | `22.pak_000 / 001` |
| `MarketHatch_RetrieveIce` | To retrieve your Ice World baby, you need to go there! | Pour récupérer ton bébé du monde de glace, tu dois t'y rendre ! | `22.pak_000 / 001` |
| `MessageOpenNest` | — | — | `22.pak_000 / 001` · code : `ui_nursery::stage_key` (nid libre) |
| `MessageContextButtonBabyReady` | — | — | `22.pak_000 / 001` · code : `ui_nursery::stage_key` (stade du nid) |
| `MessageContextButtonBabyBreedInProg` | — | — | `22.pak_000 / 001` · code : `ui_nursery::stage_key` (stade du nid) |

`MessageContextButtonBabyReady` et `MessageContextButtonBabyBreedInProg`
sont déplacés du HUD (R13) vers la nurserie : `ui_nursery::stage_key` les
associe aux stades d'un nid.

Familles disponibles dans le blob : `MessageBreedingMenu_` (29 clés EN, 0 absentes en FR, 0 vides en EN) ; `MarketHatch_` (7 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.6 Carte du monde / social (`carte_social`)

Captures : #28.

Carte des amis, visite, invitation, cadeaux et demandes d'amis.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `Network_WorldMap_Title` | Friends Map | Carte des amis | `22.pak_000 / 001` |
| `Network_WorldMap_Friends` | Friends | Amis | `22.pak_000 / 001` |
| `Network_WorldMap_Home` | Home | Maison | `22.pak_000 / 001` |
| `Network_WorldMap_MyColony` | My Village | Mon village | `22.pak_000 / 001` |
| `Network_WorldMap_Invite` | Invite | Inviter | `22.pak_000 / 001` |
| `Network_WorldMap_InviteFriends` | Invite Friends | Inviter des amis | `22.pak_000 / 001` |
| `Network_WorldMap_Visit` | Visit | Visiter | `22.pak_000 / 001` |
| `Network_WorldMap_VisitFriends` | Visit Friends | Rends visite à des amis | `22.pak_000 / 001` |
| `Network_WorldMap_VisitNPC` | Scrat's Nook | Village de Scrat | `22.pak_000 / 001` |
| `Network_WorldMap_RandomNPC` | Visit New Village | Visiter un nouveau village | `22.pak_000 / 001` |
| `Network_WorldMap_PlayerLevel` | Level %d | Niveau %d | `22.pak_000 / 001` |
| `Network_WorldMap_Next` | Next | Suivant | `22.pak_000 / 001` |
| `Network_WorldMap_Ellipsis` | ... | ... | `22.pak_000 / 001` |
| `MessageFriendsTitle` | Your Friends | Tes amis | `22.pak_000 / 001` |
| `MessageFriendTitle` | Friends | Amis | `22.pak_000 / 001` |
| `MessageAddedNewFriend` | You added %s as a friend! Would you like to visit them? | Tu as ajouté %s à tes amis ! Tu aimerais lui rendre visite ? | `22.pak_000 / 001` |
| `MessageFriendRequest1` | %s wants to be your friend! | %s veut être ton ami. | `22.pak_000 / 001` |
| `MessageFriendRequest2` | You added %s as a friend! Would you like to send a gift? | Tu viens d'ajouter %s comme ami. Veux-tu lui envoyer un cadeau ? | `22.pak_000 / 001` |
| `MessageFriendResponse` | %s accepted your friend request! Would you like to send a gift? | %s a accepté ta demande d'ami. Veux-tu lui envoyer un cadeau ? | `22.pak_000 / 001` |
| `MessageSentFriendGift` | You sent your friend a gift! | Tu as envoyé un cadeau à ton ami(e) ! | `22.pak_000 / 001` |
| `MessageSentFriendGift2` | You sent %s a gift! | Tu as envoyé un cadeau à %s. | `22.pak_000 / 001` |
| `MessageSentFriendGiftShort` | Gift Sent | Cadeau env. | `22.pak_000 / 001` |
| `MessageAllFriendsGivenGift` | You've sent all your friends a gift! | Tu as envoyé un cadeau à tous tes amis ! | `22.pak_000 / 001` |
| `MessageMessageGiftAllPopup` | Would you like to send all of your friends a gift? | Veux-tu envoyer un cadeau à tous tes amis ? | `22.pak_000 / 001` |
| `MessageLoadingFriends` | Loading Friends... | Chargement amis... | `22.pak_000 / 001` |
| `Network_ConfirmRemoveFriend` | Are you sure you wish to remove this friend? | Veux-tu vraiment supprimer cet ami ? | `22.pak_000 / 001` |
| `MessageVisitConfirm` | Would you like to visit %s's village? | Veux-tu visiter le village de %s ? | `22.pak_000 / 001` |
| `MessageSocialVillageNotAvailable` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageSocialCurrency_Info_WorldMap` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |

Familles disponibles dans le blob : `Network_WorldMap_` (17 clés EN, 0 absentes en FR, 0 vides en EN) ; `MessageFriend` (7 clés EN, 0 absentes en FR, 0 vides en EN) ; `MessageSentFriendGift` (3 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.7 Mini-jeux (`mini_jeux`)

Captures : #14, #27.

Kung Fu Scrat, Sid's Egg Rescue, résumés et tutoriels de mini-jeu.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `Minigame_KungFuScrat_Tuto_Title` | KUNG FU SCRAT | KUNG-FU SCRAT | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_Content1` | SLICE PIRANHAS! | DÉCOUPE LES PIRANHAS ! | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_Content2` | AVOID SPIKY FISH! | ÉVITE LES POISSONS À PIQUANTS ! | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_Content3` | Get rewarded with coins, acorns or a big surprise! | Obtiens des pièces, des glands ou une super surprise ! | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_Play` | Play | Jouer | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_Practice` | Practice (no reward) | S'entraîner (0 récompense) | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_PayAcorn` | Play for %d \[29] | Jouer pour %i \[29] | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_PayToken` | Play for %d \[119] | Jouer pour %d \[119] | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_TokenHelp` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_SpecialPrize` | Play now for a chance to win today's special prize: | (texte long — voir cache local) | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Tuto_ExclusivePrize` | Play now for a chance to win today's exclusive prize: | (texte long — voir cache local) | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Pause` | Ready to continue playing? Tap the screen to continue! | Prêt à continuer à jouer ? Touche l'écran ! | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Win_Title` | Results | Résultats | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Win_Content1` | Hit count: | Touchés : | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Win_Content2` | Max combo: | Combo max. : | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Win_Content3` | Score: | Score : | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Win_Subtitle2` | You receive: | Tu reçois ! | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Win_Button_Continue` | CONTINUE | CONTINUER | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Lose_Content` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Lose_Button_Rertry` | Retry | Réessayer | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Lose_Button_Later` | Later | Plus tard | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Jackpot_Title` | JACKPOT! | JACKPOT ! | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Jackpot_Button_Share` | SHARE | PARTAGER | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_PlayLabel` | Play | Jouer | `22.pak_000 / 001` |
| `Minigame_KungFuScrat_Reward` | Reward! | Récompense ! | `22.pak_000 / 001` |
| `Minigame_SidseggRescue` | Sid's Egg Rescue | L'oeuf de Sid | `22.pak_000 / 001` |
| `Minigame_SidDivingInstructions1` | Swipe from side to side to move Sid and collect Bubbles! | (texte long — voir cache local) | `22.pak_000 / 001` |
| `Minigame_SidDivingInstructions2` | Avoid dangerous Spiky Fish and Piranhas! | Évite les dangereux poissons à piquants et les piranhas. | `22.pak_000 / 001` |
| `Minigame_SidDivingUnlockMessage` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `Minigame_SwipeCollect_Summary_Title` | Results | Résultats | `22.pak_000 / 001` |
| `Minigame_SwipeCollect_Summary_Continue` | CONTINUE | CONTINUER | `22.pak_000 / 001` |

Familles disponibles dans le blob : `Minigame_` (74 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.8 Pause / options (`pause_options`)

Captures : aucune capture dédiée (menu in-game non capturé).

Menu de pause, réglages, aide, compte, confirmations de sortie.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `MainIGM` | In-Game Menu | Menu de pause | `22.pak_000 / 001` |
| `MainOptions` | Options | Options | `22.pak_000 / 001` |
| `MainResume` | Resume Game | Reprendre | `22.pak_000 / 001` |
| `MainQuit` | Quit | Quitter | `22.pak_000 / 001` |
| `MainSettings` | SETTINGS | PARAMÈTRES | `22.pak_000 / 001` |
| `MainSound` | SOUNDS | SONS | `22.pak_000 / 001` |
| `MainSoundEffects` | SOUND | SONS | `22.pak_000 / 001` |
| `MainMusic` | MUSIC | MUSIQUE | `22.pak_000 / 001` |
| `MainNotifications` | NOTIFICATIONS | NOTIFICATIONS | `22.pak_000 / 001` |
| `MainLanguage` | LANGUAGE | LANGUE | `22.pak_000 / 001` |
| `MainReset` | Reset Game | Réinitialiser | `22.pak_000 / 001` |
| `MainResetGameConfirmation` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MainSkipTut` | Skip Tutorial | Passer le tutoriel | `22.pak_000 / 001` |
| `MainAbout` | ABOUT | À PROPOS | `22.pak_000 / 001` |
| `MainHelp` | HELP | AIDE | `22.pak_000 / 001` |
| `MainCustomerSupport` | CUSTOMER CARE | SERVICE CLIENT | `22.pak_000 / 001` |
| `MainPrivacyPolicy` | PRIVACY POLICY | POLITIQUE DE CONFIDENTIALITÉ | `22.pak_000 / 001` |
| `MainTermsOfUse` | TERMS OF USE | CONDITIONS D'UTILISATION | `22.pak_000 / 001` |
| `MainPromoCode` | Redeem Code | Code d'achat | `22.pak_000 / 001` |
| `MainRestore` | Restore | Restaurer | `22.pak_000 / 001` |
| `MainDownload` | Download | Télécharger | `22.pak_000 / 001` |
| `MainGLCloud_Title` | GL Cloud | Cloud GL | `22.pak_000 / 001` |
| `MainGLCloud_Help` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MainNoInternetConnection` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `Android_Exit_Confirm` | Do you want to exit the game? | Quitter le jeu ? | `22.pak_000 / 001` |
| `MainOnLabel` | On | Oui | `22.pak_000 / 001` |
| `MainOffLabel` | Off | Non | `22.pak_000 / 001` |
| `MainOKLabel` | OK | OK | `22.pak_000 / 001` |
| `MainNo` | No | Non | `22.pak_000 / 001` |
| `MainContinue_Playing_Button` | Continue Playing | Continuer à jouer | `22.pak_000 / 001` |
| `MainWait_Button` | Wait | Attendre | `22.pak_000 / 001` |
| `MainRetry` | Retry | Réessayer | `22.pak_000 / 001` |
| `MainSkip` | Skip | Passer | `22.pak_000 / 001` |
| `MainDiscard` | Discard | Jeter | `22.pak_000 / 001` |
| `MainLater` | LATER | PLUS TARD | `22.pak_000 / 001` |
| `MainCredits_Title` | Credits | Crédits | `22.pak_000 / 001` |
| `MainSounds` | — | — | `22.pak_000 / 001` · code : `scene_ui::caption` (`Options`/`mute`), `scene_ui::draw_page` |

Familles disponibles dans le blob : `MainGLCloud_` (4 clés EN, 0 absentes en FR, 0 vides en EN) ; `MainHelp_Category_` (5 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.9 VIP / achats en argent réel (`vip_iap`)

Captures : #17, #18, #19.

Panneau VIP, niveaux, avantages, paquets de pièces et de glands.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `VIP_Title_The` | The | Le | `22.pak_000 / 001` |
| `VIP_Title_VIP` | VIP | VIP | `22.pak_000 / 001` |
| `VIP_Title_Club` | Club | club | `22.pak_000 / 001` |
| `VIP_MemberLevel` | Member Level: | Niveau du membre : | `22.pak_000 / 001` |
| `VIP_CurrentLevel` | Current Level: %s | Niveau actuel : %s | `22.pak_000 / 001` |
| `VIP_NextLevel` | Next Level: %s | Niveau suivant : %s | `22.pak_000 / 001` |
| `VIP_StartLevel` | Start Level: | Démarrer niveau : | `22.pak_000 / 001` |
| `VIP_Level_Bronze` | Bronze | Bronze | `22.pak_000 / 001` |
| `VIP_Level_Copper` | Copper | Cuivre | `22.pak_000 / 001` |
| `VIP_Level_Silver` | Silver | Argent | `22.pak_000 / 001` |
| `VIP_Level_Gold` | Gold | Or | `22.pak_000 / 001` |
| `VIP_Level_Platinum` | Platinum | Platine | `22.pak_000 / 001` |
| `VIP_Benefit_DailyRewardBonus` | %d%% more from daily rewards | %d %% plus de récompenses quotidiennes | `22.pak_000 / 001` |
| `VIP_Benefit_DiscountAnimalFamily` | %d%% discount on animal family members | %d %% de rabais sur les membres des familles d'animaux | `22.pak_000 / 001` |
| `VIP_Benefit_MoreAniFunCoins` | %d%% more coins from animals and fun buildings | %d %% plus de pièces des animaux et des attractions | `22.pak_000 / 001` |
| `VIP_Benefit_ReducedTimers` | %d%% reduced timers | %d %% de réduction des chronos | `22.pak_000 / 001` |
| `VIP_Benefit_NoAds` | Removal of all ads | Aucune publicité | `22.pak_000 / 001` |
| `VIP_Benefit_MaxLevel` | %s Benefits | %s avantages | `22.pak_000 / 001` |
| `VIP_StartNow` | Start Now! | Commencer ! | `22.pak_000 / 001` |
| `VIP_StartVIPMembership` | Become a VIP Member | Devenir membre VIP | `22.pak_000 / 001` |
| `VIP_VIPClubAvailableAt` | VIP is available at Level %d! | Pour devenir VIP, atteins le niveau %d ! | `22.pak_000 / 001` |
| `VIP_Level_Progress` | %d/%d Acorns towards %s | %d/%d glands avant %s | `22.pak_000 / 001` |
| `VIP_MysteryBoxDesc` | Get awesome mystery prizes! | Obtiens des prix mystères incroyables ! | `22.pak_000 / 001` |
| `VIP_MysteryBox_Open` | Open | Ouvrir | `22.pak_000 / 001` |
| `VIP_BuyAcornsIncreaseLevel` | Buy Acorns to increase your VIP level! | Achète des glands pour augmenter ton niveau VIP ! | `22.pak_000 / 001` |
| `MessageIAP_Main_WhichCoin` | Which COIN pack do you want to get? | Quel pack de PIÈCES veux-tu ? | `22.pak_000 / 001` |
| `MessageIAP_Main_WhichCash` | Which ACORN pack do you want to get? | Quel pack de GLANDS veux-tu ? | `22.pak_000 / 001` |
| `MessageIAP_Coin_Pack_1` | Handful of Coins | Poignée de pièces | `22.pak_000 / 001` |
| `MessageIAP_Coin_Pack_6` | Treasure Chest | Coffre au trésor | `22.pak_000 / 001` |
| `MessageIAP_Cash_Pack_1` | Tiny Bundle of Acorns | Petit paquet de glands | `22.pak_000 / 001` |
| `MessageIAP_Cash_Pack_6` | The Golden One | Le gland d'or | `22.pak_000 / 001` |
| `MessageIAP_Main_Bonus_Coins` | +%s more! | + %s de plus ! | `22.pak_000 / 001` |
| `MessageIAP_Main_Bonus_Cash` | +%s more! | + %s de plus ! | `22.pak_000 / 001` |
| `MessageIAP_Main_Bonus_Percent` | +%d%% more! | + %d %% de plus ! | `22.pak_000 / 001` |
| `MessageIAP_Main_Discount` | %d%% OFF! | - %d %% ! | `22.pak_000 / 001` |
| `MessageIAP_Main_Button_FreeCash` | Get free acorns! | Glands gratuits ! | `22.pak_000 / 001` |
| `MessageIAP_Main_Button_GoToCash` | Buy more acorns! | Plus de glands ! | `22.pak_000 / 001` |
| `MessageIAP_Main_Button_GoToCoin` | Buy more coins! | Plus de pièces ! | `22.pak_000 / 001` |
| `MessageIAP_Popup_GetItNow` | GET IT NOW! | OBTENIR ! | `22.pak_000 / 001` |
| `MessageIAP_Popup_Complete` | Transaction successful! | Transaction effectuée ! | `22.pak_000 / 001` |
| `MessageIAP_Popup_Failed` | Transaction failed | Échec de la transaction | `22.pak_000 / 001` |
| `MessageIAP_Popup_Cancelled` | Transaction canceled... | Transaction annulée... | `22.pak_000 / 001` |
| `MessageIAP_Error` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageIAP_NoPacks` | There are no IAP Packs available at this time. Please try again later. | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageIAP_Main_NeedMoreCoin` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageIAP_Main_NeedMoreCash` | You need %s \[29] to buy this item! Choose the pack you want to get. | (texte long — voir cache local) | `22.pak_000 / 001` |
| `IOS_IAPL_RealMoney` | Costs real money | Coûte de l'argent réel | `22.pak_000 / 001` |
| `MainContinue_Playing_Text` | You can buy %s with real money or continue playing! | Tu peux acheter des %s avec de l'argent réel ou continuer à jouer ! | `22.pak_000 / 001` |
| `MainPurchaseRemoveAds` | Making an in-app purchase will permanently remove ads. | Effectuer un achat intégré retirera définitivement les pubs. | `22.pak_000 / 001` |

Familles disponibles dans le blob : `VIP_` (52 clés EN, 0 absentes en FR, 0 vides en EN) ; `MessageIAP_` (46 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.10 Statut du village / dialogue (`statut_dialogue`)

Captures : #4, #22, #23, #24.

Statut du village (étoiles, catégories), niveaux, familles complètes, quêtes.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `MessageVillageStatus_Title` | Village Status | Statut du village | `22.pak_000 / 001` |
| `MessageVillageStatus_TapHint` | Tap on each category to see how to improve your rating! | Touche chaque catégorie pour voir comment améliorer ta note ! | `22.pak_000 / 001` |
| `MessageVillageStatus_OverallScore` | %d%% More Coins from Animal Families and Fun Buildings! | %d %% de pièces en plus des familles d'animaux et des attractions ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Category_Animal` | Animal Families | Familles d'animaux | `22.pak_000 / 001` |
| `MessageVillageStatus_Category_FunBuilding` | Fun Buildings | Attractions | `22.pak_000 / 001` |
| `MessageVillageStatus_Category_Decoration` | Decoration | Décoration | `22.pak_000 / 001` |
| `MessageVillageStatus_Category_Size` | Village Size | Taille du village | `22.pak_000 / 001` |
| `MessageVillageStatus_Category_Safety` | Safety | Sécurité | `22.pak_000 / 001` |
| `MessageVillageStatus_Category_Reputation` | Friends | Amis | `22.pak_000 / 001` |
| `MessageVillageStatus_Animal` | Have %d more Animal Families to get another Star! | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageVillageStatus_Animal_Single` | Have 1 more Animal Family to get another Star! | Obtiens 1 autre famille d'animaux pour obtenir une autre étoile ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Animal_Full` | (texte long — voir cache local) | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageVillageStatus_FunBuilding` | Buy %d more Fun Buildings to get another Star! | Achète %d attractions de plus pour obtenir une autre étoile ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Size` | Buy %d more Land Expansions to get another Star! | Achète %d agrandissements de plus pour obtenir une autre étoile ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Reputation` | Like Friends' Villages %d more days in a row to get another Star! | (texte long — voir cache local) | `22.pak_000 / 001` |
| `MessageVillageStatus_Hint_Overall_Title` | Great Village! | Super village ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Hint_Animal_Title` | Happy Families! | Familles heureuses ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Hint_FunBuilding_Title` | More Fun! | Que c'est amusant ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Hint_Size_Title` | Bigger Village! | Plus gros village ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Hint_Safety_Title` | Safety first! | La sécurité d'abord ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Hint_Reputation_Title` | Play with friends! | Joue avec tes amis ! | `22.pak_000 / 001` |
| `MessageVillageStatus_Hint_Decoration_Title` | Make it pretty! | Embellis-le ! | `22.pak_000 / 001` |
| `MainLevelUp` | Level Up | Niveau supérieur | `22.pak_000 / 001` |
| `MessageLevelUpCongrats` | Congratulations. You have reached level %i! | Félicitations, tu as atteint le niveau %i ! | `22.pak_000 / 001` |
| `MessageLevelUpExclaim` | Level Up! | Niveau supérieur ! | `22.pak_000 / 001` |
| `MessageLevelUpUnlock` | Unlocked | Débloqué | `22.pak_000 / 001` |
| `MessageLevelUp_Share` | SHARE | PARTAGER | `22.pak_000 / 001` |
| `MessageLevelUp_Skip` | Skip | Passer | `22.pak_000 / 001` |
| `MessageFamilyComplete_Title` | FAMILY COMPLETE! | FAMILLE RÉUNIE ! | `22.pak_000 / 001` |
| `MessageFamilyComplete_Desc` | The %s family is complete! Look how happy they are. | La famille %s est réunie ! Regarde comme ils sont heureux ! | `22.pak_000 / 001` |
| `MessageFamilyComplete_Info` | +\[22]%d/%s | +\[22]%d/%s | `22.pak_000 / 001` |
| `MessageFamilyComplete_Button_OK` | OK | OK | `22.pak_000 / 001` |
| `MessageFamilyComplete_Button_Share` | SHARE | PARTAGER | `22.pak_000 / 001` |
| `Quest_AcceptBTN` | Let's Go! | C'est parti ! | `22.pak_000 / 001` |
| `Quest_GoToBTN` | Go There! | Go ! | `22.pak_000 / 001` |
| `Quest_SkipBTN` | Skip for %i\[29] | Passer pour %i\[29] | `22.pak_000 / 001` |
| `MessageCharacter_Buck` | Buck | Buck | `22.pak_000 / 001` |
| `MessageCharacter_Crash` | Crash and Eddie | Crash et Eddie | `22.pak_000 / 001` |
| `MessageCharacter_Diego` | Diego | Diego | `22.pak_000 / 001` |
| `MessageCharacter_Ellie` | Ellie | Ellie | `22.pak_000 / 001` |
| `MessageCharacter_Granny` | Granny | Grand-mère | `22.pak_000 / 001` |
| `MessageCharacter_Louis` | Louis | Louis | `22.pak_000 / 001` |
| `MessageCharacter_Manny` | Manny | Manny | `22.pak_000 / 001` |
| `MessageCharacter_Peaches` | Peaches | Peaches | `22.pak_000 / 001` |
| `MessageCharacter_Sid` | Sid | Sid | `22.pak_000 / 001` |
| `Quest_Reward` | — | — | `22.pak_000 / 001` · code : `main::quest_detail` |

Familles disponibles dans le blob : `MessageVillageStatus_` (35 clés EN, 0 absentes en FR, 0 vides en EN) ; `MessageFamilyComplete_` (5 clés EN, 0 absentes en FR, 0 vides en EN) ; `Dialog_` (274 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.11 Écran titre / chargement (`titre_chargement`)

Captures : aucune capture dédiée (écran titre non capturé).

Phase de chargement puis écran titre, ajoutés en R18 d'après le code
(`scene_ui::intro`, `main::main`).

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `MainMiscLoading` | — | — | `22.pak_000 / 001` · code : `main::main` |
| `MainMiscTapToCont` | — | — | `22.pak_000 / 001` · code : `scene_ui::intro`, `main::main` |
| `SNS_Game_Title` | — | — | `22.pak_000 / 001` · code : `main::main` |
| `MainContinue` | — | — | `22.pak_000 / 001` · code : `scene_ui::intro` (`Screen::Title`) |

Familles disponibles dans le blob : `SNS_` (95 clés EN, 0 absentes en FR, 0
vides en EN) ; `MainMisc` (3 clés EN, 0 absentes en FR, 0 vides en EN).

### 3.12 Navigation et libellés génériques (`navigation`)

Captures : toutes (boutons de navigation des panneaux).

Commandes `prev`/`next` et retour, partagées par plusieurs écrans
(`scene_ui::caption`), plus le repli générique de nom introuvable. Elles sont
ajoutées en R18 comme écran transversal : le code les utilise sur la boutique,
les quêtes, les collections, les succès, le VIP, le guide et la nurserie.

| Clé | EN | FR | Provenance |
|---|---|---|---|
| `MainButtonPrevious` | — | — | `22.pak_000 / 001` · code : `scene_ui::caption` (`prev`, `Nursery`/`left`) |
| `MainHelp_Button_Back` | — | — | `22.pak_000 / 001` · code : `scene_ui::caption` (`Action::Back` hors `Help`) |
| `MessageQuestionMark` | — | — | `22.pak_000 / 001` · code : `main::missing_name_label`, `ui_shop::collection_label` |

Familles disponibles dans le blob : `MainButton` (2 clés EN, 0 absentes en FR,
0 vides en EN) ; `MessageQuestion` (1 clé EN, 0 absente en FR, 0 vide en EN).

## 4. Clés présentes mais encore inutilisées par le code (R18)

Sur les **320 clés** de l'inventaire, **64** sont utilisées par le client Rust
et **256** ne le sont pas encore. Ces 256 clés sont **conservées** : elles
préparent les écrans non encore construits (C5 pause/options, C6 VIP/IAP,
C7 statut/social, C12 carte, C13 mini-jeux, C14 quêtes/dialogues, C15
tutoriel, C16 animations de déblocage). Aucune n'est supprimée ni déplacée.

Décompte par écran (sortie de `tools/audit_ui_lang.py` croisée avec
`tools/ui_reborn_labels.py`, état R18) :

| Écran | Clés | Utilisées | Encore inutilisées | Tâches de destination |
|---|---|---|---|---|
| `hud_village` | 29 | 6 | 23 | C7 (statut), C14 (quêtes) |
| `boutique` | 29 | 14 | 15 | C6 (IAP), C16 |
| `inventaire` | 12 | 3 | 9 | C10 (suite), C7 |
| `collections` | 13 | 8 | 5 | C10 (suite), C16 |
| `nurserie` | 38 | 16 | 22 | C11 (suite) |
| `carte_social` | 29 | 1 | 28 | C12 |
| `mini_jeux` | 31 | 0 | 31 | C13 |
| `pause_options` | 37 | 5 | 32 | C5, C15 |
| `vip_iap` | 49 | 1 | 48 | C6 |
| `statut_dialogue` | 46 | 3 | 43 | C7, C14 |
| `titre_chargement` | 4 | 4 | 0 | — |
| `navigation` | 3 | 3 | 0 | — |
| **Total** | **320** | **64** | **256** | — |

Historique du comptage : au moment de l'audit R17, le code utilisait 55 clés
dont 16 absentes de l'inventaire, soit **264 clés de R13 encore inutilisées**.
Depuis, C10 (`ui_shop.rs`) et C11 (`ui_nurserie.rs`) ont été intégrés : 8 clés
supplémentaires de R13 sont désormais utilisées, d'où **256** clés encore
inutilisées (inchangé après complétion puisque les 17 clés ajoutées sont
toutes utilisées).

Inventaire détaillé des 256 clés encore inutilisées : il reste dans
`tools/ui_reborn_labels.py` (catalogue `SCREENS`) et se relit localement par
l'audit (`listed_not_used`), sans être recopié ici.

## 5. Clés absentes ou à confirmer

Aucune clé **listée** dans cet inventaire ne manque dans les blobs EN/FR.
En revanche, plusieurs éléments visibles sur les captures n'ont **pas** de
clé `.LANG` unique : ils sont composés à l'affichage. À confirmer lors de
l'implémentation de l'écran (provenance = capture, confiance moyenne).

| Libellé visible (capture) | Clés candidates | Statut |
|---|---|---|
| « 104/104 Unlocked », « 70/75 Unlocked » (#6–#9) | aucune clé `%d/%d Unlocked` dans les blobs ; seule `MarketUnlocked` (mot « Unlocked ») existe | **à confirmer** : le compteur est probablement assemblé dans le code UI (`%d/%d` + `MarketUnlocked`) |
| « 10 / 400 — Feed the animals », « 1 / 2 — Place a Red Crystal… » (#4, #23) | texte de la tâche via `Quest_Task_*` (737 clés) ; le compteur `N / M` n'a pas de clé | **à confirmer** : compteur composé, texte de tâche dans le blob |
| « Costs real money » (#18) | `IOS_IAPL_RealMoney` (EN « Costs real money », FR « Coûte de l'argent réel ») | **à confirmer** : seule clé existante, préfixée `IOS_`, alors que la cible 1 est Linux/Android ; aucun équivalent `Android_IAPL_*` dans les blobs |
| Numéros de niveau, compteurs de pièces/glands, « xN », « +4 % more » (#1, #15, #18) | valeurs numériques + `MessageIAP_Main_Bonus_Percent` (`+%d%% more!`), `MessageIAP_Main_Discount` (`%d%% OFF!`) | élevée pour les formats, **à confirmer** pour le « xN » de l'inventaire (aucune clé `x%d` trouvée) |
| « X/Y » des collections, coches, cadenas (#8, #16) | `MarketItemUnlockLevel`, `MarketItemSoldOut` ; pas de clé pour la coche | **à confirmer** (éléments graphiques) |
| Écran Options / Pause | aucune capture dédiée ; clés `MainIGM`, `MainOptions`, `MainResume`, `MainQuit`, `MainSettings`, `MainSound*`, `MainMusic`, `MainNotifications`, `MainLanguage` | moyenne : les clés existent, leur disposition à l'écran reste à relever sur capture |
| Écrans non couverts (succès, événements, courrier, tutoriel, contact, COPPA, crédits) | familles `Achievement_` (75), `Lottery_` (34), `MessageDailyChallenge_` (23), `DailyBonus_` (13), `SNS_` (95), `Contact_` (79), `MessageCoppa_` (41), `MessageLoadingScreenHint` (27), `Dialog_` (274), `TutorialsTutorial_*` (54) | **hors périmètre R13** : comptées, non inventoriées clé par clé |

## 6. Contraintes de rendu déduites des clés

Reprises de `research/54-formatage-lang.md` (tâche C1), applicables à cet
inventaire :

- **Substituants** : `%s`, `%d`, `%i` (ex. `MessageBreedingMenu_Families`,
  `MessageBreedingMenu_UntilRdy`, `MessageIAP_Main_Bonus_Percent`). Sans
  argument, le client masque le libellé au lieu d'afficher un jeton brut.
- **Icônes inline** `\[nn]` : `\[22]` = pièces, `\[29]` = glands, `\[50]` =
  cœurs (confiance moyenne, `research/54-formatage-lang.md` §2).
  Exemples dans cet inventaire : `MarketBuyWithCoins`, `MarketBuyWithCash`,
  `MarketBuyWithHearts`, `Quest_SkipBTN`, `MessageBreedingMenu_Unlock2`.
- **Sauts de ligne** `\n` : présents dans plusieurs libellés de cet
  inventaire (ex. `MainLostBaby_FindNow`, `MessageBreedingMenu_Desc`).
- **Langues** : 16 blobs dans le cache (`22.pak_000`..`015`), EN = `000`,
  FR = `001` ; l'outil se limite à ces deux-là (paramétrable par
  `--en-blob` / `--fr-blob`).

## 7. Limites

- Le **rattachement clé → écran** est déduit des libellés et des captures
  (R13) puis confronté au code client (audit R17). Pour les 256 clés qu'aucun
  code n'utilise encore, le rattachement reste une déduction (confiance
  moyenne) : le bloc UI de `libiceage.so` n'est pas décompilé
  (`research/30-interface-1to1.md` §2).
- Les **familles** sont comptées par préfixe dans le blob EN : elles
  incluent des clés hors écran (ex. `Market` couvre `MarketHatch_*`, qui
  appartient à la nurserie).
- L'inventaire ne couvre pas les écrans sans capture (options, succès,
  événements, courrier, tutoriel) au-delà des clés citées en §4.
- Aucune **valeur de gameplay** (prix, durées, niveaux) n'est déduite des
  libellés : les nombres visibles sur les captures viennent des tables du
  cache local, hors de ce document.
- Les blobs contiennent des clés **spécifiques plateforme** (`IOS_*`,
  `Android_*`) : le choix des clés pour la cible Linux/Android reste à
  arbitrer (§4).

## 8. Reproduire

```bash
# inventaire Markdown sur stdout (cache local par défaut)
python3 tools/ui_reborn_labels.py --keys-only

# audit croisé : clés du code vs inventaire (sorties hors dépôt)
python3 tools/audit_ui_lang.py --lang-dir ~/iav-cache/lang --md /tmp/r18-audit.md

# sorties locales hors dépôt, un seul écran, mode strict
python3 tools/ui_reborn_labels.py --screen vip_iap --lang-dir ~/iav-cache/lang \
    --md /tmp/r13-labels.md --json /tmp/r13-labels.json --strict

# liste des écrans et familles
python3 tools/ui_reborn_labels.py --list-screens

# tests synthétiques (aucun cache requis, exécutables en CI)
bash tools/agent.sh env python3 -m unittest tools/test_infra_ui_labels.py
```

Codes retour : `0` succès, `1` problème détecté avec `--strict`,
`2` blob `.LANG` introuvable ou écran inconnu.

