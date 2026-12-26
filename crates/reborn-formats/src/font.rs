//! Bitmap font support.
//!
//! The original game fonts are BSPRITE atlases whose frames are glyphs.
//! Frame index maps to codepoint as `frame = codepoint - 30` for printable
//! ASCII (verified 32..126). Non-ASCII accents are mapped to their base
//! letter until the extended ordering is confirmed (see `research/09-fonts.md`).

use crate::bsprite::{compose_frame, decode_bsprite, BspriteImage};

/// Standalone UTF-8 diacritic folding for the ASCII glyphs we can map now.
pub fn fold_char(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => {
            if c.is_uppercase() { 'A' } else { 'a' }
        }
        'ç' | 'Ç' => if c.is_uppercase() { 'C' } else { 'c' },
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => {
            if c.is_uppercase() { 'E' } else { 'e' }
        }
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => {
            if c.is_uppercase() { 'I' } else { 'i' }
        }
        'ñ' | 'Ñ' => if c.is_uppercase() { 'N' } else { 'n' },
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' => {
            if c.is_uppercase() { 'O' } else { 'o' }
        }
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => {
            if c.is_uppercase() { 'U' } else { 'u' }
        }
        'ý' | 'ÿ' | 'Ý' | 'Ÿ' => if c.is_uppercase() { 'Y' } else { 'y' },
        other => other,
    }
}

/// Frame index for a character, if directly mappable.
pub fn glyph_frame(c: char) -> Option<usize> {
    let c = fold_char(c);
    let cp = c as u32;
    if (32..=126).contains(&cp) {
        Some((cp - 30) as usize)
    } else {
        None
    }
}

/// The glyph atlases use the BMP 0x4444 variant with a magenta colour key:
/// the glyph coverage sits in the green channel over a (255, g, 255)
/// background. Convert that to opaque white with coverage as alpha so the
/// glyphs render cleanly (no magenta blocks).
pub fn magenta_key_to_alpha(mut rgba: Vec<u8>) -> Vec<u8> {
    for px in rgba.chunks_exact_mut(4) {
        if px[0] == 255 && px[2] == 255 && px[3] == 255 {
            let coverage = px[1];
            px[0] = 255;
            px[1] = 255;
            px[2] = 255;
            px[3] = coverage;
        }
    }
    rgba
}

/// A loaded bitmap font (one BSPRITE glyph atlas).
pub struct BitmapFont {
    pub img: BspriteImage,
    pub name: String,
}

/// One rendered glyph: RGBA bitmap plus its offset relative to the pen.
pub struct GlyphBitmap {
    pub w: u32,
    pub h: u32,
    pub off_x: i32,
    pub off_y: i32,
    pub rgba: Vec<u8>,
}

impl BitmapFont {
    pub fn load(name: &str, data: &[u8]) -> Option<Self> {
        let img = decode_bsprite(data)?;
        Some(Self { img, name: name.to_string() })
    }

    /// Render a character to RGBA. The glyph baseline is at the bottom of `H`.
    pub fn glyph(&self, c: char) -> Option<GlyphBitmap> {
        let fi = glyph_frame(c)?;
        let (bx, by, w, h, rgba) = compose_frame(&self.img, fi)?;
        let rgba = if self.img.header.pixel_format == Some(0x4444) {
            magenta_key_to_alpha(rgba)
        } else {
            rgba
        };
        Some(GlyphBitmap { w, h, off_x: bx, off_y: by, rgba })
    }

    /// Height of a capital/ascender cell (used for line height).
    pub fn line_height(&self) -> f32 {
        self.img.header.frames.iter()
            .filter_map(|f| f.bounds)
            .take(40)
            .map(|b| b.h as f32)
            .fold(0.0, f32::max)
    }

    /// Approximate horizontal advance for a character.
    pub fn advance(&self, c: char) -> f32 {
        if c == ' ' { return 6.0; }
        match self.glyph(c) {
            Some(g) => g.w as f32 + 2.0,
            None => 6.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magenta_key_becomes_alpha() {
        let src = vec![255, 0, 255, 255, 255, 128, 255, 255, 255, 255, 255, 255];
        let out = magenta_key_to_alpha(src);
        assert_eq!(&out[0..4], &[255, 255, 255, 0]);
        assert_eq!(&out[4..8], &[255, 255, 255, 128]);
        assert_eq!(&out[8..12], &[255, 255, 255, 255]);
    }
}
