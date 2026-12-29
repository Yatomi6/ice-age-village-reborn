# 81 — De la fiche du marché à la recherche de place

Complément de [80](80-tutoriel-habitat.md). ARM64, adresses Ghidra.

## Emplacement réservé et clic

006faf54 cas 2 désigne ani_sloth. 004951e8 exige modèle et offre par
nom. 0062c6fc bloque l'interaction hors de la cible via UI+12025 et
inscrit rang + 3 dans UI+11f1c. La table 0165b550 lue par 004da9e4
associe l'indice 3 à P19/32, seule fiche admise par 006fb1b0.
005e0850 cas 19 branche les deux rappels de la fiche 34 (offset
0x110), 00646064 et 006460c4. Ils transmettent 3 à 004da9e4 puis
004db314. Le 2 initial de UI+11ebc ne suffit donc pas. Le premier
rappel y écrit 3, le second vérifie cet indice, la position initiale
dans la fiche 143 (bornes incluses) et la vitesse verticale nulle
avant 004d1da8. Celui-ci relit UI+1008[3]. La page de 005f1edc
comporte douze emplacements dont trois avant la page courante sur la
branche standard. 00608c08 teste modèle+63 puis offre+67 pour les
cartes étendues. La sélection du tutoriel prouve la cible, pas la
composition du reste du catalogue.

004d5868 renvoie -2 si le modèle manque, -1 si aucun objet du même nom
n'est présent pour le type 0, sinon le test signé de +ec supérieur à 3.
Le fichier start.data du cache ne contient pas la cible. Dans 004d5a1c
le résultat -1 permet l'événement 2 après les contrôles d'achat.
004d1394 annule UI+11ff5. Ces éléments ne prouvent pas le solde.

## Placement

004d68c0 part du centre logique. 00497504 le convertit par la caméra
et 0065bf68/0065bf9c. 00714304 prend hauteur puis largeur en l'absence
de retournement. 0073b304 appelle 0073b570 avec option nulle.
00665054 conserve les types 0 à 4 sauf le couple (2,2) qui donne
0x5e. Les couples (99,0) et (99,1) donnent 0x5d et 0x5f.
Masques et grille dans [26](26-village-rules.md).

004da8c4 borne chaque coordonnée entre zéro et dimension moins
empreinte. 00531dc4 parcourt X puis Y, conserve le premier minimum
de distance au carré parmi les empreintes strictes sans bit 0x400.
0065d4f0 cherche ensuite une place avec limite max(4, plus grande
dimension + 1). 004d692c–004d69c4 relance la recherche avec -1
(limite 100). Si elle réussit, 008699d4 recentre sur la projection
de l'origine retenue. 0073c23c place le pivot avec les dimensions.
La reconstruction de la grille à partir de start.data utilise le
même profil de coordonnées directes que [79](79-hud-habitat.md).
Elle reste un calcul de contrôle, pas une preuve du chargement
automatique de toutes les variantes de sauvegarde.

0070a904 arme objet+35e. 0070a9c4 teste ensuite 00856934 sur le lecteur
+118. Si +1c est négatif il est prêt. Sinon +2c doit être positif ou
nul et +35 actif. Aucun délai ajouté ne remplace cette condition.

## Composants isolables du panneau

00561248 lit UI+848, initialisé à 50 par 0049437c. Le cas texte 33
passe par 0059c784 et 005b2a20, positionne le bouton 34 à son Y
augmenté de cet offset, puis 005b30b8–005b30ec transmet à 005faecc et
005faf64 l'indice 3 et les coordonnées de 33 avec le même décalage.
005b94c4–005b94d8 réactive la fiche 32 lorsque le mode étendu cesse.
La fiche 143 borne les interactions. Le parent 95 utilise le masque
5 de 005536bc. L'aperçu se limite à la couche de la carte ciblée.
La flèche 133 suit 0062c6fc, cas de rang 0, facteur global 1,
X de 32 augmenté de 15 et Y augmenté de 01658630 (100), animation 51.
La sélection 32 reste propre au profil de lancement décrit en 80.

Pour l'aperçu du modèle issu de 21_001 joint à 21_002 par nom,
006e21f8, groupe 46 entrée 8, profil 01986044 égal à 1, prend
006e24a0 et la constante 0167278c (1,33). La projection montre
l'origine finale, sans prétendre reproduire le mouvement de caméra.
Le diagnostic ne traite qu'un clic immobile, sans défilement.

46_008, animation 4, frame 215 comporte deux entrées de drapeau
0x20 sur le module 0. Le contrôle accepte ces entrées seulement
si leur module décodé est un marqueur sans pixels. Le compositeur
reborn-render ne dessine que les modules image dans cette passe.

## Confirmation et animation

La branche 004d65a0 vers 0070bd80 exige l'indice 0 et un autre
test de bit nul. Elle ne s'applique donc pas à -1. Ne pas appeler
cette fonction à l'apparition de l'aperçu. 0070bd80 écrit 1 en +35c
et 300 en +318. Dans 00709fec, 0070a3f4 teste le signe **avant**
soustraction de UI+cc0. Si +318 est négatif et +ec ≤ 4, armer +35d
et initialiser +320 à 1000. Ce second compteur est traité dès cette
mise à jour, avec le même test strict avant soustraction. Sa sortie
appelle 00709b84. La branche +ec == 1 et liste vide de 00643050
peut débiter via 008085cc. Ensuite le lecteur +118 est créé si besoin
depuis le groupe 46 (0165ce74) entrée 0. 0070a648–0070a904 choisit
via 0085664c une lecture de l'animation 7 si +ec == 2, sinon 2.
La condition de fin 00856934 reste nécessaire même après les deux
compteurs. Le contrôle visuel de placement ne transmet ni 2 ni 3.

## Commande de confirmation

004d6b48 transmet la liste des options à 006f0a28 sur UI+4e8,
avec UI+468 comme objet et le mode 1. L'option 2 dépend du type du
tutoriel actif et de UI+a30. 006f0a28 choisit les frames par option
puis appelle 006f0d04. Les entrées 004dc954 et 004dcc38 consultent
006f7e3c avec (0,99999,0x15b38). Dans 004dcc38, si UI+a45 est
actif, si UI+1118 manque, si son octet +6c diffère de 1 ou son
premier mot vaut 2, l'appel à 004dcddc est direct après le filtre.
Sinon il faut le succès de 008087d0. 004dcddc appelle le slot virtuel
+b8 de UI+468. Un résultat pair refuse la pose. Sinon il atteint
004dcfd0 via 004dce70. Après enregistrement par 0052fd10, la branche
type 0 et UI+a45 nul lance 0070bd80 à 004dd404. 00709b84 incrémente
+ec s'il est inférieur à 4 avant le choix de l'effet. Restent à
résoudre la liaison du bouton au rappel, la validité native de l'objet,
la branche de paiement et les conditions du premier achat.
