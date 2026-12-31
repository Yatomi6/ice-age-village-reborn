# 239 — Chargement : capitale, ligne de texte et police (capture du 31 décembre)

- **Référence : capture propriétaire hors dépôt**
  `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-31_19-23-47-waydroid.png`,
  1914×1048 (viewport actif x 25→1888 = 1863 px), écran de chargement de
  l'original avec le village derrière. Relevé au pixel (décompression `txt:-` de
  la zone y 920→1010, luminance > 200 pour les glyphes, == 255 pour la barre).
- **Barre re-mesurée, inchangée** : x 534→1377, y 999→1020 = **844 × 22 px**,
  coins ~3 px, marge basse 28 px (bas de l'image à 1048) — identique à la
  mesure de research/234 ; les fractions `loading_metrics` sont confirmées.
  Le dénominateur reste **1914** (largeur de la capture), qui est celui validé
  à l'écran par le lot -2 ; passer à 1863 (viewport actif) élargirait la barre
  de 24 px par rapport au rendu capturé, donc non retenu.
- **Texte, nouveaux relevés** (colonnes du « P » de *Play healthy!* ) :
  capitale « P » x 519→532, y **952→965 = 14 px** ; hauteur d'x « a »
  x 536→543, y 956→965 = **10 px** ; jambage du « y » jusqu'à y 969 ; ligne de
  base y 966. La phrase entière couvre x **519→1378 = 860 px**. Écart ligne de
  base → haut de la barre (y 999) : **33 px**, comme codé
  (`TEXT_PADDING_RATIO` + `TEXT_MARGIN_BOTTOM_RATIO` = 16,5 px × 2).
- **Police** : rapport x/capitale 10/14 = 0,714, « g » simple étage, « y » à
  queue droite, « t » à coupe oblique → **Roboto**, la police `sans-serif` du
  système Android (`android:text` 12 sp de `loadingbg.xml`, densité 180 ppp).
  Le cache local ne contient **que** `fonts/glyph-map.json` (glyphes bitmap
  `1_000`/`1_001` des autres écrans) : aucun TTF dans l'APK. L'écran de
  chargement n'utilise donc pas les bitmap du jeu, mais la police système ; le
  client, lui, dessine avec la police embarquée de macroquad.
- **Corps du texte** : Roboto a une capitale de 1456/2048 = 0,7109 em ; 14 px de
  capitale ⇒ **19,7 px de corps**, ce qui recoupe les 20,5 px tirés de la
  largeur (research/234). `TEXT_SIZE_RATIO` reste **20,5/1914** : à 1280 px de
  large il donne 14 px, soit une ligne de 591 px ; l'écart de 5 % avec Roboto
  vient de l'**avance** de notre police de rendu, pas du corps.
- **Tests** : `loading_bar_cap_height_and_text_line_keep_the_reference_share_on_two_screens`
  vérifie, sur 960×600 et 1280×720, la part de largeur de la barre (44,096 %),
  de la capitale (0,731 % ± 0,06), de la ligne (44,93 % ± 2, la tolérance
  venant de l'arrondi du corps à l'entier) et l'écart ligne de base/barre
  (1,724 %) ; plus le rapport x/capitale 0,714.
- **Ouvert** : (a) la police exacte ne peut pas être chargée (aucun TTF dans
  l'APK ni dans le cache) — l'avance reste celle de macroquad ; (b) le panneau
  sombre translucide derrière le texte (~ y 931→984) n'est toujours pas
  reproduit ; (c) aucune capture à l'écran refaite ce lot (budget).
