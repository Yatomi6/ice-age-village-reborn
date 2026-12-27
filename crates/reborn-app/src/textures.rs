//! Local atlas handling. Never write the converted pixels back to the cache.
use macroquad::prelude::*;

pub(super) fn prepare(image: &mut Image, format: Option<u16>) {
    if format == Some(0x4444) {
        image.bytes = reborn_formats::font::magenta_key_to_alpha(std::mem::take(&mut image.bytes));
    }
}

use super::{blob_name, draw_label, screen_view, Align, Atlas, RenderFont};
use reborn_core::anim::module_placement;
use reborn_formats::bsprite::{BspriteHeader, Module};

pub(super) fn filter_mode(name: &str) -> FilterMode {
    let stem = name
        .rsplit_once('.')
        .map_or(name, |(stem, _)| stem)
        .replace(".pak_", "_");
    if stem.starts_with("1_") {
        FilterMode::Nearest
    } else {
        FilterMode::Linear
    }
}

fn source(module: &Module, size: [f32; 2]) -> Option<Rect> {
    let &Module::Image { x, y, w, h } = module else {
        return None;
    };
    let rect = Rect::new(x as f32, y as f32, w as f32, h as f32);
    (x >= 0 && y >= 0 && w > 0 && h > 0 && rect.right() <= size[0] && rect.bottom() <= size[1])
        .then_some(rect)
}

#[derive(Clone, Copy)]
struct Sprite<'a>(&'a Texture2D, Rect);

impl Sprite<'_> {
    fn draw(self, dst: Rect) {
        self.tinted(dst, WHITE);
    }

    fn contained(self, dst: Rect, tint: Color) {
        let scale = (dst.w / self.1.w).min(dst.h / self.1.h);
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        let w = self.1.w * scale;
        let h = self.1.h * scale;
        self.tinted(
            Rect::new(dst.x + (dst.w - w) * 0.5, dst.y + (dst.h - h) * 0.5, w, h),
            tint,
        );
    }

    fn tinted(self, dst: Rect, tint: Color) {
        draw_texture_ex(
            self.0,
            dst.x,
            dst.y,
            tint,
            DrawTextureParams {
                source: Some(self.1),
                dest_size: Some(vec2(dst.w, dst.h)),
                ..Default::default()
            },
        );
    }

    fn nine_slice(self, dst: Rect, tint: Color) {
        let inset = self.1.w.min(self.1.h) * 0.22;
        for slice in nine_slice_parts(self.1, dst, inset) {
            if slice.source.w > 0.0
                && slice.source.h > 0.0
                && slice.dest.w > 0.0
                && slice.dest.h > 0.0
            {
                Sprite(self.0, slice.source).tinted(slice.dest, tint);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Slice {
    source: Rect,
    dest: Rect,
}

fn nine_slice_parts(source: Rect, dest: Rect, inset: f32) -> [Slice; 9] {
    let inset_x = inset.clamp(0.0, source.w * 0.5);
    let inset_y = inset.clamp(0.0, source.h * 0.5);
    let scale = (dest.w / source.w).min(dest.h / source.h).max(0.0);
    let dest_inset_x = (inset_x * scale).min(dest.w * 0.5);
    let dest_inset_y = (inset_y * scale).min(dest.h * 0.5);
    let sx = [
        source.x,
        source.x + inset_x,
        source.right() - inset_x,
        source.right(),
    ];
    let sy = [
        source.y,
        source.y + inset_y,
        source.bottom() - inset_y,
        source.bottom(),
    ];
    let dx = [
        dest.x,
        dest.x + dest_inset_x,
        dest.right() - dest_inset_x,
        dest.right(),
    ];
    let dy = [
        dest.y,
        dest.y + dest_inset_y,
        dest.bottom() - dest_inset_y,
        dest.bottom(),
    ];
    std::array::from_fn(|i| {
        let col = i % 3;
        let row = i / 3;
        Slice {
            source: Rect::new(
                sx[col],
                sy[row],
                sx[col + 1] - sx[col],
                sy[row + 1] - sy[row],
            ),
            dest: Rect::new(
                dx[col],
                dy[row],
                dx[col + 1] - dx[col],
                dy[row + 1] - dy[row],
            ),
        }
    })
}

pub(super) struct Skin<'a> {
    ui: Option<&'a Atlas>,
    snow: Option<Sprite<'a>>,
    forest: Option<Sprite<'a>>,
    logo: Option<Sprite<'a>>,
}

fn module(atlas: &Atlas, index: usize) -> Option<Sprite<'_>> {
    let header = atlas.header.as_ref()?;
    if [header.width as f32, header.height as f32] != [atlas.w, atlas.h] {
        return None;
    }
    Some(Sprite(
        &atlas.texture,
        source(header.modules.get(index)?, [atlas.w, atlas.h])?,
    ))
}

impl<'a> Skin<'a> {
    // Module IDs identified visually in local cache sheets; confidence is
    // recorded in docs/progress/ui-1to1.md.
    pub(super) fn new(atlases: &'a [Atlas]) -> Self {
        let find = |id: &str| {
            atlases.iter().find(|a| {
                a.name
                    .strip_suffix(".png")
                    .is_some_and(|s| blob_name(s) == id)
            })
        };
        Self {
            ui: find("24_004.bin"),
            snow: find("17_000.bin").and_then(|a| module(a, 12)),
            forest: find("30_003.bin").and_then(|a| module(a, 2)),
            // Optional loose PNG. No verified BSPRITE logo in I2.
            logo: atlases
                .iter()
                .find(|a| a.name == "title-logo.png")
                .map(|a| Sprite(&a.texture, Rect::new(0., 0., a.w, a.h))),
        }
    }

    pub(super) fn title(
        &self,
        atlases: &[Atlas],
        font: Option<&RenderFont>,
        title: &str,
        prompt: &str,
    ) {
        let has_logo = self.title_background();
        if let (Some(f), Some(view)) = (font, screen_view(screen_width(), screen_height())) {
            if !has_logo {
                let w1 = f.line_width(title).max(1.0);
                let scale = (screen_width() * 0.85 / w1).min(2.4);
                draw_label(
                    atlases,
                    &[],
                    view,
                    f,
                    title,
                    [screen_width() / 2.0, screen_height() * 0.30],
                    scale,
                    Color::from_rgba(255, 244, 214, 255),
                    Align::Center,
                );
            }
            draw_label(
                atlases,
                &[],
                view,
                f,
                prompt,
                [screen_width() / 2.0, screen_height() * 0.58],
                (screen_width() * 0.85 / f.line_width(prompt).max(1.)).min(1.),
                Color::from_rgba(180, 220, 255, 255),
                Align::Center,
            );
        } else {
            for (text, y) in [(title, 0.30), (prompt, 0.58)] {
                if has_logo && y == 0.30 {
                    continue;
                }
                let width = measure_text(text, None, 24, 1.).width;
                draw_text(
                    text,
                    (screen_width() - width) / 2.,
                    screen_height() * y,
                    24.,
                    WHITE,
                );
            }
        }
    }

    pub(super) fn loading_background(&self) {
        let (w, h) = (screen_width(), screen_height());
        if let Some(bg) = self.forest {
            let scale = (w / bg.1.w).max(h / bg.1.h);
            bg.draw(centered(w * 0.5, h * 0.5, bg.1.w * scale, bg.1.h * scale));
            draw_rectangle(0., 0., w, h, Color::new(0., 0.07, 0.16, 0.38));
        }
    }

    fn title_background(&self) -> bool {
        self.loading_background();
        let (w, h) = (screen_width(), screen_height());
        if let Some(logo) = self.logo {
            let scale = (w * 0.8 / logo.1.w).min(h * 0.42 / logo.1.h);
            logo.draw(centered(
                w * 0.5,
                h * 0.3,
                logo.1.w * scale,
                logo.1.h * scale,
            ));
            return true;
        }
        false
    }

    // Repeat a rectangular snow module, locked to the projected map origin.
    pub(super) fn ground(&self, x: f32, y: f32, scale: f32) -> bool {
        let Some(tile) = self.snow else { return false };
        let w = (tile.1.w * scale).clamp(128., 2048.);
        let h = (w * tile.1.h / tile.1.w).max(32.);
        let mut ty = y.rem_euclid(h) - h;
        while ty < screen_height() {
            let mut tx = x.rem_euclid(w) - w;
            while tx < screen_width() {
                tile.draw(Rect::new(
                    tx.round(),
                    ty.round(),
                    (tx + w).round() - tx.round(),
                    (ty + h).round() - ty.round(),
                ));
                tx += w;
            }
            ty += h;
        }
        true
    }

    pub(super) fn panel(&self, dst: Rect, tint: Color) -> bool {
        let Some(sprite) = self.ui.and_then(|a| module(a, 471)) else {
            return false;
        };
        sprite.nine_slice(dst, tint);
        true
    }

    #[allow(dead_code)]
    pub(super) fn bar(&self, dst: Rect) {
        if let Some(sprite) = self.ui.and_then(|a| module(a, 366)) {
            sprite.nine_slice(dst, WHITE);
        } else {
            draw_rectangle(
                dst.x,
                dst.y,
                dst.w,
                dst.h,
                Color::from_rgba(18, 32, 52, 210),
            );
        }
    }

    // Existing R7 plate. Tint is client feedback, not a decoded state map.
    pub(super) fn control(&self, dst: Rect, tint: Color) {
        if let Some(sprite) = self.ui.and_then(|a| module(a, 471)) {
            sprite.nine_slice(dst, tint);
        } else {
            draw_rectangle(
                dst.x,
                dst.y,
                dst.w,
                dst.h,
                super::with_alpha(Color::from_rgba(20, 44, 86, 235), tint.a * tint.r),
            );
        }
    }

    pub(super) fn plate(&self, dst: Rect) {
        if !self.panel(dst, WHITE) {
            draw_rectangle(
                dst.x,
                dst.y,
                dst.w,
                dst.h,
                Color::from_rgba(20, 44, 86, 235),
            );
        }
    }

    pub(super) fn currency(&self, acorn: bool, x: f32, y: f32, r: f32, fallback: Color) {
        let dst = centered(x, y, 3.2 * r, 3.2 * r);
        if let Some(sprite) = self.ui.and_then(|a| module(a, if acorn { 2 } else { 467 })) {
            sprite.contained(dst, WHITE);
        } else {
            draw_circle(x, y, r, fallback);
        }
    }

    #[allow(dead_code)]
    pub(super) fn button(&self, goals: bool, dst: Rect) {
        if let Some(sprite) = self.ui.and_then(|a| module(a, if goals { 16 } else { 14 })) {
            sprite.nine_slice(dst, WHITE);
        } else {
            draw_rectangle(
                dst.x,
                dst.y,
                dst.w,
                dst.h,
                if goals { ORANGE } else { BLUE },
            );
        }
    }

    #[allow(dead_code)]
    pub(super) fn badge(&self, dst: Rect) {
        if let Some(sprite) = self.ui.and_then(|a| module(a, 27)) {
            sprite.contained(dst, WHITE);
        } else {
            draw_circle(
                dst.x + dst.w / 2.,
                dst.y + dst.h / 2.,
                dst.w.min(dst.h) / 2.,
                BLUE,
            );
        }
    }

    /// Dessine une frame du sprite HUD `4` = `24_004` (`research/68 §10`).
    /// `origin` est l'origine logique de la fiche (hauteur 640) ; `scale` vaut
    /// `H_écran / 640` (`74409c`). Les modules d'une frame sont placés à
    /// `origin + déplacement FModule` comme `reborn_render::compose`.
    pub(super) fn hud_frame(&self, frame: usize, origin: [f32; 2], scale: f32, tint: Color) -> bool {
        let Some(atlas) = self.ui else { return false };
        let Some(header) = atlas.header.as_ref() else {
            return false;
        };
        if [header.width as f32, header.height as f32] != [atlas.w, atlas.h] {
            return false;
        }
        for part in frame_parts(header, frame) {
            let x = (origin[0] + part.offset[0]) * scale;
            let y = (origin[1] + part.offset[1]) * scale;
            let w = part.size[0] * scale;
            let h = part.size[1] * scale;
            if let Some(c) = part.fill {
                // Module rempli (0xFE, ARGB) : fond bleu des barres et des
                // boutons de 24_004 (research/63 §Rendu, élevée).
                draw_rectangle(
                    x,
                    y,
                    w,
                    h,
                    Color::new(
                        c.r * tint.r,
                        c.g * tint.g,
                        c.b * tint.b,
                        c.a * tint.a,
                    ),
                );
                continue;
            }
            let flipped = part.flags & 4 != 0;
            let (dest, rotation, pivot) = if flipped {
                let center = vec2(x + w * 0.5, y + h * 0.5);
                (
                    Rect::new(center.x - h * 0.5, center.y - w * 0.5, h, w),
                    std::f32::consts::FRAC_PI_2,
                    Some(center),
                )
            } else {
                (Rect::new(x, y, w, h), 0.0, None)
            };
            draw_texture_ex(
                &atlas.texture,
                dest.x,
                dest.y,
                tint,
                DrawTextureParams {
                    source: Some(part.source),
                    dest_size: Some(vec2(w, h)),
                    rotation,
                    flip_x: part.flags & 1 != 0,
                    flip_y: part.flags & 2 != 0,
                    pivot,
                },
            );
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FramePart {
    source: Rect,
    offset: [f32; 2],
    size: [f32; 2],
    flags: u8,
    fill: Option<Color>,
}

/// Modules image d'une frame BSPRITE, placement parent 0 (`module_placement`,
/// `research/63 §Rendu`, élevée). Index emballé `module + (flags>>6)<<8`.
fn frame_parts(header: &BspriteHeader, index: usize) -> Vec<FramePart> {
    let Some(frame) = header.frames.get(index) else {
        return Vec::new();
    };
    let start = usize::from(frame.first_fmodule);
    let Some(fmodules) = header
        .fmodules
        .get(start..start + usize::from(frame.fmodule_count))
    else {
        return Vec::new();
    };
    let mut parts = Vec::with_capacity(fmodules.len());
    for &fm in fmodules {
        let packed = reborn_core::anim::packed_index(fm.module, fm.flags);
        let Some(module) = header.modules.get(packed) else {
            continue;
        };
        match *module {
            Module::Image { x, y, w, h } => {
                if x < 0
                    || y < 0
                    || w == 0
                    || h == 0
                    || x as i32 + w as i32 > header.width as i32
                    || y as i32 + h as i32 > header.height as i32
                {
                    continue;
                }
                let (offset, flags) = module_placement(fm, [w, h], 0);
                parts.push(FramePart {
                    source: Rect::new(x as f32, y as f32, w as f32, h as f32),
                    offset: [offset[0] as f32, offset[1] as f32],
                    size: [w as f32, h as f32],
                    flags,
                    fill: None,
                });
            }
            Module::FillRect { color, w, h } => {
                if w == 0 || h == 0 {
                    continue;
                }
                let (offset, flags) = module_placement(fm, [w, h], 0);
                parts.push(FramePart {
                    source: Rect::new(0., 0., 0., 0.),
                    offset: [offset[0] as f32, offset[1] as f32],
                    size: [w as f32, h as f32],
                    flags,
                    fill: Some(Color::new(
                        ((color >> 16) & 0xff) as f32 / 255.,
                        ((color >> 8) & 0xff) as f32 / 255.,
                        (color & 0xff) as f32 / 255.,
                        ((color >> 24) & 0xff) as f32 / 255.,
                    )),
                });
            }
            _ => {}
        }
    }
    parts
}

fn centered(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x - w / 2., y - h / 2., w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyed_coverage_is_applied_once_only_to_4444() {
        let mut image = Image {
            bytes: vec![255, 0, 255, 255, 255, 85, 255, 255, 1, 2, 3, 255],
            width: 3,
            height: 1,
        };
        let original = image.bytes.clone();
        prepare(&mut image, None);
        prepare(&mut image, Some(0x8888));
        assert_eq!(image.bytes, original);
        prepare(&mut image, Some(0x4444));
        prepare(&mut image, Some(0x4444));
        assert_eq!(
            image.bytes,
            [255, 255, 255, 0, 255, 255, 255, 85, 1, 2, 3, 255]
        );
    }

    #[test]
    fn only_complete_nonempty_images() {
        let image = |x, w| Module::Image { x, y: 1, w, h: 3 };
        assert_eq!(
            source(&image(1, 3), [4., 4.]),
            Some(Rect::new(1., 1., 3., 3.))
        );
        for m in [
            image(-1, 1),
            image(1, 4),
            image(1, 0),
            Module::FillRect {
                color: 0,
                w: 1,
                h: 1,
            },
        ] {
            assert!(source(&m, [4., 4.]).is_none());
        }
    }
    #[test]
    fn partial_cache_needs_no_gpu_for_missing_sprites() {
        let skin = Skin::new(&[]);
        assert!(!skin.ground(0., 0., 1.));
        assert!(!skin.panel(centered(1., 1., 2., 2.), WHITE));
        assert_eq!(blob_name("24.pak_004"), blob_name("24_004"));
    }

    #[test]
    fn art_is_linear_and_bitmap_font_atlases_stay_nearest() {
        assert_eq!(filter_mode("1_000.png"), FilterMode::Nearest);
        assert_eq!(filter_mode("1_000.bin"), FilterMode::Nearest);
        assert_eq!(filter_mode("24_004.png"), FilterMode::Linear);
        assert_eq!(filter_mode("50.pak_000.bin"), FilterMode::Linear);
    }

    #[test]
    fn hud_frame_parts_use_packed_module_index_and_bounds() {
        use reborn_formats::bsprite::{FModule, Frame};
        let header = BspriteHeader {
            flags: 0,
            modules: vec![
                Module::Image { x: 1, y: 2, w: 3, h: 4 },
                Module::Image { x: 5, y: 6, w: 7, h: 8 },
            ],
            fmodules: vec![
                FModule { module: 0, x: -2, y: -3, flags: 0 },
                // flags 0x41 : module emballé 0x100 → hors table, ignoré.
                FModule { module: 1, x: 0, y: 0, flags: 0x41 },
            ],
            rects: vec![],
            frames: vec![Frame {
                first_fmodule: 0,
                fmodule_count: 2,
                rect_count: 0,
                bounds: None,
                collision: None,
            }],
            aframes: vec![],
            anims: vec![],
            width: 20,
            height: 20,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        };
        let parts = frame_parts(&header, 0);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].source, Rect::new(1., 2., 3., 4.));
        assert_eq!(parts[0].offset, [-2., -3.]);
        assert_eq!(parts[0].flags, 0);
        assert!(parts[0].fill.is_none());
        assert!(frame_parts(&header, 9).is_empty());
    }

    #[test]
    fn nine_slice_keeps_corners_fixed_and_fills_the_center() {
        let source = Rect::new(10., 20., 40., 30.);
        let dest = Rect::new(3., 5., 200., 80.);
        let slices = nine_slice_parts(source, dest, 6.);
        assert_eq!(slices[0].source, Rect::new(10., 20., 6., 6.));
        assert_eq!(slices[0].dest, Rect::new(3., 5., 16., 16.));
        assert_eq!(slices[4].source, Rect::new(16., 26., 28., 18.));
        assert_eq!(slices[4].dest, Rect::new(19., 21., 168., 48.));
        assert_eq!(slices[8].dest.right(), dest.right());
        assert_eq!(slices[8].dest.bottom(), dest.bottom());
    }
}
