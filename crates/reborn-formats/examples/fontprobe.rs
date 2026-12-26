use reborn_formats::bsprite::{decode_bsprite, Module};
use std::fs;
fn main(){
    let a:Vec<String>=std::env::args().collect();
    let d=fs::read(&a[1]).unwrap();
    let img=decode_bsprite(&d).unwrap();
    let h=&img.header;
    println!("atlas {}x{} modules {} frames {} fmods {} anims {}", img.width, img.height, h.modules.len(), h.frames.len(), h.fmodules.len(), h.anims.len());
    for (i,f) in h.frames.iter().enumerate().take(40) {
        let fms: Vec<String> = (0..f.fmodule_count as usize).filter_map(|k| h.fmodules.get(f.first_fmodule as usize+k).map(|m| format!("[m{} x{} y{} fl{}]", m.module, m.x, m.y, m.flags))).collect();
        println!("frame {i}: bounds {:?} fms {}", f.bounds, fms.join(" "));
    }
}
