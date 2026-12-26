# 33 — Boutique, inventaire, décorations et bâtiments fun

État au 26 décembre 2026 (tâche B2, branche `agent/boutique-inventaire`).

## Sources et méthode

- Binaire : `lib/arm64-v8a/libiceage.so` de l'APK possédé par l'utilisateur,
  base Ghidra `0x100000`, projet copié en `/home/yatomi/tmp/ghidra_proj_b2`
  (ouvert avec `analyzeHeadless -readOnly`).
- Tables : `~/iav-cache/tables/21_000.bin`, `21_001.bin`, `21_002.bin`
  (cache local hors dépôt, lecture seule).
- Aucun asset, texte, sauvegarde ni code Gameloft n'est copié dans le dépôt.

Niveaux de confiance : **haute** (lu directement dans le décompileur et vérifié
sur la table réelle), **moyenne** (schéma vérifié, sémantique déduite),
**basse** (non confirmé).

## 1. Boutique, prix effectif et format étendu (`21_002` / `IceAgeMarketPrices`)

- Parseur de table : `FUN_006681ac @ 0x6681ac`, chargeur `FUN_006ae35c @ 0x6ae35c`,
  recherche par nom `FUN_006ad93c @ 0x6ad93c`. **Confiance haute.**
- Deux modes de lecture dans `FUN_006681ac` :
  - **Court** (`param_3 = 1`, `21_002.bin` livré, 621 entrées) : déjà documenté
    dans `24-economy.md` §1.1. `FUN_006ae35c` force `+0x68 = 1` ;
    `FUN_00667f20 @ 0x667f20` initialise `+0x6b = 1` (visible).
  - **Étendu** (`param_3 = 0`, cache local **`IceAgeMarketPrices`** chargé par
    `FUN_004b8598 @ 0x4b8598`, ou enregistrement commençant par le marqueur
    `1_000_000`) : insère entre `id (+0x40)` et `field_48 (+0x48)` les champs
    `u8 flag_68`, `u64 start_ts (+0x08)`, `u64 end_ts (+0x10)`, `u8 flag_69`,
    `u32 field_5c`, `u8 visible (+0x6b)`. **Confiance haute** (schéma) /
    **moyenne** (sémantique exacte des drapeaux `+0x68`/`+0x69`).
- **Prix effectif avec solde globale** (`FUN_00668864 @ 0x668864`) —
  **confiance haute** :
  - Lit et compare les copies obfusquées `+0x54` / `+0x58` via `FUN_00808484`
    (protection anti-triche : remonte `+0x34`/`+0x38`/`+0x50` si la copie est
    supérieure).
  - Applique le pourcentage de solde global `sale_pct` stocké à
    `shop_mgr + 0x108` (`DAT_01658630 = 100.0f` vérifié en binaire) :
    ```
    si price < price2 :
        effective = min(price, (int)(float(price2) * (sale_pct / 100.0f)))
    sinon :
        effective = (int)(float(price) * (sale_pct / 100.0f))
    ```

## 2. Devises de boutique (`ShopEntry::flags` à `+0x6c`)

Confirmées par `FUN_004e2bd0 @ 0x4e2bd0` (achat membre de famille) et
`FUN_004dcfd0 @ 0x4dcfd0` (achat/placement) — **confiance haute** :

| `flags` (`+0x6c`) | Slot portefeuille | Usage |
|---|---|---|
| `0` | `0` | pièces (coins) |
| `1` | `1` | glands (acorns) |
| `2` | `5` | coût spécial (`field_5c` quand `tag == 2` dans `FUN_004dcfd0`) |
| `3` | `3` | devise d'événement |
| `5` | `5` | devise slot 5 |

Distribution dans `21_002.bin` (621 entrées) : `flags=1` : 387, `flags=0` : 215,
`flags=3` : 18, `flags=2` : 1.

## 3. Achat, placement et membres de famille

- **Placement / achat** (`FUN_004dcfd0 @ 0x4dcfd0`) — **confiance haute** :
  - Si hors inventaire (`game + 0xa45 == 0`) :
    - Si `shop.tag == 2` (`*piVar17 == 2`) : slot `5`, coût `shop.field_5c`
      (`+0x5c`).
    - Sinon : slot `shop.flags` (`+0x6c`), coût `FUN_00668864(shop)`.
    - Vérifie le solde via `FUN_008087d0(wallet, slot, -cost)` ; si
      insuffisant, joue `sfx_ui_denied`.
    - Débite via `FUN_008085cc` sauf pour `type == 0` (animaux, débités lors de
      la confirmation/achat de famille `FUN_004e2bd0`).
    - Joue `sfx_ui_place_building`.
  - Si depuis l'inventaire (`game + 0xa45 != 0`) : coût `0`, appelle
    `FUN_0069e680(inv_mgr, &name, 1)`.
  - Transfère le bonus de décoration courant (`preview + 0x27c` →
    `entity + 0x27c`) puis déclenche `FUN_00499c54`.
- **Achat de membre de famille d'animal** (`FUN_004e2bd0 @ 0x4e2bd0` +
  `FUN_0049ab18 @ 0x49ab18`) — **confiance haute** :
  - Remise lue dans `21_000.bin` : clé `798` (`0x31e`) pour le membre 1,
    `799` pour le membre 2, `800` pour le membre 3 (toutes à `0.0` dans la
    table livrée).
  - Constante `DAT_01658650 = 0.01f` vérifiée en binaire (`0x3c23d70a`).
  - Formule :
    ```
    price = price - (int)((pct * 0.01f) * float(price))
    ```
  - Suivie de la remise VIP `AnimalFamilyMembersPrice_Discount`
    (`FUN_0049ac34 @ 0x49ac34`).

## 4. Vente (`FUN_006f1a90 @ 0x6f1a90`)

**Confiance haute.**

- Joue `sfx_ui_sell`.
- Crédite toujours le slot **`0` (pièces)** de `*(int *)(template + 0xf4)`,
  qui correspond exactement à **`ints[3]`** dans `21_001.bin` (`FUN_006658e4 @ 0x6658e4`).
- Enregistre la transaction via `FUN_006d79c0`, met à jour les quêtes de type
  `2` et `0x2c` (44), émet l'événement analytique `0x5131`.
- Statistiques observées sur les tables livrées (`21_001` × `21_002`) :
  - 113 / 153 objets achetés en pièces (`flags=0`) remboursent exactement **5 %**
    du prix d'achat (`ints[3] / price == 0.05`).
  - Les animaux (`type=0`) remboursent **50** pièces fixes (ou `0`).
  - Les décorations/bâtiments fun achetés en glands (`flags=1`) remboursent
    **5** pièces fixes (153 entrées) ou `0` (136 entrées).

## 5. Décorations et aura de bonus (`FUN_00499c54 @ 0x499c54`)

**Confiance haute.**

- Mapping exact `21_001.bin` confirmé dans `FUN_006658e4 @ 0x6658e4` :
  - `ints[0..7]` → offsets `+0xe8..+0x104` (attention : l'ancienne note
    `24-economy.md` §1.2 décalait les offsets d'un mot de 4 octets ;
    `ints[3]` = `+0xf4` = remboursement vente / XP achat, `ints[4]` = `+0xf8` =
    pièces récolte, `ints[5]` = `+0xfc` = XP récolte, `ints[7]` = `+0x104` =
    **bonus de décoration %**).
  - `+0x13a` (`u16`) est lu en premier (hauteur), puis `+0x13c` (`u16`, largeur).
- Chaque entité placée de type `2` (`deco`/`env`) avec `ints[7] != 0` crée un
  rectangle d'aura (`FUN_008696e4 @ 0x8696e4`) étendu de **3 tuiles de chaque
  côté** :
  ```
  aura_x = x - 3,  aura_y = y - 3
  aura_w = width + 6,  aura_h = height + 6
  ```
- Test de chevauchement strict (`FUN_008696fc @ 0x8696fc`) :
  ```
  aura_x < tx + tw && tx < aura_x + aura_w &&
  aura_y < ty + th && ty < aura_y + aura_h
  ```
- Cibles éligibles : `type == 0` (animaux), `type == 1` (bâtiments fun), ou
  `type == 3 && subtype ∈ {0, 7, 9}` (bâtiments spéciaux).
- Bonus cumulé (avec remise/boost VIP `DecoBonus_Increase`,
  `FUN_0049a1fc @ 0x49a1fc`) :
  ```
  total += (float(bonus_pct) * float(vip_pct)) / 100.0f + float(bonus_pct)
  entity_bonus = iround(total)   // arrondi au demi loin de zéro, stocké à +0x27c
  ```
- Le bonus maximal atteint dans le village est stocké à `game + 0x11e78` (utilisé
  pour la quête kind `0x2d` = 45).
- Distribution `ints[7]` des 234 entrées `deco_*` : de `0` (1) à `50` (2),
  valeurs fréquentes : `20` (59), `15` (38), `30` (26), `10` (22), `25` (17).

## 6. Bâtiments fun (`21_001.bin`, `type = 1, subtype = 0`)

- 95 entrées dans `21_001.bin` (`type=1, subtype=0` pour toutes), 89 entrées
  dans `21_002.bin`. **Confiance haute.**
- Utilisent les mêmes champs économiques que les animaux :
  - `ints[0]` (`+0xe8`) : durée de production (ms).
  - `ints[3]` (`+0xf4`) : XP de placement et remboursement de vente en pièces
    (5 % du prix en pièces).
  - `ints[4]` (`+0xf8`) : rendement en pièces au ramassage.
  - `ints[5]` (`+0xfc`) : rendement en XP au ramassage.
  - Reçoivent le bonus de décoration à `+0x27c` (`FUN_00499c54`).

## 7. Inventaire (`IceAgeInventory`)

Fonctions décompilées : `FUN_0069d8e8` (reset), `FUN_0069d9d0` (compteur),
`FUN_0069dd68` (ajout), `FUN_0069e680` (retrait), `FUN_0069edb4` (écriture),
`FUN_0069f010` / `FUN_00787c7c` / `FUN_00832e9c` (lecture) — **confiance haute**.

- Seuls les templates avec `type <= 3` (`ani=0`, `fun=1`, `deco/env=2`,
  `spe=3`) sont acceptés (`if (3 < type) return;` dans `FUN_0069dd68`). Les
  habitats (`type=4`) ne vont jamais en inventaire.
- Deux seaux mémoire (`0` et `1`) selon le monde actif (`game + 0x11fe8`,
  village principal vs Dino World).
- Au retrait (`FUN_0069e680`), un animal (`type == 0`) décrémente de **4**
  unités (ou tombe à 0 s'il en reste `< 4`). Les autres types décrémentent du
  nombre demandé et échouent si `stock < demandé`.
- Format binaire déchiffré par XTEA (`FUN_00787c7c` + `FUN_00832e9c`) :
  ```
  i32 first
  si first < 0 : version = -(first as i16), u32 count
  sinon        : version = 1, count = first
  count × (str name, i32 quantity)
  si version > 1 :
      u32 kv_count
      kv_count × (str key, str value)
  ```

## 8. Conditions de disponibilité et limites

- `ShopEntry::category` (`+0x64`, `u16`, plage `0..90` dans `21_002.bin`)
  correspond au niveau minimum requis pour les objets en pièces (159 / 167
  entrées `> 0` ont `flags == 0`). **Confiance moyenne** (la vérification UI
  comparant `player.level >= category` n'a pas été décompilée).
- `IceAgeMarketPrices` (`FUN_004b8598`) ajoute une fenêtre temporelle
  (`start_ts`/`end_ts`) et les drapeaux `+0x68`/`+0x69`/`+0x6b` (`visible`).
- **Limites** :
  - L'UI de boutique complète (onglets, tri, filtrage `holiday`) et la
    fonction de comparaison exacte de `category` (`+0x64`) n'ont pas été
    décompilées.
  - Les formules ci-dessus sont couvertes par des tests unitaires synthétiques
    Rust mais n'ont pas été testées en jeu.
  - La correspondance `nom d'entité` → atlas BSPRITE reste hors périmètre B2.
