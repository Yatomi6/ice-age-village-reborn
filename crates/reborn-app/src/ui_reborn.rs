use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bounds {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Bounds {
    pub fn percent(width: f32, height: f32, values: [f32; 4]) -> Self {
        Self {
            x: width * values[0] / 100.0,
            y: height * values[1] / 100.0,
            w: width * values[2] / 100.0,
            h: height * values[3] / 100.0,
        }
    }

    // Le moteur projette déjà les textes. Le stylo reste dans le canevas HUD.
    fn pen(self, baseline: f32) -> [f32; 2] {
        [self.x + self.w * 0.5, self.y + self.h * baseline]
    }

    pub fn rect(self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }

    pub fn render_rect(self) -> RenderRect {
        RenderRect {
            origin: [self.x, self.y],
            size: [self.w, self.h],
        }
    }

    #[allow(dead_code)]
    pub fn contains(self, point: [f32; 2]) -> bool {
        point[0] >= self.x
            && point[0] <= self.x + self.w
            && point[1] >= self.y
            && point[1] <= self.y + self.h
    }

    #[allow(dead_code)]
    pub fn overlaps(self, other: Self) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }

    #[allow(dead_code)]
    pub fn center(self) -> [f32; 2] {
        [self.x + self.w * 0.5, self.y + self.h * 0.5]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HudLayout {
    pub top_bar: Bounds,
    pub player_name: Bounds,
    pub level: Bounds,
    pub vip: Bounds,
    pub avatar: Bounds,
    pub coins: Bounds,
    pub coins_plus: Bounds,
    pub acorns: Bounds,
    pub acorns_plus: Bounds,
    pub menu: Bounds,
    pub goals: Bounds,
    pub goals_badge: Bounds,
    pub stuff: Bounds,
    pub actions: [Bounds; 5],
    pub action_hits: [Bounds; 5],
    pub zoom_out: Bounds,
    pub zoom_in: Bounds,
    pub fullscreen: Bounds,
    pub footer: Bounds,
}

impl HudLayout {
    pub fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        let actions = [
            area([92.6, 11.0, 6.0, 8.5]),
            area([92.6, 20.0, 6.0, 8.5]),
            area([92.6, 29.0, 6.0, 8.5]),
            area([92.6, 38.0, 6.0, 8.5]),
            area([92.6, 47.0, 6.0, 8.5]),
        ];
        // research/63-hud-code.md, 6642c0/663d7c, 55e1c8 (élevée).
        // Branche statique +10 en X non vérifiée à l’exécution. Partager
        // le petit intervalle entre voisins au milieu si les marges se croisent.
        let action_hits = std::array::from_fn(|i| {
            let b = actions[i];
            let dx = 2. + 10.;
            let x = (b.x - dx).max(0.);
            let mut y = b.y - 2.;
            // Scene::click exclut le bord supérieur numérique de chaque
            // intervalle. Inclure le dernier point avant de borner aux voisins.
            let mut bottom = (b.y + b.h + 2.).next_up();
            if i > 0 {
                let prev = actions[i - 1];
                y = y.max((prev.y + prev.h + b.y) / 2.);
            }
            if let Some(next) = actions.get(i + 1) {
                bottom = bottom.min((b.y + b.h + next.y) / 2.);
            }
            Bounds {
                x,
                y,
                w: (b.x + b.w + dx).next_up().min(width) - x,
                h: bottom - y,
            }
        });
        Self {
            top_bar: area([3.0, 0.0, 88.0, 10.2]),
            level: area([3.8, 0.4, 4.2, 7.0]),
            player_name: area([8.4, 0.9, 20.8, 6.3]),
            vip: area([29.8, 0.8, 13.2, 8.5]),
            avatar: area([43.6, 0.0, 9.1, 10.8]),
            coins: area([53.2, 1.1, 16.2, 6.8]),
            coins_plus: area([66.0, 0.8, 4.7, 8.5]),
            acorns: area([70.8, 1.1, 16.1, 6.8]),
            acorns_plus: area([84.0, 0.8, 4.7, 8.5]),
            menu: area([93.0, 0.8, 5.8, 8.5]),
            goals: area([1.6, 84.0, 10.2, 13.2]),
            goals_badge: area([8.6, 82.1, 4.4, 6.2]),
            stuff: area([88.2, 84.0, 10.2, 13.2]),
            actions,
            action_hits,
            zoom_out: area([87.0, 73.0, 4.8, 8.5]),
            zoom_in: area([92.5, 73.0, 4.8, 8.5]),
            fullscreen: area([94.7, 63.8, 4.8, 8.5]),
            footer: area([14.0, 96.2, 72.0, 1.8]),
        }
    }

    pub fn controls(self) -> [Bounds; 15] {
        [
            self.vip,
            self.coins_plus,
            self.acorns_plus,
            self.menu,
            self.goals,
            self.stuff,
            self.action_hits[0],
            self.action_hits[1],
            self.action_hits[2],
            self.action_hits[3],
            self.action_hits[4],
            self.zoom_out,
            self.zoom_in,
            self.fullscreen,
            self.avatar,
        ]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ButtonState {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
}

fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

// Aplats mesurés sur les PNG R12. Les rayons et reflets sont des approximations.
pub(super) const ICE: Color = Color::from_rgba(41, 172, 255, 255);
pub(super) const SHOP: Color = Color::from_rgba(255, 141, 27, 255);
pub(super) const GREEN: Color = Color::from_rgba(87, 184, 0, 255);
pub(super) const VIP: Color = Color::from_rgba(119, 31, 119, 255);
pub(super) const GOLD: Color = Color::from_rgba(221, 172, 0, 255);
pub(super) const CARD: Color = Color::from_rgba(241, 241, 241, 255);
pub(super) const INK: Color = Color::from_rgba(14, 72, 130, 255);
pub(super) const TARGET: f32 = 44.;

pub(super) fn corner(panel: Bounds) -> Bounds {
    Bounds {
        x: panel.x + panel.w - TARGET,
        y: panel.y,
        w: TARGET,
        h: TARGET,
    }
}

pub(super) fn balances(ui: &Ui<'_, '_>, sess: &Session, fx: Effect) {
    let game = sess.simulation().game();
    for (x, acorn, value) in [
        (50., false, scene_ui::counter(game.coins)),
        (69., true, scene_ui::counter(game.acorns)),
    ] {
        let b = Bounds::percent(ui.w, ui.h, [x, 0.3, 18., 7.5]);
        draw_panel(
            ui,
            b,
            with_alpha(ICE, fx.alpha),
            with_alpha(WHITE, fx.alpha),
        );
        let r = ui.pixel_rect(b.rect());
        ui.skin.currency(
            acorn,
            r.x + r.h * 0.52,
            r.y + r.h * 0.5,
            r.h * 0.37,
            with_alpha(GOLD, fx.alpha),
        );
        let scale = hud_label_scale(ui.font.line_width(&value), b.w - b.h - 8., 0.68);
        ui.text(
            &value,
            b.x + (b.w + b.h) * 0.5,
            b.y + b.h * 0.71,
            scale,
            WHITE,
            Align::Center,
            fx,
        );
    }
}

fn rounded(r: Rect, radius: f32, fill: Color) {
    let d = radius.min(r.w * 0.5).min(r.h * 0.5);
    if d <= 0. {
        return;
    }
    draw_rectangle(r.x + d, r.y, r.w - 2. * d, r.h, fill);
    for x in [r.x, r.x + r.w - 2. * d] {
        draw_rectangle(x, r.y + d, d * 2., r.h - 2. * d, fill);
        for y in [r.y + d, r.y + r.h - d] {
            draw_circle(x + d, y, d, fill);
        }
    }
}

pub(super) fn surface(r: Rect, fill: Color, edge: Color) {
    let radius = (r.h * 0.12).clamp(3., 16.);
    let stroke = (r.h * 0.025).clamp(1.5, 4.);
    rounded(
        Rect { y: r.y + 2., ..r },
        radius,
        with_alpha(INK, fill.a * 0.48),
    );
    rounded(r, radius, edge);
    rounded(
        Rect::new(
            r.x + stroke,
            r.y + stroke,
            r.w - 2. * stroke,
            r.h - 2. * stroke,
        ),
        radius - stroke,
        fill,
    );
}

pub(super) fn draw_panel(ui: &Ui<'_, '_>, bounds: Bounds, fill: Color, edge: Color) {
    surface(ui.pixel_rect(bounds.rect()), fill, edge);
}

fn action_color(primary: bool, enabled: bool, state: ButtonState) -> Color {
    match (enabled, primary, state.pressed, state.hovered) {
        (false, ..) => color(91, 115, 128, 255),
        (_, true, true, _) => color(54, 134, 0, 255),
        (_, true, _, true) => color(103, 202, 30, 255),
        (_, true, ..) => GREEN,
        (_, false, true, _) => color(170, 92, 10, 255),
        (_, false, _, true) => SHOP,
        _ => color(224, 125, 18, 255),
    }
}

pub(super) fn action(
    ui: &Ui<'_, '_>,
    bounds: Bounds,
    primary: bool,
    enabled: bool,
    state: ButtonState,
    a: f32,
) {
    let r = ui.pixel_rect(bounds.rect());
    surface(
        r,
        with_alpha(action_color(primary, enabled, state), a),
        with_alpha(WHITE, a),
    );
    if enabled && !state.pressed {
        draw_rectangle(
            r.x + 4.,
            r.y + 3.,
            r.w - 8.,
            r.h * 0.22,
            with_alpha(WHITE, a * 0.18),
        );
    }
}

pub(super) fn draw_close(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    close_disc(ui.pixel_rect(bounds.rect()), fx.alpha);
}

pub(super) fn close_disc(r: Rect, alpha: f32) {
    let hovered = r.contains(mouse_position().into());
    let radius = r.w.min(r.h) * 0.48;
    let (x, y) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
    let white = with_alpha(WHITE, alpha);
    let red = if hovered && is_mouse_button_down(MouseButton::Left) {
        color(176, 0, 0, 255)
    } else if hovered {
        color(255, 71, 35, 255)
    } else {
        RED
    };
    draw_circle(x, y + 2., radius, with_alpha(INK, alpha * 0.6));
    draw_circle(x, y, radius, white);
    draw_circle(x, y, radius * 0.78, with_alpha(red, alpha));
    let d = radius * 0.34;
    for dx in [-d, d] {
        draw_line(x - dx, y - d, x + dx, y + d, radius * 0.23, white);
    }
}

pub(super) fn panel(bounds: Rect) {
    surface(bounds, ICE, WHITE);
}

pub(super) fn button(bounds: Rect, primary: bool, state: ButtonState) {
    let mut fill = if primary {
        color(87, 184, 0, 245)
    } else {
        color(35, 150, 200, 245)
    };
    if state.hovered {
        fill = color(103, 202, 30, 255);
    }
    if state.pressed {
        fill = color(54, 134, 0, 255);
    }
    draw_rectangle(bounds.x, bounds.y, bounds.w, bounds.h, fill);
    draw_rectangle_lines(
        bounds.x,
        bounds.y,
        bounds.w,
        bounds.h,
        1.5,
        color(255, 255, 255, 230),
    );
    if state.focused {
        focus(bounds);
    }
}

pub(super) fn tab(bounds: Rect, active: bool, state: ButtonState) {
    button(bounds, active, state);
}

#[allow(dead_code)]
pub(super) fn grid(bounds: Rect, columns: usize, rows: usize, gap: f32) -> Vec<Rect> {
    if columns == 0 || rows == 0 {
        return Vec::new();
    }
    let cell_w = (bounds.w - gap * (columns.saturating_sub(1) as f32)) / columns as f32;
    let cell_h = (bounds.h - gap * (rows.saturating_sub(1) as f32)) / rows as f32;
    (0..rows)
        .flat_map(|row| {
            (0..columns).map(move |col| {
                Rect::new(
                    bounds.x + col as f32 * (cell_w + gap),
                    bounds.y + row as f32 * (cell_h + gap),
                    cell_w,
                    cell_h,
                )
            })
        })
        .collect()
}

pub(super) fn toast(bounds: Rect, fill: Color) {
    draw_rectangle(bounds.x, bounds.y, bounds.w, bounds.h, fill);
    draw_rectangle_lines(
        bounds.x,
        bounds.y,
        bounds.w,
        bounds.h,
        1.0,
        color(255, 255, 255, 220),
    );
}

pub(super) fn focus(bounds: Rect) {
    draw_rectangle_lines(
        bounds.x - 2.0,
        bounds.y - 2.0,
        bounds.w + 4.0,
        bounds.h + 4.0,
        2.5,
        color(255, 214, 90, 255),
    );
}

pub(super) fn localized(lang: &HashMap<String, String>, key: &str) -> Option<String> {
    lang.get(key)
        .and_then(|raw| super::format_lang(raw, lang, &[]))
        .filter(|value| !value.trim().is_empty())
}

fn screen_rect(view: Viewport, bounds: Bounds) -> Rect {
    let bounds = bounds.rect();
    super::hud_rect(
        view,
        RenderRect {
            origin: [bounds.x, bounds.y],
            size: [bounds.w, bounds.h],
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_localized(
    atlases: &[Atlas],
    view: Viewport,
    font: Option<&RenderFont>,
    lang: &HashMap<String, String>,
    key: &str,
    center: [f32; 2],
    max_width: f32,
    preferred: f32,
    tint: Color,
) {
    if let Some(text) = localized(lang, key) {
        draw_hud_text(
            atlases, view, font, &text, center, max_width, preferred, tint,
        );
    }
}

// research/63-hud-code.md, 59b140–59b260 et 599cb0–599e08 (élevée).
// 0,7 est la consigne client C20 pour GOALS. C reste inconnu en jeu.
const GOALS_KEY: &str = "MessageHUD_Quest";
const STUFF_KEY: &str = "MessageHUD_Tools";
fn drawer_style(goals: bool, width: f32, mode: Option<u32>) -> (f32, f32) {
    if goals {
        (if mode == Some(12) { width - 2. } else { width }, 0.7)
    } else {
        (width, if mode == Some(6) { 0.9 } else { 1. })
    }
}

// research/63-hud-code.md, 599174–5991bc, 5a4c6c (élevée).
// La boîte visuelle tient lieu de fiche 57. Macroquad inverse déjà Y.
fn action_clip(rect: Option<Rect>) {
    let clip = rect.map(|r| {
        let dpi = screen_dpi_scale();
        (
            (r.x * dpi).floor() as i32,
            (r.y * dpi).floor() as i32,
            (r.w * dpi).ceil() as i32,
            (r.h * dpi).ceil() as i32,
        )
    });
    // SAFETY: appel synchrone sur le thread de rendu, sans conserver
    // de référence au contexte entre deux commandes Macroquad.
    unsafe { macroquad::window::get_internal_gl().quad_gl.scissor(clip) }
}

fn action_icon(bounds: Rect, index: usize, tint: Color) {
    let center = [bounds.x + bounds.w * 0.5, bounds.y + bounds.h * 0.42];
    let radius = bounds.w.min(bounds.h) * 0.2;
    match index {
        0 => {
            draw_rectangle(
                center[0] - radius,
                center[1] - radius * 0.55,
                radius * 2.0,
                radius * 1.55,
                tint,
            );
            draw_rectangle_lines(
                center[0] - radius,
                center[1] - radius * 0.55,
                radius * 2.0,
                radius * 1.55,
                1.5,
                WHITE,
            );
            draw_line(
                center[0] - radius * 0.65,
                center[1] - radius * 0.8,
                center[0] + radius * 0.65,
                center[1] - radius * 0.8,
                2.0,
                WHITE,
            );
        }
        1 => {
            draw_ellipse(center[0], center[1], radius * 0.78, radius, 0.0, tint);
            draw_ellipse_lines(center[0], center[1], radius * 0.78, radius, 0.0, 1.5, WHITE);
        }
        2 => {
            for (dx, dy) in [(-0.45, -0.4), (0.45, -0.4), (0.0, 0.45)] {
                draw_rectangle(
                    center[0] + radius * dx - radius * 0.38,
                    center[1] + radius * dy - radius * 0.38,
                    radius * 0.76,
                    radius * 0.76,
                    tint,
                );
            }
        }
        3 => {
            draw_poly(center[0], center[1], 5, radius, -18.0, tint);
            draw_poly_lines(center[0], center[1], 5, radius, -18.0, 1.5, WHITE);
        }
        _ => {
            draw_circle(center[0], center[1], radius, tint);
            for angle in 0..8 {
                let radians = angle as f32 * std::f32::consts::TAU / 8.0;
                draw_line(
                    center[0] + radians.cos() * radius * 0.7,
                    center[1] + radians.sin() * radius * 0.7,
                    center[0] + radians.cos() * radius * 1.4,
                    center[1] + radians.sin() * radius * 1.4,
                    2.0,
                    tint,
                );
            }
            draw_circle(
                center[0],
                center[1],
                radius * 0.32,
                color(41, 172, 255, 255),
            );
        }
    }
}

// research/63-hud-code.md, 5a9cb0/646818/4663ec (élevée).
// Une unité de quatre octets correspond ici à un scalaire Unicode.
fn hud_name(name: Option<&str>, lang: &HashMap<String, String>) -> Option<String> {
    let value = name
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| localized(lang, "MessageHUD_Name"))?;
    let mut chars = value.chars();
    let mut short: String = chars.by_ref().take(7).collect();
    if chars.next().is_some() {
        short.push_str("...");
    }
    Some(short)
}

// research/63-hud-code.md, 59abd4–59ac0c, 5c3d6c–5c3dc8 et
// 5c48e4–5c4978 (élevée). Position absolue des fiches 9/8 à confirmer.
fn xp_bar(bar: Bounds, level: u32, fraction: f32) -> (Bounds, Option<u32>, [f32; 2]) {
    let ratio = fraction.clamp(0., 1.);
    let fill = Bounds {
        w: (bar.w * ratio).trunc(),
        ..bar
    };
    let percent = (100. * ratio).trunc() as u32;
    let visible = level != 1 && (level != 2 || percent != 0);
    let pen = [
        bar.x + (bar.w / 2.).trunc() + 5.,
        bar.y + (bar.h / 2.).trunc() + 2.,
    ];
    (fill, visible.then_some(percent), pen)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_hud(
    layout: HudLayout,
    view: Viewport,
    skin: &textures::Skin<'_>,
    atlases: &[Atlas],
    font: Option<&RenderFont>,
    lang: &HashMap<String, String>,
    name: Option<&str>,
    level: u32,
    coins: impl std::fmt::Display,
    acorns: impl std::fmt::Display,
    goals_count: usize,
    xp_fraction: Option<f32>,
    controls: &scene_ui::Controls,
) -> bool {
    let mouse: [f32; 2] = mouse_position().into();
    let state = |bounds: Bounds| {
        let rect = screen_rect(view, bounds);
        let hovered = rect.contains(mouse.into());
        ButtonState {
            hovered,
            pressed: hovered && is_mouse_button_down(MouseButton::Left),
            focused: controls.is_focused(bounds.render_rect()),
        }
    };

    let top_bar = screen_rect(view, layout.top_bar);
    skin.bar(top_bar);
    panel(top_bar);
    let player_name = screen_rect(view, layout.player_name);
    skin.plate(player_name);
    button(player_name, false, ButtonState::default());
    let level_badge = screen_rect(view, layout.level);
    skin.badge(level_badge);
    let vip = screen_rect(view, layout.vip);
    let status = state(layout.vip);
    surface(
        vip,
        if status.pressed {
            VIP
        } else if status.hovered {
            SHOP
        } else {
            GOLD
        },
        WHITE,
    );
    if status.focused {
        focus(vip);
    }

    let avatar = screen_rect(view, layout.avatar);
    let center = avatar.center();
    let radius = avatar.h * 0.49;
    draw_circle(center.x, center.y, radius, WHITE);
    draw_circle(center.x, center.y, radius * 0.88, INK);
    if state(layout.avatar).focused {
        focus(avatar);
    }
    draw_circle(
        avatar.x + avatar.w * 0.5,
        avatar.y + avatar.h * 0.45,
        avatar.w.min(avatar.h) * 0.28,
        color(203, 165, 111, 255),
    );
    draw_circle(
        avatar.x + avatar.w * 0.5,
        avatar.y + avatar.h * 0.76,
        avatar.h * 0.20,
        color(85, 143, 181, 255),
    );

    for (bounds, acorn, amount, icon) in [
        (
            layout.coins,
            false,
            coins.to_string(),
            color(255, 196, 48, 255),
        ),
        (
            layout.acorns,
            true,
            acorns.to_string(),
            color(170, 116, 60, 255),
        ),
    ] {
        let rect = screen_rect(view, bounds);
        skin.plate(rect);
        button(rect, false, ButtonState::default());
        let scale = rect.w / bounds.w;
        skin.currency(
            acorn,
            rect.x + 15.0 * scale,
            rect.y + rect.h * 0.5,
            7.0 * scale,
            icon,
        );
        draw_hud_text(
            atlases,
            view,
            font,
            &scene_ui::counter(amount),
            bounds.pen(0.68),
            bounds.w - 62.,
            0.66,
            WHITE,
        );
    }
    for bounds in [layout.coins_plus, layout.acorns_plus] {
        let rect = screen_rect(view, bounds);
        button(rect, true, state(bounds));
        draw_line(
            rect.x + rect.w * 0.28,
            rect.y + rect.h * 0.5,
            rect.x + rect.w * 0.72,
            rect.y + rect.h * 0.5,
            2.2,
            WHITE,
        );
        draw_line(
            rect.x + rect.w * 0.5,
            rect.y + rect.h * 0.24,
            rect.x + rect.w * 0.5,
            rect.y + rect.h * 0.76,
            2.2,
            WHITE,
        );
    }

    for (bounds, key, index) in [
        (layout.menu, "MessageHUD_Tools_Menu", 4),
        (layout.goals, GOALS_KEY, 0),
        (layout.stuff, STUFF_KEY, 2),
    ] {
        let rect = screen_rect(view, bounds);
        if bounds == layout.goals || bounds == layout.stuff {
            skin.button(bounds == layout.goals, rect);
        }
        let active = state(bounds);
        if bounds == layout.goals || bounds == layout.stuff {
            if active.hovered {
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, color(255, 255, 255, 42));
            }
            if active.pressed {
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, color(80, 40, 0, 80));
            }
            if active.focused {
                focus(rect);
            }
        } else {
            button(rect, index == 0, active);
        }
        if bounds == layout.menu {
            for row in 0..3 {
                let y = rect.y + rect.h * (0.34 + row as f32 * 0.16);
                draw_line(
                    rect.x + rect.w * 0.25,
                    y,
                    rect.x + rect.w * 0.75,
                    y,
                    2.0,
                    WHITE,
                );
            }
        } else {
            let (width, scale) = drawer_style(bounds == layout.goals, bounds.w, None);
            draw_localized(
                atlases,
                view,
                font,
                lang,
                key,
                bounds.pen(0.82),
                width,
                scale,
                WHITE,
            );
        }
    }

    let action_tint = [
        color(255, 141, 27, 255),
        color(41, 172, 255, 255),
        color(87, 184, 0, 255),
        color(221, 172, 0, 255),
        color(35, 150, 200, 255),
    ];
    let mut hovered = false;
    for (index, (bounds, (key, _))) in layout
        .actions
        .into_iter()
        .zip(scene_ui::HUD_ACTIONS)
        .enumerate()
    {
        let rect = screen_rect(view, bounds);
        let active = state(layout.action_hits[index]);
        hovered |= active.hovered;
        action_clip(Some(rect));
        tab(
            rect,
            false,
            ButtonState {
                focused: false,
                ..active
            },
        );
        action_icon(rect, index, action_tint[index]);
        action_clip(None);
        if active.focused {
            focus(rect);
        }
        // Infobulle externe, police client en remplacement de 0x51e
        // (research/63-hud-code.md, 619cb0, standard, élevée).
        if active.hovered || active.focused {
            if let (Some(font), Some(label)) = (font, localized(lang, key)) {
                let tooltip = Bounds {
                    x: (bounds.x - bounds.w * 2.7).max(2.),
                    y: bounds.y + bounds.h * 0.2,
                    w: bounds.w * 2.6,
                    h: bounds.h * 0.62,
                };
                toast(screen_rect(view, tooltip), color(14, 72, 130, 240));
                // Atlas client 1_000, décalage du stylo au centre visible
                // mesuré sur la capture C20 à 1280×720 (≈12 unités, M).
                let width = tooltip.w - 6.;
                let scale = super::hud_label_scale(font.line_width(&label), width, 1.);
                let [x, y] = tooltip.center();
                draw_hud_text(
                    atlases,
                    view,
                    Some(font),
                    &label,
                    [x, y + 12. * scale],
                    width,
                    scale,
                    WHITE,
                );
            }
        }
    }
    for bounds in [
        layout.vip,
        layout.goals,
        layout.stuff,
        layout.menu,
        layout.avatar,
    ] {
        hovered |= state(bounds).hovered;
    }
    hovered |= state(layout.coins_plus).hovered;
    hovered |= state(layout.acorns_plus).hovered;

    if let Some(player_name) = hud_name(name, lang) {
        draw_hud_text(
            atlases,
            view,
            font,
            &player_name,
            layout.player_name.pen(0.72),
            layout.player_name.w - 10.,
            0.7,
            WHITE,
        );
    }

    draw_hud_text(
        atlases,
        view,
        font,
        &level.to_string(),
        layout.level.pen(0.72),
        layout.level.w - 4.0,
        0.8,
        WHITE,
    );

    draw_localized(
        atlases,
        view,
        font,
        lang,
        "VIP_Title_VIP",
        layout.vip.pen(0.72),
        layout.vip.w - 8.0,
        0.66,
        WHITE,
    );
    if goals_count > 0 {
        let badge = screen_rect(view, layout.goals_badge);
        draw_circle(
            badge.x + badge.w * 0.5,
            badge.y + badge.h * 0.5,
            badge.w.min(badge.h) * 0.5,
            color(35, 150, 200, 255),
        );
        draw_circle_lines(
            badge.x + badge.w * 0.5,
            badge.y + badge.h * 0.5,
            badge.w.min(badge.h) * 0.5,
            1.5,
            WHITE,
        );
        draw_hud_text(
            atlases,
            view,
            font,
            &goals_count.to_string(),
            layout.goals_badge.pen(0.72),
            layout.goals_badge.w - 2.0,
            0.72,
            WHITE,
        );
    }

    let footer = screen_rect(view, layout.footer);
    draw_rectangle(
        footer.x,
        footer.y,
        footer.w,
        footer.h,
        color(14, 72, 130, 210),
    );
    if let Some(fraction) = xp_fraction {
        let (fill, percent, pen) = xp_bar(layout.footer, level, fraction);
        let fill = screen_rect(view, fill);
        draw_rectangle(fill.x, fill.y, fill.w, fill.h, GREEN);
        if let Some(percent) = percent {
            draw_hud_text(
                atlases,
                view,
                font,
                &format!("{percent}%"),
                pen,
                layout.footer.w,
                1.,
                WHITE,
            );
        }
    }

    let zoom_controls = [
        (layout.zoom_out, 0),
        (layout.zoom_in, 1),
        (layout.fullscreen, 2),
    ];
    for (bounds, kind) in zoom_controls {
        let rect = screen_rect(view, bounds);
        let active = ButtonState {
            hovered: rect.contains(mouse.into()),
            pressed: rect.contains(mouse.into()) && is_mouse_button_down(MouseButton::Left),
            focused: false,
        };
        hovered |= active.hovered;
        button(rect, false, active);
        if kind < 2 {
            let center = rect.center();
            draw_line(
                center[0] - rect.w * 0.22,
                center[1],
                center[0] + rect.w * 0.22,
                center[1],
                2.0,
                WHITE,
            );
            if kind == 1 {
                draw_line(
                    center[0],
                    center[1] - rect.h * 0.22,
                    center[0],
                    center[1] + rect.h * 0.22,
                    2.0,
                    WHITE,
                );
            }
        } else {
            draw_rectangle_lines(
                rect.x + rect.w * 0.24,
                rect.y + rect.h * 0.24,
                rect.w * 0.52,
                rect.h * 0.52,
                1.5,
                WHITE,
            );
        }
    }
    hovered
}

#[allow(clippy::too_many_arguments)]
fn draw_hud_text(
    atlases: &[Atlas],
    view: Viewport,
    font: Option<&RenderFont>,
    text: &str,
    center: [f32; 2],
    max_width: f32,
    preferred: f32,
    tint: Color,
) {
    let Some(font) = font else {
        return;
    };
    let scale = super::hud_label_scale(font.line_width(text), max_width, preferred);
    for (pen, ink) in hud_text_passes(center, tint) {
        super::draw_label(
            atlases,
            &[],
            view,
            font,
            text,
            pen,
            scale,
            ink,
            Align::Center,
        );
    }
}

// research/63-hud-code.md, 542f48/5e0300/5e0050 (élevée).
// Décalage logique avant projection, alignement 3 interprété comme centré (M).
fn hud_text_passes([x, y]: [f32; 2], tint: Color) -> [([f32; 2], Color); 2] {
    let alpha = (255. * tint.a).round() as u8;
    [
        ([x + 1., y + 1.], color(0, 0, 0, alpha / 3)),
        ([x, y], tint),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_shadow_precedes_text_in_logical_space() {
        assert_eq!(
            hud_text_passes([20., 12.], WHITE),
            [([21., 13.], color(0, 0, 0, 85)), ([20., 12.], WHITE)]
        );
        assert_eq!(
            hud_text_passes([0., 0.], color(255, 255, 255, 128))[0].1,
            color(0, 0, 0, 42)
        );
    }

    #[test]
    fn hud_name_counts_unicode_scalars_and_uses_localized_fallback() {
        let lang = HashMap::from([("MessageHUD_Name".into(), "12345678".into())]);
        for (name, expected) in [
            (Some("é🙂"), "é🙂"),
            (Some("123456é"), "123456é"),
            (Some("é🙂34567x"), "é🙂34567..."),
            (Some(""), "1234567..."),
            (None, "1234567..."),
        ] {
            assert_eq!(hud_name(name, &lang).as_deref(), Some(expected));
        }
        assert_eq!(hud_name(None, &HashMap::new()), None);
    }

    #[test]
    fn hud_xp_truncates_before_projection_and_hides_early_percentages() {
        let bar = Bounds {
            x: 10.,
            y: 30.,
            w: 105.,
            h: 9.,
        };
        let (fill, percent, pen) = xp_bar(bar, 2, 0.379);
        assert_eq!(fill.w, 39.);
        assert_eq!(percent, Some(37));
        assert_eq!(pen, [67., 36.]);
        assert_eq!(xp_bar(bar, 1, 0.5).1, None);
        assert_eq!(xp_bar(bar, 2, 0.009).1, None);
        assert_eq!(xp_bar(bar, 3, 0.).1, Some(0));
    }

    #[test]
    fn hud_drawer_language_keys_and_width_limits() {
        assert_eq!(
            (GOALS_KEY, STUFF_KEY),
            ("MessageHUD_Quest", "MessageHUD_Tools")
        );
        assert_eq!(drawer_style(true, 90., None), (90., 0.7));
        assert_eq!(drawer_style(true, 90., Some(12)), (88., 0.7));
        assert_eq!(drawer_style(false, 90., None), (90., 1.));
        assert_eq!(drawer_style(false, 90., Some(6)), (90., 0.9));
    }

    #[test]
    fn hud_action_hits_fit_and_never_overlap() {
        for (w, h) in [(938., 522.), (1280., 720.)] {
            let hud = HudLayout::new(w, h);
            for (hit, visual) in hud.action_hits.into_iter().zip(hud.actions) {
                assert!(hit.x >= 0. && hit.y >= 0. && hit.x + hit.w <= w && hit.y + hit.h <= h);
                assert_eq!(hit.x, visual.x - 12.);
                assert!(hit.contains(visual.center()));
                for other in hud.controls() {
                    if other != hit {
                        assert!(!hit.overlaps(other), "{hit:?} vs {other:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn hud_text_projects_once_into_its_plate() {
        let hud = HudLayout::new(938., 522.);
        for window in [[938, 522], [1280, 720]] {
            let view = Viewport::hud(window).unwrap();
            for plate in [
                hud.coins,
                hud.acorns,
                hud.vip,
                hud.player_name,
                hud.goals_badge,
                hud.goals,
                hud.stuff,
            ] {
                let pen = view
                    .project(RenderRect {
                        origin: plate.pen(0.72),
                        size: [0., 0.],
                    })
                    .origin;
                let r = screen_rect(view, plate);
                assert!((pen[0] - r.center().x).abs() < 0.01);
                assert!(r.contains(pen.into()));
            }
        }
    }

    #[test]
    fn measured_palette_and_button_states() {
        let normal = ButtonState::default();
        assert_eq!(action_color(true, true, normal), GREEN);
        for primary in [true, false] {
            let hover = ButtonState {
                hovered: true,
                ..normal
            };
            let pressed = ButtonState {
                pressed: true,
                ..hover
            };
            assert_ne!(
                action_color(primary, true, hover),
                action_color(primary, true, pressed)
            );
            assert_eq!(
                action_color(primary, false, normal),
                action_color(primary, false, pressed)
            );
        }
    }

    #[test]
    fn hud_layout_stays_in_bounds_at_reference_and_window_sizes() {
        for (width, height) in [(938.0, 522.0), (1280.0, 720.0)] {
            let layout = HudLayout::new(width, height);
            let all = [
                layout.top_bar,
                layout.player_name,
                layout.level,
                layout.vip,
                layout.avatar,
                layout.coins,
                layout.coins_plus,
                layout.acorns,
                layout.acorns_plus,
                layout.menu,
                layout.goals,
                layout.goals_badge,
                layout.stuff,
                layout.zoom_out,
                layout.zoom_in,
                layout.fullscreen,
                layout.footer,
            ]
            .into_iter()
            .chain(layout.actions);
            for rect in all {
                assert!(rect.x >= 0.0 && rect.y >= 0.0);
                assert!(rect.x + rect.w <= width);
                assert!(rect.y + rect.h <= height);
                assert!(rect.contains(rect.center()));
            }
            assert!(layout.footer.x > layout.goals.x + layout.goals.w);
            assert!(layout.footer.x + layout.footer.w < layout.stuff.x);
            assert!(layout.footer.y > layout.goals.y);
            let controls = [
                layout.goals,
                layout.stuff,
                layout.menu,
                layout.vip,
                layout.avatar,
                layout.coins_plus,
                layout.acorns_plus,
                layout.zoom_out,
                layout.zoom_in,
                layout.fullscreen,
            ]
            .into_iter()
            .chain(layout.actions);
            let controls: Vec<_> = controls.collect();
            for (index, left) in controls.iter().enumerate() {
                assert!(left.w >= TARGET && left.h >= TARGET);
                for right in controls.iter().skip(index + 1) {
                    assert!(!left.overlaps(*right), "{left:?} overlaps {right:?}");
                }
            }
        }
    }

    #[test]
    fn grid_cells_stay_inside_their_panel() {
        let panel = Rect::new(10.0, 20.0, 300.0, 180.0);
        let cells = grid(panel, 3, 2, 6.0);
        assert_eq!(cells.len(), 6);
        assert!(cells
            .iter()
            .all(|cell| { panel.contains(vec2(cell.x, cell.y)) && cell.right() <= panel.right() }));
        assert_eq!(grid(panel, 0, 2, 6.0).len(), 0);
    }

    #[test]
    fn hud_labels_are_formatted_from_language_entries_only() {
        let keys = [
            "MessageHUD_Name",
            "VIP_Title_VIP",
            "MessageHUD_Quest",
            "MessageHUD_Tools",
            "MessageHUD_Tools_Menu",
            "MessageHUD_Tools_Shop",
            "MessageBreedingMenu_Title",
            "MessageCollection_Title",
            "Achievement_Popup_Complete",
            "MainOptions",
        ];
        let lang: HashMap<_, _> = keys
            .into_iter()
            .enumerate()
            .map(|(index, key)| (key.to_string(), format!("Localized {index}")))
            .chain([("HUD_Count".to_string(), "Count %i".to_string())])
            .collect();
        assert_eq!(
            localized(&lang, "MessageHUD_Quest").as_deref(),
            Some("Localized 2")
        );
        for key in keys {
            assert!(localized(&lang, key).is_some());
        }
        assert_eq!(
            super::super::format_lang(lang.get("HUD_Count").unwrap(), &lang, &["3".to_string()])
                .as_deref(),
            Some("Count 3")
        );
        assert_eq!(localized(&lang, "missing_hud_label"), None);
        let marker: String = ['[', 'x', ']'].into_iter().collect();
        assert!(!lang.values().any(|value| value.contains(&marker)));
    }
}
