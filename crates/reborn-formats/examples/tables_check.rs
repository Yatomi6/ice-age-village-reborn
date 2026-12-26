//! Validate table parsers against real XTEA-decrypted tables.
use reborn_formats::tables::{parse_currencies, parse_events, parse_groups};
use std::fs;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| {
        format!("{}/iav-cache/tables", std::env::var("HOME").unwrap_or_default())
    });
    if let Ok(d) = fs::read(format!("{}/21_014.bin", dir)) {
        match parse_events(&d) {
            Some(v) => println!("21_014 events: {} records", v.len()),
            None => println!("21_014: fail"),
        }
    }
    if let Ok(d) = fs::read(format!("{}/21_019.bin", dir)) {
        match parse_currencies(&d) {
            Some(v) => println!("21_019 currencies: {} records", v.len()),
            None => println!("21_019: fail"),
        }
    }
    if let Ok(d) = fs::read(format!("{}/21_009.bin", dir)) {
        match parse_groups(&d) {
            Some(v) => println!("21_009 groups: {} records", v.len()),
            None => println!("21_009: fail"),
        }
    }
}
