# R5 — Remise de la branche agent/scenes-render

Base `0ded1d4c71a24c8fa7db81c2dd082fb82b6331f8`.

- `0fed041` ajoute le module public via `crates/reborn-render/src/lib.rs`,
  l'arbre, les interactions et la navigation dans `src/scenes/mod.rs`,
  les 13 vues dans `src/scenes/catalog.rs` et leurs tests dans
  `src/scenes/tests.rs`.
- `7ac0c90` ajoute `src/scenes/preview.rs` et les tests SVG. Trois fonctions
  de `src/svg.rs` deviennent internes à la crate pour partager le format
  XML de R4. Aucune dépendance ajoutée.
- [Recherche 46](../../../research/46-scenes-render.md) décrit les sources,
  l'API et les conventions de contrôle.

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-render` réussi,
  22 tests dont 9 nouveaux.
- Lecture indépendante des 13 sorties de `Screen::ALL` avec
  `xml.etree.ElementTree` réussie, via un programme Rust temporaire hors dépôt.
- `./dev agent check` réussi, 188 tests Rust passés, un ignoré et 44 tests
  Python passés. Avertissements préexistants du manifeste et de Clippy,
  dont `svg.rs:234` dans le rendu existant. Aucun dans les nouveaux modules.
- `./dev agent conflicts --mine` sans chevauchement. Remise par
  `./dev agent finish` après commit documentaire.

## Limites et prochaine vérification

Le HUD reprend les repères mesurés. Les autres écrans utilisent un partage
proportionnel pour inspecter les rôles documentés sans supposer de coordonnées
natives. Les exemples sont statiques et les commandes métier restent côté
client. Aucun changement dans l'application. À l'intégration, alimenter les
listes depuis le cache et comparer les panneaux aux captures de même résolution
avant de fixer leur géométrie.
