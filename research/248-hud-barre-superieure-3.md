# 248 — Barre du HUD (V6) : première capture de NOTRE barre, et l'écart titre/niveau

- **Capture obtenue (fait)** : test hors écran `hud_barre_capture` (`hud.rs`, `#[ignore]`) — `LoadingScreen::load`, `preview.take()`, `family.stage = Stage::Exhausted`, `game.level = 2`, `hud.step = Stage::Exhausted` (`bar_visible` vrai), `hud.draw(&screen, size, 1000, None)`, PNG 1280 × 720 via `REBORN_TEST_CAPTURE`. Commande : `eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)" ; REBORN_TEST_CACHE=<cache> REBORN_TEST_CAPTURE=/tmp/barre.png cargo test --locked -p reborn-app hud_barre_capture -- --ignored --nocapture`. C'est la première image de notre barre en six lots (research/247).
- **Tableau des zones** (référence `screenshot-2026-12-30_22-48-26-waydroid.png`, 1455 × 110, `unit = 1,6375` ; nous : capture 1280 × 720, bande haute 0…110 px) : **plaque** 24_004 269 peinte, bleu à dégradé, 259 px de large sur 1280 (mesure `-trim` de la bande : 996 × 74 + 8 + 0) contre ~100 % de largeur côté référence → **il manque le fond/panneau continu** (fiches 0, 1 et 3 de 19_000, `24_004` 539, hors `BAR_ROWS`) ; **étoile** 24_004 1 peinte à gauche, **sans chiffre** avant correction ; **titre** absent de l'art ; **avatar** : image du mammouth présente, **disque à anneau blanc absent** (fond 24_004 464 réduit à un carré bleu, `42_003` 0 pour l'image) ; **pilules** pièce/noisette, les deux montants (`5,060` / `21` sur profil neuf, la référence montre `3,060` du profil du propriétaire) et les **deux boutons « + » verts** sont peints et **alignés comme la référence** ; **ombre portée** : non peinte (aucune dans notre bande).
- **Titre et chiffre tranchés** : la plaque peinte est le même art `24_004` 269 et elle **ne porte pas** « Ice Age Village » ; l'étoile 1 **ne porte pas** le chiffre. Ce sont donc **deux couches texte**, pas de l'art cuit. Le titre est la clé `.LANG` `MessageHUD_Name` = « Ice Age Village » (`22.pak_000.bin`, ligne 2183-2184 des chaînes), le chiffre est le niveau du jeu (`UIsaves`, `game.level`). Ajout dans `hud.rs` : `BAR_TITLE_ROW = 7`, `BAR_LEVEL_ROW = 12`, `BAR_TITLE_KEY`, `bar_text_rows()`, `bar_level_text()`, `bar_texts()` — peints comme les montants (police `1_001`, palette 0, `Align::Center`, `text_layer`).
- **Mesure de l'échelle du titre** : `line_width("Ice Age Village")` en police `1_001` = **178 u** ; sur la référence le titre mesure 310 px pour `unit = 1,6375` ≈ **189 u (± 10 px)** → échelle **1,0**, sans réduction (le titre dépasse donc la plaque, 113 u). Les montants gardent leur ajustement d'origine (`mot 5 / line_width`).
- **Limites / état** : le chiffre de niveau **apparaît** dans l'étoile sur la capture après correction (`/tmp/barre3.png`, `barre5.png`) ; **le titre ne s'affiche pas encore** dans la capture hors écran alors que la clé est trouvée, qu'aucun glyphe ne manque en `1_001` (`glyphes manquants 1_001 = []`) et que le reste de la même boucle s'affiche → piste : la police du titre (et non `1_001`), à trancher au lot suivant. Restent ouverts : fond continu (fiches 0/1/3), anneau blanc de l'avatar, ombre portée, rectangle magenta (sprite `0x4444` non déconverti dans ce chemin de capture) et l'étalement horizontal (notre bande s'arrête à 996 px sur 1280). `cargo test --locked -p reborn-app hud` : **81 passés, 5 ignorés**.

## Comparaison à la **même** géométrie (1455 × 1048, `unit = 1,6375`, largeur logique 888)

La capture accepte maintenant `REBORN_TEST_W` / `REBORN_TEST_H` : rendue en 1455 × 1048 (le format de la capture de référence), **notre barre tombe sur les mêmes positions** que l'original. Relevé (px, ± 15 px) sur la superposition des deux bandes hautes :

| zone | référence | nous | écart |
|---|---|---|---|
| plaque bleue | 0 → 360 | 0 → 385 | +25 px (la plaque est peinte à sa taille native, l'art porte une marge) |
| étoile + chiffre | 8 → 65 | 8 → 70 | +5 px (chiffre désormais peint) |
| titre « Ice Age Village » | 60 → 355 | **absent** | manquant (couche texte ajoutée, police à trouver) |
| disque d'avatar | centre 745 | centre 755 | +10 px |
| pilule pièces | 830 → 1230 | 835 → 1240 | +5 / +10 px |
| montant pièces | 950 → 1060 | 955 → 1070 | +5 / +10 px |
| bouton « + » pièces | 1105 → 1160 | 1115 → 1165 | +10 / +5 px |
| pilule glands | 1180 → 1440 | 1190 → 1445 | +10 / +5 px |
| bouton « + » glands | 1395 → 1445 | 1400 → 1450 | +5 px |
| fond continu + ombre portée | présent | **absent** | manquant |
| anneau blanc de l'avatar | présent | **absent** | manquant |

**Conclusion des positions** : les x de table de `19_000` (fiches 5, 6, 7, 11, 12, 13, 15, 67, 93, 94) sont **absolus** (`005536bc`, drapeau d'ancre `word[28] = 0`), donc ils ne suivent **pas** la largeur. À la géométrie de la référence (888 u) la barre occupe 0 → 873 u et les pièces coïncident. Sur un canevas plus large (1280 × 720 → 1137 u ; 1914 × 1048 → 1169 u) la barre s'arrête à 873 u, soit **77 %** de la largeur : c'est l'écart « positions » que voit le propriétaire sur son écran. Aucune capture de l'original à un autre rapport n'existe pour trancher si l'original étire (captures du 31 décembre 19:05 / 19:23 = 1914 × 1048 : la scène est prise **sans** HUD, donc inutilisables) → **inconnue U0xx**.

**Essai « fond » non retenu** (reverté) : fiche 0 (`24_004` 539, 178 × ? en x = 441) et fiches 1 / 3 (`28_001` 35, plaques rouges 201 × 35 en y = 35) ne repeignent pas le panneau clair de la référence ; `Sprite::load` avec la liste `[539, 35]` échoue (atlas différents) et le sprite 539 peint seul ne correspond à aucune zone visible de la référence. La source du panneau reste à trouver (U046 : masquées dans le blob, allumées par `004c92c4` sous fenêtre horaire).
