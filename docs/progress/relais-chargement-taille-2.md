# Relais · lot `chargement-taille-2`

## Ce qui a été fait

- Première étape : la géométrie du chargement est passée d'une taille absolue en
  pixels de l'appareil à une **fraction de la largeur d'écran** (`loading_metrics`).
- Deuxième étape : le propriétaire a fourni **une capture de l'écran de
  chargement de l'original** (1914×1048). Elle a été mesurée au pixel et ce sont
  ses rapports qui sont codés (research/234) :

| Grandeur | Mesure sur la capture | Fraction |
|---|---|---|
| Barre (x 534→1377, y 999→1020) | 844 × 22 px | 44,096 % / 1,149 % |
| Coins | ~3 px | 0,157 % |
| Marge sous la barre | 27 px (image 1048 px) | 1,411 % |
| Écart ligne de base → barre | 33 px | 1,724 % (0,862 % + 0,862 %) |
| Texte (bande de glyphes y 954→966) | 13 px, 12 sp × 1,125 | 0,705 % |

- `crates/reborn-app/src/loading/ecran_demarrage.rs` : constantes
  `CAPTURE_WIDTH_PX`, `BAR_WIDTH_RATIO`, `BAR_HEIGHT_RATIO`,
  `BAR_RADIUS_RATIO`, `BAR_BOTTOM_MARGIN_RATIO`, `TEXT_SIZE_RATIO`,
  `TEXT_PADDING_RATIO`, `TEXT_MARGIN_BOTTOM_RATIO`, chacune avec sa provenance ;
  `loading_metrics(width)` les applique, `progress_bar_geometry` et
  `draw_loading` (barre, reflet, texte) en dépendent.
- Tests : `loading_bar_and_text_stay_the_same_share_of_the_screen_width`
  (pourcentages sur 960×600, 955×522, 1280×720) et
  `loading_bar_is_centered_and_anchored_to_the_bottom_margin` (564,431 / 14,713 /
  marge 18,056 sur 1280×720). Phases Gameloft → studios → chargement → P55,
  durées minimales, image studios et progression de la barre : intacts.

## Commandes

```bash
cargo test --locked -p reborn-app demarrage   # 8 passed
./dev check                                   # voir la réponse du lot
```

## Limites

- Les rapports sont mesurés sur **une seule** capture, à 1914 px de large ; le
  rayon des coins (3 px) est précis à ±1 px.
- La capture contredit `loadingbg.xml` (200 dp de barre) : c'est elle qui fait
  foi, la lecture de research/156 est à revoir (U067).
- Notre fenêtre (960×600, 955×522, 1280×720, ratio 1,60) n'a pas le ratio de
  l'original (1914×1048 = 1,83) : les fractions de largeur sont appliquées aussi
  à la verticale, donc la barre est proportionnellement plus épaisse chez nous.
- Aucun rendu à l'écran n'a été relancé dans ce lot : seuls les tests
  déterministes ont été exécutés.
