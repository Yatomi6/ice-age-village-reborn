# IC2 — Câblage complémentaire du client (main.rs)

Fiche d'intégration ouverte par le coordinateur (28 décembre 2026). Les modules
issus des lots C42/C46/C53 sont intégrés dans le dépôt mais leurs API ne sont
pas encore toutes appelées par `main.rs` (vérifié par grep : `SaleState`,
`InventorySelection`, `QuestSelection`, `NurseryRefusal`, `SlotAction`,
`p30_action_key` n'apparaissent que dans leurs modules). Objectif : les rendre
actives dans le client, sans toucher aux modules en cours de modification par
d'autres lots (`ui_shop.rs`, `ui_nursery.rs`, `ui_quests.rs`, `ui_reborn.rs`,
`scene_ui.rs`, `ui_hud.rs`, `textures.rs`, `ui_text.rs`).

## Contexte autonome

Dépôt Rust *Ice Age Village Reborn*, base `a81feaf0ce882cfb674dd8e17ceed6e2e2621c90`.
Lis AGENTS.md, crates/reborn-app/AGENTS.md, docs/developpement.md,
docs/orchestration.md, docs/progress/board.md,
docs/progress/tasks/ui/COORDINATION.md, docs/progress/ui-integration-1.md,
docs/progress/ui-c42.md, ui-c46.md, ui-c53.md et le code de `main.rs` +
modules concernés. Travail sans Ghidra, sans captures. Les modules cités sont
en lecture seule pour ce lot ; seule exception d'écriture : `crates/reborn-app/src/main.rs`
et `docs/progress/ui-integration-2.md`.

## Travail demandé

1. **C42 — vente/inventaire** : utiliser `ui_shop::SaleState`, `SaleOffer`,
   `sale_offer`, `SaleRefusal`, `SaleOutcome`, `InventorySelection`,
   `sale_action_label`, `sale_confirm_label` dans le parcours inventaire/vente
   de `main.rs`. Conservation de la sélection par identifiant, confirmation en
   deux temps, revalidation cible/montant, annulation, double appui = une seule
   transaction, échec d'écriture sans crédit. Le crédit/retrait reste fait par
   le cœur / la transaction existante ; aucune simulation dans le rendu.
2. **C46 — nurserie** : utiliser `p30_action_key`, `SlotAction`,
   `NurseryRefusal`, `slot_action_status`, `breed_refusal`, `sick_popup_text`,
   `abandon_prompt_text` dans les chemins de dessin/clic de la nurserie
   (`main.rs`). Cibler le nid touché, afficher les motifs localisés, ne pas
   inventer de coût quand la donnée manque, conserver les priorités de refus.
3. **C53 — quêtes** : remplacer l'index `quest_sel` de `main.rs` par
   `ui_quests::QuestSelection` (`new`, `open`, `select`, `leave_for_village`,
   `selected`) et l'utiliser dans l'ouverture, les flèches/clics, le dessin et
   le guidage. Le retour du village restaure la sélection.
4. Ne pas modifier les modules concernés (`ui_shop.rs`, `ui_nursery.rs`,
   `ui_quests.rs`) : si une API manque, décrire le besoin dans la note avec
   fonction, signature, site d'appel et test attendu.
5. Ajouter des tests de bout en bout dans `main.rs` : achat/vente annulé et
   confirmé une seule fois, échec d'écriture sans crédit, sélection inventaire
   stable, nurserie avec refus et bon nid, sélection de quête restaurée après
   retour du village.

## Périmètre et vérifications

- Autorisés : `crates/reborn-app/src/main.rs` et
  `docs/progress/ui-integration-2.md` uniquement.
- Interdits : tous les autres fichiers (modules en cours par d'autres lots,
  core/formats/render, manifestes, CI, board, PROGRESS.md, fiches, research,
  assets/sauvegardes/secrets).
- Vérifications : `bash tools/agent.sh env cargo test --locked -p reborn-app`,
  `./dev build`, `./dev smoke`, `./dev agent check`, `python3 tools/infra/links.py`,
  `.gitignore`, `tools/infra/guard.py`, `./dev guard`, commit ciblé, `./dev agent finish`.
- Note `docs/progress/ui-integration-2.md` : base, tableau API → appelant,
  décisions, tests exécutés, limites et points restants.
