# C42 — Inventaire, rangement et vente

Branche `agent/ui-c42`, base `3b11b25ce1648b2483ea579f4f9b43f538ecc58e`
(main propre). Prérequis C37, C40 et C41 vérifiés ancêtres de `HEAD` sur la base
réelle (`dbb54ad`/`fde2cb8`, `d20fe03`/`74437f9`). Aucun cache local modifié,
aucun profil utilisateur touché, aucun contenu propriétaire dans Git.

## Périmètre livré

- `crates/reborn-app/src/ui_shop.rs` : modèle d'inventaire (disponible / placé
  / non vendable), sélection ancrée sur l'identifiant, machine de confirmation
  de vente en deux temps (P=33) et 8 tests neufs (29 au total dans le module).
- `docs/progress/ui-c42.md` : cette note.

Aucun autre fichier modifié. `main.rs` reste en lecture seule : le parcours
réel de vente (bouton dans l'inventaire ou popup village) est décrit en fin de
note (**à intégrer**). Les écarts C40 restent ouverts (non bloquants pour
l'inventaire/vente) et sont listés en limites.

## Décisions et provenance

| Sujet | Implémentation | Provenance | Confiance |
|---|---|---|---|
| Contenu de l'inventaire | `inventory_entries(sim, catalog)` liste les éléments avec `stock > 0` ou au moins un exemplaire placé, triés par identifiant | `Simulation::stock` (cœur), `Game::objects` (cœur), `Catalog::elements` | élevée (code) |
| Quantité disponible | `InventoryEntry::available = Simulation::stock(name)` | cœur E3, `Commerce::stock` | élevée |
| Objets placés | `InventoryEntry::placed` = nombre d'entrées `Game::objects` portant le même identifiant | `Game::objects` | élevée |
| Objets non vendables | `InventoryEntry::refund = shop::sell_refund_coins(element)`, `sellable = refund > 0` ; un montant nul refuse la vente (`SaleRefusal::NonSellable`) | `reborn-formats::shop::sell_refund_coins` (recherche/24, `ints[3]`, haute) | élevée (mécanisme) |
| Sélection par identifiant | `InventorySelection` mémorise le nom d'élément et resynchronise l'index après toute variation de liste (`reconcile`) ; `selected` retrouve l'entrée par identifiant, jamais par index seul | exigence fiche C42 ; défaut constaté : `inv_sel` de `main.rs` est un index nu qui peut glisser après placement/vente | élevée (test) |
| Devis de vente | `sale_offer(sim, catalog, index)` relit le nom de l'objet placé et le montant du cœur ; `None` si objet ou modèle inconnu | `Game::objects`, `sell_refund_coins` | élevée |
| Confirmation explicite | `SaleState::request` : 1er appui = armement, 2e appui sur le même identifiant = revalidation (index, montant) puis **appel unique** de `commit` | PC-11 (même principe que `PurchaseState` C41), P=33 de `research/64-ui-panneaux.md` l.115 | élevée (test) |
| Annulation | `SaleState::cancel` vide l'armement ; l'appui suivant réarme sans vendre | PC-11 | élevée (test) |
| Cible ou montant modifiés | Au 2e appui, tout écart d'index ou de montant entre l'armement et le devis relu désarme et renvoie `IndexChanged`/`RefundChanged` **sans transaction** | exigence fiche C42 | élevée (test) |
| Double appui | Après validation l'état est désarmé : un appui supplémentaire réarme sans revendre | exigence fiche C42 | élevée (test) |
| Échec d'écriture | `commit` en `Result<(), ()>` : sur `Err`, `WriteFailed`, état désarmé, aucun crédit | exigence fiche C42 | élevée (test) |
| Libellés | `MessageSell`, `MessageSellItemConfirm` (`%d` pièces), repli `MessageItemIsLocked`/`MessageQuestionMark` ; aucun texte codé en dur dans la logique | `docs/design/ui-reborn-libelles.md` l.233-234 ; `research/64-ui-panneaux.md` l.115 | élevée sur les clés ; rendu **non vérifié** |
| Profil de test | Simulation en mémoire (`inventory_simulation`) avec `Catalog` synthétique ; sauvegarde/réouverture par `Simulation::checkpoint` + `Checkpoint::resume` (format original en mémoire) | API publique `reborn-core` | élevée ; aucun fichier ni cache utilisateur |

Interfaces existantes conservées à l'identique : `SHOP_PAGE`, `SHOP_COLUMNS`,
`StoreTab`, `ShopLayout`, `ShopCardLayout`, `InventoryLayout`,
`InventoryCardLayout`, `CollectionsLayout`, `StoreFrame`, `scroll_to_show`,
`scroll_by`, `unlocked_counter`, `lock_badge`, `item_description`,
`collection_label`, `inventory_items`, `category_unlocked`, `entry_status`,
`purchase_summary*`, `PurchaseState`, `draw_shop`, `draw_collections` —
signatures inchangées (le module et `main.rs` compilent sans modification).
Ajouts : `InventoryEntry`, `inventory_entries`, `InventorySelection`,
`SaleOffer`, `sale_offer`, `ArmedSale`, `SaleRefusal`, `SaleOutcome`,
`SaleState`, `sale_action_label`, `sale_confirm_label`.

## Tableau des cas de recette

| # | Cas | Chemin / état initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Onglets inventaire / collections (P=21) | `StoreTab::Inventory` / `Collections`, cadre `StoreFrame` | bascule d'onglet | onglets distincts, libellés `MessageInventory_Title` / `MessageCollection_Title`, aucune zone de recouvrement | conforme | clés `.LANG`, `StoreFrame` | élevée | **vérifié (module)** ; rendu **non vérifié** | `inventory_tabs_are_distinct_and_labelled` |
| 2 | Inventaire vide | profil jetable sans stock ni objet placé | lecture `inventory_entries`, `inventory_items`, `reconcile` | aucune entrée, aucun objet fantôme, sélection vide | conforme | `Simulation::stock`, `Game::objects` | élevée | **vérifié** | `empty_inventory_then_two_similar_items_keep_identifier_and_quantity` |
| 3 | Deux objets semblables | 2 éléments de même type et même valeur (`deco_alpha` ×2, `deco_beta` ×1) | ajout de stock puis lecture | entrées distinctes avec bonnes quantités (2 et 1), `sellable = true` | conforme | idem + `sell_refund_coins` | élevée | **vérifié** | même test |
| 4 | Sélection et quantité du bon identifiant | sélection index 1 = `deco_beta`, quantité 1 | `select` puis `reconcile` | identifiant `deco_beta`, quantité 1 ; après disparition d'une autre entrée, l'index glisse mais l'identifiant et sa quantité restent | conforme | `InventorySelection` | élevée | **vérifié** | `empty_inventory_then_two_similar_items_keep_identifier_and_quantity`, `selection_follows_identifier_when_the_list_shrinks` |
| 5 | Sélection préservée entre inventaire et retour au monde | `deco_beta` sélectionné, stock 1 | pose d'un exemplaire (`place_from_stock`) puis retour inventaire | `deco_beta` toujours sélectionné, disponible 0, placé 1 ; `deco_alpha` inchangé (2/0) | conforme | `place_from_stock`, `inventory_entries` | élevée | **vérifié (module)** ; boucle réelle **à intégrer** | même test |
| 6 | Objets placés / disponibles / non vendables | `deco_gift` sans valeur de vente placé ; `deco_alpha` en stock | lecture entrées + devis | `deco_gift` : `refund 0`, `sellable = false` ; refus `NonSellable` sans transaction ; objet absent → `Unavailable` ; index hors village → `sale_offer = None` | conforme | `sell_refund_coins` | élevée | **vérifié** | `non_sellable_and_unavailable_objects_never_commit` |
| 7 | Annuler la vente | vente armée sur `deco_beta` placé, solde 500 | `cancel()` | objet toujours placé (1), solde 500, aucune transaction | conforme | PC-11 | élevée | **vérifié** | `sale_cancel_confirm_once_and_reopen_after_save` |
| 8 | Confirmer une fois | réarmement puis 2e appui | `request` | une seule transaction, objet retiré, solde crédité +25 (500 → 525), une seule invocation de `commit` | conforme | `Simulation::sell`, `sell_refund_coins` | élevée | **vérifié** | même test |
| 9 | Double activation | 2 appuis rapprochés puis 3e | `request` ×3 | une seule vente ; le 3e appui réarme sans revendre | conforme | PC-11 | élevée | **vérifié** | `sale_double_activation_commits_once_and_write_failure_requires_rearm` |
| 10 | Rouvrir après sauvegarde | profil jetable après vente, `checkpoint` puis `resume` | reconstruction des entrées et de la sélection | solde 525 conservé, `deco_beta` absent (ni stock ni placé), `deco_alpha` toujours sélectionné avec quantité 2 | conforme | `Simulation::checkpoint`/`resume`, format original en mémoire | élevée | **vérifié (module)** ; persistance disque réelle **à intégrer** | `sale_cancel_confirm_once_and_reopen_after_save` |
| 11 | Cible ou montant modifiés | armé index 3 / 25 pièces | 2e appui avec index 4, puis réarmement et montant 30 | `IndexChanged { 3, 4 }` puis `RefundChanged { 25, 30 }`, désarmé, aucune transaction | conforme | cœur `sale_offer` | élevée | **vérifié** | `sale_confirmation_revalidates_target_and_refund` |
| 12 | Échec d'écriture | vente armée, `commit` renvoie `Err` | 2e appui | `WriteFailed`, désarmé, aucun crédit ; nouvel armement requis | conforme | transaction (cœur) | élevée | **vérifié (module)** ; écriture atomique réelle **à intégrer** | `sale_double_activation_commits_once_and_write_failure_requires_rearm` |
| 13 | Libellés localisés | `MessageSell` / `MessageSellItemConfirm` | helpers | « Sell », « Sell this item for 25 coins? » ; repli localisé sans clé (`?`) ; jamais de texte en dur | conforme (helpers) | `.LANG` (recherche/22, libellés) | élevée sur les clés | **vérifié (module)** ; rendu **non vérifié** | `sale_labels_come_from_lang_without_hardcoded_text` |
| 14 | Panneau C21 P=21 (inventaire) | onglet inventaire P=21 | contrôle de périmètre | onglets, quantités, sélection couverts par le module ; géométrie/rendu non confrontés | partiel | `research/64-ui-panneaux.md` l.103 | élevée sur l'id | **vérifié (module)** ; visuel **non vérifié** | tests 1 à 6 |
| 15 | Panneau C21 P=33 (confirmation vendre/ranger) | confirmation de vente `MessageSell`/`MessageSellItemConfirm` | contrôle de périmètre | machine de confirmation et refus testés ; modale dessinée et branchement réel **à intégrer** | partiel | `research/64-ui-panneaux.md` l.115 | élevée sur l'id | **vérifié (module)** ; parcours réel **à intégrer** | tests 7 à 13 |
| 16 | Capture d'inventaire #15 (référence) | aucune capture appariée dans le worktree, pas de cache d'assets (`ui font 1_000 not loaded`) | comparaison géométrie/texte/contraste à 1280×720, 938×522 et large | confrontation à référence identique | aucune observation comparable | — | — | **non vérifié** | — |
| 17 | Écarts C40 ouverts (structure 9 onglets vs 2/12 slots, onglets 2/5 vides, molette modale, 2 devises au lieu de 3, ligne F2) | état inchangé | contrôle | hors périmètre C42 sauf blocage du parcours inventaire/vente | non bloquants pour l'inventaire/vente | `docs/progress/ui-c40.md` | élevée | **différent** (documenté, non résolu) | — |

Cas sans objet : paiement/IAP/réseau (aucun achat réel, aucun réseau dans le
module) ; `MessagePutAway` (ranger) reste l'action monde `Z` de `main.rs`
(`Session::store`), non reliée ici à la confirmation P=33 partagée — hors
périmètre d'écriture, voir « Branchements à intégrer ».

## Commandes réellement lancées

- `git status --short`, `git rev-parse HEAD`, `./dev agent conflicts --mine` :
  worktree propre, `HEAD = 3b11b25ce1648b2483ea579f4f9b43f538ecc58e`,
  `0 shared path(s)`.
- `rustfmt --edition 2021 crates/reborn-app/src/ui_shop.rs` (fichier touché
  uniquement).
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop` :
  **29 réussis, 0 échec** (8 tests neufs C42).
- `bash tools/agent.sh env cargo test --locked -p reborn-app` : **187 réussis,
  0 échec**.
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets` :
  aucun avertissement dans `ui_shop.rs` (avertissements préexistants
  `ui_tutorial.rs` inchangés).
- `./dev build` : succès (2 avertissements `dead_code` préexistants,
  `ui_tutorial.rs`).
- `./dev smoke` : 120 images, mode 0, 1280×720, `877.9 FPS`, profil temporaire
  sans cache utilisateur (`shop table 21_002: 0 effective prices`,
  `ui font 1_000 not loaded`, audio muet). Le smoke ne valide ni le parcours
  d'inventaire/vente ni le rendu.
- `./dev agent check`, `./dev guard` : voir la remise ci-dessous.

Échecs rencontrés : premier jet de test bloqué par la grille (`Mask::Object(1)`
collisionne avec `EMPTY = 1` du cœur, corrigé en `Mask::Object(2)` comme les
tests du cœur) ; implémentation de `select` sans durée de vie explicite et
`position` en `i32` au lieu de `i16` (`Placement`), corrigées avant la passe
finale ; attente de repli de libellé erronée dans le test de libellés, corrigée.

## Limites et réserves

- **Parcours réel non branché** : `main.rs` conserve `inv_sel: usize` et
  l'action monde `X` (`sess.sell(si)`) sans confirmation ; il n'utilise ni
  `InventorySelection` ni `SaleState`. La sélection ancrée sur l'identifiant,
  la confirmation explicite de vente et l'atomicité vente+écriture ne sont donc
  pas encore actives en jeu. Le module fournit l'API et les preuves de logique.
- **Rendu non visualisé** : aucune capture de référence P=21/P=33 ni capture
  d'inventaire #15 n'est disponible dans ce worktree, et aucun cache d'assets
  n'est chargé ici. La modale P=33 n'est pas dessinée dans `draw_collections`
  (signature conservée, pas de nouveau `Selection` sans `main.rs`/`scene_ui.rs`).
  **Non vérifié** visuellement.
- Le montant de vente `sell_refund_coins` est celui du modèle d'élément ; il
  peut être nul pour certains objets, traités comme non vendables.
- La quantité « placée » compte les entrées de `Game::objects` par identifiant ;
  elle ne détaille pas les familles d'animaux ni les unités consommées
  (`inventory_consume_amount`), règle du cœur conservée telle quelle.
- Les écarts C40 restent ouverts (non traités ici car hors périmètre et non
  bloquants) : structure du panneau, onglets 2/5 vides, molette pendant les
  modales, barre de soldes à 2 devises, ligne debug F2.

## Branchements à intégrer (hors périmètre d'écriture)

1. **Sélection d'inventaire par identifiant** — dans `main.rs`, remplacer la
   variable `inv_sel: usize` (déclarée ~l.3149, utilisée ~l.3971-3996, 4889,
   5102, 5130) par `ui_shop::InventorySelection`.
   - Symbole : `ui_shop::InventorySelection` (`new`, `select`, `reconcile`,
     `selected`, `index`, `name`).
   - Appelant : `Panel::Collections` → `draw_collections(..., inv_sel, ...)`
     attend encore un `usize` : passer `selection.index()` **après**
     `selection.reconcile(&ui_shop::inventory_entries(sess.simulation(), cat))`
     à chaque image ou après chaque pose/vente/reprise ; sur
     `Selection::Row(i)` (onglet inventaire) appeler `selection.select(&entries, i)`.
   - Entrées/sorties : liste d'entrées, index cliqué ; rend l'identifiant
     sélectionné conservé. Erreur : aucune (bornage sur liste vide).
   - Test de bout en bout attendu : poser un objet (`Place`) puis rouvrir
     l'inventaire → même identifiant sélectionné, quantité mise à jour ; vente
     d'un autre objet → l'index glisse mais la sélection reste le bon
     identifiant. Modèles : `selection_follows_identifier_when_the_list_shrinks`,
     `empty_inventory_then_two_similar_items_keep_identifier_and_quantity`.
2. **Confirmation de vente P=33** — remplacer l'action directe `is_key_pressed(KeyCode::X)`
   / `sess.sell(si)` (~l.4130) et ajouter un bouton « Vendre » dans la fiche
   d'objet placé ou l'inventaire.
   - Symbole : `ui_shop::SaleState::request` / `cancel`, devis
     `ui_shop::sale_offer(sess.simulation(), cat, index)`, libellés
     `ui_shop::sale_action_label` / `sale_confirm_label`.
   - Signature : `request(&mut self, name: &str, offer: Option<SaleOffer>,
     commit: F) -> SaleOutcome` avec `F: FnOnce() -> Result<(), ()>`.
   - Entrées/sorties : nom d'élément, devis relu du cœur, transaction de vente ;
     `Armed`/`Refused(NonSellable|IndexChanged|RefundChanged|Unavailable|WriteFailed)`
     /`Committed { name, index, refund }`.
   - Gestion d'erreur : sur `Refused`, jouer `sfx_ui_denied` et ne rien
     modifier ; n'appeler `commit` (transaction `Simulation::sell` + sauvegarde
     dans un même `transaction::Batch`) qu'au 2e appui validé ; sur `Err(())`,
     restaurer l'instantané mémoire.
   - Test de bout en bout attendu : profil temporaire, 1er appui → modale sans
     débit ; Échap/Annuler → solde et objets inchangés ; 2e appui → une seule
     vente et un seul crédit ; double appui → une seule transaction ; écriture
     forcée en échec → objet et solde inchangés. Modèles :
     `sale_cancel_confirm_once_and_reopen_after_save`,
     `sale_double_activation_commits_once_and_write_failure_requires_rearm`,
     `sale_confirmation_revalidates_target_and_refund`.
3. **Affichage des états placé/disponible/non vendable** — `draw_collections`
   conserve sa signature ; exposer `inventory_entries` dans le rendu exige un
   paramètre ou une nouvelle `Selection::Sell` (dépend de `scene_ui.rs` et
   `main.rs`, laissés au coordinateur). À faire dans un lot d'intégration avec
   la capture #15 et une référence P=33 appariée.
4. **Rangement (`MessagePutAway`)** — `Session::store` reste inchangé ; si la
   confirmation P=33 doit aussi couvrir « ranger », réutiliser `SaleState` avec
   un devis dédié ou un état jumeau (hors périmètre C42).

## Prochaine vérification

1. Intégrer les points 1 et 2 ci-dessus, puis rejouer les cas obligatoires de
   bout en bout sur un profil temporaire : inventaire vide puis deux objets
   semblables, sélection conservée après pose et retour au monde, annulation,
   confirmation unique, réouverture après sauvegarde disque.
2. Avec un cache local et une capture #15 / P=33 fournie par l'orchestrateur,
   capturer l'inventaire et la confirmation à 1280×720, 938×522 et en format
   large ; sans capture comparable, laisser « non vérifié ».
3. Vérifier au journal les sons `sfx_ui_sell` / `sfx_put_away` / `sfx_ui_denied`
   et l'absence de double crédit lors d'appuis rapprochés.
