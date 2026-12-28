# FAU04 — Pose de boutique et animation éventuelle

Remise du 28 décembre 2026, base `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`,
branche `agent/ui-lot-shop-hud-2`, worktree `ui-lot-shop-hud-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Décisions

1. **La vignette reste fixe (aucune animation de boutique)** — `preview`
   composait déjà l'animation avec `elapsed_ms: 0`, `plays: 0`, tick
   `WORLD_TICK_MS` : rang 0 figé de la séquence (`research/32`, SRC07 C7). Le
   client n'a aucune source qui déclencherait une lecture animée en boutique
   (SRC07 C6 : aucun état métier ne choisit d'animation). Comportement
   conservé ; `elapsed_ms` n'est plus codé à 0 en dur mais provient de la pose
   retenue.
2. **Poses vides traitées explicitement (corrigé)** — avant, une première pose
   sans commande de dessin faisait échouer `fit_preview` et basculait
   directement sur le pictogramme « aperçu manquant », même si la séquence
   contenait des poses dessinables. `preview_pose` cherche désormais la
   première pose **non vide de la même séquence** et retient son instant de
   début (`elapsed_ms`), ce qui rend la vignette fixe sur cette pose.
   Provenance : `reborn_core::anim::Timeline` (`sample`, `cycle_ms`),
   `reborn_render::Painter::frame` (règle de validité d'un module image),
   `research/32-rendu-animations.md` ; confiance élevée sur la règle.
3. **Le repli appartient à la séquence justifiée** — `frame_drawable` applique
   exactement la règle du lecteur (module `Image`, bornes dans l'atlas,
   largeur et hauteur non nulles, indice compact `packed_index`). La marche
   reste dans les `AFrame` de l'animation demandée :
   - une feuille **sans animation** n'a pas de séquence : sa frame 0 vide rend
     `None` (pictogramme client), aucune autre frame n'est essayée ;
   - une **référence invalide** (animation ou frame hors bornes), une séquence
     vide ou une **durée nulle** (refusée par `Timeline::new`, SRC07 C5)
     rendent `None` sans repli inventé.
4. Aucune signature publique modifiée ; aucun branchement `main.rs`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Séquence valide, frame 1 dessinable au rang 0 | `draw_shop`, `draw_collections` → `card_preview` → `preview` | `preview_pose` | `21_001` (`anim`), BSPRITE | Pose fixe au rang 0 | `(Animation(0), 0)` ; lecteur : rang 0 | Élevée (test) |
| 2 | Première pose vide (frame sans module) | idem | `preview_pose`, `frame_drawable` | BSPRITE | Repli sur la première pose non vide de la même séquence | `(Animation(0), 5)` ; `Timeline::sample(5)` → rang 2, frame 1 | Élevée (test) |
| 3 | Pose intermédiaire à module hors bornes (indice 5) | idem | `frame_drawable` | BSPRITE | Ignorée | `frame_drawable(2) == false`, rang 2 retenu à la place | Élevée (test) |
| 4 | Séquence entièrement vide | idem | `preview_pose` | BSPRITE | Aucune pose : pictogramme client | `None` | Élevée (test) |
| 5 | Référence invalide (`Animation(9)`, `Frame(99)`) | idem | `preview_pose` | `21_001` | Aucun repli inventé | `None` | Élevée (test) |
| 6 | Feuille sans animation, frame 0 vide | idem | `preview_pose` | BSPRITE | `None` (pas d'autre frame essayée) | `None` ; frame 1 valide → `(Frame(1), 0)` | Élevée (test) |
| 7 | AFrame de durée nulle dans la séquence | idem | `Timeline::new` | BSPRITE | Séquence refusée (C5, ANI01) | `None` | Élevée (test) |
| 8 | Module image de largeur nulle | idem | `frame_drawable` | BSPRITE | Non dessinable | `false`, séquence sans pose → `None` | Élevée (test) |
| 9 | Deux appels successifs | idem | `preview_pose` | — | Pose identique (vignette fixe) | Même `(contenu, 5)` | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `frame_drawable`, `preview_pose`,
  choix de contenu de `preview`, helper de test `preview_header`, test
  `preview_pose_skips_empty_poses_inside_the_same_sequence_only`.
- `docs/progress/ui-fau04.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::preview_pose`
  → `1 passed; 0 failed`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests`
  → `47 passed; 0 failed`.
- Vérifications de remise (`cargo test --locked -p reborn-app`, `./dev agent check`,
  `./dev agent finish`) : voir la remise finale.

## Limites

- Aucun rendu pixel : les assertions portent sur la pose retenue et sur
  `Timeline::sample` ; `preview`/`card_preview` exigent un contexte Macroquad.
- **Durée supposée** : `WORLD_TICK_MS = 1` n'est pas prouvé (SRC07 : la valeur
  sourcée est le multiplicateur 33) et n'est pas modifié ici (propriétaire
  ANI01). Avec un tick de 33 ms, le même rang serait atteint à 165 ms.
- Une AFrame de durée nulle fait disparaître la vignette (pictogramme client)
  faute de séquence exploitable ; le refus vient de `Timeline::new`
  (`reborn-core`), hors périmètre.
- Le choix du rang 0 comme pose de référence reste une convention du client
  (SRC07 C7, moyenne sur la conformité native) : aucune table ne désigne une
  frame de vitrine.

## Branchement `main.rs`

Aucun requis : `preview` et `card_preview` gardent leurs signatures ; seule la
pose retenue change (`elapsed_ms` issu de `preview_pose`). `preview_pose` est
`pub(super)` et réutilisable si un autre écran veut la même règle.

## Prochain contrôle

FAU06 (passage de la vente au village) : vérifier qu'un animal dont la
première pose est vide s'affiche en boutique (pose de repli) et se place au
village avec la même séquence ; contrôle à l'écran dans un profil isolé avec
cache local.
