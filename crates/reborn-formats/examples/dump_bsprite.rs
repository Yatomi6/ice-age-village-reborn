use reborn_formats::decode_bsprite;
use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: dump_bsprite <in.bin> <out.rgba> <info|quiet>");
        std::process::exit(2);
    }
    let data = fs::read(&args[1]).expect("read input");
    let img = decode_bsprite(&data).expect("decode bsprite");
    fs::write(&args[2], &img.rgba).expect("write output");
    if args[3] == "info" {
        let h = &img.header;
        println!(
            "{}x{} header_len={} flags={:#x} modules={} fmodules={} rects={} frames={} aframes={} anims={} meta={:#x}",
            img.width, img.height, img.header_len, h.flags, h.modules.len(), h.fmodules.len(),
            h.rects.len(), h.frames.len(), h.aframes.len(), h.anims.len(), h.tail_meta
        );
    }
}
