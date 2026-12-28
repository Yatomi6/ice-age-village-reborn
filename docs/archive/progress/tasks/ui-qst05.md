# QST05 — Guidage vers une action

Quêtes et tutoriel · P1 · [Tableau](../board.md) · [Coordination](ui/COORDINATION.md)

**Prérequis** — [QST03](ui-qst03.md), [BOUT02](ui-bout02.md). Le coordinateur donne le SHA de départ et réserve `agent/ui-qst05`. Vérifier le [guide](../../../developpement.md), AGENTS.md et les consignes de la crate. Ne reprendre aucune autre attribution.

## Mission

Suivre la destination depuis le journal vers la bonne catégorie, le bon animal ou l’objet du village.

Corriger le défaut établi dans le périmètre et ajouter un test de régression. Si le comportement est correct, ajouter ou citer un test qui le démontre. Vérifier les dimensions utiles à 938×522, 1168×730, 1280×720 et 1024×768 dès que la géométrie est concernée. Inclure une langue longue.

## Sources et périmètre

- Écriture réservée à l’intégrateur après revue de la fiche —  `crates/reborn-app/src/main.rs`.
- [Bilan des sources et limites](../../../../research/75-audit-dossiers-ui.md) · [12-quests](../../../../research/12-quests.md) · [38-dialogues-quetes](../../../../research/38-dialogues-quetes.md). Travail sans Ghidra. Isoler les points inconnus et vérifier les comportements observables du client.
- Écriture de la remise — `docs/progress/ui-qst05.md`. Les autres chemins sont en lecture seule. Les changements communs passent par l’intégrateur.

## Critères de fin

Tester cible absente, verrouillée et disponible, puis retour au journal. Pas d’achat implicite.

Pour chaque constat, consigner entrée, appelant, fonction, origine de la donnée, état attendu, résultat mesuré et confiance. Pour tout changement visible, appliquer la [recette hors écran](../../validation/visuel.md). Une source absente laisse le point ouvert. Ne pas copier de code tiers, données, images, texte du jeu, profils ou traces dans Git.

## Vérification et remise

Lancer `git status -sb` et `./dev agent conflicts --mine`. Exécuter `bash tools/agent.sh env cargo test --locked -p reborn-app` pour le périmètre étudié. Utiliser des jeux synthétiques sans cache pour les tests automatisés et un profil isolé pour les essais locaux. Pour une modification du client, ajouter `./dev build` et `./dev smoke`, puis rejouer le chemin concerné. Dans la note, indiquer base, décisions, fichiers, commandes réellement exécutées, limites et prochain contrôle. Relire le diff, .gitignore et tools/infra/guard.py, commiter par chemin puis lancer `./dev agent finish`. Transmettre le SHA complet au coordinateur.
