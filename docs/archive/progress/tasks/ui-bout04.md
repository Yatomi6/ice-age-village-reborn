# BOUT04 — Prix, remises et icônes

Interface de boutique · P1 · [Tableau](../board.md) · [Coordination](ui/COORDINATION.md)

**Prérequis** — [BOUT01](ui-bout01.md), [ART05](ui-art05.md). Le coordinateur donne le SHA de départ et réserve `agent/ui-bout04`. Vérifier le [guide](../../../developpement.md), AGENTS.md et les consignes de la crate. Ne reprendre aucune autre attribution.

## Mission

Contrôler draw_currency et entry_status, devise du devis et montant réellement affiché.

Corriger le défaut établi dans le périmètre et ajouter un test de régression. Si le comportement est correct, ajouter ou citer un test qui le démontre. Pour tout branchement dans main.rs, donner à l’intégrateur la fonction, la signature, le site d’appel et le test attendu. Vérifier les dimensions utiles à 938×522, 1168×730, 1280×720 et 1024×768 dès que la géométrie est concernée. Inclure une langue longue.

## Sources et périmètre

- Écriture autorisée après réservation —  `crates/reborn-app/src/ui_shop.rs`.
- [Bilan des sources et limites](../../../../research/75-audit-dossiers-ui.md) · [33-boutique-inventaire](../../../../research/33-boutique-inventaire.md) · [71-panneau-p13](../../../../research/71-panneau-p13.md). Travail sans Ghidra. Isoler les points inconnus et vérifier les comportements observables du client.
- Écriture de la remise — `docs/progress/ui-bout04.md`. Les autres chemins sont en lecture seule. Les changements communs passent par l’intégrateur.

## Critères de fin

Tester coût nul, entier long, promotion et fonds insuffisants. Aucun chevauchement ni confusion entre indisponible et gratuit.

Pour chaque constat, consigner entrée, appelant, fonction, origine de la donnée, état attendu, résultat mesuré et confiance. Pour tout changement visible, appliquer la [recette hors écran](../../validation/visuel.md). Une source absente laisse le point ouvert. Ne pas copier de code tiers, données, images, texte du jeu, profils ou traces dans Git.

## Vérification et remise

Lancer `git status -sb` et `./dev agent conflicts --mine`. Exécuter `bash tools/agent.sh env cargo test --locked -p reborn-app` pour le périmètre étudié. Utiliser des jeux synthétiques sans cache pour les tests automatisés et un profil isolé pour les essais locaux. Pour une modification du client, ajouter `./dev build` et `./dev smoke`, puis rejouer le chemin concerné. Dans la note, indiquer base, décisions, fichiers, commandes réellement exécutées, limites et prochain contrôle. Relire le diff, .gitignore et tools/infra/guard.py, commiter par chemin puis lancer `./dev agent finish`. Transmettre le SHA complet au coordinateur.
