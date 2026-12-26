# R12 — Spécification UI Reborn à partir des captures originales

## Résultat

- `docs/design/inventaire-captures.md` : inventaire des 28 captures de
  `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (lecture
  seule, hors dépôt), toutes 1168×730 RGBA avec bord `#0E1212` de 2 px.
  Chaque capture est décrite (écran, éléments, famille), avec variantes
  d'état et liste des écrans non couverts.
- `docs/design/ui-reborn.md` : design system Reborn déduit des captures
  (palette mesurée, typographie, composants, gabarits, étagère z-order,
  géométrie mesurée en pixels et en pourcentage), avec provenance et niveau
  de confiance pour chaque valeur.
- Aucun fichier de code modifié, aucune capture copiée dans le dépôt.

## Commandes exécutées

- `git status -sb`, `./dev agent conflicts --mine` sur le worktree
  `agent/spec-ui-reborn` (0 chemin partagé).
- `magick` : planches-contact et histogrammes de couleurs dominantes.
- Script Python local `/tmp/r12/bbox.py` (décodeur PNG zlib, hors dépôt) :
  boîtes englobantes des couleurs de panneaux.
- Mesures ponctuelles (`magick -format %[pixel:...]`) pour bordures et coins.

## Tests

Aucun test Rust ni Python du dépôt n'est concerné (changement
documentaire uniquement, hors crates, outils, assets et scripts).

## Limites

- Une seule résolution (1168×730) et un seul jeu de captures : pas de
  transitions, sons, états survol/appui, ni plusieurs langues.
- Les couleurs sont celles des captures (post-traitement d'affichage
  éventuel inconnu) ; les coordonnées sont des mesures ±2 px, pas des
  constantes du jeu.
- Le canvas de référence 938×522 utilisé par R11 ne correspond pas au
  rapport 1168×730 : contradiction signalée dans `docs/design/ui-reborn.md`
  et à arbitrer.
- Le nom interne des écrans est déduit du contenu visible, pas du code.

## Prochaine action

Arbitrer le canvas de référence (938×522 ou 1168×730), puis relever les
écrans manquants (options, succès, collections détaillées, événements)
et les états interactifs dans une session de capture dédiée.
