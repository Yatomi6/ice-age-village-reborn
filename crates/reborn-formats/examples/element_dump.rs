use reborn_formats::tables::parse_elements;
use std::fs;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = fs::read(&a[1]).unwrap();
    let els = parse_elements(&d).expect("parse");
    println!("count {}", els.len());
    let pat = a.get(2).map(|s| s.as_str()).unwrap_or("deco_");
    for e in els.iter().filter(|e| e.name.starts_with(pat)).take(8) {
        println!("{}\ntype {} sub {}\nloc {}\nsprite {} anim {} width {} height {}\nints {:?}\nflags_a {:?} b64 {} flag142 {} v108 {} v10c {} b60 {} v110 {} v114 {} v118 {} extra {:?} v128 {} holiday {:?} list_a {:?} list_str {:?} a0 {:?}\n",
            e.name, e.type_, e.subtype, e.loc_key, e.sprite_id, e.anim, e.width, e.height, e.ints, e.flags_a, e.b64, e.flag142, e.v108, e.v10c, e.b60, e.v110, e.v114, e.v118, e.extra, e.v128, e.holiday, e.list_a, e.list_strings, e.a0);
    }
}
