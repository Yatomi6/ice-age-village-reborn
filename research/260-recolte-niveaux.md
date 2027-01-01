# 260 — Récolte et progression du village libre

## Seuils et panneau

Correction de [99](99-suite-niveau2.md). En ARM64, 006ed170–17c
lit le mot de 01672d40 indexé par niveau moins un, puis 004929b8
appelle 0067cd78 sur 21_000. Le tableau est constitué de séries
consécutives commençant aux couples (niveau, clé) (1,209), (61,490),
(66,681), (71,716), (76,747), (81,805), (86,849), (91,966),
(111,1064). Dès 148 la clé est 1101. Le profil de départ a le même
premier seuil que 21_011 mais la suite diffère. 0059abb8 → 005c3d84
découpe la jauge de P0 fiche 9 au prorata XP/seuil.
00510318 teste 006ed124. 00526f88 remet l'XP à zéro et incrémente
le niveau avant de créditer les deux gains et d'ouvrir 19_011.
Les multiples de 844 reçoivent 843, sinon 1011 dès 1010, 1009 dès
1008 et 1007 en dessous. Les pièces utilisent le niveau borné à 110,
845 et 846, arrondi 00530b04 à la dizaine jusqu'à 100, centaine
jusqu'à 1000, millier jusqu'à 100000, puis 10000 jusqu'à un million
et 100000 au-delà. Icônes de glands en 005adb54, 005ba40c et 005c2910
(seuils inclus 1 et 5). Pièce en 005b39c8.

## Après Continuer

004d1858 referme P11, appelle 006c57b8 puis 004e7784 au niveau atteint.
Après le cas 2 déjà traité, 004e861c et 004e9024 sélectionnent les niveaux
4 et 6. 006f3dfc cible respectivement les acteurs 2 et 4 puis 006f3c24
attend 1000 ms. Les appels à 006f36cc donnent le suffixe de clé
Dialog_NewStoryDialog, le portrait en pile +18 et le côté en +28.
Indice de frame dans 0165b5e0 (005e1844). La table 0165903c indexée
par niveau moins 8 donne les autres branches ordinaires ci-dessous.
Les paires indiquent portrait puis côté, 1 à droite.

| Niveau | Série | Paires | Début |
|---|---|---|---|
| 4 | 3 | 21 10 21 21 21 | 004e8624 |
| 6 | 4 | 41 10 41 10 41 10 | 004e902c |
| 10 | 6 | 21 00 21 00 | 004eaf0c |
| 13 | 7 | 31 10 31 10 31 10 | 004e9d5c |
| 15 | 8 | 31 10 21 40 21 40 31 | 004ece70 |
| 18 | 9 | 31 10 21 10 21 10 01 | 004edc2c |
| 19 | 10 | 01 10 01 | 004ea928 |
| 23 | 11 | 01 10 01 20 01 20 01 | 004eb6e4 |
| 25 | 12 | 31 10 31 10 31 | 004ec498 |
| 27 | 13 | 11 00 11 00 00 11 00 11 | 004ef5a0 |
| 30 | 14 | 41 20 41 00 20 41 | 004ee9e4 |

Les branches à drapeaux et services de 004e9c40, 004f0548 ainsi que
les tutoriels 004fd880 et 004fd9e8 demandent d'autres conditions
que le niveau (notamment 21_000 clé 801 et état du profil).

005c4894–b8 appelle 0054313c pour la fiche 8 dans ce découpage,
puis 005c48e0 restaure le plein écran. 005c4910 exclut le texte de
progression au niveau 1 et 005c4918 au niveau 2 sans XP.

## Production et ramassage

0073dba0 et 0073d19c, [235](235-collecte-attraction.md) pour le temps.
00710a04 applique le bonus de décoration aux pièces et passe le type
0 à 004e15ac. 0070d9e0 lit le rendement d'XP et le stade de famille,
007f8318 → 007f7ed4 → 007f8f88 donne un supplément nul en absence
d'entrée d'amélioration. 0070df88 passe le type 2 à 004e15ac.
La demande associe les deux à la récolte. L'appel isolé du type 2
est également observable au nourrissage. Le rapprochement des deux
déclencheurs sur le profil du propriétaire reste à comparer.

004e15ac → 0073dc98 centre monde de l'empreinte, 00531c2c et
006d726c créent un objet par montant positif, avec ramassage immédiat
des pièces des attractions. 0071f370 lit dans 21_000 les clés 185 à
191 et 194. 0071f730 tire un angle (0072ac1c, 007297b8) et un signe
(0072ac14, 007297f4), puis 00720640 intègre les vitesses en secondes,
cumule les vitesses verticales de montée et de descente et applique
dispersion et amortissement au rebond. Facteur 019860d0 en profil
standard, voir [152](152-b4-fond-zoom-3.md). 00720374 états 0, 2 et
1, attente jusqu'au dépassement de cinq secondes, ou ramassage manuel.
007207f4 appelle le slot +110 avant le trajet. 00720bb4, table
016746f8, type 2 → 00720cc4 → 00510318 avec montée active.
00720934 interpole en écran vers 0071f5a0 (P0 fiches 59 et 16,
mots 2 et 3) avec excursion horizontale 200 sin(πt), traînée
animation 15, dix emplacements, seuil 0,05 par image.
0071fd20 et table 016746c0 sélectionnent /24 entrée 0, animations
7/13/14 pour les pièces, 4/5/6 pour l'XP selon les seuils
195 à 198. 00720240 → 008565e4 pose deux fois UI+11e50 sur le
corps, les effets de traînée gardent leur échelle propre.

00720374 diminue l'opacité durant les deux dernières secondes
d'attente, compteur par image divisé par 80, jusqu'à 40 pour cent.
Le rappel +118 (01934d90 → 0072107c → 007207f4) rétablit l'opacité
à 100 au démarrage du trajet. 00720240 convertit le pourcentage
vers un octet pour le dessin.

## Cases de P11

004c3fa8–004c4154 lit les quatre entiers courts de 21_018 dans
l'ordre +78, +80, +7c, +84. 00526f88 compare +84 au niveau et
écarte le monde des dinosaures si déjà acquis (+350 non nul).
005b23a4–005b2410 et 005c52e4–005c5310 utilisent donc le premier
et le troisième pour la planche et la frame. 00543434 demande le
rectangle 1 s'il existe, sinon la taille de frame et le rectangle
0, nul si absent selon 0078baac. 006b0210 limite les classes 0,1,2
à une, une et deux cases. La fonctionnalité vient ensuite (00553a9c).
Matrice de [141](141-levelup-recompenses-2.md) et bordures 00553c5c
selon présence des mondes 0 et 1, hors pression.

## Pourcentage temporaire

00510318 arme UI+a00 à 1500 ms. 00492a4c plafonne UI+cc0 à
200 ms par image (également lu en 0072069c). 0055e9b4–0055ea00
place le centre vertical en pile +ec. Voir [63](63-hud-code.md)
pour les deux fondus opposés autour de zéro. 005c45e0–005c4624
formate le pourcentage entier tronqué (016604cf). 005c493c lit
la police au décalage 28d8, soit 51b, et 005c4978 dessine en
alignement 3 au centre de la fiche 9 décalé de (+5,+2).

## Correction après essai du propriétaire — pièce puis pomme

Le signalement du propriétaire et la relecture des appels lèvent
l'ambiguïté sur le déclenchement simultané mentionné plus haut.
Sur l'habitat arrivé, vtable 01933b30, le slot +108 (0070e2e0)
pose l'octet +f0 et rappelle +d8. 0070e2fc passe de 2 à 3 pour
une production prête avec +f0 non nul. 0070fd9c choisit alors
24_004 animation 47 après 46. Chacune a une seule aframe.
Le clic de nourrissage 0070df88 efface +f0, appelle +e8
(0070e500 → 0073d170 → 0073d19c, nouvelle origine) et +d8,
puis émet l'événement de quête 18. Le gain de type 2 est le
résultat de +110 (0070d9e0) borné inférieurement à 1.
Le clic sur la pièce conserve le type 0 et les événements de
00710a04. Une attraction n'a pas cette deuxième étape.

L'essai indique aussi que la taille doit suivre le village. La
lecture isolée de 00720240 donnait une taille écran trop grande.
Pour le corps des gains, on applique à la demande du propriétaire
l'échelle de l'objet de scène (004c78b8) multipliée par le zoom
courant, au dessin et au clic. Le facteur final de rendu de la
planche de gains dans l'original reste à comparer (U069).
La pastille de production garde sa taille propre (recherche 166).

## Rectification — taille écran des gains

Le propriétaire précise que seule la taille excessive du premier
rendu était en cause. 00720240 lit UI+11e50 et non le zoom caméra
019ac320. 008565e4 fixe les deux axes. La fiche 25_000 du cache
et le profil standard de 004bfba0 ne justifient pas de réduction
supplémentaire de la planche. Pour conserver la taille déjà réduite
au zoom unitaire, garder l'échelle de base transmise lors de la
création du gain (004c78b8) sans la multiplier par la caméra.
C'est une adaptation demandée, pas une mesure de la taille originale.
Le point monde reste projeté avec la caméra. Le test de clic utilise
la même échelle écran que le dessin, y compris pendant le rebond.
