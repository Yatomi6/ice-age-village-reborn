# SRC04 — Questions résiduelles Ghidra du HUD

Sources et diagnostic · P0 · [Tableau](../board.md) · [Coordination](ui/COORDINATION.md)

**Prérequis** — Aucun. Le coordinateur donne le SHA de départ et réserve `agent/ui-src04`. Vérifier le [guide](../../developpement.md), AGENTS.md et les consignes de la crate. Ne reprendre aucune autre attribution.

## Mission

Relire les dossiers C19 et C27, en particulier les sections 9 et 10 de la note 68 et les incertitudes RG1.

Enquête et recette uniquement. Le code est en lecture seule. Décrire les défauts reproductibles et les transmettre à leur propriétaire. Pour tout branchement dans main.rs, donner à l’intégrateur la fonction, la signature, le site d’appel et le test attendu. Seul le titulaire du verrou Ghidra peut consulter une copie privée du projet local. Réutiliser les notes avant toute inspection. Aucun export brut dans le dépôt.

## Sources et périmètre

- Lecture seule —  `crates/reborn-app/src/ui_hud.rs`,  `crates/reborn-app/src/textures.rs`.
- Point de départ documentaire — [64-ui-panneaux](../../../research/64-ui-panneaux.md). Confronter les notes aux fonctions Rust effectivement appelées, aux données locales fournies et à leurs métadonnées. Distinguer preuve, hypothèse et repli.
- Écriture de la remise — `docs/progress/ui-src04.md`. Les autres chemins sont en lecture seule. Les changements communs passent par l’intégrateur.

## Critères de fin

Classer séparément portrait, badge, tiroirs, ancrages, fiche 92 et horloge. Pour chaque point donner la preuve disponible et la question qui subsiste, sans reconduire une hypothèse comme fait.

Pour chaque constat, consigner entrée, appelant, fonction, origine de la donnée, état attendu, résultat mesuré et confiance. Ne pas employer de captures pour comparer, mesurer ou trancher. Une source absente laisse le point ouvert. Ne pas copier de code tiers, données, images, texte du jeu, profils ou traces dans Git.

## Vérification et remise

Lancer `git status -sb` et `./dev agent conflicts --mine`. Exécuter `bash tools/agent.sh env cargo test --locked -p reborn-app` pour le périmètre étudié. Utiliser des jeux synthétiques sans cache pour les tests automatisés et un profil isolé pour les essais locaux. Pour une modification du client, ajouter `./dev build` et `./dev smoke`, puis rejouer le chemin concerné. Dans la note, indiquer base, décisions, fichiers, commandes réellement exécutées, limites et prochain contrôle. Relire le diff, .gitignore et tools/infra/guard.py, commiter par chemin puis lancer `./dev agent finish`. Transmettre le SHA complet au coordinateur.
