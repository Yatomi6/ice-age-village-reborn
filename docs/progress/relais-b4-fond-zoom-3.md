# Relais · lot `b4-fond-zoom-3` (écart B4, troisième tour)

Branche `agent/b4-fond-zoom-3`. Un seul écart : **B4** — le fond de la boutique
P19. Périmètre écrit : `crates/reborn-app/src/loading/village.rs`,
`research/152-b4-fond-zoom-3.md`, ce fichier. Aucune capture ; tout vient de
`libiceage.so` (désassemblé ARM64) et du cache local.

## Réponse aux trois questions du relais

| Question | Réponse sourcée |
|---|---|
| 1. Le cadrage est-il appliqué à l'ouverture de P19 ? | **Oui.** Le cas `0x13` de `005e0850` tombe sur `00552ddc(UI, 1)` (l. 311814), qui copie `DAT_019860d0 × (−159, −370)` = `(−159, −370)` dans l'ancre `008699d4` ; `DAT_019860d0` vaut 1,0 (fenêtre ≤ 2047 px). Aucun autre écrivain ne la remet à `CENTER` avant la fermeture (`00552ddc(UI, 0)`). Le cadrage est réactivé : `SHOP_CENTER = [-159., -370.]` au tirage de l'étape `Market`. |
| 2. La boucle `0052b70c` part-elle du coin projeté ou du haut de l'écran ? | **Du coin projeté.** Le désassemblé (0x42b810–0x42b85c) projette **les deux** coins A et B par `00869bcc` (qui écrit `s0` **et** `s1`, x et y) ; la boucle part de `A.y` et n'ajoute que `+58,8`. Avec le cadrage, `A = (−1584, −360)` tombe à `(−517,5 ; 327)` : rien n'est peint avant `y = 327`, le haut reste le bleu ciel de `0073f208`. Le coin de fin `00663794` reçoit en plus `3 × DAT_01986848` / `3 × DAT_0198684c` = `(+144, +72)` → `(2232, 1548)` (ajouté au client). |
| 3. P19 ne couvre pas tout : quelle composition ? | Voir § « Ce que le propriétaire doit voir » : ciel en haut, eau en bas, P19 par-dessus. |

## La correction du lot 147 qui explique le « toujours pas bon »

Le lot 147 avait retiré le facteur `+0x254` (2,0) de l'**échelle de dessin**
de l'eau, en concluant que `0078bf88` ne le lisait pas. Le désassemblé montre
le contraire : `0078bf88` lit `[feuille + 0x254]` (0x68c248) et multiplie
l'échelle reçue avant de la passer à `0078c64c` → `0078c814`. La bande peinte
fait donc `168 × 0,7 × 2,0 = 235,2` sur `42 × 0,7 × 2,0 = 58,8` — **la taille
du pas**. Le client, lui, peignait des bandes de 117,6 au pas de 235,2 : la
moitié de chaque pas restait au bleu ciel (rayures verticales sur toute la
hauteur). L'échelle de dessin redevient `zoom × sheet.factor` = 1,4 ; le pas
reste 235,2 × 58,8 ; le fond d'eau est continu.

## Correctif livré

`crates/reborn-app/src/loading/village.rs` :

- `SHOP_CENTER = [-159., -370.]` (`00552ddc`, `DAT_019acfa4/fb0`) ;
- `Stage::Market` projette avec `SHOP_CENTER` (les autres étapes gardent
  `CENTER`, l'habitat son panoramique) ;
- `shop_backdrop_corners` : coins `00662980`/`00663794` + `3 × (48, 24)` pour
  le coin de fin, projetés par l'ancre ;
- échelle de dessin `zoom × sheet.factor` = 1,4 (`008565e4` 0,7 puis
  `0078bf88` × 2,0), pas `168 × 42 × 0,7 × 2,0` = 235,2 × 58,8 ;
- `clear_background(SKY)` inchangé : bleu ciel (41, 173, 255).

Tests déterministes :

- `the_shop_backdrop_tiles_the_water_sprite_over_the_screen` : cadrage
  (`(−517,5 ; 327)` et `(2153,7 ; 1662,6)`), bande = pas, aucune tuile avant
  `y = 327`, eau continue sous 327 en 960 × 640 et 1170 × 640 ;
- `the_shop_cadrage_pushes_the_actors_below_the_screen` : les origines des
  acteurs `(10, 7)` et `(4, 13)` tombent à `y = 721,8` (hors écran), toute
  case de somme ≥ 8 aussi, les cases de somme ≤ 3 restent dans la bande de
  P19 (57..612).

## Ce que le propriétaire doit voir (sans capture)

Canevas de référence 960 × 640 (fenêtre 955 × 522 → 1170 × 640) :

- **Haut (y 0 → 327)** : **bleu ciel** uni RVB (41, 173, 255) — c'est le ciel
  du décor, le fond d'effacement du binaire. Au-dessus de P19 : bande de 57 px
  de ciel sur toute la largeur.
- **Bas (y 327 → 640)** : **eau pavée** continue — `58_006` frame 32 (deux
  bandes de 168 × 42), modules peints 235,2 × 58,8 au pas de 235,2 × 58,8,
  sans trou ni bande de ciel entre les colonnes. Première rangée à `y = 327`.
- **P19 par-dessus** : `36_002` frame 0 (fiche 83), 924 × 555 à `(14, 57)` —
  il couvre `x` 14..938 et `y` 57..612. Marges visibles : haut 0..57 (ciel),
  gauche/droite 14 px (ciel jusqu'à 327 puis eau), bas 612..640 (eau).
- **Aucun acteur visible** : le cadrage pousse les marcheurs de +361,9 px
  (`(10, 7)` et `(4, 13)` à `y = 721,8`, sous l'écran). Seuls cinq décors fixes
  dépassent sous P19 dans les 28 px du bas (`env_road` (0,6)/(1,6),
  `fun_stonedrawingwall` (4,3), `env_tree_snow_m` (9,−2),
  `ld_water_tr_corner` (−13,18)).
- Village hors boutique : inchangé, `CENTER` (−56, 147) et échelle rendue à la
  fermeture.

## Contrôles

```bash
cargo test --locked -p reborn-app the_shop      # 3 tests, ok
cargo test --locked -p reborn-app               # 104 tests, ok
./dev check
```

Vérifié : la donnée se charge, les coins, l'échelle, le pas et la couverture
sont testés, le cadrage est testé, les acteurs sont sous l'écran.
Non vérifié : le rendu à l'écran — le propriétaire juge l'écran.

## Commits

- `327ae03b4535d9527f1fd2848d2287b622f7c054` — Reactiver le cadrage de P19 et
  rendre a la bande d'eau la taille du pas
- `d69d26261ab15b07b47cbc35cc5bc055792bddcf` — Documenter le cadrage de P19 et
  le facteur +0x254 du dessin de l'eau (152)

## Commande de lancement et ce que le propriétaire doit voir

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Boutique ouverte : bande **bleu ciel** (41, 173, 255) sur tout le haut de
l'écran jusqu'à `y = 327` (visible au-dessus de P19 et dans les marges), **eau
pavée continue** du bas de l'écran depuis `y = 327` (pas 235,2 × 58,8, bandes
de 235,2 sans rayures de ciel), **panneau P19** (924 × 555) par-dessus, et
**plus aucun villageois visible** (les acteurs sont passés sous l'écran).
