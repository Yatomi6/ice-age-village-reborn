# Relais · `quete-clic-bulle-fleche` — clic sur la bulle, flèche, position

## Fait
- **Clic sur la bulle pendant la réplique** (`hud.rs::release_at`) : la réplique s'avance,
  puis si le relâchement tombe dans `quest_rect` le clic poursuit le chemin `0071f160`
  déjà en place (`clicked_panel_phase` → `show_quest` → P24) ; ailleurs il reste consommé.
  Source : `0071f160` / `0071eae8`, aucun garde sur la réplique (research/223 §1).
- **Flèches vertes retirées** : `draw_widget` ne peint plus la flèche `28_000` anim 0
  (`UI+0x1758`), `draw_quest_arrow`, `quest_arrow_origin` et `QUEST_ARROW_TIP_RATIO`
  (mesure ± 8 px) supprimés avec leur test ; l'appel dans `hud.rs::draw` est retiré.
- **Position** : `QUEST_REPLY_CENTER_Y = 239` (mesure de la capture du 30 décembre :
  cadre y 50..439, bleu 84..411 sur 662, ramené à l'unité 640) remplace l'ancrage
  vertical ; bornage `clamp` conservé.
- Non cassé : P24 hors réplique, panneau 0xb, barre du HUD, pan `guide_to_habitat`,
  marche après la réplique, achat du bébé.
- `cargo test --locked -p reborn-app quest` : 15 passés, 0 échec.

## Reste à faire
- ~~Flèche orange~~ **résolu** : c'est la flèche de pointage du tutoriel (`POINTERS`,
  animations 50/52 de la planche des boutons P0, `01673110`) — `draw_quest_pointer`
  la pose sur la bulle, point désigné à 70 % de sa hauteur (`QUEST_POINTER_TIP_RATIO`),
  test `fleche_de_quete_tests::la_pointe_de_la_fleche_orange_tombe_dans_la_bulle`.
- Test déterministe « clic sur la bulle pendant la réplique ouvre P24 » à ajouter.
- Vérification à l'écran non faite dans ce lot (capture xvfb-run) : comparer la hauteur
  de la réplique à `~/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`.
