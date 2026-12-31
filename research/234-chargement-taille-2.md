# 234 — Barre et texte du chargement : fractions mesurées sur la capture

- **Source : capture propriétaire de l'écran de chargement de l'original** (hors
  dépôt), 1914×1048 sur le Waydroid de l'essai (`wm size` = 1918×1052, 180 ppp,
  research/58). Mesure au pixel sur le PPM extrait de la capture.
- Relevé : barre blanche **x 534→1377, y 999→1020 = 844 × 22 px** (coins ~3 px) ;
  marge sous la barre **27 px** (image haute de 1048) ; **texte x 519→1384 =
  866 px de large** (45,25 % de la largeur), bande de glyphes **y 952→965**
  (14 px), ligne de base à y ~965 ; **écart ligne de base → barre = 34 px**.
- Fractions appliquées (`loading_metrics`, dénominateur `CAPTURE_WIDTH_PX = 1914`) :
  barre **44,096 %**, hauteur **1,149 %**, coins **0,157 %**, marge basse
  **1,411 %**, padding et marge texte **0,862 %** chacun, corps du texte
  **1,071 %** (20,5 px à 1914).
- **Corps du texte mesuré à l'écran, pas déduit du layout** : le client a été
  lancé et capturé (fenêtre 1920×1080, `grim`) ; avec `TEXT_SIZE` à 14 px sur
  1920, la phrase « Play healthy! … » mesure **591 px** alors que l'original en
  fait 866 sur 1914 (= 869 px à 1920). Il faut donc `14 × 866/589 = 20,5 px` à
  1914 px de large. La valeur « 12 sp × 1,125 = 13,5 px » du lot -1 était trop
  petite d'un facteur 1,47.
- **La barre, elle, était déjà juste** : notre rendu capturé donne barre
  x 537→1383 (846 px), y 1031→1052 (22 px), marge basse 27 px, contre 844 / 22 /
  27 sur la capture — écart ≤ 2 px.
- **Contradiction tranchée** : `loadingbg.xml` donne 200 dp de barre (225 px à
  180 ppp, 11,73 %) et 12 sp de texte, la capture montre 844 px et un corps de
  ~20 px. **C'est la capture qui fait foi** (même statut que la capture de
  l'écran studios, research/179) ; la lecture des attributs AXML ne décrit pas
  l'écran affiché (U067).
- `draw_text` de macroquad place `y` sur **la ligne de base** (`dest_y = y -
  glyph_scaled_h - offset_y`, `text.rs`), d'où l'écart mesuré jusqu'à la ligne
  de base et non jusqu'au haut du texte.
- Conséquence sur nos fenêtres : barre 564,4 × 14,7 px et texte 14 px sur
  1280×720 ; 423,3 × 11,0 px et 10 px sur 960×600 ; 421,1 × 11,0 px et 10 px sur
  955×522 (texte arrondi : `measure_text` prend un `u16`).
- **Ouvert** : le panneau sombre translucide derrière le texte sur la capture
  (≈ x 510→1390, y 943→985) n'est pas reproduit ; notre `loading_overlay` est
  étiré plein écran. Rayon des coins mesuré à ±1 px ; ratio d'écran différent
  (1,60 chez nous, 1,83 sur l'original).
