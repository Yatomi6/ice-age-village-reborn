# Relais · lot `chargement-taille-3`

## Ce qui a été fait

- Nouvelle référence propriétaire (31 décembre, 1914×1048) re-mesurée au pixel :
  barre **844 × 22 px** (confirmée, inchangée), **capitale 14 px**, **hauteur
  d'x 10 px**, **ligne de texte 860 px**, ligne de base à **33 px** de la barre
  (research/239).
- **Police identifiée** : **Roboto** (système Android), d'après x/capitale 0,714
  et les formes ; le cache ne contient que `fonts/glyph-map.json` (glyphes
  bitmap 1_000/1_001), aucun TTF. Le corps reste **20,5 px à 1914** : il est
  confirmé par la capitale (19,7 px déduits de Roboto) et par la largeur.
- `LoadingMetrics` gagne `text_cap_height` et `text_line_width` (constantes
  sourcées, aucune valeur inventée), et un test compare barre, capitale, ligne
  et écart de ligne de base sur **deux** écrans (960×600, 1280×720).

## Commandes

```bash
cargo test --locked -p reborn-app demarrage   # 9 passed
./dev check
```

## Limites

- Pas de nouvelle capture de notre écran ce lot (budget d'appels) : la
  comparaison visuelle réelle reste à refaire.
- Le panneau sombre translucide derrière le texte n'est pas reproduit.
- L'écart d'avance de ~5 % entre la police de macroquad et Roboto reste ouvert
  (U068) : impossible de charger Roboto sans TTF dans l'APK.
