use reborn_formats::save::parse_player;
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let raw = std::fs::read(path).unwrap();
    let dec = reborn_formats::xor32_decode(&raw);
    println!("{:?}", parse_player(&dec));
}
