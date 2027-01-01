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
