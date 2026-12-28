# ANI06 — Collecte et retour des compteurs

Animations du village · P1 · [Tableau](../board.md) · [Coordination](ui/COORDINATION.md)

**Prérequis** — [VIL06](ui-vil06.md), [ANI01](ui-ani01.md). Le coordinateur donne le SHA de départ et réserve `agent/ui-ani06`. Vérifier le [guide](../../../developpement.md), AGENTS.md et les consignes de la crate. Ne reprendre aucune autre attribution.

## Mission

Contrôler les positions initiales et finales des effets et l’arrêt à la disparition de la cible.

Corriger le défaut établi dans le périmètre et ajouter un test de régression. Si le comportement est correct, ajouter ou citer un test qui le démontre. Pour tout branchement dans main.rs, donner à l’intégrateur la fonction, la signature, le site d’appel et le test attendu. Utiliser une horloge injectée. Comparer les temps, indices de pose, transformations et événements, sans dépendre de la cadence de la machine.

## Sources et périmètre

- Écriture autorisée après réservation —  `crates/reborn-app/src/scene_ui.rs`.
- [Bilan des sources et limites](../../../../research/75-audit-dossiers-ui.md) · [32-rendu-animations](../../../../research/32-rendu-animations.md) · [37-reborn-render](../../../../research/37-reborn-render.md). Travail sans Ghidra. Isoler les points inconnus et vérifier les comportements observables du client.
- Écriture de la remise — `docs/progress/ui-ani06.md`. Les autres chemins sont en lecture seule. Les changements communs passent par l’intégrateur.

## Critères de fin

Deux collectes simultanées, zoom et fermeture d’un panneau. Pas de résidu, double gain ou objet attaché au mauvais compteur.

Pour chaque constat, consigner entrée, appelant, fonction, origine de la donnée, état attendu, résultat mesuré et confiance. Pour tout changement visible, appliquer la [recette hors écran](../../validation/visuel.md). Une source absente laisse le point ouvert. Ne pas copier de code tiers, données, images, texte du jeu, profils ou traces dans Git.

## Vérification et remise

Lancer `git status -sb` et `./dev agent conflicts --mine`. Exécuter `bash tools/agent.sh env cargo test --locked -p reborn-app` pour le périmètre étudié. Utiliser des jeux synthétiques sans cache pour les tests automatisés et un profil isolé pour les essais locaux. Pour une modification du client, ajouter `./dev build` et `./dev smoke`, puis rejouer le chemin concerné. Dans la note, indiquer base, décisions, fichiers, commandes réellement exécutées, limites et prochain contrôle. Relire le diff, .gitignore et tools/infra/guard.py, commiter par chemin puis lancer `./dev agent finish`. Transmettre le SHA complet au coordinateur.
