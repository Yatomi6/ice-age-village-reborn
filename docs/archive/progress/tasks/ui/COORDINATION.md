# Distribution de la file UI

Le [tableau](../../board.md) suit les travaux techniques. Pour chaque changement visible, la [recette hors écran](../../../validation/visuel.md) prime sur les anciennes consignes des fiches et des reprises. Commencer par Options puis Boutique. Assigner un menu entier à un responsable et revoir les lots déjà intégrés sur ce parcours. Bloquer la clôture visuelle tant que les écarts persistent. Les enquêtes seules restent techniques.

## Ordre de démarrage

1. Lire AGENTS.md, [le guide](../../../../developpement.md), [l’orchestration](../../../../orchestration.md) et les réservations. Depuis main, vérifier `git status -sb`, `./dev agent status`, `./dev agent conflicts`, `bash tools/agent.sh list` et `git rev-parse HEAD`. Prendre une base qui contient les fiches et les prérequis intégrés.
2. La [revue Ghidra](../../../../../research/75-audit-dossiers-ui.md) et [SRC04](../../ui-src04.md) ont été livrées. Aucun projet Ghidra à ouvrir ou à réserver pour la suite. Distribuer SRC01 et SRC06 pour clarifier les routes et les sources, puis SRC03 et SRC07 pour les animaux. SRC05, SRC02 et SRC08 sont indépendantes. Les sept demandes portent sur le code client et la documentation disponible. Les lectures peuvent avancer ensemble dans les limites du guide.

3. Dès qu’un prérequis est intégré, réexaminer ses dépendants. Passer à « disponible » si toutes les dépendances sont intégrées et les chemins libres. Une réserve bloquante doit être explicitée. Privilégier les P0 disponibles, puis les P1 et enfin les P2. Ne pas attendre la fin d’un domaine indépendant. VAL05 attend toutes les remises, y compris les blocages formellement consignés.
4. Traiter ensuite les défauts de géométrie et d’atlas communs, puis le HUD, la boutique et les animaux dans les deux contextes. Poursuivre les animations, la nurserie, les collections, l’inventaire, les amis, les quêtes et les autres écrans dès que leurs prérequis sont prêts. Finir par VAL01–05 avec une matrice par plateforme.

## Attribution concrète

Le nom de la fiche sans extension sert de nom de tâche. Pour SRC03, réserver `ui-src03` dans le tableau, annoncer SHA, responsable, chemins, contrat et test, puis lancer depuis main `bash tools/agent.sh start ui-src03 <SHA>`. Transmettre la [fiche complète](../ui-src03.md) et le [prompt agent](../../../prompts/worker.md). Avec le lanceur de session existant, utiliser `bash tools/session.sh ui-src03` sur ce worktree. N’ouvrir aucun worktree en attente d’affectation.

Un seul écrivain par chemin. Les mentions « lecture seule » ne réservent que la note de remise. Les tâches sur main.rs restent à l’intégrateur. Les autres agents décrivent le branchement attendu. Sérialiser notamment ui_shop.rs entre FAU, BOUT, COL et INV, et scene_ui.rs entre géométrie, monde et amis. Une session productive à la fois selon le guide local. Les sous-agents de lecture n’écrivent rien.

**Réservations existantes** — C47, C49, C51, C54, C55, C56, C59, C65, C70 et C75 restent chez leurs titulaires. Vérifier également les fichiers touchés par les lots groupés. Les autres C non attribuées et R01–RG1 sont des dossiers de contexte pour les fiches actives. Vérifier leur couverture avec SRC05, conserver les exigences uniques et ouvrir une fiche fille pour chaque manque. Ne pas attribuer deux fois un même résultat.

## Preuves demandées

- Partir de la route réelle du client. Remonter appelants et conditions de visibilité, données, métadonnées des ressources locales, transformations, commandes de dessin, découpe, saisie et sortie. Vérifier qu’une fonction est appelée en production.
- Citer la note de recherche pertinente et vérifier les ressources locales en lecture seule. Distinguer une convention du client d’une valeur prouvée. Isoler les points sans preuve dans la remise, avec l’impact sur le verdict. Aucun export brut, contenu propriétaire ou secret dans Git.

- Mesurer par des assertions sur rectangles, lignes de base, intersections, index, ordre des couches, temps et transitions. Vérifier données valides et absentes, cache partiel, état initial et restauré, clavier et pointeur, interruption et double action. Utiliser des données synthétiques sans cache en CI, puis le client local avec profil privé. Ne jamais présenter une substitution comme une ressource vérifiée.
- Dans la remise distinguer **intégré**, **accessible par le parcours réel**, **vérifié par test** et **inconnu**. Pour chaque anomalie indiquer cause établie ou hypothèse, test, risque et propriétaire de la suite. Les contrôles fonctionnels ne prouvent pas à eux seuls une identité visuelle.

## Intégration

Depuis le worktree isolé, exécuter les vérifications de la fiche et `./dev agent conflicts --mine`. Relire .gitignore et tools/infra/guard.py avant commit, ajouter uniquement les chemins réservés puis lancer `./dev agent finish`. Transmettre branche, SHA complet, note, limites et interfaces. Depuis main propre, l’intégrateur revoit chaque SHA puis lance `./dev agent integrate <nom> <SHA>` séparément. Reporter résultat et dépendants débloqués dans le tableau et PROGRESS.md. Les anciennes étapes C76–80 réutilisent les essais VAL et les preuves fonctionnelles, avec contrôle hors écran.
