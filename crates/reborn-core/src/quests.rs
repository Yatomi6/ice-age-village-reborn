//! Quest tracking (deterministic, render-free).
//!
//! Definitions come from the original tables (`reborn_formats::quests`,
//! `21_003` + `21_004`) and the player state from `IceAgeQuestStatuses`.
//! Task kinds and quest status flags are documented in
//! `research/12-quests.md` and `research/23-quest-rewards.md`: 2 =
//! acquire/place element, 9 = collect production, 19 = collect coins. The
//! generic progression models of `FUN_006c6428` (entity match, absolute
//! value, entity list, default increment) are exposed for the other sourced
//! kinds; kinds without a sourced event stay inert (research/61).
//!
//! `IceAgeQuestStatuses` raw block (35 bytes): `raw[0..4]` = quest activated
//! (runtime `+0x50`), `raw[4..8]` = quest completed (runtime `+0x52`,
//! progression blocked when non-null).

use reborn_formats::quests::{parse_quests, parse_tasks, QuestDef, TaskDef};
use reborn_formats::save::QuestStatus;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Layout of the 35-byte `IceAgeQuestStatuses` block (`research/23` §3,
/// `research/12` § Mise à jour Q1): `raw[0..4]` quest started, `raw[4..8]`
/// quest completed (progression blocked), `raw[8..12]` = `n` task slots (3 in
/// the reference capture), `raw[12..24]` = progression of the 3 tasks,
/// `raw[24..27]` = per-task done flags (version 2.2.0), `raw[27..35]` =
/// timestamp ms. Confidence high on the offsets, medium on the flag labels.
const TASK_SLOTS: usize = 3;
const TASK_FLAG_OFFSET: usize = 24;
const TASK_COUNT_RANGE: std::ops::Range<usize> = 8..12;

/// Fresh status block carrying the slot count of the original serializer.
fn fresh_status(name: &str, started: bool, now_ms: u64) -> QuestStatus {
    let mut st = QuestStatus::new(name, u32::from(started), 0, now_ms);
    st.raw[TASK_COUNT_RANGE].copy_from_slice(&(TASK_SLOTS as u32).to_le_bytes());
    st
}

/// Raw `u32` at offset 0 of the 35-byte status block: quest started/visible.
fn status_started(s: &QuestStatus) -> bool {
    u32::from_le_bytes(s.raw[0..4].try_into().unwrap()) != 0
}

/// Raw `u32` at offset 4: quest completed/closed (blocks task progress).
fn status_completed(s: &QuestStatus) -> bool {
    u32::from_le_bytes(s.raw[4..8].try_into().unwrap()) != 0
}

fn mark_status_started(s: &mut QuestStatus, now_ms: u64) {
    s.set_state(1, now_ms);
}

fn mark_status_completed(s: &mut QuestStatus, now_ms: u64) {
    s.set_state(1, now_ms);
    s.raw[4..8].copy_from_slice(&1u32.to_le_bytes());
}

/// Progression kind groups from `FUN_006c6428` (`research/12-quests.md`,
/// `research/23-quest-rewards.md`). Kinds 2/9/19 keep their existing
/// dedicated semantics and are excluded from the generic helpers. Kind 12
/// (replace progress from player state) and 45 (Dino World world list) are
/// not tracked: their resolver is not modelled here.
fn entity_event_kind(kind: u16) -> bool {
    matches!(kind, 1 | 4 | 10 | 11 | 18 | 29 | 48 | 50 | 51 | 52)
}

fn absolute_kind(kind: u16) -> bool {
    matches!(
        kind,
        3 | 5 | 7 | 13 | 14 | 15 | 16 | 17 | 21 | 24 | 33 | 39 | 49
    )
}

fn default_increment_kind(kind: u16) -> bool {
    matches!(
        kind,
        6 | 8
            | 20
            | 22
            | 23
            | 25
            | 26
            | 27
            | 28
            | 30
            | 31
            | 32
            | 34
            | 35
            | 36
            | 37
            | 38
            | 40
            | 41
            | 42
            | 43
            | 46
            | 47
    )
}

pub struct QuestLog {
    pub defs: Vec<QuestDef>,
    by_name: HashMap<String, usize>,
    pub tasks: HashMap<String, TaskDef>,
    pub statuses: Vec<QuestStatus>,
    /// Quêtes disponibles (débloquées par prérequis et niveau) mais pas
    /// encore acceptées par la bulle/P24. Elles reçoivent les événements du
    /// joueur comme les quêtes acceptées : une quête peut progresser et se
    /// terminer sans que sa bulle ait été ouverte (`006c9af0`/`006ca48c`).
    /// Ensemble d'exécution, non sérialisé : `quest::refresh` le reconstruit
    /// depuis les candidates débloquées à chaque rafraîchissement.
    available: HashSet<String>,
    /// Coins collected for the active quest (kind 19).
    pub collected: HashMap<String, u64>,
    /// Partial progression of generic-model tasks, keyed by task name.
    pub progress: HashMap<String, u32>,
    pub done_tasks: HashMap<String, Vec<String>>,
    /// Quest currently shown / being progressed.
    pub active: Option<String>,
}

impl QuestLog {
    /// Load tables `21_003` (quests) and `21_004` (tasks) from the cache.
    pub fn load(cache: &Path) -> Result<Self, String> {
        let q = std::fs::read(cache.join("tables/21_003.bin")).map_err(|e| e.to_string())?;
        let t = std::fs::read(cache.join("tables/21_004.bin")).map_err(|e| e.to_string())?;
        Self::from_data(&q, &t)
    }

    pub fn from_data(quest_data: &[u8], task_data: &[u8]) -> Result<Self, String> {
        let defs = parse_quests(quest_data).ok_or("21_003 parse failed")?;
        let task_list = parse_tasks(task_data).ok_or("21_004 parse failed")?;
        Ok(Self::from_definitions(defs, task_list))
    }

    /// Build the same indexes for already decoded quest and task tables.
    pub fn from_definitions(defs: Vec<QuestDef>, task_list: Vec<TaskDef>) -> Self {
        let by_name = defs
            .iter()
            .enumerate()
            .map(|(i, q)| (q.name.clone(), i))
            .collect();
        let tasks = task_list.into_iter().map(|t| (t.name.clone(), t)).collect();
        Self {
            defs,
            by_name,
            tasks,
            statuses: Vec::new(),
            available: HashSet::new(),
            collected: HashMap::new(),
            progress: HashMap::new(),
            done_tasks: HashMap::new(),
            active: None,
        }
    }

    /// Provide the original `IceAgeQuestStatuses` entries and pick the active
    /// quest: first status started and not completed (`raw[0..4] != 0` and
    /// `raw[4..8] == 0`), else first quest without a status entry.
    pub fn with_statuses(mut self, statuses: Vec<QuestStatus>) -> Self {
        self.statuses = statuses;
        self.adopt_status_flags();
        // Entrées (0, 0) d'une sauvegarde d'origine (ex. Placement1 et
        // CompleteFamily1 de la capture) : quêtes ouvertes non terminées,
        // sans bulle en attente ; elles progressent déjà.
        for st in &self.statuses {
            if !status_started(st) && !status_completed(st) {
                self.available.insert(st.name.clone());
            }
        }
        self.active = self.pick_active();
        self
    }

    /// Remplace l'ensemble des quêtes disponibles (débloquées et non
    /// terminées). Appelé par `quest::refresh` avec les candidates issues de
    /// `unlocked_quests` (niveau + prérequis + quêtes terminées).
    pub fn set_available(&mut self, names: impl IntoIterator<Item = String>) {
        self.available.clear();
        for name in names {
            if self.def(&name).is_some() && !self.is_completed(&name) {
                self.available.insert(name);
            }
        }
    }

    /// Vraie si la quête est actuellement disponible (débloquée), même sans
    /// acceptation par la bulle ou P24.
    pub fn is_available(&self, name: &str) -> bool {
        self.available.contains(name)
    }

    /// Une quête non terminée reçoit les événements dès qu'elle est acceptée
    /// (`raw[0..4] != 0`) ou disponible (`available`). `available` est plus
    /// large que l'ancien filtre `is_started` : c'est lui qui permet de
    /// progresser avant le clic de bulle.
    fn receives_events(&self, name: &str) -> bool {
        !self.is_completed(name) && (self.is_started(name) || self.available.contains(name))
    }

    /// Quêtes à parcourir pour un événement, dans l'ordre de la table : les
    /// quêtes acceptées ou disponibles non terminées. Le repli `active` ne
    /// sert qu'aux journaux sans statut (tests unitaires, `Simulation` avant
    /// `ensure_active_status`) ; en jeu, `available` et les statuts sont
    /// peuplés, donc une quête verrouillée ne peut pas progresser.
    fn progressable_names(&self) -> Vec<String> {
        let active = self.active.as_deref();
        let active_fallback = self.available.is_empty() && self.statuses.is_empty();
        self.defs
            .iter()
            .filter(|def| {
                self.receives_events(&def.name)
                    || (active_fallback && active == Some(def.name.as_str()))
            })
            .map(|def| def.name.clone())
            .collect()
    }

    /// Applique un pas de progression à chaque quête progressable, avec
    /// `active` basculé sur chacune, puis restaure la sélection : la quête
    /// active si elle reçoit encore les événements, sinon la quête désignée
    /// par le dernier `complete_if_finished` (`pick_active`).
    fn dispatch(&mut self, mut step: impl FnMut(&mut Self) -> Option<String>) -> Option<String> {
        let names = self.progressable_names();
        let selection = self.active.take();
        let mut completed = None;
        let mut pick_after = None;
        for name in &names {
            self.active = Some(name.clone());
            if let Some(quest) = step(self) {
                completed.get_or_insert(quest);
                pick_after = self.active.clone();
                self.active = None;
            }
        }
        self.active = selection
            .filter(|name| names.contains(name) && !self.is_completed(name))
            .or_else(|| pick_after.filter(|name| !self.is_completed(name)));
        completed
    }

    /// Slot (0..3) of a task inside its quest status block. `QuestDef::tasks`
    /// drops empty slots; the shipped tables fill the leading slots
    /// (`research/12`), so the list index is the block slot.
    fn task_slot(&self, quest: &str, task: &str) -> Option<usize> {
        let def = self.def(quest)?;
        let slot = def.tasks.iter().position(|t| t == task)?;
        (slot < TASK_SLOTS).then_some(slot)
    }

    /// Mirror the original per-task done flags (`raw[24..27]`) into
    /// `done_tasks` so callers that read the list keep seeing saved work.
    fn adopt_status_flags(&mut self) {
        let mut flagged: Vec<(String, String)> = Vec::new();
        for st in &self.statuses {
            let Some(def) = self.def(&st.name) else {
                continue;
            };
            for (slot, task) in def.tasks.iter().take(TASK_SLOTS).enumerate() {
                if st.raw[TASK_FLAG_OFFSET + slot] != 0 {
                    flagged.push((st.name.clone(), task.clone()));
                }
            }
        }
        for (quest, task) in flagged {
            let e = self.done_tasks.entry(quest).or_default();
            if !e.iter().any(|t| *t == task) {
                e.push(task);
            }
        }
    }

    pub(crate) fn pick_active(&self) -> Option<String> {
        if let Some(s) = self
            .statuses
            .iter()
            .find(|s| status_started(s) && !status_completed(s))
        {
            return Some(s.name.clone());
        }
        if let Some(name) = self
            .defs
            .iter()
            .find(|q| self.available.contains(&q.name))
            .map(|q| q.name.clone())
        {
            return Some(name);
        }
        // Start the first quest that has no status entry yet.
        self.defs
            .iter()
            .find(|q| !self.statuses.iter().any(|s| s.name == q.name))
            .map(|q| q.name.clone())
    }

    pub fn def(&self, name: &str) -> Option<&QuestDef> {
        self.by_name.get(name).and_then(|i| self.defs.get(*i))
    }

    pub fn status(&self, name: &str) -> Option<&QuestStatus> {
        self.statuses.iter().find(|s| s.name == name)
    }

    pub fn active_def(&self) -> Option<&QuestDef> {
        self.active.as_deref().and_then(|n| self.def(n))
    }

    /// A task is done when the original status block says so
    /// (`raw[24 + slot]`, or a completed quest whose progression is blocked),
    /// with `done_tasks` as the checkpoint supplement for older Reborn
    /// profiles. The block is the source the save and the original game read.
    pub fn is_task_done(&self, quest: &str, task: &str) -> bool {
        if let Some(st) = self.status(quest) {
            if status_completed(st) {
                return true;
            }
            if let Some(slot) = self.task_slot(quest, task) {
                if st.raw[TASK_FLAG_OFFSET + slot] != 0 {
                    return true;
                }
            }
        }
        self.done_tasks
            .get(quest)
            .is_some_and(|v| v.iter().any(|t| t == task))
    }

    /// Remaining tasks of `quest`: entries of `QuestDef::tasks` not done.
    /// Single source for the HUD counter (badge fiche 56 of `P=0`) and the
    /// GOALS journal entries: one three-step quest yields 3, three one-step
    /// quests yield 1 each (only the active quest is counted).
    pub fn remaining_tasks(&self, quest: &str) -> usize {
        self.def(quest).map_or(0, |def| {
            def.tasks
                .iter()
                .filter(|task| !self.is_task_done(quest, task))
                .count()
        })
    }

    /// Remaining tasks of the active quest (0 when none is active).
    pub fn active_remaining_tasks(&self) -> usize {
        self.active
            .as_deref()
            .map_or(0, |quest| self.remaining_tasks(quest))
    }

    /// Marks a task done in memory **and** in the original status block
    /// (`raw[24 + slot]`); the entry is created started when missing so the
    /// save stays readable by the original serializer.
    fn mark_done(&mut self, quest: &str, task: &str, now_ms: u64) {
        let e = self.done_tasks.entry(quest.to_string()).or_default();
        if !e.iter().any(|t| t == task) {
            e.push(task.to_string());
        }
        let Some(slot) = self.task_slot(quest, task) else {
            return;
        };
        if let Some(st) = self.statuses.iter_mut().find(|s| s.name == quest) {
            st.raw[TASK_FLAG_OFFSET + slot] = 1;
        } else {
            let mut st = fresh_status(quest, true, now_ms);
            st.raw[TASK_FLAG_OFFSET + slot] = 1;
            self.statuses.push(st);
        }
    }

    fn complete_if_finished(&mut self, quest: &str, now_ms: u64) -> bool {
        let Some(def) = self.def(quest).cloned() else {
            return false;
        };
        let all = def.tasks.iter().all(|t| self.is_task_done(quest, t));
        if !all {
            return false;
        }
        if let Some(st) = self.statuses.iter_mut().find(|s| s.name == quest) {
            mark_status_completed(st, now_ms);
        } else {
            let mut st = fresh_status(quest, true, now_ms);
            st.raw[4..8].copy_from_slice(&1u32.to_le_bytes());
            self.statuses.push(st);
        }
        if self.active.as_deref() == Some(quest) {
            self.active = self.pick_active();
        }
        true
    }

    /// 00670858 : seul un emplacement attribué valide l’achat (type 10).
    /// Le propriétaire du portefeuille applique la récompense éventuelle.
    pub fn adopt(
        &mut self,
        nursery: &mut crate::breeding::Nursery,
        baby: crate::breeding::Baby,
        now_ms: u64,
    ) -> Result<(usize, Option<String>), crate::breeding::AdoptionError> {
        let species = baby.species.clone();
        let slot = nursery.adopt(baby)?;
        Ok((slot, self.on_village_entity_event(10, &species, 1, now_ms)))
    }

    /// An element was acquired/placed: completes kind-2 tasks of every
    /// progressable quest.
    pub fn on_placed(&mut self, entity: &str, now_ms: u64) -> Option<String> {
        self.dispatch(|log| log.on_placed_one(entity, now_ms))
    }

    fn on_placed_one(&mut self, entity: &str, now_ms: u64) -> Option<String> {
        let Some(quest) = self.active.clone() else {
            return None;
        };
        let Some(def) = self.def(&quest).cloned() else {
            return None;
        };
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            if let Some(td) = self.tasks.get(t) {
                if td.kind == 2 && (td.entity == entity || td.entities.iter().any(|e| e == entity))
                {
                    self.mark_done(&quest, t, now_ms);
                    changed = true;
                }
            }
        }
        if changed && self.complete_if_finished(&quest, now_ms) {
            Some(quest)
        } else {
            None
        }
    }

    /// Dispatch an entity event to every progressable quest (acceptée ou
    /// disponible).
    pub fn on_village_entity_event(
        &mut self,
        kind: u16,
        entity: &str,
        delta: u32,
        now_ms: u64,
    ) -> Option<String> {
        self.on_entity_event(kind, entity, delta, now_ms)
    }

    /// Dispatch a confirmed placement to every progressable quest.
    pub fn on_village_placed(&mut self, entity: &str, now_ms: u64) -> Option<String> {
        self.on_placed(entity, now_ms)
    }

    /// Dispatch an increment event to every progressable quest.
    pub fn on_village_increment_event(
        &mut self,
        kind: u16,
        delta: u32,
        now_ms: u64,
    ) -> Option<String> {
        self.on_increment_event(kind, delta, now_ms)
    }

    /// Production collected from `entity` (animal): completes kind-9 tasks.
    pub fn on_collected(&mut self, entity: &str, now_ms: u64) -> Option<String> {
        self.dispatch(|log| log.on_collected_one(entity, now_ms))
    }

    fn on_collected_one(&mut self, entity: &str, now_ms: u64) -> Option<String> {
        let Some(quest) = self.active.clone() else {
            return None;
        };
        let Some(def) = self.def(&quest).cloned() else {
            return None;
        };
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            if let Some(td) = self.tasks.get(t) {
                if td.kind == 9 && (td.entity == entity || td.entities.iter().any(|e| e == entity))
                {
                    self.mark_done(&quest, t, now_ms);
                    changed = true;
                }
            }
        }
        if changed && self.complete_if_finished(&quest, now_ms) {
            Some(quest)
        } else {
            None
        }
    }

    /// Count a harvest once, even when it finishes a quest.
    pub fn harvest(&mut self, entity: &str, coins: u64, now_ms: u64) -> Option<String> {
        self.dispatch(|log| log.harvest_one(entity, coins, now_ms))
    }

    fn harvest_one(&mut self, entity: &str, coins: u64, now_ms: u64) -> Option<String> {
        self.on_collected_one(entity, now_ms)
            .or_else(|| self.on_coins_one(coins, now_ms))
            .or_else(|| self.on_entity_event_one(51, entity, 1, now_ms))
    }

    /// 00710a04, 006c6428. Une récolte est transmise à chaque quête
    /// progressable, même si le dernier P8 ouvert concernait une autre quête.
    pub fn on_village_harvest(&mut self, entity: &str, coins: u64, now: u64) {
        let _ = self.harvest(entity, coins, now);
    }

    /// Objectifs unitaires du village (21_004, recherche 277).
    /// 006f1e9c compare la pose confirmée. Pour 12, l'appelant doit avoir
    /// constaté la famille complète (004e56fc), jamais un simple incrément.
    pub fn on_village_objective(&mut self, kind: u16, entity: &str, now: u64) {
        if !matches!(kind, 2 | 4 | 12 | 18 | 29) {
            return;
        }
        let _ = self.dispatch(|log| log.on_village_objective_one(kind, entity, now));
    }

    fn on_village_objective_one(&mut self, kind: u16, entity: &str, now: u64) -> Option<String> {
        let name = self.active.clone()?;
        let def = self.def(&name).cloned()?;
        let matching: Vec<_> = def
            .tasks
            .iter()
            .filter(|key| {
                !self.is_task_done(&name, key)
                    && self.tasks.get(*key).is_some_and(|t| {
                        t.kind == kind
                            && t.entity == entity
                            && (t.f0, t.c, t.d, t.e) == (2, 1, 0, 0)
                    })
            })
            .cloned()
            .collect();
        let mut changed = false;
        for key in matching {
            self.mark_done(&name, &key, now);
            changed = true;
        }
        if changed && self.complete_if_finished(&name, now) {
            Some(name)
        } else {
            None
        }
    }

    /// Entity match + delta (`FUN_006c6428`): kinds 1, 4, 10, 11, 18, 29,
    /// 50, 51, 52 and special case 48. For 10/11, see research/178: f0 is the
    /// comparison mode and c the target. For other kinds, the existing string
    /// comparison requires c == 2 and uses e as target. Numeric event ids
    /// are unavailable. Kinds
    /// handled elsewhere (2, 9, 19, 12) and unknown kinds are inert.
    pub fn on_entity_event(
        &mut self,
        kind: u16,
        entity: &str,
        delta: u32,
        now_ms: u64,
    ) -> Option<String> {
        self.dispatch(|log| log.on_entity_event_one(kind, entity, delta, now_ms))
    }

    fn on_entity_event_one(
        &mut self,
        kind: u16,
        entity: &str,
        delta: u32,
        now_ms: u64,
    ) -> Option<String> {
        if !entity_event_kind(kind) {
            return None;
        }
        let quest = self.active.clone()?;
        let def = self.def(&quest).cloned()?;
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            let Some(td) = self.tasks.get(t) else {
                continue;
            };
            if td.kind != kind || td.entity != entity {
                continue;
            }
            let target = match kind {
                // 21_004, forme vérifiée pour les deux tâches de reproduction.
                10 | 11 if td.f0 == 2 && td.d == 0 && td.e == 0 && td.c != 0 => u32::from(td.c),
                10 | 11 => continue,
                _ if td.c == 2 => td.e,
                _ => continue,
            };
            let next = self
                .progress
                .get(t)
                .copied()
                .unwrap_or(0)
                .saturating_add(delta)
                .min(target);
            self.progress.insert(t.clone(), next);
            if next >= target {
                self.mark_done(&quest, t, now_ms);
                changed = true;
            }
        }
        if changed && self.complete_if_finished(&quest, now_ms) {
            Some(quest)
        } else {
            None
        }
    }

    /// Absolute value model (`FUN_006c6428`): progression is set to
    /// `min(value, target)`. Covers kinds 3, 5, 7, 13, 14, 15, 16, 17, 21,
    /// 24, 33, 39, 49.
    pub fn on_absolute_event(&mut self, kind: u16, value: u32, now_ms: u64) -> Option<String> {
        self.dispatch(|log| log.on_absolute_event_one(kind, value, now_ms))
    }

    fn on_absolute_event_one(&mut self, kind: u16, value: u32, now_ms: u64) -> Option<String> {
        if !absolute_kind(kind) {
            return None;
        }
        let quest = self.active.clone()?;
        let def = self.def(&quest).cloned()?;
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            let Some(td) = self.tasks.get(t) else {
                continue;
            };
            if td.kind != kind {
                continue;
            }
            let target = td.e;
            let next = value.min(target);
            self.progress.insert(t.clone(), next);
            if next >= target {
                self.mark_done(&quest, t, now_ms);
                changed = true;
            }
        }
        if changed && self.complete_if_finished(&quest, now_ms) {
            Some(quest)
        } else {
            None
        }
    }

    /// Default increment model (`FUN_006c6428`): adds `delta`, capped to the
    /// target. Covers kinds 6, 8, 20, 22, 23, 25, 26, 27, 28, 30..47 (except
    /// 44, 45 and 19 which keeps its dedicated coin semantics).
    pub fn on_increment_event(&mut self, kind: u16, delta: u32, now_ms: u64) -> Option<String> {
        self.dispatch(|log| log.on_increment_event_one(kind, delta, now_ms))
    }

    fn on_increment_event_one(&mut self, kind: u16, delta: u32, now_ms: u64) -> Option<String> {
        if !default_increment_kind(kind) {
            return None;
        }
        let quest = self.active.clone()?;
        let def = self.def(&quest).cloned()?;
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            let Some(td) = self.tasks.get(t) else {
                continue;
            };
            if td.kind != kind {
                continue;
            }
            let target = td.e;
            let next = self
                .progress
                .get(t)
                .copied()
                .unwrap_or(0)
                .saturating_add(delta)
                .min(target);
            self.progress.insert(t.clone(), next);
            if next >= target {
                self.mark_done(&quest, t, now_ms);
                changed = true;
            }
        }
        if changed && self.complete_if_finished(&quest, now_ms) {
            Some(quest)
        } else {
            None
        }
    }

    /// Entity list model (kind 44): compares the event entity to the task
    /// `entities` list, then adds `delta` capped to the target. Research
    /// documents the comparison; the exact `FUN_006ca86c` formula is not
    /// decoded, so the capped increment is a documented approximation.
    pub fn on_entity_list_event(
        &mut self,
        entity: &str,
        delta: u32,
        now_ms: u64,
    ) -> Option<String> {
        self.dispatch(|log| log.on_entity_list_event_one(entity, delta, now_ms))
    }

    fn on_entity_list_event_one(
        &mut self,
        entity: &str,
        delta: u32,
        now_ms: u64,
    ) -> Option<String> {
        let quest = self.active.clone()?;
        let def = self.def(&quest).cloned()?;
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            let Some(td) = self.tasks.get(t) else {
                continue;
            };
            if td.kind != 44 || !td.entities.iter().any(|e| e == entity) {
                continue;
            }
            let target = td.e;
            let next = self
                .progress
                .get(t)
                .copied()
                .unwrap_or(0)
                .saturating_add(delta)
                .min(target);
            self.progress.insert(t.clone(), next);
            if next >= target {
                self.mark_done(&quest, t, now_ms);
                changed = true;
            }
        }
        if changed && self.complete_if_finished(&quest, now_ms) {
            Some(quest)
        } else {
            None
        }
    }

    /// Coins collected: completes kind-19 tasks when enough coins were gathered.
    pub fn on_coins(&mut self, amount: u64, now_ms: u64) -> Option<String> {
        self.dispatch(|log| log.on_coins_one(amount, now_ms))
    }

    fn on_coins_one(&mut self, amount: u64, now_ms: u64) -> Option<String> {
        let Some(quest) = self.active.clone() else {
            return None;
        };
        let Some(def) = self.def(&quest).cloned() else {
            return None;
        };
        if !def
            .tasks
            .iter()
            .any(|t| self.tasks.get(t).is_some_and(|td| td.kind == 19))
        {
            return None;
        }
        let total = self.collected.entry(quest.clone()).or_default();
        *total = total.saturating_add(amount);
        let amount = *total;
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            if let Some(td) = self.tasks.get(t) {
                // 006ce860, 21_004 (recherche 278).
                let target = if td.f0 == 2 {
                    u64::from(td.c)
                } else {
                    u64::from(td.e)
                };
                if td.kind == 19 && amount >= target {
                    self.mark_done(&quest, t, now_ms);
                    changed = true;
                }
            }
        }
        if changed && self.complete_if_finished(&quest, now_ms) {
            Some(quest)
        } else {
            None
        }
    }

    /// Accept `name` as the active quest: marks its status started
    /// (`raw[0..4] = 1`, creating the entry if needed) and selects it as
    /// `active`. Returns `false` for an unknown quest.
    pub fn accept(&mut self, name: &str, now_ms: u64) -> bool {
        if self.def(name).is_none() {
            return false;
        }
        if let Some(st) = self.statuses.iter_mut().find(|s| s.name == name) {
            mark_status_started(st, now_ms);
        } else {
            self.statuses.push(fresh_status(name, true, now_ms));
        }
        self.active = Some(name.to_string());
        true
    }

    /// True when the status entry is started (`raw[0..4] != 0`).
    pub fn is_started(&self, name: &str) -> bool {
        self.status(name).is_some_and(status_started)
    }

    /// True when the status entry is completed (`raw[4..8] != 0`).
    pub fn is_completed(&self, name: &str) -> bool {
        self.status(name).is_some_and(status_completed)
    }

    /// Create the status entry for the active quest if missing (so it is saved).
    pub fn ensure_active_status(&mut self, now_ms: u64) {
        if let Some(name) = self.active.clone() {
            if let Some(st) = self.statuses.iter_mut().find(|s| s.name == name) {
                if !status_started(st) {
                    mark_status_started(st, now_ms);
                }
            } else {
                self.statuses.push(fresh_status(&name, true, now_ms));
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    pub(crate) fn quest_table() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "Test1");
        d.extend_from_slice(&39u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&4u16.to_le_bytes());
        for _ in 0..4 {
            d.extend_from_slice(&0u16.to_le_bytes());
            put_str(&mut d, "0");
            d.extend_from_slice(&0u16.to_le_bytes());
            put_str(&mut d, "");
        }
        d.extend_from_slice(&3u16.to_le_bytes());
        put_str(&mut d, "Test1_Task1");
        put_str(&mut d, "");
        put_str(&mut d, "");
        d.extend_from_slice(&1000u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&2u32.to_le_bytes());
        put_str(&mut d, "deco_sign");
        put_str(&mut d, "Quest_Intro_Test1");
        d.extend_from_slice(&0u32.to_le_bytes());
        put_str(&mut d, "Quest_Title_Test1");
        put_str(&mut d, "Quest_Hint_Test1");
        put_str(&mut d, "Quest_End_Test1");
        d.extend_from_slice(&23306u32.to_le_bytes());
        put_str(&mut d, "0_Always");
        for _ in 0..4 {
            d.extend_from_slice(&0u32.to_le_bytes());
        }
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&0u16.to_le_bytes());
        for _ in 0..2 {
            d.extend_from_slice(&0u32.to_le_bytes());
        }
        d.extend_from_slice(&[0, 0, 0]);
        d
    }

    pub(crate) fn task_table() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "Test1_Task1");
        d.extend_from_slice(&78u32.to_le_bytes());
        d.extend_from_slice(&2u16.to_le_bytes());
        d.extend_from_slice(&2u16.to_le_bytes());
        d.extend_from_slice(&0u16.to_le_bytes());
        d.extend_from_slice(&5u32.to_le_bytes());
        put_str(&mut d, "Quest_Task_Test1_Task1");
        d.extend_from_slice(&2u16.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        put_str(&mut d, "");
        put_str(&mut d, "deco_sign");
        d.extend_from_slice(&0u32.to_le_bytes());
        d.push(0);
        d
    }

    #[test]
    fn placing_entity_completes_quest() {
        let mut log = QuestLog::from_data(&quest_table(), &task_table()).unwrap();
        log = log.with_statuses(vec![]);
        assert_eq!(log.active.as_deref(), Some("Test1"));
        log.ensure_active_status(1000);
        let st = log.status("Test1").unwrap();
        assert_eq!(st.state, 1);
        assert_eq!(u32::from_le_bytes(st.raw[4..8].try_into().unwrap()), 0);
        assert_eq!(log.on_placed("deco_other", 1000), None);
        assert_eq!(log.on_placed("deco_sign", 2000).as_deref(), Some("Test1"));
        let st = log.status("Test1").unwrap();
        assert_eq!(st.state, 1);
        assert_eq!(u32::from_le_bytes(st.raw[4..8].try_into().unwrap()), 1);
        assert_eq!(st.timestamp_ms, 2000);
        assert!(log.active.is_none());
    }

    #[test]
    fn harvest_accumulates_and_finishes_only_once() {
        let mut log = QuestLog::from_data(&quest_table(), &task_table())
            .unwrap()
            .with_statuses(vec![]);
        let task = log.tasks.get_mut("Test1_Task1").unwrap();
        task.kind = 19;
        task.c = 100;
        assert_eq!(log.harvest("test", 40, 1000), None);
        assert_eq!(log.harvest("test", 60, 2000).as_deref(), Some("Test1"));
        assert_eq!(log.harvest("test", 100, 3000), None);
    }

    #[test]
    fn accept_selects_active_and_marks_status_started() {
        let mut log = QuestLog::from_data(&quest_table(), &task_table()).unwrap();
        assert!(log.accept("Test1", 1234));
        assert_eq!(log.active.as_deref(), Some("Test1"));
        assert!(log.is_started("Test1"));
        assert!(!log.is_completed("Test1"));
        let st = log.status("Test1").unwrap();
        assert_eq!(st.state, 1);
        assert_eq!(u32::from_le_bytes(st.raw[0..4].try_into().unwrap()), 1);
        assert_eq!(st.timestamp_ms, 1234);
        // Une quête inconnue n'est jamais acceptée.
        assert!(!log.accept("Absent", 2000));
        assert_eq!(log.active.as_deref(), Some("Test1"));
    }

    fn one_task(kind: u16, c: u16, entity: &str, e: u32) -> QuestLog {
        let mut log = QuestLog::from_data(&quest_table(), &task_table())
            .unwrap()
            .with_statuses(vec![]);
        let td = log.tasks.get_mut("Test1_Task1").unwrap();
        td.kind = kind;
        td.c = c;
        td.entity = entity.into();
        td.e = e;
        td.entities.clear();
        log
    }

    #[test]
    fn village_harvest_counts_available_quests_without_bubble() {
        let mut log = one_task(19, 100, "", 5);
        log.tasks.get_mut("Test1_Task1").unwrap().f0 = 2;
        // Ni active ni disponible : la récolte ne compte pas.
        log.active = None;
        log.on_village_harvest("animal", 100, 1);
        assert!(log.collected.is_empty());
        assert!(!log.is_completed("Test1"));
        // Quête disponible, bulle jamais cliquée ni acceptée.
        log.set_available(["Test1".to_string()]);
        assert!(!log.is_started("Test1"));
        log.on_village_harvest("animal", 40, 3);
        assert!(!log.is_completed("Test1"));
        assert_eq!(log.collected["Test1"], 40);
        log.on_village_harvest("animal", 60, 4);
        assert!(log.is_completed("Test1"));
        // Compteur plafonné, aucune seconde complétion.
        log.on_village_harvest("animal", 10, 5);
        assert_eq!(log.collected["Test1"], 100);
    }

    #[test]
    fn village_objectives_progress_when_available_without_acceptance() {
        for kind in [2, 4, 12, 18, 29] {
            let mut log = one_task(kind, 1, "target", 0);
            let task = log.tasks.get_mut("Test1_Task1").unwrap();
            task.f0 = 2;
            task.d = 0;
            // Non disponible et non active : rien ne progresse.
            log.active = None;
            log.on_village_objective(kind, "target", 1);
            assert!(!log.is_completed("Test1"));
            // Disponible, bulle jamais cliquée : l'objectif compte.
            log.set_available(["Test1".to_string()]);
            assert!(!log.is_started("Test1"));
            log.on_village_objective(kind, "other", 2);
            assert!(!log.is_completed("Test1"));
            log.on_village_objective(kind, "target", 3);
            assert!(log.is_completed("Test1"));
        }
    }

    #[test]
    fn available_quest_progresses_and_completes_without_acceptance() {
        let mut log = one_task(6, 0, "", 3);
        log.active = None;
        log.set_available(["Test1".to_string()]);
        assert!(!log.is_started("Test1"));
        assert!(log.is_available("Test1"));
        assert_eq!(log.on_village_increment_event(6, 2, 10), None);
        assert_eq!(log.progress.get("Test1_Task1"), Some(&2));
        assert_eq!(
            log.on_village_increment_event(6, 5, 20).as_deref(),
            Some("Test1")
        );
        assert!(log.is_completed("Test1"));
        assert_eq!(
            u32::from_le_bytes(log.status("Test1").unwrap().raw[4..8].try_into().unwrap()),
            1
        );
        // Plus rien après terminaison : pas de second crédit.
        assert_eq!(log.on_village_increment_event(6, 1, 30), None);
        assert_eq!(log.progress.get("Test1_Task1"), Some(&3));
        assert_eq!(log.status("Test1").unwrap().timestamp_ms, 20);
    }

    #[test]
    fn available_dispatch_covers_only_available_and_unfinished_quests() {
        let mut log = log_with(&[("Q1", &["Q1_T1"]), ("Q2", &["Q2_T1"]), ("Q3", &["Q3_T1"])]);
        log.active = None;
        log.set_available(["Q1".to_string(), "Q2".to_string()]);
        // Une seule passe sert toutes les quêtes disponibles (006c6428).
        assert_eq!(
            log.on_village_increment_event(6, 1, 10).as_deref(),
            Some("Q1")
        );
        assert!(log.is_completed("Q1"));
        assert!(log.is_completed("Q2"));
        assert!(!log.is_completed("Q3"));
        assert_eq!(log.remaining_tasks("Q3"), 1);
        assert_eq!(log.on_village_increment_event(6, 1, 11), None);
        // Une quête terminée ou inconnue n'entre pas dans l'ensemble disponible.
        log.set_available(["Q1".to_string(), "Absent".to_string()]);
        assert!(!log.is_available("Q1"));
        assert!(!log.is_available("Absent"));
    }

    #[test]
    fn loaded_placeholder_status_is_progressable_before_bubble() {
        // Capture d'origine : Placement1/CompleteFamily1 ont un bloc (0, 0).
        let mut log =
            one_task(6, 0, "", 1).with_statuses(vec![QuestStatus::new("Test1", 0, 0, 42)]);
        assert!(!log.is_started("Test1"));
        assert!(log.is_available("Test1"));
        assert_eq!(log.on_increment_event(6, 1, 100).as_deref(), Some("Test1"));
        assert!(log.is_completed("Test1"));
    }

    #[test]
    fn breeding_advances_on_purchase_then_placement() {
        let mut log = one_task(10, 1, "animal", 0);
        let first = log.tasks.get_mut("Test1_Task1").unwrap();
        first.f0 = 2;
        first.d = 0;
        let mut second = first.clone();
        second.kind = 11;
        second.name = "second".into();
        log.defs[0].tasks.push(second.name.clone());
        log.tasks.insert(second.name.clone(), second);
        let quest = log.active.clone().unwrap();
        assert_eq!(log.on_entity_event(10, "other", 1, 1), None);
        assert_eq!(log.active_remaining_tasks(), 2);
        assert_eq!(log.on_entity_event(10, "animal", 1, 2), None);
        assert_eq!(log.active_remaining_tasks(), 1);
        assert_eq!(log.progress["Test1_Task1"], 1);
        assert_eq!(log.on_entity_event(10, "animal", 1, 3), None);
        assert_eq!(log.on_entity_event(11, "animal", 1, 4), Some(quest.clone()));
        assert_eq!(&log.status(&quest).unwrap().raw[24..27], &[1, 1, 0]);
    }

    #[test]
    fn entity_progress_caps_and_completes_once() {
        let mut log = one_task(1, 2, "deco_a", 2);
        assert_eq!(log.on_entity_event(1, "deco_other", 1, 100), None);
        assert_eq!(log.on_entity_event(1, "deco_a", 1, 100), None);
        assert_eq!(log.progress.get("Test1_Task1"), Some(&1));
        assert_eq!(
            log.on_entity_event(1, "deco_a", 1, 200).as_deref(),
            Some("Test1")
        );
        assert_eq!(log.progress.get("Test1_Task1"), Some(&2));
        // Completed tasks stay done and the quest completes only once.
        assert!(log.is_task_done("Test1", "Test1_Task1"));
        assert!(log.is_completed("Test1"));
        assert_eq!(log.on_entity_event(1, "deco_a", 1, 300), None);
        assert_eq!(log.status("Test1").unwrap().timestamp_ms, 200);
    }

    #[test]
    fn village_entity_dispatch_updates_every_started_quest() {
        let mut log = one_task(1, 2, "deco_a", 2);
        let mut second = log.defs[0].clone();
        second.name = "Test2".into();
        second.tasks = vec!["Test2_Task1".into()];
        let mut second_task = log.tasks["Test1_Task1"].clone();
        second_task.name = "Test2_Task1".into();
        log.by_name.insert(second.name.clone(), 1);
        log.defs.push(second.clone());
        log.tasks.insert(second_task.name.clone(), second_task);
        assert!(log.accept("Test1", 1));
        assert!(log.accept("Test2", 2));
        log.active = Some("Test1".into());

        assert_eq!(log.on_village_entity_event(1, "deco_a", 1, 3), None);
        assert_eq!(log.progress["Test1_Task1"], 1);
        assert_eq!(log.progress["Test2_Task1"], 1);
        assert_eq!(log.active.as_deref(), Some("Test1"));

        assert_eq!(
            log.on_village_entity_event(1, "deco_a", 1, 4).as_deref(),
            Some("Test1")
        );
        assert!(log.is_completed("Test1"));
        assert!(log.is_completed("Test2"));
        assert!(log.active.is_none());
    }

    #[test]
    fn village_placement_dispatch_updates_every_started_quest() {
        let mut log = one_task(2, 1, "ani_sloth", 1);
        let mut second = log.defs[0].clone();
        second.name = "Test2".into();
        second.tasks = vec!["Test2_Task1".into()];
        let mut second_task = log.tasks["Test1_Task1"].clone();
        second_task.name = "Test2_Task1".into();
        log.by_name.insert(second.name.clone(), 1);
        log.defs.push(second.clone());
        log.tasks.insert(second_task.name.clone(), second_task);
        assert!(log.accept("Test1", 1));
        assert!(log.accept("Test2", 2));
        log.active = Some("Test1".into());

        assert_eq!(
            log.on_village_placed("ani_sloth", 3).as_deref(),
            Some("Test1")
        );
        assert!(log.is_completed("Test1"));
        assert!(log.is_completed("Test2"));
        assert!(log.active.is_none());
    }

    #[test]
    fn village_increment_dispatch_updates_every_started_quest() {
        let mut log = one_task(38, 0, "", 2);
        let mut second = log.defs[0].clone();
        second.name = "Test2".into();
        second.tasks = vec!["Test2_Task1".into()];
        let mut second_task = log.tasks["Test1_Task1"].clone();
        second_task.name = "Test2_Task1".into();
        log.by_name.insert(second.name.clone(), 1);
        log.defs.push(second.clone());
        log.tasks.insert(second_task.name.clone(), second_task);
        assert!(log.accept("Test1", 1));
        assert!(log.accept("Test2", 2));
        log.active = Some("Test1".into());

        assert_eq!(log.on_village_increment_event(38, 1, 3), None);
        assert_eq!(log.progress["Test1_Task1"], 1);
        assert_eq!(log.progress["Test2_Task1"], 1);
        assert_eq!(log.active.as_deref(), Some("Test1"));
    }

    #[test]
    fn absolute_progression_sets_min_and_completes() {
        let mut log = one_task(5, 0, "", 100);
        assert_eq!(log.on_absolute_event(5, 40, 10), None);
        assert_eq!(log.progress.get("Test1_Task1"), Some(&40));
        assert_eq!(log.on_absolute_event(5, 100, 20).as_deref(), Some("Test1"));
        assert_eq!(log.progress.get("Test1_Task1"), Some(&100));
        assert_eq!(log.on_absolute_event(5, 10, 30), None);
        assert!(log.is_task_done("Test1", "Test1_Task1"));
    }

    #[test]
    fn entity_list_matches_members_and_caps() {
        let mut log = one_task(44, 0, "", 2);
        log.tasks.get_mut("Test1_Task1").unwrap().entities = vec!["a".into(), "b".into()];
        assert_eq!(log.on_entity_list_event("c", 1, 1), None);
        assert_eq!(log.on_entity_list_event("b", 1, 2), None);
        assert_eq!(log.progress.get("Test1_Task1"), Some(&1));
        assert_eq!(
            log.on_entity_list_event("a", 5, 3).as_deref(),
            Some("Test1")
        );
        assert_eq!(log.progress.get("Test1_Task1"), Some(&2));
    }

    #[test]
    fn default_increment_caps_and_completes() {
        let mut log = one_task(6, 0, "", 3);
        assert_eq!(log.on_increment_event(6, 2, 10), None);
        assert_eq!(log.progress.get("Test1_Task1"), Some(&2));
        assert_eq!(log.on_increment_event(6, 5, 20).as_deref(), Some("Test1"));
        assert_eq!(log.progress.get("Test1_Task1"), Some(&3));
        assert_eq!(log.on_increment_event(6, 1, 30), None);
    }

    #[test]
    fn unsupported_kinds_are_inert() {
        for kind in [2, 9, 12, 19, 45, 53] {
            let mut log = one_task(kind, 2, "deco_a", 1);
            assert_eq!(log.on_entity_event(kind, "deco_a", 1, 10), None);
            assert_eq!(log.on_absolute_event(kind, 1, 10), None);
            assert_eq!(log.on_increment_event(kind, 1, 10), None);
            assert!(log.progress.is_empty());
            assert!(!log.is_task_done("Test1", "Test1_Task1"));
        }
        // Kind 44 is only handled by the entity-list helper.
        let mut log = one_task(44, 0, "a", 1);
        assert_eq!(log.on_entity_event(44, "a", 1, 10), None);
        assert_eq!(log.on_absolute_event(44, 1, 10), None);
        assert_eq!(log.on_increment_event(44, 1, 10), None);
        assert!(log.progress.is_empty());
    }

    #[test]
    fn harvest_tracks_kind_51_entity() {
        let mut log = one_task(51, 2, "ani_x", 2);
        assert_eq!(log.harvest("ani_x", 10, 1), None);
        assert_eq!(log.progress.get("Test1_Task1"), Some(&1));
        assert_eq!(log.harvest("ani_x", 10, 2).as_deref(), Some("Test1"));
    }

    /// Journal synthétique : `quests` = (nom, tâches). Chaque tâche est un
    /// incrément par défaut (kinds 6/8/20/22 selon son rang, cible 1) pour que
    /// l'événement d'une tâche n'en marque qu'une ; aucune table réelle lue.
    fn log_with(quests: &[(&str, &[&str])]) -> QuestLog {
        let mut log = QuestLog::from_data(&quest_table(), &task_table()).unwrap();
        let quest_tpl = log.defs[0].clone();
        let task_tpl = log.tasks.values().next().unwrap().clone();
        log.defs.clear();
        log.by_name.clear();
        log.tasks.clear();
        for (name, tasks) in quests {
            let mut def = quest_tpl.clone();
            def.name = (*name).to_string();
            def.tasks = tasks.iter().map(|t| (*t).to_string()).collect();
            let index = log.defs.len();
            log.by_name.insert(def.name.clone(), index);
            log.defs.push(def);
            for (slot, task) in tasks.iter().enumerate() {
                let mut td = task_tpl.clone();
                td.name = (*task).to_string();
                td.kind = [6u16, 8, 20, 22][slot.min(3)];
                td.c = 0;
                td.entity = String::new();
                td.entities.clear();
                td.e = 1;
                log.tasks.insert(td.name.clone(), td);
            }
        }
        log.with_statuses(vec![])
    }

    #[test]
    fn badge_counts_tasks_of_one_quest_not_quests() {
        // Une quête à trois étapes : le badge rend 3.
        let three_steps = log_with(&[("Q1", &["Q1_T1", "Q1_T2", "Q1_T3"])]);
        assert_eq!(three_steps.active.as_deref(), Some("Q1"));
        assert_eq!(three_steps.active_remaining_tasks(), 3);
        // Trois quêtes d'une étape : seule l'active compte, le badge rend 1.
        let three_quests = log_with(&[("Q1", &["Q1_T1"]), ("Q2", &["Q2_T1"]), ("Q3", &["Q3_T1"])]);
        assert_eq!(three_quests.defs.len(), 3);
        assert_eq!(three_quests.active.as_deref(), Some("Q1"));
        assert_eq!(three_quests.active_remaining_tasks(), 1);
        assert_eq!(three_quests.remaining_tasks("Q2"), 1);
    }

    #[test]
    fn completed_quest_counts_zero_while_reward_is_pending() {
        let mut log = log_with(&[("Q1", &["Q1_T1"]), ("Q2", &["Q2_T1"])]);
        log.ensure_active_status(10);
        // Fin de la seule tâche : la quête passe terminée (raw[4..8] = 1) ; la
        // récompense est encore due (file de l'interface).
        assert_eq!(log.on_increment_event(6, 1, 20).as_deref(), Some("Q1"));
        assert!(log.is_completed("Q1"));
        assert_eq!(log.remaining_tasks("Q1"), 0);
        // Le badge suit la quête suivante, pas la quête terminée.
        assert_eq!(log.active.as_deref(), Some("Q2"));
        assert_eq!(log.active_remaining_tasks(), 1);
        // Le drapeau de tâche est bien écrit dans le bloc original.
        let st = log.status("Q1").unwrap();
        assert_eq!(st.raw[TASK_FLAG_OFFSET], 1);
        assert_eq!(
            u32::from_le_bytes(st.raw[TASK_COUNT_RANGE].try_into().unwrap()),
            3
        );
        assert_eq!(u32::from_le_bytes(st.raw[4..8].try_into().unwrap()), 1);
    }

    #[test]
    fn original_task_flags_drive_done_state_and_count() {
        // Bloc relu d'une sauvegarde d'origine : 3 emplacements, drapeau fait
        // sur l'emplacement 1, progression 1 sur l'emplacement 0.
        let mut st = QuestStatus::new("Q1", 1, 0, 42);
        st.raw[TASK_COUNT_RANGE].copy_from_slice(&(TASK_SLOTS as u32).to_le_bytes());
        st.raw[12..16].copy_from_slice(&1u32.to_le_bytes());
        st.raw[TASK_FLAG_OFFSET + 1] = 1;
        let log = log_with(&[("Q1", &["Q1_T1", "Q1_T2", "Q1_T3"])]).with_statuses(vec![st]);
        assert_eq!(log.active.as_deref(), Some("Q1"));
        assert!(!log.is_task_done("Q1", "Q1_T1"));
        assert!(log.is_task_done("Q1", "Q1_T2"));
        assert_eq!(log.remaining_tasks("Q1"), 2);
        assert_eq!(log.done_tasks["Q1"], vec!["Q1_T2".to_string()]);
    }

    #[test]
    fn done_flag_survives_a_reload_without_the_checkpoint_supplement() {
        let mut log = log_with(&[("Q1", &["Q1_T1", "Q1_T2"])]);
        log.ensure_active_status(10);
        assert_eq!(log.on_increment_event(6, 1, 20), None);
        assert_eq!(log.remaining_tasks("Q1"), 1);
        let saved = log.status("Q1").unwrap().clone();
        // Rechargement du seul bloc original, sans `done_tasks`.
        let reloaded = log_with(&[("Q1", &["Q1_T1", "Q1_T2"])]).with_statuses(vec![saved]);
        assert!(reloaded.is_task_done("Q1", "Q1_T1"));
        assert!(!reloaded.is_task_done("Q1", "Q1_T2"));
        assert_eq!(reloaded.remaining_tasks("Q1"), 1);
        assert_eq!(reloaded.active_remaining_tasks(), 1);
    }

    #[test]
    fn picks_started_uncompleted_status() {
        let mut started = QuestStatus::new("Test1", 1, 0, 10);
        started.raw[0..4].copy_from_slice(&1u32.to_le_bytes());
        let mut done = QuestStatus::new("Test0", 1, 0, 5);
        done.raw[0..4].copy_from_slice(&1u32.to_le_bytes());
        done.raw[4..8].copy_from_slice(&1u32.to_le_bytes());
        let log = QuestLog::from_data(&quest_table(), &task_table())
            .unwrap()
            .with_statuses(vec![done, started]);
        assert_eq!(log.active.as_deref(), Some("Test1"));
    }
}
