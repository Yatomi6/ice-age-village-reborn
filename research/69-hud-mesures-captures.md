# 69 — C29 : mesures exactes du HUD original sur les captures

Tâche C29 (FreeBuff, 27 décembre 2026), **documentaire, sans Ghidra et sans
code Rust**. Source des pixels : 28 PNG locaux hors dépôt
`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (lecture
seule). Sorties brutes, recadrages et script local :
`/home/yatomi/tmp/c29/` (hors dépôt). Captures du client actuel comparées :
`/home/yatomi/tmp/c20/apres.png`, `apres938.png`,
`/home/yatomi/tmp/c22/hud-1280x720.png`, `hud-938x522.png`,
`/home/yatomi/tmp/c25/village.png`. Code lu :
`crates/reborn-app/src/ui_hud.rs`, `scene_ui.rs`, `main.rs`.

**Règles suivies** : aucun libellé `.LANG` rendu n'est recopié ici (seuls les
noms de clés sont cités) ; aucune image, capture, empreinte ou sauvegarde
n'est dans Git ; toute valeur porte sa provenance (capture + boîte),
sa méthode et sa confiance (**élevée**, **M** moyenne, **B** basse).
Sauf mention contraire, les coordonnées sont en **pixels de la capture
1168×730**, origine en haut à gauche, bord noir 2 px sur les côtés/bas.

## 1. Captures retenues

| # | Capture locale | Résolution | État HUD observé | Rôle |
|---|---|---|---|---|
| 1 | `..._22-03-58...` | 1168×730 | village hiver, neige ; HUD de base : barre haute complète, bouton quête + badge, bouton outils, cercle plein écran ; **ni tiroir gauche ni colonne droite** | référence de base |
| 5 | `..._22-04-52...` | 1168×730 | village hiver ; **colonne d'actions droite ouverte** (5 entrées) ; mêmes éléments bas et barre haute | mesure de la colonne droite |
| 3 | `..._22-04-38...` | 1168×730 | village hiver ; **tiroir gauche ouvert** (6 tuiles visibles) ; le bouton quête bas recouvre le bas du tiroir | mesure du tiroir gauche |
| 2 | `..._22-04-17...` | 1168×730 | popup contexte bâtiment : boutons bas et colonne droite absents ; tuile bleue + badge en haut à gauche ; plein écran visible | variante popup (M) |
| 26 | `..._22-10-03...` | 1168×730 | village jungle + popup contexte jeu : même variante que #2 | confirme la variante popup, biome jungle |
| 21 | `..._22-08-04...` | **1140×260, sRGB 16 bits** | **anomalie** : composite de plusieurs vues village réduites (tuile gauche = village entier, moitiés droites = recadrages) | non mesurable à 1168×730 ; confirme la structure et les pastilles monde |

Notes : #4, #22, #23, #24 sont des dialogues/quêtes, #6–#19 des panneaux,
#20/#25 des chargements, #27 mini-jeu, #28 carte : ils ne montrent pas le
HUD village. La capture #21 ne fait pas 1168×730 (contrairement à
`docs/design/inventaire-captures.md`) : à signaler à l'inventaire R12.

## 2. Boîtes pixel des éléments visibles (capture 1168×730)

Méthodes : boîtes par seuil de couleur dominante (flood fill ou bbox dans une
ROI), bords blancs/bruns par balayage de lignes/colonnes, recadrages agrandis
comparés (`/home/yatomi/tmp/c29/crops/`). Confiance **élevée** = bord net et
couleur distincte ; **M** = bord souple, ombre ou recouvrement ; **B** =
élément de scène ou masqué.

### 2.1 Barre haute et pieds (capture #1, identique sur #2/#3/#5/#26 sauf badge/monnaie)

| Élément (clé / rôle C19) | x | y | w | h | Centre | Couleur dominante | Méthode / confiance |
|---|---|---|---|---|---|---|---|
| Barre haute (plaque blanche) | 46 | 0 | 1006 | 62 | 549,31 | blanc `#fcfcfc` / `#e5f5fd` | bord blanc, haut coupé à y=0 — élevée |
| Étoile niveau (fiche 16/12 ?) | 40 | 1 | 57 | 54 | 68.5,28 | bleu `#16cafd`/`#32a9f5` | contour blanc/bleu souple — M ±3 |
| Plaque nom (`MessageHUD_Name`, fiche 10) | 56 | 12 | 241 | 36 | 176.5,30 | `#32a9f5` (segment gauche `#026596` x≈56–185) | balayage — élevée (boîte) ; deux tons M/B |
| VIP (`VIP_Title_VIP`, fiche 12/16 ?) | 320 | 5 | 175 | 51 | 407.5,30.5 | or `#edc24a`→`#d6a90d` | couronne + barre — élevée |
| Avatar (bouton 55e1c8) | 494 | 0 | 135 | 83 | 561.5,41.5 | anneau blanc, portraits | cercle tronqué en haut (y<0) — M |
| Badge sous avatar (nombre, rôle à confirmer) | 507 | 77 | 118 | 40 | 566,97 | bleu `#3ea1e3`, bord blanc | fond mesuré (512,82,107,30) — élevée ; rôle B |
| Plaque pièces | 662 | 12 | 151 | 36 | 737.5,30 | dégradé bleu | élevée |
| Bouton `+` pièces (bouton 6/11 M) | 811 | 12 | 37 | 37 | 829.5,30.5 | vert | élevée |
| Plaque glands | 879 | 12 | 132 | 36 | 945,30 | dégradé bleu | élevée |
| Bouton `+` glands (bouton 6/11 M) | 1010 | 12 | 37 | 37 | 1028.5,30.5 | vert | élevée |
| Bouton menu supérieur (`MessageHUD_Tools_Menu` ? i=91) | 1093 | 6 | 66 | 58 | 1126,35 | vert, bord blanc | vert mesuré (1096,9,62,52) — élevée |
| Bouton quête bas (`MessageHUD_Quest`, fiche 58) | 16 | 608 | 114 | 115 | 73,665.5 | orange `#ff8612`, bord blanc | intérieur orange (24,618,98,98) ; bord M ±3 |
| Badge quête (fiche 56 `59a65c`, M) | 86 | 604 | 62 | 62 | 117,635 | bleu `#2296c9`, anneau blanc | disque (93,611,48,48) — élevée |
| Bouton outils bas (`MessageHUD_Tools`, fiche 82) | 1036 | 608 | 117 | 115 | 1094.5,665.5 | bleu `#2296c9`, bord blanc | intérieur (1044,618,100,96) — élevée |
| Cercle plein écran | 1088 | 595 | 53 | 52 | 1114.5,621 | gris `#55585b` | seuil gris — élevée |
| Pastille de collecte (derrière le bouton quête) | ~130 | ~680 | ~45 | ~45 | ~152,702 | or | visible x=130–147,y=682–717 seulement — M/B |
| Pied XP | — | — | — | — | — | — | **non visible** sur #1/#3/#5/#26/#21 ; absent aussi sur #2 |

Ordre de dessin observé : scène → barre haute et ses plaques/boutons →
avatar (par-dessus la barre) → badge sous avatar → pastilles monde →
boutons bas quête/outils → badge quête → cercle plein écran **par-dessus**
le coin haut-droit du bouton outils → popup/tiroirs par-dessus le reste.
Le segment sombre `#026596` de la plaque nom est à gauche (x≈56–185) et le
segment clair `#32a9f5` à droite : cause non établie (ombre du badge étoile
ou fond double) — M/B, à trancher.

### 2.2 Colonne d'actions droite (capture #5, ouverte)

Panneau bleu clair à bord blanc, collé au bord droit, s'étend du haut de
la barre jusqu'en bas (bas masqué par le bouton outils) :

- panneau : **(1038, 108, 112, 615)** (bord blanc mesuré x=1040–1147, haut
  y=109–114) — **M** pour le bas masqué.
- 5 entrées (icône + libellé), x≈1055–1135 :

| Entrée (ordre visuel) | Clé `MessageHUD_Tools_*` (C19) | Boîte icône (x,y,w,h) | Libellé y | Boîte cellule (M) | Centre | Couleur dominante |
|---|---|---|---|---|---|---|
| 1 | `_Shop` (i=90) | 1066,127,58,60 | 192–201 | 1055,127,80,75 | 1095,164.5 | or `#f4cc49` |
| 2 | `_Breeding` (i=86) | 1058,227,71,58 | 292–301 | 1055,227,80,75 | 1095,264.5 | brun/ocre |
| 3 | `_Collection` (i=84) | 1060,328,68,57 | 391–400 | 1055,328,80,71 | 1095,363.5 | brun/bleu |
| 4 | `_Social` (i=100) | 1055,414,72,77 | 499–508 | 1055,414,80,85 | 1095,456.5 | brun/bleu |
| 5 | `_Menu` (i=98) | 1060,532,76,50 | ~584–593 (M) | 1055,521,80,73 | 1095,557.5 | gris bleuté |

Dans la capture #5, le cercle plein écran (1088,595,53,52) recouvre le bas
de la colonne et le haut du bouton outils, exactement comme dans #1.
Les autres éléments (barre haute, boutons bas) sont aux mêmes coordonnées
qu'en #1 (vérifié : badge/compteurs identiques à ±1 px).

### 2.3 Tiroir gauche / filtres (capture #3, ouvert)

Panneau vertical orange à bord blanc, du haut au bas de l'écran à gauche :

- panneau : **(21, 10, 110, 713)** (intérieur orange x=29–122, y=20–715 ;
  bord blanc à x≈21 et x≈130) — **M** pour l'arrondi haut/bas.
- contenu : **6 tuiles visibles** (x≈29–120, bord blanc/bleu), alors que
  `docs/design/inventaire-captures.md` en compte 5. Filtre ou
  catégories : rôle exact non établi — M/B.

| Tuile | y | h | Centre y | Remarque |
|---|---|---|---|---|
| 1 (icône unique, même visuel que la tuile haut-gauche de #2/#26) | 28 | 81 | 68.5 | — |
| 2 | 124 | 80 | 164 | — |
| 3 | 221 | 77 | 259.5 | — |
| 4 | 333 | 64 | 365 | — |
| 5 | 414 | 99 | 463.5 | — |
| 6 | 517 | 97 | 565.5 | bas recouvert par le bouton quête (y≥608) |

Le bouton quête (`MessageHUD_Quest`) et son badge sont aux mêmes
coordonnées qu'en #1 et **recouvrent** le bas du tiroir ; le bouton outils
et le cercle plein écran sont aussi aux mêmes coordonnées qu'en #1.

### 2.4 Variante popup contexte (captures #2 et #26)

- Boutons bas quête/outils **absents** ; colonne droite absente.
- Une tuile bleu clair à bord blanc, avec un badge bleu, apparaît en haut
  à gauche sous la barre haute : **(8, 80, 114, 112)**, badge
  **(78, 150, 50, 50)**, centre (103,175) — **M** (icône/badge, bord
  souple). Même visuel que la tuile 1 du tiroir #3 : rôle à confirmer (M/B).
- Cercle plein écran présent aux mêmes coordonnées (1087,595,54,54).
- #26 : carte popup contexte au centre-droit, approx x≈392–727,
  y≈350–675 (**M/B**, fond blanc/bleu et neige) ; elle n'est pas un élément
  du HUD P=0 (panneau de contexte distinct).

### 2.5 Capture #21 (anomalie)

`1140×260`, sRGB **16 bits**, 3 canaux : ce n'est pas une capture 1168×730
mais un assemblage : moitié gauche = village neige complet réduit (~0,49×)
avec le même HUD (étoile, nom, VIP, avatar + badge, pièces/glands, `+`,
menu, bouton quête + badge, bouton outils + cercle plein écran) ; moitié
droite = deux recadrages empilés (colonne d'actions + haut de barre).
Elle **confirme** la constance de la structure et la présence de
**plusieurs pastilles de collecte** (pièces or) au-dessus des bâtiments
dans la scène (monde, positions variables, non mesurables comme HUD fixe) —
**M**. Elle ne doit pas servir de référence pixel 1168×730.

## 3. Coordonnées normalisées et report logique

Formules (simple homothétie, aucune autre constante inventée) :
- pourcentage : `u = x/1168·100`, `v = y/730·100` ;
- 938×522 : `x' = x·938/1168 (= x·0,80308)`, `y' = y·522/730 (= y·0,71507)` ;
- 1280×720 : `x' = x·1280/1168 (= x·1,09589)`, `y' = y·720/730 (= y·0,98630)`.

Ce report est une mise à l'échelle géométrique de la capture ; il ne prouve
pas la projection interne du moteur (largeur/hauteur logiques différentes
dans C19).

| Élément | %x | %y | %w | %h | 938×522 (x,y,w,h) | 1280×720 (x,y,w,h) |
|---|---|---|---|---|---|---|
| Barre haute | 3.94 | 0.00 | 86.13 | 8.49 | 37,0,808,44 | 50,0,1102,61 |
| Étoile niveau | 3.42 | 0.14 | 4.88 | 7.40 | 32,1,46,39 | 44,1,62,53 |
| Plaque nom | 4.79 | 1.64 | 20.63 | 4.93 | 45,9,194,26 | 61,12,264,36 |
| VIP | 27.40 | 0.68 | 14.98 | 6.99 | 257,4,141,36 | 351,5,192,50 |
| Avatar | 42.29 | 0.00 | 11.56 | 11.37 | 397,0,108,59 | 541,0,148,82 |
| Badge avatar | 43.41 | 10.55 | 10.10 | 5.48 | 407,55,95,29 | 556,76,129,39 |
| Plaque pièces | 56.68 | 1.64 | 12.93 | 4.93 | 532,9,121,26 | 725,12,165,36 |
| `+` pièces | 69.43 | 1.64 | 3.17 | 5.07 | 651,9,30,26 | 889,12,41,36 |
| Plaque glands | 75.26 | 1.64 | 11.30 | 4.93 | 706,9,106,26 | 963,12,145,36 |
| `+` glands | 86.47 | 1.64 | 3.17 | 5.07 | 811,9,30,26 | 1107,12,41,36 |
| Menu haut | 93.58 | 0.82 | 5.65 | 7.95 | 878,4,53,41 | 1198,6,72,57 |
| Bouton quête (cadre) | 1.37 | 83.29 | 9.76 | 15.75 | 13,435,92,82 | 18,600,125,113 |
| Badge quête | 7.36 | 82.74 | 5.31 | 8.49 | 69,432,50,44 | 94,596,68,61 |
| Bouton outils (cadre) | 88.70 | 83.29 | 10.02 | 15.75 | 832,435,94,82 | 1135,600,128,113 |
| Cercle plein écran | 93.15 | 81.51 | 4.54 | 7.12 | 874,425,43,37 | 1192,587,58,51 |
| Panneau actions (droite) | 88.87 | 14.79 | 9.59 | 84.25 | 834,77,90,440 | 1138,107,123,607 |
| Action 1 (cellule) | 90.33 | 17.40 | 6.85 | 10.27 | 847,91,64,54 | 1156,125,88,74 |
| Action 2 | 90.33 | 31.10 | 6.85 | 10.27 | 847,162,64,54 | 1156,224,88,74 |
| Action 3 | 90.33 | 44.93 | 6.85 | 9.73 | 847,235,64,51 | 1156,324,88,70 |
| Action 4 | 90.33 | 56.71 | 6.85 | 11.64 | 847,296,64,61 | 1156,408,88,84 |
| Action 5 | 90.33 | 71.37 | 6.85 | 10.00 | 847,373,64,52 | 1156,514,88,72 |
| Tiroir gauche (panneau) | 1.80 | 1.37 | 9.42 | 97.67 | 17,7,88,510 | 23,10,121,703 |
| Tuiles tiroir 1→6 (y) | 2.48 | 3.84 / 16.99 / 30.27 / 45.62 / 56.71 / 70.82 | 7.88 | 11.10 / 10.96 / 10.55 / 8.77 / 13.56 / 13.29 | 23,20..69 | 32,28..96 |
| Tuile popup haut-gauche | 0.68 | 10.96 | 9.76 | 15.34 | 6,57,92,80 | 9,79,125,110 |

## 4. Écarts avec le HUD actuel du client

Référence code : `crates/reborn-app/src/ui_hud.rs` (`HudLayout::new` l. 38–92,
`draw_hud` l. 282–667), `scene_ui.rs` (`HUD_ACTIONS` l. 111–117,
`layout(Village)` l. 126–160), `main.rs` (appel `draw_hud` l. 4658,
`HudLayout::new(938,522)` l. 3574). Valeurs actuelles recalculées à
1168×730 à partir des pourcentages de `HudLayout::new`.

| Élément | Mesuré (#1/#3/#5) | Actuel (`ui_hud.rs`) | Écart |
|---|---|---|---|
| Barre haute | (46,0,1006,62), blanc/bleu, arrondis bas | `top_bar` l. 73 (3%,0,88%,10.2%) = (35,0,1028,74) + `skin.bar` + `panel` | x/w/h différents ; pas de vérification du sprite |
| Étoile niveau | étoile bleue à 5 branches (40,1,57,54) | `level` l. 74 (3.8%,0.4%,4.2%,7%) = (44,3,49,51) + `skin.badge` | taille/position proches mais forme étoile non codée ; `skin.badge` à vérifier |
| Plaque nom | (56,12,241,36), deux tons | `player_name` l. 75 (8.4%,0.9%,20.8%,6.3%) = (98,7,243,46) | **décalée de +42 px en x**, plus haute ; le texte est dessiné en `Align::Center` |
| VIP | couronne + barre or (320,5,175,51) | `vip` l. 76 (29.8%,0.8%,13.2%,8.5%) = (348,6,154,62) | **décalé de +28 px**, plus étroit/haut ; `surface` unie à la place du sprite |
| Avatar | cercle diam. 135 tronqué en haut, portrait | `avatar` l. 77 (43.6%,0%,9.1%,10.8%) = (509,0,106,79), cercles dessinés | **trop petit (106 vs 135)** ; pas de portrait/sprite |
| Badge sous avatar | (507,77,118,40) bleu + nombre | **absent** de `HudLayout` | **manquant** |
| Plaques pièces/glands | (662,12,151,36) et (879,12,132,36) | `coins` l. 78 = (621,8,189,50) ; `acorns` l. 80 = (827,8,188,50) | **décalées** (−41 px / −52 px), trop larges/hautes ; texte en `pen(0.68)` |
| Boutons `+` | cercles verts 37×37 à (811,12) et (1010,12) | `coins_plus` l. 79 = (771,6,55,62) ; `acorns_plus` l. 81 = (981,6,55,62), `+` dessiné en 2 traits | **décalés** (−40/−29 px), trop grands, forme carrée/`button` |
| Menu haut | carré vert arrondi (1093,6,66,58) avec icône propre | `menu` l. 82 (93%,0.8%,5.8%,8.5%) = (1086,6,68,62) | position proche ; **icône différente** (3 lignes dessinées l. 428–440 vs sprite) |
| Bouton quête bas | (16,608,114,115) forme pentagone, icône `!`, badge (86,604,62,62) | `goals` l. 83 = (19,613,119,96) ; `goals_badge` l. 84 = (100,599,51,45) | **hausse/forme** : cadre mesuré 115 de haut vs 96 ; badge **décalé (+14 px x, −5 px y)** et plus petit (45 vs 62) ; icône absente (texte seul) |
| Bouton outils bas | (1036,608,117,115) pentagone bleu, icône patte | `stuff` l. 85 = (1030,613,119,96) | cadre plus bas/haut ; **icône/sprite** via `skin.button`, pas de patte dessinée |
| Cercle plein écran | cercle gris diam. 53 à (1088,595), **par-dessus** le bouton outils, centre (95.4%,85.1%) | `fullscreen` l. 90 = (1106,466,56,62), **carré** à `button()` dessiné après le pied XP (l. 619–666) | **position verticale très différente** (466 vs 595, ~129 px trop haut), **forme carrée vs cercle**, dessiné au-dessus de tout |
| Zoom ± | **non visibles** sur #1/#3/#5/#26 | `zoom_out` l. 88 = (1016,533,56,62), `zoom_in` l. 89 = (1080,533,56,62), toujours dessinés | **éléments en trop** (non observés ; C19 non attribués) |
| Pied XP | **non visible** | `footer` l. 91 = (164,702,841,13), barre bleue + remplissage vert + `%` l. 593–617, **toujours dessiné** | **élément en trop** (barre pleine largeur en bas) |
| Colonne d'actions droite | **fermée par défaut** (#1) ; ouverte = panneau à bord blanc (1038,108,112,615), 5 cellules de y≈127 à 594 espacées de ~100 px, icônes originales + libellés | `actions` l. 40–46, **toujours dessinées** à (1082,80,70,62), 5 cellules de 9% en 9% (y≈80→405), `tab()` + `action_icon()` (rectangles/ellipses colorés l. 175–246) | **visibilité/ordre** : colonne toujours ouverte et tassée en haut (y 80–405 vs 108–722) ; **pas de panneau** ni de libellés (sauf infobulle au survol) ; **sprites placeholders** au lieu des icônes |
| Tiroir gauche / filtres | ouvert dans #3 : panneau orange (21,10,110,713), 6 tuiles | **aucun module** ; `HUD_ACTIONS` et `draw_hud` ne gèrent pas le tiroir gauche | **manquant** |
| Variante popup | #2/#26 : boutons bas et colonne absents, tuile haut-gauche + badge | le HUD reste entièrement dessiné (`draw_hud` appelé même avec `panel_shown`/popup, l. 4656–4678) | **état non géré** (M) |
| Pastilles de collecte | pièces or au-dessus des bâtiments (monde) + une derrière le bouton quête | `MainCollectButton*` non dessinés par le HUD ; `collectible_hovered` existe côté scène | **à vérifier** (monde vs HUD) |
| Ordre de dessin | barre → avatar → badge → bas quête/outils → badge quête → plein écran par-dessus outils → tiroirs/popups | barre → avatar → monnaies/`+` → menu → quête/outils → actions → textes → badge quête → footer XP → zoom/plein écran | **ordre** : actions avant textes, footer et zoom/plein écran après tout ; plein écran pas au-dessus du bouton outils |
| Textes | libellés via clés (`MessageHUD_Quest`, `MessageHUD_Tools`, `MessageHUD_Tools_*`, `VIP_Title_VIP`, `MessageHUD_Name`) | mêmes clés + `VIP_Title_VIP` ; `GOALS_KEY`/`STUFF_KEY` l. 148–149 ; infobulle l. 489–518 | OK clés ; libellés des 5 actions absents du HUD dessiné |

## 5. Rapprochement avec C19 (`research/63-hud-code.md`)

| Élément mesuré | Fiche / branche C19 | Clé / ressource citée par C19 | Confiance du rapprochement |
|---|---|---|---|
| Plaque nom | fiche 10 (`59a844`, `5a9cb0`) | `MessageHUD_Name`, `0x51b` | élevée (position de la boîte M) |
| Étoile niveau | fiche 16 (`59a87c`) puis fiche 12 et nombre | `0x51b`, attribution B | B (niveau vs VIP non tranché) |
| Badge sous avatar | non attribué explicitement ; candidat fiche 16/12 (nombre) | — | B |
| Avatar et monnaies/deux `+` | `55e1c8`, `54313c`, boutons 6 et 11 | sprites à confirmer | M (boutons 6/11 candidats M) |
| Bouton menu haut | i=91 `MessageHUD_Tools_Menu` → P=12 (`0x0c`) | `0x51e` | élevée sur le callback (C21 §4), M sur le sprite |
| Badge de quêtes | fiche 56 (`59a65c`) | `0x51b` | M (association au badge M dans C19) |
| Bouton quête bas | fiche 58 (`59b140`) | `MessageHUD_Quest`, `0x51f` | élevée |
| Bouton outils bas | fiche 82 (`599cb0`) | `MessageHUD_Tools`, `0x51f` | élevée |
| Colonne d'actions (5) | fiches 84, 86, 90, 98, 100 (`619cb0`), clip fiche 57 | `MessageHUD_Tools_{Collection,Breeding,Shop,Menu,Social}`, `0x51d…0x51f` | élevée sur les clés/callbacks (C19/C21), M sur l'ordre icône↔clé |
| Tiroir droit / gauche | callbacks i=79 (bascule `UI+a27`, tiroir droit M) et i=52 (bascule `UI+a28`, tiroir gauche M) | — | M |
| Cercle plein écran | **non attribué** dans C19 (« zoom ±, plein écran, pied XP : non attribués ») | — | B (observé, jamais relié au code ARM64) |
| Zoom ± | non attribué / non observé | — | — |
| Pied XP | non attribué ; fiche 9/8 = XP (découpage + sprite 8) | `0x51b` | élevée sur fiche 9/8, **non localisée** en bas sur captures |
| Pastilles de collecte | `MainCollectButton*` (P=85/86, `597568`/`5ae1ac`), pas dans P=0 | `MainCollectButton*` | M/B (monde, pas HUD fixe) |

Aucune hypothèse ci-dessus n'est présentée comme un fait : les niveaux de
confiance reprennent ceux de C19/C21.

## 6. Ce que C27/C28 doivent trancher

1. **Correspondance icône ↔ clé** de la colonne droite (5 entrées) et
   **nombre exact de filtres** du tiroir gauche (6 tuiles visibles contre 5
   dans R12) ; rôle des 2 tuiles de portraits.
2. **Identité de l'étoile** (fiche 16/12 ?) et du **badge sous avatar**
   (nombre 10 sur #1, absent du code actuel) ; niveau vs VIP.
3. **Tiroirs** : mécanisme d'ouverture/fermeture (i=79 / i=52 M), états
   fermé (#1) / droit (#5) / gauche (#3), et traitement de la variante popup
   (#2/#26 : boutons bas masqués, tuile haut-gauche + badge).
4. **Ressources/sprites non appariées** : étoile, couronne VIP, avatar,
   badges, icônes des 5 actions, icônes patte/`!`, fonds de panneaux,
   cercle plein écran, pastilles de collecte. Aucun atlas HUD n'est relié
   par C19.
5. **Plein écran** (cercle gris en bas à droite, par-dessus le bouton
   outils) : non attribué dans C19 ; **zoom ±** et **pied XP** non observés
   sur les captures : confirmer s'ils existent sur la plateforme Android
   ou s'ils sont des ajouts clients à retirer/masquer.
6. **Projection réelle** : vérifier que le report par homothétie 1168×730
   → 938×522 / 1280×720 correspond à la projection moteur ; les valeurs
   logiques C19 ne sont pas validées.
7. **Boîte pixel du popup contexte** (#2/#26) et **pointage exact des
   pastilles** monde : hors HUD P=0, à mesure séparée si nécessaire.

### Points à vérifier à l'écran par le propriétaire (liste courte)

- HUD fermé (#1) : étoile, nom, VIP, avatar + badge, monnaies et `+`,
  bouton menu, boutons quête/outils, badge, cercle plein écran.
- Ouverture du tiroir droit (#5) et du tiroir gauche (#3) : nombre d'entrées
  et ordre des icônes.
- Variante popup (#2/#26) : disparition des boutons bas et tuile haut-gauche.
- Absence ou présence de zoom ± et d'un pied XP en bas.

## Limites

- Mesures faites sur 5 captures (dont 1 composite) et une seule résolution
  de référence (1168×730) ; les ombres/neiges rendent certains bords souples
  (M/B) ; les tailles incluent le bord blanc quand précisé.
- Aucun élément interactif (survol, appui, focus) n'est observable sur image
  fixe ; les zones tactiles C19 ne sont pas vérifiées ici.
- Aucun Ghidra, aucun changement de code Rust : les écarts décrivent le code
  au commit de base `3b8f4a8` ; C27 peut modifier `ui_hud.rs`.
- La capture #21 est hors format (1140×260, 16 bits) : signalée, non
  intégrée aux tableaux de mesures.
