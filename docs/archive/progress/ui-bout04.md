# BOUT04 — Prix, remises et icônes

Remise du 28 décembre 2026, base `dd6ae2169329a679be036b5bf56aeaa4a1ae0f1a`,
branche `agent/ui-lot-hud-bout`, worktree `ui-lot-hud-bout`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions et corrections

1. **Devise de l'icône sur une entrée sans devis (corrigé).** La carte et la
   modale déduisaient l'icône de gland par `slot != 0` sur le seul devis du
   cœur (`item_cost`). Quand le devis manquait (entrée verrouillée ou
   indisponible), l'icône retombait sur les pièces même pour une entrée
   `flags = 1` (glands). `entry_currency_slot` lit d'abord le slot du devis,
   puis à défaut le drapeau de `21_002` (`research/33 §2`, élevée : 0→pièces,
   1→glands, 2→slot 5, 3→slot 3, 5→slot 5). `currency_is_acorn` ne réserve
   l'icône de gland qu'au slot 1 ; les autres slots gardent l'icône de pièce
   en attendant un visuel dédié.
2. **Zone texte de `draw_currency` extraite** (`currency_text_area`) : le
   montant commence à 0,84 × `min(w, h)` alors que l'icône s'arrête à 0,74,
   garantissant l'absence de recouvrement. Le montant reste tronqué avec le
   plancher C37.
3. **Prix et états vérifiés** : coût nul réel (devis à 0) distinct d'une
   entrée indisponible (aucun devis, verrouillée et motivée), entier long
   formaté, promotion = montant du devis (pas le tarif indicatif), fonds
   insuffisants = motif localisé et `can_buy = false`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Entrée sans devis, `flags = 1` | `draw_shop` carte/modale | `entry_currency_slot` | Devis du cœur sinon `21_002.flags` | Icône de gland conservée | Avant : pièces ; après : slot 1 → gland ; devis prioritaire | Élevée (recherche 33 + test) |
| 2 | Coût nul (`quote = 0`) vs indisponible (`quote = None`) | `entry_status` | `shop_price_label` (main.rs), `entry_status` | Devis + `21_002.price` | « 0 » achetable d'un côté, verrouillé et motivé de l'autre | `locked = false`, prix `0`, achat possible ; `quote = None` → `locked = true`, motif `Item locked` | Élevée (test) |
| 3 | Entier long `u64::MAX` | `draw_currency` / `purchase_summary` | `scene_ui::counter`, `fit_label` | Devis/solde | Formaté avec séparateurs, borné à la zone texte | `18,446,744,073,709,551,615` ; texte tronqué si besoin aux 4 tailles | Élevée (test) |
| 4 | Promotion 3 000 → 2 000 | `entry_status`, `purchase_summary` | `shop_price_label` | Devis effectif vs tarif table | Affiche le devis | Coût `2,000`, `can_buy = true` | Élevée (test) |
| 5 | Fonds insuffisants (1 999 / 2 000 glands) | `purchase_summary` | `insufficient_label` | Solde du cœur | Motif dédié, aucun achat | `Need more Acorns`, `can_buy = false` | Élevée (test) |
| 6 | Icône et montant, 4 tailles | `draw_currency` | `currency_text_area` | Layout client | Icône à gauche sans recouvrir le texte | Texte ≥ bord icône + 0,74·côté ; conforme 938×522, 1168×730, 1280×720, 1024×768 | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `listed_currency_slot`,
  `entry_currency_slot`, `currency_is_acorn`, `currency_text_area` ;
  utilisation dans `draw_shop` (carte et confirmation) ; tests
  `shop_currency_slot_reads_quote_before_listed_flags`,
  `shop_price_states_cover_free_long_promotion_and_insufficient_funds`,
  `shop_currency_icon_and_amount_never_overlap_across_layouts`.
- `docs/progress/ui-bout04.md` : cette note.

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

- `skin.currency` ne dispose que de deux visuels (pièce, gland) : les slots 3
  et 5 (événement, cœur) gardent l'icône de pièce avec leur libellé `.LANG`
  propre (`currency_label`). Aucun visuel dédié n'est inventé.
- Le prix indicatif `21_002` reste affiché quand le devis manque (SRC06 O2) ;
  il ne facture jamais et l'entrée reste verrouillée avec son motif.
- Aucun rendu pixel : les assertions portent sur le devis, le formatage, le
  choix de slot et les zones texte/icône.

## Branchement `main.rs`

Aucun changement de signature. Pour un visuel de cœur/événement, il faudrait
étendre `textures::Skin::currency` (module dédié) et `draw_currency` ; test
attendu : slot 3/5 → visuel distinct sans modifier les slots 0/1.

## Prochain contrôle

EXT10 (offres et paiements simulés) réutilise `purchase_summary` et la
modale ; vérifier à l'écran, avec le cache local, l'icône des articles en
glands verrouillés par niveau.
