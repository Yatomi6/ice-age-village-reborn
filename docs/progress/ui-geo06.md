# GEO06 — Grilles et dernières lignes

Audit et test de régression, base `2bdde6276c9921d23eed302786ec99f432e4003d`,
branche `agent/ui-geo06`, worktree `ui-geo06` (28 décembre 2026).

**Périmètre d'écriture** — `crates/reborn-app/src/ui_reborn.rs` et cette note.
Aucun autre chemin modifié. Lectures sans écriture : `crates/reborn-app/src/ui_shop.rs`,
`ui_achievements.rs`, `ui_unlocks.rs`, `ui_vip.rs`, `ui_minigames.rs`, `main.rs`,
`research/37-reborn-render.md`, `research/65-ui-socle.md`. Aucune session Ghidra,
aucune capture, aucune comparaison d'image.

---

## 1. Décisions et méthode

- **D1 — La grille commune et la pagination se mesurent.** L'audit porte sur
  `ui_reborn::grid` (seule géométrie de grille partagée) et sur la composition
  réelle « pagination + grille » du catalogue 3×2 (`ui_shop`), lue sans être
  modifiée. Aucune donnée de cache, aucune police, aucun `.LANG` : libellé
  allemand synthétique pour la langue longue.
- **D2 — Aucun défaut in-scope établi.** Après mesure aux quatre résolutions
  (gouttières, colonnes, marge de défilement, fenêtre paginée, dernière ligne),
  la géométrie de `ui_reborn::grid` et la composition paginée sont conformes
  aux critères de fin. La fiche permet alors « ajouter ou citer un test qui le
  démontre » : un test de régression est ajouté dans `ui_reborn::tests`, sans
  changement de comportement ni de signature.
- **D3 — Les décisions hors périmètre restent ouvertes.** Deux points observés
  dans des modules en lecture seule sont consignés (§5) avec leur propriétaire,
  sans modification.

Constats (entrée, appelant, fonction, origine de la donnée, attendu, mesuré,
confiance) :

| # | Constat | Entrée | Appelant | Fonction | Origine | Attendu | Mesuré | Confiance |
|---|---|---|---|---|---|---|---|---|
| G1 | Gouttières et colonnes de la grille 3×2 | canevas 938×522, panneau boutique, 6 cellules | `ui_shop::ShopLayout::new` → `ui_reborn::grid` | `grid(bounds, 3, 2, gap)` | `ui_reborn::grid`, constantes `ShopLayout` (`ui_shop.rs`) | colonnes de largeur égale, alignées, intervalle X = Y | conforme : largeur 174,38 px, `x` identiques par colonne, `col_gap = row_gap = 13,767 px` | élevée (arithmétique + test) |
| G2 | Marge de défilement | zone de contenu et barre de défilement | `ShopLayout::new` (`content`, `scrollbar`) | bornage `content` puis `grid` | `ui_shop.rs` (constantes de panneau) | aucune cellule sous la barre | conforme : `content.right = 825,00`, `scrollbar.x = 837,15`, marge 12,16 px | élevée (arithmétique + test) |
| G3 | Dernière ligne accessible, sans chevauchement | 6 cellules, rangée 2 | `ShopLayout::new`, clic `ScreenMap`, découpe `ClipStack` | `grid` + `ScreenMap::hits` + `ClipStack::visible(_rect)` | `ui_reborn` (projection, découpe) | cellule contenue, centre cliquable, hors boîte refusé, rien sous la grille | conforme : bas de cellule 5 = 456,98 = bas de `content` ; centre cliquable aux 4 résolutions ; 1 px sous la grille hors cellule et hors clip ; aucune paire en chevauchement | élevée (test) |
| G4 | Fenêtre paginée et conservation de la sélection | 0, 1, 6 et 7 entrées ; sélection 0..n−1 | `main.rs` (clavier, molette, clic fiche) → `ui_shop::{scroll_to_show, shop_page_window}` | fenêtre `start..end` sur 6 cellules | `ui_shop.rs` (règle C40) | jamais de page vide, sélection toujours dans la fenêtre, `len ≤ 6` | conforme : total 0 → `0..0` ; 1 → `0..1` ; 6 → `0..6` ; 7 → `0..6` puis `1..7` pour la sélection 6 ; toutes les sélections restent dans la fenêtre | élevée (test) |

Précision de mesure : le client pose les panneaux sur le canevas de référence
938×522 (`Ui { w: 938.0, h: 522.0 }`, `main.rs`), puis `ScreenMap` projette vers
la fenêtre physique. `ShopLayout::new(938., 522.)` donne :

| Élément | Rect canevas |
|---|---|
| panneau | `x 256,07 · y 74,12 · 607,82 × 398,81` |
| contenu | `x 274,31 · y 90,08 · 550,69 × 366,90` |
| barre de défilement | `x 837,15 · y 90,08 · 8,51 × 366,90` |
| cellule 0 (rangée 1, col 1) | `x 274,31 · y 90,08 · 174,38 × 176,57` |
| cellule 5 (rangée 2, col 3) | `x 650,61 · y 280,41 · 174,38 × 176,57` |

Aucune valeur de gameplay : uniquement des constantes de mise en page du
client (`ui_shop.rs`) et l'arithmétique de `ui_reborn::grid`.

---

## 2. Vérifications par résolution

Cellules projetées (`ScreenMap`), mêmes rapports aux quatre fenêtres utiles :

| Fenêtre | Échelle | Cellule 0 (px physiques) | Cellule 5 (px physiques) | Gouttières | Dernière ligne |
|---|---|---|---|---|---|
| 938×522 | 1,000 | `274,31 · 90,08 · 174,38 × 176,57` | `650,61 · 280,41 · 174,38 × 176,57` | 13,77 px | cliquable, contenue |
| 1168×730 | 1,245 | `341,57 · 152,17 · 217,14 × 219,86` | `810,14 · 389,17 · 217,14 × 219,86` | 17,14 px | idem |
| 1280×720 | 1,365 | `374,32 · 126,76 · 237,97 × 240,95` | `887,83 · 386,49 · 237,97 × 240,95` | 18,79 px | idem |
| 1024×768 | 1,092 | `299,46 · 197,41 · 190,37 × 192,76` | `710,26 · 405,19 · 190,37 × 192,76` | 15,03 px | idem |

Langue longue : libellé allemand synthétique de 53 glyphes
(`Sonderangebot: Mammutschutzgebuehr Uebergangsrabatt`, largeur 8 px/glyphe,
aucun cache ni police) dans la boîte de nom (`ShopCardLayout::from_cell`) de la
cellule 5 : `fit_label` descend au plancher `MIN_LABEL_SCALE` puis tronque,
`largeur × échelle ≤ largeur disponible` aux quatre fenêtres ; la boîte de nom
reste dans la cellule, la grille ne bouge pas.

---

## 3. Test ajouté (`ui_reborn::tests`)

| Test | Contenu |
|---|---|
| `paged_grid_keeps_columns_gutters_and_the_last_row_reachable` | quatre fenêtres ; géométrie réelle du catalogue 3×2 : gouttières X = Y, colonnes de largeur égale et alignées, cellules contenues dans `content` et le panneau, marge avant la barre de défilement > 0, aucune paire en chevauchement ; test de clic `ScreenMap` (centre accepté, 1 px hors boîte refusé) et découpe `ClipStack` (cellule visible, point sous la grille hors clip) ; pagination 0, 1, 6 et 7 entrées : page jamais vide quand `total > 0`, sélection toujours dans la fenêtre, `len ≤ 6` ; libellé long replié dans la boîte de nom |

Tests existants réutilisés : `grid_cells_stay_inside_their_panel`,
`grid_cells_stay_inside_narrow_parent_with_large_gap`,
`masked_child_under_a_clip_never_takes_a_click` (GEO03) et les tests de
pagination `ui_shop` (`first_and_last_pages_never_overflow_the_grid`,
`shop_scroll_keeps_selection_visible_and_clamps`).

---

## 4. Branchements attendus (transmission à l'intégrateur)

Aucun branchement `main.rs` n'est nécessaire : aucun code de production n'est
modifié, `ui_reborn::grid` et `ui_shop` gardent signatures et comportement.

---

## 5. Limites et points ouverts

- **O1 — Reflux de colonnes sur la dernière page (hors périmètre, `ui_shop.rs`).**
  Avec 7 entrées et 3 colonnes, la fenêtre ancrée sur la fin (`start = total −
  page = 1`, choix documenté de C40) n'est pas un multiple de `SHOP_COLUMNS` :
  les entrées changent de colonne quand la page glisse (l'entrée 1 prend la
  place de l'entrée 0 en colonne 1). La sélection, elle, reste conservée et la
  dernière ligne est accessible ; aucun chevauchement mesuré. Deux options pour
  **BOUT03** (grille du catalogue et pagination) : aligner `start` sur une
  rangée (dernière page partielle : `3..7`) ou conserver l'ancrage C40. Non
  tranché ici.
- **O2 — Fin de défilement des listes de succès/déblocages (hors périmètre,
  `main.rs`).** `ProgressPage::scroll` borne `start` à `count − 1` ; la dernière
  page peut donc n'afficher qu'une ligne en haut du panneau (les fonctions de
  dessin bornent de la même façon). Aucun chevauchement (lignes dessinées par
  `take(rows)`), mais la dernière page est presque vide. Propriétaires :
  **QST02 / EXT05** et intégrateur, hors de cette fiche.
- Mesures purement arithmétiques et synthétiques : aucun essai client avec
  cache, aucune texture ni police réelle ; aucune capture (interdite par la
  fiche).
- `xvfb-run` absent de la machine : `./dev smoke` a tourné directement sur
  l'affichage local.

---

## 6. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status -sb` / `./dev agent conflicts --mine` | branche propre, `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn::tests::paged_grid` | `1 passed; 0 failed` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn::tests` | `27 passed; 0 failed` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `287 passed; 0 failed; 1 ignored` |
| `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-app/src/ui_reborn.rs` | formaté |
| `./dev agent check` | OK (clippy sans alerte sur `ui_reborn.rs`, 143 tests Python) |
| `./dev build` | OK |
| `./dev smoke` | OK : mode 0, 120 images, `1086.4 FPS`, `commit 2bdde6276c9921d23eed302786ec99f432e4003d` |

---

## 7. Remise

- Branche `agent/ui-geo06`, fichiers `crates/reborn-app/src/ui_reborn.rs` (test
  `paged_grid_keeps_columns_gutters_and_the_last_row_reachable`) et cette note.
- Limites : audit sans cache ni rendu réel ; O1 et O2 restent aux propriétaires
  ci-dessus.
- Prochaine vérification : pour BOUT03, trancher O1 (alignement des rangées ou
  ancrage C40) puis rejouer la dernière ligne de la grille au clic à 938×522.
