//! `21_013` — NPC villages (9 records).
//!
//! Layout: `u32 count`, then per record:
//! `u16 id`, `str char_message_key`, `str npc_message_key`,
//! `u16 a` (901 in every record), `u16 b` (75..82), `u16 c` (15..40),
//! `u16 d` (9..16960), `u16 name_len`, `name_len` raw ASCII bytes (village
//! map file in the `.amz` archive, e.g. `sidsvillage.data`).
//!
//! Provenance: `research/19-vip-animal-tiers-npcs.md` (decoded 26 Dec 2026,
//! structure verified on all 9 records).

use crate::tables::Reader;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NpcVillageDef {
    pub id: u16,
    pub char_message_key: String,
    pub npc_message_key: String,
    /// Common version/map id (901 in the shipped table).
    pub a: u16,
    /// Raw fields. None of the nine d values matches the map object count (research/50).
    pub b: u16,
    pub c: u16,
    pub d: u16,
    /// Map file name in the `.amz` archive (no length prefix in the record).
    pub file: String,
}

pub fn parse_npc_villages(data: &[u8]) -> Option<Vec<NpcVillageDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let id = r.u16()?;
        let char_message_key = r.string()?;
        let npc_message_key = r.string()?;
        let a = r.u16()?;
        let b = r.u16()?;
        let c = r.u16()?;
        let d = r.u16()?;
        let len = r.u16()? as usize;
        let raw = data.get(r.pos()..r.pos() + len)?;
        let file = String::from_utf8_lossy(raw).into_owned();
        for _ in 0..len {
            r.u8()?;
        }
        out.push(NpcVillageDef {
            id,
            char_message_key,
            npc_message_key,
            a,
            b,
            c,
            d,
            file,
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
    fn parses_npc_village() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&0u16.to_le_bytes());
        put_str(&mut d, "MessageCharacter_Sid");
        put_str(&mut d, "MessageNPCVillage_Sid");
        for value in [901u16, 75, 15, 9, 16] {
            d.extend_from_slice(&value.to_le_bytes());
        }
        d.extend_from_slice(b"sidsvillage.data");
        let v = parse_npc_villages(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].file, "sidsvillage.data");
        assert_eq!(v[0].b, 75);
        assert_eq!(v[0].d, 9);
    }
}
