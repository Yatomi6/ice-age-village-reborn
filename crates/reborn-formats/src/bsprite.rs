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
//! tail (10 B):   01 | u16 width | u16 height | 02 | u32 w*h/2
//! --- pixel data ---
//! [ETC1 colour plane][u32 alpha length][ETC1 alpha plane], each `width * height / 2` bytes
//! ```
//!
//! The legacy metadata prefix includes the first four colour bytes.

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
    /// 0xF7, notamment le ciel de /58 entrée 7 dans iav_data.amz (research/253).
    Gradient { start: u32, end: u32, direction: u8, w: u16, h: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FModule {
    /// Low byte of the module reference. Bits 6 and 7 of `flags` become bits
    /// 8 and 9 of the compact index (see `fmodule_index`).
    pub module: u8,
    pub x: i16,
    pub y: i16,
    pub flags: u8,
}

/// Compact FModule reference as read by the client (`research/05`, `research/32`):
/// the low byte is stored in `module` and `flags` bits 6-7 become bits 8-9.
/// Bits 4-5 of `flags` do not participate.
pub fn fmodule_index(fm: &FModule) -> usize {
    usize::from(fm.module) | (usize::from(fm.flags >> 6) << 8)
}

/// Compact AFrame reference, same rule as `fmodule_index`.
pub fn aframe_index(af: &AFrame) -> usize {
    usize::from(af.frame) | (usize::from(af.flags >> 6) << 8)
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
    /// Last word of the legacy prefix (first colour word for two-plane ETC1).
    pub tail_meta: u32,
    /// Raw BMP-style pixel format (`0x4444`, `0x8888`) for the variant where
    /// `BS_SINGLE_IMAGE | BS_MODULE_IMAGES_TC_BMP` are set; `None` for the
    /// ETC1 two-plane layout.
    pub pixel_format: Option<u16>,
    /// Length of the cached metadata prefix, including one colour word for ETC1.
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
                0xF7 => Module::Gradient {
                    start: r.u32()?,
                    end: r.u32()?,
                    direction: r.u8()?,
                    w: r.u16()?,
                    h: r.u16()?,
                },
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
            // The on-disk count occupies two bytes but the client keeps only
            // the low byte (0x78a524, research/32).
            let fmodule_count = if flags & BS_NFM_SHORT != 0 {
                r.u16()? as u8 as u16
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
            // Same low-byte rule for the animation prefix (0x78ad74).
            let aframe_count = if flags & BS_NAF_SHORT != 0 {
                r.u16()? as u8 as u16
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
        // Keep the historical 14-byte metadata prefix for compatibility. Tiny stub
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

/// Return the optional `u32` extra flags after the main flag word.
/// BSprite v5 serializes this field only when `BS_EXTRA_FLAGS` is set.
pub fn parse_bsprite_extra_flags(data: &[u8]) -> Option<u32> {
    if data.len() < 6 || data[0] != 0xdf || data[1] != 0x05 {
        return None;
    }
    let flags = u32::from_le_bytes(data.get(2..6)?.try_into().ok()?);
    if flags & BS_EXTRA_FLAGS == 0 {
        Some(0)
    } else {
        Some(u32::from_le_bytes(data.get(6..10)?.try_into().ok()?))
    }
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
            // research/05: each ETC1 plane has its own little-endian length.
            let plane = width.checked_mul(height)? / 2;
            if plane == 0 || width % 4 != 0 || height % 4 != 0 || header.image_size as usize != plane {
                return None;
            }
            let payload = blob.get(start.checked_sub(4)?..)?;
            let (colour, rest) = payload.split_at_checked(plane)?;
            let (alpha_len, alpha) = rest.split_first_chunk::<4>()?;
            if u32::from_le_bytes(*alpha_len) != header.image_size || alpha.len() != plane {
                return None;
            }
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
    fn gradient_keeps_both_argb_endpoints_and_geometry() {
        let data = [0xdf, 5, 1, 0, 0, 0, 1, 0, 0xf7, 1, 2, 3, 4, 5, 6, 7, 8, 3, 9, 0, 0, 1];
        assert_eq!(parse_bsprite_header(&data).unwrap().modules, [Module::Gradient {
            start: 0x04030201, end: 0x08070605, direction: 3, w: 9, h: 256,
        }]);
        assert!(parse_bsprite_header(&data[..data.len() - 1]).is_none());
    }

    #[test]
    fn etc1_each_plane_has_its_own_length() {
        let mut blob = vec![0xdf, 5, 0, 0, 0, 0, 1, 8, 0, 4, 0, 2];
        blob.extend_from_slice(&16u32.to_le_bytes());
        blob.extend_from_slice(&[0xff, 0, 0, 0, 0, 0, 0, 0]);
        blob.extend_from_slice(&[0, 0xff, 0, 0, 0xff, 0xff, 0, 0]);
        blob.extend_from_slice(&16u32.to_le_bytes());
        blob.extend_from_slice(&[0xff, 0xff, 0xff, 0, 0, 0, 0, 0]);
        blob.extend_from_slice(&[0, 0, 0, 0, 0xff, 0xff, 0, 0]);
        let img = decode_bsprite(&blob).unwrap();
        assert_eq!(&img.rgba[..4], &[255, 2, 2, 255]);
        assert_eq!(&img.rgba[16..20], &[0, 253, 0, 0]);
        assert!(decode_bsprite(&blob[..blob.len() - 1]).is_none());
        blob[32] = 8;
        assert!(decode_bsprite(&blob).is_none());
    }

    #[test]
    fn rejects_non_magic() {
        assert!(parse_bsprite_header(b"not a bsprite").is_none());
    }

    #[test]
    fn reads_extra_flags_only_when_header_bit_is_present() {
        let mut data = vec![0xdf, 0x05];
        data.extend_from_slice(&BS_EXTRA_FLAGS.to_le_bytes());
        data.extend_from_slice(&0x200u32.to_le_bytes());
        assert_eq!(parse_bsprite_extra_flags(&data), Some(0x200));
        data[2..6].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(parse_bsprite_extra_flags(&data), Some(0));
        assert_eq!(parse_bsprite_extra_flags(&data[..6]), Some(0));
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
        let fm = match img
            .header
            .fmodules
            .get((f.first_fmodule as usize).saturating_add(k))
        {
            Some(fm) => fm,
            None => continue,
        };
        // Bitmap fonts store an advance marker followed by one image. The
        // packed index wraps every 1024 images (research/25-glyph-mapping.md).
        // Elsewhere the compact index includes the flag high bits; byte 255
        // is an ordinary index, not a sentinel (research/05, research/32).
        let packed = fmodule_index(fm);
        let index = if k == 1
            && f.fmodule_count == 2
            && frame_idx >= 2
            && img.header.flags & BS_FM_INDEX_SHORT == 0
            && img.header.modules.len() + 1 == img.header.frames.len()
            && matches!(img.header.modules.first(), Some(Module::Marker { .. }))
            && img
                .header
                .fmodules
                .get(f.first_fmodule as usize)
                .is_some_and(|first| first.module == 0)
            && packed == (frame_idx - 1) % 1024
        {
            frame_idx - 1
        } else {
            packed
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
        let af = img
            .header
            .aframes
            .get((anim.first_aframe as usize).saturating_add(k))?;
        if let Some(r) = compose_frame(img, aframe_index(af)) {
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

#[cfg(test)]
mod index_tests {
    use super::*;

    fn header_bytes(flags: u32) -> Vec<u8> {
        let mut b = vec![0xdf, 0x05];
        b.extend_from_slice(&flags.to_le_bytes());
        b
    }

    fn image_with(modules: Vec<Module>, fmodules: Vec<FModule>, frames: Vec<Frame>) -> BspriteImage {
        BspriteImage {
            width: 2,
            height: 1,
            header_len: 0,
            rgba: vec![200, 0, 0, 255, 0, 0, 200, 255],
            header: BspriteHeader {
                flags: BS_MODULE_IMAGES_TC_BMP,
                modules,
                fmodules,
                rects: vec![],
                frames,
                aframes: vec![],
                anims: vec![],
                width: 2,
                height: 1,
                image_size: 8,
                tail_meta: 0,
                pixel_format: Some(0x8888),
                header_len: 0,
            },
        }
    }

    #[test]
    fn compact_references_keep_high_bits_and_check_bounds() {
        let mut modules = vec![Module::Marker { w: 0, h: 0 }; 1024];
        modules[255] = Module::Image { x: 0, y: 0, w: 1, h: 1 };
        modules[1023] = Module::Image { x: 1, y: 0, w: 1, h: 1 };
        let bounds = Some(Rect { x: 0, y: 0, w: 1, h: 1 });
        let frame = Frame {
            fmodule_count: 1,
            first_fmodule: 0,
            rect_count: 0,
            bounds,
            collision: None,
        };
        let mut img = image_with(
            modules,
            vec![FModule { module: 255, x: 0, y: 0, flags: 0xC0 }],
            vec![frame],
        );
        // 255 with flags 0xC0 is index 1023 (real entry), not a sentinel.
        assert_eq!(fmodule_index(&img.header.fmodules[0]), 1023);
        assert_eq!(compose_frame(&img, 0).unwrap().4, [0, 0, 200, 255]);
        // 255 without high bits is index 255.
        img.header.fmodules[0].flags = 0;
        assert_eq!(fmodule_index(&img.header.fmodules[0]), 255);
        assert_eq!(compose_frame(&img, 0).unwrap().4, [200, 0, 0, 255]);
        // A reference beyond the module list is ignored safely.
        img.header.fmodules[0].module = 255;
        img.header.fmodules[0].flags = 0xC0;
        img.header.modules.truncate(4);
        assert_eq!(compose_frame(&img, 0).unwrap().4, [0, 0, 0, 0]);
        // Empty module list and empty FModule list stay transparent.
        img.header.modules.clear();
        assert_eq!(compose_frame(&img, 0).unwrap().4, [0, 0, 0, 0]);
        let mut no_fmodule = image_with(
            vec![Module::Image { x: 0, y: 0, w: 1, h: 1 }],
            vec![],
            vec![frame],
        );
        assert_eq!(compose_frame(&no_fmodule, 0).unwrap().4, [0, 0, 0, 0]);
        no_fmodule.header.frames[0].fmodule_count = 0;
        assert_eq!(compose_frame(&no_fmodule, 0).unwrap().4, [0, 0, 0, 0]);
    }

    #[test]
    fn anim_compact_frame_reference_uses_high_bits() {
        let mut modules = vec![Module::Marker { w: 0, h: 0 }; 2];
        modules[0] = Module::Image { x: 0, y: 0, w: 1, h: 1 };
        modules[1] = Module::Image { x: 1, y: 0, w: 1, h: 1 };
        let bounds = Some(Rect { x: 0, y: 0, w: 1, h: 1 });
        let frame = Frame {
            fmodule_count: 1,
            first_fmodule: 0,
            rect_count: 0,
            bounds,
            collision: None,
        };
        let mut frames = vec![frame; 256];
        frames.push(frame);
        let mut img = image_with(
            modules,
            vec![FModule { module: 0, x: 0, y: 0, flags: 0 }],
            frames,
        );
        img.header.aframes = vec![AFrame { frame: 255, time: 1, x: 0, y: 0, flags: 0 }];
        img.header.anims = vec![Anim { aframe_count: 1, first_aframe: 0 }];
        assert_eq!(aframe_index(&img.header.aframes[0]), 255);
        assert_eq!(anim_first_frame(&img, 0).unwrap().4, [200, 0, 0, 255]);
        // Complete the 1024-frame high-bit path with an index-bounded table.
        img.header.aframes[0].flags = 0xC0;
        img.header.frames.resize(1024, frame);
        img.header.frames[1023] = frame;
        img.header.fmodules[0].module = 1;
        assert_eq!(aframe_index(&img.header.aframes[0]), 1023);
        assert_eq!(anim_first_frame(&img, 0).unwrap().4, [0, 0, 200, 255]);
        // Out-of-range frame reference yields no composed frame.
        img.header.frames.truncate(4);
        assert!(anim_first_frame(&img, 0).is_none());
    }

    #[test]
    fn parses_low_byte_counts_and_rejects_truncated_sections() {
        let flags = BS_FRAMES | BS_NFM_SHORT | BS_SKIP_FRAME_RC;
        let mut b = header_bytes(flags);
        b.extend_from_slice(&0u16.to_le_bytes()); // tnfm
        b.extend_from_slice(&1u16.to_le_bytes()); // nf
        b.extend_from_slice(&0x0102u16.to_le_bytes()); // count: low byte 2
        b.extend_from_slice(&5u16.to_le_bytes()); // first_fmodule
        let h = parse_bsprite_header(&b).unwrap();
        assert_eq!(h.frames.len(), 1);
        assert_eq!(h.frames[0].fmodule_count, 2);
        assert_eq!(h.frames[0].first_fmodule, 5);
        assert!(parse_bsprite_header(&b[..b.len() - 1]).is_none());

        let flags = BS_ANIMS | BS_NAF_SHORT | BS_NO_AF_START;
        let mut a = header_bytes(flags);
        a.extend_from_slice(&0u16.to_le_bytes()); // tnaf
        a.extend_from_slice(&1u16.to_le_bytes()); // na
        a.extend_from_slice(&0x0203u16.to_le_bytes()); // count: low byte 3
        let h = parse_bsprite_header(&a).unwrap();
        assert_eq!(h.anims[0].aframe_count, 3);
        assert_eq!(h.anims[0].first_aframe, 0);
        assert!(parse_bsprite_header(&a[..a.len() - 1]).is_none());

        let mut m = header_bytes(BS_MODULES);
        m.extend_from_slice(&1u16.to_le_bytes());
        m.push(0x00); // Image module, truncated after tag
        m.extend_from_slice(&[0, 0]);
        assert!(parse_bsprite_header(&m).is_none());

        let flags = BS_SINGLE_IMAGE | BS_MODULE_IMAGES_TC_BMP;
        let mut s = header_bytes(flags);
        s.extend_from_slice(&0x4444u16.to_le_bytes());
        s.extend_from_slice(&0u16.to_le_bytes());
        s.push(1);
        s.extend_from_slice(&1u16.to_le_bytes());
        s.extend_from_slice(&1u16.to_le_bytes());
        assert!(parse_bsprite_header(&s).is_some());
        for cut in 0..s.len() {
            assert!(parse_bsprite_header(&s[..cut]).is_none(), "cut {cut}");
        }
    }
}
