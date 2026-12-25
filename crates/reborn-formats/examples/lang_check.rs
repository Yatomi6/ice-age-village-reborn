use reborn_formats::lang::parse_lang;
use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    let data = fs::read(&args[1]).expect("read lang");
    let out = parse_lang(&data);
    println!("entries={}", out.len());
    for e in out.iter().take(3) {
        println!("{} => {} [{}]", e.id, e.text, e.section);
    }
}
