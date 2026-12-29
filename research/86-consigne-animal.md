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
