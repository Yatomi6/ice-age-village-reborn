//! Collections (`21_012`) and achievement saves.
//!
//! Provenance: `research/14-collections.md`.
//! - `21_012`: 32 collections, each with 4 animal slots (empty allowed),
//!   reward fields and a bonus animal.
//! - `IceAgeCollections`: version header, `u32` count, per collection
//!   `str name` + 16 opaque state bytes (first byte = progress 0..3 in the
//!   capture).
//! - `IceAgeNewAchievements`: `u32` count then `str` (length-prefixed) +
//!   one zero byte per achievement.

use crate::tables::Reader;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionDef {
    pub name: String,
    pub loc_name: String,
    pub loc_desc: String,
    /// Up to 4 required animals (slots left empty are dropped).
    pub animals: Vec<String>,
    /// Reward tier (1 or 5 in the capture; semantics to confirm).
    pub tier: u32,
    /// Coin reward (5000, 40000, 120000…).
    pub reward: u32,
    /// Bonus animal unlocked by the collection (may be empty).
    pub bonus: String,
    /// Unique collection id (20587, 20588…).
    pub id: u32,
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
    /// First byte of the state block (0..3 in the capture; probably the
    /// number of collected animals).
    pub fn progress(&self) -> u8 {
        self.raw[0]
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

/// Parse a decrypted `IceAgeNewAchievements` buffer.
pub fn parse_new_achievements(data: &[u8]) -> Option<Vec<String>> {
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
        out.push(String::from_utf8_lossy(&data[p..p + len]).into_owned());
        p += len + 1; // trailing zero byte
    }
    Some(out)
}

/// Serialize `IceAgeNewAchievements` (plaintext).
pub fn encode_new_achievements(names: &[String]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(names.len() as u32).to_le_bytes());
    for n in names {
        out.extend_from_slice(&(n.len() as u16).to_le_bytes());
        out.extend_from_slice(n.as_bytes());
        out.push(0);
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

/// One achievement definition from `21_005`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementDef {
    pub name: String,
    pub a: u32,
    pub loc_title: String,
    pub loc_desc: String,
    /// Reference name (e.g. the collection id `collect_01`).
    pub reference: String,
    pub vals: [u32; 6],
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
