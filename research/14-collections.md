# 14 — Collections, succès et sauvegardes associées

Décodé le 26 déc. 2025 ; complété par l'analyse Ghidra de `libiceage.so`
(voir [31-collections-evenements.md](31-collections-evenements.md) pour les
adresses, déclencheurs et événements datés).

## Table `21_012` — collections (32 entrées)

`u32 count`, puis par collection (`FUN_00830cb8` @ `0x00830cb8`) :

| Champ | Type | Notes |
|---|---|---|
| `name` | str | `collect_01` … |
| `loc_name` | str | `Collection_Collect_01_Name` |
| `loc_desc` | str | `Collection_Collect_01_Desc` |
| `animals[4]` | 4 × str | 4 emplacements (vide autorisé), ex. `ani_sloth`, `ani_beaver`, `ani_gastornis`, `""` (ou `deco_*` sur `collect_27/28/35`) |
| `acorns` *(anciennement `tier`)* | u32 | glands (`currency_id = 1`, `FUN_004cbb10`) : 1 / 5 / 10 / 15 |
| `reward` | u32 | pièces (`currency_id = 0`, `FUN_004cbb10`) : 5 000 … 200 000 |
| `bonus` | str | animal bonus (ex. `ani_piranha`), vide sinon |
| `id` | u32 | 20587, 20588… (ex. 22864 pour `collect_03`) |

Validé : les 32 collections se parsent jusqu'à la fin du fichier (4 octets
terminaux nuls).

## `IceAgeCollections` (sauvegarde)

Déchiffré XTEA (`0x7fa1e9`, `FUN_0082feac` / `FUN_0082fe04`) :
- `str "Collections-Version:1.1.7"`
- `u32 count`
- par collection : `str name` + **4 × `u32` LE** (16 octets, `FUN_00830dcc` / `FUN_00830d64`) : état individuel des 4 emplacements (`4` = complété ; pour les éléments évolutifs, valeur `obj + 0xec`, pour les décorations `4` directement).
- **2 octets terminaux** (si version `1.1.7`) : drapeaux `ice_world` (`+0x60`) et `dino_world` (`+0x61`).

Condition exacte de complétion (`FUN_00831ab0`) : `slot[0] == 4`, et pour `i ∈ 1..3`, emplacement vide ou `slot[i] == 4`.

## `IceAgeNewAchievements`

`u32 count`, puis `str` (longueur u16) + **`u8 unlocked`** (`FUN_00832118` / `FUN_00832150` ; 1 = débloqué et notifié via `ClientSNSInterface::gotAchievement` dans `FUN_008321a8`). 37 entrées dans la capture (`collect_01`…, `level_10`…).

## Implémentation

- `crates/reborn-formats/src/collections.rs` : `parse_collections`,
  `parse_collections_save`, `encode_collections_save`,
  `parse_new_achievements`, tests synthétiques.
  Helpers ajoutés (compatibles) : `slot_states`, `is_complete`, `acorns`,
  `parse_collections_save_with_flags`, `encode_collections_save_with_flags`,
  `parse_new_achievements_states`, `encode_new_achievements_states`, et
  accesseurs typés sur `AchievementDef`.
- Exemple : `cargo run -p reborn-formats --example collections_check -- <cache> <save_dir>`.
- Client : touche `O` → panneau **COLLECTIONS** (noms FR via `.LANG`, animaux
  présents / requis, récompense, coche si complétée dans la sauvegarde ou si
  tous les animaux sont dans le village).

## Reste à faire

- Récompenses/bonus effectifs (ajout de l'animal bonus, glands, pièces) à brancher côté moteur.
- Relier aux succès (`21_005` + `IceAgeNewAchievements`) et afficher les
  notifications.

## Table `21_005` — succès (37 entrées)

`u32 count`, puis par succès (`FUN_0083203c` @ `0x0083203c`) : `str name` (ex. `collect_01`), `u32 kind` (`0` = spécial, `1` = collection, `2` = niveau),
`str loc_title` (`Achievement_Title_Achievement1`), `str loc_desc`,
`str reference` (`collect_01`), puis **24 octets** : `u32 threshold`, `u16 sort_order`, `u16 sns_id`, `u32 icon_id_1`, `u32 icon_id_2`, `u32 badge_id`, `u16 extra_a` (902), `u16 extra_b`. Validé : 37 enregistrements, fin exacte.

Le client affiche le panneau **SUCCES** (touche `K`) avec le titre localisé et
la coche issue de `IceAgeNewAchievements`.
