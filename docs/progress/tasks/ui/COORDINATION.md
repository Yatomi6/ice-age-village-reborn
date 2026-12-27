# Distribution de la file UI

Le [tableau](../../board.md) fait foi. Les [108 fiches](README.md) remplacent les consignes de comparaison visuelle des anciens lots pour toute intervention UI, y compris les reprises C et R. Aucun composant n’est présumé conforme. L’absence de capture ne bloque rien. Ne demander ni capture, ni comparaison d’images, ni estimation de coordonnées sur image.

## Ordre de démarrage

1. Lire AGENTS.md, [le guide](../../../developpement.md), [l’orchestration](../../../orchestration.md) et les réservations. Depuis main, vérifier `git status -sb`, `./dev agent status`, `./dev agent conflicts`, `bash tools/agent.sh list` et `git rev-parse HEAD`. Prendre une base qui contient les fiches et les prérequis intégrés.
2. **SRC01** cartographie les appels. **SRC03** et **SRC07** suivent les animaux et leurs poses. **SRC02**, **SRC04**, **SRC05**, **SRC06** et **SRC08** couvrent ensuite les replis, le HUD, les variantes, les magasins et les visites. Ces huit enquêtes sont indépendantes. Les lectures peuvent avancer ensemble dans les limites du guide. Un seul titulaire ouvre une copie privée Ghidra à la fois.
3. Dès qu’un prérequis est intégré, réexaminer ses dépendants. Passer à « disponible » si toutes les dépendances sont intégrées et les chemins libres. Une réserve bloquante doit être explicitée. Privilégier les P0 disponibles, puis les P1. Ne pas attendre la fin d’un domaine indépendant. VAL05 attend toutes les remises, y compris les blocages formellement consignés.
4. Traiter ensuite les défauts de géométrie et d’atlas communs, puis le HUD, la boutique et les animaux dans les deux contextes. Poursuivre les animations, la nurserie, les collections, l’inventaire, les amis, les quêtes et les autres écrans dès que leurs prérequis sont prêts. Finir par VAL01–05 avec une matrice par plateforme.

## Attribution concrète

Le nom de la fiche sans extension sert de nom de tâche. Pour SRC03, réserver `ui-src03` dans le tableau, annoncer SHA, responsable, chemins, contrat et test, puis lancer depuis main `bash tools/agent.sh start ui-src03 <SHA>`. Transmettre la [fiche complète](../ui-src03.md) et le [prompt agent](../../../prompts/worker.md). Avec le lanceur de session existant, utiliser `bash tools/session.sh ui-src03` sur ce worktree. N’ouvrir aucun worktree en attente d’affectation.

Un seul écrivain par chemin. Les mentions « lecture seule » ne réservent que la note de remise. Les tâches sur main.rs restent à l’intégrateur. Les autres agents décrivent le branchement attendu. Sérialiser notamment ui_shop.rs entre FAU, BOUT, COL et INV, et scene_ui.rs entre géométrie, monde et amis. Une session productive à la fois selon le guide local. Les sous-agents de lecture n’écrivent rien.

**Réservations existantes** — C47, C49, C51, C54, C55, C56, C59, C65, C70 et C75 restent chez leurs titulaires. Vérifier également les fichiers touchés par les lots groupés. Les autres C non attribuées et R01–RG1 sont des dossiers de contexte pour les fiches actives. Vérifier leur couverture avec SRC05, conserver les exigences uniques et ouvrir une fiche fille pour chaque manque. Ne pas attribuer deux fois un même résultat.

## Preuves demandées

- Partir de la route réelle du client. Remonter appelants et conditions de visibilité, données, métadonnées des ressources locales, transformations, commandes de dessin, découpe, saisie et sortie. Vérifier qu’une fonction est appelée en production.
- Relire les analyses existantes et les ressources fournies dans le cache privé. Pour chaque incertitude, indiquer fonction ou table, champ, variante, niveau de confiance et observation contradictoire éventuelle. Distinguer une convention Rust d’une valeur prouvée. Un doute résiduel relève d’une question précise à l’opérateur Ghidra. Aucun export brut, contenu propriétaire ou secret dans Git.
- Mesurer par des assertions sur rectangles, lignes de base, intersections, index, ordre des couches, temps et transitions. Vérifier données valides et absentes, cache partiel, état initial et restauré, clavier et pointeur, interruption et double action. Utiliser des données synthétiques sans cache en CI, puis le client local avec profil privé. Ne jamais présenter une substitution comme une ressource vérifiée.
- Dans la remise distinguer **intégré**, **accessible par le parcours réel**, **vérifié par test** et **inconnu**. Pour chaque anomalie indiquer cause établie ou hypothèse, test, risque et propriétaire de la suite. Les contrôles fonctionnels ne prouvent pas à eux seuls une identité visuelle.

## Intégration

Depuis le worktree isolé, exécuter les vérifications de la fiche et `./dev agent conflicts --mine`. Relire .gitignore et tools/infra/guard.py avant commit, ajouter uniquement les chemins réservés puis lancer `./dev agent finish`. Transmettre branche, SHA complet, note, limites et interfaces. Depuis main propre, l’intégrateur revoit chaque SHA puis lance `./dev agent integrate <nom> <SHA>` séparément. Reporter résultat et dépendants débloqués dans le tableau et PROGRESS.md. Les anciennes étapes C76–80 réutilisent les essais VAL et les preuves fonctionnelles, sans campagne de captures.
