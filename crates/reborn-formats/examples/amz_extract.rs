//! Extract all embedded ZIP entries of an `.amz` file into a directory.
use reborn_formats::amz::extract_amz;
use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: amz_extract <iav_data.amz> <out_dir>");
        std::process::exit(2);
    }
    let data = fs::read(&args[1]).expect("read amz");
    let entries = extract_amz(&data);
    let out = Path::new(&args[2]);
    fs::create_dir_all(out).unwrap();
    for e in &entries {
        let safe = e.name.replace('/', "_");
        fs::write(out.join(safe), &e.data).unwrap();
    }
    println!("{} entries extracted", entries.len());
}
