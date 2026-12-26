# 24 — Économie et progression (prix, production, durées, déblocages, VIP, accélérations)

État au 26 décembre 2026 (tâche E1, branche `agent/economie`).

## Sources et méthode

- Binaire : `lib/arm64-v8a/libiceage.so` de l'APK possédé par l'utilisateur
  (`/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`), base Ghidra
  `0x100000` (`adresse Ghidra = adresse fichier + 0x100000`). Toutes les
  adresses ci-dessous sont des adresses **Ghidra** ; `FUN_xxxxxxxx @ 0x...`
  est le nom du symbole dans `/tmp/ghidra_proj` (projet `iav`, lecture seule).
- Tables : `~/iav-cache/tables/21_0xx.bin` (cache local hors dépôt, lecture
  seule), déchiffrées par XTEA. Encodage commun : little-endian, chaîne
  `u16 len + ASCII`, en-tête `u32 count`, queue de 0 à 8 octets nuls.
- Méthode : décompilation des chargeurs/parseurs de tables (chargement via
  `FUN_0049f9fc(manager, idx, &len)`), puis validation de chaque schéma par
  script Python sur le fichier réel (offset final = taille du fichier, à la
  terminaison nulle près), puis fonction pure Rust dans
  `crates/reborn-formats/src/tables.rs` avec test synthétique.
- Aucun asset, texte, sauvegarde ni code Gameloft n'est copié dans le dépôt :
  seuls des schémas et formules sont décrits.

Niveaux de confiance utilisés :

- **haute** : schéma lu dans le décompileur ET boucle vérifiée sur tout le
  fichier réel (aucun octet restant hors queue nulle), ou formule lue
  directement dans le décompileur.
- **moyenne** : schéma vérifié sur le fichier réel, sémantique déduite d'un
  ou plusieurs appelants identifiés mais non testée en jeu.
- **basse** : champ isolé sans appelant sémantique confirmé.

## 1. Synthèse des tables économiques

### 1.1 `21_002` — métadonnées économiques des éléments (621 entrées) — confiance haute (schéma) / moyenne (sémantique)

Parseur de la table : `FUN_006681ac`, enregistrement lu via `FUN_00667f20`
(accès par index), chargé par `FUN_006ae2c8` → `FUN_006ae35c`. Le chargeur
stocke deux prix encodés (voir §3.1) : `+0x54 = encode(+0x34)` et
`+0x58 = encode(+0x38)`.

Schéma exact par enregistrement (ordre du parseur) :

| Ordre | Champ | Type | Offset struct | Remarque |
|---|---|---|---|---|
| 1 | `tag` | `u32` | `+0x30` | rôle non identifié, 6..89307 (ex. `ani_aardvark`=797, `ani_beaver`=11, `ani_baryonyx`=2838). **basse** |
| 2 | `name` | `str` | `+0x18` | `ani_*` (209), `deco_*` (227), `fun_*` (89), `hab_*` (42), `env_*` (36), `spe_*` (13), `dino_*` (5) |
| 3 | `price` | `u32` | `+0x34` | prix principal (0 pour 84 entrées) |
| 4 | `flags` | `u8` | `+0x6c` | 0 = prix en pièces, 1 = alternatifs/œufs ?, 3 = objets d'événement. **moyenne** |
| 5 | `price2` | `u32` | `+0x38` | second prix ; 0 ⇒ utiliser `price` ; 5 entrées diffèrent de `price` (ex. `ani_dlc15elk` 560000 → 56000) |
| 6 | `category` | `u16` | `+0x64` | 0..90 (catégorie boutique) |
| 7 | `field_44` | `u32` | `+0x44` | non nul sur 27 entrées, toujours 1 (objets `deco_up19*` / `*_up17*`, DLC) |
| 8 | `id` | `u32` | `+0x40` | id interne de l'élément (ex. 4306, DLC 75019..148053) |
| 9 | `field_5c` | `u32` | `+0x5c` | 173 non nuls, 100..5000 ; utilisé comme prix alternatif par la personnalisation d'habitat (`FUN_004d1da8`, cas `0xc`, voir §3.5) |
| 10 | `field_48` | `u32` | `+0x48` | 103 non nuls, 1..3 |
| 11 | `field_4c` | `u32` | `+0x4c` | 95 non nuls (marqueurs de drapeaux DLC : 16, 37, 42…) |

Prix effectif (calculé par le jeu à `+0x50`) :

```
prix_effectif = price2 si price2 != 0 sinon price
```

Le parseur supporte une branche alternative quand `tag == 1_000_000`
(enregistrement étendu avec horodatages, lue quel que soit `param_3`), absente
de la table livrée. Le parseur Rust `parse_shop_entries` **rejette** ce cas
(`None`) car le schéma étendu n'est pas décodé.

**Correction importante** : l'ancien parseur `crates/reborn-formats/src/prices.rs`
est décalé d'un `u32` par enregistrement (`max` = `tag` de l'enregistrement
suivant, `extra` = `tag` courant) ; ses champs `price`, `flags`, `price2`,
`category`, `id`, `field_44`, `field_5c`, `field_48`, `field_4c` tombent
cependant juste. Il n'a pas été modifié (hors périmètre E1) ; utiliser
`tables::parse_shop_entries` comme référence.

Valeurs remarquables (`flags = 1` = prix en œufs/alternatifs) :

- `deco_dlc11column4` : price 20, price2 0, flags 1, id 75019, f48 2.
- `deco_dlc13flag_russian` : price 20, f5c 50, f48 2, f4c 62.
- `deco_up2ape` : price 1000, flags 3, id 37031.

### 1.2 `21_001` — rendements et durées des éléments — confiance moyenne

Schéma des champs `ints` (tableau d'entiers du template `FUN_006658e4`,
aligné sur `parsers::tables::parse_elements`) :

| Index | Offset struct | Signification | Preuve |
|---|---|---|---|
| `ints[0]` | `+0xec`? (durée 1) | durée de production ms (animaux : 30239..172800000 ; `fun_stonedrawingwall` 300002) | `FUN_00710a04` (minuterie) |
| `ints[1]` | durée 2 | durée alternative ms (29999..86400000) | idem, **moyenne** |
| `ints[2]` | `+0xf8` | constante 129600000 (36 h) pour tous les animaux ; gestation d'élevage probable | `FUN_00710a04`, cohérent avec `22-breeding.md` ; **moyenne** |
| `ints[3]` | `+0xfc`? | 50 ou 0 (151 zéros) pour les animaux ; rôle non confirmé (drapeau/déblocage) | **basse** |
| `ints[4]` | `+0x100` (virtuel) | rendement en **pièces** au ramassage (50..9100) | `FUN_00710a04` : `puVar8 = FUN_0073b5fc()` puis `(*puVar8[4])` ajouté aux pièces ; **haute** |
| `ints[5]` | `+0xfc` du template | rendement en **XP** au ramassage (1..160) | `FUN_0070d9e0` : `*(int*)(FUN_0073b5fc() + 0xfc)` ; **haute** |
| `ints[6]` | | constante 1 pour animaux | **basse** |
| `ints[7]` | | 0 pour animaux (2 pour `env_tree_m`) | **basse** |

Autres champs utiles : `v114` 1..14 (non confirmé), `v118` 40..42000 (coût
probable), `v128` 0/2/5..14, `b64` 0/1, `list_strings` = habitats autorisés
(`hab_*`) pour un animal. Les enregistrements `hab_*` ont tous les `ints` à 0.

### 1.3 `21_019` — devises et catégories de récompense (17 entrées) — confiance haute

Parseur `FUN_007c602c` (clé `str` + 5 `u16` ; implémenté dans `tables::parse_currencies`).
Couples `(id, kind)` :

| Nom | id | kind |
|---|---|---|
| ACORNS | 701 | 14 |
| COINS | 702 | 0 |
| DAILY_EVENTS | 703 | 18 |
| FEEDING | 704 | 2 |
| HEARTS | 705 | 1 |
| KUNG_FU_SCRAT | 707 | 4 |
| PROD_TIME | 708 | 22 |
| QUEST_REWARDS | 709 | 24 |
| SID_DIVING | 710 | 26 |
| SNOW_PILE | 711 | 28 |
| STC | 712 | 30 |
| UPGRADE_HABITATS | 713 | 32 |
| XP_REWARDS | 714 | 34 |
| XTRARESOURCE_EVENT | 715 | 36 |
| FIND_SCRAT | 716 | 38 |

Les `kind` servent d'index au routeur de récompenses `FUN_006d726c` (appelé
par `FUN_00531c2c`, lui-même appelé par `FUN_004e15ac` et `FUN_007d5720`).

### 1.4 `21_011` — seuils d'XP des niveaux — confiance haute

Voir `17-economy-levels-quests.md` ; 24 paliers (niveau 1→2 … 24→25) :
1, 3, 5, 10, 25, 50, 75, 100, 150, 250, 350, 500, 750, 1000, 1750, 2500,
3000, 4000, 5000, 6000, 7000, 8500, 10000, 12000. Parseur `tables::parse_levels`
et `tables::level_steps`.

### 1.5 `21_029` — progression indexée par niveau (25 entrées) — schéma haute, sémantique basse

Parseur `FUN_0082e520` (constructeur de l'objet à 6 `u32`, chargé par
`FUN_007fa11c`, index 0x1d). Chaque enregistrement : six `u32` :

```
(index, resource_id, level, resource_id_2, level_2, amount)
```

La table livrée contient exactement 25 enregistrements (`index = 0..24`) avec
`resource_id = resource_id_2 = 903`, `level = level_2 = index`, et les
`amount` : `0, 1, 4, 8, 16, 25, 50, 75, 100, 125, 150, 200, 250, 300, 350,
400, 500, 550, 600, 650, 700, 750, 800, 1100, 900`. La signification de `903`
(probablement un id de récompense/ressource) et de la colonne `amount` n'est
pas confirmée (piste : paliers de bonus quotidien ou de récompense de niveau).
Parseur Rust : `tables::parse_level_progress`.

### 1.6 `21_015` — configuration d'économie/frénésie (4 352 o) — schéma haute, sémantique basse

Parseur `FUN_00727168`, sous-objets `FUN_008734e8` (bracket) et `FUN_00727c9c`
(sortie + jetons de labels : `bf`→1, `c`→3, `ac`→4, `sb`→8, `m`→9 dans
`FUN_00727c9c`). Structure exacte (0 octet restant sur le fichier réel) :

```
head f13 : f32 30.0, u32 5, f32 375.0, f32 900.0, f32 4.0, u32 1,
           f32 5.0, f32 3.0, f32 3.0, u32 1, u32 3, u32 3
u32 n = 3 ; n × (u32, f32) = (100, 85.0), (200, 0.0), (300, 15.0)
u32 m = 3 ; m × bracket :
  14 champs : f32, f32, u32, u32, f32×9, u32
  u32 count ; count × outcome :
      f32, f32, u32, u32 nlabels, nlabels × (u32 index, str label)
```

Brackets réels : `[10.0, 1.0, 3, 5, 200, 350, 5, 0, 0, 0.1, 0.1, 650, 1.0, 0]`
(count 13) ; `[20, 9, 6, 10, 200, 400, 40, 0, 0, 0.1, 0.1, 800, 1.0, 0]`
(count 22) ; `[30, 12, 8, 15, 200, 400, 70, 0, 0, 0.1, 0.1, 900, 1.0, 0]`
(count 41). Labels observés : `bf`, `sb`, `c`, `ac`, `m`, `0`..`4`. Rôle
probable : configuration de « collect fever » / machine à sous (paliers 100,
200, 300 ; multiplicateurs 0,1 ; 3 niveaux) — **confiance basse**. Parseur
Rust : `tables::parse_frenzy_config`.

### 1.7 `21_000` — valeurs flottantes indexées (1 106 entrées) — schéma haute, sémantique basse

Chargeur `FUN_004a5bb0` → `FUN_0067cfb0` → `FUN_0067cf20` (`(u32, f32)`),
insertion `FUN_0067ce68` dans une map, lecture par clé `FUN_0067cd78`
(retourne la valeur, avec logique `+12.5`/repli). Le détail des clés (ex.
`(2, 10.0)`, `(3, 10000.0)`) n'est pas relié à un appelant sémantique
identifié. Parseur Rust : `tables::parse_indexed_floats`.

### 1.8 Autres tables liées à l'économie (déjà décodées)

- `21_023` / `21_025` : bonus VIP par niveau (voir `19-vip-animal-tiers-npcs.md`
  et `vip.rs`) ; clés et valeurs re-vérifiées depuis `FUN_007fcb1c`,
  `FUN_007fc924`, `FUN_007fdd20`, `FUN_007fe054` (§3.2).
- `21_016` : coût des projets/« holiday kits » par niveau, via
  `FUN_0071cfac(entity, level, &prix)` ; l'achat se fait au niveau
  `niveau_courant + 1` (`FUN_0071d530`, §3.6). Parseur `projects.rs`.
- `21_013` (`FUN_007c6294`, clé + 2 `u16` → `u64`), `21_027` (`FUN_007c6480`,
  clé + 11 `u16` + `u32`), `21_030` (`FUN_0082e2e8`, niveaux d'animaux,
  `animal_levels.rs`), `21_014` (événements saisonniers, `FUN_007c602c`), `21_022`
  (niveaux VIP), `21_024` (animaux VIP) : voir `08-tables.md` et
  `19-vip-animal-tiers-npcs.md`.
- `21_006` (24 o : `count=1` puis `2,2,1,2,15`) : non décodé, hors schéma
  d'économie confirmé.

## 2. Portefeuille du joueur (devises) — confiance haute (structure) / moyenne (encodage)

- Ajout : `FUN_008085cc(portefeuille, type, montant, …, notifier=true)`.
  Types : index de slot `< 10` (10 devises). Borne : `0 .. 0x7ff89ec0`
  (clamp ; la valeur exacte de la borne haute est lue telle quelle dans le
  décompileur). Lecture : `FUN_00808580(portefeuille, type)`.
- Stockage : deux tableaux parallèles, valeurs courantes et valeurs encodées
  (offsets `+0x48`… / `+0x70`…). `FUN_00808484` décode et `FUN_0080951c`
  encode : XOR `0x9d9d9d9d`, inversion des 32 bits, puis permutation de bits
  SIMD (`_DAT_01658600` / `_UNK_01658608`), masque `0x7fffffff`.
  L'algorithme exact n'est **pas encore réimplémenté** (voir limites) ; la
  paire encode/décode est réversible (utilisée par les prix `+0x54`/`+0x58`
  de `21_002` et par les sauvegardes).
- Notification : `FUN_008085cc` prévient les abonnés quand un solde change.

## 3. Formules confirmées

### 3.1 Prix et monnaie

- Prix affiché d'un élément : `prix_effectif = price2 si != 0 sinon price`
  (`FUN_006ae35c`, `21_002`).
- Débit : `FUN_008085cc` avec le signe négatif, après contrôle de solde.

### 3.2 Modificateurs VIP — formule générique — confiance haute

Toutes les fonctions de modification (voir tableau ci-dessous) appellent
`FUN_007fe054(manager, clé)` pour obtenir le pourcentage cumulé du joueur,
avec `DAT_01658630 = 100.0f` (vérifié en mémoire : `0x42c80000`), puis :

```
resultat = valeur + (int)((float(valeur) * float(pct)) / 100.0f)
```

`pct` négatif = réduction ; la troncature flottante est celle du cast C
`(int)` (vers zéro). Pour `CollectTimers_Reduced` (`FUN_0049aee4`), la fonction
retourne `base*pct/100` et l'appelant `FUN_0073d19c` stocke
`base + base*pct/100 (+ param_2)`, soit la même formule. Implémentation
pure : `tables::vip_adjust_percent`.

Clés et fonctions (`FUN_007fe054` matche la clé et le niveau VIP, `+0x68`) :

| Clé | Fonction | Effet |
|---|---|---|
| `DecoBonus_Increase` | `FUN_0049a1fc` | bonus de décoration (float) |
| `AnimalFamilyMembersPrice_Discount` | `FUN_0049ac34` | prix des membres de famille d'animaux |
| `HabitatCustomizationPrice_Discount` | `FUN_0049ace0` | personnalisation d'habitat |
| `DailyRewardCoin_Increase` | `FUN_0049ad8c` | pièces du bonus quotidien |
| `LandExpansionPrice_Discount` | `FUN_0049ae38` | extension de terrain |
| `CollectTimers_Reduced` | `FUN_0049aee4` | réduction des durées de collecte |
| `Coin_AnimalsAndBuildings` | `FUN_0049af88` | pièces des animaux/bâtiments |
| `XP_AnimalsAndBuildings` | `FUN_0049b034` | XP des animaux/bâtiments |
| `Coin_Quest` | `FUN_0049b184` | pièces de quête |
| `XP_Quest` | `FUN_0049b230` | XP de quête |
| `NeverLoseDailyBonus` | `FUN_0049b2dc` | conserve le bonus quotidien (booléen) |
| `FreeUnlockDinoWorld` | `FUN_0049b358` | sous-prix / déblocage Dino World à 0 |

Valeurs `21_023` (boosts quêtes et animaux/bâtiments, par niveau VIP) depuis
`FUN_007fcb1c`/`FUN_007fdd20` (déjà listées dans `19-vip-animal-tiers-npcs.md`) :
kind 14 `coin_level_up` 15/30/60/80/100 (VIP1..5) ; kind 13 `xp_quest`
4/4/8/10 ; kind 12 `coin_quest` 4/4/8/10 ; kind 11 `xp_ani_fun` 5/10/15/20/25 ;
kind 10 `coin_ani_fun` 5/10/15/20/25 ; kind 9 `timer_reduction`
−10/−10/−25 (VIP3..5) ; kind 8 `deco_bonus` 25/25/75/100 ; kind 7
`expansion_discount` −15/−30 (VIP4..5) ; kind 6 `daily_reward_increase`
25/25/50/50/100 ; kind 5 `hab_custom_discount` −50/−50/−100 (VIP3..5) ;
kind 4 `family_discount` −15/−30 (VIP4..5) ; kind 3 `never_lose_daily_bonus` 1
(VIP5) ; kind 2 `free_unlock_dino_world` 1 (VIP3..5) ; kind 1 `mystery_box`
7/6/5/4 (VIP2..5) et `game_enhancement` 100 (clé `XP_Game_Enhanced`, niveau
`ENHANCEMENT`).

### 3.3 Nourrissage — `FUN_0070df88` — confiance moyenne/haute

```
montant = player[+0x1ac] × multiplicateur_etape
etape = *(short*)(objet + 0xec) : 1 → ×1, 2 → ×2, 3 → ×3, 4 → ×5
```

- Crédit : `FUN_004e15ac(objet, 8, montant, 1, …)` (récompense) et
  `FUN_007d5720(manager, 2, montant, …)` — catégorie `2` = `FEEDING` (`21_019`,
  id 704, kind 2).
- Quête : type `18` (= `DAILY_EVENTS` 703/kind 18).
- Son : `sfx_ui_jumpout_item`. Événement : `FUN_0083711c(0x50b2, …)`.
- `player[+0x1ac]` = valeur de base du nourrissage (champ de sauvegarde
  joueur, non localisé plus avant).

### 3.4 Ramassage/récolte — `FUN_00710a04` et `FUN_0070d9e0` — confiance haute

Pièces (`FUN_00710a04`) :

```
base = rendement objet (ints[4] du template, `21_001`)
bonus_pct = *(int*)(objet + 0x27c)    # bonus de décoration courant
pieces = base + (base * bonus_pct) / 100   # entier, arrondi par division
crédit `FUN_004e15ac(objet, 0, pieces, …)` ; XP `FUN_007d5720(manager, 8, xp, …)`
```

XP (`FUN_0070d9e0`) :

```
xp = ints[5] du template (`21_001`)
etape = *(short*)(objet + 0xec) :
  2 → xp × 1,25
  3 → xp × 1,5
  4 → (xp + bonus FUN_007f8318) × 2
puis VIP `XP_Game_Enhanced` : xp = xp + (xp * pct) / 100   # entier
puis VIP `XP_AnimalsAndBuildings` (`FUN_0049b034` sur xp)
```

Confiance : haute pour l'enchaînement et les constantes lues (`+0xec`,
`+0xfc`, `+0x100`, `+0x27c`, divisions entières) ; moyenne pour l'auteur
exact du bonus `FUN_007f8318` en étape 4 (effet additionnel avant
doublement). Les branches étoile/étape et les minuteurs `300002`
(`fun_stonedrawingwall`, `ints[0]`) sont dans `FUN_00710a04`.

## 4. Personnalisation d'habitat et prix réduits — confiance moyenne

`FUN_004d1da8` et `FUN_004d5a1c` appliquent :

- `FUN_0049ace0` (`HabitatCustomizationPrice_Discount`) à l'opposé du prix
  `21_002` de l'habitat (`-*(int*)(record + 0x34)`) ;
- au cas `0xc` (`iVar12 == 0xc`), au prix alternatif `-*(int*)(record + 0x5c)` ;
- `FUN_0049ac34` (`AnimalFamilyMembersPrice_Discount`) au prix de famille ;
- `FUN_0049b358` (`FreeUnlockDinoWorld`) au déblocage Dino World.

Avec VIP 5 (`HabitatCustomizationPrice_Discount = -100`), le prix tombe à 0
(personnalisation gratuite). Confirme l'usage de `+0x34` et `+0x5c` de `21_002`.

## 5. Projets / kits de vacances — `FUN_0071d530`, `FUN_0071cfac` — confiance moyenne

- Obtention du prix : `FUN_0071cfac(entité, niveau_courant + 1, &prix)` dans
  `21_016` (parseur `projects.rs`).
- Contrôle et débit de la devise, puis progression de quête de kind `0x34`,
  puis récompense `FUN_0083d484`.
- La complétion incrémente le niveau du projet d'un cran (prix du niveau
  suivant dans `21_016`).

## 6. Niveau et récompenses — confiance partielle

- Seuils d'XP : `21_011` (§1.4) ; XP de collecte et de quête via §3.2 et §3.4.
- Bonus de niveau : `21_023` kind 14 `coin_level_up` (15/30/60/80/100 % pour
  VIP1..5) augmente les pièces reçues au passage de niveau.
- Bonus quotidien : kind 6 `daily_reward_increase` (+25/+25/+50/+50/+100 %),
  kind 3 `never_lose_daily_bonus` (VIP5), kind 1 `mystery_box`
  (7/6/5/4 tirages pour VIP2..5) ; sauvegarde associée `IceAgeDailyBonus`
  (références chaîne `0x165cc0e` ; fonctions `FUN_004bd900`, `FUN_004b5e8c`).
- La pièce de sauvegarde `IceAgeInventory` est référencée en `0x165cb53`
  (`FUN_004b9cac`, `FUN_004b9620`, `FUN_004b53b0`, `FUN_007abba4`) ; ses
  champs ne sont pas décodés ici (hors du périmètre de décompilation E1,
  voir limites). L'inventaire côté boutique correspond aux entrées `21_002`.

## 7. Accélérations / « rush » — partiel, confiance moyenne/basse

- `globalAnimalRushCostMultiplier` : lu dans le JSON LiveOps
  (`FUN_007f91c8`), calcule `pow(t_sec, exposant) * facteur` plafonné à 100 %
  avec contrôle de niveau (`player + 100 - 7 > 3`). Coût en œufs
  `ANIMAL_LEVEL_RushAmount_Acorns` (chaîne `0x586618`) — formule d'appel non
  localisée (voir limites).
- `RushAllPercentageDiscount` : JSON LiveOps (`FUN_007b60e8`, `FUN_008ac9c4`,
  `FUN_008c4738`).
- `GameAcceleration` : JSON LiveOps (`FUN_008731cc`, motif minigame).
- `MainRushCollectTimer` : référencé par `FUN_005faf64 @ 0x5faf64`
  (décompilation indisponible/timeout) et appelants non nommés `0x577054`,
  `0x5722d8`, `0x59589c`.
- `CollectTimers_Reduced` (VIP) réduit les durées (§3.2) ; `PROD_TIME`
  (`21_019`, id 708, kind 22) sert de récompense de réduction de temps de
  production.

## 8. Limites et points ouverts

1. **Zone de code non analysée** : `0x4c4250–0x4c5200` (chargeurs de tables) et
   `0x585xxx–0x587xxx` (logique de rush) n'ont pas de fonctions définies dans
   le projet Ghidra `iav` en lecture seule. Impossible de créer des fonctions
   sans copier le projet (743 Mo). Les formules de rush et d'accélération
   restent donc partielles.
2. **Encodage du portefeuille** : `FUN_00808484`/`FUN_0080951c` décrits mais
   pas réimplémentés (permutation SIMD des bits) ; nécessaire pour lire/écrire
   les soldes et les prix encodés en sauvegarde.
3. **Champs non nommés** : `tag` (`21_002 +0x30`), `field_44`, `field_48`,
   `field_4c`, `ints[3]`/`ints[6]`/`ints[7]` de `21_001`, rôle de `21_000`,
   de `21_029` et de `21_015`.
4. **Inventaire et bonus quotidien** : chaînes de sauvegarde localisées
   (`IceAgeInventory`, `IceAgeDailyBonus`), contenu non décodé ici.
5. `prices.rs` reste décalé d'un `u32` (documenté) ; le corriger demande de
   toucher un fichier hors périmètre E1.
6. Aucune de ces formules n'a été testée en jeu : seuls le décompileur et les
   tables réelles constituent la provenance (tests synthétiques Rust).

## 9. Parseurs ajoutés (`crates/reborn-formats/src/tables.rs`)

| Symbole | Table | Test synthétique |
|---|---|---|
| `parse_shop_entries` + `ShopEntry::effective_price` | `21_002` | `economy_tests::parses_shop_entry_and_effective_price`, `rejects_shop_extended_and_truncated` |
| `parse_indexed_floats` + `IndexedFloat` | `21_000` | `economy_tests::parses_indexed_floats` |
| `parse_level_progress` + `LevelProgressDef` | `21_029` | `economy_tests::parses_level_progress` |
| `parse_frenzy_config` + `FrenzyConfig`/`FrenzyBracket`/`FrenzyOutcome` | `21_015` | `economy_tests::parses_frenzy_config_with_outcomes` |
| `vip_adjust_percent` (fonction pure) | formule §3.2 | `economy_tests::vip_percent_matches_game_truncation` |
