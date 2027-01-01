# 267 — De l’habitat à l’éclosion

Relecture du dump local all.txt, image ARM64. Les adresses incluent la base Ghidra.

## P6 et P30

005e0850 cas 6 associe la fiche 3 à 004e1838 et la frame de la fiche 9
à 92 + effectif (+ec). Dans le client, le retour anticipé de loading.rs
après selection_action empêchait ce clic. Inversement, tester la fiche
sans sélection rendait la zone active sur la carte du village.

004e1838 et 004e2368 séparent le compagnon (un occupant, 004e2bd0)
des bébés (deux ou trois). 004cc148 demande P30 **avant** 004e2fc8.
Cette dernière recalcule la remise 0049ab18 puis 0049ac34 (21_000,
798 à 800), vérifie la monnaie +6c par 008087d0, parcourt les états
+c0 de la nurserie 00643ad8, débite par 008085cc puis appelle 00670858
avec le prix signé et la monnaie. Aucun filtre de tutoriel dans cette
branche. 00671f6c concerne l’accélération, distincte du prix d’achat.
0066f1c8 puis 00670e74 contrôlent le nid prêt, 006807c0 conserve son
indice en +1c0. 00680cdc état 6 le passe à 0067172c et crédite les gains.

00573104 distingue l’action de P6 du titre d’espèce (005657ec).
005733a4 utilise v12c et v12e pour le bébé, v12e + 2 pour l’adulte.
Les fiches 34 à 36 de P30 utilisent le gabarit MessageBreedingMenu_Baby
et la loc_key de 21_001. Voir aussi les recherches 98, 220 et 226.

## P54

0067fe68 lit 19_054/9 et fixe six intervalles, donc sept positions de
gauche à droite à mi-hauteur de la jauge. 006807c0 initialise +1d0 à
−1 et +1d4 à 1. 00681fd0, palier +150 positif et +174 nul, crée
l’animation 9 de /40 entrée 1 au centre puis cherche alternativement
à gauche et à droite. Première émission immédiate, puis seuil 2000
et incrément entier delta × multiplicateur +164 / 2. Lecture à 0,9,
un passage. 00682a2c peint après l’œuf, centre en dernier. L’animation
8 de 006826e0 est un effet de changement de quart distinct.

00681074 tronque l’alpha à chaque pas (21_000/319) et calcule le Y
entier dans la zone 12. 00683418 peint /24 entrée 0 frame 1 puis le
montant à largeur de frame + 3, même Y, ancre 0x14 (haut gauche),
même alpha. 00681904 déclenche l’animation 6 après 21_000/320 puis
le fondu 295. 00682a2c dessine la planche d’œuf, sans vignette
d’espèce supplémentaire. La pose au village suit 0067172c et 0070bd80.

## P19

005f1edc fournit les entrées modèle/offre. Le client résout déjà
l’archive de chaque modèle mais changeait uniquement le prix et le
drapeau de la première carte à la réouverture. Il faut recalculer la
pose et son rectangle lors d’un changement d’âge. Conserver le filtre
006aea64, les sections 00621a90 et les prix 00502968 (recherches 261 et 262).

Les branches ARM64 005bea8c, 005bead4, 005c1fe8 et 005c2284
sélectionnent respectivement selon +6c les icônes de prix P6 182
(pièces), 29 (glands), 50 (autre). 0070bdd0 et 0070bd80 introduisent
le premier occupant d’un achat P19. Le drapeau Rust residents désigne
la famille du tutoriel, tandis que families contient les autres par
index. Marquer tous les achats avec ce drapeau empêchait arrive_family.

## Résolution des planches absentes de la recherche 264

Comme pour le panorama (253), comparer le cache meta et les entrées
AuroraX du cache amz. Dans 48_001, animation 8, les deux références
compactes de la première frame valent 1023 dans meta (205 modules).
L’entrée 1 de /48 concaténé dans amz possède 642 modules et donne 25
et 20 aux mêmes positions. Écarter la première référence ne suffit pas.
Le numéro d’archive est donné par sprite_archive(v12c), l’entrée par
v12c modulo 100 (006e1f58). Contrôle des 217 modèles du cache, sur les
26 planches distinctes des archives 48, 54 et 56 : la première
pose de chaque âge (rang 0 de v12e et de v12e + 2) ont un rectangle
et des références dans la table. Aucune substitution entre espèces.

0068367c peint un rectangle blanc plein écran avec l’alpha +1c8.
00681904 l’incrémente après le passage à l’animation 6, par pas entiers
plafonnés à 255. L’animation est lancée une fois (0085664c).

Famille complète : 00573144 donne MessageContextButtonChangeHabitat
(recherche 204), 005e0850 cas 6 donne les frames 48 et 52 (recherche
226). Il n’y a plus de prix de membre à afficher. Le changement
d’habitat n’est pas une adoption.

## Sortie dans le village

0070b9b0, cas 3 et 4, utilise les lecteurs +338 et +340. La base
est +12e (ou +134 si positif et sens du repère inversé par rapport
au bâtiment). L’arrivée joue base + 1 une fois. Le retour au repos
0070a214–0070a2f8 du troisième lecteur reprend la base. Les adultes
ont le même choix de base et un décalage de deux animations.
0070c830 et 0070b34c placent les quatre rangs sur les quatre premiers
FModules de l’habitat, avec la même échelle (recherche 87). Déclencher
le lecteur du petit au début de la phase Playing de 0070bd80.
006e21f8, profil 01986044 = 1, donne 1,33 pour /54 entrées 0 à 15
et /56 entrées 0, 1, 2, 3, 5, 6, 8 et 9, comme pour /48 entrées 1 à 14.

## Retour du propriétaire — caméra, effet et retrait de P19

0067172c appelle 0070bd80 sur l’habitat du nid. Dans 00709fec,
0070a3f4 attend que le compteur +318 soit négatif. 0070a4c0–0070a4ec
demande 008697e0 sur la position de cet objet diminuée de la hauteur
du module 4 multipliée par UI+11e50. Le zoom demandé vaut 2,2, avec
seuils de distance 50 et de zoom 0,4 (recherche 91). Après le second
délai, 0070a524–0070a904 appelle 0070b34c au rang du nouveau membre.
Le lecteur +118 joue /46 entrée 0 une fois, animation 7 pour le deuxième
membre uniquement et 2 pour les rangs 3 et 4. Le dessin 0070cc38–0070cd28
place donc l’effet sur le petit, indépendamment de celui du compagnon.
Ce lecteur est distinct des cœurs de frottement de P54.

0067032c compte comme complète la famille à quatre membres.
006adef0 lit +ec et ne retient que deux ou trois membres pour la
reproduction (006aea64, recherche 258). Le propriétaire confirme le
retrait de la famille complète du catalogue ordinaire. Appliquer ce
retrait avant le comptage et la disposition des cartes, y compris si
l’espèce retirée était la première. Le test précédent qui attendait
une nouvelle offre adulte à quatre occupants contredisait ce retour.

## Œufs en jeu libre

0066f1c8 recalcule chaque nid déverrouillé. L’état 5 de 00672b88
recale le départ à maintenant moins la première durée. Avant cette
durée, état 2. À partir de cette durée, état 3. L’état 4 exige un
âge **strictement supérieur** à la somme des deux durées. Les valeurs
sont copiées de 21_001, ints[1] et ints[2], par 00670858. Les 36 h
sont donc comptées depuis la disponibilité, sans constante dans le code.
00561fbc ne dessine alors plus le compte à rebours. 0056df28 choisit
36_003 frames 2, 3 et 4, et 0056dfc0 donne la clé de soin (recherche 73).

00670858 crée le lecteur par 0070b50c, archive /46 entrée 8,
animation 11. 0070ade8 et 0070b9b0 jouent 12 en incubation avec
l’effet 14 de 0070c490, 13 à disponibilité. 00709fec reprend 11 à
la fin de 12 ou 13. 0070c830 n’affiche le rang effectif + 1 que
pour 006704f8 ou 00670618, donc états 2 et 3. En état 4 la coquille
fendue est visible dans P30, aucun occupant supplémentaire au village.

0070e2fc renvoie 4 pour 00670618 et 5 pour 00670738. Le désassemblage
0070dbb8, absent du dump, complète 0070fd9c. 0070ddf0 et 0070de80
lisent +58 et +60 dans la ligne de 007f9c68 pour le profil standard.
004c44dc–004c44fc charge l’entrée 30 par 007f9aec. 0082e2e8 lit un
identifiant, une chaîne, 22 mots de 32 bits, trois mots de 64 bits
et six mots de 32 bits. Les colonnes +58 et +60 sont invariantes sur
les cinq lignes du cache. Elles indexent 24_004. Si elles divergent,
le rang animal de 007f8bbc sera nécessaire. Clic sur la pastille prête
confirmé par le propriétaire, ouverture de P54 par 006807c0.

00709928 copie 21_000[0x53] en +354. 00709fec décrémente +368 et
le recharge à la fin de 12/13 quand il reprend 11 pour un passage.
À échéance, 0070ade8 relance l’animation de l’œuf après son choix
d’occupant. La simulation de l’œuf reprend ce délai hors interruptions
par les autres lecteurs. Les colonnes de 21_030 correspondent à
ids_c[0] et ids_c[2] du parseur existant (quatre ids_b dans le cache).

004e250c recherche l’espèce dans les trois nids et appelle directement
00670e74 en état 3. Sinon 004cc148 ouvre P30 et 004e2700 empêche
une seconde adoption en état 4. 00670e74 impose le délai de 449 ms
depuis la confirmation (UI+a48), également pour un clic dans le village.
