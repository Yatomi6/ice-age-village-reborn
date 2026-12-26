# Checklist — quêtes, objectifs et tutoriels

Source : [research/30-interface-1to1.md](../../research/30-interface-1to1.md)
§4, §7 ; recherche/12 (quêtes), recherche/23 (récompenses).

## Écrans attendus

- [ ] **Bandeau OBJECTIFS** du HUD (quête active, tâche courante).
- [ ] **Liste des quêtes** (disponibles/actives/terminées).
- [ ] **Détail d'une quête** (titre, intro, tâches, récompenses, boutons).
- [ ] **Tutoriels / quêtes guidées** (`TutorialsTutorial*`).
- [ ] **Popup de nouvelle quête / mise à jour / complétion**.

## Éléments d'interface

- [ ] Titre et description localisés de la quête.
- [ ] Liste de tâches avec compteur de progression (`QuestTaskTracking_*`).
- [ ] Récompenses (pièces/glands/XP) lisibles.
- [ ] Boutons `Quest_AcceptBTN`, `Quest_GoToBTN`, `Quest_SkipBTN`.
- [ ] Indicateur de tâche terminée (`Quest_TaskCompleted`) et popup de
      complétion.
- [ ] Tutoriel : masque/highlight sur l'élément ciblé, bouton suivant/fermer.
- [ ] Aucun libellé de diagnostic.

## Clés `.LANG`

- Familles : `Quest_*`, `Quest2_*`, `Quest3_*`, `QuestTaskTracking_*`
  (~9 033 clés, §4 ; confiance élevée sur l'existence, moyenne sur
  l'affichage exact par écran).
- Exemples : `Quest_Reward` (0), `Quest_AcceptBTN` (1), `Quest_GoToBTN` (2),
  `Quest_SkipBTN` (3), `Quest_TaskCompleted`.
- Tutoriels : `TutorialsTutorial*` (54+ clés, §4).
- Vérifier le repli `Quest_Task_<t>` utilisé par le client (recherche/30 §10
  et notes U1) : il doit correspondre à la table `21_004`.

## Tables et sons

- Tables : `21_004` (1 518 quêtes, tâches et suivi), sauvegarde
  `IceAgeQuestStatuses`. Confiance élevée sur l'existence.
- Sons :
  - `sfx_ui_quest_new` (`FUN_0048d62c`, `0x4911c8`) ;
  - `sfx_ui_quest_update` (`FUN_0049d4c8`, `FUN_0048d62c`, `FUN_006c70fc`) ;
  - `sfx_ui_quest_complete` (`FUN_005e0850` `0x5e2150`) ;
  - `sfx_character_popup` pour dialogues (`FUN_00533460`) ;
  - `sfx_ui_select`, `sfx_ui_confirm`, `sfx_ui_open`/`sfx_ui_close`,
    `sfx_ui_back`.
- Confiance élevée sur les xréfs, moyenne sur le contexte exact.

## Transitions

- [ ] Apparition du popup de quête (entrée/sortie, son) à relever par
      capture vidéo.
- [ ] Ouverture/fermeture de la liste/détail : `sfx_ui_open`/`sfx_ui_close`,
      retour `sfx_ui_back`.
- [ ] Mise à jour du bandeau OBJECTIFS sans saut de mise en page.

## Actions de test

| Action | Effet attendu |
|---|---|
| Accepter une quête (`Quest_AcceptBTN`) | quête active, `sfx_ui_confirm`/`sfx_ui_quest_new` |
| Suivre une tâche (`Quest_GoToBTN`) | cible/surbrillance, son associé |
| Passer une quête (`Quest_SkipBTN`) | confirmation, état mis à jour |
| Terminer une tâche | compteur +1, `sfx_ui_quest_update` |
| Terminer une quête | popup, récompense créditée, `sfx_ui_quest_complete` |
| Fermer le détail | `sfx_ui_back`/`sfx_ui_close` |
| Tutoriel | étapes successives, masque correct, sortie propre |

## Scénario H2

```json
{
  "scenarios": [
    {"name": "quete_detail", "original": "orig/04-quete-detail.png", "reborn": "client/04-quete-detail.png"},
    {"name": "quete_bandeau", "original": "orig/04-bandeau-objectifs.png", "reborn": "client/04-bandeau-objectifs.png", "crop": [0, 60, 500, 140]}
  ]
}
```

## Critères de réussite

- [ ] Paires original/Reborn de même résolution ; seuil strict passe (ou
      relâchement justifié).
- [ ] Progression et récompenses affichées identiques à l'original pour la
      même sauvegarde (quête active `Decoration1` ou `Breeding1` selon
      profil).
- [ ] Boutons présents et localisés ; sons de nouvelle quête, mise à jour,
      complétion vérifiés au journal.
- [ ] Écart V3 P0 (écran complet absent) résolu.

## Limites et points à confirmer

- Client V3 : bandeau OBJECTIFS seul, pas d'écran de liste/détail
  (recherche/36 §2).
- Correspondance ID de panneau ↔ écran de quête non établie
  (recherche/30 §9).
- Aucune capture de référence.
