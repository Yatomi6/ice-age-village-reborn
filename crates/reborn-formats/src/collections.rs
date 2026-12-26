//! Collections (`21_012`), achievements (`21_005`) and saves.
//!
//! Provenance: `research/14-collections.md`, `research/31-collections-evenements.md`.
//! - `21_012` (`FUN_00830cb8`): 32 collections, each with 4 animal/deco slots
//!   (empty allowed), acorns reward (`tier`), coin reward (`reward`) and bonus
//!   element.
//! - `IceAgeCollections` (`FUN_0082feac` / `FUN_0082fe04`): version header
//!   `"Collections-Version:1.1.7"`, `u32` count, per collection `str name` +
//!   4 × `u32` LE slot states (`FUN_00830dcc` / `FUN_00830d64`), and 2 trailing
//!   world flags (`ice_world`, `dino_world`) when version is `1.1.7`.
//! - `21_005` (`FUN_0083203c`): 37 achievements with `kind`, `threshold`,
//!   `sort_order`, `sns_id`, icon/badge ids and trailing `(u16, u16)`.
//! - `IceAgeNewAchievements` (`FUN_00832118` / `FUN_00832150`): `u32` count
//!   then `str` (length-prefixed) + `u8 unlocked` per achievement.

use crate::tables::Reader;

pub const COLLECTIONS_VERSION: &str = "Collections-Version:1.1.7";
pub const SLOT_COMPLETE_STATE: u32 = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionDef {
    pub name: String,
    pub loc_name: String,
    pub loc_desc: String,
    /// Up to 4 required animals or decorations (slots left empty are dropped).
    pub animals: Vec<String>,
    /// Acorn reward (`currency_id = 1`, `FUN_004cbb10`): 1, 5, 10 or 15.
    /// Kept under the historical field name `tier` for API compatibility.
    pub tier: u32,
    /// Coin reward (`currency_id = 0`, `FUN_004cbb10`): 5000..200000.
    pub reward: u32,
    /// Bonus animal unlocked by the collection (may be empty).
    pub bonus: String,
    /// Unique collection id (20587, 20588…).
    pub id: u32,
}

impl CollectionDef {
    /// Acorn reward granted on completion (`FUN_004cbb10`, `currency_id = 1`).
    pub fn acorns(&self) -> u32 {
        self.tier
    }
}

/// Parse `21_012` (collections definitions).
pub fn parse_collections(data: &[u8]) -> Option<Vec<CollectionDef>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let name = r.string()?;
        let loc_name = r.string()?;
        let loc_desc = r.string()?;
        let mut animals = Vec::new();
        for _ in 0..4 {
            let a = r.string()?;
            if !a.is_empty() {
                animals.push(a);
            }
        }
        let tier = r.u32()?;
        let reward = r.u32()?;
        let bonus = r.string()?;
        let id = r.u32()?;
        out.push(CollectionDef {
            name,
            loc_name,
            loc_desc,
            animals,
            tier,
            reward,
            bonus,
            id,
        });
    }
    Some(out)
}

/// One entry of a decrypted `IceAgeCollections` save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionSaveEntry {
    pub name: String,
    pub raw: [u8; 16],
}

impl CollectionSaveEntry {
    /// First byte of the state block (low byte of slot 0 state).
    pub fn progress(&self) -> u8 {
        self.raw[0]
    }

    /// The 4 per-slot `u32` LE state values (`FUN_00830dcc` / `FUN_00830d64`).
    /// State `4` means completed (`FUN_00831ab0`).
    pub fn slot_states(&self) -> [u32; 4] {
        [
            u32::from_le_bytes([self.raw[0], self.raw[1], self.raw[2], self.raw[3]]),
            u32::from_le_bytes([self.raw[4], self.raw[5], self.raw[6], self.raw[7]]),
            u32::from_le_bytes([self.raw[8], self.raw[9], self.raw[10], self.raw[11]]),
            u32::from_le_bytes([self.raw[12], self.raw[13], self.raw[14], self.raw[15]]),
        ]
    }

    /// Exact completion rule from `FUN_00831ab0`: slot 0 must equal 4, and
    /// every remaining non-empty slot (`1..slot_count`) must equal 4.
    pub fn is_complete(&self, slot_count: usize) -> bool {
        let states = self.slot_states();
        let active = slot_count.clamp(1, 4);
        states[..active].iter().all(|&s| s == SLOT_COMPLETE_STATE)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionsSave {
    pub version: String,
    pub entries: Vec<CollectionSaveEntry>,
}

/// Parse a decrypted `IceAgeCollections` buffer.
pub fn parse_collections_save(data: &[u8]) -> Option<CollectionsSave> {
    let read_str = |p: &mut usize| -> Option<String> {
        if *p + 2 > data.len() {
            return None;
        }
        let len = u16::from_le_bytes([data[*p], data[*p + 1]]) as usize;
        *p += 2;
        if *p + len > data.len() {
            return None;
        }
        let s = String::from_utf8_lossy(&data[*p..*p + len]).into_owned();
        *p += len;
        Some(s)
    };
    let mut p = 0usize;
    let version = read_str(&mut p)?;
    if p + 4 > data.len() {
        return None;
    }
    let count = u32::from_le_bytes(data[p..p + 4].try_into().ok()?) as usize;
    p += 4;
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let name = read_str(&mut p)?;
        if p + 16 > data.len() {
            return None;
        }
        let mut raw = [0u8; 16];
        raw.copy_from_slice(&data[p..p + 16]);
        p += 16;
        entries.push(CollectionSaveEntry { name, raw });
    }
    Some(CollectionsSave { version, entries })
}

/// Serialize `IceAgeCollections` (plaintext).
pub fn encode_collections_save(save: &CollectionsSave) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(save.version.len() as u16).to_le_bytes());
    out.extend_from_slice(save.version.as_bytes());
    out.extend_from_slice(&(save.entries.len() as u32).to_le_bytes());
    for e in &save.entries {
        out.extend_from_slice(&(e.name.len() as u16).to_le_bytes());
        out.extend_from_slice(e.name.as_bytes());
        out.extend_from_slice(&e.raw);
    }
    out
}

/// Parse a decrypted `IceAgeCollections` buffer including the two trailing
/// world flags present for `Collections-Version:1.1.7` (`FUN_0082feac`).
pub fn parse_collections_save_with_flags(data: &[u8]) -> Option<(CollectionsSave, Option<[u8; 2]>)> {
    let read_str = |p: &mut usize| -> Option<String> {
        if *p + 2 > data.len() {
            return None;
        }
        let len = u16::from_le_bytes([data[*p], data[*p + 1]]) as usize;
        *p += 2;
        if *p + len > data.len() {
            return None;
        }
        let s = String::from_utf8_lossy(&data[*p..*p + len]).into_owned();
        *p += len;
        Some(s)
    };
    let mut p = 0usize;
    let version = read_str(&mut p)?;
    if p + 4 > data.len() {
        return None;
    }
    let count = u32::from_le_bytes(data[p..p + 4].try_into().ok()?) as usize;
    p += 4;
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let name = read_str(&mut p)?;
        if p + 16 > data.len() {
            return None;
        }
        let mut raw = [0u8; 16];
        raw.copy_from_slice(&data[p..p + 16]);
        p += 16;
        entries.push(CollectionSaveEntry { name, raw });
    }
    let flags = if version == COLLECTIONS_VERSION && p + 2 <= data.len() {
        Some([data[p], data[p + 1]])
    } else {
        None
    };
    Some((CollectionsSave { version, entries }, flags))
}

/// Serialize `IceAgeCollections` (plaintext) with optional trailing world flags
/// (`FUN_0082fe04`: `[ice_world, dino_world]`).
pub fn encode_collections_save_with_flags(save: &CollectionsSave, flags: Option<[u8; 2]>) -> Vec<u8> {
    let mut out = encode_collections_save(save);
    if let Some(f) = flags {
        out.extend_from_slice(&f);
    }
    out
}

/// Parse a decrypted `IceAgeNewAchievements` buffer.
pub fn parse_new_achievements(data: &[u8]) -> Option<Vec<String>> {
    Some(
        parse_new_achievements_states(data)?
            .into_iter()
            .map(|(name, _)| name)
            .collect(),
    )
}

/// Parse a decrypted `IceAgeNewAchievements` buffer preserving each entry's
/// `unlocked` byte (`FUN_00832150`).
pub fn parse_new_achievements_states(data: &[u8]) -> Option<Vec<(String, bool)>> {
    if data.len() < 4 {
        return None;
    }
    let count = u32::from_le_bytes(data[0..4].try_into().ok()?) as usize;
    let mut p = 4usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if p + 2 > data.len() {
            return None;
        }
        let len = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
        p += 2;
        if p + len + 1 > data.len() {
            return None;
        }
        let name = String::from_utf8_lossy(&data[p..p + len]).into_owned();
        let unlocked = data[p + len] != 0;
        out.push((name, unlocked));
        p += len + 1;
    }
    Some(out)
}

/// Serialize `IceAgeNewAchievements` (plaintext) with all entries locked (`0`).
pub fn encode_new_achievements(names: &[String]) -> Vec<u8> {
    let pairs: Vec<(String, bool)> = names.iter().cloned().map(|n| (n, false)).collect();
    encode_new_achievements_states(&pairs)
}

/// Serialize `IceAgeNewAchievements` (plaintext) preserving each entry's
/// `unlocked` flag (`FUN_00832118`).
pub fn encode_new_achievements_states(entries: &[(String, bool)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (n, unlocked) in entries {
        out.extend_from_slice(&(n.len() as u16).to_le_bytes());
        out.extend_from_slice(n.as_bytes());
        out.push(u8::from(*unlocked));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn parses_collection_def() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "collect_01");
        put_str(&mut d, "Collection_Collect_01_Name");
        put_str(&mut d, "Collection_Collect_01_Desc");
        put_str(&mut d, "ani_sloth");
        put_str(&mut d, "ani_beaver");
        put_str(&mut d, "");
        put_str(&mut d, "");
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&5000u32.to_le_bytes());
        put_str(&mut d, "ani_piranha");
        d.extend_from_slice(&20587u32.to_le_bytes());
        let c = parse_collections(&d).unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].animals, vec!["ani_sloth", "ani_beaver"]);
        assert_eq!((c[0].tier, c[0].reward), (1, 5000));
        assert_eq!(c[0].bonus, "ani_piranha");
        assert_eq!(c[0].id, 20587);
    }

    #[test]
    fn roundtrips_collections_save() {
        let save = CollectionsSave {
            version: "Collections-Version:1.1.7".into(),
            entries: vec![
                CollectionSaveEntry { name: "collect_01".into(), raw: [3; 16] },
                CollectionSaveEntry { name: "collect_02".into(), raw: [0; 16] },
            ],
        };
        let bytes = encode_collections_save(&save);
        let back = parse_collections_save(&bytes).unwrap();
        assert_eq!(back, save);
        assert_eq!(back.entries[0].progress(), 3);
    }

    #[test]
    fn parses_achievements() {
        let mut d = Vec::new();
        d.extend_from_slice(&2u32.to_le_bytes());
        put_str(&mut d, "collect_01");
        d.push(0);
        put_str(&mut d, "level_10");
        d.push(0);
        assert_eq!(parse_new_achievements(&d).unwrap(), vec!["collect_01", "level_10"]);
        let names = vec!["collect_01".to_string(), "level_10".to_string()];
        assert_eq!(parse_new_achievements(&encode_new_achievements(&names)).unwrap(), names);
    }
}

/// One achievement definition from `21_005` (`FUN_0083203c`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementDef {
    pub name: String,
    /// Achievement kind (`0` = custom, `1` = collection, `2` = level).
    pub a: u32,
    pub loc_title: String,
    pub loc_desc: String,
    /// Reference name (e.g. the collection id `collect_01`).
    pub reference: String,
    /// Raw 24 trailing bytes from `FUN_0083203c`; use the typed accessors below.
    pub vals: [u32; 6],
}

impl AchievementDef {
    /// Achievement category (`0` = special, `1` = collection, `2` = level).
    pub fn kind(&self) -> u32 {
        self.a
    }

    /// Level threshold for `kind == 2` (5..110), 0 otherwise (`+0x60`).
    pub fn threshold(&self) -> u32 {
        self.vals[0]
    }

    /// Sort order index (`+0x74`).
    pub fn sort_order(&self) -> u16 {
        (self.vals[1] & 0xffff) as u16
    }

    /// SNS achievement ID passed to `gotAchievement` (`+0x76`).
    pub fn sns_id(&self) -> u16 {
        (self.vals[1] >> 16) as u16
    }

    /// Resource/icon IDs (`+0x64`, `+0x68`).
    pub fn icon_ids(&self) -> (u32, u32) {
        (self.vals[2], self.vals[3])
    }

    /// Badge/trophy ID (`+0x6c`).
    pub fn badge_id(&self) -> u32 {
        self.vals[4]
    }

    /// Trailing `(extra_a, extra_b)` shorts (`+0x78`, `+0x7a`).
    pub fn extra_ids(&self) -> (u16, u16) {
        ((self.vals[5] & 0xffff) as u16, (self.vals[5] >> 16) as u16)
    }
}

/// Parse `21_005` (achievement definitions, 37 records).
pub fn parse_achievements(data: &[u8]) -> Option<Vec<AchievementDef>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let name = r.string()?;
        let a = r.u32()?;
        let loc_title = r.string()?;
        let loc_desc = r.string()?;
        let reference = r.string()?;
        let mut vals = [0u32; 6];
        for v in vals.iter_mut() {
            *v = r.u32()?;
        }
        out.push(AchievementDef { name, a, loc_title, loc_desc, reference, vals });
    }
    Some(out)
}

#[cfg(test)]
mod extra_tests {
    use super::*;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn slot_states_and_completion_rule() {
        let mut raw = [0u8; 16];
        raw[0..4].copy_from_slice(&4u32.to_le_bytes());
        raw[4..8].copy_from_slice(&4u32.to_le_bytes());
        raw[8..12].copy_from_slice(&3u32.to_le_bytes());
        let e = CollectionSaveEntry { name: "collect_01".into(), raw };
        assert_eq!(e.slot_states(), [4, 4, 3, 0]);
        assert!(e.is_complete(2));
        assert!(!e.is_complete(3));
    }

    #[test]
    fn roundtrips_collections_save_with_world_flags() {
        let save = CollectionsSave {
            version: COLLECTIONS_VERSION.into(),
            entries: vec![CollectionSaveEntry { name: "collect_01".into(), raw: [4, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }],
        };
        let bytes = encode_collections_save_with_flags(&save, Some([1, 0]));
        let (back, flags) = parse_collections_save_with_flags(&bytes).unwrap();
        assert_eq!(back, save);
        assert_eq!(flags, Some([1, 0]));
        assert!(parse_collections_save_with_flags(&bytes[..bytes.len() - 1]).unwrap().1.is_none());
    }

    #[test]
    fn roundtrips_achievement_unlocked_flags() {
        let entries = vec![("collect_01".to_string(), true), ("level_01".to_string(), false)];
        let bytes = encode_new_achievements_states(&entries);
        assert_eq!(parse_new_achievements_states(&bytes).unwrap(), entries);
        assert!(parse_new_achievements_states(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn achievement_typed_accessors_match_ghidra_layout() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "level_01");
        d.extend_from_slice(&2u32.to_le_bytes());
        put_str(&mut d, "Achievement_Title_Achievement18");
        put_str(&mut d, "Achievement_Desc_Achievement18");
        put_str(&mut d, "");
        d.extend_from_slice(&5u32.to_le_bytes()); // threshold
        d.extend_from_slice(&17u16.to_le_bytes()); // sort_order
        d.extend_from_slice(&19u16.to_le_bytes()); // sns_id
        d.extend_from_slice(&24924u32.to_le_bytes()); // icon_id_1
        d.extend_from_slice(&24925u32.to_le_bytes()); // icon_id_2
        d.extend_from_slice(&26380u32.to_le_bytes()); // badge_id
        d.extend_from_slice(&902u16.to_le_bytes()); // extra_a
        d.extend_from_slice(&25u16.to_le_bytes()); // extra_b
        let a = &parse_achievements(&d).unwrap()[0];
        assert_eq!(a.kind(), 2);
        assert_eq!(a.threshold(), 5);
        assert_eq!(a.sort_order(), 17);
        assert_eq!(a.sns_id(), 19);
        assert_eq!(a.icon_ids(), (24924, 24925));
        assert_eq!(a.badge_id(), 26380);
        assert_eq!(a.extra_ids(), (902, 25));
    }
}
