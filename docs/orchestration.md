# Orchestration

Source de vérité de l'état courant : [docs/progress/board.md](progress/board.md).
Règles communes : [AGENTS.md](../AGENTS.md) et
[le guide de reprise](developpement.md).

## Principe

La période précédente a montré qu'une file de plus de cent fiches techniques
produit beaucoup de code non conforme. La progression se fait désormais par
**tranches verticales**, dans l'ordre du parcours joueur, **une seule active à
la fois**.

## Rôles

| Rôle | Session | Écriture | Mission |
|---|---|---|---|
| Orchestrateur / intégrateur | dépôt principal (`main`) | oui | tenir le tableau, `UNKNOWNS.md`, `PROGRESS.md` ; relire et intégrer les SHA |
| Décodeur | worktree ou session dédiée | note de recherche uniquement | produire les specs sourcées (Ghidra, tables, `.LANG`, assets) |
| Implémenteur | worktree `agent/<tranche>` | périmètre de la tranche | implémenter ce qui est sourcé, tester, comparer |
| Vérificateur visuel | local, hors dépôt | non (rapport) | captures original/client, comparaison, verdict |

Le décodeur et l'implémenteur peuvent travailler en parallèle sur **des
tranches différentes** uniquement si les chemins ne se recouvrent pas ; en
pratique, une tranche active à la fois est préférable.

## Cycle d'une tranche

1. Prendre la première ligne non terminée du [tableau](progress/board.md).
2. Décoder : identifier les fonctions et ressources d'origine, écrire une spec
   courte avec adresses et preuves. Inscrire toute inconnue dans
   [`UNKNOWNS.md`](../UNKNOWNS.md).
3. Implémenter dans un worktree, sans rien ajouter qui ne soit sourcé.
4. Vérifier : `./dev check`, puis comparaison capture/capture avec l'original
   (captures privées hors dépôt) pour les états et interactions de la tranche.
5. Faire essayer par le propriétaire. Sans son essai, la tranche reste ouverte.
6. Intégrer le SHA, mettre à jour le tableau et `PROGRESS.md`.

## Règle d'acceptation

Une tranche n'est déclarée terminée que si : sources présentes, comparaison
visuelle avec l'original, interactions vérifiées, et validation du
propriétaire. Les tests automatiques sont nécessaires mais ne suffisent jamais.

Les anciens documents d'orchestration sont archivés sous
`docs/archive/prompts/`.
