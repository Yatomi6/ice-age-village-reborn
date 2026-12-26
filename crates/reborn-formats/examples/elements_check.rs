//! Parse 21_001 and verify the sprite_id -> (archive, blob) mapping against the
//! extracted asset directory.
use reborn_formats::tables::{parse_elements, sprite_archive};
use std::{collections::HashSet, fs, path::Path};

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| {
        format!("{}/iav-cache/tables", std::env::var("HOME").unwrap())
    });
    let extracted = std::env::args().nth(2).unwrap_or_else(|| {
        format!("{}/iav-extracted", std::env::var("HOME").unwrap())
    });
    let data = fs::read(Path::new(&dir).join("21_001.bin")).unwrap();
    let elems = match parse_elements(&data) {
        Some(e) => e,
        None => { println!("parse failed"); return; }
    };
    println!("parsed {} elements", elems.len());
    let files: HashSet<String> = fs::read_dir(&extracted).unwrap().filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string()).collect();
    let mut found = 0usize;
    let mut missing = Vec::new();
    for e in &elems {
        if let Some(f) = sprite_archive(e.sprite_id) {
            let alt = f.replacen('_', ".pak_", 1);
            if files.contains(&f) || files.contains(&alt) { found += 1; } else { missing.push((e.name.clone(), f)); }
        } else {
            missing.push((e.name.clone(), "out-of-range".into()));
        }
    }
    println!("sprites resolved to an existing blob: {}/{}", found, elems.len());
    for (n, f) in missing.iter().take(15) { println!("  MISS {} -> {}", n, f); }
    for name in ["env_tree_m", "env_tree_orange", "ani_aardvark", "deco_flagacorn", "hab_ice00_rocks"] {
        if let Some(e) = elems.iter().find(|e| e.name == name) {
            println!("{name}: sprite_id={} -> {:?} anim={} type={}/{} size={}x{}", e.sprite_id,
                sprite_archive(e.sprite_id), e.anim, e.type_, e.subtype, e.width, e.height);
        }
    }
}
