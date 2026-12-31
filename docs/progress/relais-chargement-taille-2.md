# Relais · lot `chargement-taille-2`

## Ce qui a été fait

- La géométrie du chargement n'est plus une taille absolue en pixels de
  l'appareil mais une **fraction de la largeur de l'écran** :
  `ORIGINAL_SCREEN_WIDTH_PX = 1918` (`wm size`, research/58) sert de
  dénominateur aux pixels d'origine (dp/sp × 1,125 pour 180 ppp).
- `crates/reborn-app/src/loading/ecran_demarrage.rs` : nouvelles constantes
  `BAR_WIDTH_RATIO` (11,731 %), `BAR_RADIUS_RATIO` (0,117 %),
  `BAR_HEIGHT_RATIO` (0,235 %), `BAR_BOTTOM_MARGIN_RATIO` (0,938 %),
  `TEXT_SIZE_RATIO` (0,704 %), `TEXT_PADDING_RATIO` et
  `TEXT_MARGIN_BOTTOM_RATIO` (0,469 %), consommées par `loading_metrics(width)`
  ; `progress_bar_geometry` et `draw_loading` en dépendent désormais.
  Chaque constante garde sa provenance en commentaire.
- Tests : `loading_bar_and_text_stay_the_same_share_of_the_screen_width`
  (pourcentages vérifiés sur 960×600, 955×522, 1280×720) et
  `loading_bar_is_centered_and_anchored_to_the_bottom_margin` réécrit
  (150,156 / 3,003 / marge 12,013 sur 1280×720). Rien d'autre n'a changé :
  phases Gameloft → studios → chargement → P55, durées minimales, image
  studios et progression de la barre sont intacts.

## Commandes

```bash
cargo test --locked -p reborn-app demarrage   # 8 passed
./dev check
```

## Limites

- **Aucune capture** de l'écran de chargement de l'original n'a été fournie :
  les fractions viennent du calcul 225/1918 et 13,5/1918, pas d'une mesure
  d'image. Si le propriétaire en fournit une, mesurer la barre et le texte et
  corriger les rapports (± n px) — c'est la seule façon de valider l'écart.
- La **hauteur** de la barre reste non sourcée (`wrap_content` sur un
  `<shape>`, U065) ; elle suit maintenant la même fraction, ce qui ne la prouve
  pas.
- Le texte est arrondi au pixel entier (7 px sur 960 et 955, 9 px sur 1280)
  parce que `measure_text` prend un `u16` : l'écart au 0,704 % exact est de
  l'ordre de 0,03 point.
- Non vérifié à l'écran : le rendu réel n'a pas été lancé dans ce lot.
