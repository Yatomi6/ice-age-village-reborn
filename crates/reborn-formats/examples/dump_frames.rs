use reborn_formats::bsprite::{compose_frame, decode_bsprite};
use std::fs;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = fs::read(&a[1]).unwrap();
    let out = &a[2];
    let min_w: u32 = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(1);
    let min_h: u32 = a.get(4).and_then(|x| x.parse().ok()).unwrap_or(1);
    let img = decode_bsprite(&d).unwrap();
    fs::create_dir_all(out).unwrap();
    let stem = std::path::Path::new(&a[1]).file_stem().unwrap().to_string_lossy().replace('.', "_");
    for (i, _f) in img.header.frames.iter().enumerate() {
        let Some((bx, by, w, h, rgba)) = compose_frame(&img, i) else { continue };
        if w < min_w || h < min_h { continue; }
        let name = format!("{}/{:04}_{}x{}.png", out, i, w, h);
        let file = fs::File::create(&name).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(&rgba).unwrap();
        let _ = (bx, by, stem.as_str());
    }
    println!("dumped {} frames from {}", img.header.frames.len(), stem);
}
