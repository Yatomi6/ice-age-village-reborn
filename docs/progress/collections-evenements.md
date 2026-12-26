# K1 — Collections, succès et événements datés

- **Branche** : `agent/collections-evenements`
- **Base** : `main` (vérifier `git log -1 --oneline` avant fusion)
- **Périmètre** : `research/31-collections-evenements.md`, `research/14-collections.md`, `crates/reborn-formats/src/collections.rs`, `docs/progress/collections-evenements.md`.

## Résultats

- **Collections (`21_012` et `IceAgeCollections`)** :
  - Schéma de `21_012` confirmé par `FUN_00830cb8` (`0x00830cb8`) : le champ `tier` (`+0xc0`) est en réalité la **récompense en glands** (`currency_id = 1`, `FUN_004cbb10`) : 1, 5, 10 ou 15 (total 204 glands, 3 760 000 pièces, 8 animaux bonus, 3 collections de décorations `deco_*`).
  - Les 16 octets de `IceAgeCollections` sont **`4 × u32` LE** (`FUN_00830dcc` / `FUN_00830d64`), état de chaque emplacement (complété = `4`, règle exacte `FUN_00831ab0`).
  - Deux octets terminaux présents pour `Collections-Version:1.1.7` (`FUN_0082feac` / `FUN_0082fe04`) : drapeaux `ice_world` (`+0x60`) et `dino_world` (`+0x61`).
  - `64/64` clés `.LANG` (`Collection_Collect_*`) présentes dans `22.pak_000.bin` (+ 16 clés absentes de `21_012`, dont 4 promotionnelles).
- **Succès (`21_005` et `IceAgeNewAchievements`)** :
  - Schéma exact confirmé par `FUN_0083203c` (`0x0083203c`) : `kind` (`0` = spécial, `1` = collection, `2` = niveau), `threshold`, `sort_order`, `sns_id`, `icon_id_1`, `icon_id_2`, `badge_id`, `extra_a` (902), `extra_b`.
  - L'octet terminal de chaque entrée de `IceAgeNewAchievements` est un **`u8 unlocked`** (`FUN_00832118` / `FUN_00832150`), notifié via `ClientSNSInterface::gotAchievement` (`FUN_008321a8`).
  - `74/74` clés `.LANG` présentes (+ `Achievement_Popup_Complete`). 8 collections (`collect_27..31`, `collect_34..36`) n'ont pas de succès associé.
- **Événements saisonniers et datés** :
  - `21_014` (7 thèmes : `XMAS`, `HALLOWEEN`, `VALENTINE`, `EASTER`, `WORLDCUP`, `BACK2SCHOOL`, `FLOWER`) ne contient **aucune date**.
  - `FUN_007c0228` (8 thèmes `HT_*`) et `FUN_007c0298` (2 thèmes `LT_*` dont `CIRCUS`).
  - `21_017` (`EASTER`, 3 entrées test) décodé via `FUN_0088cab8` (`holiday_token=0`, `coin=1`, `acorn=2`).
  - Les fenêtres datées (`start_date`, `end_date`) sont pilotées côté serveur en **JSON LiveOps** (`FUN_007e9854`).
  - Énumération devises (`FUN_006b3c2c`) et plafond `0x7ff89ec0` (`FUN_008085cc`) documentés.
- **Code** :
  - Helpers compatibles ajoutés dans `crates/reborn-formats/src/collections.rs` (`acorns`, `slot_states`, `is_complete`, `parse/encode_collections_save_with_flags`, `parse/encode_new_achievements_states`, accesseurs typés `AchievementDef`) + 4 tests synthétiques.

## Commandes exécutées

- Copie privée Ghidra : `mkdir -p /home/yatomi/tmp && cp -a /tmp/ghidra_proj /home/yatomi/tmp/ghidra_proj_k1`
- Ghidra headless (`-readOnly`, `-noanalysis`, scripts `tools/ghidra/FindStr.java`, `ListFns.java`, `DecompAt.java`) sur `libiceage.so`.
- Cross-check Python lecture seule sur `~/iav-cache/tables/{21_005,21_012,21_014,21_017,21_028}.bin` et `~/iav-cache/lang/22.pak_000.bin`.
- `bash tools/agent.sh env cargo test --locked -p reborn-formats` → 45/45 tests unitaires + 2/2 intégration passés (1 ignoré faute de `REBORN_CAPTURE_DIR`).
- `./dev agent check` → exécuté avant remise.

## Limites

- `21_028` (`CIRCUS`) : entiers post-chaîne non décompilés.
- `21_005` : rôle visuel exact de `icon_id_1`, `icon_id_2`, `badge_id` et `extra_a`/`extra_b` non vérifié dans les atlas BSPRITE.
- Calendrier historique des événements LiveOps (2012–2017) non présent dans l'APK.

## Prochaine vérification

- Brancher côté `reborn-core` / `reborn-app` la règle `is_complete`, le crédit des glands (`acorns()`), et les 2 drapeaux monde à la sauvegarde de `IceAgeCollections`.
