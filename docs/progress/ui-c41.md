# C41 — Confirmation et achat en monnaie virtuelle

Branche `agent/ui-c41`, base `1e0c0d2b556bdc558d954fd140dd7a78d0b78566`
(main propre). Prérequis C40 vérifié ancêtre de `HEAD` (`dbb54ad`, fusion
`fde2cb8`) : motifs d'indisponibilité, bouton désactivé, pagination, onglets,
liste vide et catégorie ≠ palier. Aucun autre travail lancé, aucun cache local
modifié, aucune capture ni contenu propriétaire dans Git.

## Périmètre livré

- `crates/reborn-app/src/ui_shop.rs` : résumé d'achat (coût, solde, devise,
  capacité, motif de refus), machine de confirmation/revalidation et 9 tests
  neufs (21 au total dans le module).
- `docs/progress/ui-c41.md` : cette note.

Aucun autre fichier modifié (`mutations.rs`, `transaction.rs`, `main.rs` non
touchés, lus en lecture seule). Le parcours de clic réel reste porté par
`main.rs` : les branchements nécessaires sont décrits en fin de note
(**à intégrer**).

## Décisions et provenance

| Sujet | Implémentation | Provenance | Confiance |
|---|---|---|---|
| Devis du cœur | `purchase_summary_for` lit `item_cost = Simulation::quote(name, 0)` et `Simulation::balance(slot)` ; aucun prix ni solde recalculé dans le rendu | `reborn-core::simulation::{quote, balance}`, `21_002` | élevée |
| Coût / solde / devise | `PurchaseSummary { cost, balance, currency, … }` ; devise par slot (`MarketBuyWithCoins`, `MarketBuyWithCash`, `MarketBuyWithHearts`) | clés `.LANG` existantes (`docs/design/ui-reborn-libelles.md` §3.2) | élevée |
| Motif de refus | Déblocage (`MarketItemUnlockLevel` / quête / `?`), devis absent (`MessageItemIsLocked` → `MarketItemSoldOut` → `?`), solde insuffisant (`MarketNeedMoreCoins` / `MarketNeedMoreCash`), capacité (`MainHolidayGift_NotEnoughSpace`) | clés `.LANG` existantes + `entry_status` C40 | élevée |
| Capacité de placement | `placement_capacity` interroge `Grid::first_free` (règle V1 du cœur) avec l'empreinte `21_001` ; libellé `MessagePlace` si place, sinon `MainHolidayGift_NotEnoughSpace` ; `None` si empreinte inconnue | `reborn-core::village::Grid::first_free`, `reborn-formats::tables::ElementDef` | élevée sur le mécanisme, moyenne sur le libellé d'état « place disponible » |
| Confirmation en deux temps | `PurchaseState::request` : 1er appui = armement, 2e appui sur le même article = revalidation puis **appel unique** de la transaction `commit` | PC-11 existant, `main::PurchaseConfirm` lu en lecture seule | élevée (test) |
| Prix/devise changé | Au 2e appui, tout écart `slot` ou `amount` entre devis armé et devis relu désarme et renvoie `PriceChanged`/`SlotChanged` **sans débit** | exigence fiche C41 | élevée (test) |
| Solde | Juste suffisant (`solde == coût`) accepté ; insuffisant (`solde < coût`) refusé sans armer ni débiter | `MarketNeedMore*`, `Simulation::balance` | élevée (test) |
| Annulation | `PurchaseState::cancel` vide l'armement ; l'appui suivant réarme sans acheter | PC-11 | élevée (test) |
| Double appui | Après validation, l'état est désarmé : un appui supplémentaire ne déclenche pas une seconde transaction | exigence fiche C41 | élevée (test) |
| Échec d'écriture | `commit` en `Result<(), ()>` : sur `Err`, `WriteFailed`, état désarmé, aucun débit (le débit n'est appliqué que par une transaction réussie) | exigence fiche C41, `transaction::Batch` lu en lecture seule | élevée (test) ; intégration atomique **à faire** dans `main.rs` |
| Affichage | La modale de confirmation affiche coût et solde avec icône de devise, libellé de devise, capacité et motif ; bouton « Oui » désactivé et sans zone de touche si `can_buy == false` ; la fiche détail utilise le même résumé | `draw_shop` + `ShopLayout` | élevée (code/test layout) ; rendu visuel **non vérifié** |
| Aucun achat réel | Aucun réseau, paiement, fichier ni profil touché ; tests sur portefeuille synthétique `TestWallet` | fiche C41 | élevée |

Interfaces C40 conservées : `SHOP_PAGE`, `SHOP_COLUMNS`, `StoreTab`,
`ShopLayout`, `ShopCardLayout`, `InventoryLayout`, `CollectionsLayout`,
`scroll_to_show`, `scroll_by`, `unlocked_counter`, `lock_badge`,
`item_description`, `collection_label`, `inventory_items`, `category_unlocked`,
`entry_status`, `draw_shop`, `draw_collections` — signatures inchangées.
Ajouts : `currency_label`, `insufficient_label`, `capacity_label`,
`placement_capacity`, `PurchaseSummary`, `purchase_summary`, `PurchaseOffer`,
`ArmedPurchase`, `PurchaseRefusal`, `PurchaseOutcome`, `PurchaseState`.

## Tableau des cas de recette

| # | Cas | Chemin / état initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Solde juste suffisant | `PurchaseState` armé, solde 500, devis 500 | 2e activation | 1 transaction, débit 500, solde 0 | conforme | `Simulation::balance/quote` + `MarketBuyWithCoins` | élevée | **vérifié (module)** ; parcours réel **à intégrer** | `exact_balance_purchase_commits_once_and_debits_once` |
| 2 | Solde insuffisant | solde 499, devis 500 | activation | refus `Insufficient`, aucun armement, aucun débit, motif localisé | conforme | `MarketNeedMoreCoins`/`Cash` | élevée | **vérifié (module)** ; à intégrer | `insufficient_balance_refuses_without_debit_or_pending`, `purchase_summary_shows_cost_balance_currency_capacity_and_reason` |
| 3 | Prix changé | armé à 500, devis relu 600 | 2e activation | `PriceChanged { 500, 600 }`, désarmé, aucun débit ; nouvel armement nécessaire | conforme | cœur `quote` | élevée | **vérifié (module)** ; à intégrer | `price_change_requires_a_new_confirmation_and_debits_nothing` |
| 4 | Annulation | armé, `cancel()` | fermer/Échap puis réactivation | état désarmé, aucun débit ; réactivation réarme | conforme | PC-11 | élevée | **vérifié (module)** ; à intégrer | `cancel_clears_confirmation_without_any_debit` |
| 5 | Double appui | 2 activations rapprochées | 1er + 2e appui, puis 3e | une seule transaction, un seul débit ; 3e appui réarme sans racheter | conforme | PC-11 | élevée | **vérifié (module)** ; à intégrer | `double_activation_commits_exactly_one_transaction` |
| 6 | Échec d'écriture | armé, `commit` renvoie `Err` | 2e activation | `WriteFailed`, solde inchangé (500), aucun débit, désarmé ; reprise après réarmement | conforme | `transaction::Batch` (lu) | élevée | **vérifié (module)** ; écriture réellement atomique **à intégrer** | `write_failure_leaves_balance_untouched_and_requires_rearm` |
| 7 | Entrée verrouillée / devis absent | `locked = true` ou devis `None` | activation | `Locked`/`Unavailable`, aucun armement, aucun débit | conforme | `.LANG` + `21_002` | élevée | **vérifié (module)** | `locked_unavailable_and_no_capacity_never_arm_or_debit` |
| 8 | Capacité de placement | grille libre / pleine / empreinte 3×3 sur grille 2×2 / empreinte inconnue | `placement_capacity` | `Some(true)` / `Some(false)` / `None`, motif `MainHolidayGift_NotEnoughSpace` | conforme | `Grid::first_free` (V1) | élevée | **vérifié (module)** ; rendu **non vérifié** | `placement_capacity_follows_the_core_grid` |
| 9 | Affichage coût/solde/devise/capacité/motif | `purchase_summary` + `draw_shop` | ouverture fiche / confirmation | 5 informations localisées, bouton Oui désactivé si refus | helpers conformes ; rendu non observé | `.LANG`, layout `ShopLayout` | élevée sur code, **non vérifié** visuellement | **vérifié (module)** ; rendu **non vérifié** | `purchase_summary_shows_cost_balance_currency_capacity_and_reason`, `shop_layout_fits_reference_and_window_sizes` |
| 10 | Panneau C21 P=43 | confirmation d'achat en espèces / erreur réseau (`MessagePleaseWait`, `Network_Error_Timeout`, `MessageCashConfirmYes/Cancel`) | contrôle de périmètre | aucun achat virtuel ici ; flux IAP réel hors périmètre et interdit | écarté | `research/64-ui-panneaux.md` l.125 | élevée | **sans objet justifié** (achat externe, pas monnaie virtuelle ; aucun paiement réel) | — |
| 11 | Panneau C21 P=112 | alertes glands (`MainAlerts_Acorn_Confirmation`, `MainOnLabel`, `MainOffLabel`) | contrôle de périmètre | réglage d'alertes, aucun rapport avec la confirmation d'achat | écarté | `research/64-ui-panneaux.md` l.194 | élevée | **sans objet justifié** (réglage, hors boutique/achat) | — |
| 12 | Concordance visuelle 1:1 (1280×720, 938×522, format large) | aucune capture P=13/P=43/P=112 attribuée, pas de cache d'assets dans le worktree (`ui font 1_000 not loaded`) | comparaison pixels | confrontation à référence identique | aucune observation comparable | — | — | **non vérifié** | — |
| 13 | Écarts C40 (structure 9 onglets vs 2/12 slots, onglets 2/5 vides, molette modale, 2 devises au lieu de 3, ligne F2) | état inchangé | contrôle | hors périmètre C41 sauf blocage du parcours | non bloquant pour confirmation/achat | `docs/progress/ui-c40.md` | élevée | **différent** (documenté, non résolu) | — |

Cas sans objet : paiement/réseau/sauvegarde réelle (aucune simulation ni I/O
dans le module), erreur de licence/format (hors module).

## Commandes réellement lancées

- `git status --short`, `git rev-parse HEAD`, `./dev agent status`,
  `./dev agent conflicts --mine` : worktree propre, `HEAD =
  1e0c0d2b556bdc558d954fd140dd7a78d0b78566`, `0 shared path(s)`.
- `rustfmt --edition 2021 crates/reborn-app/src/ui_shop.rs` (fichier touché
  uniquement).
- `bash tools/agent.sh env cargo test --locked -p reborn-app` : **166
  réussis, 0 échec** (21 dans `ui_shop`, dont 9 neufs).
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets` :
  aucun avertissement dans `ui_shop.rs` (avertissements préexistants
  `main.rs`/`ui_tutorial.rs` inchangés).
- `./dev build` : succès (2 avertissements `dead_code` préexistants,
  `ui_tutorial.rs`).
- `./dev smoke` : 120 images, mode 0, 1280×720, `923.1 FPS`, profil temporaire
  sans cache utilisateur (`shop table 21_002: 0 effective prices`, `ui font
  1_000 not loaded`, audio muet). Le smoke ne valide ni le parcours d'achat ni
  le rendu de la boutique.

Échecs rencontrés : brouillon initial de `purchase_summary` avec variable de
solde masquée, corrigé avant la première compilation ; aucun échec de test.

## Limites et réserves

- **Parcours réel non branché** : `main.rs` utilise encore son
  `PurchaseConfirm` local et `attempt_buy`; il n'appelle pas `PurchaseState`,
  donc la revalidation de prix/devise et l'atomicité écriture+débit ne sont
  pas encore actives en jeu. Le module fournit l'API et les preuves de logique.
- **Rendu non visualisé** : aucune capture de référence P=13/P=43/P=112 et
  aucun cache d'assets chargé ici ; la nouvelle modale est prouvée par test de
  layout/fonctions, pas par pixel. **Non vérifié**.
- Le libellé de capacité « place disponible » réutilise `MessagePlace` faute
  de clé `.LANG` dédiée dans la boutique ; le cas « pas de place » utilise la
  clé existante `MainHolidayGift_NotEnoughSpace`. Confiance moyenne sur ce
  libellé (texte d'origine prévu pour les cadeaux).
- `placement_capacity` vérifie l'existence d'une place libre quelque part dans
  le village (`first_free`), pas la position du curseur de pose ; le refus de
  pose précis reste celui du cœur (`PlaceError::Blocked`).
- Les écarts C40 restent ouverts (non traités ici car hors périmètre et non
  bloquants pour la confirmation). Aucune capture de référence n'a été fournie.

## Branchements à intégrer (hors périmètre d'écriture)

1. **Machine d'achat** — dans `main.rs`, remplacer `PurchaseConfirm` par
   `ui_shop::PurchaseState` (`request`, `cancel`) et construire
   `PurchaseOffer { slot, amount, balance, placeable, locked }` à partir de
   `item_cost(sess.simulation(), name)`,
   `sess.simulation().balance(slot)`,
   `ui_shop::placement_capacity(sess.simulation().grid(), empreinte)` et
   `shop_unlock_refusal`. Entrées : nom d'article, devis cœur, solde, capacité,
   verrouillage ; sorties : `PurchaseOutcome::{Armed, Refused, Committed}`.
   Erreur : `PurchaseRefusal::WriteFailed` → toast localisé + son
   `sfx_ui_denied`, aucun débit.
2. **Transaction atomique débit + écriture** — `attempt_buy` doit exécuter le
   débit (`Simulation`/`Game::buy_and_place`) et la sauvegarde dans une même
   `transaction::Batch` : préparer l'écriture, publier le journal, puis
   seulement en cas de succès appliquer le débit à la session vivante (ou
   restaurer l'instantané mémoire en cas d'`Err`). Entrées : session, nom,
   placement, lot de sauvegarde ; sortie : `Result<usize, ()>` ; sur `Err`,
   renvoyer `Err(())` à `PurchaseState::request` et ne pas modifier le solde.
   Test de bout en bout attendu : profil temporaire, écriture forcée en échec
   → solde, stock et sauvegarde inchangés ; nouvelle tentative réussie →
   **un seul** débit.
3. **Branchement de l'affichage** — `draw_shop` utilise déjà
   `purchase_summary_for` (coût, solde, devise, capacité, motif) dans la fiche
   détail et la modale de confirmation ; aucune signature à changer. À
   vérifier en jeu : coût/solde/devise/capacité/motif visibles à 1280×720,
   938×522 et en format large, bouton Oui désactivé en cas de refus.
4. **Panneaux C21 P=43/P=112** — sans objet pour cet achat virtuel ; ne pas
   réutiliser P=43 pour un paiement réel (interdit par AGENTS.md §4).

## Prochaine vérification

1. Intégrer les points 1 et 2 ci-dessus, puis rejouer les 6 cas obligatoires
   de bout en bout sur un profil temporaire (soldes synthétiques 499/500/600,
   prix modifié entre armement et confirmation, Échap, double appui, écriture
   en échec).
2. Avec un cache local et une référence P=13 fournie par l'orchestrateur,
   capturer la modale à 1280×720, 938×522 et en format large ; sans capture
   comparable, laisser « non vérifié ».
3. Vérifier au journal les sons `sfx_ui_select/denied/confirm` et l'absence de
   double débit lors d'appuis rapprochés.
