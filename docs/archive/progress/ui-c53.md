# C53 — Journal des quêtes et guidage

Branche `agent/ui-c53`, base `817fd1d578b9e306061c88001cf17866e83e2544`
(main propre). Prérequis C37 vérifié ancêtre de `HEAD` (`f41e221`) ; C36,
C38, C39, C40, C43 et C44 sont aussi présents. `./dev agent conflicts --mine` :
0 chemin partagé. Aucun cache local ni profil utilisateur modifié, aucune
session Ghidra, aucun fichier hors périmètre touché. Fixtures synthétiques.

## Périmètre livré

- `crates/reborn-app/src/ui_quests.rs` :
  - `quest_started` : une quête démarrée (`raw[0..4] != 0`) ou active courante
    est `IconState::Active` et reste guidable (`QuestAction::Guide`), même
    quand plusieurs statuts sont actifs simultanément (correctif : seule la
    quête active du cœur était reconnue comme active) ;
  - `task_done` : un objectif n'est terminé que si le cœur l'a marqué **et**
    qu'il existe dans `21_004` (aucun objectif inconnu validé par défaut) ;
  - `active_index` et `QuestSelection` (`open`, `select`, `leave_for_village`,
    `selected`) : sélection pure du panneau GOALS ; un retour du village
    restaure la ligne choisie, sinon la quête active, sinon 0 (liste vide) ;
  - 6 tests neufs (12 au total dans le module) et extension des tests de
    layout au format large 2560×1080 (en plus de 938×522 et 1280×720).
- `docs/progress/ui-c53.md` : cette note.

Interfaces existantes (`draw_goals`, `draw_flow`, `next_flow`, `flow_click`,
`go_target`, `task_views`, `current_task`, `prereq_rows`, `lock_reason`,
`reward_entries`, `destination_for`, `destination_message`, `primary_action`,
`quest_status`, layouts) conservées sans changement de signature.

## Décisions, provenance et confiance

| Sujet | Décision / correctif | Provenance | Confiance |
|---|---|---|---|
| Plusieurs actives | `quest_started` = `ql.active` ou `ql.is_started(name)` (`raw[0..4] != 0`) ; statut `Active` et action `Guide` pour chaque quête démarrée non terminée | `reborn-core::QuestLog::pick_active`/`is_started`, `reborn-formats::save::QuestStatus` (`raw[0..4]`) ; `research/12-quests.md` | élevée sur l'état lu, moyenne sur le libellé d'action |
| Objectif terminé | `task_done` exige présence dans `ql.tasks` et `is_task_done` ; quête terminée (`raw[4..8] != 0`) = `Done` + action `Disabled` | `reborn-core::QuestLog::is_task_done`/`complete_if_finished`, `crates/reborn-app/src/main.rs::quest_completed` | élevée |
| Objectif inconnu | Absent de `21_004` : jamais `done`, jamais de compteur, aucun événement de type inconnu (`Other(999)`) ne le valide ; prérequis de mode inconnu (mode 4) : quête `Locked` + `Disabled` | `21_004` (`TaskDef::kind_enum`), `reborn_core::progression::check_quest_prereqs` | élevée |
| Cible inaccessible | `go_target` renvoie `None` si aucun objet du village ne correspond aux entités des tâches non terminées ni à `QuestDef::entity` ; `next_flow(Destination, Confirm) = None` ferme le dialogue sans modifier la sélection | `main.rs` `apply_quest_flow_input` (`if let Some(index)`) ; `research/23` §4 | élevée (modèle) ; parcours réel à intégrer |
| Retour village | `QuestSelection::leave_for_village` mémorise la ligne ; `open` la restaure si l'index existe encore, sinon repli sur la quête active, sinon 0 | exigence fiche ; `main.rs` l. 3707-3713/3906-3916 (`quest_sel`) | élevée (modèle) ; branchement `main.rs` à intégrer |
| Aucune quête | `open`/`select` restent à 0, `active_index = 0`, aucune boucle de liste ni détail | `draw_goals` (`ql.defs.get`) | élevée (modèle), rendu non vu |
| Icônes de progression | `Done` pour tâche terminée / quête terminée, `Active` pour quête démarrée, `Available` pour tâche à faire, `Locked` pour prérequis non satisfait ; `draw_status_icon` inchangé | `ui_quests::draw_goals` | élevée (modèle), rendu non vu |
| Libellés / valeurs | Aucun libellé ni montant codé en dur ajouté ; clés `.LANG` et tables `21_003`/`21_004` existantes | code et fixtures | élevée |

## Tableau des cas de recette

| # | Cas | Chemin d'accès | État initial | Action | Attendu | Observé | Verdict |
|---|---|---|---|---|---|---|---|
| 1 | Aucune quête | `ui_quests::tests::empty_quest_list_is_safe_and_selection_stays_zero` | tables `21_003`/`21_004` vides, statuts vides | ouverture, sélection d'un index, départ/retour village | `active_index = 0`, sélection toujours 0, aucune panique | conforme | vérifié (modèle) ; rendu vide **non vérifié** |
| 2 | Plusieurs actives | `ui_quests::tests::several_started_quests_are_all_active_and_guidable` | 2 quêtes, 2 statuts démarrés (`raw[0..4] = 1`), `active = Test1` | lecture statut/action des deux, sélection de la 2e | les deux `Active` et `Guide` ; 1 tâche non terminée par quête | conforme après correctif | vérifié (modèle) |
| 3 | Objectif terminé | `ui_quests::tests::completed_objective_shows_done_and_disables_action` | quête à 2 tâches kind 2, puis 1 tâche terminée, puis les 2 | événement cœur `on_placed`, lecture `task_views`/`current_task`/`quest_status` | tâche Done, suivi passe à la 2e (2/2), quête Done + action Disabled | conforme | vérifié (modèle) |
| 4 | Cible inaccessible | `ui_quests::tests::unreachable_target_is_left_untouched_and_flow_closes` | tâche non terminée sur `deco_sign`, puis tâche terminée et entité quête absente | `go_target` avec 0 objet, objet non lié, objet lié à une tâche finie ; `next_flow(Destination, Confirm)` | `None` pour les cibles inaccessibles, `Some(0)` pour la cible présente ; le flux se ferme | conforme | vérifié (modèle) ; objet 3D réel **non vérifié** |
| 5 | Retour du village | `ui_quests::tests::returning_from_village_restores_the_selected_quest` | 3 quêtes, active = Test1, sélection = ligne 2 | `leave_for_village` puis `open` ; idem avec table réduite à 1 quête | ligne 2 restaurée ; index hors liste → repli sur la quête active (0) | conforme (modèle) | vérifié (modèle) ; **à intégrer** dans `main.rs` |
| 6 | Objectif inconnu | `ui_quests::tests::unknown_objective_is_never_validated_by_default` | tâche `Ghost_Task` absente de `21_004` mais présente dans `done_tasks` ; prérequis mode 4 | chargement, `task_done`, événement kind 999, statut/action | jamais `done`, aucun compteur, événement ignoré, quête `Locked` + `Disabled` | conforme | vérifié (modèle) |
| 7 | Liste, détail, tâches multiples, récompenses, prérequis | `ui_quests::tests::{tasks_rewards_and_prereqs_are_localized_without_hardcoded_text, primary_action_and_status_follow_quest_state}` (existants) | fixtures locales | lecture détail/état | clés absentes masquées, récompenses formatées, prérequis localisés ; inchangé | conforme | vérifié (non-régression) |
| 8 | Destination et flux | `ui_quests::tests::destination_and_flow_transitions_are_explicit` | Intro/Objective/Destination/Complete | avancer, confirmer, annuler, fermer, clic Skip | Dino World kinds 34/35/45, transitions explicites, Skip sans entrée | inchangé | vérifié (non-régression) |
| 9 | Layouts 938×522, 1280×720, large 2560×1080 | `goals_layout_fits_reference_and_window_sizes`, `flow_layouts_fit_reference_and_window_sizes` | 5 layouts + zones tactiles | bornes, inclusions, non-chevauchement, cibles ≥ `TARGET` | tout dans l'écran et le panneau | conforme | vérifié (géométrie) ; comparaison capture **non vérifié** |
| 10 | Rendu 1:1, souris/tactile, contraste | client | aucune référence de capture dédiée attribuée (« Captures de l'inventaire — — ») | comparaison | — | aucun cache d'assets dans ce worktree (`ui font 1_000 not loaded`), smoke synthétique seulement | **non vérifié** |

Cas sans objet : paiement/réseau/sauvegarde (aucune simulation déplacée dans le
rendu) ; audio réel (aucun cache audio dans le worktree).

## Commandes réellement lancées

- `git status --short`, `git rev-parse HEAD` : propre, `HEAD =
  817fd1d578b9e306061c88001cf17866e83e2544` ; `./dev agent conflicts --mine` :
  0 chemin partagé.
- `rustfmt --edition 2021 crates/reborn-app/src/ui_quests.rs` (seul fichier Rust touché).
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_quests` :
  **12 réussis, 0 échec** (dont 6 tests neufs C53). Premier essai : 1 échec de
  test attendu corrigé (fixture `unreachable_target` : `QuestDef::entity`
  pointait encore sur l'objet `deco_sign`, donc cible trouvée par le repli
  d'entité de quête ; fixture rendue réellement inaccessible).
- `bash tools/agent.sh env cargo test --locked -p reborn-app` : **176 réussis,
  0 échec**.
- `./dev build` : succès (5 avertissements `dead_code` préexistants hors
  périmètre, `ui_tutorial.rs`).
- `./dev smoke` : 120 images, mode 0, sortie 0 (`render: 120 frames 901.4
  FPS`), sans cache utilisateur (police UI non chargée, audio muet). Le smoke
  synthétique ne valide ni le parcours de quête ni le rendu réel.
- `./dev agent check` : voir section Remise.

## Limites et réserves

- **Rendu non visualisé** : aucun cache d'assets ni capture appariée dans ce
  worktree ; géométrie, texte, contraste, zones tactiles et réponse à
  1280×720, 938×522 et format large restent **non vérifiés** (cas 10).
- **Sélection village à intégrer** : `main.rs` conserve un `usize` `quest_sel`
  réinitialisé sur la quête active à chaque ouverture (`l. 3707-3713`). Le
  modèle `QuestSelection` est testé mais pas encore branché ; voir ci-dessous.
- Le survol/clic réel et le retour hors cible (relâchement) ne sont pas
  testés sans session graphique avec cache.
- `SKIP_PRICE = None` (PC-08) et le masque tutoriel restent hors C53
  (C54/C55).

## Branchement à intégrer dans `main.rs` (lot coordinateur)

**Restauration de la sélection au retour du village**

- Symbole : `ui_quests::QuestSelection` (`new`, `open`, `select`,
  `leave_for_village`, `selected`).
- Appelant : remplacer `let mut quest_sel = 0usize;` (`main.rs` l. 3173) par
  `let mut quest_sel = ui_quests::QuestSelection::new();`.
  - À l'ouverture de `Panel::Quests` (l. 3707-3713) : appeler
    `quest_sel.open(sess.simulation().quests());` au lieu de réécrire l'index.
  - Aux flèches Haut/Bas et au clic `Selection::Row(i)` (l. 3906-3916, 5044) :
    `quest_sel.select(ql, i)` / calcul de l'index suivant puis `select`.
  - Passages à `draw_goals` (l. 4873) et `quest_panel_action` (l. 3923, 5050) :
    `quest_sel.selected()`.
  - Avant tout départ vers le village (`quest_panel_action` branche `Guide`
    l. 2540, et confirmation `Destination { Confirm }` l. 2602) :
    `quest_sel.leave_for_village();`.
- Entrées/sorties : `open(&QuestLog)` restaure la ligne mémorisée si elle
  existe, sinon la quête active (index 0 si liste vide) ; `select(&QuestLog,
  usize)` ignore un index hors liste ; `leave_for_village()` mémorise la ligne
  courante ; `selected()` rend l'index courant. Aucune erreur possible
  (fonctions totales, aucun `unwrap`).
- Test de bout en bout attendu : ouvrir GOALS, sélectionner la 2e quête,
  *Go There!* → *Yes* (sélection du village), rouvrir GOALS → la 2e quête est
  toujours sélectionnée ; modèle : `returning_from_village_restores_the_selected_quest`.

Tant que ce remplacement n'est pas fait, le parcours réel conserve l'ancien
comportement (réinitialisation sur la quête active) : **à intégrer**.

## Remise

`./dev guard` et `./dev agent finish` : voir résultat final de remise. Aucune
fusion, aucun push, aucun worktree supprimé.
