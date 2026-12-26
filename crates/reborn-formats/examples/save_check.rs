//! Parse/round-trip an original `IceAgeMap` save (decrypted or encrypted).
//! usage: save_check <file> [enc|dec]
use reborn_formats::save::SaveFile;
use std::{env, fs};

fn main() {
    let a: Vec<String> = env::args().collect();
    if a.len() < 2 {
        eprintln!("usage: save_check <file> [enc|dec]");
        std::process::exit(2);
    }
    let raw = fs::read(&a[1]).expect("read");
    let encrypted = a.get(2).map(|s| s == "enc").unwrap_or(false);
    let save = if encrypted {
        SaveFile::decode(&raw).expect("decode save")
    } else {
        SaveFile::parse(&raw).expect("parse save")
    };
    println!("header {} bytes, {} objects", save.header.len(), save.objects.len());
    let mut by_name = std::collections::BTreeMap::<String, usize>::new();
    for o in &save.objects {
        *by_name.entry(o.name.clone()).or_default() += 1;
    }
    for (n, c) in by_name.iter().take(12) {
        println!("  {n}: {c}");
    }
    for o in save.objects.iter().filter(|o| o.timestamp_ms() != 0).take(5) {
        println!("  ts {} ({},{}) -> {}", o.name, o.x, o.y, o.timestamp_ms());
    }
    let re = save.encode();
    println!("re-encode equal: {}", re == if encrypted { SaveFile::decode(&raw).unwrap().encode() } else { raw.clone() });
    if encrypted {
        let enc2 = save.encode_encrypted();
        println!("re-encrypt decodes equal: {}", SaveFile::decode(&enc2).unwrap() == save);
    }
}
