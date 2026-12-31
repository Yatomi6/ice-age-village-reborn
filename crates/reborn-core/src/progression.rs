//! Player and city progression from decoded original rules.
//!
//! Sources (all loaded from the local cache, never embedded here):
//! - `21_011` — XP thresholds per level and level-up rollover
//!   (`reborn_formats::tables::{parse_levels, level_steps}`, research/17,
//!   confidence high).
//! - `21_023` — VIP benefits; kind 14 `coin_level_up` boosts the coins
//!   received on level-up. The percentage formula (`vip_adjust_percent`) is
//!   high confidence (research/24 §3.2); the association of kind 14 with the
//!   level-up sequence is medium confidence (research/19, research/24 §6).
//! - `21_025` — VIP / enhancement labels used to resolve the exact benefit
//!   key (`VIP_LEVEL_n`, `ENHANCEMENT`); schema high, semantics medium
//!   (research/19).
//! - `21_003` — quest prerequisites, modes 1 (completed quest) and 2 (minimum
//!   player level), combined with AND (research/17, research/23, high).
//! - `21_018` — feature unlock tiers by player level (research/28 §5.1; the
//!   `level` field is high confidence, the other numeric fields are low and
//!   kept verbatim only).
//! - `21_002` — shop `category` as the minimum level for coin-priced elements
//!   (research/33 §8, medium confidence).
//!
//! The base coins granted on level-up are not decoded in the APK; callers
//! supply them explicitly. When they are absent, no reward is created instead
//! of inventing a default. Time is injected with `tick`; no wall clock,
//! renderer, filesystem or network access is used here.

use crate::minigames::Confidence;
use reborn_formats::quests::QuestDef;
use reborn_formats::tables::{level_steps, parse_levels, vip_adjust_percent, Reader, ShopEntry};
use reborn_formats::vip::{parse_labels, LabelDef, VipBenefitDef, VipBenefitKind};

/// Provenance of the XP thresholds (`21_011`).
pub const LEVEL_THRESHOLDS_SOURCE: &str = "21_011 (research/17-economy-levels-quests.md)";
pub const LEVEL_THRESHOLDS_CONFIDENCE: Confidence = Confidence::High;
/// Provenance of the VIP level-up coin bonus (`21_023` kind 14).
pub const LEVEL_UP_COINS_SOURCE: &str =
    "21_023 kind 14 coin_level_up (research/24-economy.md §3.2/§6)";
pub const LEVEL_UP_COINS_CONFIDENCE: Confidence = Confidence::Medium;
/// Provenance of the VIP labels (`21_025`).
pub const VIP_LABELS_SOURCE: &str = "21_025 (research/19-vip-animal-tiers-npcs.md)";
pub const VIP_LABELS_CONFIDENCE: Confidence = Confidence::Medium;
/// Provenance of the quest prerequisite modes (`21_003`).
pub const QUEST_PREREQS_SOURCE: &str = "21_003 prereqs modes 1/2 (research/17, research/23)";
pub const QUEST_PREREQS_CONFIDENCE: Confidence = Confidence::High;
/// Provenance of the shop level gate (`21_002` category, `flags == 0` only).
pub const SHOP_LEVEL_SOURCE: &str = "21_002 category, flags 0 only (research/33 §8)";
pub const SHOP_LEVEL_CONFIDENCE: Confidence = Confidence::Medium;
/// Provenance of the feature unlock tiers (`21_018`).
pub const UNLOCK_TIERS_SOURCE: &str = "21_018 (research/28-mini-jeux-dino.md §5.1)";
pub const UNLOCK_TIERS_CONFIDENCE: Confidence = Confidence::High;

/// Per-level XP thresholds from `21_011`.
///
/// `steps[0]` is the XP needed to go from level 1 to level 2, and so on.
/// With the shipped 25-record table there are 24 steps and the maximum level
/// is 25. Record 0 of the table is unused (research/17, high confidence).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelCurve {
    steps: Vec<u64>,
}

impl LevelCurve {
    /// Build from per-level steps. Empty curves and zero thresholds are
    /// rejected (same rule as `Game::set_level_steps`).
    pub fn from_steps(steps: Vec<u64>) -> Option<Self> {
        if steps.is_empty() || steps.iter().any(|&s| s == 0) {
            return None;
        }
        Some(Self { steps })
    }

    /// Parse the decrypted `21_011` table. Rejects a non-sequential level
    /// column, a missing first record, or a zero threshold.
    pub fn from_table(data: &[u8]) -> Option<Self> {
        let entries = parse_levels(data)?;
        let steps = level_steps(&entries)?;
        Self::from_steps(steps)
    }

    pub fn steps(&self) -> &[u64] {
        &self.steps
    }

    /// Max level reachable with this curve (`steps.len() + 1`).
    pub fn max_level(&self) -> u32 {
        self.steps.len() as u32 + 1
    }

    /// XP needed to go from `level` to `level + 1`, or `None` at the max level.
    pub fn threshold(&self, level: u32) -> Option<u64> {
        if level == 0 {
            return None;
        }
        self.steps.get((level - 1) as usize).copied()
    }
}

/// Why a progression state or a unlock check was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgressError {
    InvalidLevel { level: u32, max: u32 },
    XpOverflow { level: u32, xp: u64, threshold: u64 },
}

/// Deterministic player level/XP state with injected time.
///
/// XP is the progress inside the current level, as in `IceAgePlayerVO`
/// (`FUN_0071590c` subtracts the threshold on level-up, research/17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progression {
    curve: LevelCurve,
    level: u32,
    xp: u64,
    now_ms: u64,
}

/// One level-up event produced by `add_xp_with_rewards`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelUp {
    pub from_level: u32,
    pub to_level: u32,
    /// Last injected time (`Progression::tick`).
    pub at_ms: u64,
    pub xp_remainder: u64,
    /// `None` when the caller did not supply the base level-up coins.
    pub reward: Option<LevelUpReward>,
}

/// Coins granted on one level-up: caller-supplied base, VIP percentage from
/// `21_023` kind 14 (exact VIP key, not a sum over lower VIP levels), and the
/// result with the game's float truncation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelUpReward {
    pub base_coins: u64,
    pub vip_level: u32,
    pub vip_key: Option<String>,
    pub bonus_pct: i32,
    pub total_coins: u64,
}

/// Inputs needed to compute level-up rewards. `base_coins` is explicit because
/// the original base payout is not decoded (limits in the task note).
#[derive(Debug, Clone, Copy)]
pub struct LevelUpPolicy<'a> {
    pub base_coins: Option<u64>,
    pub benefits: &'a [VipBenefitDef],
    pub labels: &'a VipLabels,
    pub vip_level: u32,
}

/// Nom du village (`_villagename` dans la sauvegarde JSON).
///
/// Source : `FUN_004cc870` (validation de la saisie) écrit
/// `*(profil + 0x328) + 0x1f0` avec le texte saisi, mais vide ce texte
/// lorsqu'il est égal au libellé localisé par défaut (`MessageHUD_Name`) ;
/// `FUN_00530f40` (écriture JSON) enregistre alors ce libellé par défaut.
/// Un nom vide signifie donc « nom par défaut », pas « pas de nom ».
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VillageName {
    name: Option<String>,
}

impl VillageName {
    /// 005eb810 et 00556c20, LengthFilter du clavier Android (research/243).
    pub const MAX_UTF16: usize = 15;

    pub fn append(text: &mut String, c: char) {
        if !c.is_control() && text.encode_utf16().count() + c.len_utf16() <= Self::MAX_UTF16 {
            text.push(c);
        }
    }

    /// Le profil binaire conserve le texte brut, indépendamment de la langue.
    pub fn from_profile(name: &str) -> Self {
        Self {
            name: (!name.is_empty()).then(|| name.to_owned()),
        }
    }

    /// Nom réellement enregistré dans `_villagename` ; `None` = nom par défaut.
    pub fn stored(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Validation d'une saisie (`FUN_004cc870`) : un texte vide, ou égal au
    /// libellé par défaut, n'est pas conservé (le champ est remis à vide).
    /// Renvoie le nom désormais enregistré.
    pub fn validate(&mut self, typed: &str, default_label: &str) -> Option<&str> {
        self.name = if typed.is_empty() || typed == default_label {
            None
        } else {
            Some(typed.to_string())
        };
        self.name.as_deref()
    }

    /// Nom affiché (HUD, `MessageHUD_Name` si rien n'est saisi).
    pub fn displayed<'a>(&'a self, default_label: &'a str) -> &'a str {
        match self.name.as_deref() {
            Some(name) => name,
            None => default_label,
        }
    }
}

impl Progression {
    /// Reject invalid levels and XP that already exceeds the current
    /// threshold. At the max level there is no threshold, so XP is kept as-is.
    pub fn new(curve: LevelCurve, level: u32, xp: u64, now_ms: u64) -> Result<Self, ProgressError> {
        let max = curve.max_level();
        if level == 0 || level > max {
            return Err(ProgressError::InvalidLevel { level, max });
        }
        if let Some(threshold) = curve.threshold(level) {
            if xp >= threshold {
                return Err(ProgressError::XpOverflow {
                    level,
                    xp,
                    threshold,
                });
            }
        }
        Ok(Self {
            curve,
            level,
            xp,
            now_ms,
        })
    }

    pub fn curve(&self) -> &LevelCurve {
        &self.curve
    }
    pub fn level(&self) -> u32 {
        self.level
    }
    pub fn xp(&self) -> u64 {
        self.xp
    }
    pub fn now_ms(&self) -> u64 {
        self.now_ms
    }
    pub fn max_level(&self) -> u32 {
        self.curve.max_level()
    }

    /// Inject the current time (deterministic tests pass fixed values).
    pub fn tick(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    /// XP remaining to the next level, or `None` at the max level.
    pub fn xp_to_next(&self) -> Option<u64> {
        self.curve
            .threshold(self.level)
            .map(|threshold| threshold - self.xp)
    }

    /// Add XP with the original rollover and return the new level. No reward
    /// events are produced. At the max level XP keeps accumulating.
    pub fn add_xp(&mut self, amount: u64) -> u32 {
        self.advance(amount, None, &mut Vec::new())
    }

    /// Add XP and report each crossed level with its injected time and, when
    /// `policy.base_coins` is supplied, its VIP-adjusted coin reward.
    pub fn add_xp_with_rewards(
        &mut self,
        amount: u64,
        policy: &LevelUpPolicy<'_>,
    ) -> (u32, Vec<LevelUp>) {
        let mut events = Vec::new();
        let level = self.advance(amount, Some(policy), &mut events);
        (level, events)
    }

    fn advance(
        &mut self,
        amount: u64,
        policy: Option<&LevelUpPolicy<'_>>,
        events: &mut Vec<LevelUp>,
    ) -> u32 {
        self.xp = self.xp.saturating_add(amount);
        loop {
            if self.level == 0 {
                self.level = 1;
            }
            let Some(threshold) = self.curve.threshold(self.level) else {
                break;
            };
            if self.xp < threshold {
                break;
            }
            self.xp -= threshold;
            let from_level = self.level;
            self.level += 1;
            if let Some(policy) = policy {
                events.push(LevelUp {
                    from_level,
                    to_level: self.level,
                    at_ms: self.now_ms,
                    xp_remainder: self.xp,
                    reward: level_up_reward(policy),
                });
            }
        }
        self.level
    }
}

/// Find the exact `21_023` kind-14 benefit row for a VIP level key.
pub fn level_up_coin_benefit<'a>(
    benefits: &'a [VipBenefitDef],
    vip_key: &str,
) -> Option<&'a VipBenefitDef> {
    benefits.iter().find(|benefit| {
        benefit.vip_level == vip_key
            && VipBenefitKind::from_u32(benefit.kind) == VipBenefitKind::LevelUpCoins
    })
}

/// Apply the level-up percentage as the game does (`vip_adjust_percent`).
/// Negative or zero results are clamped to zero because a reward cannot be
/// negative.
pub fn level_up_coin_total(base_coins: u64, bonus_pct: i32) -> u64 {
    let base = base_coins.min(i64::MAX as u64) as i64;
    vip_adjust_percent(base, bonus_pct).max(0) as u64
}

fn level_up_reward(policy: &LevelUpPolicy<'_>) -> Option<LevelUpReward> {
    let base_coins = policy.base_coins?;
    let vip_key = policy.labels.level_key(policy.vip_level).map(str::to_owned);
    let bonus_pct = vip_key
        .as_deref()
        .and_then(|key| level_up_coin_benefit(policy.benefits, key))
        .map_or(0, |benefit| benefit.value);
    Some(LevelUpReward {
        base_coins,
        vip_level: policy.vip_level,
        total_coins: level_up_coin_total(base_coins, bonus_pct),
        vip_key,
        bonus_pct,
    })
}

/// `21_025` labels: maps a numeric VIP level to its exact benefit key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VipLabels {
    entries: Vec<LabelDef>,
}

impl VipLabels {
    pub fn from_entries(entries: Vec<LabelDef>) -> Self {
        Self { entries }
    }

    /// Parse the decrypted `21_025` table.
    pub fn from_table(data: &[u8]) -> Option<Self> {
        Some(Self {
            entries: parse_labels(data)?,
        })
    }

    pub fn entries(&self) -> &[LabelDef] {
        &self.entries
    }

    /// Benefit key for a VIP level (`group == "VIP"`, `value == level`).
    pub fn level_key(&self, level: u32) -> Option<&str> {
        let value = level.to_string();
        self.entries
            .iter()
            .find(|entry| entry.group == "VIP" && entry.value == value)
            .map(|entry| entry.key.as_str())
    }

    pub fn level_from_key(&self, key: &str) -> Option<u32> {
        self.entries
            .iter()
            .find(|entry| entry.group == "VIP" && entry.key == key)
            .and_then(|entry| entry.value.parse().ok())
    }

    /// Key of the game-enhancement row (`group == "GAME_ENHANCEMENT"`).
    pub fn enhancement_key(&self) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.group == "GAME_ENHANCEMENT")
            .map(|entry| entry.key.as_str())
    }
}

/// One `21_018` level-unlock tier. `level` is high confidence
/// (`FUN_00526f88`); `a`, `b`, `c` and `flags` are opaque low-confidence
/// fields kept verbatim for future decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlockTier {
    pub name: String,
    pub desc_key: String,
    pub category: String,
    pub a: u16,
    pub b: u16,
    pub c: u16,
    pub level: u32,
    pub flags: Vec<u16>,
}

/// Parse the decrypted `21_018` unlock-tier table (research/28 §5.1).
pub fn parse_unlock_tiers(data: &[u8]) -> Option<Vec<UnlockTier>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    if count == 0 || count > 1_000 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let name = r.string()?;
        let desc_key = r.string()?;
        let category = r.string()?;
        let a = r.u16()?;
        let b = r.u16()?;
        let c = r.u16()?;
        let level = u32::from(r.u16()?);
        let n = r.u16()? as usize;
        let mut flags = Vec::with_capacity(n);
        for _ in 0..n {
            flags.push(r.u16()?);
        }
        out.push(UnlockTier {
            name,
            desc_key,
            category,
            a,
            b,
            c,
            level,
            flags,
        });
    }
    // The shipped file keeps 6 trailing bytes (unused padding).
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}

/// Why an unlock condition is refused. All quest prerequisites combine with
/// AND; the first failing check is reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnlockRefusal {
    LevelTooLow { required: u32, current: u32 },
    QuestNotCompleted(String),
    InvalidLevelValue(String),
    UnsupportedCondition(u16),
}

pub fn check_level_gate(required: u32, level: u32) -> Result<(), UnlockRefusal> {
    if level < required {
        return Err(UnlockRefusal::LevelTooLow {
            required,
            current: level,
        });
    }
    Ok(())
}

/// Check a `21_018` feature unlock (`KUNG_FU_SCRAT`, `DINO_WORLD`, …).
pub fn check_unlock_tier(tier: &UnlockTier, level: u32) -> Result<(), UnlockRefusal> {
    check_level_gate(tier.level, level)
}

/// All tiers unlocked at `level`, in table order.
pub fn unlocked_tiers(tiers: &[UnlockTier], level: u32) -> Vec<&UnlockTier> {
    tiers.iter().filter(|tier| level >= tier.level).collect()
}

/// Check the `21_003` prerequisites of a quest (research/17, high):
/// - mode 0 or 3: ignored;
/// - mode 1: the named quest must be completed;
/// - mode 2: player level must be at least the parsed `value`;
/// - any other mode (including 4, absent from the shipped table) cannot be
///   evaluated and is refused instead of being ignored.
pub fn check_quest_prereqs(
    def: &QuestDef,
    level: u32,
    completed: impl Fn(&str) -> bool,
) -> Result<(), UnlockRefusal> {
    for prereq in &def.prereqs {
        match prereq.mode {
            0 | 3 => {}
            1 => {
                if let Some(quest) = prereq.required_quest() {
                    if !completed(quest) {
                        return Err(UnlockRefusal::QuestNotCompleted(quest.to_string()));
                    }
                }
            }
            2 => {
                let required = prereq
                    .value
                    .parse::<u32>()
                    .map_err(|_| UnlockRefusal::InvalidLevelValue(prereq.value.clone()))?;
                check_level_gate(required, level)?;
            }
            mode => return Err(UnlockRefusal::UnsupportedCondition(mode)),
        }
    }
    Ok(())
}

/// Minimum player level to buy an element, from `21_002` `category`.
///
/// Confidence medium: only coin-priced entries (`flags == 0`) are assumed to
/// be level-gated; the UI comparison was not decompiled (research/33 §8).
/// Other currencies and category 0 have no decoded level condition (`None`).
pub fn element_min_level(entry: &ShopEntry) -> Option<u32> {
    if entry.flags == 0 && entry.category > 0 {
        Some(u32::from(entry.category))
    } else {
        None
    }
}

/// Refuse an element purchase below its level requirement.
pub fn check_element_unlock(entry: &ShopEntry, level: u32) -> Result<(), UnlockRefusal> {
    match element_min_level(entry) {
        Some(required) => check_level_gate(required, level),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_formats::quests::Prereq;
    use reborn_formats::vip::LabelDef;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    fn level_table(entries: &[(u32, u32)]) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        for &(level, xp) in entries {
            d.extend_from_slice(&level.to_le_bytes());
            d.extend_from_slice(&xp.to_le_bytes());
        }
        d
    }

    fn labels() -> VipLabels {
        let mut d = Vec::new();
        d.extend_from_slice(&3u32.to_le_bytes());
        for (key, value) in [
            ("VIP_LEVEL_0", "0"),
            ("VIP_LEVEL_1", "1"),
            ("VIP_LEVEL_2", "2"),
        ] {
            put_str(&mut d, key);
            put_str(&mut d, "VIP");
            put_str(&mut d, value);
        }
        VipLabels::from_table(&d).unwrap()
    }

    fn benefit(name: &str, kind: u32, value: i32, vip_level: &str) -> VipBenefitDef {
        VipBenefitDef {
            name: name.into(),
            kind,
            value,
            loc_key: name.into(),
            vip_level: vip_level.into(),
            flag: 0,
        }
    }

    fn quest(prereqs: Vec<Prereq>) -> QuestDef {
        QuestDef {
            name: "Q".into(),
            a: 0,
            b: 0,
            prereqs,
            tasks: vec![],
            reward_a: 0,
            reward_b: 0,
            reward_c: 0,
            entity: String::new(),
            loc_intro: String::new(),
            intro_flag: 0,
            loc_title: String::new(),
            loc_hint: String::new(),
            loc_end: String::new(),
            quest_id: 0,
            condition: String::new(),
            flags: [0; 4],
            extra_u16: vec![],
            tail: [0; 2],
        }
    }

    fn prereq(mode: u16, value: &str, quest: &str) -> Prereq {
        Prereq {
            mode,
            value: value.into(),
            extra: 0,
            quest: quest.into(),
        }
    }

    fn shop_entry(flags: u8, category: u16) -> ShopEntry {
        ShopEntry {
            tag: 0,
            name: "deco_test".into(),
            price: 100,
            flags,
            price2: 0,
            category,
            field_44: 0,
            id: 1,
            field_5c: 0,
            field_48: 0,
            field_4c: 0,
        }
    }

    #[test]
    fn level_curve_reads_21_011_and_rejects_invalid() {
        let d = level_table(&[(1, 0), (2, 1), (3, 3)]);
        let curve = LevelCurve::from_table(&d).unwrap();
        assert_eq!(curve.steps(), &[1, 3]);
        assert_eq!(curve.max_level(), 3);
        assert_eq!(curve.threshold(1), Some(1));
        assert_eq!(curve.threshold(2), Some(3));
        assert_eq!(curve.threshold(3), None);
        assert_eq!(curve.threshold(0), None);
        // Non-sequential level column is rejected by parse_levels.
        let mut bad = d.clone();
        bad[4] = 9;
        assert!(LevelCurve::from_table(&bad).is_none());
        // Empty steps and zero thresholds are refused.
        assert!(LevelCurve::from_steps(vec![]).is_none());
        assert!(LevelCurve::from_steps(vec![1, 0]).is_none());
    }

    #[test]
    fn level_ups_carry_remainder_and_stop_at_max() {
        let curve = LevelCurve::from_steps(vec![1, 3, 5]).unwrap();
        let mut p = Progression::new(curve, 1, 0, 1000).unwrap();
        p.tick(2000);
        assert_eq!(p.xp_to_next(), Some(1));
        let policy = LevelUpPolicy {
            base_coins: None,
            benefits: &[],
            labels: &labels(),
            vip_level: 0,
        };
        let (level, events) = p.add_xp_with_rewards(1, &policy);
        assert_eq!((level, p.xp()), (2, 0));
        assert_eq!(events.len(), 1);
        assert_eq!((events[0].from_level, events[0].to_level), (1, 2));
        assert_eq!(events[0].at_ms, 2000);
        assert_eq!(events[0].xp_remainder, 0);
        assert!(events[0].reward.is_none());
        // 4 XP crosses 2→3 (3 needed) with remainder 1.
        assert_eq!(p.add_xp(4), 3);
        assert_eq!(p.xp(), 1);
        assert_eq!(p.xp_to_next(), Some(4));
        // Reaching the max level (4) with a huge amount then no further step.
        assert_eq!(p.add_xp(u64::MAX), 4);
        assert!(p.level() == 4 && p.xp() >= 5);
        assert_eq!(p.xp_to_next(), None);
        let before = p.xp();
        assert_eq!(p.add_xp(10), 4);
        assert_eq!(p.xp(), before.saturating_add(10));
    }

    #[test]
    fn level_up_reward_uses_exact_vip_benefit_and_truncates() {
        let curve = LevelCurve::from_steps(vec![1, 2, 3, 4, 5, 6]).unwrap();
        let benefits = [
            benefit("coin_level_up_1", 14, 25, "VIP_LEVEL_1"),
            benefit("coin_level_up_2", 14, 50, "VIP_LEVEL_2"),
            // Same kind at another key must not leak into VIP_LEVEL_1.
            benefit("other_kind", 12, 999, "VIP_LEVEL_1"),
        ];
        assert_eq!(
            level_up_coin_benefit(&benefits, "VIP_LEVEL_1")
                .unwrap()
                .value,
            25
        );
        assert!(level_up_coin_benefit(&benefits, "VIP_LEVEL_9").is_none());
        let labels = labels();
        assert_eq!(labels.level_key(1), Some("VIP_LEVEL_1"));
        assert_eq!(labels.level_from_key("VIP_LEVEL_2"), Some(2));
        assert_eq!(labels.level_key(9), None);
        assert_eq!(labels.enhancement_key(), None);

        // 333 + trunc(333 * 25 / 100) = 333 + 83 = 416.
        assert_eq!(level_up_coin_total(333, 25), 416);
        assert_eq!(level_up_coin_total(10, 0), 10);
        assert_eq!(level_up_coin_total(10, -100), 0);

        let mut p = Progression::new(curve, 1, 0, 5).unwrap();
        let policy = LevelUpPolicy {
            base_coins: Some(333),
            benefits: &benefits,
            labels: &labels,
            vip_level: 1,
        };
        let (level, events) = p.add_xp_with_rewards(6, &policy);
        assert_eq!(level, 4);
        assert_eq!(events.len(), 3);
        for event in &events {
            let reward = event.reward.as_ref().unwrap();
            assert_eq!(reward.vip_key.as_deref(), Some("VIP_LEVEL_1"));
            assert_eq!(reward.bonus_pct, 25);
            assert_eq!(reward.total_coins, 416);
        }
        assert_eq!(events[0].at_ms, 5);
        // VIP level 2 uses its exact row (50 %), not the sum of VIP 1 + 2.
        let mut p = Progression::new(LevelCurve::from_steps(vec![1]).unwrap(), 1, 0, 7).unwrap();
        let policy = LevelUpPolicy {
            base_coins: Some(100),
            benefits: &benefits,
            labels: &labels,
            vip_level: 2,
        };
        let (_, events) = p.add_xp_with_rewards(1, &policy);
        let reward = events[0].reward.as_ref().unwrap();
        assert_eq!(reward.bonus_pct, 50);
        assert_eq!(reward.total_coins, 150);
        // Unknown VIP level has no key and keeps the base amount.
        let mut p = Progression::new(LevelCurve::from_steps(vec![1]).unwrap(), 1, 0, 8).unwrap();
        let policy = LevelUpPolicy {
            base_coins: Some(100),
            benefits: &benefits,
            labels: &labels,
            vip_level: 7,
        };
        let (_, events) = p.add_xp_with_rewards(1, &policy);
        let reward = events[0].reward.as_ref().unwrap();
        assert_eq!(reward.vip_key, None);
        assert_eq!(reward.bonus_pct, 0);
        assert_eq!(reward.total_coins, 100);
    }

    #[test]
    fn progression_new_refuses_invalid_state_and_uses_injected_time() {
        let curve = LevelCurve::from_steps(vec![5, 10]).unwrap();
        assert_eq!(
            Progression::new(curve.clone(), 0, 0, 0).unwrap_err(),
            ProgressError::InvalidLevel { level: 0, max: 3 }
        );
        assert_eq!(
            Progression::new(curve.clone(), 4, 0, 0).unwrap_err(),
            ProgressError::InvalidLevel { level: 4, max: 3 }
        );
        assert_eq!(
            Progression::new(curve.clone(), 1, 5, 0).unwrap_err(),
            ProgressError::XpOverflow {
                level: 1,
                xp: 5,
                threshold: 5
            }
        );
        // At the max level there is no threshold, so XP stays as given.
        let p = Progression::new(curve, 3, 123, 456).unwrap();
        assert_eq!((p.level(), p.xp(), p.now_ms()), (3, 123, 456));
    }

    #[test]
    fn unlock_tiers_parse_and_gate_by_level() {
        let mut d = Vec::new();
        d.extend_from_slice(&2u32.to_le_bytes());
        for (name, level, flags) in [
            ("KUNG_FU_SCRAT", 3u16, Vec::<u16>::new()),
            ("DINO_WORLD", 25u16, vec![1u16]),
        ] {
            put_str(&mut d, name);
            put_str(&mut d, "MainLevelDesc");
            put_str(&mut d, "UI");
            for v in [501u16, 360, 383] {
                d.extend_from_slice(&v.to_le_bytes());
            }
            d.extend_from_slice(&level.to_le_bytes());
            d.extend_from_slice(&(flags.len() as u16).to_le_bytes());
            for flag in flags {
                d.extend_from_slice(&flag.to_le_bytes());
            }
        }
        d.extend_from_slice(&[0u8; 6]); // shipped padding
        let tiers = parse_unlock_tiers(&d).unwrap();
        assert_eq!(tiers.len(), 2);
        assert_eq!(tiers[0].name, "KUNG_FU_SCRAT");
        assert_eq!(tiers[0].level, 3);
        assert_eq!(tiers[1].flags, vec![1]);

        assert_eq!(
            check_unlock_tier(&tiers[0], 2),
            Err(UnlockRefusal::LevelTooLow {
                required: 3,
                current: 2
            })
        );
        assert_eq!(check_unlock_tier(&tiers[0], 3), Ok(()));
        assert_eq!(unlocked_tiers(&tiers, 2).len(), 0);
        assert_eq!(unlocked_tiers(&tiers, 3).len(), 1);
        assert_eq!(unlocked_tiers(&tiers, 25).len(), 2);

        // Truncated record and non-positive count are rejected.
        assert!(parse_unlock_tiers(&d[..d.len() - 8]).is_none());
        assert!(parse_unlock_tiers(&0u32.to_le_bytes()).is_none());
    }

    #[test]
    fn quest_prerequisites_combine_and_refuse() {
        let def = quest(vec![
            prereq(0, "ignored", ""),
            prereq(2, "2", ""),
            prereq(1, "", "Breeding1"),
            prereq(3, "", "ignored_too"),
        ]);
        assert_eq!(
            check_quest_prereqs(&def, 1, |_| true),
            Err(UnlockRefusal::LevelTooLow {
                required: 2,
                current: 1
            })
        );
        assert_eq!(
            check_quest_prereqs(&def, 2, |_| false),
            Err(UnlockRefusal::QuestNotCompleted("Breeding1".into()))
        );
        assert_eq!(
            check_quest_prereqs(&def, 2, |name| name == "Breeding1"),
            Ok(())
        );
        // Mode 4 and unparsable level values are refused, not ignored.
        let unsupported = quest(vec![prereq(4, "", "")]);
        assert_eq!(
            check_quest_prereqs(&unsupported, 50, |_| true),
            Err(UnlockRefusal::UnsupportedCondition(4))
        );
        let bad_level = quest(vec![prereq(2, "abc", "")]);
        assert_eq!(
            check_quest_prereqs(&bad_level, 50, |_| true),
            Err(UnlockRefusal::InvalidLevelValue("abc".into()))
        );
    }

    #[test]
    fn shop_element_requires_level_only_for_coin_items() {
        let coin = shop_entry(0, 5);
        assert_eq!(element_min_level(&coin), Some(5));
        assert_eq!(
            check_element_unlock(&coin, 4),
            Err(UnlockRefusal::LevelTooLow {
                required: 5,
                current: 4
            })
        );
        assert_eq!(check_element_unlock(&coin, 5), Ok(()));
        // Category 0 = no gate.
        let free = shop_entry(0, 0);
        assert_eq!(element_min_level(&free), None);
        assert_eq!(check_element_unlock(&free, 1), Ok(()));
        // Non-coin entries: level condition not decoded, leave to caller.
        let acorns = shop_entry(1, 30);
        assert_eq!(element_min_level(&acorns), None);
        assert_eq!(check_element_unlock(&acorns, 1), Ok(()));
    }

    #[test]
    fn vip_labels_parse_21_025_and_expose_enhancement() {
        let mut d = Vec::new();
        d.extend_from_slice(&2u32.to_le_bytes());
        for (key, group, value) in [
            ("VIP_LEVEL_3", "VIP", "3"),
            ("ENHANCEMENT", "GAME_ENHANCEMENT", "0"),
        ] {
            put_str(&mut d, key);
            put_str(&mut d, group);
            put_str(&mut d, value);
        }
        let labels = VipLabels::from_table(&d).unwrap();
        assert_eq!(labels.level_key(3), Some("VIP_LEVEL_3"));
        assert_eq!(labels.enhancement_key(), Some("ENHANCEMENT"));
        assert_eq!(
            labels.entries()[0],
            LabelDef {
                key: "VIP_LEVEL_3".into(),
                group: "VIP".into(),
                value: "3".into()
            }
        );
    }

    #[test]
    fn le_clavier_du_village_limite_les_unites_utf16_sans_couper_un_caractere() {
        let mut text = "é".repeat(13);
        for c in ['\n', '🧊', 'z'] {
            VillageName::append(&mut text, c);
        }
        assert_eq!(text, format!("{}🧊", "é".repeat(13)));
        assert_eq!(text.pop(), Some('🧊'));
        for c in ['a', '🧊', 'b', 'c'] {
            VillageName::append(&mut text, c);
        }
        assert_eq!(text, format!("{}ab", "é".repeat(13)));
    }

    #[test]
    fn le_nom_du_village_egal_au_libelle_par_defaut_n_est_pas_conserve() {
        // FUN_004cc870 : memcmp avec le libelle localise, puis remise a vide.
        let mut village = VillageName::default();
        assert_eq!(village.displayed("Mon village"), "Mon village");
        assert_eq!(village.stored(), None);
        assert_eq!(village.validate("Mon village", "Mon village"), None);
        assert_eq!(village.stored(), None);
        assert_eq!(village.displayed("Mon village"), "Mon village");
    }

    #[test]
    fn le_nom_du_village_saisi_est_conserve() {
        let mut village = VillageName::default();
        assert_eq!(
            village.validate("Sid-Tropolis", "Mon village"),
            Some("Sid-Tropolis")
        );
        assert_eq!(village.displayed("Mon village"), "Sid-Tropolis");
        // Une saisie vide efface le nom enregistre (retour au libelle par defaut).
        assert_eq!(village.validate("", "Mon village"), None);
        assert_eq!(village.displayed("Mon village"), "Mon village");
    }
}
