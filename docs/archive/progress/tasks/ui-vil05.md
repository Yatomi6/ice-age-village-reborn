# VIL05 — Profondeur, occlusion et priorités

Animaux et composition du village · P1 · [Tableau](../board.md) · [Coordination](ui/COORDINATION.md)

**Prérequis** — [VIL04](ui-vil04.md). Le coordinateur donne le SHA de départ et réserve `agent/ui-vil05`. Vérifier le [guide](../../../developpement.md), AGENTS.md et les consignes de la crate. Ne reprendre aucune autre attribution.

## Mission

Examiner ordre de dessin des habitants, arbres, habitats et objets superposés.

Corriger le défaut établi dans le périmètre et ajouter un test de régression. Si le comportement est correct, ajouter ou citer un test qui le démontre.

## Sources et périmètre

- Écriture réservée à l’intégrateur après revue de la fiche —  `crates/reborn-app/src/main.rs`.
- [Bilan des sources et limites](../../../../research/75-audit-dossiers-ui.md) · [26-village-rules](../../../../research/26-village-rules.md) · [32-rendu-animations](../../../../research/32-rendu-animations.md). Travail sans Ghidra. Isoler les points inconnus et vérifier les comportements observables du client.
- Écriture de la remise — `docs/progress/ui-vil05.md`. Les autres chemins sont en lecture seule. Les changements communs passent par l’intégrateur.

## Critères de fin

Deux objets sur une diagonale puis ordre d’insertion inversé. Le premier plan et la cible du clic doivent rester cohérents.

Pour chaque constat, consigner entrée, appelant, fonction, origine de la donnée, état attendu, résultat mesuré et confiance. Pour tout changement visible, appliquer la [recette hors écran](../../validation/visuel.md). Une source absente laisse le point ouvert. Ne pas copier de code tiers, données, images, texte du jeu, profils ou traces dans Git.

## Vérification et remise

Lancer `git status -sb` et `./dev agent conflicts --mine`. Exécuter `bash tools/agent.sh env cargo test --locked -p reborn-app` pour le périmètre étudié. Utiliser des jeux synthétiques sans cache pour les tests automatisés et un profil isolé pour les essais locaux. Pour une modification du client, ajouter `./dev build` et `./dev smoke`, puis rejouer le chemin concerné. Dans la note, indiquer base, décisions, fichiers, commandes réellement exécutées, limites et prochain contrôle. Relire le diff, .gitignore et tools/infra/guard.py, commiter par chemin puis lancer `./dev agent finish`. Transmettre le SHA complet au coordinateur.
