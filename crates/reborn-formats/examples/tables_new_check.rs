//! Verify the `21_013`, `21_022`, `21_023`, `21_024`, `21_030` parsers on the
//! local cache (`~/iav-cache/tables`).
//!
//! Usage: `cargo run -p reborn-formats --example tables_new_check`

use reborn_formats::{animal_levels, npcs, vip};
use std::path::PathBuf;

fn main() {
    let dir = std::env::var("IAV_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap()).join("iav-cache"))
        .join("tables");
    let read = |name: &str| std::fs::read(dir.join(name)).expect(name);

    let npc = npcs::parse_npc_villages(&read("21_013.bin")).expect("21_013");
    println!("21_013: {} villages PNJ", npc.len());
    for v in &npc {
        println!("  {} {} {} -> {}", v.id, v.char_message_key, v.npc_message_key, v.file);
    }

    let lv = vip::parse_vip_levels(&read("21_022.bin")).expect("21_022");
    println!("21_022: {} niveaux VIP", lv.len());
    for l in &lv {
        println!("  niveau {} {} seuil={} recompenses={}", l.level, l.name, l.threshold, l.rewards.len());
    }

    let ben = vip::parse_vip_benefits(&read("21_023.bin")).expect("21_023");
    println!("21_023: {} avantages VIP", ben.len());

    let info = vip::parse_vip_benefit_info(&read("21_024.bin")).expect("21_024");
    println!("21_024: {} fiches avantages VIP", info.len());

    let tiers = animal_levels::parse_animal_tiers(&read("21_030.bin")).expect("21_030");
    println!("21_030: {} paliers de niveau animal", tiers.len());
    for t in &tiers {
        println!("  {} {} niveaux {}-{}", t.id, t.name, t.level_min, t.level_max);
    }
}
