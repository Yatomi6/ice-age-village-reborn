# Conception du jeu

## Boucle de jeu de l'original (analyse)

Ice Age Village (Gameloft, 2012) est un **jeu de construction de village / gestion** sur mobile :

- Le joueur construit des **habitats** sur une carte enneigée, chaque habitat accueillant des **animaux** de l'univers des films (mammouths, paresseux, tigres à dents de sabre, dodos, dinosaures…).
- Les animaux **produisent des pièces** avec le temps ; on les récolte en touchant les bulles. Les pièces servent à acheter de nouveaux habitats et animaux.
- Des **quêtes scénarisées** données par les personnages (Manny, Sid, Diego, Scrat…) guident la progression et récompensent le joueur.
- **Élevage** : combiner des animaux pour obtenir des petits et progresser dans les collections.
- **Progression par niveaux** qui débloque habitats, animaux et fonctionnalités.
- Monétisation : pièces premium (glands), accélérations, événements saisonniers.
- Dimensions sociales : amis, visites de villages, classements, collections et succès.

## Notre tranche verticale (v0.1)

| Système | Implémentation |
|---|---|
| Carte | Grille 20×14, caméra libre (drag + molette), placement avec fantôme valide/invalide |
| Habitats | 7 types, 6 biomes, coûts et niveaux de déblocage, capacité et production de base |
| Animaux | 19 espèces, biome, rareté, `incomePerMin`, `breedTimeSec`, déblocage par niveau |
| Économie | Pièces + glands + XP, production continue plafonnée, collecte par clic |
| Élevage | 2 parents → bébé après minuterie, accélération payante en glands |
| Quêtes | 9 quêtes en chaîne, 6 types d'objectifs, récompenses, réclamation manuelle |
| Progression | Courbe d'XP (`40 × (n-1)^1.45`), niveau max 50, déblocages automatiques |
| Sauvegarde | LocalStorage, versionnée, reprise hors ligne |

## Équilibrage actuel

- Départ : 200 pièces, 3 glands, 1 habitat gratuit (Grotte de glace).
- Revenu d'un mammouth : 1,2 pièce/min. Un habitat de base ajoute 1 pièce/min.
- Coût du 2e habitat : 350 pièces (niveau 2). Fin de la première boucle de jeu en ~3 minutes.
- Élevage : 30 s (mammouth) à 10 min (tyrannosaure). Accélération : 1 gland par tranche de 5 min entamée.
- Stockage plafonné à 8–12 h selon l'habitat pour encourager les visites régulières.

## Choix de fidélité et écarts assumés

- **Fidélité** : boucle construire → accueillir → récolter → élever → quêtes, personnages, biomes, ton visuel glacé.
- **Écarts v0.1** : pas encore de décorations, de voisins/visites, d'événements, de collections, de succès, de musique/SFX, ni de monétisation.
- **Éthique** : aucune mécanique d'achat réel ni de publicité dans ce projet ; les glands sont gagnés en jeu.

## Prochaines fonctionnalités originales (au-delà de l'original)

- **Saisons dynamiques** : la carte évolue (tempêtes de neige, fonte, floraison) avec bonus de production.
- **Expéditions** : envoyer des animaux explorer la carte pour ramener des ressources et espèces rares.
- **Journal de Scrat** : mini-jeu / collection de glands cachés sur la carte.
- **Familles et lignée** : arbre généalogique des animaux élevés, bonus de lignée.
- **Mode photo du village** et partage.
