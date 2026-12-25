//! Decrypt every blob of a directory into an output dir (keeps file names).
use reborn_formats::xor32;
use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: xor32_dump <in_dir> <out_dir>");
        std::process::exit(2);
    }
    let out = Path::new(&args[2]);
    fs::create_dir_all(out).unwrap();
    let mut n = 0;
    for e in fs::read_dir(&args[1]).unwrap() {
        let p = e.unwrap().path();
        if p.extension().map(|x| x != "bin").unwrap_or(true) {
            continue;
        }
        let data = fs::read(&p).unwrap();
        let dec = xor32::decode(&data);
        fs::write(out.join(p.file_name().unwrap()), dec).unwrap();
        n += 1;
    }
    println!("decrypted {} files into {}", n, out.display());
}
