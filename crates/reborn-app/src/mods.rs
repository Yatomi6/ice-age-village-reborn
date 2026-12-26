//! Optional, data-only visual extensions. Paths come from the operator only.
use macroquad::prelude::*;
use serde::Deserialize;
use std::{
    env, fs,
    io::{self, Read},
    path::Path,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: u8,
    id: String,
    enabled: bool,
    background: Option<[u8; 3]>,
    ground: Option<[u8; 3]>,
    selection: Option<[u8; 3]>,
    banner: Option<String>,
}
#[derive(Default)]
pub struct Mods {
    pub background: Option<Color>,
    pub ground: Option<Color>,
    pub selection: Option<Color>,
    banners: Vec<String>,
}
fn rgb([r, g, b]: [u8; 3]) -> Color {
    Color::from_rgba(r, g, b, 255)
}
fn parse(bytes: &[u8]) -> io::Result<Manifest> {
    if bytes.len() > 16384 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let m: Manifest = serde_json::from_slice(bytes)?;
    if m.schema != 1
        || !(1..=48).contains(&m.id.len())
        || !m
            .id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
        || m.banner
            .as_ref()
            .is_some_and(|s| s.len() > 64 || s.chars().any(char::is_control))
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(m)
}
fn read(path: &Path) -> io::Result<Manifest> {
    if !path.symlink_metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut data = Vec::new();
    fs::File::open(path)?.take(16385).read_to_end(&mut data)?;
    parse(&data)
}
impl Mods {
    pub fn load() -> Self {
        let mut mods = Self::default();
        let Some(paths) = env::var_os("REBORN_MODS") else {
            return mods;
        };
        let mut ids = std::collections::HashSet::new();
        for path in env::split_paths(&paths).take(16) {
            match read(&path) {
                Ok(m) if m.enabled && ids.insert(m.id.clone()) => {
                    event!(3, "mod loaded: {}", m.id);
                    mods.apply(m);
                }
                Ok(_) => event!(4, "skipped disabled or duplicate mod {}", path.display()),
                Err(e) => event!(2, "mod {} ignored: {e}", path.display()),
            }
        }
        mods
    }
    fn apply(&mut self, m: Manifest) {
        self.background = m.background.map(rgb).or(self.background);
        self.ground = m.ground.map(rgb).or(self.ground);
        self.selection = m.selection.map(rgb).or(self.selection);
        self.banners.extend(m.banner);
    }
    pub fn draw(&self) {
        for (i, s) in self.banners.iter().enumerate() {
            let y = 40. + i as f32 * 24.;
            draw_rectangle(
                8.,
                y,
                measure_text(s, None, 18, 1.).width + 16.,
                23.,
                Color::from_rgba(0, 0, 0, 180),
            );
            draw_text(s, 16., y + 17., 18., WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &[u8] = include_bytes!("../../../docs/mod-example.json");
    #[test]
    fn manifest() {
        let mut mods = Mods::default();
        mods.apply(parse(EXAMPLE).unwrap());
        assert!(mods.background.is_some());
        assert_eq!(mods.banners.len(), 1);
        for bad in [
            br#"{"schema":2,"enabled":true,"id":"x"}"#.as_slice(),
            br#"{"schema":1,"id":"x","enabled":true,"script":1}"#,
            br#"{"schema":1,"id":"../x","enabled":true}"#,
        ] {
            assert!(parse(bad).is_err())
        }
    }
    #[test]
    fn fuzz_manifest() {
        // Reproducible mutations of synthetic input. Increase depth locally.
        let runs = std::env::var("REBORN_FUZZ_RUNS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(4096);
        let mut state = 1234567u32;
        let mut next = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            state as usize
        };
        for _ in 0..runs {
            let mut input = EXAMPLE.to_vec();
            for _ in 0..=next() % 12 {
                let i = next() % input.len().max(1);
                match next() % 5 {
                    0 => input.truncate(i),
                    1 => input.insert(i, next() as u8),
                    2 => input.extend_from_within(i..),
                    _ if !input.is_empty() => input[i] = next() as u8,
                    _ => {}
                }
            }
            if let Ok(m) = parse(&input) {
                assert_eq!(m.schema, 1);
                Mods::default().apply(m)
            }
        }
    }
}
