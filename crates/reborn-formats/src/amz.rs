//! `iav_data.amz` container extraction.
//!
//! `iav_data.amz` is a Gameloft "AMZ" package: a header listing names/sizes
//! followed by concatenated single-entry ZIP archives (stored or deflated).
//! We extract them by scanning for each ZIP End-Of-Central-Directory record,
//! locating its central directory (and thus the archive start) and reading the
//! listed entries.

use std::io::Read;

#[derive(Debug)]
pub struct AmzEntry {
    pub name: String,
    pub data: Vec<u8>,
}

fn u16_le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

fn u32_le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn find_from(data: &[u8], sig: &[u8; 4], from: usize) -> Option<usize> {
    if data.len() < 4 || from + 4 > data.len() {
        return None;
    }
    data[from..]
        .windows(4)
        .position(|w| w == sig)
        .map(|p| p + from)
}

/// Inflate a raw DEFLATE stream.
fn inflate(raw: &[u8], expected: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(expected);
    let mut dec = flate2::read::DeflateDecoder::new(raw);
    dec.read_to_end(&mut out).ok()?;
    Some(out)
}

/// Extract every embedded ZIP archive from an `.amz` payload.
///
/// `avoid` lets the caller skip ranges already covered by a previous entry
/// (not needed here since the small archives do not overlap).
pub fn extract_amz(data: &[u8]) -> Vec<AmzEntry> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(eocd) = find_from(data, b"PK\x05\x06", pos) {
        pos = eocd + 4;
        if eocd + 22 > data.len() {
            break;
        }
        let total_entries = u16_le(&data[eocd + 10..]) as usize;
        let cd_size = u32_le(&data[eocd + 12..]) as usize;
        let cd_offset = u32_le(&data[eocd + 16..]) as usize;
        if total_entries == 0 || cd_size == 0 || eocd < cd_size {
            continue;
        }
        let cd_abs = eocd - cd_size;
        let Some(zip_start) = cd_abs.checked_sub(cd_offset) else {
            continue;
        };
        let mut cd = cd_abs;
        for _ in 0..total_entries {
            if cd + 46 > data.len() || &data[cd..cd + 4] != b"PK\x01\x02" {
                break;
            }
            let method = u16_le(&data[cd + 10..]);
            let comp_size = u32_le(&data[cd + 20..]) as usize;
            let uncomp_size = u32_le(&data[cd + 24..]) as usize;
            let name_len = u16_le(&data[cd + 28..]) as usize;
            let extra_len = u16_le(&data[cd + 30..]) as usize;
            let comment_len = u16_le(&data[cd + 32..]) as usize;
            let local_off = u32_le(&data[cd + 42..]) as usize;
            if cd + 46 + name_len > data.len() {
                break;
            }
            let name = String::from_utf8_lossy(&data[cd + 46..cd + 46 + name_len]).into_owned();
            let lh = zip_start + local_off;
            if lh + 30 <= data.len() && &data[lh..lh + 4] == b"PK\x03\x04" {
                let l_name = u16_le(&data[lh + 26..]) as usize;
                let l_extra = u16_le(&data[lh + 28..]) as usize;
                let start = lh + 30 + l_name + l_extra;
                if start + comp_size <= data.len() {
                    let raw = &data[start..start + comp_size];
                    let payload = match method {
                        0 => Some(raw.to_vec()),
                        8 => inflate(raw, uncomp_size),
                        _ => None,
                    };
                    if let Some(payload) = payload {
                        out.push(AmzEntry { name, data: payload });
                    }
                }
            }
            cd += 46 + name_len + extra_len + comment_len;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_a_stored_entry() {
        // Minimal single-entry stored ZIP containing "hi" as "a.txt".
        let name = b"a.txt";
        let body = b"hi";
        let mut zip = Vec::new();
        // Local file header (30 bytes + name).
        zip.extend_from_slice(b"PK\x03\x04");
        zip.extend_from_slice(&20u16.to_le_bytes()); // version
        zip.extend_from_slice(&0u16.to_le_bytes()); // flags
        zip.extend_from_slice(&0u16.to_le_bytes()); // stored
        zip.extend_from_slice(&[0u8; 4]); // time/date
        zip.extend_from_slice(&0u32.to_le_bytes()); // crc
        zip.extend_from_slice(&(body.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(body.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes()); // extra len
        zip.extend_from_slice(name);
        zip.extend_from_slice(body);
        // Central directory record (46 bytes + name).
        let cd_off = zip.len();
        zip.extend_from_slice(b"PK\x01\x02");
        zip.extend_from_slice(&20u16.to_le_bytes()); // version made
        zip.extend_from_slice(&20u16.to_le_bytes()); // version needed
        zip.extend_from_slice(&0u16.to_le_bytes()); // flags
        zip.extend_from_slice(&0u16.to_le_bytes()); // method
        zip.extend_from_slice(&[0u8; 4]); // time/date
        zip.extend_from_slice(&0u32.to_le_bytes()); // crc
        zip.extend_from_slice(&(body.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(body.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes()); // extra
        zip.extend_from_slice(&0u16.to_le_bytes()); // comment
        zip.extend_from_slice(&0u16.to_le_bytes()); // disk
        zip.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        zip.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        zip.extend_from_slice(&0u32.to_le_bytes()); // local header offset
        zip.extend_from_slice(name);
        let cd_size = zip.len() - cd_off;
        // End of central directory.
        zip.extend_from_slice(b"PK\x05\x06");
        zip.extend_from_slice(&[0u8; 4]); // disk numbers
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&(cd_size as u32).to_le_bytes());
        zip.extend_from_slice(&(cd_off as u32).to_le_bytes());
        zip.extend_from_slice(&[0, 0]);
        let entries = extract_amz(&zip);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "a.txt");
        assert_eq!(entries[0].data, b"hi");
    }
}
