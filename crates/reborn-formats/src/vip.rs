//! VIP tables from the archive 21.
//!
//! - `21_022` — VIP levels (6 records): level id, localization key, VIP point
//!   threshold, 4 level reward entries (`str category, u32 amount, u16 id`) and
//!   7 opaque trailing `u32`.
//! - `21_023` — VIP benefits (51 records): benefit name, kind (1..14), value
//!   (signed: negative values are discounts/reductions), localization key,
//!   required VIP level key and one trailing `u16` (always 0).
//! - `21_024` — VIP benefit metadata (15 records): id, label key, description
//!   key, optional max-description key, menu value, category (`UI` /
//!   `Environment`) and UI id.
//!
//! Provenance: `research/19-vip-animal-tiers-npcs.md` (decoded 26 Dec 2026 from
//! the decoded tables; semantics of `21_023` kinds confirmed by the
//! localization keys and value signs, confidence medium-high).

use crate::tables::Reader;

/// One record of `21_022`.
#[derive(Debug, Clone, PartialEq)]
pub struct VipLevelDef {
    pub level: u16,
    pub name: String,
    /// VIP points needed to reach this level.
    pub threshold: u32,
    /// Up to 4 reward entries unlocked at this level.
    pub rewards: Vec<VipReward>,
    /// Trailing opaque fields (7 `u32` with `UI` rewards).
    pub tail: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VipReward {
    pub category: String,
    pub amount: u32,
    pub id: u16,
}

/// Parse `21_022` (VIP levels).
pub fn parse_vip_levels(data: &[u8]) -> Option<Vec<VipLevelDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let level = r.u16()?;
        let name = r.string()?;
        let threshold = r.u32()?;
        let mut rewards = Vec::with_capacity(4);
        for _ in 0..4 {
            let category = r.string()?;
            let amount = r.u32()?;
            let id = r.u16()?;
            rewards.push(VipReward { category, amount, id });
        }
        let mut tail = Vec::with_capacity(7);
        for _ in 0..7 {
            tail.push(r.u32()?);
        }
        out.push(VipLevelDef {
            level,
            name,
            threshold,
            rewards,
            tail,
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}

/// One record of `21_023`: the value of a VIP benefit at a given level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VipBenefitDef {
    pub name: String,
    /// Benefit kind (1..14, see `VipBenefitKind`).
    pub kind: u32,
    /// Value as signed 32-bit (negative = discount / timer reduction).
    pub value: i32,
    pub loc_key: String,
    /// Required VIP level localization key (`VIP_LEVEL_1`..`VIP_LEVEL_5`).
    pub vip_level: String,
    /// Trailing u16, always 0 in the shipped table.
    pub flag: u16,
}

/// Known benefit kinds from `21_023`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VipBenefitKind {
    MysteryBox,
    FreeUnlockDinoWorld,
    NeverLoseDailyBonus,
    AnimalFamilyDiscount,
    HabitatCustomizationDiscount,
    DailyRewardIncrease,
    LandExpansionDiscount,
    DecoBonusIncrease,
    TimerReduction,
    AnimalFunCoins,
    AnimalFunXp,
    QuestCoins,
    QuestXp,
    LevelUpCoins,
    Other(u32),
}

impl VipBenefitKind {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::MysteryBox,
            2 => Self::FreeUnlockDinoWorld,
            3 => Self::NeverLoseDailyBonus,
            4 => Self::AnimalFamilyDiscount,
            5 => Self::HabitatCustomizationDiscount,
            6 => Self::DailyRewardIncrease,
            7 => Self::LandExpansionDiscount,
            8 => Self::DecoBonusIncrease,
            9 => Self::TimerReduction,
            10 => Self::AnimalFunCoins,
            11 => Self::AnimalFunXp,
            12 => Self::QuestCoins,
            13 => Self::QuestXp,
            14 => Self::LevelUpCoins,
            other => Self::Other(other),
        }
    }
}

/// Parse `21_023` (VIP benefits).
pub fn parse_vip_benefits(data: &[u8]) -> Option<Vec<VipBenefitDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let name = r.string()?;
        let kind = r.u32()?;
        let value = r.u32()? as i32;
        let loc_key = r.string()?;
        let vip_level = r.string()?;
        let flag = r.u16()?;
        out.push(VipBenefitDef {
            name,
            kind,
            value,
            loc_key,
            vip_level,
            flag,
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}

/// One record of `21_024`: VIP benefit metadata for the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VipBenefitInfo {
    pub id: String,
    pub loc_key: String,
    pub desc_key: String,
    /// Optional description of the maximum effect (empty for most entries).
    pub desc_max_key: String,
    /// Menu value (500/501/507/9 in the shipped table).
    pub value: u32,
    /// Menu category (`UI` or `Environment`).
    pub category: String,
    /// UI id (0..393).
    pub ui_id: u32,
}

/// Parse `21_024` (VIP benefit metadata).
pub fn parse_vip_benefit_info(data: &[u8]) -> Option<Vec<VipBenefitInfo>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let id = r.string()?;
        let loc_key = r.string()?;
        let desc_key = r.string()?;
        let desc_max_key = r.string()?;
        let value = r.u32()?;
        let category = r.string()?;
        let ui_id = r.u32()?;
        out.push(VipBenefitInfo {
            id,
            loc_key,
            desc_key,
            desc_max_key,
            value,
            category,
            ui_id,
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}


/// One record of `21_025` — label mappings (`VIP_LEVEL_n` / `GAME_ENHANCEMENT`).
/// Record: `str key`, `str group`, `str value`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelDef {
    pub key: String,
    pub group: String,
    pub value: String,
}

/// Parse `21_025` (7 records).
pub fn parse_labels(data: &[u8]) -> Option<Vec<LabelDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(LabelDef {
            key: r.string()?,
            group: r.string()?,
            value: r.string()?,
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn parses_vip_level() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes());
        put_str(&mut d, "VIP_Level_Copper");
        d.extend_from_slice(&20u32.to_le_bytes());
        for i in 0..4u16 {
            put_str(&mut d, "UI");
            d.extend_from_slice(&(500u32 + i as u32).to_le_bytes());
            d.extend_from_slice(&(94u16 + i).to_le_bytes());
        }
        for i in 0..7u32 {
            d.extend_from_slice(&i.to_le_bytes());
        }
        let v = parse_vip_levels(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].threshold, 20);
        assert_eq!(v[0].rewards[0].amount, 500);
        assert_eq!(v[0].rewards[0].id, 94);
        assert_eq!(v[0].tail.len(), 7);
    }

    #[test]
    fn parses_vip_benefit_with_negative_value() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "timer_reduction_3");
        d.extend_from_slice(&9u32.to_le_bytes());
        d.extend_from_slice(&(-10i32).to_le_bytes());
        put_str(&mut d, "CollectTimers_Reduced");
        put_str(&mut d, "VIP_LEVEL_3");
        d.extend_from_slice(&0u16.to_le_bytes());
        let v = parse_vip_benefits(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].value, -10);
        assert_eq!(VipBenefitKind::from_u32(v[0].kind), VipBenefitKind::TimerReduction);
    }

    #[test]
    fn parses_vip_benefit_info() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "XP_Quest");
        put_str(&mut d, "XP_Quest");
        put_str(&mut d, "VIP_Benefit_MoreQuestXP");
        put_str(&mut d, "");
        d.extend_from_slice(&500u32.to_le_bytes());
        put_str(&mut d, "UI");
        d.extend_from_slice(&132u32.to_le_bytes());
        let v = parse_vip_benefit_info(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].desc_max_key, "");
        assert_eq!(v[0].ui_id, 132);
    }
}
