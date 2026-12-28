# IC2 — Câblage complémentaire du client

28 décembre 2026 · `agent/ui-integration-2` · base `98a6eeb6e4538922682f96a7782ce258c4254c94`.

Seuls `crates/reborn-app/src/main.rs` et cette note changent. Les trois modules UI et le cœur sont utilisés en lecture seule. Pas de Ghidra, de capture ni de données propriétaires ajoutées.

## Parcours intégrés

| Lot et API | Appelant en production | Décision |
|---|---|---|
| C53 · `QuestSelection::new/open/select/selected` | boucle du client, ouverture avant `panel_shown`, flèches, `Selection::Row`, `draw_goals`, `quest_panel_action` | Restaurer la ligne au passage au journal pour toutes les voies d’ouverture. |
| C53 · `leave_for_village` | `quest_panel_action` (Guide) et `apply_quest_flow_input` (Destination confirmée au clavier ou au clic) | Conserver la ligne pendant le guidage. La cible dépend de `go_target`. |
| C46 · `SlotAction`, `NurseryRefusal`, `slot_action_status`, `breed_refusal`, `p30_action_key` | Entrée et `NurseryAction(i)` → `nursery_activate` → `nursery_feedback` | Même nid, horloge du cœur et familles du catalogue que `draw_nursery`. Refus localisé et son avant le libellé d’action. Le dessin existant désactive déjà les boutons refusés. |
| C46 · `sick_popup_text`, `abandon_prompt_text` | `NurseryDetail(i)` → `nursery_detail_text` → bannière | Information sur le nid classé Sick. Aucun effet de soin ou d’abandon. |
| C42 · `InventorySelection` | `inventory_rows`, flèches, ligne, pose, `draw_collections` | Réconcilier à l’ouverture et après pose. Filtrer les entrées disponibles pour suivre exactement l’ordre des cartes de stock. La galerie garde sa sélection indépendante. |
| C42 · `SaleState`, `SaleOffer`, `sale_offer`, `SaleOutcome`, `SaleRefusal` | village, X → `request_sale`, achat et vente → `TradeStorage::isolated` | Conserver le contrôle de cible de `world::Target` (index, nom, case). Relire le devis, puis vérifier la copie isolée et le retour de `Session::sell`. Publier après `persist_snapshot` uniquement. |
| C42 · `sale_action_label`, `sale_confirm_label` | `sale_prompt` et bannière persistante | X arme, X confirme, Échap annule. Changement de cible, pression du pointeur, panneau, rangement ou sortie du village désarment. Pas de vente sans police ou zone HUD. |

Le remboursement vient de `sell_refund_coins` via C42 (recherche 24, confiance élevée sur le champ). Aucun montant de jeu ajouté. La correspondance Sick et P=30 reste celle de C46 (recherches 22, 73 et 74, confiance moyenne). Les clés et la logique de quête suivent [C53](ui-c53.md). Les raccourcis et bannières sont des choix du client.

## Vérifications réalisées

- `git status --short`, `git rev-parse HEAD`, `./dev agent status`, `./dev agent conflicts --mine` avec zéro chemin partagé.
- Tests ciblés via `bash tools/agent.sh env cargo test --locked -p reborn-app` avec filtres `purchase_and_harvest` et `nursery_feedback`, puis suite de la crate sans filtre. 295 réussis, un audit facultatif ignoré.
- `purchase_and_harvest_then_guide_place_and_sell_once_after_durable_save` utilise un profil temporaire synthétique. Achat annulé, écriture refusée, achat unique, guidage de la deuxième quête vers un objet et retour, récolte, décalage de stock après pose, vente annulée, cible et montant périmés, erreur réelle avant publication sans crédit, réarmement, vente unique et appui supplémentaire. Relecture carte et solde sur disque.
- `nursery_feedback_follows_the_touched_nest_and_prioritizes_refusals` couvre trois nids encodés puis relus, index invalide, absence de famille, accélération sans prix, maladie et abandon. Le scénario de session appelle aussi `nursery_activate`.
- `./dev build`, `./dev smoke` (mode 0, 120 images synthétiques), `./dev agent check` (exécute `bash tools/check.sh`, tests du workspace, Clippy avec avertissements et 143 tests Python) et `python3 tools/infra/links.py` réussis. Une erreur de durée de vie lors de la mutualisation du stockage a été corrigée avant la passe finale.
- Relecture de `.gitignore` et `tools/infra/guard.py`, index ciblé, revue de `git diff --cached`, `./dev guard`. Remise par `./dev agent finish`, sans intégration ni publication.

## Limites et prochaine vérification

- Le smoke ne charge ni police ni son. Les tests exercent les gestionnaires du client sans injecter de touches ou de clics dans une fenêtre. Vérifier ensuite les entrées avec profil privé et cache local. Aucun verdict visuel.
- Vente accessible par X sur objet placé. Pour une confirmation tactile P=33, prévoir dans le lot UI `ui_shop::draw_sale(hits: &mut Rows, ui: &Ui, offer: &ArmedSale, fx: Effect)` à la place de la bannière. Tester annulation, double clic et absorption du clic par la modale. Le rendu actuel de l’inventaire énumère uniquement le stock.
- Le cœur ne fournit pas de coût ni d’échéance décodés. Prévoir `Nursery::deadline_ms(index: usize) -> Option<u64>` et `Simulation::nursery_quote(index: usize) -> Option<(u8, u64)>` dans `nursery_activate` et `draw_nursery`. Tester juste avant, à et après échéance, puis solde insuffisant et prix absent. Pour une mutation effective, prévoir `Session::nursery_action(index: usize, action: NurseryAction, now_ms: u64) -> Result<(), NurseryError>` avec types du cœur, à appeler après confirmation. Tester refus sans débit et nid voisin inchangé. Le client affiche uniquement un retour localisé.
- L’échec testé précède la publication du journal. Après publication, la reprise relève de la transaction existante. Aucune panne disque tardive simulée. La persistance indépendante du bloc de stock reste hors IC2.
