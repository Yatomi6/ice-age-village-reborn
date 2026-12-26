use reborn_formats::prices::parse_prices;
use std::fs;
fn main(){
    let a: Vec<String> = std::env::args().collect();
    let d = fs::read(&a[1]).unwrap();
    let v = parse_prices(&d).expect("parse");
    println!("parsed {} records", v.len());
    for name in ["ani_aardvark","deco_flagacorn","env_tree_m","fun_seesaw","hab_ice00_rocks"] {
        if let Some(p) = v.iter().find(|p| p.name == name) {
            println!("{name}: price={} cat={} id={} max={}", p.price, p.category, p.id, p.max);
        }
    }
}