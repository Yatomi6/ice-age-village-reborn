# P14 · Mesure séparée des cartes et du texte

Sur les PNG privés de 1920 × 1080, coordonnées inclusives, blanc si chaque
canal ≥ 245 (96 %). Dans [700,1160[ × [420,940[ de l’original, la boîte
est (755,420)–(1100,921), soit 346 × 502. La ligne 420 contient deux
pixels blancs à x=964–965 dans la description. Aucune ligne de 425 à 523
ne contient de blanc dans cette fenêtre. Le bas à 921 est celui du **prix**.
Sur v5 à une carte, le même y de départ inclut également la description
(x=1202–1206). En excluant celle-ci ([950,1410[ × [425,945[), on trouve
(1006,527)–(1350,921), soit 345 × 395. Ces deux hauteurs ne mesurent
donc pas le même objet. À y=524 seuls quelques pixels du coin droit passent
le seuil sur l’original. La première ligne blanche couvrant la moitié de la
carte est à 527 dans les deux images. Aucun étirement de 63 unités.

## Sources

- Cache privé, fiches 6 et 12 de 19_020, type image, y=440, sprite 201,
  trame 0. Le mot 6 est un indice de trame. Les limites de 28_001 f0
  sont (−107,−129), 214 × 258, soit y logique [311,569[ avec ombre.
  Les zones 24/25 ont y=312, h=250. Les libellés 7/13 ont h=30 et les
  prix 9/15 h=47. Les barres 8/14 sont à y=542, toutes deux en trame 53.
- Dump 00516210, lignes 275755–275864, et [274](274-extensions-placement-contour.md).
  Le repositionnement conserve la hauteur lue par 00664968. La variante 0
  prend les centres 447 et 738 des zones 24/25, la variante 3 prend x=595
  sur la fiche 12. Avec le décalage entier de 106 unités (1137 × 580 ÷ 960 tronqué, moins 580), les origines deviennent
  553, 844 et 701. L’origine du sprite diffère du centre de son contenu.
- Essai non intégré 211ffc8, note 275 et mesures refaites ici. Vérification
  ARM64 à 005916e0, appel de 00542f48 avec police 0x520, palette 0 et
  alignement 3. Atlas 1_006, ombre à +1 et alpha/3 ([117](117-p6-croix.md)). Les avances d’espace de la trame 1 donnent les
  largeurs observées en anglais. Le disque de 28_000 f70 remplace le carré
  f12 au dessin. Son rouge dans v5 est 3 px trop haut, soit +2 unités
  logiques après arrondi (mesure ±1 px).
- [269](269-extensions-territoire.md) donne les trames 29 et 22. La 182
  utilisée auparavant dépasse de 11 px en haut. L’avance comprend x + w
  du module, comme dans [90](90-prix.md). Omettre x=6 pour le gland
  décalait le montant de 6 px vers la gauche. Demi-largeur entière et
  ombre du montant vérifiées sur les deux prix du même rang de 21_000.

## Mesures comparables

Original Waydroid anglais et scénario Xvnc à 1920 × 1080 en langue 0,
mêmes montants (compteur 3). Avant = branche de départ, distincte de v5.
Coordonnées extrêmes incluses (gauche, haut, droite, bas), en pixels.
La dernière colonne donne le maximum des écarts absolus sur ces quatre bords.
Pour les cartes, le blanc est isolé entre y=480 et 680, puis le montant
entre 876 et 940. Le rectangle extérieur va du premier fond clair au bas
de la barre, hors ombre.

| Élément | Original | Avant | Après | Écart avant → après |
|---|---|---|---|---|
| Carte glands | 755,524,1101,945 | 755,525,1101,945 | 755,524,1101,945 | 1 → 0 |
| Carte pièces | 1246,524,1592,945 | 1246,525,1593,945 | 1247,524,1593,945 | 1 → 1 |
| Blanc supérieur glands | 755,524,1100,626 | 757,527,1100,628 | 757,526,1100,627 | 3 → 2 |
| Blanc supérieur pièces | 1247,524,1591,626 | 1248,527,1591,628 | 1248,526,1591,627 | 3 → 2 |
| Barre glands | 755,867,1101,945 | idem | idem | 0 → 0 |
| Barre pièces | 1246,867,1592,945 | 1246,867,1593,945 | idem avant | 1 → 1 |
| Libellé glands | 876,548,993,578 | 875,548,992,578 | idem avant | 1 → 1 |
| Libellé pièces | 1375,548,1472,578 | 1376,548,1472,578 | idem avant | 1 → 1 |
| Montant glands | 936,895,977,921 | 930,895,972,921 | 936,895,978,921 | 6 → 1 |
| Montant pièces | 1391,895,1517,925 | 1387,895,1513,926 | 1392,895,1518,926 | 4 → 1 |
| Icône pièce | 1336,890,1376,930 | 1337,879,1385,929 | 1336,890,1376,930 | 11 → 0 |
| Illustration gauche | 791,682,1082,860 | idem | idem | 0 → 0 |
| Illustration droite | 1282,682,1573,860 | 1283,682,1573,860 | idem avant | 1 → 1 |
| Titre | 1005,269,1346,307 | 1047,274,1305,307 | 1005,269,1346,307 | 42 → 0 |
| Description | 833,390,1524,424 | 843,390,1515,424 | 833,390,1525,424 | 10 → 1 |
| Croix rouge | 1668,113,1756,200 | 1668,110,1759,200 | 1670,114,1756,201 | 3 → 2 |
| Panneau bleu | 622,206,1735,1001 | 622,206,1736,1001 | idem avant | 1 → 1 |
| Cadre clair | 604,171,1753,1019 | 605,171,1754,1018 | idem avant | 1 → 1 |
| Mascotte, orange | 110,327,599,1060 | 111,327,598,1061 | idem avant | 1 → 1 |

Masques RVB dans les zones correspondantes, pour reproduire les repères.
Fond clair R>160 G>180 B>185, barre G>110 G−R>30 G−B>50,
libellé R<150 B>150, icône R−G>15 G−B>10, illustration R<135 ou B<130,
croix R>150 G et B<90, panneau B>205 R<80 G>120, mascotte R>155
R>1,35G G>60 B<85. Cadre blanc sur les côtés (gauche à y=390) et
en haut, base grise R et G>195 B>190 à x=880–1099. Ces seuils sont
des outils de mesure. Ils n’entrent pas dans le rendu.

Le premier pixel clair à x=920 est à y=524 (R=G=B=241) contre 525
avant correction. Le bord est donc tronqué au pixel inférieur
(311 × 1,6875 = 524,8125). La hauteur native et les positions des barres
restent intactes. Les limites mesurées concordent à ±2 px, sans impliquer
une identité de chaque pixel du dégradé.

Variante offerte, v5 puis client final anglais, même fenêtre sans description.
Blanc et prix (1006,527)–(1350,921) puis (1006,526)–(1350,921).
Fond à x=1005–1351, haut 525 → 524, barre y=867–945, libellé
(1125,548)–(1242,578), illustration (1041,682)–(1333,860).
Pour contrôler la forme, superposition locale après translation de 250 px
entre les bords gauches. L’original ne montre que la variante à deux cartes.
La position absolue de l’offre repose sur 00516210. La routine qui choisit
le disque et son décalage reste à identifier. Aucun changement de P3,
du contour de sélection ni des autres utilisateurs de la police.

## Retour propriétaire · décor et boutons

La première superposition ne contrôlait que le panneau. Le décor 30_003
laissait voir le village sur les deux côtés. Sur les captures 2 et 3 fournies,
appariement SIFT du module principal avec sa texture privée, puis ajustement
affine RANSAC (tolérance 2 px). Échelle x 2,2455 → 2,6591, y 2,2419 →
2,2443. Translation du module principal x=112 → −80, y=107 inchangé.
Le rapport horizontal correspond à 1137/960. Fiche 0, mot 28 = 3.
0054313c (dump lignes 292050–292057) lit les bits 0 et 1 de +0x38,
voir [151](151-levelup-couverture.md) et [229](229-nurserie-fin.md).
Le repère du fond s’étire avec son origine (484,356). Son facteur HD
reste appliqué. Les autres fiches gardent leur ancre, sans étirement.

0054313c, lignes 292012–292035, remplace le mot 6 par le mot 20
(+0x28) sur appui. Dans 19_020, fiches 6/12 de 28_001, trames 0 → 1,
barres 8/14 de 28_000, 53 → 54. Fiches 10/16 inchangées. Pour le disque
identifié sur la référence, 19_034 associe 28_000 f70 à f71 au mot 20.
Le couple 12/32 de 19_020 concerne la croix carrée. Le couple rond est
retenu par correspondance d’asset, faute de capture originale enfoncée.
Le geste suit le traitement de P19 (annulation à la sortie du bouton).
Aucune durée ajoutée, les fiches portent −1 comme indice d’animation.
