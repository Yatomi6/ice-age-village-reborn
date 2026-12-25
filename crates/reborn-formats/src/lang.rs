//! `.LANG` localization file parser.
//!
//! Format (big-endian):
//!   repeat: u16 id_len, id bytes, u16 text_len, text bytes, u32 section
//!   end marker: 00 00 00 1C

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LangEntry {
    pub id: String,
    pub text: String,
    pub section: u32,
}

fn u16_be(b: &[u8]) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(0)?, *b.get(1)?]))
}

fn u32_be(b: &[u8]) -> Option<u32> {
    Some(u32::from_be_bytes([*b.get(0)?, *b.get(1)?, *b.get(2)?, *b.get(3)?]))
}

pub fn parse_lang(mut data: &[u8]) -> Vec<LangEntry> {
    let mut entries = Vec::new();
    loop {
        if data.len() < 4 {
            break;
        }
        let id_len = match u16_be(data) {
            Some(v) => v as usize,
            None => break,
        };
        if id_len == 0 && data.len() >= 4 && data[2] == 0 && data[3] == 0x1C {
            break;
        }
        if id_len == 0 || id_len > 4096 || data.len() < 2 + id_len + 2 {
            break;
        }
        let id = String::from_utf8_lossy(&data[2..2 + id_len]).into_owned();
        let mut pos = 2 + id_len;
        let text_len = match u16_be(&data[pos..]) {
            Some(v) => v as usize,
            None => break,
        };
        pos += 2;
        if data.len() < pos + text_len + 4 {
            break;
        }
        let text = String::from_utf8_lossy(&data[pos..pos + text_len]).into_owned();
        pos += text_len;
        let section = u32_be(&data[pos..]).unwrap_or(0);
        pos += 4;
        entries.push(LangEntry { id, text, section });
        data = &data[pos..];
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_entry() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&2u16.to_be_bytes());
        buf.extend_from_slice(b"hi");
        buf.extend_from_slice(&5u16.to_be_bytes());
        buf.extend_from_slice(b"hello");
        buf.extend_from_slice(&7u32.to_be_bytes());
        buf.extend_from_slice(&[0, 0, 0, 0x1C]);
        let out = parse_lang(&buf);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].id, "hi");
        assert_eq!(out[0].text, "hello");
        assert_eq!(out[0].section, 7);
    }
}
