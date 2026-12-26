//! Scan atlases that look like glyph/font sheets (many small modules).
use reborn_formats::bsprite::{decode_bsprite, Module};
use std::{fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap());
    let mut out = Vec::new();
    for e in fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()) {
        let p = e.path();
        let d = match fs::read(&p) { Ok(d) => d, Err(_) => continue };
        if d.len() < 2 || d[0] != 0xdf || d[1] != 0x05 { continue; }
        let img = match decode_bsprite(&d) { Some(i) => i, None => continue };
        let hdr = img.header;
        let mut small = 0usize;
        for m in &hdr.modules {
            if let Module::Image { w, h, .. } = m {
                if *w >= 4 && *h >= 4 && *w <= 48 && *h <= 48 {
                    small += 1;
                }
            }
        }
        if hdr.modules.len() >= 50 && small * 100 / hdr.modules.len() >= 60 {
            out.push((small, p.file_name().unwrap().to_string_lossy().to_string(), hdr.modules.len(), img.width, img.height));
        }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    for (small, name, total, w, h) in out.iter().take(30) {
        println!("{name:24} small {small:5}/{total:<5} atlas {w}x{h}");
    }
    if out.is_empty() { println!("none"); }
}
