# Tableau de bord — orchestration

Mis à jour par l'orchestrateur seul. Les agents ne modifient que les fiches
`docs/progress/tasks/<id>.md` et leur note `docs/progress/<tache>.md`.

Légende état : `disponible`, `attribuée`, `bloquée`, `terminée`, `intégrée`.
Priorités : P0 (bloquant le 1:1), P1 (important), P2 (plus tard).

## Tâches

| ID | Tâche | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| O1 | Orchestration (board, prompts, lanceur) | P0 | intégrée | — | `main` |
| G1 | Élevage / familles / nurserie (`IceAgeBreeding`) | P0 | intégrée | Ghidra exclusif | `agent/elevage` |
| Q1 | Quêtes : `state`, `reward_a/b/c`, 52 `TaskKinds` | P0 | attribuée | Ghidra exclusif | `agent/quetes-recompenses` |
| F1 | Mapping glyphe → codepoint Unicode | P1 | attribuée | cache local | `agent/glyphes` |
| H1 | Harnais de comparaison / playthrough | P1 | disponible | captures | — |
| E1 | Économie / progression (prix, déblocages, VIP, accélérations) | P1 | bloquée par G1/Q1 | Ghidra exclusif | — |
| V1 | Règles du village (grille, collisions, placement) | P1 | disponible | Ghidra exclusif | — |
| S1 | Champs restants des sauvegardes `IceAge*` | P2 | disponible | captures | — |

Une seule tâche marquée « Ghidra exclusif » peut être attribuée à la fois.
Les tâches sans Ghidra (F1, H1, S1) peuvent tourner en parallèle.

## Décisions d'orchestration

- 2026-12-26 : 1 orchestre + jusqu'à 2 agents productifs simultanés ; repli
  1 session + sous-agents en cas de limite serveur.
- 2026-12-26 : 2 compilations Cargo simultanées max, `CARGO_BUILD_JOBS=3`.
- 2026-12-26 : sous-agents réservés aux lectures/analyses/revues.
- 2026-12-26 : accès Ghidra sérialisé (un seul agent à la fois).
- 2026-12-26 : 3 sessions principales simultanées vérifiées (orchestre + `elevage` + `glyphes`), aucune erreur de limite de session.

## Intégrations en attente

| Tâche | Branche | SHA | Revue |
|---|---|---|---|
| — | — | — | — |

## Problèmes / blocages

- Projet Ghidra dans `/tmp/ghidra_proj` (volatile) : le sauvegarder hors `/tmp`
  ou documenter sa recréation avant de compter sur lui.
- Pas de capture de sauvegarde `IceAgeBreeding` connue : G1 peut être bloquée
  côté validation faute de référence (documenter alors la limite).

## Prochaines actions

1. Lancer F1 ou H1 (sans Ghidra) et G1 (Ghidra) dans deux worktrees distincts.
2. À la remise de G1, enchaîner Q1 puis E1 sur le projet Ghidra.
