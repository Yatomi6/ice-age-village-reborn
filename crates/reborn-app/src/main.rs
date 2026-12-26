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
//!   F8               mute / unmute audio, - / = volume

mod diagnostics;
macro_rules! event {
    ($level:expr, $($arg:tt)*) => { crate::diagnostics::log($level, format_args!($($arg)*)) };
}
mod mods;
#[cfg(test)]
mod mutations;
mod progress;
mod transaction;
mod textures;

use macroquad::audio::{
    load_sound, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use macroquad::prelude::*;
use reborn_core::audio::{
    ActiveCue, AmbientRoll, AudioModel, Bank, Command, Cue, GameplaySound, GameplayTransition,
    PlaybackBehaviour, PlaybackStatus, RandomEvent, RandomInputs, VillageFrame, World as AudioWorld,
    BANK_RULES,
};
use reborn_core::breeding::Nursery;
use reborn_core::collections::{AchievementLog, CollectionLog, World as CollWorld};
use reborn_core::game::{self, Blocks, Initial, Session, Tables};
use reborn_core::minigames::{
    Confidence, GamePhase, KungFuPhase, MiniGame, PlayMode, RewardScale, RunResult, RunState,
    RunStats, Sourced, UnlockRules,
};
use reborn_core::progression::{
    check_element_unlock, check_quest_prereqs, check_unlock_tier, level_up_coin_benefit,
    parse_unlock_tiers, LevelCurve, LevelUp, LevelUpPolicy, Progression, UnlockRefusal, UnlockTier,
    VipLabels,
};
use reborn_core::simulation::{Commerce, Placement, Simulation, Site, Stage, Vip};
use reborn_core::village::{Grid, Mask, Rect as GridRect};
use reborn_core::{Catalog, Game, QuestLog};
use reborn_formats::breeding::{BreedingFile, NurserySlot};
use reborn_formats::bsprite::{decode_bsprite, parse_bsprite_header, BspriteHeader};
use reborn_formats::quests::QuestDef;
use reborn_formats::save::{encode_quests, parse_player, parse_quests, PlayerProfile, SaveFile};
use reborn_formats::shop::{parse_inventory_save, parse_market_prices};
use reborn_formats::tables::{
    level_steps, parse_elements, parse_frenzy_config, parse_indexed_floats, parse_level_progress,
    parse_levels, parse_shop_entries, sprite_archive, ShopEntry,
};
use reborn_formats::vip::{parse_vip_benefits, VipBenefitDef};
use reborn_formats::village::{parse_village, Village};
use reborn_render::{
    compose, Align, Atlas as RenderAtlas, Content, Draw as RenderDraw, Effect, Font as RenderFont,
    Hud, Item, Rect as RenderRect, Transition, Viewport,
};
use std::collections::HashMap;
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
        match load_image(&p.to_string_lossy()).await {
            Ok(mut image) => {
                textures::prepare(&mut image, header.as_ref().and_then(|h| h.pixel_format));
                let tex = Texture2D::from_image(&image);
                tex.set_filter(FilterMode::Nearest);
                let w = tex.width();
                let h = tex.height();
                out.push(Atlas {
                    name,
                    texture: tex,
                    w,
                    h,
                    header,
                });
            }
            Err(e) => event!(2, "failed to load {}: {}", p.display(), e),
        }
    }
    out
}

/// Animation tick chosen by the client: 30 fps for the sprite viewer (matching
/// the previous `/30.0` timing), 1 ms for the village (the previous player
/// treated `AFrame.time` as milliseconds). Confidence low on the native tick.
const SPRITE_TICK_MS: u32 = 33;
const WORLD_TICK_MS: u32 = 1;

/// Identity viewport for screen-space HUD panels (1 px reference = 1 px window).
fn screen_view(w: f32, h: f32) -> Option<Viewport> {
    Viewport::new(
        [w.max(1.0) as u32, h.max(1.0) as u32],
        [w.max(1.0) as u32, h.max(1.0) as u32],
    )
}

/// Sheet registry for `reborn_render`: ids below `cache.len()` are cache
/// atlases, the rest are lazily decoded blobs from `REBORN_EXTRACTED`.
fn render_atlas<'a>(cache: &'a [Atlas], extra: &'a [Atlas], id: usize) -> Option<RenderAtlas<'a>> {
    if id < cache.len() {
        Some(RenderAtlas {
            id: id as u32,
            header: cache[id].header.as_ref()?,
        })
    } else {
        let j = id - cache.len();
        Some(RenderAtlas {
            id: id as u32,
            header: extra.get(j)?.header.as_ref()?,
        })
    }
}

fn sheet_texture<'a>(cache: &'a [Atlas], extra: &'a [Atlas], id: u32) -> Option<&'a Texture2D> {
    let i = id as usize;
    if i < cache.len() {
        Some(&cache[i].texture)
    } else {
        extra.get(i - cache.len()).map(|a| &a.texture)
    }
}

/// Draw the commands produced by `reborn_render::compose`. Source rects are in
/// atlas pixels; destination rects are in window pixels, with the quarter turn
/// already reflected in the bounding box.
fn flush_draws(cache: &[Atlas], extra: &[Atlas], draws: &[RenderDraw], tint: Color) {
    for d in draws {
        let Some(tex) = sheet_texture(cache, extra, d.texture) else {
            continue;
        };
        let color = Color::new(tint.r, tint.g, tint.b, tint.a * d.alpha);
        let source = Some(Rect::new(
            d.source.origin[0],
            d.source.origin[1],
            d.source.size[0],
            d.source.size[1],
        ));
        let dest = d.destination;
        let (dest_size, x, y, rotation, pivot) = if d.flags & 4 != 0 {
            // Clockwise quarter turn: `destination` is the rotated bounding box.
            let size = vec2(dest.size[1], dest.size[0]);
            let center = vec2(
                dest.origin[0] + dest.size[0] / 2.0,
                dest.origin[1] + dest.size[1] / 2.0,
            );
            (
                Some(size),
                center.x - size.x / 2.0,
                center.y - size.y / 2.0,
                std::f32::consts::FRAC_PI_2,
                Some(center),
            )
        } else {
            (
                Some(vec2(dest.size[0], dest.size[1])),
                dest.origin[0],
                dest.origin[1],
                0.0,
                None,
            )
        };
        draw_texture_ex(
            tex,
            x,
            y,
            color,
            DrawTextureParams {
                dest_size,
                source,
                rotation,
                flip_x: d.flags & 1 != 0,
                flip_y: d.flags & 2 != 0,
                pivot,
            },
        );
    }
}

fn draw_items(cache: &[Atlas], extra: &[Atlas], view: Viewport, items: &[Item<'_>], tint: Color) {
    let draws = compose(view, items);
    flush_draws(cache, extra, &draws, tint);
}

/// One text run through `reborn_render::Font` (Unicode code points mapped to
/// BSPRITE glyph frames). `origin` is the first-line pen in view pixels.
#[allow(clippy::too_many_arguments)]
fn draw_label_effect(
    cache: &[Atlas],
    extra: &[Atlas],
    view: Viewport,
    font: &RenderFont,
    text: &str,
    origin: [f32; 2],
    scale: f32,
    color: Color,
    align: Align,
    effect: Effect,
) {
    let mut item = Item::new(Content::Text(font, text, align), origin);
    item.scale = [scale, scale];
    item.effect = effect;
    draw_items(cache, extra, view, &[item], color);
}

#[allow(clippy::too_many_arguments)]
fn draw_label(
    cache: &[Atlas],
    extra: &[Atlas],
    view: Viewport,
    font: &RenderFont,
    text: &str,
    origin: [f32; 2],
    scale: f32,
    color: Color,
    align: Align,
) {
    draw_label_effect(
        cache,
        extra,
        view,
        font,
        text,
        origin,
        scale,
        color,
        align,
        Effect::VISIBLE,
    );
}

/// Project a reference-space `reborn_render` box into window pixels.
fn hud_rect(view: Viewport, rect: RenderRect) -> Rect {
    let p = view.project(rect);
    Rect::new(p.origin[0], p.origin[1], p.size[0], p.size[1])
}

/// Viewport and per-axis scale of the measured 938x522 HUD reference.
fn hud_viewport(w: f32, h: f32) -> Option<(Viewport, [f32; 2])> {
    let view = Viewport::hud([w.max(1.0) as u32, h.max(1.0) as u32])?;
    let unit = view.project(RenderRect {
        origin: [0., 0.],
        size: [1., 1.],
    });
    Some((view, unit.size))
}

/// Resolved element sprite: render sheet id and animation index (`21_001`).
#[derive(Clone, Copy)]
struct SpriteRef {
    sheet: usize,
    anim: usize,
}

struct WorldObj {
    x: i32,
    y: i32,
}

struct World {
    objects: Vec<WorldObj>,
    /// element name -> resolved sprite (or None when no atlas exists).
    sprites: HashMap<String, Option<SpriteRef>>,
    unresolved: usize,
    /// full element table (21_001) for lazy sprite resolution.
    elems: HashMap<String, reborn_formats::tables::ElementDef>,
    /// logical blob name (`50_007.bin`) -> cache atlas index.
    cache_index: HashMap<String, usize>,
    /// blobs decoded from `REBORN_EXTRACTED` when the cache lacks them.
    extra: Vec<Atlas>,
    cache_len: usize,
    extracted: PathBuf,
}

/// Cache texture names use the `50.pak_007` form while element sprite ids use
/// `50_007.bin`; normalise both to the logical blob name.
fn blob_name(stem: &str) -> String {
    match stem.split_once(".pak_") {
        Some((archive, slot)) => format!("{archive}_{slot}.bin"),
        None => format!("{stem}.bin"),
    }
}

impl World {
    /// Resolve the sprite of any element on demand (animals bought from the
    /// shop, objects coming from a save, ...).
    fn resolve(&mut self, name: &str) -> Option<SpriteRef> {
        if let Some(r) = self.sprites.get(name) {
            return *r;
        }
        let resolved = self.load_sprite(name);
        self.sprites.insert(name.to_string(), resolved);
        resolved
    }

    fn load_sprite(&mut self, name: &str) -> Option<SpriteRef> {
        let e = self.elems.get(name)?.clone();
        let blob = sprite_archive(e.sprite_id)?;
        let anim = e.anim as usize;
        let sheet = if let Some(&i) = self.cache_index.get(&blob) {
            i
        } else if let Some(j) = self.extra.iter().position(|a| a.name == blob) {
            self.cache_len + j
        } else {
            let path = find_blob(&self.extracted, &blob)?;
            let data = std::fs::read(&path).ok()?;
            let img = decode_bsprite(&data)?;
            let header = img.header;
            let (w, h) = (img.width as u16, img.height as u16);
            let image = Image {
                bytes: img.rgba,
                width: w,
                height: h,
            };
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Nearest);
            self.extra.push(Atlas {
                name: blob,
                texture,
                w: w as f32,
                h: h as f32,
                header: Some(header),
            });
            self.cache_len + self.extra.len() - 1
        };
        Some(SpriteRef { sheet, anim })
    }

    fn has_sprite_source(&self, sprite_id: u16) -> bool {
        sprite_archive(sprite_id)
            .map(|b| self.cache_index.contains_key(&b) || find_blob(&self.extracted, &b).is_some())
            .unwrap_or(false)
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

fn load_world(cache: &Path, atlases: &[Atlas]) -> Option<World> {
    let table = std::fs::read(cache.join("tables/21_001.bin")).ok()?;
    let elems = parse_elements(&table)?;
    let text = std::fs::read_to_string(cache.join("amz/start.data")).ok()?;
    let village = parse_village(&text).ok()?;
    let extracted = std::env::var("REBORN_EXTRACTED")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join("iav-extracted"));
    let mut cache_index = HashMap::new();
    for (i, a) in atlases.iter().enumerate() {
        if a.header.is_some() {
            if let Some(stem) = a.name.strip_suffix(".png") {
                cache_index.entry(blob_name(stem)).or_insert(i);
            }
        }
    }

    let mut world = World {
        objects: Vec::new(),
        sprites: HashMap::new(),
        unresolved: 0,
        elems: elems.into_iter().map(|e| (e.name.clone(), e)).collect(),
        cache_index,
        extra: Vec::new(),
        cache_len: atlases.len(),
        extracted,
    };

    for o in &village.objects {
        if world.resolve(&o.name).is_none() {
            world.unresolved += 1;
        }
        world.objects.push(WorldObj { x: o.x, y: o.y });
    }
    Some(world)
}

/// Decoded schema-1 glyph map (`<cache>/fonts/glyph-map.json`, `research/25`)
/// in frame order for `reborn_render::Font`. Frames 0 and 1 are advance
/// markers; `Font::new` skips them. Confidence high on the exported table.
fn parse_glyph_mapping(json: &str, atlas: &str) -> Option<Vec<Option<u32>>> {
    let doc: serde_json::Value = serde_json::from_str(json).ok()?;
    if doc.get("schema")?.as_u64()? != 1 {
        return None;
    }
    let mapping = doc.get("atlases")?.get(atlas)?.get("mapping")?.as_array()?;
    let out: Vec<Option<u32>> = mapping
        .iter()
        .map(|cp| cp.as_u64().and_then(|v| u32::try_from(v).ok()))
        .collect();
    if out.iter().skip(2).any(|cp| cp.is_some()) {
        Some(out)
    } else {
        None
    }
}

/// Pen advances by frame from the leading marker FModule (`x` of the
/// `module == 0` advance entry, `research/25`). Frames without a marker use
/// the mean advance as fallback gap. Confidence medium on the fallback.
fn font_advances(header: &BspriteHeader) -> (Vec<f32>, f32) {
    let raw: Vec<Option<f32>> = header
        .frames
        .iter()
        .map(|f| {
            let start = f.first_fmodule as usize;
            let count = f.fmodule_count as usize;
            header
                .fmodules
                .get(start..start + count)
                .and_then(|fms| fms.first())
                .filter(|fm| fm.module == 0)
                .map(|fm| fm.x as f32)
        })
        .collect();
    let known: Vec<f32> = raw.iter().filter_map(|v| *v).filter(|v| *v > 0.0).collect();
    let gap = if known.is_empty() {
        6.0
    } else {
        known.iter().sum::<f32>() / known.len() as f32
    };
    let advances = raw.into_iter().map(|v| v.unwrap_or(gap)).collect();
    (advances, gap)
}

/// Owned inputs for the UI font, kept alive next to the borrowed `Font`.
struct FontSource {
    atlas: usize,
    mapping: Option<Vec<Option<u32>>>,
    advances: Vec<f32>,
    gap: f32,
    line_height: f32,
}

fn load_font_source(cache_dir: &Path, atlases: &[Atlas]) -> Option<FontSource> {
    let atlas = atlases
        .iter()
        .position(|a| a.name == "1_000.png" && a.header.is_some())?;
    let header = atlases[atlas].header.as_ref()?;
    let mapping = std::fs::read_to_string(cache_dir.join("fonts/glyph-map.json"))
        .ok()
        .and_then(|json| parse_glyph_mapping(&json, "1_000"));
    let (advances, gap) = font_advances(header);
    // Line height is a placeholder: the app renders single lines; the glyph
    // cell is 51 px and `1_000` has no recovered native line spacing.
    let line_height = 24.0;
    Some(FontSource {
        atlas,
        mapping,
        advances,
        gap,
        line_height,
    })
}

/// Panel transition backed by `reborn_render::Transition::PANEL` (D2
/// provisional 220 ms fade + 40 px slide, `research/30` §11, low confidence).
#[derive(Clone, Copy)]
struct Fade {
    elapsed_ms: u64,
    open: bool,
}

impl Default for Fade {
    fn default() -> Self {
        Self {
            elapsed_ms: Transition::PANEL.duration_ms,
            open: false,
        }
    }
}

impl Fade {
    fn set(&mut self, open: bool) {
        if open != self.open {
            self.open = open;
            self.elapsed_ms = 0;
        }
    }

    fn visible(&self) -> bool {
        self.open || self.elapsed_ms < Transition::PANEL.duration_ms
    }

    fn update(&mut self, dt: f32) {
        let elapsed = self.elapsed_ms + (dt.max(0.0) * 1000.0) as u64;
        self.elapsed_ms = elapsed.min(Transition::PANEL.duration_ms);
    }

    fn effect(&self) -> Effect {
        Transition::PANEL.sample(self.elapsed_ms, self.open)
    }

    #[cfg(test)]
    fn progress(&self) -> f32 {
        self.effect().alpha
    }
}

fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

// =====================================================================
// Audio (N1/N2/N3/N4) : lecture des WAV du cache local pilotée par le
// modèle déterministe `reborn_core::audio`. Les labels, boucles, banques et
// événements aléatoires viennent des tables locales (`<cache>/audio/manifest.tsv`
// et `soundpack` XML des splits AMZ). Sans cache audio, le client reste muet.
// =====================================================================

/// Ligne de `<cache>/audio/manifest.tsv` (6 colonnes sans en-tête, research/41).
#[derive(Debug, Clone, PartialEq, Eq)]
struct AudioMeta {
    label: String,
    wav: String,
    looping: bool,
    bank: String,
    group: String,
}

fn parse_audio_manifest(text: &str) -> Vec<AudioMeta> {
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 2 {
            continue;
        }
        let col = |i: usize| cols.get(i).copied().unwrap_or("").trim();
        out.push(AudioMeta {
            label: col(0).to_string(),
            wav: col(1).to_string(),
            looping: col(2).eq_ignore_ascii_case("yes"),
            bank: col(4).to_string(),
            group: col(5).to_string(),
        });
    }
    out
}

fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Lit le `soundpack` XML embarqué dans `amz/20.split_0001..0006` (N1,
/// research/34 §3). Retourne `None` si le cache local ne le contient pas.
fn load_soundpack_xml(cache: &Path) -> Option<String> {
    let dir = cache.join("amz");
    let mut blob = Vec::new();
    for i in 1..=6 {
        let part = std::fs::read(dir.join(format!("20.split_{:04}", i))).ok()?;
        blob.extend_from_slice(&part);
    }
    let start = find_subslice(&blob, b"<?xml")?;
    let tail = &blob[start..];
    let end = find_subslice(tail, b"</soundpack>")? + "</soundpack>".len();
    Some(String::from_utf8_lossy(&tail[..end]).into_owned())
}

fn xml_attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{}=\"", name);
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

/// Entrées `<event label="…" value="a,b,…"/>` du soundpack (N1).
fn parse_soundpack_events(xml: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<event ") {
        let tag_start = pos + "<event ".len();
        let Some(end) = rest[tag_start..].find('>') else {
            break;
        };
        let tag = rest[tag_start..tag_start + end].to_string();
        rest = &rest[tag_start + end + 1..];
        let Some(label) = xml_attr(&tag, "label") else {
            continue;
        };
        let candidates: Vec<String> = xml_attr(&tag, "value")
            .unwrap_or_default()
            .split(',')
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .collect();
        out.push((label.trim().to_string(), candidates));
    }
    out
}

/// Banque N2 à partir du nom de colonne `bank` du manifeste (N3).
fn bank_from_name(name: &str) -> Option<Bank> {
    match name.trim().to_ascii_uppercase().as_str() {
        "DEFAULT" => Some(Bank::Default),
        "MUSIC" => Some(Bank::Music),
        "MC" => Some(Bank::Mc),
        "OBJECT" => Some(Bank::Object),
        "AMB" => Some(Bank::Amb),
        "P_AMB" => Some(Bank::PersonalAmbience),
        "NPC" => Some(Bank::Npc),
        "UI" => Some(Bank::Ui),
        "ANIMAL" => Some(Bank::Animal),
        _ => None,
    }
}

/// Durée de vie estimée d'un one-shot dans le suivi des limites de banque
/// (macroquad n'expose pas la fin de lecture). Valeur cliente, pas N1.
const AUDIO_ONESHOT_TTL_MS: u64 = 5_000;
const AUDIO_BASE_VOLUME: f32 = 0.7;

/// Tirage pseudo-aléatoire local pour les entrées que le modèle N2 attend du
/// client (délais carte/ambiance, espèce, choix d'un son d'événement).
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self((seed ^ 0x9e37_79b9_7f4a_7c15) | 1)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        if hi <= lo {
            return lo;
        }
        lo + self.next_u64() % (hi - lo + 1)
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    fn coin(&mut self) -> bool {
        self.next_u64() & 1 == 0
    }
}

#[derive(Debug, Clone, Copy)]
struct AudioFade {
    started_ms: u64,
    fade_ms: u32,
    from_volume: f32,
}

struct AudioInstance {
    label: String,
    cue: Option<Cue>,
    looping: bool,
    bank: Option<Bank>,
    base_volume: f32,
    started_ms: u64,
    fade: Option<AudioFade>,
}

struct AudioEngine {
    sounds: HashMap<String, Sound>,
    meta: HashMap<String, AudioMeta>,
    events: HashMap<String, Vec<String>>,
    model: AudioModel,
    instances: Vec<AudioInstance>,
    rng: Rng,
    master: f32,
    music_gain: f32,
    ambience_gain: f32,
    sfx_gain: f32,
    muted: bool,
    missing_events: Vec<String>,
}

const MAP_CUES: [Cue; 8] = [
    Cue::Map1,
    Cue::Map2,
    Cue::Map3,
    Cue::Map4,
    Cue::Map5,
    Cue::Map6,
    Cue::Map7,
    Cue::Map8,
];

impl AudioEngine {
    /// Charge les WAV listés par `<cache>/audio/manifest.tsv` et les
    /// événements aléatoires du soundpack. Retourne `None` (repli silencieux)
    /// quand le cache audio est absent ou illisible.
    async fn load(cache: &Path) -> Option<Self> {
        let dir = cache.join("audio");
        let manifest = std::fs::read_to_string(dir.join("manifest.tsv")).ok()?;
        let rows = parse_audio_manifest(&manifest);
        if rows.is_empty() {
            return None;
        }
        let mut sounds = HashMap::new();
        let mut meta = HashMap::new();
        for row in rows {
            let path = dir.join(&row.wav);
            let Some(p) = path.to_str() else { continue };
            match load_sound(p).await {
                Ok(snd) => {
                    // N3 : résolution insensible à la casse (écarts de tables).
                    let key = row.label.trim().to_ascii_lowercase();
                    sounds.insert(key.clone(), snd);
                    meta.insert(key, row);
                }
                Err(e) => event!(2, "audio: échec chargement {}: {}", path.display(), e),
            }
        }
        if sounds.is_empty() {
            return None;
        }
        let mut events = HashMap::new();
        if let Some(xml) = load_soundpack_xml(cache) {
            for (label, candidates) in parse_soundpack_events(&xml) {
                events.insert(label.trim().to_ascii_lowercase(), candidates);
            }
        }
        let seed = std::env::var("REBORN_AUDIO_SEED")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(now_ms);
        let master = std::env::var("REBORN_AUDIO_VOLUME")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(AUDIO_BASE_VOLUME)
            .clamp(0.0, 1.0);
        let muted = std::env::var("REBORN_AUDIO_MUTE")
            .map(|v| v != "0")
            .unwrap_or(false);
        event!(
            3,
            "audio: {} sons, {} événements aléatoires, volume {:.2}{}",
            sounds.len(),
            events.len(),
            master,
            if muted { " (muet)" } else { "" }
        );
        Some(Self {
            sounds,
            meta,
            events,
            model: AudioModel::default(),
            instances: Vec::new(),
            rng: Rng::new(seed),
            master,
            music_gain: 1.0,
            ambience_gain: 1.0,
            sfx_gain: 1.0,
            muted,
            missing_events: Vec::new(),
        })
    }

    fn family_gain(&self, bank: Option<Bank>) -> f32 {
        match bank {
            Some(Bank::Music) => self.music_gain,
            Some(Bank::Amb) | Some(Bank::PersonalAmbience) => self.ambience_gain,
            _ => self.sfx_gain,
        }
    }

    fn gain(&self, bank: Option<Bank>) -> f32 {
        if self.muted {
            0.0
        } else {
            self.master * self.family_gain(bank)
        }
    }

    /// `IsMusicEnabled` (N1, `0x742a10`) : le groupe MUSIC est audible.
    fn music_enabled(&self) -> bool {
        !self.muted && self.master > 0.0 && self.music_gain > 0.0
    }

    fn adjust_volume(&mut self, delta: f32) {
        self.master = (self.master + delta).clamp(0.0, 1.0);
        if self.master > 0.0 {
            self.muted = false;
        }
        self.apply_volumes();
        event!(
            3,
            "audio: volume {:.2}{}",
            self.master,
            if self.muted { " (muet)" } else { "" }
        );
    }

    fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        self.apply_volumes();
        event!(3, "audio: {}", if self.muted { "muet" } else { "actif" });
    }

    fn apply_volumes(&mut self) {
        for inst in &self.instances {
            if inst.fade.is_some() {
                continue;
            }
            let volume = (inst.base_volume * self.gain(inst.bank)).clamp(0.0, 1.0);
            if let Some(s) = self.sounds.get(&inst.label) {
                set_sound_volume(s, volume);
            }
        }
    }

    fn active_cues(&self) -> Vec<ActiveCue> {
        self.instances
            .iter()
            .filter_map(|i| {
                i.cue.map(|cue| ActiveCue {
                    cue,
                    status: PlaybackStatus::Playing,
                })
            })
            .collect()
    }

    /// Applique une commande du modèle N2 (musiques, ambiances, effets).
    fn apply(&mut self, command: Command, now_ms: u64) {
        match command {
            Command::Play { cue, looping } => self.start_cue(cue, looping, false, now_ms),
            Command::PlayIfNotPlaying { cue, looping } => self.start_cue(cue, looping, true, now_ms),
            Command::Stop { cue, fade_ms } => self.stop_cue(cue, fade_ms, now_ms),
            Command::Resume { cue } => {
                if !self.instances.iter().any(|i| i.cue == Some(cue)) {
                    self.start_cue(cue, None, false, now_ms);
                }
            }
            Command::PlayEvent { event, looping } => self.start_event(event, looping, now_ms),
        }
    }

    fn reserve_bank(&mut self, bank: Option<Bank>) -> bool {
        let Some(b) = bank else { return true };
        let Some(rule) = BANK_RULES.iter().find(|r| r.bank == b) else {
            return true;
        };
        let count = self
            .instances
            .iter()
            .filter(|i| i.bank == Some(b) && i.fade.is_none())
            .count();
        if count < rule.max_playbacks as usize {
            return true;
        }
        match rule.behaviour {
            PlaybackBehaviour::DoNothing => false,
            PlaybackBehaviour::StealOldest => {
                let oldest = self
                    .instances
                    .iter()
                    .enumerate()
                    .filter(|(_, i)| i.bank == Some(b) && i.fade.is_none())
                    .min_by_key(|(_, i)| i.started_ms)
                    .map(|(idx, _)| idx);
                if let Some(idx) = oldest {
                    self.halt_instance(idx);
                }
                true
            }
        }
    }

    fn halt_instance(&mut self, index: usize) {
        if index >= self.instances.len() {
            return;
        }
        let inst = self.instances.remove(index);
        if let Some(s) = self.sounds.get(&inst.label) {
            stop_sound(s);
        }
    }

    fn start_cue(&mut self, cue: Cue, looping: Option<bool>, if_not_playing: bool, now_ms: u64) {
        let label = cue.label().trim().to_ascii_lowercase();
        let meta = self.meta.get(&label).cloned();
        let looping_flag = looping.unwrap_or_else(|| meta.as_ref().map(|m| m.looping).unwrap_or(false));
        let active = self.instances.iter().any(|i| i.cue == Some(cue));
        if active && (if_not_playing || looping_flag) {
            return;
        }
        let Some(sound) = self.sounds.get(&label).cloned() else {
            return;
        };
        let bank = cue
            .bank()
            .or_else(|| meta.as_ref().and_then(|m| bank_from_name(&m.bank)));
        if !self.reserve_bank(bank) {
            return;
        }
        let volume = (self.gain(bank)).clamp(0.0, 1.0);
        play_sound(
            &sound,
            PlaySoundParams {
                looped: looping_flag,
                volume,
            },
        );
        self.instances.push(AudioInstance {
            label,
            cue: Some(cue),
            looping: looping_flag,
            bank,
            base_volume: 1.0,
            started_ms: now_ms,
            fade: None,
        });
    }

    fn start_event(&mut self, event: RandomEvent, looping: Option<bool>, now_ms: u64) {
        let key = event.label().trim().to_ascii_lowercase();
        let candidates = self.events.get(&key).cloned().unwrap_or_default();
        if candidates.is_empty() {
            if !self.missing_events.contains(&key) {
                self.missing_events.push(key.clone());
                event!(2, "audio: événement absent des tables locales: {}", key);
            }
            return;
        }
        let start = self.rng.below(candidates.len());
        let mut chosen = None;
        for step in 0..candidates.len() {
            let candidate = candidates[(start + step) % candidates.len()]
                .trim()
                .to_ascii_lowercase();
            if let Some(meta) = self.meta.get(&candidate) {
                if self.sounds.contains_key(&candidate) {
                    chosen = Some((candidate, meta.clone()));
                    break;
                }
            }
        }
        let Some((label, meta)) = chosen else {
            return;
        };
        let looping_flag = looping.unwrap_or(meta.looping);
        let bank = event
            .bank()
            .or_else(|| bank_from_name(&meta.bank));
        let Some(sound) = self.sounds.get(&label).cloned() else {
            return;
        };
        if !self.reserve_bank(bank) {
            return;
        }
        let volume = (self.gain(bank)).clamp(0.0, 1.0);
        play_sound(
            &sound,
            PlaySoundParams {
                looped: looping_flag,
                volume,
            },
        );
        self.instances.push(AudioInstance {
            label,
            cue: None,
            looping: looping_flag,
            bank,
            base_volume: 1.0,
            started_ms: now_ms,
            fade: None,
        });
    }

    fn stop_cue(&mut self, cue: Cue, fade_ms: u32, now_ms: u64) {
        let mut i = 0;
        while i < self.instances.len() {
            if self.instances[i].cue != Some(cue) {
                i += 1;
                continue;
            }
            if fade_ms == 0 {
                self.halt_instance(i);
                continue;
            }
            let gain = self.gain(self.instances[i].bank);
            let base = self.instances[i].base_volume;
            if self.instances[i].fade.is_none() {
                self.instances[i].fade = Some(AudioFade {
                    started_ms: now_ms,
                    fade_ms,
                    from_volume: base * gain,
                });
            }
            i += 1;
        }
    }

    fn stop_map_music(&mut self, fade_ms: u32, now_ms: u64) {
        for cue in MAP_CUES {
            self.stop_cue(cue, fade_ms, now_ms);
        }
    }

    fn stop_sid_dive(&mut self, fade_ms: u32, now_ms: u64) {
        for cue in [
            Cue::SidIntro,
            Cue::SidWater,
            Cue::DiveUnderwaterAmbience,
            Cue::DiveCountdown,
        ] {
            self.stop_cue(cue, fade_ms, now_ms);
        }
    }

    /// Progression des fondus et expiration des one-shots suivis.
    fn update(&mut self, now_ms: u64) {
        let mut i = 0;
        while i < self.instances.len() {
            if let Some(fade) = self.instances[i].fade {
                let elapsed = now_ms.saturating_sub(fade.started_ms);
                if elapsed >= fade.fade_ms as u64 {
                    self.halt_instance(i);
                    continue;
                }
                let k = 1.0 - elapsed as f32 / fade.fade_ms.max(1) as f32;
                let volume = (fade.from_volume * k).clamp(0.0, 1.0);
                if let Some(s) = self.sounds.get(&self.instances[i].label) {
                    set_sound_volume(s, volume);
                }
            } else if !self.instances[i].looping
                && now_ms.saturating_sub(self.instances[i].started_ms) > AUDIO_ONESHOT_TTL_MS
            {
                self.halt_instance(i);
                continue;
            }
            i += 1;
        }
    }

    /// Tick de la boucle village (N1 §4–5, N2 `tick_village`).
    fn tick_village(
        &mut self,
        now_ms: u64,
        screen_state: u32,
        world: AudioWorld,
        blocked: bool,
        dinosaurs_present: bool,
    ) {
        let random = RandomInputs {
            map_delay_ms: self.rng.range(5_000, 15_000),
            ambient_delay_ms: self.rng.range(20_000, 30_000),
            mammoth_or_sloth: if self.rng.coin() {
                AmbientRoll::Mammoth
            } else {
                AmbientRoll::Sloth
            },
        };
        let frame = VillageFrame {
            screen_state,
            world,
            blocked,
            dinosaurs_present,
        };
        let active = self.active_cues();
        match self.model.tick_village(now_ms, frame, random, &active) {
            Ok(commands) => {
                for command in commands {
                    self.apply(command, now_ms);
                }
            }
            Err(e) => event!(2, "audio: tick village refusé: {e:?}"),
        }
    }

    fn transition_screen(&mut self, to_state: u32, now_ms: u64) {
        for command in AudioModel::screen_transition(to_state) {
            self.apply(command, now_ms);
        }
    }

    fn gameplay_transition(&mut self, transition: GameplayTransition, now_ms: u64) {
        for command in AudioModel::gameplay_transition(transition, self.music_enabled()) {
            self.apply(command, now_ms);
        }
    }

    fn gameplay_sound(&mut self, sound: GameplaySound, now_ms: u64) {
        let command = AudioModel::trigger_gameplay_sound(sound);
        self.apply(command, now_ms);
    }

    fn stop_village_ambience(&mut self, now_ms: u64) {
        for command in AudioModel::stop_village_ambience() {
            self.apply(command, now_ms);
        }
    }

    /// Lecture directe d'un label des tables locales (sons d'entités `21_001`,
    /// sons UI du client), avec résolution insensible à la casse (N3).
    fn play_label(&mut self, label: &str, volume: f32) {
        self.play_with_bank(label, volume, None);
    }

    fn play_with_bank(&mut self, label: &str, volume: f32, bank: Option<Bank>) {
        let now_ms = now_ms();
        let key = label.trim().to_ascii_lowercase();
        if key.is_empty() {
            return;
        }
        let Some(meta) = self.meta.get(&key).cloned() else {
            return;
        };
        let Some(sound) = self.sounds.get(&key).cloned() else {
            return;
        };
        let bank = bank.or_else(|| bank_from_name(&meta.bank));
        if !self.reserve_bank(bank) {
            return;
        }
        let volume = volume.clamp(0.0, 1.0);
        play_sound(
            &sound,
            PlaySoundParams {
                looped: false,
                volume: (volume * self.gain(bank)).clamp(0.0, 1.0),
            },
        );
        self.instances.push(AudioInstance {
            label: key,
            cue: None,
            looping: false,
            bank,
            base_volume: volume,
            started_ms: now_ms,
            fade: None,
        });
    }
}

/// Main menu / title panel IDs (`FUN_004bcc38`, research/30 §3.1): IDs `0x0c`
/// and `0x12` trigger `m_title`. Confidence: high on IDs, medium on role.
const MAIN_MENU_PANELS: [u32; 2] = [0x0c, 0x12];

/// Localized `.LANG` label, falling back to an English default when the key
/// or the local cache is missing (research/30 §4).
fn label(lang: &HashMap<String, String>, key: &str, fallback: &str) -> String {
    lang.get(key)
        .cloned()
        .unwrap_or_else(|| fallback.to_string())
}

/// Effective shop price from `21_002` (E1, research/24 §3.1): `price2` when
/// non-zero, else `price`. Falls back to the core catalog if the canonical
/// table could not be parsed.
fn shop_price(name: &str, shop_prices: &HashMap<String, u32>, catalog: &Catalog) -> Option<u32> {
    shop_prices
        .get(name)
        .copied()
        .or_else(|| catalog.price(name))
}

/// Occupation bit for placed objects on the village grid (`research/26`
/// §Occupation: 0x02 = ground occupation). Shared by the sites of existing
/// save objects and by new placements so collisions stay consistent.
const GRID_OCCUPATION: u32 = 0x02;
const GRID_PLACE_MASK: Mask = Mask::Object(GRID_OCCUPATION);

/// Default `IceAgeMap` header (104 bytes) with the observed field at offset 8.
fn default_header() -> Vec<u8> {
    let mut h = vec![0u8; reborn_formats::save::HEADER_LEN];
    h[8..12].copy_from_slice(&10u32.to_le_bytes());
    h
}

/// Empty `IceAgeBreeding` save: slot 0 free (state 1, flag 0), slots 1-2
/// locked (state 0, flag 1), three zero padding bytes (`research/22`).
fn default_nursery() -> Vec<u8> {
    let mut slots: [NurserySlot; 3] = std::array::from_fn(|_| NurserySlot::empty());
    slots[0].flag = 0;
    slots[0].state = 1;
    BreedingFile {
        slots,
        padding: vec![0; 3],
    }
    .encode()
}

/// Fresh save map for a profile without `IceAgeMap`: start.data objects,
/// translated so their minimum coordinate sits at the grid origin. The real
/// mapping of `start.data` coordinates to the 98x98 tile grid is not decoded
/// yet (`research/26`), confidence low on the translation.
fn default_map_plain(village: Option<&Village>) -> Vec<u8> {
    let objects = match village {
        Some(v) if !v.objects.is_empty() => {
            let min_x = v.objects.iter().map(|o| o.x).min().unwrap_or(0);
            let min_y = v.objects.iter().map(|o| o.y).min().unwrap_or(0);
            v.objects
                .iter()
                .map(|o| reborn_formats::save::SaveObject {
                    name: o.name.clone(),
                    x: (o.x - min_x).clamp(0, i16::MAX as i32) as i16,
                    y: (o.y - min_y).clamp(0, i16::MAX as i32) as i16,
                    raw: [0u8; 18],
                })
                .collect()
        }
        _ => Vec::new(),
    };
    SaveFile {
        header: default_header(),
        objects,
    }
    .encode()
}

/// Build the occupied starting grid and one `Site` per map object in map order
/// (G2 requirement). Footprints come from the `21_001` element width/height
/// (fields decoded, confidence medium); dimensions default to 1x1 for elements
/// missing from the table (`panorama`, `land_lock` in the local save). The grid
/// covers at least the 98x98 original world (`research/26`) plus a 16-tile
/// placement margin.
fn build_grid_and_sites(map_plain: &[u8], catalog: &Catalog) -> Option<(Grid, Vec<Site>)> {
    let map = SaveFile::parse(map_plain)?;
    let mut specs = Vec::with_capacity(map.objects.len());
    let (mut w, mut h) = (98i32, 98i32);
    for o in &map.objects {
        let (ew, eh) = catalog
            .elements
            .get(&o.name)
            .map(|e| (e.width.max(1) as u32, e.height.max(1) as u32))
            .unwrap_or((1, 1));
        let x = i32::from(o.x);
        let y = i32::from(o.y);
        if x < 0 || y < 0 {
            return None;
        }
        w = w.max(x.saturating_add(ew as i32).saturating_add(16));
        h = h.max(y.saturating_add(eh as i32).saturating_add(16));
        specs.push((x, y, ew, eh));
    }
    let len = (w as usize).checked_mul(h as usize)?;
    let mut grid = Grid::new(w.max(1), h.max(1), vec![1u32; len])?;
    let mut sites = Vec::with_capacity(specs.len());
    for (x, y, ew, eh) in specs {
        let rect = GridRect {
            x,
            y,
            width: ew,
            height: eh,
        };
        grid.occupy(rect, GRID_OCCUPATION);
        sites.push(Site::new(rect, GRID_OCCUPATION));
    }
    Some((grid, sites))
}

/// Build the E3 market from `21_002` (short shipped layout), `21_000` indexed
/// floats for family discounts, no VIP benefits (level resolution from
/// `21_022` is not decoded) and the global sale default of 100 %
/// (`FUN_00668864`, `research/33` §1.2, confidence high).
fn build_commerce(cache: &Path, save_dir: &Path, catalog: &Catalog) -> Result<Commerce, String> {
    let bytes = std::fs::read(cache.join("tables/21_002.bin")).map_err(|e| e.to_string())?;
    let items = parse_market_prices(&bytes, false).ok_or("21_002 parse failed")?;
    let values = std::fs::read(cache.join("tables/21_000.bin"))
        .ok()
        .and_then(|d| parse_indexed_floats(&d))
        .unwrap_or_default();
    let mut commerce = Commerce::new(items, 100.0, &values, Vip::default())
        .map_err(|e| format!("commerce: {e:?}"))?;
    if let Ok(raw) = std::fs::read(save_dir.join("IceAgeInventory")) {
        if let Some(inv) = parse_inventory_save(&reborn_formats::xor32_decode(&raw)) {
            commerce = commerce
                .with_inventory(catalog, &inv)
                .map_err(|e| format!("inventory: {e:?}"))?;
        }
    }
    Ok(commerce)
}

/// `21_018` unlock levels (`research/28` §5.1, layout verified byte for byte,
/// confidence high). Missing entries disable the corresponding mini-game.
fn parse_unlock_rules(data: &[u8]) -> Option<UnlockRules> {
    let mut p = 4usize;
    let count = u32::from_le_bytes(data.get(0..4)?.try_into().ok()?) as usize;
    let read_str = |p: &mut usize| -> Option<String> {
        let len = u16::from_le_bytes(data.get(*p..*p + 2)?.try_into().ok()?) as usize;
        *p += 2;
        let s = std::str::from_utf8(data.get(*p..*p + len)?)
            .ok()?
            .to_string();
        *p += len;
        Some(s)
    };
    let read_u16 = |p: &mut usize| -> Option<u16> {
        let v = u16::from_le_bytes(data.get(*p..*p + 2)?.try_into().ok()?);
        *p += 2;
        Some(v)
    };
    let (mut kung, mut sid, mut dino, mut dino_free) = (None, None, None, None);
    for _ in 0..count {
        let name = read_str(&mut p)?;
        let _desc = read_str(&mut p)?;
        let _cat = read_str(&mut p)?;
        let _a = read_u16(&mut p)?;
        let _b = read_u16(&mut p)?;
        let _c = read_u16(&mut p)?;
        let level = read_u16(&mut p)? as u32;
        let n = read_u16(&mut p)? as usize;
        p = p.checked_add(n.checked_mul(2)?)?;
        if p > data.len() {
            return None;
        }
        match name.as_str() {
            "KUNG_FU_SCRAT" => kung = Some(level),
            "SID_DIVING_MINIGAME" => sid = Some(level),
            "DINO_WORLD" => dino = Some(level),
            "DINO_WORLD_UNLOCK" => dino_free = Some(level),
            _ => {}
        }
    }
    let src = "21_018 (research/28 §5.1)";
    Some(UnlockRules {
        kung_fu_scrat: Sourced::new(kung?, src, Confidence::High),
        sid_egg_rescue: Sourced::new(sid?, src, Confidence::High),
        dino_world_access: Sourced::new(dino?, src, Confidence::High),
        dino_world_free_unlock: Sourced::new(dino_free?, src, Confidence::High),
    })
}

// =====================================================================
// Progression (L2/L3) : niveau/XP, récompenses de niveau et conditions de
// déblocage via `reborn_core::progression`. Les valeurs viennent des tables
// locales du cache, jamais embarquées :
// - `21_011` : seuils d'XP par niveau (confiance haute) ;
// - `21_023` kind 14 + `21_025` : bonus de pièces à la montée de niveau
//   (confiance moyenne sur l'association, cf. L2) ;
// - `21_018` : paliers de déblocage des fonctionnalités (`level` haute
//   confiance, autres champs conservés bruts) ;
// - `21_002.category` : niveau minimum d'achat d'un élément en pièces
//   (confiance moyenne, `flags == 0` uniquement).
// Sans cache, l'affichage retombe sur le niveau/XP brut de `Game` et aucun
// déblocage n'est inventé.
// =====================================================================

#[derive(Default)]
struct ProgressionTables {
    curve: Option<LevelCurve>,
    benefits: Vec<VipBenefitDef>,
    labels: Option<VipLabels>,
    tiers: Vec<UnlockTier>,
    shop: HashMap<String, ShopEntry>,
}

fn load_progression_tables(cache: &Path) -> ProgressionTables {
    let curve = std::fs::read(cache.join("tables/21_011.bin"))
        .ok()
        .and_then(|d| LevelCurve::from_table(&d));
    let benefits = std::fs::read(cache.join("tables/21_023.bin"))
        .ok()
        .and_then(|d| parse_vip_benefits(&d))
        .unwrap_or_default();
    let labels = std::fs::read(cache.join("tables/21_025.bin"))
        .ok()
        .and_then(|d| VipLabels::from_table(&d));
    let tiers = std::fs::read(cache.join("tables/21_018.bin"))
        .ok()
        .and_then(|d| parse_unlock_tiers(&d))
        .unwrap_or_default();
    let shop = std::fs::read(cache.join("tables/21_002.bin"))
        .ok()
        .and_then(|d| parse_shop_entries(&d))
        .map(|entries| entries.into_iter().map(|e| (e.name.clone(), e)).collect())
        .unwrap_or_default();
    ProgressionTables {
        curve,
        benefits,
        labels,
        tiers,
        shop,
    }
}

/// État de progression affichable, construit depuis `Game` et la courbe
/// `21_011`. `None` quand la table manque (aucun crash sans cache).
fn progression_state(tables: &ProgressionTables, game: &Game) -> Option<Progression> {
    let curve = tables.curve.clone()?;
    let max = curve.max_level();
    let level = game.level.clamp(1, max);
    if let Ok(p) = Progression::new(curve.clone(), level, game.xp, game.now_ms) {
        return Some(p);
    }
    // XP au-delà du seuil (sauvegarde incohérente) : on la reporte comme
    // `Game::add_xp`, sans récompense inventée.
    let mut p = Progression::new(curve, level, 0, game.now_ms).ok()?;
    p.add_xp(game.xp);
    Some(p)
}

/// Ligne HUD « niveau/XP » : XP courante, seuil du prochain niveau et XP
/// restante, ou « MAX » au dernier palier de la table.
fn xp_summary(p: &Progression) -> String {
    match p.xp_to_next() {
        Some(rest) => {
            let total = p.xp().saturating_add(rest);
            format!(
                "Niv {}  XP {}/{} ({} restants)",
                p.level(),
                p.xp(),
                total,
                rest
            )
        }
        None => format!("Niv {} MAX  XP {}", p.level(), p.xp()),
    }
}

/// Événements de montée de niveau entre `from_level` (exclu) et `to_level`
/// (inclus), calculés par `Progression::add_xp_with_rewards` avec la
/// politique L2. La base des pièces de niveau n'est pas décodée dans l'APK :
/// `base_coins` reste `None`, donc `LevelUp::reward` vaut `None` (aucune
/// valeur inventée). Le bonus VIP exact est tout de même résolu par
/// `21_025` + `21_023` kind 14.
fn level_up_events(
    tables: &ProgressionTables,
    from_level: u32,
    to_level: u32,
    now_ms: u64,
    vip_level: u32,
) -> Vec<LevelUp> {
    if to_level <= from_level {
        return Vec::new();
    }
    let Some(curve) = tables.curve.clone() else {
        return Vec::new();
    };
    let Ok(mut p) = Progression::new(curve.clone(), from_level.max(1), 0, now_ms) else {
        return Vec::new();
    };
    let mut amount = 0u64;
    for level in from_level..to_level {
        match curve.threshold(level) {
            Some(step) => amount = amount.saturating_add(step),
            None => return Vec::new(),
        }
    }
    let labels = tables
        .labels
        .clone()
        .unwrap_or_else(|| VipLabels::from_entries(Vec::new()));
    let policy = LevelUpPolicy {
        base_coins: None,
        benefits: &tables.benefits,
        labels: &labels,
        vip_level,
    };
    p.add_xp_with_rewards(amount, &policy).1
}

/// Message de montée de niveau : palier atteint, récompense L2 si fournie,
/// sinon rappel honnête du bonus VIP ou de l'absence de base décodée.
fn level_up_message(event: &LevelUp, tables: &ProgressionTables) -> String {
    let mut line = format!("NIVEAU {} !", event.to_level);
    match &event.reward {
        Some(r) => line.push_str(&format!(
            "  +{} pieces (VIP {}%, bonus {}%)",
            r.total_coins, r.vip_level, r.bonus_pct
        )),
        None => {
            let bonus = tables
                .labels
                .as_ref()
                .and_then(|l| l.level_key(0))
                .and_then(|key| level_up_coin_benefit(&tables.benefits, key))
                .map(|b| b.value);
            match bonus {
                Some(pct) => line.push_str(&format!(
                    "  recompense de niveau: base non decodee, bonus VIP {pct}%"
                )),
                None => line.push_str("  recompense de niveau: base de pieces non decodee"),
            }
        }
    }
    line
}

/// Condition de déblocage d'un élément de boutique (`21_002.category`,
/// `flags == 0`). `None` = achetable ou condition non décodée.
fn shop_unlock_refusal(tables: &ProgressionTables, name: &str, level: u32) -> Option<UnlockRefusal> {
    let entry = tables.shop.get(name)?;
    check_element_unlock(entry, level).err()
}

fn unlock_refusal_text(refusal: &UnlockRefusal) -> String {
    match refusal {
        UnlockRefusal::LevelTooLow { required, current } => {
            format!("verrouille: niveau {required} requis (vous: {current})")
        }
        UnlockRefusal::QuestNotCompleted(q) => format!("verrouille: quete {q} requise"),
        UnlockRefusal::InvalidLevelValue(v) => format!("condition invalide ({v})"),
        UnlockRefusal::UnsupportedCondition(m) => {
            format!("condition non decodee (mode {m})")
        }
    }
}

/// Paliers `21_018` avec leur état de déblocage au niveau courant :
/// `(libellé, débloqué, niveau requis)`.
fn unlock_tier_lines(
    tables: &ProgressionTables,
    level: u32,
    lang: &HashMap<String, String>,
) -> Vec<(String, bool, u32)> {
    tables
        .tiers
        .iter()
        .map(|tier| {
            let name = lang
                .get(&tier.desc_key)
                .cloned()
                .unwrap_or_else(|| tier.name.clone());
            let open = check_unlock_tier(tier, level).is_ok();
            (name, open, tier.level)
        })
        .collect()
}

/// Conditions `21_003` d'une quête sous forme de lignes cochées : niveau
/// minimum (mode 2) et quêtes terminées (mode 1). Les modes 0/3 sont ignorés
/// et tout autre mode est signalé comme non décodé, comme dans L2.
fn quest_condition_lines(
    def: &QuestDef,
    level: u32,
    completed: impl Fn(&str) -> bool,
) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for prereq in &def.prereqs {
        match prereq.mode {
            0 | 3 => {}
            1 => {
                if let Some(quest) = prereq.required_quest() {
                    out.push((format!("Quete {quest} terminee"), completed(quest)));
                }
            }
            2 => {
                let ok = prereq.min_level().map(|need| level >= need).unwrap_or(false);
                out.push((format!("Niveau {} requis", prereq.value), ok));
            }
            mode => out.push((format!("Condition non decodee (mode {mode})"), false)),
        }
    }
    out
}

/// Vérifie les prérequis d'une quête avec `check_quest_prereqs` (L2).
fn quest_unlocked(
    def: &QuestDef,
    level: u32,
    completed: impl Fn(&str) -> bool,
) -> Result<(), UnlockRefusal> {
    check_quest_prereqs(def, level, completed)
}

/// Quête marquée terminée dans `IceAgeQuestStatuses` (`raw[4..8] != 0`,
/// `research/23` §1, confiance haute).
fn quest_completed(ql: &QuestLog, name: &str) -> bool {
    ql.status(name)
        .and_then(|s| s.raw[4..8].try_into().ok())
        .map(|b| u32::from_le_bytes(b) != 0)
        .unwrap_or(false)
}

/// Build a placement for `name` at grid coordinates `(x, y)`: footprint from
/// `21_001` width/height, ground occupation mask (confidence medium).
fn make_placement(cat: &Catalog, name: &str, x: i32, y: i32) -> Placement {
    let (w, h) = cat
        .elements
        .get(name)
        .map(|e| (e.width.max(1) as u32, e.height.max(1) as u32))
        .unwrap_or((1, 1));
    Placement {
        position: (
            x.clamp(0, i16::MAX as i32) as i16,
            y.clamp(0, i16::MAX as i32) as i16,
        ),
        footprint: GridRect {
            x,
            y,
            width: w,
            height: h,
        },
        collision: GRID_PLACE_MASK,
        occupation: GRID_OCCUPATION,
    }
}

/// Effective purchase cost from the E3 market (wallet slot, amount).
fn item_cost(sim: &Simulation<'_>, name: &str) -> Option<(u8, u64)> {
    sim.quote(name, 0).ok().map(|c| (c.slot, c.amount))
}

/// Collection event inputs for a newly placed element: animals use
/// `template_flag == 0` with the base stage 1 (the object template flag at
/// `+0x30` and the per-object stage at `+0xec` are not decoded); other elements
/// take a non-zero flag so their slot completes directly (`research/31`,
/// confidence medium on the mapping from element type).
fn collection_event_args(cat: &Catalog, name: &str) -> (u16, u16) {
    match cat.elements.get(name) {
        Some(e) if e.type_ == 0 => (0, 1),
        _ => (1, 4),
    }
}

/// Persist one G2 snapshot to the original on-disk save files
/// (`IceAgeMap`, `IceAgeQuestStatuses`, `IceAgeBreeding`, `IceAgeCollections`,
/// `IceAgeNewAchievements`), patch the unmapped opaque fields of
/// `IceAgePlayerVO` (level/XP/acorns) and keep the in-memory supplement in the
/// local progress sidecar. Every file is staged in one atomic batch.
fn stage_save_blocks(
    b: Blocks<'_>,
    save_path: &Path,
    batch: &mut progress::Batch,
) -> Result<Vec<u8>, String> {
    let enc_map = reborn_formats::xor32::encode(b.map);
    batch
        .stage(save_path, &enc_map)
        .map_err(|e| e.to_string())?;
    for (name, block) in [
        ("IceAgeQuestStatuses", b.statuses),
        ("IceAgeBreeding", b.nursery),
        ("IceAgeCollections", b.collections),
        ("IceAgeNewAchievements", b.achievements),
    ] {
        let bytes = reborn_formats::xor32_encode(block);
        batch
            .stage(&save_path.with_file_name(name), &bytes)
            .map_err(|e| e.to_string())?;
    }
    Ok(enc_map)
}

fn persist_snapshot(
    sess: &Session<'_>,
    save_path: &Path,
    tx: &transaction::Session,
) -> Result<usize, String> {
    let snap = sess.snapshot().map_err(|e| e.to_string())?;
    let b = snap.blocks();
    let mut batch = progress::Batch::default();
    let enc_map = stage_save_blocks(b, save_path, &mut batch)?;
    progress::save(
        &mut batch,
        save_path,
        &enc_map,
        sess.simulation().game(),
        Some(sess.simulation().quests()),
    )
    .map_err(|e| e.to_string())?;
    let pvo_path = save_path.with_file_name("IceAgePlayerVO");
    if pvo_path.try_exists().map_err(|e| e.to_string())? {
        let raw = std::fs::read(&pvo_path).map_err(|e| e.to_string())?;
        let dec = reborn_formats::xor32_decode(&raw);
        if parse_player(&dec).is_none() {
            return Err("invalid IceAgePlayerVO".into());
        }
        let g = sess.simulation().game();
        let patched = reborn_formats::save::patch_player(
            &dec,
            g.level,
            g.xp.min(u32::MAX as u64) as u32,
            g.acorns.min(u32::MAX as u64) as u32,
        );
        batch
            .stage(&pvo_path, &reborn_formats::xor32_encode(&patched))
            .map_err(|e| e.to_string())?;
    }
    batch.commit(tx).map_err(|e| e.to_string())?;
    Ok(b.map.len())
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
    let mut world = load_world(&cache, &atlases);
    if let Some(w) = &world {
        event!(
            3,
            "world: {} objects, {} resolved sprites, {} unresolved",
            w.objects.len(),
            w.sprites.len(),
            w.unresolved
        );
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
                .map(|e| {
                    let p = e.effective_price();
                    (e.name, p)
                })
                .collect()
        })
        .unwrap_or_default();
    event!(
        3,
        "shop table 21_002: {} effective prices",
        shop_prices.len()
    );
    // E1 progression 21_029 and economy multipliers 21_015: loaded and
    // reported; their semantics are not confirmed in game (confidence low,
    // research/24 §1.5-1.6), so they are not applied to gameplay yet.
    let level_progress = std::fs::read(cache.join("tables/21_029.bin"))
        .ok()
        .and_then(|d| parse_level_progress(&d))
        .unwrap_or_default();
    event!(
        3,
        "level progress table 21_029: {} entries",
        level_progress.len()
    );
    if let Some(f) = std::fs::read(cache.join("tables/21_015.bin"))
        .ok()
        .and_then(|d| parse_frenzy_config(&d))
    {
        event!(
            3,
            "frenzy config 21_015: {} pairs, {} brackets",
            f.pairs.len(),
            f.brackets.len()
        );
    }
    let save_path = std::env::var("REBORN_SAVE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join("iav-save").join("IceAgeMap"));
    let save_tx = match transaction::Session::open(&save_path) {
        Ok(session) => session,
        Err(e) => {
            event!(1, "cannot lock or recover save directory: {e}");
            return;
        }
    };
    let map_bytes = std::fs::read(&save_path).ok();
    let base_save = map_bytes.as_deref().and_then(SaveFile::decode);
    if base_save.is_some() {
        event!(
            3,
            "save loaded: {} ({} objects)",
            save_path.display(),
            base_save.as_ref().unwrap().objects.len()
        );
    }
    // Optional player profile next to the map save (original IceAgePlayerVO).
    let profile: Option<PlayerProfile> = std::fs::read(save_path.with_file_name("IceAgePlayerVO"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| parse_player(&d));
    if let Some(p) = &profile {
        event!(4, "profile loaded, level {}", p.level);
    }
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
    let lbl_quests = label(&lang, "MessageHUD_Quest", "GOALS");
    let lbl_shop = label(&lang, "MessageHUD_Tools_Shop", "SHOP");
    let lbl_collections = label(&lang, "MessageCollection_Title", "COLLECTIONS");
    let lbl_coins = label(&lang, "MainHelp_Resources_Coins_Title", "COINS");
    let lbl_acorns = label(&lang, "MainHelp_Resources_Cash_Title", "ACORNS");
    let lbl_continue = label(&lang, "MainContinue", "CONTINUE");
    let lbl_title = label(&lang, "SNS_Game_Title", "Ice Age Village");

    // ------------------------------------------------------------------
    // U1 — G2 game facade (`reborn-core::game`) built from the decoded
    // tables and the canonical original save blocks.
    // ------------------------------------------------------------------
    let collections_table = std::fs::read(cache.join("tables/21_012.bin")).unwrap_or_default();
    let achievements_table = std::fs::read(cache.join("tables/21_005.bin")).unwrap_or_default();
    let map_plain = base_save
        .as_ref()
        .map(|s| s.encode())
        .unwrap_or_else(|| default_map_plain(village.as_ref()));
    let statuses_plain = std::fs::read(save_path.with_file_name("IceAgeQuestStatuses"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| parse_quests(&d))
        .map(|s| encode_quests(&s))
        .unwrap_or_else(|| encode_quests(&[]));
    let stem = save_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let nursery_plain = std::fs::read(save_path.with_file_name("IceAgeBreeding"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| Nursery::from_plaintext(&d).ok())
        .map(|n| n.to_plaintext())
        .unwrap_or_else(default_nursery);
    let collections_block = std::fs::read(save_path.with_file_name("IceAgeCollections"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| CollectionLog::from_plaintext(&collections_table, &d))
        .or_else(|| CollectionLog::from_table(&collections_table))
        .map(|l| l.to_plaintext());
    let achievements_block = std::fs::read(save_path.with_file_name("IceAgeNewAchievements"))
        .ok()
        .map(|b| reborn_formats::xor32_decode(&b))
        .and_then(|d| AchievementLog::from_plaintext(&achievements_table, &d))
        .or_else(|| AchievementLog::from_table(&achievements_table))
        .map(|l| l.to_plaintext());
    let unlock_rules: Option<UnlockRules> = std::fs::read(cache.join("tables/21_018.bin"))
        .ok()
        .and_then(|d| parse_unlock_rules(&d));
    if let Some(r) = &unlock_rules {
        event!(
            3,
            "minigame unlocks 21_018: kung_fu={} sid={} dino={}/{}",
            r.kung_fu_scrat.value,
            r.sid_egg_rescue.value,
            r.dino_world_access.value,
            r.dino_world_free_unlock.value
        );
    }
    let prog_tables = load_progression_tables(&cache);
    event!(
        3,
        "progression L2: seuils 21_011={} labels 21_025={} bonus VIP 21_023={} paliers 21_018={} portes boutique={}",
        prog_tables.curve.is_some(),
        prog_tables.labels.is_some(),
        prog_tables.benefits.len(),
        prog_tables.tiers.len(),
        prog_tables.shop.len()
    );
    event!(
        3,
        "quests statuses: {} (lang entries: {})",
        parse_quests(&statuses_plain).map(|s| s.len()).unwrap_or(0),
        lang.len()
    );

    let mut game_session: Option<Session> = None;
    if let (Some(cat), Some(quests)) = (catalog.as_ref(), QuestLog::load(&cache).ok()) {
        let map_save = SaveFile::parse(&map_plain);
        let grid_sites = build_grid_and_sites(&map_plain, cat);
        let commerce = build_commerce(&cache, stem, cat);
        if let (
            Some(map_save),
            Some((grid, sites)),
            Ok(commerce),
            Some(collections),
            Some(achievements),
        ) = (
            map_save,
            grid_sites,
            commerce,
            collections_block.as_ref(),
            achievements_block.as_ref(),
        ) {
            // In-memory supplement from the original profile and the local
            // progress sidecar (coins, level, XP, acorns are not in the five
            // plaintext blocks; G2 keeps them in memory).
            let mut meta = Game::from_save(&map_save);
            meta.tick(now_ms());
            if let Some(p) = &profile {
                if p.level > 0 {
                    meta.level = p.level;
                }
                meta.xp = p.xp as u64;
                meta.acorns = p.acorns as u64;
            }
            if let Some(bytes) = map_bytes.as_deref() {
                if let Err(e) = progress::restore(&save_path, bytes, &mut meta, None) {
                    event!(2, "local progress ignored: {e}");
                }
            }
            progress::load_levels(&cache, &mut meta);
            let steps = std::fs::read(cache.join("tables/21_011.bin"))
                .ok()
                .and_then(|b| parse_levels(&b))
                .as_deref()
                .and_then(level_steps)
                .unwrap_or_default();
            let initial = Initial {
                commerce,
                grid,
                sites,
                coins: meta.coins,
                acorns: meta.acorns,
                level: meta.level,
                xp: meta.xp,
                steps,
            };
            let tables = Tables {
                catalog: cat,
                quests,
                collections: &collections_table,
                achievements: &achievements_table,
            };
            let blocks = Blocks {
                map: &map_plain,
                statuses: &statuses_plain,
                nursery: &nursery_plain,
                collections,
                achievements,
            };
            match Session::load(blocks, tables, initial, now_ms()) {
                Ok(mut sess) => {
                    let g = sess.simulation().game();
                    let ql = sess.simulation().quests();
                    event!(
                        3,
                        "game session loaded: {} objects, level {} ({} coins, {} acorns), {} quests, active={:?}",
                        g.objects.len(),
                        g.level,
                        g.coins,
                        g.acorns,
                        ql.defs.len(),
                        ql.active
                    );
                    event!(
                        3,
                        "collections: {} defs, {} complete; achievements: {}/{} unlocked",
                        sess.collections().defs().len(),
                        sess.collections()
                            .defs()
                            .iter()
                            .filter(|c| sess.collections().is_complete(&c.name))
                            .count(),
                        sess.achievements().unlocked_count(),
                        sess.achievements().defs().len()
                    );
                    for (sns, name) in sess.take_sns_notifications() {
                        event!(3, "achievement notify: {} (sns {})", name, sns);
                    }
                    game_session = Some(sess);
                }
                Err(e) => event!(1, "game session load failed: {e}"),
            }
        } else if collections_block.is_some() && achievements_block.is_some() {
            event!(
                2,
                "game session inputs incomplete (map, grid, commerce or tables)"
            );
        }
    }
    if let Some(sess) = &game_session {
        let lvl = sess.simulation().game().level;
        if let Some(p) = level_progress.iter().find(|p| p.level == lvl) {
            event!(
                4,
                "level progress (21_029) level {}: resource {} amount {}",
                p.level,
                p.resource_id,
                p.amount
            );
        }
    }
    // UI font: cache atlas `1_000` + F1/F2 glyph map, rendered through
    // `reborn_render::Font`.
    let font_source = load_font_source(&cache, &atlases);
    let ui_font: Option<RenderFont> = font_source.as_ref().and_then(|src| {
        let header = atlases.get(src.atlas)?.header.as_ref()?;
        let atlas = RenderAtlas {
            id: src.atlas as u32,
            header,
        };
        Some(RenderFont::new(
            atlas,
            src.mapping.as_deref(),
            &src.advances,
            src.gap,
            src.line_height,
        ))
    });
    if ui_font.is_some() {
        let mapped = font_source
            .as_ref()
            .and_then(|s| s.mapping.as_ref())
            .map(|m| m.iter().skip(2).filter(|c| c.is_some()).count())
            .unwrap_or(0);
        event!(
            3,
            "ui font 1_000 via reborn-render: {} mapped frames, source {}",
            mapped,
            if mapped > 0 {
                "fonts/glyph-map.json"
            } else {
                "ASCII fallback"
            }
        );
    } else {
        event!(2, "ui font 1_000 not loaded from cache textures");
    }
    let mut audio = if std::env::var("REBORN_NO_AUDIO").is_ok() {
        event!(3, "audio: désactivé par REBORN_NO_AUDIO");
        None
    } else {
        AudioEngine::load(&cache).await
    };
    if audio.is_none() {
        event!(2, "audio: cache audio absent ou illisible, repli silencieux");
    }
    let mut audio_title_started = false;
    let mut kungfu_punch_turn = false;
    // Fade-in from the title screen to the village (Transition::PANEL).
    let mut enter_fade = Fade {
        elapsed_ms: Transition::PANEL.duration_ms,
        open: true,
    };
    // Resolve sprites for every object coming from the save, then build the
    // shop: all animals with a real price and an available sprite blob, plus
    // any decor already present in the village.
    if let (Some(w), Some(sess)) = (world.as_mut(), game_session.as_ref()) {
        for o in &sess.simulation().game().objects {
            w.resolve(&o.name);
        }
    }
    let mut shop: Vec<String> = Vec::new();
    if let (Some(cat), Some(sess), Some(w)) = (&catalog, &game_session, &world) {
        let g = sess.simulation().game();
        for e in cat.elements.values() {
            if shop_price(&e.name, &shop_prices, cat).is_some()
                && (e.name.starts_with("ani_") || e.name.starts_with("deco_"))
                && w.has_sprite_source(e.sprite_id)
            {
                shop.push(e.name.clone());
            }
        }
        for o in &g.objects {
            if shop_price(&o.name, &shop_prices, cat).is_some()
                && w.sprites.get(&o.name).map(|s| s.is_some()).unwrap_or(false)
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
    let mut save_flash_until = 0.0f32;
    let mut save_flash_ok = false;
    let mut show_collections = false;
    let mut show_achievements = false;
    let mut show_unlocks = false;
    let mut coll_fade = Fade::default();
    let mut ach_fade = Fade::default();
    // Progression L3 : dernier niveau vu (détection des montées de niveau) et
    // message contextuel (montée de niveau, achat refusé par un déblocage).
    let mut last_level = game_session
        .as_ref()
        .map(|s| s.simulation().game().level)
        .unwrap_or(1);
    let mut notice: Option<(String, f32)> = None;
    let mut arcade_open = false;
    let mut arcade_last: Option<RunResult> = None;
    let mut place_cursor: (i32, i32) = (40, 40);

    let env_mode = std::env::var("REBORN_MODE")
        .ok()
        .and_then(|v| v.parse().ok());
    let mut mode = env_mode.unwrap_or(2u8);
    let mut started = env_mode.is_some() || std::env::var_os("REBORN_BENCH_FRAMES").is_some();
    let mut index = std::env::var("REBORN_INDEX")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0usize)
        % atlases.len();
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
        let (mut minx, mut miny, mut maxx, mut maxy) = (
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        );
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
        if let Some(a) = audio.as_mut() {
            if is_key_pressed(KeyCode::Equal) {
                a.adjust_volume(0.1);
            }
            if is_key_pressed(KeyCode::Minus) {
                a.adjust_volume(-0.1);
            }
            if is_key_pressed(KeyCode::F8) {
                a.toggle_mute();
            }
            a.update(now_ms());
        }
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
            if let (Some(f), Some(view)) = (&ui_font, screen_view(screen_width(), screen_height()))
            {
                let title = lbl_title.as_str();
                let w1 = f.line_width(title).max(1.0);
                let scale = (screen_width() * 0.85 / w1).clamp(1.0, 2.4);
                draw_label(
                    &atlases,
                    &[],
                    view,
                    f,
                    title,
                    [screen_width() / 2.0, screen_height() * 0.30],
                    scale,
                    Color::from_rgba(255, 244, 214, 255),
                    Align::Center,
                );
                draw_label(
                    &atlases,
                    &[],
                    view,
                    f,
                    lbl_continue.as_str(),
                    [screen_width() / 2.0, screen_height() * 0.58],
                    1.0,
                    Color::from_rgba(180, 220, 255, 255),
                    Align::Center,
                );
            }
            if !audio_title_started {
                if let Some(a) = audio.as_mut() {
                    // État d'écran 0x22 : piste titre (N1 §4).
                    a.transition_screen(0x22, now_ms());
                }
                audio_title_started = true;
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                started = true;
                enter_fade = Fade {
                    elapsed_ms: 0,
                    open: true,
                };
                event!(
                    3,
                    "leave main menu panels 0x{:x}/0x{:x}",
                    MAIN_MENU_PANELS[0],
                    MAIN_MENU_PANELS[1]
                );
                if let Some(a) = audio.as_mut() {
                    // Fermeture du menu (0x0c) : arrêt de m_title, fondu 300 ms.
                    a.transition_screen(0x0c, now_ms());
                }
                audio_title_started = false;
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
        if is_mouse_button_down(if mode == 2 {
            MouseButton::Right
        } else {
            MouseButton::Left
        }) {
            let d = mouse_delta_position();
            offset += vec2(d.x * screen_width(), d.y * screen_height());
        }

        if is_key_pressed(KeyCode::F5) {
            extensions = mods::Mods::load();
        }
        clear_background(
            extensions
                .background
                .unwrap_or(Color::from_rgba(24, 26, 32, 255)),
        );
        let hud: String;

        if mode == 2 {
            // Play mode driven by the G2 game facade (`reborn-core::game`).
            if let (Some(w), Some(sess), Some(cat)) =
                (world.as_mut(), game_session.as_mut(), catalog.as_ref())
            {
                let tw = 64.0f32;
                let th = 32.0f32;
                let now = now_ms();
                sess.tick(now);
                let dt = get_frame_time();
                enter_fade.update(dt);
                coll_fade.update(dt);
                ach_fade.update(dt);
                // L3 : montée de niveau détectée -> événement L2 + bannière.
                let cur_level = sess.simulation().game().level;
                if cur_level > last_level {
                    let events = level_up_events(&prog_tables, last_level, cur_level, now, 0);
                    let msg = events
                        .last()
                        .map(|e| level_up_message(e, &prog_tables))
                        .unwrap_or_else(|| format!("NIVEAU {cur_level} !"));
                    event!(3, "level up: {}", msg);
                    if let Some(a) = audio.as_mut() {
                        a.play_label("sfx_ui_level_up", 0.7);
                    }
                    notice = Some((msg, get_time() as f32 + 3.0));
                }
                last_level = cur_level;
                if let Some(a) = audio.as_mut() {
                    // N1 §4 : les dinosaures du village imposent l'ambiance
                    // `env_p_amb_dino` aux déclenchements ponctuels.
                    let dinosaurs_present = sess
                        .simulation()
                        .game()
                        .objects
                        .iter()
                        .any(|o| {
                            matches!(
                                o.name.as_str(),
                                "ani_trex"
                                    | "ani_triceratops"
                                    | "ani_baryonyx"
                                    | "ani_pteranodon"
                                    | "ani_stegosaurus"
                            )
                        });
                    // État d'écran 0 : membre des MAP_STATES (research/34 §4).
                    a.tick_village(now, 0, AudioWorld::Village, arcade_open, dinosaurs_present);
                }
                // ---- village input (suppressed while the arcade overlay is open)
                if !arcade_open {
                    if !shop.is_empty() && is_key_pressed(KeyCode::P) {
                        shop_idx = (shop_idx + 1) % shop.len();
                        if let Some(a) = audio.as_mut() {
                            a.play_label("sfx_ui_click", 0.6);
                        }
                    }
                    if is_key_pressed(KeyCode::X) {
                        if let Some(si) = selected {
                            match sess.sell(si) {
                                Ok(refund) => event!(3, "sold object {} for {} coins", si, refund),
                                Err(e) => event!(3, "sell refused: {e:?}"),
                            }
                            selected = None;
                        }
                    }
                    if is_key_pressed(KeyCode::C) {
                        let ready: Vec<usize> = sess
                            .simulation()
                            .game()
                            .objects
                            .iter()
                            .enumerate()
                            .filter(|(_, o)| o.next_ready_ms != 0 && o.next_ready_ms <= now)
                            .map(|(i, _)| i)
                            .collect();
                        for i in ready {
                            let name = sess.simulation().game().objects[i].name.clone();
                            if let Ok(coins) = sess.collect(i, Stage::Base) {
                                event!(3, "collected {} (+{} coins)", name, coins);
                                if let Some(a) = audio.as_mut() {
                                    if let Some(e) = cat.elements.get(&name) {
                                        a.play_label(&e.a0, 0.6);
                                    }
                                    a.play_label("sfx_ui_coin_collected", 0.7);
                                }
                            }
                        }
                    }
                    if is_key_pressed(KeyCode::O) {
                        show_collections = !show_collections;
                        coll_fade.set(show_collections);
                        if let Some(a) = audio.as_mut() {
                            a.play_label(
                                if show_collections {
                                    "sfx_ui_open"
                                } else {
                                    "sfx_ui_close"
                                },
                                0.6,
                            );
                        }
                    }
                    if is_key_pressed(KeyCode::K) {
                        show_achievements = !show_achievements;
                        ach_fade.set(show_achievements);
                        if let Some(a) = audio.as_mut() {
                            a.play_label(
                                if show_achievements {
                                    "sfx_ui_open"
                                } else {
                                    "sfx_ui_close"
                                },
                                0.6,
                            );
                        }
                    }
                    if is_key_pressed(KeyCode::L) {
                        show_unlocks = !show_unlocks;
                        if let Some(a) = audio.as_mut() {
                            a.play_label(
                                if show_unlocks {
                                    "sfx_ui_open"
                                } else {
                                    "sfx_ui_close"
                                },
                                0.6,
                            );
                        }
                    }
                    if is_key_pressed(KeyCode::M) {
                        arcade_open = true;
                        arcade_last = None;
                        if let Some(a) = audio.as_mut() {
                            a.play_label("sfx_ui_open", 0.6);
                            // Sortie de la carte : arrêt des 8 pistes m_map (N1 §4)
                            // et des nappes d'ambiance (fondu 200 ms, FUN_004dfbcc).
                            a.stop_map_music(300, now);
                            a.stop_village_ambience(now);
                        }
                    }
                    if is_key_pressed(KeyCode::S) {
                        // G2 snapshot -> original files (XTEA) + sidecar.
                        let result = persist_snapshot(sess, &save_path, &save_tx);
                        save_flash_ok = result.is_ok();
                        if let Err(e) = result {
                            event!(1, "save error: {e}");
                        }
                        save_flash_until = get_time() as f32 + 2.5;
                        if save_flash_ok {
                            let g = sess.simulation().game();
                            event!(
                                3,
                                "saved snapshot blocks -> {} (progression: niveau {} xp {})",
                                save_path.display(),
                                g.level,
                                g.xp
                            );
                        } else {
                            event!(1, "save FAILED -> {}", save_path.display());
                        }
                    }
                    // Placement cursor (the facade has no move-object API).
                    if is_key_pressed(KeyCode::Left) {
                        place_cursor.0 = (place_cursor.0 - 1).max(0);
                    }
                    if is_key_pressed(KeyCode::Right) {
                        place_cursor.0 += 1;
                    }
                    if is_key_pressed(KeyCode::Up) {
                        place_cursor.1 = (place_cursor.1 - 1).max(0);
                    }
                    if is_key_pressed(KeyCode::Down) {
                        place_cursor.1 += 1;
                    }
                }
                // ---- arcade overlay input (Kung Fu Scrat / Sid's Egg Rescue)
                if arcade_open {
                    if arcade_last.is_some() {
                        if is_key_pressed(KeyCode::Space)
                            || is_key_pressed(KeyCode::Enter)
                            || is_key_pressed(KeyCode::Escape)
                        {
                            arcade_last = None;
                            if let Some(a) = audio.as_mut() {
                                // État 7 (sortie) : arrêt des pistes du mini-jeu.
                                a.gameplay_transition(GameplayTransition::KungFuExit, now);
                                a.stop_sid_dive(300, now);
                            }
                        }
                    } else if let Some(run_game) = sess.run().map(|r| r.game) {
                        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::M) {
                            if sess.run().map(|r| r.state) == Some(RunState::Running) {
                                let _ = sess.play(game::Input::Pause);
                            }
                            arcade_open = false;
                            if let Some(a) = audio.as_mut() {
                                a.gameplay_transition(GameplayTransition::KungFuExit, now);
                                a.stop_sid_dive(300, now);
                            }
                        }
                        if is_key_pressed(KeyCode::P) {
                            let input = if sess.run().map(|r| r.state) == Some(RunState::Paused) {
                                game::Input::Resume
                            } else {
                                game::Input::Pause
                            };
                            if let Err(e) = sess.play(input) {
                                event!(2, "minigame pause: {e:?}");
                            }
                        }
                        if is_key_pressed(KeyCode::Space) {
                            match run_game {
                                MiniGame::KungFuScrat => {
                                    let phase = sess.run().map(|r| r.phase);
                                    if phase == Some(GamePhase::KungFuScrat(KungFuPhase::Startup)) {
                                        if let Err(e) = sess.play(game::Input::Waves) {
                                            event!(3, "waves refused: {e:?}");
                                        } else if let Some(a) = audio.as_mut() {
                                            // Intro → combat : Stop(intro, 300) + Play(loop).
                                            a.gameplay_transition(
                                                GameplayTransition::KungFuFight,
                                                now,
                                            );
                                            a.gameplay_sound(GameplaySound::KungFuWarCry, now);
                                        }
                                    } else {
                                        let combo = match sess.run().map(|r| r.stats()) {
                                            Some(RunStats::KungFuScrat {
                                                hits, max_combo, ..
                                            }) => (*max_combo).max(hits + 1),
                                            _ => 1,
                                        };
                                        if let Err(e) =
                                            sess.play(game::Input::Hit { score: 10, combo })
                                        {
                                            event!(3, "hit refused: {e:?}");
                                        } else if let Some(a) = audio.as_mut() {
                                            let sound = if kungfu_punch_turn {
                                                GameplaySound::KungFuPunch
                                            } else {
                                                GameplaySound::KungFuKick
                                            };
                                            kungfu_punch_turn = !kungfu_punch_turn;
                                            a.gameplay_sound(sound, now);
                                        }
                                    }
                                }
                                MiniGame::SidEggRescue => {
                                    if let Err(e) = sess.play(game::Input::Bubble(10)) {
                                        event!(3, "bubble refused: {e:?}");
                                    } else if let Some(a) = audio.as_mut() {
                                        a.gameplay_sound(GameplaySound::DiveStroke, now);
                                    }
                                }
                            }
                        }
                        if run_game == MiniGame::KungFuScrat
                            && is_key_pressed(KeyCode::X)
                            && sess.play(game::Input::Miss).is_ok()
                        {
                            if let Some(a) = audio.as_mut() {
                                a.gameplay_sound(GameplaySound::ScratCryout, now);
                            }
                        }
                        if run_game == MiniGame::SidEggRescue && is_key_pressed(KeyCode::Down) {
                            let depth = match sess.run().map(|r| r.stats()) {
                                Some(RunStats::SidEggRescue {
                                    deepest_distance, ..
                                }) => deepest_distance.unwrap_or(0) + 1,
                                _ => 1,
                            };
                            if sess.play(game::Input::Depth(depth)).is_ok() {
                                if let Some(a) = audio.as_mut() {
                                    a.gameplay_sound(GameplaySound::DiveCountdown, now);
                                }
                            }
                        }
                        if is_key_pressed(KeyCode::Enter)
                            && sess.play(game::Input::Results).is_ok()
                        {
                            if run_game == MiniGame::SidEggRescue {
                                if let Some(a) = audio.as_mut() {
                                    // Fin de NIS plongée : sfx_dive_nis_end + musique.
                                    a.gameplay_transition(GameplayTransition::SidDiveNisEnd, now);
                                }
                            }
                            // No decoded reward scale: empty bands (W1 refuses
                            // to substitute guessed payouts).
                            let scale = RewardScale::default();
                            match sess.finish_run(&scale) {
                                Ok(result) => {
                                    event!(
                                        3,
                                        "minigame result: {:?} score {} elapsed {} ms",
                                        result.game,
                                        result.score,
                                        result.elapsed_ms
                                    );
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_level_up", 0.7);
                                    }
                                    arcade_last = Some(result);
                                }
                                Err(e) => event!(2, "finish run refused: {e:?}"),
                            }
                        }

                    } else {
                        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::M) {
                            arcade_open = false;
                            if let Some(a) = audio.as_mut() {
                                a.play_label("sfx_ui_close", 0.6);
                            }
                        }
                        if let Some(r) = &unlock_rules {
                            if is_key_pressed(KeyCode::Key1)
                                && sess
                                    .start_run(MiniGame::KungFuScrat, PlayMode::Practice, r)
                                    .is_ok()
                            {
                                if let Some(a) = audio.as_mut() {
                                    a.play_label("sfx_ui_open", 0.6);
                                    a.stop_map_music(300, now);
                                    a.gameplay_transition(GameplayTransition::KungFuIntro, now);
                                }
                            }
                            if is_key_pressed(KeyCode::Key2)
                                && sess
                                    .start_run(MiniGame::SidEggRescue, PlayMode::Practice, r)
                                    .is_ok()
                            {
                                if let Some(a) = audio.as_mut() {
                                    a.play_label("sfx_ui_open", 0.6);
                                    a.stop_map_music(300, now);
                                    a.gameplay_transition(GameplayTransition::SidDiveIntro, now);
                                    a.gameplay_sound(GameplaySound::DiveNisStart, now);
                                    a.gameplay_sound(
                                        GameplaySound::DiveUnderwaterAmbience,
                                        now,
                                    );
                                }
                            }
                        }
                    }
                }

                // ---- camera fit on current objects
                let (minx, miny, maxx, maxy, gx0, gy0, gx1, gy1) = {
                    let (mut minx, mut miny, mut maxx, mut maxy) = (
                        f32::INFINITY,
                        f32::INFINITY,
                        f32::NEG_INFINITY,
                        f32::NEG_INFINITY,
                    );
                    let (mut gx0, mut gy0, mut gx1, mut gy1) =
                        (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
                    for o in &sess.simulation().game().objects {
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
                    (minx, miny, maxx, maxy, gx0, gy0, gx1, gy1)
                };
                let (minx, miny, maxx, maxy) = if minx.is_infinite() {
                    (0.0, 0.0, 1.0, 1.0)
                } else {
                    (minx, miny, maxx, maxy)
                };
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
                    let snow = extensions
                        .ground
                        .unwrap_or(Color::from_rgba(226, 237, 247, 255));
                    let top = p(gx0, gy0);
                    let right = p(gx1 + 1, gy0);
                    let bottom = p(gx1 + 1, gy1 + 1);
                    let left = p(gx0, gy1 + 1);
                    draw_triangle(top, right, bottom, snow);
                    draw_triangle(top, bottom, left, snow);
                }
                // Placement preview at the cursor cell.
                {
                    let (cx, cy) = iso(place_cursor.0, place_cursor.1);
                    let r = 10.0 * scale.max(0.4);
                    draw_poly_lines(
                        cx,
                        cy,
                        4,
                        r,
                        45.0,
                        1.5,
                        Color::from_rgba(120, 200, 255, 180),
                    );
                }
                // mouse click: select / collect an existing object, or buy the
                // shop item on the clicked cell.
                let (mx, my) = mouse_position();
                if !arcade_open && is_mouse_button_pressed(MouseButton::Left) {
                    let mut hit: Option<(usize, f32)> = None;
                    for (i, o) in sess.simulation().game().objects.iter().enumerate() {
                        let (ax, ay) = iso(o.x, o.y);
                        let d = ((ax - mx).powi(2) + (ay - my).powi(2)).sqrt();
                        if d < 18.0 * scale.max(0.5) {
                            if hit.map(|(_, bd)| d < bd).unwrap_or(true) {
                                hit = Some((i, d));
                            }
                        }
                    }
                    if let Some((i, _)) = hit {
                        let ready = {
                            let o = &sess.simulation().game().objects[i];
                            o.next_ready_ms != 0 && o.next_ready_ms <= now
                        };
                        if ready {
                            let nm = sess.simulation().game().objects[i].name.clone();
                            if let Ok(coins) = sess.collect(i, Stage::Base) {
                                event!(3, "collected {} (+{} coins)", nm, coins);
                                if let Some(a) = audio.as_mut() {
                                    if let Some(e) = cat.elements.get(&nm) {
                                        a.play_label(&e.a0, 0.6);
                                    }
                                    a.play_label("sfx_ui_coin_collected", 0.7);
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
                        let level = sess.simulation().game().level;
                        let refusal = shop_unlock_refusal(&prog_tables, &name, level);
                        let affordable = item_cost(sess.simulation(), &name)
                            .and_then(|(slot, amount)| {
                                sess.simulation().balance(slot).map(|b| b >= amount)
                            })
                            .unwrap_or(false);
                        if let Some(refusal) = refusal {
                            let msg = unlock_refusal_text(&refusal);
                            event!(3, "buy refused: {} ({})", name, msg);
                            notice = Some((msg, get_time() as f32 + 2.5));
                        } else if affordable {
                            let placement = make_placement(cat, &name, gxp.max(0), gyp.max(0));
                            match sess.buy_and_place(&name, placement) {
                                Ok(idx) => {
                                    w.resolve(&name);
                                    let (flag, stage) = collection_event_args(cat, &name);
                                    let rewards =
                                        sess.collection_event(&name, flag, stage, CollWorld::Ice);
                                    for r in &rewards {
                                        event!(
                                            3,
                                            "collection done: {} (+{} coins, +{} acorns)",
                                            r.collection,
                                            r.coins,
                                            r.acorns
                                        );
                                        if let Some(a) = audio.as_mut() {
                                            a.play_label("sfx_ui_collection_complete", 0.7);
                                        }
                                    }
                                    for (sns, ach) in sess.take_sns_notifications() {
                                        event!(3, "achievement earned: {} (sns {})", ach, sns);
                                        if let Some(a) = audio.as_mut() {
                                            a.play_label("sfx_achievement", 0.7);
                                        }
                                    }
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_buy", 0.7);
                                        a.play_label("sfx_ui_animal_place", 0.6);
                                        if let Some(e) = cat.elements.get(&name) {
                                            a.play_label(&e.a0, 0.6);
                                        }
                                    }
                                    selected = Some(idx);
                                }
                                Err(e) => event!(3, "placement refused: {e:?}"),
                            }
                        }
                    }
                }

                // Village composition: animation poses come from
                // `reborn_render::compose`. Layers: 0 for world sprites, depth
                // from the pre-projection village key (x + y, then x), as R1.
                let world_view = screen_view(screen_width(), screen_height());
                let anim_ms = if paused {
                    0
                } else {
                    (get_time() * 1000.0) as u64
                };
                let mut items: Vec<Item> = Vec::new();
                let mut selected_items: Vec<Item> = Vec::new();
                let mut order: Vec<usize> = (0..sess.simulation().game().objects.len()).collect();
                order.sort_by_key(|&i| {
                    let o = &sess.simulation().game().objects[i];
                    (o.x + o.y, o.x)
                });
                for i in order {
                    let o = &sess.simulation().game().objects[i];
                    let (ax, ay) = iso(o.x, o.y);
                    let Some(sr) = w.sprites.get(&o.name).copied().flatten() else {
                        draw_rectangle(
                            ax - 2.0,
                            ay - 2.0,
                            4.0,
                            4.0,
                            Color::from_rgba(200, 120, 120, 200),
                        );
                        continue;
                    };
                    let Some(ra) = render_atlas(&atlases, &w.extra, sr.sheet) else {
                        continue;
                    };
                    let content = Content::Animation {
                        atlas: ra,
                        index: sr.anim,
                        elapsed_ms: anim_ms,
                        tick_ms: WORLD_TICK_MS,
                        plays: 0,
                    };
                    let mut item = Item::new(content, [ax, ay]);
                    item.scale = [scale, scale];
                    item.depth = (o.x.saturating_add(o.y))
                        .saturating_mul(4096)
                        .saturating_add(o.x);
                    if monitor.bounds {
                        let mut probe = Item::new(content, [ax, ay]);
                        probe.scale = [scale, scale];
                        if let Some(view) = world_view {
                            let draws = compose(view, &[probe]);
                            if !draws.is_empty() {
                                let (mut x0, mut y0) = (f32::MAX, f32::MAX);
                                let (mut x1, mut y1) = (f32::MIN, f32::MIN);
                                for d in &draws {
                                    x0 = x0.min(d.destination.origin[0]);
                                    y0 = y0.min(d.destination.origin[1]);
                                    x1 = x1.max(d.destination.origin[0] + d.destination.size[0]);
                                    y1 = y1.max(d.destination.origin[1] + d.destination.size[1]);
                                }
                                draw_rectangle_lines(x0, y0, x1 - x0, y1 - y0, 1., RED);
                            }
                        }
                        draw_circle(ax, ay, 3., BLUE);
                    }
                    if selected == Some(i) {
                        selected_items.push(item);
                    } else {
                        items.push(item);
                    }
                }
                if let Some(view) = world_view {
                    draw_items(&atlases, &w.extra, view, &items, WHITE);
                    let sel_tint = extensions
                        .selection
                        .unwrap_or(Color::new(1.0, 1.0, 0.75, 1.0));
                    draw_items(&atlases, &w.extra, view, &selected_items, sel_tint);
                }
                // ready-to-collect bubbles
                for o in &sess.simulation().game().objects {
                    if o.next_ready_ms != 0 && o.next_ready_ms <= now {
                        let (ax, ay) = iso(o.x, o.y);
                        let r = 9.0 * scale.max(0.5);
                        draw_circle(
                            ax,
                            ay - 26.0 * scale.max(0.5),
                            r,
                            Color::from_rgba(255, 214, 60, 235),
                        );
                        draw_circle_lines(
                            ax,
                            ay - 26.0 * scale.max(0.5),
                            r,
                            2.0,
                            Color::from_rgba(120, 80, 10, 255),
                        );
                    }
                }
                // Original-style top HUD: level badge + player name on the left,
                // coin and acorn counters on the right (see iav_screen.png).
                // I1 measured HUD boxes (research/30 §5, confidence medium):
                // `reborn_render::Viewport::hud` and `Hud` project the 938x522
                // reference boxes onto the window.
                if let (Some(f), Some((hv, hv_scale))) =
                    (&ui_font, hud_viewport(screen_width(), screen_height()))
                {
                    let g = sess.simulation().game();
                    let top_bar = hud_rect(hv, Hud::TopBar.rect());
                    draw_rectangle(
                        top_bar.x,
                        top_bar.y,
                        top_bar.w,
                        top_bar.h,
                        Color::from_rgba(18, 32, 52, 210),
                    );
                    draw_rectangle(
                        top_bar.x,
                        top_bar.y + top_bar.h,
                        top_bar.w,
                        2.0 * hv_scale[1],
                        Color::from_rgba(255, 214, 90, 160),
                    );
                    // name plate (inside the top bar)
                    let who_raw = profile
                        .as_ref()
                        .map(|p| p.name.clone())
                        .unwrap_or_else(|| "Joueur".to_string());
                    let who = who_raw.to_uppercase();
                    let name_scale = 0.78;
                    let name_w = f.line_width(&who) * name_scale;
                    let name_rect = hud_rect(
                        hv,
                        RenderRect {
                            origin: [88.0, 8.0],
                            size: [name_w + 22.0, 28.0],
                        },
                    );
                    draw_rectangle(
                        name_rect.x,
                        name_rect.y,
                        name_rect.w,
                        name_rect.h,
                        Color::from_rgba(30, 70, 140, 235),
                    );
                    draw_rectangle_lines(
                        name_rect.x,
                        name_rect.y,
                        name_rect.w,
                        name_rect.h,
                        2.0,
                        Color::from_rgba(140, 190, 255, 220),
                    );
                    draw_label(
                        &atlases,
                        &[],
                        hv,
                        f,
                        &who,
                        [88.0 + 11.0, 8.0 + 28.0 * 0.78],
                        name_scale,
                        Color::from_rgba(255, 255, 255, 255),
                        Align::Left,
                    );
                    // coins + acorns pills on the right
                    let (pill_w, pill_h, py) = (164.0f32, 30.0f32, 8.0f32);
                    let ax2 = 900.0 - pill_w;
                    let ax1 = ax2 - pill_w - 8.0;
                    for (px, _label, amount, icon_col) in [
                        (
                            ax1,
                            lbl_coins.as_str(),
                            g.coins,
                            Color::from_rgba(255, 196, 48, 255),
                        ),
                        (
                            ax2,
                            lbl_acorns.as_str(),
                            g.acorns,
                            Color::from_rgba(170, 116, 60, 255),
                        ),
                    ] {
                        let pill = hud_rect(
                            hv,
                            RenderRect {
                                origin: [px, py],
                                size: [pill_w, pill_h],
                            },
                        );
                        draw_rectangle(
                            pill.x,
                            pill.y,
                            pill.w,
                            pill.h,
                            Color::from_rgba(20, 44, 86, 235),
                        );
                        draw_rectangle_lines(
                            pill.x,
                            pill.y,
                            pill.w,
                            pill.h,
                            2.0,
                            Color::from_rgba(120, 170, 230, 220),
                        );
                        let cx = pill.x + 16.0 * hv_scale[0];
                        let cy = pill.y + pill.h * 0.5;
                        let r = 9.0 * hv_scale[0];
                        draw_circle(cx, cy, r, icon_col);
                        draw_circle_lines(cx, cy, r, 2.0, Color::from_rgba(70, 40, 10, 200));
                        let amt = amount.to_string();
                        draw_label(
                            &atlases,
                            &[],
                            hv,
                            f,
                            &amt,
                            [px + pill_w - 9.0, py + pill_h * 0.8],
                            0.62,
                            Color::from_rgba(255, 250, 230, 255),
                            Align::Right,
                        );
                    }
                }
                // Quests overlay (top-left): active quest with its task texts.
                let sv = screen_view(screen_width(), screen_height());
                if let (Some(f), Some(ql), Some(view)) =
                    (ui_font.as_ref(), Some(sess.simulation().quests()), sv)
                {
                    if let Some(q) = ql.active_def() {
                        let title = lang
                            .get(&q.loc_title)
                            .cloned()
                            .unwrap_or_else(|| q.name.clone());
                        let level = sess.simulation().game().level;
                        // L3 : conditions de déblocage `21_003` de la quête.
                        let conds = quest_condition_lines(q, level, |name| {
                            quest_completed(ql, name)
                        });
                        let blocked = quest_unlocked(q, level, |name| quest_completed(ql, name))
                            .is_err();
                        let height =
                            26.0 + 17.0 * q.tasks.len() as f32 + 14.0 * conds.len() as f32;
                        draw_rectangle(8.0, 64.0, 430.0, height, Color::from_rgba(0, 0, 0, 160));
                        let mut y = 80.0;
                        draw_label(
                            &atlases,
                            &[],
                            view,
                            f,
                            &lbl_quests,
                            [14.0, y],
                            0.78,
                            Color::from_rgba(255, 214, 90, 255),
                            Align::Left,
                        );
                        y += 15.0;
                        let title_col = if blocked {
                            Color::from_rgba(255, 180, 110, 255)
                        } else {
                            Color::from_rgba(255, 240, 200, 255)
                        };
                        draw_label(
                            &atlases,
                            &[],
                            view,
                            f,
                            &title,
                            [14.0, y],
                            0.74,
                            title_col,
                            Align::Left,
                        );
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
                            let line = format!("{} {}", if done { "[x]" } else { "[ ]" }, text);
                            draw_label(
                                &atlases,
                                &[],
                                view,
                                f,
                                &line,
                                [14.0, y],
                                0.68,
                                col,
                                Align::Left,
                            );
                            y += 15.0;
                        }
                        for (text, ok) in &conds {
                            let line = format!("{} {}", if *ok { "[x]" } else { "[ ]" }, text);
                            let col = if *ok {
                                Color::from_rgba(120, 255, 140, 255)
                            } else {
                                Color::from_rgba(255, 180, 110, 255)
                            };
                            draw_label(
                                &atlases,
                                &[],
                                view,
                                f,
                                &line,
                                [14.0, y],
                                0.6,
                                col,
                                Align::Left,
                            );
                            y += 14.0;
                        }
                    }
                }
                // Shop panel (right side): localized names, E3 prices and production.
                if let (Some(f), Some(cat), Some(view)) = (ui_font.as_ref(), Some(cat), sv) {
                    if !shop.is_empty() {
                        let n = shop.len();
                        let center = shop_idx;
                        let rows = 9usize;
                        let start = center.saturating_sub(rows / 2);
                        let end = (start + rows).min(n);
                        let x = screen_width() - 360.0;
                        let h = 28.0 + 15.0 * (end - start) as f32;
                        draw_rectangle(x, 64.0, 352.0, h, Color::from_rgba(0, 0, 0, 160));
                        let head = format!("{}  [P]", lbl_shop);
                        draw_label(
                            &atlases,
                            &[],
                            view,
                            f,
                            &head,
                            [x + 6.0, 80.0],
                            0.78,
                            Color::from_rgba(255, 214, 90, 255),
                            Align::Left,
                        );
                        let level = sess.simulation().game().level;
                        let mut y = 96.0;
                        for i in start..end {
                            let name = &shop[i];
                            let loc = cat
                                .elements
                                .get(name)
                                .and_then(|e| lang.get(&e.loc_key))
                                .cloned()
                                .unwrap_or_else(|| name.clone());
                            let cost = item_cost(sess.simulation(), name);
                            let price = cost.map(|(_, a)| a).unwrap_or(0);
                            let can_buy = cost
                                .and_then(|(slot, amount)| {
                                    sess.simulation().balance(slot).map(|b| b >= amount)
                                })
                                .unwrap_or(false);
                            // L3 : condition de déblocage `21_002.category`.
                            let lock = shop_unlock_refusal(&prog_tables, name, level);
                            let sel = i == center;
                            let col = if sel {
                                Color::from_rgba(255, 240, 150, 255)
                            } else if lock.is_some() {
                                Color::from_rgba(150, 150, 150, 255)
                            } else if can_buy {
                                Color::from_rgba(220, 230, 240, 255)
                            } else {
                                Color::from_rgba(160, 110, 110, 255)
                            };
                            let prod = match cat.production(name) {
                                Some(p) => {
                                    format!(" +{}/{}m", p.coins, (p.timer_ms / 60000).max(1))
                                }
                                None => String::new(),
                            };
                            let line = match &lock {
                                Some(refusal) => format!(
                                    "{} {}  {}",
                                    if sel { ">" } else { " " },
                                    loc,
                                    unlock_refusal_text(refusal)
                                ),
                                None => format!(
                                    "{} {}  {}{}",
                                    if sel { ">" } else { " " },
                                    loc,
                                    price,
                                    prod
                                ),
                            };
                            draw_label(
                                &atlases,
                                &[],
                                view,
                                f,
                                &line,
                                [x + 6.0, y],
                                0.62,
                                col,
                                Align::Left,
                            );
                            y += 15.0;
                        }
                    }
                }
                if ach_fade.visible() {
                    if let (Some(f), Some(view)) = (ui_font.as_ref(), sv) {
                        let fx = ach_fade.effect();
                        let (ox, oy) = (fx.offset[0], fx.offset[1]);
                        let defs = sess.achievements().defs();
                        let h = 26.0 + 15.0 * defs.len() as f32;
                        draw_rectangle(
                            8.0 + ox,
                            64.0 + oy,
                            600.0,
                            h,
                            with_alpha(Color::from_rgba(0, 0, 0, 185), fx.alpha),
                        );
                        let mut y = 80.0;
                        draw_label_effect(
                            &atlases,
                            &[],
                            view,
                            f,
                            "SUCCES  [K]",
                            [14.0, y],
                            0.8,
                            Color::from_rgba(255, 214, 90, 255),
                            Align::Left,
                            fx,
                        );
                        y += 15.0;
                        for a in defs {
                            let title = lang
                                .get(&a.loc_title)
                                .cloned()
                                .unwrap_or_else(|| a.name.clone());
                            let done = sess.achievements().is_unlocked(&a.name);
                            let col = if done {
                                Color::from_rgba(120, 255, 140, 255)
                            } else {
                                Color::from_rgba(235, 235, 235, 255)
                            };
                            let line = format!("{} {}", if done { "[x]" } else { "[ ]" }, title);
                            draw_label_effect(
                                &atlases,
                                &[],
                                view,
                                f,
                                &line,
                                [14.0, y],
                                0.6,
                                col,
                                Align::Left,
                                fx,
                            );
                            y += 15.0;
                        }
                    }
                }
                if coll_fade.visible() {
                    if let (Some(f), Some(view)) = (ui_font.as_ref(), sv) {
                        let fx = coll_fade.effect();
                        let (ox, oy) = (fx.offset[0], fx.offset[1]);
                        let defs = sess.collections().defs();
                        let h = 26.0 + 15.0 * defs.len() as f32;
                        draw_rectangle(
                            8.0 + ox,
                            64.0 + oy,
                            520.0,
                            h,
                            with_alpha(Color::from_rgba(0, 0, 0, 180), fx.alpha),
                        );
                        let mut y = 80.0;
                        let head = format!("{}  [O]", lbl_collections);
                        draw_label_effect(
                            &atlases,
                            &[],
                            view,
                            f,
                            &head,
                            [14.0, y],
                            0.8,
                            Color::from_rgba(255, 214, 90, 255),
                            Align::Left,
                            fx,
                        );
                        y += 15.0;
                        for c in defs {
                            let title = lang
                                .get(&c.loc_name)
                                .cloned()
                                .unwrap_or_else(|| c.name.clone());
                            let present = sess
                                .collections()
                                .slot_states(&c.name)
                                .map(|s| s.iter().filter(|&&v| v == 4).count())
                                .unwrap_or(0);
                            let done = sess.collections().is_complete(&c.name);
                            let col = if done {
                                Color::from_rgba(120, 255, 140, 255)
                            } else {
                                Color::from_rgba(235, 235, 235, 255)
                            };
                            let line = format!(
                                "{} {} ({}/{})  {}",
                                if done { "[x]" } else { "[ ]" },
                                title,
                                present,
                                c.animals.len(),
                                c.reward
                            );
                            draw_label_effect(
                                &atlases,
                                &[],
                                view,
                                f,
                                &line,
                                [14.0, y],
                                0.62,
                                col,
                                Align::Left,
                                fx,
                            );
                            y += 15.0;
                        }
                    }
                }
                // Panneau des déblocages (L3) : paliers `21_018` avec leur
                // condition de niveau, verrouillés ou ouverts au niveau courant.
                if show_unlocks {
                    if let (Some(f), Some(view)) = (ui_font.as_ref(), sv) {
                        let level = sess.simulation().game().level;
                        let lines = unlock_tier_lines(&prog_tables, level, &lang);
                        let h = 26.0 + 15.0 * lines.len().max(1) as f32;
                        draw_rectangle(8.0, 64.0, 560.0, h, Color::from_rgba(0, 0, 0, 185));
                        let mut y = 80.0;
                        draw_label(
                            &atlases,
                            &[],
                            view,
                            f,
                            "DEBLOCAGES  [L]",
                            [14.0, y],
                            0.8,
                            Color::from_rgba(255, 214, 90, 255),
                            Align::Left,
                        );
                        y += 15.0;
                        if lines.is_empty() {
                            draw_label(
                                &atlases,
                                &[],
                                view,
                                f,
                                "table 21_018 absente du cache",
                                [14.0, y],
                                0.62,
                                Color::from_rgba(190, 190, 190, 255),
                                Align::Left,
                            );
                        }
                        for (name, open, need) in &lines {
                            let line = format!(
                                "{} {}  (niveau {})",
                                if *open { "[x]" } else { "[ ]" },
                                name,
                                need
                            );
                            let col = if *open {
                                Color::from_rgba(120, 255, 140, 255)
                            } else {
                                Color::from_rgba(235, 235, 235, 255)
                            };
                            draw_label(
                                &atlases,
                                &[],
                                view,
                                f,
                                &line,
                                [14.0, y],
                                0.62,
                                col,
                                Align::Left,
                            );
                            y += 15.0;
                        }
                    }
                }
                if let Some(si) = selected {
                    let pos = sess.simulation().game().objects.get(si).map(|o| (o.x, o.y));
                    if let Some((x, y)) = pos {
                        let (ax, ay) = iso(x, y);
                        let r = 12.0 * scale.max(0.5);
                        draw_poly_lines(
                            ax,
                            ay + r * 0.4,
                            4,
                            r,
                            45.0,
                            2.0,
                            Color::from_rgba(255, 210, 60, 230),
                        );
                    }
                }

                // ---- HUD texts (bitmap font via `reborn_render::Font`)
                hud = String::new();
                if let (Some(f), Some(view)) = (&ui_font, sv) {
                    let g = sess.simulation().game();
                    let bar_h = 58.0;
                    draw_rectangle(
                        0.0,
                        screen_height() - bar_h,
                        screen_width(),
                        bar_h,
                        Color::from_rgba(0, 0, 0, 175),
                    );
                    let ty1 = screen_height() - bar_h + 8.0;
                    let ty2 = ty1 + 24.0;
                    let gold = Color::from_rgba(255, 214, 90, 255);
                    let who = profile.as_ref().map(|p| p.name.as_str()).unwrap_or("");
                    // L3 : niveau/XP et seuil du prochain palier via L2.
                    let prog_line = match progression_state(&prog_tables, g) {
                        Some(p) => xp_summary(&p),
                        None => format!("Niv {}  XP {}", g.level, g.xp),
                    };
                    let line = format!("{}  {}: {}  {}", who, lbl_coins, g.coins, prog_line);
                    draw_label(
                        &atlases,
                        &[],
                        view,
                        f,
                        &line,
                        [16.0, ty1],
                        0.85,
                        gold,
                        Align::Left,
                    );
                    let ready = g.ready_count(now);
                    let ready_line = format!("Recoltable: {} [C]", ready);
                    draw_label(
                        &atlases,
                        &[],
                        view,
                        f,
                        &ready_line,
                        [430.0, ty1],
                        0.85,
                        if ready > 0 {
                            Color::from_rgba(120, 255, 140, 255)
                        } else {
                            WHITE
                        },
                        Align::Left,
                    );
                    if !shop.is_empty() {
                        let name = &shop[shop_idx];
                        let cost = item_cost(sess.simulation(), name);
                        let price = cost.map(|(_, a)| a).unwrap_or(0);
                        let afford = cost
                            .and_then(|(slot, amount)| {
                                sess.simulation().balance(slot).map(|b| b >= amount)
                            })
                            .unwrap_or(false);
                        let afford_col = if afford {
                            WHITE
                        } else {
                            Color::from_rgba(255, 120, 120, 255)
                        };
                        let extra = match cat.production(name) {
                            Some(p) => format!(
                                "  +{} / {}m{:02}",
                                p.coins,
                                (p.timer_ms / 60000) % 60,
                                (p.timer_ms / 1000) % 60
                            ),
                            None => String::new(),
                        };
                        let lock = shop_unlock_refusal(&prog_tables, name, g.level);
                        let shop_line = format!(
                            "Boutique [P] {}/{}: {}  {}",
                            shop_idx + 1,
                            shop.len(),
                            name,
                            match &lock {
                                Some(refusal) => unlock_refusal_text(refusal),
                                None => format!("{} pieces{}", price, extra),
                            }
                        );
                        let afford_col = if lock.is_some() {
                            Color::from_rgba(170, 170, 170, 255)
                        } else {
                            afford_col
                        };
                        draw_label(
                            &atlases,
                            &[],
                            view,
                            f,
                            &shop_line,
                            [680.0, ty1],
                            0.85,
                            afford_col,
                            Align::Left,
                        );
                    }
                    let info = match selected {
                        Some(si) => {
                            if let Some(o) = g.objects.get(si) {
                                let timer = if o.next_ready_ms == 0 {
                                    String::new()
                                } else if o.next_ready_ms <= now {
                                    "  PRET".to_string()
                                } else {
                                    let left = (o.next_ready_ms - now) / 1000;
                                    let rew =
                                        cat.production(&o.name).map(|p| p.coins).unwrap_or(0);
                                    format!(
                                        "  pret dans {}m{:02}s (+{})",
                                        left / 60,
                                        left % 60,
                                        rew
                                    )
                                };
                                format!(
                                    "Selection: {} ({},{}){}  X vendre  fleches: curseur",
                                    o.name, o.x, o.y, timer
                                )
                            } else {
                                String::new()
                            }
                        }
                        None => "Clic: recolter / selectionner / poser  P: boutique  C: recolter tout  M: mini-jeux  O: collections  K: succes  S: sauvegarder  molette: zoom  clic droit: vue  F: echelle".to_string(),
                    };
                    draw_label(
                        &atlases,
                        &[],
                        view,
                        f,
                        &info,
                        [16.0, ty2],
                        0.7,
                        Color::from_rgba(200, 220, 240, 255),
                        Align::Left,
                    );
                    // L3 : bannière de montée de niveau / refus de déblocage.
                    if let Some((msg, until)) = &notice {
                        if (get_time() as f32) < *until {
                            draw_label(
                                &atlases,
                                &[],
                                view,
                                f,
                                msg,
                                [16.0, ty2 + 44.0],
                                0.78,
                                Color::from_rgba(255, 214, 90, 255),
                                Align::Left,
                            );
                        }
                    }
                    if (get_time() as f32) < save_flash_until {
                        let msg = if save_flash_ok {
                            "Sauvegarde OK"
                        } else {
                            "Echec sauvegarde"
                        };
                        let col = if save_flash_ok {
                            Color::from_rgba(120, 255, 140, 255)
                        } else {
                            Color::from_rgba(255, 120, 120, 255)
                        };
                        draw_label(
                            &atlases,
                            &[],
                            view,
                            f,
                            msg,
                            [16.0, ty2 + 22.0],
                            0.7,
                            col,
                            Align::Left,
                        );
                    }
                }
                // I1 measured corner elements (research/30 §5, confidence medium):
                // level badge, GOALS (bottom-left) and STUFF (bottom-right).
                if let (Some(f), Some((hv, hv_scale))) =
                    (&ui_font, hud_viewport(screen_width(), screen_height()))
                {
                    let g = sess.simulation().game();
                    let ts = 0.62 * 0.72;
                    let goals_ref = Hud::Goals.rect();
                    let goals = hud_rect(hv, goals_ref);
                    draw_rectangle(
                        goals.x,
                        goals.y,
                        goals.w,
                        goals.h,
                        Color::from_rgba(240, 132, 26, 235),
                    );
                    draw_rectangle_lines(
                        goals.x,
                        goals.y,
                        goals.w,
                        goals.h,
                        2.0,
                        Color::from_rgba(255, 220, 160, 230),
                    );
                    let gc = goals_ref.center();
                    draw_label(
                        &atlases,
                        &[],
                        hv,
                        f,
                        &lbl_quests,
                        [gc[0], goals_ref.origin[1] + goals_ref.size[1] * 0.62],
                        ts,
                        Color::from_rgba(255, 250, 230, 255),
                        Align::Center,
                    );
                    let stuff_ref = Hud::Stuff.rect();
                    let stuff = hud_rect(hv, stuff_ref);
                    draw_rectangle(
                        stuff.x,
                        stuff.y,
                        stuff.w,
                        stuff.h,
                        Color::from_rgba(58, 132, 214, 235),
                    );
                    draw_rectangle_lines(
                        stuff.x,
                        stuff.y,
                        stuff.w,
                        stuff.h,
                        2.0,
                        Color::from_rgba(190, 225, 255, 230),
                    );
                    let sc = stuff_ref.center();
                    draw_label(
                        &atlases,
                        &[],
                        hv,
                        f,
                        &lbl_shop,
                        [sc[0], stuff_ref.origin[1] + stuff_ref.size[1] * 0.62],
                        ts,
                        Color::from_rgba(255, 250, 230, 255),
                        Align::Center,
                    );
                    let badge_ref = Hud::Badge.rect();
                    let badge = hud_rect(hv, badge_ref);
                    let bx = badge.x + badge.w * 0.5;
                    let by = badge.y + badge.h * 0.5;
                    let r = badge.w.min(badge.h) * 0.46;
                    draw_circle(bx, by, r, Color::from_rgba(120, 84, 20, 255));
                    draw_circle(bx, by, r * 0.86, Color::from_rgba(255, 196, 48, 255));
                    draw_circle(bx, by, r * 0.66, Color::from_rgba(40, 74, 130, 255));
                    let lv = g.level.to_string();
                    let bc = badge_ref.center();
                    let r_ref = badge_ref.size[0].min(badge_ref.size[1]) * 0.46;
                    let _ = hv_scale;
                    draw_label(
                        &atlases,
                        &[],
                        hv,
                        f,
                        &lv,
                        [bc[0], bc[1] + r_ref * 0.42],
                        ts,
                        Color::from_rgba(255, 245, 210, 255),
                        Align::Center,
                    );
                }
                // ---- Mini-game overlay screen (M)
                if arcade_open {
                    draw_rectangle(
                        0.0,
                        0.0,
                        screen_width(),
                        screen_height(),
                        Color::from_rgba(6, 12, 24, 232),
                    );
                    if let (Some(f), Some(view)) = (&ui_font, sv) {
                        let text = |s: &str, x: f32, y: f32, sc: f32, col: Color| {
                            draw_label(&atlases, &[], view, f, s, [x, y], sc, col, Align::Left);
                        };
                        text(
                            "MINI-JEUX",
                            60.0,
                            90.0,
                            1.4,
                            Color::from_rgba(255, 214, 90, 255),
                        );
                        if let Some(res) = &arcade_last {
                            let rec = if res.new_record {
                                "  NOUVEAU RECORD"
                            } else {
                                ""
                            };
                            let line = format!(
                                "Resultat: {:?}  score {}  duree {} ms{}",
                                res.game, res.score, res.elapsed_ms, rec
                            );
                            text(
                                &line,
                                60.0,
                                150.0,
                                0.9,
                                Color::from_rgba(255, 240, 200, 255),
                            );
                            text(
                                "Entree / Espace: continuer",
                                60.0,
                                200.0,
                                0.75,
                                Color::from_rgba(180, 220, 255, 255),
                            );
                        } else if let Some(run) = sess.run() {
                            let name = match run.game {
                                MiniGame::KungFuScrat => "Kung Fu Scrat",
                                MiniGame::SidEggRescue => "Sid's Egg Rescue",
                            };
                            let line = format!("{}   score {}   {:?}", name, run.score, run.phase);
                            text(
                                &line,
                                60.0,
                                150.0,
                                0.9,
                                Color::from_rgba(255, 240, 200, 255),
                            );
                            let stats = format!("{:?}", run.stats());
                            text(
                                &stats,
                                60.0,
                                185.0,
                                0.68,
                                Color::from_rgba(220, 230, 240, 255),
                            );
                            let help = match run.game {
                                MiniGame::KungFuScrat => "Espace: frapper (ou demarrer)  X: manquer  P: pause  Entree: resultats  Echap: quitter",
                                MiniGame::SidEggRescue => "Espace: bulle  Bas: plonger  P: pause  Entree: resultats  Echap: quitter",
                            };
                            text(
                                help,
                                60.0,
                                240.0,
                                0.65,
                                Color::from_rgba(180, 220, 255, 255),
                            );
                        } else {
                            text(
                                "1: Kung Fu Scrat   2: Sid's Egg Rescue   M/Echap: fermer",
                                60.0,
                                140.0,
                                0.8,
                                Color::from_rgba(180, 220, 255, 255),
                            );
                            for (i, game_kind) in [MiniGame::KungFuScrat, MiniGame::SidEggRescue]
                                .iter()
                                .enumerate()
                            {
                                let level = sess.simulation().game().level;
                                let prog = sess.progress(*game_kind);
                                let (name, key, need) = match game_kind {
                                    MiniGame::KungFuScrat => (
                                        "Kung Fu Scrat",
                                        "1",
                                        unlock_rules.as_ref().map(|r| r.kung_fu_scrat.value),
                                    ),
                                    MiniGame::SidEggRescue => (
                                        "Sid's Egg Rescue",
                                        "2",
                                        unlock_rules.as_ref().map(|r| r.sid_egg_rescue.value),
                                    ),
                                };
                                let locked = unlock_rules
                                    .as_ref()
                                    .map(|r| !r.is_mini_game_unlocked(*game_kind, level))
                                    .unwrap_or(true);
                                let state = if locked {
                                    format!("verrouille (niveau {})", need.unwrap_or(0))
                                } else {
                                    "disponible".to_string()
                                };
                                let best = prog
                                    .high_score
                                    .map(|v| v.to_string())
                                    .unwrap_or_else(|| "-".to_string());
                                let line = format!(
                                    "[{}] {}  {}  record {}  parties {}",
                                    key, name, state, best, prog.completed_runs
                                );
                                text(
                                    &line,
                                    80.0,
                                    200.0 + 34.0 * i as f32,
                                    0.8,
                                    Color::from_rgba(235, 235, 235, 255),
                                );
                            }
                            text(
                                "Mode entrainement (aucune recompense chiffree decodee)",
                                60.0,
                                290.0,
                                0.62,
                                Color::from_rgba(190, 190, 190, 255),
                            );
                        }
                    }
                }
                // Fade-in after leaving the title screen, sampled from
                // `reborn_render::Transition::PANEL`.
                let faded = 1.0 - enter_fade.effect().alpha;
                if faded > 0.0 {
                    draw_rectangle(
                        0.0,
                        0.0,
                        screen_width(),
                        screen_height(),
                        Color::new(0.0, 0.0, 0.0, 0.65 * faded),
                    );
                }
                if is_key_pressed(KeyCode::F) {
                    zoom = if (zoom - native_zoom).abs() < 0.01 {
                        1.0
                    } else {
                        native_zoom
                    };
                    offset = Vec2::ZERO;
                }
            } else if let Some(v) = &village {
                hud = format!(
                    "MAP fallback: {} objects (no catalog/game)",
                    v.objects.len()
                );
            } else {
                hud = "WORLD  (start.data not found in cache/amz)".to_string();
            }
        } else if mode == 0 || header.is_none() {
            // Atlas mode: raw texture viewer (not sprite composition).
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
            // Sprite mode: BSPRITE poses and frames composed by `reborn_render`.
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
            let base = vec2(
                screen_width() / 2.0 - (bw / 2.0 + bx) * scale + offset.x,
                screen_height() / 2.0 - (bh / 2.0 + by) * scale + offset.y,
            );
            let origin = vec2(base.x + off.x * scale, base.y + off.y * scale);
            // subtle frame reference box
            draw_rectangle_lines(
                origin.x + bx * scale,
                origin.y + by * scale,
                bw * scale,
                bh * scale,
                1.0,
                Color::from_rgba(80, 90, 110, 180),
            );
            if let Some(view) = screen_view(screen_width(), screen_height()) {
                let ra = RenderAtlas {
                    id: index as u32,
                    header: h,
                };
                let content = if n_anims > 0 {
                    Content::Animation {
                        atlas: ra,
                        index: anim_idx,
                        elapsed_ms: (anim_clock * 1000.0) as u64,
                        tick_ms: SPRITE_TICK_MS,
                        plays: 0,
                    }
                } else {
                    Content::Frame(ra, cur_frame)
                };
                let mut item = Item::new(content, [base.x, base.y]);
                item.scale = [scale, scale];
                draw_items(&atlases, &[], view, &[item], WHITE);
            }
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

        // HUD bar (legacy draw_text only when the bitmap font is unavailable)
        if !hud.is_empty() {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                30.0,
                Color::from_rgba(0, 0, 0, 170),
            );
            if let (Some(f), Some(view)) = (&ui_font, screen_view(screen_width(), screen_height()))
            {
                draw_label(
                    &atlases,
                    &[],
                    view,
                    f,
                    &hud,
                    [12.0, 4.0],
                    0.7,
                    WHITE,
                    Align::Left,
                );
            } else {
                draw_text(&hud, 10.0, 21.0, 18.0, WHITE);
            }
        }
        extensions.draw();
        let diag_game = game_session.as_ref().map(|s| s.simulation().game());
        if monitor.frame(diag_game, selected, zoom, offset) {
            break;
        }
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
    fn glyph_mapping_keeps_frames_in_order_for_render_font() {
        let json = r#"{"schema":1,"atlases":{"1_000":{"mapping":[null,null,32,65,65,1040]}}}"#;
        let map = parse_glyph_mapping(json, "1_000").unwrap();
        assert_eq!(
            map,
            vec![None, None, Some(32), Some(65), Some(65), Some(1040)]
        );
        assert!(parse_glyph_mapping(r#"{"schema":2,"atlases":{}}"#, "1_000").is_none());
        assert!(parse_glyph_mapping(json, "3_000").is_none());
    }

    #[test]
    fn fade_uses_reborn_render_panel_transition() {
        let mut f = Fade::default();
        assert!(!f.visible());
        f.set(true);
        assert!(f.visible());
        f.update(Transition::PANEL.duration_ms as f32 / 2000.0);
        assert!((f.progress() - 0.75).abs() < 1e-6);
        assert_eq!(f.effect().offset, [0.0, 10.0]);
        f.update(Transition::PANEL.duration_ms as f32 / 1000.0);
        assert_eq!(f.progress(), 1.0);
        f.set(false);
        f.update(Transition::PANEL.duration_ms as f32 / 500.0);
        assert_eq!(f.progress(), 0.0);
        assert!(!f.visible());
    }

    #[test]
    fn hud_viewport_scales_measured_boxes() {
        let (view, scale) = hud_viewport(938.0, 522.0).unwrap();
        assert_eq!(scale, [1.0, 1.0]);
        let goals = hud_rect(view, Hud::Goals.rect());
        assert_eq!(
            (goals.x, goals.y, goals.w, goals.h),
            (14.0, 442.0, 69.0, 69.0)
        );
        let (view, _) = hud_viewport(1876.0, 1044.0).unwrap();
        let stuff = hud_rect(view, Hud::Stuff.rect());
        assert_eq!(
            (stuff.x, stuff.y, stuff.w, stuff.h),
            (1708.0, 916.0, 138.0, 100.0)
        );
    }

    #[test]
    fn font_advances_come_from_advance_marker() {
        use reborn_formats::bsprite::{FModule, Frame};
        let frame = Frame {
            first_fmodule: 0,
            fmodule_count: 1,
            rect_count: 0,
            bounds: None,
            collision: None,
        };
        let header = BspriteHeader {
            flags: 0,
            modules: vec![],
            fmodules: vec![FModule {
                module: 0,
                x: 7,
                y: 0,
                flags: 0,
            }],
            rects: vec![],
            frames: vec![frame, frame],
            aframes: vec![],
            anims: vec![],
            width: 1,
            height: 1,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        };
        let (advances, gap) = font_advances(&header);
        assert_eq!(advances, vec![7.0, 7.0]);
        assert_eq!(gap, 7.0);
    }

    fn put_str(d: &mut Vec<u8>, s: &str) {
        d.extend_from_slice(&(s.len() as u16).to_le_bytes());
        d.extend_from_slice(s.as_bytes());
    }

    fn element_record(name: &str, ty: u16, width: u16, height: u16) -> Vec<u8> {
        let mut e = Vec::new();
        put_str(&mut e, name);
        e.extend_from_slice(&ty.to_le_bytes());
        e.extend_from_slice(&0u16.to_le_bytes()); // subtype
        put_str(&mut e, ""); // loc_key
        for _ in 0..8 {
            e.extend_from_slice(&0u16.to_le_bytes()); // sprite/anim/v12c..v136
        }
        put_str(&mut e, ""); // a0
        for _ in 0..8 {
            e.extend_from_slice(&0u32.to_le_bytes()); // ints
        }
        e.extend_from_slice(&width.to_le_bytes());
        e.extend_from_slice(&height.to_le_bytes());
        e.push(0); // v144
        e.extend_from_slice(&0u32.to_le_bytes()); // v110
        for _ in 0..4 {
            e.extend_from_slice(&0u32.to_le_bytes()); // flags_a
        }
        e.extend_from_slice(&0u32.to_le_bytes()); // b64
        e.extend_from_slice(&0u16.to_le_bytes()); // list_a count
        e.extend_from_slice(&0u32.to_le_bytes()); // flag142
        e.extend_from_slice(&0u32.to_le_bytes()); // list_strings count
        e.extend_from_slice(&0u32.to_le_bytes()); // v108
        e.extend_from_slice(&0u32.to_le_bytes()); // v10c
        e.extend_from_slice(&0u32.to_le_bytes()); // b60
        put_str(&mut e, ""); // holiday
        e.extend_from_slice(&0u16.to_le_bytes()); // v138
        e.extend_from_slice(&0u32.to_le_bytes()); // flag143
        e.extend_from_slice(&0u32.to_le_bytes()); // v114
        e.extend_from_slice(&0u32.to_le_bytes()); // v118
        e.extend_from_slice(&0u32.to_le_bytes()); // extra[0]
        e.extend_from_slice(&0u32.to_le_bytes()); // extra[1]
        e.extend_from_slice(&0u32.to_le_bytes()); // v128
        e
    }

    fn element_table(records: &[(&str, u16, u16, u16)]) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&(records.len() as u32).to_le_bytes());
        for (name, ty, w, h) in records {
            d.extend_from_slice(&element_record(name, *ty, *w, *h));
        }
        d
    }

    fn collection_table() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "collect_a");
        put_str(&mut d, "loc_name");
        put_str(&mut d, "loc_desc");
        for a in ["ani_a", "", "", ""] {
            put_str(&mut d, a);
        }
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&5000u32.to_le_bytes());
        put_str(&mut d, "");
        d.extend_from_slice(&1u32.to_le_bytes());
        d
    }

    fn achievement_table() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "level_05");
        d.extend_from_slice(&2u32.to_le_bytes());
        put_str(&mut d, "title");
        put_str(&mut d, "desc");
        put_str(&mut d, "");
        d.extend_from_slice(&5u32.to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&11u16.to_le_bytes());
        for id in [24924u32, 24925, 26380] {
            d.extend_from_slice(&id.to_le_bytes());
        }
        d.extend_from_slice(&902u16.to_le_bytes());
        d.extend_from_slice(&25u16.to_le_bytes());
        d
    }

    fn unlock_table(entries: &[(&str, u16)]) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        for (name, level) in entries {
            put_str(&mut d, name);
            put_str(&mut d, "desc");
            put_str(&mut d, "UI");
            d.extend_from_slice(&[0u8; 6]); // a, b, c
            d.extend_from_slice(&level.to_le_bytes());
            d.extend_from_slice(&0u16.to_le_bytes()); // empty list
        }
        d
    }

    #[test]
    fn parses_minigame_unlock_levels_from_21_018() {
        let d = unlock_table(&[
            ("SOCIAL", 6),
            ("KUNG_FU_SCRAT", 3),
            ("SID_DIVING_MINIGAME", 30),
            ("DINO_WORLD", 25),
            ("DINO_WORLD_UNLOCK", 35),
        ]);
        let r = parse_unlock_rules(&d).unwrap();
        assert_eq!(r.kung_fu_scrat.value, 3);
        assert_eq!(r.sid_egg_rescue.value, 30);
        assert_eq!(r.dino_world_access.value, 25);
        assert_eq!(r.dino_world_free_unlock.value, 35);
        assert!(r.is_mini_game_unlocked(MiniGame::KungFuScrat, 3));
        assert!(!r.is_mini_game_unlocked(MiniGame::SidEggRescue, 29));
        assert!(parse_unlock_rules(&unlock_table(&[("SOCIAL", 6)])).is_none());
    }

    fn progression_fixture() -> ProgressionTables {
        use reborn_formats::vip::LabelDef;
        let mut shop = HashMap::new();
        shop.insert(
            "deco_locked".to_string(),
            ShopEntry {
                tag: 0,
                name: "deco_locked".into(),
                price: 100,
                flags: 0,
                price2: 0,
                category: 5,
                field_44: 0,
                id: 1,
                field_5c: 0,
                field_48: 0,
                field_4c: 0,
            },
        );
        shop.insert(
            "deco_free".to_string(),
            ShopEntry {
                tag: 0,
                name: "deco_free".into(),
                price: 50,
                flags: 1,
                price2: 0,
                category: 30,
                field_44: 0,
                id: 2,
                field_5c: 0,
                field_48: 0,
                field_4c: 0,
            },
        );
        ProgressionTables {
            curve: Some(LevelCurve::from_steps(vec![5, 10]).unwrap()),
            benefits: vec![VipBenefitDef {
                name: "coin_level_up_0".into(),
                kind: 14,
                value: 25,
                loc_key: "coin_level_up_0".into(),
                vip_level: "VIP_LEVEL_0".into(),
                flag: 0,
            }],
            labels: Some(VipLabels::from_entries(vec![LabelDef {
                key: "VIP_LEVEL_0".into(),
                group: "VIP".into(),
                value: "0".into(),
            }])),
            tiers: parse_unlock_tiers(&unlock_table(&[
                ("KUNG_FU_SCRAT", 3),
                ("DINO_WORLD", 25),
            ]))
            .unwrap(),
            shop,
        }
    }

    fn ui_game(level: u32, xp: u64) -> Game {
        let mut g = Game::new(&Village {
            bounds: [0, 0, 10, 10],
            plots: vec![],
            objects: vec![],
        });
        g.level = level;
        g.xp = xp;
        g.now_ms = 1000;
        g
    }

    #[test]
    fn progression_summary_tracks_next_level_and_max() {
        let tables = progression_fixture();
        let p = progression_state(&tables, &ui_game(1, 2)).unwrap();
        assert_eq!(p.xp_to_next(), Some(3));
        let line = xp_summary(&p);
        assert!(line.contains("Niv 1"));
        assert!(line.contains("XP 2/5"));
        assert!(line.contains("3 restants"));
        // Niveau max (steps.len() + 1 = 3) : plus de seuil, XP conservée.
        let p = progression_state(&tables, &ui_game(3, 42)).unwrap();
        assert_eq!(p.xp_to_next(), None);
        assert!(xp_summary(&p).contains("MAX"));
        // Sans table 21_011, pas d'état de progression (aucun crash).
        assert!(progression_state(&ProgressionTables::default(), &ui_game(1, 0)).is_none());
    }

    #[test]
    fn progression_state_rolls_over_inconsistent_saved_xp() {
        let tables = progression_fixture();
        // XP 17 dépasse le seuil du niveau 1 (5) : report sur les paliers.
        let p = progression_state(&tables, &ui_game(1, 17)).unwrap();
        assert_eq!(p.level(), 3);
        assert_eq!(p.xp(), 2);
    }

    #[test]
    fn level_up_events_resolve_vip_bonus_without_inventing_base() {
        let tables = progression_fixture();
        let events = level_up_events(&tables, 1, 2, 7_000, 0);
        assert_eq!(events.len(), 1);
        let e = &events[0];
        assert_eq!((e.from_level, e.to_level, e.at_ms), (1, 2, 7_000));
        assert!(e.reward.is_none());
        let msg = level_up_message(e, &tables);
        assert!(msg.contains("NIVEAU 2"));
        assert!(msg.contains("bonus VIP 25%"));
        // Sans bonus VIP dans les tables, le message reste honnête.
        let no_vip = ProgressionTables {
            curve: tables.curve.clone(),
            ..Default::default()
        };
        let msg = level_up_message(e, &no_vip);
        assert!(msg.contains("base de pieces non decodee"));
        // Sans table de niveaux, aucun événement n'est produit.
        let empty = ProgressionTables::default();
        assert!(level_up_events(&empty, 1, 2, 0, 0).is_empty());
        assert!(level_up_message(e, &empty).contains("NIVEAU 2"));
    }

    #[test]
    fn shop_gate_blocks_below_required_level() {
        let tables = progression_fixture();
        let refusal = shop_unlock_refusal(&tables, "deco_locked", 4).unwrap();
        assert_eq!(
            refusal,
            UnlockRefusal::LevelTooLow {
                required: 5,
                current: 4
            }
        );
        assert!(unlock_refusal_text(&refusal).contains("niveau 5 requis"));
        assert!(shop_unlock_refusal(&tables, "deco_locked", 5).is_none());
        // Devise non-pièces (`flags == 1`) : condition non décodée, pas de verrou.
        assert!(shop_unlock_refusal(&tables, "deco_free", 1).is_none());
        // Élément absent de `21_002` : aucune condition inventée.
        assert!(shop_unlock_refusal(&tables, "inconnu", 1).is_none());
    }

    #[test]
    fn unlock_tiers_report_conditions_by_level() {
        let tables = progression_fixture();
        let lang = HashMap::new();
        let lines = unlock_tier_lines(&tables, 3, &lang);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], ("KUNG_FU_SCRAT".to_string(), true, 3));
        assert_eq!(lines[1], ("DINO_WORLD".to_string(), false, 25));
        let lines = unlock_tier_lines(&tables, 25, &lang);
        assert!(lines.iter().all(|(_, open, _)| *open));
    }

    #[test]
    fn quest_conditions_list_level_and_completed_gates() {
        let def = QuestDef {
            name: "Q".into(),
            a: 0,
            b: 0,
            prereqs: vec![
                reborn_formats::quests::Prereq {
                    mode: 2,
                    value: "5".into(),
                    extra: 0,
                    quest: String::new(),
                },
                reborn_formats::quests::Prereq {
                    mode: 1,
                    value: String::new(),
                    extra: 0,
                    quest: "Breeding1".into(),
                },
                reborn_formats::quests::Prereq {
                    mode: 0,
                    value: "x".into(),
                    extra: 0,
                    quest: String::new(),
                },
            ],
            tasks: vec![],
            reward_a: 0,
            reward_b: 0,
            reward_c: 0,
            entity: String::new(),
            loc_intro: String::new(),
            intro_flag: 0,
            loc_title: String::new(),
            loc_hint: String::new(),
            loc_end: String::new(),
            quest_id: 0,
            condition: String::new(),
            flags: [0; 4],
            extra_u16: vec![],
            tail: [0; 2],
        };
        let lines = quest_condition_lines(&def, 4, |q| q == "Breeding1");
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], ("Niveau 5 requis".to_string(), false));
        assert_eq!(lines[1], ("Quete Breeding1 terminee".to_string(), true));
        assert_eq!(
            quest_unlocked(&def, 4, |_| true),
            Err(UnlockRefusal::LevelTooLow {
                required: 5,
                current: 4
            })
        );
        assert!(quest_unlocked(&def, 5, |q| q == "Breeding1").is_ok());
    }

    #[test]
    fn restored_level_and_xp_feed_the_progression_display() {
        let tables = progression_fixture();
        let mut g = ui_game(1, 0);
        // Ce que `progress::restore` et `patch_player` réinjectent au chargement.
        g.level = 2;
        g.xp = 4;
        let p = progression_state(&tables, &g).unwrap();
        assert_eq!(p.level(), 2);
        assert_eq!(p.xp_to_next(), Some(6));
        assert!(xp_summary(&p).contains("XP 4/10"));
    }

    #[test]
    fn default_nursery_matches_free_first_slot() {
        let file = BreedingFile::parse(&default_nursery()).unwrap();
        assert!(file.slots[0].is_free());
        assert_eq!(file.slots[0].flag, 0);
        assert_eq!(file.slots[1].state, 0);
        assert_eq!(file.slots[2].state, 0);
        assert_eq!(file.padding.len(), 3);
    }

    #[test]
    fn grid_and_sites_cover_object_footprints() {
        let elems = element_table(&[("deco_a", 2, 3, 2), ("ani_b", 0, 1, 1)]);
        let catalog = Catalog::from_elements(&elems).unwrap();
        let map = SaveFile {
            header: default_header(),
            objects: vec![
                reborn_formats::save::SaveObject {
                    name: "deco_a".into(),
                    x: 2,
                    y: 3,
                    raw: [0u8; 18],
                },
                reborn_formats::save::SaveObject {
                    name: "ani_b".into(),
                    x: 5,
                    y: 1,
                    raw: [0u8; 18],
                },
            ],
        };
        let plain = map.encode();
        let (grid, sites) = build_grid_and_sites(&plain, &catalog).unwrap();
        assert_eq!(sites.len(), 2);
        let rect = GridRect {
            x: 2,
            y: 3,
            width: 3,
            height: 2,
        };
        assert!(grid.blocked(rect, GRID_PLACE_MASK, reborn_core::village::Bounds::Strict));
        let free = GridRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        assert!(!grid.blocked(free, GRID_PLACE_MASK, reborn_core::village::Bounds::Strict));
        let placement = make_placement(&catalog, "deco_a", 10, 10);
        assert_eq!(
            (placement.footprint.width, placement.footprint.height),
            (3, 2)
        );
        assert_eq!(collection_event_args(&catalog, "ani_b"), (0, 1));
        assert_eq!(collection_event_args(&catalog, "deco_a"), (1, 4));
    }

    #[test]
    fn staged_save_blocks_decode_in_original_formats() {
        let ct = collection_table();
        let at = achievement_table();
        let map = SaveFile {
            header: default_header(),
            objects: vec![],
        };
        let map_plain = map.encode();
        let statuses = encode_quests(&[]);
        let nursery = default_nursery();
        let collections = CollectionLog::from_table(&ct).unwrap().to_plaintext();
        let achievements = AchievementLog::from_table(&at).unwrap().to_plaintext();
        let blocks = Blocks {
            map: &map_plain,
            statuses: &statuses,
            nursery: &nursery,
            collections: &collections,
            achievements: &achievements,
        };
        let dir = std::env::temp_dir().join(format!("reborn-u1-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("IceAgeMap");
        let tx = transaction::Session::open(&path).unwrap();
        let mut batch = progress::Batch::default();
        stage_save_blocks(blocks, &path, &mut batch).unwrap();
        batch.commit(&tx).unwrap();
        drop(tx);
        let enc = std::fs::read(&path).unwrap();
        assert_eq!(SaveFile::decode(&enc), Some(map));
        let st = std::fs::read(path.with_file_name("IceAgeQuestStatuses")).unwrap();
        assert_eq!(
            parse_quests(&reborn_formats::xor32_decode(&st)),
            Some(vec![])
        );
        let br = std::fs::read(path.with_file_name("IceAgeBreeding")).unwrap();
        let br = Nursery::from_plaintext(&reborn_formats::xor32_decode(&br)).unwrap();
        assert!(br.slots()[0].is_free());
        let co = std::fs::read(path.with_file_name("IceAgeCollections")).unwrap();
        let co = CollectionLog::from_plaintext(&ct, &reborn_formats::xor32_decode(&co)).unwrap();
        assert_eq!(co.to_plaintext(), collections);
        let ac = std::fs::read(path.with_file_name("IceAgeNewAchievements")).unwrap();
        let ac = AchievementLog::from_plaintext(&at, &reborn_formats::xor32_decode(&ac)).unwrap();
        assert_eq!(ac.to_plaintext(), achievements);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod audio_tests {
    use super::*;

    #[test]
    fn manifest_parser_reads_loop_bank_and_group() {
        let text = "m_map_1\tm_map_1.wav\tyes\tMaster\tMUSIC\tm_env\n\
sfx_lose\tsfx_lose.wav\tno\tMaster\tOBJECT\tsfx_prod_elements\n\
sfx_roulette_tick\tsfx_roulette_tick.wav\tno\tMaster\t\t\n";
        let rows = parse_audio_manifest(text);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].label, "m_map_1");
        assert!(rows[0].looping);
        assert_eq!(rows[0].bank, "MUSIC");
        assert_eq!(rows[0].group, "m_env");
        assert!(!rows[1].looping);
        assert_eq!(rows[1].bank, "OBJECT");
        assert_eq!(rows[2].bank, "");
    }

    #[test]
    fn soundpack_events_parse_candidate_lists() {
        let xml = "<soundpack><events size=\"2\">\n\
<event label=\"m_map\" params=\"1.0\" type=\"random\" value=\"m_map_1,m_map_2\"/>\n\
<event label=\"evt_scrat_moves \" params=\"4.0\" type=\"random\" value=\"sfx_scratch_moves_1, sfx_scratch_moves_2\"/>\n\
</events></soundpack>";
        let events = parse_soundpack_events(xml);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].0, "m_map");
        assert_eq!(events[0].1, ["m_map_1", "m_map_2"]);
        assert_eq!(events[1].0, "evt_scrat_moves");
        assert_eq!(events[1].1.len(), 2);
    }

    #[test]
    fn bank_names_map_to_core_audio_rules() {
        assert_eq!(bank_from_name("MUSIC"), Some(Bank::Music));
        assert_eq!(bank_from_name(" p_amb "), Some(Bank::PersonalAmbience));
        assert_eq!(bank_from_name("ANIMAL"), Some(Bank::Animal));
        assert_eq!(bank_from_name(""), None);
        assert_eq!(bank_from_name("inconnue"), None);
        for (name, bank) in [
            ("DEFAULT", Bank::Default),
            ("MUSIC", Bank::Music),
            ("MC", Bank::Mc),
            ("OBJECT", Bank::Object),
            ("AMB", Bank::Amb),
            ("P_AMB", Bank::PersonalAmbience),
            ("NPC", Bank::Npc),
            ("UI", Bank::Ui),
            ("ANIMAL", Bank::Animal),
        ] {
            assert_eq!(bank_from_name(name), Some(bank));
            assert!(BANK_RULES.iter().any(|r| r.bank == bank));
        }
    }

    #[test]
    fn rng_is_deterministic_and_stays_in_bounds() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..32 {
            let da = a.range(5_000, 15_000);
            let db = b.range(5_000, 15_000);
            assert_eq!(da, db);
            assert!((5_000..=15_000).contains(&da));
        }
        let mut c = Rng::new(7);
        for _ in 0..64 {
            assert!((20_000..=30_000).contains(&c.range(20_000, 30_000)));
            assert!(c.below(4) < 4);
            assert_eq!(c.below(0), 0);
        }
    }

    #[test]
    fn soundpack_xml_extraction_finds_embedded_document() {
        let mut blob = vec![0u8, 1, 2];
        blob.extend_from_slice(b"<?xml version=\"1.0\" ?><soundpack><events/></soundpack>");
        blob.extend_from_slice(&[0u8, 9]);
        let start = find_subslice(&blob, b"<?xml").unwrap();
        let tail = &blob[start..];
        let end = find_subslice(tail, b"</soundpack>").unwrap() + "</soundpack>".len();
        let xml = String::from_utf8_lossy(&tail[..end]);
        assert!(xml.starts_with("<?xml"));
        assert!(xml.ends_with("</soundpack>"));
    }
}
