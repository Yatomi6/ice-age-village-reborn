# INV02 — Cartes et défilement du stock

Remise du 28 décembre 2026, base `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`,
branche `agent/ui-lot-shop-hud-2`, worktree `ui-lot-shop-hud-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

1. **Bouton de pose relié à la capacité de la grille (corrigé, SRC06 C7)** —
   l'inventaire appelait `draw_button(..., true, true, …)` et enregistrait une
   zone `Selection::Place(i)` pour **toutes** les cartes, quelle que soit la
   place disponible ; le refus n'arrivait qu'après le clic. `inventory_place_enabled`
   consulte désormais `placement_capacity` (règle V1 du cœur, empreinte `21_001`)
   et `draw_collections` enregistre les zones via `inventory_page_hits` : le
   bouton est désactivé et aucune zone `Place` n'existe quand
   `placement_capacity` vaut `Some(false)`. Une empreinte inconnue (`None`)
   laisse la main au cœur, comme `purchase_summary` pour la boutique (aucun
   blocage inventé). Provenance : `ui_shop::placement_capacity`,
   `reborn_core::village::Grid::first_free`, SRC06 C7 ; confiance élevée.
2. **Défilement sur deux pages vérifié** — `inventory_window(items_len,
   inv_sel, 8)` calcule la rangée (`inv_sel / 4`) puis applique
   `shop_page_window` : la sélection reste visible et la dernière page est
   ancrée sur la fin (`4..12` pour 12 articles et l'index 11), sans page vide.
   Aucun changement de règle ; le comportement est démontré par test.
3. **Sélection ancrée sur l'identifiant, insensible à la langue** —
   `inventory_items` trie par identifiant technique (`deco_item_00`…) et
   `InventorySelection` mémorise le nom : changer de langue change les
   libellés (`element_label` + `.LANG`) sans réordonner la liste ni déplacer
   la sélection sur un autre article. Vérifié par test avec une langue longue.
4. **Cartes inchangées** — `InventoryCardLayout::from_cell` (nom, aperçu,
   quantité `xN`, bouton) reste identique ; chaque partie est dans la carte et
   disjointe des autres aux quatre tailles utiles (test de layout existant
   `store_layout_fits_reference_and_window_sizes`, complété ici par les
   disjoints deux à deux).
5. Aucun branchement `main.rs` ; signatures conservées
   (`inventory_content_hits` reste disponible pour les tests et les appelants).

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | 12 articles en stock, 1re page | `draw_collections` (Inventory) | `inventory_items`, `inventory_window` | `Commerce::stock` + `Catalog` | 8 cartes, ordre par identifiant | `0..8`, liste triée `deco_item_00..11` | Élevée (test) |
| 2 | Dernier article (index 11) | idem | `inventory_window`, `inventory_page_hits` | idem | Fenêtre ancrée `4..12`, 8 cartes et 8 zones de pose | `4..12`, `Row(4..12)` et `Place(4..12)` | Élevée (test) |
| 3 | Chaque carte visible (4 tailles) | idem | `InventoryCardLayout::from_cell` | Layout client | Nom, aperçu, quantité, bouton dans la carte et disjoints | Conforme (`within`/`inside` + non-chevauchement) | Élevée (test) |
| 4 | Changement de langue (courte → longue) | idem | `element_label`, `InventorySelection` | `.LANG` + catalogue | Libellé différent, même article et même quantité | `deco_item_11` toujours sélectionné, quantité 12 | Élevée (test) |
| 5 | Libellé long d'article | idem | `ui_reborn::fit_label` | Zone `card.name` | Borné, plancher C37 puis ellipse | `scale ≥ MIN_LABEL_SCALE`, largeur ≤ zone, `...` | Élevée (test) |
| 6 | Grille libre (2×1, cellules 1) | clic `Place` | `inventory_place_enabled` | `Grid::first_free` (V1) | Bouton actif | `true` | Élevée (test) |
| 7 | Grille pleine (`0x606`) | idem | `inventory_place_enabled`, `inventory_page_hits` | idem | Bouton inactif, aucune zone `Place` | `false` ; 8 zones `Row` seulement | Élevée (test) |
| 8 | Empreinte inconnue | idem | `inventory_place_enabled` | `placement_capacity` → `None` | Aucun blocage client | `true` (le cœur refuse ensuite) | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `inventory_place_enabled`,
  `inventory_page_hits`, branche Inventory de `draw_collections` (zones et
  bouton de pose), test
  `inventory_cards_cover_two_pages_and_keep_the_last_item_across_languages`.
- `docs/progress/ui-inv02.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::inventory_cards`
  → `1 passed; 0 failed`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests`
  → `48 passed; 0 failed`.
- Vérifications de remise (`cargo test --locked -p reborn-app`, `./dev agent check`,
  `./dev agent finish`) : voir la remise finale.

## Limites

- Aucun rendu pixel : le bouton désactivé (`ui_reborn::action` avec
  `enabled == false`) et l'absence de zone sont vérifiés par les données et les
  zones de touche, pas à l'écran.
- La grille du cœur est supposée refléter l'état réel du village ; les
  empreintes viennent de `21_001` (`width`/`height`), aucune table n'est lue en
  test (catalogue synthétique `1×1`).
- Le format de quantité reste `x{count}` (convention client) et l'inventaire
  n'affiche toujours que le stock : les objets placés et la vente restent hors
  périmètre (`INV04`, `C42`).
- `main.rs::place_inventory_item` garde son motif de refus (C8, fichier
  partagé, propriétaire intégrateur).

## Branchement `main.rs`

Aucun requis : `draw_collections` garde sa signature et
`inventory_place_enabled(&Grid, Option<(u16, u16)>) -> bool` /
`inventory_page_hits(&InventoryLayout, &[bool], usize)` sont `pub(super)` pour
un éventuel appel direct depuis `main.rs` (site actuel : `Panel::Collections`,
branche Inventaire, `main.rs` l. 5995). Le clic `Selection::Place(i)` n'est
plus produit quand la grille est pleine ; le site `main.rs` l. 6317 reste
valable tel quel.

## Prochain contrôle

INV03 (placement, rangement et retour) et INV04 (vente et confirmation de
quantité) : vérifier à l'écran, dans un profil isolé avec cache local, un
inventaire de plus de huit articles, le dernier article sélectionné, puis un
changement de langue en cours de partie.
