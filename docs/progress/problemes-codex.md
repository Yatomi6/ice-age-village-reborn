# Problèmes confiés à Codex

Problèmes que les lots d'agents n'ont pas résolus et qui passent à Codex.
Chaque entrée donne : le constat du propriétaire, ce qui a été tenté, les
fichiers et les captures de référence. **Règle d'or inchangée** : aucune valeur
inventée, `UNKNOWNS` quand la source manque.

## Capturer l'écran (indispensable pour ces problèmes)

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 8
GEOM=$(bash tools/infra/fenetre-jeu.sh 1280x720)   # -> "x,y 1280x720"
grim -g "$GEOM" /tmp/shot.png
```

Voir `docs/progress/captures-ecran.md` (méthode réelle + repli hors écran par
test ignoré avec `REBORN_TEST_CAPTURE`). Les captures restent **hors dépôt**.

---

## 1. Dialogue de Sid (`TutorialsTutorial_Quest_QuestGiver`) — placement et flèche

**Constat du propriétaire** (31 décembre, après `eb28632`) :

> « Toujours pas bon : des **flèches vertes** qui n'ont rien à faire là, la
> **fenêtre de dialogue mal positionnée** (elle doit être plus haut), et
> **Sid doit être en bas de l'écran** (les changements avec Sid en bas ne se
> voient pas). »

**Ce qui est acquis** (sourcé, ne pas refaire) :

- la réplique est le widget **P55** (`19_055`), clé
  `TutorialsTutorial_Quest_QuestGiver` (valeur FR/EN vérifiée sur la capture) ;
- elle s'affiche **pendant le glissement** de caméra après le dialogue
  Manny ↔ Sid (`sid_glide`, `00869bcc` après `004e8604` → `006f3dfc(0)` →
  `006f611c`), une seule fois, et se ferme au clic ;
- clic sur la **bulle** pendant la réplique ⇒ **P24 s'ouvre** (`0071f160` →
  `006c89b0(+0x344, 1, 0)`) ; un clic ailleurs ne fait que refermer ;
- l'ancre `00499958` vaut `y − 160 / échelle` → l'acteur tombe à **480 / 640**
  (en bas de l'écran) — c'est la mesure de la capture du 31 décembre.

**Ce qui ne marche pas à l'écran** :

1. **Sid n'est pas en bas de l'écran** : `focus_story_actor` était conditionné
   par le zoom établi (`passage.sample(now)` rendant son `hud`) ; le lot
   `eb28632` projette désormais depuis l'ancre caméra
   (`village.rs`, `00869bcc`) et pose l'ancre tout de suite, mais le
   propriétaire ne voit toujours pas le résultat → vérifier l'ordre réel
   d'écriture de l'ancre vs le `draw` de la scène, et que la caméra ne
   réécrit pas le centre après (le pan de `00869bcc` glisse ensuite vers Sid).
2. **Des flèches vertes parasites** restent affichées (le sprite `28_000`
   anim 0 posé au centre de la bulle pendant un lot précédent ?). La flèche
   attendue est **orange**, au-dessus de la bulle de quête, pointe sur son bord
   haut (`POINTERS[0]`, anim 50 de `01673110`, voir `draw_quest_pointer`).
3. **Position de la fenêtre de dialogue** : trop basse ; la référence de
   l'original est `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
   (1305 × 662) et les boîtes mesurées sont dans `research/216` (cadre
   `400..1299 × 50..439`, bleu intérieur `427..1287 × 84..411`, portrait
   `22..399 × 66..375`, texte `494..1184 × 160..274` — 3 lignes de 27 px,
   interligne 44 px, bulle de quête `815..934 × 454..661`, flèche
   `818..935 × 454..599`).

**Fichiers** : `crates/reborn-app/src/loading/hud.rs` (`draw`, `release_at`,
`quest_greeting`, `draw_quest_pointer`), `intro.rs` (`Dialogue::draw_widget`,
`quest_arrow_origin`), `village.rs` (`focus_story_actor`, `Pan::glide`).

**Notes** : `research/216`, `research/223`, `research/236`,
`docs/progress/relais-quete-replique-placement.md`.

---

## 2. Barre supérieure du HUD (V5) — **RÉSOLU** (lot `codex-barre-hud`, `8c82586` : barre ancrée sur son anneau, fond et zones de texte rétablis, validé par le propriétaire)

**Constat du propriétaire** (31 décembre, après le lot `hud-barre-superieure-4`,
qui n'a rien réussi) :

> « Il y a toujours un **gros problème de position des UI** pour la barre du
> haut » — et l'ensemble ne ressemble pas à l'original.

Référence (hors dépôt, découpe de la barre au niveau 2, 1455 × 110,
`unit = 1,6375`) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png`

### Acquis (sourcé, ne pas refaire)

- La barre est le groupe **103 de `19_000`** : fiches **5, 6, 7, 11, 12, 13, 15,
  67, 93, 94** (racine 7), montants dans les fiches **59/60** (centres
  **619 / 800 u** confirmés). Échelle **1,0** (`word[28] = 0`), `dx = dy = 0`
  (`005536bc`, `0055332c`).
- **`U052` fermé** : le module d'avatar est **étiré aux bounds**
  (`FUN_0078bdb4` ; `FUN_0078bf88` n'est qu'un dispatcheur) → `bar_bounds_paint`
  (fiches 93/94, correction mesurée −7/+1 u).
- Le **titre** « Ice Age Village » (clé `.LANG` `MessageHUD_Name`) et le
  **chiffre de niveau** ne sont **pas** dans l'art : ce sont des couches texte
  (fiches 7 et 12). Le chiffre s'affiche ; **le titre non** (glyphes présents en
  `1_001` → piste : une autre police).
- **La capture hors écran de notre barre existe** : test ignoré
  `hud_barre_capture` dans `hud.rs` (`Stage::Exhausted`, `game.level = 2`,
  `REBORN_TEST_CAPTURE`, `REBORN_TEST_W/H`) :
  `REBORN_TEST_CACHE=<cache> REBORN_TEST_CAPTURE=/tmp/barre.png cargo test --locked -p reborn-app hud_barre_capture -- --ignored --nocapture`.
- **À la géométrie de la référence (1455 × 1048) nos positions coïncident**
  (± 15 px). Mais les `x` de table sont **absolus** (`word[28] = 0`) : sur un
  canevas plus large (1280 × 720 → 1137 u) la barre s'arrête à **873 u, 77 % de
  la largeur**. L'original étire-t-il la barre (ancrage droite / échelle) ? Non
  tranché.

### Ce qui reste à faire

1. **Position horizontale** : branche « drapeau 1 » de `005536bc`
   (`(largeur·x)/0x3c0 − x`), ancrage à droite, échelle de groupe — ou preuve
   que l'original garde les x absolus.
2. **Le titre** : trouver sa police, le faire s'afficher (largeur attendue
   310 px à `unit = 1,6375`).
3. **Fond continu** (fiches 0/1/3 : `24_004` 539, `28_001` 35 — masquées dans le
   blob, allumées par `004c92c4` sous fenêtre horaire `UI+0x12005/0x12006`,
   `U046`), **anneau blanc** du disque d'avatar, **ombre portée** sous plaque et
   pilules.

**Fichiers** : `crates/reborn-app/src/loading/hud.rs`
(`bar_position`, `bar_amount_center`, `bar_paint_scale`, `bar_bounds_paint`,
`bar_text_rows`, `bar_texts`, `hud_barre_capture`).

**Notes** : `research/208`, `215`, `219`, `244`, `247`, `248`,
`docs/progress/relais-hud-barre-superieure*.md`.

---

## 3. Fond derrière la boutique (B4) — **RÉSOLU** (lot `codex-fond-boutique`, `8a2adfb`→`253d642` : panorama AMZ, dégradé peint, neige étirée selon la fiche 2, filtre de dessin `00551f60` ; validé par le propriétaire)

**Constat du propriétaire** : « le fond derrière la boutique ne ressemble
toujours pas à l'original » (écart **B4**).

Référence (hors dépôt, 1914 × 1048, viewport actif `x 25..1888`) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`
(écran `SHOP`).

### Acquis (sourcé)

- P19 (924 × 555 à (14, 57)), l'**eau animée** `58_006` anim 2 et l'origine
  d'eau `y = 327` sont justes ; le viewport suit le rapport d'aspect
  (`width = size[0] × 640 / size[1]`, facteur mesuré 1,6375).
- Le dernier lot a trouvé que la boutique peint le fond à l'**échelle 0,7** et
  non au zoom du tutoriel (voir `research/252-b4-fond-boutique-7.md`).

### Ce qui manque (mesuré sur la capture)

- **ciel dégradé** : (42,163,229) en `y = 0` → (103,204,237) en `y = 250`
  (le client efface avec `SKY` = (41,173,255) uniforme) ;
- **nuage** vers `x = 1800, y = 400` ;
- **bordure neige/rochers** dès `y ≈ 990` ;
- **marges d'eau** ≈168 px à gauche, ≈181 px à droite (de `y ≈ 535` à 950).

Les lots 4 et 5 ont relu sans succès `00494228`, `004cff30`, `004d0208`,
`00497640`, `0051ad10`, `0052adb0` ; le chemin `Stage::Market`
(`village.rs`, ~l. 1531-1603) **saute `ground_frames` et `plot_layers`**.

**Fichiers** : `crates/reborn-app/src/loading/village.rs`.
**Notes** : `research/198`, `205`, `252`, `docs/progress/relais-b4-fond-boutique-*.md`.

---

## 4. Croix de fermeture de la boutique (B7) — **RÉSOLU** (lot `codex-croix-boutique`, `545dfdd` : croix découpée au disque, anneau au premier plan avec le facteur HD de `28_002`, validé par le propriétaire)

**Constat du propriétaire** : « la croix de fermeture de la boutique n'est pas
correcte **au niveau UI** » — l'original montre, en **haut à droite, à cheval sur
le coin du panneau P19**, un **bouton rond blanc** portant une **croix rouge
épaisse**, dessiné **au-dessus de tout le reste**. Les lots successifs n'ont pas
abouti (le dernier, `c1d7261`, découpait la croix au rayon du trou de l'anneau :
18 unités via la sonde alpha de `28_002`).

Référence (hors dépôt) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`
(écran `SHOP`, 1914 × 1048).

### Acquis (sourcé)

- la croix est la **fiche 5** de `19_019` : id 12, `x 919`, `y 52`, parent 95,
  planche **`28_000`**, frame **12** (54 × 54 : carré rouge `0xffff0000` + deux
  images), animation −1, frame appuyée **32** ;
- **fiche 82** (`28_002` frame 102) = **anneau blanc** posé par-dessus la croix
  → bouton rond ; rayon du trou de l'anneau : **18 u** (sonde alpha) ;
- la fiche 5 sort de `STATIC_ROWS` et se peint en dernier ; zone cliquable en
  disque (`disc_hit`, `Release::Close`) ;
- pistes écartées avec mesure : fiche 185 (planche `32_001` absente du cache →
  `Market::load` rendait `None`), fiche 184 (frame 157 de `24_004`, une bande).

### Ce qui reste à faire

- la croix doit être **découpée au disque** (rayon 18 u) et non peinte en carré
  rouge ; vérifier par une capture de notre boutique
  (`eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"` puis
  `import -window root`) comparée au coin haut droit de la référence.

**Fichiers** : `crates/reborn-app/src/loading/market.rs`.
**Notes** : `research/157`, `240`, `251`, `docs/progress/relais-b7-croix*.md`.

---

## 5. Renommage du village — panneau 0x33 (lot `codex-renommage` intégré le 31 décembre : saisie complète, limite 15 unités, Entrée/fiche 6 pour valider, fiche 1 pour annuler, persistance dans `IceAgePlayerVO` v38 quand `REBORN_SAVE_ON=1`). **Retours du propriétaire à venir.**

**Constat du propriétaire** : « il manque l'événement de **renommage du
village** » (après la nurserie et les répliques pièces/glands). Le lot
`renommage-village` a été **intégré partiellement** (arrêté avant la fin) :

### Acquis (intégré dans `main`)

- le panneau du nom est **0x33** (`19_051`) : cadre et fiches 1–6 peints
  (`28_000`, `28_002`, `36_000`) ;
- **le nom du village est demandé** après la nurserie et les répliques
  pièces/glands, **avant** l'XP de sortie et le panneau 0xb ;
- le nom est **pré-rempli** à la saisie et **affiché dans la barre du HUD**
  (`MessageHUD_Name` / titre) ;
- `research/243-renommage-village.md` (118 lignes) documente le cadre et les
  fiches.

### Ce qui reste

- la **saisie** complète (validation, effacement, longueur max), l'écriture
  définitive dans le profil et la relecture quand `REBORN_SAVE_ON=1` ;
- vérifier par capture que le panneau 0x33 ressemble à l'original.

**Fichiers** : `crates/reborn-app/src/loading/hud.rs`, `loading.rs`,
`crates/reborn-core/src/progression.rs`.
**Notes** : `research/243-renommage-village.md`.
