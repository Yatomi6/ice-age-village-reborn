use reborn_formats::tables::parse_elements;
fn main() {
    let d = std::fs::read(std::env::var("HOME").unwrap() + "/iav-cache/tables/21_001.bin").unwrap();
    let es = parse_elements(&d).unwrap();
    let mut n = 0;
    for e in es.iter() {
        let mut snd: Vec<&str> = Vec::new();
        if e.a0.starts_with("sfx") { snd.push(&e.a0); }
        for s in &e.list_strings { if s.contains("sfx") { snd.push(s); } }
        if !snd.is_empty() {
            n += 1;
            if n < 15 { println!("{} -> {:?} a0={:?} strings={:?}", e.name, snd, e.a0, e.list_strings); }
        }
    }
    println!("elements with sfx strings: {} / {}", n, es.len());
}
