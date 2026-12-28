# HUD01 — Barre supérieure et marges

Remise du 28 décembre 2026, base `4c901a00b9b1921ffb24130f8b9075957c7a3b72`,
branche `agent/ui-lot-fau02-bout01-col01-hud01`, worktree isolé.
Écriture limitée à `crates/reborn-app/src/ui_hud.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Réserves SRC04 prises en compte

- Les ancrages ne sont prouvés que pour certains formats ; **le centrage et
  les marges en fenêtre étroite relèvent du client**. Aucune valeur de HUD01
  n'est présentée comme 1:1 hors des formules citées.
- Les commandes `F2` (zoom, plein écran, pied) restent hors `P=0` ; non
  touchées.

## Décisions

1. **Séparer constantes prouvées et adaptations du client** (aucune géométrie
   changée, les mesures de référence C29 restent vraies) :
   - **prouvé** `743f98` : `LOGICAL_HEIGHT = 640`, exceptions 768
     (1024×768, 2048×1536) et 720 (1024×720, 1280×960) dans
     `logical_height_for`, correspondance sur pixels arrondis ;
   - **prouvé** `74409c` : `logical_width = tronc(W × LH / H)`, `scale = H / LH` ;
   - **prouvé** `4c135c` / research/68 §1 (M) : ancrage à droite
     `x_fiche + Δ` avec `Δ = largeur_logique − 960` (menu 900, STUFF 850,
     colonne 849/850) → helper `anchored_right` ;
   - **adaptation client** `narrow_window_floor` : `LH ≥ ceil(960 × H / W)`
     (fenêtre étroite, SRC04), absent de `743f98` ; garantit `largeur_logique
     = 960` donc `Δ = 0` et aucune boîte hors cadre ;
   - **adaptation client** `top_row_inset` : la rangée haute est recentrée de
     `Δ/2` (C29 §2.1, mesure unique 1168×730, M). L'ancien commentaire
     « Centrer le groupe hors menu » était inexact : la formule centre le
     canevas 960 de référence dans la largeur logique totale, pas dans
     l'espace laissé par le menu. Commentaire corrigé et règle isolée dans
     un helper nommé.
2. **Menu ancré réexaminé** — le menu (fiche 74, `(900, 6) 58×53`) est le seul
   élément de la rangée haute construit hors de `top()` : il garde l'ancrage
   décodé `900 + Δ` (marge droite constante de 2 unités), alors que la rangée
   est translatée de `Δ/2`. Conséquence mesurée : l'écart
   `acorns_plus → menu` vaut `13 + Δ/2` (13 à Δ=0, 45 à Δ=64, 101,5 à Δ=177,
   108 à Δ=190, 297 à Δ=568). Le menu ne recouvre jamais la rangée, le VIP ni
   l'avatar ; aucune correction de géométrie n'est appliquée faute de source
   tranchant entre l'ancrage décodé (M) et le recentrage client (M). Le point
   reste ouvert et documenté.
3. **Exceptions de résolution et falaises** — les exceptions décodées créent
   une discontinuité assumée : `1024×768` (exception 768, Δ=64) contre
   `1025×768` (hors table → plancher client 720, largeur 960, Δ=0), soit un
   saut de 64 unités logiques pour 1 px de largeur. Aucune correction : la
   table `743f98` est prouvée, le plancher est client.
4. **Écart d'arrondi documentaire** — research/68 §1 écrit « pour 1280×720 :
   1138 » alors que la formule prouvée qu'il cite donne
   `tronc(1280 × 640 / 720) = tronc(1137,777…) = 1137`. Le client garde 1137
   (formule `74409c`) ; la valeur 1138 de la note est un arrondi de rédaction,
   consigné ici sans modifier la recherche.
5. **Aucun branchement `main.rs`** — `HudLayout::new`, `px`, `hit`, `controls`
   et `scene_rect` gardent leurs signatures et valeurs.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | `LH` pour 16 tailles dont 32:9 (3840×1080), 21:9 (2560×1080), bandeau (3000×500), portrait (600×1000, 400×1200), 1:1 (800×800), 4:3 (640×480) | `HudLayout::new` (`main.rs` l. 4030, `scene_ui.rs` l. 201/443) | `logical_height_for`, `narrow_window_floor`, `logical_width` | `743f98`, `74409c` + plancher client | `LH ≥ 640`, `LW = tronc(W×LH/H)`, `LW ≥ 960`, `Δ ≥ 0` | Conforme aux 16 tailles ; plancher étroit → `LW` exactement 960 (`hud_extreme_ratios_keep_the_menu_anchored_and_every_box_inside`) | Élevée (formule + test) |
| 2 | Même boucle, menu (900,6) 58×53 | `HudLayout::new`, `draw_hud` §5 | `anchored_right(900, Δ)` | fiche 74 (élevée) + Δ (M) | Menu ancré à droite, dans le cadre, sans recouvrement | `menu.x = 900 + Δ`, bord droit = `LW − 2` ; disjoint de `top_bar`, `top_bar_right`, `vip`, `avatar`, `acorns_plus`, `coins_plus` aux 16 tailles | Élevée (code + test) |
| 3 | Boîtes logiques et hitboxes (`controls` tiroirs ouverts) | `draw_hud`, `scene_ui::village_hit` | `px`, `hit`, `controls` | Fiches `P=0` (research/68 §4) | Boîtes dans `[0, LW] × [0, LH]`, hitboxes bornées, marges basses 4/8 | Conforme aux 16 tailles ; seul l'avatar dépasse en haut (`y = −18`, fiche 95 décodée, déjà hors test existant) ; `LH − goals.bas = 4`, `LH − stuff.bas = 8` | Élevée (test) |
| 4 | Exceptions 1024×768, 2048×1536, 1024×720, 1280×960 | `HudLayout::new` | `logical_height_for` | `743f98` (élevée) | `(LH, LW, Δ, s)` attendus | `(768, 1024, 64, 1)`, `(768, 1024, 64, 2)`, `(720, 1024, 64, 1)`, `(720, 960, 0, 4/3)` ; 1024×768 → `menu.x = 964` | Élevée (test) |
| 5 | Hors table 1025×768, 1152×864, 800×600, 640×480 | `HudLayout::new` | plancher client | Adaptation client | `LW = 960`, `Δ = 0`, `menu.x = 900` | Conforme ; falaise de 64 unités entre 1024×768 et 1025×768 | Élevée (test) |
| 6 | Ancrage rangée vs droite : 1280×960, 1024×768, 938×522, 1280×720, 3440×1440, 3840×1080 | `HudLayout::new` | `top_row_inset`, `anchored_right` | C29 §2.1 (M) + 68 §1 (M) | `menu/stuff/actions = x_fiche + Δ`, rangée = `x_fiche + Δ/2` | Écart `acorns_plus → menu` = `13 + Δ/2` (13 / 45 / 108 / 101,5 / 297 / 670,5) ; à Δ=0 positions fiches exactes (7 et 900) | Élevée (calcul), source du mélange M |
| 7 | Libellé allemand synthétique long (4×40 car.) dans soldes, nom, GOALS, STUFF à 6 tailles dont 600×1000 et 3840×1080 | `draw_hud_text` | `hud_text_layout` | C37 `fit_label` / `MIN_LABEL_SCALE` | Échelle ≥ 0,55 puis troncature `...`, largeur bornée | Conforme aux 6 tailles (`hud_long_labels_shrink_then_truncate_at_extreme_ratios`) | Élevée (test) |
| 8 | Largeur logique 1280×720 | `HudLayout::new` | `logical_width` | `74409c` | `tronc(1280×640/720) = 1137` | 1137 ; research/68 §1 table indique 1138 (arrondi de note, formule conservée) | Élevée (calcul) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_hud.rs` : `narrow_window_floor`, `top_row_inset`,
  `anchored_right`, commentaires prouvé/adaptation dans `HudLayout::new`,
  commentaire du menu corrigé ; tests
  `hud_extreme_ratios_keep_the_menu_anchored_and_every_box_inside`,
  `hud_resolution_exceptions_and_client_floors_are_explicit`,
  `hud_top_row_anchor_separates_proven_delta_from_client_inset`,
  `hud_long_labels_shrink_then_truncate_at_extreme_ratios`.
- `docs/progress/ui-hud01.md` : cette note.

## Commandes réellement exécutées

- `git status -sb`, `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_hud::tests`
  → `22 passed; 0 failed`.
- `bash tools/agent.sh env rustfmt --edition 2021 crates/reborn-app/src/ui_hud.rs`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` →
  `279 passed; 0 failed; 1 ignored`.
- `./dev agent check` : exécuté avant la remise.

## Limites

- Aucun rendu visuel, aucune capture, aucune mesure d'image : les assertions
  portent sur la géométrie logique et la projection (`HudLayout`).
- L'ancrage à droite (`Δ`) et le recentrage (`Δ/2`) restent de confiance
  moyenne (mesures historiques C27/C29) ; le mélange des deux règles dans la
  rangée haute est documenté et testé, mais aucune source ne permet de trancher
  la valeur 1:1 de l'écart `+` → menu.
- Les exceptions de résolution ne valent que pour les pixels arrondis exacts
  de la table `743f98` ; toute autre taille passe par le plancher client.
- L'avatar dépasse en haut (`y = −18`) conformément à la fiche 95 (M) et reste
  exclu du test de cadrage.
- `research/68` n'a pas été modifié (lecture seule) : l'écart 1138/1137 est
  consigné ici pour le propriétaire de la recherche.

## Prochain contrôle

`HUD05` (nom, étoile, niveau), `HUD06` (monnaies et boutons `+`) et `HUD09`
(volet droit et raccourcis) doivent réutiliser `anchored_right`,
`top_row_inset` et les assertions d'extrêmes définies ici. Vérifier à l'écran,
dans un profil isolé, le rendu de la barre haute en 32:9 et en portrait pour
confirmer que la marge droite du menu et le recentrage client restent
acceptables.
