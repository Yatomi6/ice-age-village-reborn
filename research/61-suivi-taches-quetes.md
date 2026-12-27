# 61 — Suivi étendu des types de tâches de quête (Q4)

Date : 27 décembre 2026. Aucun accès Ghidra (réservé à C15) : ce document
synthétise uniquement `research/12-quests.md` et
`research/23-quest-rewards.md`.

## Modèles implémentés

Source : `FUN_006c6428` (`research/12-quests.md` § « Modèles de progression »,
`research/23-quest-rewards.md` § 4). Cible de chaque tâche = `TaskDef::e`.

| Modèle | Kinds | API (`QuestLog`) |
|---|---|---|
| Correspondance d'entité + delta | 1, 4, 10, 11, 18, 29, 48, 50, 51, 52 | `on_entity_event(kind, entity, delta, now)` — seulement `c == 2` (chaîne `entity`) ; `c == 0`/`1` demandent des ids numériques non fournis par le moteur, donc non suivis |
| Valeur absolue (`min(valeur, cible)`) | 3, 5, 7, 13, 14, 15, 16, 17, 21, 24, 33, 39, 49 | `on_absolute_event(kind, value, now)` |
| Liste d'entités | 44 | `on_entity_list_event(entity, delta, now)` — comparaison sur `TaskDef::entities` documentée ; la formule exacte de `FUN_006ca86c` n'est pas décodée : incrément plafonné à la cible (confiance faible) |
| Incrément par défaut | 6, 8, 20, 22, 23, 25, 26, 27, 28, 30..47 (hors 44, 45 et 19 qui garde sa sémantique) | `on_increment_event(kind, delta, now)` |

Les kinds 2, 9 et 19 gardent leur sémantique existante (`on_placed`,
`on_collected`, `on_coins`, `harvest`) : aucun changement. Le kind 12
(remplace la progression depuis l'état joueur via `FUN_004e56fc`) et le kind
45 (liste monde Dino World) ne sont pas suivis : le résolveur n'est pas
modélisé.

La progression partielle est stockée dans `QuestLog::progress`
(`HashMap<task_name, u32>`), incluse dans `Checkpoint` (supplément en mémoire
de `Simulation`) et donc dans la reprise. Aucun octet du format original
`IceAgeQuestStatuses` n'est modifié.

## Branchements dans `Simulation` / `Session`

| Événement | Appel | Kinds |
|---|---|---|
| Placement / achat (`placed`) | `on_placed` (inchangé), puis `on_entity_event` | 2 (inchangé), 1, 11 |
| Placement depuis l'inventaire | `on_increment_event` | 38 |
| Placement / achat (après XP) | `on_absolute_event` | 3 |
| Récolte (`harvest`, `collect_at_stage`) | `on_collected`, `on_coins` (inchangés), `on_entity_event` | 9, 19, 51 |
| Pièces créditées (`credit`, `sell`, récolte) | `on_absolute_event` | 5 |
| Adoption nursery (`adopt`) | `on_entity_event` | 10 |
| Niveau après achat/récolte | `on_absolute_event` | 3 |
| Collection terminée (`Session::collection_event`) | `advance_absolute` | 21 |
| Début de mini-jeu (`Session::start_run`) | `advance_increment` | 26 |
| Fin de Kung-Fu Scrat (`Session::finish_run`) | `advance_absolute` | 39 |

## Tableau des 52 kinds

`Provenance` = section de recherche ayant servi (`R12` = `research/12-quests.md`
§ Modèles / Table des kind ; `R23` = `research/23-quest-rewards.md` § 4).

| kind | sémantique | déclencheur | provenance | confiance | implémenté | raison |
|---:|---|---|---|---|---|---|
| 1 | acheter/trouver un décor | placement | R12/R23 | haute | oui | `placed` → entité (c==2) + delta |
| 2 | acheter un animal | placement | R12/R23 | haute | oui (inchangé) | sémantique existante conservée |
| 3 | atteindre un niveau | niveau joueur | R12/R23 | moyenne | oui | absolu sur achat/récolte (pas sur XP de récompense) |
| 4 | déplacer une entité | `FUN_006f1e9c` | R12/R23 | moyenne | API oui, branchement non | pas d'événement de déplacement dans `Simulation` |
| 5 | récupérer un total de pièces | total pièces | R12/R23 | moyenne | oui | absolu sur solde de pièces (crédit, vente, récolte) |
| 6 | visiter un ami | `FUN_0053757c` | R12/R23 | moyenne | API oui, branchement non | pas d'événement social dans `Simulation` |
| 7 | agrandir le village | `land_lock` | R12/R23 | moyenne | API oui, branchement non | `land_lock` non modélisé |
| 8 | trouver Scrat chez un voisin | événement | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 9 | récupérer la production | récolte | R12/R23 | haute | oui (inchangé) | sémantique existante conservée |
| 10 | acheter un bébé | adoption | R12/R23 | moyenne | oui | `adopt` → entité `baby.species` (c==2) |
| 11 | installer un bébé | placement | R12/R23 | moyenne | oui | `placed` → entité (c==2) |
| 12 | compléter une famille | contrôle famille | R12/R23 | moyenne | non | remplace la progression depuis `FUN_004e56fc`, non modélisé |
| 13 | statut global 5 étoiles | `FUN_006caac0` | R12/R23 | moyenne | API oui, branchement non | statut monde non modélisé |
| 14 | statut animaux | `FUN_006caac0` | R12/R23 | moyenne | API oui, branchement non | statut monde non modélisé |
| 15 | réputation | `FUN_006caac0` | R12/R23 | moyenne | API oui, branchement non | statut monde non modélisé |
| 16 | statut attractions | `FUN_006caac0` | R12/R23 | moyenne | API oui, branchement non | statut monde non modélisé |
| 17 | statut taille | `FUN_006caac0` | R12/R23 | moyenne | API oui, branchement non | statut monde non modélisé |
| 18 | nourrir un animal | `FUN_0070df88` | R12/R23 | moyenne | API oui, branchement non | pas d'événement de nourrissage dans `Simulation` |
| 19 | récupérer un montant de pièces | événement pièces | R12/R23 | haute | oui (inchangé) | sémantique existante conservée |
| 20 | dégager des tas de neige | `FUN_00712240` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 21 | terminer une collection | nombre de collections | R12/R23 | moyenne | oui | `Session::collection_event`, absolu = collections complétées |
| 22 | toucher des villageois | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 23 | attraper Scrat | `FUN_006d8e7c` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 24 | (absent de `21_004`) | absolu | R12/R23 | moyenne | API oui, branchement non | aucun exemple livré, aucun déclencheur |
| 25 | aimer le village d'un voisin | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement social |
| 26 | jouer à un mini-jeu | `FUN_006a3608` | R12/R23 | moyenne | oui | `Session::start_run` → incrément 1 |
| 27 | visiter le village de Scrat | `FUN_0053757c` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 28 | trouver Scrat dans son village | `FUN_006a2b00` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 29 | faire pivoter une entité | entité | R12/R23 | moyenne | API oui, branchement non | pas d'événement de rotation dans `Simulation` |
| 30 | regarder une vidéo | `FUN_004ca88c` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 31 | récupérer des cœurs | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 32 | ajouter un ami aléatoire | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement social |
| 33 | se faire des amis | nombre d'amis | R12/R23 | moyenne | API oui, branchement non | pas de compteur d'amis modélisé |
| 34 | entrer dans le Dino World | `FUN_004dcfd0` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 35 | revenir du Dino World | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 36 | utiliser la récupération rapide | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 37 | ouvrir l'inventaire | `FUN_004945ec` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 38 | placer un objet d'inventaire | `FUN_004dcfd0` | R12/R23 | moyenne | oui | `place_from_stock` → incrément 1 |
| 39 | battre un record Kung-Fu Scrat | score | R12/R23 | moyenne | oui | `Session::finish_run` (Kung-Fu) → absolu |
| 40 | gagner des points Kung-Fu Scrat | `FUN_006a2b00` | R12/R23 | moyenne | API oui, branchement non | delta (points) de l'événement non sourcé |
| 41 | compteur de récupération rapide | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 42 | score de récupération rapide | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 43 | bâtiments en récupération rapide | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 44 | liste d'entités spéciale | liste `entities` | R12/R23 | faible | API oui, branchement non | formule `FUN_006ca86c` non décodée (incrément plafonné) |
| 45 | (absent de `21_004`, Dino World) | cas spécial | R12/R23 | moyenne | non | liste monde Dino World non modélisée |
| 46 | production de l'arbre à daman | défaut | R12/R23 | moyenne | API oui, branchement non | déclencheur précis non sourcé |
| 47 | production des arbres d'amis | défaut | R12/R23 | moyenne | API oui, branchement non | pas d'événement social |
| 48 | personnaliser un habitat | entité + delta | R12/R23 | moyenne | API oui, branchement non | pas d'événement de personnalisation dans `Simulation` |
| 49 | promo croisée | `FUN_006c5f50` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |
| 50 | jouer à L'œuf de Sid | `FUN_006db16c` | R12/R23 | moyenne | API oui, branchement non | déclencheur mini-jeu Sid non branché (delta à confirmer) |
| 51 | production du bateau pirate | récolte | R12/R23 | moyenne | oui | `harvest` → entité (c==2), delta 1 par récolte (delta non sourcé) |
| 52 | améliorer le kit Bonhomme de neige | `FUN_0071d530` | R12/R23 | moyenne | API oui, branchement non | pas d'événement dans `Simulation` |

## Limites

- Le delta des événements branchés vaut 1 (un placement, une adoption, une
  récolte, un mini-jeu) ; `param_3` n'est pas documenté événement par événement.
- Le kind 5 utilise le solde de pièces courant ; la sémantique exacte de
  `FUN_00808580` (solde ou total cumulé) reste à confirmer en jeu.
- Le kind 44 est une approximation de `FUN_006ca86c` (confiance faible).
- Le niveau atteint par une récompense de quête ne déclenche pas encore le
  kind 3.
- Aucun test sur les données réelles `21_003`/`21_004` n'est ajouté dans
  `reborn-core` : les tests sont synthétiques, conformément à Q4.
