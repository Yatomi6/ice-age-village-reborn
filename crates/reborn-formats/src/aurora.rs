//! AuroraX archive extractor (LZMA "alone" streams).
//!
//! Layout (see research/02-assets-formats.md):
//!   u16 file_count
//!   u32 version
//!   u32 offsets[file_count + 1]
//!   entries: u8 flags followed by a raw LZMA stream.
//!
//! Decompression uses the `lzma-rs` crate, for which the stream layout is
//! parsed manually (properties + dictionary size + uncompressed size).

use std::io::Read;

pub struct ArchiveEntry {
    pub index: usize,
    pub data: Vec<u8>,
}

/// Read a little-endian u16.
fn u16_le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

/// Read a little-endian u32.
fn u32_le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Parse the AuroraX offset table. Returns `(count, version, offsets)`.
pub fn parse_header(data: &[u8]) -> Option<(usize, u32, Vec<u32>)> {
    if data.len() < 6 {
        return None;
    }
    let count = u16_le(&data[0..2]) as usize;
    let version = u32_le(&data[2..6]);
    let table_end = 6 + (count + 1) * 4;
    if data.len() < table_end || count == 0 || count > 4096 {
        return None;
    }
    let mut offsets = Vec::with_capacity(count + 1);
    for i in 0..=count {
        let start = 6 + i * 4;
        offsets.push(u32_le(&data[start..start + 4]));
    }
    Some((count, version, offsets))
}

/// Decode one LZMA "alone" stream. The uncompressed size is unknown in the
/// header, so read until the end of the stream.
fn lzma_decompress_alone(data: &[u8]) -> Option<Vec<u8>> {
    // LZMA alone header: 1 byte properties, 4 bytes dict size, 8 bytes size.
    if data.len() < 13 {
        return None;
    }
    let props = data[0];
    let pb = (props / 45) as usize;
    let mut rem = props % 45;
    let lp = (rem / 9) as usize;
    let lc = (rem % 9) as usize;
    let dict_size = u32_le(&data[1..5]);
    let _uncompressed = u64::from_le_bytes(data[5..13].try_into().ok()?);

    let mut dec = lzma_rs::lzma_decompress::Decoder::new(
        lc,
        lp,
        pb,
        dict_size,
        &mut std::io::Cursor::new(&data[13..]),
    );
    let mut out = Vec::new();
    dec.read_to_end(&mut out).ok()?;
    Some(out)
}

/// Extract every entry from an AuroraX archive.
pub fn extract_archive(data: &[u8]) -> Option<Vec<ArchiveEntry>> {
    let (count, _version, offsets) = parse_header(data)?;
    let mut entries = Vec::with_capacity(count);
    for i in 0..count {
        let start = *offsets.get(i)? as usize;
        let end = *offsets.get(i + 1)? as usize;
        if start >= data.len() || end > data.len() || end <= start {
            continue;
        }
        // First byte is flags; the rest is an LZMA stream.
        let payload = &data[start + 1..end];
        let out = lzma_decompress_alone(payload).unwrap_or_else(|| payload.to_vec());
        entries.push(ArchiveEntry { index: i, data: out });
    }
    Some(entries)
}
