# 146 — Panneau 0xb : pourquoi le fondu et les animations ne se voyaient pas

Reprise du lot `levelup-proportions` ([145](145-levelup-proportions.md)) après
le retour propriétaire du 30 décembre : « Je ne vois pas les changements
avancés par l'agent ».

## Cause trouvée : le panneau n'était plus chargé du tout

`LevelUp::load` demandait à `Sprite::load` **toutes** les frames des
animations `24_001` (fiches 62–72, `word[7] = 2..6`). Or ces animations
commencent et finissent par la **frame 5**, qui est une pose de repos vide :
`bounds = { x: 0, y: 0, w: 0, h: 0 }`, `fmodule_count = 0`.

`Sprite::load` (`loading/intro.rs`) refuse une frame dont `bounds.h == 0`
(`frame.bounds?.h == 0 → None`). La liste de frames contenait donc une frame
vide, `Sprite::load` renvoyait `None`, `LevelUp::load` renvoyait `None`, et le
panneau n'était **jamais dessiné** : `Hud::draw` sautait le bloc
`if let Some(panel) = &self.level_up`. Le journal du client le disait déjà :

```
Sortie du tutoriel : niveau 2 (00526f88), panneau 0xb ouvert (00497640).
Panneau 0xb : composition indisponible, U038 (19_011, P=11).
```

Le fondu de 350 ms et les 11 animations n'étaient donc pas « invisibles » :
leur code n'était atteint par personne. Les proportions déclarées conformes au
lot 145 n'avaient pas non plus été vues à l'écran pour la même raison.

## Preuve de la structure de `24.001` (cache local, `meta/24_001.bin`)

`24_001` : 154 frames, 298 aframes, 20 animations. Pour les animations 2 à 6
(celles que citent les fiches 62–72) :

| anim | aframes (frame, `time`) | cycle | frames visibles |
|---|---|---|---|
| 2 | 5×8, 24×1, 22×4, 23×2, 24×1, 5×40 | 2240 ms | 320 ms |
| 3 | 5×16, … , 5×40 | 2880 ms | 320 ms |
| 4 | 5×24, … | 3520 ms | 320 ms |
| 5 | 5×32, … | 4160 ms | 320 ms |
| 6 | 5×40, … | 4800 ms | 320 ms |

Bornes : frame 5 `0 × 0` (0 fmodule, rien de dessiné) ; frame 22 `79 × 109`,
frame 23 `63 × 87`, frame 24 `41 × 57` (une fmodule chacune). Le rythme reste
celui de `00553e64` (`aframe.time × 0x28` = 40 ms).

## Correction

Dans `level_up.rs`, les frames d'animation passent par `anim_frames(header, anim)`
qui ne retient que les frames **avec aire** (`w != 0 && h != 0`). La frame vide
reste la pose de repos de la boucle : `anim_frame` peut encore la renvoyer, et
`draw_sprite_alpha` ne trace alors aucun fmodule — c'est exactement ce que fait
le client, qui parcourt les fmodules de la frame.

## Vérifications faites au clic (journal temporaire, retiré depuis)

Parcours réel jusqu'à la montée de niveau, journal dans la branche du fondu et
dans `anim_frame` :

- `LevelUp::draw` **est** atteint (207 images) : `elapsed = 0 ms → alpha = 0,000`,
  `+7 ms` par image, `alpha = 1,000` à 350 ms. Même horloge que le panneau :
  `elapsed` = temps du HUD (`passage` − 2500 ms), `step_started` remis à zéro
  dans `drive_exit` à l'ouverture du panneau (`00526f88`).
- Les fiches 62–72 reçoivent un `elapsed` non nul et **changent de frame** :
  fiche 62 (anim 2) → 5 (46 images) → 24 (6) → 22 (23) → 23 (12) → 24 (6) → 5
  (1600 ms). La frame 5 ne dessine rien : l'étincelle dure 320 ms par cycle.
- `composition chargée (19_011, P=11)` : le panneau se charge de nouveau,
  récompenses du niveau 2 comprises (aucun message « récompenses
  indisponibles »).

## Ce qui reste ouvert

- Les textes du panneau (CONTINUE, `MessageLevel_2`, compteurs de récompenses)
  ne reçoivent pas `UI+0x81c` dans le client : la chaîne de `0053f500`
  (`00457c9c`, `0078f388`, `00790168`) ne cite pas `0x81c`, alors que
  `FUN_0078bf88` (sprites) et `FUN_0078c814` (modules d'un bsprite) le font.
  Seuls les sprites et les icônes se fondent.
- Proposition U038 inchangée du lot 145 : `table_ratio` (`004bfe7c`) des
  paquets `24`, `28`, `30`, `36` non extrait.
