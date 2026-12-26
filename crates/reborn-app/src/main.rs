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

use macroquad::prelude::*;
use reborn_formats::bsprite::{compose_frame, decode_bsprite, parse_bsprite_header, BspriteHeader, Module};
use reborn_formats::tables::{parse_elements, sprite_archive};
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
            Err(e) => eprintln!("failed to load {}: {}", p.display(), e),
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
    unresolved: usize,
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

    let by_name: HashMap<&str, &reborn_formats::tables::ElementDef> =
        elems.iter().map(|e| (e.name.as_str(), e)).collect();

    // Collect needed (blob, anim) pairs from the placed objects.
    let mut needed: HashMap<String, HashSet<usize>> = HashMap::new();
    for o in &village.objects {
        if let Some(e) = by_name.get(o.name.as_str()) {
            if let Some(blob) = sprite_archive(e.sprite_id) {
                needed.entry(blob).or_default().insert(e.anim as usize);
            }
        }
    }

    let mut sprites: Vec<WorldSprite> = Vec::new();
    let mut keys: HashMap<(String, usize), usize> = HashMap::new();
    for (blob, anims) in &needed {
        let Some(path) = find_blob(&extracted, blob) else { continue };
        let data = match std::fs::read(&path) { Ok(d) => d, Err(_) => continue };
        let img = match decode_bsprite(&data) { Some(i) => i, None => continue };
        let mut anims: Vec<usize> = anims.iter().copied().collect();
        anims.sort();
        for a in anims {
            let Some(anim) = img.header.anims.get(a) else { continue };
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
                continue;
            }
            let total: u32 = times.iter().sum();
            sprites.push(WorldSprite { frames, times, total });
            keys.insert((blob.clone(), a), sprites.len() - 1);
        }
    }

    let mut objects = Vec::with_capacity(village.objects.len());
    let mut unresolved = 0usize;
    for o in &village.objects {
        let idx = by_name
            .get(o.name.as_str())
            .and_then(|e| sprite_archive(e.sprite_id).map(|b| (b, e.anim as usize)))
            .and_then(|k| keys.get(&k).copied());
        if idx.is_none() {
            unresolved += 1;
        }
        objects.push(WorldObj { name: o.name.clone(), x: o.x, y: o.y, sprite: idx });
    }
    Some(World { objects, sprites, unresolved })
}

#[macroquad::main(window_conf)]
async fn main() {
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
    let world = load_world(&cache);
    if let Some(w) = &world {
        eprintln!("world: {} objects, {} sprites, {} unresolved", w.objects.len(), w.sprites.len(), w.unresolved);
    }

    let mut mode = std::env::var("REBORN_MODE").ok().and_then(|v| v.parse().ok()).unwrap_or(0u8);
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
        if is_mouse_button_down(MouseButton::Left) {
            let d = mouse_delta_position();
            offset += vec2(d.x * screen_width(), d.y * screen_height());
        }

        clear_background(Color::from_rgba(24, 26, 32, 255));
        let mut hud = String::new();

        if mode == 2 {
            // Isometric village scene using the real sprites (mapping from 21_001).
            if let Some(w) = &world {
                let tw = 64.0f32;
                let th = 32.0f32;
                let mut minx = f32::INFINITY;
                let mut miny = f32::INFINITY;
                let mut maxx = f32::NEG_INFINITY;
                let mut maxy = f32::NEG_INFINITY;
                for o in &w.objects {
                    let px = (o.x - o.y) as f32 * (tw * 0.5);
                    let py = (o.x + o.y) as f32 * (th * 0.5);
                    minx = minx.min(px);
                    miny = miny.min(py);
                    maxx = maxx.max(px);
                    maxy = maxy.max(py);
                }
                if minx.is_infinite() {
                    minx = 0.0;
                    miny = 0.0;
                    maxx = 1.0;
                    maxy = 1.0;
                }
                let spanx = (maxx - minx).max(1.0);
                let spany = (maxy - miny).max(1.0);
                let fit = (screen_width() * 0.85 / spanx).min(screen_height() * 0.85 / spany);
                let scale = fit * zoom;
                let ox = screen_width() / 2.0 - spanx * scale / 2.0 - minx * scale + offset.x;
                let oy = screen_height() / 2.0 - spany * scale / 2.0 - miny * scale + offset.y;
                let mut order: Vec<usize> = (0..w.objects.len()).collect();
                order.sort_by_key(|&i| {
                    let o = &w.objects[i];
                    (o.x + o.y, o.x)
                });
                for i in order {
                    let o = &w.objects[i];
                    let ax = ox + (o.x - o.y) as f32 * (tw * 0.5) * scale;
                    let ay = oy + (o.x + o.y) as f32 * (th * 0.5) * scale;
                    if let Some(si) = o.sprite {
                        let sp = &w.sprites[si];
                        let mut t = if paused { 0 } else { (get_time() * 1000.0) as u32 % sp.total.max(1) };
                        let mut fi = 0usize;
                        for (i, d) in sp.times.iter().enumerate() {
                            if t < *d { fi = i; break; }
                            t -= *d;
                            fi = (i + 1).min(sp.frames.len() - 1);
                        }
                        let sp = &sp.frames[fi];
                        draw_texture_ex(
                            &sp.texture,
                            ax + sp.bx as f32 * scale,
                            ay + sp.by as f32 * scale,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(sp.w * scale, sp.h * scale)),
                                ..Default::default()
                            },
                        );
                    } else {
                        draw_rectangle(ax - 2.0, ay - 2.0, 4.0, 4.0, Color::from_rgba(200, 120, 120, 200));
                    }
                }
                hud = format!(
                    "WORLD  {} objects  {} sprites  {} unresolved  zoom {:.2}x   (TAB mode, wheel zoom, drag pan, F reset)",
                    w.objects.len(), w.sprites.len(), w.unresolved, zoom
                );
                if is_key_pressed(KeyCode::F) {
                    zoom = if (zoom - native_zoom).abs() < 0.01 { 1.0 } else { native_zoom };
                    offset = Vec2::ZERO;
                }
            } else if let Some(v) = &village {
                hud = format!("MAP fallback: {} objects (sprites unresolved)", v.objects.len());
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

        // HUD bar
        draw_rectangle(0.0, 0.0, screen_width(), 30.0, Color::from_rgba(0, 0, 0, 170));
        draw_text(&hud, 10.0, 21.0, 18.0, WHITE);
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
