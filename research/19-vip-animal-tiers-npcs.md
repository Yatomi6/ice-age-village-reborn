# 19 — Table VIP (`21_022`–`21_024`), paliers animaux (`21_030`), villages PNJ (`21_013`)

Décodé le 26 décembre 2026 directement depuis les tables livrées
(`~/iav-cache/tables`). Confiance sur la structure : **élevée** (parsers
séquentiels sans heuristique, 100 % des enregistrements lus, terminateur
3 octets respecté). Confiance sur la sémantique : **moyenne** tant que le
comportement n'a pas été recoupé en jeu.

## `21_013` — villages PNJ (9 enregistrements)

Par enregistrement : `u16 id`, `str char_message_key`,
`str npc_message_key`, `u16 a` (901 partout), `u16 b`, `u16 c`, `u16 d`,
`u16 name_len`, `name_len` octets ASCII (sans préfixe de longueur).

| id | personnage | clé village | b | c | d | carte |
|---|---|---|---|---|---|---|
| 0 | `MessageCharacter_Sid` | `MessageNPCVillage_Sid` | 75 | 15 | 9 | `sidsvillage.data` |
| 1 | Manny | `MessageNPCVillage_Manny` | 76 | 18 | 11 | `mannysvillage.data` |
| 2 | Diego | `MessageNPCVillage_Diego` | 77 | 20 | 13 | `diegosvillage.data` |
| 4 | Crash | `MessageNPCVillage_Crash_Eddie` | 78 | 25 | 16960 | `npc.data` |
| 6 | Louis | `MessageNPCVillage_Louis` | 79 | 28 | 20 | `louisvillage.data` |
| 3 | Ellie | `MessageNPCVillage_Ellie` | 74 | 24 | 16 | `elliesvillage.data` |
| 5 | Peaches | `MessageNPCVillage_Peaches` | 82 | 32 | 24 | `peachesvillage.data` |
| 7 | Granny | `MessageNPCVillage_Granny` | 80 | 35 | 27 | `grannysvillage.data` |
| 11 | Buck | `MessageNPCVillage_Buck` | 81 | 40 | 30 | `bucksvillage.data` |

`b`/`c`/`d` : hypothèse position/zone + nombre d'objets (confiance faible) ; les
cartes citées existent dans `iav_data.amz`. `Crash` pointe sur la carte
générique `npc.data` (1 700+ objets).

Parseur : `reborn_formats::npcs::parse_npc_villages`.

## `21_022` — niveaux VIP (6 enregistrements)

`u16 level`, `str name`, `u32 threshold` (points VIP requis), puis 4 entrées
`str category, u32 amount, u16 id`, puis 7 `u32` opaques.

| niveau | clé | seuil | récompenses (catégorie, montant, id) |
|---|---|---|---|
| 0 | `NONE` | 0 | UI 604/0, UI 500/0, UI 500/0, UI 500/0 |
| 1 | `VIP_Level_Copper` | 20 | UI 604/94, UI 500/101, UI 500/107, UI 500/112 |
| 2 | `VIP_Level_Bronze` | 260 | UI 604/95, UI 500/102, UI 500/108, UI 500/113 |
| 3 | `VIP_Level_Silver` | 560 | UI 604/96, UI 500/103, UI 500/109, UI 500/114 |
| 4 | `VIP_Level_Gold` | 1660 | UI 604/97, UI 500/104, UI 500/110, UI 500/115 |
| 5 | `VIP_Level_Platinum` | 4000 | UI 604/98, UI 500/105, UI 500/111, UI 500/116 |

Les 7 `u32` de queue contiennent notamment `0x00029424 + (level-1)` et,
pour les niveaux 2..5, `168/144/120/96`. Leur rôle exact reste à confirmer
(suspectés : identifiant de pack et durée de bonus). Parseur :
`reborn_formats::vip::parse_vip_levels`.

## `21_023` — avantages VIP (51 enregistrements)

`str name`, `u32 kind`, `i32 value`, `str loc_key`, `str vip_level`,
`u16 flag` (toujours 0).

Types (`kind`) identifiés par leurs clés de localisation et le signe de
`value` (négatif = réduction/discount) :

| kind | nom | exemple |
|---|---|---|
| 14 | pièces bonus au level-up | `coin_level_up_1`..`_5` : 15/30/60/80/100 |
| 13 | XP bonus de quête | `xp_quest_2`..`_5` : 4/4/8/10 |
| 12 | pièces bonus de quête | `coin_quest_2`..`_5` |
| 11 | XP animaux/bâtiments | `xp_ani_fun_1`..`_5` : 5..25 |
| 10 | pièces animaux/bâtiments | `coin_ani_fun_1`..`_5` : 5..25 |
| 9 | réduction des timers | `timer_reduction_3`..`_5` : −10/−10/−25 |
| 8 | bonus décors | `deco_bonus_2`..`_5` : 25/25/75/100 |
| 7 | réduction prix d'expansion | `expansion_discount_4`..`_5` : −15/−30 |
| 6 | bonus récompense quotidienne | `daily_reward_increase_1`..`_5` : 25/25/50/50/100 |
| 5 | réduction personnalisation d'habitat | `hab_custom_discount_3`..`_5` |
| 4 | réduction membres de famille | `family_discount_4`..`_5` |
| 3 | ne jamais perdre le bonus quotidien | `never_lose_daily_bonus_5` |
| 2 | déblocage gratuit du Dino World | `free_unlock_dino_world_3`..`_5` |
| 1 | boîte mystère | `mystery_box_2`..`_5` : 7/6/5/4 ; `game_enhancement` = 100 |

Les `i32` négatifs sont stockés en complément à deux (`0xfffffff6` = −10).
Parseur : `reborn_formats::vip::parse_vip_benefits` + `VipBenefitKind`.

## `21_024` — fiches avantages VIP (15 enregistrements)

`str id`, `str loc_key`, `str desc_key`, `str desc_max_key` (vide sauf pour
`HabitatCustomizationPrice_Discount`), `u32 value` (500 en général, 501 pour
`NeverLoseDailyBonus`, 9 pour `FreeUnlockDinoWorld`, 507 pour `MysteryBox`),
`str category` (`UI` ou `Environment`), `u32 ui_id`.

Parseur : `reborn_formats::vip::parse_vip_benefit_info`.

## `21_030` — paliers de niveau animal (5 enregistrements)

Chaque palier couvre 10 niveaux :

| id | clé | niveaux | f1 | f2 |
|---|---|---|---|---|
| 1 | `ANIMAL_LEVEL_Tier_Name1` | 1–10 | 1.0 | 20.0 |
| 2 | `ANIMAL_LEVEL_Tier_Name2` | 11–20 | 1.0 | 17.5 |
| 3 | `ANIMAL_LEVEL_Tier_Name3` | 21–30 | 2.0 | 17.5 |
| 4 | `ANIMAL_LEVEL_Tier_Name4` | 31–40 | 3.0 | 15.0 |
| 5 | `ANIMAL_LEVEL_Tier_Name5` | 41–50 | 3.0 | 15.0 |

Champs : `u32 id`, `str name`, `u32 level_min`, `u32 level_max`,
`u32 next_min`, `u32 next_max`, `u32[5] ids_a`, `u32 n`, `u32[n] ids_b`,
`u32[4] ids_c`, `u32[2] pair_a`, `u32[2] pair_b`, `f64[3] floats`,
`u32[6] tail`. Les ids renvoient vraisemblablement aux tables d'éléments /
bonus ; leur rôle exact reste à confirmer. Parseur :
`reborn_formats::animal_levels::parse_animal_tiers`.

## Vérification

```bash
cargo test --workspace                      # 43 tests
cargo run -p reborn-formats --example tables_new_check
```
Sortie attendue : 9 villages PNJ, 6 niveaux VIP, 51 avantages, 15 fiches,
5 paliers animaux.

## `21_016` — projets joueur (60 enregistrements)

10 projets × 6 niveaux. Par enregistrement : `str entity`, `u32 level` (1..6),
`u32 requirement`, `u32 price`, `u32 order`.

| entité | requirement (niv. 1→6) | price (niv. 1→6) |
|---|---|---|
| `spe_pp_snowman` | 1, 3, 9, 16, 24, 0 | 950, 1330, 1710, 2090, 2470, 2850 |
| `spe_up16_pp_eggpatch` | 1, 4, 8, 16, 24, 0 | 1150, 1510, 1950, 2450, 2850, 3225 |
| `spe_up18sandcastle` | 1, 4, 8, 16, 24, 0 | 1800, 2150, 2450, 2875, 3250, 3575 |
| `spe_up19_pp_junglegym` | 6, 12, 18, 24, 36, 0 | 1000, 1300, 1600, 2100, 2500, 3000 |
| `spe_up19_pp_pumpkincarving` | 6, 12, 18, 24, 36, 0 | 1000, 1300, 1600, 2100, 2500, 3000 |
| `spe_up20_pp_holidaytree` | 6, 12, 18, 24, 36, 0 | 1000, 1300, 1600, 2100, 2500, 3000 |
| `spe_up21_pp_bemine` | 6, 12, 18, 24, 36, 0 | 1000, 1300, 1600, 2100, 2500, 3000 |
| `spe_up22_pp_easterbasket` | 6, 12, 18, 24, 36, 0 | 1000, 1300, 1600, 2100, 2500, 3000 |
| `spe_up24_pp_secretgarden` | 12, 24, 36, 48, 60, 0 | 1000, 1300, 1600, 2100, 2500, 3000 |
| `spe_up25_pp_three_ring_tent` | 12, 24, 36, 48, 60, 0 | 1000, 1300, 1600, 2100, 2500, 3000 |

Parseur : `reborn_formats::projects::parse_project_levels`.

## `21_025` — libellés de niveaux (7 enregistrements)

Par enregistrement : `str key`, `str group`, `str value` :
`VIP_LEVEL_0..5` → (`VIP`, `0..5`), `ENHANCEMENT` → (`GAME_ENHANCEMENT`, `0`).
Parseur : `reborn_formats::vip::parse_labels`.
