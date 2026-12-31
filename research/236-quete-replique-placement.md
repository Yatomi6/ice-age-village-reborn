# 236 — Ancre de la réplique de Sid : `00499958` posée tout de suite, re-dérivée à chaque image

1. **Cause du défaut** (lot `quete-clic-bulle-fleche`, §10.1) : le garde `zoom_etabli` de
   `hud.rs` exigeait que `passage.sample(now)` rende son `hud`, c'est-à-dire `elapsed ≥
   WAIT + MOVE = 2000 ms` **après** `Passage::begin` (`loading.rs:384`, fermeture de la
   dernière réplique P55). Pendant la réplique de Sid la file `second` est déjà là mais
   `sample` rend `None` ou `hud = None` : `focus_story_actor` n'était **jamais** appelé, la
   vue restait centrée sur l'acteur (≈ 320) et non à 480. `006f611c` appelle pourtant
   `00499958` sans aucune attente de zoom.
2. **Correction (village.rs, `Projection`)** : `focus_story_actor` mémorise le **point monde**
   de l'acteur (`focus_world`) et le mode (`focus_glide` : acteur 0 = glissement `00869bcc`,
   les autres = saut `008699d4`), puis pose l'ancre immédiatement si `last_zoom` est connu.
   `update_camera` **re-dérive l'ancre à chaque image** avec l'échelle courante du passage
   (`Passage::sample`), via `Pan::reanchor` : la cible `(x, y − 160 / échelle)` glisse donc
   avec le zoom (1 → 2,2, `00504e98`) sans relancer le glissement en cours.
3. **Source de l'échelle** : `00499958` lit `DAT_019ac320` (échelle de la projection, `00869bcc`,
   `[monde+0x38]`), notre `Passage::last_zoom` ; le lift est `DAT_0198695c >> 2 = 160`
   (`quest::FOCUS_LIFT`). Projection `screen = (monde − ancre) × zoom + 320` : l'acteur tombe
   **toujours** à `y = 480 / 640` (0,75 de la hauteur), quelle que soit l'échelle.
4. **Tests déterministes** (`village.rs`) : `l_ancre_de_la_replique_pose_l_acteur_a_480_sur_640`
   (échelles 1 → 2,2 : `y = 480 ± 0,01`) et
   `l_ancre_suit_l_echelle_sans_relancer_le_glissement`. `cargo test --locked -p reborn-app
   loading::` : 167 passés, 0 échec.
5. **Reste ouvert** : la comparaison à l'écran de la réplique (panneau `0,436 · w`, bulle
   `0,480 · w`, portrait à gauche, flèche orange au-dessus) contre
   `screenshot-2026-12-30_21-10-22-waydroid.png` **n'a pas été refaite** dans ce lot :
   aucune capture du client n'a été prise faute de budget d'appels (à reprendre avec
   `DISPLAY=:0 magick import -window root`, hors dépôt).
