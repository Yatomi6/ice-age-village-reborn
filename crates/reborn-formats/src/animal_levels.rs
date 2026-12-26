//! `21_030` — animal level tiers (5 records).
//!
//! Each tier covers a level range and holds the ids/values used by the animal
//! leveling system (bonus slots, thresholds, multipliers). The exact semantics
//! of the opaque id arrays are not confirmed in-game yet; the record layout is
//! parsed exactly (verified on all 5 records, 3-byte terminator).
//!
//! Per record:
//! `u32 tier_id`, `str name`, `u32 level_min`, `u32 level_max`,
//! `u32 next_min`, `u32 next_max`, `u32[5] ids_a`, `u32 n`, `u32[n] ids_b`,
//! `u32[4] ids_c`, `u32 pair_a[2]`, `u32 pair_b[2]`, `f64[3] floats`,
//! `u32[6] tail`.
//!
//! Provenance: `research/19-vip-animal-tiers-npcs.md` (decoded 26 Dec 2026).

use crate::tables::Reader;

#[derive(Debug, Clone, PartialEq)]
pub struct AnimalTierDef {
    pub id: u32,
    pub name: String,
    /// Inclusive level range covered by this tier.
    pub level_min: u32,
    pub level_max: u32,
    /// Opaque ids (`next_min`/`next_max` in the record; kept verbatim).
    pub next_min: u32,
    pub next_max: u32,
    pub ids_a: Vec<u32>,
    pub ids_b: Vec<u32>,
    pub ids_c: Vec<u32>,
    pub pair_a: [u32; 2],
    pub pair_b: [u32; 2],
    pub floats: [f64; 3],
    pub tail: [u32; 6],
}

fn f64_le(r: &mut Reader) -> Option<f64> {
    let lo = r.u32()? as u64;
    let hi = r.u32()? as u64;
    Some(f64::from_bits((hi << 32) | lo))
}

pub fn parse_animal_tiers(data: &[u8]) -> Option<Vec<AnimalTierDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    if n > r.remaining() / 126 {
        return None;
    }
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let id = r.u32()?;
        let name = r.string()?;
        let level_min = r.u32()?;
        let level_max = r.u32()?;
        let next_min = r.u32()?;
        let next_max = r.u32()?;
        let mut ids_a = Vec::with_capacity(5);
        for _ in 0..5 {
            ids_a.push(r.u32()?);
        }
        let nb = r.u32()? as usize;
        if nb > r.remaining() / 4 {
            return None;
        }
        let mut ids_b = Vec::with_capacity(nb);
        for _ in 0..nb {
            ids_b.push(r.u32()?);
        }
        let mut ids_c = Vec::with_capacity(4);
        for _ in 0..4 {
            ids_c.push(r.u32()?);
        }
        let pair_a = [r.u32()?, r.u32()?];
        let pair_b = [r.u32()?, r.u32()?];
        let floats = [f64_le(&mut r)?, f64_le(&mut r)?, f64_le(&mut r)?];
        let mut tail = [0u32; 6];
        for t in tail.iter_mut() {
            *t = r.u32()?;
        }
        out.push(AnimalTierDef {
            id,
            name,
            level_min,
            level_max,
            next_min,
            next_max,
            ids_a,
            ids_b,
            ids_c,
            pair_a,
            pair_b,
            floats,
            tail,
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
    fn parses_tier() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "ANIMAL_LEVEL_Tier_Name1");
        for value in [1u32, 10, 1, 2] {
            d.extend_from_slice(&value.to_le_bytes());
        }
        for value in [202u32, 211, 212, 225, 226] {
            d.extend_from_slice(&value.to_le_bytes());
        }
        d.extend_from_slice(&4u32.to_le_bytes());
        for value in [157u32, 162, 167, 172] {
            d.extend_from_slice(&value.to_le_bytes());
        }
        for value in [62u32, 154, 110, 110] {
            d.extend_from_slice(&value.to_le_bytes());
        }
        for value in [13u32, 0, 14, 3] {
            d.extend_from_slice(&value.to_le_bytes());
        }
        d.extend_from_slice(&(1.0f64).to_le_bytes());
        d.extend_from_slice(&(20.0f64).to_le_bytes());
        d.extend_from_slice(&(3.5f64).to_le_bytes());
        for value in [500u32, 173, 500, 178, 7, 7] {
            d.extend_from_slice(&value.to_le_bytes());
        }
        let v = parse_animal_tiers(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].level_min, 1);
        assert_eq!(v[0].level_max, 10);
        assert_eq!(v[0].ids_b, vec![157, 162, 167, 172]);
        assert_eq!(v[0].floats, [1.0, 20.0, 3.5]);
    }
}
