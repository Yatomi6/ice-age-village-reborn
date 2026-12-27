# C14 — Quêtes, dialogues guidés et popups en UI Reborn

- Base : `17e1b014db2184f3e8bcb810c1d1679afb1109df` (main avec C9 et C11–C13).
- Branche : `agent/quetes-dialogues-reborn`.
- Worktree : `ice-age-village-reborn-agents/quetes-dialogues-reborn`.

## Résultat

- Nouveau module `crates/reborn-app/src/ui_quests.rs` :
  - gabarits mesurés (`GoalsLayout`, `IntroLayout`, `ObjectiveLayout`,
    `DestinationLayout`, `CompleteLayout`) en % de 938×522 et 1280×720, testés
    (dans les bornes, sans chevauchement) ;
  - extraction des données : `task_views` (libellés `Quest_Task_*`, compteur
    `collected / e` uniquement pour kind 19 `CollectCoinsTotal`),
    `reward_entries` (`reward_a` pièces, `reward_b` glands, `reward_c` XP,
    via `MainHelp_Resources_*_Title`, entrées nulles/sans libellé omises),
    `prereq_rows` (mode 2 → `MarketItemUnlockLevel`, mode 1 → titre `.LANG`
    de la quête, modes 0/3 ignorés, inconnus masqués), `lock_reason`,
    `destination_for` (kinds Dino World 34/35/45 → `DinoWorld`, sinon
    `IceWorld`), `skip_label` (retourne `None` tant que le prix n'est pas
    décodé, `SKIP_PRICE = None` → bouton `Skip` masqué, PC-08) ;
  - état/action : `quest_status` (Done/Active/Available/Locked en icônes,
    plus de `[x]`/`[ ]`), `primary_action` (Accept/Guide/Disabled) ;
  - flux guidé : `QuestFlow` (Intro → Objective → Destination → Complete),
    `next_flow`, `flow_click`, `FlowInput` (clavier Entrée/Espace/Échap et
    clic) ;
  - dessin : `draw_goals` (panneau GOALS vert §4.4, liste, détail, boutons
    localisés, aide de debug), `draw_flow` (popup bleu #4 pour l'intro,
    dialogue vert à étapes #22–#23 avec bouton `Quest_GoToBTN` et `Skip`
    masqué, confirmation de destination #24 avec `MessageToIceWorld`/
    `MessageToDinoWorld`, `MessageCashConfirmYes`/`MessageCashConfirmCancel`,
    `MainContinue`/`MessageHUD_Quest`/`MainOKLabel` selon le cas ; popup de
    complétion).
- `crates/reborn-core/src/quests.rs` : `QuestLog::accept` (crée/marque le
  statut `raw[0..4]=1` et sélectionne `active`), `is_started`,
  `is_completed` + test `accept_selects_active_and_marks_status_started`.
- `crates/reborn-core/src/simulation.rs` et `game.rs` : délégués
  `accept_quest` (nécessaires car `Session` n'expose que
  `simulation() -> &Simulation` ; hors liste stricte initiale, documenté
  ici).
- `crates/reborn-app/src/scene_ui.rs` : variantes
  `Selection::{QuestAccept, QuestGuide, QuestNext, QuestGo, QuestSkip,
  QuestConfirmYes, QuestConfirmNo, QuestClose}` ; `layout(Quests)` retourne
  `Vec::new()` (plus de boutons `previous/next/Valider` en dur).
- `crates/reborn-app/src/main.rs` :
  - panneau GOALS câblé sur `ui_quests::draw_goals` ; ancien
    `draw_quests_panel`, `QuestDetail`, `quest_detail`,
    `quest_condition_lines` et `quest_title` supprimés ; boutons génériques
    du panneau Quests supprimés (`controls.enable` retiré, `controls.draw`
    sauté pour `Panel::Quests`) ;
  - acceptation réelle : `quest_panel_action` appelle
    `Session::accept_quest` (état actif + `raw[0..4]=1`) puis ouvre le flux
    `Intro` ; sons `sfx_ui_confirm`, `sfx_ui_quest_new`,
    `sfx_character_popup` ; refus de verrouillage : notice localisée via
    `ui_quests::lock_reason` + `sfx_ui_denied` ;
  - `unlock_refusal_text(refusal, lang, ql)` localisé (niveau via
    `MarketItemUnlockLevel`, quête via son titre `.LANG`, sinon
    `MessageQuestionMark`) ; paramètre `lang` ajouté à `attempt_buy`/appel ;
  - détection de complétion après `tick` (`IceAgeQuestStatuses.raw[4..8]`)
    → file `quest_completed_queue` → popup `Complete` avec
    `sfx_character_popup` + `sfx_ui_quest_complete` ; `sfx_ui_quest_complete`
    retiré des deux collectes (doublon) ;
  - clavier du flux (Entrée/Espace, Échap) et clic (`flow_click`), `selected`
    positionné sur la cible `go_target` si `Yes` ;
  - modalité : `world_input`, sélection et overlay quêtes bloqués pendant le
    flux ; entrée village gatée par `!arcade_open && !quest_modal` ;
    `pressed` ne réagit pas pendant le flux ; `controls` ignoré ;
  - aucun libellé de diagnostic en dur (plus de `[R6]` ni de français dans
    les refus).
- Tests `ui_quests::tests` : layouts 938×522/1280×720, tâches/récompenses/
  prérequis localisés, `Skip` masqué, actions/statut, destination et
  transitions du flux.
- Tests `main.rs` mis à jour : `shop_gate_blocks_below_required_level`,
  `quest_conditions_list_level_and_completed_gates`,
  `quest_detail_uses_rewards_and_localized_tasks`.

## Décisions

- `Skip` masqué : prix non décodé (PC-08, `Quest_SkipBTN` contient `%i`).
- Destination : kinds Dino World 34/35/45 → `DinoWorld`, sinon `IceWorld`
  (capture #24, confiance moyenne).
- Une quête active reste guidable même si un prérequis n'est plus rempli
  (pas de blocage rétroactif), cohérent avec l'icône Active.
- Compteur affiché seulement pour `CollectCoinsTotal` (kind 19) ; aucun
  compteur inventé pour les autres types.
- `QuestLog::accept` et délégués `accept_quest` ajoutés au core (voir
  ci-dessus).
- Les captures de référence (#4, #22–#23, #24) sont hors dépôt et n'ont pas
  été copiées.

## Commandes exécutées

- `bash tools/agent.sh env cargo test -p reborn-app --locked` → 77 passés,
  0 échec.
- `bash tools/agent.sh env cargo test -p reborn-core --locked quests` →
  4 passés (filtre quests).
- `bash tools/agent.sh env ./dev agent check` → OK (build, tests workspace,
  clippy, unittest infra : 117 tests OK). Avertissements clippy
  préexistants restants dans d'autres modules/crates, aucun dans
  `ui_quests.rs`.
- `rustfmt --edition 2021 crates/reborn-app/src/ui_quests.rs` appliqué
  (nouveau module) ; `main.rs` conserve la dette de formatage existante.

## Limites

- Pas de vérification visuelle en jeu (pas de lancement du binaire avec
  cache/APK) : les gabarits sont testés géométriquement, pas comparés en
  capture.
- Crédit des récompenses à la complétion non implémenté (hors C14).
- Masque/highlight tutoriel non décodé, masqué.
- Compteur du dialogue guidé à compteur non observé en jeu
  (`research/59-captures-animations.md`).

## Prochaine vérification

- Lancer le client avec le profil niveau 1 et le cache utilisateur
  (`./dev`), ouvrir GOALS, accepter une quête, vérifier le flux
  Intro → Objectif → Destination et la popup de complétion ; comparer les
  captures au journal (`quest accepted/guide/goto/complete popup`).
