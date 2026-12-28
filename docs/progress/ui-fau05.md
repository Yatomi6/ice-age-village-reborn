# FAU05 — Animaux verrouillés et famille complète

Remise du 28 décembre 2026, base `e8e3698efe79e27693d889c62d75d6681e0038eb`,
branche `agent/ui-lot-hud-shop-2`, worktree `ui-lot-hud-shop-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

1. **Capacité de famille/grille intégrée au statut de carte (corrigé)** — la
   carte de boutique ne désactivait une entrée que sur refus de déblocage ou
   devis absent ; une famille/grille pleine laissait le prix et la zone
   `Buy` actifs alors que le résumé d'achat affichait « place insuffisante ».
   `entry_status_with_capacity(lang, ql, refusal, quote, listed, placeable)`
   réutilise `entry_status` puis, si `placeable == Some(false)`, désactive
   l'entrée et pose le motif localisé `capacity_label(lang, false)`
   (`MainHolidayGift_NotEnoughSpace`, repli localisé). `draw_shop` calcule la
   capacité via `placement_capacity` (grille du cœur + empreinte `21_001`) et
   l'utilise pour la carte comme pour la fiche de détail. `placeable == None`
   (empreinte inconnue) ne verrouille pas. Provenance : `placement_capacity`,
   `capacity_label`, `purchase_summary` (C41/B3) ; confiance élevée.
2. **Statut, icône et libellé uniques** — le motif de carte, le motif du
   résumé et `can_buy` sortent de la même règle de priorité (déblocage,
   devis absent, capacité). L'icône de devise reste lue par
   `entry_currency_slot` (devis du cœur sinon `21_002.flags`, BOUT04) et le
   libellé par `currency_label` ; une entrée verrouillée sans devis garde donc
   gland + « Buy with Acorns » au lieu de pièces.
3. **Réduction** — le devis du cœur (`quote`, membre/VIP) reste la seule
   source du prix ; le tarif indicatif `21_002` n'est affiché que sans devis
   et ne facture jamais. Aucun branchement `main.rs`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Animal achetable (devis 1 000, place libre) | `draw_shop` carte/détail | `entry_status_with_capacity`, `purchase_summary` | `Simulation::quote`, `Grid`, `21_001` | Prix 1,000, aucun motif, `can_buy = true` | Conforme | Élevée (test) |
| 2 | Réduction membre/VIP (devis 850, indicatif 1 000) | idem | `entry_status_with_capacity` | Devis du cœur | Affiche 850, achetable | `price = 850`, `can_buy = true`, coût résumé 850 | Élevée (test) |
| 3 | Famille/grille pleine (`placeable = false`) | idem | `entry_status_with_capacity`, `placement_capacity` | Grille du cœur | Carte désactivée, motif capacité identique au résumé | `locked = true`, motif « Not enough space » sur carte et résumé, `can_buy = false` | Élevée (test) |
| 4 | Empreinte inconnue (`placeable = None`) | idem | `entry_status_with_capacity` | `21_001` absent | Pas de faux verrou | `locked = false`, aucun motif | Élevée (test) |
| 5 | Verrou de niveau (`LevelTooLow 7`) sans devis | idem | `entry_status_with_capacity`, `purchase_summary` | `21_002.category` + niveau | Motif niveau prioritaire, prix indicatif lisible, aucun achat | `locked = true`, « Level 7 », prix 1,200, `can_buy = false` | Élevée (test) |
| 6 | Entrée verrouillée sans devis, `flags = 1` | idem | `entry_currency_slot`, `currency_label` | `21_002.flags` | Icône gland + libellé de gland, pas de pièces | `Some(1)`, `currency_is_acorn = true`, « Buy with Acorns » | Élevée (test) |
| 7 | Placement réel | `draw_shop` | `placement_capacity` | `Grid::first_free` | `true` si une empreinte libre existe, `false` si pleine | Couvert par `placement_capacity_follows_the_core_grid` (existant) | Élevée (test existant) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `entry_status_with_capacity`, usage
  dans `draw_shop`, test
  `animal_purchase_status_links_family_capacity_discount_and_lock`.
- `docs/progress/ui-fau05.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::animal_purchase_status`
  → `1 passed; 0 failed`.
- Vérifications de remise (`cargo test -p reborn-app`, `./dev build`,
  `./dev smoke`, `./dev agent check`, `./dev guard`) dans la note de lot.

## Limites

- Aucun rendu pixel : le tracé du cadenas et du badge exige `Ui`/`Atlas`
  Macroquad ; le test vérifie les états, motifs et l'icône logique.
- La « capacité de la famille » est celle de la grille de placement du cœur
  (`Grid::first_free`), seule règle de place disponible côté client ; la
  limite de taille de famille par espèce n'est pas décodée (reste ouverte).
- La remise de réduction est celle du devis du cœur (`family_member_price` /
  VIP) ; aucun pourcentage n'est recalculé dans `ui_shop.rs`.
- Les routes P=13/P=21 restent ouvertes (SRC06 R3/R5).

## Branchement `main.rs`

Aucun requis : `draw_shop` garde sa signature ; `entry_status_with_capacity`
est interne au module et remplace `entry_status` dans le dessin de carte. Le
résumé de détail (`purchase_summary_for`) inchangé porte déjà la capacité.

## Prochain contrôle

FAU06 (passage de la vente au village) et BOUT07 (confirmation, refus,
annulation) réutilisent `entry_status_with_capacity` et `purchase_summary` ;
vérifier à l'écran, avec cache local et profil isolé, une carte d'animal sur
une grille pleine puis libérée.
