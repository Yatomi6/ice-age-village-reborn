# 14 — Collections, succès et sauvegardes associées

Décodé le 26 déc. 2025.

## Table `21_012` — collections (32 entrées)

`u32 count`, puis par collection :

| Champ | Type | Notes |
|---|---|---|
| `name` | str | `collect_01` … |
| `loc_name` | str | `Collection_Collect_01_Name` |
| `loc_desc` | str | `Collection_Collect_01_Desc` |
| `animals[4]` | 4 × str | 4 emplacements (vide autorisé), ex. `ani_sloth`, `ani_beaver`, `ani_gastornis`, `""` |
| `tier` | u32 | 1 ou 5 dans la capture (à confirmer) |
| `reward` | u32 | pièces : 5 000 / 20 000 / 40 000 / 120 000… |
| `bonus` | str | animal bonus (ex. `ani_piranha`), vide sinon |
| `id` | u32 | 20587, 20588… (ex. 22864 pour `collect_03`) |

Validé : les 32 collections se parsent jusqu'à la fin du fichier (4 octets
terminaux nuls).

## `IceAgeCollections` (sauvegarde)

Déchiffré XTEA : `str "Collections-Version:1.1.7"`, `u32 count`, puis par
collection `str name` + **16 octets d'état**. Le premier octet vaut `3` pour
`collect_01`, `collect_09`, `collect_15` dans la capture (probablement le
nombre d'animaux collectés). Encodage 1:1 ajouté.

## `IceAgeNewAchievements`

`u32 count`, puis `str` (longueur u16) + 1 octet nul par entrée. 37 entrées
dans la capture (`collect_01`…, `level_10`…).

## Implémentation

- `crates/reborn-formats/src/collections.rs` : `parse_collections`,
  `parse_collections_save`, `encode_collections_save`,
  `parse_new_achievements`, tests synthétiques.
- Exemple : `cargo run -p reborn-formats --example collections_check -- <cache> <save_dir>`.
- Client : touche `O` → panneau **COLLECTIONS** (noms FR via `.LANG`, animaux
  présents / requis, récompense, coche si complétée dans la sauvegarde ou si
  tous les animaux sont dans le village).

## Reste à faire

- Confirmer la sémantique des 16 octets d'état (progression par animal ?).
- Récompenses/bonus effectifs (ajout de l'animal bonus, pièces) à brancher.
- Relier aux succès (`21_005` + `IceAgeNewAchievements`) et afficher les
  notifications.

## Table `21_005` — succès (37 entrées)

`u32 count`, puis par succès : `str name` (ex. `collect_01`), `u32 a`,
`str loc_title` (`Achievement_Title_Achievement1`), `str loc_desc`,
`str reference` (`collect_01`), puis **6 × u32** (identifiants/valeurs, ex.
`0, 0, 20412, 20407, 26363, 902`). Validé : 37 enregistrements, fin exacte.

Le client affiche le panneau **SUCCES** (touche `K`) avec le titre localisé et
la coche issue de `IceAgeNewAchievements`.
