//! Verify `21_011` level thresholds from the local cache.
use reborn_formats::tables::{level_steps, parse_levels};
use std::{env, fs};

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| format!("{}/iav-cache/tables/21_011.bin", env::var("HOME").unwrap_or_default()));
    let data = fs::read(&path).expect("read 21_011");
    let entries = parse_levels(&data).expect("parse levels");
    let steps = level_steps(&entries).expect("level steps");
    let mut cum = 0u64;
    for (i, e) in entries.iter().enumerate() {
        let step = steps.get(i.saturating_sub(1)).copied();
        if let Some(s) = step {
            cum += s;
        }
        println!(
            "level {:2}: xp_to_next {:5} (cumulative {:6})",
            e.level,
            e.xp_to_next,
            cum
        );
    }
    println!("steps: {} (max level {})", steps.len(), steps.len() + 1);
}
