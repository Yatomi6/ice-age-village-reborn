use reborn_formats::font::BitmapFont;
fn main() {
    let d = std::fs::read(format!("{}/iav-extracted/1_000.bin", std::env::var("HOME").unwrap())).unwrap();
    let f = BitmapFont::load("1_000", &d).unwrap();
    for ch in ['P', 'i', 'e', ' ', 'A', 'g'] {
        if let Some(g) = f.glyph(ch) {
            let (w, h) = (g.w as i32, g.h as i32);
            let (mut x0, mut y0, mut x1, mut y1) = (w, h, -1i32, -1i32);
            for y in 0..h { for x in 0..w {
                if g.rgba[((y*w+x)*4+3) as usize] > 8 { x0=x0.min(x); y0=y0.min(y); x1=x1.max(x); y1=y1.max(y); }
            }}
            println!("{:?} frame {}x{} off ({},{}) ink {}x{} at ({},{})", ch, g.w, g.h, g.off_x, g.off_y, x1-x0+1, y1-y0+1, x0, y0);
        } else { println!("{:?} none", ch); }
    }
}
