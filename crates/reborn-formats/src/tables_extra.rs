//! Additional `21_0xx` table schemas outside the original table module.
//!
//! Schemas are documented in `research/40-tables-restantes.md`. Fields whose
//! meaning was not established are retained as raw integers or bytes.

use crate::tables::Reader;

/// One structurally identified record from `21_006`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table006Record {
    pub fields: [u32; 5],
}

/// Parse `21_006`: a count followed by five raw `u32` fields per record.
pub fn parse_21_006(data: &[u8]) -> Option<Vec<Table006Record>> {
    let mut reader = Reader::new(data);
    let count = reader.u32()? as usize;
    if count > reader.remaining() / 20 {
        return None;
    }

    let mut records = Vec::with_capacity(count);
    for _ in 0..count {
        records.push(Table006Record {
            fields: [
                reader.u32()?,
                reader.u32()?,
                reader.u32()?,
                reader.u32()?,
                reader.u32()?,
            ],
        });
    }
    (reader.remaining() == 0).then_some(records)
}

/// The two unused tables `21_007` and `21_008` contain no records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyTableStub {
    pub reserved: [u8; 4],
}

fn parse_empty_stub(data: &[u8]) -> Option<EmptyTableStub> {
    if data.len() != 8 || data.get(..4)? != [0; 4] || data.get(4..)? != [0; 4] {
        return None;
    }
    Some(EmptyTableStub { reserved: [0; 4] })
}

/// Parse the empty stub `21_007`.
pub fn parse_21_007(data: &[u8]) -> Option<EmptyTableStub> {
    parse_empty_stub(data)
}

/// Parse the empty stub `21_008`.
pub fn parse_21_008(data: &[u8]) -> Option<EmptyTableStub> {
    parse_empty_stub(data)
}

/// Legacy fixed view of `21_020`. Use [parse_020_fields] for variable strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table020Record {
    pub name: String,
    pub opaque: [u8; 16],
}

/// Parse the observed one-record shape of `21_020`.
pub fn parse_21_020(data: &[u8]) -> Option<Table020Record> {
    let mut reader = Reader::new(data);
    if reader.u32()? != 1 {
        return None;
    }
    let name = reader.string()?;
    let mut opaque = [0; 16];
    for byte in &mut opaque {
        *byte = reader.u8()?;
    }
    (reader.remaining() == 0).then_some(Table020Record { name, opaque })
}

/// Structured view of `21_020`, used for byte-exact checks (research/50).
/// `FUN_008360f8` reads exactly a string, a `u32`, then two strings; the
/// preloader `FUN_004c3ed8` loads index `0x14` (research/54). The role of the
/// record is not established. The original fixed-size reader below remains
/// available for raw inspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table020Fields {
    pub name: String,
    pub value: u32,
    pub codes: [String; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditRow {
    pub index: u32,
    pub text: String,
    pub fields: [u32; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountryRow {
    pub name: String,
    pub description: String,
    pub code: String,
    pub fields: [u32; 2],
}

fn rows<T>(
    data: &[u8],
    minimum: usize,
    read: impl Fn(&mut Reader<'_>) -> Option<T>,
) -> Option<Vec<T>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    if count > r.remaining() / minimum {
        return None;
    }
    let mut result = Vec::with_capacity(count);
    for _ in 0..count {
        result.push(read(&mut r)?);
    }
    let suffix = data.get(r.pos()..)?;
    (suffix.len() <= 8 && suffix.iter().all(|&b| b == 0)).then_some(result)
}

pub fn parse_020_fields(data: &[u8]) -> Option<Vec<Table020Fields>> {
    rows(data, 10, |r| {
        Some(Table020Fields {
            name: r.utf8_string()?,
            value: r.u32()?,
            codes: [r.utf8_string()?, r.utf8_string()?],
        })
    })
}

pub fn parse_credits(data: &[u8]) -> Option<Vec<CreditRow>> {
    rows(data, 18, |r| {
        Some(CreditRow {
            index: r.u32()?,
            text: r.utf8_string()?,
            fields: [r.u32()?, r.u32()?, r.u32()?],
        })
    })
}

pub fn parse_countries(data: &[u8]) -> Option<Vec<CountryRow>> {
    rows(data, 14, |r| {
        Some(CountryRow {
            name: r.utf8_string()?,
            description: r.utf8_string()?,
            code: r.utf8_string()?,
            fields: [r.u32()?, r.u32()?],
        })
    })
}

/// Legacy raw view of counted tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpaqueTable {
    pub count: u32,
    pub payload: Vec<u8>,
}

fn parse_opaque_table(data: &[u8]) -> Option<OpaqueTable> {
    let mut reader = Reader::new(data);
    let count = reader.u32()?;
    if count > 100_000 {
        return None;
    }
    Some(OpaqueTable {
        count,
        payload: data.get(reader.pos()..)?.to_vec(),
    })
}

/// Parse the header and retain the undecoded records of `21_021`.
pub fn parse_21_021(data: &[u8]) -> Option<OpaqueTable> {
    parse_opaque_table(data)
}

/// Parse the header and retain the undecoded records of `21_027`.
pub fn parse_21_027(data: &[u8]) -> Option<OpaqueTable> {
    parse_opaque_table(data)
}

/// One help row from `21_026`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpTableRecord {
    pub leading: [u32; 2],
    pub text_a: String,
    pub text_b: String,
    pub after_text: [u32; 2],
    /// Raw 4-byte value; its numeric interpretation is not confirmed.
    pub value_bits: u32,
    pub trailing: [u32; 3],
}

impl HelpTableRecord {
    /// Probable float at +0x30 (FUN_008be220, medium confidence, research/50).
    pub fn value_as_f32(&self) -> f32 {
        f32::from_bits(self.value_bits)
    }
}

/// Parse `21_026`: two `u32`, two strings, two `u32`, one raw 4-byte value,
/// then three `u32` per record.
pub fn parse_21_026(data: &[u8]) -> Option<Vec<HelpTableRecord>> {
    let mut reader = Reader::new(data);
    let count = reader.u32()? as usize;
    if count > reader.remaining() / 36 {
        return None;
    }

    let mut records = Vec::with_capacity(count);
    for _ in 0..count {
        records.push(HelpTableRecord {
            leading: [reader.u32()?, reader.u32()?],
            text_a: reader.string()?,
            text_b: reader.string()?,
            after_text: [reader.u32()?, reader.u32()?],
            value_bits: reader.u32()?,
            trailing: [reader.u32()?, reader.u32()?, reader.u32()?],
        });
    }
    let tail = data.get(reader.pos()..)?;
    (tail.len() <= 8 && tail.iter().all(|byte| *byte == 0)).then_some(records)
}

/// One record from `21_028`; the twelve numeric fields remain uninterpreted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table028Record {
    pub name: String,
    pub fields: [u16; 12],
}

impl Table028Record {
    /// Native widening in FUN_007c6480, retaining raw wire bits in fields.
    pub fn signed_fields(&self) -> [i32; 12] {
        self.fields.map(|v| i32::from(v as i16))
    }
}

/// Parse `21_028`: a string and twelve `u16` fields per record.
pub fn parse_21_028(data: &[u8]) -> Option<Vec<Table028Record>> {
    let mut reader = Reader::new(data);
    let count = reader.u32()? as usize;
    if count > reader.remaining() / 26 {
        return None;
    }

    let mut records = Vec::with_capacity(count);
    for _ in 0..count {
        let name = reader.string()?;
        let mut fields = [0; 12];
        for field in &mut fields {
            *field = reader.u16()?;
        }
        records.push(Table028Record { name, fields });
    }
    let tail = data.get(reader.pos()..)?;
    (tail.len() <= 8 && tail.iter().all(|byte| *byte == 0)).then_some(records)
}

/// One language's entries from the plaintext `21_010` word list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table010Language {
    pub code: String,
    pub words: Vec<String>,
}

/// Lossless decoded form of the plaintext `21_010` word list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table010Record {
    /// Original prefix. Encoding regenerates bytes 4..8 from languages.len().
    pub header: [u8; 8],
    pub languages: Vec<Table010Language>,
}

/// Parse `21_010`: a raw word and a section count, then language/code and word lists
/// through EOF. The table is plaintext and must not be passed through XOR32.
pub fn parse_21_010(data: &[u8]) -> Option<Table010Record> {
    let header = data.get(..8)?.try_into().ok()?;
    let mut reader = Reader::new(data.get(4..)?);
    let sections = reader.u32()? as usize;
    if sections > reader.remaining() / 6 {
        return None;
    }
    let mut languages = Vec::new();
    for _ in 0..sections {
        let code = reader.utf8_string()?;
        let count = reader.u32()? as usize;
        if count > 100_000 || count > reader.remaining() / 2 {
            return None;
        }
        let mut words = Vec::with_capacity(count);
        for _ in 0..count {
            words.push(reader.utf8_string()?);
        }
        languages.push(Table010Language { code, words });
    }
    (reader.remaining() == 0).then_some(Table010Record { header, languages })
}

/// One purchase option in a `21_017` event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table017Item {
    pub name: String,
    pub purchase_currency: String,
    pub purchase_amount: u32,
    pub duration_seconds: u32,
    pub cost_tokens: Vec<(String, u32)>,
    pub reward_tokens: Vec<(String, u32)>,
}

/// One event and its purchase options from `21_017`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table017Event {
    pub event: String,
    pub items: Vec<Table017Item>,
}

/// Parse `21_017`: counted event/item records with counted cost/reward pairs.
pub fn parse_21_017(data: &[u8]) -> Option<Vec<Table017Event>> {
    let mut reader = Reader::new(data);
    let count = reader.u32()? as usize;
    if count > 100_000 || count > reader.remaining() / 6 {
        return None;
    }
    let mut events = Vec::with_capacity(count);
    for _ in 0..count {
        let event = reader.utf8_string()?;
        let item_count = reader.u32()? as usize;
        if item_count > 100_000 || item_count > reader.remaining() / 20 {
            return None;
        }
        let mut items = Vec::with_capacity(item_count);
        for _ in 0..item_count {
            let name = reader.utf8_string()?;
            let purchase_currency = reader.utf8_string()?;
            let purchase_amount = reader.u32()?;
            let duration_seconds = reader.u32()?;
            let cost_count = reader.u32()? as usize;
            if cost_count > 100_000 || cost_count > reader.remaining() / 6 {
                return None;
            }
            let mut cost_tokens = Vec::with_capacity(cost_count);
            for _ in 0..cost_count {
                cost_tokens.push((reader.utf8_string()?, reader.u32()?));
            }
            let reward_count = reader.u32()? as usize;
            if reward_count > 100_000 || reward_count > reader.remaining() / 6 {
                return None;
            }
            let mut reward_tokens = Vec::with_capacity(reward_count);
            for _ in 0..reward_count {
                reward_tokens.push((reader.utf8_string()?, reader.u32()?));
            }
            items.push(Table017Item {
                name,
                purchase_currency,
                purchase_amount,
                duration_seconds,
                cost_tokens,
                reward_tokens,
            });
        }
        events.push(Table017Event { event, items });
    }
    let suffix = data.get(reader.pos()..)?;
    (suffix.len() <= 8 && suffix.iter().all(|byte| *byte == 0)).then_some(events)
}

/// One unlock or feature row from `21_018`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table018Record {
    pub name: String,
    pub description: String,
    pub category: String,
    pub fields: [u16; 4],
    pub values: Vec<u16>,
}

impl Table018Record {
    /// FUN_00526f88 compares +0x84 to the player level (research/28 §5.1,
    /// reconfirmed in research/54). The table holds unlock levels only; no
    /// reward column was found.
    pub fn unlock_level(&self) -> u16 {
        self.fields[3]
    }
}

/// Parse `21_018`, preserving the uninterpreted fixed fields and value list.
pub fn parse_21_018(data: &[u8]) -> Option<Vec<Table018Record>> {
    let mut reader = Reader::new(data);
    let count = reader.u32()? as usize;
    if count > 100_000 || count > reader.remaining() / 16 {
        return None;
    }
    let mut records = Vec::with_capacity(count);
    for _ in 0..count {
        let name = reader.utf8_string()?;
        let description = reader.utf8_string()?;
        let category = reader.utf8_string()?;
        let fields = [reader.u16()?, reader.u16()?, reader.u16()?, reader.u16()?];
        let value_count = reader.u16()? as usize;
        if value_count > reader.remaining() / 2 {
            return None;
        }
        let mut values = Vec::with_capacity(value_count);
        for _ in 0..value_count {
            values.push(reader.u16()?);
        }
        records.push(Table018Record {
            name,
            description,
            category,
            fields,
            values,
        });
    }
    let suffix = data.get(reader.pos()..)?;
    (suffix.len() <= 8 && suffix.iter().all(|byte| *byte == 0)).then_some(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_u16(data: &mut Vec<u8>, value: u16) {
        data.extend_from_slice(&value.to_le_bytes());
    }

    fn put_u32(data: &mut Vec<u8>, value: u32) {
        data.extend_from_slice(&value.to_le_bytes());
    }

    fn put_str(data: &mut Vec<u8>, value: &str) {
        put_u16(data, value.len() as u16);
        data.extend_from_slice(value.as_bytes());
    }

    #[test]
    fn parses_21_006_raw_record_and_rejects_truncation() {
        let mut data = Vec::new();
        put_u32(&mut data, 1);
        for value in 1..=5 {
            put_u32(&mut data, value);
        }
        let records = parse_21_006(&data).unwrap();
        assert_eq!(records[0].fields, [1, 2, 3, 4, 5]);
        assert!(parse_21_006(&data[..data.len() - 1]).is_none());
    }

    #[test]
    fn parses_empty_21_007_and_21_008_stubs() {
        let data = [0; 8];
        assert_eq!(
            parse_21_007(&data),
            Some(EmptyTableStub { reserved: [0; 4] })
        );
        assert_eq!(
            parse_21_008(&data),
            Some(EmptyTableStub { reserved: [0; 4] })
        );
        assert!(parse_21_007(&data[..7]).is_none());
    }

    #[test]
    fn parses_21_020_name_and_preserves_opaque_payload() {
        let mut data = Vec::new();
        put_u32(&mut data, 1);
        put_str(&mut data, "synthetic");
        data.extend(0..16);
        let record = parse_21_020(&data).unwrap();
        assert_eq!(record.name, "synthetic");
        assert_eq!(record.opaque, std::array::from_fn(|index| index as u8));
        assert!(parse_21_020(&data[..data.len() - 1]).is_none());
    }

    #[test]
    fn opaque_parsers_preserve_uninterpreted_records() {
        let data = [2, 0, 0, 0, 9, 8, 7];
        let parsed = parse_21_021(&data).unwrap();
        assert_eq!(parsed.count, 2);
        assert_eq!(parsed.payload, [9, 8, 7]);
        assert_eq!(parse_21_027(&data), Some(parsed));
        assert!(parse_21_027(&data[..3]).is_none());
    }

    #[test]
    fn parses_21_026_help_record_and_rejects_bad_length() {
        let mut data = Vec::new();
        put_u32(&mut data, 1);
        put_u32(&mut data, 10);
        put_u32(&mut data, 11);
        put_str(&mut data, "kind");
        put_str(&mut data, "key");
        put_u32(&mut data, 12);
        put_u32(&mut data, 13);
        put_u32(&mut data, 14);
        put_u32(&mut data, 15);
        put_u32(&mut data, 16);
        put_u32(&mut data, 17);
        let records = parse_21_026(&data).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].leading, [10, 11]);
        assert_eq!((&*records[0].text_a, &*records[0].text_b), ("kind", "key"));
        assert_eq!(records[0].after_text, [12, 13]);
        assert_eq!(records[0].value_bits, 14);
        assert_eq!(records[0].value_as_f32().to_bits(), 14);
        assert_eq!(records[0].trailing, [15, 16, 17]);
        assert!(parse_21_026(&data[..data.len() - 1]).is_none());
    }

    #[test]
    fn parses_21_018_unlock_level_and_21_020_structured_fields() {
        // Synthetic fixtures only: schema from FUN_00526f88 (21_018) and
        // FUN_008360f8 (21_020), research/54.
        let mut unlock = Vec::new();
        put_u32(&mut unlock, 1);
        put_str(&mut unlock, "DINO_WORLD");
        put_str(&mut unlock, "MainLevelDescDinoWorld1");
        put_str(&mut unlock, "Environment");
        for value in [9u16, 2, 2, 25] {
            put_u16(&mut unlock, value);
        }
        put_u16(&mut unlock, 1);
        put_u16(&mut unlock, 1);
        let records = parse_21_018(&unlock).unwrap();
        assert_eq!(records[0].unlock_level(), 25);
        assert_eq!(records[0].fields, [9, 2, 2, 25]);
        assert_eq!(records[0].values, vec![1]);

        let mut fields = Vec::new();
        put_u32(&mut fields, 1);
        put_str(&mut fields, "synthetic service");
        put_u32(&mut fields, 364);
        put_str(&mut fields, "ALPHA");
        put_str(&mut fields, "AHPLA");
        let parsed = parse_020_fields(&fields).unwrap();
        assert_eq!(parsed[0].name, "synthetic service");
        assert_eq!(parsed[0].value, 364);
        assert_eq!(parsed[0].codes, ["ALPHA".to_string(), "AHPLA".to_string()]);
    }

    #[test]
    fn parses_21_028_twelve_raw_fields() {
        let mut data = Vec::new();
        put_u32(&mut data, 1);
        put_str(&mut data, "sample");
        for value in 0..12 {
            put_u16(&mut data, value);
        }
        data.extend([0; 4]);
        let records = parse_21_028(&data).unwrap();
        assert_eq!(records[0].name, "sample");
        assert_eq!(records[0].fields, std::array::from_fn(|index| index as u16));
        assert!(parse_21_028(&data[..data.len() - 5]).is_none());
        let mut row = records[0].clone();
        row.fields[11] = u16::MAX;
        assert_eq!(row.signed_fields()[11], -1);
    }
}
