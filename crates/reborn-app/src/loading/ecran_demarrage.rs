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
// loadingbg.xml : largeur 200 dp, marge basse 16 dp.
const BAR_WIDTH: f32 = 200.0;
// progress_bar_blue.xml : coins de 2 dp. La hauteur d'origine reste wrap_content.
const BAR_RADIUS: f32 = 2.0;
const BAR_HEIGHT: f32 = BAR_RADIUS * 2.0;
const BAR_BOTTOM_MARGIN: f32 = 16.0;
// loadingbg.xml : texte blanc 12 sp, padding et marge basse de 8 dp.
const TEXT_SIZE: u16 = 12;
const TEXT_PADDING: f32 = 8.0;
const TEXT_MARGIN_BOTTOM: f32 = 8.0;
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
    studios_logo: Texture2D,
    loading_background: Texture2D,
    loading_overlay: Texture2D,
    loading_text: String,
}

impl EcranDemarrage {
    pub fn load(cache: &Path) -> Option<Self> {
        let studios_logo = std::fs::read(cache.join("splash/logo.png")).ok()?;
        let loading = cache.join("splash/loading");
        let background = std::fs::read(loading.join("loading_bg.png")).ok()?;
        let overlay = std::fs::read(loading.join("data_downloader_background.9.png")).ok()?;
        let loading_text = std::fs::read_to_string(loading.join("banner.txt")).ok()?;
        Some(Self {
            studios_logo: Texture2D::from_file_with_format(&studios_logo, None),
            loading_background: Texture2D::from_file_with_format(&background, None),
            loading_overlay: Texture2D::from_file_with_format(&overlay, None),
            loading_text,
        })
    }

    pub fn draw_studios(&self) {
        let width = screen_width().max(1.0);
        let height = screen_height().max(1.0);
        let texture_width = self.studios_logo.width().max(1.0);
        let texture_height = self.studios_logo.height().max(1.0);
        // Le propriétaire observe ces logos centrés sur blanc. L'image entière
        // est conservée, à 50 % de la hauteur observée, sans recadrage.
        let scale = (height * 0.5 / texture_height).min(width / texture_width);
        let dest = vec2(texture_width * scale, texture_height * scale);
        clear_background(WHITE);
        draw_texture_ex(
            &self.studios_logo,
            (width - dest.x) * 0.5,
            (height - dest.y) * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(dest),
                ..Default::default()
            },
        );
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

        let bar = progress_bar_geometry(width, height);
        draw_rounded_rect(bar, WHITE, BAR_RADIUS);
        let fill_width = bar.w * (progress / PROGRESS_MAX).clamp(0.0, 1.0);
        if fill_width > 0.0 {
            draw_rounded_rect(
                Rect::new(bar.x, bar.y, fill_width, bar.h),
                Color::from_rgba(35, 149, 209, 255),
                BAR_RADIUS,
            );
            if fill_width > 2.0 && bar.h > 2.0 {
                draw_rounded_rect(
                    Rect::new(bar.x + 1.0, bar.y + 1.0, fill_width - 2.0, bar.h - 2.0),
                    Color::from_rgba(41, 172, 255, 255),
                    BAR_RADIUS - 1.0,
                );
            }
        }

        let text_width = measure_text(&self.loading_text, None, TEXT_SIZE, 1.0).width;
        let text_y = bar.y - TEXT_MARGIN_BOTTOM - TEXT_PADDING;
        draw_text(
            &self.loading_text,
            (width - text_width) * 0.5,
            text_y,
            f32::from(TEXT_SIZE),
            WHITE,
        );
    }
}

fn progress_bar_geometry(width: f32, height: f32) -> Rect {
    Rect::new(
        (width - BAR_WIDTH) * 0.5,
        height - BAR_BOTTOM_MARGIN - BAR_HEIGHT,
        BAR_WIDTH,
        BAR_HEIGHT,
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
    fn loading_bar_is_centered_and_anchored_to_the_bottom_margin() {
        let bar = progress_bar_geometry(1_280.0, 720.0);

        assert_eq!(bar, Rect::new(540.0, 700.0, 200.0, 4.0));
    }
}
