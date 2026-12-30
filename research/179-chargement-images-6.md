# 179 — Écran studios : image depuis la capture du propriétaire

## Provenance (à retenir)

L'image de l'écran studios **n'est pas un asset de l'APK** (voir recherche 173 :
aucun drawable Fox / Blue Sky / studios dans l'APK, les 8 DEX, le dump natif ni
les 275 textures extraites). La **seule source** est une **capture propriétaire
hors dépôt** de l'original sous Waydroid :
`~/Pictures/Screenshots/screenshot-2026-12-30_18-04-54-waydroid.png`
(1914 × 1048). Aucun octet de cette capture n'entre dans Git : l'image découpée
est écrite **uniquement dans le cache local** hors dépôt.

## Boîte du viewport du jeu dans la capture

La capture contient le **cadre de la fenêtre Waydroid** (noir) sur les côtés :

```
magick <capture> -bordercolor black -fuzz 2% -trim -format "%wx%h+%X+%Y\n" info:
→ 1863x1048++25++0
```

La zone blanche utile (le viewport du jeu) est donc **1863 × 1048 px à (25, 0)**
dans la capture ; son ratio 1863/1048 = 1,7778 est exactement **16:9**. Les
ratios ci-dessous sont exprimés **par rapport à ce viewport**, pas par rapport
à l'image entière.

## Boîte du bloc logos

Trim du viewport à fuzz 8 % après retrait du cadre (mesure stable de 1 % à 25 % :
1364×218 → 1359×214) :

```
magick <capture> -crop 1863x1048+25+0 +repage -fuzz 8% -trim -format "%wx%h+%X+%Y\n" info:
→ 1361x216++244++425
```

Soit dans la capture complète : **1361 × 216 px à (269, 425)** — identique au
relevé de l'intégrateur. Vérifié : moyenne du bloc (0,6797 ; 0,7881 ; 0,8710)
= relevé (0,68 ; 0,79 ; 0,87) ; luminance min 0,040, max 1 (logos sur blanc).

## Ratios retenus (viewport 1863 × 1048)

| Grandeur | Mesure | Ratio |
|---|---|---|
| largeur du bloc | 1361 / 1863 | **0,730541** |
| hauteur du bloc | 216 / 1048 | 0,206107 |
| centre horizontal | (244 + 680,5) / 1863 | 0,4962 (≈ centre) |
| centre vertical | (425 + 108) / 1048 | 0,5086 (≈ centre) |
| ratio propre de l'image | 1361 / 216 | 6,3009 |

Le bloc est centré à ±0,4 % près horizontalement et ±0,9 % près verticalement :
le client le pose **exactement centré** (comme demandé et comme l'observation
le suggère). L'écart résiduel n'est pas interprété.

## Extraction (rejouable, hors dépôt)

```bash
SRC="$HOME/Pictures/Screenshots/screenshot-2026-12-30_18-04-54-waydroid.png"
DST=/var/tmp/reborn-p55.qVWSpREh/splash/studios.png
[ -f "$SRC" ] && magick "$SRC" -crop 1361x216+269+425 +repage "$DST"
```

Garde-fou : si la capture est absente, **rien n'est écrit**. Découpe à la
résolution native, **aucun rééchantillonnage**. Résultat vérifié :
`PNG 1361x216 8-bit sRGB`.

## Rendu client (crates/reborn-app/src/loading/ecran_demarrage.rs)

- `EcranDemarrage::load` lit `splash/studios.png` **si présent** (optionnel) ;
  absence → écran blanc actuel + une ligne de journal, aucun repli inventé.
- `draw_studios` pose le fond blanc puis l'image **centrée**, largeur =
  `STUDIOS_BLOCK_WIDTH_RATIO` (1361/1863) × largeur de l'écran, hauteur déduite
  du ratio **de la texture** (`tex.h / tex.w`) — pas de valeur en dur de hauteur.
- Phases, durées, écran Gameloft et chargement : **inchangés**. `splash/logo.png`
  n'est toujours pas utilisé ici (c'est le logo Gameloft, cf. lot 5).

## Contrôle visuel de l'écran rendu (hors dépôt)

Client lancé 3 s sur la session Wayland courante, capture de la seule fenêtre du
jeu (`hyprctl clients` + `grim -g`) à 12 instants ; la fenêtre mesure 476 × 259
après mise à l'échelle du compositeur. À l'image studios :

| Grandeur | Prévu (calcul) | Mesuré |
|---|---|---|
| largeur du bloc | 476 × 1361/1863 = 347,7 | **348** |
| hauteur du bloc | 347,7 / 6,3009 = 55,2 | **55** |
| position | (64,1 ; 101,9) | **(64 ; 102)** |
| moyenne du bloc | 0,680 ; 0,788 ; 0,871 | 0,679 ; 0,788 ; 0,871 |

Les logos **FOX DIGITAL ENTERTAINMENT** et **Blue Sky STUDIOS** sont bien peints,
centrés, sur fond blanc. Captures de travail supprimées après contrôle.
