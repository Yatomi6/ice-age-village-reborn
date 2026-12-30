# Relais · lot `hud-barre-haut-5` — ancre de la barre depuis `005536bc`

## Fait

- **Source** : `python3 tools/cases.py --addr 0x5536bc --show --lines 45` établit
  que le drapeau d'ancre est `word[28]` (type 1) / `word[12]` (type 7), test
  `(octet & 1)`, et non `word[26]`/`word[10]` (qui sont le parent). Les dix
  fiches de `BAR_ROWS` et les fiches 59/60 ont ce drapeau **à 0**.
- **Règle réelle** : drapeau 0 → `dx = (int)(DAT_019860d0·x) − x` ; `DAT_019860d0`
  vaut 0.5 si le plus petit côté < 0x141, 2.0 si le plus grand > 0x7ff, 1.0
  sinon (`0052fad0` → `0x4a6240`). En résolution standard : **dx = 0**, le x de
  table est la position. Branche ancrée (drapeau 1) : `(largeur·x)/0x3c0 − x`,
  implémentée quand même.
- **Code** : `bar_position` n'utilise plus la racine 7 (`BAR_ROOT` supprimé) ;
  `bar_scale` + drapeau par fiche ; `bar_amount_center` inchangé sur le fond
  (`x + w/2, y + h/2`, type 7).
- **Tests** : `bar_position` à 960 et 1280 pour les dix fiches de `BAR_ROWS`
  (x de table), montants 59/60 centrés en (619, 28) et (800, 28) à 960,
  (619, 28) à 1280. `cargo test --locked -p reborn-app hud` → **58 passed,
  0 failed, 2 ignored**.
- Note : `research/207-hud-barre-haut-5.md` (table brute incluse).

## Limites

- La correction retire un décalage non sourcé (2 px à 1280) mais la barre reste
  posée aux x de table : l'écart d'agencement vu par le propriétaire vient donc
  d'ailleurs (taille des frames `24_004`/`42_003`, ordre de peinture, ou décalage
  vertical `param_5` de `005536bc` non décodé). Aucune position inventée ici.
- `position()` reste sur la racine `rows[107][2]` (tiroir GOALS) : hors périmètre.
- Rendu non vérifié sous display : positions prouvées par le test, pas par capture.

## UNKNOWNS à ajouter

| id | Sujet | Contenu | Suite |
|---|---|---|---|
| U050 | HUD / barre, décalage vertical `005536bc` (`param_5`) et scale `DAT_019860d0` | Le drapeau d'ancre horizontal est décodé (word[28]/word[12], dx=0 en standard) mais la fin de `005536bc` calcule aussi un `param_5` (décalage vertical) non lu, et `DAT_019860d0` dépend de `min`/`max` des **deux** côtés de l'écran alors que le client ne transmet que la largeur : `bar_scale` suppose la plage standard 321…2047 px. | Lire la suite de `005536bc` (`--lines 90`) et passer la hauteur à `bar_position`. |
