# INV01 — Stock, quantités et état vide

Remise du 28 décembre 2026, base `e8e3698efe79e27693d889c62d75d6681e0038eb`,
branche `agent/ui-lot-hud-shop-2`, worktree `ui-lot-hud-shop-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

1. **État vide corrigé (SRC06 C6)** — l'onglet Inventaire affichait le titre
   `MessageInventory_Title` suivi d'un compteur `(0)`, distinct du libellé de
   liste vide de la boutique. `draw_collections` appelle désormais
   `empty_list_label(ui.lang)` (`MessageCollectionItemLocked`, repli localisé
   `MessageQuestionMark`), comme `draw_shop`, et centre le libellé dans le
   panneau. Provenance : `ui_shop.rs::empty_list_label`, `docs/progress/
   ui-src06.md` C6/P4 ; confiance élevée sur le défaut et la correction.
2. **Stock et quantités inchangés** — `inventory_items` ne liste que
   `Commerce::stock > 0` (tri déterministe par nom) ; un objet sans stock
   n'apparaît jamais en quantité nulle, et un objet non vendable reste une
   entrée normale (marque `sellable == false`). `inventory_entries` conserve
   le modèle complet (stock + placés) hors de l'écran ; aucune donnée
   propriétaire n'est codée dans `ui_shop.rs`.
3. **Vide ≠ verrouillé** — l'état vide n'affiche plus de `(0)` ni de badge de
   verrouillage ; les entrées sans devis restent gérées par la boutique
   (`entry_status`) et non par l'inventaire. Aucun branchement `main.rs`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Inventaire vide | `main.rs` → `draw_collections(Inventory)` | `inventory_items`, `empty_list_label` | `Commerce::stock` + `Catalog`, `.LANG` | Libellé localisé de liste vide, sans `(0)` | `Bientot disponible`, différent du titre `INVENTAIRE` ; aucune entrée | Élevée (test) |
| 2 | Objets au catalogue sans stock | idem | `inventory_items` | `Commerce::stock` | Omis, jamais quantité 0 | Liste vide | Élevée (test) |
| 3 | Quantité 1 puis plusieurs exemplaires | idem | `inventory_items` | `Commerce::stock` | Un identifiant, quantité cumulée exacte | `deco_alpha ×1` puis `deco_alpha ×3`, `deco_beta ×1` | Élevée (test) |
| 4 | Dernier retrait d'un exemplaire (`place_from_stock`) | `main.rs` `Selection::Place` | `inventory_items`, `inventory_entries`, `sale_offer` | `Simulation` (stock + objets placés) | Sort du stock affiché sans carte fantôme ; placé toujours suivi et vendable | beta absente du stock, `available 0 / placed 1 / sellable true`, devis `deco_beta` | Élevée (test) |
| 5 | Dernier exemplaire de tout le stock | idem | `inventory_items`, `InventorySelection::reconcile` | idem | Inventaire vide, sélection vide, aucun objet synthétisé | Liste vide, `reconcile(&[]) == None`, `selected == None` | Élevée (test) |
| 6 | Objet sans valeur de vente en stock | idem | `inventory_items`, `inventory_entries` | `sell_refund_coins` (`21_001 ints[3]`) | Affiché avec sa quantité, marqué non vendable | `deco_gift ×1`, `sellable == false` | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : branche vide de `draw_collections`
  remplacée par `empty_list_label` + `text_in`, test
  `inventory_handles_empty_single_multiple_and_last_withdrawal_without_locked_confusion`.
- `docs/progress/ui-inv01.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::inventory_handles`
  → `1 passed; 0 failed`.
- Vérifications de remise (`cargo test -p reborn-app`, `./dev build`,
  `./dev smoke`, `./dev agent check`, `./dev guard`) dans la note de lot.

## Limites

- Aucun rendu pixel : le libellé vide est vérifié pur (`empty_list_label`) et
  la branche de dessin a été relue ; elle exige `Ui`/`Atlas` Macroquad pour
  être exécutée.
- L'inventaire n'affiche toujours que le stock (pas les objets placés ni la
  vente) ; c'est le périmètre de C42/INV02 (SRC06 C5/P3), non câblé ici.
- Le bouton `Place` reste actif indépendamment de la capacité
  (`placement_capacity` non consulté dans `draw_collections`, SRC06 C7) :
  propriétaire INV02/C42, hors INV01.

## Branchement `main.rs`

Aucun requis : `draw_collections` garde sa signature ; seul le texte de la
branche vide change. Le libellé long reste borné par `text_in`/`fit_label`
(plancher C37).

## Prochain contrôle

INV02 (cartes et défilement du stock) et INV04 (vente et confirmation de
quantité) réutilisent `inventory_items`, `inventory_entries` et
`empty_list_label` ; vérifier à l'écran, dans un profil isolé avec cache
local, l'onglet Inventaire vide puis avec un unique exemplaire.
