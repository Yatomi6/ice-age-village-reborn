# Q4 — Suivi étendu des types de tâches de quête

## Résultat

- `crates/reborn-core/src/quests.rs` : modèles de progression de
  `FUN_006c6428` (`research/12-quests.md`, `research/23-quest-rewards.md`) :
  - `QuestLog::on_entity_event(kind, entity, delta, now_ms)` — correspondance
    d'entité `c == 2` + delta plafonné à la cible (`TaskDef::e`), kinds 1, 4,
    10, 11, 18, 29, 48, 50, 51, 52 ;
  - `QuestLog::on_absolute_event(kind, value, now_ms)` — `min(valeur, cible)`,
    kinds 3, 5, 7, 13, 14, 15, 16, 17, 21, 24, 33, 39, 49 ;
  - `QuestLog::on_increment_event(kind, delta, now_ms)` — incrément plafonné,
    kinds 6, 8, 20, 22, 23, 25..47 (hors 19/44/45) ;
  - `QuestLog::on_entity_list_event(entity, delta, now_ms)` — kind 44 sur
    `TaskDef::entities` (formule `FUN_006ca86c` non décodée, approximation
    documentée) ;
  - `QuestLog::progress` : progression partielle par tâche, incluse dans
    `Checkpoint`/reprise (supplément en mémoire) ; aucun changement du format
    `IceAgeQuestStatuses` ni de la sémantique des kinds 2, 9, 19.
  - Les kinds non sourcés ou sans résolveur (12, 45, inconnus) restent inertes.
- `crates/reborn-core/src/simulation.rs` : branchements sur les événements
  existants — placement (`placed` : kinds 1, 11, 38 depuis l'inventaire,
  3 niveau), récolte (`harvest` : 51), pièces (`credit`, `sell`,
  `collect_at_stage` : 5), adoption (`adopt` : 10), reprise via `Checkpoint`.
- `crates/reborn-core/src/game.rs` : `Session::load` remet `progress` à zéro ;
  `collection_event` alimente le kind 21 (collections complétées) ; `start_run`
  alimente le kind 26 ; `finish_run` (Kung-Fu Scrat) alimente le kind 39.
- Documentation : `research/61-suivi-taches-quetes.md` (tableau des 52 kinds :
  sémantique, déclencheur, provenance, confiance, implémenté oui/non + raison).

## Tests ajoutés

- `quests.rs` : `entity_progress_caps_and_completes_once`,
  `absolute_progression_sets_min_and_completes`,
  `entity_list_matches_members_and_caps`, `default_increment_caps_and_completes`,
  `unsupported_kinds_are_inert`, `harvest_tracks_kind_51_entity`.
- `simulation.rs` : `partial_generic_progress_survives_checkpoint` (progression
  partielle, reprise `Checkpoint` identique, complétion unique).

## Commandes exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-core` → 75 tests OK
  (dont 6 nouveaux dans `quests.rs` et 1 nouveau dans `simulation.rs`),
  4 tests `anim` OK, 8 tests `village` OK.
- `bash tools/agent.sh env ./dev agent check` → OK (build, tests, Clippy avec
  avertissements préexistants, 118 tests Python OK).
- `bash tools/agent.sh env ./dev guard` → OK.

## Limites

- Delta des événements branchés fixé à 1 (non sourcé événement par événement).
- Kind 5 : solde de pièces courant (solde vs total cumulé à confirmer).
- Kind 44 : formule exacte de `FUN_006ca86c` non décodée.
- Kinds 12 et 45 non suivis (résolveurs non modélisés) ; kinds sans événement
  dans `Simulation` disponibles via l'API mais non branchés.
- Aucun accès Ghidra ni modification de `reborn-app`, `reborn-formats` ou UI.
