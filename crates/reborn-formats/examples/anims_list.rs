//! Liste les animations d'une planche BSPRITE.
//! usage : anims_list <meta.bin>
use reborn_formats::bsprite::parse_bsprite_header;
use std::fs;

fn main() {
    let path = std::env::args().nth(1).expect("chemin du blob");
    let data = fs::read(&path).expect("lecture");
    let Some(h) = parse_bsprite_header(&data) else {
        eprintln!("en-tête BSPRITE illisible : {path}");
        std::process::exit(1);
    };
    println!(
        "{path}: {}x{} anims={} aframes={} frames={}",
        h.width,
        h.height,
        h.anims.len(),
        h.aframes.len(),
        h.frames.len()
    );
    for (i, a) in h.anims.iter().enumerate() {
        println!(
            "anim {i}: aframes={} premier={}",
            a.aframe_count, a.first_aframe
        );
    }
}
