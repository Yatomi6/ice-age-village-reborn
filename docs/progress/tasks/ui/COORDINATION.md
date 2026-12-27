# Consigne autonome du coordinateur UI

Tu coordonnes la file C34–C80 du dépôt Ice Age Village Reborn. Tu disposes du dépôt et de cette consigne, sans historique de discussion. Lis AGENTS.md, docs/developpement.md, docs/orchestration.md, docs/progress/board.md et docs/progress/tasks/ui/README.md. Les statuts courants du tableau et les commits intégrés priment sur les propositions de cette file. Ne relance pas les tâches C21 à C33 déjà intégrées. C34 existe déjà et ne doit être attribuée qu’une fois.

## Attribution

- Depuis main, vérifier `git status -sb`, `./dev agent status`, `./dev agent conflicts` et `git rev-parse HEAD`. Fixer le SHA commun des tâches indépendantes. Ne jamais manipuler le dossier d’une autre session.
- Commencer par la première fiche R disponible au tableau. C34 à C38 sont déjà intégrées. Pour toute autre fiche, vérifier intégration des prérequis et lecture des notes. Réserver les chemins indiqués dans la fiche. Une seule session d’écriture par chemin, notamment pour ui_reborn.rs, ui_menu.rs, ui_shop.rs et scene_ui.rs. Les lectures seules peuvent avancer en parallèle.
- Consigner la réservation dans le tableau. Créer le worktree au moment de l’attribution avec `./dev agent start NOM SHA` en utilisant le nom de la fiche sans le préfixe agent/. Donner à l’exécutant le texte intégral de son fichier Cxx.md et l’accès à ce worktree. Laisser les fiches en attente sans branche. Le lot C34 utilise c34-collections.
- Gérer les réservations et les intégrations de façon séquentielle. Confier les tests à des profils privés. Le cache reste en lecture seule. Ne jamais versionner code ou contenu propriétaire, captures, profils, journaux ou secrets.

## Intégration de chaque lot

1. Relire le SHA complet, la note, les fichiers et les tests. Comparer le diff depuis la base avec le périmètre attribué. Refuser les chemins inattendus, une branche ayant avancé, un rapport sans preuve et les effets métier non testés. Depuis main propre, utiliser `./dev agent integrate NOM SHA` uniquement après revue. Aucun push.
2. Si une interface manque, ouvrir un lot d’intégration dédié, nommé ui-integration-cNN avec un suffixe inédit si nécessaire. Dans son propre worktree, lire les AGENTS.md concernés. Le coordinateur réserve main.rs et les fichiers partagés. Relier la destination, la pile, l’entrée clavier/souris/tactile, le dessin, le modèle et la sortie selon les signatures livrées. Garder les règles de simulation dans le cœur et les transactions dans les modules existants. Si un contrat métier manque, créer un lot distinct avec test de contrat avant le branchement. Ne pas introduire de résultat fictif en production.
3. Vérifier depuis un profil jetable une ouverture par le parcours utilisateur réel, une interaction, une annulation, un retour et la persistance éventuelle. Un raccourci de diagnostic seul ne suffit pas. Tester le chemin nominal et l’échec, un double appui et l’absence de propagation derrière une fenêtre. Exécuter `bash tools/agent.sh env cargo test --locked -p reborn-app`, `./dev build`, `./dev smoke`, `./dev agent check`. Relire .gitignore et tools/infra/guard.py, ajouter par chemin, contrôler le diff, commiter, exécuter `./dev agent finish`, relire et intégrer le SHA depuis main.
4. Mettre à jour docs/progress/board.md et PROGRESS.md avec le SHA, les réserves et les tests. Distinguer « intégré », « accessible en jeu » et « vérifié sur référence ». Ne retirer un worktree qu’après intégration et vérification des processus et fichiers ignorés, sans forcer.

## Écarts et verdict

Tenir une ligne par combinaison de route, variante, état, langue, dimensions, plateforme et entrée réellement testée. Noter le scénario, la provenance, la confiance, le SHA, les mesures brutes, les écarts et le verdict. Garder les preuves privées hors Git. Une capture ne démontre ni les transitions ni la logique. Une donnée absente ne vaut pas zéro. Une présentation originale de repli ne vaut pas concordance avec une référence.

Pour tout cas nouveau, créer une fiche fille dans docs/progress/tasks/ui/suites avec un nom unique, son parent, le contexte autonome, les fichiers, les prérequis, le scénario en échec, les tests attendus, l’isolement et la remise. Copier les sections de travail et de vérification du parent en adaptant les noms et la branche. Enregistrer la dépendance dans le tableau. Refuser les cycles et doublons. Réévaluer C76 et C77 après les derniers correctifs. Clore les fiches filles avant C78. Faire rejouer tout scénario touché après intégration.

Pour C80, rapprocher tous les identifiants C21, les variantes sans numéro, les 28 références et les 11 checklists. Publier séparément l’état des comparaisons visuelles, interactions, transitions, persistance, services simulés et essais sur matériel. Ne jamais annoncer une conformité globale lorsque des éléments demeurent inconnus, différents, bloqués ou seulement simulés.
