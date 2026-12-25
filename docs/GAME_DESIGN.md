# Conception du jeu (cible 1:1)

## Ce qu'est l'original (analyse)

Ice Age Village (Gameloft, 2012) est un jeu de construction de village / gestion sur mobile :

- Le joueur construit des **habitats** sur une carte enneigée, chaque habitat accueillant des **animaux** de l'univers des films (mammouths, paresseux, tigres à dents de sabre, dodos, dinosaures…).
- Les animaux **produisent des pièces** avec le temps ; on les récolte en touchant les bulles. Les pièces servent à acheter habitats, animaux et décorations.
- Des **quêtes scénarisées** données par les personnages (Manny, Sid, Diego, Scrat…) guident la progression et récompensent le joueur.
- **Élevage** : combiner des animaux (mâle/femelle) pour obtenir des petits, avec nurserie et familles.
- **Progression par niveaux** débloquant habitats, animaux et fonctionnalités ; courbe d'XP propre.
- Monétisation : pièces premium (glands), cœurs, accélérations, événements saisonniers.
- Dimensions sociales : amis, visites de villages, classements, collections et succès.
- Mini-jeux (Kung Fu Scrat, Sid's Egg Rescue), **Dino World** et missions associées.

Contenus recensés dans les fichiers de localisation officiels :
**325 animaux, 51 habitats, 294 décorations, 112 bâtiments fun, 30 spéciaux, 37 environnements, 1 472 quêtes**, 16 langues.

## Notre cible

Reproduire **exactement** ce jeu en Rust : mêmes écrans, mêmes images, mêmes sons, mêmes polices, mêmes chiffres, mêmes textes, mêmes sauvegardes. Les chiffres et règles ne sont pas choisis par nous : ils sont **extraits des tables de l'original** (Phase 2, XOR32) et vérifiés par comparaison avec l'APK.

L'ancien prototype TypeScript (v0.1) et ses valeurs inventées ont été supprimés.

## Politique de fidélité

- Visuel : assets originaux (atlas BSPRITE décodés, polices bitmap originales, résolutions/positions originales).
- Audio : sons et musiques originaux (banques `.mpc` décodées).
- Données : tables originales (animaux, habitats, quêtes, niveaux, prix, timers…).
- Sauvegarde : format original `iav_save.bin`.
- En ligne : reporté à plus tard ; le jeu reste jouable hors ligne.

## Hors périmètre immédiat

- Amis/visites/classements/événements serveur → Phase 7.
- Achats réels/publicité → aucun.
- Extensions au-delà de l'original → après la Phase 6.
