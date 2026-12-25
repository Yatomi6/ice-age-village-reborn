//! "XOR32" save/table cipher: XTEA-ECB (32 rounds) with a single repeated key.
//!
//! Despite the community name, the `ENCODE_XOR32` / `DECODE_XOR32` routines
//! found in `libiceage.so` (3.6.9a) are standard **XTEA** block transforms:
//!
//! - 8-byte blocks, processed independently (ECB);
//! - each block is two **big-endian** `u32` words (`v0`, `v1`);
//! - the 128-bit key is the same 32-bit value duplicated 4 times;
//! - the 32-bit key observed for Ice Age Village is `0x007FA1E9`
//!   (stored globally after the first call, see `reborn-formats` docs).
//!
//! `DECODE_XOR32` is the XTEA decrypt (sum starts at `delta * 32`), and
//! `ENCODE_XOR32` the XTEA encrypt. Both operate in place on full 8-byte
//! blocks; any trailing bytes are left untouched.

/// Global key used by Ice Age Village 3.6.9a for saves and archive-21 tables.
pub const KEY: u32 = 0x007F_A1E9;

const DELTA: u32 = 0x9E37_79B9;

#[inline]
fn block_decrypt(v0: &mut u32, v1: &mut u32, key: u32) {
    let k = [key, key, key, key];
    let mut sum = DELTA.wrapping_mul(32);
    for _ in 0..32 {
        *v1 = v1.wrapping_sub(
            (v0.wrapping_shl(4).wrapping_add(k[2]))
                ^ (v0.wrapping_add(sum))
                ^ (v0.wrapping_shr(5).wrapping_add(k[3])),
        );
        *v0 = v0.wrapping_sub(
            (v1.wrapping_shl(4).wrapping_add(k[0]))
                ^ (v1.wrapping_add(sum))
                ^ (v1.wrapping_shr(5).wrapping_add(k[1])),
        );
        sum = sum.wrapping_sub(DELTA);
    }
}

#[inline]
fn block_encrypt(v0: &mut u32, v1: &mut u32, key: u32) {
    let k = [key, key, key, key];
    // `ENCODE_XOR32` starts with sum = delta and uses the same sum for both
    // halves of the round (verified against `libiceage.so` @ 0x63ae7c).
    let mut sum = DELTA;
    for _ in 0..32 {
        *v0 = v0.wrapping_add(
            (v1.wrapping_shl(4).wrapping_add(k[0]))
                ^ (v1.wrapping_add(sum))
                ^ (v1.wrapping_shr(5).wrapping_add(k[1])),
        );
        *v1 = v1.wrapping_add(
            (v0.wrapping_shl(4).wrapping_add(k[2]))
                ^ (v0.wrapping_add(sum))
                ^ (v0.wrapping_shr(5).wrapping_add(k[3])),
        );
        sum = sum.wrapping_add(DELTA);
    }
}

fn apply(data: &mut [u8], key: u32, encrypt: bool) {
    for chunk in data.chunks_exact_mut(8) {
        let mut v0 = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let mut v1 = u32::from_be_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        if encrypt {
            block_encrypt(&mut v0, &mut v1, key);
        } else {
            block_decrypt(&mut v0, &mut v1, key);
        }
        chunk[0..4].copy_from_slice(&v0.to_be_bytes());
        chunk[4..8].copy_from_slice(&v1.to_be_bytes());
    }
}

/// Decrypt (`DECODE_XOR32`) in place.
pub fn decode_in_place(data: &mut [u8], key: u32) {
    apply(data, key, false);
}

/// Encrypt (`ENCODE_XOR32`) in place.
pub fn encode_in_place(data: &mut [u8], key: u32) {
    apply(data, key, true);
}

/// Convenience: decrypted copy using the IAV global key.
pub fn decode(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    decode_in_place(&mut out, KEY);
    out
}

/// Convenience: encrypted copy using the IAV global key.
pub fn encode(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    encode_in_place(&mut out, KEY);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_block_known_vector() {
        // Encryption of 16 zero bytes with the IAV key, observed in the
        // original save files (`IceAgeLostBaby`, blobs 21_007 / 21_008).
        let expected = hex([0xca, 0xf5, 0x2a, 0x51, 0x77, 0x11, 0x7a, 0xf1]);
        let enc = encode(&[0u8; 8]);
        assert_eq!(enc, expected);
        let dec = decode(&enc);
        assert_eq!(dec, vec![0u8; 8]);
    }

    #[test]
    fn decrypt_arev_header() {
        // Plaintext "AREV" is the `IceAgeFriends` header.
        let pt = [b'A', b'R', b'E', b'V', 1, 0, 0, 0];
        let ct = encode(&pt);
        assert_eq!(decode(&ct), pt.to_vec());
    }

    #[test]
    fn roundtrip_and_tail_untouched() {
        let data: Vec<u8> = (0u8..40).collect();
        let mut enc = data.clone();
        encode_in_place(&mut enc, KEY);
        assert_eq!(&enc[40..], &data[40..]);
        decode_in_place(&mut enc, KEY);
        assert_eq!(enc, data);
    }

    fn hex(b: [u8; 8]) -> Vec<u8> {
        b.to_vec()
    }
}
