# Relais — `levelup-proportions`

[Sources et décodage](../../research/145-levelup-proportions.md).

## Changements apportés

- **Fondu d'ouverture 350 ms** (`level_up.rs` + `hud.rs`) : `FUN_00497640`
  cas `0xb` pose `UI+0x8f4 = 2, UI+0x8f8 = 0` ; `FUN_0055e500` calcule
  `UI+0x81c = t / 350.0` (alpha `0.0 → 1.0`, pas échelle Y).
- **11 animations `24_001` (fiches `62–72`)** : `compose()` lit désormais
  `word[7]` (`anim = 2, 3, 4, 5, 6`), `LevelUp::load` charge toutes leurs
  frames et `anim_frame()` boucle à `40 ms` par unité (`FUN_00553e64`,
  `0x28`).
- **Proportions vérifiées** :
  - `FUN_0053f500` ne met pas à l'échelle par rapport à `960 × 640`
    (réduit uniquement si `scale == 0.0` et `largeur_texte > largeur_boîte`).
  - `FUN_0054313c` dessine les sprites UI à l'échelle logique `1.0` (et
    non `0.5` comme `004c78b8`).
  - Les 6 sprites (`30_001`, `36_004`, `28_002`, `28_000`, `24_004`,
    `24_001`) ont le bit 26 nul (`flags = 0x284d8d31`).
- **Tests** : `level_up_open_fade_in_matches_350ms`,
  `level_up_anim_frame_loops_at_40ms_per_unit`,
  `level_up_compose_keeps_sprite_animations`.

## Reste ouvert (proposition U038)

- Extraire les éventuels `table_ratio` (`FUN_004bfe7c`) des paquets `24`,
  `28`, `30`, `36` pour expliquer un écart de proportion résiduel éventuel.
- Aucune animation d'entrée / pulsation démontrée pour le bouton `17`
  (`word[7] = -1`) ni le bandeau `36_004` (`word[7] = -1`).

## Essai propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
