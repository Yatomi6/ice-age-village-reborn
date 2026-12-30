# 104 — P19, colonne et grille à l'ouverture du tutoriel

ARM64, adresses Ghidra (ELF + 0x100000), tables du cache privé.
Complète [92](92-boutique.md) et [103](103-boutique-refonte.md).

## B1 — lecteurs des catégories

004cff30 construit la liste avec le repère négatif. 0049437c cherche
l'identifiant 0 et appelle 005f75ac avec son indice moins un. La fenêtre
UI+10c8 commence une entrée avant cet argument. Avec l'offre du tutoriel,
le repère occupe donc la case 0, les catégories 8, 0, 1, 2, 10, 7 suivent.

00561258 charge UI+850 (déplacement vertical nul au repos, 0055d10c,
0055d1dc). 005663a4 soustrait 71 à l'indice de fiche, puis lit la table
relative 0165aa14. Les entrées 13 à 18 (fiches 84 à 89) donnent dans
l'ordre 005a2240, 005a2188, 005a21a8, 005a2220, 005a2168, 005a2260.
Ces blocs passent respectivement les cases 0 à 5 et les centres corrigés
à 005facec. Cette fonction applique le clip 147, ignore les indices
visuels négatifs, teste la visibilité de 173 et lit sa largeur. 005fadec
résout la clé par indice visuel, 005fae28 rend en 0x520 palette 0,
alignement 3. La sélection 170–173 recouvre le libellé sous-jacent.
La dernière catégorie est hors de ces six cases à l'ouverture.
164–169 appellent un autre lecteur 00609c34 avec condition 006ad3e4.

## B2 — profil local, première grille ordinaire

0049457c–004945ac demande 00621a90, branche par défaut, type 0,
sous-type libre. 006aea64 résout le nom de 21_002 dans 21_001.
00665ba0–00665c04 initialise +13e, +13f, +140, +62/+63 avec
les quatre indicateurs flags_a. 00665d2c–30 initialise +60/+61.
006aee44–006aef80 écarte +61 sans occupant, 006af0a0–006af1f8
vérifie la liste de mondes (0 pour le premier village).
006af2b8 exige les bits 1 et 2 de +138. 006af654 et la suite
traitent +63 avec le profil et les promotions. Le chemin standard
ci-dessous est limité aux animaux disponibles du premier village,
sans présence, promotion, projet ou écriture distante.

Au premier niveau, la branche sous le réglage 823 de 21_000
utilise 006ae7b0 (niveau ≤ 817 → plafond 824). Pour seuil nul,
+13e nul et modèle absent, 006ae924 compare le prix pièces à 834
(niveau ≤ 831), 006ae9c4 exige +48 strictement inférieur à 841
(niveau < 838). Ces nombres sont des indices. 00621a90 exclut
+6c égal à 3. La relocation ELF 01884130 pointe sur 006afecc.
006ae098 et 006afecc distinguent le seuil +64 atteint. À priorité
006b2064 identique (+140 nul, hors projet), le départage est le
+30 signé. Les ex æquo restent à contrôler. Les offres verrouillées,
événementielles et les mutations serveur restent hors de ce profil.

005f1edc distribue depuis −3 sur douze cases pour la catégorie 0.
Les six ancres à l'intérieur de 145 après UI+848 sont 33, 38, 43,
52, 57, 62 (19_019), même motif cadre, ancre, prix, retour, info.
Voir [89](89-carte.md), [90](90-prix.md) et [98](98-b6.md).
00602968–80 choisit le format 0165fbbe (icône 29) pour +6c=1,
00602d90 le format 0165fbc6 (22) pour 0. 006e2388, 006e23dc,
006e24a0 et 0167278c donnent le facteur 1,33 des entrées 1 à 14
de /48 dans le profil 01986044=1. Le rang zéro de +12e+2 et
le second rectangle sont communs (005fc874–005fcb34).

## Titres sur deux lignes

00601a64 lit l'interligne +274 via 0078f350. 00601aa8 mesure
le nombre de lignes avec 0053f6d8 et la largeur de 96. La branche
00601b20–38 divise l'interligne par deux avec troncature pour plus
d'une ligne. 0053f500 appelle 00790168 puis, pour plusieurs lignes,
00790d30 qui additionne hauteur +288 et interligne +274 en 00790dc8.
Les deux mesures viennent de la frame 0, voir [78](78-dialogue-p55.md).
