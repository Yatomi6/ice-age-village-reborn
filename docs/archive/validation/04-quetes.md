# Checklist — quêtes, objectifs et tutoriels

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§4, §7 ; recherche/12 (quêtes), recherche/23 (récompenses).

## Écrans attendus

- [x] **Bandeau OBJECTIFS** du HUD (quête active, tâche courante) — existant
      (C9/C12), conservé ; le bandeau est masqué pendant les modales de quête.
- [x] **Liste des quêtes** (disponibles/actives/terminées) — panneau GOALS
      `ui_quests::draw_goals` (icônes d'état, compteur de liste masqué si
      quête sans captures dédiées ; gabarit vert §4.4).
- [x] **Détail d'une quête** (titre, intro, tâches, récompenses, boutons) —
      titre `Quest_Title_*`, intro `Quest_Intro_*`, tâches `Quest_Task_*`,
      récompenses `21_003` + `MainHelp_Resources_*`, prérequis
      `MarketItemUnlockLevel` / titre de quête.
- [ ] **Tutoriels / quêtes guidées** (`TutorialsTutorial*`) — partiel : le
      dialogue guidé à étapes (captures #22–#23) est câblé ; le masque /
      highlight tutoriel sur l'élément ciblé n'est pas décodé (masqué).
- [x] **Popup de nouvelle quête / mise à jour / complétion** — popup bleu
      (#4) pour l'intro/objectif/complétion, file `quest_completed_queue`
      détectée sur `IceAgeQuestStatuses.raw[4..8]`.

## Éléments d'interface

- [x] Titre et description localisés de la quête.
- [x] Liste de tâches avec compteur de progression (`QuestTaskTracking_*`) —
      seul le type `CollectCoinsTotal` (kind 19) a un compteur décodé
      (`collected / e`) ; les autres types n'affichent pas de compteur inventé.
- [x] Récompenses (pièces/glands/XP) lisibles — `reward_a`/`reward_b`/
      `reward_c`, entrées nulles ou sans libellé `.LANG` omises.
- [x] Boutons `Quest_AcceptBTN`, `Quest_GoToBTN`, `Quest_SkipBTN` —
      `Accept` et `Go To` câblés ; `Skip` **masqué** tant que le prix n'est
      pas décodé (PC-08, `SKIP_PRICE = None`).
- [x] Indicateur de tâche terminée (`Quest_TaskCompleted`) et popup de
      complétion — icônes d'état (plus de `[x]`/`[ ]` en texte), popup
      complétion avec `sfx_character_popup` + `sfx_ui_quest_complete`.
- [ ] Tutoriel : masque/highlight sur l'élément ciblé, bouton suivant/fermer
      — seul le bouton suivant/fermer du dialogue est décodé.
- [x] Aucun libellé de diagnostic — refus de déblocage localisés
      (`MarketItemUnlockLevel`, titre de quête, repli `MessageQuestionMark`),
      plus de chaînes françaises en dur ni de `[R6]` en dur.

## Clés `.LANG`

- Familles : `Quest_*`, `Quest2_*`, `Quest3_*`, `QuestTaskTracking_*`
  (~9 033 clés, §4 ; confiance élevée sur l'existence, moyenne sur
  l'affichage exact par écran).
- Exemples utilisés : `Quest_Reward`, `Quest_AcceptBTN`, `Quest_GoToBTN`,
  `Quest_SkipBTN` (masqué, PC-08), `Quest_Title_*`/`Quest_Intro_*`/
  `Quest_End_*`, `Quest_Task_<t>`, `MarketItemUnlockLevel`,
  `MainHelp_Resources_{Coins,Cash,Xp}_Title`, `MessageToIceWorld`,
  `MessageToDinoWorld`, `MessageCashConfirmCancel`, `MessageCashConfirmYes`,
  `MainOKLabel`, `MessageQuestionMark`, `MessageHUD_Quest`.
- Une clé absente ou non formatable est masquée (jamais remplacée par
  l'identifiant technique `Quest_Task_*`).
- Vérifier le repli `Quest_Task_<t>` utilisé par le client (recherche/30 §10
  et notes U1) : il doit correspondre à la table `21_004`.

## Tables et sons

- Tables : `21_004` (1 518 quêtes, tâches et suivi), sauvegarde
  `IceAgeQuestStatuses`. Confiance élevée sur l'existence.
- Sons :
  - `sfx_ui_quest_new` (`FUN_0048d62c`, `0x4911c8`) — acceptation ;
  - `sfx_ui_quest_update` (`FUN_0049d4c8`, `FUN_0048d62c`, `FUN_006c70fc`) —
    collecte faisant progresser une tâche ;
  - `sfx_ui_quest_complete` (`FUN_005e0850` `0x5e2150`) — popup de
    complétion (retiré des collectes pour éviter un doublon) ;
  - `sfx_character_popup` pour dialogues (`FUN_00533460`) — popup de
    complétion / acceptation ;
  - `sfx_ui_select`, `sfx_ui_confirm`, `sfx_ui_open`/`sfx_ui_close`,
    `sfx_ui_back` — navigation du panneau et des dialogues.
- Confiance élevée sur les xréfs, moyenne sur le contexte exact.

## Transitions

- [ ] Apparition du popup de quête (entrée/sortie, son) à relever par
      capture vidéo — transitions `Effect::VISIBLE` pour l'instant.
- [x] Ouverture/fermeture de la liste/détail : `sfx_ui_open`/`sfx_ui_close`,
      retour `sfx_ui_back` (fermeture du panneau et des dialogues).
- [x] Mise à jour du bandeau OBJECTIFS sans saut de mise en page (layout
      existant conservé).

## Actions de test

| Action | Effet attendu |
|---|---|
| Accepter une quête (`Quest_AcceptBTN`) | quête active, statut `raw[0..4]=1`, `sfx_ui_confirm`/`sfx_ui_quest_new`/`sfx_character_popup`, puis dialogue d'intro |
| Suivre une tâche (`Quest_GoToBTN`) | étape suivante → confirmation de destination (#24) ; `Yes` sélectionne la cible (Dino World pour kinds 34/35/45, sinon Ice World), `Not Now` revient à l'objectif |
| Passer une quête (`Quest_SkipBTN`) | **masqué** (prix non décodé, PC-08) |
| Terminer une tâche | compteur +1, `sfx_ui_quest_update` |
| Terminer une quête | popup de complétion, `sfx_character_popup` + `sfx_ui_quest_complete` ; crédit des récompenses hors périmètre C14 |
| Fermer le détail | `sfx_ui_back`/`sfx_ui_close` |
| Tutoriel | étapes successives, masque correct, sortie propre (masque non décodé) |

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
      relâchement justifié) — captures de référence #4/#22–#23/#24 hors
      dépôt comparées visuellement ; pas de paire H2 générée dans C14.
- [ ] Progression et récompenses affichées identiques à l'original pour la
      même sauvegarde (quête active `Decoration1` ou `Breeding1` selon
      profil) — logique testée sur fixtures, pas encore revue sur profil
      réel en jeu.
- [ ] Boutons présents et localisés ; sons de nouvelle quête, mise à jour,
      complétion vérifiés au journal — journal `event!` ajouté ; vérification
      au runtime restant à faire.
- [x] Écart V3 P0 (écran complet absent) résolu — panneau GOALS, popups et
      dialogues guidés implémentés dans Reborn (UI Reborn, C14).

## Limites et points à confirmer

- Prix de `Quest_SkipBTN` non décodé (PC-08) : bouton masqué, pas de
  confirmation de passe.
- Compteur de progression : seul `CollectCoinsTotal` (kind 19) est décodé ;
  les autres types n'affichent pas de compteur.
- Récompenses à la complétion : popup et sons câblés, mais crédit des
  pièces/glands/XP hors périmètre C14 (aucune valeur inventée).
- Masque/highlight du tutoriel non décodé : masqué.
- Cible `Go There` : sélectionne l'objet de la tâche si trouvé
  (`QuestTaskTracking`/entité), aucun déplacement de caméra forcé.
- Le panneau GOALS n'a pas de capture dédiée : gabarit vert §4.4 et zones
  mesurées en % de 938×522 / 1280×720 ; à comparer à une capture original
  du panneau si elle est obtenue.
- Le dialogue de quête à compteur n'a pas été atteint dans
  `research/59-captures-animations.md` (séquence d'intro et invite
  tutorielle observées via adb) : l'aspect du compteur reste à confirmer.
- Correspondance ID de panneau ↔ écran de quête non établie
  (recherche/30 §9).
