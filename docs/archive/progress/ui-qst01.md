# QST01 — Source des objectifs et du badge

Audit et correction, base `76fc0bb4116340028b8e16974102859d60fd61c1`, branche
`agent/ui-lot-src08-geo01-qst01`, worktree
`/home/yatomi/code/perso/ice-age-village-reborn-agents/ui-lot-src08-geo01-qst01`
(28 décembre 2026).

**Périmètre d'écriture** — `crates/reborn-core/src/quests.rs` (réserve
`ui-qst01`) et cette note. Aucun autre chemin modifié. Lectures
complémentaires sans écriture : `crates/reborn-app/src/main.rs`
(`goals_count`, `quest_progress`, `quest_completed_queue`),
`crates/reborn-app/src/ui_quests.rs` (`task_views`, `current_task`,
`QuestFlow`), `crates/reborn-app/src/ui_hud.rs` (badge fiche 55/56),
`crates/reborn-core/src/simulation.rs` (`reward`), `crates/reborn-formats/src/save.rs`
(`QuestStatus`), `research/12-quests.md`, `research/23-quest-rewards.md`,
`research/61-suivi-taches-quetes.md`, `research/63-hud-code.md`,
`research/68-hud-1to1.md`. Aucune session Ghidra, aucune capture, aucune
comparaison d'image, aucune table réelle lue.

---

## 1. Décisions et méthode

- **D1 — Source du nombre.** La chaîne complète est : `QuestLog::active`
  (quête active) → `QuestLog::active_def()` → `QuestDef::tasks` (3
  emplacements au plus) moins les tâches faites → nombre décimal du badge
  (`ui_hud`, fiche 56, boîte 41×37 en 78,542) et entrées du journal GOALS.
- **D2 — Source de l'état « tâche faite ».** Le format d'origine porte cet
  état : `IceAgeQuestStatuses`, bloc de 35 octets, `raw[8..12]` = `n` (3 dans
  la capture), `raw[12..24]` = progression des 3 tâches, `raw[24..27]` =
  drapeaux de tâches faites (version 2.2.0), `raw[4..8]` = quête terminée
  (progression bloquée). Confiance élevée sur les offsets (recherche 23 §3),
  moyenne sur le libellé des drapeaux.
- **D3 — Ce que la fiche ne tranche pas.** La *catégorie* exacte comptée par le
  badge de l'original reste **M** : recherche 63 (§ Quêtes et outils) et 68 (§6)
  décrivent un appel `6c7e48` sur le résultat de `642de4` sans preuve de la
  catégorie comptée. La note documente le lien côté Reborn, elle ne prétend pas
  l'avoir prouvé sur l'original.
- **D4 — Une quête à trois étapes n'est pas trois quêtes.** Le compteur ne
  somme jamais les quêtes : seule la quête active compte. Test dédié.

---

## 2. Constat et correction

| # | Constat | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré (avant) | Confiance |
|---|---|---|---|---|---|---|---|---|
| Q1 | L'état « tâche faite » ignorait le bloc original | reprise d'une sauvegarde d'origine (tâches déjà faites) | `Simulation::initialize` → `QuestLog::with_statuses` (`simulation.rs:357`) | `QuestLog::is_task_done` | `IceAgeQuestStatuses.raw[24..27]` | tâche faite relue du bloc | `done_tasks` seul, vide au chargement : **toutes** les tâches d'une quête d'origine étaient comptées restantes ; badge et entrées GOALS faux | élevée |
| Q2 | Le drapeau de tâche n'était jamais écrit dans le bloc | fin d'une tâche | `QuestLog::on_placed` / `on_collected` / `on_*_event` → `mark_done` | `mark_done` | bloc 35 octets | `raw[24 + emplacement] = 1` | seul `done_tasks` (supplément de checkpoint Reborn) était mis à jour : la sauvegarde `IceAgeQuestStatuses` relue par le jeu d'origine perdait la tâche | élevée |
| Q3 | Aucune source unique pour le compteur | affichage HUD | `main.rs:5321-5328` (closure locale `goals_count`) | anon. | `QuestDef::tasks` + `is_task_done` | une fonction du cœur | la formule est recopiée dans la boucle de rendu ; aucun test ne la relie au journal GOALS | élevée |
| Q4 | Bloc neuf sans nombre d'emplacements | création d'une entrée de statut | `QuestLog::accept` / `complete_if_finished` / `ensure_active_status` | `QuestStatus::new` | `raw[8..12]` = `n` | `n = 3` comme la capture | `raw[8..12] = 0` : relecture par le sérialiseur d'origine douteuse (0 emplacement) | moyenne (capture 3 entrées) |
| Q5 | Une quête terminée mais récompense en attente | fin de la dernière tâche | `QuestLog::complete_if_finished` | `mark_status_completed` + `pick_active` | `raw[4..8] = 1` ; récompense appliquée par `Simulation::reward` | badge sur la quête suivante, terminée à 0 | comportement correct, non testé | élevée (code), M sur l'ordre d'affichage de la popup |

**Corrections (Q1–Q4)** :

1. `is_task_done` lit d'abord le bloc : quête terminée (`raw[4..8] != 0`) →
   tâche faite ; sinon `raw[24 + emplacement] != 0` → tâche faite ; la liste
   `done_tasks` reste le supplément de checkpoint des profils Reborn anciens
   (aucune migration destructive, relecture des deux).
2. `mark_done` écrit `raw[24 + emplacement] = 1`, en créant l'entrée de statut
   (état « activée ») si elle manquait : la sauvegarde reste relisible par le
   serialiseur d'origine.
3. `with_statuses` recopie les drapeaux du bloc dans `done_tasks`
   (`adopt_status_flags`) pour les appelants qui lisent la liste
   (`main.rs::quest_progress`).
4. Les trois créations de statut passent par `fresh_status`, qui inscrit
   `raw[8..12] = 3` (`n` de la capture).
5. Deux fonctions publiques exposent la source du badge :
   `QuestLog::remaining_tasks(&self, quest: &str) -> usize` et
   `QuestLog::active_remaining_tasks(&self) -> usize`.

---

## 3. Chaîne vérifiée (état après correction)

| Maillon | Site | Rôle |
|---|---|---|
| quête active | `QuestLog::active` (`pick_active` : premier statut activé non terminé, sinon première quête sans entrée) | désigne la quête guidée |
| tâches restantes | `QuestLog::remaining_tasks` / `active_remaining_tasks` | `QuestDef::tasks` moins `is_task_done` |
| entrées visibles | `ui_quests::task_views` (filtre `.LANG` + compteur `kind 19`), journal `draw_goals` | une ligne par tâche visible ; la tâche masquée faute de clé `.LANG` reste comptée par le cœur (limite §6) |
| nombre du HUD | `main.rs:5321` → `ui_hud::draw_hud(..., goals_count, ...)` → fiche 56 | nombre décimal, 0 masque le badge (`ui_hud` l. 718) |
| popup de complétion | `main.rs:3875-3900` (`quest_completed_queue`) | déclenchée par `raw[4..8] != 0`, donc pour une quête terminée dont la récompense peut être encore en file |

---

## 4. Tests ajoutés (`crates/reborn-core/src/quests.rs`, module `tests`)

| Test | Ce qu'il démontre |
|---|---|
| `badge_counts_tasks_of_one_quest_not_quests` | une quête à **trois** étapes → 3 ; **trois** quêtes d'une étape → 1 pour l'active (et 1 pour une autre quête prises séparément, jamais la somme) |
| `completed_quest_counts_zero_while_reward_is_pending` | quête terminée (`raw[4..8] = 1`, récompense encore due) → 0 restante, l'active passe à la suivante, drapeau `raw[24] = 1` et `raw[8..12] = 3` écrits |
| `original_task_flags_drive_done_state_and_count` | bloc d'origine relu (`raw[25] = 1`, progression `raw[12..16] = 1`) → tâche 2 faite, 2 restantes sur 3, miroir `done_tasks` rempli |
| `done_flag_survives_a_reload_without_the_checkpoint_supplement` | le bloc 35 octets suffit à lui seul : rechargement sans `done_tasks` → 1 tâche faite, 1 restante |

Les quatre tests utilisent un journal synthétique (`log_with`) construit sur
les tables de test existantes (`quest_table`/`task_table`), sans cache.

---

## 5. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status --short` | arbre propre avant modification |
| `./dev agent conflicts --mine` | `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-core` | `90 passed; 0 failed` (lib) + 4 + 8 tests d'intégration |
| `bash tools/agent.sh env cargo test --locked -p reborn-core quests` | `14 passed; 0 failed` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `265 passed; 0 failed; 1 ignored` |
| `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-core/src/quests.rs` | **écarts préexistants** dans le fichier (style `let … else { … }` sur une ligne, `matches!` sur une ligne) ; aucune réécriture globale appliquée, le nouveau code suit le style local |

---

## 6. Branchement attendu côté intégrateur (`main.rs`)

- **Fonction** : `reborn_core::QuestLog::active_remaining_tasks(&self) -> usize`
  (et `remaining_tasks(&self, quest: &str) -> usize`).
- **Site d'appel** : `crates/reborn-app/src/main.rs` l. 5321-5328, remplacer la
  closure locale
  ```rust
  let goals_count = quests.active_def().map_or(0, |quest| {
      quest.tasks.iter().filter(|task| !quests.is_task_done(&quest.name, task)).count()
  });
  ```
  par `let goals_count = quests.active_remaining_tasks();`.
- **Entrées / sorties** : aucune entrée ; rend le nombre de tâches de la quête
  active non faites (0 si aucune quête active). Aucune erreur possible.
- **Gestion d'erreur** : quête active inconnue ou absente → 0 ; tâche absente
  de la définition → ignorée.
- **Test attendu** : couvert par
  `quests::tests::badge_counts_tasks_of_one_quest_not_quests` et
  `quests::tests::completed_quest_counts_zero_while_reward_is_pending`. Un
  test d'application peut comparer la valeur passée à `ui_hud::draw_hud` avec
  `quests.active_remaining_tasks()`.
- **Autre consommateur à aligner** : `main.rs:1568` (`quest_progress`) lit
  `done_tasks` ; il reste correct grâce à `adopt_status_flags`, qui recopie les
  drapeaux du bloc au chargement.

---

## 7. Limites

- La **catégorie** comptée par le badge de l'original reste **M** (recherche 63,
  68) : ce lot prouve le lien interne au client, pas l'identité 1:1 avec
  l'original.
- La progression par tâche (`raw[12..24]`) n'est **pas** écrite : seuls les
  drapeaux le sont. `QuestLog::progress` reste en mémoire (supplément de
  checkpoint). Prochaine étape : écrire `raw[12 + 4 * emplacement]` sur chaque
  progression, ce qui demande de confirmer l'unité de ces `u32` (la capture
  montre `1, 256, 0` pour `Breeding1`).
- L'emplacement d'une tâche est déduit du rang dans `QuestDef::tasks` (les
  emplacements vides sont omis par le parseur de `21_003`) ; les tables livrées
  remplissent les emplacements de tête, non revérifié ici sur les 1 320 quêtes.
- Une tâche dont la clé `.LANG` manque est comptée par le cœur mais masquée par
  `ui_quests::task_views` : le nombre du HUD peut dépasser les entrées visibles
  (défaut d'affichage, hors périmètre `quests.rs`, à transmettre à QST02).
- Géométrie et langue longue : le badge est une boîte fixe `41×37` en 78,542
  (`ui_hud`), non touchée ici ; le nombre reste un chiffre (3 tâches au plus
  par quête). Aucune vérification aux résolutions 938×522, 1168×730, 1280×720
  et 1024×768 n'est due pour ce module sans rendu.
- Aucun essai du client avec cache local : les vérifications sont des tests
  unitaires synthétiques.

---

## 8. Prochain contrôle

1. Intégrateur : remplacer la closure `goals_count` par
   `quests.active_remaining_tasks()` puis rejouer le parcours HUD → GOALS au
   clavier et vérifier que badge et journal affichent le même nombre.
2. QST02 : aligner la visibilité des entrées GOALS sur le compteur (tâche sans
   clé `.LANG`) et décider de masquer ou de compter.
3. QST (cœur) : écrire la progression `raw[12..24]` après confirmation de
   l'unité, puis étendre `QuestLog` à la file de récompenses (l'état
   « récompense en attente » n'existe aujourd'hui que par `raw[4..8]`).
4. Vérifier sur une sauvegarde d'origine (profil privé) que les drapeaux
   `raw[24..27]` relus donnent le bon nombre de tâches restantes.
