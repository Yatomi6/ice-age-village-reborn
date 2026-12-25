//! ETC1 texture decoder (with the Ice Age Village colour-plane quirk).
//!
//! IAV stores a BSPRITE as two ETC1 planes: colour then alpha. The colour plane
//! stores each 8-byte block with its two 32-bit words swapped relative to the
//! ETC1 specification; the alpha plane uses the standard order.

const MODIFIERS: [[i32; 4]; 8] = [
    [2, 8, -2, -8],
    [5, 17, -5, -17],
    [9, 29, -9, -29],
    [13, 42, -13, -42],
    [18, 60, -18, -60],
    [24, 80, -24, -80],
    [33, 106, -33, -106],
    [47, 183, -47, -183],
];

#[inline]
fn clamp(x: i32) -> u8 {
    x.clamp(0, 255) as u8
}

#[inline]
fn c4(v: u32) -> i32 {
    let v = (v & 0xF) as i32;
    (v << 4) | v
}

#[inline]
fn c5(v: u32) -> i32 {
    let v = (v & 0x1F) as i32;
    (v << 3) | (v >> 2)
}

/// Swap the two 32-bit words of every 8-byte block (colour plane quirk).
pub fn swap_block_words(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    for chunk in src.chunks_exact(8) {
        out.extend_from_slice(&chunk[4..8]);
        out.extend_from_slice(&chunk[0..4]);
    }
    out
}

/// Decode an ETC1 stream into RGB bytes (`width * height * 3`).
pub fn decode_etc1_rgb(data: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = vec![0u8; width * height * 3];
    let bw = width / 4;
    let bh = height / 4;
    let nblocks = (data.len() / 8).min(bw * bh);

    for bi in 0..nblocks {
        let by = bi / bw;
        let bx = bi % bw;
        let b = &data[bi * 8..bi * 8 + 8];
        let ctrl = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        let pix = u32::from_be_bytes([b[4], b[5], b[6], b[7]]);

        let flip = ctrl & 1;
        let (c1, c2) = if (ctrl >> 1) & 1 != 0 {
            // differential mode
            let r = (ctrl >> 27) & 31;
            let mut dr = ((ctrl >> 24) & 7) as i32;
            let g = (ctrl >> 19) & 31;
            let mut dg = ((ctrl >> 16) & 7) as i32;
            let bl = (ctrl >> 11) & 31;
            let mut db = ((ctrl >> 8) & 7) as i32;
            if dr > 3 {
                dr -= 8;
            }
            if dg > 3 {
                dg -= 8;
            }
            if db > 3 {
                db -= 8;
            }
            let r2 = (r as i32 + dr).rem_euclid(32) as u32;
            let g2 = (g as i32 + dg).rem_euclid(32) as u32;
            let b2 = (bl as i32 + db).rem_euclid(32) as u32;
            (
                [c5(r), c5(g), c5(bl)],
                [c5(r2), c5(g2), c5(b2)],
            )
        } else {
            // individual mode
            (
                [
                    c4(ctrl >> 28),
                    c4(ctrl >> 20),
                    c4(ctrl >> 12),
                ],
                [
                    c4(ctrl >> 24),
                    c4(ctrl >> 16),
                    c4(ctrl >> 8),
                ],
            )
        };

        let t1 = ((ctrl >> 5) & 7) as usize;
        let t2 = ((ctrl >> 2) & 7) as usize;

        for py in 0..4 {
            for px in 0..4 {
                let left = if flip != 0 { py < 2 } else { px < 2 };
                let (base, table) = if left { (&c1, t1) } else { (&c2, t2) };
                let bit = px * 4 + py;
                let msb = (pix >> (16 + bit)) & 1;
                let lsb = (pix >> bit) & 1;
                let delta = MODIFIERS[table][((msb << 1) | lsb) as usize];
                let o = ((by * 4 + py as usize) * width + bx * 4 + px as usize) * 3;
                out[o] = clamp(base[0] + delta);
                out[o + 1] = clamp(base[1] + delta);
                out[o + 2] = clamp(base[2] + delta);
            }
        }
    }
    out
}

/// Decode a BSPRITE payload (colour ETC1 + alpha ETC1) into RGBA8.
///
/// `colour` and `alpha` are the two ETC1 planes, each `width*height/2` bytes.
/// The colour plane is un-swapped internally.
pub fn decode_etc1_rgba(
    colour: &[u8],
    alpha: &[u8],
    width: usize,
    height: usize,
) -> Vec<u8> {
    let swapped = swap_block_words(colour);
    let rgb = decode_etc1_rgb(&swapped, width, height);
    let a = decode_etc1_rgb(alpha, width, height);
    let mut out = vec![0u8; width * height * 4];
    for i in 0..width * height {
        out[i * 4] = rgb[i * 3];
        out[i * 4 + 1] = rgb[i * 3 + 1];
        out[i * 4 + 2] = rgb[i * 3 + 2];
        out[i * 4 + 3] = a[i * 3];
    }
    out
}
