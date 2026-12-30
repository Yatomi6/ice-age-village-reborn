# 207 — Barre du HUD (19_000 groupe 103) : ancre réelle de `005536bc`

- Drapeau d'ancre lu par `005536bc` : `word[28]` pour le type 1 (`psVar8 + 0x1c`)
  et `word[12]` pour le type 7 (`psVar8 + 0xc`), test `(octet & 1)`. Le parent
  est `word[26]` (type 1) / `word[10]` (type 7).
- Les 12 fiches concernées (barre : 5, 6, 7, 11, 12, 13, 15, 67, 93, 94 ;
  montants : 59, 60) ont toutes le drapeau à **0** : `dx = (int)(DAT_019860d0·x) − x`.
- `DAT_019860d0` est fixé une fois (`0052fad0` → `0x4a6240`) : 0.5 si
  `min(largeur, hauteur) < 0x141`, 2.0 si `max > 0x7ff`, 1.0 sinon (cas standard).
- Table brute (x, y, w, h) — type 1 : `[6]` = largeur, pas de hauteur en table ;
  type 7 : `[5]` × `[6]` : 5 (683, 0), 6 (696, 28), 7 (7, 0), 11 (870, 28),
  12 (31, 26), 13 (87, 51), 15 (130, 51), 67 (335, 27), 93 (466, 32, ancre 0),
  94 (465, 28, ancre 0), 59 T7 (558, 18, 122×20), 60 T7 (745, 18, 110×20).
- `bar_position` applique donc le x de table (dx = 0 en résolution standard) ;
  la formule « racine 7 : x·w/960 − x » des lots 4/5 n'avait aucune source et
  décalait la barre de 2 px à 1280. Le décalage vertical de `005536bc` (suite de
  la fonction, `param_5`) reste à décoder (U050).
