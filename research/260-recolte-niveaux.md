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
