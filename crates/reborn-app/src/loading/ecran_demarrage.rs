use macroquad::prelude::*;
use std::path::Path;

// Minima de lisibilité choisis faute de durées natives ; à intégrer à U026.
const GAMELOFT_MIN_VISIBLE_MS: u64 = 1_000;
const STUDIOS_MIN_VISIBLE_MS: u64 = 1_000;
const LOADING_MIN_VISIBLE_MS: u64 = 1_000;
// FUN_0052f40c initialise UI+0x11f18 à 1.
const PROGRESS_RATE_PER_MS: u64 = 1;
// FUN_00492a4c plafonne le delta ajouté à UI+0xcd0 à 200 par frame.
const PROGRESS_ACCUMULATION_MAX: u64 = 200;
// loadingbg.xml donne max=100 ; sa relation à UI+0xcd0 n'est pas démontrée.
const PROGRESS_MAX: f32 = 100.0;
// Densité de l'appareil de l'essai propriétaire : `adb shell wm density` y a
// répondu 180 ppp (research/58, § « Accès et diagnostic d'interaction »), soit
// 1,125 px par dp/sp. Ce facteur ne sert plus à convertir le layout — les
// attributs AXML ne collent pas à l'écran mesuré (200 dp de barre dans
// `loadingbg.xml` contre 844 px réels, U067) — mais il reste la référence de
// lecture des dp/sp.
const _DENSITY_PX_PER_DP: f32 = 180.0 / 160.0;
// **Capture propriétaire de l'écran de chargement de l'original** (hors dépôt),
// prise sous Waydroid le 30 décembre : 1914×1048, soit `wm size` = 1918×1052
// moins 4 px de bord (research/58). C'est le dénominateur des fractions : ces
// rapports seuls se transportent sur une fenêtre de 960, 955 ou 1280 px.
// La capture fait foi contre `loadingbg.xml` (200 dp de barre), qui ne colle pas
// à ce que l'original affiche réellement : voir research/234 et U067.
const CAPTURE_WIDTH_PX: f32 = 1914.0;
// Barre mesurée blanche, x 534→1377, y 999→1020 : 844 × 22 px, coins de ~3 px
// (première et dernière ligne décalées de 1 px, ±1 px de précision).
const BAR_WIDTH_RATIO: f32 = 844.0 / CAPTURE_WIDTH_PX;
const BAR_HEIGHT_RATIO: f32 = 22.0 / CAPTURE_WIDTH_PX;
const BAR_RADIUS_RATIO: f32 = 3.0 / CAPTURE_WIDTH_PX;
// Marge sous la barre : elle finit à y 1020, l'image fait 1048 → 27 px.
const BAR_BOTTOM_MARGIN_RATIO: f32 = 27.0 / CAPTURE_WIDTH_PX;
// Écran studios : la seule source est une **capture propriétaire hors dépôt**
// de l'original sous Waydroid, pas un asset de l'APK (recherche 179). Le bloc
// logos y mesure 1361 px de large dans un viewport de jeu de 1863 px, soit
// 1361/1863 = 0,730541 de la largeur de l'écran. La hauteur n'est jamais une
// constante : elle suit le ratio de l'image chargée. Fichier : `splash/studios.png`.
const STUDIOS_BLOCK_VIEWPORT_WIDTH: f32 = 1863.0;
const STUDIOS_BLOCK_WIDTH: f32 = 1361.0;
const STUDIOS_BLOCK_WIDTH_RATIO: f32 = STUDIOS_BLOCK_WIDTH / STUDIOS_BLOCK_VIEWPORT_WIDTH;
// loadingbg.xml : texte blanc 12 sp → 13,5 px, padding et marge basse de
// 8 dp → 9,0 px, convertis par la densité de l'appareil puis rapportés à la
// largeur de l'écran d'origine.
// 12 sp × 1,125 = 13,5 px, soit 0,70 % de 1918 px ; `measure_text` prend un
// `u16` et `draw_text` un `f32`, on arrondit donc la taille à l'entier voisin
// pour que la mesure et le dessin restent identiques.
// **Mesuré à l'écran, pas déduit du layout.** La capture montre la phrase
// entière sur 866 px de large (x 519→1384, 45,25 % de la largeur) et une bande
// de glyphes de 14 px (y 952→965). Notre rendu réel, capturé sur une fenêtre de
// 1920×1080 avec la police par défaut de macroquad, donnait 591 px de texte
// pour 14 px de corps : il faut donc 14 × 866/589 = **20,5 px** de corps à
// 1914 px de large. La valeur « 12 sp × 1,125 = 13,5 px » du lot -1 était trop
// petite (research/234).
const TEXT_SIZE_RATIO: f32 = 20.5 / CAPTURE_WIDTH_PX;
// `draw_text` place `y` sur la **ligne de base** (le glyphe monte depuis y, cf.
// macroquad `text.rs` : `dest_y = y - glyph_scaled_h - offset_y`). La ligne de
// base mesurée est à y 966, la barre commence à 999 : 33 px d'écart, partagés
// comme dans `loadingbg.xml` (`padding` 8 dp + `layout_marginBottom` 8 dp).
const TEXT_PADDING_RATIO: f32 = 16.5 / CAPTURE_WIDTH_PX;
const TEXT_MARGIN_BOTTOM_RATIO: f32 = 16.5 / CAPTURE_WIDTH_PX;
// **Capitale et hauteur d'x relevées sur la même capture** (research/239) :
// capitale « P » y 952→965 = **14 px** (colonne x 519), hauteur d'x « a »
// y 956→965 = **10 px**, jambage du « y » jusqu'à y 969, ligne de base y 966.
// Le rapport x/capitale (0,714) et le « g » simple étage désignent **Roboto**,
// la police système Android (`sans-serif`) : l'APK ne fournit que les glyphes
// bitmap `fonts/glyph-map.json` (1_000/1_001), employés par d'autres écrans.
// Roboto : capitale = 1456/2048 = 0,7109 em, donc 14 px de capitale ⇒ 19,7 px
// de corps, ce qui recoupe les 20,5 px tirés de la largeur de la ligne.
const TEXT_CAP_HEIGHT_PX: f32 = 14.0;
const TEXT_X_HEIGHT_PX: f32 = 10.0;
const TEXT_REFERENCE_EM_PX: f32 = 19.7;
// La phrase entière couvre x 519→1378 = **860 px** sur les 1914 px de la capture.
const TEXT_LINE_WIDTH_PX: f32 = 860.0;
// Avance de la ligne par px de corps **de notre police de rendu** (macroquad),
// mesurée sur notre propre capture : 591 px de large pour 14 px de corps sur
// une fenêtre de 1920×1080 (research/234). Elle diffère de Roboto d'environ
// 5 % : c'est l'écart de police qui reste ouvert (research/239, U068).
const TEXT_LINE_PER_EM: f32 = 591.0 / 14.0;

/// Grandeurs de l'écran de chargement pour une largeur de fenêtre donnée :
/// chaque valeur est une fraction de `BAR_WIDTH_RATIO` (relevée sur l'original
/// à 180 ppp) multipliée par la largeur réellement dessinée.
struct LoadingMetrics {
    bar_width: f32,
    bar_radius: f32,
    bar_height: f32,
    bar_bottom_margin: f32,
    text_size: u16,
    text_padding: f32,
    text_margin_bottom: f32,
    /// Hauteur de capitale déduite du corps, pour les tests de proportion.
    text_cap_height: f32,
    /// Largeur estimée de la ligne, pour les tests de proportion.
    text_line_width: f32,
}

fn loading_metrics(width: f32) -> LoadingMetrics {
    let width = width.max(1.0);
    let text_size = (width * TEXT_SIZE_RATIO).round().max(1.0) as u16;
    LoadingMetrics {
        bar_width: width * BAR_WIDTH_RATIO,
        bar_radius: width * BAR_RADIUS_RATIO,
        bar_height: width * BAR_HEIGHT_RATIO,
        bar_bottom_margin: width * BAR_BOTTOM_MARGIN_RATIO,
        text_size,
        text_padding: width * TEXT_PADDING_RATIO,
        text_margin_bottom: width * TEXT_MARGIN_BOTTOM_RATIO,
        text_cap_height: f32::from(text_size) * (TEXT_CAP_HEIGHT_PX / TEXT_REFERENCE_EM_PX),
        text_line_width: f32::from(text_size) * TEXT_LINE_PER_EM,
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Gameloft,
    Studios,
    Loading,
    P55,
}

pub struct Sequence {
    phase: Phase,
    phase_started_ms: u64,
}

impl Sequence {
    pub fn new(now_ms: u64) -> Self {
        Self {
            phase: Phase::Gameloft,
            phase_started_ms: now_ms,
        }
    }

    pub fn advance(&mut self, now_ms: u64) -> Phase {
        match self.phase {
            Phase::Gameloft
                if now_ms.saturating_sub(self.phase_started_ms) >= GAMELOFT_MIN_VISIBLE_MS =>
            {
                self.phase = Phase::Studios;
                self.phase_started_ms = now_ms;
            }
            Phase::Studios
                if now_ms.saturating_sub(self.phase_started_ms) >= STUDIOS_MIN_VISIBLE_MS =>
            {
                self.phase = Phase::Loading;
                self.phase_started_ms = now_ms;
            }
            Phase::Loading
                if now_ms.saturating_sub(self.phase_started_ms) >= LOADING_MIN_VISIBLE_MS
                    && self.progress_units(now_ms) >= PROGRESS_ACCUMULATION_MAX =>
            {
                self.phase = Phase::P55;
            }
            _ => {}
        }
        self.phase
    }

    pub fn progress_percent(&self, now_ms: u64) -> f32 {
        if self.phase != Phase::Loading {
            return 0.0;
        }
        self.progress_units(now_ms).min(PROGRESS_ACCUMULATION_MAX) as f32 * PROGRESS_MAX
            / PROGRESS_ACCUMULATION_MAX as f32
    }

    fn progress_units(&self, now_ms: u64) -> u64 {
        now_ms
            .saturating_sub(self.phase_started_ms)
            .saturating_mul(PROGRESS_RATE_PER_MS)
    }
}

pub struct EcranDemarrage {
    loading_background: Texture2D,
    loading_overlay: Texture2D,
    loading_text: String,
    /// Image de l'écran studios, si `splash/studios.png` est présent dans le
    /// cache local (capture propriétaire hors dépôt, recherche 179).
    studios: Option<Texture2D>,
}

impl EcranDemarrage {
    pub fn load(cache: &Path) -> Option<Self> {
        let loading = cache.join("splash/loading");
        let background = std::fs::read(loading.join("loading_bg.png")).ok()?;
        let overlay = std::fs::read(loading.join("data_downloader_background.9.png")).ok()?;
        let loading_text = std::fs::read_to_string(loading.join("banner.txt")).ok()?;
        Some(Self {
            loading_background: Texture2D::from_file_with_format(&background, None),
            loading_overlay: Texture2D::from_file_with_format(&overlay, None),
            loading_text,
            studios: studios_image_bytes(cache)
                .map(|bytes| Texture2D::from_file_with_format(&bytes, None)),
        })
    }

    /// Écran studios (logos Fox Digital Entertainment / Blue Sky Studios sur fond
    /// blanc). Le drawable correspondant **n'existe pas dans l'APK** : la seule
    /// source est la **capture propriétaire hors dépôt** de l'original sous
    /// Waydroid, découpée dans le cache local en `splash/studios.png`
    /// (recherche 179). `splash/logo.png` (`data_downloader_spash_logo.png`) est
    /// le logo GAMELOFT + « 25 » de `gi_layout_logo.xml`, pas cet écran, et n'est
    /// donc jamais peint ici. Sans le fichier : fond blanc seul (U014).
    pub fn draw_studios(&self) {
        clear_background(WHITE);
        let size = self.studios.as_ref().map(|t| (t.width(), t.height()));
        let Some(rect) = studios_block_geometry(vec2(screen_width(), screen_height()), size) else {
            return;
        };
        if let Some(studios) = &self.studios {
            draw_texture_ex(
                studios,
                rect.x,
                rect.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(rect.w, rect.h)),
                    ..Default::default()
                },
            );
        }
    }

    pub fn draw_loading(&self, progress: f32) {
        let width = screen_width().max(1.0);
        let height = screen_height().max(1.0);
        let screen = vec2(width, height);

        clear_background(WHITE);
        // L'observation propriétaire demande une image plein écran. Aucun
        // scaleType n'est déclaré dans loadingbg.xml ; le remplissage du viewport
        // est donc une association de rendu, pas une valeur Android prouvée.
        draw_texture_ex(
            &self.loading_background,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(screen),
                ..Default::default()
            },
        );
        draw_texture_ex(
            &self.loading_overlay,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(screen),
                ..Default::default()
            },
        );

        let metrics = loading_metrics(width);
        let bar = progress_bar_geometry(width, height);
        draw_rounded_rect(bar, WHITE, metrics.bar_radius);
        let fill_width = bar.w * (progress / PROGRESS_MAX).clamp(0.0, 1.0);
        if fill_width > 0.0 {
            draw_rounded_rect(
                Rect::new(bar.x, bar.y, fill_width, bar.h),
                Color::from_rgba(35, 149, 209, 255),
                metrics.bar_radius,
            );
            if fill_width > 2.0 && bar.h > 2.0 {
                draw_rounded_rect(
                    Rect::new(bar.x + 1.0, bar.y + 1.0, fill_width - 2.0, bar.h - 2.0),
                    Color::from_rgba(41, 172, 255, 255),
                    metrics.bar_radius - 1.0,
                );
            }
        }

        let text_width = measure_text(&self.loading_text, None, metrics.text_size, 1.0).width;
        let text_y = bar.y - metrics.text_margin_bottom - metrics.text_padding;
        draw_text(
            &self.loading_text,
            (width - text_width) * 0.5,
            text_y,
            f32::from(metrics.text_size),
            WHITE,
        );
    }
}

/// Octets de `splash/studios.png` s'il existe. Le fichier vient d'une capture
/// propriétaire hors dépôt : son absence n'est pas une erreur, l'écran studios
/// retombe alors sur le fond blanc sans inventer de repli (U014).
fn studios_image_bytes(cache: &Path) -> Option<Vec<u8>> {
    std::fs::read(cache.join("splash/studios.png"))
        .inspect_err(|err| {
            eprintln!(
                "splash/studios.png absent du cache local ({err}) : écran studios blanc (U014)."
            );
        })
        .ok()
}

/// Rectangle centré du bloc logos, largeur = 1361/1863 de la largeur de l'écran
/// (mesure de la capture) et hauteur déduite du ratio de l'image. `None` quand
/// l'image studios est absente : rien n'est peint au-delà du fond blanc.
fn studios_block_geometry(screen: Vec2, studios_size: Option<(f32, f32)>) -> Option<Rect> {
    let (width, height) = studios_size?;
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let block_width = screen.x * STUDIOS_BLOCK_WIDTH_RATIO;
    let block_height = block_width * height / width;
    Some(Rect::new(
        (screen.x - block_width) * 0.5,
        (screen.y - block_height) * 0.5,
        block_width,
        block_height,
    ))
}

fn progress_bar_geometry(width: f32, height: f32) -> Rect {
    let metrics = loading_metrics(width);
    Rect::new(
        (width - metrics.bar_width) * 0.5,
        height - metrics.bar_bottom_margin - metrics.bar_height,
        metrics.bar_width,
        metrics.bar_height,
    )
}

fn draw_rounded_rect(rect: Rect, color: Color, radius: f32) {
    let radius = radius.min(rect.w * 0.5).min(rect.h * 0.5);
    draw_rectangle(
        rect.x + radius,
        rect.y,
        (rect.w - radius * 2.0).max(0.0),
        rect.h,
        color,
    );
    draw_rectangle(
        rect.x,
        rect.y + radius,
        rect.w,
        (rect.h - radius * 2.0).max(0.0),
        color,
    );
    for (x, y) in [
        (rect.x + radius, rect.y + radius),
        (rect.x + rect.w - radius, rect.y + radius),
        (rect.x + radius, rect.y + rect.h - radius),
        (rect.x + rect.w - radius, rect.y + rect.h - radius),
    ] {
        draw_circle(x, y, radius, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_phases_keep_each_screen_visible_for_at_least_one_second() {
        let mut sequence = Sequence::new(50);

        assert_eq!(format!("{:?}", sequence.advance(1_049)), "Gameloft");
        assert_eq!(format!("{:?}", sequence.advance(1_050)), "Studios");
        assert_eq!(format!("{:?}", sequence.advance(2_049)), "Studios");
        assert_eq!(format!("{:?}", sequence.advance(2_050)), "Loading");
        assert_eq!(sequence.progress_percent(2_250), 100.0);
        assert_eq!(format!("{:?}", sequence.advance(3_049)), "Loading");
        assert_eq!(format!("{:?}", sequence.advance(3_050)), "P55");
    }

    #[test]
    fn startup_phase_order_is_gameloft_studios_loading_p55() {
        let mut sequence = Sequence::new(0);
        let mut seen = vec![format!("{:?}", sequence.advance(0))];
        for now in [1_000_u64, 2_000, 3_000] {
            let phase = format!("{:?}", sequence.advance(now));
            if seen.last().map(String::as_str) != Some(phase.as_str()) {
                seen.push(phase);
            }
        }
        assert_eq!(seen, vec!["Gameloft", "Studios", "Loading", "P55"]);
    }

    #[test]
    fn loading_bar_is_centered_and_anchored_to_the_bottom_margin() {
        let bar = progress_bar_geometry(1_280.0, 720.0);

        assert!((bar.w - 564.431).abs() < 0.01, "largeur {}", bar.w);
        assert!((bar.h - 14.713).abs() < 0.01, "hauteur {}", bar.h);
        assert!((bar.x - (1_280.0 - bar.w) * 0.5).abs() < 0.001);
        assert!((bar.y - (720.0 - 18.056 - bar.h)).abs() < 0.01, "y {}", bar.y);
        // Ligne de base du texte à 33,0 px au-dessus de la barre.
        let metrics = loading_metrics(1_280.0);
        assert!((metrics.text_margin_bottom + metrics.text_padding - 22.07).abs() < 0.01);
    }

    // Fractions mesurées sur la capture de l'écran de chargement de l'original
    // (1914×1048) : barre 844 px → 44,096 %, hauteur 22 px → 1,149 %, coins
    // 3 px → 0,157 %, marge basse 27 px → 1,411 %, écart texte-barre 33 px →
    // 1,724 % (16,5 px de chaque côté), texte 866 px de large → corps 20,5 px
    // → 1,071 %.
    #[test]
    fn loading_bar_and_text_stay_the_same_share_of_the_screen_width() {
        for (width, height) in [(960.0_f32, 600.0_f32), (955.0, 522.0), (1_280.0, 720.0)] {
            let metrics = loading_metrics(width);
            let bar = progress_bar_geometry(width, height);
            let percent = |value: f32| value / width * 100.0;

            assert!(
                (percent(bar.w) - 44.096).abs() < 0.02,
                "barre {} % sur {width}",
                percent(bar.w)
            );
            assert!(
                (percent(metrics.bar_height) - 1.149).abs() < 0.02,
                "hauteur {} % sur {width}",
                percent(metrics.bar_height)
            );
            assert!(
                (percent(metrics.bar_radius) - 0.157).abs() < 0.01,
                "coins {} % sur {width}",
                percent(metrics.bar_radius)
            );
            assert!(
                (percent(metrics.bar_bottom_margin) - 1.411).abs() < 0.02,
                "marge basse {} % sur {width}",
                percent(metrics.bar_bottom_margin)
            );
            assert!(
                (percent(metrics.text_padding) - 0.862).abs() < 0.02,
                "padding texte {} % sur {width}",
                percent(metrics.text_padding)
            );
            assert!(
                (percent(metrics.text_margin_bottom) - 0.862).abs() < 0.02,
                "marge texte {} % sur {width}",
                percent(metrics.text_margin_bottom)
            );
            // Le texte est arrondi au pixel entier (measure_text prend un u16) :
            // 10 px sur 960 et 955, 14 px sur 1280, soit 1,071 % ± 0,04.
            let text_percent = percent(f32::from(metrics.text_size));
            assert!(
                (text_percent - 1.071).abs() < 0.05,
                "texte {} px = {text_percent} % sur {width}",
                metrics.text_size
            );
            assert_eq!(metrics.text_size, if width > 1_100.0 { 14 } else { 10 });
            assert!((bar.x - (width - bar.w) * 0.5).abs() < 0.001);
            assert!((bar.y - (height - metrics.bar_bottom_margin - bar.h)).abs() < 0.001);
        }
    }

    // Mesure de la capture : bloc 1361x216 dans un viewport de jeu 1863x1048.
    const MEASURED_STUDIOS_SIZE: (f32, f32) = (1361.0, 216.0);

    // Mesures de la capture de référence du 31 décembre (research/239) :
    // barre 844 × 22 px, capitale 14 px, ligne de texte 860 px, ligne de base
    // à 33 px de la barre, sur 1914 px de large. Deux tailles d'écran.
    #[test]
    fn loading_bar_cap_height_and_text_line_keep_the_reference_share_on_two_screens() {
        for (width, height) in [(960.0_f32, 600.0_f32), (1_280.0, 720.0)] {
            let metrics = loading_metrics(width);
            let bar = progress_bar_geometry(width, height);
            let percent = |value: f32| value / width * 100.0;
            let reference = |px: f32| px / CAPTURE_WIDTH_PX * 100.0;

            assert!(
                (percent(bar.w) - 44.096).abs() < 0.02,
                "barre {} % sur {width}",
                percent(bar.w)
            );
            // La hauteur d'x de la référence tient dans le rapport mesuré.
            assert!((TEXT_X_HEIGHT_PX / TEXT_CAP_HEIGHT_PX - 0.714).abs() < 0.01);
            // Capitale : 14 / 1914 = 0,731 % de la largeur. Le corps est arrondi
            // à l'entier le plus proche, d'où 0,06 % de tolérance.
            assert!(
                (percent(metrics.text_cap_height) - reference(TEXT_CAP_HEIGHT_PX)).abs() < 0.06,
                "capitale {} % sur {width}",
                percent(metrics.text_cap_height)
            );
            // Ligne de texte : 860 / 1914 = 44,93 %. L'arrondi du corps à
            // l'entier (±0,5 px sur 10 ou 14 px) pèse jusqu'à 3 % : tolérance 2.
            assert!(
                (percent(metrics.text_line_width) - reference(TEXT_LINE_WIDTH_PX)).abs() < 2.0,
                "ligne {} % sur {width}",
                percent(metrics.text_line_width)
            );
            // Ligne de base à 33 px de la barre : 1,724 % de la largeur.
            assert!(
                (percent(metrics.text_padding + metrics.text_margin_bottom) - 1.724).abs() < 0.02
            );
        }
    }

    #[test]
    fn studios_block_uses_the_measured_width_ratio_on_a_960x600_screen() {
        let rect = studios_block_geometry(vec2(960.0, 600.0), Some(MEASURED_STUDIOS_SIZE))
            .expect("image studios présente");

        assert!((rect.w - 701.32).abs() < 0.01, "largeur {}", rect.w);
        assert!((rect.h - 111.30).abs() < 0.01, "hauteur {}", rect.h);
        assert!((rect.x - (960.0 - rect.w) * 0.5).abs() < 0.001);
        assert!((rect.y - (600.0 - rect.h) * 0.5).abs() < 0.001);
    }

    #[test]
    fn studios_block_stays_centered_on_a_955x522_screen() {
        let rect = studios_block_geometry(vec2(955.0, 522.0), Some(MEASURED_STUDIOS_SIZE))
            .expect("image studios présente");

        assert!((rect.w - 697.66).abs() < 0.01, "largeur {}", rect.w);
        assert!((rect.h - 110.72).abs() < 0.01, "hauteur {}", rect.h);
        assert!(rect.x > 0.0 && rect.x + rect.w < 955.0);
        assert!(rect.y > 0.0 && rect.y + rect.h < 522.0);
    }

    #[test]
    fn studios_screen_stays_blank_when_the_image_is_absent() {
        assert!(studios_block_geometry(vec2(960.0, 600.0), None).is_none());
        assert!(studios_block_geometry(vec2(960.0, 600.0), Some((0.0, 216.0))).is_none());
    }

    #[test]
    fn studios_image_is_read_from_the_local_cache_only_when_present() {
        let empty = std::env::temp_dir().join("reborn-studios-absent");
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(empty.join("splash")).expect("dossier temporaire");
        assert!(studios_image_bytes(&empty).is_none());

        let with_file = std::env::temp_dir().join("reborn-studios-present");
        let _ = std::fs::remove_dir_all(&with_file);
        std::fs::create_dir_all(with_file.join("splash")).expect("dossier temporaire");
        std::fs::write(with_file.join("splash/studios.png"), b"png").expect("écriture");
        assert_eq!(
            studios_image_bytes(&with_file).as_deref(),
            Some(&b"png"[..])
        );

        let _ = std::fs::remove_dir_all(&empty);
        let _ = std::fs::remove_dir_all(&with_file);
    }
}
