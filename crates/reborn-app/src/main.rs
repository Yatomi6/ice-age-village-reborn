//! Ice Age Village: Reborn — Linux client (milestone 1: atlas viewer).
//!
//! Opens a window showing the original decoded textures from the local cache
//! (`~/iav-cache/textures/*.png`), with zoom/pan and left/right navigation.
//! This is the first step of the render pipeline; the real game screen will be
//! assembled on top of the same loader.
//!
//! Usage: reborn-app [<cache_dir>]

use macroquad::prelude::*;
use std::path::{Path, PathBuf};

struct Atlas {
    name: String,
    texture: Texture2D,
    w: f32,
    h: f32,
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

async fn load_atlases(cache: &Path) -> Vec<Atlas> {
    let dir = cache.join("textures");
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
        match load_texture(&p.to_string_lossy()).await {
            Ok(tex) => {
                tex.set_filter(FilterMode::Nearest);
                let w = tex.width();
                let h = tex.height();
                out.push(Atlas { name, texture: tex, w, h });
            }
            Err(e) => eprintln!("failed to load {}: {}", p.display(), e),
        }
    }
    out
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

    let mut index = 0usize;
    let mut zoom = 1.0f32;
    let mut offset = Vec2::ZERO;
    let _ = offset;

    loop {
        // Input: navigation
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            index = (index + 1) % atlases.len();
            zoom = 1.0;
            offset = Vec2::ZERO;
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            index = (index + atlases.len() - 1) % atlases.len();
            zoom = 1.0;
            offset = Vec2::ZERO;
        }
        if is_key_pressed(KeyCode::F) {
            zoom = 1.0;
            offset = Vec2::ZERO;
        }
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

        let atlas = &atlases[index];
        let fit = (screen_width() / atlas.w).min(screen_height() / atlas.h) * 0.9;
        let scale = fit * zoom;
        let w = atlas.w * scale;
        let h = atlas.h * scale;
        let pos = vec2(
            (screen_width() - w) / 2.0 + offset.x,
            (screen_height() - h) / 2.0 + offset.y,
        );

        clear_background(Color::from_rgba(24, 26, 32, 255));
        // Atlas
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
        // HUD
        draw_rectangle(0.0, 0.0, screen_width(), 30.0, Color::from_rgba(0, 0, 0, 160));
        draw_text(
            &format!(
                "[{} / {}]  {}   {}x{}   zoom {:.2}x   (LEFT/RIGHT atlas, wheel zoom, drag pan, F reset)",
                index + 1,
                atlases.len(),
                atlas.name,
                atlas.w,
                atlas.h,
                zoom
            ),
            10.0,
            21.0,
            20.0,
            WHITE,
        );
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
