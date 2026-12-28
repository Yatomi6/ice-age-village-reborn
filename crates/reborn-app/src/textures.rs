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

// Éviter que le filtrage linéaire mélange deux modules adjacents de l’atlas.
// Le rectangle se déplace d’un demi-texel vers l’intérieur : ses bords tombent
// sur les centres des texels de bord, jamais sur la frontière avec le voisin.
// Un module d’un seul texel se réduit à une largeur (ou hauteur) nulle : le
// quad échantillonne alors un seul texel au lieu de mélanger les deux voisins.
fn sample_rect(mut r: Rect) -> Rect {
    r.x += 0.5;
    r.w = (r.w - 1.).max(0.);
    r.y += 0.5;
    r.h = (r.h - 1.).max(0.);
    r
}

/// Boîte d'une image contenue dans `dst` sans déformation et centrée
/// (alignement). `None` pour une source ou une destination nulle.
fn contained_rect(dst: Rect, source: [f32; 2]) -> Option<Rect> {
    if source[0] <= 0.0 || source[1] <= 0.0 {
        return None;
    }
    let scale = (dst.w / source[0]).min(dst.h / source[1]);
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let w = source[0] * scale;
    let h = source[1] * scale;
    Some(Rect::new(
        dst.x + (dst.w - w) * 0.5,
        dst.y + (dst.h - h) * 0.5,
        w,
        h,
    ))
}

/// Multiplie une couleur de repli par la teinte d'état (canal par canal).
/// Remplace l'ancien `tint.a * tint.r` qui lisait le rouge comme alpha.
fn tint_color(base: Color, tint: Color) -> Color {
    Color::new(
        base.r * tint.r,
        base.g * tint.g,
        base.b * tint.b,
        base.a * tint.a,
    )
}

impl Sprite<'_> {
    fn draw(self, dst: Rect) {
        self.tinted(dst, WHITE);
    }

    fn contained(self, dst: Rect, tint: Color) {
        if let Some(fit) = contained_rect(dst, [self.1.w, self.1.h]) {
            self.tinted(fit, tint);
        }
    }

    fn tinted(self, dst: Rect, tint: Color) {
        draw_texture_ex(
            self.0,
            dst.x,
            dst.y,
            tint,
            DrawTextureParams {
                source: Some(sample_rect(self.1)),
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

/// Découpe en neuf tranches : coins à l’échelle, bords étirés, centre
/// rempli. Les marges ne dépassent jamais la moitié de la source ni de la
/// destination. Une source ou une destination nulle, négative ou non finie
/// ne produit ni taille négative ni coordonnée non finie : les tranches
/// correspondantes ont une taille nulle.
fn nine_slice_parts(source: Rect, dest: Rect, inset: f32) -> [Slice; 9] {
    let src_w = if source.w.is_finite() {
        source.w.max(0.)
    } else {
        0.
    };
    let src_h = if source.h.is_finite() {
        source.h.max(0.)
    } else {
        0.
    };
    let dest_w = if dest.w.is_finite() {
        dest.w.max(0.)
    } else {
        0.
    };
    let dest_h = if dest.h.is_finite() {
        dest.h.max(0.)
    } else {
        0.
    };
    let inset = if inset.is_finite() { inset.max(0.) } else { 0. };
    let inset_x = inset.min(src_w * 0.5);
    let inset_y = inset.min(src_h * 0.5);
    let scale = if src_w > 0. && src_h > 0. {
        (dest_w / src_w).min(dest_h / src_h).max(0.)
    } else {
        0.
    };
    let dest_inset_x = (inset_x * scale).min(dest_w * 0.5);
    let dest_inset_y = (inset_y * scale).min(dest_h * 0.5);
    let sx = [
        source.x,
        source.x + inset_x,
        source.x + src_w - inset_x,
        source.x + src_w,
    ];
    let sy = [
        source.y,
        source.y + inset_y,
        source.y + src_h - inset_y,
        source.y + src_h,
    ];
    let dx = [
        dest.x,
        dest.x + dest_inset_x,
        dest.x + dest_w - dest_inset_x,
        dest.x + dest_w,
    ];
    let dy = [
        dest.y,
        dest.y + dest_inset_y,
        dest.y + dest_h - dest_inset_y,
        dest.y + dest_h,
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
        let rects = ground_rects(
            [x, y],
            [tile.1.w, tile.1.h],
            scale,
            [screen_width(), screen_height()],
        );
        if rects.is_empty() {
            return false;
        }
        for rect in rects {
            tile.draw(rect);
        }
        true
    }

    pub(super) fn panel(&self, dst: Rect, tint: Color) -> bool {
        if !valid_dest(dst) {
            return false;
        }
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
            let base = Color::from_rgba(20, 44, 86, 235);
            let fill = tint_color(base, tint);
            draw_rectangle(dst.x, dst.y, dst.w, dst.h, fill);
        }
    }

    // Cache 24_004, inspection visuelle (M). Silhouette neutre tant
    // que le profil ne fournit pas un identifiant de portrait vérifié.
    pub(super) fn profile_icon(&self, dst: Rect) {
        let c = dst.center();
        draw_circle(c.x, c.y, dst.w * 0.34, SKYBLUE);
        if let Some(icon) = self.ui.and_then(|a| module(a, 32)) {
            icon.contained(centered(c.x, c.y, dst.w * 0.49, dst.h * 0.49), WHITE);
        }
    }

    pub(super) fn vip(&self, dst: Rect) {
        if let Some(plate) = self.ui.and_then(|a| module(a, 472)) {
            plate.tinted(
                centered(dst.center().x, dst.center().y, dst.w, dst.h * 0.79),
                WHITE,
            );
        }
        let x = dst.x + dst.h * 0.5;
        let y = dst.center().y;
        let r = dst.h * 0.5;
        draw_circle(x, y, r, GOLD);
        draw_circle(x, y, r * 0.92, Color::from_rgba(115, 40, 89, 255));
        for i in [-1., 0., 1.] {
            let tip = vec2(x + i * r * 0.68, y - r * (0.65 - i.abs() * 0.32));
            draw_triangle(
                tip,
                vec2(x - r * 0.44, y + r * 0.42),
                vec2(x + r * 0.44, y + r * 0.42),
                WHITE,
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
    /// Retourne vrai seulement si au moins un module valide est dessiné ;
    /// les cas absents, vides, ignorés ou partiels sont distincts dans
    /// `FrameOutcome` et consignés dans un journal borné (`report_frame_issue`).
    pub(super) fn hud_frame(
        &self,
        frame: usize,
        origin: [f32; 2],
        scale: f32,
        tint: Color,
    ) -> bool {
        let Some(atlas) = self.ui else {
            report_frame_issue(FrameOutcome::MissingAtlas, frame, 0, 0);
            return false;
        };
        let Some(header) = atlas.header.as_ref() else {
            report_frame_issue(FrameOutcome::MissingAtlas, frame, 0, 0);
            return false;
        };
        if [header.width as f32, header.height as f32] != [atlas.w, atlas.h] {
            report_frame_issue(FrameOutcome::MissingAtlas, frame, 0, 0);
            return false;
        }
        let plan = frame_plan(header, frame, scale);
        if plan.outcome != FrameOutcome::Rendered {
            report_frame_issue(plan.outcome, frame, plan.total, plan.ignored);
        }
        if !plan.outcome.drawn() {
            return false;
        }
        for part in plan.parts {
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
                    Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a * tint.a),
                );
                continue;
            }
            let t = part_transform(origin, part.offset, part.size, scale, part.flags);
            draw_texture_ex(
                &atlas.texture,
                t.origin[0],
                t.origin[1],
                tint,
                DrawTextureParams {
                    source: Some(sample_rect(part.source)),
                    dest_size: Some(vec2(t.size[0], t.size[1])),
                    rotation: t.rotation,
                    flip_x: part.flags & 1 != 0,
                    flip_y: part.flags & 2 != 0,
                    pivot: t.pivot.map(|p| vec2(p[0], p[1])),
                },
            );
        }
        true
    }
}

fn valid_dest(rect: Rect) -> bool {
    rect.w.is_finite() && rect.h.is_finite() && rect.w > 0. && rect.h > 0.
}

/// Rectangles entiers couvrant l’écran par répétition du module de sol, calés
/// sur l’origine projetée. Bornes client R7 : largeur `128..2048`, hauteur
/// minimale 32 (`docs/progress/textures-originales.md`, confiance basse sur
/// l’échelle). Chaque bord est arrondi au pixel et les tuiles voisines
/// partagent exactement ce bord : ni trou ni chevauchement à un zoom
/// fractionnaire. Entrée non finie, échelle ≤ 0 ou dimension nulle : aucun
/// rectangle (l’appelant garde son repli).
fn ground_rects(origin: [f32; 2], tile: [f32; 2], scale: f32, screen: [f32; 2]) -> Vec<Rect> {
    if !(scale.is_finite() && scale > 0.)
        || !origin[0].is_finite()
        || !origin[1].is_finite()
        || !tile[0].is_finite()
        || !tile[1].is_finite()
        || tile[0] <= 0.
        || tile[1] <= 0.
        || !screen[0].is_finite()
        || !screen[1].is_finite()
        || screen[0] <= 0.
        || screen[1] <= 0.
    {
        return Vec::new();
    }
    let w = (tile[0] * scale).clamp(128., 2048.);
    let h = (w * tile[1] / tile[0]).max(32.);
    if !(w.is_finite() && h.is_finite() && w > 0. && h > 0.) {
        return Vec::new();
    }
    let mut rects = Vec::new();
    let mut ty = origin[1].rem_euclid(h) - h;
    while ty < screen[1] {
        let mut tx = origin[0].rem_euclid(w) - w;
        while tx < screen[0] {
            rects.push(Rect::new(
                tx.round(),
                ty.round(),
                (tx + w).round() - tx.round(),
                (ty + h).round() - ty.round(),
            ));
            tx += w;
        }
        ty += h;
    }
    rects
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FramePart {
    source: Rect,
    offset: [f32; 2],
    size: [f32; 2],
    flags: u8,
    fill: Option<Color>,
}

/// État d'une frame HUD demandée, pour distinguer les causes d'absence ou
/// de rendu incomplet sans aucun contenu de fichier dans le journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrameOutcome {
    /// Atlas `24_004` absent, sans en-tête ou de dimensions incohérentes.
    MissingAtlas,
    /// Index de frame hors de l'en-tête.
    MissingFrame,
    /// Frame présente mais sans module (`fmodule_count == 0`).
    EmptyFrame,
    /// Modules présents mais tous ignorés (index hors bornes, variante non
    /// dessinée, image hors atlas ou de taille nulle).
    IgnoredModules,
    /// Certains modules ignorés, au moins un module valide dessiné.
    Partial,
    /// Tous les modules rendus, dessin valide.
    Rendered,
    /// Échelle non positive ou non finie : aucun dessin valide.
    NoVisibleDraw,
}

impl FrameOutcome {
    /// Vrai seulement si au moins un module valide est effectivement dessiné.
    fn drawn(self) -> bool {
        matches!(self, Self::Rendered | Self::Partial)
    }

    fn label(self) -> &'static str {
        match self {
            Self::MissingAtlas => "atlas absent",
            Self::MissingFrame => "frame absente",
            Self::EmptyFrame => "frame vide",
            Self::IgnoredModules => "modules ignores",
            Self::Partial => "rendu partiel",
            Self::Rendered => "rendue",
            Self::NoVisibleDraw => "echelle invalide",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct FramePlan {
    parts: Vec<FramePart>,
    total: usize,
    ignored: usize,
    outcome: FrameOutcome,
}

/// Modules image d'une frame BSPRITE, placement parent 0 (`module_placement`,
/// `research/63 §Rendu`, élevée). Index emballé `module + (flags>>6)<<8`.
/// Compte les modules ignorés et qualifie le résultat (`FrameOutcome`).
fn frame_plan(header: &BspriteHeader, index: usize, scale: f32) -> FramePlan {
    let invalid_scale = !scale.is_finite() || scale <= 0.;
    let empty = |outcome: FrameOutcome, total: usize, ignored: usize| FramePlan {
        parts: Vec::new(),
        total,
        ignored,
        outcome,
    };
    let Some(frame) = header.frames.get(index) else {
        return empty(FrameOutcome::MissingFrame, 0, 0);
    };
    let start = usize::from(frame.first_fmodule);
    let count = usize::from(frame.fmodule_count);
    if count == 0 {
        return empty(FrameOutcome::EmptyFrame, 0, 0);
    }
    let Some(fmodules) = header.fmodules.get(start..start.saturating_add(count)) else {
        return empty(FrameOutcome::IgnoredModules, count, count);
    };
    if fmodules.is_empty() {
        return empty(FrameOutcome::EmptyFrame, 0, 0);
    }
    let total = fmodules.len();
    let mut parts = Vec::with_capacity(total);
    let mut ignored = 0;
    for &fm in fmodules {
        let packed = reborn_core::anim::packed_index(fm.module, fm.flags);
        let Some(module) = header.modules.get(packed) else {
            ignored += 1;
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
                    ignored += 1;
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
                    ignored += 1;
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
            _ => ignored += 1,
        }
    }
    let outcome = if invalid_scale {
        FrameOutcome::NoVisibleDraw
    } else if parts.is_empty() {
        if ignored == 0 {
            FrameOutcome::EmptyFrame
        } else {
            FrameOutcome::IgnoredModules
        }
    } else if ignored > 0 {
        FrameOutcome::Partial
    } else {
        FrameOutcome::Rendered
    };
    FramePlan {
        parts,
        total,
        ignored,
        outcome,
    }
}

/// Nombre maximal de lignes de diagnostic pour les frames HUD.
const FRAME_ISSUE_LIMIT: usize = 8;

/// Journal borné des problèmes de frame : un message au plus par `(cause,
/// frame)` et au plus `limit` messages au total. Le texte ne contient que
/// la cause, l'index de frame et le nombre de modules ignorés : ni nom de
/// fichier, ni pixels, ni libellé du jeu.
#[derive(Default)]
struct IssueJournal {
    limit: usize,
    entries: Vec<(FrameOutcome, usize, String)>,
}

impl IssueJournal {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            entries: Vec::new(),
        }
    }

    fn record(
        &mut self,
        outcome: FrameOutcome,
        frame: usize,
        total: usize,
        ignored: usize,
    ) -> Option<String> {
        if self.entries.len() >= self.limit
            || self
                .entries
                .iter()
                .any(|(seen, seen_frame, _)| *seen == outcome && *seen_frame == frame)
        {
            return None;
        }
        let message = format!(
            "hud_frame {} frame {} ({}/{} ignore(s))",
            outcome.label(),
            frame,
            ignored,
            total
        );
        self.entries.push((outcome, frame, message.clone()));
        Some(message)
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

fn report_frame_issue(outcome: FrameOutcome, frame: usize, total: usize, ignored: usize) {
    use std::sync::{Mutex, OnceLock};
    static JOURNAL: OnceLock<Mutex<IssueJournal>> = OnceLock::new();
    let journal = JOURNAL.get_or_init(|| Mutex::new(IssueJournal::new(FRAME_ISSUE_LIMIT)));
    let message = journal
        .lock()
        .ok()
        .and_then(|mut journal| journal.record(outcome, frame, total, ignored));
    if let Some(message) = message {
        crate::diagnostics::log(2, format_args!("{message}"));
    }
}

/// Placement écran d'un module de frame BSPRITE : origine, taille locale,
/// rotation et pivot. Un module « miroir » (flag 4) tourne d'un quart de tour
/// autour du centre de sa boîte : la boîte tournée garde le même centre.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PartTransform {
    origin: [f32; 2],
    size: [f32; 2],
    rotation: f32,
    pivot: Option<[f32; 2]>,
}

fn part_transform(
    frame_origin: [f32; 2],
    offset: [f32; 2],
    size: [f32; 2],
    scale: f32,
    flags: u8,
) -> PartTransform {
    let origin = [
        (frame_origin[0] + offset[0]) * scale,
        (frame_origin[1] + offset[1]) * scale,
    ];
    let size = [(size[0] * scale).max(0.), (size[1] * scale).max(0.)];
    let rotation = if flags & 4 != 0 {
        std::f32::consts::FRAC_PI_2
    } else {
        0.0
    };
    let pivot = (rotation != 0.0).then(|| [origin[0] + size[0] * 0.5, origin[1] + size[1] * 0.5]);
    PartTransform {
        origin,
        size,
        rotation,
        pivot,
    }
}

impl PartTransform {
    /// Boîte englobante après rotation autour du pivot.
    #[allow(dead_code)]
    fn bounds(self) -> Rect {
        let Some(pivot) = self.pivot else {
            return Rect::new(self.origin[0], self.origin[1], self.size[0], self.size[1]);
        };
        let (sin, cos) = self.rotation.sin_cos();
        let corners = [
            [self.origin[0], self.origin[1]],
            [self.origin[0] + self.size[0], self.origin[1]],
            [self.origin[0] + self.size[0], self.origin[1] + self.size[1]],
            [self.origin[0], self.origin[1] + self.size[1]],
        ];
        let rotated: Vec<[f32; 2]> = corners
            .iter()
            .map(|corner| {
                let dx = corner[0] - pivot[0];
                let dy = corner[1] - pivot[1];
                [
                    pivot[0] + cos * dx - sin * dy,
                    pivot[1] + sin * dx + cos * dy,
                ]
            })
            .collect();
        let min_x = rotated.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
        let min_y = rotated.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let max_x = rotated
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let max_y = rotated
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
    }
}

fn centered(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x - w / 2., y - h / 2., w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_formats::bsprite::{FModule, Frame};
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
    fn sprite_sampling_stays_within_texel_centers() {
        assert_eq!(
            sample_rect(Rect::new(10., 20., 5., 8.)),
            Rect::new(10.5, 20.5, 4., 7.)
        );
        // Un seul texel : le rectangle se réduit sur le centre du texel.
        assert_eq!(
            sample_rect(Rect::new(10., 20., 1., 1.)),
            Rect::new(10.5, 20.5, 0., 0.)
        );
        assert_eq!(
            sample_rect(Rect::new(10., 20., 1., 6.)),
            Rect::new(10.5, 20.5, 0., 5.)
        );
    }

    // ---------------------------------------------------------------
    // ART02 — transparence et bords d’atlas sur deux régions adjacentes.
    // ---------------------------------------------------------------

    /// Poids des texels touchés par un échantillon linéaire pris à la
    /// coordonnée `s` (en texels) d’une texture de largeur `width`.
    fn linear_weights(s: f32, width: usize) -> Vec<(usize, f32)> {
        let last = (width - 1) as f32;
        let t = (s - 0.5).clamp(0., last);
        let i = t.floor() as usize;
        let frac = t - i as f32;
        if frac < 1e-6 {
            vec![(i, 1.)]
        } else {
            vec![(i, 1. - frac), ((i + 1).min(width - 1), frac)]
        }
    }

    /// Échantillon linéaire horizontal d’une ligne RGBA8 de texture.
    fn sample_line(tex: &[[u8; 4]], s: f32) -> [f32; 4] {
        let mut out = [0.; 4];
        for (i, w) in linear_weights(s, tex.len()) {
            for c in 0..4 {
                out[c] += tex[i][c] as f32 / 255. * w;
            }
        }
        out
    }

    #[test]
    fn adjacent_modules_never_share_a_texel() {
        // Atlas synthétique de 8 texels : module A opaque 0..4, module B
        // entièrement transparent 4..8.
        let a = sample_rect(Rect::new(0., 0., 4., 4.));
        let b = sample_rect(Rect::new(4., 0., 4., 4.));
        assert_eq!(a, Rect::new(0.5, 0.5, 3., 3.));
        assert_eq!(b, Rect::new(4.5, 0.5, 3., 3.));
        // Les bords échantillonnés restent strictement dans leur module.
        assert!(a.x > 0. && a.right() < 4.);
        assert!(b.x > 4. && b.right() < 8.);

        let mut tex = [[255, 0, 0, 255]; 8];
        tex[4..].fill([255, 0, 0, 0]);
        // Bords de A : rouge opaque, sans alpha du voisin transparent.
        for s in [a.x, a.right()] {
            let px = sample_line(&tex, s);
            assert!((px[3] - 1.).abs() < 1e-6, "alpha {s} : {px:?}");
            assert!((px[0] - 1.).abs() < 1e-6);
        }
        // Bord gauche de B : transparent, sans rouge du voisin opaque.
        let edge = sample_line(&tex, b.x);
        assert!(edge[3].abs() < 1e-6, "alpha bord B : {edge:?}");
        // Sans marge (ancien comportement), le bord de A touchait le texel 4.
        assert_eq!(linear_weights(4., 8), vec![(3, 0.5), (4, 0.5)]);
    }

    #[test]
    fn one_texel_module_samples_a_single_texel() {
        let strip = sample_rect(Rect::new(4., 0., 1., 4.));
        assert_eq!(strip, Rect::new(4.5, 0.5, 0., 3.));
        assert_eq!(linear_weights(strip.x, 8), vec![(4, 1.)]);
        // Bande horizontale d’un texel de haut : même règle sur y.
        let row = sample_rect(Rect::new(0., 7., 4., 1.));
        assert_eq!(row, Rect::new(0.5, 7.5, 3., 0.));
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
        let header = BspriteHeader {
            flags: 0,
            modules: vec![
                Module::Image {
                    x: 1,
                    y: 2,
                    w: 3,
                    h: 4,
                },
                Module::Image {
                    x: 5,
                    y: 6,
                    w: 7,
                    h: 8,
                },
            ],
            fmodules: vec![
                FModule {
                    module: 0,
                    x: -2,
                    y: -3,
                    flags: 0,
                },
                // flags 0x41 : module emballé 0x100 → hors table, ignoré.
                FModule {
                    module: 1,
                    x: 0,
                    y: 0,
                    flags: 0x41,
                },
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
        let plan = frame_plan(&header, 0, 1.);
        assert_eq!(plan.parts.len(), 1);
        assert_eq!(plan.parts[0].source, Rect::new(1., 2., 3., 4.));
        assert_eq!(plan.parts[0].offset, [-2., -3.]);
        assert_eq!(plan.parts[0].flags, 0);
        assert!(plan.parts[0].fill.is_none());
        assert_eq!(plan.total, 2);
        assert_eq!(plan.ignored, 1);
        assert_eq!(plan.outcome, FrameOutcome::Partial);
        assert!(plan.outcome.drawn());
        let missing = frame_plan(&header, 9, 1.);
        assert!(missing.parts.is_empty());
        assert_eq!(missing.outcome, FrameOutcome::MissingFrame);
        assert!(!missing.outcome.drawn());
        let invalid = frame_plan(&header, 0, 0.);
        assert_eq!(invalid.outcome, FrameOutcome::NoVisibleDraw);
        assert!(!invalid.outcome.drawn());
    }

    // ---------------------------------------------------------------
    // ART08 — images absentes, modules ignorés, rendu partiel et journal.
    // ---------------------------------------------------------------

    fn frame_test(first_fmodule: u16, fmodule_count: u16) -> Frame {
        Frame {
            first_fmodule,
            fmodule_count,
            rect_count: 0,
            bounds: None,
            collision: None,
        }
    }

    fn header_test(
        modules: Vec<Module>,
        fmodules: Vec<FModule>,
        frames: Vec<Frame>,
    ) -> BspriteHeader {
        BspriteHeader {
            flags: 0,
            modules,
            fmodules,
            rects: vec![],
            frames,
            aframes: vec![],
            anims: vec![],
            width: 20,
            height: 20,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        }
    }

    #[test]
    fn hud_frame_classifies_missing_empty_ignored_partial_and_rendered() {
        let fm = |module: u8, flags: u8| FModule {
            module,
            x: 0,
            y: 0,
            flags,
        };
        let ignored = header_test(
            vec![
                Module::Marker { w: 4, h: 4 },
                Module::Image {
                    x: 18,
                    y: 0,
                    w: 5,
                    h: 5,
                },
                Module::Image {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 4,
                },
            ],
            vec![fm(0, 0), fm(1, 0), fm(2, 0)],
            vec![frame_test(0, 0), frame_test(0, 3)],
        );
        let missing = frame_plan(&ignored, 9, 1.);
        assert_eq!(missing.outcome, FrameOutcome::MissingFrame);
        assert!(!missing.outcome.drawn());
        let empty = frame_plan(&ignored, 0, 1.);
        assert_eq!(empty.outcome, FrameOutcome::EmptyFrame);
        assert!(!empty.outcome.drawn());
        let all_ignored = frame_plan(&ignored, 1, 1.);
        assert_eq!(all_ignored.outcome, FrameOutcome::IgnoredModules);
        assert_eq!(all_ignored.total, 3);
        assert_eq!(all_ignored.ignored, 3);
        assert!(all_ignored.parts.is_empty());
        assert!(!all_ignored.outcome.drawn());

        // Un module valide, un module FillRect nul, un index hors table :
        // rendu partiel, le retour est un succès car un dessin valide existe.
        let partial = header_test(
            vec![
                Module::Image {
                    x: 1,
                    y: 1,
                    w: 2,
                    h: 2,
                },
                Module::FillRect {
                    color: 0x80ff_0000,
                    w: 0,
                    h: 3,
                },
            ],
            vec![fm(0, 0), fm(1, 0), fm(2, 0)],
            vec![frame_test(0, 3)],
        );
        let shared = frame_plan(&partial, 0, 1.);
        assert_eq!(shared.outcome, FrameOutcome::Partial);
        assert_eq!(shared.total, 3);
        assert_eq!(shared.ignored, 2);
        assert_eq!(shared.parts.len(), 1);
        assert!(shared.outcome.drawn());

        // Image et remplissage valides : rendu complet, aucun module ignoré.
        let complete = header_test(
            vec![
                Module::Image {
                    x: 1,
                    y: 1,
                    w: 2,
                    h: 2,
                },
                Module::FillRect {
                    color: 0x80ff_0000,
                    w: 6,
                    h: 4,
                },
            ],
            vec![fm(0, 0), fm(1, 0)],
            vec![frame_test(0, 2)],
        );
        let rendered = frame_plan(&complete, 0, 1.);
        assert_eq!(rendered.outcome, FrameOutcome::Rendered);
        assert_eq!(rendered.ignored, 0);
        assert_eq!(rendered.parts.len(), 2);
        assert!(rendered.outcome.drawn());

        // Échelle nulle, négative, NaN ou infinie : aucun dessin valide.
        for scale in [0., -1., f32::NAN, f32::INFINITY] {
            let plan = frame_plan(&complete, 0, scale);
            assert_eq!(plan.outcome, FrameOutcome::NoVisibleDraw);
            assert!(!plan.outcome.drawn());
        }

        // Référence de fmodules hors bornes : aucun panique, modules ignorés.
        let truncated = header_test(
            vec![Module::Image {
                x: 1,
                y: 1,
                w: 2,
                h: 2,
            }],
            vec![fm(0, 0)],
            vec![frame_test(5, 2)],
        );
        let out = frame_plan(&truncated, 0, 1.);
        assert_eq!(out.outcome, FrameOutcome::IgnoredModules);
        assert_eq!(out.ignored, 2);
        assert!(out.parts.is_empty());
    }

    #[test]
    fn issue_journal_is_bounded_and_carries_no_content() {
        let mut journal = IssueJournal::new(3);
        let first = journal.record(FrameOutcome::MissingFrame, 12, 0, 0);
        assert!(first.is_some());
        // Même cause et même frame : une seule ligne.
        assert!(journal
            .record(FrameOutcome::MissingFrame, 12, 0, 0)
            .is_none());
        let second = journal.record(FrameOutcome::Partial, 12, 4, 1).unwrap();
        assert!(second.contains("rendu partiel"));
        assert!(second.contains("frame 12"));
        assert!(second.contains("1/4"));
        // Aucun nom de fichier, aucune donnée de pixels ou de texte du jeu.
        assert!(!second.contains("24_004"));
        assert!(!second.contains(".bin") && !second.contains(".png"));
        assert!(journal.record(FrameOutcome::EmptyFrame, 3, 0, 0).is_some());
        assert_eq!(journal.len(), 3);
        // Plafond atteint : plus aucune ligne, même pour une cause distincte.
        assert!(journal
            .record(FrameOutcome::IgnoredModules, 4, 2, 2)
            .is_none());
        assert_eq!(journal.len(), 3);
        let mut none = IssueJournal::new(0);
        assert!(none.record(FrameOutcome::MissingAtlas, 1, 0, 0).is_none());
        assert_eq!(none.len(), 0);
    }

    #[test]
    fn hud_frame_reports_missing_atlas_without_drawing() {
        let skin = Skin::new(&[]);
        // Cache partiel sans GPU : atlas absent, aucun succès.
        assert!(!skin.hud_frame(1, [0., 0.], 1., WHITE));
        assert!(!skin.panel(Rect::new(0., 0., 0., 10.), WHITE));
        assert!(!skin.panel(Rect::new(0., 0., -5., 10.), WHITE));
        assert!(!valid_dest(Rect::new(0., 0., f32::NAN, 1.)));
        assert!(valid_dest(Rect::new(0., 0., 1., 1.)));
    }

    // ---------------------------------------------------------------
    // VIL07 — terrain et raccords de tuiles sur zoom fractionnaire.
    // ---------------------------------------------------------------

    fn assert_ground_seams(rects: &[Rect], screen: [f32; 2], label: &str) {
        assert!(!rects.is_empty(), "{label}");
        for r in rects {
            assert!(
                r.x.fract() == 0. && r.y.fract() == 0. && r.w.fract() == 0. && r.h.fract() == 0.,
                "{label} : arrondi {:?}",
                r
            );
            assert!(r.w >= 1. && r.h >= 1., "{label} : {:?}", r);
        }
        // Jointures horizontales : chaque ligne de tuiles part exactement du
        // bord de la suivante et couvre toute la largeur de l’écran.
        let mut rows: Vec<(f32, f32)> = rects.iter().map(|r| (r.y, r.h)).collect();
        rows.sort_by(|a, b| a.partial_cmp(b).unwrap());
        rows.dedup();
        for (ry, rh) in &rows {
            let mut cols: Vec<(f32, f32)> = rects
                .iter()
                .filter(|r| r.y == *ry && r.h == *rh)
                .map(|r| (r.x, r.w))
                .collect();
            cols.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            assert!(cols[0].0 <= 0., "{label} : bord gauche {}", cols[0].0);
            let last = cols[cols.len() - 1];
            assert!(
                last.0 + last.1 >= screen[0],
                "{label} : bord droit {}",
                last.0 + last.1
            );
            for pair in cols.windows(2) {
                assert_eq!(
                    pair[0].0 + pair[0].1,
                    pair[1].0,
                    "{label} : trou ou chevauchement horizontal {pair:?}"
                );
            }
        }
        // Jointures verticales : même règle par colonne.
        let mut cols: Vec<(f32, f32)> = rects.iter().map(|r| (r.x, r.w)).collect();
        cols.sort_by(|a, b| a.partial_cmp(b).unwrap());
        cols.dedup();
        for (rx, rw) in &cols {
            let mut rows: Vec<(f32, f32)> = rects
                .iter()
                .filter(|r| r.x == *rx && r.w == *rw)
                .map(|r| (r.y, r.h))
                .collect();
            rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            assert!(rows[0].0 <= 0., "{label} : bord haut {}", rows[0].0);
            let last = rows[rows.len() - 1];
            assert!(
                last.0 + last.1 >= screen[1],
                "{label} : bord bas {}",
                last.0 + last.1
            );
            for pair in rows.windows(2) {
                assert_eq!(
                    pair[0].0 + pair[0].1,
                    pair[1].0,
                    "{label} : trou ou chevauchement vertical {pair:?}"
                );
            }
        }
    }

    #[test]
    fn ground_tiles_touch_without_gap_or_overlap_at_fractional_zoom() {
        // Module 12 de 17_000 : 1020×1212 (`research/05`), dimensions
        // synthétiques reprises de la note sans lire le cache.
        let tile = [1020., 1212.];
        let screens = [[938., 522.], [1168., 730.], [1280., 720.], [1024., 768.]];
        let scales = [
            0.137,
            0.333,
            0.777,
            1.013,
            1.7,
            2.5,
            std::f32::consts::PI,
            7.3,
        ];
        let origins = [
            [0., 0.],
            [13.37, -7.71],
            [-123.456, 456.789],
            [317.9, 211.3],
        ];
        for screen in screens {
            for scale in scales {
                for origin in origins {
                    let rects = ground_rects(origin, tile, scale, screen);
                    let label = format!("écran {screen:?} zoom {scale} origine {origin:?}");
                    assert_ground_seams(&rects, screen, &label);
                }
            }
        }
    }

    #[test]
    fn ground_rejects_invalid_zoom_without_false_success() {
        let screen = [938., 522.];
        let tile = [1020., 1212.];
        for scale in [0., -1., f32::NAN, f32::INFINITY] {
            assert!(ground_rects([0., 0.], tile, scale, screen).is_empty());
        }
        assert!(ground_rects([f32::NAN, 0.], tile, 1., screen).is_empty());
        assert!(ground_rects([0., f32::INFINITY], tile, 1., screen).is_empty());
        assert!(ground_rects([0., 0.], [0., 1212.], 1., screen).is_empty());
        assert!(ground_rects([0., 0.], tile, 1., [0., 522.]).is_empty());
        let skin = Skin::new(&[]);
        // Module absent : repli du client (deux triangles, main.rs).
        assert!(!skin.ground(0., 0., 1.));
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

    // ---------------------------------------------------------------
    // C37 — cas de recette : images contenues, pivots, transparence,
    // taille minimale et densité des filtres.
    // ---------------------------------------------------------------

    #[test]
    fn contained_images_keep_aspect_ratio_and_stay_centered() {
        let dst = Rect::new(3., 5., 200., 80.);
        let fit = contained_rect(dst, [40., 30.]).unwrap();
        assert!((fit.h - 80.).abs() < 0.001);
        assert!((fit.w / fit.h - 40. / 30.).abs() < 0.001);
        assert!((fit.x + fit.w * 0.5 - dst.center().x).abs() < 0.001);
        assert!((fit.y + fit.h * 0.5 - dst.center().y).abs() < 0.001);
        assert!(fit.x >= dst.x && fit.right() <= dst.right());
        // Source ou destination nulle : rien à dessiner.
        assert!(contained_rect(dst, [0., 30.]).is_none());
        assert!(contained_rect(dst, [40., 0.]).is_none());
        assert!(contained_rect(Rect::new(0., 0., 0., 80.), [40., 30.]).is_none());
    }

    #[test]
    fn mirrored_parts_rotate_around_a_centered_pivot() {
        let plain = part_transform([0., 0.], [10., 20.], [40., 30.], 2., 0);
        assert_eq!(plain.origin, [20., 40.]);
        assert_eq!(plain.size, [80., 60.]);
        assert_eq!(plain.rotation, 0.);
        assert_eq!(plain.pivot, None);
        assert_eq!(plain.bounds(), Rect::new(20., 40., 80., 60.));
        // Flag 4 : quart de tour autour du centre de la boîte ; la boîte
        // tournée garde le même centre (modules non carrés compris).
        let turned = part_transform([5., 7.], [10., 20.], [40., 30.], 2., 4);
        assert_eq!(turned.rotation, std::f32::consts::FRAC_PI_2);
        let pivot = turned.pivot.unwrap();
        assert_eq!(pivot, [30. + 80. * 0.5, 54. + 60. * 0.5]);
        let bounds = turned.bounds();
        assert!((bounds.w - 60.).abs() < 0.001);
        assert!((bounds.h - 80.).abs() < 0.001);
        assert!((bounds.center().x - pivot[0]).abs() < 0.001);
        assert!((bounds.center().y - pivot[1]).abs() < 0.001);
        // Les flags 1/2 (miroir horizontal/vertical) ne tournent pas.
        for flags in [1, 2, 3] {
            let part = part_transform([0., 0.], [0., 0.], [10., 10.], 1., flags);
            assert_eq!((part.rotation, part.pivot), (0., None));
        }
        // Échelle nulle : aucune taille négative.
        let zero = part_transform([0., 0.], [0., 0.], [10., 10.], 0., 4);
        assert_eq!(zero.size, [0., 0.]);
        assert_eq!(zero.bounds(), Rect::new(0., 0., 0., 0.));
    }

    #[test]
    fn fallback_tint_multiplies_every_channel_not_the_red_into_alpha() {
        let base = Color::from_rgba(20, 44, 86, 255);
        // Teinte blanche : couleur inchangée.
        let kept = tint_color(base, WHITE);
        assert_eq!(
            (kept.r, kept.g, kept.b, kept.a),
            (base.r, base.g, base.b, base.a)
        );
        // Transparence de l'animation : alpha multiplié par l'alpha de teinte.
        let half = tint_color(base, Color::new(1., 1., 1., 0.5));
        assert!((half.a - 0.5).abs() < 0.001);
        assert!((half.r - base.r).abs() < 0.001);
        // Teinte d'état sombre : les trois canaux suivent, pas seulement le rouge.
        let dim = tint_color(base, Color::new(0.5, 0.5, 0.5, 1.));
        assert!((dim.r - base.r * 0.5).abs() < 0.001);
        assert!((dim.g - base.g * 0.5).abs() < 0.001);
        assert!((dim.b - base.b * 0.5).abs() < 0.001);
        // Teinte nulle : invisible.
        assert_eq!(tint_color(base, Color::new(0., 0., 0., 0.)).a, 0.);
    }

    #[test]
    fn nine_slice_stays_valid_at_minimum_size() {
        let source = Rect::new(10., 20., 40., 30.);
        for (w, h) in [(1., 1.), (2., 3.), (8., 8.)] {
            let dest = Rect::new(0., 0., w, h);
            let slices = nine_slice_parts(source, dest, 6.);
            let mut area = 0.;
            for slice in slices {
                assert!(slice.dest.w >= 0. && slice.dest.h >= 0.);
                assert!(slice.source.w >= 0. && slice.source.h >= 0.);
                assert!(slice.dest.x >= dest.x - 0.001);
                assert!(slice.dest.right() <= dest.right() + 0.001);
                area += slice.dest.w * slice.dest.h;
            }
            assert!((area - w * h).abs() < 0.001, "{w}×{h} : aire {area}");
        }
    }

    // ---------------------------------------------------------------
    // ART04 — cadres extensibles : destination plus petite que les marges,
    // rectangles négatifs ou invalides, coins, jointures et teinte.
    // ---------------------------------------------------------------

    #[test]
    fn nine_slice_joins_touch_and_never_go_negative() {
        let source = Rect::new(10., 20., 40., 30.);
        // Marges plus grandes que la destination et rectangles négatifs :
        // aucune tranche négative, aire conservée, aucun trou ni chevauchement.
        for (w, h) in [
            (4., 3.),
            (1., 1.),
            (0., 0.),
            (-10., 5.),
            (5., -10.),
            (-3., -4.),
            (37.4, 19.6),
        ] {
            let dest = Rect::new(7., 9., w, h);
            let slices = nine_slice_parts(source, dest, 20.);
            let mut area = 0.;
            for slice in slices {
                assert!(
                    slice.dest.w >= 0. && slice.dest.h >= 0.,
                    "{w}×{h} : {:?}",
                    slice.dest
                );
                assert!(slice.source.w >= 0. && slice.source.h >= 0.);
                assert!(slice.dest.x >= dest.x - 0.001);
                assert!(slice.dest.x + slice.dest.w <= dest.x + w.max(0.) + 0.001);
                area += slice.dest.w * slice.dest.h;
            }
            assert!(
                (area - w.max(0.) * h.max(0.)).abs() < 0.001,
                "{w}×{h} : aire {area}"
            );
            // Jointures : chaque bord droit bas rejoint le bord gauche voisin.
            for row in 0..3 {
                for col in 0..2 {
                    let left = slices[row * 3 + col].dest;
                    let right = slices[row * 3 + col + 1].dest;
                    assert!((left.x + left.w - right.x).abs() < 0.001);
                    assert!((left.y - right.y).abs() < 0.001);
                    assert!((left.h - right.h).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn nine_slice_rejects_empty_or_non_finite_inputs() {
        let dest = Rect::new(0., 0., 20., 20.);
        for (source, inset) in [
            (Rect::new(0., 0., 0., 10.), 4.),
            (Rect::new(0., 0., -5., 10.), 4.),
            (Rect::new(0., 0., 10., 10.), f32::NAN),
            (Rect::new(0., 0., 10., 10.), f32::INFINITY),
            (Rect::new(0., 0., f32::NAN, 10.), 4.),
        ] {
            for slice in nine_slice_parts(source, dest, inset) {
                for v in [
                    slice.dest.x,
                    slice.dest.y,
                    slice.dest.w,
                    slice.dest.h,
                    slice.source.x,
                    slice.source.y,
                    slice.source.w,
                    slice.source.h,
                ] {
                    assert!(v.is_finite(), "{source:?} marge {inset} : {v}");
                }
                assert!(slice.dest.w >= 0. && slice.dest.h >= 0.);
                assert!(slice.source.w >= 0. && slice.source.h >= 0.);
            }
        }
        // Destination non finie : même règle.
        for bad in [
            Rect::new(0., 0., f32::NAN, 20.),
            Rect::new(0., 0., 20., f32::INFINITY),
        ] {
            for slice in nine_slice_parts(Rect::new(0., 0., 10., 10.), bad, 3.) {
                assert!(slice.dest.w.is_finite() && slice.dest.h >= 0.);
            }
        }
    }

    #[test]
    fn bitmap_font_atlas_density_keeps_nearest_after_pak_normalisation() {
        // Même règle de densité pour les noms `N.pak_MMM` de la font.
        assert_eq!(filter_mode("1.pak_000.png"), FilterMode::Nearest);
        assert_eq!(filter_mode("1.pak_001.bin"), FilterMode::Nearest);
        assert_eq!(filter_mode("24.pak_004.png"), FilterMode::Linear);
    }
}
