fn main() {
    let b = std::fs::read("/var/tmp/reborn-p55.qVWSpREh/meta/58.pak_006.bin").unwrap();
    let h = reborn_formats::bsprite::parse_bsprite_header(&b).unwrap();
    println!("flags={:#x} modules={} fmodules={} frames={} aframes={} anims={} wh={}x{}", h.flags, h.modules.len(), h.fmodules.len(), h.frames.len(), h.aframes.len(), h.anims.len(), h.width, h.height);
    for (i,a) in h.anims.iter().enumerate() { println!(" anim {i}: count={} first={}", a.aframe_count, a.first_aframe); }
    println!(" mod0 {:?}", h.modules.first());
    println!(" fm0 {:?}", h.fmodules.first());
    println!(" frame0 {:?}", h.frames.first());
}
