# 89 — Contenu de la carte P19 du tutoriel

Profil de diagnostic sans défilement, sans promotion, premier achat,
carte normale disponible, langue française ou anglaise. Adresses Ghidra
du fichier ARM64, vérifiées sur les instructions (ELF + 0x100000).
Complète [81](81-marche-placement.md) et [88](88-p19.md).

00573948 compare la fiche à 33. 0059c784, 005b2a20 et 005b30dc
transmettent à 005faf64 le slot 3, X de 33 et Y de 33 + UI+848.
005fb038 et 005fb048 les conservent en pile +15c et +154.
004db994 initialise +fa8 à zéro et écrit 2 si la clé du modèle est
dans la liste +f90. On traite uniquement l'état zéro, sans retournement
(+fc0 initialisé par 005f1edc), hors catégorie 11. Ce profil ne
démontre pas le tri du catalogue ni la liste +f90 en partie sauvegardée.

## Image

005fc244 exige zéro, 005fc26c exclut le couple type 3 sous-type 4.
005fc638 teste le type zéro. 00665270 initialise modèle+50 à zéro.
005fc818–005fc8a8 lit modèle+12c et, hors valeurs 2/3 de +50,
demande le rang zéro de +12e + 2 via 0078b9a0. Le modèle de 21_001
donne le groupe 100, facteur 1 (006e2388), et deux rectangles sur
cette frame. La fiche 93 est le repère. 005fc8ac–005fc9ac calcule
X = X33 + X93 − centreX94 et Y = Y33 + défilement + centreY94 − Y93.
005fcae0–005fcb34 transmet à 00543434 ces coordonnées et la taille
de 94, rectangle 1, recentrage actif, alpha 255 et facteur 1.

0078baac lit le second rectangle via le cumul des nombres de rectangles.
00543434 prend le minimum des deux rapports de dimensions et de 1.
Le plafond supplémentaire 1,2 (double 0165b9f0) × 2,5 (00487dc8)
× 0,5 (004c78b8) ne limite pas ce profil. Pour chaque axe on ajoute
à l'ancre l'échelle fois la valeur absolue de l'origine du rectangle
plus sa demi-taille entière, cette demi-taille étant soustraite si
l'origine est négative. Appel final 0078bf70 sans miroir.

## Nom

005fcfe4 saute en 00601900 pour l'état zéro. La fiche 96 fournit
position et largeur. 00601938–006019b0 traduit modèle+18 par 0072ea74.
Pour une offre disponible normale, sans filtre ni événement, les indicateurs
pile +130/+140/+158 sont nuls (005fb414, 005fb574, 005fb7a8).
005fb864–005fb880 donne +108 = 1. 006019d4–00601a30 choisit alors
la palette 1 hors monde alternatif. 0053f910 lit RVB aux adresses
01658718, 01658714, 01658710. Police 0x520 de [88](88-p6.md).
005fb8e4 et 00601b4c–00601bb0 compensent les deux termes opposés
de trois unités. Ancre au milieu haut de 96 relativement à 93,
alignement 0x11, sans ombre, opacité 255. Pour un titre sur une ligne,
0053f500 et 00791230 retranchent la demi-largeur entière et ajoutent
l'offset vertical de police sans retrancher la demi-hauteur.

## Premier module

La comparaison privée a signalé une ombre supplémentaire. 005fc94c–
005fc958 active UI+a21 pour le type zéro. 0078c268–0078c270 et
0078c2c4–0078c2cc sautent alors uniquement le module de rang zéro,
puis 005fcb44 efface le drapeau. Décaler la tranche de FModules de
la frame privée de la carte, sans modifier la feuille du village.
UI+848 provient de la constante flottante 00494594–004945ac.

## Titre de la boutique

00561270–0056129c puis 0059b880 sélectionnent la fiche 138. Hors
catégories 11 et 12, 005b9e94–005b9eec traduit MessageHUD_Tools_Shop
(016603c2). 005c27dc–005c2880 charge X et Y de 138. Alignement 4,
police 0x51d (1_003, [76](76-demarrage.md)), palette zéro. Longueur
UTF-8 au plus 15 octets, échelle 01658758 = 0,95, sinon 01658790 =
0,85. 005e0300 utilise 00791230, d’abord en noir à (+1,+1) avec
opacité multipliée par 0165873c (un tiers), puis à pleine opacité.
