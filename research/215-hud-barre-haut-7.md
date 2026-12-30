# 215 — Barre du HUD : le facteur 0,85 n'existe pas, c'est le corps clair de la frame

- **Question (U051)** : d'où vient le ≈ 0,85 mesuré par le lot précédent entre la
  boîte visible de la référence et la frame de la fiche ?
- **Chemin de peinture relu** : `FUN_0055e500` (0x0055e500) dispatche les fiches
  type 1 vers `FUN_0054313c` (0x0054313c, 96 lignes) ; il remet
  `*(float*)(UI+0x818) = 1.0` avant et après la boucle, donc les modules ne
  portent aucune échelle résiduelle (la seule exception est l'animation de
  niveau `param_3 == 0x13, uVar10 == 0x85`, hors barre).
- **Seule échelle de `FUN_0054313c`** : `fVar10 = fVar11 = 1.0` par défaut, puis
  si `*(ushort*)(fiche + 0x38) & 1` → `fVar10 = *(float*)(UI+0x824) /
  DAT_019860d0`, et si `& 2` → `fVar11 = *(float*)(UI+0x828) /
  DAT_019860d0`. Les deux champs sont écrits ensemble (`all.txt` 248789-248790)
  à `DAT_01986960 / 960.0` et `DAT_0198695c / 640.0`, soit `unit.x` / `unit.y`
  du client ; `DAT_019860d0` est le facteur de résolution de `0052fad0`
  (`bar_scale` : 0,5 / 1,0 / 2,0). L'offset `+0x38` est le mot 28 du blob, le
  même que le drapeau d'ancre de `005536bc`. **Les dix fiches de `BAR_ROWS` et
  les montants 59/60 ont ce mot à 0 : échelle 1,0 pour toute la barre.**
- **Sizes** : `FUN_0054313c` passe l'indice de frame (`+0xc`) et `+0x1c` à
  `FUN_0078bf34`/`FUN_0078bdb4` ; la taille vient de la frame du sprite, pas
  d'un champ de la fiche (déjà établi par le lot -6). En-têtes lus dans
  `~/iav-cache` (cache local, hors dépôt) : `24_004` frame 269 bounds
  `(2, 0, 232, 57)` (module image 232 × 57 à `(1651, 679)` + un second module
  53 × 99), frame 3 bounds `(-219, 0, 428, 57)` (module 428 × 57 en `(84, 744)`
  + deux marqueurs 0 × 0 en `-134` et `48`, les centres des deux champs),
  frame 464 bounds `(-33, -33, 66, 66)` (module 46 × 48), frame 1 bounds
  `50 × 48`, frame 45 bounds `33 × 34`, `42_003` frame 0 bounds
  `(-36, -36, 72, 72)` (module 72 × 72).
- **Le 0,85 est un artefact de mesure** : sur la référence, le corps clair de la
  plaque va de 28 à 223 u (195 u) et de 11 à 41 u (31 u) ; le *centre* de ce
  corps est 125,5 u / 26 u, celui de la frame 269 posée en `(7, 0)` est
  123 u / 28,5 u. La frame de la fiche 5 se pose en `683 − 219 = 464` u et finit
  à 892 u ; les deux plaques visibles de la référence (512…705 et 706…879 u)
  tombent exactement dedans, avec 48 u de marge transparente à gauche et 13 u à
  droite. 195/232 = 0,84 et 367/428 = 0,86 sont donc le rapport
  **corps opaque / frame avec ombre et marges**, pas une échelle de dessin.
- **Conséquence client** : `hud.rs` peint chaque fiche à `unit` (taille native)
  et c'est conforme à `0054313c`. Ajout de `bar_paint_scale` (formule des
  drapeaux `word[28]`, qui rend 1,0 pour `BAR_ROWS` et 59/60) avec le test
  `the_top_bar_frames_paint_at_their_native_size` (plaque 269 = 232 × 57,
  avatar 464 = 66 × 66, `42_003` 0 = 72 × 72, drapeau levé → `unit / d`).
  Aucune taille ni position inventée. U051 fermé sur le volet « échelle ».
- **Ce qui reste ouvert** : `24_004` frame 464 a un module image de 46 × 48 dans
  des bounds de 66 × 66 (et `42_003` 0 un module 72 × 72) : le client peint le
  module à 46 × 48, la référence montre un disque d'environ 67 u ; la façon
  dont le peintre d'origine étire (ou non) un module plus petit que ses bounds
  n'est pas décodée (U052). La capture du client en 1280 × 720 n'a pas été
  comparée px à px (budget d'appels épuisé) ; les boîtes px de la référence
  sont dans `research/211`.
