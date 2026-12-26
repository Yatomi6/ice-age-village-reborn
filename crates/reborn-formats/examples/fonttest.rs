use reborn_formats::bsprite::{compose_frame, decode_bsprite};
use std::fs;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let blob = &a[1];
    let text = &a[2];
    let out = &a[3];
    let d = fs::read(blob).unwrap();
    let img = decode_bsprite(&d).unwrap();
    let h = 48usize;
    let mut glyphs = Vec::new();
    let mut total_w = 0usize;
    for ch in text.chars() {
        let cp = ch as usize;
        let fi = cp.wrapping_sub(30);
        if let Some((bx, by, w, hg, rgba)) = compose_frame(&img, fi) {
            let w = w as usize; let hg = hg as usize;
            glyphs.push((total_w, bx, by, w, hg, rgba));
            total_w += w + 2;
        } else {
            total_w += 8;
            glyphs.push((total_w - 8, 0, 0, 0, 0, vec![]));
        }
    }
    let W = total_w.max(1); let H = h;
    let mut canvas = vec![0u8; W*H*4];
    for i in (3..canvas.len()).step_by(4) { canvas[i] = 255; }
    // dark bg
    for i in (0..canvas.len()).step_by(4) { canvas[i]=30; canvas[i+1]=30; canvas[i+2]=40; }
    for (x0, bx, by, w, hg, rgba) in glyphs {
        let ox = x0 as i32 - bx;
        let oy = (H as i32 - hg as i32) - by;
        for y in 0..hg as i32 { for x in 0..w as i32 {
            let dx = ox + x; let dy = oy + y;
            if dx<0||dy<0||dx>=W as i32||dy>=H as i32 { continue; }
            let s = ((y as usize)*w + x as usize)*4;
            if rgba[s+3]==0 { continue; }
            let dst = ((dy as usize)*W + dx as usize)*4;
            canvas[dst..dst+4].copy_from_slice(&rgba[s..s+4]);
        }}
    }
    let file = fs::File::create(out).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), W as u32, H as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().unwrap();
    wr.write_image_data(&canvas).unwrap();
    println!("wrote {out} {W}x{H}");
}
