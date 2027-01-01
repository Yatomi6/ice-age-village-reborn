# Relais — point C : amas de neige interactifs (lot `monticules-neige`)

Système « clutter » des amas de neige du village, d'après le dump et les
tables du cache. Worktree : `.worktrees/monticules-neige` (branche
`agent/monticules-neige`, base `e075a53`).

## Établi (sources)

- **Entité** (`FUN_00711c50`, `FUN_00712080`, `FUN_00712240`) : type `3`
  (`+0x2b0`), vtable `01933e10`, priorité de tri `+0x284 = 3`, empreinte 1×1
  (masque `0x46`). Constructeur : planche `/46` entrée 1 (`46_001`), tailles
  1..3 = animations 0/1/2, nettoyage partiel = 4 (`FUN_00712240`), nettoyage
  final = 3. Dessin `FUN_00712240`/`0x712cec` : échelle `zoom × UI+0x11e50`
  (= zoom, `UI+0x11e50 = 1,0`), position = `project(cell)`.
- **Gestionnaire** (`FUN_00643d2c`, `FUN_006756c0`, `FUN_006757b0`,
  `FUN_006759f0`, `FUN_00675c14`) : spawn aléatoire sur une parcelle ouverte
  (7 × 14), cellule libre 1×1 (`FUN_0065d4f0`, masque `0x6f4`, limite 100),
  plafond/intervalles/croissance lus dans `21_000` : `0x5f = 30 000 ms`,
  `0x60 = 10`, `0x61 = 60 000`, `0x62 = 180 000`. Gate : niveau joueur
  `+0x280 ≥ 3`, hors pause/panneau/tutoriel (`+0xf56`). Croissance : +dt,
  au seuil `0x5f` si (x−1,y−1,3×1) ou (x−1,y,1×2) libres, jusqu'à 3.
- **Tap** (`FUN_00712240`) : size−1 ; chaque tap incrémente la tâche de quête
  `20` (`FUN_006c6428(...,0x14,1,...)`) ; tape partielle = 1 pièce
  (`FUN_004e15ac(type 0, 1, 1)`) ; tape finale : 5 % 1 gland (`0x5d`/`0x5e`),
  sinon pièces `FUN_006ed1a8(joueur, niveau × 0x126, 0)` = `niveau × 4 ×
  facteur` (0,9 / 1,3 / 1,5 selon `0x124 = 11`, `0x125 = 35`).
- **Textes** : `MainHelp_Gameplay_SnowPiles_*`, `MessageLoadingScreenHint4`
  (« Snow Piles only appear while you are playing… »).
- **Quêtes** : 55 tâches kind 20 (`ClearSnowPiles`) dans `21_004` ; la première
  `Snow1` demande le niveau 13 et `UP2Stag1` (cible 15).

## Implémenté

- `crates/reborn-app/src/loading/clutter.rs` (nouveau) : `Config`/`Reward` lus
  dans `21_000` (aucune valeur de repli), `Clutter` (amas, croissance, spawn,
  QA, tap, prune), `Tap`, `impl Projection` (`tick_clutter`, `qa_snow_piles`,
  `tap_clutter`, `snow_pile_count`).
- `loading/village.rs` : module `clutter`, planche `46_001` dans `sheets`
  (clé `46_001`), amas insérés dans la **même liste triée** que les objets
  (`building_key(3, cell, (0.5, 0.5), GRID.half)`), échelle `zoom`.
- `loading/hud.rs` : `take_snow_pile` (hit-test + tap + crédit), `clutter_gains`
  (pièces/glands, ajoutés au portefeuille), incrément quête 20, branche
  `Command::SnowPiles`.
- `loading.rs` : `scene.tick_clutter(p6_clock::now_ms(), hud.level(),
  hud.can_edit())` avant le dessin ; tap prioritaire sur le sol dans
  `release_at` (avant œuf/objet).
- `debug_menu.rs` : `Command::SnowPiles(u32)` et ligne **Progression → Amas de
  neige** (boutons `x1`/`x5`, Entrée/Droite = 1 amas), d'après l'entrée QA 50
  « Snow Pile x%d » du menu de debug original. Le gate niveau ≥ 3 reste le
  comportement normal ; le menu debug ne contourne que le spawn.

## Tests

- 8 tests unitaires `clutter::tests` : gate niveau/pause, intervalles et
  plafond, croissance (place libre/occupée, tailles 1→3), formules de pièces
  et tirage gland, tap/taille/quête kind 20 (progression et fin), retrait des
  amas nettoyés, hit-test sur `bounds` (et piles vidées ignorées), QA/plafond.
- 1 test `debug_menu` : ligne QA, boutons x1/x5, Entrée/Droite.
- 1 test ignoré `snow_piles_capture` (capture). `cargo test -p reborn-app` :
  319 passés, 32 ignorés.
- Essai réel sous Xvnc + `import` : menu debug `Progression` affiche la ligne
  QA ; `Sauter le tuto` puis 1 + 5 amas : les 6 amas sont visibles (captures
  privées `.freepi/screenshots/snow-qa.png`, `snow-grown.png`).
- **Tap vérifié à l'écran** (captures privées `v-grown.png` → `v-tap1.png`) :
  un amas posé au niveau 2, cliqué en son centre, disparaît après son
  nettoyage ; le compteur de pièces passe de **3 255 à 3 262** (+7 =
  `floor(2 × 4 × 0,9)` pour le niveau 2, `FUN_006ed1a8`), glands inchangés.
  Sur la carte de départ très dense, la croissance 1→2 n'a pas été observée
  en jeu : les deux rectangles libres exigés par `00712080` (3×1 au-dessus ou
  1×2 à gauche) sont presque toujours occupés ou hors grille ; le test
  unitaire couvre la croissance quand la place existe.

## Limites / UNKNOWNS à ajouter

1. **Minuteurs sauvegardés** : `player+0x48/+0x50` (`FUN_006756c0`) non
   mappés vers `IceAgePlayerVO` ; le client démarre avec une première échéance
   immédiate, puis les intervalles `0x61..0x62`. Pas de persistance des amas
   (l'original ne les sauvegarde pas ; seul le minuteur l'est).
2. **Diviseur `village+0x924`** (intervalle / facteur de temps) non décodé :
   pris égal à 1.
3. **Récompense rare `type 4`** (`FUN_00675f74` : ~3,3 / 5 / 6,7 % selon
   `0x12b = 12`, `0x12c = 37`, `0x12d..0x12f`, montant `0x130 = 1`) : type 4
   non identifié → la branche est omise ; le tap final suit toujours
   pièces/gland.
4. **Événements LiveOps** : bonus `HEART`/`ACORN`/`HOLIDAY`/`LOTTERY` et
   `FUN_007d5720(..., 4, 1, ...)` (config serveur `IncludeClutters`) non
   modélisés.
5. **FX de récompense `46_000`** (`+0x118/+0x120`) non dessinés ; la pile
   réduite + l'effet superposé `+0x2b8` de l'original sont simplifiés en une
   seule animation (burst puis taille réduite).
6. **Sons** `sfx_ui_snow_clear_01..03` (`FUN_00675d8c`) non joués : le cache
   p55 n'a pas `audio/` (fichiers présents dans `~/iav-cache/audio`).
7. **Monde Dino** : tas de feuilles (mêmes entités, anims 5..9, plafond
   `0x2e0 = 5`, intervalle `0x2de..0x2df`, 1–5 posés au retour via `+0x11fe9`)
   non implémentés.
8. **Validation visuelle 1:1** : aucune capture originale disponible montrant
   les amas ; l'échelle `zoom × 1,0` et le cadre 232×140 de l'animation 0 sont
   issus du code. `get_screen_data()` renvoie une image blanche sous Xvnc
   (même pour les captures existantes) : capture par `import -window root`.
9. **Boîte de clic** : `bounds` de l'image courante (`0078b9fc`/`006e6fb4` non
   dépouillés en détail).
10. **QA** : le handler de l'entrée 50 originale est hors dump (plage
     `0x56..0x5c` absente) ; le libellé/`%d` exact est donc une adaptation
    (« x1 »/« x5 »).

## Essai propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=0 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

1. `F1` ouvre le menu debug ; touche `4` (onglet **Progression**).
2. `Bas` jusqu'à **Tutoriel**, `Entrée` (« Sauter le tuto ») pour entrer dans
   le village libre.
3. `Bas` jusqu'à **Amas de neige**, `Entrée` (1 amas) ou clic sur `x5`
   (5 amas ; maximum 10). `F1` referme le menu.
4. Les amas apparaissent sur les parcelles ouvertes, avec pièce enfouie ;
   à partir du niveau 3, ils poussent seuls (1 amas immédiatement puis toutes
   les 60–180 s), grossissent toutes les 30 s (1→2→3) et se tapent pour des
   pièces/glands + la tâche « Clear snow piles » (kind 20).
