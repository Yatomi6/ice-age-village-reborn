//! Parse every BSPRITE blob of a directory and print a summary line per file.
use reborn_formats::parse_bsprite_header;
use std::{env, fs};

fn main() {
    let dir = env::args().nth(1).expect("usage: bsprite_scan <dir>");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .expect("read dir")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "bin").unwrap_or(false))
        .collect();
    files.sort();
    let (mut ok, mut fail) = (0, 0);
    for f in files {
        let data = fs::read(&f).unwrap();
        if !data.starts_with(&reborn_formats::bsprite::MAGIC) {
            continue;
        }
        match parse_bsprite_header(&data) {
            Some(h) => {
                ok += 1;
                println!(
                    "{:22} {:4}x{:<4} hl={:6} mods={:4} fm={:5} rc={:4} fr={:4} af={:5} an={:3}",
                    f.file_name().unwrap().to_string_lossy(),
                    h.width, h.height, h.header_len,
                    h.modules.len(), h.fmodules.len(), h.rects.len(),
                    h.frames.len(), h.aframes.len(), h.anims.len()
                );
            }
            None => {
                fail += 1;
                println!("{:22} PARSE FAIL", f.file_name().unwrap().to_string_lossy());
            }
        }
    }
    println!("parsed={} failed={}", ok, fail);
}
