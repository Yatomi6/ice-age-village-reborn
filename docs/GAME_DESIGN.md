# Conception du jeu (cible 1:1)

## Ce qu'est l'original (analyse)

Ice Age Village (Gameloft, 2012) est un jeu de construction de village et de
gestion sur mobile :

- Le joueur construit des **habitats** sur une carte enneigée ; chaque habitat
  accueille des **animaux** de l'univers des films (mammouths, paresseux,
  tigres à dents de sabre, dodos, dinosaures…).
- Les animaux **produisent des pièces** avec le temps ; on les récolte en
  touchant les bulles. Les pièces servent à acheter habitats, animaux et
  décorations.
- Des **quêtes scénarisées** données par les personnages (Manny, Sid, Diego,
  Scrat…) guident la progression et récompensent le joueur.
- **Élevage** : combiner des animaux (mâle/femelle) pour obtenir des petits,
  avec nurserie et familles.
- **Progression par niveaux** débloquant habitats, animaux et fonctionnalités ;
  courbe d'XP propre.
- Monétisation : pièces premium (glands), cœurs, accélérations, événements
  saisonniers.
- Dimensions sociales : amis, visites de villages, classements, collections et
  succès.
- Mini-jeux (Kung Fu Scrat, Sid's Egg Rescue), **Dino World** et missions
  associées.

Le catalogue de localisation officiel recense **325 animaux, 51 habitats, 294
décorations, 112 bâtiments fun, 30 spéciaux, 37 environnements, 1 472 quêtes**
et 16 langues. Les tables extraites de l'APK donnent notamment 768 éléments
(`21_001`), 621 entrées de prix effectifs (`21_002`), 1 320 définitions de
quêtes (`21_003`) et 1 518 tâches (`21_004`) ; ces comptes décrivent le corpus
local extrait, pas une promesse de couverture de toutes les versions.

## Notre cible

Reproduire **exactement** ce jeu en Rust : mêmes écrans, images, sons, polices,
chiffres, textes et sauvegardes. Les chiffres et règles ne sont pas choisis par
nous : ils sont **extraits des tables de l'original** (archive 21, XTEA
« XOR32 ») et des fonctions de `libiceage.so`, avec provenance et niveau de
confiance dans [`research/`](../research/README.md).

Le dépôt est public depuis le 26 décembre 2026 ; il ne contient aucun asset,
texte `.LANG`, table ou sauvegarde propriétaire. Les assets sont chargés à
l'exécution depuis un cache local alimenté par l'APK possédé par l'utilisateur
(voir [la politique d'assets](REFERENCE.md) et
[l'architecture](ARCHITECTURE.md)).

L'ancien prototype TypeScript (v0.1) et ses valeurs inventées ont été
supprimés de l'historique actif.

## Politique de fidélité

- **Visuel** : assets originaux (atlas BSPRITE décodés, polices bitmap
  originales, résolutions et positions de référence).
- **Audio** : sons et musiques originaux (banques `.mpc` converties en WAV).
- **Données** : tables originales (animaux, habitats, quêtes, niveaux, prix,
  timers, production, élevage, inventaire).
- **Sauvegarde** : formats originaux `IceAge*`, lus et réécrits avec des
  contrôles de robustesse.
- **En ligne** : reporté ; le jeu reste jouable hors ligne.

## Couverture actuelle du moteur et du client

État au 26 décembre 2026, après les lots R5/R6/R7/E7. Chaque domaine est
data-driven et séparé du rendu dans `reborn-core`.

| Domaine | Implémentation | Limites / confiance |
|---|---|---|
| Village, grille, placement | `reborn-core::village` : dimensions, masques, occupation, ordre d'insertion ([26-village-rules](../research/26-village-rules.md)) | données chargées par l'appelant ; rendu/caméra non validés 1:1 |
| Économie, commerce, boutique | `reborn-core::simulation`, `reborn-formats::shop` : prix effectifs, vente, stock, inventaire, aura de décoration, bonus VIP ([24-economy](../research/24-economy.md), [33-boutique-inventaire](../research/33-boutique-inventaire.md)) | correspondance `21_002.category` → niveau minimum de confiance moyenne ; certains champs restent indéterminés (E7) |
| Production et collecte | Cycles `21_001`, récoltes horodatées et reprise hors ligne ([08-tables](../research/08-tables.md), [15-local-progress](../research/15-local-progress.md)) | unité/role exacts de certains champs `21_001` encore non établis par E7 ; interprétation de confiance moyenne |
| Élevage et familles | Format `IceAgeBreeding` (3 emplacements), `Nursery`, adoption, réductions de famille ([22-breeding](../research/22-breeding.md), [29-familles-elevage](../research/29-familles-elevage.md)) | sens de `flag` et de `timer_or_value` non confirmé par capture occupée ; bouton d'élevage refusé proprement faute de tables de familles décodées |
| Quêtes | `reborn_formats::quests` + `reborn-core::quests` : 1 320 quêtes, 1 518 tâches, 52 `TaskKinds`, prérequis ET (mode 1 quête, mode 2 niveau), `state` et récompenses ([12-quests](../research/12-quests.md), [23-quest-rewards](../research/23-quest-rewards.md)) | `reward_a` = pièces, `reward_b` = 2ᵉ monnaie (nom non fourni), `reward_c` = XP ; les kinds 24 et 45 sont absents du corpus local ; 3 types de tâches sont suivis automatiquement |
| Collections, succès, événements | 32 collections (`21_012`), 37 succès (`21_005`), événements datés (`21_014`), articles (`21_017`) ([31-collections-evenements](../research/31-collections-evenements.md)) | déclencheur du succès de kind 0 non décodé ; dates LiveOps fournies par l'appelant ; sémantique de certains champs `21_028` non établie |
| Progression, VIP, déblocages | Courbe `21_011` (25 niveaux), 6 niveaux VIP `21_022`, 51 avantages `21_023`, 15 fiches `21_024`, libellés `21_025`, paliers `21_018`, paliers animaux `21_030`, projets `21_016` ([17-economy-levels-quests](../research/17-economy-levels-quests.md), [19-vip-animal-tiers-npcs](../research/19-vip-animal-tiers-npcs.md)) | récompense de base de niveau fournie par l'appelant ; plusieurs rôles numériques restent de confiance basse |
| Mini-jeux et Dino World | `reborn-core::minigames` : Kung Fu Scrat, Sid's Egg Rescue, progression Dino World ([28-mini-jeux-dino](../research/28-mini-jeux-dino.md)) | réglages de score et échelles de récompense fournis par l'appelant, valeurs distantes/non décodées |
| Audio | `reborn-core::audio` et banques `.mpc` converties ; événements, musiques, ambiances et SFX ([13-audio](../research/13-audio.md), [34-audio-jeu](../research/34-audio-jeu.md), [41-audio-banques](../research/41-audio-banques.md)) | couverture vérifiée par outil ; absence de certains `.mpc` dans l'APK |
| Sauvegardes | `reborn-formats::save`, `breeding`, `collections`, `shop` : Map, QuestStatuses, PlayerVO, Collections, NewAchievements, Breeding, DTData, Inventory ([11-save-format](../research/11-save-format.md), [27-saves-fields](../research/27-saves-fields.md), [47-sauvegardes-robustesse](../research/47-sauvegardes-robustesse.md)) | contrôles structurels Reborn ; acceptation en jeu original non validée ; champs opaques conservés |
| Rendu et écrans | `reborn-render` : composition, texte, SVG, 13 scènes déclaratives ([37-reborn-render](../research/37-reborn-render.md), [42-rendu-svg](../research/42-rendu-svg.md), [46-scenes-render](../research/46-scenes-render.md)) ; client : écrans R6 et textures R7 | pas encore de conformité pixel à pixel ; scènes déclaratives pas toutes branchées dans le client |

## Interface et validation

- Le client propose l'écran titre/chargement, le HUD village, la boutique
  (9 onglets, fiche, achat/vente), les quêtes, la nurserie, les collections,
  les succès, les déblocages et les mini-jeux. Les écrans sont décrits par
  famille dans [docs/validation/](validation/README.md).
- R7 charge les textures originales et corrige la clé magenta ; R8 corrige les
  correctifs bloquants du client (entrée mini-jeux, prix de boutique, HUD,
  libellés).
- La première campagne comparative V9, antérieure à R6, obtient 13 scénarios
  `pass` sur 20 sans atteindre le 1:1. Les écarts prioritaires et les écrans
  encore absents sont listés dans
  [rapport-v9](validation/rapport-v9.md) et
  [50-validation-post-r7](../research/50-validation-post-r7.md).

## Hors périmètre immédiat

- Amis, visites, classements, événements serveur → reportés.
- Achats réels et publicité → aucun.
- DLC, APK fractionnés, OBB et autres versions de l'APK → non pris en charge
  par l'import.
- Extensions de contenu au-delà de l'original → après la validation 1:1.

## Provenance et limites

Chaque valeur de gameplay reprise de l'original doit rester accompagnée de sa
source (fichier/table, fonction Ghidra, capture) et de son niveau de confiance.
Le bilan E7 ([50-finalisation-donnees](../research/50-finalisation-donnees.md))
précise ce qui est établi (frontières des tables, round-trip octet pour octet,
275 textures sur 280 candidates) et ce qui ne l'est pas (sémantique de
plusieurs colonnes, unités, rôles de certains champs). Les hypothèses non
confirmées ne doivent pas être promues au rang de règles de simulation.
