# 145 — Panneau 0xb : proportions et animations

Reprise du lot `levelup-recompenses-2` ([141](141-levelup-recompenses-2.md))
suite au retour propriétaire (« tous les éléments sont là, mais mal
proportionnés, et il n'y a pas les animations »).

## 1. Vérification des proportions

### `FUN_0053f500` (échelle des textes)
Lecture intégrale (`all.txt`, ligne 289389, 48 lignes) :
- Si `param_1 == 0.0`, fixe `param_1 = 1.0`, mesure via `FUN_0053f6d8` et
  réduit à `param_7 / local_74` uniquement si `local_74 > param_7`.
- Si `param_1 != 0.0` (ex. `1.0` depuis `565c88`), n'applique **aucune**
  échelle liée à `width / 960`.

### `FUN_0055332c` et `FUN_005536bc` (ancrage et largeur logique)
- `row[0]` (id `24`, fond `30_001` frame `0`) porte `fl=5 (1|4)`, `prop=3 (1|2)` :
  `x = 480 * w / 960`, `y = 319 * h / 640`.
- Ses enfants (`par=24`) reçoivent son delta horizontal (`+88` à `1280×720`,
  où `w = 1137`, `h = 640`, `unit = 1.125`).
- Le terme `DAT_019860d0 * (child - parent)` de `FUN_0055332c` est déjà
  reproduit par la multiplication finale par `unit` (`720 / 640 = 1.125`).

### `FUN_004bfba0`, `FUN_004bfe7c` et `FUN_0054313c` (facteurs de sprites)
- Contrairement aux sprites de scène du village (`004c78b8 = 0.5`), les
  sprites d'UI sont dessinés à l'échelle logique `1.0` dans `FUN_0054313c`
  (`fVar10 = 1.0, fVar11 = 1.0` sauf si `lVar6+0x38` porte les bits 0/1).
- Tous les sprites du panneau (`30_001`, `36_004`, `28_002`, `28_000`,
  `24_004`, `24_001`) ont `flags = 0x284d8d31` → **bit 26 nul** (aucun
  doublement ×2 par `FUN_004bfba0`).
- Le facteur `table_ratio` (`FUN_004bfe7c`) n'est pas extrait dans ce lot :
  à vérifier si un des paquets `24, 28, 30, 36` porte un ratio ≠ `0x101`
  (proposition U038 pour l'écart résiduel de proportion).

## 2. Animations (trouvées et implémentées)

### A. Fondu d'ouverture de 350 ms (`UI+0x8f4 = 2`, `UI+0x81c`)
- `FUN_00497640` cas `0xb` (ligne 230455) écrit `*(u64*)(UI + 0x8f4) = 2`
  (soit mode `2`, compteur `t = 0`).
- La boucle de mise à jour (ligne 234243) incrémente `t` par `min(dt_ms, 50)`
  jusqu'à `t >= 351` (`0x15f`).
- `FUN_0055e500` (ligne 308545) calcule `UI+0x81c = t / 350.0`.
- Lignes `571887`, `572155`, `572216` : `UI+0x81c` multiplie **l'alpha**
  (`0.0 → 1.0`), et non l'échelle Y.
- Implémenté dans `level_up.rs` via `OPEN_FADE_MS = 350`, `open_alpha()` et
  `draw_sprite_alpha()`.

### B. 11 animations de confettis/étincelles `24_001` (fiches `62–72`)
- `19_011.bin`, fiches `62..=72` : `spr=1` (`24_001`, 20 animations, 154
  frames) portent `word[7] = 2, 3, 4, 5, 6` (et non `-1`).
- `FUN_00553e64` (ligne 302003) joue ces animations en boucle à
  `aframe.time * 40 ms` (`0x28`).
- Auparavant `level_up.rs` les dessinait figées sur `word[6]` (`22, 23, 24`).
- Implémenté via `ANIM_TICK_MS = 40`, `anim_frame()` et `anim: Option<usize>`
  sur `Piece::Image` ; toutes les frames d'animation sont chargées dans
  `LevelUp::load`.

### C. Animations non démontrables pour les autres fiches (pas d'invention)
- Bouton `17` (`28_000`, `anims 1`), titre `4..7` (`36_004`, `anims 21`),
  planche `9` (`28_002`, `anims 0`), fond `0` (`30_001`, `anims 0`),
  bordures `27..31` (`24_004`) : tous ont `word[7] = -1` dans `19_011.bin`.
- Aucune pulsation ou animation d'apparition supplémentaire trouvée dans
  `FUN_005e0850` pour ces fiches (restent en U038 si observées en jeu).
