# 223 — Réplique de Sid : clic sur la bulle, flèche orange, position (lot `quete-clic-bulle-fleche`)

1. **Clic sur la bulle pendant la réplique** : `0071f160` est le callback de clic de la bulle (`0071eae8` l'appelle) ; il joue `006c89b0(gestionnaire, +0x344, 1, 0)` puis `0071eae8` ouvre P24 — son garde est `+0x344 != -1 && *(char*)(p+0x2a7) == 0`, **aucune** condition sur la réplique. Comme le relâchement de la réplique (`0072a8ac`/`0049c398`) valide sans test de coordonnées, le même relâchement **referme la réplique et ouvre P24** quand il tombe sur la bulle. `hud.rs::release_at` : la réplique s'avance puis, si le point est dans `quest_rect` (`quest::inside`), le clic poursuit vers `clicked_panel_phase` → `show_quest` ; ailleurs, il reste consommé. research/193 (« la réplique n'ouvre pas P24 ») est corrigé sur ce point.
2. **La flèche (tranchée par le propriétaire)** : c'est la **même flèche orange** que
   le tutoriel pose quand il demande de cliquer sur l'habitat du paresseux pour lui
   trouver un ami : la flèche de pointage du HUD P0, `POINTERS` = animations **50/52**
   de la planche des boutons P0 (`rows[79][5]`, `01673110`, research/79). `hud.rs` :
   `draw_quest_pointer` la pose par la **même** mécanique que `draw_consigne`
   (`Timeline` + `pose.placement` sur le point désigné), point désigné =
   `quest_pointer_target(bulle)` = centre horizontal, `QUEST_POINTER_TIP_RATIO = 0,70`
   de la hauteur (mesure : bulle 454..661, flèche 454..599 -> 599 = 454 + 0,70 × 207).
   Test déterministe : `fleche_de_quete_tests::la_pointe_de_la_fleche_orange_tombe_dans_la_bulle`.
   L'ancienne flèche `28_000`, animation 0 (`UI+0x1758`) est **verte** — ce n'est pas la flèche de ce moment (le propriétaire la voyait « qui n'a rien à faire là »). `draw_widget` ne peint plus la flèche verte (`let _ = (arrow_row, &self.arrow)`), `draw_quest_arrow`, `quest_arrow_origin` et `QUEST_ARROW_TIP_RATIO` (mesure ± 8 px devenue sans objet) sont supprimés, ainsi que leur test.
3. **Position de la fenêtre** : la mesure de la capture donnait déjà cadre y 50..439 et bleu intérieur 84..411 sur 662 de haut ; le propriétaire la trouvait « mal positionnée, elle doit être au-dessus ». `intro.rs` : `QUEST_REPLY_CENTER_Y = 239` (centre mesuré, unité 640) n'est appliqué **qu'à la réplique de quête** (`draw_quest_reply` -> `draw_widget_at(..., Some(239))`) ; `draw_widget` (file du premier dialogue, P55 plein écran) et la file du second gardent l'ancrage de la ligne du widget (`rows[2]` / `rows[7]`), car déplacer `center` pour tous avait décalé **tous** les dialogues. Le bornage `clamp(half + margin, 640 - half - margin)` est conservé.
4. **Non cassé** : P24 hors réplique, panneau 0xb, barre du HUD, pan `guide_to_habitat`, marche après la réplique, achat du bébé (seuls `release_at` (bloc réplique), `draw_widget` (bloc flèche, centre vertical) et le retrait de l'appel de flèche dans `hud.rs::draw` changent). `cargo test --locked -p reborn-app quest` : 15 passés, 0 échec.
5. **Reste** : un test déterministe « clic sur la bulle pendant la réplique ouvre P24 » à écrire dans un lot suivant, et la vérification à l'écran.
