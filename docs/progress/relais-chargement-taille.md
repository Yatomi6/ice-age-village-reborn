# Relais · lot `chargement-taille`

## Ce qui a été fait

- Facteur dp/sp → px de l'original retrouvé : **180 ppp** (`adb shell wm density`,
  `research/58`) → `DENSITY_PX_PER_DP = 1,125`.
- `crates/reborn-app/src/loading/ecran_demarrage.rs` :
  `BAR_WIDTH` 200 → 225,0 px, `BAR_RADIUS` 2 → 2,25 px,
  `BAR_HEIGHT` 4 → 4,5 px, `BAR_BOTTOM_MARGIN` 16 → 18,0 px,
  `TEXT_SIZE` 12 → 14 px (13,5 arrondi), `TEXT_PADDING` et
  `TEXT_MARGIN_BOTTOM` 8 → 9,0 px. Chaque constante porte sa provenance.
- Test déterministe ajouté :
  `loading_bar_and_text_keep_the_device_density_on_two_screens`
  (960×600 et 955×522) ; `loading_bar_is_centered_and_anchored_to_the_bottom_margin`
  mis à jour (527,5 / 697,5 / 225,0 / 4,5 sur 1280×720).
- Rien d'autre n'a changé : phases Gameloft → studios → chargement → P55,
  durées minimales, image studios et progression de la barre intacts.

## Commandes

```bash
cargo test --locked -p reborn-app demarrage   # 8 passed
./dev check
```

## Limites

- La **hauteur** de la barre reste non sourcée (`wrap_content` sur un
  `<shape>`) : 4,5 px, à confirmer par une mesure sur une capture de l'écran de
  chargement de l'original (U065).
- La conversion est en pixels de l'appareil (180 ppp, écran 1918 px) alors que
  la fenêtre du client fait ~960–1280 px : si le propriétaire juge encore la
  barre trop petite, la prochaine étape est une **capture de l'écran de
  chargement de l'original**, pour fixer un rapport à la largeur d'écran plutôt
  qu'une taille absolue. Aucune valeur n'est inventée en attendant.
