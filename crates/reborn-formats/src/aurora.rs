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

/// Decode one LZMA "alone" stream (header + 13-byte config + payload).
fn lzma_decompress_alone(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 13 {
        return None;
    }
    let mut reader = std::io::Cursor::new(data);
    let mut out = Vec::new();
    lzma_rs::lzma_decompress(&mut reader, &mut out).ok()?;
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
        entries.push(ArchiveEntry {
            index: i,
            data: out,
        });
    }
    Some(entries)
}

/// Decode one compressed entry without inflating the other sprites on the sheet.
pub fn compressed_entry(data: &[u8], index: usize) -> Option<Vec<u8>> {
    let (count, _, offsets) = parse_header(data)?;
    if index >= count {
        return None;
    }
    let entry = data.get(offsets[index] as usize..offsets[index + 1] as usize)?;
    lzma_decompress_alone(entry.strip_prefix(&[0x7f])?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn individual_entry_checks_index_and_stream() {
        let mut archive = vec![1, 0, 1, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 0x7f];
        lzma_rs::lzma_compress(&mut &b"test"[..], &mut archive).unwrap();
        let end = archive.len() as u32;
        archive[10..14].copy_from_slice(&end.to_le_bytes());
        assert_eq!(compressed_entry(&archive, 0).unwrap(), b"test");
        assert!(compressed_entry(&archive, 1).is_none());
        assert!(compressed_entry(&archive[..15], 0).is_none());
        archive[14] = 0;
        assert!(compressed_entry(&archive, 0).is_none());
    }
}
