//! Ice Age Village: Reborn — coquille Linux de reconstruction.
//!
//! Les écrans de démarrage utilisent les ressources de l'APK extrait et P55
//! utilise les données du cache local. Les autres écrans restent diagnostics.
//!
//! Consulter UNKNOWNS.md pour la liste des éléments encore inconnus.

mod diagnostics;
mod loading;
#[path = "loading/ecran_demarrage.rs"]
mod ecran_demarrage;

macro_rules! event {
    ($level:expr, $($arg:tt)*) => { crate::diagnostics::log($level, format_args!($($arg)*)) };
}

mod mods;
#[cfg(test)]
mod mutations;
mod transaction;

use macroquad::prelude::*;
use std::path::{Path, PathBuf};

const NOTICE: &str = "Interface inventée retirée. Reconstruction à partir des fonctions décodées.";

struct Splash {
    texture: Texture2D,
}

fn load_splash(cache: &Path) -> Option<Splash> {
    let bytes = std::fs::read(cache.join("splash/logo.png")).ok()?;
    let texture = Texture2D::from_file_with_format(&bytes, None);
    Some(Splash { texture })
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
        event!(3, "logos studios : image extraite de l'APK sur fond blanc");
    } else {
        event!(
            2,
            "logos studios indisponibles : {} absent ou illisible ; extraire avec reborn-import --splash <APK> [cache]",
            cache.join("splash/logo.png").display()
        );
    }
    let startup = ecran_demarrage::EcranDemarrage::load(&cache);
    if startup.is_none() {
        event!(
            2,
            "écran de chargement indisponible : ressources absentes de {}",
            cache.join("splash/loading").display()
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
                ecran_demarrage::Phase::Logos => startup.draw_logos(&splash.texture),
                ecran_demarrage::Phase::Loading => {
                    startup.draw_loading(sequence.progress_percent(now));
                }
                ecran_demarrage::Phase::P55 => {
                    if let Some(screen) = &mut loading {
                        screen.draw();
                        if is_mouse_button_released(MouseButton::Left) {
                            let (x, y) = mouse_position();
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
            if is_key_pressed(KeyCode::Escape) {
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

fn window_conf() -> Conf {
    Conf {
        window_title: "Ice Age Village: Reborn — reconstruction".into(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

#[cfg(test)]
mod shell_tests {
    use super::*;

    #[test]
    fn missing_cache_counts_zero() {
        let missing = Path::new("/nonexistent-reborn-cache");
        assert_eq!(count_files(missing, "png"), 0);
        assert!(cache_summary(missing).starts_with("0 textures"));
        assert!(load_splash(missing).is_none());
    }
}
