# 211 — Barre du HUD : mesure de la référence propriétaire et lyse de `0055332c`

- **Référence** (source, hors dépôt, jamais copiée dans Git) :
  `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png`,
  découpe 1455 × 110 de la barre supérieure (village, niveau 2). Rapport
  d'écran : 1863 × 1048, `unit = 1048/640 = 1,6375` px par unité de table
  (`unit = vec2(size[0]/w, size[1]/REFERENCE_HEIGHT)` de `hud.rs:714`). La
  découpe couvre donc les unités 0…888 en x, 0…67 en y : son bord droit
  n'est pas le bord de l'écran.
- **Boîtes mesurées** (`magick -colorspace HCL -channel G` + seuil 25 % puis
  transitions sur les lignes y=34 et les colonnes x=150 / 750 / 1290) :

| Élément | Boîte px dans la découpe | Unités (px/1,6375) |
|---|---|---|
| étoile de niveau (`24_004` 1, fiche 12) | x 2…90, y ~0…70 | 1…55, 0…43 |
| plaque nom (`24_004` 269, fiche 7) | x 46…365, y 18…68 | 28…223 (l. 195), 11…41 (h. 31) |
| avatar (`24_004` 464 / `42_003` 0) | disque ≈ x 680…790, y ≈ 0…72 | l. ≈ 67 |
| barre pièces (fiche 5, fond `24_004` 3) | x 839…1154 | 512…705 |
| barre glands (fiche 5) | x 1156…1439 | 706…879 |
| boutons « + » (`24_004` 45) | x 1103…1153 | l. ≈ 30 |
| centres des montants 59 / 60 | 996 et 1297 | 608 et 792 (table : 619 et 800) |

- **Comparaison au client** (`hud.rs` peint chaque fiche à `bar_position` ×
  `unit`, à la **taille native de la frame**) :

| Élément | Table / client (unités) | Référence (unités) | Écart |
|---|---|---|---|
| plaque 269 (7, 0) 232 × 57 | x 7…239, y 0…57 | x 28…223, y 11…41 | x +21 ; l. −37 ; h. −26 |
| fond avatar 464 (466, 32) 66 × 66 | 66 de large | ≈ 67 de large | ≈ 0 |
| fiche 5 fond 3 (683, 0) 428 × 57 | x 683…1111 | x 512…879 (deux plaques) | x −171 ; l. −60 |
| montants 59 / 60 | centres 619 / 800 | 608 / 792 | −11 / −8 |
| hauteur commune de la barre | 57 (frames) | 31 | −26 |

- **Lecture sourcée de la fin de `005536bc` (U050 levé en partie)** : la
  fonction n'écrit `*param_4` / `*param_5` que si `DAT_019860d0 != 1.0`. En
  résolution standard le `dx` **et** le `dy` restent ceux de l'appelant, et son
  appelant `0055332c` les initialise à `local_84 = 0 ; local_88 = 0` : **aucun
  décalage vertical ni horizontal**. Le `param_5` n'est donc pas la cause de
  l'écart (U050 : volet vertical **fermé**).
- **`0055332c` met à l'échelle la taille de la fiche, pas la frame** :
  `*(short *)(lVar4 + iVar6*2) = fVar11 * champ`, avec `iVar6` = indice de
  largeur (`DAT_0165b720`), `iVar9` = indice de hauteur (`DAT_0165b740`),
  `fVar11 = DAT_019860d0` (= 1.0 en standard ; `largeur/960` ou `hauteur/640`
  seulement si le drapeau d'ancre correspondant est levé). Les fiches de
  `BAR_ROWS` (type 1) ne portent **ni largeur ni hauteur** : la ligne 7 lue
  dans `blobs/19_000.bin` est
  `(1, 113, 7, 0, 25, 4, 269, -1, 0, 1, 1, …, 100, 0, 1, 269, …, 1, 1, -1, 103, 0, 0)`
  — x = 7, y = 0, sprite 4, frame 269, `word[28] = 0`.
- **Écart non résolu, chiffré** : la référence montre la plaque et les deux
  plaques-monnaie à ≈ **0,85** de la taille native de leur frame
  (195/232 = 0,84 ; 368/428 = 0,86) et l'avatar à ≈ 1,0 (67/66). Aucune source
  ne donne ce 0,85 : ni `005536bc`, ni `0055332c`, ni la fiche. Noté U051 ; pas
  de valeur inventée dans `hud.rs` ce lot.
