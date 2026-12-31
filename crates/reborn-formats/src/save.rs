//! Original encrypted save files (`IceAgeMap`) — village object list.
//!
//! Provenance: emulator captures `/tmp/cap1` + `/tmp/cap2`
//! (`IceAgeMap`, 17 680 bytes, XTEA "XOR32" encrypted) and
//! `research/11-save-format.md`.
//!
//! See research/27-saves-fields.md for offsets and confidence. The views
//! below interpret bytes without replacing the original serialization.

use crate::xor32;

/// File header length before the first record (constant across captures).
pub const HEADER_LEN: usize = 104;
/// Serialized payload length after the name.
pub const PAYLOAD_LEN: usize = 22;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveObject {
    pub name: String,
    pub x: i16,
    pub y: i16,
    /// Bytes 4..22 of the record payload, kept verbatim.
    pub raw: [u8; 18],
}

/// Observed grouping of the 18 bytes, not a gameplay interpretation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectState {
    pub word_0: i16,
    pub word_2: u16,
    pub bytes_4: [u8; 3],
    pub timestamp_ms: u64,
    pub bytes_15: [u8; 3],
}

impl SaveObject {
    pub fn state(&self) -> ObjectState {
        ObjectState {
            word_0: i16::from_le_bytes(self.raw[..2].try_into().unwrap()),
            word_2: u16::from_le_bytes(self.raw[2..4].try_into().unwrap()),
            bytes_4: self.raw[4..7].try_into().unwrap(),
            timestamp_ms: self.timestamp_ms(),
            bytes_15: self.raw[15..].try_into().unwrap(),
        }
    }

    /// Unix timestamp in milliseconds stored at payload offset 11 (raw 7),
    /// when the object carries one (animals, some buildings). `0` = none.
    pub fn timestamp_ms(&self) -> u64 {
        if self.raw[7..15] == [0; 8] {
            return 0;
        }
        u64::from_le_bytes(self.raw[7..15].try_into().unwrap())
    }

    pub fn set_timestamp_ms(&mut self, ms: u64) {
        if ms == 0 {
            self.raw[7..15].fill(0);
        } else {
            self.raw[7..15].copy_from_slice(&ms.to_le_bytes());
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFile {
    pub header: Vec<u8>,
    pub objects: Vec<SaveObject>,
}

/// Read-only view shared by the map at offset 8 and the profile at 239.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveBlock<'a> {
    pub words: [u32; 4],
    pub opaque: &'a [u8; 80],
}

impl<'a> SaveBlock<'a> {
    fn parse(data: &'a [u8]) -> Option<Self> {
        let opaque = data.get(16..96)?.try_into().ok()?;
        let words = std::array::from_fn(|i| word(data, i * 4));
        Some(Self { words, opaque })
    }
}

// Callers check the enclosing fixed-size record first.
fn word(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
}

/// Consume one length-prefixed UTF-8 field without replacing invalid bytes.
pub(crate) fn take_string<'a>(input: &mut &'a [u8]) -> Option<&'a str> {
    let (size, rest) = input.split_first_chunk::<2>()?;
    let (bytes, tail) = rest.split_at_checked(u16::from_le_bytes(*size) as usize)?;
    let value = std::str::from_utf8(bytes).ok()?;
    *input = tail;
    Some(value)
}

impl SaveFile {
    /// Six leading words, including the four also visible in header_block.
    pub fn header_words(&self) -> Option<[u32; 6]> {
        let header = self.header.get(..HEADER_LEN)?;
        Some(std::array::from_fn(|i| word(header, i * 4)))
    }

    pub fn header_block(&self) -> Option<SaveBlock<'_>> {
        SaveBlock::parse(self.header.get(8..)?)
    }

    /// Parse a decrypted `IceAgeMap` buffer.
    pub fn parse(data: &[u8]) -> Option<Self> {
        let (header, records) = data.split_at_checked(HEADER_LEN)?;
        let mut records = records.strip_suffix(&[0; 7])?;
        let mut objects = Vec::new();
        while !records.is_empty() {
            let name = take_string(&mut records)?;
            if !(1..=64).contains(&name.len()) {
                return None;
            }
            let (pay, tail) = records.split_first_chunk::<PAYLOAD_LEN>()?;
            objects.push(SaveObject {
                name: name.to_owned(),
                x: i16::from_le_bytes([pay[0], pay[1]]),
                y: i16::from_le_bytes([pay[2], pay[3]]),
                raw: pay[4..].try_into().ok()?,
            });
            records = tail;
        }
        Some(Self {
            header: header.to_vec(),
            objects,
        })
    }

    /// Check externally constructed records before serializing.
    pub fn try_encode(&self) -> Option<Vec<u8>> {
        if self.header.len() != HEADER_LEN
            || self
                .objects
                .iter()
                .any(|o| !(1..=64).contains(&o.name.len()))
        {
            return None;
        }
        Some(self.encode())
    }

    /// Decode the original XTEA-encrypted file.
    pub fn decode(data: &[u8]) -> Option<Self> {
        Self::parse(&xor32::decode(data))
    }

    /// Serialize to the plaintext buffer (records + 7-zero terminator).
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.header);
        for o in &self.objects {
            out.extend_from_slice(&(o.name.len() as u16).to_le_bytes());
            out.extend_from_slice(o.name.as_bytes());
            out.extend_from_slice(&o.x.to_le_bytes());
            out.extend_from_slice(&o.y.to_le_bytes());
            out.extend_from_slice(&o.raw);
        }
        out.extend_from_slice(&[0u8; 7]);
        out
    }

    /// Serialize and XTEA-encrypt to the original on-disk format.
    pub fn encode_encrypted(&self) -> Vec<u8> {
        xor32::encode(&self.encode())
    }

    pub fn find(&self, name: &str) -> Option<&SaveObject> {
        self.objects.iter().find(|o| o.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_synthetic_save() {
        let mut header = vec![0u8; HEADER_LEN];
        header[8] = 10;
        let mut raw = [0u8; 18];
        raw[7..15].copy_from_slice(&1_797_006_009_060u64.to_le_bytes());
        let f = SaveFile {
            header,
            objects: vec![
                SaveObject { name: "env_road".into(), x: 0, y: 6, raw: [0u8; 18] },
                SaveObject { name: "ani_sloth".into(), x: 4, y: 7, raw },
            ],
        };
        let bytes = f.encode();
        assert_eq!(bytes.len(), HEADER_LEN + (2 + 8 + 22) + (2 + 9 + 22) + 7);
        let back = SaveFile::parse(&bytes).unwrap();
        assert_eq!(back, f);
        assert_eq!(back.objects[1].timestamp_ms(), 1_797_006_009_060);
    }

    #[test]
    fn encrypted_roundtrip() {
        let f = SaveFile { header: vec![7u8; HEADER_LEN], objects: vec![] };
        let enc = f.encode_encrypted();
        assert_ne!(&enc[..HEADER_LEN], &f.header[..]);
        assert_eq!(SaveFile::decode(&enc).unwrap(), f);
    }

    #[test]
    fn rejects_garbage() {
        assert!(SaveFile::parse(&[0u8; 10]).is_none());
        let mut d = vec![0u8; HEADER_LEN + 8];
        d[HEADER_LEN] = 200; // name too long
        assert!(SaveFile::parse(&d).is_none());
    }
}

/// Player profile stored in `IceAgePlayerVO` (decrypted).
///
/// Provenance: emulator capture `/tmp/cap2/.../IceAgePlayerVO`
/// (1 176 bytes, XTEA-encrypted) and `research/11-save-format.md`.
/// Historical labels only. In particular, XP at offset 12 is unconfirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerProfile {
    pub name: String,
    pub level: u32,
    pub xp: u32,
    pub acorns: u32,
}

/// Additional observations specific to the cap1/cap2 layout. Time units
/// are probable, and the repeated pair may be historical rather than live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerFields<'a> {
    pub prefix: [u32; 5],
    pub block: SaveBlock<'a>,
    pub timestamp_ms: u64,
    pub pair_649: [u32; 2],
    pub elapsed_ms: u32,
}

/// Read only the observed layout. Variable-length strings can shift offsets.
/// Use parse_player for other profiles.
pub fn player_fields(data: &[u8]) -> Option<PlayerFields<'_>> {
    if data.len() != 1176 || &data[37..45] != b"\x06\x00Player" {
        return None;
    }
    for (offset, len) in [(61, 6u16), (486, 10), (533, 7), (542, 7), (1100, 9)] {
        if data[offset..offset + 2] != len.to_le_bytes() {
            return None;
        }
    }
    Some(PlayerFields {
        prefix: std::array::from_fn(|i| word(data, 4 * i)),
        block: SaveBlock::parse(&data[239..335])?,
        timestamp_ms: u64::from_le_bytes(data[375..383].try_into().ok()?),
        pair_649: [word(data, 649), word(data, 653)],
        elapsed_ms: word(data, 1085),
    })
}

/// Six candidate time values from decrypted IceAgeDTData (cap1/cap2).
pub fn dt_words(data: &[u8]) -> Option<[u64; 6]> {
    if data.len() != 56 {
        return None;
    }
    Some(std::array::from_fn(|i| {
        let start = 2 + i * 8;
        u64::from_le_bytes(data[start..start + 8].try_into().unwrap())
    }))
}

/// IceAgePlayerVO v38, 00834e44 → 007842b4, inverse 00785630.
/// See research/243. Parse the variable strings instead of scanning for a tag.
fn village_field(data: &[u8]) -> Option<(usize, &str)> {
    if data.len() % 8 != 0 || data.get(..2)? != 38u16.to_le_bytes() {
        return None;
    }
    let mut rest = &data[2..];
    take_string(&mut rest)?;
    rest = rest.get(5 * 4 + 1 + 3 * 4..)?;
    if take_string(&mut rest)? != "Player" {
        return None;
    }
    rest = rest.get(2 * 4 + 8..)?;
    let offset = data.len() - rest.len();
    let name = take_string(&mut rest)?;
    // +352, reserved word, +2a4, +2b0 and count immediately follow.
    rest.get(..1 + 4 * 4)?;
    Some((offset, name))
}

/// Village name in the decrypted local profile. Empty means localized default.
pub fn village_name(data: &[u8]) -> Option<&str> {
    Some(village_field(data)?.1)
}

/// Preserve every other field and pad the resulting stream (004b7418).
pub fn patch_village_name(data: &[u8], name: &str) -> Option<Vec<u8>> {
    let (offset, old) = village_field(data)?;
    let len = u16::try_from(name.len()).ok()?;
    let mut out = data[..offset].to_vec();
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(name.as_bytes());
    out.extend_from_slice(&data[offset + 2 + old.len()..]);
    out.resize(out.len().next_multiple_of(8), 0);
    Some(out)
}

/// Parse a decrypted `IceAgePlayerVO` buffer.
pub fn parse_player(data: &[u8]) -> Option<PlayerProfile> {
    if data.len() < 0x30 {
        return None;
    }
    let level = u32::from_le_bytes(data[4..8].try_into().ok()?);
    let xp = u32::from_le_bytes(data[12..16].try_into().ok()?);
    let acorns = u32::from_le_bytes(data[16..20].try_into().ok()?);
    // Find the length-prefixed strings "Player" then the player name.
    let mut name = None;
    let mut p = 0usize;
    while p + 2 <= data.len() {
        let len = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
        let start = p + 2;
        if len >= 1 && len <= 32 && start + len <= data.len() {
            if let Ok(s) = std::str::from_utf8(&data[start..start + len]) {
                if s.bytes().all(|b| b.is_ascii_graphic() || b == b' ') {
                    if s == "Player" {
                        // Skip the fixed 16-byte padding after "Player" (4 zeros,
                        // u32 -1, 8 zeros), then u16 len + name.
                        let q = start + len + 16;
                        if q + 2 <= data.len() {
                            let nlen = u16::from_le_bytes([data[q], data[q + 1]]) as usize;
                            if nlen > 0 && nlen <= 32 && q + 2 + nlen <= data.len() {
                                if let Ok(nm) = std::str::from_utf8(&data[q + 2..q + 2 + nlen]) {
                                    name = Some(nm.to_string());
                                }
                            }
                        }
                        break;
                    }
                    p = start + len;
                    continue;
                }
            }
        }
        p += 1;
    }
    Some(PlayerProfile {
        name: name.unwrap_or_default(),
        level,
        xp,
        acorns,
    })
}

/// Patch level/XP/acorns inside a decrypted `IceAgePlayerVO` buffer, keeping
/// the rest of the file untouched (name, date, other opaque fields).
pub fn patch_player(data: &[u8], level: u32, xp: u32, acorns: u32) -> Vec<u8> {
    let mut out = data.to_vec();
    if out.len() >= 20 {
        out[4..8].copy_from_slice(&level.to_le_bytes());
        out[12..16].copy_from_slice(&xp.to_le_bytes());
        out[16..20].copy_from_slice(&acorns.to_le_bytes());
    }
    out
}

/// One quest entry from `IceAgeQuestStatuses` (decrypted).
///
/// Provenance: emulator capture `/tmp/cap2/.../IceAgeQuestStatuses`
/// (176 bytes). Layout: u16 len + `"QuestStatus-Version:2.2.0"`, u32 count,
/// then per quest: u16 len + id, 35 bytes of state (u32 status at offset 0,
/// flags, ... , unix-ms timestamp at offset 27..35).
/// Confidence: medium for the flags/timestamp meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestStatus {
    pub name: String,
    /// First u32 of the state block (`1` on Breeding1 in the capture).
    pub state: u32,
    /// u32 at state offset 12 (`1` on Breeding1 in the capture).
    pub flag: u32,
    /// Unix timestamp in ms at state offset 27..35 (`0` if absent).
    pub timestamp_ms: u64,
    /// Raw 35-byte state block kept verbatim for a 1:1 round-trip.
    pub raw: [u8; 35],
}

impl QuestStatus {
    /// Build a status with a fresh raw block (state/flag/timestamp set).
    pub fn new(name: impl Into<String>, state: u32, flag: u32, timestamp_ms: u64) -> Self {
        let mut raw = [0u8; 35];
        raw[0..4].copy_from_slice(&state.to_le_bytes());
        raw[12..16].copy_from_slice(&flag.to_le_bytes());
        raw[27..35].copy_from_slice(&timestamp_ms.to_le_bytes());
        Self { name: name.into(), state, flag, timestamp_ms, raw }
    }

    pub fn set_state(&mut self, state: u32, timestamp_ms: u64) {
        self.state = state;
        self.timestamp_ms = timestamp_ms;
        self.raw[0..4].copy_from_slice(&state.to_le_bytes());
        self.raw[27..35].copy_from_slice(&timestamp_ms.to_le_bytes());
    }
}

/// Version header used by the original `IceAgeQuestStatuses` file.
pub const QUEST_STATUS_VERSION: &str = "QuestStatus-Version:2.2.0";

/// Parse a decrypted `IceAgeQuestStatuses` buffer.
pub fn parse_quests(data: &[u8]) -> Option<Vec<QuestStatus>> {
    let mut records = data;
    if take_string(&mut records)? != QUEST_STATUS_VERSION {
        return None;
    }
    let (count, mut records) = records.split_first_chunk::<4>()?;
    let count = u32::from_le_bytes(*count) as usize;
    if count > records.len() / (2 + 1 + 35) {
        return None;
    }
    let mut out = Vec::new();
    for _ in 0..count {
        let name = take_string(&mut records)?;
        if name.is_empty() {
            return None;
        }
        let (raw, tail) = records.split_first_chunk::<35>()?;
        out.push(QuestStatus {
            name: name.to_owned(),
            state: word(raw, 0),
            flag: word(raw, 12),
            timestamp_ms: u64::from_le_bytes(raw[27..].try_into().ok()?),
            raw: *raw,
        });
        records = tail;
    }
    records.is_empty().then_some(out)
}

/// Reject length truncation and edits that would be lost by writing raw state.
pub fn try_encode_quests(quests: &[QuestStatus]) -> Option<Vec<u8>> {
    u32::try_from(quests.len()).ok()?;
    for q in quests {
        if q.name.is_empty()
            || q.name.len() > u16::MAX as usize
            || q.state != word(&q.raw, 0)
            || q.flag != word(&q.raw, 12)
            || q.raw[27..] != q.timestamp_ms.to_le_bytes()
        {
            return None;
        }
    }
    Some(encode_quests(quests))
}

/// Serialize `IceAgeQuestStatuses` (plaintext, before XTEA encryption).
/// Round-trips the capture byte-for-byte when statuses are unmodified.
pub fn encode_quests(quests: &[QuestStatus]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(QUEST_STATUS_VERSION.len() as u16).to_le_bytes());
    out.extend_from_slice(QUEST_STATUS_VERSION.as_bytes());
    out.extend_from_slice(&(quests.len() as u32).to_le_bytes());
    for q in quests {
        out.extend_from_slice(&(q.name.len() as u16).to_le_bytes());
        out.extend_from_slice(q.name.as_bytes());
        out.extend_from_slice(&q.raw);
    }
    out
}

#[cfg(test)]
mod quest_tests {
    use super::*;

    #[test]
    fn patches_player_fields() {
        let mut data = vec![0u8; 64];
        let mut base = 0x30u32.to_le_bytes().to_vec();
        base.extend_from_slice(&2u32.to_le_bytes());
        base.extend_from_slice(&6u32.to_le_bytes());
        base.extend_from_slice(&4038u32.to_le_bytes());
        base.extend_from_slice(&20u32.to_le_bytes());
        data[..20].copy_from_slice(&base);
        let patched = patch_player(&data, 3, 9999, 55);
        assert_eq!(u32::from_le_bytes(patched[4..8].try_into().unwrap()), 3);
        assert_eq!(u32::from_le_bytes(patched[12..16].try_into().unwrap()), 9999);
        assert_eq!(u32::from_le_bytes(patched[16..20].try_into().unwrap()), 55);
        assert_eq!(&patched[20..], &data[20..]);
    }

    #[test]
    fn quest_statuses_roundtrip() {
        let q = QuestStatus::new("Breeding1", 1, 1, 1_700_000_000_000);
        let data = encode_quests(&[q.clone()]);
        let parsed = parse_quests(&data).unwrap();
        assert_eq!(parsed, vec![q]);
    }
}
