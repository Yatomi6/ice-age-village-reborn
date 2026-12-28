# ART01 — Validation des index de modules

Atlas, polices et textes · P0 · [Tableau](../board.md) · [Coordination](ui/COORDINATION.md)

**Prérequis** — [SRC03](ui-src03.md). Le coordinateur donne le SHA de départ et réserve `agent/ui-art01`. Vérifier le [guide](../../../developpement.md), AGENTS.md et les consignes de la crate. Ne reprendre aucune autre attribution.

## Mission

Vérifier les références de frames et de modules, les bits hauts et les bornes du format déjà documenté.

Corriger le défaut établi dans le périmètre et ajouter un test de régression. Si le comportement est correct, ajouter ou citer un test qui le démontre. Pour tout branchement dans main.rs, donner à l’intégrateur la fonction, la signature, le site d’appel et le test attendu.

## Sources et périmètre

- Écriture autorisée après réservation —  `crates/reborn-formats/src/bsprite.rs`.
- [Bilan des sources et limites](../../../../research/75-audit-dossiers-ui.md) · [05-bsprite-v5](../../../../research/05-bsprite-v5.md) · [25-glyph-mapping](../../../../research/25-glyph-mapping.md) · [32-rendu-animations](../../../../research/32-rendu-animations.md). Travail sans Ghidra. Isoler les points inconnus et vérifier les comportements observables du client.
- Écriture de la remise — `docs/progress/ui-art01.md`. Les autres chemins sont en lecture seule. Les changements communs passent par l’intégrateur.

## Critères de fin

Tester index maximal valide, hors bornes, liste vide et donnée tronquée. Distinguer sentinelle documentée et corruption.

Pour chaque constat, consigner entrée, appelant, fonction, origine de la donnée, état attendu, résultat mesuré et confiance. Pour tout changement visible, appliquer la [recette hors écran](../../validation/visuel.md). Une source absente laisse le point ouvert. Ne pas copier de code tiers, données, images, texte du jeu, profils ou traces dans Git.

## Vérification et remise

Lancer `git status -sb` et `./dev agent conflicts --mine`. Exécuter `bash tools/agent.sh env cargo test --locked -p reborn-formats` pour le périmètre étudié. Utiliser des jeux synthétiques sans cache pour les tests automatisés et un profil isolé pour les essais locaux. Pour une modification du client, ajouter `./dev build` et `./dev smoke`, puis rejouer le chemin concerné. Dans la note, indiquer base, décisions, fichiers, commandes réellement exécutées, limites et prochain contrôle. Relire le diff, .gitignore et tools/infra/guard.py, commiter par chemin puis lancer `./dev agent finish`. Transmettre le SHA complet au coordinateur.
