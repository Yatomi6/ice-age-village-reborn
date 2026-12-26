//! Enumerate frames across ETC1 sprite blobs (game sprites) and render one frame.
//! args: <extracted_dir> <frame_index> <out.rgba>
use reborn_formats::bsprite::{decode_bsprite, BspriteImage, Module};
use std::{fs, path::PathBuf};

fn num(p: &PathBuf) -> (u64, u64) {
    let s = p.file_name().unwrap().to_string_lossy().replace(".bin", "");
    let mut it = s.split('_');
    let a = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let b = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    (a, b)
}

fn render_frame(img: &BspriteImage, fi: usize) -> Option<(i32, i32, i32, i32, Vec<u8>)> {
    let f = img.header.frames.get(fi)?;
    let bounds = f.bounds?;
    let (bx, by, bw, bh) = (bounds.x as i32, bounds.y as i32, bounds.w as i32, bounds.h as i32);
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
                    let a = img.rgba[s + 3];
                    if a == 0 { continue; }
                    for c in 0..4 { out[d + c] = img.rgba[s + c]; }
                }
            }
        }
    }
    Some((bx, by, bw, bh, out))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(&args[1]);
    let target: usize = args[2].parse().unwrap();
    let out_path = args.get(3).cloned().unwrap_or_default();
    let mut files: Vec<PathBuf> = fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x == "bin").unwrap_or(false)).collect();
    files.sort_by_key(num);
    let mut idx = 0usize;
    for f in files {
        let d = match fs::read(&f) { Ok(d) => d, Err(_) => continue };
        if d.len() < 8 || d[0] != 0xdf || d[1] != 0x05 || d[2] != 0x31 { continue; } // ETC1 only
        let img = match decode_bsprite(&d) { Some(i) => i, None => continue };
        let n = img.header.frames.len();
        if target < idx + n {
            let fi = target - idx;
            let fr = &img.header.frames[fi];
            println!("{} frame#{} of {} bounds={:?} anims={}", f.display(), fi, n, fr.bounds, img.header.anims.len());
            if !out_path.is_empty() {
                if let Some((_, _, w, h, rgba)) = render_frame(&img, fi) {
                    fs::write(&out_path, &rgba).unwrap();
                    println!("wrote {}x{}", w, h);
                }
            }
            return;
        }
        idx += n;
    }
    println!("not found (total frames {})", idx);
}
