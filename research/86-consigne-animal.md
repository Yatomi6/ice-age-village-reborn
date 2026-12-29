# 86 — Consigne Animal après la pose

Suite du [contrôle de pose](85-effets.md), profil standard de [79](79-hud-habitat.md).
Adresses Ghidra du même ARM64, vérifiées en assembleur avec le décalage
ELF de la fiche de reprise.

- 006fb47c–006fb5ac cherche un objet de type 0 accessible (0073dae4)
  avec successeur. La jointure de start.data à 21_001 ne donne aucun
  autre objet de ce type dans le cache étudié. Limiter le diagnostic à
  ce profil et à la proposition qui a passé le contrôle strict de grille.
- 006fb5b8–006fb678 lit dans le lecteur +110 la frame du rang courant.
  0078b968 applique au module de rang 4 le facteur du sprite puis arrondit
  la hauteur vers le bas. Les 22 AFrames de l'animation de base du modèle
  étudié désignent le même module à ce rang. 00869888 reçoit le pivot
  monde +240/+244, avec Y diminué de 1,5 fois cette hauteur fois UI+11e50.
  Le diagnostic utilise le cadrage terminal comme en [82](82-file-habitat-animal.md).
- 006fb680–006fb69c appelle 006f6d24 avec la cible, direction 1 et les
  quatre autres arguments nuls. 01673110 donne l'animation 52. 006f6e34
  à 006f6ef8 prend le pivot projeté entier +264/+268 et déduit en Y
  0167111c (200) fois facteur global, zoom et UI+11e50. 0085664c boucle.
- 006fb6c8–006fb6e4 transmet à 006f6804 la clé de 01673377,
  TutorialsTutorial_2_Animal_Habitat. La consigne reprend les fiches P0
  et la branche de bulle déjà décrites en 79. La file ne passe au panneau
  P6 qu'après le contrôle de cible, voir [80](80-tutoriel-habitat.md).

Le profil de projection reste limité à la caméra finale et à l'animation
de base. L'effet initial a une origine distincte, calculée par 0070b34c
selon l'état des pointeurs +328 et du modèle de 0073b94c. 0070a6d8
puis 0070a7ac–0070a7d4 réutilisent cette position et le produit zoom
fois UI+11e50. Le deuxième effet remplace la position en 0070a77c.
Ne pas confondre ces origines avec celle de la flèche.

## Correction des commandes de pose

Dans 0078baac, après le label 0078bb70, les quatre composantes du
rectangle sont multipliées par sprite+254 et tronquées individuellement.
006f0d04 réemploie le Y déjà converti. La note 85 omettait cette étape
dans le client. Appliquer le facteur du modèle de [81](81-marche-placement.md)
avant zoom et UI+11e50. Les boutons conservent leurs propres dimensions.

## Premier bouton du panneau 6

L'export local c21/01-info-hudflow.log associé à la table ARM64 permet
de préciser [82](82-file-habitat-animal.md). 00562560 lit UI+710 et
005657b0–005657dc indexe la table relative 0165a6a0 par indice moins
10, borné à 10. Les cibles des fiches 10 à 20 sont respectivement
005657e0, 005cc1dc, 00573104, 00572d74, 005733a4, 005733e4,
00572dbc, 005731b4, 005732ac, 005cc1dc, 00573424.

Pour la fiche 12, 00573124 lit +ec sur l'objet sélectionné. Les valeurs
2 et 3 bifurquent, 1 atteint 0059f0b4 et la clé MessageContextButtonBuy
(01660985) via 0072ea74. 005ae4bc mène à 005c2630. 005c26a4–005c26b4
appelle 00543028 avec 0x51a, échelle 1, alignement 3 et opacité 255.
La fiche 13 retrouve l'offre par 006ad93c, exige +ec de 1 à 3 et
teste 006704f8 en 005a4858. La sélection du prix et le déplacement
du parent 96 restent à établir avant d'activer le bouton.

## Contrôle local

Parcours du diagnostic market en Xvnc privé 1280 × 720 avec le cache APK.
Six relâchements, tiroir, boutique, fiche 34, coche puis consigne Animal
en anglais et en français. Débit unique du prix de la table. Le contrôle
français après correction place la coche à la hauteur de la référence
privée. La boutique montre encore une carte vide, les acteurs manquent
et le décor est décalé horizontalement autour de l’habitat. À taille
identique, le pivot de l’habitat reste au même endroit sur les deux
images. Vérifier la parcelle retenue avant de changer la caméra. Captures hors dépôt.

## Origine de la carte et parcelles

La conversion laissée ouverte en [26](26-village-rules.md) peut être
précisée pour les deux lecteurs texte. Dans 004bba68, 004bbdcc–004bbdf8
lit quatre entiers. 004bbe14–004bbe80 ajoute les deux premiers aux
coordonnées de chaque parcelle, dans l'ordre X puis Y. 0065cf68 appelle
0065ce74 en 0065cfc0 pour retirer 0x400 du rectangle de 7 par 7.
004bbf48–004bbfa8 fait les mêmes additions sur les objets. 004bc01c
et 004bc020 stockent leurs coordonnées sur 16 bits, 004bc024 stocke
l'octet suivant à +f1 relativement au début de la structure à SP+180.

Le lecteur incrémental conserve les deux premiers entiers en +10/+14
(004c9968–004c9988), puis les additionne en 004c9a54–004c9aa0 et
004c9b60–004c9bb0. Aucune permutation. Appliquer les deux translations
une seule fois avant la construction de la grille et du rendu. Limiter le
profil sans retournement aux objets dont le premier octet de drapeaux
est nul. Dans start.data du cache, cette condition est satisfaite et
l'origine est nulle. Cela ne résout donc pas le décalage. La sélection
des fichiers au démarrage et les modifications ultérieures des verrous
restent à établir. La branche 004c6014 traite également les listes de
00832a04 et 00832a34, sans preuve de son exécution sur ce profil.
