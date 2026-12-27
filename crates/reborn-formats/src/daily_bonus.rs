//! `IceAgeDailyBonus` (decrypted) — observed 64-byte save shape.
//!
//! Provenance: `research/27-saves-fields.md` (two identical emulator captures,
//! 64 bytes; four `u32` at offsets 4, 14, 24 and 34 hold 500, 590, 690, 790).
//! The meaning of the other bytes and the mapping of the four values to days
//! are **not decoded** (confidence low). This codec keeps the 64 bytes intact
//! so a future decoder can replace the view without losing data. Claim state
//! is persisted by the client in a separate local sidecar, never by inventing
//! fields inside this original file.

use crate::xor32;

/// Observed decrypted file length.
pub const DAILY_BONUS_LEN: usize = 64;
/// Offsets of the four observed `u32` reward-like values.
pub const OBSERVED_REWARD_OFFSETS: [usize; 4] = [4, 14, 24, 34];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyBonusFile {
    raw: [u8; DAILY_BONUS_LEN],
}

impl DailyBonusFile {
    /// Parse a decrypted `IceAgeDailyBonus` buffer (exact observed length).
    pub fn parse(data: &[u8]) -> Option<Self> {
        let raw: [u8; DAILY_BONUS_LEN] = data.try_into().ok()?;
        Some(Self { raw })
    }

    /// Decode the XTEA-encrypted file from disk.
    pub fn decode_encrypted(data: &[u8]) -> Option<Self> {
        Self::parse(&xor32::decode(data))
    }

    /// Plaintext bytes (before encryption).
    pub fn encode(&self) -> Vec<u8> {
        self.raw.to_vec()
    }

    /// XTEA-encrypted bytes (original on-disk form).
    pub fn encode_encrypted(&self) -> Vec<u8> {
        xor32::encode(&self.encode())
    }

    /// All 64 bytes, preserved verbatim.
    pub fn raw(&self) -> &[u8; DAILY_BONUS_LEN] {
        &self.raw
    }

    /// The four observed `u32` values. Their day mapping is unconfirmed.
    pub fn observed_rewards(&self) -> [u32; 4] {
        OBSERVED_REWARD_OFFSETS.map(|offset| {
            u32::from_le_bytes(self.raw[offset..offset + 4].try_into().unwrap())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> [u8; DAILY_BONUS_LEN] {
        let mut raw = [0u8; DAILY_BONUS_LEN];
        for (index, offset) in OBSERVED_REWARD_OFFSETS.into_iter().enumerate() {
            raw[offset..offset + 4]
                .copy_from_slice(&[500u32, 590, 690, 790][index].to_le_bytes());
        }
        raw
    }

    #[test]
    fn preserves_observed_bytes_and_rewards() {
        let raw = sample();
        let file = DailyBonusFile::parse(&raw).unwrap();
        assert_eq!(file.raw(), &raw);
        assert_eq!(file.observed_rewards(), [500, 590, 690, 790]);
        assert_eq!(file.encode(), raw.to_vec());
    }

    #[test]
    fn encrypted_roundtrip_matches() {
        let raw = sample();
        let file = DailyBonusFile::parse(&raw).unwrap();
        let enc = file.encode_encrypted();
        assert_ne!(&enc[..DAILY_BONUS_LEN], &raw[..]);
        assert_eq!(DailyBonusFile::decode_encrypted(&enc), Some(file));
    }

    #[test]
    fn rejects_other_lengths() {
        assert!(DailyBonusFile::parse(&[0u8; 10]).is_none());
        assert!(DailyBonusFile::parse(&[0u8; DAILY_BONUS_LEN + 1]).is_none());
    }
}
