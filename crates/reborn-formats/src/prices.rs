//! `21_002` — element shop metadata (price, category, id).
//!
//! Record layout (35 bytes after the length-prefixed name):
//! `u32 price, u8 flags, u32 price2, u8 category, 5 bytes zero,
//!  u32 id, u32 a, u32 b, u32 c, u32 max`.
//! Provenance: research/08-tables.md + element_dump probe (Dec 2025).

use crate::tables::Reader;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceDef {
    pub name: String,
    pub price: u32,
    pub flags: u8,
    pub category: u8,
    pub id: u32,
    pub max: u32,
}

pub fn parse_prices(data: &[u8]) -> Option<Vec<PriceDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let _extra = r.u32()?; // second header field (797 on the IAV table)
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let name = r.string()?;
        let price = r.u32()?;
        let flags = r.u8()?;
        let _price2 = r.u32()?;
        let category = r.u8()?;
        for _ in 0..5 {
            r.u8()?;
        }
        let id = r.u32()?;
        let _a = r.u32()?;
        let _b = r.u32()?;
        let _c = r.u32()?;
        let max = r.u32()?;
        out.push(PriceDef { name, price, flags, category, id, max });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_one_price_record() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&12u16.to_le_bytes());
        d.extend_from_slice(b"ani_aardvark");
        d.extend_from_slice(&140000u32.to_le_bytes());
        d.push(0);
        d.extend_from_slice(&140000u32.to_le_bytes());
        d.push(17);
        d.extend_from_slice(&[0u8; 5]);
        d.extend_from_slice(&4306u32.to_le_bytes());
        d.extend_from_slice(&[0u8; 12]);
        d.extend_from_slice(&170u32.to_le_bytes());
        let v = parse_prices(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].name, "ani_aardvark");
        assert_eq!(v[0].price, 140000);
        assert_eq!(v[0].category, 17);
        assert_eq!(v[0].id, 4306);
        assert_eq!(v[0].max, 170);
    }
}
