# 228 — Étoiles bleues d'XP du panneau 0xb : géométrie établie (lot `niveau-montee-etoiles`)

## Lu dans le dump (`~/tmp/reborn-exports/all.txt`), hors dépôt

- `FUN_0073de04` (63 lignes, lue en entier) : **huit** quads, pas quatre. Offsets
  appliqués au centre `(int[obj+0x264], int[obj+0x268])` avec `f = 2 × DAT_019ac320 ×
  f32[UI+0x11e50]` : `(+f,+f)`, `(-f,-f)`, `(+f,-f)`, `(-f,+f)`, `(-f,0)`, `(+f,0)`,
  `(0,+f)`, `(0,-f)` — donc un sparkle à 8 branches (4 diagonales + 4 cardinales).
- Chaque quad : `FUN_008565dc(x, y, obj)` puis `FUN_00856964(obj)` →
  `FUN_0078bdb4(...)`. La **texture vient d'un global** `*(DAT_019ac2d8 + 0xb60)`
  (écrit une seule fois, ligne 227938 du dump) et non de `obj+0x110` : ce n'est pas
  une fiche `19_011`, c'est un quad texturé générique.
- **Taille du quad = `f`** lui-même : même motif que `FUN_0073de04` chez d'autres
  émetteurs (ligne 276107 : `fVar9 = DAT_019ac320 * f32[UI+0x11e50]` puis
  `FUN_008565e4(fVar9, obj)`, `FUN_008565e4` posant `+0x10` et `+0x14`). Taille et
  rayon sont donc la **même** grandeur.
- **`f32[UI+0x11e50]` = 1,0** : deux seuls écrivains dans tout le dump (lignes
  240570 et 283307), tous deux `= 0x3f800000`. Champ jamais modifié ensuite.
- Trois flottants passés à `FUN_00856608` : `(0,1598 / 0,6781 / 1,0)` si `UI+0x11fe8 ==
  0`, sinon `(0,8159 / 0,8863 / 0,2549)` = teinte (le corps décompilé de
  `FUN_00856608` ne lit que le 4e argument, l'objet).
- `FUN_00721d20` (50 lignes, lue en entier) : appelle `FUN_0073de04` dans **deux** cas
  — (a) `UI+0x2a3 != 0`, `methode_virtuelle(+200) == 2` et les deux écarts de
  positions `0072a95c/0072a9c0` (absolues vs `0072a9c0/0072aa88`) **< 0x23** (35 px),
  ou (b) `obj == *(UI+0x710)` et bit 0 de `FUN_004954a4(UI, 7)` non nul. `0x23` est
  donc un **seuil de distance à l'écran**, pas un index de fiche : il ne désigne ni
  une fiche `19_011` ni une anim `36_004`.

## Ouvert

1. **`DAT_019ac320`** : global d'échelle d'affichage ; 8 écrivains (lignes 231894,
   255259, 283149, 283153, 301527, 301533, 301564, 317018) — sa valeur à l'ouverture
   de `0xb` n'est pas encore tranchée. Avec `UI+0x11e50 = 1,0`, `f = 2 × DAT_019ac320`.
   Les boîtes mesurées (80 × 108 et 58 × 94) donnent un ordre de grandeur `f ≈ 27` et
   `f ≈ 19` px, incompatibles avec un `DAT_019ac320` de l'ordre de 1.
2. **Texture `DAT_019ac2d8+0xb60`** : son fichier source (nom de planche) est à lire à
   la ligne 227938.
3. **Appelant de `FUN_00721d20`** : aucune référence directe dans le dump (méthode
   virtuelle, slot `+200` appelé depuis le rendu).

Adresse suivante à lire : ligne 227938 (`*(UI+0xb60) = param_2`) puis les écrivains de
`DAT_019ac320` (283149 : `(iVar6 / iVar5) * DAT_019ac340`).

## Suite du lot : la cible est un widget, ce n'est pas le fond du panneau

- Le premier argument de `FUN_0073de04` est un **widget** : son constructeur
  (ligne 510990 du dump) écrit `*param_1 = &PTR_FUN_01935ae8`, remplit
  `+0x250/+0x254/+0x258` à `1,0` (teinte RGB par défaut), `+0x264/+0x268` à `0`
  (centre) et crée **deux pavés de quads** : `+0x110` (celui que `FUN_0073de04`
  déplace et trace) et `+0x128` (le corps du widget, `FUN_0073c2bc`, ligne 511611 :
  `FUN_00856608(*(+0x250), *(+0x254), *(+0x258), *(+0x128))`).
- **`FUN_00721d20` est donc le halo d'un widget** : il appelle `FUN_0073de04` soit
  quand deux mesures de position (`0072a95c`/`0072a9c0` vs `0072a9c0`/`0072aa88`)
  diffèrent de moins de `0x23` (35 px) et que la méthode virtuelle `+200` vaut `2`,
  soit quand le widget est exactement `*(UI+0x710)` et que le bit 0 de
  `FUN_004954a4(UI, 7)` est posé.
- **Conséquence négative, donc utile** : le fond bleu du panneau `0xb` n'est **pas**
  émis par `FUN_0073de04`. La teinte `(41,172,255)` du pixel `(272, 455)` est une
  coïncidence : les trois flottants `(0,1598 ; 0,6781 ; 1,0)` sont la teinte du
  halo par défaut du thème (`UI+0x11fe8 == 0`). Le fond bleu et les étoiles bleues
  du panneau restent **sans émetteur identifié**.
- Ne pas confondre avec les écrivains de `+0x248/+0x24c` d'une **étiquette de texte
  riche** (ligne 575435, balise `\1`) ni avec `FUN_0078e550(0x3e24dd2f, 0x3f2d9168,
  0x3f800000, …)` (ligne 292831) : ce sont des couleurs de texte, `+0x248`, pas `+0x250`.

Adresse suivante à lire : le **constructeur du panneau `0xb`** (widget créé avec
`+0x258` bleu et une taille de pavé `+0x128` de `1424 × 605`), pas `FUN_0073de04`.

## Résolution : les étincelles bleues sont la teinte du halo (lot du 30 décembre, 3e passe)

- `research/208` avait déjà sondé le pixel `(272, 455)` — **centre de l'étincelle
  mesurée en haut à gauche du panneau** — et trouvé **`(41, 172, 254)`**. Les deux
  boîtes mesurées (`80 × 108`, `58 × 94`) sont donc **bleues**, pas blanches : la
  table de `208` les disait « blanches » puis se corrigeait elle-même.
- La teinte du halo (`0x3e23d70a`, `0x3f2d9168`, `0x3f800000`) est **la même
  valeur** : `(41, 172, 255)`. L'émetteur `FUN_0073de04` et les étincelles visibles
  ne font qu'un.
- **Appliqué** : `crates/reborn-app/src/loading/level_up.rs` peint les fiches 62 à
  72 de `19_011` (les onze étincelles) avec `SPARKLE_TINT`, la teinte exacte des
  trois flottants du dump, au lieu du blanc. Test déterministe
  `level_up_sparkles_are_painted_blue` (11 fiches + quantification `(41, 172, 254)`).
- **Reste ouvert** (inchangé) : la taille `f` (`DAT_019ac320`), la forme exacte des
  huit quads, le fichier de la texture `UI+0xb60`, et l'émetteur du **fond** bleu.

## Les étoiles bleues, c'est le fond de l'écran (capture du propriétaire, 30 décembre)

**Source** : `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-47-44-waydroid.png`
(1914 × 1048, zone utile `x 25..1888` = 1863 × 1048). Lecture directe de l'image :
l'écran de montée de niveau est **couvert d'étoiles bleues à cinq branches** de
tailles variées, **autour** du panneau (bords gauche, droit, haut, bas) — le fond
n'est pas uni.

- Sprite des étoiles : **`36_004`** (atlas 1024 × 1024, 169 frames, 140 aframes,
  21 anims, `index.json` du cache). Anims **9, 10, 11** : `83 × 77`, `65 × 66`,
  `47 × 46`, **19 frames chacune** (`research/167` §2.6) — trois tailles d'étoile
  qui rétrécissent.
- Mesure sur la capture (masque bleu `b > 150`, `b − r > 50`, panneau et titre
  exclus, composantes connexes 4-connexes, aire ≥ 250 px) : **14 étoiles isolées**
  relevées, boîtes `[x, y, w, h]` en fractions de la zone utile → constante
  `MEASURED_RISING` de `level_up.rs`. Les amas des coins (étoiles qui se touchent)
  ne se séparent pas : d'où 14 et non la totalité.
- **Implémenté** : le fond de l'écran dessine ces 14 étoiles **avant** le panneau,
  avec `36_004` (même planche que les chiffres, chargée avec les frames des anims
  9/10/11), la frame suivant le temps (`anim_frame`), l'échelle fixée par la boîte
  mesurée et la première frame de l'animation, le centre fixe. La teinte bleue des
  étincelles (lot précédent) est **annulée** : le propriétaire a dit non.
- **Ouvert** : l'émetteur de l'original (nombre total, répartition, **vitesse de
  montée**) n'est toujours pas identifié dans le dump ; les positions du client
  viennent de la capture, pas d'un modèle. `research/167` §3 : piste non instruite
  `+0x118` (`46_000`).
