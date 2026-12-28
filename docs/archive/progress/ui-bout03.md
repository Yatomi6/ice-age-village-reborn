# BOUT03 — Grille du catalogue et pagination

Remise du 28 décembre 2026, base `e8e3698efe79e27693d889c62d75d6681e0038eb`,
branche `agent/ui-lot-hud-shop-2`, worktree `ui-lot-hud-shop-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

- **Aucun défaut établi dans le périmètre** : `ShopCardLayout::from_cell`
  place nom, aperçu, prix et bouton info dans la carte sans recouvrement
  (info/prix et badge/nom disjoints), `shop_page_window` borne toujours la
  fenêtre au contenu et ancre la dernière page sur la fin (`start = total −
  page`), la barre de défilement utilise ce même `start` borné et les
  chevrons d'onglets (`tab_window`) ne s'affichent que si la colonne déborde.
- Les tests couvrent maintenant explicitement 0, 1, 6 et 7 éléments, la fin de
  catalogue (13, curseur 99) et la sélection : aucune carte fantôme, aucune
  zone de touche hors fenêtre, aucune sélection éjectée de sa page.
- Les limites documentées hors périmètre restent : structure 9 onglets/6
  cartes du client contre 12 slots P=13 (`research/71`, BOUT01), molette
  pendant modale (`main.rs`, BOUT01), catégories non alimentées (`main.rs`,
  SRC06 C2). Aucun branchement `main.rs` modifié.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Catalogue 0 élément | `draw_shop` | `shop_page_window` | Liste filtrée `category_items` | Fenêtre vide, aucune carte | `0..0` pour tout curseur | Élevée (test) |
| 2 | 1 élément, curseur 0 ou 99 | idem | `shop_page_window` | idem | Exactement une carte, pas de page vide | `0..1` | Élevée (test) |
| 3 | 6 éléments (page pleine) | idem | `shop_page_window`, `ShopCardLayout` | idem | 6 cartes, sélection conservée | `0..6`, 6 zones `Row` dans la fenêtre | Élevée (test) |
| 4 | 7 éléments et fin de catalogue | idem | `shop_page_window`, `scroll_to_show` | idem | Première page `0..6`, dernière `1..7` ; 7e sélectionnable | `1..7` à curseur 1 ou 99 ; sélection dans la page | Élevée (test) |
| 5 | 4 tailles utiles, 5 tailles de catalogue, 5 curseurs | `draw_shop` | `ShopCardLayout::from_cell`, `ShopLayout` | Constantes client (R14) | Cartes dans le panneau, hors fermeture, sans recouvrement info/prix ou badge/nom | Conforme (938×522, 1168×730, 1280×720, 1024×768) | Élevée (test) |
| 6 | Sélection 0..total−1, total 1..15 | `main.rs` clavier/clic → `scroll_to_show` | `scroll_to_show`, `shop_page_window` | Sélection courante | La ligne sélectionnée reste toujours visible | Conforme pour toutes les combinaisons | Élevée (test) |
| 7 | Chevrons d'onglets et `scroll_by` | `draw_shop`, molette `main.rs` | `tab_window`, `scroll_by` | 9 onglets, 4 slots | Fenêtre d'onglets bornée, défilement par rangée de 3 | Couvert par les tests existants `shop_tabs_cover_every_category_in_order`, `shop_scroll_keeps_selection_visible_and_clamps` | Élevée (tests existants) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : test
  `shop_grid_handles_zero_one_six_seven_and_catalogue_end_without_ghost_cards`.
- `docs/progress/ui-bout03.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::shop_grid_handles`
  → `1 passed; 0 failed`.
- Vérifications de remise (`cargo test -p reborn-app`, `./dev build`,
  `./dev smoke`, `./dev agent check`, `./dev guard`) dans la note de lot.

## Limites

- Tests de géométrie, de fenêtrage et de zones de touche uniquement ; aucun
  rendu pixel (`Ui`/`Atlas` exigent un contexte Macroquad).
- La barre de défilement n'a pas de poignée déplaçable (molette et flèches
  seulement), comportement client inchangé.
- La structure 1:1 de P=13 (12 slots, deux onglets) reste ouverte
  (`research/71`).

## Branchement `main.rs`

Aucun requis : `shop_page_window`, `scroll_to_show`, `scroll_by`,
`tab_window` et `ShopCardLayout` gardent leurs signatures. Le site d'appel
`draw_shop` (`main.rs` l. 5924) reste inchangé.

## Prochain contrôle

BOUT05 (aperçus des décorations et bâtiments) et BOUT06 (fenêtre de détail)
réutilisent `ShopCardLayout` et `shop_page_window` ; vérifier à l'écran, avec
cache local et profil isolé, la dernière page d'un onglet de 7 articles.
