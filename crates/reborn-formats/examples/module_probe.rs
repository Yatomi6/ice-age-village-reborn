//! Find which atlas+module corresponds to a global module index (archive order).
use reborn_formats::bsprite::{decode_bsprite, Module};
use std::{fs, path::PathBuf};

fn num(p: &PathBuf) -> (u64, u64) {
    let s = p.file_name().unwrap().to_string_lossy().replace(".bin", "");
    let mut it = s.split('_');
    let a = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let b = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    (a, b)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(&args[1]);
    let target: usize = args[2].parse().unwrap();
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x == "bin").unwrap_or(false))
        .collect();
    files.sort_by_key(num);
    let mut idx = 0usize;
    for f in files {
        let d = match fs::read(&f) { Ok(d) => d, Err(_) => continue };
        if d.len() < 2 || d[0] != 0xdf || d[1] != 0x05 { continue; }
        if let Some(img) = decode_bsprite(&d) {
            let m = img.header.modules.len();
            if target < idx + m {
                let k = target - idx;
                match &img.header.modules[k] {
                    Module::Image { x, y, w, h } => {
                        println!("{} mod#{} Image x={} y={} w={} h={} (atlas {}x{}) total_mods={}", f.display(), k, x, y, w, h, img.width, img.height, m);
                    }
                    other => println!("{} mod#{} {:?}", f.display(), k, other),
                }
                return;
            }
            idx += m;
        }
    }
    println!("not found (total {})", idx);
}
