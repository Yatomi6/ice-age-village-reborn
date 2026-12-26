//! Binary data tables (`21_0xx.bin`, XTEA-decrypted by `reborn-import`).
//!
//! Common format: all integers/floats are little-endian; strings are
//! `u16 length + ascii bytes`; files begin with a `u32` record count and end
//! with a 3-byte zero terminator. Each file has its own fixed record schema
//! (documented per parser below).

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    pub fn pos(&self) -> usize {
        self.pos
    }
    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }
    pub fn u8(&mut self) -> Option<u8> {
        let v = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(v)
    }
    pub fn u16(&mut self) -> Option<u16> {
        let b = self.data.get(self.pos..self.pos + 2)?;
        self.pos += 2;
        Some(u16::from_le_bytes([b[0], b[1]]))
    }
    pub fn u32(&mut self) -> Option<u32> {
        let b = self.data.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    pub fn f32(&mut self) -> Option<f32> {
        self.u32().map(f32::from_bits)
    }
    pub fn string(&mut self) -> Option<String> {
        let len = self.u16()? as usize;
        let b = self.data.get(self.pos..self.pos + len)?;
        self.pos += len;
        Some(String::from_utf8_lossy(b).into_owned())
    }
    pub fn tag4(&mut self) -> Option<[u8; 4]> {
        let b = self.data.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some([b[0], b[1], b[2], b[3]])
    }
}

/// `21_014` — seasonal/event definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDef {
    pub name: String,
    pub a: u32,
    pub b: u16,
    pub c: u32,
}

pub fn parse_events(data: &[u8]) -> Option<Vec<EventDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(EventDef {
            name: r.string()?,
            a: r.u32()?,
            b: r.u16()?,
            c: r.u32()?,
        });
    }
    Some(out)
}

/// `21_019` — resource/currency identifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrencyDef {
    pub name: String,
    pub id: u16,
    pub kind: u16,
}

pub fn parse_currencies(data: &[u8]) -> Option<Vec<CurrencyDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(CurrencyDef {
            name: r.string()?,
            id: r.u16()?,
            kind: r.u16()?,
        });
    }
    Some(out)
}

/// `21_009` — element groups (animals by category, plus resource pseudo-entries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupDef {
    pub index: u32,
    pub name: String,
    pub v1: u32,
    /// 4-byte tag (`mele` = element, `roca` = acorn, `nioc` = coin).
    pub tag: [u8; 4],
    pub z: u32,
    pub vals: [u32; 4],
}

pub fn parse_groups(data: &[u8]) -> Option<Vec<GroupDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let index = r.u32()?;
        let name = r.string()?;
        let v1 = r.u32()?;
        let tag = r.tag4()?;
        let z = r.u32()?;
        let vals = [r.u32()?, r.u32()?, r.u32()?, r.u32()?];
        out.push(GroupDef {
            index,
            name,
            v1,
            tag,
            z,
            vals,
        });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_currency_records() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&6u16.to_le_bytes());
        d.extend_from_slice(b"ACORNS");
        d.extend_from_slice(&701u16.to_le_bytes());
        d.extend_from_slice(&14u16.to_le_bytes());
        let c = parse_currencies(&d).unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].name, "ACORNS");
        assert_eq!((c[0].id, c[0].kind), (701, 14));
    }
}

/// One element template from `21_001` (see `research/10-ghidra-element-tables.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementDef {
    pub name: String,
    pub type_: u16,
    pub subtype: u16,
    pub loc_key: String,
    /// Sprite image id (`+0x5e`), resolved as archive `46 + 2*(id/100)`,
    /// blob `id % 100`, animation at `anim`.
    pub sprite_id: u16,
    pub anim: u16,
    pub v12c: u16,
    pub v12e: u16,
    pub v130: u16,
    pub v132: u16,
    pub v134: u16,
    pub v136: u16,
    pub a0: String,
    pub ints: [u32; 8],
    pub width: u16,
    pub height: u16,
    pub v144: u8,
    pub v110: u32,
    pub flags_a: [u32; 4],
    pub b64: u32,
    pub list_a: Vec<u16>,
    pub flag142: u32,
    pub list_strings: Vec<String>,
    pub v108: u32,
    pub v10c: u32,
    pub b60: u32,
    pub holiday: String,
    pub v138: u16,
    pub flag143: u32,
    pub v114: u32,
    pub v118: u32,
    pub extra: [u32; 2],
    pub v128: u32,
}

/// Resolve a sprite image id to `(archive, blob, anim)` naming from the asset
/// packages, e.g. `1001` -> `("66_001.bin", 44)` with the anim index given
/// separately by the template.
pub fn sprite_archive(sprite_id: u16) -> Option<String> {
    let bucket = sprite_id / 100;
    if bucket > 12 {
        return None;
    }
    let archive = 46 + 2 * bucket;
    let slot = sprite_id % 100;
    Some(format!("{archive}_{slot:03}.bin"))
}

/// `21_001` — element templates (768 records).
pub fn parse_elements(data: &[u8]) -> Option<Vec<ElementDef>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let name = r.string()?;
        let type_ = r.u16()?;
        let subtype = r.u16()?;
        let loc_key = r.string()?;
        let sprite_id = r.u16()?;
        let anim = r.u16()?;
        let v12c = r.u16()?;
        let v12e = r.u16()?;
        let v130 = r.u16()?;
        let v132 = r.u16()?;
        let v134 = r.u16()?;
        let v136 = r.u16()?;
        let a0 = r.string()?;
        let mut ints = [0u32; 8];
        for v in ints.iter_mut() {
            *v = r.u32()?;
        }
        let width = r.u16()?;
        let height = r.u16()?;
        let v144 = r.u8()?;
        let v110 = r.u32()?;
        let mut flags_a = [0u32; 4];
        for v in flags_a.iter_mut() {
            *v = r.u32()?;
        }
        let b64 = r.u32()?;
        let n = r.u16()? as usize;
        let mut list_a = Vec::with_capacity(n);
        for _ in 0..n {
            list_a.push(r.u16()?);
        }
        let flag142 = r.u32()?;
        let ns = r.u32()? as usize;
        let mut list_strings = Vec::with_capacity(ns);
        for _ in 0..ns {
            list_strings.push(r.string()?);
        }
        let v108 = r.u32()?;
        let v10c = r.u32()?;
        let b60 = r.u32()?;
        let holiday = r.string()?;
        let v138 = r.u16()?;
        let flag143 = r.u32()?;
        let v114 = r.u32()?;
        let v118 = r.u32()?;
        let extra = [r.u32()?, r.u32()?];
        let v128 = r.u32()?;
        out.push(ElementDef {
            name, type_, subtype, loc_key, sprite_id, anim, v12c, v12e, v130, v132,
            v134, v136, a0, ints, width, height, v144, v110, flags_a, b64, list_a,
            flag142, list_strings, v108, v10c, b60, holiday, v138, flag143, v114,
            v118, extra, v128,
        });
    }
    if r.remaining() > 4 { return None; }
    Some(out)
}

/// `21_011` — player level XP thresholds (25 records: `level`, `xp_to_next`).
///
/// Confirmed by Ghidra: the level-up routine (`FUN_0071590c`) subtracts the
/// threshold of the current level (`FUN_007156e8` reads record `[level]`,
/// where the first field is a sanity `level + 1`) and increments the level.
/// Record 0 (`level 1, 0`) is unused; records 1..24 hold the XP needed to go
/// from level `L` to `L + 1` (max level 25).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelStep {
    pub level: u32,
    pub xp_to_next: u32,
}

pub fn parse_levels(data: &[u8]) -> Option<Vec<LevelStep>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    if count == 0 || count > 1000 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let level = r.u32()?;
        let xp_to_next = r.u32()?;
        // The first field is a sequential sanity check (1, 2, 3, …).
        if level != i as u32 + 1 {
            return None;
        }
        out.push(LevelStep { level, xp_to_next });
    }
    Some(out)
}

/// Convert the `21_011` record list to per-level XP steps, indexed from
/// level 1 (`steps[0]` = XP needed from level 1 to 2, …).
pub fn level_steps(entries: &[LevelStep]) -> Option<Vec<u64>> {
    if entries.len() < 2 || entries[0].level != 1 {
        return None;
    }
    Some(entries[1..].iter().map(|e| e.xp_to_next as u64).collect())
}

#[cfg(test)]
mod level_tests {
    use super::*;

    #[test]
    fn parses_level_thresholds() {
        let mut d = Vec::new();
        d.extend_from_slice(&3u32.to_le_bytes());
        for (lvl, xp) in [(1u32, 0u32), (2, 1), (3, 3)] {
            d.extend_from_slice(&lvl.to_le_bytes());
            d.extend_from_slice(&xp.to_le_bytes());
        }
        let entries = parse_levels(&d).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[2], LevelStep { level: 3, xp_to_next: 3 });
        assert_eq!(level_steps(&entries).unwrap(), vec![1, 3]);
        // Out-of-order level column is rejected.
        let mut bad = d.clone();
        bad[4] = 9;
        assert!(parse_levels(&bad).is_none());
    }
}
