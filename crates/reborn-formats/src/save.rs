//! Original encrypted save files (`IceAgeMap`) — village object list.
//!
//! Provenance: emulator captures `/tmp/cap1` + `/tmp/cap2`
//! (`IceAgeMap`, 17 680 bytes, XTEA "XOR32" encrypted) and
//! `research/11-save-format.md`. Layout after decryption:
//!
//! ```text
//! offset 0   ... 104   header (104 bytes, kept opaque; fields 0..24 vary
//!                      per save, 24..104 looks like a hashed/stats blob)
//! offset 104 ...       records until a 7-zero-byte terminator:
//!                        u16 name_len + ascii name
//!                        22-byte payload: i16 x, i16 y, 18 opaque bytes
//! ```
//!
//! The 18 opaque bytes hold per-object state (timers, owner, spawn time).
//! A timestamp in unix milliseconds sits at payload offset 11 (see
//! [`SaveObject::timestamp_ms`]), observed on `ani_sloth` and
//! `fun_stonedrawingwall`; the remaining fields are documented as open.
//! Round-tripping keeps the bytes untouched so saves stay 1:1.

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

impl SaveObject {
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

impl SaveFile {
    /// Parse a decrypted `IceAgeMap` buffer.
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < HEADER_LEN {
            return None;
        }
        let header = data[..HEADER_LEN].to_vec();
        let mut p = HEADER_LEN;
        let mut objects = Vec::new();
        while p + 2 <= data.len() {
            let len = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
            if len == 0 {
                break;
            }
            let end = p + 2 + len + PAYLOAD_LEN;
            if len > 64 || end > data.len() {
                return None;
            }
            let name = std::str::from_utf8(&data[p + 2..p + 2 + len]).ok()?.to_string();
            let pay = &data[p + 2 + len..end];
            let x = i16::from_le_bytes([pay[0], pay[1]]);
            let y = i16::from_le_bytes([pay[2], pay[3]]);
            let mut raw = [0u8; 18];
            raw.copy_from_slice(&pay[4..22]);
            objects.push(SaveObject { name, x, y, raw });
            p = end;
        }
        Some(SaveFile { header, objects })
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
/// First ints (little-endian): u32 block length (0x26 = 38), then level
/// (2), an unknown counter (6), XP (4038), acorns (20). The player name is
/// the second length-prefixed ASCII string ("Player" is the first).
/// Confidence: medium — level/XP/acorns inferred from the capture values,
/// still to be confirmed against the live game UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerProfile {
    pub name: String,
    pub level: u32,
    pub xp: u32,
    pub acorns: u32,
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
    let mut p = 0usize;
    if data.len() < 2 {
        return None;
    }
    let vlen = u16::from_le_bytes([data[0], data[1]]) as usize;
    p += 2 + vlen;
    if p + 4 > data.len() {
        return None;
    }
    let count = u32::from_le_bytes(data[p..p + 4].try_into().ok()?) as usize;
    p += 4;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if p + 2 > data.len() {
            break;
        }
        let len = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
        p += 2;
        if len == 0 || p + len + 35 > data.len() {
            break;
        }
        let name = std::str::from_utf8(&data[p..p + len]).ok()?.to_string();
        p += len;
        let st = &data[p..p + 35];
        let state = u32::from_le_bytes(st[0..4].try_into().ok()?);
        let flag = u32::from_le_bytes(st[12..16].try_into().ok()?);
        let timestamp_ms = u64::from_le_bytes(st[27..35].try_into().ok()?);
        let mut raw = [0u8; 35];
        raw.copy_from_slice(st);
        p += 35;
        out.push(QuestStatus { name, state, flag, timestamp_ms, raw });
    }
    Some(out)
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
