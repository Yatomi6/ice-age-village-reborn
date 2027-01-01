//! Test local du rendu de chargement sur fond noir. Aucune capture sur disque.
#[cfg(not(test))]
#[path = "../src/debug_menu.rs"]
mod debug_menu;
#[cfg(not(test))]
#[path = "../src/loading.rs"]
mod loading;

#[cfg(not(test))]
use macroquad::prelude::*;

#[cfg(not(test))]
fn window() -> Conf {
    Conf {
        window_width: 1280,
        window_height: 720,
        window_resizable: false,
        ..Default::default()
    }
}

// Le dossier est créé exclusivement pour le test, sans copie des données.
#[cfg(not(test))]
struct Scratch(std::path::PathBuf);

#[cfg(not(test))]
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(not(test))]
fn load_on_black(cache: &std::path::Path) -> loading::LoadingScreen {
    use std::{fs, os::unix::fs::symlink};
    let root = std::env::temp_dir().join(format!("reborn-font-{}", std::process::id()));
    fs::create_dir(&root).expect("création du cache temporaire");
    let scratch = Scratch(root);
    let dir = &scratch.0;
    fs::create_dir(dir.join("textures")).unwrap();
    for path in ["meta", "lang", "fonts", "textures/1_000.png"] {
        symlink(cache.join(path), dir.join(path)).unwrap();
    }
    let bytes = fs::read(cache.join("textures/30_003.png")).expect("fond absent");
    let bg = Image::from_file_with_format(&bytes, None).expect("fond illisible");
    Image::gen_image_color(bg.width, bg.height, BLACK)
        .export_png(dir.join("textures/30_003.png").to_str().unwrap());
    loading::LoadingScreen::load(dir).expect("cache de chargement incomplet")
}

fn counts(rgba: &[u8]) -> (usize, usize) {
    let mut visible = 0;
    let mut pink = 0;
    for px in rgba.chunks_exact(4) {
        visible += usize::from(px[..3] != [0, 0, 0]);
        pink += usize::from(px[0] > px[1] && px[2] > px[1]);
    }
    (visible, pink)
}

#[cfg(not(test))]
#[macroquad::main(window)]
async fn main() {
    let cache = std::fs::canonicalize(std::env::args_os().nth(1).expect("chemin du cache requis"))
        .expect("cache introuvable");
    let mut screen = load_on_black(&cache);
    screen.draw();
    let image = get_screen_data();
    let (visible, pink) = counts(&image.bytes);
    println!(
        "{}×{} : {visible} pixels visibles, {pink} roses",
        image.width, image.height
    );
    if visible == 0 || pink != 0 {
        std::process::exit(1);
    }
}

#[test]
fn detects_key_and_tinted_edges_only() {
    assert_eq!(
        counts(&[0, 0, 0, 255, 128, 128, 128, 255, 255, 255, 255, 255]),
        (2, 0)
    );
    assert_eq!(counts(&[255, 0, 255, 255, 255, 238, 255, 255]), (2, 2));
}
