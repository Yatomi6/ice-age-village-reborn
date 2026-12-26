# 12 — Quêtes : tables `21_003` / `21_004` et sauvegarde `IceAgeQuestStatuses`

Décodé le 26 déc. 2025.

## `21_003` — définitions de quêtes (1 320 enregistrements)

En-tête `u32 count`, puis par quête :

| Champ | Type | Notes |
|---|---|---|
| `name` | str | ex. `Decoration1`, `Placement1` |
| `a` | u32 | ex. 39 (sémantique inconnue, conservé) |
| `b` | u32 | 0 |
| `prelude` | octets | graphe de prérequis non décodé (voir plus bas) |
| marqueur | u16 | `3` |
| `tasks[3]` | 3 × str | noms de tâches (`<Nom>_TaskN`) ; les slots vides sont `""` (max 3) |
| `reward_a` | u32 | ex. 1000 / 17000 (XP probable) |
| `reward_b` | u32 | 0 |
| `reward_c` | u32 | ex. 0 / 2 / 5 / 50 (pièces probables) |
| `entity` | str | entité cible (`deco_sign`, `ani_*`, ou vide) |
| `loc_intro` | str | `Quest_Intro_<Nom>` (ou `Quest2_`/`Quest3_`) |
| `intro_flag` | u32 | 0/1/2… |
| `loc_title` | str | `Quest_Title_<Nom>` |
| `loc_hint` | str | `Quest_Hint_<Nom>` |
| `loc_end` | str | `Quest_End_<Nom>` |
| `quest_id` | u32 | ex. 23306 pour `Decoration1` |
| `condition` | str | `0_Always` pour les 1 320 quêtes |
| `flags` | 7 × u32 | `1,1,1,1,1,0,0` sur les quêtes de base |

Le préambule est maintenant décodé (Ghidra, voir `17-economy-levels-quests.md`) :
4 emplacements `(u16 mode, str value, u16 extra, str quest)` combinés en ET.
`mode` 1 = quête requise terminée, `mode` 2 = niveau joueur minimum (`value`),
0/3 = ignoré. Exposé par `QuestDef::prereqs` (`Prereq::min_level`,
`Prereq::required_quest`). Le reste de l'enregistrement est parsé
séquentiellement (`flags[4]`, `extra_u16`, `tail[2]`) — l'ancienneté supposait
7 `u32` et se désalignait sur 2 quêtes.

## `21_004` — définitions de tâches (1 518 enregistrements)

Par tâche : `str name`, `u32 a`, `u16 kind`, `u16 c`, `u16 d`, `u32 e`,
`str loc_key`, `u16 f0`, `u32 f1`, `str pack` (`""` ou `Ice Age Adventures`),
`str entity`, `u32 nextra`, `nextra × str`.

Sémantique empirique (confiance moyenne, recoupée avec les `.LANG` FR) :

| `kind` | Signification | exemple |
|---|---|---|
| 2 | acheter / placer une entité | `Aardvak1_Task1` « Achète un oryctérope » |
| 9 | récupérer la production | `Aardvak2_Task2` |
| 12 | compléter une famille | `Beaver1_Task1` |
| 18 | nourrir | `Aardvak2_Task1` |
| 19 | récupérer des pièces (`e` = montant) | `Coins1_Task1` (`e` = 2000) |

`c` porte un sous-type (stade animal, etc.), `e` un montant/cible.
Vérifié : les 1 504 liens tâche de quête → `21_004` résolvent (0 manquant).

## `IceAgeQuestStatuses` (sauvegarde)

Déchiffré XTEA : `str "QuestStatus-Version:2.2.0"`, `u32 count`, puis par
quête `str name` + 35 octets d'état (`u32 state` à 0, `u32 flag` à 12,
`u64 timestamp_ms` à 27). Le bloc brut de 35 octets est conservé pour un
ré-encodage 1:1 (`reborn_formats::save::encode_quests`).

Capture de référence : 3 entrées (`Breeding1` state 1, `Placement1` state 0,
`CompleteFamily1` state 0).

## Implémentation

- `crates/reborn-formats/src/quests.rs` : `parse_quests` (21_003),
  `parse_tasks` (21_004), tests synthétiques.
- `crates/reborn-formats/src/save.rs` : `encode_quests`, `QuestStatus::raw`,
  `set_state` (round-trip vérifié).
- `crates/reborn-core/src/quests.rs` : `QuestLog` — quête active (premier
  statut `state == 0`, sinon première quête sans statut), suivi des tâches
  `kind` 2/9/19 sur les événements placer / récolter / pièces, passage en
  `state = 1` quand toutes les tâches sont faites.
- `crates/reborn-app` : panneau « QUETE » en haut à gauche (titre + tâches
  localisées FR), sauvegarde de `IceAgeQuestStatuses` avec `S`.
- Exemple de vérification : `cargo run -p reborn-formats --example quests_check`.

## Reste à faire

- Confirmer la sémantique de `state` (0 = en cours, 1 = terminée ?) et des
  récompenses (`reward_a`/`reward_c`) par un test en jeu.
- Types de tâches restants (`kind` 1, 5, 44, 48…) et leurs compteurs.
