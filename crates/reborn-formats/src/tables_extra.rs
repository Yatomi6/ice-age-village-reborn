//! Remaining `21_0xx` tables with no parser in the original table module.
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

/// Single named record in `21_020`; the trailing data has no decoded schema.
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

/// Counted table whose record boundaries and fields have not been decoded.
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
        assert_eq!(records[0].trailing, [15, 16, 17]);
        assert!(parse_21_026(&data[..data.len() - 1]).is_none());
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
    }
}
