//! Ice Age Village: Reborn — Linux client (milestone 2: atlas + sprite/animation viewer).
//!
//! Loads the original decoded textures and the BSPRITE metadata (modules,
//! frames, animations) from the local cache, and renders them frame-accurate.
//!
//! Keys:
//!   TAB              switch Atlas / Sprite mode
//!   LEFT / RIGHT     previous / next texture
//!   UP / DOWN        previous / next animation (sprite mode)
//!   SPACE            pause / resume animation
//!   mouse wheel      zoom, left-drag pan, F reset

mod diagnostics;
macro_rules! event {
    ($level:expr, $($arg:tt)*) => { crate::diagnostics::log($level, format_args!($($arg)*)) };
}
mod mods;
#[cfg(test)]
mod mutations;
mod progress;
mod transaction;

use macroquad::audio::{load_sound, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use reborn_formats::bsprite::{compose_frame, decode_bsprite, parse_bsprite_header, BspriteHeader, Module};
use reborn_formats::collections::{
    encode_collections_save, parse_achievements, parse_collections, parse_collections_save,
    parse_new_achievements, AchievementDef, CollectionDef, CollectionSaveEntry, CollectionsSave, encode_new_achievements,
};
use reborn_core::{Catalog, Game, QuestLog};
use reborn_formats::font::{magenta_key_to_alpha, BitmapFont};
use reborn_formats::quests::QuestDef;
use reborn_formats::save::{encode_quests, parse_player, parse_quests, PlayerProfile, QuestStatus, SaveFile};
use reborn_formats::tables::{
    parse_elements, parse_frenzy_config, parse_level_progress, parse_shop_entries, sprite_archive,
};
use reborn_formats::village::{parse_village, Village};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

struct Atlas {
    name: String,
    texture: Texture2D,
    w: f32,
    h: f32,
    header: Option<BspriteHeader>,
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

async fn load_atlases(cache: &Path) -> Vec<Atlas> {
    let dir = cache.join("textures");
    let meta_dir = cache.join("meta");
    let mut entries: Vec<PathBuf> = match std::fs::read_dir(&dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "png").unwrap_or(false))
            .collect(),
        Err(_) => Vec::new(),
    };
    entries.sort();
    let mut out = Vec::new();
    for p in entries {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        let stem = name.trim_end_matches(".png");
        let header = std::fs::read(meta_dir.join(format!("{}.bin", stem)))
            .ok()
            .and_then(|b| parse_bsprite_header(&b));
        match load_texture(&p.to_string_lossy()).await {
            Ok(tex) => {
                tex.set_filter(FilterMode::Nearest);
                let w = tex.width();
                let h = tex.height();
                out.push(Atlas { name, texture: tex, w, h, header });
            }
            Err(e) => event!(2, "failed to load {}: {}", p.display(), e),
        }
    }
    out
}

fn color_of(c: u32) -> Color {
    Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8)
}

/// Draw one frame of a BSPRITE.
fn draw_frame(
    header: &BspriteHeader,
    tex: &Texture2D,
    frame_idx: usize,
    origin: Vec2,
    scale: f32,
    tint: Color,
) {
    let Some(frame) = header.frames.get(frame_idx) else {
        return;
    };
    let start = frame.first_fmodule as usize;
    let end = (start + frame.fmodule_count as usize).min(header.fmodules.len());
    for fm in &header.fmodules[start..end] {
        let Some(module) = header.modules.get(fm.module as usize) else {
            continue;
        };
        let x = origin.x + fm.x as f32 * scale;
        let y = origin.y + fm.y as f32 * scale;
        match *module {
            Module::Image { x: sx, y: sy, w, h } => {
                draw_texture_ex(
                    tex,
                    x,
                    y,
                    tint,
                    DrawTextureParams {
                        dest_size: Some(vec2(w as f32 * scale, h as f32 * scale)),
                        source: Some(Rect::new(sx as f32, sy as f32, w as f32, h as f32)),
                        ..Default::default()
                    },
                );
            }
            Module::FillRect { color, w, h } => {
                let col = color_of(color).with_alpha(color_of(color).a * tint.a);
                draw_rectangle(x, y, w as f32 * scale, h as f32 * scale, col);
            }
            Module::Rect { color, w, h } => {
                let col = color_of(color);
                draw_rectangle_lines(x, y, w as f32 * scale, h as f32 * scale, 1.0, col);
            }
            Module::Triangle { fill, color, p2, p3 } => {
                let col = color_of(color);
                let a = vec2(x, y);
                let b = vec2(origin.x + p2.0 as f32 * scale, origin.y + p2.1 as f32 * scale);
                let c = vec2(origin.x + p3.0 as f32 * scale, origin.y + p3.1 as f32 * scale);
                if fill {
                    draw_triangle(a, b, c, col);
                } else {
                    draw_line(a.x, a.y, b.x, b.y, 1.0, col);
                    draw_line(b.x, b.y, c.x, c.y, 1.0, col);
                    draw_line(c.x, c.y, a.x, a.y, 1.0, col);
                }
            }
            Module::Marker { .. } | Module::FiveBytes => {}
        }
    }
}


/// One composed frame of an animation.
struct WorldFrame {
    texture: Texture2D,
    bx: i32,
    by: i32,
    w: f32,
    h: f32,
}

/// An animation: a list of composed frames with per-frame duration (ms).
struct WorldSprite {
    frames: Vec<WorldFrame>,
    times: Vec<u32>,
    total: u32,
}

struct WorldObj {
    name: String,
    x: i32,
    y: i32,
    sprite: Option<usize>,
}

struct World {
    objects: Vec<WorldObj>,
    sprites: Vec<WorldSprite>,
    /// element name -> index into `sprites` (from 21_001 sprite/anim).
    name_sprite: HashMap<String, usize>,
    unresolved: usize,
    /// full element table (21_001) for lazy sprite resolution.
    elems: HashMap<String, reborn_formats::tables::ElementDef>,
    /// (blob, anim) -> sprite index, to share animations between elements.
    keys: HashMap<(String, usize), usize>,
    extracted: PathBuf,
}

impl World {
    /// Resolve and decode the sprite of any element on demand (animals bought
    /// from the shop, objects coming from a save, ...).
    fn ensure_sprite(&mut self, name: &str) -> Option<usize> {
        if let Some(i) = self.name_sprite.get(name) {
            return Some(*i);
        }
        let e = self.elems.get(name)?.clone();
        let blob = sprite_archive(e.sprite_id)?;
        let key = (blob.clone(), e.anim as usize);
        if let Some(i) = self.keys.get(&key) {
            let i = *i;
            self.name_sprite.insert(name.to_string(), i);
            return Some(i);
        }
        let path = find_blob(&self.extracted, &blob)?;
        let data = std::fs::read(&path).ok()?;
        let img = decode_bsprite(&data)?;
        let anim = img.header.anims.get(e.anim as usize)?;
        let mut frames: Vec<WorldFrame> = Vec::new();
        let mut times: Vec<u32> = Vec::new();
        for k in 0..anim.aframe_count as usize {
            let Some(af) = img.header.aframes.get(anim.first_aframe as usize + k) else { continue };
            if let Some((bx, by, w, h, rgba)) = compose_frame(&img, af.frame as usize) {
                let image = Image { bytes: rgba, width: w as u16, height: h as u16 };
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear);
                frames.push(WorldFrame { texture, bx, by, w: w as f32, h: h as f32 });
                times.push(af.time.max(1) as u32);
            }
        }
        if frames.is_empty() {
            return None;
        }
        let total: u32 = times.iter().sum();
        self.sprites.push(WorldSprite { frames, times, total });
        let idx = self.sprites.len() - 1;
        self.keys.insert(key, idx);
        self.name_sprite.insert(name.to_string(), idx);
        Some(idx)
    }
}

fn find_blob(extracted: &Path, logical: &str) -> Option<PathBuf> {
    let direct = extracted.join(logical);
    if direct.exists() {
        return Some(direct);
    }
    // "50_007.bin" -> "50.pak_007.bin"
    if let Some((archive, slot)) = logical.trim_end_matches(".bin").split_once('_') {
        let alt = extracted.join(format!("{archive}.pak_{slot}.bin"));
        if alt.exists() {
            return Some(alt);
        }
    }
    None
}

fn load_world(cache: &Path) -> Option<World> {
    let table = std::fs::read(cache.join("tables/21_001.bin")).ok()?;
    let elems = parse_elements(&table)?;
    let text = std::fs::read_to_string(cache.join("amz/start.data")).ok()?;
    let village = parse_village(&text).ok()?;
    let extracted = std::env::var("REBORN_EXTRACTED")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join("iav-extracted"));

    let mut world = World {
        objects: Vec::new(),
        sprites: Vec::new(),
        name_sprite: HashMap::new(),
        unresolved: 0,
        elems: elems.into_iter().map(|e| (e.name.clone(), e)).collect(),
        keys: HashMap::new(),
        extracted,
    };

    for o in &village.objects {
        let idx = world.ensure_sprite(&o.name);
        if idx.is_none() {
            world.unresolved += 1;
        }
        world.objects.push(WorldObj { name: o.name.clone(), x: o.x, y: o.y, sprite: idx });
    }
    Some(world)
}

/// Pre-rendered glyph texture for one bitmap font glyph.
struct GlyphTex {
    tex: Texture2D,
    w: f32,
    h: f32,
    ox: i32,
    oy: i32,
}

struct UiFont {
    glyphs: HashMap<char, GlyphTex>,
    /// Advance for a space at scale 1.
    space: f32,
    /// Codepoints taken from the F1/F2 map (or the ASCII fallback).
    mapped: usize,
    /// True when the reverse map came from `<cache>/fonts/glyph-map.json`.
    from_map: bool,
}

impl UiFont {
    fn measure(&self, text: &str, scale: f32) -> f32 {
        let mut pen = 0.0f32;
        for ch in text.chars() {
            if ch == ' ' {
                pen += self.space * scale;
            } else if let Some(g) = self.glyphs.get(&ch) {
                pen += (g.w + 2.0) * scale;
            } else {
                pen += self.space * scale;
            }
        }
        pen
    }

    fn draw(&self, text: &str, x: f32, y: f32, scale: f32, color: Color) -> f32 {
        let mut pen = x;
        for ch in text.chars() {
            if ch == ' ' {
                pen += self.space * scale;
                continue;
            }
            if let Some(g) = self.glyphs.get(&ch) {
                draw_texture_ex(
                    &g.tex,
                    pen + g.ox as f32 * scale,
                    y + g.oy as f32 * scale,
                    color,
                    DrawTextureParams {
                        dest_size: Some(vec2(g.w * scale, g.h * scale)),
                        ..Default::default()
                    },
                );
                pen += (g.w + 2.0) * scale;
            } else {
                pen += self.space * scale;
            }
        }
        pen - x
    }
}

/// Reverse the F1/F2 glyph map (`glyph-map.json`, schema 1, `research/25`):
/// Unicode codepoint -> BSPRITE frame index for one atlas. Frames 0 and 1
/// hold advance markers and are skipped; duplicate codepoints keep the lowest
/// frame. Confidence high on the exported table.
fn parse_glyph_map(json: &str, atlas: &str) -> Option<HashMap<char, usize>> {
    let doc: serde_json::Value = serde_json::from_str(json).ok()?;
    if doc.get("schema")?.as_u64()? != 1 {
        return None;
    }
    let mapping = doc.get("atlases")?.get(atlas)?.get("mapping")?.as_array()?;
    let mut out: HashMap<char, usize> = HashMap::new();
    for (frame, cp) in mapping.iter().enumerate() {
        if frame < 2 {
            continue;
        }
        let Some(cp) = cp.as_u64().and_then(|v| u32::try_from(v).ok()) else { continue };
        let Some(ch) = char::from_u32(cp) else { continue };
        out.entry(ch).or_insert(frame);
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Reference capture used by `research/30` §5 (confidence medium).
const HUD_CAPTURE_W: f32 = 938.0;
const HUD_CAPTURE_H: f32 = 522.0;

/// Maps the pixel boxes measured on `iav_screen.png` (`research/30` §5) onto
/// the current window.
struct HudLayout {
    sx: f32,
    sy: f32,
}

impl HudLayout {
    fn new(w: f32, h: f32) -> Self {
        Self {
            sx: w / HUD_CAPTURE_W,
            sy: h / HUD_CAPTURE_H,
        }
    }

    /// Rectangle from a capture box `(x0, y0, x1, y1)`.
    fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::new(
            x0 * self.sx,
            y0 * self.sy,
            (x1 - x0) * self.sx,
            (y1 - y0) * self.sy,
        )
    }
}

/// Panel/overlay transition length. No timing was recovered from the binary
/// (`research/30` §9.4): this value is a placeholder (confidence low).
const UI_TRANSITION_SECS: f32 = 0.22;

/// Fade transition toward an openness target in `0..=1`.
#[derive(Default)]
struct Fade {
    t: f32,
    target: f32,
}

impl Fade {
    fn set(&mut self, open: bool) {
        self.target = if open { 1.0 } else { 0.0 };
    }

    fn visible(&self) -> bool {
        self.t > 0.001 || self.target > 0.001
    }

    fn update(&mut self, dt: f32) {
        let step = dt / UI_TRANSITION_SECS;
        if self.t < self.target {
            self.t = (self.t + step).min(self.target);
        } else {
            self.t = (self.t - step).max(self.target);
        }
    }

    /// Eased progress in `0..=1`.
    fn progress(&self) -> f32 {
        let t = self.t.clamp(0.0, 1.0);
        1.0 - (1.0 - t) * (1.0 - t)
    }
}

fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

struct AudioBank {
    sounds: HashMap<String, Sound>,
}

impl AudioBank {
    /// Load a small set of original sounds from `<cache>/audio/`.
    async fn load(cache: &Path) -> Option<Self> {
        let dir = cache.join("audio");
        let manifest = std::fs::read_to_string(dir.join("manifest.tsv")).ok()?;
        let mut sounds = HashMap::new();
        for line in manifest.lines() {
            let mut it = line.split('\t');
            let Some(label) = it.next() else { continue };
            let Some(file) = it.next() else { continue };
            let path = dir.join(file);
            if let Some(p) = path.to_str() {
                if let Ok(snd) = load_sound(p).await {
                    sounds.insert(label.to_string(), snd);
                }
            }
        }
        if sounds.is_empty() {
            None
        } else {
            Some(Self { sounds })
        }
    }

    fn play(&self, label: &str, volume: f32) {
        if let Some(s) = self.sounds.get(label) {
            play_sound(s, PlaySoundParams { looped: false, volume });
        }
    }

    fn play_loop(&self, label: &str, volume: f32) {
        if let Some(s) = self.sounds.get(label) {
            play_sound(s, PlaySoundParams { looped: true, volume });
        }
    }
}

/// Main menu / title panel IDs (`FUN_004bcc38`, research/30 §3.1): IDs `0x0c`
/// and `0x12` trigger `m_title`. Confidence: high on IDs, medium on role.
const MAIN_MENU_PANELS: [u32; 2] = [0x0c, 0x12];

/// Localized `.LANG` label, falling back to an English default when the key
/// or the local cache is missing (research/30 §4).
fn label(lang: &HashMap<String, String>, key: &str, fallback: &str) -> String {
    lang.get(key).cloned().unwrap_or_else(|| fallback.to_string())
}

/// Effective shop price from `21_002` (E1, research/24 §3.1): `price2` when
/// non-zero, else `price`. Falls back to the core catalog if the canonical
/// table could not be parsed.
fn shop_price(name: &str, shop_prices: &HashMap<String, u32>, catalog: &Catalog) -> Option<u32> {
    shop_prices.get(name).copied().or_else(|| catalog.price(name))
}

/// Apply the decoded quest rewards (`21_003`, Q1, research/23 §2): coins
/// (`reward_a`), secondary wallet currency (`reward_b`, wallet index 1), and
/// XP (`reward_c`).
fn grant_quest_reward(game: &mut Game, def: &QuestDef, audio: Option<&AudioBank>) {
    game.add_xp(def.reward_xp() as u64);
    game.coins = game.coins.saturating_add(def.reward_coins() as u64);
    game.acorns = game.acorns.saturating_add(def.reward_currency() as u64);
    event!(
        3,
        "quest done: {} (+{} xp, +{} coins, +{} currency)",
        def.name,
        def.reward_xp(),
        def.reward_coins(),
        def.reward_currency()
    );
    if let Some(a) = audio {
        a.play("sfx_ui_level_up", 0.7);
    }
}

async fn load_ui_font(extracted: &Path, cache: &Path) -> Option<UiFont> {
    let data = std::fs::read(find_blob(extracted, "1_000.bin")?).ok()?;
    let font = BitmapFont::load("1_000", &data)?;
    // F1/F2 glyph mapping: `<cache>/fonts/glyph-map.json`, atlas `1_000`.
    let map = std::fs::read_to_string(cache.join("fonts/glyph-map.json"))
        .ok()
        .and_then(|json| parse_glyph_map(&json, "1_000"));
    let from_map = map.is_some();
    let frames: Vec<(char, usize)> = match map {
        Some(m) => {
            let mut v: Vec<(char, usize)> = m.into_iter().collect();
            v.sort_by_key(|&(_, frame)| frame);
            v
        }
        // Fallback (F1 ASCII rule): frame = codepoint - 30 for 32..=126.
        None => (32u32..=126)
            .filter_map(|cp| char::from_u32(cp).map(|c| (c, (cp - 30) as usize)))
            .collect(),
    };
    let mapped = frames.len();
    let mut glyphs: HashMap<char, GlyphTex> = HashMap::new();
    for (ch, fi) in frames {
        if ch == ' ' || glyphs.contains_key(&ch) {
            continue;
        }
        let Some((bx, by, w, h, raw)) = compose_frame(&font.img, fi) else { continue };
        let rgba = if font.img.header.pixel_format == Some(0x4444) {
            magenta_key_to_alpha(raw)
        } else {
            raw
        };
        // The font frames are 51x51 cells: crop to the ink bounding box so
        // text layout uses the real glyph extents.
        let (w, h) = (w as i32, h as i32);
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, -1i32, -1i32);
        for y in 0..h {
            for x in 0..w {
                if rgba[((y * w + x) * 4 + 3) as usize] > 8 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        if x1 < x0 || y1 < y0 {
            continue;
        }
        let (cw, chh) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut cropped = vec![0u8; (cw * chh * 4) as usize];
        for y in 0..chh {
            for x in 0..cw {
                let s = (((y0 + y) * w + (x0 + x)) * 4) as usize;
                let d = ((y * cw + x) * 4) as usize;
                cropped[d..d + 4].copy_from_slice(&rgba[s..s + 4]);
            }
        }
        let image = Image {
            bytes: cropped,
            width: cw as u16,
            height: chh as u16,
        };
        let tex = Texture2D::from_image(&image);
        tex.set_filter(FilterMode::Nearest);
        glyphs.insert(
            ch,
            GlyphTex {
                tex,
                w: cw as f32,
                h: chh as f32,
                ox: bx + x0,
                oy: by + y0,
            },
        );
    }
    // Diacritic-folded aliases for codepoints absent from the atlas: French
    // accented letters stay composite frames in `1_000` (`research/25`).
    for cp in 128u32..=0x24F {
        if let Some(ch) = char::from_u32(cp) {
            let folded = reborn_formats::font::fold_char(ch);
            if folded != ch && !glyphs.contains_key(&ch) {
                if let Some(g) = glyphs.get(&folded) {
                    glyphs.insert(
                        ch,
                        GlyphTex {
                            tex: g.tex.clone(),
                            w: g.w,
                            h: g.h,
                            ox: g.ox,
                            oy: g.oy,
                        },
                    );
                }
            }
        }
    }
    let ui = UiFont {
        glyphs,
        space: 6.0,
        mapped,
        from_map,
    };
    event!(
        3,
        "ui font 1_000: {} glyphs ({} mapped, source {})",
        ui.glyphs.len(),
        ui.mapped,
        if ui.from_map { "fonts/glyph-map.json" } else { "ASCII fallback" }
    );
    Some(ui)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut monitor = diagnostics::Monitor::new();
    let mut extensions = mods::Mods::load();
    let args: Vec<String> = std::env::args().collect();
    let cache = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("iav-cache"));

    let atlases = load_atlases(&cache).await;
    if atlases.is_empty() {
        loop {
            clear_background(DARKGRAY);
            draw_text(
                &format!("no textures found in {}", cache.join("textures").display()),
                40.0,
                80.0,
                28.0,
                WHITE,
            );
            next_frame().await;
        }
    }

    // Optional village map (start.data from amz cache), shown in mode 2.
    let village: Option<Village> = std::fs::read_to_string(cache.join("amz/start.data"))
        .ok()
        .and_then(|t| parse_village(&t).ok());
    let mut world = load_world(&cache);
    if let Some(w) = &world {
        event!(3, "world: {} objects, {} sprites, {} unresolved", w.objects.len(), w.sprites.len(), w.unresolved);
    }

    let catalog = Catalog::load(&cache).ok();
    // Canonical 21_002 table (E1, research/24 §1.1): effective price =
    // price2 if non-zero else price.
    let shop_prices: HashMap<String, u32> = std::fs::read(cache.join("tables/21_002.bin"))
        .ok()
        .and_then(|d| parse_shop_entries(&d))
        .map(|entries| {
            entries
                .into_iter()
                .map(|e| { let p = e.effective_price(); (e.name, p) })
                .collect()
        })
        .unwrap_or_default();
    event!(3, "shop table 21_002: {} effective prices", shop_prices.len());
    // E1 progression 21_029 and economy multipliers 21_015: loaded and
    // reported; their semantics are not confirmed in game (confidence low,
    // research/24 §1.5-1.6), so they are not applied to gameplay yet.
    let level_progress = std::fs::read(cache.join("tables/21_029.bin"))
        .ok()
        .and_then(|d| parse_level_progress(&d))
        .unwrap_or_default();
    event!(3, "level progress table 21_029: {} entries", level_progress.len());
    if let Some(f) = std::fs::read(cache.join("tables/21_015.bin"))
        .ok()
        .and_then(|d| parse_frenzy_config(&d))
    {
        event!(3, "frenzy config 21_015: {} pairs, {} brackets", f.pairs.len(), f.brackets.len());
    }
    let save_path = std::env::var("REBORN_SAVE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join("iav-save").join("IceAgeMap"));
    let session = match transaction::Session::open(&save_path) {
        Ok(session) => session,
        Err(e) => { event!(1, "cannot lock or recover save directory: {e}"); return; }
    };
    let map_bytes = std::fs::read(&save_path).ok();
    let base_save = map_bytes.as_deref().and_then(SaveFile::decode);
    if base_save.is_some() {
        event!(3, "save loaded: {} ({} objects)", save_path.display(), base_save.as_ref().unwrap().objects.len());
    }
    // Optional player profile next to the map save (original IceAgePlayerVO).
    let profile: Option<PlayerProfile> = std::fs::read(save_path.with_file_name("IceAgePlayerVO"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| parse_player(&d));
    if let Some(p) = &profile {
        event!(4, "profile loaded, level {}", p.level);
    }
    let quests: Vec<QuestStatus> = std::fs::read(save_path.with_file_name("IceAgeQuestStatuses"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| parse_quests(&d))
        .unwrap_or_default();
    // Localized strings (French if available, else English).
    let lang: HashMap<String, String> = {
        let base = cache.join("lang");
        ["22.pak_001.bin", "22.pak_000.bin"]
            .iter()
            .find_map(|f| std::fs::read(base.join(f)).ok())
            .map(|d| {
                reborn_formats::lang::parse_lang(&d)
                    .into_iter()
                    .map(|e| (e.id, e.text))
                    .collect()
            })
            .unwrap_or_default()
    };
    event!(3, "quests: {} (lang entries: {})", quests.len(), lang.len());
    let lbl_quests = label(&lang, "MessageHUD_Quest", "GOALS");
    let lbl_shop = label(&lang, "MessageHUD_Tools_Shop", "SHOP");
    let lbl_collections = label(&lang, "MessageCollection_Title", "COLLECTIONS");
    let lbl_coins = label(&lang, "MainHelp_Resources_Coins_Title", "COINS");
    let lbl_acorns = label(&lang, "MainHelp_Resources_Cash_Title", "ACORNS");
    let lbl_continue = label(&lang, "MainContinue", "CONTINUE");
    let lbl_title = label(&lang, "SNS_Game_Title", "Ice Age Village");
    let mut quest_log: Option<QuestLog> = QuestLog::load(&cache)
        .ok()
        .map(|l| l.with_statuses(quests.clone()));
    if let Some(ql) = quest_log.as_mut() {
        ql.ensure_active_status(now_ms());
        if let Some(d) = ql.active_def() {
            event!(3,
                "quest log: {} quests, {} tasks, active={} ({} tasks)",
                ql.defs.len(),
                ql.tasks.len(),
                d.name,
                d.tasks.len()
            );
        }
    }
    let collections: Vec<CollectionDef> = std::fs::read(cache.join("tables/21_012.bin"))
        .ok()
        .and_then(|d| parse_collections(&d))
        .unwrap_or_default();
    let mut coll_save: CollectionsSave = std::fs::read(save_path.with_file_name("IceAgeCollections"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| parse_collections_save(&d))
        .unwrap_or_else(|| CollectionsSave {
            version: "Collections-Version:1.1.7".to_string(),
            entries: Vec::new(),
        });
    let collection_progress: HashMap<String, u8> = coll_save
        .entries
        .iter()
        .map(|e| {
            let p = e.progress();
            (e.name.clone(), p)
        })
        .collect();
    event!(3, "collections: {} defs, {} save entries", collections.len(), collection_progress.len());
    let achievements: Vec<AchievementDef> = std::fs::read(cache.join("tables/21_005.bin"))
        .ok()
        .and_then(|d| parse_achievements(&d))
        .unwrap_or_default();
    let mut earned_achievements: HashSet<String> = std::fs::read(save_path.with_file_name("IceAgeNewAchievements"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| parse_new_achievements(&d))
        .map(|v| v.into_iter().collect())
        .unwrap_or_default();
    event!(3, "achievements: {} defs, {} earned", achievements.len(), earned_achievements.len());
    let mut show_collections = false;
    let mut show_achievements = false;
    let mut coll_fade = Fade::default();
    let mut ach_fade = Fade::default();

    let mut game = match &base_save {
        Some(s) => Some(Game::from_save(s)),
        None => village.as_ref().map(Game::new),
    };
    let mut save_flash_until = 0.0f32;
    let mut save_flash_ok = false;
    if let Some(g) = game.as_mut() {
        g.tick(now_ms());
        if let (Some(_), Some(bytes)) = (&base_save, &map_bytes) {
            if let Err(e) = progress::restore(&save_path, bytes, g, quest_log.as_mut()) {
                event!(2, "local progress ignored: {e}");
            }
        }
        if let Some(p) = &profile {
            if p.level > 0 {
                g.level = p.level;
            }
            g.xp = p.xp as u64;
            g.acorns = p.acorns as u64;
        }
        progress::load_levels(&cache, g);
        if let Some(p) = level_progress.iter().find(|p| p.level == g.level) {
            event!(4, "level progress (21_029) level {}: resource {} amount {}", p.level, p.resource_id, p.amount);
        }
        if let Some(cat) = &catalog {
            g.schedule_production(cat);
        }
    }
    let extracted_dir = std::env::var("REBORN_EXTRACTED")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join("iav-extracted"));
    let ui_font = load_ui_font(&extracted_dir, &cache).await;
    if ui_font.is_none() {
        event!(2, "ui font not loaded (extracted dir: {})", extracted_dir.display());
    }
    let audio = AudioBank::load(&cache).await;
    if let Some(a) = &audio {
        event!(3, "audio: loaded {} sounds", a.sounds.len());
    }
    let mut audio_started = false;
    // Fade-in from the title screen to the village (placeholder duration).
    let mut enter_fade = Fade { t: 1.0, target: 1.0 };
    // Resolve sprites for every object coming from the save, then build the
    // shop: all animals with a real price and an available sprite blob, plus
    // any decor already present in the village.
    if let (Some(w), Some(g)) = (world.as_mut(), game.as_ref()) {
        for o in &g.objects {
            w.ensure_sprite(&o.name);
        }
    }
    let mut shop: Vec<String> = Vec::new();
    if let (Some(cat), Some(g), Some(w)) = (&catalog, &game, &world) {
        for e in cat.elements.values() {
            if shop_price(&e.name, &shop_prices, cat).is_some()
                && (e.name.starts_with("ani_") || e.name.starts_with("deco_"))
            {
                if let Some(blob) = sprite_archive(e.sprite_id) {
                    if find_blob(&w.extracted, &blob).is_some() {
                        shop.push(e.name.clone());
                    }
                }
            }
        }
        for o in &g.objects {
            if shop_price(&o.name, &shop_prices, cat).is_some()
                && w.name_sprite.contains_key(&o.name)
                && !shop.contains(&o.name)
            {
                shop.push(o.name.clone());
            }
        }
        shop.sort();
        shop.dedup();
    }
    let mut shop_idx = 0usize;
    let mut selected: Option<usize> = None;

    let env_mode = std::env::var("REBORN_MODE").ok().and_then(|v| v.parse().ok());
    let mut mode = env_mode.unwrap_or(2u8);
    let mut started = env_mode.is_some() || std::env::var_os("REBORN_BENCH_FRAMES").is_some();
    let mut index = std::env::var("REBORN_INDEX").ok().and_then(|v| v.parse().ok()).unwrap_or(0usize) % atlases.len();
    let mut anim_idx = 0usize;
    let mut frame_idx = 0usize;
    let mut paused = false;
    let mut anim_clock = 0.0f32;
    let mut zoom = 1.0f32;
    let mut native_zoom = 1.0f32;
    let mut offset = Vec2::ZERO;
    if let Some(w) = &world {
        // Compute the fit-to-screen scale for the isometric map and derive the
        // zoom that renders sprites at native pixel size (in-game camera look).
        let (tw, th) = (64.0f32, 32.0f32);
        let (mut minx, mut miny, mut maxx, mut maxy) =
            (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for o in &w.objects {
            let px = (o.x - o.y) as f32 * (tw * 0.5);
            let py = (o.x + o.y) as f32 * (th * 0.5);
            minx = minx.min(px);
            miny = miny.min(py);
            maxx = maxx.max(px);
            maxy = maxy.max(py);
        }
        let spanx = (maxx - minx).max(1.0);
        let spany = (maxy - miny).max(1.0);
        let fit = (screen_width() * 0.85 / spanx).min(screen_height() * 0.85 / spany);
        native_zoom = 1.0 / fit;
        zoom = native_zoom; // start at native pixel scale (game look); F toggles fit
        offset = Vec2::ZERO;
    }

    loop {
        if !started {
            clear_background(Color::from_rgba(16, 34, 58, 255));
            // Simple gradient bands as a placeholder title background.
            for i in 0..12 {
                let alpha = 0.08 * i as f32;
                draw_rectangle(
                    0.0,
                    screen_height() * (i as f32 / 12.0),
                    screen_width(),
                    screen_height() / 12.0 + 1.0,
                    Color::from_rgba(220, 235, 250, (alpha * 255.0) as u8),
                );
            }
            if let Some(f) = &ui_font {
                let title = lbl_title.clone();
                let w1 = f.draw(&title, 0.0, -200.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.0));
                let scale = (screen_width() * 0.85 / w1.max(1.0)).clamp(1.0, 2.4);
                f.draw(
                    &title,
                    (screen_width() - w1 * scale) / 2.0,
                    screen_height() * 0.30,
                    scale,
                    Color::from_rgba(255, 244, 214, 255),
                );
                let prompt = lbl_continue.as_str();
                let pw = f.draw(prompt, 0.0, -200.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.0));
                f.draw(
                    prompt,
                    (screen_width() - pw) / 2.0,
                    screen_height() * 0.58,
                    1.0,
                    Color::from_rgba(180, 220, 255, 255),
                );
            }
            if !audio_started {
                if let Some(a) = &audio {
                    a.play_loop("m_title", 0.35);
                }
                audio_started = true;
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                started = true;
                enter_fade = Fade { t: 0.0, target: 1.0 };
                event!(3, "leave main menu panels 0x{:x}/0x{:x}", MAIN_MENU_PANELS[0], MAIN_MENU_PANELS[1]);
                if let Some(a) = &audio {
                    if let Some(s) = a.sounds.get("m_title") {
                        stop_sound(s);
                    }
                }
                audio_started = false;
            }
            next_frame().await;
            continue;
        }
        // Keyboard navigation
        if is_key_pressed(KeyCode::Tab) {
            mode = (mode + 1) % 3;
            zoom = 1.0;
            offset = Vec2::ZERO;
        }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            index = (index + 1) % atlases.len();
            anim_idx = 0;
            frame_idx = 0;
            anim_clock = 0.0;
            zoom = 1.0;
            offset = Vec2::ZERO;
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            index = (index + atlases.len() - 1) % atlases.len();
            anim_idx = 0;
            frame_idx = 0;
            anim_clock = 0.0;
            zoom = 1.0;
            offset = Vec2::ZERO;
        }
        let atlas = &atlases[index];
        let header = atlas.header.as_ref();
        let n_anims = header.map(|h| h.anims.len()).unwrap_or(0);
        let n_frames = header.map(|h| h.frames.len()).unwrap_or(0);
        if is_key_pressed(KeyCode::Down) && n_anims > 0 {
            anim_idx = (anim_idx + 1) % n_anims;
            anim_clock = 0.0;
            frame_idx = 0;
        }
        if is_key_pressed(KeyCode::Up) && n_anims > 0 {
            anim_idx = (anim_idx + n_anims - 1) % n_anims;
            anim_clock = 0.0;
            frame_idx = 0;
        }
        if is_key_pressed(KeyCode::Space) {
            paused = !paused;
        }
        // Zoom / pan
        let (_, wheel) = mouse_wheel();
        if wheel != 0.0 {
            let old = zoom;
            zoom = (zoom * if wheel > 0.0 { 1.1 } else { 1.0 / 1.1 }).clamp(0.1, 16.0);
            let (mx, my) = mouse_position();
            let m = vec2(mx, my);
            let c = vec2(screen_width() / 2.0, screen_height() / 2.0);
            offset = (offset - (m - c)) * (zoom / old) + (m - c);
        }
        if is_mouse_button_down(if mode == 2 { MouseButton::Right } else { MouseButton::Left }) {
            let d = mouse_delta_position();
            offset += vec2(d.x * screen_width(), d.y * screen_height());
        }

        if is_key_pressed(KeyCode::F5) { extensions = mods::Mods::load(); }
        clear_background(extensions.background.unwrap_or(Color::from_rgba(24, 26, 32, 255)));
        let mut hud = String::new();

        if mode == 2 {
            // Play mode: isometric village rendered from the deterministic game state.
            if let (Some(w), Some(g), Some(cat)) = (world.as_mut(), game.as_mut(), catalog.as_ref()) {
                let tw = 64.0f32;
                let th = 32.0f32;
                // Inject real time each frame; deterministic core does the rest.
                g.tick(now_ms());
                g.schedule_production(cat);
                let dt = get_frame_time();
                enter_fade.update(dt);
                coll_fade.update(dt);
                ach_fade.update(dt);
                if !audio_started {
                    if let Some(a) = &audio {
                        a.play_loop("sfx_amb_tundra_close", 0.25);
                        if mode == 2 {
                            a.play_loop("m_map_1", 0.30);
                        } else {
                            a.play_loop("m_title", 0.30);
                        }
                    }
                    audio_started = true;
                }
                // play-mode input: shop cycling, selection, placement, removal
                if !shop.is_empty() && is_key_pressed(KeyCode::P) {
                    shop_idx = (shop_idx + 1) % shop.len();
                    if let Some(a) = &audio { a.play("sfx_ui_click", 0.6); }
                }
                if is_key_pressed(KeyCode::X) {
                    if let Some(si) = selected {
                        if let Some(o) = g.remove_object(cat, si) {
                            // Refund the effective 21_002 price (E1).
                            let charged = cat.price(&o.name).unwrap_or(0) as u64;
                            let effective = shop_price(&o.name, &shop_prices, cat).unwrap_or(charged as u32) as u64;
                            g.coins = g.coins.saturating_add(charged).saturating_sub(effective);
                        }
                        selected = None;
                    }
                }
                if is_key_pressed(KeyCode::C) {
                    let names: Vec<String> = g.objects.iter().map(|o| o.name.clone()).collect();
                    for (i, name) in names.iter().enumerate() {
                        if let Ok(coins) = g.collect(cat, i) {
                            let done_quest = quest_log
                                .as_mut()
                                .and_then(|ql| ql.harvest(name, coins, g.now_ms));
                            if let Some(done) = done_quest {
                                if let Some(def) = quest_log.as_ref().and_then(|ql| ql.def(&done).cloned()) {
                                    grant_quest_reward(g, &def, audio.as_ref());
                                }
                            }
                            if let Some(a) = &audio {
                                if let Some(e) = cat.elements.get(name) { a.play(&e.a0, 0.6); }
                                a.play("sfx_ui_coin_collected", 0.7);
                            }
                        }
                    }
                }
                if is_key_pressed(KeyCode::O) {
                    show_collections = !show_collections;
                    coll_fade.set(show_collections);
                    if let Some(a) = &audio {
                        a.play(if show_collections { "sfx_ui_open" } else { "sfx_ui_close" }, 0.6);
                    }
                }
                if is_key_pressed(KeyCode::K) {
                    show_achievements = !show_achievements;
                    ach_fade.set(show_achievements);
                    if let Some(a) = &audio {
                        a.play(if show_achievements { "sfx_ui_open" } else { "sfx_ui_close" }, 0.6);
                    }
                }
                if is_key_pressed(KeyCode::S) {
                    let save = g.to_save(base_save.as_ref());
                    let bytes = save.encode_encrypted();
                    let result = (|| -> std::io::Result<()> {
                        std::fs::create_dir_all(save_path.parent().unwrap_or(Path::new(".")))?;
                        let mut batch = progress::Batch::default();
                        batch.stage(&save_path, &bytes)?;
                        progress::save(&mut batch, &save_path, &bytes, g, quest_log.as_ref())?;
                        if let Some(ql) = quest_log.as_ref() {
                            let qbytes = reborn_formats::xor32_encode(&encode_quests(&ql.statuses));
                            batch.stage(&save_path.with_file_name("IceAgeQuestStatuses"), &qbytes)?;
                        }
                        let cbytes = reborn_formats::xor32_encode(&encode_collections_save(&coll_save));
                        batch.stage(&save_path.with_file_name("IceAgeCollections"), &cbytes)?;
                        let pvo_path = save_path.with_file_name("IceAgePlayerVO");
                        if pvo_path.try_exists()? {
                            let raw = std::fs::read(&pvo_path)?;
                            let dec = reborn_formats::xor32_decode(&raw);
                            if parse_player(&dec).is_none() {
                                return Err(std::io::ErrorKind::InvalidData.into());
                            }
                            let patched = reborn_formats::save::patch_player(
                                &dec, g.level, g.xp.min(u32::MAX as u64) as u32, g.acorns.min(u32::MAX as u64) as u32,
                            );
                            batch.stage(&pvo_path, &reborn_formats::xor32_encode(&patched))?;
                        }
                        let names: Vec<String> = earned_achievements.iter().cloned().collect();
                        let abytes = reborn_formats::xor32_encode(&encode_new_achievements(&names));
                        batch.stage(&save_path.with_file_name("IceAgeNewAchievements"), &abytes)?;
                        batch.commit(&session)
                    })();
                    save_flash_ok = result.is_ok();
                    if let Err(e) = result {
                        event!(1, "save error: {e}");
                    }
                    save_flash_until = get_time() as f32 + 2.5;
                    if save_flash_ok {
                        event!(3, "saved {} objects -> {}", save.objects.len(), save_path.display());
                    } else {
                        event!(1, "save FAILED -> {}", save_path.display());
                    }
                }
                if is_key_pressed(KeyCode::Left) {
                    if let Some(si) = selected {
                        let (x, y) = (g.objects[si].x, g.objects[si].y);
                        g.move_object(si, x - 1, y);
                    }
                }
                if is_key_pressed(KeyCode::Right) {
                    if let Some(si) = selected {
                        let (x, y) = (g.objects[si].x, g.objects[si].y);
                        g.move_object(si, x + 1, y);
                    }
                }
                if is_key_pressed(KeyCode::Up) {
                    if let Some(si) = selected {
                        let (x, y) = (g.objects[si].x, g.objects[si].y);
                        g.move_object(si, x, y - 1);
                    }
                }
                if is_key_pressed(KeyCode::Down) {
                    if let Some(si) = selected {
                        let (x, y) = (g.objects[si].x, g.objects[si].y);
                        g.move_object(si, x, y + 1);
                    }
                }

                // Camera fit on current objects.
                let (mut minx, mut miny, mut maxx, mut maxy) =
                    (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
                let (mut gx0, mut gy0, mut gx1, mut gy1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
                for o in &g.objects {
                    let px = (o.x - o.y) as f32 * (tw * 0.5);
                    let py = (o.x + o.y) as f32 * (th * 0.5);
                    minx = minx.min(px);
                    miny = miny.min(py);
                    maxx = maxx.max(px);
                    maxy = maxy.max(py);
                    gx0 = gx0.min(o.x);
                    gy0 = gy0.min(o.y);
                    gx1 = gx1.max(o.x);
                    gy1 = gy1.max(o.y);
                }
                if minx.is_infinite() {
                    (minx, miny, maxx, maxy) = (0.0, 0.0, 1.0, 1.0);
                }
                let spanx = (maxx - minx).max(1.0);
                let spany = (maxy - miny).max(1.0);
                let fit = (screen_width() * 0.85 / spanx).min(screen_height() * 0.85 / spany);
                let scale = fit * zoom;
                let ox = screen_width() / 2.0 - spanx * scale / 2.0 - minx * scale + offset.x;
                let oy = screen_height() / 2.0 - spany * scale / 2.0 - miny * scale + offset.y;
                let iso = |x: i32, y: i32| {
                    (
                        ox + (x - y) as f32 * (tw * 0.5) * scale,
                        oy + (x + y) as f32 * (th * 0.5) * scale,
                    )
                };
                if gx0 <= gx1 {
                    let p = |x: i32, y: i32| {
                        let (px, py) = iso(x, y);
                        vec2(px, py)
                    };
                    let snow = extensions.ground.unwrap_or(Color::from_rgba(226, 237, 247, 255));
                    let top = p(gx0, gy0);
                    let right = p(gx1 + 1, gy0);
                    let bottom = p(gx1 + 1, gy1 + 1);
                    let left = p(gx0, gy1 + 1);
                    draw_triangle(top, right, bottom, snow);
                    draw_triangle(top, bottom, left, snow);
                }
                // mouse click: select existing object, or place the shop item on empty ground
                let (mx, my) = mouse_position();
                if is_mouse_button_pressed(MouseButton::Left) {
                    let mut hit: Option<(usize, f32)> = None;
                    for (i, o) in g.objects.iter().enumerate() {
                        let (ax, ay) = iso(o.x, o.y);
                        let d = ((ax - mx).powi(2) + (ay - my).powi(2)).sqrt();
                        if d < 18.0 * scale.max(0.5) {
                            if hit.map(|(_, bd)| d < bd).unwrap_or(true) {
                                hit = Some((i, d));
                            }
                        }
                    }
                    if let Some((i, _)) = hit {
                        if g.objects[i].next_ready_ms != 0 && g.objects[i].next_ready_ms <= g.now_ms {
                            if let Ok(coins) = g.collect(cat, i) {
                                let nm = g.objects[i].name.clone();
                                let done_quest = quest_log
                                    .as_mut()
                                    .and_then(|ql| ql.harvest(&nm, coins, g.now_ms));
                                if let Some(done) = done_quest {
                                    if let Some(def) = quest_log.as_ref().and_then(|ql| ql.def(&done).cloned()) {
                                        grant_quest_reward(g, &def, audio.as_ref());
                                    }
                                }
                                if let Some(a) = &audio {
                                    if let Some(e) = cat.elements.get(&nm) { a.play(&e.a0, 0.6); }
                                    a.play("sfx_ui_coin_collected", 0.7);
                                }
                            }
                        }
                        selected = Some(i);
                    } else if !shop.is_empty() {
                        // inverse isometric projection -> grid cell
                        let u = (mx - ox) / (tw * 0.5 * scale);
                        let v = (my - oy) / (th * 0.5 * scale);
                        let gxp = ((u + v) * 0.5).round() as i32;
                        let gyp = ((v - u) * 0.5).round() as i32;
                        let name = shop[shop_idx].clone();
                        // Check the effective 21_002 price before buying; the core
                        // deducts the legacy catalog price, so align the difference.
                        let effective = shop_price(&name, &shop_prices, cat).unwrap_or(0) as u64;
                        if g.coins < effective {
                            continue;
                        }
                        if let Ok(idx) = g.buy_and_place(cat, &name, gxp, gyp) {
                            let charged = cat.price(&name).unwrap_or(0) as u64;
                            g.coins = g.coins.saturating_add(charged).saturating_sub(effective);
                            w.ensure_sprite(&name);
                            let done_quest = quest_log
                                .as_mut()
                                .and_then(|ql| ql.on_placed(&name, g.now_ms));
                            if let Some(done) = done_quest {
                                if let Some(def) = quest_log.as_ref().and_then(|ql| ql.def(&done).cloned()) {
                                    grant_quest_reward(g, &def, audio.as_ref());
                                }
                            }
                            // Collections: check newly completed collections.
                            for c in &collections {
                                let cur = coll_save
                                    .entries
                                    .iter()
                                    .find(|e| e.name == c.name)
                                    .map(|e| e.progress())
                                    .unwrap_or(0);
                                if cur > 0 || c.animals.is_empty() { continue; }
                                let have_all = c.animals.iter().all(|a| g.objects.iter().any(|o| &o.name == a));
                                if have_all {
                                    let mut raw = [0u8; 16];
                                    raw[0] = c.animals.len().min(255) as u8;
                                    coll_save.entries.push(CollectionSaveEntry { name: c.name.clone(), raw });
                                    g.coins = g.coins.saturating_add(c.reward as u64);
                                    event!(3, "collection done: {} (+{} coins)", c.name, c.reward);
                                    if let Some(a) = &audio { a.play("sfx_ui_collection_complete", 0.7); }
                                    if let Some(ach) = achievements.iter().find(|a| a.reference == c.name) {
                                        if earned_achievements.insert(ach.name.clone()) {
                                            event!(3, "achievement earned: {}", ach.name);
                                            if let Some(a) = &audio { a.play("sfx_achievement", 0.7); }
                                        }
                                    }
                                }
                            }
                            if let Some(a) = &audio {
                                a.play("sfx_ui_buy", 0.7);
                                a.play("sfx_ui_animal_place", 0.6);
                                if let Some(e) = cat.elements.get(&name) { a.play(&e.a0, 0.6); }
                            }
                            selected = Some(idx);
                        }
                    }
                }

                let mut order: Vec<usize> = (0..g.objects.len()).collect();
                order.sort_by_key(|&i| {
                    let o = &g.objects[i];
                    (o.x + o.y, o.x)
                });
                for i in order {
                    let o = &g.objects[i];
                    let (ax, ay) = iso(o.x, o.y);
                    if let Some(si) = w.name_sprite.get(&o.name).copied() {
                        let sp = &w.sprites[si];
                        let mut t = if paused { 0 } else { (get_time() * 1000.0) as u32 % sp.total.max(1) };
                        let mut fi = 0usize;
                        for (k, d) in sp.times.iter().enumerate() {
                            if t < *d { fi = k; break; }
                            t -= *d;
                            fi = (k + 1).min(sp.frames.len() - 1);
                        }
                        let sp = &sp.frames[fi];
                        let tint = if selected == Some(i) {
                            extensions.selection.unwrap_or(Color::new(1.0, 1.0, 0.75, 1.0))
                        } else {
                            WHITE
                        };
                        draw_texture_ex(
                            &sp.texture,
                            ax + sp.bx as f32 * scale,
                            ay + sp.by as f32 * scale,
                            tint,
                            DrawTextureParams {
                                dest_size: Some(vec2(sp.w * scale, sp.h * scale)),
                                ..Default::default()
                            },
                        );
                        if monitor.bounds {
                            draw_rectangle_lines(ax + sp.bx as f32 * scale, ay + sp.by as f32 * scale, sp.w * scale, sp.h * scale, 1., RED);
                            draw_circle(ax, ay, 3., BLUE);
                        }
                    } else {
                        draw_rectangle(ax - 2.0, ay - 2.0, 4.0, 4.0, Color::from_rgba(200, 120, 120, 200));
                    }
                }
                // ready-to-collect bubbles
                for o in &g.objects {
                    if o.next_ready_ms != 0 && o.next_ready_ms <= g.now_ms {
                        let (ax, ay) = iso(o.x, o.y);
                        let r = 9.0 * scale.max(0.5);
                        draw_circle(ax, ay - 26.0 * scale.max(0.5), r, Color::from_rgba(255, 214, 60, 235));
                        draw_circle_lines(ax, ay - 26.0 * scale.max(0.5), r, 2.0, Color::from_rgba(120, 80, 10, 255));
                    }
                }
                // Original-style top HUD: level badge + player name on the left,
                // coin and acorn counters on the right (see iav_screen.png).
                if let Some(f) = &ui_font {
                    // I1 measured HUD boxes (research/30 §5, confidence medium):
                    // top bar height 44 px on the 938x522 capture, scaled to the window.
                    let hl = HudLayout::new(screen_width(), screen_height());
                    let top_h = hl.rect(0.0, 0.0, 0.0, 44.0).h;
                    let ts = 0.62 * hl.sy;
                    draw_rectangle(0.0, 0.0, screen_width(), top_h, Color::from_rgba(18, 32, 52, 210));
                    draw_rectangle(0.0, top_h, screen_width(), 2.0 * hl.sy, Color::from_rgba(255, 214, 90, 160));
                    // name plate (inside the top bar)
                    let who_raw = profile.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| "Joueur".to_string());
                    let who = who_raw.to_uppercase();
                    let name_scale = 0.78 * hl.sy;
                    let name_w = f.measure(&who, name_scale);
                    let name_x = 88.0 * hl.sx;
                    let name_y = 8.0 * hl.sy;
                    let name_h = 28.0 * hl.sy;
                    draw_rectangle(name_x, name_y, name_w + 22.0 * hl.sx, name_h, Color::from_rgba(30, 70, 140, 235));
                    draw_rectangle_lines(name_x, name_y, name_w + 22.0 * hl.sx, name_h, 2.0, Color::from_rgba(140, 190, 255, 220));
                    f.draw(&who, name_x + 11.0 * hl.sx, name_y + name_h * 0.78, name_scale, Color::from_rgba(255, 255, 255, 255));
                    // coins + acorns pills on the right
                    let pill_w = 164.0 * hl.sx;
                    let pill_h = 30.0 * hl.sy;
                    let py = 8.0 * hl.sy;
                    let ax2 = 900.0 * hl.sx - pill_w;
                    let ax1 = ax2 - pill_w - 8.0 * hl.sx;
                    for (px, _label, amount, icon_col) in [
                        (ax1, lbl_coins.as_str(), g.coins, Color::from_rgba(255, 196, 48, 255)),
                        (ax2, lbl_acorns.as_str(), g.acorns, Color::from_rgba(170, 116, 60, 255)),
                    ] {
                        draw_rectangle(px, py, pill_w, pill_h, Color::from_rgba(20, 44, 86, 235));
                        draw_rectangle_lines(px, py, pill_w, pill_h, 2.0, Color::from_rgba(120, 170, 230, 220));
                        draw_circle(px + 16.0 * hl.sx, py + pill_h * 0.5, 9.0 * hl.sx, icon_col);
                        draw_circle_lines(px + 16.0 * hl.sx, py + pill_h * 0.5, 9.0 * hl.sx, 2.0, Color::from_rgba(70, 40, 10, 200));
                        let amt = amount.to_string();
                        let aw = f.measure(&amt, ts);
                        f.draw(&amt, px + pill_w - aw - 9.0 * hl.sx, py + pill_h * 0.8, ts, Color::from_rgba(255, 250, 230, 255));
                    }
                }
                // Quests overlay (top-left): active quest with its task texts.
                if let (Some(ql), Some(f)) = (quest_log.as_ref(), ui_font.as_ref()) {
                    if let Some(q) = ql.active_def() {
                        let title = lang
                            .get(&q.loc_title)
                            .cloned()
                            .unwrap_or_else(|| q.name.clone());
                        let height = 26.0 + 17.0 * q.tasks.len() as f32;
                        draw_rectangle(8.0, 64.0, 430.0, height, Color::from_rgba(0, 0, 0, 160));
                        let mut y = 80.0;
                        f.draw(&lbl_quests, 14.0, y, 0.78, Color::from_rgba(255, 214, 90, 255));
                        y += 15.0;
                        f.draw(&title, 14.0, y, 0.74, Color::from_rgba(255, 240, 200, 255));
                        y += 15.0;
                        for t in &q.tasks {
                            let done = ql.is_task_done(&q.name, t);
                            let key = format!("Quest_Task_{t}");
                            let text = lang.get(&key).cloned().unwrap_or_else(|| t.clone());
                            let col = if done {
                                Color::from_rgba(120, 255, 140, 255)
                            } else {
                                Color::from_rgba(235, 235, 235, 255)
                            };
                            f.draw(
                                &format!("{} {}", if done { "[x]" } else { "[ ]" }, text),
                                14.0, y, 0.68, col,
                            );
                            y += 15.0;
                        }
                    }
                }
                // Shop panel (right side): localized names, prices and production.
                if let (Some(f), Some(cat)) = (ui_font.as_ref(), Some(cat)) {
                    if !shop.is_empty() {
                        let n = shop.len();
                        let center = shop_idx;
                        let rows = 9usize;
                        let start = center.saturating_sub(rows / 2);
                        let end = (start + rows).min(n);
                        let x = screen_width() - 360.0;
                        let h = 28.0 + 15.0 * (end - start) as f32;
                        draw_rectangle(x, 64.0, 352.0, h, Color::from_rgba(0, 0, 0, 160));
                        f.draw(&format!("{}  [P]", lbl_shop), x + 6.0, 80.0, 0.78, Color::from_rgba(255, 214, 90, 255));
                        let mut y = 96.0;
                        for i in start..end {
                            let name = &shop[i];
                            let loc = cat
                                .elements
                                .get(name)
                                .and_then(|e| lang.get(&e.loc_key))
                                .cloned()
                                .unwrap_or_else(|| name.clone());
                            let price = shop_price(name, &shop_prices, cat).unwrap_or(0);
                            let sel = i == center;
                            let col = if sel {
                                Color::from_rgba(255, 240, 150, 255)
                            } else if g.coins >= price as u64 {
                                Color::from_rgba(220, 230, 240, 255)
                            } else {
                                Color::from_rgba(160, 110, 110, 255)
                            };
                            let prod = match cat.production(name) {
                                Some(p) => format!(" +{}/{}m", p.coins, (p.timer_ms / 60000).max(1)),
                                None => String::new(),
                            };
                            f.draw(
                                &format!(
                                    "{} {}  {}{}",
                                    if sel { ">" } else { " " },
                                    loc,
                                    price,
                                    prod
                                ),
                                x + 6.0, y, 0.62, col,
                            );
                            y += 15.0;
                        }
                    }
                }
                if ach_fade.visible() {
                    if let Some(f) = &ui_font {
                        let p = ach_fade.progress();
                        let ox = (1.0 - p) * -40.0;
                        let h = 26.0 + 15.0 * achievements.len() as f32;
                        draw_rectangle(8.0 + ox, 64.0, 600.0, h, with_alpha(Color::from_rgba(0, 0, 0, 185), p));
                        let mut y = 80.0;
                        f.draw("SUCCES  [K]", 14.0 + ox, y, 0.8, with_alpha(Color::from_rgba(255, 214, 90, 255), p));
                        y += 15.0;
                        for a in &achievements {
                            let title = lang.get(&a.loc_title).cloned().unwrap_or_else(|| a.name.clone());
                            let done = earned_achievements.contains(&a.name);
                            let col = if done {
                                Color::from_rgba(120, 255, 140, 255)
                            } else {
                                Color::from_rgba(235, 235, 235, 255)
                            };
                            f.draw(
                                &format!("{} {}", if done { "[x]" } else { "[ ]" }, title),
                                14.0 + ox, y, 0.6, with_alpha(col, p),
                            );
                            y += 15.0;
                        }
                    }
                }
                if coll_fade.visible() {
                    if let Some(f) = &ui_font {
                        let p = coll_fade.progress();
                        let ox = (1.0 - p) * -40.0;
                        let h = 26.0 + 15.0 * collections.len() as f32;
                        draw_rectangle(8.0 + ox, 64.0, 520.0, h, with_alpha(Color::from_rgba(0, 0, 0, 180), p));
                        let mut y = 80.0;
                        f.draw(&format!("{}  [O]", lbl_collections), 14.0 + ox, y, 0.8, with_alpha(Color::from_rgba(255, 214, 90, 255), p));
                        y += 15.0;
                        let have: std::collections::HashSet<&str> =
                            g.objects.iter().map(|o| o.name.as_str()).collect();
                        for c in &collections {
                            let title = lang.get(&c.loc_name).cloned().unwrap_or_else(|| c.name.clone());
                            let present = c.animals.iter().filter(|a| have.contains(a.as_str())).count();
                            let done = collection_progress.get(&c.name).copied().unwrap_or(0) > 0
                                || present == c.animals.len();
                            let col = if done {
                                Color::from_rgba(120, 255, 140, 255)
                            } else {
                                Color::from_rgba(235, 235, 235, 255)
                            };
                            f.draw(
                                &format!(
                                    "{} {} ({}/{})  {}",
                                    if done { "[x]" } else { "[ ]" },
                                    title,
                                    present,
                                    c.animals.len(),
                                    c.reward
                                ),
                                14.0 + ox, y, 0.62, with_alpha(col, p),
                            );
                            y += 15.0;
                        }
                    }
                }
                if let Some(si) = selected {
                    if let Some(o) = g.objects.get(si) {
                        let (ax, ay) = iso(o.x, o.y);
                        let r = 12.0 * scale.max(0.5);
                        draw_poly_lines(ax, ay + r * 0.4, 4, r, 45.0, 2.0, Color::from_rgba(255, 210, 60, 230));
                    }
                }

                // ---- HUD texts (drawn with the real bitmap font below) ----
                hud = String::new();
                if let Some(f) = &ui_font {
                    let bar_h = 58.0;
                    draw_rectangle(0.0, screen_height() - bar_h, screen_width(), bar_h, Color::from_rgba(0, 0, 0, 175));
                    let ty1 = screen_height() - bar_h + 8.0;
                    let ty2 = ty1 + 24.0;
                    let gold = Color::from_rgba(255, 214, 90, 255);
                    let who = profile.as_ref().map(|p| p.name.as_str()).unwrap_or("");
                    f.draw(
                        &format!("{}  {}: {}  Niv {}  XP {}", who, lbl_coins, g.coins, g.level, g.xp),
                        16.0, ty1, 0.85, gold,
                    );
                    let ready = g.ready_count(g.now_ms);
                    f.draw(
                        &format!("Recoltable: {} [C]", ready),
                        430.0, ty1, 0.85,
                        if ready > 0 { Color::from_rgba(120, 255, 140, 255) } else { WHITE },
                    );
                    if !shop.is_empty() {
                        let name = &shop[shop_idx];
                        let price = shop_price(name, &shop_prices, cat).unwrap_or(0);
                        let afford = if g.coins >= price as u64 { WHITE } else { Color::from_rgba(255, 120, 120, 255) };
                        let extra = match cat.production(name) {
                            Some(p) => format!("  +{} / {}m{:02}", p.coins, (p.timer_ms / 60000) % 60, (p.timer_ms / 1000) % 60),
                            None => String::new(),
                        };
                        f.draw(
                            &format!("Boutique [P] {}/{}: {}  {} pieces{}", shop_idx + 1, shop.len(), name, price, extra),
                            680.0, ty1, 0.85, afford,
                        );
                    }
                    let info = match selected {
                        Some(si) => {
                            let o = &g.objects[si];
                            let timer = if o.next_ready_ms == 0 {
                                String::new()
                            } else if o.next_ready_ms <= g.now_ms {
                                "  PRET".to_string()
                            } else {
                                let left = (o.next_ready_ms - g.now_ms) / 1000;
                                let rew = cat.production(&o.name).map(|p| p.coins).unwrap_or(0);
                                format!("  pret dans {}m{:02}s (+{})", left / 60, left % 60, rew)
                            };
                            format!("Selection: {} ({},{}){}{}  X vendre  fleches deplacer", o.name, o.x, o.y, timer,
                                if shop.contains(&o.name) { format!("  prix {}", shop_price(&o.name, &shop_prices, cat).unwrap_or(0)) } else { String::new() })
                        }
                        None => "Clic: recolter / selectionner / poser  P: boutique  C: recolter tout  O: collections  K: succes  S: sauvegarder  molette: zoom  clic droit: vue  F: echelle".to_string(),
                    };
                    f.draw(&info, 16.0, ty2, 0.7, Color::from_rgba(200, 220, 240, 255));
                    if (get_time() as f32) < save_flash_until {
                        let msg = if save_flash_ok { "Sauvegarde OK" } else { "Echec sauvegarde" };
                        let col = if save_flash_ok { Color::from_rgba(120, 255, 140, 255) } else { Color::from_rgba(255, 120, 120, 255) };
                        f.draw(msg, 16.0, ty2 + 22.0, 0.7, col);
                    }
                }
                // I1 measured corner elements (research/30 §5, confidence medium):
                // level badge, GOALS (bottom-left) and STUFF (bottom-right).
                if let Some(f) = &ui_font {
                    let hl = HudLayout::new(screen_width(), screen_height());
                    let ts = 0.62 * hl.sy * 0.72;
                    let goals = hl.rect(14.0, 442.0, 83.0, 511.0);
                    draw_rectangle(goals.x, goals.y, goals.w, goals.h, Color::from_rgba(240, 132, 26, 235));
                    draw_rectangle_lines(goals.x, goals.y, goals.w, goals.h, 2.0, Color::from_rgba(255, 220, 160, 230));
                    let qw = f.measure(&lbl_quests, ts);
                    f.draw(&lbl_quests, goals.x + (goals.w - qw) * 0.5, goals.y + goals.h * 0.62, ts, Color::from_rgba(255, 250, 230, 255));
                    let stuff = hl.rect(854.0, 458.0, 923.0, 508.0);
                    draw_rectangle(stuff.x, stuff.y, stuff.w, stuff.h, Color::from_rgba(58, 132, 214, 235));
                    draw_rectangle_lines(stuff.x, stuff.y, stuff.w, stuff.h, 2.0, Color::from_rgba(190, 225, 255, 230));
                    let sw = f.measure(&lbl_shop, ts);
                    f.draw(&lbl_shop, stuff.x + (stuff.w - sw) * 0.5, stuff.y + stuff.h * 0.62, ts, Color::from_rgba(255, 250, 230, 255));
                    let badge = hl.rect(65.0, 439.0, 96.0, 469.0);
                    let bx = badge.x + badge.w * 0.5;
                    let by = badge.y + badge.h * 0.5;
                    let r = badge.w.min(badge.h) * 0.46;
                    draw_circle(bx, by, r, Color::from_rgba(120, 84, 20, 255));
                    draw_circle(bx, by, r * 0.86, Color::from_rgba(255, 196, 48, 255));
                    draw_circle(bx, by, r * 0.66, Color::from_rgba(40, 74, 130, 255));
                    let lv = g.level.to_string();
                    let lw = f.measure(&lv, ts);
                    f.draw(&lv, bx - lw * 0.5, by + r * 0.42, ts, Color::from_rgba(255, 245, 210, 255));
                }
                // Fade-in after leaving the title screen (research/30 §9.4:
                // no timing in the binary, placeholder duration).
                let ep = enter_fade.progress();
                if ep < 1.0 {
                    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.65 * (1.0 - ep)));
                }
                if is_key_pressed(KeyCode::F) {
                    zoom = if (zoom - native_zoom).abs() < 0.01 { 1.0 } else { native_zoom };
                    offset = Vec2::ZERO;
                }
            } else if let Some(v) = &village {
                hud = format!("MAP fallback: {} objects (no catalog/game)", v.objects.len());
            } else {
                hud = "WORLD  (start.data not found in cache/amz)".to_string();
            }
        } else if mode == 0 || header.is_none() {
            // Atlas mode
            let fit = (screen_width() / atlas.w).min(screen_height() / atlas.h) * 0.9;
            let scale = fit * zoom;
            let w = atlas.w * scale;
            let h = atlas.h * scale;
            let pos = vec2(
                (screen_width() - w) / 2.0 + offset.x,
                (screen_height() - h) / 2.0 + offset.y,
            );
            draw_texture_ex(
                &atlas.texture,
                pos.x,
                pos.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    ..Default::default()
                },
            );
            hud = format!(
                "ATLAS [{} / {}]  {}   {}x{}   zoom {:.2}x   (TAB sprite/map, LEFT/RIGHT atlas, wheel zoom, drag pan, F reset)",
                index + 1, atlases.len(), atlas.name, atlas.w, atlas.h, zoom
            );
            if is_key_pressed(KeyCode::F) {
                zoom = 1.0;
                offset = Vec2::ZERO;
            }
        } else {
            // Sprite mode
            let h = header.unwrap();
            // Pick current frame from animation (if any) or direct frame index.
            let (mut cur_frame, off) = if let Some(anim) = h.anims.get(anim_idx) {
                let start = anim.first_aframe as usize;
                let count = anim.aframe_count as usize;
                // advance clock
                if !paused {
                    anim_clock += get_frame_time();
                }
                let mut total = 0.0f32;
                let mut chosen = 0usize;
                let mut coff = (0i16, 0i16);
                let mut acc = 0.0f32;
                for i in 0..count {
                    if let Some(af) = h.aframes.get(start + i) {
                        let t = (af.time.max(1) as f32) / 30.0;
                        total += t;
                        if anim_clock >= acc && anim_clock < acc + t {
                            chosen = af.frame as usize;
                            coff = (af.x, af.y);
                        }
                        acc += t;
                    }
                }
                if anim_clock > total && total > 0.0 {
                    anim_clock %= total;
                }
                (chosen, vec2(coff.0 as f32, coff.1 as f32))
            } else {
                let f = frame_idx % n_frames.max(1);
                (f, Vec2::ZERO)
            };
            if cur_frame >= n_frames {
                cur_frame = 0;
            }
            if is_key_pressed(KeyCode::F) {
                zoom = 1.0;
                offset = Vec2::ZERO;
            }
            let bounds = h.frames.get(cur_frame).and_then(|f| f.bounds);
            let (bw, bh, bx, by) = match bounds {
                Some(b) => (b.w as f32, b.h as f32, b.x as f32, b.y as f32),
                None => (atlas.w, atlas.h, 0.0, 0.0),
            };
            let fit = (screen_width() * 0.8 / bw.max(1.0)).min(screen_height() * 0.8 / bh.max(1.0));
            let scale = (fit * zoom * 4.0).round() / 4.0;
            let origin = vec2(
                screen_width() / 2.0 - (bw / 2.0 + bx) * scale + offset.x + off.x * scale,
                screen_height() / 2.0 - (bh / 2.0 + by) * scale + offset.y + off.y * scale,
            );
            // subtle frame reference box
            draw_rectangle_lines(
                origin.x + bx * scale,
                origin.y + by * scale,
                bw * scale,
                bh * scale,
                1.0,
                Color::from_rgba(80, 90, 110, 180),
            );
            draw_frame(h, &atlas.texture, cur_frame, origin, scale, WHITE);
            hud = format!(
                "SPRITE [{} / {}]  {}   anim {}/{}  frame {}/{}   bounds {}x{}  scale {:.2}  {}   (TAB atlas, LEFT/RIGHT sprite, UP/DOWN anim, SPACE pause)",
                index + 1, atlases.len(), atlas.name, anim_idx + 1, n_anims.max(1),
                cur_frame + 1, n_frames.max(1), bw as i32, bh as i32, scale,
                if paused { "PAUSED" } else { "" }
            );
            if n_anims == 0 && is_key_pressed(KeyCode::Down) && n_frames > 0 {
                frame_idx = (frame_idx + 1) % n_frames;
            }
            if n_anims == 0 && is_key_pressed(KeyCode::Up) && n_frames > 0 {
                frame_idx = (frame_idx + n_frames - 1) % n_frames;
            }
        }

        // HUD bar (legacy text for modes 0/1, bitmap font when available)
        if !hud.is_empty() {
            draw_rectangle(0.0, 0.0, screen_width(), 30.0, Color::from_rgba(0, 0, 0, 170));
            if let Some(f) = &ui_font {
                f.draw(&hud, 12.0, 4.0, 0.7, WHITE);
            } else {
                draw_text(&hud, 10.0, 21.0, 18.0, WHITE);
            }
        }
        extensions.draw();
        if monitor.frame(game.as_ref(), selected, zoom, offset) { break; }
        next_frame().await;
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Ice Age Village: Reborn — atlas viewer".into(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;

    #[test]
    fn glyph_map_reverse_skips_markers_and_keeps_first_frame() {
        let json = r#"{"schema":1,"atlases":{"1_000":{"mapping":[null,null,32,65,65,1040]}}}"#;
        let map = parse_glyph_map(json, "1_000").unwrap();
        assert_eq!(map.get(&' '), Some(&2));
        assert_eq!(map.get(&'A'), Some(&3));
        assert_eq!(map.get(&'А'), Some(&5));
        assert_eq!(map.len(), 3);
        assert!(parse_glyph_map(r#"{"schema":2,"atlases":{}}"#, "1_000").is_none());
        assert!(parse_glyph_map(json, "3_000").is_none());
    }

    #[test]
    fn fade_moves_toward_target_and_eases() {
        let mut f = Fade::default();
        assert!(!f.visible());
        f.set(true);
        assert!(f.visible());
        f.update(UI_TRANSITION_SECS / 2.0);
        assert!((f.progress() - 0.75).abs() < 1e-6);
        f.update(UI_TRANSITION_SECS);
        assert_eq!(f.progress(), 1.0);
        f.set(false);
        f.update(UI_TRANSITION_SECS * 2.0);
        assert_eq!(f.progress(), 0.0);
        assert!(!f.visible());
    }

    #[test]
    fn hud_layout_scales_measured_boxes() {
        let h = HudLayout::new(HUD_CAPTURE_W, HUD_CAPTURE_H);
        let goals = h.rect(14.0, 442.0, 83.0, 511.0);
        assert_eq!((goals.x, goals.y, goals.w, goals.h), (14.0, 442.0, 69.0, 69.0));
        let d = HudLayout::new(HUD_CAPTURE_W * 2.0, HUD_CAPTURE_H * 2.0);
        let stuff = d.rect(854.0, 458.0, 923.0, 508.0);
        assert_eq!((stuff.x, stuff.y, stuff.w, stuff.h), (1708.0, 916.0, 138.0, 100.0));
    }
}
