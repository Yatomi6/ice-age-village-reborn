//! Collections, achievements and dated events (deterministic, render-free).
//!
//! Rules decoded in `research/31-collections-evenements.md` (K1):
//! - Collections (`21_012`, `FUN_00830cb8`): 4 slots per collection, each slot
//!   holds the state of one required animal/decoration. Slot state `4` means
//!   completed (`SLOT_COMPLETE_STATE`). Completion rule (`FUN_00831ab0`):
//!   `slot 0 == 4` **and** every other non-empty slot `== 4`.
//! - Progress trigger (`FUN_0082fa58`): when the entity template has
//!   `*(u16*)(template + 0x30) == 0` (evolutive animal) the matching slot takes
//!   the growth/maturity value `*(u16*)(obj + 0xec)`; otherwise (decoration) it
//!   takes `4`.
//! - Reward (`FUN_004cbb10`): acorns (`+0xc0`), coins (`+0xc4`), seasonal
//!   tokens (`+0xc8`, always 0 in `21_012`), bonus element (`+0xa8`), popup id
//!   (`+0xcc`). Only granted when the world flag (ice `+0x60`, dino `+0x61`)
//!   is `0`. Currency balances are capped at `0x7ff89ec0` (`FUN_008085cc`).
//! - Achievements (`21_005`, `FUN_0083203c`): kind 1 unlocks on the referenced
//!   collection completion, kind 2 unlocks when the level reaches `threshold`.
//!   Kind 0 (`dino_explorer`) has no decoded trigger; only `unlock` sets it.
//!   Unlocking queues the SNS notification `gotAchievement(sns, 0xc, sns_id)`
//!   (`FUN_008321a8`); loading an unlocked entry also notifies (`FUN_00669994`).
//! - Seasonal themes (`21_014`) contain no date. LiveOps date windows come
//!   from server JSON (`start_date`, `end_date`, `FUN_007e9854`), so windows
//!   are supplied by the caller and evaluated against an injected `now_ms`.
//!   The `[start, end)` boundary choice is ours (the binary comparison was not
//!   decoded); marked low confidence in the task note.
//! - `21_017` event items (`FUN_0088cab8`) are parsed as
//!   `str event`, `u32 item count`, then per item `name`, purchase currency
//!   string (`""` = free), purchase amount, duration seconds, cost token list
//!   and reward token list.
//!
//! Unknown/undecoded details stay as data or explicit limits: the `21_028`
//! (`CIRCUS`) integer semantics, the `21_012` `+0xc8` token field (not present
//! in the table parser), and the `FUN_004cbab0` call for non-animal templates.
//! No gameplay value is embedded here: all names, rewards and thresholds come
//! from the original tables passed in by the caller.

use reborn_formats::collections::{
    encode_collections_save_with_flags, encode_new_achievements_states, parse_achievements,
    parse_collections, parse_collections_save_with_flags, parse_new_achievements_states,
    AchievementDef, CollectionDef, CollectionSaveEntry, CollectionsSave, COLLECTIONS_VERSION,
    SLOT_COMPLETE_STATE,
};
use reborn_formats::tables::{parse_events, EventDef, Reader};
use std::collections::HashMap;

/// Version marker written after a rewind to zero (`FUN_0082feac`).
pub const UNKNOWN_COLLECTIONS_VERSION: &str = "Collections-Version:Unkno";

/// Per-currency cap (`FUN_008085cc`, `0x7ff89ec0` = 2 147 000 000).
pub const CURRENCY_CAP: u64 = 0x7ff8_9ec0;

/// Currency identifiers from `FUN_006b3c2c`. Id 6 is not assigned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Coins,
    Acorns,
    Tokens,
    Hearts,
    StcTokens,
    HolidayTokens,
    LotteryTier1,
    LotteryTier2,
    LotteryTier3,
}

impl Currency {
    pub fn id(self) -> u8 {
        match self {
            Currency::Coins => 0,
            Currency::Acorns => 1,
            Currency::Tokens => 2,
            Currency::Hearts => 3,
            Currency::StcTokens => 4,
            Currency::HolidayTokens => 5,
            Currency::LotteryTier1 => 7,
            Currency::LotteryTier2 => 8,
            Currency::LotteryTier3 => 9,
        }
    }

    pub fn from_id(id: u8) -> Option<Self> {
        Some(match id {
            0 => Currency::Coins,
            1 => Currency::Acorns,
            2 => Currency::Tokens,
            3 => Currency::Hearts,
            4 => Currency::StcTokens,
            5 => Currency::HolidayTokens,
            7 => Currency::LotteryTier1,
            8 => Currency::LotteryTier2,
            9 => Currency::LotteryTier3,
            _ => return None,
        })
    }
}

/// Add `amount` to a balance and clamp it to the original cap `0x7ff89ec0`.
pub fn credit_capped(balance: u64, amount: u64) -> u64 {
    balance.saturating_add(amount).min(CURRENCY_CAP)
}

/// Which world the completion happened in; selects the flag at `+0x60`/`+0x61`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum World {
    Ice,
    Dino,
}

impl World {
    fn index(self) -> usize {
        match self {
            World::Ice => 0,
            World::Dino => 1,
        }
    }
}

/// Reward produced by one completed collection (`FUN_004cbb10`).
///
/// `holiday_tokens` is kept for parity with `currency_id = 5`; the original
/// table parser does not read `+0xc8` yet, so it is always `0` here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionReward {
    pub collection: String,
    pub collection_id: u32,
    pub acorns: u32,
    pub coins: u32,
    pub holiday_tokens: u32,
    pub bonus: Option<String>,
}

/// Deterministic collection state (slots, world flags, notifications).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionLog {
    defs: Vec<CollectionDef>,
    by_name: HashMap<String, usize>,
    states: Vec<[u32; 4]>,
    version: String,
    world_flags: [u8; 2],
    notifications: Vec<String>,
    rewards: Vec<CollectionReward>,
}

impl CollectionLog {
    /// Build an empty log (all slot states 0) from `21_012` bytes.
    pub fn from_table(table: &[u8]) -> Option<Self> {
        let defs = parse_collections(table)?;
        let by_name = defs
            .iter()
            .enumerate()
            .map(|(i, d)| (d.name.clone(), i))
            .collect();
        let states = vec![[0u32; 4]; defs.len()];
        Some(Self {
            defs,
            by_name,
            states,
            version: COLLECTIONS_VERSION.to_string(),
            world_flags: [0, 0],
            notifications: Vec::new(),
            rewards: Vec::new(),
        })
    }

    /// Load a decrypted `IceAgeCollections` save on top of `21_012` definitions.
    /// An unknown version rewinds every slot to 0 and marks the version as
    /// `Collections-Version:Unkno` (`FUN_0082feac`).
    pub fn from_plaintext(table: &[u8], save: &[u8]) -> Option<Self> {
        let mut log = Self::from_table(table)?;
        let (saved, flags) = parse_collections_save_with_flags(save)?;
        if saved.version != COLLECTIONS_VERSION {
            log.version = UNKNOWN_COLLECTIONS_VERSION.to_string();
            return Some(log);
        }
        for entry in &saved.entries {
            if let Some(&i) = log.by_name.get(&entry.name) {
                log.states[i] = entry.slot_states();
            }
        }
        if let Some(f) = flags {
            log.world_flags = f;
        }
        Some(log)
    }

    /// Encode the `IceAgeCollections` save; trailing world flags are written
    /// only for `Collections-Version:1.1.7` (`FUN_0082fe04`).
    pub fn to_plaintext(&self) -> Vec<u8> {
        let entries = self
            .defs
            .iter()
            .enumerate()
            .map(|(i, def)| {
                let mut raw = [0u8; 16];
                for (slot, state) in self.states[i].iter().enumerate() {
                    raw[slot * 4..slot * 4 + 4].copy_from_slice(&state.to_le_bytes());
                }
                CollectionSaveEntry {
                    name: def.name.clone(),
                    raw,
                }
            })
            .collect();
        let save = CollectionsSave {
            version: self.version.clone(),
            entries,
        };
        let flags = (self.version == COLLECTIONS_VERSION).then_some(self.world_flags);
        encode_collections_save_with_flags(&save, flags)
    }

    pub fn defs(&self) -> &[CollectionDef] {
        &self.defs
    }

    pub fn def(&self, name: &str) -> Option<&CollectionDef> {
        self.by_name.get(name).and_then(|&i| self.defs.get(i))
    }

    pub fn slot_states(&self, name: &str) -> Option<[u32; 4]> {
        self.by_name
            .get(name)
            .and_then(|&i| self.states.get(i).copied())
    }

    pub fn world_flags(&self) -> [u8; 2] {
        self.world_flags
    }

    pub fn set_world_flags(&mut self, flags: [u8; 2]) {
        self.world_flags = flags;
    }

    pub fn is_complete(&self, name: &str) -> bool {
        self.by_name.get(name).is_some_and(|&i| self.complete_at(i))
    }

    /// Exact completion predicate (`FUN_00831ab0`): slot 0 must be 4 and every
    /// remaining required slot (non-empty `slots[i]`) must be 4.
    fn complete_at(&self, i: usize) -> bool {
        let states = &self.states[i];
        if states[0] != SLOT_COMPLETE_STATE {
            return false;
        }
        let active = self.defs[i].animals.len().clamp(1, 4);
        (1..active).all(|slot| states[slot] == SLOT_COMPLETE_STATE)
    }

    /// Gameplay event (`FUN_0082fa58`).
    ///
    /// `template_flag` is `*(u16*)(template + 0x30)`: `0` means an evolutive
    /// animal whose slot takes `stage` (`*(u16*)(obj + 0xec)`); any other value
    /// means a fixed element (decoration) whose slot takes `4` directly.
    ///
    /// Completed collections are skipped and never mutated. Completion returns
    /// a reward and queues a notification only when the matching world flag is
    /// `0`. The `FUN_004cbab0` side effect for non-animal templates is not
    /// modelled (undecoded).
    pub fn on_event(
        &mut self,
        entity: &str,
        template_flag: u16,
        stage: u16,
        world: World,
    ) -> Vec<CollectionReward> {
        let value = if template_flag == 0 {
            u32::from(stage)
        } else {
            SLOT_COMPLETE_STATE
        };
        let mut completed = Vec::new();
        for i in 0..self.defs.len() {
            if self.complete_at(i) {
                continue;
            }
            let active = self.defs[i].animals.len().min(4);
            let mut changed = false;
            for slot in 0..active {
                if self.defs[i].animals[slot] == entity {
                    self.states[i][slot] = value;
                    changed = true;
                }
            }
            if !changed || !self.complete_at(i) {
                continue;
            }
            if self.world_flags[world.index()] != 0 {
                continue;
            }
            let def = &self.defs[i];
            let reward = CollectionReward {
                collection: def.name.clone(),
                collection_id: def.id,
                acorns: def.acorns(),
                coins: def.reward,
                holiday_tokens: 0,
                bonus: (!def.bonus.is_empty()).then(|| def.bonus.clone()),
            };
            self.notifications.push(def.name.clone());
            self.rewards.push(reward.clone());
            completed.push(reward);
        }
        completed
    }

    /// Drain the pending completion notification queue (`FUN_00830428`).
    pub fn take_notifications(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notifications)
    }

    pub fn rewards(&self) -> &[CollectionReward] {
        &self.rewards
    }

    pub fn take_rewards(&mut self) -> Vec<CollectionReward> {
        std::mem::take(&mut self.rewards)
    }
}

/// Deterministic achievement state (`IceAgeNewAchievements`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementLog {
    defs: Vec<AchievementDef>,
    by_name: HashMap<String, usize>,
    unlocked: Vec<bool>,
    pending_sns: Vec<(u16, String)>,
}

impl AchievementLog {
    /// Build a log from `21_005` definitions and a decrypted
    /// `IceAgeNewAchievements` save. Unlocked entries queue their SNS
    /// notification because the original loader notifies on load
    /// (`FUN_00669994` -> `FUN_008321a8`).
    pub fn from_plaintext(table: &[u8], save: &[u8]) -> Option<Self> {
        let defs = parse_achievements(table)?;
        let by_name: HashMap<String, usize> = defs
            .iter()
            .enumerate()
            .map(|(i, d)| (d.name.clone(), i))
            .collect();
        let mut unlocked = vec![false; defs.len()];
        for (name, state) in parse_new_achievements_states(save)? {
            if let Some(&i) = by_name.get(&name) {
                unlocked[i] = state;
            }
        }
        let mut pending_sns = Vec::new();
        for (i, def) in defs.iter().enumerate() {
            if unlocked[i] {
                pending_sns.push((def.sns_id(), def.name.clone()));
            }
        }
        Some(Self {
            defs,
            by_name,
            unlocked,
            pending_sns,
        })
    }

    /// Build an all-locked log from `21_005` bytes.
    pub fn from_table(table: &[u8]) -> Option<Self> {
        let defs = parse_achievements(table)?;
        let by_name: HashMap<String, usize> = defs
            .iter()
            .enumerate()
            .map(|(i, d)| (d.name.clone(), i))
            .collect();
        let unlocked = vec![false; defs.len()];
        Some(Self {
            defs,
            by_name,
            unlocked,
            pending_sns: Vec::new(),
        })
    }

    /// Serialize each definition name with its `u8 unlocked` flag
    /// (`FUN_00832118`).
    pub fn to_plaintext(&self) -> Vec<u8> {
        let entries: Vec<(String, bool)> = self
            .defs
            .iter()
            .enumerate()
            .map(|(i, d)| (d.name.clone(), self.unlocked[i]))
            .collect();
        encode_new_achievements_states(&entries)
    }

    pub fn defs(&self) -> &[AchievementDef] {
        &self.defs
    }

    pub fn def(&self, name: &str) -> Option<&AchievementDef> {
        self.by_name.get(name).and_then(|&i| self.defs.get(i))
    }

    pub fn is_unlocked(&self, name: &str) -> bool {
        self.by_name.get(name).is_some_and(|&i| self.unlocked[i])
    }

    pub fn unlocked_count(&self) -> usize {
        self.unlocked.iter().filter(|&&u| u).count()
    }

    fn unlock_at(&mut self, i: usize) -> bool {
        if self.unlocked[i] {
            return false;
        }
        self.unlocked[i] = true;
        let def = &self.defs[i];
        self.pending_sns.push((def.sns_id(), def.name.clone()));
        true
    }

    /// Manual unlock. The only kind-0 achievement (`dino_explorer`) has no
    /// decoded gameplay trigger, so callers set it explicitly.
    pub fn unlock(&mut self, name: &str) -> bool {
        match self.by_name.get(name).copied() {
            Some(i) => self.unlock_at(i),
            None => false,
        }
    }

    /// Unlock every kind-1 achievement referencing `collection`.
    pub fn on_collection_completed(&mut self, collection: &str) -> Vec<String> {
        let mut fresh = Vec::new();
        for i in 0..self.defs.len() {
            if self.defs[i].kind() == 1 && self.defs[i].reference == collection && self.unlock_at(i)
            {
                fresh.push(self.defs[i].name.clone());
            }
        }
        fresh
    }

    /// Unlock every kind-2 achievement whose `threshold` <= `level`.
    pub fn on_level(&mut self, level: u32) -> Vec<String> {
        let mut fresh = Vec::new();
        for i in 0..self.defs.len() {
            if self.defs[i].kind() == 2 && level >= self.defs[i].threshold() && self.unlock_at(i) {
                fresh.push(self.defs[i].name.clone());
            }
        }
        fresh
    }

    /// Drain queued `(sns_id, achievement_name)` notifications.
    pub fn take_sns_notifications(&mut self) -> Vec<(u16, String)> {
        std::mem::take(&mut self.pending_sns)
    }
}

/// One purchasable item of an event table (`21_017`, `FUN_0088cab8`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventItem {
    pub name: String,
    /// Purchase currency name from the table; empty means free.
    pub purchase_currency: String,
    pub purchase_amount: u32,
    /// Duration in seconds (e.g. `86400` for 24 h).
    pub duration_seconds: u32,
    /// Cost in event currencies, as `(currency_name, amount)` pairs.
    pub cost_tokens: Vec<(String, u32)>,
    /// Reward in event currencies.
    pub reward_tokens: Vec<(String, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventItems {
    pub event: String,
    pub items: Vec<EventItem>,
}

/// Parse a `21_017` event items table (`FUN_0088cab8`).
pub fn parse_event_items(data: &[u8]) -> Option<Vec<EventItems>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let event = r.string()?;
        let item_count = r.u32()? as usize;
        let mut items = Vec::with_capacity(item_count);
        for _ in 0..item_count {
            let name = r.string()?;
            let purchase_currency = r.string()?;
            let purchase_amount = r.u32()?;
            let duration_seconds = r.u32()?;
            let cost_len = r.u32()? as usize;
            let mut cost_tokens = Vec::with_capacity(cost_len);
            for _ in 0..cost_len {
                cost_tokens.push((r.string()?, r.u32()?));
            }
            let reward_len = r.u32()? as usize;
            let mut reward_tokens = Vec::with_capacity(reward_len);
            for _ in 0..reward_len {
                reward_tokens.push((r.string()?, r.u32()?));
            }
            items.push(EventItem {
                name,
                purchase_currency,
                purchase_amount,
                duration_seconds,
                cost_tokens,
                reward_tokens,
            });
        }
        out.push(EventItems { event, items });
    }
    Some(out)
}

/// A dated event window from LiveOps server JSON (`start_date`, `end_date`).
/// Half-open `[start_ms, end_ms)`; the exact original comparison was not
/// decoded (low confidence, see task note). No date is hardcoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateWindow {
    pub start_ms: u64,
    pub end_ms: u64,
}

impl DateWindow {
    pub fn contains(&self, now_ms: u64) -> bool {
        now_ms >= self.start_ms && now_ms < self.end_ms
    }
}

/// Seasonal themes from `21_014` plus caller-supplied LiveOps date windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventCalendar {
    themes: Vec<EventDef>,
    windows: HashMap<String, DateWindow>,
}

impl EventCalendar {
    /// Parse `21_014` (7 seasonal themes, no dates in the table).
    pub fn from_table(data: &[u8]) -> Option<Self> {
        let themes = parse_events(data)?;
        Some(Self {
            themes,
            windows: HashMap::new(),
        })
    }

    pub fn themes(&self) -> &[EventDef] {
        &self.themes
    }

    pub fn theme(&self, name: &str) -> Option<&EventDef> {
        self.themes.iter().find(|t| t.name == name)
    }

    /// Attach a server-provided window to an existing theme. Returns `false`
    /// for unknown theme names.
    pub fn set_window(&mut self, theme: &str, window: DateWindow) -> bool {
        if self.theme(theme).is_none() {
            return false;
        }
        self.windows.insert(theme.to_string(), window);
        true
    }

    pub fn window(&self, theme: &str) -> Option<DateWindow> {
        self.windows.get(theme).copied()
    }

    /// `None` when no window is known (the table has no date), otherwise
    /// whether `now_ms` falls in the supplied window.
    pub fn is_active(&self, theme: &str, now_ms: u64) -> Option<bool> {
        self.theme(theme)?;
        self.windows.get(theme).map(|w| w.contains(now_ms))
    }

    /// Themes with a known window containing `now_ms`, sorted by name.
    pub fn active_themes(&self, now_ms: u64) -> Vec<String> {
        let mut names: Vec<String> = self
            .windows
            .iter()
            .filter(|(name, window)| self.theme(name).is_some() && window.contains(now_ms))
            .map(|(name, _)| name.clone())
            .collect();
        names.sort();
        names
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use reborn_formats::collections::parse_collections_save;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    fn collection_record(
        d: &mut Vec<u8>,
        name: &str,
        slots: [&str; 4],
        acorns: u32,
        coins: u32,
        bonus: &str,
        id: u32,
    ) {
        put_str(d, name);
        put_str(d, "Collection_Name");
        put_str(d, "Collection_Desc");
        for slot in slots {
            put_str(d, slot);
        }
        d.extend_from_slice(&acorns.to_le_bytes());
        d.extend_from_slice(&coins.to_le_bytes());
        put_str(d, bonus);
        d.extend_from_slice(&id.to_le_bytes());
    }

    pub(crate) fn collection_table() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&3u32.to_le_bytes());
        collection_record(
            &mut d,
            "collect_a",
            ["ani_a", "ani_b", "", ""],
            1,
            5_000,
            "ani_bonus",
            20587,
        );
        collection_record(
            &mut d,
            "collect_b",
            ["deco_x", "", "", ""],
            5,
            40_000,
            "",
            20588,
        );
        collection_record(
            &mut d,
            "collect_c",
            ["ani_c", "ani_d", "ani_e", ""],
            10,
            20_000,
            "",
            20589,
        );
        d
    }

    fn achievement_record(
        d: &mut Vec<u8>,
        name: &str,
        kind: u32,
        reference: &str,
        threshold: u32,
        sort_order: u16,
        sns_id: u16,
    ) {
        put_str(d, name);
        d.extend_from_slice(&kind.to_le_bytes());
        put_str(d, "Achievement_Title");
        put_str(d, "Achievement_Desc");
        put_str(d, reference);
        d.extend_from_slice(&threshold.to_le_bytes());
        d.extend_from_slice(&sort_order.to_le_bytes());
        d.extend_from_slice(&sns_id.to_le_bytes());
        for id in [24924u32, 24925, 26380] {
            d.extend_from_slice(&id.to_le_bytes());
        }
        d.extend_from_slice(&902u16.to_le_bytes());
        d.extend_from_slice(&sort_order.to_le_bytes());
    }

    pub(crate) fn achievement_table() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&3u32.to_le_bytes());
        achievement_record(&mut d, "collect_a_ach", 1, "collect_a", 0, 0, 10);
        achievement_record(&mut d, "level_05", 2, "", 5, 1, 11);
        achievement_record(&mut d, "dino_explorer", 0, "", 0, 2, 12);
        d
    }

    fn event_table() -> Vec<u8> {
        // Values from research/31-collections-evenements.md §3.1 (21_014).
        let mut d = Vec::new();
        d.extend_from_slice(&2u32.to_le_bytes());
        put_str(&mut d, "XMAS");
        d.extend_from_slice(&401u32.to_le_bytes());
        d.extend_from_slice(&150u16.to_le_bytes());
        d.extend_from_slice(&900u32.to_le_bytes());
        put_str(&mut d, "HALLOWEEN");
        d.extend_from_slice(&408u32.to_le_bytes());
        d.extend_from_slice(&199u16.to_le_bytes());
        d.extend_from_slice(&905u32.to_le_bytes());
        d
    }

    fn event_items_table() -> Vec<u8> {
        // Layout and values from research/31-collections-evenements.md §3.2
        // (21_017: EASTER, 3 items).
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "EASTER");
        d.extend_from_slice(&3u32.to_le_bytes());
        let mut item =
            |name: &str, cur: &str, amount: u32, duration: u32, cost: u32, reward: u32| {
                put_str(&mut d, name);
                put_str(&mut d, cur);
                d.extend_from_slice(&amount.to_le_bytes());
                d.extend_from_slice(&duration.to_le_bytes());
                d.extend_from_slice(&1u32.to_le_bytes());
                put_str(&mut d, "holiday_token");
                d.extend_from_slice(&cost.to_le_bytes());
                d.extend_from_slice(&1u32.to_le_bytes());
                put_str(&mut d, "holiday_token");
                d.extend_from_slice(&reward.to_le_bytes());
            };
        item("ferdi_easteregg_test_red", "", 0, 86_400, 1, 4);
        item("ferdi_easteregg_test_orange", "acorn", 5, 0, 5, 30);
        item("ferdi_easteregg_test_blue", "acorn", 10, 0, 10, 60);
        d
    }

    #[test]
    fn animal_slots_need_stage_four_and_slot_zero() {
        let mut log = CollectionLog::from_table(&collection_table()).unwrap();
        assert!(!log.is_complete("collect_a"));
        // slot 1 completed first does not complete the collection
        assert!(log.on_event("ani_b", 0, 4, World::Ice).is_empty());
        assert_eq!(log.slot_states("collect_a"), Some([0, 4, 0, 0]));
        // intermediate growth stage only records the value
        assert!(log.on_event("ani_a", 0, 2, World::Ice).is_empty());
        assert_eq!(log.slot_states("collect_a"), Some([2, 4, 0, 0]));
        assert!(!log.is_complete("collect_a"));
        let rewards = log.on_event("ani_a", 0, 4, World::Ice);
        assert_eq!(rewards.len(), 1);
        assert_eq!(
            rewards[0],
            CollectionReward {
                collection: "collect_a".into(),
                collection_id: 20587,
                acorns: 1,
                coins: 5_000,
                holiday_tokens: 0,
                bonus: Some("ani_bonus".into()),
            }
        );
        assert!(log.is_complete("collect_a"));
        assert_eq!(log.take_notifications(), vec!["collect_a"]);
        // completed collections are never rewarded twice
        assert!(log.on_event("ani_a", 0, 4, World::Ice).is_empty());
        assert_eq!(log.rewards().len(), 1);
        assert!(log.take_notifications().is_empty());
    }

    #[test]
    fn non_evolutive_template_completes_slot_at_four() {
        let mut log = CollectionLog::from_table(&collection_table()).unwrap();
        // template_flag != 0 (decoration) writes 4 regardless of the stage
        let rewards = log.on_event("deco_x", 1, 0, World::Dino);
        assert_eq!(rewards.len(), 1);
        assert_eq!(log.slot_states("collect_b"), Some([4, 0, 0, 0]));
        assert_eq!(rewards[0].acorns, 5);
        assert_eq!(rewards[0].coins, 40_000);
        assert_eq!(rewards[0].bonus, None);
    }

    #[test]
    fn completion_ignores_empty_trailing_slots() {
        let mut log = CollectionLog::from_table(&collection_table()).unwrap();
        assert!(log.on_event("ani_c", 0, 4, World::Ice).is_empty());
        assert!(log.on_event("ani_d", 0, 4, World::Ice).is_empty());
        assert!(!log.is_complete("collect_c"));
        let rewards = log.on_event("ani_e", 0, 4, World::Ice);
        assert_eq!(rewards.len(), 1);
        assert_eq!(rewards[0].collection, "collect_c");
        assert_eq!(rewards[0].collection_id, 20589);
        assert!(log.is_complete("collect_c"));
    }

    #[test]
    fn world_flag_blocks_reward_and_notification() {
        let mut log = CollectionLog::from_table(&collection_table()).unwrap();
        log.set_world_flags([1, 0]);
        assert!(log.on_event("deco_x", 1, 0, World::Ice).is_empty());
        assert!(log.is_complete("collect_b"));
        assert!(log.rewards().is_empty());
        assert!(log.take_notifications().is_empty());

        let mut log = CollectionLog::from_table(&collection_table()).unwrap();
        log.set_world_flags([1, 0]);
        assert_eq!(log.on_event("deco_x", 1, 0, World::Dino).len(), 1);
        assert_eq!(log.world_flags(), [1, 0]);
    }

    #[test]
    fn collections_save_roundtrip_preserves_slots_and_flags() {
        let mut log = CollectionLog::from_table(&collection_table()).unwrap();
        log.on_event("ani_b", 0, 2, World::Ice);
        log.on_event("ani_a", 0, 3, World::Ice);
        log.set_world_flags([1, 0]);
        let bytes = log.to_plaintext();
        let back = CollectionLog::from_plaintext(&collection_table(), &bytes).unwrap();
        assert_eq!(back.slot_states("collect_a"), Some([3, 2, 0, 0]));
        assert_eq!(back.world_flags(), [1, 0]);
        assert_eq!(back.to_plaintext(), bytes);
    }

    #[test]
    fn unknown_save_version_rewinds_to_zero() {
        let mut save = Vec::new();
        let version = "Collections-Version:1.0.0";
        put_str(&mut save, version);
        save.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut save, "collect_a");
        for state in [4u32, 4, 0, 0] {
            save.extend_from_slice(&state.to_le_bytes());
        }
        let log = CollectionLog::from_plaintext(&collection_table(), &save).unwrap();
        assert_eq!(log.slot_states("collect_a"), Some([0, 0, 0, 0]));
        assert_eq!(log.world_flags(), [0, 0]);
        let rewritten = parse_collections_save(&log.to_plaintext()).unwrap();
        assert_eq!(rewritten.version, UNKNOWN_COLLECTIONS_VERSION);
    }

    #[test]
    fn achievements_unlock_on_collection_and_level() {
        let mut ach = AchievementLog::from_table(&achievement_table()).unwrap();
        assert_eq!(ach.unlocked_count(), 0);
        assert_eq!(ach.on_level(4), Vec::<String>::new());
        assert_eq!(
            ach.on_collection_completed("collect_b"),
            Vec::<String>::new()
        );
        assert_eq!(
            ach.on_collection_completed("collect_a"),
            vec!["collect_a_ach"]
        );
        assert_eq!(ach.on_level(5), vec!["level_05"]);
        assert_eq!(
            ach.on_collection_completed("collect_a"),
            Vec::<String>::new()
        );
        assert_eq!(ach.unlocked_count(), 2);
        assert!(ach.is_unlocked("collect_a_ach"));
        assert!(!ach.is_unlocked("dino_explorer"));
        // manual unlock for the special achievement with no decoded trigger
        assert!(ach.unlock("dino_explorer"));
        assert!(!ach.unlock("dino_explorer"));
        assert!(!ach.unlock("missing"));
        let notifications = ach.take_sns_notifications();
        assert_eq!(
            notifications,
            vec![
                (10, "collect_a_ach".to_string()),
                (11, "level_05".to_string()),
                (12, "dino_explorer".to_string()),
            ]
        );
        assert!(ach.take_sns_notifications().is_empty());
    }

    #[test]
    fn achievements_save_roundtrip_restores_unlocked_and_sns() {
        let mut ach = AchievementLog::from_table(&achievement_table()).unwrap();
        ach.on_collection_completed("collect_a");
        ach.on_level(5);
        let bytes = ach.to_plaintext();
        let mut back = AchievementLog::from_plaintext(&achievement_table(), &bytes).unwrap();
        assert_eq!(back.unlocked_count(), 2);
        assert!(back.is_unlocked("collect_a_ach"));
        assert!(back.is_unlocked("level_05"));
        assert!(!back.is_unlocked("dino_explorer"));
        assert_eq!(back.to_plaintext(), bytes);
        // the original loader notifies for already unlocked entries
        assert_eq!(back.take_sns_notifications().len(), 2);
    }

    #[test]
    fn seasonal_themes_have_no_builtin_dates_and_use_injected_time() {
        let mut calendar = EventCalendar::from_table(&event_table()).unwrap();
        assert_eq!(calendar.themes().len(), 2);
        let xmas = calendar.theme("XMAS").unwrap();
        assert_eq!((xmas.a, xmas.b, xmas.c), (401, 150, 900));
        assert_eq!(calendar.is_active("XMAS", 0), None);
        assert!(!calendar.set_window(
            "UNKNOWN",
            DateWindow {
                start_ms: 0,
                end_ms: 10
            }
        ));
        assert!(calendar.set_window(
            "XMAS",
            DateWindow {
                start_ms: 1_000,
                end_ms: 2_000
            }
        ));
        assert_eq!(
            calendar.window("XMAS"),
            Some(DateWindow {
                start_ms: 1_000,
                end_ms: 2_000
            })
        );
        assert_eq!(calendar.is_active("XMAS", 999), Some(false));
        assert_eq!(calendar.is_active("XMAS", 1_000), Some(true));
        assert_eq!(calendar.is_active("XMAS", 1_999), Some(true));
        assert_eq!(calendar.is_active("XMAS", 2_000), Some(false));
        assert_eq!(calendar.is_active("HALLOWEEN", 1_500), None);
        assert_eq!(calendar.active_themes(1_500), vec!["XMAS"]);
        assert!(calendar.active_themes(2_500).is_empty());
    }

    #[test]
    fn event_items_follow_the_decoded_21_017_layout() {
        let events = parse_event_items(&event_items_table()).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event, "EASTER");
        assert_eq!(events[0].items.len(), 3);
        let red = &events[0].items[0];
        assert_eq!(red.name, "ferdi_easteregg_test_red");
        assert_eq!(red.purchase_currency, "");
        assert_eq!((red.purchase_amount, red.duration_seconds), (0, 86_400));
        assert_eq!(red.cost_tokens, vec![("holiday_token".to_string(), 1)]);
        assert_eq!(red.reward_tokens, vec![("holiday_token".to_string(), 4)]);
        let orange = &events[0].items[1];
        assert_eq!(orange.purchase_currency, "acorn");
        assert_eq!((orange.purchase_amount, orange.duration_seconds), (5, 0));
        assert_eq!(orange.cost_tokens, vec![("holiday_token".to_string(), 5)]);
        assert_eq!(
            orange.reward_tokens,
            vec![("holiday_token".to_string(), 30)]
        );
        let blue = &events[0].items[2];
        assert_eq!((blue.purchase_amount, blue.duration_seconds), (10, 0));
        assert_eq!(blue.reward_tokens, vec![("holiday_token".to_string(), 60)]);
        assert!(parse_event_items(&[]).is_none());
    }

    #[test]
    fn currency_ids_and_reward_cap_match_the_binary() {
        assert_eq!(Currency::Coins.id(), 0);
        assert_eq!(Currency::Acorns.id(), 1);
        assert_eq!(Currency::HolidayTokens.id(), 5);
        assert_eq!(Currency::from_id(6), None);
        assert_eq!(Currency::from_id(9), Some(Currency::LotteryTier3));
        assert_eq!(CURRENCY_CAP, 2_147_000_000);
        assert_eq!(
            credit_capped(0, 5_000),
            u64::from(
                CollectionLog::from_table(&collection_table())
                    .unwrap()
                    .defs()[0]
                    .reward
            )
        );
        assert_eq!(credit_capped(CURRENCY_CAP - 10, 100), CURRENCY_CAP);
        assert_eq!(credit_capped(0, u64::MAX), CURRENCY_CAP);
    }
}
