use reborn_formats::bsprite::{compose_frame, decode_bsprite};
use std::fs;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = fs::read(&a[1]).unwrap();
    let img = decode_bsprite(&d).unwrap();
    let start: usize = a[2].parse().unwrap();
    let n: usize = a[3].parse().unwrap();
    let cols: usize = a[4].parse().unwrap();
    let scale = 2i32;
    let cell = 28 * scale;
    let rows = (n + cols - 1) / cols;
    let (W, H) = (cols as i32 * cell, rows as i32 * cell);
    let mut canvas = vec![0u8; (W * H * 4) as usize];
    for i in (0..canvas.len()).step_by(4) { canvas[i] = 20; canvas[i+1] = 24; canvas[i+2] = 30; canvas[i+3] = 255; }
    for k in 0..n {
        let fi = start + k;
        let Some((bx, by, w, h, rgba)) = compose_frame(&img, fi) else { continue };
        let cx = (k % cols) as i32 * cell + 4;
        let cy = (k / cols) as i32 * cell + 6;
        for y in 0..h as i32 { for x in 0..w as i32 {
            let s = ((y as usize)*(w as usize) + x as usize)*4;
            if rgba[s+3] == 0 { continue; }
            for sy in 0..scale { for sx in 0..scale {
                let dx = cx + x*scale + sx; let dy = cy + y*scale + sy;
                if dx<0||dy<0||dx>=W||dy>=H { continue; }
                let dst = ((dy*W+dx) as usize)*4;
                canvas[dst..dst+4].copy_from_slice(&rgba[s..s+4]);
            }}
        }}
    }
    let file = fs::File::create(&a[5]).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), W as u32, H as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().unwrap();
    wr.write_image_data(&canvas).unwrap();
    println!("wrote sheet frames {start}..{}", start+n);
}
