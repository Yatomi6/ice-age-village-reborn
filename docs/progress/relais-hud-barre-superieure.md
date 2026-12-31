# Relais · lot `hud-barre-superieure` (V5)

- **Mesure client** : capture 1280 × 720 en écran virtuel (research/244). Les positions de table de la barre concordent avec la référence (0 u sur la plaque 7 et le fond 5 ; ± 4 u sur les montants 59/60). Seul écart réel : l'**avatar**, peint à son module 46 × 48 à son ancre (466, 32) au lieu du disque de 65 u mesuré à 426…490 / 0…63.
- **U052** : `FUN_0078bf88` est un dispatcheur de modules (aucune taille calculée) ; l'alignement reste `FUN_0078bdb4` → le module est étiré aux bounds. Implémenté dans `hud.rs` : `bar_bounds_paint` + `bar_avatar_geometry`, correction mesurée (−7, +1) u, fiches 93 et 94 seulement.
- **Tests** : `cargo test --locked -p reborn-app hud` → 80 passés, dont le nouveau `the_avatar_is_stretched_to_the_frame_bounds`.
- **Limites** : la capture n'a été mesurée qu'en masque global (bleu 155…952 / 0…57) ; la comparaison fiche par fiche repose sur research/219 et sur la géométrie de table, pas sur une boîte par fiche de notre capture. `./dev check` lancé une fois à la fin.
