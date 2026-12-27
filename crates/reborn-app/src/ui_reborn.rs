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
    pub(super) fn pen(self, baseline: f32) -> [f32; 2] {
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ButtonState {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
}

pub(super) fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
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

#[allow(dead_code)]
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

#[allow(dead_code)]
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

#[allow(dead_code)]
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

#[cfg(test)]
mod tests {
    use super::*;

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
