# Relais · lot `b4-eau-animee` (écart B4, quatrième tour)

Branche `agent/b4-eau-animee`. Un seul écart : **B4** — le fond de la boutique
P19. Périmètre écrit : `crates/reborn-app/src/loading/village.rs`,
`research/164-b4-eau-animee.md`, ce fichier. Aucune capture ; tout vient de
`libiceage.so` (désassemblé ARM64), du dump `~/tmp/reborn-exports/all.txt` et de
la planche du cache local `58.pak_006.bin`.

## Réponse aux questions du relais

| Question | Réponse sourcée |
|---|---|
| 1. La planche `/58` porte-t-elle une animation ? | **Oui, huit.** En-tête de `58.pak_006.bin` (sprite 606) : 37 modules, 3 222 fmodules, 68 frames, 68 aframes, **8 anims** (16, 16, 16, 16, 1, 1, 1, 1 aframes). L'animation **2** = aframes 32 → 47, `frame` 32 → 47, `time` 3 partout, offsets nuls, deux fmodules `(0, 0)` et `(0, 42)` de modules 168 × 42. |
| 2. Par quel champ `0052b70c` choisit la frame 32 ? | **Par aucun** : `0x20` n'y est que la **taille** (`0078b830/0078b868(feuille, 0x20)` = 168 × 42, le pas). L'image de dessin vient du lecteur `UI+0x1d80` : `004c8b64` fait `00856494(lecteur, /58 entrée 6, 0, 0)` puis **`0085664c(lecteur, 2, 0xffffffff, 0)`** (asm `0x3c8cd8`, `w1 = 2`) → `+0x1c = 2` (anim), `+0x20 = 0` (aframe), `+0x24 = 0` (écoulé), `+0x2c` négatif (boucle). L'image peinte est `aframes[first_aframe(2) + (+0x20)].frame` = `32 + k`. |
| 3. Le rythme | **33 ms par unité**, pas 40. `00856494` charge en `+0x24..+0x30` le quadword constant de `0x157d230` : `{0, 0xff, 1, 0x21}` → `+0x30 = 0x21 = 33`. Durée d'une aframe = `33 × time` (`008568e8`) = **99 ms**, tour = `16 × 99 = 1 584 ms`. `00553e64` et son `0x28 = 40` sont le multiplicateur des **fiches de panneau** (`UI+0x1190/0x11b0`), pas celui du lecteur du fond. |
| 4. L'image du ciel | **Le `glClear` seul**, aucun sprite. Le bras boutique de `0052adb0` ne peint que `0052b70c` après le `glScissor` et deux remplissages conditionnels inactifs en boutique (`UI+0x1202e` = 0 ; `DAT_019ac29a` = 0 quand les assets sont dans l'APK). Aucun nom « sky / ciel / gradient » dans les tables `21_0xx` ni les panneaux du cache. Couleur `0073f208` : RVB (41, 173, 255). |

## Correctif livré

`crates/reborn-app/src/loading/village.rs` :

- `SHOP_BACKDROP_ANIM = 2`, `SHOP_BACKDROP_UNIT_MS = 0x21` (33) ;
- `shop_backdrop_frame(header, ms)` : reproduit `008569e8` — tour de 1 584 ms,
  aframe `first_aframe + k`, image `aframe_index(aframes[..])`, boucle ;
- `shop_opened` (horloge de l'ouverture de P19, vidée hors `Stage::Market`) :
  `004c8b64` remet l'horloge du lecteur à zéro à l'ouverture ;
- les tuiles peignent l'image courante au lieu de l'image fixe 32 ; pas
  (235,2 × 58,8), échelle (1,4) et cadrage (`SHOP_CENTER`) du lot 152 inchangés ;
- `clear_background(SKY)` inchangé.

Test ajouté (les trois tests `the_shop*` passent) :

- `the_shop_water_animation_runs_sixteen_frames_at_99_ms` : planche reconstruite
  (8 animations, `time` 3), première image 32, 99 ms par image, tour 1 584 ms
  donnant 32 → 47 dans l'ordre puis retour à 32, aucune image hors planche,
  offsets d'aframe nuls.

## Contrôles

```bash
cargo test --locked -p reborn-app the_shop    # 4 tests, ok
cargo test --locked -p reborn-app             # 116 tests, ok
./dev check
```

Vérifié : la planche réelle a bien anim 2 = aframes 32 → 47 (`frame` 32 → 47,
`time` 3), les seize images ont la même géométrie, le helper rend la suite
attendue, la suite `reborn-app` passe. Non vérifié : le rendu à l'écran — le
propriétaire juge l'écran.

## Ce que le propriétaire doit voir

Boutique ouverte, canevas 960 × 640 (fenêtre 955 × 522 → 1170 × 640) :

- **haut, `y` 0 → 327** : **bleu ciel** uni RVB (41, 173, 255) — le fond
  d'effacement, aucun sprite au-dessus ;
- **bas, `y` 327 → 640** : **eau qui bouge** — l'image de l'eau change toutes
  les **99 ms** (16 images, boucle de **1 584 ms**, ≈ 0,63 tour par seconde) ;
  le pavage ne se déplace pas, seule l'image change ;
- **par-dessus** : panneau **P19** (`36_002` frame 0, 924 × 555 à `(14, 57)`) ;
  l'eau animée se voit dans les **14 px de marge** gauche/droite (de `y` 327 à
  612) et dans la bande du bas (`y` 612 → 640) ;
- **aucun villageois** visible (le cadrage pousse les acteurs sous l'écran).

## Commande de lancement et ce que le propriétaire doit voir

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Boutique ouverte : bande de **bleu ciel** (41, 173, 255) en haut jusqu'à
`y = 327`, **eau animée** en dessous (image 32 → 47 de `/58` entrée 6 toutes les
99 ms, boucle de 1 584 ms), **P19 par-dessus**, aucun villageois visible.
