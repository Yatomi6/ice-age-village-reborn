# Relais · `sid-dialogue-haut` — fenêtre P55 `QuestGiver` (point 13)

## Fait

- **Hauteur de la bulle** (`intro.rs`, `quest_reply_text_height`,
  `quest_reply_layout`) : règle `00619f8c` avec `L = lignes + 1`, les 10 u de
  `DAT_019860d0 × 10` et la marge 30. La hauteur par ligne retenue est 27
  (hauteur de ligne 23 + 4) : pour l'anglais (3 lignes) `10 + 27×4 + 4×3 = 130`,
  total **190 u**, soit le cadre blanc mesuré `216..528` px sur 1914 × 1048
  (`132..322` u) ; centre **227** conservé. La valeur littérale 23 donnerait
  174 u (14 px plus bas) : écart documenté, voir `research/223` §11.
- **Largeur** : `k = 0,436·w / 488` (le bleu mesuré de 836 px = 510 u est le
  remplissage de 488 u, pas le cadre de 511 u) ; l'ancien `/511` rétrécissait
  la bulle de 4,7 % (795 px au lieu de 838 px).
- **Queue** : pour la réplique seulement, la frame 363 de `24_004` est posée au
  bord gauche du cadre (`anchor.x − 255`) et 50 u au-dessus du centre, au lieu
  de `rows[3]` (286, 550) qui la laissait détachée en bas de l'écran.
- **Plafond bas** (`hud.rs`, `quest_reply_bottom_cap`) : `haut bulle − 75 u`
  (sommet de la flèche à −30 u, 45 u de jour), au lieu de `−63−45 = −108`.
- **Wrap** (`wrap_with`) : `00790168` pèse les mots avec l'espace suivante ;
  l'anglais coupe en 3 lignes (« brilliant » / « heads… » / « start! »), le
  français en 2. Un seul autre texte change de coupure (premier dialogue FR
  `_1_6`, même nombre de lignes).
- **Flux de quête** : inchangé. La réplique partage toujours
  `quest_reply_open` → clic dans la bulle (`bubble_at`) → `select_quest` →
  `show_quest(Intro)` (P24) → `show_quest(Tasks)` (P8), exactement le chemin
  des quêtes post-tutoriel (`research/279`, `280` ; lots `e42d626`, `8ec1e40`,
  `f0e1dc9`, `d59c2c8`). Le diff non fusionné `codex-quetes-go` modifie
  `select_quest`/`show_quest` et les routes GO, pas nos hunks (réplique et
  constantes) ; aucun doublon introduit.
- **Docs** : `research/216` et `research/223` §11 corrigés (recadrage 79, 153),
  `problemes-codex.md` §1 mis à jour, test de cache `the_sid_greeting_...`
  corrigé (assertions 511×61 / 503×53, 3 lignes EN / 2 FR, `advance()` vrai).

## Vérifié

- `cargo test --locked -p reborn-app loading::intro::quest_reply` : 6 passés,
  1 ignoré (capture).
- `the_sid_greeting_widget_loads_from_the_cache` (cache privé, écran X) : OK.
- Captures hors dépôt (target ignoré) :
  - `target/captures/sid-reponse-en-1914-v2.png` (EN, 1914 × 1048) ;
  - `target/captures/sid-reponse-fr-1914.png` (FR, 1914 × 1048) ;
  - `target/captures/sid-reponse-en-1280x720.png` (EN, 1280 × 720).
- Comparaison EN 1914 × 1048 : lignes de texte **313..346 / 357..390 /
  401..427** identiques à la référence ; bord blanc mesuré 223..514 px
  (bord intérieur des modules) pour un cadre code 132..322 u = 216..527 px.
  Le haut visible reste ~7 px sous le blanc de la référence (les modules 58/60
  ont une bordure translucide en retrait du cadre) ; le bas ~14 px plus haut.
  La bulle n'est plus 5 % trop étroite ; la queue est rattachée.

## Sourcé / incertain

- **Sourcé** : `00619f8c` (ancre centrale, marge 30, hauteur = extrémités ou
  texte + 60, clamp écran), `0053f6d8` (nombre de lignes), `0078f380/350`
  (23/4), `00790168` (espaces), `24_004` frames 70/71/363, `28_002`
  frames 58/59/60, `26_003` frame 8, `1_000` (avances), clés `.LANG`.
- **Mesuré** : centre 227 u, cadre 132..322 u, `k` par le remplissage 488 u,
  queue à `center − 50`, plafond −75, 190 u (calibrage hauteur de ligne 27).
- **Non établi (U040)** : l'appelant exact de `00619f8c` pour la réplique et
  l'ancre qu'il passe (la clé `TutorialsTutorial_Quest_QuestGiver` n'est citée
  par aucune fonction du dump) ; le choix 27 vs 23 reste une calibration sur
  la capture.
- **Écarts visibles restants, hors périmètre** : le disque vide (module 154 de
  la frame 60) est encore peint alors que la référence n'en montre pas
  (`research/223` §6-7, U) ; le portrait (frame 8) s'affiche en carré arrondi
  sans le bras, la référence montre l'anneau circulaire et le bras (point
  « Manny et Sid »).
- **Question ouverte** : en FR (2 lignes), la bulle est plus courte et son
  haut reste ~27 u sous celui de la référence EN ; le propriétaire compare
  peut-être le FR au recadrage EN. À trancher (aligner le haut ou garder le
  centrage source).

## Commande de lancement

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
