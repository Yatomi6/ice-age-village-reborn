# R4 — Export SVG déterministe des scènes `reborn-render`

Branche `agent/rendu-svg`, base `61b064b` (Intègre N3, attribue R4).

## Résultat

- `crates/reborn-render/src/lib.rs` : passage interne `compose_traced` qui
  associe chaque `Draw` à l'index de son `Item`, sans changer le résultat de
  `compose`. Réexport du module `svg`.
- `crates/reborn-render/src/svg.rs` : export SVG déterministe.
  - `SvgOptions`, `SvgTexture`, `scene_to_svg`, `draws_to_svg`.
  - Groupes par calque et par élément, métadonnées de pose BSPRITE, texte
    Unicode (`data-string` échappé), HUD (coordonnées projetées) et
    transitions (alpha et décalage effectifs dans les commandes).
  - Image de texture optionnelle avec `clipPath` et matrice affine selon les
    flags miroir X/Y et quart de tour ; repli en rectangle coloré sinon.
  - Tests unitaires : déterminisme et structure, échappement XML et contrôles
    invalides, texture/clip/matrice contre repli, mapping des quatre coins
    pour les 8 combinaisons de flags, ordre du peintre et omission des
    coordonnées non finies.
- `research/42-rendu-svg.md` : API, format, conventions de transformation,
  confiance et limites.

## Commandes exécutées

- `rustfmt --edition 2021 --check` sur `lib.rs` et `svg.rs` : OK (fichiers
  formatés avant les tests).
- `bash tools/agent.sh env cargo test --locked -p reborn-render` : 13 tests
  réussis (8 existants + 5 SVG), 0 échec.
- `./dev agent check` : réussi (guard, liens, build workspace verrouillé,
  tests workspace dont 13 reborn-render, Clippy avec avertissements existants
  hors nouveaux fichiers, 44 tests d'infrastructure).

## Limites

- Aucune comparaison visuelle avec le client n'est faite dans cette tâche ;
  le SVG est un outil de revue et de comparaison hors client.
- Aucune image d'atlas n'est embarquée par la crate : l'appelant fournit les
  références `href` ou obtient les rectangles colorés de diagnostic.
- Les glyphes restent des commandes BSPRITE, sans `<text>` de police système.

## Prochaine vérification

- Ouvrir un SVG généré avec les textures du cache local (hors dépôt) et
  comparer une capture HUD au rendu client.
