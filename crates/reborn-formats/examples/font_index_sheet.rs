use reborn_formats::bsprite::{compose_frame, decode_bsprite, BspriteImage};
use std::fs;

fn put(img: &BspriteImage, canvas: &mut [u8], W: i32, H: i32, cx: i32, cy: i32, fi: usize, step: i32, scale: i32) {
    let Some((bx, by, w, h, rgba)) = compose_frame(img, fi) else { return };
    let (w, h) = (w as i32, h as i32);
    let ox = cx - bx; let oy = cy - by;
    for y in 0..h { for x in 0..w {
        if x % step != 0 || y % step != 0 { continue; }
        let s = ((y as usize)*(w as usize)+x as usize)*4;
        if rgba[s+3] == 0 { continue; }
        for sy in 0..scale { for sx in 0..scale {
            let (dx, dy) = (ox + x/step*scale/1 + sx, oy + y/step*scale + sy);
            if dx<0||dy<0||dx>=W||dy>=H { continue; }
            let dst = ((dy*W+dx) as usize)*4;
            canvas[dst..dst+4].copy_from_slice(&rgba[s..s+4]);
        }}
    }}
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = fs::read(&a[1]).unwrap();
    let img = decode_bsprite(&d).unwrap();
    let start: usize = a[2].parse().unwrap();
    let n: usize = a[3].parse().unwrap();
    let cols = 12usize;
    let cw = 160i32; let ch = 46i32;
    let rows = (n + cols - 1) / cols;
    let (W, H) = (cols as i32 * cw, rows as i32 * ch);
    let mut canvas = vec![0u8; (W * H * 4) as usize];
    for i in (0..canvas.len()).step_by(4) { canvas[i]=20; canvas[i+1]=24; canvas[i+2]=30; canvas[i+3]=255; }
    for k in 0..n {
        let fi = start + k;
        let cx = (k % cols) as i32 * cw + 4;
        let cy = (k / cols) as i32 * ch + 10;
        let label = format!("{fi}");
        let mut lx = cx;
        for c in label.chars() {
            let cf = (c as usize).wrapping_sub(30);
            put(&img, &mut canvas, W, H, lx, cy, cf, 2, 1);
            if let Some((_bx, _by, w, _h, _r)) = compose_frame(&img, cf) { lx += (w as i32)/2 + 1; }
        }
        put(&img, &mut canvas, W, H, cx + 55, cy + 2, fi, 1, 2);
    }
    let file = fs::File::create(&a[4]).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), W as u32, H as u32);
    enc.set_color(png::ColorType::Rgba); enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&canvas).unwrap();
    println!("ok {W}x{H}");
}
