# Relais · lot `quetes-sans-bulle` — problème R (quêtes réalisables sans avoir vu leur bulle)

Base `7d6be26`, branche `agent/quetes-sans-bulle`. Commit code :
`f364a7ef7d1c10479ea93211b55a7f3a10ab26fd`. Aucun fichier partagé
(`PROGRESS.md`, `UNKNOWNS.md`, `main.rs`, `Cargo.toml`) modifié ; aucun
`hud.rs`/`village.rs`/`clutter.rs` touché (le dispatch du noyau suffit).

## Constat propriétaire (R)

Une quête **disponible** doit progresser et se terminer même si sa bulle n'a
pas été vue/cliquée. Dans le client, les événements n'étaient distribués
qu'aux quêtes `is_started` (`raw[0..4] != 0`), or `accept()` n'était appelé
qu'à l'acceptation de P24, donc une quête offerte non acceptée restait figée.

## Ce que fait l'original (dump `~/tmp/reborn-exports/all.txt`)

- `006c9af0` collecte les candidates de `006ca0c0` (prérequis, niveau,
  porteur) et crée une **entrée de statut** par quête offerte ; `006ca48c`
  l'insère dans le gestionnaire (`+0x1f8`), vérifie les prérequis et annonce
  `Quest_NewQuest`. La bulle de `0071eae8` dépend du drapeau d'offre
  `+0x52 != 0` ; `006c89b0` (clic bulle/P24) efface `+0x52`.
- `006c6428` parcourt les statuts non clos (`+0x50 == 0`) et fait avancer
  leurs tâches ; `006c70fc`/`006cb6ac` marquent la quête fermée (`+0x50 = 1`)
  et ouvrent P9 (récompense) une fois toutes les tâches faites.
- `006c7e48` construit la liste des offres (six au plus, un porteur par
  acteur) ; la capture d'origine montre `Breeding1` `(1,0)` et
  `Placement1`/`CompleteFamily1` `(0,0)`.
- **Nuance / décision R** : `006c6428` saute les statuts dont `+0x52 != 0`
  (offre en attente de clic). L'exigence du propriétaire (« réaliser sans
  avoir vu la bulle ») est plus large : nous faisons progresser toute quête
  **offerte** (présente dans les entrées), que sa bulle ait été lue ou non.
  L'instant exact où l'original efface `+0x52` pour une quête ordinaire
  (clic bulle `0071f160` → `006c89b0`) reste à confronter à l'original ;
  c'est l'UNKNOWN principal de ce lot.
- La correspondance des drapeaux du client (`raw[0..4]` = acceptée/lue,
  `raw[4..8]` = terminée) est conservée pour ne pas casser les sauvegardes
  ni les tests ; le binaire suggère `+0x50` = close/terminée et `+0x52` =
  offre en attente (voir UNKNOWNS).

## Correctif

- `reborn-core/src/quests.rs` : ensemble d'exécution `available` (non
  sérialisé), `set_available`/`is_available`, `receives_events` (acceptée
  **ou** disponible, non terminée), `progressable_names` et `dispatch` qui
  applique chaque événement à toutes les quêtes progressables (ordre de la
  table) puis restaure `active`.
  Tous les événements (`on_placed`, `on_collected`, `on_coins`, `harvest`,
  `on_entity_event`, `on_absolute_event`, `on_increment_event`,
  `on_entity_list_event`, `on_village_*`, `on_village_objective`) passent
  par ce dispatch ; les helpers `*_one` gardent la logique mono-quête
  existante. `pick_active` préfère une quête acceptée, puis disponible ;
  `with_statuses` rend progressables les statuts `(0,0)` d'une sauvegarde
  d'origine. Le repli `active` du dispatch est limité aux journaux sans
  statut (tests unitaires, `Simulation`) : en jeu, une quête verrouillée ne
  progresse pas.
- `reborn-app/src/loading/quest.rs` : `refresh` déclare disponibles les
  quêtes **offertes** (celles conservées/ajoutées dans les entrées, donc
  limitées à six et un porteur par acteur). `seen`/`accepted` restent
  `log.is_started` : bulles, P24, P8, GO, tiroir et `TaskList` inchangés.
- Récompense : une quête terminée sans acceptation reste dans `entries`
  jusqu'au `open_quests` suivant (qui la met en file P9 puis la retire via
  `refresh`), donc crédit unique et pas de re-crédit.

## Tests

- `cargo test --locked -p reborn-core` : **142 passés**, 0 échec (23 tests
  `quests`, dont `available_quest_progresses_and_completes_without_acceptance`,
  `village_objectives_progress_when_available_without_acceptance`,
  `village_harvest_counts_available_quests_without_bubble`,
  `available_dispatch_covers_only_available_and_unfinished_quests`,
  `loaded_placeholder_status_is_progressable_before_bubble`).
- `cargo test --locked -p reborn-app quest` : **31 passés**, 0 échec, 7
  ignorés, dont le nouveau test déterministe
  `available_quest_progresses_without_bubble_and_keeps_bubbles_intact`.
- Suite non ignorée complète de `reborn-app` : **343 passés**, 0 échec,
  37 ignorés.
- Tests ignorés cache privé (Xvnc GLX + Mesa) : `available_quest_without_bubble_rewards_once_private_cache`
  **ok** (Placement1 terminée sans bulle, P9 crédité une fois, bulle de
  CompleteFamily1 intacte, CollectFamily1 débloquée) ; non-régression
  `goals_after_skip_open_both_quests_and_retire_completed_entries`,
  `sid_bubble_opens_intro_and_sliding_hint`, `go_to_private_cache`,
  `go_to_placement_private_cache`, `p24_scrim_capture` : tous **ok**.
- Aucune capture d'écran nouvelle (non nécessaire au correctif) ; logs dans
  `target/quetes-sans-bulle-captures/` (hors Git).

## UNKNOWNS à reporter par l'intégrateur

- Instant exact d'effacement de `+0x52` (offre en attente) pour une quête
  ordinaire dans l'original : le clic de bulle/P24 (`0071f160` → `006c89b0`)
  est établi, mais `006c6428` saute encore `+0x52 != 0`. Le comportement
  livré (progresser dès l'offre) suit la demande R ; une capture/essai de
  l'original permettrait de trancher.
- Correspondance des drapeaux : client `raw[0..4]` = acceptée/lue,
  `raw[4..8]` = terminée ; binaire `+0x50` = close/terminée, `+0x52` = offre
  en attente. Non remappée pour préserver sauvegardes et tests existants.
- `available` n'est pas sérialisé : reconstruit à chaque `refresh` depuis les
  entrées offertes. Une quête débloquée mais hors entrées (limite de six,
  conflit de porteur) ne progresse pas tant qu'elle n'est pas offerte.
- Une quête terminée sans acceptation crée un statut `raw[0]=1` (statut créé
  « démarré » pour la sauvegarde) alors que sa bulle n'a jamais été lue ; son
  entrée étant retirée, l'état « lue » n'est plus distinguable pour une quête
  déjà terminée.

## Lancement (essai propriétaire)

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Attendu : après le niveau 2 (ou via F1 → Progression → Sauter le tuto),
accomplir une tâche d'une quête disponible **sans cliquer sa bulle** (ex.
déplacer la paroi pour Placement1) : le compteur avance, la quête se termine
et P9 crédite sa récompense une seule fois ; bulles, P24/P8 et GO restent
fonctionnels, et les quêtes déjà terminées ne sont pas rejouées.
