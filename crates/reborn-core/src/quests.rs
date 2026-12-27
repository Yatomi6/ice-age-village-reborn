//! Quest tracking (deterministic, render-free).
//!
//! Definitions come from the original tables (`reborn_formats::quests`,
//! `21_003` + `21_004`) and the player state from `IceAgeQuestStatuses`.
//! Task kinds and quest status flags are documented in
//! `research/12-quests.md` and `research/23-quest-rewards.md`: 2 =
//! acquire/place element, 9 = collect production, 19 = collect coins. Other
//! kinds are shown but not auto-tracked.
//!
//! `IceAgeQuestStatuses` raw block (35 bytes): `raw[0..4]` = quest activated
//! (runtime `+0x50`), `raw[4..8]` = quest completed (runtime `+0x52`,
//! progression blocked when non-null).

use reborn_formats::quests::{parse_quests, parse_tasks, QuestDef, TaskDef};
use reborn_formats::save::QuestStatus;
use std::collections::HashMap;
use std::path::Path;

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

pub struct QuestLog {
    pub defs: Vec<QuestDef>,
    by_name: HashMap<String, usize>,
    pub tasks: HashMap<String, TaskDef>,
    pub statuses: Vec<QuestStatus>,
    /// Completed tasks per quest, keyed by task name.
    pub collected: HashMap<String, u64>,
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
        let by_name = defs.iter().enumerate().map(|(i, q)| (q.name.clone(), i)).collect();
        let tasks = task_list.into_iter().map(|t| (t.name.clone(), t)).collect();
        Ok(Self {
            defs,
            by_name,
            tasks,
            statuses: Vec::new(),
            collected: HashMap::new(),
            done_tasks: HashMap::new(),
            active: None,
        })
    }

    /// Provide the original `IceAgeQuestStatuses` entries and pick the active
    /// quest: first status started and not completed (`raw[0..4] != 0` and
    /// `raw[4..8] == 0`), else first quest without a status entry.
    pub fn with_statuses(mut self, statuses: Vec<QuestStatus>) -> Self {
        self.statuses = statuses;
        self.active = self.pick_active();
        self
    }

    pub(crate) fn pick_active(&self) -> Option<String> {
        if let Some(s) = self
            .statuses
            .iter()
            .find(|s| status_started(s) && !status_completed(s))
        {
            return Some(s.name.clone());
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

    pub fn is_task_done(&self, quest: &str, task: &str) -> bool {
        self.done_tasks
            .get(quest)
            .map_or(false, |v| v.iter().any(|t| t == task))
    }

    fn mark_done(&mut self, quest: &str, task: &str) {
        let e = self.done_tasks.entry(quest.to_string()).or_default();
        if !e.iter().any(|t| t == task) {
            e.push(task.to_string());
        }
    }

    fn complete_if_finished(&mut self, quest: &str, now_ms: u64) -> bool {
        let Some(def) = self.def(quest).cloned() else { return false };
        let all = def.tasks.iter().all(|t| self.is_task_done(quest, t));
        if !all {
            return false;
        }
        if let Some(st) = self.statuses.iter_mut().find(|s| s.name == quest) {
            mark_status_completed(st, now_ms);
        } else {
            let mut st = QuestStatus::new(quest, 1, 0, now_ms);
            st.raw[4..8].copy_from_slice(&1u32.to_le_bytes());
            self.statuses.push(st);
        }
        if self.active.as_deref() == Some(quest) {
            self.active = self.pick_active();
        }
        true
    }

    /// An element was acquired/placed: completes kind-2 tasks of the active quest.
    pub fn on_placed(&mut self, entity: &str, now_ms: u64) -> Option<String> {
        let Some(quest) = self.active.clone() else { return None };
        let Some(def) = self.def(&quest).cloned() else { return None };
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            if let Some(td) = self.tasks.get(t) {
                if td.kind == 2 && (td.entity == entity || td.entities.iter().any(|e| e == entity)) {
                    self.mark_done(&quest, t);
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

    /// Production collected from `entity` (animal): completes kind-9 tasks.
    pub fn on_collected(&mut self, entity: &str, now_ms: u64) -> Option<String> {
        let Some(quest) = self.active.clone() else { return None };
        let Some(def) = self.def(&quest).cloned() else { return None };
        let mut changed = false;
        for t in &def.tasks {
            if self.is_task_done(&quest, t) {
                continue;
            }
            if let Some(td) = self.tasks.get(t) {
                if td.kind == 9
                    && (td.entity == entity || td.entities.iter().any(|e| e == entity))
                {
                    self.mark_done(&quest, t);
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

    /// Count a harvest once, even when it finishes the current quest.
    pub fn harvest(&mut self, entity: &str, coins: u64, now_ms: u64) -> Option<String> {
        self.on_collected(entity, now_ms)
            .or_else(|| self.on_coins(coins, now_ms))
    }

    /// Coins collected: completes kind-19 tasks when enough coins were gathered.
    pub fn on_coins(&mut self, amount: u64, now_ms: u64) -> Option<String> {
        let Some(quest) = self.active.clone() else { return None };
        let Some(def) = self.def(&quest).cloned() else { return None };
        if !def.tasks.iter().any(|t| self.tasks.get(t).is_some_and(|td| td.kind == 19)) {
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
                if td.kind == 19 && amount >= td.e as u64 {
                    self.mark_done(&quest, t);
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
            self.statuses.push(QuestStatus::new(name, 1, 0, now_ms));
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
                self.statuses.push(QuestStatus::new(name, 1, 0, now_ms));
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
        let mut log = QuestLog::from_data(&quest_table(), &task_table()).unwrap().with_statuses(vec![]);
        let task = log.tasks.get_mut("Test1_Task1").unwrap();
        task.kind = 19;
        task.e = 100;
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

    #[test]
    fn picks_started_uncompleted_status() {
        let mut started = QuestStatus::new("Test1", 1, 0, 10);
        started.raw[0..4].copy_from_slice(&1u32.to_le_bytes());
        let mut done = QuestStatus::new("Test0", 1, 0, 5);
        done.raw[0..4].copy_from_slice(&1u32.to_le_bytes());
        done.raw[4..8].copy_from_slice(&1u32.to_le_bytes());
        let log = QuestLog::from_data(&quest_table(), &task_table()).unwrap()
            .with_statuses(vec![done, started]);
        assert_eq!(log.active.as_deref(), Some("Test1"));
    }
}
