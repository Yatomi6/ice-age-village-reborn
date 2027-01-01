//! Parsers and decoders for the binary formats used by Ice Age Village.
//!
//! All formats here were reverse-engineered from the legally obtained APK
//! outside of this repository. No proprietary data is embedded in this crate.

pub mod amz;
pub mod animal_levels;
pub mod aurora;
pub mod breeding;
pub mod bsprite;
pub mod collections;
pub mod daily_bonus;
pub mod etc1;
pub mod lang;
pub mod font;
pub mod npcs;
pub mod pack;
pub mod prices;
pub mod projects;
pub mod quests;
pub mod save;
pub mod shop;
pub mod table_roundtrip;
pub mod tables;
pub mod tables_extra;
pub mod village;
pub mod vip;
pub mod xor32;

pub use bsprite::{decode_bsprite, parse_bsprite_header, BspriteHeader, BspriteImage};
pub use etc1::decode_etc1_rgba;
pub use xor32::{decode as xor32_decode, encode as xor32_encode, KEY as XOR32_KEY};
