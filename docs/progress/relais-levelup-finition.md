# Relais — `levelup-finition`

[Sources et décodage](../../research/146-levelup-finition.md).

## Ce qui n'allait pas

Le panneau `0xb` n'était **plus chargé du tout** depuis le lot 145 :
`LevelUp::load` passait à `Sprite::load` toutes les frames des animations
`24_001`, dont la frame 5 — une pose de repos **vide** (bornes `0 × 0`,
0 fmodule). `Sprite::load` refuse une frame sans bornes, donc `LevelUp::load`
renvoyait `None` et `Hud::draw` sautait le bloc `if let Some(panel)`. Le
journal le disait : `Panneau 0xb : composition indisponible, U038 (19_011, P=11)`.
Le fondu et les 11 animations n'étaient jamais atteints.

## Changement

- `level_up.rs` : nouvelle fonction `anim_frames(header, anim)` qui ne retient
  que les frames **avec aire** (`w != 0 && h != 0`) ; `LevelUp::load` l'utilise
  pour bâtir la liste passée à `Sprite::load`. La frame vide reste la pose de
  repos de la boucle (`anim_frame` peut la renvoyer, `draw_sprite_alpha` ne
  trace alors aucun fmodule, comme le client).
- Test : `level_up_animation_frames_skip_the_empty_ones`.

## Vérifié au clic (journal temporaire, retiré)

- `LevelUp::draw` atteint, 207 images du panneau : `elapsed = 0 ms, alpha = 0.000`
  puis `+7 ms` par image jusqu'à `alpha = 1.000` à 350 ms. L'horloge est la même
  que le panneau : `elapsed` = temps du HUD (`passage − 2500 ms`), remis à zéro
  par `step_started` dans `drive_exit` à l'ouverture.
- Fiche 62 (anim 2) : frames 5 → 24 → 22 → 23 → 24 → 5, donc l'étincelle de
  320 ms apparaît **après** les 320 ms de repos qui suivent l'ouverture, puis
  toutes les 2,24 s (anim 2) à 4,8 s (anim 6).
- `composition chargée (19_011, P=11)` au journal, récompenses du niveau 2
  comprises.

## Reste ouvert (proposition U038)

- Les textes du panneau (CONTINUE, `MessageLevel_2`, compteurs) ne se fondent
  pas : la chaîne de `0053f500` ne cite pas `UI+0x81c`, seuls `FUN_0078bf88`
  (sprites) et `FUN_0078c814` (modules) le font.
- `table_ratio` (`004bfe7c`) des paquets `24`, `28`, `30`, `36` non extrait.

## Essai propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
