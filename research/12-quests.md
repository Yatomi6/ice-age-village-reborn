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

## Sémantique complète des tâches (`21_004`) — Ghidra (26 déc. 2026)

Source : `FUN_006c6428` (mise à jour de la progression, `switch` sur le
`kind` en `+0x88` de la définition de tâche), dispatché par `FUN_006caac0`
(événements périodiques) et les hooks de gameplay. Confiance **élevée** sur
les modèles de progression (code décompilé), **moyenne-haute** sur les libellés
(recoupés avec les `.LANG` FR).

### Modèles de progression (`FUN_006c6428`)

Argument `param_2` = `kind`, `param_3` = valeur (delta ou absolu),
`param_5` = chaîne d'entité de l'événement, `param_6`/`param_7` = identifiants
numériques. La cible est comparée au champ `+0x7c` de la tâche.

| Groupe | `kind` | Comportement |
|---|---|---|
| Correspondance d'entité | 1, 2, 4, 9, 10, 11, 12, 18, 19, 29, 50, 51, 52 | le sous-type `c` choisit la comparaison : `c == 2` → chaîne `entity` vs `param_5` ; `c == 1` → `d`/`e` vs `param_6`/`param_7` ; `c == 0` → `e` vs `param_6`. Ensuite : `kind` 2 et 12 **remplacent** la progression (valeur résolue depuis l'état joueur), les autres **ajoutent** le delta `param_3`. |
| Valeur absolue | 3, 5, 7, 13, 14, 15, 16, 17, 21, 24, 33, 39, 49 | progression fixée à `min(param_3, cible)`. |
| Liste d'entités | 44 | compare la liste `entities` de la tâche à `param_5` et calcule la progression via `FUN_006ca86c`. |
| Cas particulier | 48 | exige `c == 2` et `entity == param_5`, puis ajoute le delta. |
| Incrément par défaut | 6, 8, 20, 22, 23, 25, 26, 27, 28, 30, 31, 32, 34, 35, 36, 37, 38, 40, 41, 42, 43, 46, 47 | ajoute `param_3`, plafonné à la cible. |

### Table des `kind` (libellé issu des `.LANG` FR)

| kind | tâche | déclencheur / source |
|---|---|---|
| 1 | acheter/trouver un décor (`Achète une piste`) | placement d'un élément (`FUN_00709fec`, `FUN_004dcfd0`) |
| 2 | acheter un animal (`Achète un oryctérope`) | entrée de boutique / joueur (`FUN_006caac0`, `FUN_00709fec`) |
| 3 | atteindre un niveau (`Atteins le niveau 4`) | niveau joueur `+0x4c0 + 0x280` (`FUN_00526f88`) |
| 4 | déplacer une entité (`Déplace une paroi peinte`) | `FUN_006f1e9c` |
| 5 | récupérer un total de pièces | total pièces (`FUN_00808580`) |
| 6 | visiter un ami (`Rends visite à des amis`) | `FUN_0053757c` |
| 7 | agrandir le village | nombre de `land_lock` − 4 (ou − 0) (`FUN_0052d900`, `FUN_006caac0`) |
| 8 | trouver Scrat dans un village voisin | événement (`FUN_006caac0`) |
| 9 | récupérer la production d'un animal | récolte (`FUN_00710a04`) |
| 10 | acheter un bébé (`Achète un bébé paresseux`) | `FUN_00670858` (élevage) |
| 11 | installer un bébé | `FUN_00709fec` |
| 12 | compléter une famille | contrôle de famille (`FUN_0063f4ec`) |
| 13 | statut global 5 étoiles | `FUN_006caac0` (`param_3 = 5`) |
| 14 | statut animaux | idem |
| 15 | réputation | idem |
| 16 | statut attractions | idem |
| 17 | statut taille | idem |
| 18 | nourrir un animal | `FUN_0070df88` |
| 19 | récupérer un montant de pièces (`Coins1_Task1`, `c = 2000`) | événement pièces, incrément par défaut |
| 20 | dégager des tas de neige | `FUN_00712240` |
| 21 | terminer une collection | nombre de collections (`FUN_0075c31c`) |
| 22 | toucher des villageois | incrément par défaut |
| 23 | attraper Scrat | `FUN_006d8e7c` |
| 24 | (absent de la table livrée) | — |
| 25 | aimer le village d'un voisin | incrément par défaut |
| 26 | jouer à un mini-jeu / Kung-Fu Scrat | `FUN_006a3608`, incrément par défaut |
| 27 | visiter le village de Scrat | `FUN_0053757c` |
| 28 | trouver Scrat dans son village | `FUN_006a2b00` |
| 29 | faire pivoter une entité | correspondance d'entité |
| 30 | regarder une vidéo | `FUN_004ca88c` |
| 31 | récupérer des cœurs | incrément par défaut |
| 32 | ajouter un ami aléatoire | incrément par défaut |
| 33 | se faire des amis | nombre d'amis (`FUN_00643998` / `FUN_0075c31c`) |
| 34 | entrer dans le Dino World | `FUN_004dcfd0` |
| 35 | revenir du Dino World | incrément par défaut |
| 36 | utiliser la récupération rapide | incrément par défaut |
| 37 | ouvrir l'inventaire | `FUN_004945ec` |
| 38 | placer un objet d'inventaire | `FUN_004dcfd0` |
| 39 | battre un record Kung-Fu Scrat | score `+0x4c0 + 0x29c` |
| 40 | gagner des points Kung-Fu Scrat | `FUN_006a2b00`, incrément par défaut |
| 41 | utiliser la récupération rapide (compteur) | incrément par défaut |
| 42 | score de récupération rapide | incrément par défaut |
| 43 | production de bâtiments en récupération rapide | incrément par défaut |
| 44 | liste d'entités spéciale (`test`, tâches DLC) | comparaison de la liste `entities` |
| 45 | (absent de la table livrée ; Dino World) | `FUN_004dcddc` / `FUN_006f1a90` |
| 46 | production de l'arbre à daman de Scrat | incrément par défaut |
| 47 | production des arbres à damans d'amis | incrément par défaut |
| 48 | personnaliser un habitat (`c == 2`) | correspondance d'entité + delta |
| 49 | promo croisée (`L'Âge de Glace : Aventures`) | `FUN_006c5f50` |
| 50 | jouer à L'œuf de Sid | `FUN_006db16c` |
| 51 | production du bateau pirate | `FUN_00710a04` |
| 52 | améliorer le kit Bonhomme de neige | `FUN_0071d530` |

### Implémentation

- `reborn_formats::quests::TaskKind` + `TaskDef::kind_enum()` couvrent les 52
  kinds (avec variante `Other`).
- Les récompenses (`reward_a/b/c`) restent une hypothèse : le point d'application
  dans le code n'a pas encore été isolé (le code de progression
  `FUN_006c6428` ne les touche pas ; il passe par une file d'événements
  consommée par l'interface).

## Mise à jour Q1 (Ghidra, `research/23-quest-rewards.md`)

- `reward_a` (`+0xf8`) = **pièces** (multiplicateur `Coin_Quest`),
  `reward_c` (`+0x100`) = **XP** (`XP_Quest` + `XP_Game_Enhanced`),
  `reward_b` (`+0xfc`) = 2ᵉ monnaie (index portefeuille 1). L'hypothèse
  inverse ci-dessus est corrigée.
- Bloc `IceAgeQuestStatuses` de 35 octets : `raw[0..4]` = quête activée
  (`+0x50`), `raw[4..8]` = quête terminée (`+0x52`, progression bloquée si
  non nul), `raw[12..24]` = progression des 3 tâches, `raw[24..27]` = drapeaux
  de tâches faites (version 2.2.0), `raw[27..35]` = horodatage ms.
- `QuestLog::pick_active` sélectionne désormais `raw[0..4] != 0` et
  `raw[4..8] == 0`.
- Limite restante : `reborn-app/src/main.rs` applique encore l'ancienne
  correspondance `reward_a`/`reward_c` (fichier hors périmètre Q1).
