# Prompts Codex — les 5 problèmes confiés

Chaque bloc est autonome. Règles communes :

- lire `AGENTS.md` ; **aucune valeur inventée** : ce qui n'est pas établi va dans
  `UNKNOWNS.md` ;
- **captures hors dépôt** (`/tmp`, `.freepi/…`) ; une capture de l'original
  fournie par le propriétaire est une **mesure** (± n px) ;
- capturer notre écran **sans rien afficher chez le propriétaire** :
  ```bash
  eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
  REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
  sleep 10
  import -window root /tmp/shot.png
  bash tools/infra/ecran-virtuel.sh stop
  ```
  (ou rendu hors écran : test ignoré + `REBORN_TEST_CAPTURE`, voir
  `docs/progress/captures-ecran.md`) ;
- `cargo test --locked -p reborn-app` en cours de route, **`./dev check`** une
  seule fois à la fin, commits par responsabilité, **ne pas pousser** ;
- livrable : SHA complet, résultat de `./dev check`, `git log --oneline`, les
  `UNKNOWNS` ajoutées, et la commande de lancement recopiée en clair ;

---

## 1. Dialogue de Sid — position, flèches, Sid en bas de l'écran

**Constat** : après le niveau 2, pendant le glissement de caméra, la réplique de
Sid (`TutorialsTutorial_Quest_QuestGiver`, widget P55 `19_055`) s'affiche mais :
des **flèches vertes parasites** traînent, la **fenêtre est mal positionnée**
(elle doit être plus haut), **Sid n'est pas en bas de l'écran**, et il manque la
**flèche orange** qui dit de cliquer sur la bulle de quête.

**Référence** : `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
(1305 × 662). Boîtes mesurées (`research/216`) : cadre `400..1299 × 50..439`,
bleu intérieur `427..1287 × 84..411`, portrait `22..399 × 66..375`, texte
`494..1184 × 160..274` (3 lignes de 27 px, interligne 44 px), bulle de quête
`815..934 × 454..661`, flèche `818..935 × 454..599` (pointe au centre du bord
haut).

**Acquis** : la réplique est le widget P55 ; elle s'arme pendant le glissement
`00869bcc` (après `004e8604` → `006f3dfc(0)` → `006f611c`) ; le clic sur la
**bulle** pendant la réplique ouvre P24 (`0071f160` → `006c89b0(+0x344, 1, 0)`),
un clic ailleurs la referme ; l'ancre `00499958` vaut `y − 160/échelle` →
l'acteur tombe à **480/640**.

**À faire** : (a) vérifier pourquoi l'ancre ne s'applique pas (ordre d'écriture
vs `draw`, pan de `00869bcc` qui réécrit ensuite le centre) ; (b) retirer le
sprite de flèche parasite et poser la **flèche orange** (`POINTERS[0]`, anim 50
de `01673110`, `draw_quest_pointer`) au-dessus de la bulle ; (c) repositionner la
fenêtre selon les boîtes ci-dessus.

**Fichiers** : `crates/reborn-app/src/loading/hud.rs` (`draw`, `release_at`,
`quest_greeting`, `draw_quest_pointer`), `intro.rs` (`Dialogue::draw_widget`,
`quest_arrow_origin`), `village.rs` (`focus_story_actor`, `Pan::glide`).

---

## 2. Barre supérieure du HUD (V5)

**Constat** : « gros problème de position des UI » pour la barre du haut, et
l'ensemble ne ressemble pas à l'original.

**Référence** : `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png`
(1455 × 110, `unit = 1,6375`).

**Acquis** : la barre est le groupe **103 de `19_000`** (fiches 5, 6, 7, 11, 12,
13, 15, 67, 93, 94 ; montants 59/60 aux centres **619 / 800 u**) ; échelle 1,0 ;
`dx = dy = 0` ; l'avatar est **étiré aux bounds** (`FUN_0078bdb4`) ; titre
(`MessageHUD_Name`) et chiffre de niveau sont des **couches texte** (fiches 7 et
12) — le chiffre s'affiche, **le titre non** (U060) ; la **capture hors écran**
existe (`hud_barre_capture`, `REBORN_TEST_CAPTURE`, `REBORN_TEST_W/H`) ; à la
géométrie de la référence les positions coïncident (± 15 px), mais les `x` de
table sont **absolus** : sur un canevas plus large la barre s'arrête à **873 u
(77 %)** — l'ancrage est tranché par `005536bc` (masque mot 26 / 12), la branche
« ancre à droite » est écrasée par la proportionnelle → l'original **n'étire
pas** (U059).

**À faire** : (a) le **titre** qui ne s'affiche pas ; (b) **fond continu**
(fiches 0/1/3 : `24_004` 539, `28_001` 35, `004c92c4` sous fenêtre horaire
`UI+0x12005/0x12006`), **anneau blanc** de l'avatar, **ombre portée** ; (c)
l'écart de largeur (U059) s'il est corrigeable sans inventer.

**Fichiers** : `crates/reborn-app/src/loading/hud.rs` (`bar_position`,
`bar_amount_center`, `bar_paint_scale`, `bar_bounds_paint`, `bar_text_rows`,
`bar_texts`, `hud_barre_capture`).

---

## 3. Fond derrière la boutique (B4)

**Constat** : le fond autour de P19 ne ressemble pas à l'original.

**Référence** : `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`
(1914 × 1048, viewport actif `x 25..1888`).

**Acquis** : P19 (924 × 555 à (14, 57)), l'eau animée `58_006` anim 2 et
l'origine d'eau `y = 327` sont justes ; le viewport suit le rapport d'aspect
(1,6375) ; le dernier lot a trouvé que la boutique peint le fond à l'**échelle
0,7**. **Manquent** (mesurés) : **ciel dégradé** ((42,163,229) en `y = 0` →
(103,204,237) en `y = 250`), **nuage** vers (1800, 400), **bordure neige/rochers**
dès `y ≈ 990`, marges d'eau ≈168 / 181 px. Les fonctions `00494228`, `004cff30`,
`004d0208`, `00497640`, `0051ad10`, `0052adb0` ne peignent pas ce décor ; le
chemin `Stage::Market` **saute `ground_frames` et `plot_layers`**.

**À faire** : capturer notre boutique, comparer zone par zone, trouver l'asset
par couleur dans les textures du cache, remonter à qui charge la planche, et
vérifier l'hypothèse des couches sautées.

**Fichiers** : `crates/reborn-app/src/loading/village.rs`.

---

## 4. Croix de fermeture de la boutique (B7)

**Constat** : l'original montre, en haut à droite **à cheval sur le coin du
panneau P19**, un **bouton rond blanc** à **croix rouge épaisse**, au-dessus de
tout. Les lots successifs n'ont pas abouti (le dernier découpait la croix au
rayon du trou de l'anneau, 18 u).

**Référence** : `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`
(écran `SHOP`).

**Acquis** : la croix est la **fiche 5** de `19_019` (id 12, `x 919`, `y 52`,
parent 95, planche `28_000`, frame 12 = 54 × 54 carré rouge + deux images, frame
appuyée 32) ; l'**anneau blanc** est la **fiche 82** (`28_002` frame 102), rayon
du trou 18 u ; la fiche 5 sort de `STATIC_ROWS` et se peint en dernier ; zone
cliquable en disque (`disc_hit`). Pistes écartées : fiche 185 (planche `32_001`
absente du cache), fiche 184 (frame 157 de `24_004`, une bande).

**À faire** : découper la croix au disque (rayon 18 u) au lieu du carré rouge,
et comparer une capture du coin haut droit à la référence.

**Fichiers** : `crates/reborn-app/src/loading/market.rs`.

---

## 5. Renommage du village (panneau 0x33)

**Constat** : le lot `renommage-village` a été intégré **partiellement**.

**Acquis** : le panneau du nom est **0x33** (`19_051`), cadre et fiches 1–6
peints (`28_000`, `28_002`, `36_000`) ; le nom est demandé après la nurserie et
les répliques pièces/glands, **avant** l'XP de sortie et le panneau 0xb ; il est
**pré-rempli** à la saisie et **affiché dans la barre du HUD** ;
`research/243-renommage-village.md`.

**À faire** : la **saisie** complète (validation, effacement, longueur max),
l'**écriture définitive dans le profil** et sa relecture quand
`REBORN_SAVE_ON=1`, et une capture comparée à l'original.

**Fichiers** : `crates/reborn-app/src/loading/hud.rs`, `loading.rs`,
`crates/reborn-core/src/progression.rs`.
