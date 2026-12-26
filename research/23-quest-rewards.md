# 23 — Quêtes : état, récompenses et 52 `TaskKinds` (Ghidra)

Décompilation en lecture seule (`analyzeHeadless -readOnly`) de `libiceage.so`
(projet Ghidra `/tmp/ghidra_proj`, base d'image `0x100000`, adresse Ghidra =
vaddr + `0x100000`). Complète `research/12-quests.md` et
`research/17-economy-levels-quests.md`.

## 1. Structure `QuestDef` (`21_003`) — offsets confirmés

Chargeur : `FUN_0087108c` (décompilé), lecture séquentielle du fichier.

| Offset | Champ | Source |
|---|---|---|
| `+0x48` | `name` (string SSO 0x18) | `FUN_0073a5e0` |
| `+0xf0` | `a` (u32) | `FUN_0064490c` |
| `+0xf4` | `b` (u32) | `FUN_0064490c` |
| `+0x18` | vecteur de prérequis (4 emplacements) | `FUN_008bec80` |
| `+0x30` | vecteur des tâches (noms) | `FUN_0073a5e0` |
| `+0xf8` | **`reward_a` (pièces)** | `FUN_0064490c` |
| `+0xfc` | **`reward_b` (2ᵉ monnaie, index portefeuille 1)** | `FUN_0064490c` |
| `+0x100` | **`reward_c` (XP)** | `FUN_0064490c` |
| `+0x60` | `entity` | `FUN_0073a5e0` |
| `+0x78`/`+0x90`/`+0xa8`/`+0xc0` | `loc_intro`/`loc_title`/`loc_hint`/`loc_end` | `FUN_0073a5e0` |
| `+0xf0`/`+0x104` | `a` / `intro_flag` | `FUN_0064490c` |
| `+0x108` | `quest_id` | `FUN_0064490c` |
| `+0xd8` | `condition` | `FUN_0073a5e0` |
| `+0x10c..+0x118` | `flags[4]` | `FUN_0064490c` |
| `+0x11d`/`+0x11e` | `tail[0] != 0` / `tail[1] != 0` | deux `u32` finaux lus comme booléens |

Remarque : `tail[0]` (`+0x11d`) est testé par `FUN_006c9af0` (quêtes
pré-terminées) et `tail[1]` (`+0x11e`) par `FUN_006caac0` (filtrage de
prérequis DLC/spécial).

## 2. Sémantique des récompenses `reward_a/b/c`

Point d'application unique : **`FUN_006cb96c(manager, quest_def)`**, appelé
depuis la machine à états de l'interface (`FUN_005e0850`, cas 9 « quête
terminée »). Confiance **élevée** (code décompilé + multiplicateurs nommés).

| Champ | Offset | Traitement | Confiance |
|---|---|---|---|
| `reward_a` | `+0xf8` | multiplicateur `Coin_Quest` via `FUN_0049b184`, puis `FUN_008085cc(wallet, 0, montant)` (monnaie 0 = **pièces**) | élevée |
| `reward_b` | `+0xfc` | si `> 0`, `FUN_008085cc(wallet, 1, montant)` (2ᵉ monnaie, index 1) ; seules 2 quêtes de `21_003` sont non nulles (4 et 10) | élevée (index), moyenne (nom de la 2ᵉ monnaie) |
| `reward_c` | `+0x100` | `XP_Game_Enhanced` (`FUN_007fe054`) puis `XP_Quest` via `FUN_0049b230`, puis `FUN_00510318(joueur, montant, 0)` qui ajoute aux XP (`IceAgePlayerVO +0x284`) | élevée |

Détail `FUN_006cb96c` :

```text
local_64 = quest.reward_a (+0xf8)   -> *Coin_Quest  (FUN_0049b184)
iVar3    = quest.reward_b (+0xfc)   -> wallet index 1 si > 0
local_68 = quest.reward_c (+0x100)  -> *XP_Game_Enhanced (+%) puis *XP_Quest
```

Distribution dans `21_003` (1 320 quêtes) :

- `reward_a` non nul sur 1 319 quêtes, 1 000 à 110 000 (valeurs type 10 000) ;
- `reward_b` non nul sur 2 quêtes seulement (4 et 10) ;
- `reward_c` non nul sur 1 318 quêtes, 50 à 1 350 (valeurs type 70).

**Correction de l'ancienne hypothèse** : `research/12-quests.md` supposait
`reward_a = XP` et `reward_c = pièces` ; c'est l'inverse. Le code de
`reborn-app/src/main.rs` qui applique encore `reward_a` en XP et `reward_c` en
pièces est hors périmètre Q1 (fichier interdit) et devra être corrigé à
l'intégration. `QuestDef::reward_coins()` / `reward_xp()` exposent la bonne
correspondance côté `reborn-formats`.

## 3. `IceAgeQuestStatuses` : bloc d'état de 35 octets

Désérialiseur : `FUN_00836314` (en-tête `QuestStatus-Version:2.2.0`, `u32
count`, puis nom + bloc 35 octets) → `FUN_008367ac` pour chaque entrée.
Sérialiseur : `FUN_00836274` / `FUN_006cd0f8` (relit la chaîne de version).

Après le nom, chaque entrée lit :

1. `u32 raw[0..4]` → booléen runtime `status+0x50` ;
2. `u32 raw[4..8]` → booléen runtime `status+0x52` ;
3. `u32 raw[8..12]` = `n` (3 dans la capture) ;
4. `n × u32 raw[12..12+4n]` → vecteur `status+0x08` (progression par tâche) ;
5. seulement en version 2.2.0 : `n × u8` (fin de la zone `raw[24..27]`) →
   vecteur `status+0x20` (tâches faites par tâche) ;
6. `u64 raw[27..35]` → horodatage ms (`FUN_00643ba0`).

Capture de référence (`~/iav-save/IceAgeQuestStatuses`, 3 entrées) :

| Quête | `raw[0..4]` (`+0x50`) | `raw[4..8]` (`+0x52`) | `raw[8..12]` | brut `12..24` | horodatage |
|---|---|---|---|---|---|
| `Breeding1` | 1 | 0 | 3 | `1, 256, 0` | 1798160747938 |
| `Placement1` | 0 | 0 | 3 | `0, 0, 0` | 1798222330305 |
| `CompleteFamily1` | 0 | 0 | 3 | `0, 0, 0` | 1798221877324 |

### Transitions et rôle des deux drapeaux

- `status+0x50` (`raw[0..4]`) : **quête activée/visible**. `FUN_006ca48c`,
  `FUN_006cb6ac`, `FUN_006c9894` la passent à 1 lors de l'activation ; `0`
  correspond aux entrées « placeholder » de la sauvegarde. Confiance **élevée**
  sur l'offset, **moyenne** sur le libellé.
- `status+0x52` (`raw[4..8]`) : **quête terminée / fermée**. Dans
  `FUN_006c6428`, la progression des tâches est ignorée dès que ce champ est
  non nul (`*(char *)(status + 0x52) == '\0'`). `FUN_006c9af0` marque à 1 les
  quêtes pré-terminées (`def+0x11d != 0`) et `FUN_006cd5c8` choisit l'icône de
  quête terminée quand il est non nul. `FUN_006ca48c` le remet à 0 quand une
  nouvelle quête démarre. Confiance **élevée** sur le rôle de verrou de
  progression, **moyenne-haute** sur le libellé « terminée ».
- `status+0x55` : drapeau « mise à jour en attente » posé par `FUN_006c96a8`
  quand une tâche avance.
- Le `u32` à `raw[12..16]` lu par l'ancien code Rust comme `flag` est en
  réalité le premier `i32` de progression de tâche (et non un drapeau global).
- `QuestLog::pick_active` doit considérer une quête active si
  `raw[0..4] != 0 && raw[4..8] == 0`, avec repli sur la première quête sans
  entrée de statut.

## 4. Les 52 `TaskKinds` (`21_004`)

Dispatch de progression : `FUN_006c6428(param_1, kind, valeur, ..., entity,
id_num, id2, flags)` (switch sur `kind`, `TaskDef+0x88`). Cible = `TaskDef+0x7c`.
Les 1 518 tâches de `21_004` utilisent 50 kinds sur 52 ; **24** et **45** sont
absents de la table livrée mais présents dans le switch.

Groupes de progression exacts (`FUN_006c6428`) :

- **Correspondance d'entité** (1, 2, 4, 9, 10, 11, 12, 18, 29, 50, 51, 52) :
  `c == 2` compare la chaîne `entity` (`+0x48`) à l'entité de l'événement ;
  `c == 1` compare `d`/`e` aux ids numériques ; `c == 0` compare `e` à l'id 1.
  `kind` 2 et 12 **remplacent** la progression par la valeur joueur résolue
  (`FUN_004e56fc`), les autres **ajoutent** le delta.
- **Valeur absolue** (3, 5, 7, 13, 14, 15, 16, 17, 21, 24, 33, 39, 49) :
  progression = `min(valeur, cible)`.
- **Liste d'entités** (44) : compare la liste `entities` (`+0x60`) à l'entité
  et calcule via `FUN_006ca86c`.
- **Cas particulier** (48) : exige `c == 2` et `entity == événement`, puis
  ajoute le delta. **45** (`case 0x2d`) : parcourt la liste monde du Dino World
  (`joueur+0x1de8 +0x100`) et prend le maximum de `+0x27c` pour les entités
  correspondant à `TaskDef+0x48` ; n'écrit que si `> 0`.
- **Incrément par défaut** (6, 8, 19, 20, 22, 23, 25, 26, 27, 28, 30, 31, 32,
  34, 35, 36, 37, 38, 40, 41, 42, 43, 46, 47) : ajoute le delta plafonné à la
  cible.

Table complète (source : switch `FUN_006c6428`, déclencheurs et `.LANG` FR ;
`n` = nombre de tâches dans `21_004`) :

| kind | n | groupe switch | libellé / exemple | déclencheur / source |
|---:|---:|---|---|---|
| 1 | 312 | entité | acheter/trouver un décor (`Decoration2_Task1`) | placement `FUN_00709fec`, `FUN_004dcfd0` |
| 2 | 171 | entité (remplace) | acheter un animal (`Aardvak1_Task1`) | boutique / entrée joueur `FUN_006caac0`, `FUN_00709fec` |
| 3 | 1 | absolu | atteindre un niveau (`Collection1_Task2`) | niveau joueur `FUN_00526f88` |
| 4 | 8 | entité | déplacer une entité (`DLC3_KFS1_Task2`) | `FUN_006f1e9c` |
| 5 | 12 | absolu | récupérer un total de pièces (`Coins2_Task1`) | total pièces `FUN_00808580` |
| 6 | 2 | défaut | visiter un ami (`UP6VisitFriend_Task1`) | `FUN_0053757c` |
| 7 | 20 | absolu | agrandir le village (`DLC1Expansion1_Task1`) | `land_lock` − 4 `FUN_0052d900`, `FUN_006caac0` |
| 8 | 9 | défaut | trouver Scrat chez un voisin (`DLC3_Like1_Task1`) | événement `FUN_006caac0` |
| 9 | 178 | entité | récupérer la production (`Aardvak2_Task2`) | récolte `FUN_00710a04` |
| 10 | 2 | entité | acheter un bébé (`Breeding1_Task1`) | élevage `FUN_00670858` |
| 11 | 1 | entité | installer un bébé (`Breeding1_Task2`) | placement `FUN_00709fec` |
| 12 | 51 | entité (remplace) | compléter une famille (`Beaver1_Task1`) | contrôle famille `FUN_0063f4ec` |
| 13 | 1 | absolu | statut global 5 étoiles (`Status4_Task1`) | `FUN_006caac0` (`valeur = 5`) |
| 14 | 4 | absolu | statut animaux (`Status2_Task1`) | `FUN_006caac0` |
| 15 | 4 | absolu | réputation (`DLC4_Reputation1_Task1`) | `FUN_006caac0` |
| 16 | 1 | absolu | statut attractions (`Status1_Task1`) | `FUN_006caac0` |
| 17 | 1 | absolu | statut taille (`Status3_Task1`) | `FUN_006caac0` |
| 18 | 49 | entité | nourrir un animal (`Aardvak2_Task1`) | `FUN_0070df88` |
| 19 | 10 | défaut | récupérer un montant de pièces (`Coins1_Task1`, `e=2000`) | événement pièces |
| 20 | 55 | défaut | dégager des tas de neige (`DLC1Snow1_Task1`) | `FUN_00712240` |
| 21 | 5 | absolu | terminer une collection (`Collection1_Task1`) | nombre de collections `FUN_0075c31c` |
| 22 | 3 | défaut | toucher des villageois (`UP4_Villager1_Task1`) | incrément par défaut |
| 23 | 6 | défaut | attraper Scrat (`DLC3_TapScrat1_Task1`) | `FUN_006d8e7c` |
| 24 | 0 | absolu | (absent de `21_004`) | traité comme valeur absolue (`case 0x18`) |
| 25 | 54 | défaut | aimer le village d'un voisin (`DLC1Like1_Task1`) | incrément par défaut |
| 26 | 8 | défaut | jouer à un mini-jeu / Kung-Fu Scrat (`DLC3_KFS1_Task1`) | `FUN_006a3608` |
| 27 | 3 | défaut | visiter le village de Scrat (`UP5_Visit1_Task1`) | `FUN_0053757c` |
| 28 | 1 | défaut | trouver Scrat dans son village (`VisitFriend1_Task2`) | `FUN_006a2b00` |
| 29 | 3 | entité | faire pivoter une entité (`Placement1_Task2`) | correspondance d'entité |
| 30 | 1 | défaut | regarder une vidéo (`Movie1_Task2`) | `FUN_004ca88c` |
| 31 | 55 | défaut | récupérer des cœurs (`DLC4_Hearts1_Task1`) | incrément par défaut |
| 32 | 1 | défaut | ajouter un ami aléatoire (`UP3_AddRandom1_Task1`) | incrément par défaut |
| 33 | 4 | absolu | se faire des amis (`DLC3_Friends1_Task1`) | nombre d'amis `FUN_00643998` / `FUN_0075c31c` |
| 34 | 1 | défaut | entrer dans le Dino World (`UP7_DinoWorldVisit_Task1`) | `FUN_004dcfd0` |
| 35 | 1 | défaut | revenir du Dino World (`UP7_DinoWorldReturn_Task1`) | incrément par défaut |
| 36 | 1 | défaut | utiliser la récupération rapide (`UP7_CollectFever_Task1`) | incrément par défaut |
| 37 | 1 | défaut | ouvrir l'inventaire (`UP7_DinoWorldPlace_Task1`) | `FUN_004945ec` |
| 38 | 1 | défaut | placer un objet d'inventaire (`UP7_DinoWorldPlace_Task2`) | `FUN_004dcfd0` |
| 39 | 6 | absolu | battre un record Kung-Fu Scrat (`Up11_KFSHighScore1_Task1`) | score `+0x4c0 +0x29c` |
| 40 | 28 | défaut | gagner des points Kung-Fu Scrat (`Up11_KungFuScrat1_Task1`) | `FUN_006a2b00` |
| 41 | 5 | défaut | compteur de récupération rapide (`Up11_collectfrenzy1_Task1`) | incrément par défaut |
| 42 | 4 | défaut | score de récupération rapide (`UP8_CollectFeverScore1_Task1`) | incrément par défaut |
| 43 | 1 | défaut | bâtiments en récupération rapide (`UP8_CollectFeverBuildings1_Task1`) | incrément par défaut |
| 44 | 291 | liste d'entités | tâches DLC / `test` (liste `entities`) | comparaison liste `FUN_006ca86c` |
| 45 | 0 | cas spécial | (absent de `21_004`, Dino World) | `case 0x2d` : max `+0x27c` des entités monde |
| 46 | 1 | défaut | production de l'arbre à daman (`UP8_HomeTree3_Task2`) | incrément par défaut |
| 47 | 51 | défaut | production des arbres à daman d'amis (`Up11_dinohyrax1_Task1`) | incrément par défaut |
| 48 | 61 | cas spécial | personnaliser un habitat (`Up11_Customizebadger1_Task1`, `c == 2`) | correspondance entité + delta |
| 49 | 1 | absolu | promo croisée (`CrossPromo1_Task`) | `FUN_006c5f50` |
| 50 | 26 | entité | jouer à L'œuf de Sid (`SidDiving_Play_x1`) | `FUN_006db16c` |
| 51 | 1 | entité | production du bateau pirate (`UP13_SidDiving_T0_Task1`) | `FUN_00710a04` |
| 52 | 1 | entité | améliorer le kit Bonhomme de neige (`UP14_PlayerProject_Task_2_2`) | `FUN_0071d530` |

## 5. Implémentation / tests

- `reborn_formats::quests::QuestDef` : commentaires et méthodes
  `reward_coins()`, `reward_xp()`, `reward_currency()` alignés sur Ghidra.
- `TaskKind::from_u16` : les 52 valeurs 1..=52 sont couvertes (test unitaire).
- `reborn_core::QuestLog` : `pick_active` et la complétion utilisent
  `raw[0..4]` (activée) et `raw[4..8]` (terminée), avec tests synthétiques.

## 6. Limites

- Les noms exacts de la 2ᵉ monnaie (`reward_b`, index 1) et du drapeau
  « activée » restent descriptifs (le code ne contient pas de libellé).
- `reborn-app/src/main.rs` n'est pas modifié (hors périmètre) : il applique
  encore l'ancienne correspondance `reward_a`/`reward_c`.
- Les kinds 24 et 45 n'ont aucun exemple livré dans `21_004`.
