//! Ice Age Village: Reborn — coquille Linux de reconstruction.
//!
//! Les écrans de démarrage utilisent les ressources de l'APK extrait et P55
//! utilise les données du cache local. Les autres écrans restent diagnostics.
//!
//! Consulter UNKNOWNS.md pour la liste des éléments encore inconnus.

mod debug_menu;
mod diagnostics;
#[path = "loading/ecran_demarrage.rs"]
mod ecran_demarrage;
mod loading;

macro_rules! event {
    ($level:expr, $($arg:tt)*) => { crate::diagnostics::log($level, format_args!($($arg)*)) };
}

mod mods;
#[cfg(test)]
mod mutations;
mod transaction;

use macroquad::prelude::*;
use serde::Deserialize;
use std::path::{Path, PathBuf};

const NOTICE: &str = "Interface inventée retirée. Reconstruction à partir des fonctions décodées.";

struct Splash {
    texture: Texture2D,
    background: SplashBackground,
}

#[derive(Deserialize)]
struct SplashBackground {
    shape: u32,
    #[serde(rename = "type")]
    kind: u32,
    angle: f32,
    start: [u8; 3],
    end: [u8; 3],
}

fn load_splash(cache: &Path) -> Option<Splash> {
    let dir = cache.join("splash");
    let background: SplashBackground =
        serde_json::from_slice(&std::fs::read(dir.join("background.json")).ok()?).ok()?;
    if background.shape != 0 || background.kind != 0 {
        event!(
            2,
            "splash: forme {} ou type {} non géré",
            background.shape,
            background.kind
        );
        return None;
    }
    if background.angle != 0.0 && background.angle != 90.0 {
        event!(2, "splash: angle {} non géré", background.angle);
        return None;
    }
    let bytes = std::fs::read(dir.join("gameloft_logo.png")).ok()?;
    let texture = Texture2D::from_file_with_format(&bytes, None);
    Some(Splash {
        texture,
        background,
    })
}

fn lerp_channel(from: u8, to: u8, t: f32) -> u8 {
    (f32::from(from) + (f32::from(to) - f32::from(from)) * t).round() as u8
}

fn gradient_color(background: &SplashBackground, t: f32) -> Color {
    // Android : angle 90 = bas → haut (startColor en bas). angle 0 = gauche → droite.
    let (from, to, t) = if background.angle == 90.0 {
        (&background.end, &background.start, t)
    } else {
        (&background.start, &background.end, t)
    };
    Color::from_rgba(
        lerp_channel(from[0], to[0], t),
        lerp_channel(from[1], to[1], t),
        lerp_channel(from[2], to[2], t),
        255,
    )
}

fn draw_splash(splash: &Splash) {
    let width = screen_width();
    let height = screen_height();
    if splash.background.angle == 90.0 {
        for y in 0..height as u32 {
            let t = y as f32 / (height - 1.0).max(1.0);
            draw_rectangle(
                0.0,
                y as f32,
                width,
                1.0,
                gradient_color(&splash.background, t),
            );
        }
    } else {
        for x in 0..width as u32 {
            let t = x as f32 / (width - 1.0).max(1.0);
            draw_rectangle(
                x as f32,
                0.0,
                1.0,
                height,
                gradient_color(&splash.background, t),
            );
        }
    }
    let tex_w = splash.texture.width();
    let tex_h = splash.texture.height();
    let scale = (width / tex_w).max(height / tex_h);
    let dest = vec2(tex_w * scale, tex_h * scale);
    draw_texture_ex(
        &splash.texture,
        (width - dest.x) * 0.5,
        (height - dest.y) * 0.5,
        WHITE,
        DrawTextureParams {
            dest_size: Some(dest),
            ..Default::default()
        },
    );
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// Compte les fichiers d'un dossier du cache local, sans lire leur contenu.
fn count_files(dir: &Path, extension: &str) -> usize {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| {
                    entry
                        .path()
                        .extension()
                        .and_then(|value| value.to_str())
                        .is_some_and(|value| value.eq_ignore_ascii_case(extension))
                })
                .count()
        })
        .unwrap_or(0)
}

fn cache_summary(cache: &Path) -> String {
    format!(
        "{} textures, {} tables, {} langues",
        count_files(&cache.join("textures"), "png"),
        count_files(&cache.join("tables"), "bin"),
        count_files(&cache.join("lang"), "lang")
    )
}

#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cache = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("iav-cache"));
    let mut monitor = diagnostics::Monitor::new();
    let extensions = mods::Mods::load();
    let summary = cache_summary(&cache);
    event!(3, "cache {}: {}", cache.display(), summary);
    let splash = load_splash(&cache);
    if splash.is_some() {
        event!(3, "logo Gameloft : image APK sur le dégradé de démarrage");
    } else {
        event!(
            2,
            "logo Gameloft indisponible : {} absent ou illisible ; extraire avec reborn-import --splash <APK> [cache]",
            cache.join("splash/gameloft_logo.png").display()
        );
    }
    let startup = ecran_demarrage::EcranDemarrage::load(&cache);
    if startup.is_some() {
        // L'image studios ne vient pas de l'APK (recherche 179) : c'est une
        // capture proprietaire hors depot, lue seulement si elle est presente.
        event!(
            3,
            "ecran studios : capture proprietaire recentree sur fond blanc ({})",
            cache.join("splash/studios.png").display()
        );
    } else {
        event!(
            2,
            "logos studios ou écran de chargement indisponibles : ressources absentes de {}",
            cache.join("splash").display()
        );
    }
    let mut loading = if splash.is_some() && startup.is_some() {
        loading::LoadingScreen::load(&cache)
    } else {
        None
    };
    if loading.is_none() && splash.is_some() && startup.is_some() {
        event!(2, "écran P55 indisponible : ressources absentes du cache");
    }
    let mut sequence = loading
        .as_ref()
        .map(|_| ecran_demarrage::Sequence::new((get_time() * 1_000.0) as u64));
    loop {
        if let (Some(sequence), Some(splash), Some(startup)) =
            (sequence.as_mut(), splash.as_ref(), startup.as_ref())
        {
            let now = (get_time() * 1_000.0) as u64;
            let phase = sequence.advance(now);
            match phase {
                ecran_demarrage::Phase::Gameloft => draw_splash(splash),
                ecran_demarrage::Phase::Studios => startup.draw_studios(),
                ecran_demarrage::Phase::Loading => {
                    startup.draw_loading(sequence.progress_percent(now));
                }
                ecran_demarrage::Phase::P55 => {
                    if let Some(screen) = &mut loading {
                        screen.draw();
                        let (x, y) = mouse_position();
                        // Le panneau de debug, quand il est ouvert, garde les
                        // clics qu'il reçoit : le jeu ne les voit pas.
                        let menu_over = screen.debug_menu(vec2(x, y));
                        if !menu_over && is_mouse_button_released(MouseButton::Left) {
                            screen.release_at(
                                [
                                    screen_width().max(1.0) as u32,
                                    screen_height().max(1.0) as u32,
                                ],
                                vec2(x, y),
                            );
                        }
                    }
                }
            }
            if phase == ecran_demarrage::Phase::P55 {
                extensions.draw();
            }
            if monitor.frame(None, None, 0.0, Vec2::ZERO) {
                break;
            }
            // `Échap` est d'abord au panneau de debug : il annule une saisie
            // ou le ferme, sans quitter le client.
            if is_key_pressed(KeyCode::Escape)
                && !debug_menu::took_escape()
                && !loading.as_mut().is_some_and(|screen| screen.took_escape())
            {
                break;
            }
            next_frame().await;
            continue;
        }
        clear_background(Color::from_rgba(18, 22, 28, 255));
        let lines = [
            "Ice Age Village: Reborn — étape 0 (reconstruction)".to_string(),
            NOTICE.to_string(),
            format!("cache : {}", cache.display()),
            summary.clone(),
            "Aucun écran de jeu n'est encore décodé. Voir UNKNOWNS.md.".to_string(),
        ];
        for (index, line) in lines.iter().enumerate() {
            draw_text(line, 24.0, 40.0 + index as f32 * 26.0, 20.0, WHITE);
        }
        extensions.draw();
        if monitor.frame(None, None, 0.0, Vec2::ZERO) {
            break;
        }
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        next_frame().await;
    }
}

// Miniquad 0.4.11 panique dans XOpenDisplay avant son repli Wayland.
// Garder les écrans X explicites (Xvfb, SSH) quand ils sont disponibles.
#[cfg(target_os = "linux")]
fn prefer_wayland(display: Option<&str>, has_wayland: bool, socket: impl Fn(u32) -> bool) -> bool {
    if !has_wayland {
        return false;
    }
    let Some(display) = display.filter(|s| !s.is_empty()) else {
        return true;
    };
    display
        .strip_prefix(':')
        .and_then(|local| local.split('.').next()?.parse().ok())
        .is_some_and(|number| !socket(number))
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Ice Age Village: Reborn — reconstruction".into(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        #[cfg(target_os = "linux")]
        platform: {
            use macroquad::window::miniquad::conf::{LinuxBackend, Platform};
            use std::os::unix::fs::FileTypeExt;
            let mut platform = Platform::default();
            if prefer_wayland(
                std::env::var("DISPLAY").ok().as_deref(),
                std::env::var_os("WAYLAND_DISPLAY").is_some_and(|s| !s.is_empty()),
                |n| {
                    std::fs::metadata(format!("/tmp/.X11-unix/X{n}"))
                        .is_ok_and(|m| m.file_type().is_socket())
                },
            ) {
                platform.linux_backend = LinuxBackend::WaylandWithX11Fallback;
            }
            platform
        },
        ..Default::default()
    }
}

#[cfg(test)]
mod shell_tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn wayland_when_local_x_socket_is_missing() {
        let socket = |n| n == 96;
        assert!(prefer_wayland(Some(":0"), true, socket));
        assert!(prefer_wayland(None, true, socket));
        assert!(!prefer_wayland(Some(":96.0"), true, socket));
        assert!(!prefer_wayland(Some("localhost:10.0"), true, socket));
        assert!(!prefer_wayland(Some(":0"), false, socket));
    }

    #[test]
    fn missing_cache_counts_zero() {
        let missing = Path::new("/nonexistent-reborn-cache");
        assert_eq!(count_files(missing, "png"), 0);
        assert!(cache_summary(missing).starts_with("0 textures"));
        assert!(load_splash(missing).is_none());
    }

    #[test]
    fn splash_gradient_uses_the_decoded_endpoints() {
        let background = SplashBackground {
            shape: 0,
            kind: 0,
            angle: 90.0,
            start: [4, 191, 251],
            end: [3, 143, 250],
        };
        let top = gradient_color(&background, 0.0);
        let bottom = gradient_color(&background, 1.0);

        assert_eq!(
            [top.r, top.g, top.b],
            [3.0 / 255.0, 143.0 / 255.0, 250.0 / 255.0]
        );
        assert_eq!(
            [bottom.r, bottom.g, bottom.b],
            [4.0 / 255.0, 191.0 / 255.0, 251.0 / 255.0]
        );
    }
}
