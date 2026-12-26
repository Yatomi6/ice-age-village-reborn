//! Render the first visible frame of an animation in a bsprite blob.
//! args: <blob.bin> <anim_index> <out.rgba>
use reborn_formats::bsprite::{decode_bsprite, BspriteImage, Module};
use std::fs;

fn render_frame(img: &BspriteImage, fi: usize) -> Option<(i32, i32, Vec<u8>)> {
    let f = img.header.frames.get(fi)?;
    let bounds = f.bounds?;
    let (bx, by, bw, bh) = (bounds.x as i32, bounds.y as i32, bounds.w as i32, bounds.h as i32);
    if bw == 0 || bh == 0 { return None; }
    let mut out = vec![0u8; (bw * bh * 4) as usize];
    for k in 0..f.fmodule_count as usize {
        let fm = img.header.fmodules.get(f.first_fmodule as usize + k)?;
        if fm.module == 255 { continue; }
        if let Some(Module::Image { x, y, w, h }) = img.header.modules.get(fm.module as usize) {
            for row in 0..*h as i32 {
                for col in 0..*w as i32 {
                    let sx = *x as i32 + col;
                    let sy = *y as i32 + row;
                    if sx < 0 || sy < 0 || sx >= img.width as i32 || sy >= img.height as i32 { continue; }
                    let dx = fm.x as i32 + col - bx;
                    let dy = fm.y as i32 + row - by;
                    if dx < 0 || dy < 0 || dx >= bw || dy >= bh { continue; }
                    let s = ((sy * img.width as i32 + sx) * 4) as usize;
                    let d = ((dy * bw + dx) * 4) as usize;
                    if img.rgba[s + 3] == 0 { continue; }
                    for c in 0..4 { out[d + c] = img.rgba[s + c]; }
                }
            }
        }
    }
    Some((bw, bh, out))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let data = fs::read(&a[1]).unwrap();
    let img = decode_bsprite(&data).expect("decode");
    let anim_i: usize = a[2].parse().unwrap();
    let anim = img.header.anims.get(anim_i).expect("anim index");
    println!("anim {} aframes={} first={}", anim_i, anim.aframe_count, anim.first_aframe);
    for k in 0..anim.aframe_count as usize {
        if let Some(af) = img.header.aframes.get(anim.first_aframe as usize + k) {
            let fi = af.frame as usize;
            println!("  aframe {} -> frame {} time {} flags {}", k, fi, af.time, af.flags);
            if let Some((w, h, rgba)) = render_frame(&img, fi) {
                fs::write(&a[3], &rgba).unwrap();
                println!("wrote {}x{}", w, h);
                return;
            }
        }
    }
    println!("no visible frame");
}
