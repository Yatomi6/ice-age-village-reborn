//! usage: collections_check [<cache>] [<save_dir>]
use reborn_formats::collections::{parse_collections, parse_collections_save, parse_new_achievements};
use std::path::PathBuf;
fn main() {
    let home = PathBuf::from(std::env::var("HOME").unwrap());
    let cache = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| home.join("iav-cache"));
    let saves = std::env::args().nth(2).map(PathBuf::from).unwrap_or_else(|| home.join("iav-save"));
    let data = std::fs::read(cache.join("tables/21_012.bin")).unwrap();
    let cols = parse_collections(&data).unwrap();
    println!("collections: {}", cols.len());
    for c in cols.iter().take(3) {
        println!("  {} {:?} tier={} reward={} bonus={}", c.name, c.animals, c.tier, c.reward, c.bonus);
    }
    if let Ok(raw) = std::fs::read(saves.join("IceAgeCollections")) {
        let dec = reborn_formats::xor32_decode(&raw);
        if let Some(s) = parse_collections_save(&dec) {
            println!("save: {} entries: {}", s.version, s.entries.len());
            for e in s.entries.iter().filter(|e| e.progress() != 0) {
                println!("  {} progress={}", e.name, e.progress());
            }
        }
    }
    if let Ok(raw) = std::fs::read(saves.join("IceAgeNewAchievements")) {
        let dec = reborn_formats::xor32_decode(&raw);
        if let Some(a) = parse_new_achievements(&dec) {
            println!("achievements: {} ({:?}...)", a.len(), &a[..a.len().min(3)]);
        }
    }
}
