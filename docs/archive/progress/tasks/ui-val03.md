# VAL03 — Navigation et dimensions sur Linux

Intégration et vérification · P1 · [Tableau](../board.md) · [Coordination](ui/COORDINATION.md)

**Prérequis** — [HUD10](ui-hud10.md), [QST05](ui-qst05.md), [SOC04](ui-soc04.md). Le coordinateur donne le SHA de départ et réserve `agent/ui-val03`. Vérifier le [guide](../../../developpement.md), AGENTS.md et les consignes de la crate. Ne reprendre aucune autre attribution.

## Mission

Rejouer au clavier et à la souris les routes du HUD en redimensionnant entre ouverture et retour.

Enquête et recette uniquement. Le code est en lecture seule. Décrire les défauts reproductibles et les transmettre à leur propriétaire. Pour tout branchement dans main.rs, donner à l’intégrateur la fonction, la signature, le site d’appel et le test attendu. Rejouer sur le client compilé avec profil temporaire. Consigner plateforme, mode, taille, langue, entrées et séquence observée.

## Sources et périmètre

- Lecture seule —  `crates/reborn-app/src/scene_ui.rs`.
- [Bilan des sources et limites](../../../../research/75-audit-dossiers-ui.md) · [37-reborn-render](../../../../research/37-reborn-render.md) · [46-scenes-render](../../../../research/46-scenes-render.md). Travail sans Ghidra. Isoler les points inconnus et vérifier les comportements observables du client.
- Écriture de la remise — `docs/progress/ui-val03.md`. Les autres chemins sont en lecture seule. Les changements communs passent par l’intégrateur.

## Critères de fin

Lister les cibles inaccessibles ou hors cadre par langue et format. Aucune fermeture qui déclenche une action du monde.

Pour chaque constat, consigner entrée, appelant, fonction, origine de la donnée, état attendu, résultat mesuré et confiance. Pour tout changement visible, appliquer la [recette hors écran](../../validation/visuel.md). Une source absente laisse le point ouvert. Ne pas copier de code tiers, données, images, texte du jeu, profils ou traces dans Git.

## Vérification et remise

Lancer `git status -sb` et `./dev agent conflicts --mine`. Exécuter `bash tools/agent.sh env cargo test --locked -p reborn-app` pour le périmètre étudié. Utiliser des jeux synthétiques sans cache pour les tests automatisés et un profil isolé pour les essais locaux. Pour une modification du client, ajouter `./dev build` et `./dev smoke`, puis rejouer le chemin concerné. Dans la note, indiquer base, décisions, fichiers, commandes réellement exécutées, limites et prochain contrôle. Relire le diff, .gitignore et tools/infra/guard.py, commiter par chemin puis lancer `./dev agent finish`. Transmettre le SHA complet au coordinateur.
