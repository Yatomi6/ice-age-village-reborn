# 223 — Réplique de Sid : clic sur la bulle, flèche orange, position (lot `quete-clic-bulle-fleche`)

1. **Clic sur la bulle pendant la réplique** : `0071f160` est le callback de clic de la bulle (`0071eae8` l'appelle) ; il joue `006c89b0(gestionnaire, +0x344, 1, 0)` puis `0071eae8` ouvre P24 — son garde est `+0x344 != -1 && *(char*)(p+0x2a7) == 0`, **aucune** condition sur la réplique. Comme le relâchement de la réplique (`0072a8ac`/`0049c398`) valide sans test de coordonnées, le même relâchement **referme la réplique et ouvre P24** quand il tombe sur la bulle. `hud.rs::release_at` : la réplique s'avance puis, si le point est dans `quest_rect` (`quest::inside`), le clic poursuit vers `clicked_panel_phase` → `show_quest` ; ailleurs, il reste consommé. research/193 (« la réplique n'ouvre pas P24 ») est corrigé sur ce point.
2. **La flèche (tranchée par le propriétaire)** : c'est la **même flèche orange** que
   le tutoriel pose quand il demande de cliquer sur l'habitat du paresseux pour lui
   trouver un ami : la flèche de pointage du HUD P0, `POINTERS` = animations **50/52**
   de la planche des boutons P0 (`rows[79][5]`, `01673110`, research/79). `hud.rs` :
   `draw_quest_pointer` la pose par la **même** mécanique que `draw_consigne`
   (`Timeline` + `pose.placement` sur le point désigné), point désigné =
   `quest_pointer_target(bulle)` = centre horizontal, `QUEST_POINTER_TIP_RATIO = 0,70`
   de la hauteur (mesure : bulle 454..661, flèche 454..599 -> 599 = 454 + 0,70 × 207).
   Test déterministe : `fleche_de_quete_tests::la_pointe_de_la_fleche_orange_tombe_dans_la_bulle`.
   L'ancienne flèche `28_000`, animation 0 (`UI+0x1758`) est **verte** — ce n'est pas la flèche de ce moment (le propriétaire la voyait « qui n'a rien à faire là »). `draw_widget` ne peint plus la flèche verte (`let _ = (arrow_row, &self.arrow)`), `draw_quest_arrow`, `quest_arrow_origin` et `QUEST_ARROW_TIP_RATIO` (mesure ± 8 px devenue sans objet) sont supprimés, ainsi que leur test.
3. **Position de la fenêtre** : la mesure de la capture donnait déjà cadre y 50..439 et bleu intérieur 84..411 sur 662 de haut ; le propriétaire la trouvait « mal positionnée, elle doit être au-dessus ». `intro.rs` : `QUEST_REPLY_CENTER_Y = 239` (centre mesuré, unité 640) n'est appliqué **qu'à la réplique de quête** (`draw_quest_reply` -> `draw_widget_at(..., Some(239))`) ; `draw_widget` (file du premier dialogue, P55 plein écran) et la file du second gardent l'ancrage de la ligne du widget (`rows[2]` / `rows[7]`), car déplacer `center` pour tous avait décalé **tous** les dialogues. Le bornage `clamp(half + margin, 640 - half - margin)` est conservé.
4. **Non cassé** : P24 hors réplique, panneau 0xb, barre du HUD, pan `guide_to_habitat`, marche après la réplique, achat du bébé (seuls `release_at` (bloc réplique), `draw_widget` (bloc flèche, centre vertical) et le retrait de l'appel de flèche dans `hud.rs::draw` changent). `cargo test --locked -p reborn-app quest` : 15 passés, 0 échec.
5. **Reste** : un test déterministe « clic sur la bulle pendant la réplique ouvre P24 » à écrire dans un lot suivant, et la vérification à l'écran.

## 6. Retours du propriétaire du 31 décembre (corrections)
1. **Un clic hors de la bulle ne referme plus la réplique** : `hud.rs::release_at` absorbe le
   clic (`return true`) sans appeler `dialogue.advance()` tant que le point n'est pas dans
   `quest_rect` ; seul le clic sur la bulle referme la réplique **et** ouvre P24
   (`0071f160`). Le relâchement de la réplique ne valide donc plus « sans test de
   coordonnées » dans ce cas : c'est la demande du propriétaire (le clic doit viser la bulle).
2. **La flèche verte est rendue aux dialogues normaux** : `intro.rs::draw_widget_at` peint de
   nouveau `28_000` animation 0 (`UI+0x1758`, `00619f8c`, Y du bas de bulle + 46) quand
   `center_y` est nul ; la réplique de quête (`draw_quest_reply`) est le seul cas qui ne la
   porte pas et affiche la flèche orange du pointage.
3. **Le disque vide de la frame 60 (place de la flèche verte)** : `00619f8c` dessine
   `/28` index 2 frames 58 (haut 53), 59 (milieu 29 étiré), **60 (bas 61, « avec disque »,
   research/78)**. La capture de référence du 30 décembre ne montre **aucun** disque :
   le bas de la bulle y est un simple bord blanc (vérifié sur
   `screenshot-2026-12-30_21-10-22-waydroid.png`, zone 600..1100 × 280..460). Aucune frame
   de bas de bulle **sans disque** n'est identifiée à ce jour : les seules candidates de
   même largeur (511) sont `28_002` frames **67** et **68** (`y=-55, 511 × 111`, même
   premier module `FillRect` 488 × 83 que la 60) — à contrôler avant de changer la frame
   peinte. Rien n'a été changé : `UNKNOWNS` (voir la réponse du lot).

## 7. Retours du propriétaire (capture du 31 décembre de notre client)
1. **Le disque du bas de bulle** : `28_002` frame 60 porte le module **154** (`Image 61 × 61`
   à `(648, 345)` de la planche) placé en `fmodule x = 195, y = 0`, c'est-à-dire la
   « place pour une flèche verte » du coin bas-droit. La capture de référence du 30 décembre
   (`screenshot-2026-12-30_21-10-22-waydroid.png`, panneau 380..1320 × 30..460) montre un
   panneau arrondi **sans** ce disque : bord blanc continu, nuages aux deux coins hauts.
   Les frames de même largeur qui contiennent le module 154 sont **60, 67 et 68** ; celles
   qui portent le coin bas (module 71) **sans** le disque sont **26** (518 × 113), **69** et
   **70** (543 × 102) — d'autres largeurs, donc d'autres bulles. Aucune frame de bas de
   bulle 511 × 61 sans disque n'est identifiée → **U (à ajouter), rien n'est changé**.
2. **La flèche orange est au-dessus de la bulle de quête** : `quest_pointer_target` désigne
   le centre du **bord haut** de la bulle (`anchor.y`), comme le pointeur du tutoriel
   au-dessus de l'habitat. `QUEST_POINTER_TIP_RATIO` (0,70, mesure qui mettait la flèche
   **dans** la bulle) est supprimé ; test renommé
   `la_pointe_de_la_fleche_orange_tombe_sur_le_bord_haut_de_la_bulle`.
3. **Le portrait de Sid est à côté de sa fenêtre** : `draw_widget_at` place le portrait
   (`26_003` frame 8) à gauche de la bulle, bord droit sur le bord gauche de la bulle
   (`anchor.x − 255 × HD`, `bounds.x` de la frame 58), centré verticalement sur elle —
   mesure de la capture de référence : portrait 22..399 × 66..375, panneau 400..1299 ×
   50..439. Les autres dialogues gardent l'ancrage des lignes du widget.

## 8. Agencement de la réplique mesuré sur l'original (capture du 31 décembre, 1914 × 1048)
Mesures par balayage de pixels (`magick -crop ... txt:-`) sur la capture de l'original :
- **Bulle** (bleu `#29ACFF`) : x **501..1335**, y **233..512** -> centre **(0,480 · w ; 0,355 · 640
  = 227)**, largeur **509** en unité 640, hauteur **170**.
- **Portrait** (anneau blanc) : x **99..377** -> centre **0,124 · w**, diamètre **170-173**
  (frame 8 de `26_003`, 173 × 176) ; centre vertical ≈ **0,372 · 640 = 238**.
- **Flèche orange** : x 923..1042, y **610..713** (pointe en bas) ; la bulle de quête est
  juste derrière (son bord haut ≈ 690) : la flèche se pose **au-dessus**, pointe ~12 unités
  dans le bord haut -> `quest_pointer_target` = centre du bord haut de la bulle de quête.
- **Conséquence** : la réplique de quête n'est **pas** peinte à l'ancrage des lignes de
  `19_055` (bulle (622, 541), portrait (143, 503) = bas-gauche) ni à l'échelle `HD` 1,33 :
  elle est peinte à l'**échelle 1,0** de la référence 640 (bulle 511 = 509 mesuré, anneau
  173 = 170 mesuré) et **centrée** comme sur la capture. `intro.rs::draw_widget_at` :
  `quete` porte `k = 1.0`, `anchor.x = 0,480 · w`, portrait centré en `(0,124 · w ;
  0,372 · 640)` et bloc de texte centré sur la bulle. Les autres dialogues gardent `HD`,
  l'ancrage des lignes et leur flèche verte.

## 9. Taille du panneau et non-superposition de la flèche (retour du propriétaire, 31 décembre)
- **Taille** : la largeur du panneau suit la **largeur de l'écran** (0,436 · w, mesure de
  l'original : bleu 501..1335 sur 1914). `k = 0,436 · w / 511` remplace la constante 1,0 :
  sur un écran 16:9 (w = 1138 unités) le panneau mesure 496 unités (0,436 de la largeur)
  au lieu de 511 (0,449) auparavant, et il reste proportionné sur tout rapport d'aspect.
  La hauteur reste pilotée par le bloc de texte (`00619f8c`), donc par le nombre de lignes
  de la langue — d'où un panneau plus court en français qu'en anglais.
- **Superposition de la flèche orange** : l'écart ne vient pas du panneau mais de la
  **scène** — la bulle de quête de notre village (`village.rs`, hors de ce lot) est plus
  haute (≈ 299 unités) que sur la capture de l'original (bulle 690..824 px = 421..503).
  Le panneau reçoit donc une **limite basse** : `max_bottom = haut de la bulle − 63
  (hauteur de la flèche, 103 px mesurés) − 45 (jour mesuré entre panneau et flèche)`, et
  `intro.rs` borne son centre par `min(max_bottom − demi-hauteur, QUEST_REPLY_CENTER_Y)`.
  Sur la géométrie de l'original la borne ne mord pas ; dans notre scène elle remonte le
  panneau au-dessus de la flèche. À reprendre quand la position de la bulle de quête de la
  scène sera alignée sur l'original.

## 10. Diagnostic du propriétaire : la caméra ne lève pas Sid (fichier hors lot)
Le propriétaire a raison : « dans l'original, avec le zoom, on voit Sid en bas de la
fenêtre, pas en son centre ». Source : **`00499958`**, l'ancre de caméra reçoit
`(x, y − (DAT_0198695c >> 2) / échelle)` avec `DAT_0198695c >> 2 = 160` —
`quest::FOCUS_LIFT = 640 >> 2` (quest.rs). La projection étant
`écran = (monde − centre) × zoom + 320`, un centre 160/zoom au-dessus de l'acteur le pose
**toujours 160 unités sous le milieu**, soit `y = 480` sur 640 (0,75 de la hauteur) — le bas
de l'écran, comme sur la capture de l'original (bulle de quête 690..824 px de 1048 =
421..503 unités).

Dans notre client, cette ancre n'est **jamais posée** en production :
`village.rs::focus_story_actor` lit `self.passage.last_zoom` et
`focus_anchor` rend `None` quand il est nul ; or `Passage::begin` — qui arme `last_zoom` à
1,0 (`003c9e58`) — n'est appelé **que dans les tests** (`village.rs:2307`, `2883`, `2885`,
`quest.rs:1162`) : `self.start` reste `None`, `sample` rend `None`, `focus_story_actor`
sort par le `return` de garde. La vue reste donc centrée sur le point de l'acteur → l'acteur
au milieu (≈ 320) au lieu de 480, la bulle de quête à ≈ 299 au lieu de 421, et le panneau de
dialogue qui la recouvre.

**Correctif attendu (lot `village.rs`, interdit ici)** : armer `Passage::begin` à l'entrée du
niveau 2, et re-projeter l'ancre à chaque image avec l'échelle courante (le lift est
`160 / zoom`, il glisse quand le zoom passe de 1 à 2,2). La limite basse ajoutée au panneau
(§9) tombera alors d'elle-même et l'agencement de l'original sera retrouvé.

### 10.1 Correction du 31 décembre (hud.rs) — l'ancre attend que le zoom soit établi
Le paragraphe 10 se trompait sur un point : `Passage::begin` **est** appelé en production
(`loading.rs:384`, la fermeture de la dernière réplique P55). Le vrai défaut est l'**ordre** :
`hud.rs` appelait `scene.focus_story_actor(actor)` dès que l'acteur du second dialogue était
connu, c'est-à-dire **avant** `begin` : `last_zoom` valait alors `None`, `focus_anchor`
rendait `None` et l'ancre n'était jamais posée (la vue restait centrée sur l'acteur, ≈ 320,
au lieu de 480). `focused_actor` étant ensuite armé, l'appel n'était plus refait.

Correctif (fichier autorisé, `hud.rs`) : l'ancre n'est posée qu'une fois le zoom du passage
**établi** — `scene.passage.sample(now)` rend son `hud` quand `WAIT + MOVE` sont écoulés
(échelle 2,2). L'ancre vaut alors `y − 160 / 2,2`, soit l'acteur à `y = 480 / 640` en bas de
l'écran, comme sur la capture de l'original.

## 11. Correction du 1er janvier 2027 (lot `sid-dialogue-haut`)

- **Position** : la capture 1305 × 662 est un recadrage (décalage 79, 153) de
  la capture complète 1914 × 1048 ; le centre mesuré est **227 u** (cadre
  blanc 216..528 px), pas 239. Les boîtes §8/§9 sont à relire avec cette
  unité : blanc `483..1354 × 216..528`, bleu `500..1336 × 230..514`, texte
  `608..1232 × 313..427`, centre x 560,8 u = 0,480·w.
- **Largeur** : le bleu mesuré (836 px = 510 u) est le remplissage
  (`FillRect` 488 u de la frame 58/60) ; le cadre fait 511 u à k = 1,0435.
  `k = 0,436·w / 511` rétrécissait la bulle de 4,7 % (795 px au lieu de
  838 px) ; le client utilise `0,436·w / 488`.
- **Hauteur** : `00619f8c` dimensionne la bulle à
  `text_height = 10 + 23·L + 4·(L−1)` (L lignes comptées, marge 30). Pour le
  texte anglais de 3 lignes, la valeur littérale (L = 4) donne 174 u, alors
  que le cadre mesuré fait **190 u** (132..322 u) : l'écart de 16 u vaut
  `4 × L`. En prenant la hauteur de ligne 27 (23 + 4) comme terme de hauteur,
  la règle donne `10 + 27×4 + 4×3 = 130`, soit 190 u avec les 2 × 30 u de
  marge. Le client retient cette valeur, vérifiée par capture (lignes de
  texte 313..346 / 357..390 / 401..427 px identiques à la référence).
- **Plafond bas** : la flèche orange (frame 71 de `24_004`, animation 52,
  79 u de haut) a son sommet à `haut bulle − 30 u` (369 u pour 399 u) et son
  bord inférieur dans la bulle ; le panneau s'arrête à 322 u, soit 45 u de
  jour. Le plafond est donc `haut bulle − 75 u`, et non `− 63 − 45 = −108`
  (qui remontait le panneau de ~23 u de trop).
- **Queue** : frame 363 de `24_004` (57 × 40 u, x −57..0) attachée au bord
  gauche du cadre (`anchor.x − 255`) et centrée ~50 u au-dessus du centre
  (`center − 50`), et non à `rows[3]` (286, 550).
- **Reste ouvert** : le disque vide (module 154 de la frame 60) est toujours
  peint par le client alors que la référence n'en montre pas (§6, §7) ;
  l'anneau/la pose du portrait diffèrent aussi de la référence (point
  « Manny et Sid » hors de ce lot).
