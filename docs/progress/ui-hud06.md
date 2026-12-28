# HUD06 — Monnaies et boutons associés

Remise du 28 décembre 2026, base `dd6ae2169329a679be036b5bf56aeaa4a1ae0f1a`,
branche `agent/ui-lot-hud-bout`, worktree `ui-lot-hud-bout`.
Écriture limitée à `crates/reborn-app/src/ui_hud.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Réserves SRC04 et décisions

- Les ancrages à droite (`Δ`) et le recentrage client de la rangée haute
  restent de confiance moyenne ; HUD06 ne change pas la géométrie décodée.
- Les icônes de pièces et de glands sont supposées portées par la frame 3 de
  la barre droite (`ui_hud.rs` §4) ; SRC02 S17 laisse leur identité visuelle
  ouverte. Aucun `skin.currency` n'est ajouté pour ne pas produire de double
  dessin : le point reste documenté, pas tranché.
- **Aucun défaut établi dans le périmètre** : les soldes, icônes, compteurs
  et cibles `+` sont reliés aux bonnes données (`coins`, `acorns`,
  `scene_ui::counter`) et aux deux emplacements distincts. Des tests de
  régression couvrent zéro, très grands nombres, gain simultané, langue longue
  et absence de recouvrement entre texte et bouton voisin aux quatre tailles.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Soldes 0 et `u64::MAX`, gain simultané | `main.rs` → `ui_hud::draw_hud` | `scene_ui::counter`, `hud_text_layout` | `game.coins` / `game.acorns`, format milliers | Texte lisible, borné puis tronqué `...` | Conforme aux 4 tailles (`hud_currency_boxes_keep_values_plus_buttons_and_targets_distinct`) | Élevée (test) |
| 2 | Deux boutons `+` et soldes voisins | `draw_hud` §4, `scene_ui::village_controls` | `HudLayout::hit`, `draw_hud` | Fiches 59/60 et 6/11 (research/68 §4) | Textes centrés sans mordre le `+` ; centres des deux cibles distincts | Écart des boîtes décodées ≤ 1 unité (glands 855 / `+` 854) ; texte centré arrêté avant le bouton ; aucune cible ne contient le centre de l'autre | Élevée (calcul + test) |
| 3 | Libellé long synthétique (4×40 car.) | `draw_hud` → `draw_hud_text` | `fit_label` | Largeur `w − 6` des fiches 59/60 | Échelle ≥ 0,55 puis `...`, largeur bornée | Conforme aux 4 tailles | Élevée (test) |
| 4 | Clic sur chaque `+` | `scene_ui::village_hit` | `village_controls` | Client : les deux ouvrent `Screen::Shop` (cible d'origine mode 0/1 non décodée) | Deux cibles distinctes, même destination client | `Some(Action::Open(Screen::Shop))` aux centres des deux cibles | Moyenne (cible mode 0/1 ouverte) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_hud.rs` : test
  `hud_currency_boxes_keep_values_plus_buttons_and_targets_distinct`.
- `docs/progress/ui-hud06.md` : cette note.

## Commandes réellement exécutées

- `git status --short`, `git rev-parse HEAD`, `./dev agent conflicts --mine`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_hud::tests`
  → `25 passed; 0 failed`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app`
  → `312 passed; 0 failed; 1 ignored`.
- `bash tools/agent.sh env rustfmt --edition 2021 crates/reborn-app/src/ui_hud.rs`.
- Vérifications de remise (`./dev build`, `./dev smoke`, `./dev agent check`,
  `./dev guard`) consignées dans la note du lot.

## Limites

- Identité visuelle des icônes de monnaie non vérifiée (frame 3 supposée) ;
  aucun rendu pixel.
- Les deux boutons `+` ne distinguent pas le mode 0/1 (pièces/glands) : la
  cible d'origine reste hors périmètre (`scene_ui.rs` / `main.rs`).

## Branchement `main.rs`

Aucun changement nécessaire : `draw_hud` conserve sa signature. Un branchement
futur pour distinguer pièces/glands demanderait un mode dans `Action` et un
site d'appel distinct dans `scene_ui::village_controls`, hors de ce lot.

## Prochain contrôle

Rejouer dans un profil isolé le clic sur chaque `+` et vérifier à l'écran que
l'icône de chaque solde correspond bien à la frame 3 ; puis transmettre HUD02/
HUD04 pour l'identité visuelle des ressources.
