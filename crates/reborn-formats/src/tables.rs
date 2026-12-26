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
