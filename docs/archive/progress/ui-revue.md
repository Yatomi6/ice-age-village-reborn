# Revue du 28 décembre 2026 après IC1

Base `f05db06ad09aaa03cab476da571e0a9749e94574`. Périmètre documentaire — tableau, consignes de démarrage, fiches R, PROGRESS. Aucune modification du jeu. Les tâches intégrées restent dans l’historique. Une intégration atteste la présence du code. Pour valider le rendu, il faut aussi observer le client et documenter les écarts.

## Essai reproduit

Client debug Linux, cache local, profil temporaire neuf, français, niveau 1, Xvnc privé 1280×720, rendu logiciel, REBORN_MODE=2 et REBORN_NO_AUDIO=1. Deux lancements, capture du dialogue puis clic de fermeture et capture du village. Le titre franchit le bord droit du panneau. Après fermeture, l’avatar est vide, le disque VIP incomplet, une bande blanche recouvre le bas de l’icône de monnaie et la barre supérieure laisse un vide à droite. Pavé objectifs, commandes de zoom et pied de progression visibles. Les causes restent à isoler.

La référence locale 1 fait 1168×730, niveau 36, langue et progression différentes. La comparaison est qualitative. Aucun score de ressemblance. Les états ouverts, les autres panneaux et Android restent à tester. [Mesures C29](../../../research/69-hud-mesures-captures.md) et [notes C27](../../../research/68-hud-1to1.md) datent d’avant C38. Ne pas appliquer leurs anciens écarts sans les reproduire. La [checklist historique](../validation/02-hud-village.md) emploie encore un autre format.

## Ordre et responsabilités

1. [R01](tasks/ui/R01.md) barre haute puis [R02](tasks/ui/R02.md) tiroirs et aides, [R03](tasks/ui/R03.md) nom et XP. Un seul écrivain sur le HUD. Réserver main.rs avec l’intégrateur.
2. [R04](tasks/ui/R04.md) dialogue après les tâches attribuées. Transmettre le cas à C54/C55 dès la reprise. [R05](tasks/ui/R05.md) parcours principaux dès R02 puis [R06](tasks/ui/R06.md) autres écrans. Ne pas réattribuer le lot monde.
3. [RG1](tasks/ui/RG1.md) seulement si les preuves manquent. Inventaire local du projet Ghidra c27 et lecture des notes, sans ouverture du projet ni nouvelle décompilation.

## Preuves à conserver pour chaque état

Consigner SHA, taille réelle de la fenêtre, langue, niveau, état de la modale, instant de capture et référence. Comparer à taille identique, isoler la zone UI du monde animé, relever les écarts de position et de taille en pixels, puis tester le clic. Conserver les images hors Git. Pour chaque anomalie indiquer « reproduite », « corrigée et rejouée » ou « non vérifiée » avec le motif. Toute différence visible inexpliquée garde la recette ouverte.

## Vérifications

Sur la base, `bash tools/agent.sh env bash tools/check.sh` a passé 460 tests Rust et 143 tests Python, avec trois tests Rust ignorés et des avertissements de compilation et Clippy. Le test visuel ci-dessus montre pourquoi cette suite seule ne clôt pas R01. Prochaine vérification sur profil comparable à 1168×730.
