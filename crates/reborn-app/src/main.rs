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
mod menu;
mod mods;
#[cfg(test)]
mod mutations;
mod progress;
mod scene_ui;
mod textures;
mod transaction;
mod ui_achievements;
mod ui_completion;
mod ui_hud;
mod ui_levelup;
mod ui_menu;
mod ui_minigames;
mod ui_nursery;
mod ui_online_store;
mod ui_quests;
mod ui_reborn;
mod ui_shop;
mod ui_text;
mod ui_tutorial;
mod ui_unlocks;
mod ui_vip;
use menu::Preferences;
use reborn_render::scenes::Screen;
use scene_ui::world;
use scene_ui::{Rows, Selection};
use ui_completion::{CollectionsState, CollectionsTab, Completion, CompletionQueue, RewardStatus};
#[cfg(test)]
use ui_menu::MenuOutcome;
use ui_menu::{
    identity,
    reading::{Page, Reader},
};
use ui_reborn::{Back, Detail, Navigation, PointerEvent, PointerOutcome, Window};
use ui_shop::{SaleOffer, SaleOutcome, SaleRefusal, SaleState};
use ui_shop::{PurchaseOffer, PurchaseOutcome, PurchaseRefusal, PurchaseState};

use macroquad::audio::{
    load_sound, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use macroquad::prelude::*;
use reborn_core::audio::{
    ActiveCue, AmbientRoll, AudioModel, Bank, Command, Cue, GameplaySound, GameplayTransition,
    PlaybackBehaviour, PlaybackStatus, RandomEvent, RandomInputs, VillageFrame,
    World as AudioWorld, BANK_RULES,
};
use reborn_core::breeding::Nursery;
use reborn_core::collections::{AchievementLog, CollectionLog, World as CollWorld};
use reborn_core::game::{self, Blocks, Initial, Session, Tables};
use reborn_core::minigames::{
    Confidence, GamePhase, KungFuPhase, MiniGame, PlayMode, RewardScale, RunResult, RunState,
    RunStats, Sourced, UnlockRules,
};
use reborn_core::progression::{
    check_element_unlock, check_quest_prereqs, level_up_coin_benefit, parse_unlock_tiers,
    LevelCurve, LevelUp, LevelUpPolicy, Progression, UnlockRefusal, UnlockTier, VipLabels,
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
use reborn_formats::village::{parse_village, Village};
use reborn_formats::vip::{parse_vip_benefits, VipBenefitDef};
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
                tex.set_filter(textures::filter_mode(&name));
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

fn renderable(text: &str, font: &RenderFont, lang: &HashMap<String, String>) -> String {
    let supported = |c: char| c.is_whitespace() || font.glyph(c).is_some();
    if let Some(mark) = lang
        .get("MessageQuestionMark")
        .and_then(|s| s.chars().find(|c| supported(*c)))
    {
        ui_reborn::replace_missing_glyphs(text, supported, mark)
    } else {
        text.chars().filter(|c| supported(*c)).collect()
    }
}
fn hud_label_scale(width: f32, available: f32, preferred: f32) -> f32 {
    ui_reborn::label_scale(width, available, preferred, ui_reborn::MIN_LABEL_SCALE)
}

/// Resolved element sprite: render sheet id and animation index (`21_001`).
#[derive(Clone, Copy)]
struct SpriteRef {
    sheet: usize,
    anim: usize,
}

#[derive(Default)]
struct ResidentPlayback {
    elapsed: u64,
    action: Option<(usize, u64)>,
}

impl ResidentPlayback {
    // Only explicit, playable sequences interrupt the current phase.
    fn start(&mut self, sequence: Option<usize>, header: &BspriteHeader) {
        let Some(index) = sequence else { return };
        let Some(timeline) = header.anims.get(index).and_then(|anim| {
            reborn_core::anim::Timeline::new(
                *anim,
                &header.aframes,
                header.frames.len(),
                WORLD_TICK_MS,
            )
        }) else {
            return;
        };
        self.action = Some((index, timeline.cycle_ms()));
        self.elapsed = 0;
    }

    fn advance(&mut self, delta: u64) {
        self.elapsed = self.elapsed.saturating_add(delta);
        if let Some((_, duration)) = self.action {
            if self.elapsed >= duration {
                self.elapsed -= duration;
                self.action = None;
            }
        }
    }

    // The simulation supplies a fixed tile. Only compose applies the
    // AFrame displacement and orientation, relative to this projected pivot.
    fn item<'a>(
        &self,
        atlas: RenderAtlas<'a>,
        idle: usize,
        pivot: [f32; 2],
        scale: f32,
    ) -> Item<'a> {
        let (index, elapsed_ms, plays) = self.sample(idle);
        let content = Content::Animation {
            atlas,
            index,
            elapsed_ms,
            tick_ms: WORLD_TICK_MS,
            plays,
        };
        let mut item = Item::new(content, pivot);
        item.scale = [scale; 2];
        item
    }

    fn sample(&self, idle: usize) -> (usize, u64, u32) {
        match self.action {
            Some((index, _)) => (index, self.elapsed, 1),
            None => (idle, self.elapsed, 0),
        }
    }
}

#[derive(Default)]
struct VillageClocks {
    last_ms: Option<u64>,
    paused: bool,
    // Preserve phases when removal shifts vector indices. Rebuild the
    // identity lookup only when the ordered list of placements changes.
    tracks: Vec<((String, i32, i32), ResidentPlayback)>,
}

impl VillageClocks {
    fn sync(&mut self, objects: &[reborn_core::PlacedObject], now_ms: u64, paused: bool) {
        let delta = if self.paused {
            0
        } else {
            now_ms.saturating_sub(self.last_ms.unwrap_or(now_ms))
        };
        self.last_ms = Some(now_ms);
        self.paused = paused;
        for (_, playback) in &mut self.tracks {
            playback.advance(delta);
        }
        if objects.len() == self.tracks.len()
            && objects
                .iter()
                .zip(&self.tracks)
                .all(|(o, ((name, x, y), _))| o.name == *name && o.x == *x && o.y == *y)
        {
            return;
        }
        let mut previous = HashMap::new();
        for (key, playback) in self.tracks.drain(..).rev() {
            previous.entry(key).or_insert_with(Vec::new).push(playback);
        }
        self.tracks.extend(objects.iter().map(|o| {
            let key = (o.name.clone(), o.x, o.y);
            let playback = previous
                .get_mut(&key)
                .and_then(Vec::pop)
                .unwrap_or_default();
            (key, playback)
        }));
    }

    #[cfg(test)]
    fn elapsed(&self, index: usize) -> u64 {
        self.tracks[index].1.elapsed
    }
}

// Observe a committed placement only. Neither a timer nor a click creates a baby.
// The declared occupant animation is a client fallback, not a known hatch ID.
#[derive(Default)]
enum NurseryArrival {
    #[default]
    Idle,
    Watching {
        nest: usize,
        species: String,
        previous: Vec<(i32, i32)>,
    },
    Playing {
        nest: usize,
        key: (String, i32, i32),
    },
}

impl NurseryArrival {
    /// Returns true once when the nursery detail can close.
    fn update<'a>(
        &mut self,
        detail: Option<(usize, &NurserySlot)>,
        clocks: &mut VillageClocks,
        sequence: impl FnOnce(usize) -> Option<(usize, &'a BspriteHeader)>,
    ) -> bool {
        if let Self::Playing { nest, key } = self {
            let current = detail.is_some_and(|(i, slot)| i == *nest && slot.is_free());
            let track = clocks.tracks.iter_mut().find(|(id, _)| id == key);
            if let Some((_, player)) = track {
                if current && player.action.is_some() {
                    return false;
                }
                if !current {
                    player.action = None;
                }
            }
            *self = Self::Idle;
            return current;
        }
        let Some((index, slot)) = detail else {
            *self = Self::Idle;
            return false;
        };
        if slot.is_free() {
            let Self::Watching {
                nest,
                species,
                previous,
            } = std::mem::take(self)
            else {
                return false;
            };
            if index != nest {
                return false;
            }
            let family = clocks
                .tracks
                .iter()
                .enumerate()
                .filter(|(_, ((name, _, _), _))| *name == species);
            if family.clone().count() != previous.len() + 1 {
                return false;
            }
            let mut additions = family.filter(|(_, ((_, x, y), _))| !previous.contains(&(*x, *y)));
            let Some((i, (key, _))) = additions.next() else {
                return false;
            };
            if additions.next().is_some() {
                return false;
            }
            let Some((anim, header)) = sequence(i) else {
                return true;
            };
            let key = key.clone();
            let player = &mut clocks.tracks[i].1;
            player.start(Some(anim), header);
            if player.action.is_none() {
                return true;
            }
            *self = Self::Playing { nest, key };
            return false;
        }
        if slot.species.is_empty() {
            *self = Self::Idle;
        } else if !matches!(self, Self::Watching { nest, species, .. }
            if *nest == index && *species == slot.species)
        {
            let previous = clocks
                .tracks
                .iter()
                .filter(|((name, _, _), _)| *name == slot.species)
                .map(|((_, x, y), _)| (*x, *y))
                .collect();
            *self = Self::Watching {
                nest: index,
                species: slot.species.clone(),
                previous,
            };
        }
        false
    }
}

struct WorldObj {
    name: String,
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
    // One slot per placement, even when several occupants share a variant.
    // Resolve current keys before borrowing the extra atlases for the draw pass.
    fn occupant_sprites(&mut self, objects: &[reborn_core::PlacedObject]) -> Vec<Option<SpriteRef>> {
        objects.iter().map(|o| self.resolve(&o.name)).collect()
    }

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
            texture.set_filter(textures::filter_mode(&blob));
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
        world.objects.push(WorldObj {
            name: o.name.clone(),
            x: o.x,
            y: o.y,
        });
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
    let atlas = atlases.iter().position(|a| {
        a.name
            .strip_suffix(".png")
            .is_some_and(|s| blob_name(s) == "1_000.bin")
            && a.header.is_some()
    })?;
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
            // PANEL samples the same curve in reverse when closing.
            self.elapsed_ms = Transition::PANEL.duration_ms.saturating_sub(self.elapsed_ms);
        }
    }

    fn visible(&self) -> bool {
        self.open || self.elapsed_ms < Transition::PANEL.duration_ms
    }

    fn update(&mut self, delta_ms: u64) {
        let elapsed = self.elapsed_ms.saturating_add(delta_ms);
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

pub(crate) fn with_alpha(c: Color, a: f32) -> Color {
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
            Command::PlayIfNotPlaying { cue, looping } => {
                self.start_cue(cue, looping, true, now_ms)
            }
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
        let looping_flag =
            looping.unwrap_or_else(|| meta.as_ref().map(|m| m.looping).unwrap_or(false));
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
        let bank = event.bank().or_else(|| bank_from_name(&meta.bank));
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
/// Icône inline `.LANG` `\[nn]` → clé `.LANG` du libellé de ressource
/// (research/54). Provenance : usages des mêmes chaînes (`MarketBuyWithCoins`
/// « Buy with \[22] » → pièces, `MarketBuyWithCash` « Buy with \[29] » →
/// glands, `MarketBuyWithHearts` « Buy with \[50] » → cœurs). Confiance
/// moyenne : déduit des chaînes, sans décodage du moteur d'origine.
fn lang_icon_key(id: &str) -> Option<&'static str> {
    match id {
        "22" => Some("MainHelp_Resources_Coins_Title"),
        "29" => Some("MainHelp_Resources_Cash_Title"),
        "50" => Some("MainHelp_Resources_Reputation_Title"),
        _ => None,
    }
}

/// Formate une chaîne `.LANG` pour l'affichage (PC-08, research/54) :
/// `\n`/`\t` décodés, icône inline `\[nn]` remplacée par le libellé localisé
/// de la ressource (id inconnu retiré), `%i`/`%d`/`%s` consommés dans `args`.
/// `None` si un substituant n'a pas de valeur : l'appelant masque la chaîne
/// plutôt que d'afficher un jeton brut.
fn format_lang(raw: &str, lang: &HashMap<String, String>, args: &[String]) -> Option<String> {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut next = 0usize;
    while i < chars.len() {
        match chars[i] {
            '\\' => match chars.get(i + 1) {
                Some('n') => {
                    out.push('\n');
                    i += 2;
                }
                Some('t') => {
                    out.push('\t');
                    i += 2;
                }
                Some('[') => {
                    let mut j = i + 2;
                    let mut id = String::new();
                    while j < chars.len() && chars[j].is_ascii_digit() {
                        id.push(chars[j]);
                        j += 1;
                    }
                    if chars.get(j) == Some(&']') {
                        if let Some(text) = lang_icon_key(&id).and_then(|k| lang.get(k)) {
                            out.push_str(text);
                        }
                        i = j + 1;
                    } else {
                        out.push('[');
                        i += 2;
                    }
                }
                Some(c) => {
                    out.push(*c);
                    i += 2;
                }
                None => {
                    out.push('\\');
                    i += 1;
                }
            },
            '%' => {
                if matches!(chars.get(i + 1), Some('i') | Some('d') | Some('s')) {
                    let value = args.get(next)?;
                    next += 1;
                    out.push_str(value);
                    i += 2;
                } else {
                    out.push('%');
                    i += 1;
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    Some(out)
}

pub(crate) fn label(lang: &HashMap<String, String>, key: &str, fallback: &str) -> String {
    lang.get(key)
        .and_then(|raw| format_lang(raw, lang, &[]))
        .unwrap_or_else(|| fallback.to_string())
}

/// Nom localisé d'un élément du catalogue, `None` si la clé `.LANG` manque ou
/// si la chaîne garde un substituant sans valeur (PC-08).
fn element_name(lang: &HashMap<String, String>, catalog: &Catalog, name: &str) -> Option<String> {
    let raw = lang.get(&catalog.elements.get(name)?.loc_key)?;
    if raw.trim().is_empty() {
        return None;
    }
    format_lang(raw, lang, &[])
}

/// Libellé générique localisé quand le nom d'un élément n'est pas résolu
/// (PC-18) : clé `.LANG` `MessageQuestionMark` (FR « ? »), jamais l'identifiant
/// brut `ani_*`, et diagnostic journalisé hors capture.
fn missing_name_label(lang: &HashMap<String, String>, name: &str) -> String {
    event!(3, "loc key missing for {}", name);
    label(lang, "MessageQuestionMark", "?")
}

/// Libellé d'affichage d'un élément : nom `.LANG` formaté, sinon libellé
/// générique localisé + diagnostic (PC-18).
fn element_label(lang: &HashMap<String, String>, catalog: Option<&Catalog>, name: &str) -> String {
    catalog
        .and_then(|c| element_name(lang, c, name))
        .unwrap_or_else(|| missing_name_label(lang, name))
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

// =====================================================================
// R6 — écrans principaux (docs/validation/01..06).
// Structure, libellés `.LANG`, transitions `reborn_render::Transition` et
// sons `sfx_*` : provenance research/30 §4-§7. Les positions des panneaux
// restent des constantes client (aucune table de layout, research/30 §2).
// =====================================================================

/// Panneaux plein écran du village (une seule pile, retour `sfx_ui_back`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Panel {
    Shop,
    Quests,
    Nursery,
    Collections,
    Achievements,
    Unlocks,
    Status,
    Vip,
    Events,
    Help,
    Guide,
    Options,
}

/// 9 onglets de la boutique (`Mainstore_category_*`, sections `.LANG` 0..8,
/// recherche/30 §4). Le libellé vient du cache ; le repli anglais n'est
/// utilisé que si la clé manque.
const SHOP_CATEGORY_KEYS: [(&str, &str); 9] = [
    ("Mainstore_category_decoration", "Decorations"),
    ("Mainstore_category_special", "Special"),
    ("Mainstore_category_new", "New"),
    ("Mainstore_category_animals", "Animals"),
    ("Mainstore_category_fun", "Attractions"),
    ("Mainstore_category_social", "Friends"),
    ("Mainstore_category_habitat", "Habitats"),
    ("Mainstore_category_holiday", "Holiday"),
    ("Mainstore_category_vip", "VIP"),
];

fn shop_category_labels(lang: &HashMap<String, String>) -> Vec<String> {
    SHOP_CATEGORY_KEYS
        .iter()
        .map(|(key, fallback)| label(lang, key, fallback))
        .collect()
}

/// Onglet boutique d'un élément `21_001`. Le champ `category` de `21_002`
/// est un palier de prix (0..90), pas l'onglet : la correspondance est
/// déduite du préfixe du nom (research/30 §4, confiance moyenne).
fn shop_category(name: &str) -> usize {
    if name.contains("vip") {
        8
    } else if name.starts_with("ani_") {
        3
    } else if name.starts_with("deco_") || name.starts_with("env_") {
        0
    } else if name.starts_with("fun_") {
        4
    } else if name.starts_with("hab_") || name.starts_with("spe_home") {
        6
    } else if name.starts_with("dino_") {
        7
    } else {
        1
    }
}

/// Tronque un texte pour qu'il tienne dans `max_px` (écart V3 P1 : textes
/// coupés hors panneau). `width_of` retourne la largeur non mise à l'échelle.
fn fit_text(text: &str, max_px: f32, scale: f32, width_of: &dyn Fn(&str) -> f32) -> String {
    if width_of(text) * scale <= max_px {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    for n in (0..chars.len()).rev() {
        let candidate: String = chars[..n].iter().collect::<String>() + "...";
        if width_of(&candidate) * scale <= max_px {
            return candidate;
        }
    }
    String::new()
}

/// États affichés d'un emplacement de nurserie (`IceAgeBreeding`), définis
/// dans `ui_nursery` (même logique A1/R6, aucune règle nouvelle).
use ui_nursery::NurserySlotState;

fn nursery_slot_state(slot: &NurserySlot) -> NurserySlotState {
    ui_nursery::slot_state(slot)
}

/// C13 : lance une partie en mode entraînement (aucun coût décodé, aucune
/// récompense, W1 `PlayMode::Practice`) avec les sons de mini-jeu existants.
fn start_minigame_practice(
    sess: &mut Session<'_>,
    rules: Option<&UnlockRules>,
    game: MiniGame,
    audio: &mut Option<AudioEngine>,
    now: u64,
) -> bool {
    let Some(rules) = rules else {
        return false;
    };
    if sess.start_run(game, PlayMode::Practice, rules).is_err() {
        return false;
    }
    if let Some(a) = audio.as_mut() {
        a.play_label("sfx_ui_open", 0.6);
        a.stop_map_music(300, now);
        match game {
            MiniGame::KungFuScrat => a.gameplay_transition(GameplayTransition::KungFuIntro, now),
            MiniGame::SidEggRescue => {
                a.gameplay_transition(GameplayTransition::SidDiveIntro, now);
                a.gameplay_sound(GameplaySound::DiveNisStart, now);
                a.gameplay_sound(GameplaySound::DiveUnderwaterAmbience, now);
            }
        }
    }
    true
}

/// C13 : termine la partie en cours (résultats puis fin sans récompense) pour
/// revenir proprement au menu des mini-jeux.
fn abort_minigame_run(sess: &mut Session<'_>, audio: &mut Option<AudioEngine>, now: u64) {
    if sess.run().is_none() {
        return;
    }
    if sess.run().is_some_and(|r| r.state == RunState::Paused) {
        let _ = sess.play(game::Input::Resume);
    }
    if sess.run().is_some_and(|r| {
        r.game == MiniGame::KungFuScrat && r.phase == GamePhase::KungFuScrat(KungFuPhase::Startup)
    }) {
        let _ = sess.play(game::Input::Waves);
    }
    let _ = sess.play(game::Input::Results);
    let _ = sess.finish_run(&RewardScale::default());
    if let Some(a) = audio.as_mut() {
        a.gameplay_transition(GameplayTransition::KungFuExit, now);
        a.stop_sid_dive(300, now);
    }
}

/// C13 : clic sur le plateau de jeu (souris) = même action que la touche
/// principale (démarrer/frapper à Kung Fu Scrat, bulle à Sid).
fn minigame_board_click(
    sess: &mut Session<'_>,
    audio: &mut Option<AudioEngine>,
    kungfu_punch_turn: &mut bool,
    now: u64,
) {
    let Some(run) = sess.run() else {
        return;
    };
    if run.state != RunState::Running {
        return;
    }
    let game = run.game;
    let startup = run.phase == GamePhase::KungFuScrat(KungFuPhase::Startup);
    let combo = match run.stats() {
        RunStats::KungFuScrat {
            hits, max_combo, ..
        } => (*max_combo).max(hits + 1),
        _ => 1,
    };
    match game {
        MiniGame::KungFuScrat if startup => {
            if sess.play(game::Input::Waves).is_ok() {
                if let Some(a) = audio.as_mut() {
                    a.gameplay_transition(GameplayTransition::KungFuFight, now);
                    a.gameplay_sound(GameplaySound::KungFuWarCry, now);
                }
            }
        }
        MiniGame::KungFuScrat => {
            if sess.play(game::Input::Hit { score: 10, combo }).is_ok() {
                if let Some(a) = audio.as_mut() {
                    let sound = if *kungfu_punch_turn {
                        GameplaySound::KungFuPunch
                    } else {
                        GameplaySound::KungFuKick
                    };
                    *kungfu_punch_turn = !*kungfu_punch_turn;
                    a.gameplay_sound(sound, now);
                }
            }
        }
        MiniGame::SidEggRescue => {
            if sess.play(game::Input::Bubble(10)).is_ok() {
                if let Some(a) = audio.as_mut() {
                    a.gameplay_sound(GameplaySound::DiveStroke, now);
                }
            }
        }
    }
}

/// Progression d'une collection : nombre d'emplacements complets (`state = 4`,
/// `SLOT_COMPLETE_STATE`) sur le nombre d'animaux requis (1..4).
fn collection_progress(states: Option<[u32; 4]>, animals: usize) -> (usize, usize) {
    ui_completion::collection_progress(states, animals)
}

/// Progression de quête observée pour les sons `sfx_ui_quest_update` /
/// `sfx_ui_quest_complete` (checklist 04) : nombre de tâches terminées et de
/// quêtes complétées (`IceAgeQuestStatuses.raw[4..8]`).
fn quest_progress(ql: &QuestLog) -> (usize, usize) {
    let done: usize = ql.done_tasks.values().map(|v| v.len()).sum();
    let completed = ql
        .statuses
        .iter()
        .filter(|s| u32::from_le_bytes([s.raw[4], s.raw[5], s.raw[6], s.raw[7]]) != 0)
        .count();
    (done, completed)
}

/// Ouvre, bascule ou ferme un panneau avec le son d'ouverture/fermeture
/// (`sfx_ui_open`/`sfx_ui_close`, research/30 §7, confiance moyenne).
fn toggle_panel(
    panel: &mut Option<Panel>,
    fade: &mut Fade,
    audio: &mut Option<AudioEngine>,
    target: Panel,
) {
    if *panel == Some(target) {
        *panel = None;
        fade.set(false);
        if let Some(a) = audio.as_mut() {
            a.play_label("sfx_ui_close", 0.6);
        }
    } else {
        *panel = Some(target);
        fade.elapsed_ms = 0;
        fade.open = true;
        if let Some(a) = audio.as_mut() {
            a.play_label("sfx_ui_open", 0.6);
        }
    }
}

/// Ferme le panneau courant avec le son de retour/fermeture demandé.
fn close_panel(
    panel: &mut Option<Panel>,
    fade: &mut Fade,
    audio: &mut Option<AudioEngine>,
    sound: &str,
) -> bool {
    if panel.take().is_some() {
        fade.set(false);
        if let Some(a) = audio.as_mut() {
            a.play_label(sound, 0.6);
        }
        true
    } else {
        false
    }
}

fn publish_preferences(
    current: &mut Preferences,
    next: Preferences,
    map: &Path,
    tx: &transaction::Session,
    audio: &mut Option<AudioEngine>,
) -> std::io::Result<()> {
    let mut batch = transaction::Batch::default();
    next.stage(map, &mut batch)?;
    batch.commit(tx)?;
    *current = next;
    apply_mix(next, audio);
    Ok(())
}
fn apply_mix(p: Preferences, audio: &mut Option<AudioEngine>) {
    if let Some(a) = audio {
        a.master = p.master;
        a.muted = p.muted;
        a.music_gain = p.music;
        a.sfx_gain = p.effects;
        a.apply_volumes();
    }
}
fn mix_key(p: &mut Preferences, key: KeyCode) {
    if key == KeyCode::F8 {
        p.muted = !p.muted;
        return;
    }
    let delta = if key == KeyCode::Equal { 0.1 } else { -0.1 };
    p.master = (p.master + delta).clamp(0., 1.);
    if p.master > 0. {
        p.muted = false;
    }
}

#[derive(Default)]
struct Reading {
    reader: Reader,
    body: String,
    delta: isize,
}
impl Reading {
    fn open(
        &mut self,
        page: Page,
        cache: &Path,
        lang: &HashMap<String, String>,
        menu: &menu::Menu,
    ) -> bool {
        let topic = menu.topics.get(menu.topic).map(|(_, body)| body.as_str());
        let Some(body) = page.content(cache, lang, topic) else {
            event!(3, "Reading::open {:?}: missing content", page);
            return false;
        };
        self.reader.open(page);
        if self.reader.current() != Some(page) {
            event!(3, "Reading::open {:?}: pending", page);
            return false;
        }
        self.body = body;
        self.delta = 0;
        true
    }
    // Lecture dans le panneau déjà ouvert. Une source manquante conserve la page courante.
    fn open_from_reader(
        &mut self,
        page: Page,
        cache: &Path,
        lang: &HashMap<String, String>,
        menu: &menu::Menu,
        notice: &mut Option<(String, f32)>,
        now: f32,
    ) {
        if !self.open(page, cache, lang, menu) {
            *notice = Some((banner_label(lang, "MessageItemIsLocked"), now + BANNER_SECONDS));
        }
    }

    fn draw(&mut self, ui: &Ui, menu: &menu::Menu, fx: Effect) {
        let title = if self.reader.current() == Some(Page::Guide) {
            menu.topics.get(menu.topic).map(|(s, _)| s)
        } else {
            None
        };
        let (x, y, w, h) = ui.panel(fx, title.map(String::as_str).unwrap_or_default(), false);
        let scale = menu::GUIDE_TEXT_SCALE;
        let width = w - menu::GUIDE_TEXT_MARGIN;
        let lines = ui_reborn::wrap_label(
            &renderable(&self.body, ui.font, ui.lang),
            width,
            scale,
            &|s| ui.font.line_width(s),
        );
        let step = 26.;
        let rows = ((h - 60.) / step) as usize;
        for (i, line) in self
            .reader
            .visible(&lines, rows, std::mem::take(&mut self.delta))
            .iter()
            .enumerate()
        {
            ui.text(
                &ui.fit(line, width, scale),
                x + 18.,
                y + 56. + i as f32 * step,
                scale,
                with_alpha(WHITE, fx.alpha),
                Align::Left,
                fx,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn menu_action(
    fiche: u16,
    panel: &mut Option<Panel>,
    fade: &mut Fade,
    audio: &mut Option<AudioEngine>,
    reading: &mut Reading,
    cache: &Path,
    lang: &HashMap<String, String>,
    menu: &menu::Menu,
    notice: &mut Option<(String, f32)>,
    now: f32,
) -> Option<&'static str> {
    if ui_menu::transition_locked(fade) {
        return None;
    }
    let page = ui_menu::reading::local_page(fiche);
    if page.is_none() && !ui_menu::is_web_page(fiche) {
        ui_menu::activate(fiche, panel, fade, audio);
        return None;
    }
    let sound = if page.is_some_and(|p| reading.open(p, cache, lang, menu)) {
        *panel = Some(Panel::Guide);
        fade.set(true);
        fade.elapsed_ms = 0;
        *notice = None;
        ui_menu::callback_sound(fiche)?
    } else {
        let key = if ui_menu::is_web_page(fiche) {
            "MainNoInternetConnection"
        } else {
            "MessageItemIsLocked"
        };
        *notice = Some((banner_label(lang, key), now + BANNER_SECONDS));
        ui_menu::WEB_FAILURE_SOUND
    };
    if let Some(a) = audio {
        a.play_label(sound, 0.6);
    }
    Some(sound)
}

#[derive(Default)]
struct NameInput {
    editor: identity::Editor,
    draft: Option<String>,
}
impl NameInput {
    fn cancel(&mut self) {
        self.draft = None;
        self.editor.cancel();
    }
    fn edit(&mut self, text: String) {
        self.editor.edit(&text);
        self.draft = Some(text);
    }
    fn submit(&mut self, limit: Option<usize>) -> Option<String> {
        self.editor.review(limit).ok()?;
        let value = self.editor.confirm();
        self.draft = None;
        value
    }
}
struct TradeStorage<'a> {
    cache: &'a Path,
    collections: &'a [u8],
    achievements: &'a [u8],
    path: &'a Path,
    tx: &'a transaction::Session,
}

impl<'a> TradeStorage<'a> {
    /// Mutate a private session until the whole batch has been committed.
    fn isolated(&self, sess: &Session, catalog: &'a Catalog) -> Result<Session<'a>, ()> {
        let tables = Tables {
            catalog,
            quests: QuestLog::load(self.cache).map_err(|_| ())?,
            collections: self.collections,
            achievements: self.achievements,
        };
        sess.snapshot()
            .and_then(|snap| snap.resume(tables, sess.simulation().game().now_ms))
            .map_err(|_| ())
    }
}

fn request_sale<'a>(
    storage: &TradeStorage<'a>,
    sess: &mut Session<'a>,
    catalog: &'a Catalog,
    state: &mut SaleState,
    index: usize,
) -> SaleOutcome {
    let offer: Option<SaleOffer> = ui_shop::sale_offer(sess.simulation(), catalog, index);
    // Compare with the armed identifier even if another object now occupies this index.
    let name = state
        .pending()
        .map(|p| p.name.as_str())
        .or_else(|| offer.as_ref().map(|o| o.name.as_str()))
        .unwrap_or_default()
        .to_owned();
    state.request(&name, offer.clone(), || {
        let quote = offer.ok_or(())?;
        let mut next = storage.isolated(sess, catalog)?;
        if ui_shop::sale_offer(next.simulation(), catalog, index).as_ref() != Some(&quote)
            || next.sell(index).map_err(|_| ())? != u64::from(quote.refund)
        {
            return Err(());
        }
        persist_snapshot(&next, storage.path, storage.tx).map_err(|e| {
            event!(1, "sale save failed: {e}");
        })?;
        *sess = next;
        Ok(())
    })
}

fn sale_prompt(lang: &HashMap<String, String>, refund: u32) -> String {
    let action = ui_shop::sale_action_label(lang);
    let confirm = ui_shop::sale_confirm_label(lang, refund).unwrap_or_else(|| refund.to_string());
    format!("[X] {action} — {confirm}  [Esc]")
}

#[allow(clippy::too_many_arguments)]
fn confirm_shop_purchase<'a>(
    storage: &TradeStorage<'a>,
    name: &str,
    lang: &HashMap<String, String>,
    catalog: &'a Catalog,
    sess: &mut Session<'a>,
    world: &mut World,
    prog_tables: &ProgressionTables,
    shop_confirm: &mut PurchaseState,
    audio: &mut Option<AudioEngine>,
    notice: &mut Option<(String, f32)>,
    selected: &mut Option<usize>,
    completion: &mut CompletionQueue,
    place_cursor: (i32, i32),
    now_time: f32,
) {
    let sim = sess.simulation();
    let refusal = shop_unlock_refusal(prog_tables, name, sim.game().level);
    let quote = item_cost(sim, name);
    let balance = quote.and_then(|(slot, _)| sim.balance(slot));
    let capacity = ui_shop::placement_capacity(
        sim.grid(),
        catalog.elements.get(name).map(|e| (e.width, e.height)),
    );
    let summary: ui_shop::PurchaseSummary = ui_shop::purchase_summary(
        lang,
        Some(sim.quests()),
        refusal.as_ref(),
        quote,
        balance,
        capacity,
        None,
    );
    let offer = quote
        .zip(balance)
        .map(|((slot, amount), balance)| PurchaseOffer {
            slot,
            amount,
            balance,
            locked: refusal.is_some(),
            placeable: capacity == Some(true),
        });
    let result = shop_confirm.request(name, offer, || {
        let mut next = storage.isolated(sess, catalog)?;
        let placement = make_placement(catalog, name, place_cursor.0.max(0), place_cursor.1.max(0));
        if item_cost(next.simulation(), name) != quote {
            return Err(());
        }
        let idx = next.buy_and_place(name, placement).map_err(|_| ())?;
        let (flag, stage) = collection_event_args(catalog, name);
        let rewards = next.collection_event(name, flag, stage, CollWorld::Ice);
        persist_snapshot(&next, storage.path, storage.tx).map_err(|e| {
            event!(1, "purchase save failed: {e}");
        })?;
        *sess = next;
        *selected = Some(idx);
        world.resolve(name);
        if completion.on_rewards(&rewards) > 0 {
            if let Some(a) = audio.as_mut() {
                a.play_label("sfx_ui_collection_complete", 0.7);
            }
        }
        Ok(())
    });
    let sound = match result {
        PurchaseOutcome::Committed { .. } => {
            *notice = None;
            if let Some(a) = audio.as_mut() {
                a.play_label("sfx_shop_object_buy", 0.7);
                a.play_label("sfx_ui_animal_place", 0.6);
                if let Some(e) = catalog.elements.get(name) {
                    a.play_label(&e.a0, 0.6);
                }
            }
            "sfx_ui_buy"
        }
        PurchaseOutcome::Armed(ui_shop::ArmedPurchase { .. }) => {
            // draw_shop renders the live summary in the confirmation sheet.
            *notice = None;
            "sfx_ui_select"
        }
        PurchaseOutcome::Refused(reason) => {
            let msg = summary
                .reason
                .unwrap_or_else(|| ui_shop::unavailable_label(lang));
            *notice = Some((msg, now_time + BANNER_SECONDS));
            if reason == PurchaseRefusal::Locked {
                "sfx_shop_object_locked"
            } else {
                "sfx_ui_denied"
            }
        }
    };
    if let Some(a) = audio.as_mut() {
        a.play_label(sound, 0.6);
    }
}

// Convention du client (SRC05 §5). Les échéances continuent sous une modale.
const BANNER_SECONDS: f32 = 2.5;

fn banner_label(lang: &HashMap<String, String>, key: &str) -> String {
    [key, "MessageQuestionMark"]
        .into_iter()
        .find_map(|k| ui_reborn::localized(lang, k).filter(|s| s != k && !s.contains(['[', ']'])))
        .unwrap_or_else(|| "?".into())
}

#[derive(Debug, PartialEq)]
enum Banner<'a> {
    SaveFailed,
    Notice(&'a str),
    Saved,
}

fn visible_banner(
    notice: Option<&(String, f32)>,
    save: Option<(bool, f32)>,
    now: f32,
    modal: bool,
) -> Option<Banner<'_>> {
    if modal {
        return None;
    }
    let save = save.filter(|(_, until)| now < *until);
    if matches!(save, Some((false, _))) {
        return Some(Banner::SaveFailed);
    }
    if let Some((msg, _)) = notice.filter(|(_, until)| now < *until) {
        return Some(Banner::Notice(msg));
    }
    save.map(|_| Banner::Saved)
}

impl Banner<'_> {
    fn draw(&self, ui: &Ui) {
        let (msg, y, color) = match self {
            Self::Notice(msg) => (
                (*msg).to_owned(),
                ui.h * 0.62,
                Color::from_rgba(255, 214, 90, 255),
            ),
            Self::Saved => (
                banner_label(ui.lang, "MainOKLabel"),
                42.,
                Color::from_rgba(120, 255, 140, 255),
            ),
            Self::SaveFailed => (
                banner_label(ui.lang, "MessageQuestionMark"),
                42.,
                Color::from_rgba(255, 120, 120, 255),
            ),
        };
        let msg = renderable(&msg, ui.font, ui.lang);
        let scale = 0.7 * fit_scale(ui.font.line_width(&msg) * 0.7, ui.w * 0.9);
        ui.text(
            &msg,
            ui.w * 0.5,
            y,
            scale,
            color,
            Align::Center,
            Effect::VISIBLE,
        );
    }
}

/// Keep exactly the stock-only order used by draw_collections.
fn inventory_rows(
    sess: &Session,
    catalog: &Catalog,
    selection: &mut ui_shop::InventorySelection,
) -> Vec<ui_shop::InventoryEntry> {
    let mut rows = ui_shop::inventory_entries(sess.simulation(), catalog);
    rows.retain(|entry| entry.available > 0);
    selection.reconcile(&rows);
    rows
}

/// Pose un objet depuis l'inventaire au curseur de placement (`IceAgeInventory`
/// → `Simulation::place_from_stock`, quantités consommées par le noyau E3).
#[allow(clippy::too_many_arguments)]
fn place_inventory_item(
    lang: &HashMap<String, String>,
    name: &str,
    catalog: &Catalog,
    sess: &mut Session,
    world: &mut World,
    audio: &mut Option<AudioEngine>,
    notice: &mut Option<(String, f32)>,
    selected: &mut Option<usize>,
    completion: &mut CompletionQueue,
    place_cursor: (i32, i32),
    now_time: f32,
) -> bool {
    let placement = make_placement(catalog, name, place_cursor.0.max(0), place_cursor.1.max(0));
    match sess.place_from_stock(name, placement) {
        Ok(idx) => {
            world.resolve(name);
            let (flag, stage) = collection_event_args(catalog, name);
            let rewards = sess.collection_event(name, flag, stage, CollWorld::Ice);
            completion.on_rewards(&rewards);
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
            if let Some(a) = audio.as_mut() {
                a.play_label("sfx_ui_animal_place", 0.6);
            }
            *selected = Some(idx);
            event!(3, "inventory place: {}", name);
            true
        }
        Err(e) => {
            event!(3, "inventory place refused: {e:?}");
            *notice = Some((banner_label(lang, "MessageQuestionMark"), now_time + BANNER_SECONDS));
            if let Some(a) = audio.as_mut() {
                a.play_label("sfx_ui_denied", 0.6);
            }
            false
        }
    }
}

#[derive(Default)]
struct ProgressPage {
    start: usize,
    filter: Option<bool>,
}
impl ProgressPage {
    fn cycle(&mut self) {
        self.start = 0;
        self.filter = match self.filter {
            None => Some(true),
            Some(true) => Some(false),
            Some(false) => None,
        };
    }
    fn scroll(&mut self, count: usize, delta: isize) {
        self.start = self
            .start
            .saturating_add_signed(delta)
            .min(count.saturating_sub(1));
    }
}

fn event_calendar<'a>(
    data: &[u8],
    windows: impl IntoIterator<Item = (&'a str, reborn_core::collections::DateWindow)>,
) -> Option<reborn_core::collections::EventCalendar> {
    let mut calendar = reborn_core::collections::EventCalendar::from_table(data)?;
    for (theme, window) in windows {
        if !calendar.set_window(theme, window) {
            continue;
        }
    }
    Some(calendar)
}
fn layers(
    panel: Option<Panel>,
    arcade: bool,
    quest: bool,
    popup: bool,
    sheet: bool,
    confirm: bool,
) -> Navigation {
    let mut nav = Navigation::new();
    if let Some(p) = panel {
        nav.open(Window::Panel(p));
        if sheet && !(arcade || quest || popup) {
            nav.open_detail(Detail::Sheet);
        }
        if confirm && !(arcade || quest || popup) {
            nav.open_detail(Detail::Confirm);
        }
    }
    for (active, layer) in [
        (arcade, Window::Arcade),
        (quest, Window::Quest),
        (popup, Window::Popup),
    ] {
        if active {
            nav.open(layer);
        }
    }
    nav
}

#[derive(Default)]
struct Gesture {
    start: Option<(Option<Window>, [f32; 2])>,
    capture: Navigation,
}
impl Gesture {
    fn read(&mut self, layer: Option<Window>, event: PointerEvent, scale: f32) -> Option<[f32; 2]> {
        // Nav owns modal capture. Rows validates the actual selection on release.
        if layer != self.capture.top() {
            self.start = None;
            self.capture = Navigation::new();
            if let Some(window) = layer {
                self.capture.open(window);
            }
        }
        let logical = |point: [f32; 2]| point.map(|v| v / scale.max(f32::EPSILON));
        let mapped = match event {
            PointerEvent::Down { pointer, point } => PointerEvent::Down {
                pointer,
                point: logical(point),
            },
            PointerEvent::Move { pointer, point } => PointerEvent::Move {
                pointer,
                point: logical(point),
            },
            PointerEvent::Up { pointer, point } => PointerEvent::Up {
                pointer,
                point: logical(point),
            },
            other => other,
        };
        let routed = self
            .capture
            .pointer(mapped, |_| layer.map(|window| window.rank() as usize));
        if routed == PointerOutcome::Ignored {
            return None;
        }

        match event {
            PointerEvent::Down { point, .. } => self.start = Some((layer, point)),
            PointerEvent::Cancel { .. } => self.start = None,
            PointerEvent::Up { point, .. } | PointerEvent::Move { point, .. } => {
                let (owner, origin) = self.start?;
                if owner != layer
                    || (point[0] - origin[0]).hypot(point[1] - origin[1])
                        > ui_reborn::DRAG_THRESHOLD * scale
                {
                    self.start = None;
                } else if matches!(event, PointerEvent::Up { .. }) {
                    self.start = None;
                    return matches!(routed, PointerOutcome::World | PointerOutcome::Activate(_))
                        .then_some(origin);
                }
            }
        }
        None
    }
}
fn collect_once(
    sess: &mut Session,
    cat: &Catalog,
    audio: &mut Option<AudioEngine>,
    i: usize,
) -> bool {
    let before = quest_progress(sess.simulation().quests());
    if sess.collect(i, Stage::Base).is_err() {
        return false;
    }
    if let Some(a) = audio.as_mut() {
        if let Some(e) = sess
            .simulation()
            .game()
            .objects
            .get(i)
            .and_then(|o| cat.elements.get(&o.name))
        {
            a.play_label(&e.a0, 0.6);
        }
        a.play_label("sfx_ui_coin_collected", 0.7);
        if quest_progress(sess.simulation().quests()).0 > before.0 {
            a.play_label("sfx_ui_quest_update", 0.6);
        }
    }
    true
}

/// Rayon de sélection d'un objet du village au clic, en pixels d'écran
/// multipliés par `scale.max(0.5)` (valeur R6 d'origine).
const WORLD_CLICK_RADIUS: f32 = 18.0;

// A single painter order for all village objects, independent of selection.
// Break coincident anchor ties by logical key, never by translated label.
fn village_order(objects: &[reborn_core::PlacedObject]) -> Vec<usize> {
    let mut order: Vec<_> = (0..objects.len()).collect();
    order.sort_by_key(|&i| {
        let o = &objects[i];
        (i64::from(o.x) + i64::from(o.y), o.x, o.name.as_str())
    });
    order
}

fn front_object_hit(
    objects: &[reborn_core::PlacedObject],
    iso: impl Fn(i32, i32) -> (f32, f32),
    mx: f32,
    my: f32,
    radius: f32,
) -> Option<usize> {
    village_order(objects).into_iter().rev().find(|&i| {
        let o = &objects[i];
        let (ax, ay) = iso(o.x, o.y);
        (ax - mx).hypot(ay - my) < radius
    })
}

/// Effet d'un clic sur le village (PC-06) : `Collect`/`Select` uniquement sur
/// un objet touché ; `Nothing` sur le sol vide (aucun achat implicite, aucune
/// collecte, aucun déplacement du curseur de placement).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorldClick {
    Collect(usize),
    Select(usize),
    Nothing,
}

fn world_click(hit: Option<usize>, ready: impl Fn(usize) -> bool) -> WorldClick {
    match hit {
        Some(i) if ready(i) => WorldClick::Collect(i),
        Some(i) => WorldClick::Select(i),
        None => WorldClick::Nothing,
    }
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
pub(crate) struct ProgressionTables {
    curve: Option<LevelCurve>,
    benefits: Vec<VipBenefitDef>,
    labels: Option<VipLabels>,
    pub(crate) tiers: Vec<UnlockTier>,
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
#[cfg(test)]
fn xp_summary(p: &Progression) -> String {
    match p.xp_to_next() {
        Some(rest) => {
            let total = p.xp().saturating_add(rest);
            format!(
                "Niv {}  XP {}/{} ({} restant{})",
                p.level(),
                p.xp(),
                total,
                rest,
                if rest == 1 { "" } else { "s" }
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
fn shop_unlock_refusal(
    tables: &ProgressionTables,
    name: &str,
    level: u32,
) -> Option<UnlockRefusal> {
    let entry = tables.shop.get(name)?;
    check_element_unlock(entry, level).err()
}

/// Texte localisé d'un refus de déblocage (C14) : aucune chaîne en dur.
/// Niveau requis via `MarketItemUnlockLevel` ; quête requise via son titre
/// `.LANG` ; condition inconnue ou invalide masquée derrière `?`.
fn unlock_refusal_text(
    refusal: &UnlockRefusal,
    lang: &HashMap<String, String>,
    ql: Option<&QuestLog>,
) -> String {
    let unknown = || label(lang, "MessageQuestionMark", "?");
    match refusal {
        UnlockRefusal::LevelTooLow { required, .. } => lang
            .get("MarketItemUnlockLevel")
            .and_then(|raw| format_lang(raw, lang, &[required.to_string()]))
            .unwrap_or_else(unknown),
        UnlockRefusal::QuestNotCompleted(q) => ql
            .and_then(|log| ql_title_opt(log, lang, q))
            .unwrap_or_else(unknown),
        UnlockRefusal::InvalidLevelValue(_) | UnlockRefusal::UnsupportedCondition(_) => unknown(),
    }
}

/// Titre `.LANG` optionnel d'une quête (utilisé par les refus et les prérequis).
fn ql_title_opt(ql: &QuestLog, lang: &HashMap<String, String>, name: &str) -> Option<String> {
    let def = ql.def(name)?;
    let raw = lang.get(&def.loc_title)?;
    format_lang(raw, lang, &[]).filter(|title| !title.trim().is_empty())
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

// Le tarif 21_002 est indicatif si la simulation refuse le devis.
// Il ne doit jamais servir à autoriser ou à facturer un achat.
fn shop_price_label(quote: Option<u64>, listed: Option<u32>, locked: bool) -> String {
    let amount = match (quote, locked) {
        (Some(amount), false) => Some(amount),
        (quote, _) => quote.or(listed.map(u64::from)),
    };
    amount.map(scene_ui::counter).unwrap_or_default()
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

/// Contexte de dessin texte des panneaux R6 (police bitmap, vue écran, `.LANG`).
pub(crate) struct Ui<'a, 'b> {
    atlases: &'a [Atlas],
    pub(crate) skin: &'b textures::Skin<'a>,
    font: &'b RenderFont<'a>,
    view: Viewport,
    pub(crate) lang: &'b HashMap<String, String>,
    pub(crate) w: f32,
    pub(crate) h: f32,
}

impl Ui<'_, '_> {
    pub(crate) fn pixel_rect(&self, rect: Rect) -> Rect {
        let projected = self.view.project(RenderRect {
            origin: [rect.x, rect.y],
            size: [rect.w, rect.h],
        });
        Rect::new(
            projected.origin[0],
            projected.origin[1],
            projected.size[0],
            projected.size[1],
        )
    }

    pub(crate) fn rectangle(&self, rect: Rect, color: Color) {
        let r = self.pixel_rect(rect);
        draw_rectangle(r.x, r.y, r.w, r.h, color);
    }

    pub(crate) fn outline(&self, rect: Rect, thickness: f32, color: Color) {
        let r = self.pixel_rect(rect);
        let scale = self
            .view
            .project(RenderRect {
                origin: [0.0, 0.0],
                size: [1.0, 1.0],
            })
            .size[0];
        draw_rectangle_lines(r.x, r.y, r.w, r.h, thickness * scale, color);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn text(
        &self,
        s: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: Color,
        align: Align,
        fx: Effect,
    ) {
        draw_label_effect(
            self.atlases,
            &[],
            self.view,
            self.font,
            &renderable(s, self.font, self.lang),
            [x, y],
            scale,
            color,
            align,
            fx,
        );
    }

    /// Tronque pour rester dans la largeur disponible (écart V3 P1).
    pub(crate) fn fit(&self, text: &str, max_px: f32, scale: f32) -> String {
        ui_reborn::fit_label(
            &renderable(text, self.font, self.lang),
            max_px,
            scale,
            scale,
            &|s| self.font.line_width(s),
        )
        .1
    }

    /// Cadre commun d'un panneau plein écran : coin haut-gauche `(x, y)`, largeur
    /// et hauteur, au-dessus de la barre basse HUD (aucun recouvrement GOALS/
    /// STUFF, écart V3 P1).
    pub(crate) fn panel(&self, fx: Effect, title: &str, vip: bool) -> (f32, f32, f32, f32) {
        let x = 24.0 + fx.offset[0];
        let y = 56.0 + fx.offset[1];
        let w = (self.w - 48.0).max(240.0);
        let bottom = Hud::Badge.rect().origin[1];
        let h = (bottom - y - 8.0).max(180.0);
        let a = fx.alpha;
        let bounds = Rect::new(x, y, w, h);
        let (body, edge) = if vip {
            (ui_reborn::VIP, ui_reborn::GOLD)
        } else {
            (ui_reborn::ICE, WHITE)
        };
        ui_reborn::surface(
            self.pixel_rect(bounds),
            with_alpha(body, a),
            with_alpha(edge, a),
        );
        let header = Rect::new(x + 6., y + 4., w - 12., 34.);
        let fill = if vip { ui_reborn::SHOP } else { ui_reborn::INK };
        ui_reborn::surface(
            self.pixel_rect(header),
            with_alpha(fill, a),
            with_alpha(edge, a),
        );
        self.text(
            &self.fit(title, w - 100., 0.9),
            x + w * 0.5,
            y + 30.,
            0.9,
            WHITE,
            Align::Center,
            fx,
        );
        (x, y, w, h)
    }
}

/// C14 : action principale du panneau GOALS (accepter / guider / refuser).
/// L'acceptation modifie réellement `IceAgeQuestStatuses` et la quête active.
#[allow(clippy::too_many_arguments)]
fn quest_panel_action(
    sess: &mut Session,
    lang: &HashMap<String, String>,
    quests: &mut ui_quests::QuestSelection,
    audio: &mut Option<AudioEngine>,
    notice: &mut Option<(String, f32)>,
    panel: &mut Option<Panel>,
    panel_fade: &mut Fade,
    panel_shown: &mut Option<Panel>,
    quest_flow: &mut Option<ui_quests::QuestFlow>,
    now_ms: u64,
    now_time: f32,
) {
    let level = sess.simulation().game().level;
    let (def, action, dest) = {
        let ql = sess.simulation().quests();
        let Some(def) = ql.defs.get(quests.selected()).cloned() else {
            return;
        };
        (
            def.clone(),
            ui_quests::primary_action(ql, &def, level),
            ui_quests::destination_for(ql, &def),
        )
    };
    match action {
        ui_quests::QuestAction::Disabled => {
            let ql = sess.simulation().quests();
            let locked = quest_unlocked(&def, level, |name| quest_completed(ql, name)).is_err();
            if locked {
                let reason = ui_quests::lock_reason(lang, ql, &def, level, &|name| {
                    quest_completed(ql, name)
                })
                .unwrap_or_else(|| label(lang, "MessageQuestionMark", "?"));
                event!(3, "quest locked: {} ({})", def.name, reason);
                *notice = Some((reason, now_time + BANNER_SECONDS));
            }
            if let Some(a) = audio.as_mut() {
                a.play_label("sfx_ui_denied", 0.6);
            }
        }
        ui_quests::QuestAction::Guide => {
            quests.leave_for_village();
            event!(3, "quest guide: {}", def.name);
            *quest_flow = Some(ui_quests::QuestFlow::Objective {
                quest: def.name.clone(),
                dest,
            });
            *panel = None;
            panel_fade.set(false);
            *panel_shown = None;
            if let Some(a) = audio.as_mut() {
                a.play_label("sfx_ui_confirm", 0.6);
            }
        }
        ui_quests::QuestAction::Accept => {
            if sess.accept_quest(&def.name, now_ms) {
                event!(3, "quest accepted: {}", def.name);
                *quest_flow = Some(ui_quests::QuestFlow::Intro {
                    quest: def.name.clone(),
                    dest,
                });
                *panel = None;
                panel_fade.set(false);
                *panel_shown = None;
                if let Some(a) = audio.as_mut() {
                    a.play_label("sfx_ui_confirm", 0.6);
                    a.play_label("sfx_ui_quest_new", 0.6);
                    a.play_label("sfx_character_popup", 0.6);
                }
            } else if let Some(a) = audio.as_mut() {
                a.play_label("sfx_ui_denied", 0.6);
            }
        }
    }
}

/// C14 : applique une entrée du dialogue guidé (clavier ou clic) : sons,
/// branchement de destination et transition d'étape.
#[allow(clippy::too_many_arguments)]
fn apply_quest_flow_input(
    sess: &mut Session,
    audio: &mut Option<AudioEngine>,
    selected: &mut Option<usize>,
    quest_flow: &mut Option<ui_quests::QuestFlow>,
    quests: &mut ui_quests::QuestSelection,
    flow: &ui_quests::QuestFlow,
    input: ui_quests::FlowInput,
) {
    use ui_quests::{FlowInput, QuestFlow};
    if quest_flow.as_ref() != Some(flow) {
        return;
    }
    let sound = match (flow, input) {
        (QuestFlow::Intro { .. }, FlowInput::Advance) => Some("sfx_ui_confirm"),
        (QuestFlow::Intro { .. }, _) => Some("sfx_ui_close"),
        (QuestFlow::Objective { .. }, FlowInput::Advance) => Some("sfx_ui_confirm"),
        (QuestFlow::Objective { .. }, _) => Some("sfx_ui_close"),
        (QuestFlow::Destination { .. }, FlowInput::Confirm) => Some("sfx_ui_confirm"),
        (QuestFlow::Destination { .. }, _) => Some("sfx_ui_back"),
        (QuestFlow::Complete { .. }, FlowInput::Advance) => Some("sfx_ui_confirm"),
        (QuestFlow::Complete { .. }, _) => Some("sfx_ui_close"),
    };
    if let Some(sound) = sound {
        if let Some(a) = audio.as_mut() {
            a.play_label(sound, 0.6);
        }
    }
    if let QuestFlow::Destination { quest, dest } = flow {
        if input == FlowInput::Confirm {
            quests.leave_for_village();
            event!(3, "quest goto: {} -> {:?}", quest, *dest);
            let ql = sess.simulation().quests();
            if let Some(def) = ql.def(quest) {
                let objects = &sess.simulation().game().objects;
                if let Some(index) = ui_quests::go_target(ql, def, objects) {
                    *selected = Some(index);
                }
            }
        }
    }
    *quest_flow = ui_quests::next_flow(flow, input);
}

/// Même source que draw_nursery. Le champ brut du nid ne donne pas
/// d'échéance fiable et le cœur n'expose pas encore de tarif.
fn nursery_feedback(
    slots: &[NurserySlot],
    index: usize,
    now_ms: u64,
    families: usize,
    lang: &HashMap<String, String>,
) -> Option<(String, &'static str)> {
    use ui_nursery::{NurseryRefusal, SlotAction};
    let slot = slots.get(index)?;
    let status = ui_nursery::slot_action_status(slot, now_ms, None, families, None, None);
    let refusal: Option<NurseryRefusal> = if status.action == SlotAction::Breed {
        ui_nursery::breed_refusal(slots, families).or(status.refusal)
    } else {
        status.refusal
    };
    if let Some(reason) = refusal {
        return Some((
            ui_nursery::refusal_text(lang, reason)
                .unwrap_or_else(|| banner_label(lang, "MessageQuestionMark")),
            ui_nursery::refusal_sound(reason),
        ));
    }
    let text = ui_nursery::p30_action_key(status.action.code())
        .and_then(|key| ui_reborn::localized(lang, key))
        .unwrap_or_else(|| banner_label(lang, "MessageQuestionMark"));
    Some((text, "sfx_ui_select"))
}

fn nursery_activate(
    index: usize,
    sess: &Session,
    catalog: &Catalog,
    lang: &HashMap<String, String>,
    audio: &mut Option<AudioEngine>,
    notice: &mut Option<(String, f32)>,
    now_time: f32,
) -> bool {
    let nursery = sess.simulation().nursery();
    let families = ui_nursery::available_family_count(Some(catalog));
    if let Some((text, sound)) =
        nursery_feedback(nursery.slots(), index, nursery.now_ms(), families, lang)
    {
        *notice = Some((text, now_time + BANNER_SECONDS));
        if let Some(a) = audio.as_mut() {
            a.play_label(sound, 0.6);
        }
    }
    nursery.slot(index).is_some_and(|slot| {
        ui_nursery::slot_action_status(slot, nursery.now_ms(), None, families, None, None)
            .opens_placement()
    })
}

/// Information de détail uniquement. Aucun abandon ni soin implicite.
fn nursery_detail_text(
    slots: &[NurserySlot],
    index: usize,
    lang: &HashMap<String, String>,
) -> Option<String> {
    if nursery_slot_state(slots.get(index)?) != NurserySlotState::Sick {
        return None;
    }
    let parts: Vec<_> = [
        ui_nursery::sick_popup_text(lang),
        ui_nursery::abandon_prompt_text(lang),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// Fond de l'écran titre : art d'origine du village (`amz/start.data` et atlas
/// de sprites du cache) au lieu des bandes dégradées de remplacement (écart
/// V3 P0). Repli : aplat sombre quand aucune scène n'est disponible.
fn draw_title_backdrop(atlases: &[Atlas], world: &World, w: f32, h: f32) {
    let Some(view) = screen_view(w, h) else {
        return;
    };
    let (mut minx, mut miny, mut maxx, mut maxy) = (
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    let (tw, th) = (64.0f32, 32.0f32);
    for o in &world.objects {
        let px = (o.x - o.y) as f32 * (tw * 0.5);
        let py = (o.x + o.y) as f32 * (th * 0.5);
        minx = minx.min(px);
        miny = miny.min(py);
        maxx = maxx.max(px);
        maxy = maxy.max(py);
    }
    if minx.is_infinite() {
        return;
    }
    let spanx = (maxx - minx).max(1.0);
    let spany = (maxy - miny).max(1.0);
    let fit = (w * 0.85 / spanx).min(h * 0.85 / spany);
    let ox = w / 2.0 - spanx * fit / 2.0 - minx * fit;
    let oy = h / 2.0 - spany * fit / 2.0 - miny * fit;
    let mut order: Vec<usize> = (0..world.objects.len()).collect();
    order.sort_by_key(|&i| {
        let o = &world.objects[i];
        (o.x + o.y, o.x)
    });
    let mut items: Vec<Item> = Vec::new();
    for i in order {
        let o = &world.objects[i];
        let Some(sr) = world.sprites.get(&o.name).copied().flatten() else {
            continue;
        };
        let Some(ra) = render_atlas(atlases, &world.extra, sr.sheet) else {
            continue;
        };
        let content = Content::Animation {
            atlas: ra,
            index: sr.anim,
            elapsed_ms: 0,
            tick_ms: WORLD_TICK_MS,
            plays: 0,
        };
        let ax = ox + (o.x - o.y) as f32 * (tw * 0.5) * fit;
        let ay = oy + (o.x + o.y) as f32 * (th * 0.5) * fit;
        let mut item = Item::new(content, [ax, ay]);
        item.scale = [fit, fit];
        item.depth = (o.x.saturating_add(o.y))
            .saturating_mul(4096)
            .saturating_add(o.x);
        items.push(item);
    }
    draw_items(
        atlases,
        &world.extra,
        view,
        &items,
        Color::new(0.7, 0.75, 0.85, 1.0),
    );
}

// Un cache partiel reste utilisable dès le premier atlas décodé.
fn needs_recovery(atlases: usize) -> bool {
    atlases == 0
}

#[derive(Debug, PartialEq, Eq)]
enum Recovery {
    Retry,
    Exit,
}

fn recovery_action(
    escape: bool,
    enter: bool,
    click: Option<Vec2>,
    buttons: [Rect; 2],
) -> Option<Recovery> {
    if escape {
        Some(Recovery::Exit)
    } else if enter {
        Some(Recovery::Retry)
    } else {
        let point = click?;
        if buttons[0].contains(point) {
            Some(Recovery::Retry)
        } else if buttons[1].contains(point) {
            Some(Recovery::Exit)
        } else {
            None
        }
    }
}

fn recovery_labels(cache: &Path, french: bool) -> [String; 3] {
    let mut menu = menu::Menu::new(cache);
    let lang = menu
        .load_checked(cache, french, |_| true)
        .or_else(|| menu.load_checked(cache, !french, |_| true))
        .unwrap_or_default();
    ["MessageQuestionMark", "MainRetry", "MainQuit"]
        .map(|key| ui_completion::localized_or_generic(&lang, key))
}

fn recovery_buttons(w: f32, h: f32) -> [Rect; 2] {
    [0.42, 0.72].map(|y| Rect::new(w * 0.1, h * y, w * 0.8, h * 0.16))
}

fn fit_scale(width: f32, available: f32) -> f32 {
    (available / width.max(1.)).min(1.)
}

fn draw_recovery(labels: &[String; 3]) -> [Rect; 2] {
    let (w, h) = (screen_width(), screen_height());
    let buttons = recovery_buttons(w, h);
    let text = |value: &str, x: f32, y: f32, width: f32| {
        let size = measure_text(value, None, 32, 1.);
        let scale = fit_scale(size.width, width).min(h / 400.);
        draw_text_ex(
            value,
            x - size.width * scale * 0.5,
            y + size.height * scale * 0.5,
            TextParams {
                font_size: 32,
                font_scale: scale,
                color: WHITE,
                ..Default::default()
            },
        );
    };
    text(&labels[0], w * 0.5, h * 0.23, w * 0.8);
    for (i, r) in buttons.iter().enumerate() {
        let color = if i == 0 { GREEN } else { RED };
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., color);
        let x = r.x + r.w * 0.1;
        let y = r.y + r.h * 0.5;
        let d = (r.h * 0.22).min(r.w * 0.05);
        // Flèche de retour et croix restent lisibles même sans table de langue.
        if i == 0 {
            draw_line(x + d, y - d, x + d, y, 3., color);
            draw_line(x + d, y, x - d, y, 3., color);
            draw_line(x - d, y, x, y - d, 3., color);
            draw_line(x - d, y, x, y + d, 3., color);
        } else {
            draw_line(x - d, y - d, x + d, y + d, 3., color);
            draw_line(x - d, y + d, x + d, y - d, 3., color);
        }
        text(&labels[i + 1], r.x + r.w * 0.55, y, r.w * 0.7);
    }
    buttons
}

#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cache = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("iav-cache"));

    let save_path = std::env::var("REBORN_SAVE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join("iav-save").join("IceAgeMap"));
    while run_client(cache.clone(), save_path.clone()).await.is_err() {
        let french = Preferences::restore(&save_path).map_or(true, |p| p.french);
        let labels = recovery_labels(&cache, french);
        loop {
            clear_background(DARKGRAY);
            let buttons = draw_recovery(&labels);
            next_frame().await;
            let click = is_mouse_button_pressed(MouseButton::Left).then(|| mouse_position().into());
            match recovery_action(
                is_key_pressed(KeyCode::Escape),
                is_key_pressed(KeyCode::Enter),
                click,
                buttons,
            ) {
                Some(Recovery::Exit) => return,
                Some(Recovery::Retry) => break,
                None => {}
            }
        }
    }
}

// Release textures and the profile lock before retrying the whole local load.
async fn run_client(cache: PathBuf, save_path: PathBuf) -> Result<(), ()> {
    let mut monitor = diagnostics::Monitor::new();
    let mut extensions = mods::Mods::load();
    let atlases = load_atlases(&cache).await;
    if needs_recovery(atlases.len()) {
        return Err(());
    }
    let skin = textures::Skin::new(&atlases);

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
    let save_tx = match transaction::Session::open(&save_path) {
        Ok(session) => session,
        Err(e) => {
            event!(1, "cannot lock or recover save directory: {e}");
            return Err(());
        }
    };
    let map_bytes = match std::fs::read(&save_path) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            event!(1, "map read failed: {e}");
            return Err(());
        }
    };
    let base_save = map_bytes.as_deref().and_then(SaveFile::decode);
    if map_bytes.is_some() && base_save.is_none() {
        event!(1, "map decode failed");
        return Err(());
    }
    if let Some(saved) = &base_save {
        event!(
            3,
            "save loaded: {} ({} objects)",
            save_path.display(),
            saved.objects.len()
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
    let restored = match Preferences::restore(&save_path) {
        Ok(p) => Some(p),
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                event!(2, "options: {e}");
            }
            None
        }
    };
    let supports = |table: &HashMap<String, String>| {
        ui_font.as_ref().is_some_and(|font| {
            ["MainContinue", "MessageQuestionMark"].iter().all(|key| {
                table.get(*key).is_some_and(|s| {
                    !s.trim().is_empty()
                        && s.chars()
                            .all(|c| c.is_whitespace() || font.glyph(c).is_some())
                })
            })
        })
    };
    let mut menu = menu::Menu::new(&cache);
    let french = restored.is_none_or(|p| p.french);
    let mut lang = menu
        .load_checked(&cache, french, supports)
        .or_else(|| menu.load_checked(&cache, !french, supports))
        .unwrap_or_default();
    let mut tutorial = ui_tutorial::TutorialState::first_session(&lang, base_save.is_some());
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
    let viewer = std::env::var("REBORN_MODE")
        .ok()
        .and_then(|v| v.parse::<u8>().ok())
        .is_some()
        || std::env::var_os("REBORN_BENCH_FRAMES").is_some();
    if !scene_ui::startup_ready(viewer, world.is_some(), game_session.is_some()) {
        event!(1, "local village unavailable");
        return Err(());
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
    let mut audio = if std::env::var("REBORN_NO_AUDIO").is_ok() {
        event!(3, "audio: désactivé par REBORN_NO_AUDIO");
        None
    } else {
        AudioEngine::load(&cache).await
    };
    if audio.is_none() {
        event!(
            2,
            "audio: cache audio absent ou illisible, repli silencieux"
        );
    }
    let mut prefs = restored.unwrap_or_else(|| Preferences {
        french,
        muted: audio.as_ref().is_some_and(|a| a.muted),
        master: audio.as_ref().map_or(AUDIO_BASE_VOLUME, |a| a.master),
        music: audio.as_ref().map_or(1., |a| a.music_gain),
        effects: audio.as_ref().map_or(1., |a| a.sfx_gain),
    });
    prefs.french = menu.language == "Français";
    apply_mix(prefs, &mut audio);
    let mut reading = Reading::default();
    let mut name_input = NameInput::default();
    let mut audio_title_started = false;
    let mut kungfu_punch_turn = false;
    // Fade-in from the title screen to the village (Transition::PANEL).
    let mut frame_clock = ui_reborn::FrameClock::default();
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
    let mut shop_labels = shop_category_labels(&lang);
    let mut shop_cat = 0usize;
    let mut shop_idx = 0usize;
    let mut shop_scroll = 0usize;
    let mut shop_detail = false;
    let mut sale = SaleState::default();
    let mut community = scene_ui::Community::default();
    let mut response_keys = ui_reborn::ResponseKeys::default();
    let mut shop_confirm = PurchaseState::default();
    let mut collections = CollectionsState::new();
    let mut inventory = ui_shop::InventorySelection::new();
    let mut stock_rows = Vec::new();

    let mut selected: Option<usize> = None;
    let mut target: Option<world::Target> = None;
    let mut bubbles_input = world::BubbleInput::default();
    let mut gesture = Gesture::default();
    let mut camera = None;
    let mut last_panel = None;
    let mut held_bubble = false;
    let mut row_press = None;
    let mut pressed_object = None;
    let mut exit = ui_menu::ExitRequest::default();
    prevent_quit();
    let mut save_flash = None;
    // R6 : panneau plein écran courant, dernier panneau dessiné (fermeture
    // animée) et curseurs propres à chaque panneau.
    let mut controls = scene_ui::Controls::new();
    // C28 : état des tiroirs GOALS/STUFF et fondu UI[a00] (`research/68 §7`).
    let mut progress_flash = ui_hud::ProgressFlash::default();
    let mut hud_state = ui_hud::HudState::default();
    let mut page = ProgressPage::default();
    // 21_014, research/31 §3.1. No activation dates in this table.
    let themes: Vec<String> = std::fs::read(cache.join("tables/21_014.bin"))
        .ok()
        .and_then(|bytes| reborn_core::collections::EventCalendar::from_table(&bytes))
        .map(|calendar| calendar.themes().iter().map(|t| t.name.clone()).collect())
        .unwrap_or_default();
    // C6 : tables VIP/IAP/quotidien/événements (cache local) et état d'écran.
    let vip_data = ui_vip::VipData::load(&cache);
    let projects = reborn_core::vip::project_groups(&vip_data.projects);
    let mut vip_screen = ui_vip::VipScreen::load(&save_path);
    // No verified epoch dates in EventDef. Keep the catalogue without a countdown.
    vip_screen.calendar = std::fs::read(cache.join("tables/21_014.bin"))
        .ok()
        .and_then(|data| event_calendar(&data, std::iter::empty()));
    let mut panel: Option<Panel> = None;
    let mut panel_shown: Option<Panel> = None;
    let mut panel_fade = Fade::default();
    // C24 : état du panneau P=12 Menu/pause décodé (`ui_menu`).
    let mut menu_state = ui_menu::MenuState::default();
    menu_state.sync_language(&lang);
    let mut quests = ui_quests::QuestSelection::new();
    let mut quest_flow: Option<ui_quests::QuestFlow> = None;
    let mut quest_completed_queue: std::collections::VecDeque<String> =
        std::collections::VecDeque::new();
    let mut quest_completed_seen: std::collections::HashSet<String> = game_session
        .as_ref()
        .map(|session| {
            ui_quests::completed_names(session.simulation().quests())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let mut nursery_sel = 0usize;
    let mut nursery_detail = false;
    let mut arrival = NurseryArrival::default();

    let mut completion = game_session
        .as_ref()
        .map_or_else(CompletionQueue::new, |s| {
            CompletionQueue::resumed(s.collections())
        });
    let mut show_debug_hud = false;
    // Écran titre : phase de chargement (`MainMiscLoading`) puis titre.
    let mut intro = scene_ui::intro(true);
    let mut loading_start = None;
    // Progression L3 : dernier niveau vu (détection des montées de niveau) et
    // message contextuel (montée de niveau, achat refusé par un déblocage).
    let mut last_level = game_session
        .as_ref()
        .map(|s| s.simulation().game().level)
        .unwrap_or(1);
    let mut notice: Option<(String, f32)> = None;
    let mut arcade_open = false;
    let mut arcade_last: Option<RunResult> = None;
    let mut arcade_sel = 0usize;
    let mut arcade_focus = false;
    let mut arcade_result_sel = 0usize;
    let mut arcade_result_focus = false;
    let mut arcade_pause_sel = 0usize;
    let mut arcade_pause_focus = false;
    let mut place_cursor: (i32, i32) = (40, 40);

    let env_mode = std::env::var("REBORN_MODE")
        .ok()
        .and_then(|v| v.parse().ok());
    let mut mode = env_mode.unwrap_or(2u8);
    let mut started = viewer;
    let mut index = std::env::var("REBORN_INDEX")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0usize)
        % atlases.len();
    let mut anim_idx = 0usize;
    let mut frame_idx = 0usize;
    let mut paused = false;
    let mut village_clocks = VillageClocks::default();
    let mut anim_clock = 0.0f32;
    let mut zoom = 1.0f32;
    let mut native_zoom = 1.0f32;
    let mut fullscreen = false;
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
        let fresh_response = response_keys.sample(
            [KeyCode::Enter, KeyCode::Space, KeyCode::Escape]
                .into_iter()
                .any(|key| is_key_down(key) || is_key_pressed(key)),
        );
        if is_quit_requested() {
            exit.request();
        }
        if exit.take() {
            break;
        }
        if panel.is_none()
            && panel_shown.is_none()
            && completion.is_empty()
            && quest_flow.is_none()
            && !arcade_open
            && audio.is_some()
            && !tutorial.is_active()
        {
            if let Some(key) = [KeyCode::Equal, KeyCode::Minus, KeyCode::F8]
                .into_iter()
                .find(|k| is_key_pressed(*k))
            {
                let mut next = prefs;
                mix_key(&mut next, key);
                if let Err(e) =
                    publish_preferences(&mut prefs, next, &save_path, &save_tx, &mut audio)
                {
                    event!(1, "options: {e}");
                }
            }
        }
        if let Some(a) = audio.as_mut() {
            a.update(now_ms());
        }
        if !started {
            // Écran titre / chargement (checklist 01) : fond d'art d'origine
            // (`draw_title_backdrop`), phase de chargement `MainMiscLoading`
            // puis titre `SNS_Game_Title` et invite `MainContinue`.
            clear_background(Color::from_rgba(16, 34, 58, 255));
            if let Some(w) = &world {
                draw_title_backdrop(&atlases, w, screen_width(), screen_height());
            }
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::from_rgba(8, 18, 34, 150),
            );
            // Le chargement initial des atlas peut durer plus que la transition.
            let now = get_time();
            let title_clock = (now - *loading_start.get_or_insert(now)) as f32;
            if intro.screen == Screen::Loading && title_clock >= 0.9 {
                intro = scene_ui::intro(false);
            }
            if let (Some(f), Some(view)) = (&ui_font, screen_view(screen_width(), screen_height()))
            {
                if intro.screen == Screen::Loading {
                    skin.loading_background();
                    let loading = label(&lang, "MainMiscLoading", "Loading...");
                    let tap = label(&lang, "MainMiscTapToCont", "Tap the screen to continue");
                    let scale = 1.0;
                    draw_label(
                        &atlases,
                        &[],
                        view,
                        f,
                        &loading,
                        [screen_width() / 2.0, screen_height() * 0.42],
                        scale,
                        Color::from_rgba(255, 244, 214, 255),
                        Align::Center,
                    );
                    // Progression de la transition locale, sans simuler un débit de lecture.
                    let track = Rect::new(
                        screen_width() * 0.27,
                        screen_height() * 0.92,
                        screen_width() * 0.46,
                        screen_height() * 0.05,
                    );
                    ui_reborn::surface(track, ui_reborn::INK, WHITE);
                    let progress = (title_clock / 0.9).clamp(0., 1.);
                    draw_rectangle(
                        track.x + 4.,
                        track.y + 4.,
                        (track.w - 8.) * progress,
                        track.h - 8.,
                        ui_reborn::ICE,
                    );
                    if let Some(hint) = ui_reborn::localized(&lang, "MessageLoadingScreenHint1") {
                        let banner = Rect::new(
                            screen_width() * 0.13,
                            screen_height() * 0.76,
                            screen_width() * 0.74,
                            screen_height() * 0.13,
                        );
                        ui_reborn::surface(banner, ui_reborn::GREEN, WHITE);
                        let (scale, hint) = ui_reborn::fit_label(
                            &renderable(&hint, f, &lang),
                            banner.w - 24.,
                            0.65,
                            ui_reborn::MIN_LABEL_SCALE,
                            &|s| f.line_width(s),
                        );
                        draw_label(
                            &atlases,
                            &[],
                            view,
                            f,
                            &hint,
                            [banner.center().x, banner.y + banner.h * 0.6],
                            scale,
                            WHITE,
                            Align::Center,
                        );
                    }
                    draw_label(
                        &atlases,
                        &[],
                        view,
                        f,
                        &tap,
                        [screen_width() / 2.0, screen_height() * 0.68],
                        0.7,
                        Color::from_rgba(180, 220, 255, 255),
                        Align::Center,
                    );
                } else {
                    skin.title(&atlases, ui_font.as_ref(), &lbl_title, &lbl_continue);
                }
            } else if intro.screen == Screen::Title {
                skin.title(&atlases, None, &lbl_title, &lbl_continue);
            } else {
                draw_text("Loading...", 40., 80., 28., WHITE);
            }
            if !audio_title_started {
                if let Some(a) = audio.as_mut() {
                    // État d'écran 0x22 : piste titre (N1 §4).
                    a.transition_screen(0x22, now_ms());
                }
                audio_title_started = true;
            }
            if let Some(next) = scene_ui::advance(&mut intro) {
                if next == Screen::Title {
                    intro = scene_ui::intro(false);
                    if let Some(a) = audio.as_mut() {
                        a.play_label("sfx_ui_confirm", 0.6);
                    }
                } else {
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
                        a.play_label("sfx_ui_confirm", 0.6);
                        a.transition_screen(0x0c, now_ms());
                    }
                    audio_title_started = false;
                }
            }
            next_frame().await;
            continue;
        }
        // Les touches du panneau et la molette ne doivent pas déplacer
        // la caméra ni ouvrir la visionneuse derrière une modale.
        let entering = ui_menu::transition_locked(&enter_fade);
        // Closing a higher layer must not also answer the overlay it reveals.
        let overlay_input = !entering && completion.is_empty() && quest_flow.is_none();
        let viewer_input = !entering
            && !community.active()
            && !tutorial.is_active()
            && ui_menu::world_receives_input(panel.or(panel_shown))
            && !arcade_open
            && completion.is_empty()
            && quest_flow.is_none();
        if viewer_input && is_key_pressed(KeyCode::Tab) {
            sale.cancel();
            hud_state.close_drawers();
            mode = (mode + 1) % 3;
            zoom = 1.0;
            offset = Vec2::ZERO;
        }
        if viewer_input && (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D)) {
            index = (index + 1) % atlases.len();
            anim_idx = 0;
            frame_idx = 0;
            anim_clock = 0.0;
            zoom = 1.0;
            offset = Vec2::ZERO;
        }
        if viewer_input && (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A)) {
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
        if viewer_input && is_key_pressed(KeyCode::Down) && n_anims > 0 {
            anim_idx = (anim_idx + 1) % n_anims;
            anim_clock = 0.0;
            frame_idx = 0;
        }
        if viewer_input && is_key_pressed(KeyCode::Up) && n_anims > 0 {
            anim_idx = (anim_idx + n_anims - 1) % n_anims;
            anim_clock = 0.0;
            frame_idx = 0;
        }
        if viewer_input && is_key_pressed(KeyCode::Space) {
            paused = !paused;
        }
        // Zoom / pan
        let (_, wheel) = mouse_wheel();
        if viewer_input && wheel != 0.0 {
            let old = zoom;
            zoom = (zoom * if wheel > 0.0 { 1.1 } else { 1.0 / 1.1 }).clamp(0.1, 16.0);
            let (mx, my) = mouse_position();
            let m = vec2(mx, my);
            let c = vec2(screen_width() / 2.0, screen_height() / 2.0);
            offset = (offset - (m - c)) * (zoom / old) + (m - c);
        }
        if viewer_input
            && is_mouse_button_down(if mode == 2 {
                MouseButton::Right
            } else {
                MouseButton::Left
            })
        {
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
                let trade_storage = TradeStorage {
                    cache: &cache,
                    collections: &collections_table,
                    achievements: &achievements_table,
                    path: &save_path,
                    tx: &save_tx,
                };
                let tw = 64.0f32;
                let th = 32.0f32;
                let now = now_ms();
                sess.tick(now);
                let dt = frame_clock.advance(get_frame_time());
                enter_fade.update(dt);
                panel_fade.update(dt);
                if !panel_fade.visible() {
                    panel_shown = None;
                }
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
                    notice = Some((msg, get_time() as f32 + BANNER_SECONDS));
                }
                last_level = cur_level;
                if let Some(a) = audio.as_mut() {
                    // N1 §4 : les dinosaures du village imposent l'ambiance
                    // `env_p_amb_dino` aux déclenchements ponctuels.
                    let dinosaurs_present = sess.simulation().game().objects.iter().any(|o| {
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
                // Restored SNS notifications were drained at load. Only newly
                // earned achievements become modals, after collection rewards.
                if !arcade_open {
                    for (sns, ach) in sess.take_sns_notifications() {
                        event!(3, "achievement earned: {} (sns {})", ach, sns);
                        if ui_font.is_some() {
                            completion.notify(Completion::Achievement(ach));
                        }
                        if let Some(a) = audio.as_mut() {
                            a.play_label("sfx_achievement", 0.7);
                        }
                    }
                }
                // C14 : une quête terminée ouvre une popup de complétion
                // (état `IceAgeQuestStatuses`, aucune valeur inventée).
                {
                    let ql = sess.simulation().quests();
                    for name in ui_quests::completed_names(ql) {
                        if !quest_completed_seen.contains(name) {
                            quest_completed_seen.insert(name.to_owned());
                            quest_completed_queue.push_back(name.to_owned());
                        }
                    }
                }
                if quest_flow.is_none() && completion.is_empty() && !arcade_open {
                    if let Some(name) = quest_completed_queue.pop_front() {
                        event!(3, "quest complete popup: {}", name);
                        quest_flow = Some(ui_quests::QuestFlow::Complete { quest: name });
                        if let Some(a) = audio.as_mut() {
                            a.play_label("sfx_character_popup", 0.7);
                            a.play_label("sfx_ui_quest_complete", 0.7);
                        }
                    }
                }
                let popup = !completion.is_empty();
                let quest_modal = quest_flow.is_some();
                let mut nav = layers(
                    panel.or(panel_shown),
                    arcade_open,
                    quest_modal,
                    popup,
                    shop_detail
                        || nursery_detail
                        || (panel == Some(Panel::Vip) && vip_screen.iap_pack.is_some()),
                    shop_confirm.pending().is_some(),
                );
                let mut collected = Vec::new();
                if viewer_input && nav.world_receives() && is_key_pressed(KeyCode::U) {
                    community.open();
                    sale.cancel();
                }
                let world_input = nav.world_receives() && viewer_input && !community.active();
                let locked = entering
                    || (!popup
                        && !quest_modal
                        && !arcade_open
                        && (community.active()
                            || tutorial.is_active()
                            || ui_menu::transition_locked(&panel_fade)
                            || panel != panel_shown));
                let point = mouse_position().into();
                let event = if locked || touches().len() > 1 {
                    PointerEvent::Cancel { pointer: 0 }
                } else if is_mouse_button_pressed(MouseButton::Left) {
                    PointerEvent::Down { pointer: 0, point }
                } else if is_mouse_button_released(MouseButton::Left) {
                    PointerEvent::Up { pointer: 0, point }
                } else if is_mouse_button_down(MouseButton::Left) {
                    PointerEvent::Move { pointer: 0, point }
                } else {
                    PointerEvent::Cancel { pointer: 0 }
                };
                let click = gesture.read(
                    nav.top(),
                    event,
                    screen_height() / reborn_render::scenes::Scene::REFERENCE[1] as f32,
                );
                if matches!(
                    event,
                    PointerEvent::Down { .. } | PointerEvent::Cancel { .. }
                ) {
                    row_press = None;
                }
                let click = click.filter(|_| get_last_key_pressed().is_none() && wheel == 0.);

                if matches!(event, PointerEvent::Down { .. }) || popup || quest_modal {
                    menu_state.focus_lost();
                }
                if panel == Some(Panel::Collections) {
                    collections.clamp_collections(sess.collections().defs().len());
                }
                if panel != last_panel {
                    page = ProgressPage::default();
                    if panel != Some(Panel::Status) {
                        name_input.cancel();
                    }
                    if panel != Some(Panel::Guide) {
                        reading = Reading::default();
                    } else if reading.reader.current().is_none() {
                        reading.open_from_reader(
                            Page::Guide, &cache, &lang, &menu, &mut notice, get_time() as f32,
                        );
                    }
                    menu_state.focus_lost();
                    if panel != Some(Panel::Shop) {
                        shop_confirm.cancel();
                        shop_detail = false;
                    }
                    if panel != Some(Panel::Nursery) {
                        nursery_detail = false;
                    }
                    if panel.is_some() {
                        hud_state.close_drawers();
                    }
                    last_panel = panel;
                }
                if let Some(t) = &target {
                    selected = t.resolve(&sess.simulation().game().objects);
                    if selected.is_none() {
                        target = None;
                    }
                }
                let window = [
                    screen_width().round().max(1.) as u32,
                    screen_height().round().max(1.) as u32,
                ];
                hud_state.diagnostics = show_debug_hud;
                controls.sync_hud(window, hud_state);
                let editing = name_input.draft.is_some() && panel == Some(Panel::Status);
                if editing && !locked && !popup && !quest_modal && !arcade_open {
                    let mut draft = name_input.draft.clone().unwrap_or_default();
                    while let Some(c) = get_char_pressed() {
                        if !c.is_control() {
                            draft.push(c);
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) {
                        draft.pop();
                    }
                    name_input.edit(draft);
                    if is_key_pressed(KeyCode::Escape) {
                        name_input.cancel();
                    } else if is_key_pressed(KeyCode::Enter) {
                        // No verified byte limit or name writer. Keep the draft locally on refusal.
                        if name_input.submit(None).is_none() {
                            notice =
                                Some((ui_shop::unavailable_label(&lang), get_time() as f32 + BANNER_SECONDS));
                        }
                    }
                }
                let locked = locked || (editing && !popup && !quest_modal);
                let action = if !locked && !popup && !quest_modal && !arcade_open {
                    let shortcut = if panel.is_none() {
                        [
                            (KeyCode::F11, "fullscreen"),
                            (KeyCode::Minus, "zoom_out"),
                            (KeyCode::Equal, "zoom_in"),
                            (KeyCode::F9, "hud_goals"),
                            (KeyCode::F10, "hud_tools"),
                        ]
                        .into_iter()
                        .find(|(k, _)| is_key_pressed(*k))
                        .map(|(_, cmd)| reborn_render::scenes::Action::Command(cmd.into()))
                    } else {
                        None
                    };
                    shortcut.or_else(|| controls.read(&mut audio, click))
                } else {
                    None
                };
                // C28 : HUD 1:1 en coordonnées logiques hauteur 640.
                let hud_layout = ui_hud::HudLayout::new(screen_width(), screen_height());

                if let Some(reborn_render::scenes::Action::Command(id)) = action.as_ref() {
                    match id.as_str() {
                        "zoom_out" => zoom = (zoom / 1.12).max(0.05),
                        "zoom_in" => zoom = (zoom * 1.12).min(10.0),
                        "fullscreen" => {
                            fullscreen = !fullscreen;
                            set_fullscreen(fullscreen);
                        }
                        // Tiroirs décodés : 52 bascule UI+a28, 79 bascule UI+a27
                        // (`4e3858` / `4e3b1c`, M) ; sons `4954b4` (M).
                        "hud_goals" => {
                            hud_state.toggle_goals();
                            let sound = if hud_state.goals_open {
                                "sfx_ui_expand"
                            } else {
                                "sfx_ui_retract"
                            };
                            if let Some(a) = audio.as_mut() {
                                a.play_label(sound, 0.6);
                            }
                        }
                        "hud_tools" => {
                            hud_state.toggle_tools();
                            let sound = if hud_state.tools_open {
                                "sfx_ui_expand"
                            } else {
                                "sfx_ui_retract"
                            };
                            if let Some(a) = audio.as_mut() {
                                a.play_label(sound, 0.6);
                            }
                        }
                        _ => {}
                    }
                }
                // Exactly one scene action per frame. Enter on a focused link must
                // never also confirm the destination's selected row.
                let panel_active = panel.is_some();
                let response_modal = popup || quest_modal || nav.detail() == Some(Detail::Confirm);
                let pressed = |key| {
                    if response_modal
                        && matches!(key, KeyCode::Enter | KeyCode::Space | KeyCode::Escape)
                        && !fresh_response
                    {
                        return false;
                    }
                    !locked
                        && match &action {
                            Some(a) => scene_ui::key(a) == Some(key),
                            None if popup || quest_modal => {
                                matches!(
                                    key,
                                    KeyCode::Enter | KeyCode::Space | KeyCode::T | KeyCode::Escape
                                ) && is_key_pressed(key)
                            }
                            None if key == KeyCode::Enter && panel_active => {
                                is_key_pressed(key) || is_key_pressed(KeyCode::Space)
                            }
                            None => is_key_pressed(key),
                        }
                };
                // C14 : clavier du dialogue guidé (Entrée/Espace valide,
                // Échap ferme ou annule la confirmation de destination).
                if let Some(flow) = quest_flow
                    .clone()
                    .filter(|_| !entering && fresh_response && !popup && completion.is_empty())
                {
                    use ui_quests::{FlowInput, QuestFlow};
                    let input = if is_key_pressed(KeyCode::Escape) {
                        Some(match flow {
                            QuestFlow::Destination { .. } => FlowInput::Cancel,
                            _ => FlowInput::Close,
                        })
                    } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                        Some(match flow {
                            QuestFlow::Destination { .. } => FlowInput::Confirm,
                            _ => FlowInput::Advance,
                        })
                    } else {
                        None
                    };
                    if let Some(input) = input {
                        apply_quest_flow_input(
                            sess,
                            &mut audio,
                            &mut selected,
                            &mut quest_flow,
                            &mut quests,
                            &flow,
                            input,
                        );
                    }
                }
                // A pointer press or losing the original world target disarms X.
                let sale_visible = ui_font.is_some()
                    && hud_viewport(screen_width(), screen_height()).is_some();
                if !world_input
                    || !sale_visible
                    || locked
                    || matches!(event, PointerEvent::Down { .. })
                    || sale.pending().is_some_and(|p| selected != Some(p.index))
                {
                    sale.cancel();
                }
                // ---- village input (suppressed while a modal is open)
                if popup {
                    if pressed(KeyCode::Escape) {
                        completion.back();
                    } else if pressed(KeyCode::Enter) || pressed(KeyCode::Space) || click.is_some()
                    {
                        completion.acknowledge();
                        if let Some(a) = audio.as_mut() {
                            a.play_label("sfx_ui_confirm", 0.6);
                        }
                    } else if pressed(KeyCode::T) {
                        if let Some(name) = completion.share_target() {
                            event!(3, "share collection {}", name);
                        }
                    }
                } else if !arcade_open && !quest_modal && !locked {
                    if is_key_pressed(KeyCode::F2) {
                        show_debug_hud = !show_debug_hud;
                    }
                    if nav.wheel() == Some(Window::Panel(Panel::Shop)) && nav.detail().is_none() {
                        let (_, wheel) = mouse_wheel();
                        if wheel != 0.0 {
                            let total =
                                shop.iter().filter(|n| shop_category(n) == shop_cat).count();
                            let rows = if wheel > 0.0 { -1 } else { 1 };
                            shop_scroll = ui_shop::scroll_by(
                                shop_scroll,
                                rows,
                                total,
                                ui_shop::SHOP_PAGE,
                                ui_shop::SHOP_COLUMNS,
                            );
                        }
                    }
                    if panel == Some(Panel::Nursery) && !popup && !nursery_detail {
                        let (_, wheel) = mouse_wheel();
                        if wheel != 0.0 {
                            nursery_sel = if wheel > 0.0 {
                                (nursery_sel + 2) % 3
                            } else {
                                (nursery_sel + 1) % 3
                            };
                            if let Some(a) = audio.as_mut() {
                                a.play_label("sfx_ui_select", 0.6);
                            }
                        }
                    }
                    if matches!(panel, Some(Panel::Vip | Panel::Events)) && !popup {
                        let (_, wheel) = mouse_wheel();
                        if wheel != 0.0 {
                            if let Some(p) = panel {
                                ui_vip::on_wheel(
                                    &mut vip_screen,
                                    p,
                                    &vip_data,
                                    &lang,
                                    catalog.as_ref(),
                                    sess,
                                    wheel,
                                );
                            }
                        }
                    }
                    if let Some(target) =
                        scene_ui::panel_target(pressed).filter(|_| nav.detail().is_none())
                    {
                        if target != Panel::Nursery {
                            nursery_detail = false;
                        }
                        toggle_panel(&mut panel, &mut panel_fade, &mut audio, target);
                    }
                    if pressed(KeyCode::M) && nav.detail().is_none() {
                        panel = None;
                        panel_fade.set(false);
                        arcade_open = true;
                        arcade_last = None;
                        arcade_sel = 0;
                        arcade_focus = false;
                        arcade_result_sel = 0;
                        arcade_result_focus = false;
                        arcade_pause_sel = 0;
                        arcade_pause_focus = false;
                        if let Some(a) = audio.as_mut() {
                            a.play_label("sfx_ui_open", 0.6);
                            // Sortie de la carte : arrêt des 8 pistes m_map (N1 §4)
                            // et des nappes d'ambiance (fondu 200 ms, FUN_004dfbcc).
                            a.stop_map_music(300, now);
                            a.stop_village_ambience(now);
                        }
                    }
                    if pressed(KeyCode::Escape) && sale.pending().is_some() {
                        sale.cancel();
                    } else if pressed(KeyCode::Escape)
                        && panel.is_none()
                        && (hud_state.goals_open || hud_state.tools_open)
                    {
                        hud_state.close_drawers();
                    } else if pressed(KeyCode::Escape) {
                        let back = nav.back();
                        if panel == Some(Panel::Guide)
                            && reading.reader.back()
                            && reading.reader.current().is_some()
                        {
                            if let Some(previous) = reading.reader.current() {
                                reading.open_from_reader(
                                    previous, &cache, &lang, &menu, &mut notice, get_time() as f32,
                                );
                                if let Some(a) = audio.as_mut() {
                                    a.play_label(ui_menu::BACK_SOUND, 0.6);
                                }
                            }
                        } else if panel == Some(Panel::Vip)
                            && vip_screen.benefit_action(Selection::Close)
                        {
                            menu_state.focus_lost();
                        } else if panel == Some(Panel::Vip) && vip_screen.iap_pack.is_some() {
                            ui_vip::on_click(
                                &mut vip_screen,
                                &vip_data,
                                &lang,
                                Some(cat),
                                &save_path,
                                &save_tx,
                                Panel::Vip,
                                Selection::DetailClose,
                                &mut panel,
                                &mut panel_fade,
                                now,
                            );
                        } else if back == Back::Detail(Detail::Confirm) {
                            shop_confirm.cancel();
                            if let Some(a) = audio.as_mut() {
                                a.play_label("sfx_ui_back", 0.6);
                            }
                        } else if panel == Some(Panel::Nursery) && nursery_detail {
                            nursery_detail = false;
                            if let Some(a) = audio.as_mut() {
                                a.play_label("sfx_ui_back", 0.6);
                            }
                        } else if panel == Some(Panel::Shop) && shop_detail {
                            shop_detail = false;
                            if let Some(a) = audio.as_mut() {
                                a.play_label("sfx_ui_back", 0.6);
                            }
                        } else {
                            shop_confirm.cancel();
                            if panel.and_then(ui_menu::back_target).is_some() {
                                ui_menu::back(&mut panel, &mut panel_fade, &mut audio);
                            } else if !close_panel(
                                &mut panel,
                                &mut panel_fade,
                                &mut audio,
                                "sfx_ui_back",
                            ) {
                                target = None;
                                if selected.take().is_none() {
                                    toggle_panel(
                                        &mut panel,
                                        &mut panel_fade,
                                        &mut audio,
                                        Panel::Help,
                                    );
                                }
                            }
                        }
                    }
                    // Navigation propre au panneau ouvert (fleches).
                    if !pressed(KeyCode::Escape) && panel == panel_shown && panel.is_some() {
                        match panel {
                            Some(Panel::Shop) => {
                                let switch_category = |next: usize,
                                                        shop_cat: &mut usize,
                                                        shop_idx: &mut usize,
                                                        shop_scroll: &mut usize,
                                                        shop_detail: &mut bool,
                                                        shop_confirm: &mut PurchaseState,
                                                        audio: &mut Option<AudioEngine>| {
                                    *shop_cat = next;
                                    *shop_idx = 0;
                                    *shop_scroll = 0;
                                    *shop_detail = false;
                                    shop_confirm.cancel();
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                };
                                if pressed(KeyCode::Left) {
                                    switch_category(
                                        (shop_cat + 8) % 9,
                                        &mut shop_cat,
                                        &mut shop_idx,
                                        &mut shop_scroll,
                                        &mut shop_detail,
                                        &mut shop_confirm,
                                        &mut audio,
                                    );
                                }
                                if pressed(KeyCode::Right) {
                                    switch_category(
                                        (shop_cat + 1) % 9,
                                        &mut shop_cat,
                                        &mut shop_idx,
                                        &mut shop_scroll,
                                        &mut shop_detail,
                                        &mut shop_confirm,
                                        &mut audio,
                                    );
                                }
                                let n_cat =
                                    shop.iter().filter(|n| shop_category(n) == shop_cat).count();
                                if pressed(KeyCode::Up) && n_cat > 0 {
                                    shop_idx = (shop_idx + n_cat - 1) % n_cat;
                                    shop_scroll = ui_shop::scroll_to_show(
                                        shop_scroll,
                                        shop_idx,
                                        n_cat,
                                        ui_shop::SHOP_PAGE,
                                    );
                                    shop_detail = false;
                                    shop_confirm.cancel();
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                                if pressed(KeyCode::Down) && n_cat > 0 {
                                    shop_idx = (shop_idx + 1) % n_cat;
                                    shop_scroll = ui_shop::scroll_to_show(
                                        shop_scroll,
                                        shop_idx,
                                        n_cat,
                                        ui_shop::SHOP_PAGE,
                                    );
                                    shop_detail = false;
                                    shop_confirm.cancel();
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                                if pressed(KeyCode::I) && shop_confirm.pending().is_none() {
                                    shop_detail = !shop_detail;
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ia_shop_info_button", 0.6);
                                    }
                                }
                                if pressed(KeyCode::Enter) {
                                    let name = shop
                                        .iter()
                                        .filter(|n| shop_category(n) == shop_cat)
                                        .nth(shop_idx)
                                        .cloned();
                                    if let Some(name) = name {
                                        confirm_shop_purchase(
                                            &trade_storage,
                                            &name,
                                            &lang,
                                            cat,
                                            sess,
                                            w,
                                            &prog_tables,
                                            &mut shop_confirm,
                                            &mut audio,
                                            &mut notice,
                                            &mut selected,
                                            &mut completion,
                                            place_cursor,
                                            get_time() as f32,
                                        );
                                    }
                                }
                            }
                            Some(Panel::Quests) => {
                                let ql = sess.simulation().quests();
                                let n = ql.defs.len();
                                if n > 0 && pressed(KeyCode::Up) {
                                    quests.select(ql, (quests.selected() + n - 1) % n);
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                                if n > 0 && pressed(KeyCode::Down) {
                                    quests.select(ql, (quests.selected() + 1) % n);
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                                if pressed(KeyCode::Enter) {
                                    quest_panel_action(
                                        sess,
                                        &lang,
                                        &mut quests,
                                        &mut audio,
                                        &mut notice,
                                        &mut panel,
                                        &mut panel_fade,
                                        &mut panel_shown,
                                        &mut quest_flow,
                                        now,
                                        get_time() as f32,
                                    );
                                }
                            }
                            Some(Panel::Nursery) => {
                                if !nursery_detail && pressed(KeyCode::Left) {
                                    nursery_sel = (nursery_sel + 2) % 3;
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                                if !nursery_detail && pressed(KeyCode::Right) {
                                    nursery_sel = (nursery_sel + 1) % 3;
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                                if pressed(KeyCode::Enter) {
                                    nursery_detail |= nursery_activate(
                                        nursery_sel,
                                        sess,
                                        cat,
                                        &lang,
                                        &mut audio,
                                        &mut notice,
                                        get_time() as f32,
                                    );
                                }
                            }
                            Some(Panel::Collections) => {
                                if pressed(KeyCode::Tab) {
                                    collections.toggle_tab();
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                                match collections.tab() {
                                    CollectionsTab::Inventory => {
                                        let n = stock_rows.len();
                                        let current = inventory.index();
                                        let next = if pressed(KeyCode::Up) {
                                            current.saturating_sub(4)
                                        } else if pressed(KeyCode::Down) {
                                            (current + 4).min(n.saturating_sub(1))
                                        } else if pressed(KeyCode::Left) {
                                            current.saturating_sub(1)
                                        } else if pressed(KeyCode::Right) && current + 1 < n {
                                            current + 1
                                        } else {
                                            current
                                        };
                                        if next != current {
                                            inventory.select(&stock_rows, next);
                                            if let Some(a) = audio.as_mut() {
                                                a.play_label("sfx_ui_select", 0.6);
                                            }
                                        }
                                        if pressed(KeyCode::Enter) {
                                            if let Some(entry) = inventory.selected(&stock_rows) {
                                                place_inventory_item(
                                                    &lang,
                                                    &entry.name,
                                                    cat,
                                                    sess,
                                                    w,
                                                    &mut audio,
                                                    &mut notice,
                                                    &mut selected,
                                                    &mut completion,
                                                    place_cursor,
                                                    get_time() as f32,
                                                );
                                                stock_rows = inventory_rows(sess, cat, &mut inventory);
                                            }
                                        }
                                    }
                                    CollectionsTab::Collections => {
                                        let n = sess.collections().defs().len();
                                        if n > 0 && pressed(KeyCode::Up) {
                                            collections.move_collection(n, -1);
                                            if let Some(a) = audio.as_mut() {
                                                a.play_label("sfx_ui_select", 0.6);
                                            }
                                        }
                                        if n > 0 && pressed(KeyCode::Down) {
                                            collections.move_collection(n, 1);
                                            if let Some(a) = audio.as_mut() {
                                                a.play_label("sfx_ui_select", 0.6);
                                            }
                                        }
                                        if pressed(KeyCode::Enter) {
                                            let name =
                                                ui_completion::collection_rows(sess.collections())
                                                    .get(collections.collection_selection())
                                                    .map(|c| c.name.clone());
                                            if let Some(name) = name {
                                                if let Some(row) = ui_completion::collection_row(
                                                    sess.collections(),
                                                    &name,
                                                )
                                                .filter(|r| r.complete)
                                                {
                                                    let blocked =
                                                        ui_completion::world_reward_blocked(
                                                            sess.collections(),
                                                            CollWorld::Ice,
                                                        );
                                                    let msg = if blocked
                                                        || row.reward == RewardStatus::Unavailable
                                                    {
                                                        ui_shop::unavailable_label(&lang)
                                                    } else {
                                                        format!(
                                                            "{} / {}    {} + {}",
                                                            row.present,
                                                            row.total,
                                                            row.coins,
                                                            row.acorns
                                                        )
                                                    };
                                                    notice = Some((msg, get_time() as f32 + BANNER_SECONDS));
                                                    if let Some(a) = audio.as_mut() {
                                                        a.play_label("sfx_ui_confirm", 0.6);
                                                    }
                                                } else {
                                                    notice = Some((
                                                        label(
                                                            &lang,
                                                            "MessageCollectionItemLocked",
                                                            "Item non debloque",
                                                        ),
                                                        get_time() as f32 + BANNER_SECONDS,
                                                    ));
                                                    if let Some(a) = audio.as_mut() {
                                                        a.play_label("sfx_ui_denied", 0.6);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Some(Panel::Help) => {
                                if pressed(KeyCode::Down) || pressed(KeyCode::Right) {
                                    menu_state.select_next();
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                } else if pressed(KeyCode::Up) || pressed(KeyCode::Left) {
                                    menu_state.select_prev();
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                                if pressed(KeyCode::Enter) {
                                    if let Some(fiche) = menu_state.selected_action() {
                                        menu_action(
                                            fiche,
                                            &mut panel,
                                            &mut panel_fade,
                                            &mut audio,
                                            &mut reading,
                                            &cache,
                                            &lang,
                                            &menu,
                                            &mut notice,
                                            get_time() as f32,
                                        );
                                    }
                                }
                            }
                            Some(Panel::Options) => {
                                let mut next = prefs;
                                if audio.is_some() {
                                    if let Some(key) = [KeyCode::Equal, KeyCode::Minus, KeyCode::F8]
                                        .into_iter()
                                        .find(|k| pressed(*k))
                                    {
                                        mix_key(&mut next, key);
                                    }
                                }
                                let mut candidate = None;
                                if pressed(KeyCode::R) {
                                    let mut changed = menu::Menu::new(&cache);
                                    if let Some(table) =
                                        changed.load_checked(&cache, !prefs.french, supports)
                                    {
                                        next.french = !prefs.french;
                                        candidate = Some((changed, table));
                                    } else if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_denied", 0.6);
                                    }
                                }
                                if next != prefs {
                                    match publish_preferences(
                                        &mut prefs, next, &save_path, &save_tx, &mut audio,
                                    ) {
                                        Ok(()) => {
                                            if let Some((changed, table)) = candidate {
                                                menu = changed;
                                                lang = table;
                                                menu_state.sync_language(&lang);
                                                shop_labels = shop_category_labels(&lang);
                                                if let Some(a) = audio.as_mut() {
                                                    a.play_label("sfx_ui_confirm", 0.6);
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            event!(1, "options: {e}");
                                            if let Some(a) = audio.as_mut() {
                                                a.play_label("sfx_ui_denied", 0.6);
                                            }
                                        }
                                    }
                                }
                                menu.audio = audio.as_ref().map(|a| (a.muted, a.master));
                            }
                            Some(p @ (Panel::Achievements | Panel::Unlocks)) => {
                                if pressed(KeyCode::Tab) {
                                    page.cycle();
                                }
                                let count = if p == Panel::Achievements {
                                    ui_achievements::achievement_rows(
                                        sess.achievements(),
                                        &lang,
                                        cur_level,
                                        page.filter,
                                    )
                                    .len()
                                } else {
                                    ui_unlocks::unlock_tier_lines(&prog_tables, cur_level, &lang)
                                        .iter()
                                        .filter(|(_, open, _)| {
                                            page.filter.is_none_or(|f| f == *open)
                                        })
                                        .count()
                                };
                                let delta = if pressed(KeyCode::Down) || wheel < 0. {
                                    1
                                } else if pressed(KeyCode::Up) || wheel > 0. {
                                    -1
                                } else {
                                    0
                                };
                                page.scroll(count, delta);
                            }
                            Some(Panel::Status) if pressed(KeyCode::Enter) => {
                                while get_char_pressed().is_some() {}
                                name_input.edit(
                                    profile.as_ref().map(|p| p.name.clone()).unwrap_or_default(),
                                );
                            }
                            Some(Panel::Guide) => {
                                let current = reading.reader.current();
                                if pressed(KeyCode::Left) || pressed(KeyCode::Right) {
                                    let count = menu.topics.len();
                                    if current == Some(Page::Guide) && count > 0 {
                                        let previous_topic = menu.topic;
                                        menu.topic = (menu.topic
                                            + if pressed(KeyCode::Left) { count - 1 } else { 1 })
                                            % count;
                                        let mut next = Reading::default();
                                        next.open_from_reader(
                                            Page::Guide, &cache, &lang, &menu, &mut notice, get_time() as f32,
                                        );
                                        if next.reader.current().is_some() {
                                            reading = next;
                                        } else {
                                            menu.topic = previous_topic;
                                        }
                                    } else if matches!(
                                        current,
                                        Some(Page::Contact | Page::ContactAlternate)
                                    ) {
                                        let next = if current == Some(Page::Contact) {
                                            Page::ContactAlternate
                                        } else {
                                            Page::Contact
                                        };
                                        reading.open_from_reader(
                                            next, &cache, &lang, &menu, &mut notice, get_time() as f32,
                                        );
                                    }
                                }
                                if pressed(KeyCode::Enter) {
                                    if current == Some(Page::Guide) {
                                        reading.open_from_reader(
                                            Page::Credits, &cache, &lang, &menu, &mut notice, get_time() as f32,
                                        );
                                    } else if reading.reader.confirm().is_none()
                                        && reading.reader.request_link(matches!(
                                            current,
                                            Some(
                                                Page::Policy
                                                    | Page::Contact
                                                    | Page::ContactAlternate
                                            )
                                        ))
                                    {
                                        notice = Some((
                                            ui_completion::localized_or_generic(
                                                &lang,
                                                "MessageCoppa_Confirm",
                                            ),
                                            get_time() as f32 + BANNER_SECONDS,
                                        ));
                                    }
                                }
                                reading.delta = if pressed(KeyCode::Up) || wheel > 0. {
                                    -1
                                } else if pressed(KeyCode::Down) || wheel < 0. {
                                    1
                                } else {
                                    0
                                };
                            }
                            Some(Panel::Vip) => {
                                let (start, count) =
                                    (&mut menu.vip_start, prog_tables.benefits.len());
                                if count > 0 && (pressed(KeyCode::Up) || pressed(KeyCode::Down)) {
                                    let step = if pressed(KeyCode::Up) { count - 1 } else { 1 };
                                    *start = (*start + step) % count;
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_select", 0.6);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if world_input && !arcade_open && panel.is_none() && completion.is_empty() {
                        if sale_visible && pressed(KeyCode::X) && !pressed(KeyCode::Escape) {
                            if let Some(si) = selected {
                                let result = request_sale(&trade_storage, sess, cat, &mut sale, si);
                                let sound = match result {
                                    SaleOutcome::Armed(_) => {
                                        notice = None;
                                        "sfx_ui_select"
                                    }
                                    SaleOutcome::Committed { refund, .. } => {
                                        event!(3, "sold object {} for {} coins", si, refund);
                                        selected = None;
                                        target = None;
                                        notice = None;
                                        "sfx_ui_sell"
                                    }
                                    SaleOutcome::Refused(reason) => {
                                        event!(3, "sell refused: {reason:?}");
                                        let until = get_time() as f32 + BANNER_SECONDS;
                                        if reason == SaleRefusal::WriteFailed {
                                            save_flash = Some((false, until));
                                        } else {
                                            notice = Some((ui_shop::unavailable_label(&lang), until));
                                        }
                                        "sfx_ui_denied"
                                    }
                                };
                                if let Some(a) = audio.as_mut() {
                                    a.play_label(sound, 0.6);
                                }
                            }
                        } else if pressed(KeyCode::Z) {
                            sale.cancel();
                            // Ranger l'objet selectionne (`sfx_put_away`).
                            if let Some(si) = selected {
                                match sess.store(si, 1) {
                                    Ok(()) => {
                                        selected = None;
                                        target = None;
                                        event!(3, "stored object {}", si);
                                        if let Some(a) = audio.as_mut() {
                                            a.play_label("sfx_put_away", 0.6);
                                        }
                                    }
                                    Err(e) => {
                                        event!(3, "store refused: {e:?}");
                                        if let Some(a) = audio.as_mut() {
                                            a.play_label("sfx_ui_denied", 0.6);
                                        }
                                    }
                                }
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
                                if collect_once(sess, cat, &mut audio, i) {
                                    collected.push(i);
                                }
                            }
                        }
                        if pressed(KeyCode::S) && !pressed(KeyCode::X) {
                            // G2 snapshot -> original files (XTEA) + sidecar.
                            let result = persist_snapshot(sess, &save_path, &save_tx);
                            let save_flash_ok = result.is_ok();
                            if let Err(e) = result {
                                event!(1, "save error: {e}");
                            }
                            save_flash = Some((save_flash_ok, get_time() as f32 + BANNER_SECONDS));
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
                } else if arcade_open && !quest_modal {
                    // Seul le menu déjà ouvert au début de cette image reçoit les touches.
                    // Sinon M serait aussi interprété comme une fermeture.
                    if arcade_last.is_some() {
                        let result_game = arcade_last.as_ref().map(|r| r.game);
                        if is_key_pressed(KeyCode::Escape) {
                            arcade_last = None;
                            arcade_result_focus = false;
                            if let Some(a) = audio.as_mut() {
                                // État 7 (sortie) : arrêt des pistes du mini-jeu.
                                a.gameplay_transition(GameplayTransition::KungFuExit, now);
                                a.stop_sid_dive(300, now);
                            }
                        } else if is_key_pressed(KeyCode::Left)
                            || is_key_pressed(KeyCode::Right)
                            || is_key_pressed(KeyCode::Tab)
                            || is_key_pressed(KeyCode::Up)
                            || is_key_pressed(KeyCode::Down)
                        {
                            arcade_result_sel = 1 - arcade_result_sel.min(1);
                            arcade_result_focus = true;
                            if let Some(a) = audio.as_mut() {
                                a.play_label("sfx_ui_select", 0.6);
                            }
                        } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                            if arcade_result_sel == 0 {
                                if let Some(game) = result_game {
                                    if start_minigame_practice(
                                        sess,
                                        unlock_rules.as_ref(),
                                        game,
                                        &mut audio,
                                        now,
                                    ) {
                                        arcade_last = None;
                                        arcade_result_focus = false;
                                    }
                                }
                            } else {
                                arcade_last = None;
                                arcade_result_focus = false;
                                if let Some(a) = audio.as_mut() {
                                    a.gameplay_transition(GameplayTransition::KungFuExit, now);
                                    a.stop_sid_dive(300, now);
                                }
                            }
                        }
                    } else if let Some(run_game) = sess.run().map(|r| r.game) {
                        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::M) {
                            let input = if sess.run().is_some_and(|r| r.state == RunState::Paused) {
                                game::Input::Resume
                            } else {
                                game::Input::Pause
                            };
                            if let Err(e) = sess.play(input) {
                                event!(2, "minigame pause: {e:?}");
                            }
                            arcade_pause_sel = 0;
                            arcade_pause_focus = false;
                        }
                        if is_key_pressed(KeyCode::P) {
                            let input = if sess.run().is_some_and(|r| r.state == RunState::Paused) {
                                game::Input::Resume
                            } else {
                                game::Input::Pause
                            };
                            if let Err(e) = sess.play(input) {
                                event!(2, "minigame pause: {e:?}");
                            }
                            arcade_pause_sel = 0;
                            arcade_pause_focus = false;
                        }
                        if sess.run().is_some_and(|r| r.state == RunState::Paused) {
                            if is_key_pressed(KeyCode::Left)
                                || is_key_pressed(KeyCode::Right)
                                || is_key_pressed(KeyCode::Tab)
                                || is_key_pressed(KeyCode::Up)
                                || is_key_pressed(KeyCode::Down)
                            {
                                arcade_pause_sel = 1 - arcade_pause_sel.min(1);
                                arcade_pause_focus = true;
                            }
                            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                                if arcade_pause_sel == 0 {
                                    if let Err(e) = sess.play(game::Input::Resume) {
                                        event!(2, "minigame pause: {e:?}");
                                    }
                                    arcade_pause_focus = false;
                                } else {
                                    abort_minigame_run(sess, &mut audio, now);
                                    arcade_pause_sel = 0;
                                    arcade_pause_focus = false;
                                }
                            }
                        }
                        if is_key_pressed(KeyCode::Space)
                            && sess.run().is_some_and(|r| r.state == RunState::Running)
                        {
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
                            && sess.run().is_some_and(|r| r.state == RunState::Running)
                            && sess.play(game::Input::Miss).is_ok()
                        {
                            if let Some(a) = audio.as_mut() {
                                a.gameplay_sound(GameplaySound::ScratCryout, now);
                            }
                        }
                        if run_game == MiniGame::SidEggRescue
                            && is_key_pressed(KeyCode::Down)
                            && sess.run().is_some_and(|r| r.state == RunState::Running)
                        {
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
                            && sess.run().is_some_and(|r| r.state == RunState::Running)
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
                            arcade_focus = false;
                            if let Some(a) = audio.as_mut() {
                                a.play_label("sfx_ui_close", 0.6);
                            }
                        } else if is_key_pressed(KeyCode::Left)
                            || is_key_pressed(KeyCode::Right)
                            || is_key_pressed(KeyCode::Up)
                            || is_key_pressed(KeyCode::Down)
                            || is_key_pressed(KeyCode::Tab)
                        {
                            arcade_sel = (arcade_sel + 1) % ui_minigames::GAMES.len();
                            arcade_focus = true;
                            if let Some(a) = audio.as_mut() {
                                a.play_label("sfx_ui_select", 0.6);
                            }
                        } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                            let game =
                                ui_minigames::GAMES[arcade_sel.min(ui_minigames::GAMES.len() - 1)];
                            if start_minigame_practice(
                                sess,
                                unlock_rules.as_ref(),
                                game,
                                &mut audio,
                                now,
                            ) {
                                arcade_focus = false;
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
                if gx0 <= gx1
                    && (extensions.ground.is_some()
                        || extensions.background.is_some()
                        || !skin.ground(ox, oy, scale))
                {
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
                if panel == Some(Panel::Collections) && panel_shown != panel {
                    stock_rows = inventory_rows(sess, cat, &mut inventory);
                }
                if panel == Some(Panel::Quests) && panel_shown != panel {
                    quests.open(sess.simulation().quests());
                }
                controls.sync(panel, arcade_open);
                if panel.is_some() {
                    panel_shown = panel;
                }
                let (mx, my) = mouse_position();
                let project = |_: usize, o: &reborn_core::PlacedObject| Some(iso(o.x, o.y).into());
                let mut bubbles = world::bubbles(sess.simulation().game(), scale, project);
                let on_hud =
                    |pt| scene_ui::village_hit(&hud_layout, &hud_state, pt, window).is_some();
                let camera_now = (ox, oy, scale);
                let moved = camera.replace(camera_now) != Some(camera_now);
                let objects = &sess.simulation().game().objects;
                let anchor_hit = |[x, y]: [f32; 2]| {
                    front_object_hit(objects, iso, x, y, WORLD_CLICK_RADIUS * scale.max(0.5))
                };
                let allowed = world_input
                    && panel.is_none()
                    && !arcade_open
                    && action.is_none()
                    && completion.is_empty()
                    && !on_hud(point);
                if matches!(event, PointerEvent::Down { .. }) {
                    pressed_object =
                        anchor_hit(point).and_then(|i| world::Target::select(objects, i, allowed));
                } else if moved || !allowed || matches!(event, PointerEvent::Cancel { .. }) {
                    pressed_object = None;
                }
                let bubble_event = if !allowed
                    || (moved && !matches!(event, PointerEvent::Down { .. }))
                    || (matches!(event, PointerEvent::Up { .. }) && click.is_none())
                {
                    PointerEvent::Cancel { pointer: 0 }
                } else {
                    event
                };
                let bubble = bubbles_input.read(bubble_event, sess.simulation().game(), &bubbles);
                if matches!(event, PointerEvent::Down { .. }) {
                    held_bubble = matches!(bubble, PointerOutcome::Captured(_));
                }
                if let PointerOutcome::Activate(i) = bubble {
                    if collect_once(sess, cat, &mut audio, i) {
                        collected.push(i);
                        bubbles = world::bubbles(sess.simulation().game(), scale, project);
                    }
                } else if let Some(origin) = click.filter(|p| {
                    !held_bubble
                        && allowed
                        && !moved
                        && !on_hud(*p)
                        && bubble == PointerOutcome::Ignored
                }) {
                    let end = anchor_hit([mx, my]);
                    if end == anchor_hit(origin)
                        && end == pressed_object.take().and_then(|t| t.resolve(objects))
                    {
                        match nav.world_click(end, |i| {
                            let o = &objects[i];
                            o.next_ready_ms != 0 && o.next_ready_ms <= now
                        }) {
                            WorldClick::Collect(i) => {
                                if collect_once(sess, cat, &mut audio, i) {
                                    collected.push(i);
                                    bubbles =
                                        world::bubbles(sess.simulation().game(), scale, project);
                                }
                            }
                            WorldClick::Select(i) => {
                                selected = Some(i);
                                if let Some(a) = audio.as_mut() {
                                    a.play_label("sfx_ui_select", 0.6);
                                }
                            }
                            WorldClick::Nothing => {}
                        }
                    }
                }
                if selected
                    != target
                        .as_ref()
                        .and_then(|t| t.resolve(&sess.simulation().game().objects))
                {
                    target = selected.and_then(|i| {
                        world::Target::select(&sess.simulation().game().objects, i, true)
                    });
                }
                // Village composition: animation poses come from
                // `reborn_render::compose`. Layers: 0 for world sprites, depth
                // from the pre-projection village key (x + y, then x), as R1.
                let world_view = screen_view(screen_width(), screen_height());
                village_clocks.sync(
                    &sess.simulation().game().objects,
                    (get_time() * 1000.0) as u64,
                    paused,
                );
                let mut items: Vec<Item> = Vec::new();
                let mut selected_slot = None;
                let order = village_order(&sess.simulation().game().objects);
                let sprites = w.occupant_sprites(&sess.simulation().game().objects);
                let nest = sess
                    .simulation()
                    .nursery()
                    .slot(nursery_sel)
                    .filter(|_| {
                        panel == Some(Panel::Nursery)
                            && nursery_detail
                            && !popup
                            && !quest_modal
                            && !arcade_open
                    })
                    .map(|slot| (nursery_sel, slot));
                if arrival.update(nest, &mut village_clocks, |i| {
                    let sprite = sprites[i]?;
                    let atlas = render_atlas(&atlases, &w.extra, sprite.sheet)?;
                    Some((sprite.anim, atlas.header))
                }) {
                    nursery_detail = false;
                    close_panel(&mut panel, &mut panel_fade, &mut audio, "sfx_ui_back");
                }
                // Client convention: replay the declared variant once after
                // a successful harvest. No separate action ID in 21_001.
                for i in collected {
                    if let Some(sr) = sprites.get(i).copied().flatten() {
                        if let Some(atlas) = render_atlas(&atlases, &w.extra, sr.sheet) {
                            village_clocks.tracks[i].1.start(Some(sr.anim), atlas.header);
                        }
                    }
                }
                for (rank, i) in order.into_iter().enumerate() {
                    let o = &sess.simulation().game().objects[i];
                    let (ax, ay) = iso(o.x, o.y);
                    let Some(sr) = sprites[i] else {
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
                    let mut item = village_clocks.tracks[i].1.item(ra, sr.anim, [ax, ay], scale);
                    item.depth = rank as i32;
                    if monitor.bounds {
                        if let Some(view) = world_view {
                            let draws = compose(view, &[item]);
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
                        selected_slot = Some(items.len());
                    }
                    items.push(item);
                }
                if let Some(view) = world_view {
                    let paint = |batch: &[Item], tint| draw_items(&atlases, &w.extra, view, batch, tint);
                    if let Some(slot) = selected_slot {
                        let tint = extensions.selection.unwrap_or(Color::new(1.0, 1.0, 0.75, 1.0));
                        paint(&items[..slot], WHITE);
                        paint(&items[slot..=slot], tint);
                        paint(&items[slot + 1..], WHITE);
                    } else {
                        paint(&items, WHITE);
                    }
                }
                let collectible_hovered = world::draw_bubbles(&skin, &bubbles, point);
                let lbl_quests = ui_reborn::localized(&lang, "MessageHUD_Quest");
                if let Some((view, _)) = hud_viewport(screen_width(), screen_height()) {
                    let game = sess.simulation().game();
                    let quests = sess.simulation().quests();
                    let goals_count = quests.active_def().map_or(0, |quest| {
                        quest
                            .tasks
                            .iter()
                            .filter(|task| !quests.is_task_done(&quest.name, task))
                            .count()
                    });
                    let xp_fraction = progression_state(&prog_tables, game).and_then(|state| {
                        let next = state.xp_to_next()?;
                        let total = state.xp().saturating_add(next).max(1);
                        Some(state.xp() as f32 / total as f32)
                    });
                    if panel_shown.is_none() && !arcade_open && !locked && !quest_modal && !popup {
                        progress_flash.tick(
                            &mut hud_state,
                            (game.level, game.xp),
                            get_frame_time(),
                        );
                    }
                    let hud_hovered = panel_shown.is_none()
                        && !arcade_open
                        && ui_hud::draw_hud(
                            hud_layout,
                            view,
                            &skin,
                            &atlases,
                            ui_font.as_ref(),
                            &lang,
                            profile.as_ref().map(|player| player.name.as_str()),
                            game.level,
                            game.coins,
                            game.acorns,
                            goals_count,
                            quests
                                .active_def()
                                .and_then(|q| ui_reborn::localized(&lang, &q.loc_title))
                                .as_deref(),
                            xp_fraction,
                            &hud_state,
                            &controls,
                        );
                    macroquad::miniquad::window::set_mouse_cursor(
                        if hud_hovered || (world_input && collectible_hovered) {
                            macroquad::miniquad::CursorIcon::Pointer
                        } else {
                            macroquad::miniquad::CursorIcon::Default
                        },
                    );
                }
                // Quests overlay (top-left): active quest with its task texts.
                let sv = screen_view(screen_width(), screen_height());
                if let (Some(f), Some(ql), Some(view)) = (
                    ui_font.as_ref(),
                    Some(sess.simulation().quests()),
                    sv.filter(|_| {
                        show_debug_hud
                            && panel_shown.is_none()
                            && !arcade_open
                            && completion.is_empty()
                            && quest_flow.is_none()
                    }),
                ) {
                    if let Some(q) = ql.active_def() {
                        let title = ql
                            .def(&q.name)
                            .and_then(|def| lang.get(&def.loc_title))
                            .and_then(|raw| format_lang(raw, &lang, &[]));
                        let mut rows = Vec::new();
                        if let Some(label) = lbl_quests.as_ref() {
                            rows.push((label.clone(), Color::from_rgba(255, 214, 90, 255)));
                        }
                        if let Some(title) = title {
                            rows.push((title, Color::from_rgba(255, 240, 200, 255)));
                        }
                        for t in &q.tasks {
                            let done = ql.is_task_done(&q.name, t);
                            let key = format!("Quest_Task_{t}");
                            if let Some(text) = ui_reborn::localized(&lang, &key) {
                                let tint = if done {
                                    Color::from_rgba(120, 255, 140, 255)
                                } else {
                                    Color::from_rgba(235, 235, 235, 255)
                                };
                                rows.push((text, tint));
                            }
                        }
                        if !rows.is_empty() {
                            let top = hud_layout.px(hud_layout.top_bar).h + 8.;
                            let step = 18.0f32
                                .min((screen_height() - top - 40.).max(1.) / rows.len() as f32);
                            let height = 8.0 + step * rows.len() as f32;
                            draw_rectangle(8.0, top, 430.0, height, Color::from_rgba(0, 0, 0, 160));
                            for (index, (text, tint)) in rows.iter().enumerate() {
                                let safe = renderable(text, f, &lang);
                                let scale = hud_label_scale(f.line_width(&safe), 418.0, 0.68);
                                let text = &fit_text(&safe, 418., scale, &|s| f.line_width(s));
                                draw_label(
                                    &atlases,
                                    &[],
                                    view,
                                    f,
                                    text,
                                    [14.0, top + 4.0 + step * (index + 1) as f32],
                                    scale,
                                    *tint,
                                    Align::Left,
                                );
                            }
                        }
                    }
                }
                // R6 : marqueur de sélection au sol.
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

                // ---- Panneaux R6 (docs/validation/01..06) : un seul panneau
                // plein écran avec transition `Transition::PANEL`, sons
                // d'ouverture/fermeture et textes `.LANG`.
                hud = String::new();
                if let (Some(f), Some((view, _))) = (
                    ui_font.as_ref(),
                    hud_viewport(screen_width(), screen_height()),
                ) {
                    let ui = Ui {
                        atlases: &atlases,
                        skin: &skin,
                        font: f,
                        view,
                        lang: &lang,
                        w: 938.0,
                        h: 522.0,
                    };
                    if world_input && panel.is_none() && !arcade_open {
                        if let Some(t) = &target {
                            let game = sess.simulation().game();
                            if let Some(i) = t.resolve(&game.objects) {
                                let o = &game.objects[i];
                                world::draw_card(
                                    &ui,
                                    sess.simulation(),
                                    cat,
                                    t,
                                    iso(o.x, o.y).into(),
                                    &projects,
                                    None,
                                );
                            }
                        }
                    }
                    if let Some(p) = panel_shown {
                        let fx = panel_fade.effect();
                        let mut hits = Rows::new(
                            panel == Some(p)
                                && !popup
                                && completion.is_empty()
                                && !arcade_open
                                && action.is_none()
                                && !quest_modal
                                && ui_menu::input_ready(fx)
                                && !locked,
                        );
                        match p {
                            Panel::Shop => ui_shop::draw_shop(
                                &mut hits,
                                &ui,
                                sess,
                                w,
                                cat,
                                &prog_tables,
                                &shop,
                                &shop_prices,
                                &shop_labels,
                                shop_cat,
                                shop_idx,
                                shop_scroll,
                                shop_detail,
                                shop_confirm.pending().is_some(),
                                fx,
                                show_debug_hud,
                            ),
                            Panel::Quests => ui_quests::draw_goals(
                                &mut hits,
                                &ui,
                                sess,
                                quests.selected(),
                                controls.keyboard_focused(),
                                fx,
                                show_debug_hud,
                            ),
                            Panel::Nursery => ui_nursery::draw_nursery(
                                &mut hits,
                                &ui,
                                sess,
                                Some(cat),
                                nursery_sel,
                                nursery_detail,
                                controls.keyboard_focused(),
                                fx,
                                show_debug_hud,
                            ),
                            Panel::Collections => ui_shop::draw_collections(
                                &mut hits,
                                &ui,
                                sess,
                                w,
                                cat,
                                match collections.tab() {
                                    CollectionsTab::Inventory => ui_shop::StoreTab::Inventory,
                                    CollectionsTab::Collections => ui_shop::StoreTab::Collections,
                                },
                                collections.collection_selection(),
                                inventory.index(),
                                fx,
                                show_debug_hud,
                            ),
                            Panel::Achievements => ui_achievements::draw_achievements_page(
                                &ui,
                                sess,
                                page.start,
                                fx,
                                show_debug_hud,
                                page.filter,
                            ),
                            Panel::Help => ui_menu::draw(&mut hits, &ui, &menu_state, fx),
                            Panel::Guide => reading.draw(&ui, &menu, fx),
                            Panel::Status | Panel::Options => {
                                scene_ui::draw_page(&ui, p, sess, &prog_tables, &themes, &menu, fx);
                                if p == Panel::Status {
                                    if let Some(draft) = name_input.draft.as_ref() {
                                        let row = ui_reborn::Bounds::percent(
                                            ui.w,
                                            ui.h,
                                            [25., 65., 50., 8.],
                                        );
                                        let field_bottom = ui.h * 0.60;
                                        if let Some(actions) =
                                            identity::actions(row, field_bottom, ui.h)
                                        {
                                            ui.text(
                                                &ui.fit(draft, row.w, 0.7),
                                                ui.w / 2.,
                                                field_bottom,
                                                0.7,
                                                WHITE,
                                                Align::Center,
                                                fx,
                                            );
                                            if let Some(text) = ui_reborn::localized(
                                                &lang,
                                                "MessageCashConfirmCancel",
                                            ) {
                                                ui.text(
                                                    &text,
                                                    actions.center()[0],
                                                    actions.center()[1],
                                                    0.7,
                                                    WHITE,
                                                    Align::Center,
                                                    fx,
                                                );
                                                if let Some(origin) =
                                                    click.filter(|_| !popup && !quest_modal)
                                                {
                                                    if let Some(map) =
                                                        ui_reborn::ScreenMap::new(window)
                                                    {
                                                        if map.hits(actions.render_rect(), origin)
                                                            && map
                                                                .hits(actions.render_rect(), point)
                                                        {
                                                            name_input.cancel();
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            name_input.cancel();
                                        }
                                    }
                                }
                            }
                            Panel::Vip | Panel::Events => {
                                ui_vip::draw(
                                    &mut hits,
                                    &ui,
                                    sess,
                                    catalog.as_ref(),
                                    &vip_data,
                                    &vip_screen,
                                    p,
                                    controls.keyboard_focused(),
                                    fx,
                                    show_debug_hud,
                                    now,
                                );
                            }
                            Panel::Unlocks => ui_unlocks::draw_unlocks_page(
                                &ui,
                                &prog_tables,
                                sess.simulation().game().level,
                                fx,
                                page.start,
                                page.filter,
                            ),
                        }
                        if let Some(selection) = hits.clicked(
                            &mut row_press,
                            event,
                            click,
                            p,
                            mouse_position().into(),
                            [screen_width() as u32, screen_height() as u32],
                        ) {
                            match (p, selection) {
                                (Panel::Shop, Selection::Category(i)) => {
                                    shop_cat = i;
                                    shop_idx = 0;
                                    shop_scroll = 0;
                                    shop_detail = false;
                                    shop_confirm.cancel();
                                }
                                (Panel::Shop, Selection::Row(i)) => {
                                    let n_cat = shop
                                        .iter()
                                        .filter(|n| shop_category(n) == shop_cat)
                                        .count();
                                    shop_idx = i;
                                    shop_scroll = ui_shop::scroll_to_show(
                                        shop_scroll,
                                        i,
                                        n_cat,
                                        ui_shop::SHOP_PAGE,
                                    );
                                    shop_detail = false;
                                    shop_confirm.cancel();
                                }
                                (Panel::Shop, Selection::Info(i)) => {
                                    shop_idx = i;
                                    shop_detail = true;
                                    shop_confirm.cancel();
                                }
                                (Panel::Shop, Selection::Buy(i)) => {
                                    shop_idx = i;
                                    let name = shop
                                        .iter()
                                        .filter(|n| shop_category(n) == shop_cat)
                                        .nth(i)
                                        .cloned();
                                    if let Some(name) = name {
                                        confirm_shop_purchase(
                                            &trade_storage,
                                            &name,
                                            &lang,
                                            cat,
                                            sess,
                                            w,
                                            &prog_tables,
                                            &mut shop_confirm,
                                            &mut audio,
                                            &mut notice,
                                            &mut selected,
                                            &mut completion,
                                            place_cursor,
                                            get_time() as f32,
                                        );
                                    }
                                }
                                (Panel::Shop, Selection::TabUp) => {
                                    shop_cat = (shop_cat + 8) % 9;
                                    shop_idx = 0;
                                    shop_scroll = 0;
                                    shop_detail = false;
                                    shop_confirm.cancel();
                                }
                                (Panel::Shop, Selection::TabDown) => {
                                    shop_cat = (shop_cat + 1) % 9;
                                    shop_idx = 0;
                                    shop_scroll = 0;
                                    shop_detail = false;
                                    shop_confirm.cancel();
                                }
                                (Panel::Shop, Selection::Close) => {
                                    shop_detail = false;
                                    shop_confirm.cancel();
                                    close_panel(
                                        &mut panel,
                                        &mut panel_fade,
                                        &mut audio,
                                        "sfx_ui_back",
                                    );
                                }
                                (Panel::Shop, Selection::DetailClose) => shop_detail = false,
                                (Panel::Shop, Selection::Confirm) => {
                                    if let Some(name) =
                                        shop_confirm.pending().map(|p| p.name.clone())
                                    {
                                        confirm_shop_purchase(
                                            &trade_storage,
                                            &name,
                                            &lang,
                                            cat,
                                            sess,
                                            w,
                                            &prog_tables,
                                            &mut shop_confirm,
                                            &mut audio,
                                            &mut notice,
                                            &mut selected,
                                            &mut completion,
                                            place_cursor,
                                            get_time() as f32,
                                        );
                                    }
                                }
                                (Panel::Shop, Selection::Cancel) => {
                                    shop_confirm.cancel();
                                    shop_detail = false;
                                }
                                (Panel::Quests, Selection::Row(i)) => {
                                    quests.select(sess.simulation().quests(), i);
                                }
                                (Panel::Quests, Selection::QuestAccept)
                                | (Panel::Quests, Selection::QuestGuide) => {
                                    quest_panel_action(
                                        sess,
                                        &lang,
                                        &mut quests,
                                        &mut audio,
                                        &mut notice,
                                        &mut panel,
                                        &mut panel_fade,
                                        &mut panel_shown,
                                        &mut quest_flow,
                                        now,
                                        get_time() as f32,
                                    );
                                }
                                (Panel::Quests, Selection::Close) => {
                                    close_panel(
                                        &mut panel,
                                        &mut panel_fade,
                                        &mut audio,
                                        "sfx_ui_back",
                                    );
                                }
                                (Panel::Nursery, Selection::Row(i)) => nursery_sel = i,
                                (Panel::Nursery, Selection::NurseryDetail(i)) => {
                                    nursery_sel = i;
                                    nursery_detail = true;
                                    notice = nursery_detail_text(
                                        sess.simulation().nursery().slots(), i, &lang,
                                    )
                                    .map(|text| (text, get_time() as f32 + BANNER_SECONDS));
                                }
                                (Panel::Nursery, Selection::NurseryAction(i)) => {
                                    nursery_sel = i;
                                    nursery_detail |= nursery_activate(
                                        i, sess, cat, &lang, &mut audio, &mut notice,
                                        get_time() as f32,
                                    );
                                }
                                (Panel::Nursery, Selection::DetailClose) => nursery_detail = false,
                                (Panel::Nursery, Selection::Close) => {
                                    nursery_detail = false;
                                    close_panel(
                                        &mut panel,
                                        &mut panel_fade,
                                        &mut audio,
                                        "sfx_ui_back",
                                    );
                                }
                                (Panel::Collections, Selection::InventoryTab) => {
                                    collections.select_tab(CollectionsTab::Inventory);
                                }
                                (Panel::Collections, Selection::CollectionsTab) => {
                                    collections.select_tab(CollectionsTab::Collections);
                                }
                                (Panel::Collections, Selection::Close) => {
                                    close_panel(
                                        &mut panel,
                                        &mut panel_fade,
                                        &mut audio,
                                        "sfx_ui_back",
                                    );
                                }
                                (Panel::Collections, Selection::Row(i)) => {
                                    if collections.tab() == CollectionsTab::Inventory {
                                        inventory.select(&stock_rows, i);
                                    } else {
                                        collections.select_row(i);
                                    }
                                }
                                (Panel::Vip | Panel::Events, selection) => {
                                    ui_vip::on_click(
                                        &mut vip_screen,
                                        &vip_data,
                                        &lang,
                                        catalog.as_ref(),
                                        &save_path,
                                        &save_tx,
                                        p,
                                        selection,
                                        &mut panel,
                                        &mut panel_fade,
                                        now,
                                    );
                                }
                                (Panel::Help, Selection::MenuAction(fiche)) => {
                                    menu_state.focus_lost();
                                    menu_action(
                                        fiche as u16,
                                        &mut panel,
                                        &mut panel_fade,
                                        &mut audio,
                                        &mut reading,
                                        &cache,
                                        &lang,
                                        &menu,
                                        &mut notice,
                                        get_time() as f32,
                                    );
                                }
                                (Panel::Collections, Selection::Place(i)) => {
                                    if let Some(entry) = inventory.select(&stock_rows, i) {
                                        place_inventory_item(
                                            &lang,
                                            &entry.name,
                                            cat,
                                            sess,
                                            w,
                                            &mut audio,
                                            &mut notice,
                                            &mut selected,
                                            &mut completion,
                                            place_cursor,
                                            get_time() as f32,
                                        );
                                        stock_rows = inventory_rows(sess, cat, &mut inventory);
                                    }
                                }
                                _ => {}
                            }
                            // C24 : `ui_menu::activate` joue les sons décodés de P=12.
                            let select_sound = if p == Panel::Help
                                || matches!(selection, Selection::Buy(_) | Selection::Confirm)
                            {
                                None
                            } else if matches!(selection, Selection::Close) {
                                Some("sfx_ui_back")
                            } else {
                                Some("sfx_ui_select")
                            };
                            if let (Some(sound), Some(a)) = (select_sound, audio.as_mut()) {
                                a.play_label(sound, 0.6);
                            }
                        }
                    }
                    if let Some(item) = completion.front() {
                        ui_completion::draw_completion(&ui, sess, item, Effect::VISIBLE);
                    }
                    // C14 : popups de quête et dialogues guidés (au-dessus
                    // des panneaux, sous le HUD persistant).
                    if let Some(flow) = quest_flow
                        .clone()
                        .filter(|_| !popup && completion.is_empty())
                    {
                        let mut qhits = Rows::new(action.is_none() && completion.is_empty());
                        ui_quests::draw_flow(
                            &mut qhits,
                            &ui,
                            sess,
                            &flow,
                            Effect::VISIBLE,
                            show_debug_hud,
                        );
                        if let Some(selection) = qhits.clicked(
                            &mut row_press,
                            event,
                            click,
                            Panel::Quests,
                            mouse_position().into(),
                            [screen_width() as u32, screen_height() as u32],
                        ) {
                            if let Some(input) = ui_quests::flow_click(&flow, selection) {
                                apply_quest_flow_input(
                                    sess,
                                    &mut audio,
                                    &mut selected,
                                    &mut quest_flow,
                                    &mut quests,
                                    &flow,
                                    input,
                                );
                            }
                        }
                    }
                    // Pointer callbacks can change the selection after world composition.
                    if selected
                        != target
                            .as_ref()
                            .and_then(|t| t.resolve(&sess.simulation().game().objects))
                    {
                        target = selected.and_then(|i| {
                            world::Target::select(&sess.simulation().game().objects, i, true)
                        });
                    }
                    let modal = popup || !completion.is_empty()
                        || quest_modal || quest_flow.is_some()
                        || arcade_open || tutorial.is_active()
                        || shop_confirm.pending().is_some()
                        || (panel == Some(Panel::Vip) && vip_screen.iap_pack.is_some());
                    if modal || panel.is_some() {
                        sale.cancel();
                    }
                    if let Some(armed) = sale.pending() {
                        Banner::Notice(&sale_prompt(&lang, armed.refund)).draw(&ui);
                    } else if let Some(banner) = visible_banner(
                        notice.as_ref(), save_flash, get_time() as f32, modal,
                    ) {
                        banner.draw(&ui);
                    }
                    if show_debug_hud {
                        let info = format!(
                            "[F2] panel={:?} sel={:?} shop={} cat={} curseur=({},{})",
                            panel,
                            selected,
                            shop.len(),
                            shop_cat,
                            place_cursor.0,
                            place_cursor.1
                        );
                        ui.rectangle(
                            Rect::new(145., ui.h - 45., ui.w - 290., 21.),
                            Color::from_rgba(0, 0, 0, 175),
                        );
                        ui.text(
                            &ui.fit(&info, ui.w - 305., 0.55),
                            152.0,
                            ui.h - 29.,
                            0.55,
                            Color::from_rgba(200, 220, 240, 255),
                            Align::Left,
                            Effect::VISIBLE,
                        );
                    }
                }
                // ---- Mini-game overlay screen (M) — C13 UI Reborn
                if arcade_open && !quest_modal && !popup && completion.is_empty() {
                    if let (Some(f), Some((view, _))) = (
                        ui_font.as_ref(),
                        hud_viewport(screen_width(), screen_height()),
                    ) {
                        let ui = Ui {
                            atlases: &atlases,
                            skin: &skin,
                            font: f,
                            view,
                            lang: &lang,
                            w: 938.0,
                            h: 522.0,
                        };
                        let fx = Effect::VISIBLE;
                        let mut hits = Rows::new(action.is_none() && completion.is_empty());
                        {
                            if let Some(res) = arcade_last.as_ref() {
                                ui_minigames::draw_result(
                                    &mut hits,
                                    &ui,
                                    res,
                                    arcade_result_sel,
                                    arcade_result_focus,
                                    fx,
                                    show_debug_hud,
                                );
                            } else if let Some(run) = sess.run() {
                                let paused = run.state == RunState::Paused;
                                ui_minigames::draw_play(
                                    &mut hits,
                                    &ui,
                                    run,
                                    paused && arcade_pause_focus,
                                    fx,
                                    show_debug_hud,
                                );
                                if paused {
                                    ui_minigames::draw_pause(
                                        &mut hits,
                                        &ui,
                                        arcade_pause_sel,
                                        arcade_pause_focus,
                                        fx,
                                    );
                                }
                            } else {
                                ui_minigames::draw_menu(
                                    &mut hits,
                                    &ui,
                                    sess,
                                    unlock_rules.as_ref(),
                                    arcade_sel,
                                    arcade_focus,
                                    fx,
                                    show_debug_hud,
                                );
                            }
                        }
                        if let Some(selection) = hits.clicked(
                            &mut row_press,
                            event,
                            click,
                            Panel::Help,
                            mouse_position().into(),
                            [screen_width() as u32, screen_height() as u32],
                        ) {
                            match selection {
                                Selection::MinigameCard(i) => {
                                    arcade_sel = i.min(ui_minigames::GAMES.len() - 1);
                                    arcade_focus = false;
                                }
                                Selection::MinigamePractice(i) => {
                                    if let Some(game) = ui_minigames::practice_card(i, &mut arcade_sel) {
                                        arcade_focus = !start_minigame_practice(
                                            sess,
                                            unlock_rules.as_ref(),
                                            game,
                                            &mut audio,
                                            now,
                                        );
                                    }
                                }
                                Selection::MinigamePlay(_) => {
                                    // Coût non décodé (PC-20) : aucune partie payante.
                                }
                                Selection::MinigameClose => {
                                    arcade_open = false;
                                    arcade_focus = false;
                                    if let Some(a) = audio.as_mut() {
                                        a.play_label("sfx_ui_close", 0.6);
                                    }
                                }
                                Selection::MinigamePause => {
                                    if let Err(e) = sess.play(game::Input::Pause) {
                                        event!(2, "minigame pause: {e:?}");
                                    }
                                    arcade_pause_sel = 0;
                                    arcade_pause_focus = false;
                                }
                                Selection::MinigameField => {
                                    minigame_board_click(
                                        sess,
                                        &mut audio,
                                        &mut kungfu_punch_turn,
                                        now,
                                    );
                                }
                                Selection::MinigameResume => {
                                    if let Err(e) = sess.play(game::Input::Resume) {
                                        event!(2, "minigame pause: {e:?}");
                                    }
                                    arcade_pause_focus = false;
                                }
                                Selection::MinigameQuit => {
                                    abort_minigame_run(sess, &mut audio, now);
                                    arcade_pause_sel = 0;
                                    arcade_pause_focus = false;
                                }
                                Selection::MinigameReplay => {
                                    let game = arcade_last.as_ref().map(|r| r.game);
                                    if let Some(game) = game {
                                        if start_minigame_practice(
                                            sess,
                                            unlock_rules.as_ref(),
                                            game,
                                            &mut audio,
                                            now,
                                        ) {
                                            arcade_last = None;
                                            arcade_result_focus = false;
                                        }
                                    }
                                }
                                Selection::MinigameMenu => {
                                    arcade_last = None;
                                    arcade_result_focus = false;
                                    if let Some(a) = audio.as_mut() {
                                        a.gameplay_transition(GameplayTransition::KungFuExit, now);
                                        a.stop_sid_dive(300, now);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                if completion.is_empty() && !arcade_open {
                    if panel == Some(Panel::Options) {
                        for id in ["minus", "mute", "plus"] {
                            controls.enable(id, audio.is_some());
                        }
                    } else if panel == Some(Panel::Shop) {
                        let item = shop
                            .iter()
                            .filter(|n| shop_category(n) == shop_cat)
                            .nth(shop_idx);
                        controls.enable(
                            "confirm",
                            item.is_some_and(|name| {
                                shop_unlock_refusal(&prog_tables, name, cur_level).is_none()
                                    && item_cost(sess.simulation(), name).is_some_and(
                                        |(slot, amount)| {
                                            sess.simulation()
                                                .balance(slot)
                                                .is_some_and(|b| b >= amount)
                                        },
                                    )
                            }),
                        );
                    }
                    let alpha = if panel.is_some() {
                        panel_fade.effect().alpha
                    } else {
                        1.
                    };
                    if !matches!(
                        panel_shown,
                        Some(
                            Panel::Shop
                                | Panel::Collections
                                | Panel::Quests
                                | Panel::Nursery
                                | Panel::Vip
                                | Panel::Events
                                | Panel::Help
                        )
                    ) && quest_flow.is_none()
                    {
                        controls.draw(&skin, ui_font.as_ref(), &atlases, &lang, alpha);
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
                if viewer_input && is_key_pressed(KeyCode::F) {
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
            if viewer_input && is_key_pressed(KeyCode::F) {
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
            if viewer_input && is_key_pressed(KeyCode::F) {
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
        if overlay_input && community.active() && completion.is_empty() && quest_flow.is_none() {
            community.draw(&lang);
        }
        if started
            && mode == 2
            && completion.is_empty()
            && quest_flow.is_none()
            && panel_shown.is_none()
            && !arcade_open
        {
            if overlay_input {
                tutorial.handle_input();
            }
            tutorial.draw(&lang, &atlases, ui_font.as_ref());
        }
        let diag_game = game_session.as_ref().map(|s| s.simulation().game());
        if monitor.frame(diag_game, selected, zoom, offset) {
            break;
        }
        next_frame().await;
    }
    Ok(())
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
    fn missing_notice_keeps_caller_and_reports_failure() {
        let cache = Path::new("/dev/null");
        let mut menu = menu::Menu::new(cache);
        menu.topics.push(("A".into(), "B".into()));
        let mut lang = HashMap::from([("MessageQuestionMark".into(), "Q".into())]);
        let mut reading = Reading::default();
        assert!(reading.open(Page::Guide, cache, &lang, &menu));
        for (page, key) in [
            (Page::Notice, "notice.content.notice"),
            (Page::Disclaimer, "MessageDisclaimer_Text3"),
        ] {
            let mut notice = None;
            reading.open_from_reader(page, cache, &lang, &menu, &mut notice, 0.);
            assert_eq!(notice, Some(("Q".into(), BANNER_SECONDS)));
            assert_eq!(reading.reader.current(), Some(Page::Guide));
            assert_eq!(reading.body, "B");
            lang.insert(key.into(), "C".into());
            assert!(reading.open(page, cache, &lang, &menu));
            assert_eq!(reading.body, "C");
            assert!(reading.reader.back());
            assert_eq!(reading.reader.current(), Some(Page::Guide));
            assert!(reading.open(Page::Guide, cache, &lang, &menu));
        }
    }

    #[test]
    fn banner_priority_deadline_and_modal() {
        let notice = ("Z".into(), BANNER_SECONDS);
        let saved = Some((true, BANNER_SECONDS));
        let failed = Some((false, BANNER_SECONDS));
        assert_eq!(visible_banner(None, saved, 0., false), Some(Banner::Saved));
        assert_eq!(
            visible_banner(Some(&notice), saved, 0., false),
            Some(Banner::Notice("Z"))
        );
        assert_eq!(
            visible_banner(Some(&notice), failed, 0., false),
            Some(Banner::SaveFailed)
        );
        for save in [None, saved, failed] {
            assert_eq!(visible_banner(Some(&notice), save, 0., true), None);
            assert_eq!(
                visible_banner(Some(&notice), save, BANNER_SECONDS, false),
                None
            );
        }
    }

    #[test]
    fn banner_localized_without_markers_or_truncation() {
        let long = "W".repeat(300);
        let mut lang = HashMap::from([
            ("MainOKLabel".into(), long.clone()),
            ("MessageQuestionMark".into(), "Q".into()),
        ]);
        assert_eq!(banner_label(&lang, "MessageQuestionMark"), "Q");
        let text = banner_label(&lang, "MainOKLabel");
        assert_eq!(text, long);
        let width = text.len() as f32 * 12.;
        assert!(width * fit_scale(width, 200.) <= 200.);
        for invalid in ["[X]", "MainOKLabel", "%s", " "] {
            lang.insert("MainOKLabel".into(), invalid.into());
            assert_eq!(banner_label(&lang, "MainOKLabel"), "Q");
        }
    }

    #[test]
    fn recovery_empty_partial_ready_and_input() {
        assert!(needs_recovery(0));
        assert!(!needs_recovery(1));
        assert!(!needs_recovery(2));
        assert_eq!(
            recovery_labels(Path::new("/dev/null"), true),
            ["?", "?", "?"]
        );
        let buttons = recovery_buttons(320., 180.);
        assert!(!buttons[0].overlaps(&buttons[1]));
        assert_eq!(recovery_action(false, false, None, buttons), None);
        assert_eq!(
            recovery_action(false, true, None, buttons),
            Some(Recovery::Retry)
        );
        assert_eq!(
            recovery_action(true, true, None, buttons),
            Some(Recovery::Exit)
        );
        for (r, action) in buttons.into_iter().zip([Recovery::Retry, Recovery::Exit]) {
            assert_eq!(
                recovery_action(false, false, Some(r.center()), buttons),
                Some(action)
            );
            let width = "W".repeat(200).len() as f32 * 32.;
            let scale = fit_scale(width, r.w * 0.7);
            assert!(scale > 0. && width * scale <= r.w * 0.7);
        }
    }

    #[test]
    fn offline_menu_actions_and_back() {
        let cache = Path::new("/dev/null");
        let mut menu = menu::Menu::new(cache);
        menu.topics.push(("A".into(), "B".into()));
        let mut lang = HashMap::from([
            ("MainNoInternetConnection".into(), "X".into()),
            ("MessageItemIsLocked".into(), "Y".into()),
        ]);
        for fiche in [3, 10, 11, 6, 12, 13, 4] {
            let mut panel = Some(Panel::Help);
            let mut fade = Fade {
                open: true,
                ..Fade::default()
            };
            let mut reading = Reading::default();
            let mut notice = None;
            let sound = menu_action(
                fiche,
                &mut panel,
                &mut fade,
                &mut None,
                &mut reading,
                cache,
                &lang,
                &menu,
                &mut notice,
                1.,
            );
            if fiche != 4 {
                assert_eq!(sound, Some("sfx_ui_denied"));
                assert_eq!(panel, Some(Panel::Help));
                let expected = if matches!(fiche, 3 | 10) { "Y" } else { "X" };
                assert_eq!(notice, Some((expected.into(), 3.5)));
                assert!(reading.reader.current().is_none());
                continue;
            }
            assert_eq!(sound, Some("sfx_ui_select"));
            assert_eq!(reading.body, "B");
            assert_eq!(panel, Some(Panel::Guide));
            lang.insert("Android_IAPL_GameloftPolicy_Pub".into(), "C".into());
            assert_eq!(
                menu_action(
                    11,
                    &mut panel,
                    &mut fade,
                    &mut None,
                    &mut reading,
                    cache,
                    &lang,
                    &menu,
                    &mut notice,
                    1.
                ),
                None
            );
            assert!(reading.reader.back());
            assert_eq!(reading.reader.current(), None);
            fade.elapsed_ms = Transition::PANEL.duration_ms;
            assert!(ui_menu::back(&mut panel, &mut fade, &mut None));
            assert_eq!(panel, Some(Panel::Help));
            assert_eq!(ui_menu::BACK_SOUND, "sfx_ui_back");
        }
    }

    #[test]
    fn menu_back_close_and_exit() {
        let mut panel = Some(Panel::Help);
        let mut fade = Fade {
            open: true,
            ..Fade::default()
        };
        let mut audio = None;
        ui_menu::activate(2, &mut panel, &mut fade, &mut audio);
        assert_eq!(panel, Some(Panel::Options));
        assert!(!ui_menu::back(&mut panel, &mut fade, &mut audio));
        fade.elapsed_ms = Transition::PANEL.duration_ms;
        assert!(ui_menu::back(&mut panel, &mut fade, &mut audio));
        assert_eq!(panel, Some(Panel::Help));
        let mut exit = ui_menu::ExitRequest::default();
        ui_menu::activate(0, &mut panel, &mut fade, &mut audio);
        assert_eq!(panel, None);
        assert!(!exit.take());
        assert_eq!(exit.request(), MenuOutcome::ExitClient);
        assert!(exit.take());
        assert!(!exit.take());
    }
    #[test]
    fn keyboard_name_requires_confirmed_limit() {
        let mut input = NameInput::default();
        input.edit("é".into());
        assert_eq!(input.submit(None), None);
        input.cancel();
        assert!(input.draft.is_none());
        input.edit("é".into());
        assert_eq!(input.submit(Some(2)).as_deref(), Some("é"));
        assert!(input.editor.confirm().is_none());
    }
    #[test]
    fn modal_capture_and_back_do_not_leak() {
        let mut nav = layers(Some(Panel::Shop), true, true, true, true, true);
        for layer in [
            Window::Popup,
            Window::Quest,
            Window::Arcade,
            Window::Panel(Panel::Shop),
        ] {
            assert_eq!(nav.wheel(), Some(layer));
            assert_eq!(nav.world_click(Some(0), |_| true), WorldClick::Nothing);
            assert_eq!(nav.back(), Back::Window(layer));
        }
        let mut shop = layers(Some(Panel::Shop), false, false, false, true, true);
        assert_eq!(shop.back(), Back::Detail(Detail::Confirm));
        assert_eq!(shop.back(), Back::Detail(Detail::Sheet));
        let mut g = Gesture::default();
        let point = [1., 1.];
        g.read(shop.top(), PointerEvent::Down { pointer: 0, point }, 1.);
        assert!(g
            .read(None, PointerEvent::Up { pointer: 0, point }, 1.)
            .is_none());
    }
    #[test]
    fn collection_and_achievement_share_one_credit() {
        let mut q = CompletionQueue::new();
        let rewards = [reborn_core::collections::CollectionReward {
            collection: "a".into(),
            collection_id: 1,
            coins: 7,
            acorns: 3,
            holiday_tokens: 0,
            bonus: None,
        }];
        assert_eq!(q.on_rewards(&rewards), 1);
        assert!(q.notify(Completion::Achievement("b".into())));
        assert_eq!(q.on_rewards(&rewards), 0);
        assert_eq!(q.share_target(), Some("a"));
        assert!(q.back());
        assert_eq!(q.acknowledge(), Some(Completion::Achievement("b".into())));
        assert!(q.is_empty());
        assert_eq!(q.totals(), (7, 3));
    }
    #[test]
    fn camera_change_and_collection_release() {
        let mut game = Game::new(&Village {
            bounds: [0, 0, 10, 10],
            plots: vec![],
            objects: vec![],
        });
        game.tick(5000);
        let mut o = reborn_core::PlacedObject::new("x", 1, 2);
        o.next_ready_ms = game.now_ms;
        game.objects.push(o);
        let target = world::Target::select(&game.objects, 0, true).unwrap();
        let list = world::bubbles(&game, 1., |_, _| Some([20., 50.]));
        let moved = world::bubbles(&game, 1., |_, _| Some([70., 50.]));
        let mut input = world::BubbleInput::default();
        let point = [20., 24.];
        let down = PointerEvent::Down { pointer: 0, point };
        let up = PointerEvent::Up { pointer: 0, point };
        assert_eq!(input.read(down, &game, &list), PointerOutcome::Captured(0));
        assert_eq!(input.read(up, &game, &moved), PointerOutcome::Cancelled);
        input.read(down, &game, &list);
        assert_eq!(input.read(up, &game, &list), PointerOutcome::Activate(0));
        assert_eq!(input.read(up, &game, &list), PointerOutcome::Ignored);
        game.objects[0].x += 1;
        assert_eq!(target.resolve(&game.objects), None);
    }
    #[test]
    fn progress_filters_reset_and_bound_both_pages() {
        let tables = progression_fixture();
        let lang = HashMap::new();
        let achievements = AchievementLog::from_table(&achievement_table()).unwrap();
        let count =
            |filter| ui_achievements::achievement_rows(&achievements, &lang, 1, filter).len();
        assert_eq!(count(None), count(Some(true)) + count(Some(false)));
        let tiers = ui_unlocks::unlock_tier_lines(&tables, 3, &lang);
        assert!(tiers.iter().any(|(_, open, _)| *open));
        assert!(tiers.iter().any(|(_, open, _)| !*open));
        for _panel in [Panel::Achievements, Panel::Unlocks] {
            let mut page = ProgressPage::default();
            for filter in [Some(true), Some(false), None] {
                page.scroll(3, 10);
                assert_eq!(page.start, 2);
                page.cycle();
                assert_eq!((page.filter, page.start), (filter, 0));
                page.scroll(0, 1);
                assert_eq!(page.start, 0);
            }
        }
    }
    #[test]
    fn shop_price_distinguishes_unavailable_from_free() {
        assert_eq!(shop_price_label(None, Some(42), false), "42");
        assert_eq!(shop_price_label(None, None, false), "");
        assert_eq!(shop_price_label(Some(0), Some(42), false), "0");
        assert_eq!(shop_price_label(Some(31), Some(42), true), "31");
        assert_eq!(shop_price_label(Some(31), Some(42), false), "31");
        assert_eq!(shop_price_label(Some(35_000), Some(42), false), "35,000");
        assert_eq!(shop_price_label(None, Some(2_000), false), "2,000");
    }

    #[test]
    fn shop_categories_follow_table_keys_and_name_prefixes() {
        let mut lang = HashMap::new();
        lang.insert(
            "Mainstore_category_animals".to_string(),
            "Animaux".to_string(),
        );
        let labels = shop_category_labels(&lang);
        assert_eq!(labels.len(), 9);
        assert_eq!(labels[0], "Decorations");
        assert_eq!(labels[3], "Animaux");
        assert_eq!(labels[8], "VIP");
        assert_eq!(shop_category("ani_aardvark2"), 3);
        assert_eq!(shop_category("deco_penguin"), 0);
        assert_eq!(shop_category("env_rock1"), 0);
        assert_eq!(shop_category("fun_stonedrawingwall"), 4);
        assert_eq!(shop_category("hab_ice"), 6);
        assert_eq!(shop_category("spe_pp_snowman"), 1);
        assert_eq!(shop_category("dino_tree_shrub_006"), 7);
        assert_eq!(shop_category("deco_vip_gift"), 8);
    }

    #[test]
    fn fit_text_truncates_to_panel_width() {
        let width = |s: &str| s.chars().count() as f32 * 10.0;
        assert_eq!(fit_text("abc", 100.0, 1.0, &width), "abc");
        let cut = fit_text("abcdefghij", 60.0, 1.0, &width);
        assert!(cut.ends_with("..."));
        assert!(width(&cut) <= 60.0);
        assert_eq!(fit_text("abc", 10.0, 1.0, &width), "");
        assert_eq!(fit_text("abc", 30.0, 1.0, &width), "abc");
        assert_eq!(fit_text("abcdefgh", 40.0, 1.0, &width), "a...");
    }

    fn synthetic_resident_header() -> BspriteHeader {
        use reborn_formats::bsprite::{AFrame, Anim, Frame};
        let frame = Frame {
            first_fmodule: 0,
            fmodule_count: 0,
            rect_count: 0,
            bounds: None,
            collision: None,
        };
        let step = AFrame {
            frame: 0,
            time: 3,
            x: 1,
            y: 0,
            flags: 0,
        };
        BspriteHeader {
            flags: 0,
            modules: vec![],
            fmodules: vec![],
            rects: vec![],
            frames: vec![frame, frame],
            aframes: vec![
                step,
                AFrame {
                    frame: 1,
                    x: 4,
                    flags: 1,
                    ..step
                },
                AFrame { time: 0, ..step },
            ],
            anims: (0..3)
                .map(|first_aframe| Anim {
                    first_aframe,
                    aframe_count: 1,
                })
                .collect(),
            width: 1,
            height: 1,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        }
    }

    #[test]
    fn ani05_releasing_a_nest_without_a_matching_addition_never_plays() {
        let mut clocks = VillageClocks::default();
        let mut slot = NurserySlot::empty();
        slot.species = "cub".into();
        slot.state = 2;
        let mut arrival = NurseryArrival::default();
        assert!(!arrival.update(Some((0, &slot)), &mut clocks, |_| unreachable!()));
        slot.state = 1;
        clocks.sync(&[reborn_core::PlacedObject::new("other", 1, 1)], 20, false);
        assert!(!arrival.update(Some((0, &slot)), &mut clocks, |_| unreachable!()));
        clocks.sync(&[reborn_core::PlacedObject::new("cub", 1, 1)], 40, false);
        assert!(!arrival.update(Some((0, &slot)), &mut clocks, |_| unreachable!()));
    }

    #[test]
    fn ani05_arrival_finishes_once_or_is_interrupted_without_replay() {
        let header = synthetic_resident_header();
        let tick = u64::from(WORLD_TICK_MS);
        for interrupt in [false, true] {
            let mut game = Game::new(&Village {
                bounds: [0, 0, 10, 10],
                plots: vec![],
                objects: vec![],
            });
            game.objects
                .push(reborn_core::PlacedObject::new("cub", 1, 1));
            let mut slot = NurserySlot::empty();
            slot.species = "cub".into();
            slot.state = 2;
            let mut clocks = VillageClocks::default();
            let mut arrival = NurseryArrival::default();
            clocks.sync(&game.objects, 0, false);
            assert!(!arrival.update(Some((0, &slot)), &mut clocks, |_| unreachable!()));
            slot = NurserySlot::empty();
            slot.state = 1;
            game.objects
                .push(reborn_core::PlacedObject::new("cub", 2, 1));
            clocks.sync(&game.objects, tick, false);
            let nest = Some((0, &slot));
            assert!(!arrival.update(nest, &mut clocks, |i| {
                assert_eq!(i, 1);
                Some((1, &header))
            }));
            clocks.sync(&game.objects, 2 * tick, false);
            let player = &clocks.tracks[1].1;
            assert_eq!(player.sample(0), (1, tick, 1));
            let timeline = reborn_core::anim::Timeline::new(
                header.anims[1],
                &header.aframes,
                2,
                WORLD_TICK_MS,
            )
            .unwrap();
            let pose = timeline.sample(player.elapsed, 1);
            assert_eq!(pose.frame, Some(1));
            assert_eq!(pose.placement([0.; 2], [1.; 2], 1., 0), ([4., 0.], 1));
            let detail = if interrupt { None } else { nest };
            assert!(!arrival.update(detail, &mut clocks, |_| unreachable!()));
            assert_eq!(clocks.tracks[1].1.action.is_none(), interrupt);
            clocks.sync(&game.objects, 4 * tick, false);
            assert_eq!(
                arrival.update(nest, &mut clocks, |_| unreachable!()),
                !interrupt
            );
            assert!(!arrival.update(nest, &mut clocks, |_| unreachable!()));
            assert_eq!(clocks.tracks[1].1.sample(0).2, 0);
            let restored = Game::from_save(&game.to_save(None));
            assert_eq!(restored.objects.len(), 2);
            let mut fresh = VillageClocks::default();
            fresh.sync(&restored.objects, 10 * tick, false);
            assert!(!NurseryArrival::default().update(nest, &mut fresh, |_| unreachable!()));
            assert_eq!(fresh.tracks[1].1.sample(0), (0, 0, 0));
        }
    }

    #[test]
    fn resident_actions_interrupt_ignore_unknown_and_resume_idle() {
        let header = synthetic_resident_header();
        let mut player = ResidentPlayback::default();
        let tick = u64::from(WORLD_TICK_MS);
        player.advance(tick);
        player.start(Some(1), &header);
        player.advance(tick);
        for unknown in [None, Some(99), Some(2)] {
            player.start(unknown, &header);
            assert_eq!(player.sample(0), (1, tick, 1));
        }
        let (index, elapsed, plays) = player.sample(0);
        let timeline = reborn_core::anim::Timeline::new(
            header.anims[index],
            &header.aframes,
            2,
            WORLD_TICK_MS,
        )
        .unwrap();
        let pose = timeline.sample(elapsed, plays);
        assert_eq!((pose.frame, pose.finished), (Some(1), false));
        assert_eq!(pose.placement([0.; 2], [1.; 2], 1., 0), ([4., 0.], 1));
        player.start(Some(0), &header);
        assert_eq!(player.sample(0), (0, 0, 1));
        player.advance(3 * tick);
        assert_eq!(player.sample(0), (0, 0, 0));
        player.start(Some(1), &header);
        player.advance(4 * tick);
        assert_eq!(player.sample(0), (0, tick, 0));
        assert!(timeline.sample(3 * tick, 1).finished);
    }

    #[test]
    fn resident_turn_pause_and_resume_keep_habitat_fixed() {
        use reborn_formats::bsprite::{AFrame, Anim, FModule, Frame, Module};

        // The turning pose changes only the facing. A separate stationary
        // sequence represents the habitat, with the same synthetic footprint.
        let header = BspriteHeader {
            flags: 0,
            modules: vec![Module::Image {
                x: 0,
                y: 0,
                w: 4,
                h: 6,
            }],
            fmodules: vec![FModule {
                module: 0,
                x: -2,
                y: -6,
                flags: 0,
            }],
            rects: vec![],
            frames: vec![Frame {
                first_fmodule: 0,
                fmodule_count: 1,
                rect_count: 0,
                bounds: None,
                collision: None,
            }],
            aframes: [(0, 0), (2, 0), (2, 1), (0, 1)]
                .into_iter()
                .map(|(x, flags)| AFrame {
                    frame: 0,
                    x,
                    y: 0,
                    time: 1,
                    flags,
                })
                .collect(),
            anims: vec![
                Anim {
                    first_aframe: 0,
                    aframe_count: 4,
                },
                Anim {
                    first_aframe: 0,
                    aframe_count: 1,
                },
            ],
            width: 4,
            height: 6,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        };
        let atlas = RenderAtlas {
            id: 0,
            header: &header,
        };
        let view = screen_view(128., 128.).unwrap();
        let objects = [
            reborn_core::PlacedObject::new("resident", 1, 1),
            reborn_core::PlacedObject::new("habitat", 2, 1),
        ];
        let tick = u64::from(WORLD_TICK_MS);
        let timeline =
            reborn_core::anim::Timeline::new(header.anims[0], &header.aframes, 1, WORLD_TICK_MS)
                .unwrap();
        let mut clocks = VillageClocks::default();
        for (now, paused, age, rank, dx, flags) in [
            (0, false, 0, 0, 0., 0),
            (1, false, 1, 1, 2., 0),
            (2, true, 2, 2, 2., 1),
            (50, true, 2, 2, 2., 1),
            (90, false, 2, 2, 2., 1),
            (91, false, 3, 3, 0., 1),
            (92, false, 4, 0, 0., 0),
        ] {
            clocks.sync(&objects, now * tick, paused);
            let player = &clocks.tracks[0].1;
            assert_eq!(player.sample(0), (0, age * tick, 0));
            assert_eq!(timeline.sample(player.elapsed, 0).rank, rank);
            for zoom in [0.5, 1., 2.] {
                let pivot = [32., 40.];
                let mut actor = player.item(atlas, 0, pivot, zoom);
                actor.depth = 1;
                let home = clocks.tracks[1].1.item(atlas, 1, [80., 64.], zoom);
                assert_eq!((actor.origin, actor.flags, home.flags), (pivot, 0, 0));
                let draws = compose(view, &[home, actor]);
                assert_eq!(draws.len(), 2);
                assert_eq!((draws[0].flags, draws[1].flags), (0, flags));
                let foot = |draw: &RenderDraw| {
                    let rect = &draw.destination;
                    [
                        rect.origin[0] + rect.size[0] / 2.,
                        rect.origin[1] + rect.size[1],
                    ]
                };
                assert_eq!(foot(&draws[0]), [80., 64.]);
                assert_eq!(foot(&draws[1]), [32. + dx * zoom, 40.]);
            }
        }
    }

    #[test]
    fn resident_phases_survive_camera_pause_and_removal() {
        use reborn_core::{anim::Timeline, PlacedObject};
        use reborn_formats::bsprite::{AFrame, Anim};
        let steps = [
            AFrame {
                frame: 0,
                time: 4,
                x: 0,
                y: 0,
                flags: 0,
            },
            AFrame {
                frame: 1,
                time: 4,
                x: 2,
                y: -1,
                flags: 1,
            },
        ];
        let timeline = Timeline::new(
            Anim {
                first_aframe: 0,
                aframe_count: 2,
            },
            &steps,
            2,
            1,
        )
        .unwrap();
        let mut objects = vec![PlacedObject::new("same", 1, 1)];
        let mut clocks = VillageClocks::default();
        clocks.sync(&objects, 100, false);
        objects.push(PlacedObject::new("same", 2, 1));
        clocks.sync(&objects, 105, false);
        assert_eq!((clocks.elapsed(0), clocks.elapsed(1)), (5, 0));
        clocks.sync(&objects, 109, true);
        let pose = timeline.sample(clocks.elapsed(1), 0);
        assert_eq!((pose.frame, pose.finished), (Some(1), false));
        assert_eq!(pose.placement([0.; 2], [1.; 2], 1., 0), ([2., -1.], 1));
        objects.remove(0);
        clocks.sync(&objects, 300, false);
        assert_eq!(clocks.elapsed(0), 4);
        let moved = timeline.sample(clocks.elapsed(0), 0);
        assert_eq!(moved.placement([8.; 2], [2.; 2], 1., 0), ([12., 6.], 1));
        clocks.sync(&objects, 304, false);
        assert_eq!(timeline.sample(clocks.elapsed(0), 0).rank, 0);
        clocks.sync(&[], 305, false);
        clocks.sync(&objects, 306, false);
        assert_eq!(clocks.elapsed(0), 0);
    }

    #[test]
    fn overlapping_anchors_pick_the_last_drawn_in_both_orders() {
        use reborn_core::PlacedObject;
        let iso = |x, y| ((x - y) as f32, (x + y) as f32);
        for (x, y) in [(2, 1), (2, 2), (1, 2)] {
            let mut objects = [PlacedObject::new("a", 1, 2), PlacedObject::new("b", x, y)];
            for _ in 0..2 {
                let order = village_order(&objects);
                let hit = front_object_hit(&objects, iso, -1., 3., 3.).unwrap();
                assert_eq!(hit, order[1]);
                assert_eq!(objects[hit].name, "b");
                objects.reverse();
            }
        }
    }

    #[test]
    fn empty_ground_click_has_no_effect() {
        // PC-06 : clic sur sol vide = aucun achat implicite, aucune collecte,
        // aucun déplacement du curseur de placement.
        let objects = vec![reborn_core::PlacedObject::new("ani_beaver", 3, 4)];
        let iso = |x: i32, y: i32| (x as f32 * 10.0, y as f32 * 10.0);
        assert_eq!(
            front_object_hit(&objects, iso, 300.0, 300.0, WORLD_CLICK_RADIUS),
            None
        );
        assert_eq!(world_click(None, |_| true), WorldClick::Nothing);
        // Un clic sur l'objet reste cible (collecte si pret, sinon selection).
        assert_eq!(
            front_object_hit(&objects, iso, 31.0, 42.0, WORLD_CLICK_RADIUS),
            Some(0)
        );
        assert_eq!(world_click(Some(0), |_| true), WorldClick::Collect(0));
        assert_eq!(world_click(Some(0), |_| false), WorldClick::Select(0));
        // Aucun objet : le clic ne cible rien, meme avec un rayon large.
        assert_eq!(front_object_hit(&[], iso, 0.0, 0.0, 100.0), None);
    }

    #[test]
    fn lang_format_substitutes_tokens_and_masks_missing_values() {
        // PC-08 : `Quest_SkipBTN` = « Passer pour %i\\[29] » (FR, 22.pak_001).
        let mut lang = HashMap::new();
        lang.insert("MainHelp_Resources_Cash_Title".into(), "Glands".into());
        lang.insert("Quest_SkipBTN".into(), r"Passer pour %i\[29]".into());
        lang.insert("MessageCoppa_Confirm".into(), "Valider".into());
        lang.insert("MainCredits_Line".into(), r"a\nb\[183]%s".into());
        let args = vec!["25".to_string()];
        assert_eq!(
            format_lang(r"Passer pour %i\[29]", &lang, &args),
            Some("Passer pour 25Glands".to_string())
        );
        // Sans valeur pour le substituant, la chaine est masquee (jamais de
        // jeton `%i` brut a l'ecran).
        assert_eq!(format_lang(r"Passer pour %i\[29]", &lang, &[]), None);
        assert_eq!(label(&lang, "Quest_SkipBTN", ""), "");
        // Echappements : saut de ligne et icone inline inconnue retiree.
        assert_eq!(
            format_lang(r"a\nb\[183]%s", &lang, &["x".to_string()]),
            Some("a\nbx".to_string())
        );
        // Cles sans substituant inchangees.
        assert_eq!(label(&lang, "MessageCoppa_Confirm", "-"), "Valider");
        assert_eq!(label(&lang, "absente", "-"), "-");
    }

    #[test]
    fn missing_loc_key_uses_generic_localized_label() {
        // PC-18 : plus de nom brut `ani_*`, libelle generique localise + log.
        let elems = element_table(&[("ani_inconnu", 0, 1, 1), ("ani_beaver", 0, 1, 1)]);
        let mut catalog = Catalog::from_elements(&elems).unwrap();
        catalog.elements.get_mut("ani_beaver").unwrap().loc_key = "Animal_Beaver".into();
        let lang = HashMap::from([
            ("MessageQuestionMark".to_string(), "?".to_string()),
            ("Animal_Beaver".to_string(), "Castor".to_string()),
        ]);
        assert_eq!(element_label(&lang, Some(&catalog), "ani_beaver"), "Castor");
        // Cle `.LANG` absente, valeur vide ou element hors catalogue : meme
        // repli generique, jamais l'identifiant technique.
        for name in ["ani_inconnu", "ani_absent"] {
            let shown = element_label(&lang, Some(&catalog), name);
            assert_eq!(shown, "?");
            assert!(!shown.contains("ani_"));
        }
        assert_eq!(element_label(&lang, None, "ani_inconnu"), "?");
        // Couverture : tout le catalogue charge s'affiche sans identifiant brut.
        for name in catalog.elements.keys() {
            let shown = element_label(&lang, Some(&catalog), name);
            assert!(!shown.is_empty());
            assert!(!shown.starts_with("ani_") && !shown.starts_with("deco_"));
        }
    }

    #[test]
    fn shop_purchase_requires_a_distinct_confirmation() {
        let mut state = PurchaseState::default();
        let offer = PurchaseOffer {
            slot: 1,
            amount: 2,
            balance: 4,
            locked: false,
            placeable: true,
        };
        let arm = |s: &mut PurchaseState| {
            assert!(matches!(
                s.request("x", Some(offer), || panic!()),
                PurchaseOutcome::Armed(_)
            ))
        };
        arm(&mut state);
        state.cancel();
        arm(&mut state);
        assert!(matches!(
            state.request("x", Some(PurchaseOffer { amount: 3, ..offer }), || panic!()),
            PurchaseOutcome::Refused(PurchaseRefusal::PriceChanged { .. })
        ));
        arm(&mut state);
        assert_eq!(
            state.request("x", Some(offer), || Err(())),
            PurchaseOutcome::Refused(PurchaseRefusal::WriteFailed)
        );
        assert!(state.pending().is_none());
    }

    #[test]
    fn nursery_slot_states_follow_iceagebreeding_fields() {
        let mut free = NurserySlot::empty();
        free.flag = 0;
        free.state = 1;
        assert_eq!(nursery_slot_state(&free), NurserySlotState::Free);
        let locked = NurserySlot::empty();
        assert_eq!(nursery_slot_state(&locked), NurserySlotState::Locked);
        let mut egg = NurserySlot::empty();
        egg.species = "ani_up8wombat".into();
        egg.state = 0;
        assert_eq!(nursery_slot_state(&egg), NurserySlotState::Egg);
        let mut sick = egg.clone();
        sick.state = 2;
        assert_eq!(nursery_slot_state(&sick), NurserySlotState::Sick);
        assert_eq!(
            ui_nursery::stage_key(NurserySlotState::Egg),
            "MessageContextButtonBabyBreedInProg"
        );
    }

    #[test]
    fn collection_progress_counts_complete_slots() {
        assert_eq!(collection_progress(None, 4), (0, 4));
        assert_eq!(collection_progress(Some([4, 4, 0, 0]), 2), (2, 2));
        assert_eq!(collection_progress(Some([4, 0, 4, 4]), 3), (2, 3));
        assert_eq!(collection_progress(Some([4, 0, 0, 0]), 0), (1, 1));
    }

    #[test]
    fn quest_detail_uses_rewards_and_localized_tasks() {
        let def = QuestDef {
            name: "Decoration1".into(),
            a: 0,
            b: 0,
            prereqs: vec![],
            tasks: vec!["Decoration1_Task1".into()],
            reward_a: 1000,
            reward_b: 0,
            reward_c: 70,
            entity: String::new(),
            loc_intro: "Intro_Key".into(),
            intro_flag: 0,
            loc_title: "Title_Key".into(),
            loc_hint: String::new(),
            loc_end: String::new(),
            quest_id: 0,
            condition: String::new(),
            flags: [0; 4],
            extra_u16: vec![],
            tail: [0; 2],
        };
        let mut lang = HashMap::new();
        lang.insert("Title_Key".to_string(), "Ma quete".to_string());
        lang.insert("Intro_Key".to_string(), "Bonjour".to_string());
        lang.insert(
            "Quest_Task_Decoration1_Task1".to_string(),
            "Placer une decoration".to_string(),
        );
        lang.insert("Quest_Reward".to_string(), "RECOMPENSES".to_string());
        lang.insert(
            "MainHelp_Resources_Coins_Title".to_string(),
            "Coins".to_string(),
        );
        lang.insert("MainHelp_Resources_Xp_Title".to_string(), "XP".to_string());
        lang.insert("MessageQuestionMark".to_string(), "?".to_string());
        assert_eq!(
            ui_quests::loc_text(&lang, &def.loc_title).as_deref(),
            Some("Ma quete")
        );
        assert_eq!(
            ui_quests::loc_text(&lang, &def.loc_intro).as_deref(),
            Some("Bonjour")
        );
        assert_eq!(
            ui_quests::loc_text(&lang, &format!("Quest_Task_{}", def.tasks[0])).as_deref(),
            Some("Placer une decoration")
        );
        let rewards = ui_quests::reward_entries(&lang, &def);
        assert!(rewards
            .iter()
            .any(|r| r.label == "Coins" && r.value == "1,000"));
        assert!(rewards.iter().any(|r| r.label == "XP" && r.value == "70"));
        assert!(rewards.iter().all(|r| r.label != "Acorns"));
        // PC-08 : sans prix décodé ou sans clé, le bouton Skip est masqué.
        assert!(ui_quests::skip_label(&lang, None).is_none());
        assert!(ui_quests::skip_label(&lang, Some(5)).is_none());
    }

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
        f.update(Transition::PANEL.duration_ms / 2);
        assert!((f.progress() - 0.75).abs() < 1e-6);
        assert_eq!(f.effect().offset, [0.0, 10.0]);
        f.update(Transition::PANEL.duration_ms);
        assert_eq!(f.progress(), 1.0);
        f.set(false);
        f.update(Transition::PANEL.duration_ms * 2);
        assert_eq!(f.progress(), 0.0);
        assert!(!f.visible());
    }

    #[test]
    fn hud_logical_boxes_and_labels_fit_both_windows() {
        for (w, h) in [(938.0, 522.0), (1280.0, 720.0)] {
            let hud = ui_hud::HudLayout::new(w, h);
            for rect in [hud.top_bar, hud.goals, hud.stuff, hud.menu, hud.coins_plus] {
                let px = hud.px(rect);
                assert!(px.x >= 0.0 && px.y >= 0.0);
                assert!(px.x + px.w <= w + 0.01 && px.y + px.h <= h + 0.01);
            }
            let width = hud.goals_label.w - 12.0;
            let measure = |s: &str| s.len() as f32;
            let (scale, shown) = ui_reborn::fit_label(
                &"a".repeat(200),
                width,
                0.7,
                ui_reborn::MIN_LABEL_SCALE,
                &measure,
            );
            assert_eq!(scale, ui_reborn::MIN_LABEL_SCALE);
            assert!(shown.ends_with("...") && measure(&shown) * scale <= width);
            assert_eq!(hud_label_scale(40.0, width, 0.45), 0.45);
        }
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

    #[test]
    fn occupant_variants_follow_current_keys_and_survive_restore() {
        use reborn_core::PlacedObject;
        let mut elements = parse_elements(&element_table(&[
            ("young", 0, 1, 1),
            ("grown", 0, 1, 1),
        ])).unwrap();
        elements[0].anim = 2;
        elements[1].anim = 5;
        let ids = reborn_formats::tables::element_identities(&elements);
        let mut world = World {
            objects: vec![],
            sprites: HashMap::new(),
            unresolved: 0,
            cache_index: HashMap::from([(sprite_archive(ids[0].variant.0).unwrap(), 0)]),
            elems: elements.into_iter().map(|e| (e.name.clone(), e)).collect(),
            extra: vec![],
            cache_len: 1,
            extracted: PathBuf::new(),
        };
        let mut game = Game::new(&Village {
            bounds: [0, 0, 10, 10],
            plots: vec![],
            objects: vec![],
        });
        let mut variants = |g: &Game| {
            world.occupant_sprites(&g.objects).into_iter()
                .map(|s| s.map(|r| (r.sheet, r.anim))).collect::<Vec<_>>()
        };
        let young = Some((0, 2));
        let grown = Some((0, 5));
        game.objects.push(PlacedObject::new("young", 1, 1));
        assert_eq!(variants(&game), [young]);
        game.objects[0].name = "grown".into();
        assert_eq!(variants(&game), [grown]);
        game.objects.push(PlacedObject::new("grown", 2, 1));
        assert_eq!(variants(&game), [grown, grown]);
        game.objects.push(PlacedObject::new("missing", 3, 1));
        game.objects.push(PlacedObject::new("young", 4, 1));
        let restored = Game::from_save(&game.to_save(None));
        assert_eq!(variants(&restored), [grown, grown, None, young]);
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
            tiers: parse_unlock_tiers(&unlock_table(&[("KUNG_FU_SCRAT", 3), ("DINO_WORLD", 25)]))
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
        let lang = HashMap::from([("MarketItemUnlockLevel".to_string(), "Level %i".to_string())]);
        assert_eq!(unlock_refusal_text(&refusal, &lang, None), "Level 5");
        // Condition inconnue : jamais de chaîne en dur, repli localisé `?`.
        assert_eq!(
            unlock_refusal_text(
                &UnlockRefusal::UnsupportedCondition(9),
                &HashMap::from([("MessageQuestionMark".to_string(), "?".to_string())]),
                None
            ),
            "?"
        );
        assert!(shop_unlock_refusal(&tables, "deco_locked", 5).is_none());
        // Devise non-pièces (`flags == 1`) : condition non décodée, pas de verrou.
        assert!(shop_unlock_refusal(&tables, "deco_free", 1).is_none());
        // Élément absent de `21_002` : aucune condition inventée.
        assert!(shop_unlock_refusal(&tables, "inconnu", 1).is_none());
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
        let lang = HashMap::from([("MarketItemUnlockLevel".to_string(), "Level %i".to_string())]);
        let lines = ui_quests::prereq_rows(&lang, &def, 4, &|q| q == "Breeding1", &|name| {
            (name == "Breeding1").then(|| "La famille".to_string())
        });
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "Level 5");
        assert!(!lines[0].ok);
        assert_eq!(lines[1].text, "La famille");
        assert!(lines[1].ok);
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
    fn nursery_feedback_follows_the_touched_nest_and_prioritizes_refusals() {
        let lang = HashMap::from([
            ("MessageBreedingMenu_NoFamilies".into(), "empty".into()),
            ("MessageBreedingMenu_NoFamily".into(), "missing".into()),
            ("MessageBreedingMenu_GotSick2".into(), "sick".into()),
            ("MessageBreedingMenu_Abandon".into(), "abandon".into()),
            ("MessageBreedingMenu_Instant".into(), "instant".into()),
        ]);
        let mut file = BreedingFile::parse(&default_nursery()).unwrap();
        file.slots[1].species = "test".into();
        file.slots[2].species = "test".into();
        file.slots[2].state = 2;
        let slots = BreedingFile::parse(&file.encode()).unwrap().slots;
        let activate = |i| nursery_feedback(&slots, i, 1000, 0, &lang);
        assert_eq!(activate(0), Some(("empty".into(), "sfx_ui_denied")));
        assert_eq!(activate(2), Some(("missing".into(), "sfx_ui_denied")));
        assert_eq!(activate(1), Some(("instant".into(), "sfx_ui_select")));
        assert_eq!(activate(3), None);
        assert_eq!(nursery_detail_text(&slots, 1, &lang), None);
        assert_eq!(
            nursery_detail_text(&slots, 2, &lang).as_deref(),
            Some("sick abandon")
        );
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

    fn check_sale<'a>(storage: &TradeStorage<'a>, sess: &mut Session<'a>, catalog: &'a Catalog) {
        let mut state = SaleState::default();
        let before = sess.snapshot().unwrap();
        let sell = |state: &mut SaleState, sess: &mut Session<'a>| {
            request_sale(storage, sess, catalog, state, 0)
        };
        assert!(matches!(sell(&mut state, sess), SaleOutcome::Armed(_)));
        state.cancel();
        assert_eq!(sess.snapshot().unwrap(), before);
        assert!(matches!(sell(&mut state, sess), SaleOutcome::Armed(_)));
        assert_eq!(
            request_sale(storage, sess, catalog, &mut state, 1),
            SaleOutcome::Refused(SaleRefusal::Unavailable)
        );
        assert_eq!(sess.snapshot().unwrap(), before);

        let mut stale = ui_shop::sale_offer(sess.simulation(), catalog, 0).unwrap();
        stale.refund += 1;
        assert!(matches!(
            state.request("producer", Some(stale), || unreachable!()),
            SaleOutcome::Armed(_)
        ));
        assert_eq!(
            sell(&mut state, sess),
            SaleOutcome::Refused(SaleRefusal::RefundChanged {
                armed: 26,
                current: 25
            })
        );
        assert_eq!(sess.snapshot().unwrap(), before);

        // A directory in place of the map forces a real failure before publication.
        let path = storage.path;
        let backup = path.with_extension("before");
        std::fs::rename(path, &backup).unwrap();
        std::fs::create_dir(path).unwrap();
        assert!(matches!(sell(&mut state, sess), SaleOutcome::Armed(_)));
        assert_eq!(
            sell(&mut state, sess),
            SaleOutcome::Refused(SaleRefusal::WriteFailed)
        );
        assert!(state.pending().is_none());
        assert_eq!(sess.snapshot().unwrap(), before);
        std::fs::remove_dir(path).unwrap();
        std::fs::rename(backup, path).unwrap();

        let coins = sess.simulation().game().coins;
        assert!(matches!(sell(&mut state, sess), SaleOutcome::Armed(_)));
        assert!(matches!(
            sell(&mut state, sess),
            SaleOutcome::Committed { refund: 25, .. }
        ));
        assert!(state.pending().is_none());
        assert!(!matches!(
            sell(&mut state, sess),
            SaleOutcome::Committed { .. }
        ));
        assert_eq!(sess.simulation().game().coins, coins + 25);
        let bytes = std::fs::read(path).unwrap();
        let saved = SaveFile::decode(&bytes).unwrap();
        let mut restored = Game::from_save(&saved);
        progress::restore(path, &bytes, &mut restored, None).unwrap();
        assert_eq!(restored.coins, coins + 25);
        assert_eq!(restored.objects.len(), 1);
        assert_eq!(restored.objects[0].name, "alpha");
    }

    fn check_quest_round_trip(sess: &mut Session) {
        let mut quests = ui_quests::QuestSelection::new();
        let log = sess.simulation().quests();
        quests.open(log);
        assert_eq!(quests.selected(), 0);
        quests.select(log, 1);
        let mut panel = Some(Panel::Quests);
        let mut shown = panel;
        let mut flow = None;
        quest_panel_action(
            sess,
            &HashMap::new(),
            &mut quests,
            &mut None,
            &mut None,
            &mut panel,
            &mut Fade::default(),
            &mut shown,
            &mut flow,
            1000,
            0.,
        );
        assert_eq!((panel, shown), (None, None));
        let mut selected = None;
        for click in [Selection::QuestGo, Selection::QuestConfirmYes] {
            let current = flow.clone().unwrap();
            let input = ui_quests::flow_click(&current, click).unwrap();
            for _ in 0..2 {
                apply_quest_flow_input(
                    sess,
                    &mut None,
                    &mut selected,
                    &mut flow,
                    &mut quests,
                    &current,
                    input,
                );
            }
        }
        assert!(flow.is_none());
        assert_eq!(selected, Some(0));
        quests.open(sess.simulation().quests());
        assert_eq!(quests.selected(), 1);
    }

    #[test]
    fn purchase_and_harvest_then_guide_place_and_sell_once_after_durable_save() {
        let dir = std::env::temp_dir().join(format!("ic1-{}-{}", std::process::id(), now_ms()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::create_dir(dir.join("tables")).unwrap();
        let mut defs = 2u32.to_le_bytes().to_vec();
        for quest in ["first", "second"] {
            put_str(&mut defs, quest);
            defs.extend([0; 24]); // a, b, no prerequisites/tasks, three rewards
            put_str(&mut defs, "producer");
            put_str(&mut defs, "");
            defs.extend([0; 4]); // intro flag
            for _ in 0..3 {
                put_str(&mut defs, "");
            }
            defs.extend([0; 4]); // quest id
            put_str(&mut defs, "");
            defs.extend([0; 26]); // flags, empty extra list, tail
        }
        std::fs::write(dir.join("tables/21_003.bin"), defs).unwrap();
        std::fs::write(dir.join("tables/21_004.bin"), [0; 4]).unwrap();
        let path = dir.join("IceAgeMap");
        let tx = transaction::Session::open(&path).unwrap();
        let ct = collection_table();
        let at = achievement_table();
        let storage = TradeStorage {
            cache: &dir,
            path: &path,
            tx: &tx,
            collections: &ct,
            achievements: &at,
        };
        let name = "producer";
        let mut catalog = Catalog::from_elements(&element_table(&[
            (name, 1, 1, 1),
            ("alpha", 2, 1, 1),
            ("beta", 2, 1, 1),
        ]))
        .unwrap();
        catalog.elements.get_mut(name).unwrap().ints = [1000, 0, 0, 25, 7, 0, 0, 0];
        let prog = progression_fixture();
        let mut base = prog.shop["deco_free"].clone();
        base.name = name.into();
        base.flags = 0;
        base.category = 1;
        base.tag = 7;
        let offer = reborn_formats::shop::ShopItemExtended {
            base,
            is_extended: false,
            flag_68: 1,
            start_ts: None,
            end_ts: None,
            flag_69: 0,
            visible: true,
        };
        let commerce = Commerce::new(vec![offer], 100., &[], Vip::default())
            .unwrap()
            .with_inventory(
                &catalog,
                &reborn_formats::shop::InventorySave {
                    version: 1,
                    items: ["alpha", "beta"]
                        .map(|id| reborn_formats::shop::InventoryEntry {
                            name: id.into(),
                            count: 1,
                        })
                        .to_vec(),
                    metadata: vec![],
                },
            )
            .unwrap();
        let initial = Initial {
            commerce,
            grid: Grid::new(4, 1, vec![1; 4]).unwrap(),
            sites: vec![],
            coins: 200,
            acorns: 0,
            level: 1,
            xp: 0,
            steps: vec![100; 4],
        };
        let tables = Tables {
            catalog: &catalog,
            quests: QuestLog::load(&dir).unwrap(),
            collections: &ct,
            achievements: &at,
        };
        let mut sess = Session::load(
            Blocks {
                map: &default_map_plain(None),
                statuses: &encode_quests(&[
                    reborn_formats::save::QuestStatus::new("first", 1, 0, 0),
                    reborn_formats::save::QuestStatus::new("second", 1, 0, 0),
                ]),
                nursery: &default_nursery(),
                collections: &CollectionLog::from_table(&ct).unwrap().to_plaintext(),
                achievements: &AchievementLog::from_table(&at).unwrap().to_plaintext(),
            },
            tables,
            initial,
            1000,
        )
        .unwrap();
        let rules = parse_unlock_rules(&unlock_table(&[
            ("KUNG_FU_SCRAT", 1),
            ("SID_DIVING_MINIGAME", 1),
            ("DINO_WORLD", 1),
            ("DINO_WORLD_UNLOCK", 1),
        ]))
        .unwrap();
        for game in ui_minigames::GAMES {
            let wallet = |session: &Session| {
                let g = session.simulation().game();
                (g.coins, g.acorns)
            };
            let before = wallet(&sess);
            assert!(!start_minigame_practice(&mut sess, None, game, &mut None, 1000));
            let start = |session: &mut Session| {
                start_minigame_practice(session, Some(&rules), game, &mut None, 1000)
            };
            assert!(start(&mut sess));
            assert!(!start(&mut sess));
            abort_minigame_run(&mut sess, &mut None, 1000);
            assert!(sess.run().is_none());
            assert_eq!(wallet(&sess), before);
        }
        let mut world = World {
            objects: vec![],
            sprites: HashMap::new(),
            unresolved: 0,
            elems: HashMap::new(),
            cache_index: HashMap::new(),
            extra: vec![],
            cache_len: 0,
            extracted: dir.clone(),
        };
        let mut state = PurchaseState::default();
        let mut queue = CompletionQueue::new();
        macro_rules! buy {
            () => {
                confirm_shop_purchase(
                    &storage,
                    name,
                    &HashMap::new(),
                    &catalog,
                    &mut sess,
                    &mut world,
                    &prog,
                    &mut state,
                    &mut None,
                    &mut None,
                    &mut None,
                    &mut queue,
                    (0, 0),
                    0.,
                )
            };
        }
        let before = sess.snapshot().unwrap();
        let mut feedback = None;
        nursery_activate(
            0,
            &sess,
            &catalog,
            &HashMap::from([("MessageBreedingMenu_NoFamilies".into(), "empty".into())]),
            &mut None,
            &mut feedback,
            2.,
        );
        assert_eq!(feedback, Some(("empty".into(), 2. + BANNER_SECONDS)));
        buy!();
        assert!(state.pending().is_some());
        state.cancel();
        assert_eq!(sess.snapshot().unwrap(), before);
        let mut notice = None;
        assert!(!place_inventory_item(
            &HashMap::from([("MessageQuestionMark".into(), "Q".into())]),
            name,
            &catalog,
            &mut sess,
            &mut world,
            &mut None,
            &mut notice,
            &mut None,
            &mut queue,
            (0, 0),
            0.,
        ));
        assert_eq!(notice, Some(("Q".into(), BANNER_SECONDS)));
        std::fs::create_dir(&path).unwrap();
        let failed = persist_snapshot(&sess, &path, &tx);
        assert!(failed.is_err());
        assert_eq!(
            visible_banner(
                notice.as_ref(),
                Some((failed.is_ok(), BANNER_SECONDS)),
                0.,
                false
            ),
            Some(Banner::SaveFailed)
        );
        buy!();
        buy!();
        assert!(state.pending().is_none());
        assert_eq!(sess.snapshot().unwrap(), before);
        std::fs::remove_dir(&path).unwrap();
        buy!();
        buy!();
        assert_eq!(sess.simulation().game().coins, 150);
        assert_eq!(
            SaveFile::decode(&std::fs::read(&path).unwrap())
                .unwrap()
                .objects
                .len(),
            1
        );
        check_quest_round_trip(&mut sess);
        sess.tick(2000);
        assert!(collect_once(&mut sess, &catalog, &mut None, 0));
        assert!(!collect_once(&mut sess, &catalog, &mut None, 0));
        assert_eq!(sess.simulation().game().coins, 157);
        let saved = persist_snapshot(&sess, &path, &tx);
        assert_eq!(
            visible_banner(None, Some((saved.is_ok(), BANNER_SECONDS)), 0., false),
            Some(Banner::Saved)
        );
        let mut inventory = ui_shop::InventorySelection::new();
        let rows = inventory_rows(&sess, &catalog, &mut inventory);
        assert_eq!(inventory.select(&rows, 1).unwrap().name, "beta");
        assert!(place_inventory_item(
            &HashMap::new(),
            "alpha",
            &catalog,
            &mut sess,
            &mut world,
            &mut None,
            &mut None,
            &mut None,
            &mut queue,
            (1, 0),
            0.,
        ));
        let rows = inventory_rows(&sess, &catalog, &mut inventory);
        assert_eq!(inventory.index(), 0);
        assert_eq!(inventory.name(), Some("beta"));
        assert_eq!(inventory.selected(&rows).unwrap().available, 1);
        check_sale(&storage, &mut sess, &catalog);
        drop(tx);
        std::fs::remove_dir_all(dir).unwrap();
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
