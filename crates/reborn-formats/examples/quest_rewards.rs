use reborn_formats::quests::parse_quests;
fn main() {
    let d = std::fs::read(std::env::var("HOME").unwrap() + "/iav-cache/tables/21_003.bin").unwrap();
    let qs = parse_quests(&d).unwrap();
    for q in qs.iter().filter(|q| q.name.starts_with("Coins") || q.name == "Decoration1" || q.name.starts_with("Aardvak") || q.name.starts_with("CollectFamily")).take(12) {
        println!("{}: a={} b={} c={} tasks={:?}", q.name, q.reward_a, q.reward_b, q.reward_c, q.tasks);
    }
    let mut maxa = 0; let mut maxc = 0;
    for q in &qs { maxa = maxa.max(q.reward_a); maxc = maxc.max(q.reward_c); }
    println!("max a={} max c={}", maxa, maxc);
}
