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
use reborn_formats::bsprite::{parse_bsprite_header, BspriteHeader, Module};
use reborn_formats::village::{parse_village, Village};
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

    let mut mode = std::env::var("REBORN_MODE").ok().and_then(|v| v.parse().ok()).unwrap_or(0u8);
    let mut index = std::env::var("REBORN_INDEX").ok().and_then(|v| v.parse().ok()).unwrap_or(0usize) % atlases.len();
    let mut anim_idx = 0usize;
    let mut frame_idx = 0usize;
    let mut paused = false;
    let mut anim_clock = 0.0f32;
    let mut zoom = 1.0f32;
    let mut offset = Vec2::ZERO;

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
            // Village map overview: plot every object's position from start.data.
            if let Some(v) = &village {
                // Fit on the actual object extents (shipped coords are ~0..130).
                let mut minx = i32::MAX;
                let mut miny = i32::MAX;
                let mut maxx = i32::MIN;
                let mut maxy = i32::MIN;
                for o in &v.objects {
                    minx = minx.min(o.x);
                    miny = miny.min(o.y);
                    maxx = maxx.max(o.x);
                    maxy = maxy.max(o.y);
                }
                if v.objects.is_empty() {
                    minx = 0;
                    miny = 0;
                    maxx = 1;
                    maxy = 1;
                }
                let bw = (maxx - minx).max(1) as f32;
                let bh = (maxy - miny).max(1) as f32;
                let fit = (screen_width() * 0.8 / bw).min(screen_height() * 0.8 / bh);
                let scale = fit * zoom;
                let ox = screen_width() / 2.0 - bw * scale / 2.0 + offset.x;
                let oy = screen_height() / 2.0 - bh * scale / 2.0 + offset.y;
                for o in &v.objects {
                    let col = match o.name.split('_').next().unwrap_or("") {
                        "env" => Color::from_rgba(80, 180, 120, 220),
                        "ld" => Color::from_rgba(80, 140, 230, 220),
                        "ani" => Color::from_rgba(240, 160, 60, 220),
                        "deco" => Color::from_rgba(230, 90, 160, 220),
                        "hab" => Color::from_rgba(150, 110, 230, 220),
                        _ => Color::from_rgba(200, 200, 200, 180),
                    };
                    let x = ox + (o.x as f32 - minx as f32) * scale;
                    let y = oy + (o.y as f32 - miny as f32) * scale;
                    draw_rectangle(x - 2.0, y - 2.0, 4.0, 4.0, col);
                }
                hud = format!(
                    "MAP  {} objects  bounds {}x{}  zoom {:.2}x   (TAB mode, wheel zoom, drag pan, F reset)",
                    v.objects.len(), bw as i32, bh as i32, zoom
                );
                if is_key_pressed(KeyCode::F) {
                    zoom = 1.0;
                    offset = Vec2::ZERO;
                }
            } else {
                hud = "MAP  (start.data not found in cache/amz)".to_string();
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
