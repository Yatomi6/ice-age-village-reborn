//! VIP, IAP, daily bonus and event logic (deterministic, render-free).
//!
//! Values come from the original tables loaded from the local cache:
//! - VIP levels `21_022` (`threshold` = VIP points; `.LANG` keys `VIP_Level_*`),
//! - VIP benefits `21_023` + descriptions `21_024` + level keys `21_025`,
//! - events `21_014` (seasonal themes) and items `21_017`, player projects
//!   `21_016`, currencies `21_019`.
//!
//! Provenance and confidence are documented in `research/54-vip-evenements.md`.
//! No numeric value that is not decoded is invented here: the daily bonus
//! reward amounts stay opaque, and IAP states never credit currency.

use reborn_formats::projects::ProjectLevelDef;
use reborn_formats::tables_extra::Table017Event;
use reborn_formats::vip::{
    LabelDef, VipBenefitDef, VipBenefitInfo, VipBenefitKind, VipLevelDef,
};

/// Highest VIP tier from `21_022` (level 0 = NONE).
pub fn vip_level_number(labels: &[LabelDef], key: &str) -> Option<u32> {
    labels
        .iter()
        .find(|entry| entry.group == "VIP" && entry.key == key)
        .and_then(|entry| entry.value.parse().ok())
        .or_else(|| key.strip_prefix("VIP_LEVEL_").and_then(|n| n.parse().ok()))
}

/// Highest VIP level whose threshold is reached by `points`.
pub fn level_for_points(levels: &[VipLevelDef], points: u32) -> Option<&VipLevelDef> {
    levels
        .iter()
        .filter(|level| level.threshold <= points)
        .max_by_key(|level| (level.threshold, level.level))
}

/// Next VIP level above `points` (lowest threshold greater than `points`).
pub fn next_level(levels: &[VipLevelDef], points: u32) -> Option<&VipLevelDef> {
    levels
        .iter()
        .filter(|level| level.threshold > points)
        .min_by_key(|level| level.threshold)
}

/// Displayable VIP progression for the current VIP points.
///
/// VIP points are deduced from the player's Acorns: the `.LANG` keys
/// `VIP_Level_Progress` ("%d/%d Acorns towards %s") and
/// `VIP_BuyAcornsIncreaseLevel` ("Buy Acorns to increase your VIP level!")
/// both express VIP progress as an Acorn count. The exact original counter
/// (current balance vs. purchased total) is **to confirm** in game; the
/// client passes `Game::acorns`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VipProgress {
    pub points: u32,
    pub level: Option<u16>,
    pub level_key: Option<String>,
    pub current_threshold: Option<u32>,
    pub next_level: Option<u16>,
    pub next_key: Option<String>,
    pub next_threshold: Option<u32>,
}

pub fn vip_progress(levels: &[VipLevelDef], points: u32) -> VipProgress {
    let current = level_for_points(levels, points);
    let next = next_level(levels, points);
    VipProgress {
        points,
        level: current.map(|level| level.level),
        level_key: current.map(|level| level.name.clone()),
        current_threshold: current.map(|level| level.threshold),
        next_level: next.map(|level| level.level),
        next_key: next.map(|level| level.name.clone()),
        next_threshold: next.map(|level| level.threshold),
    }
}

/// Localized tier name for a numeric VIP level (1..5), `None` for level 0
/// (`NONE` is not a `.LANG` key) or an unknown level.
pub fn tier_name_key(levels: &[VipLevelDef], level: u16) -> Option<&str> {
    levels
        .iter()
        .find(|entry| entry.level == level)
        .map(|entry| entry.name.as_str())
        .filter(|key| key.starts_with("VIP_Level_"))
}

/// One displayed VIP benefit row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenefitRow {
    /// Benefit family id from `21_023` (`loc_key`, e.g. `XP_Quest`).
    pub family: String,
    /// Benefit kind (1..14) with its documented meaning.
    pub kind: VipBenefitKind,
    /// Signed value from `21_023` (negative = discount/reduction).
    pub value: i32,
    /// VIP level (1..5) from which this row applies.
    pub level: u32,
    /// `.LANG` key for the displayed text (`21_024` description key).
    pub loc_key: Option<String>,
    /// `.LANG` key for the maximum effect (`21_024` `desc_max_key`).
    pub max_key: Option<String>,
}

fn row_for(
    benefit: &VipBenefitDef,
    info: &[VipBenefitInfo],
    level: u32,
) -> Option<BenefitRow> {
    let meta = info
        .iter()
        .find(|entry| entry.id == benefit.loc_key || entry.loc_key == benefit.loc_key);
    let loc_key = meta
        .map(|entry| entry.desc_key.clone())
        .filter(|key| !key.is_empty())
        .or_else(|| {
            benefit
                .loc_key
                .starts_with("VIP_Benefit_")
                .then(|| benefit.loc_key.clone())
        });
    let max_key = meta
        .map(|entry| entry.desc_max_key.clone())
        .filter(|key| !key.is_empty());
    Some(BenefitRow {
        family: benefit.loc_key.clone(),
        kind: VipBenefitKind::from_u32(benefit.kind),
        value: benefit.value,
        level,
        loc_key,
        max_key,
    })
}

/// Benefits active at `level`: one row per family, using the highest level
/// that does not exceed `level`. Ordered like `21_024` (UI metadata order).
pub fn active_benefits(
    benefits: &[VipBenefitDef],
    info: &[VipBenefitInfo],
    labels: &[LabelDef],
    level: u32,
) -> Vec<BenefitRow> {
    let mut chosen: Vec<BenefitRow> = Vec::new();
    for benefit in benefits {
        if !benefit.vip_level.starts_with("VIP_LEVEL_") {
            continue;
        }
        let Some(benefit_level) = vip_level_number(labels, &benefit.vip_level) else {
            continue;
        };
        if benefit_level == 0 || benefit_level > level {
            continue;
        }
        let Some(row) = row_for(benefit, info, benefit_level) else {
            continue;
        };
        if let Some(existing) = chosen.iter_mut().find(|r| r.family == row.family) {
            if row.level >= existing.level {
                *existing = row;
            }
        } else {
            chosen.push(row);
        }
    }
    sort_by_info(&mut chosen, info);
    chosen
}

/// Benefits newly available exactly at `level` (preview when the player is
/// below that tier). Ordered like `21_024`.
pub fn benefits_for_level(
    benefits: &[VipBenefitDef],
    info: &[VipBenefitInfo],
    labels: &[LabelDef],
    level: u32,
) -> Vec<BenefitRow> {
    let mut rows: Vec<BenefitRow> = Vec::new();
    for benefit in benefits {
        if !benefit.vip_level.starts_with("VIP_LEVEL_") {
            continue;
        }
        let Some(benefit_level) = vip_level_number(labels, &benefit.vip_level) else {
            continue;
        };
        if benefit_level != level {
            continue;
        }
        let Some(row) = row_for(benefit, info, benefit_level) else {
            continue;
        };
        if !rows.iter().any(|r| r.family == row.family) {
            rows.push(row);
        }
    }
    sort_by_info(&mut rows, info);
    rows
}

fn sort_by_info(rows: &mut [BenefitRow], info: &[VipBenefitInfo]) {
    let rank = |row: &BenefitRow| {
        info.iter()
            .position(|entry| entry.id == row.family || entry.loc_key == row.family)
            .unwrap_or(usize::MAX)
    };
    rows.sort_by_key(rank);
}

// =====================================================================
// IAP (no real payment, no currency credited)
// =====================================================================

/// `.LANG` keys for the six coin packs (`MessageIAP_Coin_Pack_1..6`).
pub const IAP_COIN_PACK_KEYS: [&str; 6] = [
    "MessageIAP_Coin_Pack_1",
    "MessageIAP_Coin_Pack_2",
    "MessageIAP_Coin_Pack_3",
    "MessageIAP_Coin_Pack_4",
    "MessageIAP_Coin_Pack_5",
    "MessageIAP_Coin_Pack_6",
];

/// `.LANG` keys for the six Acorn packs (`MessageIAP_Cash_Pack_1..6`).
pub const IAP_ACORN_PACK_KEYS: [&str; 6] = [
    "MessageIAP_Cash_Pack_1",
    "MessageIAP_Cash_Pack_2",
    "MessageIAP_Cash_Pack_3",
    "MessageIAP_Cash_Pack_4",
    "MessageIAP_Cash_Pack_5",
    "MessageIAP_Cash_Pack_6",
];

/// Distinct IAP transaction states shown by the client. No state credits a
/// currency or contacts a store: there is no real payment implementation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IapState {
    Idle,
    Buying,
    Cancelled,
    Complete,
    ConnectionFailed,
}

impl IapState {
    /// The four states reachable from a pack card, in display order.
    pub const STATES: [IapState; 4] = [
        IapState::Buying,
        IapState::Cancelled,
        IapState::Complete,
        IapState::ConnectionFailed,
    ];

    /// `.LANG` message key for the state (`None` when idle).
    pub fn message_key(self) -> Option<&'static str> {
        match self {
            IapState::Idle => None,
            IapState::Buying => Some("MessageIAP_Popup_Buying"),
            IapState::Cancelled => Some("MessageIAP_Popup_Cancelled"),
            IapState::Complete => Some("MessageIAP_Popup_Complete"),
            // Connection-failure message without `%s` substitutions
            // (`MessageIAP_Popup_ConnectionFailed*` needs an amount).
            IapState::ConnectionFailed => Some("MessageIAP_Popup_NetworkFailed"),
        }
    }

    /// Start a simulated purchase (state `Buying`).
    pub fn begin(&mut self) {
        *self = IapState::Buying;
    }

    /// Set one of the four displayed states directly.
    pub fn select(&mut self, state: IapState) {
        if Self::STATES.contains(&state) {
            *self = state;
        }
    }

    /// State from its index in `STATES`.
    pub fn from_index(index: usize) -> Option<IapState> {
        Self::STATES.get(index).copied()
    }
}

// =====================================================================
// Daily bonus (claimed / unclaimed persisted state)
// =====================================================================

/// Daily reward cycle keys `DailyBonus_Day1`..`DailyBonus_Day5` (5 days).
pub const DAILY_CYCLE_DAYS: u32 = 5;
/// Milliseconds per UTC day (fixed, deterministic).
pub const MS_PER_DAY: u64 = 86_400_000;

/// Deterministic daily bonus state. `next_day` is the reward day (1..=5)
/// granted by the next claim, `last_claim_day` is the UTC day index of the
/// last claim and `last_reward_day` the reward day granted then.
///
/// Automatic reset after a missed day and the exact consecutive-day rule are
/// inferred from `DailyBonus_Hint` ("Get better bonuses for each consecutive
/// day played.") and `MessageDailyBonusRestoreMessage*`; **to confirm** in
/// game (confidence low). No currency is credited here: the observed reward
/// amounts are not mapped to days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DailyBonusState {
    pub next_day: u32,
    pub last_claim_day: Option<u32>,
    pub last_reward_day: Option<u32>,
}

impl Default for DailyBonusState {
    fn default() -> Self {
        Self {
            next_day: 1,
            last_claim_day: None,
            last_reward_day: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimOutcome {
    Claimed { day: u32 },
    AlreadyClaimed { day: u32 },
}

/// UTC day index from Unix milliseconds.
pub fn day_index(now_ms: u64) -> u32 {
    (now_ms / MS_PER_DAY).min(u32::MAX as u64) as u32
}

impl DailyBonusState {
    /// Clamp fields from persisted data into valid ranges.
    pub fn normalized(mut self) -> Self {
        if !(1..=DAILY_CYCLE_DAYS).contains(&self.next_day) {
            self.next_day = 1;
        }
        if let Some(day) = self.last_reward_day {
            if !(1..=DAILY_CYCLE_DAYS).contains(&day) {
                self.last_reward_day = None;
            }
        }
        self
    }

    /// True when the current UTC day has already been claimed.
    pub fn claimed_today(&self, now_ms: u64) -> bool {
        self.last_claim_day == Some(day_index(now_ms))
    }

    /// Day shown in the panel: the claimed day today, else the next reward.
    pub fn display_day(&self, now_ms: u64) -> u32 {
        if self.claimed_today(now_ms) {
            self.last_reward_day
                .unwrap_or(self.next_day)
                .clamp(1, DAILY_CYCLE_DAYS)
        } else {
            self.next_day.clamp(1, DAILY_CYCLE_DAYS)
        }
    }

    /// Whole UTC days missed since the last claim (`0` if none or today).
    pub fn missed_days(&self, now_ms: u64) -> u32 {
        let today = day_index(now_ms);
        match self.last_claim_day {
            Some(last) if today > last.saturating_add(1) => today - last - 1,
            _ => 0,
        }
    }

    /// Claim today's bonus. A gap of more than one day resets the cycle to
    /// day 1 (rule to confirm); claiming twice the same UTC day is refused.
    pub fn claim(&mut self, now_ms: u64) -> ClaimOutcome {
        let today = day_index(now_ms);
        if self.last_claim_day == Some(today) {
            return ClaimOutcome::AlreadyClaimed {
                day: self.display_day(now_ms),
            };
        }
        if let Some(last) = self.last_claim_day {
            if today > last.saturating_add(1) {
                self.next_day = 1;
            }
        }
        let day = self.next_day.clamp(1, DAILY_CYCLE_DAYS);
        self.last_claim_day = Some(today);
        self.last_reward_day = Some(day);
        self.next_day = if day >= DAILY_CYCLE_DAYS { 1 } else { day + 1 };
        ClaimOutcome::Claimed { day }
    }
}

// =====================================================================
// Events (`21_014` themes, `21_017` items, `21_016` projects)
// =====================================================================

/// Localized title key for a `21_014` seasonal theme.
///
/// The `.LANG` catalogue has no key named after the raw theme (`XMAS`,
/// `HALLOWEEN`, …); each theme maps to an existing localized seasonal event
/// title. Provenance and confidence: `research/54-vip-evenements.md`
/// (confiance moyenne, à confirmer par capture).
pub fn event_title_key(theme: &str) -> Option<&'static str> {
    Some(match theme {
        "XMAS" => "MainLiveOpsSeasonalChristmasAll_Title",
        "HALLOWEEN" => "MainLiveOpsSeasonalHalloweenAll_Title",
        "VALENTINE" => "MainLiveOpsValentinesAllTitle1",
        "EASTER" => "MainLiveOpsSeasonalCurrencyEaster_Title",
        "WORLDCUP" => "MainLiveOpsEventTitle_Soccer1",
        "BACK2SCHOOL" => "MainLiveOpsEventTitle_School01",
        "FLOWER" => "MainLiveOps_FlowerFestival_Title",
        _ => return None,
    })
}

/// Localized description key for a `21_014` theme (`MainComm_Event_*`).
pub fn event_description_key(theme: &str) -> Option<&'static str> {
    event_title_key(theme)?;
    Some("MainComm_Event_CollectGenericDesc1")
}

/// Event items (`21_017`) attached to a theme name, if any (e.g. `EASTER`).
pub fn event_items<'a>(events: &'a [Table017Event], theme: &str) -> Option<&'a Table017Event> {
    events.iter().find(|event| event.event == theme)
}

/// One player-project group (`21_016`, 10 entities × 6 levels).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectGroup {
    pub entity: String,
    pub levels: Vec<ProjectLevelDef>,
}

/// Group `21_016` records by entity, levels sorted ascending.
pub fn project_groups(projects: &[ProjectLevelDef]) -> Vec<ProjectGroup> {
    let mut groups: Vec<ProjectGroup> = Vec::new();
    for project in projects {
        if let Some(group) = groups.iter_mut().find(|g| g.entity == project.entity) {
            group.levels.push(project.clone());
        } else {
            groups.push(ProjectGroup {
                entity: project.entity.clone(),
                levels: vec![project.clone()],
            });
        }
    }
    for group in &mut groups {
        group.levels.sort_by_key(|level| level.level);
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(level: u16, name: &str, threshold: u32) -> VipLevelDef {
        VipLevelDef {
            level,
            name: name.into(),
            threshold,
            rewards: Vec::new(),
            tail: Vec::new(),
        }
    }

    fn levels() -> Vec<VipLevelDef> {
        vec![
            level(0, "NONE", 0),
            level(1, "VIP_Level_Copper", 20),
            level(2, "VIP_Level_Bronze", 260),
            level(5, "VIP_Level_Platinum", 4000),
        ]
    }

    fn benefit(name: &str, kind: u32, value: i32, loc: &str, vip: &str) -> VipBenefitDef {
        VipBenefitDef {
            name: name.into(),
            kind,
            value,
            loc_key: loc.into(),
            vip_level: vip.into(),
            flag: 0,
        }
    }

    fn info(id: &str, desc: &str, max: &str) -> VipBenefitInfo {
        VipBenefitInfo {
            id: id.into(),
            loc_key: id.into(),
            desc_key: desc.into(),
            desc_max_key: max.into(),
            value: 500,
            category: "UI".into(),
            ui_id: 0,
        }
    }

    fn labels() -> Vec<LabelDef> {
        (0..=5)
            .map(|n| LabelDef {
                key: format!("VIP_LEVEL_{n}"),
                group: "VIP".into(),
                value: n.to_string(),
            })
            .collect()
    }

    #[test]
    fn vip_level_is_deduced_from_thresholds() {
        let table = levels();
        assert_eq!(level_for_points(&table, 0).unwrap().level, 0);
        assert_eq!(level_for_points(&table, 19).unwrap().level, 0);
        assert_eq!(level_for_points(&table, 20).unwrap().level, 1);
        assert_eq!(level_for_points(&table, 259).unwrap().level, 1);
        assert_eq!(level_for_points(&table, 5000).unwrap().level, 5);
        assert!(next_level(&table, 0).is_some_and(|l| l.level == 1));
        assert!(next_level(&table, 4000).is_none());
        let progress = vip_progress(&table, 100);
        assert_eq!(progress.level, Some(1));
        assert_eq!(progress.level_key.as_deref(), Some("VIP_Level_Copper"));
        assert_eq!(progress.next_level, Some(2));
        assert_eq!(progress.next_threshold, Some(260));
        assert_eq!(tier_name_key(&table, 1), Some("VIP_Level_Copper"));
        assert_eq!(tier_name_key(&table, 0), None);
    }

    #[test]
    fn benefits_resolve_descriptions_and_highest_level() {
        let benefits = vec![
            benefit("coin_quest_2", 12, 4, "Coin_Quest", "VIP_LEVEL_2"),
            benefit("coin_quest_3", 12, 4, "Coin_Quest", "VIP_LEVEL_3"),
            benefit("hab_3", 5, -50, "HabitatCustomizationPrice_Discount", "VIP_LEVEL_3"),
            benefit("hab_5", 5, -100, "HabitatCustomizationPrice_Discount", "VIP_LEVEL_5"),
            benefit("boost", 1, 100, "XP_Game_Enhanced", "ENHANCEMENT"),
        ];
        let meta = vec![
            info("XP_Game_Enhanced", "XP_Game_Enhanced", ""),
            info("Coin_Quest", "VIP_Benefit_MoreQuestCoins", ""),
            info(
                "HabitatCustomizationPrice_Discount",
                "VIP_Benefit_DiscountHabitats",
                "VIP_Benefit_DiscountHabitats_Max",
            ),
        ];
        let labels = labels();
        let active = active_benefits(&benefits, &meta, &labels, 3);
        assert_eq!(active.len(), 2);
        assert_eq!(active[0].family, "Coin_Quest");
        assert_eq!(active[0].loc_key.as_deref(), Some("VIP_Benefit_MoreQuestCoins"));
        assert_eq!(active[0].kind, VipBenefitKind::QuestCoins);
        assert_eq!(active[1].family, "HabitatCustomizationPrice_Discount");
        assert_eq!(active[1].value, -50);
        assert_eq!(
            active[1].max_key.as_deref(),
            Some("VIP_Benefit_DiscountHabitats_Max")
        );
        let at5 = active_benefits(&benefits, &meta, &labels, 5);
        assert_eq!(at5.len(), 2);
        assert_eq!(at5[1].value, -100);
        // Enhancement (ENHANCEMENT group) is not a VIP tier benefit.
        assert!(at5.iter().all(|row| row.family != "XP_Game_Enhanced"));
        let preview = benefits_for_level(&benefits, &meta, &labels, 5);
        assert_eq!(preview.len(), 1);
        assert_eq!(preview[0].value, -100);
        assert!(active_benefits(&benefits, &meta, &labels, 0).is_empty());
    }

    #[test]
    fn iap_states_are_distinct_and_have_no_currency_effect() {
        assert_eq!(IapState::Idle.message_key(), None);
        assert_eq!(IapState::STATES.len(), 4);
        let keys: Vec<_> = IapState::STATES
            .iter()
            .map(|state| state.message_key().unwrap())
            .collect();
        assert_eq!(
            keys,
            [
                "MessageIAP_Popup_Buying",
                "MessageIAP_Popup_Cancelled",
                "MessageIAP_Popup_Complete",
                "MessageIAP_Popup_NetworkFailed"
            ]
        );
        let mut state = IapState::Idle;
        state.begin();
        assert_eq!(state, IapState::Buying);
        state.select(IapState::ConnectionFailed);
        assert_eq!(state, IapState::ConnectionFailed);
        assert_eq!(IapState::from_index(1), Some(IapState::Cancelled));
        assert_eq!(IapState::from_index(4), None);
        state.select(IapState::Idle);
        assert_eq!(state, IapState::ConnectionFailed);
        assert_eq!(IAP_COIN_PACK_KEYS.len(), 6);
        assert_eq!(IAP_ACORN_PACK_KEYS[5], "MessageIAP_Cash_Pack_6");
    }

    #[test]
    fn daily_bonus_claim_is_idempotent_per_utc_day_and_persists_state() {
        let day = MS_PER_DAY;
        let mut state = DailyBonusState::default();
        assert!(!state.claimed_today(day));
        assert_eq!(state.display_day(day), 1);
        assert_eq!(state.missed_days(day), 0);
        assert_eq!(state.claim(day), ClaimOutcome::Claimed { day: 1 });
        assert!(state.claimed_today(day));
        assert_eq!(state.display_day(day), 1);
        assert_eq!(state.claim(day), ClaimOutcome::AlreadyClaimed { day: 1 });
        assert_eq!(state.next_day, 2);

        // Next consecutive day: day 2.
        let day2 = 2 * MS_PER_DAY;
        assert!(!state.claimed_today(day2));
        assert_eq!(state.claim(day2), ClaimOutcome::Claimed { day: 2 });
        assert_eq!(state.next_day, 3);

        // Missing two full days resets to day 1 and reports missed days.
        let day_late = 5 * MS_PER_DAY;
        assert_eq!(state.missed_days(day_late), 2);
        assert_eq!(state.claim(day_late), ClaimOutcome::Claimed { day: 1 });
        assert_eq!(state.display_day(day_late), 1);

        // Persisted fields round-trip through normalized().
        let restored = DailyBonusState {
            next_day: 9,
            last_claim_day: state.last_claim_day,
            last_reward_day: Some(0),
        }
        .normalized();
        assert_eq!(restored.next_day, 1);
        assert_eq!(restored.last_reward_day, None);
        assert_eq!(restored.last_claim_day, state.last_claim_day);
    }

    #[test]
    fn cycle_wraps_after_five_consecutive_days() {
        let mut state = DailyBonusState::default();
        let mut days = Vec::new();
        for offset in 0..7u64 {
            if let ClaimOutcome::Claimed { day } = state.claim(offset * MS_PER_DAY) {
                days.push(day);
            }
        }
        assert_eq!(days, [1, 2, 3, 4, 5, 1, 2]);
    }

    #[test]
    fn event_themes_map_to_localized_keys_and_projects_group() {
        for theme in [
            "XMAS",
            "HALLOWEEN",
            "VALENTINE",
            "EASTER",
            "WORLDCUP",
            "BACK2SCHOOL",
            "FLOWER",
        ] {
            assert!(event_title_key(theme).is_some(), "{theme}");
            assert_eq!(
                event_description_key(theme),
                Some("MainComm_Event_CollectGenericDesc1")
            );
        }
        assert_eq!(event_title_key("UNKNOWN"), None);
        assert_eq!(event_description_key("UNKNOWN"), None);

        let project = |entity: &str, level: u32, price: u32| ProjectLevelDef {
            entity: entity.into(),
            level,
            requirement: level,
            price,
            order: 0,
        };
        let projects = vec![
            project("spe_pp_snowman", 2, 1330),
            project("spe_pp_snowman", 1, 950),
            project("spe_up19_pp_holidays", 1, 1000),
        ];
        let groups = project_groups(&projects);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].entity, "spe_pp_snowman");
        assert_eq!(
            groups[0].levels.iter().map(|l| l.level).collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!(groups[0].levels[0].price, 950);
    }
}
