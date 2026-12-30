//! Ice Age Village: Reborn — coquille de développement (étape 0).
//!
//! L'interface et les scènes inventées hors sources ont été retirées.
//! Aucun écran de jeu n'est affiché tant qu'une fonction décodée et ses
//! ressources d'origine ne le justifient pas. Ce binaire ne sert qu'à vérifier
//! la chaîne locale (cache, journal, mods, banc de mesure).
//!
//! Consulter UNKNOWNS.md pour la liste des éléments encore inconnus.

mod diagnostics;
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

/// Fond de l'écran de démarrage, extrait de `res/drawable/logo_background_color.xml`
/// (APK) par `reborn-import --splash`. Aucune valeur n'est choisie par le client.
#[derive(Deserialize)]
struct SplashBackground {
    shape: u32,
    #[serde(rename = "type")]
    kind: u32,
    angle: f32,
    start: [u8; 3],
    end: [u8; 3],
}

struct Splash {
    texture: Texture2D,
    background: SplashBackground,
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
    let bytes = std::fs::read(dir.join("logo.png")).ok()?;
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
    // Layout `gi_layout_logo.xml` : ImageView plein écran, scaleType=6 (centerCrop).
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
        .map(|d| d.as_millis() as u64)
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
        event!(3, "écran de démarrage : fond + logo extraits de l'APK");
    } else {
        event!(
            2,
            "splash indisponible : {} absent ou illisible ; extraire depuis l'APK avec reborn-import --splash <APK> [cache]",
            cache.join("splash").display()
        );
    }
    let mut loading: Option<loading::LoadingScreen> = None;
    let mut show_loading = false;
    // Le logo reste affiché tant que les ressources de l'écran suivant ne
    // sont pas chargées ; il se ferme ensuite automatiquement, comme dans
    // l'original (`PackageUtils::CloseLogo` après chargement, U026).
    let mut splash_preloaded = false;
    loop {
        if !show_loading {
            if let Some(splash) = &splash {
                draw_splash(splash);
                extensions.draw();
                if monitor.frame(None, None, 0.0, Vec2::ZERO) {
                    break;
                }
                if is_key_pressed(KeyCode::Escape) {
                    break;
                }
                // Préchargement de l'écran décodé pendant le logo, puis
                // fermeture automatique dès qu'il est prêt (aucun délai
                // arbitraire : la condition réelle reste U026).
                if !splash_preloaded {
                    splash_preloaded = true;
                    loading = loading::LoadingScreen::load(&cache);
                    if loading.is_none() {
                        event!(2, "écran de chargement : ressources absentes du cache");
                    }
                } else if loading.is_some() {
                    show_loading = true;
                }
                next_frame().await;
                continue;
            }
        } else if let Some(screen) = &mut loading {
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
            extensions.draw();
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
    let _ = now_ms;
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
    fn gradient_hits_the_decoded_endpoints() {
        let bg = SplashBackground {
            shape: 0,
            kind: 0,
            angle: 90.0,
            start: [4, 191, 251],
            end: [3, 143, 250],
        };
        let top = gradient_color(&bg, 0.0);
        let bottom = gradient_color(&bg, 1.0);
        assert_eq!(
            [top.r, top.g, top.b],
            [3.0 / 255.0, 143.0 / 255.0, 250.0 / 255.0]
        );
        assert_eq!(
            [bottom.r, bottom.g, bottom.b],
            [4.0 / 255.0, 191.0 / 255.0, 251.0 / 255.0]
        );
    }

    #[test]
    fn missing_cache_counts_zero() {
        let missing = Path::new("/nonexistent-reborn-cache");
        assert_eq!(count_files(missing, "png"), 0);
        assert!(cache_summary(missing).starts_with("0 textures"));
        assert!(load_splash(missing).is_none());
    }
}
