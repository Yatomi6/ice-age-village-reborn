# BOUT02 — Catégories et sous-catégories

Remise du 28 décembre 2026, base `dd6ae2169329a679be036b5bf56aeaa4a1ae0f1a`,
branche `agent/ui-lot-hud-bout`, worktree `ui-lot-hud-bout`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

- **Aucun défaut établi dans le périmètre `ui_shop.rs`** : les onglets
  (4 visibles, chevrons seulement si nécessaire), l'ordre des catégories
  (`category_items`/`shop_category`), le compteur `unlocked_counter` et le
  filtre `shop_cat` concordent entre dessin et zones de touche. Les tests
  couvrent maintenant catégorie vide, partielle, pleine et dix changements
  rapides, ainsi que la cohérence curseur/liste.
- Écart documenté hors périmètre : la liste `shop` construite dans `main.rs`
  n'alimente que deux familles de préfixes ; sept onglets restent sans
  candidat (SRC06 C2, `main.rs`). Aucune donnée n'est inventée dans
  `ui_shop.rs` ; les onglets vides affichent le libellé localisé et un
  compteur `0/0`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Catégorie vide (onglets 2 et 5) | `draw_shop` | `category_items`, `category_unlocked` | `shop` + préfixes | Liste vide, compteur 0/0, libellé localisé | `(0, 0)` et liste vide ; `0/0 unlocked` | Élevée (test) |
| 2 | Onglet partiel puis plein | `draw_shop` | `unlocked_counter`, `category_unlocked` | `21_002.category` (niveau), `shop_unlock_refusal` | 1/2 puis 2/2 à mesure que le niveau monte | `(1,2)` au niveau 1, `(2,2)` au niveau 5 ; libellés `.LANG` | Élevée (test) |
| 3 | Dix changements rapides d'onglet | `main.rs` (touches/flèches) → `draw_shop` | `tab_window` | `shop_cat` | L'onglet actif reste dans les 4 slots, la grille correspond au même filtre | Curseur toujours dans `[start, start+4)`, `start ≤ 5`, tous les articles filtrés partagent l'onglet | Élevée (test) |
| 4 | Fenêtre exacte sans défilement | `draw_shop` | `tab_window` | 0 à 4 onglets | Aucun chevron actif, début 0 | `tab_window(active, total, 4) = 0` | Élevée (test) |
| 5 | Sélection d'une sous-catégorie | `shop_tab_is_distinct_from_the_price_tier` (existant) | `category_items` | Palier `21_002.category` vs onglet préfixe | Un palier ne pilote pas l'onglet | Conservé | Élevée (test existant) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : test
  `shop_category_tabs_handle_empty_partial_full_and_rapid_switches`.
- `docs/progress/ui-bout02.md` : cette note.

## Commandes réellement exécutées

- `git status --short`, `git rev-parse HEAD`, `./dev agent conflicts --mine`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests`
  → `39 passed; 0 failed`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app`
  → `312 passed; 0 failed; 1 ignored`.
- `bash tools/agent.sh env rustfmt --edition 2021 crates/reborn-app/src/ui_shop.rs`.
- Vérifications de remise (`./dev build`, `./dev smoke`, `./dev agent check`,
  `./dev guard`) consignées dans la note du lot.

## Limites

- Le catalogue `shop` et les bascules clavier (`Left`/`Right`/`TabUp`/
  `TabDown`) sont dans `main.rs`, hors périmètre : l'écart C2 de SRC06 (onglets
  sans article) reste à traiter par l'intégrateur.
- Les onglets restent une structure client (9 onglets, `research/71` : P=13
  décodé n'a que deux onglets Inventaire/Collections).
- Aucun rendu pixel ; les tests portent sur le filtre et la fenêtre d'onglets.

## Branchement `main.rs`

Aucun requis pour ce lot. Pour alimenter les sept onglets vides, il faudrait
élargir la construction de `shop` dans `main.rs` à toutes les familles
(`fun_`, `hab_`, `env_`, `spe_`, `dino_`, `vip`) et remplacer les modulos 9
codés en dur par `shop_labels.len()` ; test attendu : chaque onglet non vide
contient au moins un article de `shop_category` correspondant.

## Prochain contrôle

BOUT03 (grille et pagination) réutilise `shop_page_window` et
`category_items` ; vérifier à l'écran, avec un cache local, que les catégories
alimentées affichent bien leur compteur de déblocages.
