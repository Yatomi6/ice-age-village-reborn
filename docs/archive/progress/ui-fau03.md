# FAU03 — Cadrage et échelle des animaux en vente

Remise du 28 décembre 2026, base `e8e3698efe79e27693d889c62d75d6681e0038eb`,
branche `agent/ui-lot-hud-shop-2`, worktree `ui-lot-hud-shop-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

1. **Zone d'aperçu dégagée du bouton info (corrigé)** — `ShopCardLayout::art`
   occupait `0,06..0,74` de la largeur de la carte ; à 938×522, le bouton
   `info` (côté `TARGET` = 44 px, colonne droite à partir de `0,86·w − 22`)
   commençait à `x = 402,28` alors que l'aperçu finissait à `403,35`, soit un
   recouvrement de 1,07 px sur sa hauteur. La largeur passe à `0,66`
   (`0,06..0,72`) : marge minimale de 2,42 px à 938×522 et davantage aux
   autres tailles, sans changer la hauteur ni le ratio de la zone.
   Provenance : arithmétique du layout client (`ShopCardLayout::from_cell`,
   `ui_reborn::TARGET`) ; confiance élevée sur le défaut et la correction.
2. **Cadrage conservé** — `preview_transform` et `fit_preview` centrent déjà
   l'union des commandes de rendu, conservent le ratio et acceptent les
   origines négatives (`research/37`, FAU02). FAU03 ne change pas la règle :
   elle est vérifiée sur quatre poses (haute, large, retournée par `flags`,
   origine négative ou multi-commandes) aux quatre tailles utiles.
3. **Aucun branchement `main.rs`** — `preview`/`card_preview`/`fit_preview`
   gardent leurs signatures ; la carte et la fiche de détail utilisent la même
   zone relative `card.art` / `detail_art`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Bouton info et aperçu, 938×522 | `draw_shop` | `ShopCardLayout::from_cell`, `card_preview` | Constantes client + `TARGET` | Aucun recouvrement aperçu/info | Avant : 1,07 px ; après : `art` s'arrête à `0,72·w`, info commence à `0,86·w − 22` → disjoint aux 4 tailles | Élevée (calcul + test) |
| 2 | Animal haut (50×360, origine −25,−180) | `card_preview` | `preview_transform`, `fit_preview` | Commandes de rendu | Proportions conservées, centré, contenu dans `art` | Conforme aux 4 tailles, ratio identique, centre à 0,01 px | Élevée (test) |
| 3 | Animal large (320×30, origine −160,−15) | idem | `preview_transform`, `fit_preview` | idem | Largeur bornée par la zone, ratio conservé | Conforme aux 4 tailles | Élevée (test) |
| 4 | Animal retourné (`flags = 1`, origine négative) | idem | `fit_preview` | idem | `flags` conservés, taille positive, cadrage identique | Flags inchangés, aucune taille négative | Élevée (test) |
| 5 | Union de deux commandes à origine négative | idem | `fit_preview` | idem | Union centrée, aucune commande rognée | Centre de l'union = centre de la zone à 0,01 px | Élevée (test) |
| 6 | Nom, prix, info vs aperçu | `draw_shop` | `ShopCardLayout::from_cell` | Layout client | Aperçu disjoint des trois contrôles | Disjoint aux 4 tailles (`preview_fits_tall_wide_flipped_and_negative_origin_animals_without_covering_controls`) | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `ShopCardLayout::art` (largeur 0,66),
  helper de test `preview_draw_flipped`, test
  `preview_fits_tall_wide_flipped_and_negative_origin_animals_without_covering_controls`.
- `docs/progress/ui-fau03.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::preview_fits_tall`
  → `1 passed; 0 failed`.
- Vérifications de remise (`cargo test -p reborn-app`, `./dev build`,
  `./dev smoke`, `./dev agent check`, `./dev guard`) dans la note de lot.

## Limites

- Aucun rendu pixel : les tests portent sur les commandes de rendu
  (`RenderDraw`) et les rectangles ; `preview`/`card_preview` exigent un
  contexte Macroquad.
- La pose exacte de chaque animal (frame/animation, position au sol) dépend
  des données BSPRITE et de `World::resolve` ; non modifiée.
- Le cadrage de la fiche de détail (`detail_art`) n'a pas changé ; son bouton
  d'achat est hors de la zone d'aperçu (`0,21..0,52` contre `0,81..0,96`).

## Branchement `main.rs`

Aucun requis : `draw_shop` et `ShopCardLayout::from_cell` gardent leurs
signatures ; seul le rectangle de l'aperçu de carte s'arrête avant le bouton
info.

## Prochain contrôle

FAU04 (pose de boutique et animation éventuelle) réutilise `fit_preview` et
`preview_content` ; vérifier à l'écran, dans un profil isolé avec cache local,
un animal très haut et un animal très large dans la grille et dans le détail.
