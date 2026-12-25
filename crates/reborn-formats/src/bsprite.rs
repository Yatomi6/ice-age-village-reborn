//! BSPRITE (.bsprite / raw blob) texture container.

use crate::etc1::decode_etc1_rgba;

/// Signature at the start of every BSPRITE blob (`df 05 31 8d 4d 28 00 02`).
pub const MAGIC: [u8; 8] = [0xdf, 0x05, 0x31, 0x8d, 0x4d, 0x28, 0x00, 0x02];

pub struct BspriteImage {
    pub width: usize,
    pub height: usize,
    pub header_len: usize,
    /// RGBA8 pixels, width*height*4 bytes.
    pub rgba: Vec<u8>,
}

/// Parse an entire BSPRITE blob using known dimensions (from the manifest).
///
/// The BSPRITE payload is `[header][colour ETC1 plane][alpha ETC1 plane]`; each
/// plane is `width * height / 2` bytes (8 bytes per 4x4 block).
pub fn decode_bsprite(blob: &[u8], width: usize, height: usize) -> Option<BspriteImage> {
    if !blob.starts_with(&MAGIC) {
        return None;
    }
    let plane = width * height / 2;
    if blob.len() < 2 * plane {
        return None;
    }
    let header_len = blob.len() - 2 * plane;
    let colour = &blob[header_len..header_len + plane];
    let alpha = &blob[header_len + plane..header_len + 2 * plane];
    let rgba = decode_etc1_rgba(colour, alpha, width, height);
    Some(BspriteImage {
        width,
        height,
        header_len,
        rgba,
    })
}

/// Pick the most likely face value for a texture area declared in the header.
/// Mirrors the Python tool's candidate list.
pub const CANDIDATE_SIZES: [usize; 4] = [2048, 1024, 512, 256];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_magic() {
        assert!(decode_bsprite(b"not a bsprite", 256, 256).is_none());
    }
}
