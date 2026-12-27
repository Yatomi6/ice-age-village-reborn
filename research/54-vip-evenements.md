# C6 — VIP, IAP, bonus quotidien et événements (faits sourcés)

Note de travail C6 (27 décembre 2026, branche `agent/vip-evenements`).
Sources : cache local hors dépôt `~/iav-cache` en lecture seule
(`tables/21_*.bin`, `lang/22.pak_*.bin`), `research/19-vip-animal-tiers-npcs.md`,
`research/24-economy.md`, `research/27-saves-fields.md`,
`research/30-interface-1to1.md`, `research/31-collections-evenements.md`,
`docs/design/ui-reborn-ecrans.md`. Aucun contenu propriétaire n'est copié
dans le dépôt : seuls des faits (noms de champs, clés, seuils) sont notés.

## 1. Tables

| Table | Contenu observé | Confiance | Remarque |
|---|---|---|---|
| `21_022` | 6 niveaux 0..5, seuils `0/20/260/560/1660/4000`, clés `NONE` puis `VIP_Level_Copper/Bronze/Silver/Gold/Platinum` | élevée (extraction) | `threshold` lu comme points VIP |
| `21_023` | 51 avantages, `kind` 1..14, `vip_level` `VIP_LEVEL_1..5` + `ENHANCEMENT` | élevée (extraction) | `ENHANCEMENT` ignoré dans les paliers VIP |
| `21_024` | 15 fiches (`id`, `loc_key`, `desc_key=VIP_Benefit_*`, `desc_max_key` non vide pour `HabitatCustomizationPrice_Discount`) | élevée (extraction) | texte affiché = `desc_key`, ou `desc_max_key` si valeur ≤ -100 |
| `21_025` | 7 libellés `VIP_LEVEL_n` / `GAME_ENHANCEMENT` | élevée (extraction) | résolvent `VIP_LEVEL_n` en numéro |
| `21_019` | devises (`name`, `id`, `kind`) | élevée (extraction) | chargée ; aucun libellé de devise affiché hors debug |
| `21_014` | 7 thèmes (`XMAS`, `HALLOWEEN`, `VALENTINE`, `EASTER`, `WORLDCUP`, `BACK2SCHOOL`, `FLOWER`) | élevée sur les noms | pas de dates d'activation dans la table |
| `21_017` | 1 événement `EASTER` (3 objets) | moyenne | objets non détaillés à l'écran faute de clé localisée |
| `21_016` | 10 projets × 6 niveaux (`entity`, `level`, `requirement`, `price`, `order`) | moyenne sur `price` | `price` présenté en coins (`MessageIAP_Num_Coins`), à confirmer |
| `IceAgeDailyBonus` | 64 octets (u32 observés à 4/14/24/34 = 500/590/690/790) | basse sur le sens | codec qui préserve les 64 octets ; récompenses non mappées aux jours |

## 2. VIP : progression et avantages

- Les clés `.LANG` `VIP_Level_Progress` (« %d/%d Acorns towards %s ») et
  `VIP_BuyAcornsIncreaseLevel` (« Buy Acorns to increase your VIP level! »)
  lient la progression VIP aux glands.
- Décision C6 : points VIP = `Game::acorns` (solde). Le compteur exact de
  l'original (solde vs total acheté) reste **à confirmer** en jeu.
- Avant le niveau 1, l'écran prévisualise les avantages du premier palier
  (`VIP_LEVEL_1`) avec `VIP_ReachVIPToUnlock` et
  `VIP_BuyAcornsIncreaseLevel`.
- Avantages affichés : une ligne par famille (`21_023.loc_key` →
  `21_024.id`/`loc_key`), valeur du palier courant la plus haute ≤ niveau,
  ordre de `21_024`. Une clé absente masque la ligne (jamais d'identifiant
  brut).

## 3. IAP : clés et états

Clés `.LANG` vérifiées dans `lang/22.pak_000.bin` :

- onglets/sous-onglets : `IOS_IAPL_RealMoney`, `MessageIAP_Main_Button_GoToCoin`,
  `MessageIAP_Main_Button_GoToCash`, `MessageIAP_Main_WhichCoin`,
  `MessageIAP_Main_WhichCash` ;
- packs : `MessageIAP_Coin_Pack_1..6`, `MessageIAP_Cash_Pack_1..6` ;
- prix/quantités : `MessageIAP_Num_Coins` (substitution `%s`) ;
- états IAP : `MessageIAP_Popup_Buying`, `MessageIAP_Popup_Cancelled`,
  `MessageIAP_Popup_Complete`, `MessageIAP_Popup_NetworkFailed`
  (ce dernier sans `%s` ; `MessageIAP_Popup_ConnectionFailed*` demande un
  montant non décodé et n'est pas utilisé).

Décision C6 : aucun paiement réel, aucun crédit de monnaie. Un clic sur un
pack ouvre une modale à 4 états cliquables ; « Buying » est l'état initial.
Les quantités/prix réels des packs ne sont pas décodés (« à confirmer ») et
ne sont donc pas affichés.

## 4. Bonus quotidien

Clés `.LANG` vérifiées : `DailyBonus_Title`, `DailyBonus_Day1..5`,
`DailyBonus_Hint`, `DailyBonus_Reward`, `DailyBonus_RewardCoins`,
`MessageDailyBonusRestoreMessage1`, `MessageDailyBonusRestoreMessage2`,
`MainCollectButton`, `MessageQuestionMark`.

- Cycle de 5 jours déduit des clés `DailyBonus_Day1..5` (confiance moyenne).
- Règle de série/remise à zéro après jour manqué : **à confirmer** (déduite de
  `DailyBonus_Hint` et `MessageDailyBonusRestoreMessage*`, confiance basse).
- Montant de la récompense du jour non décodé : affiché `?`
  (`MessageQuestionMark`) pour ne figer aucune valeur. Aucun crédit de monnaie.
- État réclamé/non réclamé persisté dans un sidecar JSON local
  `IceAgeDailyBonus.reborn.json` via `transaction::Batch` (écriture atomique,
  hors dépôt). Le fichier original `IceAgeDailyBonus` est lu en lecture seule
  par `reborn_formats::daily_bonus` (codec 64 octets, aller-retour testé) ;
  ses champs restent **à confirmer**.
- Jour courant = jour UTC depuis l'horloge injectée (`MS_PER_DAY`).

## 5. Événements : correspondances `.LANG`

Aucune clé `.LANG` ne porte le nom brut du thème (`XMAS`, …). Correspondance
documentée (confiance moyenne, à confirmer par capture) :

| `21_014.name` | Titre `.LANG` | Description `.LANG` |
|---|---|---|
| `XMAS` | `MainLiveOpsSeasonalChristmasAll_Title` | `MainComm_Event_CollectGenericDesc1` |
| `HALLOWEEN` | `MainLiveOpsSeasonalHalloweenAll_Title` | idem |
| `VALENTINE` | `MainLiveOpsValentinesAllTitle1` | idem |
| `EASTER` | `MainLiveOpsSeasonalCurrencyEaster_Title` | idem |
| `WORLDCUP` | `MainLiveOpsEventTitle_Soccer1` | idem |
| `BACK2SCHOOL` | `MainLiveOpsEventTitle_School01` | idem |
| `FLOWER` | `MainLiveOps_FlowerFestival_Title` | idem |

Un thème inconnu ou dont le titre manque est masqué. Les projets `21_016`
sont nommés via `21_001` (`element_name`, clé `.LANG` de l'élément) ; leur
prix utilise `MessageIAP_Num_Coins` + `scene_ui::counter` (à confirmer).
Le comptage d'objets `21_017` est calculé mais pas affiché (pas de clé
localisée dédiée) ; récompenses et états d'événement restent **à confirmer**.

## 6. PC-07 (identifiants bruts `V`/`E`/`Info`)

- `V` (VIP) et `E` (Événements) passent par `ui_vip.rs` : plus de page
  `scene_ui` ni de clavier `controls` affichant des codes bruts.
- `Info` boutique (`ui_shop.rs`, hors périmètre C6) utilise déjà
  `item_description` (`MainItem_World` + nom localisé) et non `ani_*`.

## 7. Limites

- Aucune capture d'écran Reborn n'a pu être comparée à l'original pour C6 :
  le rendu n'a pas été vérifié visuellement.
- Bonus quotidien et événements n'ont pas de capture de référence : gabarits
  #24/#22 réutilisés (décision de design).
- Champs numériques à confirmer : compteur VIP exact (solde/acheté), règles de
  série du bonus quotidien, quantités/prix des packs IAP, champs du fichier
  `IceAgeDailyBonus`, `21_016.price`, dates/états des événements.
