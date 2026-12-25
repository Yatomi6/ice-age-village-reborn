//! Decrypt/encrypt a file with the IAV "XOR32" (XTEA) cipher.
//! usage: xor32_file <in> <out> [dec|enc]
use reborn_formats::xor32;
use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: xor32_file <in> <out> <dec|enc>");
        std::process::exit(2);
    }
    let data = fs::read(&args[1]).expect("read input");
    let out = match args[3].as_str() {
        "dec" => xor32::decode(&data),
        "enc" => xor32::encode(&data),
        _ => {
            eprintln!("mode must be dec or enc");
            std::process::exit(2);
        }
    };
    fs::write(&args[2], &out).expect("write output");
    println!("{} bytes -> {}", data.len(), out.len());
}
