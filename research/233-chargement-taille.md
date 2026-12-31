# 233 — Taille de la barre de chargement et de son texte

- **Densité de l'appareil de l'essai propriétaire : 180 ppp.** Source :
  `research/58-references-originales.md` § « Accès et diagnostic d'interaction »
  — `adb shell wm density` a répondu `180` sur le Waydroid de l'essai
  (`wm size` = 1918×1052). Le facteur dp/sp → px de l'original est donc
  `180 / 160 = 1,125`.
- Les valeurs de `res/layout/loadingbg.xml` et `res/drawable/progress_bar_blue.xml`
  (200 dp, 16 dp, 2 dp, 12 sp, 8 dp ; research/156) sont des **dp/sp**, pas des
  pixels : le client les dessinait telles quelles, d'où la barre et le texte
  trop petits (point 25 de `docs/progress/problemes-2026-12-30.md`).
- Conversion appliquée dans `crates/reborn-app/src/loading/ecran_demarrage.rs`
  par une constante `DENSITY_PX_PER_DP = 180.0 / 160.0` :
  largeur 200 dp → **225,0 px**, marge basse 16 dp → **18,0 px**, coins 2 dp →
  **2,25 px**, texte 12 sp → 13,5 px arrondi à **14 px**, padding et marge basse
  8 dp → **9,0 px**. Aucune valeur n'est inventée : seul le facteur manquait.
- **Ouvert (U065)** : la hauteur du `ProgressBar` est `wrap_content` et
  `progress_bar_blue.xml` est un `<shape>` sans taille intrinsèque ; la hauteur
  reste `2 × rayon` (4,5 px) faute de source. Aucune capture de l'écran de
  chargement de l'original à 180 ppp n'a été mesurée : la conversion reproduit
  la géométrie en pixels de l'appareil, pas encore une mesure d'écran.
