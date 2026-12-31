# 234 — Barre et texte du chargement : fractions mesurées sur la capture

- **Source : capture propriétaire de l'écran de chargement de l'original** (hors
  dépôt), 1914×1048 sur le Waydroid de l'essai (`wm size` = 1918×1052, 180 ppp,
  research/58). Mesure au pixel sur le PPM extrait de la capture.
- Relevé : barre blanche **x 534→1377, y 999→1020 = 844 × 22 px** (coins ~3 px,
  première et dernière ligne en retrait de 1 px) ; marge sous la barre **27 px**
  (image haute de 1048) ; **bande de glyphes du texte y 954→966 (13 px)**, ligne
  de base à y 966 ; **écart ligne de base → barre = 33 px**.
- Fractions appliquées (`loading_metrics`, dénominateur `CAPTURE_WIDTH_PX = 1914`) :
  barre **44,096 %**, hauteur **1,149 %**, coins **0,157 %**, marge basse
  **1,411 %**, padding et marge texte **0,862 %** chacun (33 px partagés comme
  les 8 dp + 8 dp de `loadingbg.xml`), texte **0,705 %** (12 sp × 1,125 = 13,5 px,
  que la bande mesurée de 13 px confirme).
- **Contradiction tranchée** : `loadingbg.xml` donne 200 dp de barre (225 px à
  180 ppp, 11,73 %), la capture montre 844 px (44,10 %), et le texte long
  (`banner.txt`, 97 caractères) occupe 865 px de large. **C'est la capture qui
  fait foi** (même statut que la capture de l'écran studios, research/179) ;
  la lecture « 200 dp » de research/156 ne décrit pas la barre affichée (U067).
- `draw_text` de macroquad place `y` sur **la ligne de base** (`dest_y = y -
  glyph_scaled_h - offset_y`, `text.rs`), d'où l'écart mesuré jusqu'à la ligne
  de base et non jusqu'au haut du texte.
- Conséquence sur nos fenêtres : 564,4 × 14,7 px de barre sur 1280×720, 423,3 ×
  11,0 px sur 960×600, 421,1 × 11,0 px sur 955×522 ; texte arrondi à 9 px
  (1280) et 7 px (960, 955) parce que `measure_text` prend un `u16`.
- **Reste ouvert (U065 fermée pour la hauteur)** : le rayon des coins est mesuré
  à ±1 px ; le rapport largeur/hauteur de notre fenêtre (1,60) diffère de celui
  de l'original (1,83), les fractions de largeur sont donc appliquées telles
  quelles à la verticale comme le demande la consigne.
