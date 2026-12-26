//! Check the quest definitions (`21_003`) and task definitions (`21_004`).
//! usage: quests_check [<cache>]
use reborn_formats::quests::{parse_quests, parse_tasks};
use std::path::PathBuf;

fn main() {
    let cache = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap()).join("iav-cache"));
    let qdata = std::fs::read(cache.join("tables/21_003.bin")).expect("21_003");
    let tdata = std::fs::read(cache.join("tables/21_004.bin")).expect("21_004");
    let quests = parse_quests(&qdata).expect("parse 21_003");
    let tasks = parse_tasks(&tdata).expect("parse 21_004");
    println!("quests: {} | tasks: {}", quests.len(), tasks.len());
    let task_names: std::collections::HashSet<&str> = tasks.iter().map(|t| t.name.as_str()).collect();
    let mut missing = 0;
    let mut total_tasks = 0;
    for q in &quests {
        for t in &q.tasks {
            total_tasks += 1;
            if !task_names.contains(t.as_str()) {
                missing += 1;
            }
        }
    }
    println!("task links: {total_tasks} ({missing} missing in 21_004)");
    for q in quests.iter().take(5) {
        println!(
            "  {} tasks={:?} rewards=({},{},{}) entity={:?} id={} cond={}",
            q.name, q.tasks, q.reward_a, q.reward_b, q.reward_c, q.entity, q.quest_id, q.condition
        );
    }
}
