use reborn_formats::bsprite::parse_bsprite_header;
use std::fs;
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let mut d = fs::read(&path).unwrap();
    println!("len {} head {}", d.len(), d[..8].iter().map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join(" "));
    // patch magic to standard v5 to test parser
    match parse_bsprite_header(&d) {
        Some(h) => println!("ok flags {:08x} modules {} fmodules {} frames {} anims {} {}x{} hdr {}", h.flags, h.modules.len(), h.fmodules.len(), h.frames.len(), h.anims.len(), h.width, h.height, h.header_len),
        None => println!("parse failed"),
    }
}
