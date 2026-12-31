# Relais · `quete-replique-placement` — ancre de la réplique de Sid

## Fait in this lot
- `hud.rs` : le garde `zoom_etabli` (qui attendait le `hud` de `passage.sample`, soit
  `WAIT + MOVE` = 2000 ms après `Passage::begin`) est **retiré**. `focus_story_actor` est
  appelé dès que l'acteur de la file `second` est connu — comme `006f611c → 00499958`, qui
  n'attend aucun zoom.
- `village.rs` : `focus_story_actor` mémorise le point monde de l'acteur (`focus_world`) et
  le mode de placement (`focus_glide` : acteur 0 glisse `00869bcc`, les autres sautent
  `008699d4`) ; `update_camera` re-dérive l'ancre à **chaque image** avec l'échelle courante
  du passage (`00499958` lit `DAT_019ac320`) via le nouveau `Pan::reanchor`, sans relancer un
  glissement en cours. L'acteur reste donc à `y = 480 / 640` à toutes les échelles (1 → 2,2).
- Tests : `l_ancre_de_la_replique_pose_l_acteur_a_480_sur_640`,
  `l_ancre_suit_l_echelle_sans_relancer_le_glissement`.
  `cargo test --locked -p reborn-app loading::` : **167 passés, 0 échec**.
- Source : `00499958` (ancre `y − 160/échelle`), `006f611c` (appel sans attente),
  `00504e98` (zoom du passage 1 → 2,2), research/236.

## Non cassé (vérifié par la suite de tests `loading::`)
P24 au clic sur la bulle, panneau 0xb, barre du HUD, pan `guide_to_habitat`, marche,
achat du bébé : 167 tests verts, `./dev check` en fin de lot.

## Reste à faire
- **Vérification à l'écran non faite** : comparer notre réplique (panneau `0,436 · w`, bulle
  `0,480 · w`, portrait à gauche, flèche orange au-dessus) à la capture de référence
  `~/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png` après avoir pris une
  capture du client (`DISPLAY=:0 magick import -window root`, hors dépôt). Budget d'appels
  épuisé dans ce lot.
- Disque vide de la frame 60 du bas de bulle (`00619f8c`) : toujours ouvert (research/223 §7).
- Si l'ancre tenait déjà, le `clamp` de `intro.rs` (§9) ne devrait plus mordre : à confirmer
  visuellement.
