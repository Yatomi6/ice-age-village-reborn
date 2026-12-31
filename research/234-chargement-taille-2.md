# 234 — Barre et texte du chargement : fractions de la largeur d'écran

- Le lot -1 (research/233) multipliait les dp/sp par la densité (180 ppp → 1,125)
  et peignait donc des **pixels de l'appareil** (écran 1918 px, `research/58`)
  dans une fenêtre de 960 à 1280 px : la barre occupait 17,6 à 23,4 % de la
  largeur au lieu des 11,73 % de l'original.
- Fractions appliquées dans `crates/reborn-app/src/loading/ecran_demarrage.rs`
  (`loading_metrics`, dénominateur `ORIGINAL_SCREEN_WIDTH_PX = 1918`), toutes
  issues des attributs dp/sp du layout × 1,125 / 1918 : largeur 225 px →
  **11,731 %**, texte 13,5 px → **0,704 %**, coins 2,25 px → **0,117 %**, marge
  basse 18 px → **0,938 %**, padding et marge basse du texte 9 px → **0,469 %**,
  hauteur 4,5 px → **0,235 %** (toujours `wrap_content` non sourcé, U065).
- Conséquence mesurée : 150,2 px de barre et 9 px de texte sur 1280×720, 112,6 px
  et 7 px sur 960×600, 112,0 px et 7 px sur 955×522 ; le texte est arrondi au
  pixel entier parce que `measure_text` prend un `u16` et `draw_text` un `f32`.
- Test déterministe `loading_bar_and_text_stay_the_same_share_of_the_screen_width`
  vérifie chaque pourcentage sur les trois fenêtres ; les phases Gameloft →
  studios → chargement → P55, les durées minimales, l'image studios et la
  progression de la barre sont inchangées.
- **Ouvert** : aucune capture de l'écran de chargement de l'original n'a été
  fournie, donc aucune mesure d'écran ne confirme l'écart (± n px, cf. U066
  proposé) ; U065 (hauteur `wrap_content`) reste ouvert.
