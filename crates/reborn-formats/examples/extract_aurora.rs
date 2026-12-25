use reborn_formats::aurora::extract_archive;
use std::{env, fs, path::PathBuf};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: extract_aurora <archive> <out_dir>");
        std::process::exit(2);
    }
    let data = fs::read(&args[1]).expect("read archive");
    let stem = PathBuf::from(&args[1])
        .with_extension("")
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let entries = extract_archive(&data).expect("parse archive");
    let out_dir = PathBuf::from(&args[2]);
    fs::create_dir_all(&out_dir).unwrap();
    for e in &entries {
        let p = out_dir.join(format!("{}_{:03}.bin", stem, e.index));
        fs::write(&p, &e.data).unwrap();
    }
    println!("{} entries", entries.len());
}
