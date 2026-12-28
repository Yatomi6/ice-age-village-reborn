# BOUT01 — Structure de la boutique

Remise du 28 décembre 2026, base `4c901a00b9b1921ffb24130f8b9075957c7a3b72`,
branche `agent/ui-lot-fau02-bout01-col01-hud01`, worktree isolé.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

1. **Chevauchement titre/coût ↔ croix de confirmation (corrigé)** — la modale
   de confirmation plaçait ses lignes sur 84 % de la largeur à partir de 8 %
   (`x` jusqu'à 92 % de `confirm`) et la croix `ui_reborn::corner(confirm)` sur
   les 44 derniers pixels. À 938×522 (largeur de modale 500,89 px), le titre
   `confirm_text` et la ligne de coût `confirm_cost` recouvraient la croix de
   3,93 px ; à 1024×768, le titre la touchait encore de 0,26 px. Les six lignes
   (titre, coût, solde, devise, capacité, motif) sont désormais construites par
   une closure `line(x, h)` qui s'arrête 4 px avant `confirm_close.x` : la
   largeur vaut `max(confirm_close.x − (confirm.x + 0,08·w) − 4, 0)` et reste
   dans la modale. Provenance : arithmétique du layout client (aucune valeur
   d'écran d'origine) ; confiance élevée sur le défaut et la correction.
2. **Fermeture accessible pendant le défilement (confirmé et testé)** — la
   fermeture de la vue principale est enregistrée par `shop_close_hit(&layout,
   modal)`, extrait de `draw_shop`. Elle ne dépend ni de `shop_scroll` ni de
   `start` : elle reste à la même place et hors de la grille (panneau et cases
   sont disjoints de `close`), hors modale. En modale (détail ou confirmation),
   la croix du panneau n'est pas enregistrée et seules les croix de la modale
   répondent (comportement inchangé). Aucun branchement `main.rs`.
3. **Cadre et intersections sur quatre ratios** — le test existant ne couvrait
   que 938×522 et 1280×720 et ignorait `confirm_close`, `detail_close`,
   compteurs de soldes et recouvrements titre/onglets/panneau/fermeture. Il
   couvre maintenant 938×522, 1168×730, 1280×720, 1024×768 : toutes les boîtes
   dans la fenêtre, cadre principal disjoint, grille dans `content` et `panel`,
   `scrollbar` hors grille, pièces de carte dans la carte, champs de détail et
   de confirmation dans leur panneau, lignes et boutons de confirmation
   disjoints entre eux et de la croix.
4. **Projection réelle et langue longue** — la production instancie
   `ShopLayout::new(938, 522)` (`Ui { w: 938, h: 522 }`, `main.rs` l. 5458) puis
   `Viewport::hud` projette vers la fenêtre. Un test projette donc le cadre et
   la fermeture dans les quatre fenêtres et vérifie leur cadrage ; un autre
   tronque un libellé allemand synthétique via `ui_reborn::fit_label` dans la
   largeur du titre et d'un onglet aux quatre tailles, avec le plancher
   `MIN_LABEL_SCALE` et `...`. Aucun texte original n'est utilisé.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | `confirm = [23.9, 22.2, 53.4, 32.9]` %, `confirm_close = corner(confirm)` (44×44 px), lignes à 8 %..92 % | `draw_shop` modale de confirmation | `ShopLayout::new` | Arithmétique du layout client | Aucune ligne ne recouvre la croix | Avant : recouvrement de 3,93×25,76 px pour `confirm_text` et 3,93×6,2 px pour `confirm_cost` à 938×522 ; 0,26 px pour `confirm_text` à 1024×768. Après : 0 recouvrement aux quatre tailles (`shop_layout_fits_reference_and_window_sizes`) | Élevée (calcul + test) |
| 2 | 20 articles, `shop_scroll` ∈ {0, 3, 14, 999}, fenêtres 938×522 / 1168×730 / 1280×720 / 1024×768 | `draw_shop` → `Rows::hit` | `shop_close_hit`, `shop_page_window`, `ShopCardLayout::from_cell`, `ScreenMap` | Layout client + `Viewport::hud` | Le clic au centre de la fermeture rend `Selection::Close` à toute page ; aucune carte visible ne recouvre `close` | `Some(Selection::Close)` aux 16 combinaisons ; `shop_close_hit` rend `None` en modale (`shop_close_stays_reachable_while_the_grid_scrolls`) | Élevée (test) |
| 3 | Boîtes du cadre : titre, onglets, chevrons, panneau, contenu, barre, fermeture, détail, confirmation, soldes | `draw_shop` | `ShopLayout::new`, `ShopCardLayout::from_cell` | Constantes client en pourcentage (R14, `research/72`) | Cadre dans la fenêtre, zones disjointes, cibles ≥ `TARGET` (44 px) | Conforme aux quatre tailles ; `card.price.h ≥ 44` ; `info`/`price`, `badge`/`name` disjoints ; soldes (50..87 %) hors titre et fermeture (`shop_layout_fits_reference_and_window_sizes`) | Élevée (test) |
| 4 | Libellé long synthétique (40 caractères, largeur 14 px/car.) dans le titre (22,4 % de large) et un onglet | `text_in` → `hud_label_scale`/`fit_text` | `ui_reborn::fit_label` | Largeurs du layout client | Échelle ≥ 0,55 puis troncature `...`, texte contenu | Conforme aux quatre tailles (`shop_long_labels_fit_title_and_tab_widths`) | Élevée (test) |
| 5 | Fermeture pendant le défilement | `main.rs` molette (`shop_scroll`) | `shop_close_hit` | État `shop_scroll` | Zone de touche invariante | La zone est `layout.close` indépendamment de `shop_scroll` ; `draw_shop` ne l'enregistre que si `!modal` | Élevée (code + test) |

## Écarts constatés hors périmètre (propriétaire intégrateur)

- **Molette pendant les modales** : `main.rs` fait défiler `shop_scroll` même
  fiche de détail ou confirmation ouvertes (`docs/progress/ui-c40.md`, écart 3).
  La fermeture reste accessible, mais la grille bouge derrière la modale ; le
  correctif est un changement de condition dans `main.rs`, hors de ce lot.
- **Structure 1:1 de P=13** : 9 onglets + grille 3×2 client contre 2 onglets et
  12 slots décodés (`research/71`) ; réécriture hors `ui_shop.rs` seul.
- **Barre de soldes à 2 devises** (`ui_reborn::balances`, fichier en lecture
  seule) et **ligne de debug F2** (décision client) : inchangées.

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : lignes de confirmation bornées avant la
  croix, `shop_close_hit`, tests `shop_layout_fits_reference_and_window_sizes`
  (étendu), `shop_close_stays_reachable_while_the_grid_scrolls`,
  `shop_long_labels_fit_title_and_tab_widths`.
- `docs/progress/ui-bout01.md` : cette note.

## Commandes réellement exécutées

- `git status -sb`, `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests`
  → `33 passed; 0 failed`.
- `bash tools/agent.sh env rustfmt --edition 2021 crates/reborn-app/src/ui_shop.rs`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` →
  `273 passed; 0 failed; 1 ignored`.
- `./dev agent check` : exécuté avant la remise.

## Limites

- Les tests mesurent la géométrie et les zones de touche ; aucun rendu pixel
  n'est exécuté (`Ui`/`Atlas` exigent un contexte Macroquad). Le dessin réel de
  la croix et des textes n'est pas visualisé.
- Aucun cache d'assets : les libellés sont synthétiques.
- Les positions en pourcentage restent des constantes du client (R14), pas des
  fiches P=13 décodées ; `research/71` documente l'écart de structure.
- Aucun essai `./dev build` / `./dev smoke` : signatures et branchements
  inchangés, aucune modification visible attendue en dehors de la modale de
  confirmation.

## Prochain contrôle

`BOUT02` (catégories et sous-catégories) et `BOUT04` (prix, remises, icônes)
peuvent réutiliser `ShopLayout`/`ShopCardLayout` et les assertions de cadre
étendues ici. Vérifier à l'écran, avec le cache local et un profil isolé, que
le titre long de la modale de confirmation ne touche plus la croix à 938×522.
