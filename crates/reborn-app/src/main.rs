//! Ice Age Village: Reborn — coquille de développement (étape 0).
//!
//! L'interface et les scènes inventées hors sources ont été retirées.
//! Aucun écran de jeu n'est affiché tant qu'une fonction décodée et ses
//! ressources d'origine ne le justifient pas. Ce binaire ne sert qu'à vérifier
//! la chaîne locale (cache, journal, mods, banc de mesure).
//!
//! Consulter UNKNOWNS.md pour la liste des éléments encore inconnus.

mod diagnostics;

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
    loop {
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
    fn missing_cache_counts_zero() {
        let missing = Path::new("/nonexistent-reborn-cache");
        assert_eq!(count_files(missing, "png"), 0);
        assert!(cache_summary(missing).starts_with("0 textures"));
    }
}
