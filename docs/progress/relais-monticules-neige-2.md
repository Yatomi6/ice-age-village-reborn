# Relais — point U : amas de neige trop gros et sans ressource (lot `monticules-neige-2`)

Reprise du MVP `monticules-neige` (déjà dans `main`) pour les deux symptômes
du problème U : **échelle de rendu** et **ressources**. Worktree
`.worktrees/monticules-neige-2` (branche `agent/monticules-neige-2`, base
`7d6be26`). Complète et corrige
[`relais-monticules-neige.md`](relais-monticules-neige.md) (qui indiquait à tort
`zoom × 1,0`).

## 1. Échelle : `zoom × UI+0x11e50`, avec `UI+0x11e50 = 0,5` au village

### Sources (dump `~/tmp/reborn-exports/all.txt`, binaire `libiceage.so`)

- **`UI+0x11e50` vaut 0,5 pendant la scène du village.** `004c78b8` et
  `004c7aa8` l'écrivent explicitement : dans le binaire (adresses ELF =
  Ghidra − `0x100000`), `0x3c78a4 : orr w13, wzr, #0x3f000000` (0,5),
  `0x3c78a0 : movk w12, #0x1e50` (w12 = 0x11e50), `0x3c78b8 : str w13,
  [x19, x12]` ; même séquence à `0x3c7aa4–0x3c7aa8` dans `004c7aa8`. C'est le
  même facteur que les objets du village : `village.rs` porte déjà
  `Placement { scale: 0.5, // 004c78b8 }` pour leur rendu et leur hit-test
  (`zoom × scale × sheet.factor`). L'initialisation `004a5bb0` et une autre
  scène (`0052f40c`) écrivent 1,0 ; `004c78b8`/`004c7aa8` imposent 0,5 pour le
  village.
- **Dessin du corps de l'amas (`00712cec`, slot +0x60 de la vtable
  `01933e10`)** : `0x612d4c : ldr s8, [x8, #0x38]` = `DAT_019ac320` (zoom),
  `0x612d54–0x612d5c : mov w8, #0x10000 ; movk w8, #0x1e50 ; ldr s0, [x0, x8]`
  = `UI+0x11e50`, puis `0x612d64 : fmul s0, s8, s0` et `0x612d68 :
  bl 0x7565e4` (échelle du sprite). Aucun autre facteur dans `00712cec`.
- **Facteur de feuille `+0x254` de `46_001` = 1,0.** `00856964` →
  `0078bdb4` → `0078bf88` (qui multiplie par `+0x254`, `ldr s2, [sheet,
  #0x254]` à `0x68c248`) → `0078c64c` → `0078c814`. `004bfba0` part de 1,0 :
  l'en-tête `46_001` a `flags = 0x284d8d31` → `+0x2c3 = 0x28` (bit 2 nul) ;
  `+0x2c5` ne s'applique qu'avec `DAT_019ac290 ≠ 0` (profil « petit écran »,
  `min(logique) < 0x141`, cf. `004a5bb0`), faux en 1280×720. `006e21f8` ne
  pose 2,0 que pour les indices 3..7 de `/46` (research/107 §2) ; l'entrée 1
  (`46_001`) garde 1,0.
- **Boîte de clic (`006e44b8`)** : pour chaque amas, `fVar13 = DAT_019ac320 ×
  UI+0x11e50` puis `local_120 = sprite_x + fVar13 × frame_x`, largeur
  `fVar13 × w`, etc. Le rectangle de frame vient de `0078b9fc` (rect de
  l'en-tête + offset d'aframe) ; le test est `006e6fb4`. Pour `46_001`,
  `+0x254 = 1,0`, donc la boîte de clic a exactement l'échelle du dessin.
- **Contenu de `46_001`** (parseur, 34 frames, 10 anims, 13 modules) :
  animations 0/1/2 = tailles 1/2/3 → frames 2/1/0, modules uniques de
  196×123, 203×124, 232×140 (les `bounds` égalent le module) ; anim 3 =
  nettoyage final (9 frames 102×102) ; anim 4 = nettoyage partiel (7 frames à
  8 fmodules, `bounds` = union). `00712240` joue l'effet sur `+0x2b8` et
  rétrograde l'animation du corps ; le client simplifie en jouant l'effet sur
  l'amas (cf. limites).

### Correctif

- `clutter.rs` : `SCALE = 0.5` (sourcé `004c78b8`/`004c7aa8`/`00712cec`) et
  `SHEET_FACTOR = 1.0` (sourcé `004bfba0`), utilisés par le chargement de la
  planche. `hit()` reçoit l'échelle de dessin complète
  (`zoom × SCALE × sheet.factor`) pour appliquer `bounds × scale`, tandis que
  le pivot reste projeté par `zoom` (`00869bcc`).
- `village.rs` : la branche amas de la liste triée passe
  `clutter::SCALE` au lieu de `1.0`, donc
  `item.scale = zoom × 0,5 × 1,0` comme les objets. Aucun autre chemin
  (bâtiments, objets, marcheurs) n'est modifié.
- Effet : à zoom 2,2, la frame de taille 1 (196×123) est peinte sur
  ~216×135 px au lieu de ~431×271 px ; la pièce passe d'environ 150 px à
  ~75 px. Voir captures ci-dessous.

### Tests

- `clutter::tests::drawn_scale_is_zoom_times_the_village_factor` : `SCALE =
  0,5`, `SHEET_FACTOR = 1,0`, boîte de clic = frame 232×140 × zoom × 0,5.
- `clutter::tests::hit_test_uses_the_frame_bounds_and_skips_cleared_piles`
  réécrit à zoom 2 : la borne 40×40 ne couvre que `[-20 ; 20)` ; un clic à
  21 px (qui touchait avec l'ancien `zoom × 1,0`) manque désormais.

## 2. Ressources : vérifié de bout en bout, non reproduit comme défaut de crédit

### Ce que dit la source

`006e44b8` (gestionnaire de clics du monde) appelle `00712240` pour un amas
touché. `00712240` :

1. retourne si `+0x2a0` (amas vidé) ou si la pause `FUN_00642ca4()` est
   active ;
2. `+0x2c8 -= 1` (taille), incrémente la tâche de quête 20
   (`FUN_006c6428(..., 0x14, 1, ...)`) ;
3. si la taille restante ≠ 0 : joue l'effet 4 et crédite
   `FUN_004e15ac(amas, 0, 1, 1, …)` → **1 pièce** (type 0 = pièces) ;
4. si la taille tombe à 0 : `+0x2a0 = 1`, `+0x2cc = 1`, effet 3, puis
   `FUN_006ed1a8(joueur, (int)(niveau × 0x126), 0)` = `floor(niveau × 4 ×
   facteur 0,9/1,3/1,5)` pièces, ou 5 % (`0x5d`) 1 gland (`0x5e`).

Le client suit exactement cette logique (`clutter::Reward`, `apply_tap`,
`hud::take_snow_pile` → `clutter_gains` → `wallet`), déjà couverte par les
tests unitaires.

### Vérifications faites sur la base `7d6be26`

| Scénario | Résultat |
| --- | --- |
| QA niveau 2 (5 ou 10 amas), clic sur une pièce | **3 255 → 3 262** (+7 = `floor(2×4×0,9)`), amas retiré |
| QA niveau 3 (après `+1` + Continuer), clic, binaire corrigé | **3 455 → 3 465** (+10 = `floor(3×4×0,9)`), amas retiré |
| Amas **naturel** niveau 3 (spawn gate), clic | **3 455 → 3 465** (+10), amas retiré (capture prise avant le correctif d'échelle ; code de récompense inchangé) |
| Test d'intégration `tap_pays_partial_then_final_and_credits_the_wallet` | taille 2 → 1 : **+1 pièce**, amas conservé ; dernière tape : **+10 pièces**, amas retiré ; `wallet` crédité |
| Barre HUD | le compteur de pièces change immédiatement (captures) |
| Dépensable | `wallet()` est l'unique source des soldes de la barre et des achats (`check_market_balance`, market, nurserie) ; le test d'intégration vérifie l'ajout dans `wallet`, et les tests d'achat existants portent sur le même `wallet()` |

Le test d'intégration est ignoré (cache privé + fenêtre graphique) et se lance
sous Xvnc :

```bash
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  cargo test --locked -p reborn-app tap_pays_partial_then_final \
  -- --ignored --nocapture
```

Il passe (`1 passed`, 5,2 s) ; la suite unitaire donne **343 passés, 0 échec,
37 ignorés**, dont 11 tests `clutter` : 9 actifs + 2 ignorés (capture et
intégration).

### Pourquoi le propriétaire a pu ne « rien recevoir »

Le crédit n'a pas été pris en défaut sur cette base. En revanche, les amas
dessinés à `zoom × 1,0` faisaient ~2× la taille de la scène et recouvraient
les bulles de quête et le HUD ; or le clic sur le HUD/les bulles est traité
**avant** le tap des amas (`hud.release_at_with_scene` puis
`take_snow_pile`, ordre de l'original : `005e0850` avant `006e44b8`).
Reproduit : un clic sur la pièce d'un amas situé sous une bulle de quête ouvre
la quête (`MAKE WAY!`, capture `bulle-quete-prioritaire.png`) et ne crédite
rien. Avec l'échelle 0,5, l'amas ne recouvre plus la bulle et la zone
cliquable correspond désormais à l'image visible. Autres cas où un clic sur un
amas est légitimement consommé avant lui : fiche d'objet sélectionnée
(`scene.selected_habitat()`), menu debug ouvert, modale de niveau/quête,
tutoriel ou arrivée en cours (`hud.can_edit()` faux).

## Tests et vérifications

- `cargo test --locked -p reborn-app` (binaire isolé car le target partagé est
  réécrit par les autres worktrees) : **343 passés, 0 échec, 37 ignorés**.
- Test d'intégration ignoré sous Xvnc :
  `tap_pays_partial_then_final_and_credits_the_wallet` → **ok**.
- Essais réels sous Xvnc (`import -window root`, le `get_screen_data()` du
  client renvoie du blanc sous Xvnc) :
  - `u2-s1.png` (avant, 10 amas, échelle ×1) vs `fix2-grow.png` /
    `fix3-grow.png` / `fix5-qa.png` (après, échelle ×0,5) : amas et pièces à
    la bonne taille.
  - `spd-after1.png` : tap niveau 2, 3 255 → 3 262 (+7), amas retiré.
  - `fix5-after.png` : tap niveau 3 avec le binaire corrigé, 3 455 → 3 465
    (+10), amas retiré.
  - `nat2-after.png` : amas naturel niveau 3 (avant correctif d'échelle),
    3 455 → 3 465 (+10), amas retiré.
  - `fix2-after1.png` : clic sur une pièce recouverte par une bulle → modale
    de quête (priorité HUD), aucun crédit.
- Captures hors dépôt : `.freepi/screenshots/monticules-neige-2/`.

## Limites / UNKNOWNS restants

1. **Échelle sur « petit écran »** : si le client tournait avec un écran
   logique minimal < `0x141`, `DAT_019ac290` passerait à 1 et `004bfba0`
   pourrait appliquer 0,5 à la feuille `46_001` (selon `+0x2c5`), doublant
   encore la réduction. Non concerné en 1280×720 ; non vérifié.
2. **Hit-test et facteur de feuille** : `006e44b8` applique le rect brut de
   `0078b9fc` (sans `+0x254`) ; sans effet pour `46_001` (facteur 1,0), mais
   diffère de la convention des objets du client si une feuille à facteur ≠ 1
   était un jour utilisée pour un amas.
3. **Tap partiel en jeu** : la croissance 30 s exige les rectangles libres
   3×1/1×2 de `00712080` ; sur la carte de départ très dense, elle reste rare
   (observée sur certaines captures, pas assez fiable pour un scénario
   clavier). Le partiel (+1) puis le final (+10) sont donc vérifiés par le
   test d'intégration et les tests unitaires ; le final seul est vérifié à
   l'écran.
4. **Minuteurs sauvegardés** `player+0x48/+0x50` non mappés (première échéance
   immédiate, pas de persistance des amas) ; **diviseur `village+0x924`** non
   décodé (= 1).
5. **Récompense rare `type 4`** (`FUN_00675f74`) et bonus LiveOps
   HEART/ACORN/HOLIDAY/LOTTERY non modélisés ; **FX `46_000`** non dessinés ;
   **sons** `sfx_ui_snow_clear_*` non joués (cache p55 sans `audio/`) ; **monde
   Dino** non fait.
6. **QA** : handler de l'entrée 50 hors dump, libellé adapté.

## Commande de lancement et ce que le propriétaire doit voir

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=0 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

1. `F1` ouvre le menu debug ; touche `4` (onglet **Progression**).
2. `Bas` jusqu'à **Tutoriel**, `Entrée` (« Sauter le tuto ») pour entrer dans
   le village libre.
3. `Bas` jusqu'à **Amas de neige**, `Entrée` (1 amas) ou clic sur `x5`
   (5 amas ; maximum 10). `F1` referme le menu.
4. Les amas sont maintenant **à l'échelle de la scène** (pièce et monticule
   ~deux fois plus petits qu'avant, comme les autres objets du village) ; la
   zone cliquable suit exactement l'image.
5. Un clic sur une pièce d'un amas le nettoie et crédite le compteur de
   pièces : **+7 au niveau 2** (3 255 → 3 262) ou **+10 au niveau 3**
   (3 455 → 3 465) ; un amas de taille 2/3 demande plusieurs clics (+1 par
   tape partielle, puis le montant complet à la dernière) ; l'amas disparaît.
   Éviter de cliquer sur une bulle de quête qui recouvrirait la pièce : elle
   ouvre la quête, comme dans l'original.
6. En jeu normal (niveau ≥ 3), les amas poussent seuls (première échéance
   immédiate puis 60–180 s) et grossissent toutes les 30 s quand la place le
   permet.
