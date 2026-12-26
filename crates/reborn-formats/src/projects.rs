//! `21_016` — player projects levels (60 records: 10 projects × 6 levels).
//!
//! Record: `str entity`, `u32 level` (1..6), `u32 requirement`, `u32 price`,
//! `u32 order` (index within the unlock list).
//!
//! Provenance: `research/19-vip-animal-tiers-npcs.md` (parsed 26 Dec 2026).
//! Semantics of `requirement` (probably friend/level progress) and `price`
//! (coins) are inferred from values, confidence medium.

use crate::tables::Reader;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectLevelDef {
    pub entity: String,
    pub level: u32,
    pub requirement: u32,
    pub price: u32,
    pub order: u32,
}

pub fn parse_project_levels(data: &[u8]) -> Option<Vec<ProjectLevelDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(ProjectLevelDef {
            entity: r.string()?,
            level: r.u32()?,
            requirement: r.u32()?,
            price: r.u32()?,
            order: r.u32()?,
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

    #[test]
    fn parses_project_level() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&14u16.to_le_bytes());
        d.extend_from_slice(b"spe_pp_snowman");
        for v in [1u32, 1, 950, 0] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        let v = parse_project_levels(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].entity, "spe_pp_snowman");
        assert_eq!(v[0].price, 950);
    }
}
