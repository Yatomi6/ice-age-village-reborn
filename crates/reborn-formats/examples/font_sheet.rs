//! Render a labeled contact sheet of every glyph frame of a font atlas.
//! Usage: font_sheet <blob> <out.png> [start] [count] [cols]
use reborn_formats::bsprite::{compose_frame, decode_bsprite};
use std::fs;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = fs::read(&a[1]).unwrap();
    let img = decode_bsprite(&d).unwrap();
    let out = &a[2];
    let start: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
    let total = img.header.frames.len();
    let count: usize = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(total - start);
    let cols: usize = a.get(5).and_then(|s| s.parse().ok()).unwrap_or(10);
    let cw = 150i32;
    let ch = 90i32;
    let rows = (count + cols - 1) / cols;
    let (w, h) = (cols as i32 * cw, rows as i32 * ch);
    let mut canvas = vec![0u8; (w * h * 4) as usize];
    for i in (0..canvas.len()).step_by(4) {
        canvas[i] = 24;
        canvas[i + 1] = 26;
        canvas[i + 2] = 32;
        canvas[i + 3] = 255;
    }
    // Draw a glyph frame scaled 2x.
    let mut put = |canvas: &mut [u8], fi: usize, x0: i32, y0: i32| {
        if let Some((bx, by, gw, gh, rgba)) = compose_frame(&img, fi) {
            for y in 0..gh as i32 {
                for x in 0..gw as i32 {
                    let s = ((y as usize) * gw as usize + x as usize) * 4;
                    if rgba[s + 3] == 0 {
                        continue;
                    }
                    for sy in 0..2 {
                        for sx in 0..2 {
                            let dx = x0 + x * 2 + sx;
                            let dy = y0 + y * 2 + sy;
                            if dx < 0 || dy < 0 || dx >= w || dy >= h {
                                continue;
                            }
                            let dst = ((dy as usize) * w as usize + dx as usize) * 4;
                            canvas[dst..dst + 4].copy_from_slice(&rgba[s..s + 4]);
                        }
                    }
                }
            }
            let _ = (bx, by);
        }
    };
    for k in 0..count {
        let fi = start + k;
        let cx = (k % cols) as i32 * cw + 4;
        let cy = (k / cols) as i32 * ch + 6;
        // Label digits at scale 1 (ASCII glyphs = cp-30).
        let label = format!("{}", fi);
        let mut lx = cx;
        for c in label.chars() {
            put(&mut canvas, (c as usize).wrapping_sub(30), lx, cy);
            lx += 14;
        }
        put(&mut canvas, fi, cx + 6, cy + 34);
    }
    let file = fs::File::create(out).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&canvas).unwrap();
    println!("ok {w}x{h} ({count} frames)");
}
