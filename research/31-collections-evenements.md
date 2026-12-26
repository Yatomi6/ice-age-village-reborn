# 31 — Collections, succès et événements datés (Ghidra + tables)

Analyse statique de `libiceage.so` (Ghidra headless, lecture seule, copie
privée, base `0x100000`) croisée avec les tables décodées dans
`~/iav-cache/tables/` et le fichier `.LANG` (`22.pak_000.bin`).

Échelle de confiance :
- **Haute** : décompilé dans `libiceage.so` **et** validé sur la table binaire.
- **Moyenne** : déduit d'une seule source (table ou code partiel).
- **Basse** : hypothèse / non observé dans le binaire client.

---

## 1. Collections (`21_012` et `IceAgeCollections`)

### 1.1 Schéma de `21_012` (32 entrées, 4 616 o, 4 octets nuls terminaux)

Chargeur : `FUN_0082fccc` (`0x0082fccc`) → boucle `u32 count`, puis
`FUN_00830cb8` (`0x00830cb8`) par enregistrement (objet `0xe0` o). **Confiance : Haute.**

| Champ | Type | Offset objet | Sémantique confirmée | Provenance |
|---|---|---|---|---|
| `name` | str | `+0x00` | Identifiant (`collect_01`…) | `FUN_00830cb8`, `21_012` |
| `loc_name` | str | `+0x18` | Clé `.LANG` (`Collection_Collect_XX_Name`) | `FUN_00830cb8`, `22.pak_000` |
| `loc_desc` | str | `+0x30` | Clé `.LANG` (`Collection_Collect_XX_Desc`) | `FUN_00830cb8`, `22.pak_000` |
| `slots[0..4]` | 4 × str | `+0x48, +0x60, +0x78, +0x90` | Animaux ou décorations requis (vide autorisé) | `FUN_00830cb8`, `FUN_0083114c` |
| `acorns` *(anciennement `tier`)* | u32 | `+0xc0` | **Récompense en glands** (`currency_id = 1`) : 1, 5, 10 ou 15 | `FUN_004cbb10`, `FUN_00831a60`, `FUN_008085cc` |
| `coins` *(anciennement `reward`)* | u32 | `+0xc4` | **Récompense en pièces** (`currency_id = 0`) : 5 000 à 200 000 | `FUN_004cbb10`, `FUN_00831a68`, `FUN_008085cc` |
| `bonus` | str | `+0xa8` | Élément bonus débloqué (ex. `ani_piranha`), vide sinon | `FUN_004cbb10`, `FUN_00831a78` |
| `id` | u32 | `+0xcc` | Identifiant unique (ex. `20587`) transmis au popup | `FUN_004cbb10`, `FUN_00831aa8` |
| *(champ interne non lu)* | u32 | `+0xc8` | Jetons saisonniers (`currency_id = 5`, toujours 0 dans `21_012`) | `FUN_004cbb10`, `FUN_00831a70` |

Note : `FUN_00830ec0` (`0x00830ec0`) rejette toute collection dont l'un des
slots ou le bonus est absent du catalogue de templates (`FUN_006844a4`).

### 1.2 Barèmes et contenu de `21_012`

Validation sur les 32 entrées (`~/iav-cache/tables/21_012.bin`). **Confiance : Haute.**

- Répartition des récompenses en glands (`+0xc0`) : `1` (×9), `5` (×11), `10` (×8), `15` (×4) → **204 glands** au total.
- Récompenses en pièces (`+0xc4`) : 5 000 à 200 000 → **3 760 000 pièces** au total.
- Collections avec élément bonus (`+0xa8 != ""`) : **8** (`collect_01`, `collect_03`, `collect_05`, `collect_07`, `collect_09`, `collect_11`, `collect_13`, `collect_15`).
- Collections basées sur des décorations (`deco_*`) : **3** (`collect_27`, `collect_28`, `collect_35`).
- Toutes les clés `loc_name`/`loc_desc` (64 clés) existent dans `22.pak_000.bin`.
- 16 clés `.LANG` supplémentaires (`Collection_Collect_{18,21,32,33}_*` et 4 collections promotionnelles : `Alpenliebe`, `Dannon`, `MacDonalds`, `Post`) sont présentes dans `22.pak_000.bin` mais absentes de `21_012` (total : 80 clés `Collection_*`).

### 1.3 Déclencheur de progression et complétion

Fonctions : `FUN_0082fa58` (`0x0082fa58`), `FUN_008316cc` (`0x008316cc`), `FUN_00831ab0` (`0x00831ab0`), `FUN_004cbb10` (`0x004cbb10`). **Confiance : Haute.**

1. À l'événement gameplay (`FUN_0082fa58(manager, obj)`), le moteur recherche le template (`FUN_00683f84`).
2. Pour chaque collection non encore complète (`FUN_00831ab0 == 0`) :
   - Si `*(short*)(template + 0x30) == 0` (animal/élément évolutif) : affecte le slot correspondant à `*(short*)(obj + 0xec)` (stade de croissance/maturité).
   - Sinon (`*(short*)(template + 0x30) != 0`, ex. décoration) : affecte le slot à **`4`** directement.
3. Condition exacte de complétion (`FUN_00831ab0`) :
   - `slot_state[0] == 4` (`+0xd0`)
   - ET pour `i ∈ {1, 2, 3}` : `slot_name[i] == ""` OU `slot_state[i] == 4`.
4. À la complétion, si le drapeau monde correspondant vaut `0` (`manager + 0x60` pour Ice World, `manager + 0x61` pour Dino World selon `*(char*)(game + 0x11fe8)`) :
   - Ajoute la collection à la file de notification (`FUN_00830428`).
   - Appelle `FUN_004cbb10` qui crédite :
     - glands (`currency_id = 1`, `+0xc0`)
     - pièces (`currency_id = 0`, `+0xc4`)
     - jetons saisonniers (`currency_id = 5`, `+0xc8`)
     - élément bonus via `FUN_004cbc88(village, bonus, 1)` s'il existe dans le catalogue
     - popup de récompense via `FUN_0083dba0(acorns, coins, col_id, bonus_template_id)`
   - Si `*(short*)(template + 0x30) != 0`, appelle `FUN_004cbab0` (`0x004cbab0`).

Remarque `FUN_008085cc` (`0x008085cc`) : le plafond de chaque devise est `0x7ff89ec0` (`2 147 000 000`).

### 1.4 Format de sauvegarde `IceAgeCollections`

Chargeur : `FUN_004b9910` (`0x004b9910`, XTEA `0x7fa1e9`) → `FUN_0082feac` (`0x0082feac`).
Sauvegarde : `FUN_004b599c` (`0x004b599c`, XTEA `0x7fa1e9`) → `FUN_0082fe04` (`0x0082fe04`).
Réinitialisation : `FUN_004b9d78` (`0x004b9d78`), `FUN_0082f138` (`0x0082f138`). **Confiance : Haute.**

- `str version` : `"Collections-Version:1.1.7"` (si différente, rewind à 0 et marque `"Collections-Version:Unkno"`).
- `u32 count`
- Pour chaque entrée :
  - `str name`
  - **`4 × u32` little-endian** (`FUN_00830dcc` / `FUN_00830d64`), soit les **16 octets** précédemment jugés opaques : état individuel des slots 0..3 (`+0xd0, +0xd4, +0xd8, +0xdc`).
- **2 octets terminaux** (uniquement quand `version == "Collections-Version:1.1.7"`) :
  - `u8 flag_ice_world` (`manager + 0x60`)
  - `u8 flag_dino_world` (`manager + 0x61`)

---

## 2. Succès (`21_005` et `IceAgeNewAchievements`)

### 2.1 Schéma exact de `21_005` (37 entrées, 4 168 o, 4 octets nuls terminaux)

Parseur : `FUN_0083203c` (`0x0083203c`), sérialiseur : `FUN_00831f60` (`0x00831f60`).
Remplace l'interprétation antérieure `vals: [u32; 6]` (même taille totale de 24 o). **Confiance : Haute.**

| Champ | Type | Offset objet | Sémantique | Provenance |
|---|---|---|---|---|
| `name` | str | `+0x00` | Identifiant (`collect_01`, `level_01`, `dino_explorer`) | `FUN_0083203c`, `21_005` |
| `kind` | u32 | `+0x70` | `0` = spécial (`dino_explorer`), `1` = collection, `2` = niveau | `FUN_0083203c`, `21_005` |
| `loc_title` | str | `+0x18` | Clé `.LANG` (`Achievement_Title_AchievementN`) | `FUN_0083203c`, `22.pak_000` |
| `loc_desc` | str | `+0x30` | Clé `.LANG` (`Achievement_Desc_AchievementN`) | `FUN_0083203c`, `22.pak_000` |
| `reference` | str | `+0x48` | Nom de collection (`kind == 1`), vide sinon | `FUN_0083203c`, `21_005` |
| `threshold` | u32 | `+0x60` | Seuil de niveau (`kind == 2`) : 5, 10, 20, …, 110 | `FUN_0083203c`, `21_005` |
| `sort_order` | u16 | `+0x74` | Rang 0..36 | `FUN_0083203c`, `21_005` |
| `sns_id` | u16 | `+0x76` | ID transmis à `ClientSNSInterface::gotAchievement(sns, 0xc, to_str(sns_id))` | `FUN_008321a8` |
| `icon_id_1` | u32 | `+0x64` | ID de ressource/icône 1 | `FUN_0083203c` (Moyenne) |
| `icon_id_2` | u32 | `+0x68` | ID de ressource/icône 2 | `FUN_0083203c` (Moyenne) |
| `badge_id` | u32 | `+0x6c` | ID de badge/trophée | `FUN_0083203c` (Moyenne) |
| `extra_a` | u16 | `+0x78` | Constante `902` (`0x0386`) sur les 37 entrées | `FUN_0083203c`, `21_005` (Moyenne) |
| `extra_b` | u16 | `+0x7a` | Index interne (0..37) | `FUN_0083203c`, `21_005` (Moyenne) |

### 2.2 Répartition et couverture `.LANG`

- `kind = 0` : **1** (`dino_explorer`)
- `kind = 1` : **24** (référencent `collect_01..collect_17`, `19`, `20`, `22..26`). Les 8 collections `collect_27..31`, `collect_34..36` n'ont **aucun** succès associé.
- `kind = 2` : **12** (`level_01..level_12`, paliers 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110).
- 100 % des 74 clés `loc_title`/`loc_desc` existent dans `22.pak_000.bin` (+ 1 clé UI `Achievement_Popup_Complete`, total 75 clés `Achievement_*`).

### 2.3 Format de sauvegarde `IceAgeNewAchievements`

Chargeur : `FUN_004b9798` (`0x004b9798`, XTEA `0x7fa1e9`) → `FUN_00669994` (`0x00669994`) → `FUN_00831c9c` (`0x00831c9c`).
Sauvegarde : `FUN_004b5a80` (`0x004b5a80`, XTEA `0x7fa1e9`) → `FUN_00831c20` (`0x00831c20`).
Réinitialisation : `FUN_004b9e2c` (`0x004b9e2c`), `FUN_00668b70` (`0x00668b70`). **Confiance : Haute.**

- `u32 count`
- Pour chaque entrée :
  - `str name`
  - **`u8 unlocked`** (`*(uint8*)(entry + 0x7c)`, `FUN_00832118` / `FUN_00832150`).
    Ce n'est **pas** un octet nul de terminaison : lorsqu'il vaut `1`,
    `FUN_00669994` appelle `FUN_008321a8` (`0x008321a8`) pour notifier le SNS.

---

## 3. Événements saisonniers et événements datés

### 3.1 Table `21_014` — thèmes saisonniers (7 entrées, 144 o)

Aucune date de début/fin n'est présente dans cette table. **Confiance : Haute.**

| # | Nom | `a` (u32) | `b` (u16) | `c` (u32) |
|---|---|---|---|---|
| 0 | `XMAS` | 401 (`0x191`) | 150 (`0x96`) | 900 (`0x384`) |
| 1 | `HALLOWEEN` | 408 (`0x198`) | 199 (`0xc7`) | 905 (`0x389`) |
| 2 | `VALENTINE` | 403 (`0x193`) | 237 (`0xed`) | 901 (`0x385`) |
| 3 | `EASTER` | 404 (`0x194`) | 193 (`0xc1`) | 902 (`0x386`) |
| 4 | `WORLDCUP` | 406 (`0x196`) | 195 (`0xc3`) | 903 (`0x387`) |
| 5 | `BACK2SCHOOL` | 407 (`0x197`) | 197 (`0xc5`) | 904 (`0x388`) |
| 6 | `FLOWER` | 409 (`0x199`) | 241 (`0xf1`) | 906 (`0x38a`) |

Dans `libiceage.so` :
- `FUN_007c0228` (`0x007c0228`) associe un nom à l'indice `0..7` dans la table `PTR_s_HT_None_01986ac0` (`HT_None`, `XMAS`, `VALENTINE`, `HALLOWEEN`, `EASTER`, `WORLDCUP`, `BACK2SCHOOL`, …).
- `FUN_007c0298` (`0x007c0298`) associe un nom à l'indice `0..1` dans la table `PTR_s_LT_None_01986b00` (`LT_None`, `CIRCUS`).

### 3.2 Table `21_017` — objets d'événement `EASTER` (1 événement, 3 entrées, 280 o)

Parseur de coût/récompense : `FUN_0088cab8` (`0x0088cab8`). **Confiance : Haute.**
Énumération monnaie de ce parseur : `holiday_token = 0`, `coin = 1`, `acorn = 2`.

| Objet | Coût d'achat | Durée (s) | Coût (jeton) | Récompense (jeton) |
|---|---|---|---|---|
| `ferdi_easteregg_test_red` | gratuit | `86400` (24 h) | 1 `holiday_token` | 4 `holiday_token` |
| `ferdi_easteregg_test_orange` | 5 `acorn` | 0 | 5 `holiday_token` | 30 `holiday_token` |
| `ferdi_easteregg_test_blue` | 10 `acorn` | 0 | 10 `holiday_token` | 60 `holiday_token` |

### 3.3 Table `21_028` — `CIRCUS` (1 entrée, 40 o)

Contient l'identifiant `"CIRCUS"` suivi de valeurs numériques fixes (`1000, 239, 58, 2, 238, 99, 2, 238, 99, 1200, 0`). Sémantique des champs non confirmée dans `libiceage.so`. **Confiance : Basse.**

### 3.4 Énumération des devises (`FUN_006b3c2c` @ `0x006b3c2c`)

**Confiance : Haute.**
`0` = `coins`, `1` = `acorns`, `2` = `tokens`, `3` = `hearts`, `4` = `stc_tokens`, `5` = `holiday_tokens`, `7..9` = `lottery_tier_{1,2,3}_tickets`.

### 3.5 Fenêtres datées (LiveOps serveur)

Aucune date/fenêtre calendaire n'est codée en dur dans les tables `21_0xx`.
Les champs `start_date` et `end_date` sont consommés en **JSON LiveOps serveur** :
- `FUN_007e9854` (`0x007e9854`) : compare la configuration de tournoi LiveOps (`start_date`, `end_date`, `tournament.awards[].rank_interval`, `gifts[0].value`).
- `FUN_0066834c` (`0x0066834c`) : lit les tags boutique offline `holiday=<nom>` et `time_limited=<0|1>`.
- `FUN_0076dea4` (`0x0076dea4`) : types de notifications LiveOps (`gift`, `text`, `scrat`, `treetext`, `followtext`, `tree`, `mandatoryrestoresave`, `optionalrestoresave`, `newneighbor`, …).
- Clés `.LANG` présentes dans `22.pak_000.bin` : `MainLiveOpsEventTitle*` (35), `MainLiveOpsHoliday*` (14), `MainCommEvent*` (18), `MainCommunityEvent*` (19), `DailyBonus*` (13), `MessageDailyChallenge*` (23), `MainHolidayGift*` (7), plus les séries `MainLiveOpsSeasonalChristmas*`, `Halloween*`, `Valentines*`, `Easter*`.

**Confiance : Haute** pour l'absence de dates en dur dans les tables locales ; **Basse** pour le calendrier historique exact des événements LiveOps (fourni côté serveur Gameloft).

---

## 4. Limites explicites

- `21_028` (`CIRCUS`) : schéma des entiers après la chaîne non décompilé.
- `21_005` : rôle exact des 3 identifiants `icon_id_1`, `icon_id_2`, `badge_id` et de `extra_a`/`extra_b` non vérifié côté UI/atlas BSPRITE.
- Calendrier réel des événements LiveOps (dates historiques 2012–2017) absent de l'APK ; nécessiterait des captures JSON LiveOps ou des archives externes hors binaire.
- Récompense `bonus` de `21_012` : les mécaniques de placement/habitat après `FUN_004cbc88` n'ont pas été décompilées intégralement.

---

## 5. Précisions T1 (intégration `reborn-core`)

- **Layout exact de `21_017`** (validé sur `~/iav-cache/tables/21_017.bin`, 280 o ; parser `FUN_0088cab8`) :
  - `u32 count` d'événements ;
  - par événement : `str event`, `u32 item_count` ;
  - par objet : `str name`, `str purchase_currency` (vide = gratuit), `u32 purchase_amount`, `u32 duration_seconds`, `u32 cost_count`, `cost_count × (str currency, u32 amount)`, `u32 reward_count`, `reward_count × (str currency, u32 amount)`.
  - **Confiance : Haute** (correspondance octet pour octet des 3 objets `EASTER`).
- **Frontière des fenêtres datées** : le code de `FUN_007e9854` compare `start_date`/`end_date` mais l'inclusivité exacte de la borne de fin n'est pas décompilée. `reborn-core` retient `[start_ms, end_ms)` (fin exclue) comme choix explicite ; **confiance : Basse** sur cette borne, **Haute** sur l'absence de dates en dur dans les tables locales.
- **Déclencheurs de succès** : kind 1 = collection référencée complétée, kind 2 = `level >= threshold` ; kind 0 (`dino_explorer`) n'a aucun déclencheur décodé et reste verrouillé sauf déverrouillage explicite de l'appelant (`AchievementLog::unlock`). **Confiance : Moyenne** pour kind 0.
- **Récompense de collection** : le champ `+0xc8` (jetons saisonniers) n'est pas lu par le parseur `21_012` actuel ; `CollectionReward.holiday_tokens` vaut donc toujours `0` en attendant l'extension du parseur. **Confiance : Haute** (champ toujours 0 dans la table).
