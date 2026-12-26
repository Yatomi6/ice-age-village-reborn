//! BSprite v5 sprite container (Gameloft / AuroraGT), as used by Ice Age Village.
//!
//! Layout (little-endian), documented in `research/05-bsprite-v5.md`:
//!
//! ```text
//! u16 magic = 0x05DF ("DF 05")
//! u32 flags = 0x284D8D31 (observed on every IAV texture)
//! u16 fixed = 0x0000
//! --- sections, driven by flags ---
//! modules:       u16 nm, then each module (see `Module`)
//! frames:        u16 tnfm, FModules (6 bytes each), frame rects, u16 nf, frames
//! anims:         u16 tnaf, AFrames (7 bytes each), u16 na, anims
//! tail (14 B):   01 | u16 width | u16 height | 02 | u32 w*h/2 | u32 color/meta
//! --- pixel data ---
//! [ETC1 colour plane][ETC1 alpha plane], each `width * height / 2` bytes
//! ```
//!
//! Colour plane dwords are byte-swapped (see `etc1.rs`).

use crate::etc1::decode_etc1_rgba;

/// Signature at the start of every BSPRITE blob (`df 05 31 8d 4d 28 00 02`).
pub const MAGIC: [u8; 8] = [0xdf, 0x05, 0x31, 0x8d, 0x4d, 0x28, 0x00, 0x02];

// Export flags (BSprite v5).
const BS_MODULES: u32 = 1 << 0;
const BS_MODULE_IMAGES_TC_BMP: u32 = 1 << 3;
const BS_MODULES_USAGE: u32 = 1 << 6;
#[allow(dead_code)]
const BS_IMAGE_SIZE_INT: u32 = 1 << 7;
const BS_FRAMES: u32 = 1 << 8;
const BS_FM_OFF_SHORT: u32 = 1 << 10;
const BS_NFM_SHORT: u32 = 1 << 11;
const BS_SKIP_FRAME_RC: u32 = 1 << 12;
const BS_FRAME_COLL_RC: u32 = 1 << 13;
const BS_FM_PALETTE: u32 = 1 << 14;
const BS_FRAME_RECTS: u32 = 1 << 15;
const BS_ANIMS: u32 = 1 << 16;
const BS_EXTRA_FLAGS: u32 = 1 << 22;
const BS_SINGLE_IMAGE: u32 = 1 << 29;
const BS_NO_AF_START: u32 = 1 << 17;
const BS_AF_OFF_SHORT: u32 = 1 << 18;
const BS_NAF_SHORT: u32 = 1 << 19;
const BS_FM_INDEX_SHORT: u32 = 1 << 20;
const BS_AF_INDEX_SHORT: u32 = 1 << 21;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Module {
    /// Bitmap sub-rectangle of the atlas.
    Image { x: i16, y: i16, w: u16, h: u16 },
    /// Filled rectangle primitive.
    FillRect { color: u32, w: u16, h: u16 },
    /// Outline rectangle primitive.
    Rect { color: u32, w: u16, h: u16 },
    /// Invisible module marker.
    Marker { w: u16, h: u16 },
    /// Triangle primitive (MD_TRIANGLE / MD_FILL_TRIANGLE).
    Triangle { fill: bool, color: u32, p2: (i16, i16), p3: (i16, i16) },
    /// MD_5_BYTES module (0xF7, rare: only 26_002 in IAV).
    FiveBytes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FModule {
    /// Module index. `255` with `flags == 0xC0`/`0xC1` is a sentinel (hyper frame
    /// / placeholder) whose exact meaning is still to be confirmed.
    pub module: u8,
    pub x: i16,
    pub y: i16,
    pub flags: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i16,
    pub y: i16,
    pub w: u16,
    pub h: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    pub fmodule_count: u16,
    pub first_fmodule: u16,
    pub rect_count: u8,
    /// Bound rect (present because `BS_SKIP_FRAME_RC` is clear).
    pub bounds: Option<Rect>,
    pub collision: Option<Rect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AFrame {
    pub frame: u8,
    pub time: u8,
    pub x: i16,
    pub y: i16,
    pub flags: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anim {
    pub aframe_count: u16,
    pub first_aframe: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BspriteHeader {
    pub flags: u32,
    pub modules: Vec<Module>,
    pub fmodules: Vec<FModule>,
    pub rects: Vec<Rect>,
    pub frames: Vec<Frame>,
    pub aframes: Vec<AFrame>,
    pub anims: Vec<Anim>,
    pub width: u16,
    pub height: u16,
    /// Byte size of one ETC1 plane (`width * height / 2`).
    pub image_size: u32,
    /// Last 4 tail bytes (transparency/colour metadata, semantics TBD).
    pub tail_meta: u32,
    /// Raw BMP-style pixel format (`0x4444`, `0x8888`) for the variant where
    /// `BS_SINGLE_IMAGE | BS_MODULE_IMAGES_TC_BMP` are set; `None` for the
    /// ETC1 two-plane layout.
    pub pixel_format: Option<u16>,
    /// Offset where pixel data starts.
    pub header_len: usize,
}

pub struct BspriteImage {
    pub width: usize,
    pub height: usize,
    pub header_len: usize,
    /// RGBA8 pixels, width*height*4 bytes.
    pub rgba: Vec<u8>,
    pub header: BspriteHeader,
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    fn u8(&mut self) -> Option<u8> {
        let v = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(v)
    }
    fn u16(&mut self) -> Option<u16> {
        let b = self.data.get(self.pos..self.pos + 2)?;
        self.pos += 2;
        Some(u16::from_le_bytes([b[0], b[1]]))
    }
    fn i16(&mut self) -> Option<i16> {
        self.u16().map(|v| v as i16)
    }
    fn u32(&mut self) -> Option<u32> {
        let b = self.data.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn skip(&mut self, n: usize) -> Option<()> {
        if self.data.len() < self.pos + n {
            return None;
        }
        self.pos += n;
        Some(())
    }
}

fn rect(r: &mut Reader) -> Option<Rect> {
    Some(Rect {
        x: r.i16()?,
        y: r.i16()?,
        w: r.u16()?,
        h: r.u16()?,
    })
}

/// Parse the BSprite v5 header of a texture blob.
pub fn parse_bsprite_header(data: &[u8]) -> Option<BspriteHeader> {
    if data.len() < 6 || data[0] != 0xdf || data[1] != 0x05 {
        return None;
    }
    let mut r = Reader::new(data);
    r.pos = 2; // skip magic
    let flags = r.u32()?;
    // BS_EXTRA_FLAGS (bit 22) adds one extra u32 after the flag word.
    if flags & BS_EXTRA_FLAGS != 0 {
        r.skip(4)?;
    }

    let mut modules = Vec::new();
    if flags & BS_MODULES != 0 {
        let nm = r.u16()? as usize;
        modules.reserve(nm);
        for _ in 0..nm {
            let tag = r.u8()?;
            let m = match tag {
                0x00 => Module::Image {
                    x: r.i16()?,
                    y: r.i16()?,
                    w: r.u16()?,
                    h: r.u16()?,
                },
                0xFF => Module::Rect {
                    color: r.u32()?,
                    w: r.u16()?,
                    h: r.u16()?,
                },
                0xFE => Module::FillRect {
                    color: r.u32()?,
                    w: r.u16()?,
                    h: r.u16()?,
                },
                0xFD => Module::Marker {
                    w: r.u16()?,
                    h: r.u16()?,
                },
                0xFA | 0xF9 => Module::Triangle {
                    fill: tag == 0xF9,
                    color: r.u32()?,
                    p2: (r.i16()?, r.i16()?),
                    p3: (r.i16()?, r.i16()?),
                },
                0xF7 => {
                    r.skip(13)?;
                    Module::FiveBytes
                }
                _ => return None,
            };
            modules.push(m);
        }
    }
    if flags & BS_MODULES_USAGE != 0 {
        r.skip(modules.len())?;
    }

    let mut fmodules = Vec::new();
    let mut rects = Vec::new();
    let mut frames = Vec::new();
    if flags & BS_FRAMES != 0 {
        let tnfm = r.u16()? as usize;
        fmodules.reserve(tnfm);
        for _ in 0..tnfm {
            let module = if flags & BS_FM_INDEX_SHORT != 0 {
                r.u16()? as u8
            } else {
                r.u8()?
            };
            let (x, y) = if flags & BS_FM_OFF_SHORT != 0 {
                (r.i16()?, r.i16()?)
            } else {
                (r.u8()? as i16, r.u8()? as i16)
            };
            if flags & BS_FM_PALETTE != 0 {
                r.skip(1)?;
            }
            let fl = r.u8()?;
            fmodules.push(FModule {
                module,
                x,
                y,
                flags: fl,
            });
        }
        if flags & BS_FRAME_RECTS != 0 {
            let n = r.u16()? as usize;
            rects.reserve(n);
            for _ in 0..n {
                rects.push(rect(&mut r)?);
            }
        }
        let nf = r.u16()? as usize;
        frames.reserve(nf);
        for _ in 0..nf {
            let fmodule_count = if flags & BS_NFM_SHORT != 0 {
                r.u16()?
            } else {
                r.u8()? as u16
            };
            let first_fmodule = if flags & BS_NO_AF_START == 0 {
                r.u16()?
            } else {
                0
            };
            let rect_count = if flags & BS_FRAME_RECTS != 0 {
                r.u8()?
            } else {
                0
            };
            frames.push(Frame {
                fmodule_count,
                first_fmodule,
                rect_count,
                bounds: None,
                collision: None,
            });
        }
        if flags & BS_SKIP_FRAME_RC == 0 {
            for f in &mut frames {
                f.bounds = Some(rect(&mut r)?);
            }
        }
        if flags & BS_FRAME_COLL_RC != 0 {
            for f in &mut frames {
                f.collision = Some(rect(&mut r)?);
            }
        }
    }

    let mut aframes = Vec::new();
    let mut anims = Vec::new();
    if flags & BS_ANIMS != 0 {
        let tnaf = r.u16()? as usize;
        aframes.reserve(tnaf);
        for _ in 0..tnaf {
            let frame = if flags & BS_AF_INDEX_SHORT != 0 {
                r.u16()? as u8
            } else {
                r.u8()?
            };
            let time = r.u8()?;
            let (x, y) = if flags & BS_AF_OFF_SHORT != 0 {
                (r.i16()?, r.i16()?)
            } else {
                (r.u8()? as i16, r.u8()? as i16)
            };
            let fl = r.u8()?;
            aframes.push(AFrame {
                frame,
                time,
                x,
                y,
                flags: fl,
            });
        }
        let na = r.u16()? as usize;
        anims.reserve(na);
        for _ in 0..na {
            let aframe_count = if flags & BS_NAF_SHORT != 0 {
                r.u16()?
            } else {
                r.u8()? as u16
            };
            let first_aframe = if flags & BS_NO_AF_START == 0 {
                r.u16()?
            } else {
                0
            };
            anims.push(Anim {
                aframe_count,
                first_aframe,
            });
        }
    }

    let mut width = 0u16;
    let mut height = 0u16;
    let mut image_size = 0u32;
    let mut tail_meta = 0u32;
    let mut pixel_format = None;

    if flags & BS_SINGLE_IMAGE != 0 && flags & BS_MODULE_IMAGES_TC_BMP != 0 {
        // BMP-style single image: pixel format, data format, image count,
        // then width/height of the one image.
        let fmt = r.u16()?;
        pixel_format = Some(fmt);
        let _data_fmt = r.u16()?;
        let ni = r.u8()?;
        if ni == 0 {
            return None;
        }
        // Only the first image's dimensions are exposed for now.
        width = r.u16()?;
        height = r.u16()?;
        image_size = width as u32 * height as u32 * if fmt == 0x8888 { 4 } else { 2 };
    } else if r.pos + 14 <= data.len() {
        // Fixed 14-byte tail describing the single ETC1 image. A few tiny stub
        // textures (4x4 placeholders, 66 bytes) stop right after the anims section.
        let _marker1 = r.u8()?;
        width = r.u16()?;
        height = r.u16()?;
        let _fmt = r.u8()?;
        image_size = r.u32()?;
        tail_meta = r.u32()?;
    }
    let header_len = r.pos;

    Some(BspriteHeader {
        flags,
        modules,
        fmodules,
        rects,
        frames,
        aframes,
        anims,
        width,
        height,
        image_size,
        tail_meta,
        pixel_format,
        header_len,
    })
}

/// Decode a full BSPRITE blob: header + ETC1 colour/alpha planes.
pub fn decode_bsprite(blob: &[u8]) -> Option<BspriteImage> {
    let header = parse_bsprite_header(blob)?;
    let width = header.width as usize;
    let height = header.height as usize;
    let start = header.header_len;
    let rgba = match header.pixel_format {
        Some(0x8888) => {
            let n = width * height * 4;
            if n == 0 || blob.len() < start + n {
                return None;
            }
            // Stored as ARGB bytes (per the v5 spec "ARGB data"): reorder to RGBA.
            let mut out = Vec::with_capacity(n);
            for px in blob[start..start + n].chunks_exact(4) {
                out.extend_from_slice(&[px[1], px[2], px[3], px[0]]);
            }
            out
        }
        Some(0x4444) => {
            let n = width * height * 2;
            if n == 0 || blob.len() < start + n {
                return None;
            }
            // 16-bit ARGB4444 words: A R G B nibbles, little-endian words.
            let mut out = Vec::with_capacity(width * height * 4);
            for px in blob[start..start + n].chunks_exact(2) {
                let v = u16::from_le_bytes([px[0], px[1]]);
                let a = ((v >> 12) & 0xf) * 17;
                let r = ((v >> 8) & 0xf) * 17;
                let g = ((v >> 4) & 0xf) * 17;
                let b = (v & 0xf) * 17;
                out.extend_from_slice(&[r as u8, g as u8, b as u8, a as u8]);
            }
            out
        }
        Some(_) => return None,
        None => {
            let plane = width * height / 2;
            if plane == 0 || blob.len() < start + 2 * plane {
                return None;
            }
            let colour = &blob[start..start + plane];
            let alpha = &blob[start + plane..start + 2 * plane];
            decode_etc1_rgba(colour, alpha, width, height)
        }
    };
    Some(BspriteImage {
        width,
        height,
        header_len: header.header_len,
        rgba,
        header,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_magic() {
        assert!(parse_bsprite_header(b"not a bsprite").is_none());
    }

    #[test]
    fn rejects_truncated_header() {
        let mut b = MAGIC.to_vec();
        b.extend_from_slice(&[0u8; 4]);
        assert!(parse_bsprite_header(&b).is_none());
    }
}

/// Compose a frame from its modules into a cropped RGBA buffer.
/// Returns `(bounds_x, bounds_y, width, height, rgba)` or `None` when the frame
/// is empty / has no bounds.
pub fn compose_frame(img: &BspriteImage, frame_idx: usize) -> Option<(i32, i32, u32, u32, Vec<u8>)> {
    let f = img.header.frames.get(frame_idx)?;
    let bounds = f.bounds?;
    let (bx, by, bw, bh) = (bounds.x as i32, bounds.y as i32, bounds.w as i32, bounds.h as i32);
    if bw <= 0 || bh <= 0 {
        return None;
    }
    let mut out = vec![0u8; (bw as usize) * (bh as usize) * 4];
    for k in 0..f.fmodule_count as usize {
        let fm = match img.header.fmodules.get(f.first_fmodule as usize + k) {
            Some(fm) => fm,
            None => continue,
        };
        // Bitmap fonts store an advance marker followed by one image. The
        // packed index wraps every 1024 images (research/25-glyph-mapping.md).
        let packed = usize::from(fm.module) | (usize::from(fm.flags >> 6) << 8);
        let index = if k == 1
            && f.fmodule_count == 2
            && frame_idx >= 2
            && img.header.flags & BS_FM_INDEX_SHORT == 0
            && img.header.modules.len() + 1 == img.header.frames.len()
            && matches!(img.header.modules.first(), Some(Module::Marker { .. }))
            && img.header.fmodules[usize::from(f.first_fmodule)].module == 0
            && packed == (frame_idx - 1) % 1024
        {
            frame_idx - 1
        } else if fm.module == 255 {
            continue;
        } else {
            usize::from(fm.module)
        };
        if let Some(Module::Image { x, y, w, h }) = img.header.modules.get(index) {
            for row in 0..*h as i32 {
                for col in 0..*w as i32 {
                    let sx = *x as i32 + col;
                    let sy = *y as i32 + row;
                    if sx < 0 || sy < 0 || sx >= img.width as i32 || sy >= img.height as i32 {
                        continue;
                    }
                    let dx = fm.x as i32 + col - bx;
                    let dy = fm.y as i32 + row - by;
                    if dx < 0 || dy < 0 || dx >= bw || dy >= bh {
                        continue;
                    }
                    let s = ((sy * img.width as i32 + sx) * 4) as usize;
                    let d = ((dy * bw + dx) * 4) as usize;
                    if img.rgba[s + 3] == 0 {
                        continue;
                    }
                    out[d..d + 4].copy_from_slice(&img.rgba[s..s + 4]);
                }
            }
        }
    }
    Some((bx, by, bw as u32, bh as u32, out))
}

/// Compose the first visible frame of an animation.
pub fn anim_first_frame(img: &BspriteImage, anim_idx: usize) -> Option<(i32, i32, u32, u32, Vec<u8>)> {
    let anim = img.header.anims.get(anim_idx)?;
    for k in 0..anim.aframe_count as usize {
        let af = img.header.aframes.get(anim.first_aframe as usize + k)?;
        if let Some(r) = compose_frame(img, af.frame as usize) {
            return Some(r);
        }
    }
    None
}

#[cfg(test)]
mod glyph_tests {
    use super::*;

    #[test]
    fn glyph_images_survive_packed_index_wrap() {
        let marker = Module::Marker { w: 0, h: 0 };
        let advance = FModule { module: 0, x: 0, y: 0, flags: 0 };
        let frame = Frame {
            fmodule_count: 2, first_fmodule: 0, rect_count: 0,
            bounds: Some(Rect { x: 0, y: 0, w: 1, h: 1 }), collision: None,
        };
        let mut img = BspriteImage {
            width: 1, height: 1, header_len: 0, rgba: vec![1, 2, 3, 255],
            header: BspriteHeader {
                flags: BS_MODULE_IMAGES_TC_BMP, modules: vec![marker; 2050],
                fmodules: vec![advance; 2], frames: vec![frame; 2051],
                rects: vec![], aframes: vec![], anims: vec![], width: 1, height: 1,
                image_size: 4, tail_meta: 0, pixel_format: None, header_len: 0,
            },
        };
        for index in [255, 256, 1023, 1024, 2049] {
            img.header.modules[index] = Module::Image { x: 0, y: 0, w: 1, h: 1 };
            img.header.fmodules[1].module = index as u8;
            img.header.fmodules[1].flags = ((index >> 8) as u8) << 6;
            assert_eq!(compose_frame(&img, index + 1).unwrap().4, img.rgba);
        }
        // Unrelated frame with a different packed reference stays untouched.
        assert_eq!(compose_frame(&img, 1025).unwrap().4, [0; 4]);
    }
}
