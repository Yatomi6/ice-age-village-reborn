# C40 — Boutique et navigation du catalogue (P=13)

Branche `agent/ui-c40`, base `7470f415b75519e25caaff3442fa25e189322b97` (main
propre). Prérequis vérifiés ancêtres de `HEAD` : C31 (`5b444b8`, dossier
P=13), C32 (`f571414`, préparation), C37 (`f41e221`, composants et
typographie). Aucun autre travail lancé, aucun cache local modifié, aucune
capture ni contenu propriétaire dans Git.

## Périmètre livré

- `crates/reborn-app/src/ui_shop.rs` : correctifs de la boutique P=13 et
  6 tests neufs (12 au total dans le module).
- `docs/progress/ui-c40.md` : cette note.

Aucun autre fichier modifié. `main.rs` n'est pas touché : les branchements
nécessaires sont listés en fin de note (**à intégrer**).

## Décisions et défauts corrigés

| Sujet | Correctif | Provenance | Confiance |
|---|---|---|---|
| Motif d'indisponibilité | `ShopEntryStatus` + `entry_status` : refus de niveau (`MarketItemUnlockLevel`), refus de quête/condition inconnue (`unlock_refusal_text`, repli `MessageQuestionMark`) et devis indisponible (`MessageItemIsLocked` → `MarketItemSoldOut` → `?`) produisent tous un motif localisé ; la carte affiche cadenas + motif et l'achat n'a plus de zone de touche | `.LANG` (clés présentes, vérifiées en lecture seule : `MarketItemUnlockLevel`, `MessageItemIsLocked`, `MarketItemSoldOut`, `MessageQuestionMark`) ; `unlock_refusal_text` existant | élevée (clés + code) |
| Bouton désactivé | **défaut corrigé** : `draw_button` forçait `enabled = true` dans `ui_reborn::action` ; il transmet désormais l'état réel. La fiche détail garde le libellé `MainMiscBuy` même désactivée (avant : bouton muet) | `ui_reborn::action(enabled)` | élevée (test) |
| Pagination | `shop_page_window(total, scroll, page)` remplace les bornes inline : dernière page ancrée sur la fin (`total - page`), jamais de page vide, première page incomplète si `total < page` | code courant | élevée (test) |
| Colonne d'onglets | `tab_window(active, total, visible)` extrait ; chevrons tracés atténués et **sans zone de touche** quand tous les onglets tiennent dans la colonne | code courant ; `SHOP_CATEGORY_KEYS` (9 clés, sections 0…8) | élevée (test) |
| Filtre de catégorie | `category_items(shop, cat)` partagé par le dessin et `category_unlocked` : un seul point de filtrage | `shop_category` (préfixe, confiance moyenne, research/30 §4) | élevée sur le code, **moyenne** sur l'affectation onglet |
| Liste vide | `empty_list_label` (clé `MessageCollectionItemLocked`, repli `?`) pour la boutique **et** l'inventaire (l'inventaire vide n'affichait rien) | clé `.LANG` existante, déjà utilisée par `main.rs` l. 4045 | élevée (test) |
| Catégorie ≠ palier | test de non-régression : `21_002.category` reste un palier (prix/niveau lu par `check_element_unlock`), pas l'onglet ; un onglet porte plusieurs paliers, un palier se répartit sur plusieurs onglets | `check_element_unlock`, research/71 §4, research/72 §4.1 | élevée (test) |

Interfaces conservées : `SHOP_PAGE`, `SHOP_COLUMNS`, `StoreTab`, `ShopLayout`,
`ShopCardLayout`, `InventoryLayout`, `CollectionsLayout`, `scroll_to_show`,
`scroll_by`, `unlocked_counter`, `lock_badge`, `item_description`,
`collection_label`, `inventory_items`, `category_unlocked`, `draw_shop`,
`draw_collections` — signatures inchangées, `main.rs` compile sans
modification.

## Tableau des cas de recette (fiche C40)

| # | Cas obligatoire | État initial / action | Attendu | Observé | Source | Verdict |
|---|---|---|---|---|---|---|
| 1 | Parcourir chaque onglet | `category_items` sur 9 onglets, `tab_window` sur 4 slots visibles | chaque article dans un seul onglet, onglet actif toujours visible, partition exacte | conforme (`shop_tabs_cover_every_category_in_order`) | `SHOP_CATEGORY_KEYS`, `shop_category` | vérifié (module) ; rendu **non vérifié** |
| 2 | Liste vide | boutique : onglet 2 (Nouveautés) et 5 (Amis) sans article ; inventaire vide | libellé localisé centré, jamais de grille muette | conforme (`empty_list_shows_a_localized_placeholder`) | `MessageCollectionItemLocked`, `MessageQuestionMark` | vérifié (module) |
| 3 | Première page incomplète | `shop_page_window(4, 0, 6)` | `0..4`, aucune cellule fantôme au-delà du contenu | conforme (`first_and_last_pages_never_overflow_the_grid`) | code courant | vérifié (module) |
| 4 | Dernière page incomplète | `total = 7, 20`, défilement maximal | fenêtre ancrée `total - page` (`1..7`, `14..20`), jamais de page vide, `len ≤ 6` | conforme (même test, balayage `total 0..25 × scroll 0..30`) | code courant | vérifié (module) |
| 5 | Retour d'une fiche sans perdre le défilement | `scroll = 6`, 12e article sélectionné, ouverture `Info` puis `DetailClose` | même fenêtre `6..12`, sélection toujours visible ; dernière page `14..20` conservée | conforme (`returning_from_a_detail_keeps_the_page_scroll`) | `page_window` dérivée de `shop_scroll` | vérifié (module) ; **réserve** : la molette de `main.rs` défile encore pendant la fiche ouverte (à intégrer, § ci-dessous) |
| 6 | Entrées indisponibles désactivées avec motif | entrée achetable (35 000), niveau requis 7, devis absent, refus de quête, condition inconnue, `.LANG` vide | achetable : `locked = false`, pas de motif ; sinon `locked = true` + motif localisé ; prix toujours lisible | conforme (`unavailable_entries_are_disabled_with_a_localized_reason`) | `.LANG` + `unlock_refusal_text` | vérifié (module) |
| 7 | Catégorie vs palier de prix | 3 entrées `21_002` : palier 5 sur deux onglets, onglet 0 sur deux paliers | onglet ≠ palier ; déblocage par niveau seul | conforme (`shop_tab_is_distinct_from_the_price_tier`) | `check_element_unlock` | vérifié (module) |
| 8 | Concordance visuelle 1:1 (1280×720, 938×522, format large) | aucune capture de référence P=13 attribuée à cette tâche, pas d'assets dans ce worktree (`ui font 1_000 not loaded`) | comparaison pixels | aucune observation comparable | — | **non vérifié** |
| 9 | Écarts C31 non résolus (§ « Écarts ouverts ») | panel P=13 original = 2 onglets, grille 2×6 horizontale | fiches de l'asset `19` | écart ouvert, hors périmètre `ui_shop.rs` seul | research/71 §2/§5/§6 | **différent** (documenté, non résolu) |

Cas sans objet : paiement/réseau/sauvegarde (aucune simulation dans le
rendu) ; erreur d'E/S (aucune lecture de fichier dans `ui_shop.rs`).

## Écarts ouverts (constatés, non résolus par C40)

1. **Structure du panneau (écart 1:1 majeur)** — research/71 (C31, élevée)
   établit que P=13 comporte **deux** onglets (`MessageInventory_Title`,
   `MessageCollection_Title`) et une grille **2×6 = 12 slots** défilant
   horizontalement (`UI+0x864`), chaque carte portant aperçu, nom localisé,
   quantité `x%i` et libellé `MessagePlace`, sans aucune chaîne
   `Mainstore_category_*` dans le binaire. Le module implémente encore les
   **9 onglets de catégories** et la grille 3×2 issus de C10 (gabarit Reborn
   en pourcentages, research/72 §3.3). Réécrire le panneau exige (a) le
   lecteur de fiches du bloc P=13 de l'asset `19` dans `reborn-formats` (hors
   périmètre d'écriture) et (b) un nouveau câblage `main.rs`. **À décider par
   l'orchestrateur** ; aucun libellé ni position inventés ici.
2. **Onglets sans article** — la table de préfixes `shop_category`
   (`main.rs` l. 1408) n'attribue aucun élément aux onglets 2 (Nouveautés) et
   5 (Amis) : ils restent vides en jeu. La correspondance produit ↔ onglet
   n'est pas décodée (confiance moyenne, research/72 §6) ; corriger exige une
   table `21_002` décodée et `main.rs`.
3. **Molette pendant les modales** — `main.rs` l. 3661-3673 ne teste que
   `!popup` : la grille défile derrière la fiche ouvert ou la confirmation
   armée. Correctif proposé : `&& !shop_detail && shop_confirm.pending.is_none()`.
4. **Barre de soldes** — le panneau dessine 2 devises (`ui_reborn::balances`)
   alors que les captures R12 (#6–#9) en montrent 3 (pièces, glands, cœurs) ;
   résolution hors `ui_shop.rs` (sprites B, research/71 §9).
5. **Ligne de debug `[C10] boutique …`** (F2) conservée : paramètre `debug`
   de l'interface existante ; sa suppression est une décision client
   (research/72 §8).

## Commandes réellement lancées

- `git status --short`, `git rev-parse HEAD`, `./dev agent status`,
  `./dev agent conflicts --mine` : worktree propre, `HEAD =
  7470f415b75519e25caaff3442fa25e189322b97`, `0 shared path(s)`.
- `rustfmt --edition 2021 crates/reborn-app/src/ui_shop.rs` (fichier touché
  uniquement).
- `bash tools/agent.sh env cargo test --locked -p reborn-app` : **151
  réussis, 0 échec** (12 dans `ui_shop`, dont 6 neufs).
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop` :
  12 réussis.
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets` :
  aucun avertissement dans `ui_shop.rs` (avertissements préexistants
  `reborn-formats`/`reborn-core`/`ui_tutorial` inchangés).
- `./dev build` : succès (2 avertissements `dead_code` préexistants,
  `ui_tutorial.rs`).
- `./dev smoke` : 120 images, mode 0, 1280×720, `120 frames 949.3 FPS`,
  sans cache utilisateur (`shop table 21_002: 0 effective prices`,
  `ui font 1_000 not loaded`, audio muet). Le smoke ne valide ni le parcours
  ni le rendu réel de la boutique.
- `./dev guard` et `./dev agent check` : voir section Remise.

Échecs rencontrés : un avertissement Clippy `needless_lifetimes` sur
`category_items`, corrigé avant la passe finale.

## Limites et réserves

- **Rendu non visualisé** : aucun cache d'assets chargé dans ce worktree ;
  les correctifs sont prouvés par tests de fonctions et par lecture de code,
  pas par capture. Aucune capture de référence P=13 n'était fournie pour
  cette tâche : comparaison pixel **non vérifiée**.
- Les helpers ajoutés (`entry_status`, `shop_page_window`, `tab_window`,
  `category_items`, `unavailable_label`, `empty_list_label`) sont branchés
  dans `draw_shop`/`draw_collections`, mais le parcours réel (clics, sons,
  transitions) reste **à intégrer** (`main.rs` interdit d'écriture ici).
- Le motif de refus de quête s'affiche via `unlock_refusal_text`, qui dépend
  du `QuestLog` de la session ; aucune table de boutique actuelle ne produit
  ce refus (`check_element_unlock` ne renvoie que `LevelTooLow`), le cas est
  testé au niveau de `entry_status`.

## Branchements à intégrer (hors périmètre d'écriture)

1. **Molette bloquée pendant une fiche/confirmation** — appelant `main.rs`
   l. 3661 (`if panel == Some(Panel::Shop) && !popup`). Ajouter
   `&& !shop_detail && shop_confirm.pending.is_none()`. Entrées :
   `shop_detail: bool`, `shop_confirm.pending: Option<String>`. Sortie :
   aucune (effet sur `shop_scroll`). Erreur : aucune. Test de bout en bout :
   ouvrir la boutique, sélectionner un article (`Info`), tourner la molette,
   fermer la fiche (`Échap`) → même page que celle affichée à l'ouverture.
2. **Répartition onglet ↔ article** — `main.rs` `shop_category` (l. 1408) et
   `shop.iter().filter(|n| shop_category(n) == shop_cat)` (l. 3666, 3845,
   3883, 4954, 4975) : remplacer par `ui_shop::category_items(&shop, shop_cat)`
   pour un filtrage unique. Entrées : `&[String]`, `usize` ; sortie :
   `Vec<&String>` ; erreur : aucune. Test attendu : les 9 onglets parcourus
   au clavier (`Gauche`/`Droite`) affichent la même liste que les cartes
   visibles.
3. **Motif et bouton désactivés** — déjà actifs dès le rebuild de
   `ui_shop.rs` (aucun changement de signature). Test de bout en bout :
   niveau 1, ouvrir un onglet avec un article de palier > 1 → cadenas et
   motif `MarketItemUnlockLevel` sur la carte, ouverture de la fiche →
   bouton `MainMiscBuy` visible mais atténué, clic au centre → aucun achat,
   `sfx_ui_denied` attendu.
4. **Réécriture 1:1 du panneau P=13** — non livrée : voir « Écarts ouverts »
   1. Prérequis : lecteur de fiches (bloc P=13 de l'asset `19`) dans
   `reborn-formats` + `ShopPanel` en repère logique 640, puis branchement
   `main.rs`/`scene_ui.rs` (`Panel::Shop` → 2 onglets, 12 slots, `MessagePlace`).

## Prochaine vérification

1. Intégrer les points 1 et 2 ci-dessus, relancer `./dev build`/`./dev smoke`
   avec un cache local, puis capturer la boutique à 1280×720, 938×522 et en
   format large pour confronter chaque onglet, l'état vide, la dernière page
   et la fiche objet à une référence fournie (aucune ne l'a été ici).
2. Trancher l'écart 1:1 structurel (9 onglets Reborn vs 2 onglets/12 slots
   de P=13) : si la cible reste la parité, ouvrir un lot `reborn-formats` +
   `ui_shop.rs` + `main.rs` dédié.
3. Vérifier au journal les sons `sfx_ui_open/close/select/denied/confirm` sur
   le parcours clavier/souris réel.
