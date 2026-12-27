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

// =====================================================================
// C36 — navigation, pile de fenêtres et saisie unifiées.
//
// Provenance : research/30 §3.1 (`FUN_004bcc38` : tableau de panneaux
// actifs + fermeture par identifiant) et §3.2 (retour `FUN_0049e844` :
// ferme une pile, `sfx_ui_denied` si un panneau bloquant subsiste). Les
// gardes dispersées de main.rs (`popup`, `quest_modal`, `arcade_open`,
// `panel_shown`, `world_input`, `viewer_input`) sont réunies ici en une
// seule règle. Aucune valeur de jeu : règles d'entrée client uniquement.
// =====================================================================

/// Seuil de glissement, en pixels du canevas 938×522 : au-delà, l'appui
/// devient un glissement et n'active plus le contrôle. Convention client
/// provisoire (aucune constante lue dans l'original, confiance basse).
#[allow(dead_code)]
pub(super) const DRAG_THRESHOLD: f32 = 10.;

/// Fenêtres modales au-dessus du village, écrans hors `Panel` compris.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Window {
    /// Écran titre / chargement, avant l'entrée dans le village.
    Menu,
    /// Panneau plein écran du village (`Panel` de main.rs).
    Panel(Panel),
    /// Mini-jeux (`arcade_open`).
    Arcade,
    /// Dialogue de quête guidée (`quest_flow`).
    Quest,
    /// Popup de récompense ou de collection complète (`completion`).
    Popup,
}

#[allow(dead_code)]
impl Window {
    /// Rang de priorité modale (le plus grand capte l'entrée en premier).
    /// Ordre repris des gardes de main.rs : `completion` (popup) ferme
    /// tout, `quest_flow` bloque `controls.read` et le bloc panneau,
    /// `arcade_open` bloque le bloc panneau et le village, un panneau
    /// bloque le village.
    pub(super) fn rank(self) -> u8 {
        match self {
            Self::Menu => 0,
            Self::Panel(_) => 1,
            Self::Arcade => 2,
            Self::Quest => 3,
            Self::Popup => 4,
        }
    }

    /// Étiquette de diagnostic (`event!`) sans fuite de libellé `.LANG`.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Menu => "menu",
            Self::Panel(panel) => panel.name(),
            Self::Arcade => "arcade",
            Self::Quest => "quest",
            Self::Popup => "popup",
        }
    }
}

impl Panel {
    /// Nom technique stable du panneau pour les journaux et les tests.
    #[allow(dead_code)]
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Shop => "shop",
            Self::Quests => "quests",
            Self::Nursery => "nursery",
            Self::Collections => "collections",
            Self::Achievements => "achievements",
            Self::Unlocks => "unlocks",
            Self::Status => "status",
            Self::Vip => "vip",
            Self::Events => "events",
            Self::Help => "help",
            Self::Guide => "guide",
            Self::Options => "options",
        }
    }
}

/// Sous-niveau interne de la fenêtre supérieure. `Échap` les referme un par
/// un avant la fenêtre : confirmation d'achat, fiche boutique, fiche
/// nurserie (ordre actuel de main.rs, lignes 3739-3760).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Detail {
    /// Fiche ou détail d'un élément.
    Sheet,
    /// Confirmation en attente (achat).
    Confirm,
}

/// Résultat d'un retour (`Échap` / bouton retour).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Back {
    /// Un sous-niveau interne a été refermé.
    Detail(Detail),
    /// Une fenêtre a été refermée ; la pile peut encore bloquer le village.
    Window(Window),
    /// La pile est vide : l'entrée revient au village.
    Village,
}

/// Entrée pointeur, déjà convertie en coordonnées de scène par `ScreenMap`.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum PointerEvent {
    Down {
        pointer: u64,
        point: [f32; 2],
    },
    Move {
        pointer: u64,
        point: [f32; 2],
    },
    Up {
        pointer: u64,
        point: [f32; 2],
    },
    /// Annulation système (perte de focus, interruption de geste).
    Cancel {
        pointer: u64,
    },
}

/// Effet d'un événement pointeur routé vers la fenêtre supérieure.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PointerOutcome {
    /// Relâchement dans la même cible que l'appui : action déclenchée.
    Activate(usize),
    /// Cible atteinte à l'appui : le pointeur est capturé.
    Captured(usize),
    /// Entrée consommée par la fenêtre sans activer de contrôle.
    Consumed,
    /// Geste annulé : relâchement dehors, glissement ou annulation.
    Cancelled,
    /// Pointeur supplémentaire ignoré pendant la capture (multitouch).
    Ignored,
    /// Aucune fenêtre : l'entrée appartient au village.
    World,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    pointer: u64,
    target: usize,
    layer: Window,
    origin: [f32; 2],
    dragged: bool,
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Pile de fenêtres, focus, capture du pointeur et priorité modale.
///
/// Remplace `panel: Option<Panel>` et les gardes dispersées de main.rs :
/// une seule structure décide qui reçoit clic, molette, glissement, clavier
/// et retour. Le rendu et la simulation restent hors de ce module.
#[allow(dead_code)]
#[derive(Default)]
pub(super) struct Navigation {
    windows: Vec<Window>,
    details: Vec<Detail>,
    focus: Option<usize>,
    press: Option<Press>,
}

#[allow(dead_code)]
impl Navigation {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn top(&self) -> Option<Window> {
        self.windows.last().copied()
    }

    pub(super) fn depth(&self) -> usize {
        self.windows.len()
    }

    pub(super) fn detail(&self) -> Option<Detail> {
        self.details.last().copied()
    }

    pub(super) fn is_open(&self) -> bool {
        !self.windows.is_empty()
    }

    /// Priorité modale courante (0 = village).
    pub(super) fn priority(&self) -> u8 {
        self.top().map_or(0, Window::rank)
    }

    /// Le village ne reçoit clic, molette, glissement ni raccourci tant
    /// qu'une fenêtre est ouverte (`world_input` / `viewer_input`).
    pub(super) fn world_receives(&self) -> bool {
        self.windows.is_empty()
    }

    /// Ouvre une fenêtre. `4bcc38` retire l'identifiant du tableau actif
    /// avant de le réouvrir : un doublon n'est jamais empilé, la fenêtre
    /// déjà ouverte remonte au sommet. Rend `true` si la pile a changé.
    pub(super) fn open(&mut self, window: Window) -> bool {
        if self.windows.last() == Some(&window) {
            return false;
        }
        self.windows.retain(|open| *open != window);
        self.windows.push(window);
        self.reset_input();
        true
    }

    /// Bascule d'un raccourci (`toggle_panel`) : la fenêtre du sommet se
    /// referme, sinon elle s'ouvre au sommet.
    pub(super) fn toggle(&mut self, window: Window) -> bool {
        if self.windows.last() == Some(&window) {
            self.windows.pop();
            self.reset_input();
            false
        } else {
            self.open(window);
            true
        }
    }

    /// Fermeture par identifiant (`4bcc38`) : retire la fenêtre où qu'elle
    /// soit dans la pile. Rend `true` si elle était ouverte.
    pub(super) fn close(&mut self, window: Window) -> bool {
        let before = self.windows.len();
        self.windows.retain(|open| *open != window);
        if self.windows.len() == before {
            return false;
        }
        if self.windows.is_empty() {
            self.details.clear();
        }
        self.reset_input();
        true
    }

    /// Ouvre un sous-niveau de la fenêtre supérieure (fiche, confirmation).
    pub(super) fn open_detail(&mut self, detail: Detail) -> bool {
        if self.windows.is_empty() {
            return false;
        }
        self.details.push(detail);
        self.reset_input();
        true
    }

    /// Retour : referme d'abord le sous-niveau interne, puis la fenêtre du
    /// sommet. Une fenêtre sous-jacente reste ouverte et bloque toujours le
    /// village : deux niveaux ouverts demandent deux retours avant le village.
    pub(super) fn back(&mut self) -> Back {
        self.reset_input();
        if let Some(detail) = self.details.pop() {
            return Back::Detail(detail);
        }
        match self.windows.pop() {
            Some(window) => Back::Window(window),
            None => Back::Village,
        }
    }

    /// Molette : seule la fenêtre du sommet la consomme. `None` désigne le
    /// village (zoom caméra), seulement quand aucune fenêtre n'est ouverte.
    pub(super) fn wheel(&self) -> Option<Window> {
        self.top()
    }

    /// Focus clavier de la fenêtre supérieure. Il ne traverse jamais une
    /// modale : chaque changement de pile le remet à zéro.
    pub(super) fn focus(&self) -> Option<usize> {
        self.focus
    }

    pub(super) fn set_focus(&mut self, index: Option<usize>) {
        self.focus = index.filter(|_| self.top().is_some());
    }

    /// Cyclage `F6` borné aux contrôles de la fenêtre supérieure.
    pub(super) fn cycle_focus(&mut self, reverse: bool, count: usize) {
        if self.top().is_none() || count == 0 {
            self.focus = None;
            return;
        }
        self.focus = Some(match (self.focus, reverse) {
            (Some(index), false) => (index + 1) % count,
            (Some(index), true) => (index + count - 1) % count,
            (None, false) => 0,
            (None, true) => count - 1,
        });
    }

    /// Activation clavier : uniquement sur la fenêtre supérieure et son focus.
    pub(super) fn activate_focus(&self) -> Option<usize> {
        self.top().and(self.focus)
    }

    /// Clic village filtré par la pile : `Nothing` derrière une fenêtre
    /// (même règle que `world_input` de main.rs).
    pub(super) fn world_click(
        &self,
        hit: Option<usize>,
        ready: impl Fn(usize) -> bool,
    ) -> WorldClick {
        if !self.world_receives() {
            return WorldClick::Nothing;
        }
        super::world_click(hit, ready)
    }

    /// Routage pointeur vers la fenêtre supérieure. L'appui capture le
    /// pointeur sur la cible atteinte ; l'action n'est déclenchée qu'au
    /// relâchement dans la même cible, sans glissement ni changement de
    /// fenêtre. Un second pointeur est ignoré tant que la capture dure.
    pub(super) fn pointer(
        &mut self,
        event: PointerEvent,
        hit: impl Fn([f32; 2]) -> Option<usize>,
    ) -> PointerOutcome {
        let Some(layer) = self.top() else {
            self.press = None;
            return PointerOutcome::World;
        };
        match event {
            PointerEvent::Down { pointer, point } => {
                if self.press.is_some() {
                    // Multitouch : le premier pointeur garde la capture.
                    return PointerOutcome::Ignored;
                }
                match hit(point) {
                    Some(target) => {
                        self.press = Some(Press {
                            pointer,
                            target,
                            layer,
                            origin: point,
                            dragged: false,
                        });
                        PointerOutcome::Captured(target)
                    }
                    None => PointerOutcome::Consumed,
                }
            }
            PointerEvent::Move { pointer, point } => {
                let Some(press) = self.press else {
                    return PointerOutcome::Consumed;
                };
                if press.pointer != pointer {
                    return PointerOutcome::Ignored;
                }
                if press.layer != layer {
                    self.press = None;
                    return PointerOutcome::Cancelled;
                }
                let dragged = press.dragged || distance(point, press.origin) > DRAG_THRESHOLD;
                self.press = Some(Press { dragged, ..press });
                PointerOutcome::Consumed
            }
            PointerEvent::Up { pointer, point } => {
                let Some(press) = self.press else {
                    return PointerOutcome::Consumed;
                };
                if press.pointer != pointer {
                    return PointerOutcome::Ignored;
                }
                self.press = None;
                if press.dragged || press.layer != layer {
                    return PointerOutcome::Cancelled;
                }
                if hit(point) == Some(press.target) {
                    PointerOutcome::Activate(press.target)
                } else {
                    PointerOutcome::Cancelled
                }
            }
            PointerEvent::Cancel { pointer } => match self.press {
                Some(press) if press.pointer == pointer => {
                    self.press = None;
                    PointerOutcome::Cancelled
                }
                Some(_) => PointerOutcome::Ignored,
                None => PointerOutcome::Consumed,
            },
        }
    }

    fn reset_input(&mut self) {
        self.focus = None;
        self.press = None;
    }
}

/// Transformation unique entre pixels physiques et canevas de scène
/// 938×522 (`Viewport::hud`). Remplace les copies `hud_viewport`/`hud_rect`
/// de main.rs et `scene_ui::pointer` : le dessin (`screen`) et le test de
/// clic (`scene`, `hits`) partagent la même origine, y compris les bandes
/// noires (letterbox) qui ne reçoivent aucun clic.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub(super) struct ScreenMap {
    window: [u32; 2],
    view: Viewport,
}

#[allow(dead_code)]
impl ScreenMap {
    pub(super) fn new(window: [u32; 2]) -> Option<Self> {
        let window = [window[0].max(1), window[1].max(1)];
        Some(Self {
            window,
            view: Viewport::hud(window)?,
        })
    }

    pub(super) fn window(&self) -> [u32; 2] {
        self.window
    }

    /// Pixel physique → canevas de scène ; `None` dans le letterbox.
    pub(super) fn scene(&self, point: [f32; 2]) -> Option<[f32; 2]> {
        self.view.unproject(point)
    }

    /// Boîte du canevas de scène → pixels physiques.
    pub(super) fn screen(&self, rect: RenderRect) -> Rect {
        let p = self.view.project(rect);
        Rect::new(p.origin[0], p.origin[1], p.size[0], p.size[1])
    }

    /// Test de clic en pixels physiques, bornes incluses (`6642c0`).
    pub(super) fn hits(&self, rect: RenderRect, point: [f32; 2]) -> bool {
        let Some(p) = self.scene(point) else {
            return false;
        };
        p[0] >= rect.origin[0]
            && p[0] <= rect.origin[0] + rect.size[0]
            && p[1] >= rect.origin[1]
            && p[1] <= rect.origin[1] + rect.size[1]
    }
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

    // ---------------------------------------------------------------
    // C36 — cas de recette : pile de fenêtres, capture, molette,
    // glissement, multitouch, Échap, aucun clic village derrière une modale.
    // ---------------------------------------------------------------

    fn inside(point: [f32; 2]) -> Option<usize> {
        (0. ..=200.)
            .contains(&point[0])
            .then_some(3)
            .filter(|_| (0. ..=100.).contains(&point[1]))
    }

    #[test]
    fn two_levels_require_two_backs_before_the_village() {
        let mut nav = Navigation::new();
        assert!(nav.world_receives());
        assert_eq!(nav.back(), Back::Village);
        // Deux niveaux : aide puis options.
        nav.open(Window::Panel(Panel::Help));
        nav.open(Window::Panel(Panel::Options));
        assert_eq!(nav.depth(), 2);
        assert!(!nav.world_receives());
        assert_eq!(
            nav.back(),
            Back::Window(Window::Panel(Panel::Options)),
            "le premier retour ne referme que le niveau du dessus"
        );
        assert_eq!(nav.top(), Some(Window::Panel(Panel::Help)));
        assert!(!nav.world_receives(), "le niveau inférieur reste modal");
        assert_eq!(nav.back(), Back::Window(Window::Panel(Panel::Help)));
        assert!(nav.world_receives(), "deux retours rendent le village");
        assert_eq!(
            nav.back(),
            Back::Village,
            "un retour de plus est sans effet"
        );
    }

    #[test]
    fn closing_by_id_and_toggling_never_stack_duplicates() {
        let mut nav = Navigation::new();
        // Raccourci : ouvrir deux fois le même panneau referme (toggle_panel).
        assert!(nav.toggle(Window::Panel(Panel::Shop)));
        assert_eq!(nav.depth(), 1);
        assert!(!nav.toggle(Window::Panel(Panel::Shop)));
        assert_eq!(nav.depth(), 0);
        // Ouvrir un panneau déjà présent le remonte sans doublon (4bcc38).
        nav.open(Window::Panel(Panel::Shop));
        nav.open(Window::Panel(Panel::Collections));
        assert!(nav.open(Window::Panel(Panel::Shop)));
        assert_eq!(nav.depth(), 2);
        assert_eq!(nav.top(), Some(Window::Panel(Panel::Shop)));
        // Fermeture par identifiant, où qu'il soit dans la pile.
        assert!(nav.close(Window::Panel(Panel::Collections)));
        assert_eq!(nav.depth(), 1);
        assert_eq!(nav.top(), Some(Window::Panel(Panel::Shop)));
        assert!(nav.close(Window::Panel(Panel::Shop)));
        assert!(!nav.close(Window::Panel(Panel::Shop)));
        assert!(nav.world_receives());
    }

    #[test]
    fn press_inside_release_outside_cancels_without_action() {
        let mut nav = Navigation::new();
        nav.open(Window::Panel(Panel::Shop));
        assert_eq!(
            nav.pointer(
                PointerEvent::Down {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Captured(3)
        );
        // Relâchement hors de la cible : aucune activation.
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [400., 40.]
                },
                inside
            ),
            PointerOutcome::Cancelled
        );
        // Relâchement dans une autre cible : annulé aussi (pas d'action B).
        assert_eq!(
            nav.pointer(
                PointerEvent::Down {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Captured(3)
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [40., 40.]
                },
                |p| inside(p).map(|_| 9)
            ),
            PointerOutcome::Cancelled
        );
        // Double activation : sans nouvel appui, rien n'est déclenché.
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Consumed
        );
        // Geste nominal : appui et relâchement dans la même cible.
        assert_eq!(
            nav.pointer(
                PointerEvent::Down {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Captured(3)
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [41., 41.]
                },
                inside
            ),
            PointerOutcome::Activate(3)
        );
    }

    #[test]
    fn gesture_cancels_on_drag_pointer_cancel_and_window_change() {
        let mut nav = Navigation::new();
        nav.open(Window::Panel(Panel::Shop));
        // Une micro-tolérance sous le seuil n'annule pas le clic.
        nav.pointer(
            PointerEvent::Down {
                pointer: 1,
                point: [40., 40.],
            },
            inside,
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Move {
                    pointer: 1,
                    point: [45., 40.]
                },
                inside
            ),
            PointerOutcome::Consumed
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [45., 40.]
                },
                inside
            ),
            PointerOutcome::Activate(3)
        );
        // Glissement au-delà du seuil : le relâchement dans la cible est annulé.
        nav.pointer(
            PointerEvent::Down {
                pointer: 1,
                point: [40., 40.],
            },
            inside,
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Move {
                    pointer: 1,
                    point: [40. + DRAG_THRESHOLD + 1., 40.]
                },
                inside
            ),
            PointerOutcome::Consumed
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Cancelled
        );
        // Annulation système du geste.
        nav.pointer(
            PointerEvent::Down {
                pointer: 1,
                point: [40., 40.],
            },
            inside,
        );
        assert_eq!(
            nav.pointer(PointerEvent::Cancel { pointer: 1 }, inside),
            PointerOutcome::Cancelled
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Consumed
        );
        // Un changement de fenêtre pendant l'appui annule la capture.
        nav.pointer(
            PointerEvent::Down {
                pointer: 1,
                point: [40., 40.],
            },
            inside,
        );
        nav.open(Window::Arcade);
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Consumed
        );
    }

    #[test]
    fn wheel_only_reaches_the_top_window() {
        let mut nav = Navigation::new();
        // Sans fenêtre, la molette appartient au village (zoom caméra).
        assert_eq!(nav.wheel(), None);
        assert!(nav.world_receives());
        nav.open(Window::Panel(Panel::Shop));
        assert_eq!(nav.wheel(), Some(Window::Panel(Panel::Shop)));
        nav.open(Window::Panel(Panel::Nursery));
        assert_eq!(nav.wheel(), Some(Window::Panel(Panel::Nursery)));
        assert!(!nav.world_receives(), "le zoom du village est bloqué");
        nav.back();
        assert_eq!(nav.wheel(), Some(Window::Panel(Panel::Shop)));
        nav.back();
        assert_eq!(nav.wheel(), None);
    }

    #[test]
    fn multitouch_second_pointer_is_ignored() {
        let mut nav = Navigation::new();
        nav.open(Window::Panel(Panel::Shop));
        assert_eq!(
            nav.pointer(
                PointerEvent::Down {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Captured(3)
        );
        // Second doigt pendant la capture : ignoré, sans écraser le premier.
        assert_eq!(
            nav.pointer(
                PointerEvent::Down {
                    pointer: 2,
                    point: [80., 80.]
                },
                inside
            ),
            PointerOutcome::Ignored
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Move {
                    pointer: 2,
                    point: [80., 81.]
                },
                inside
            ),
            PointerOutcome::Ignored
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 2,
                    point: [80., 80.]
                },
                inside
            ),
            PointerOutcome::Ignored
        );
        assert_eq!(
            nav.pointer(PointerEvent::Cancel { pointer: 2 }, inside),
            PointerOutcome::Ignored
        );
        // Le premier pointeur termine le geste normalement, une seule fois.
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Activate(3)
        );
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Consumed
        );
    }

    #[test]
    fn escape_unwinds_details_then_windows() {
        let mut nav = Navigation::new();
        // Aucun sous-niveau ne s'ouvre sans fenêtre.
        assert!(!nav.open_detail(Detail::Sheet));
        nav.open(Window::Panel(Panel::Shop));
        assert!(nav.open_detail(Detail::Sheet));
        assert!(nav.open_detail(Detail::Confirm));
        assert_eq!(nav.detail(), Some(Detail::Confirm));
        // Échap referme la confirmation, puis la fiche, puis le panneau.
        assert_eq!(nav.back(), Back::Detail(Detail::Confirm));
        assert_eq!(nav.detail(), Some(Detail::Sheet));
        assert!(!nav.world_receives());
        assert_eq!(nav.back(), Back::Detail(Detail::Sheet));
        assert_eq!(nav.detail(), None);
        assert_eq!(nav.top(), Some(Window::Panel(Panel::Shop)));
        assert_eq!(nav.back(), Back::Window(Window::Panel(Panel::Shop)));
        assert_eq!(nav.back(), Back::Village);
        // Un appui en cours est annulé par Échap : le niveau inférieur
        // reste modal et ne reçoit pas l'activation.
        nav.open(Window::Panel(Panel::Shop));
        nav.open(Window::Panel(Panel::Quests));
        nav.pointer(
            PointerEvent::Down {
                pointer: 1,
                point: [40., 40.],
            },
            inside,
        );
        assert_eq!(nav.back(), Back::Window(Window::Panel(Panel::Quests)));
        assert_eq!(
            nav.pointer(
                PointerEvent::Up {
                    pointer: 1,
                    point: [40., 40.]
                },
                inside
            ),
            PointerOutcome::Consumed
        );
        assert_eq!(nav.back(), Back::Window(Window::Panel(Panel::Shop)));
    }

    #[test]
    fn no_world_action_behind_any_window() {
        let ready = |_: usize| true;
        let mut nav = Navigation::new();
        // État nominal du village : le clic atteint l'objet prêt.
        assert_eq!(nav.world_click(Some(4), ready), WorldClick::Collect(4));
        assert_eq!(
            nav.pointer(
                PointerEvent::Down {
                    pointer: 1,
                    point: [5., 5.]
                },
                |_| None
            ),
            PointerOutcome::World
        );
        for window in [
            Window::Menu,
            Window::Panel(Panel::Shop),
            Window::Arcade,
            Window::Quest,
            Window::Popup,
        ] {
            let mut nav = Navigation::new();
            nav.open(window);
            assert!(!nav.world_receives(), "{}", window.name());
            assert_eq!(
                nav.world_click(Some(4), ready),
                WorldClick::Nothing,
                "clic village refusé derrière {}",
                window.name()
            );
            assert_eq!(
                nav.pointer(
                    PointerEvent::Down {
                        pointer: 1,
                        point: [5., 5.]
                    },
                    |_| None
                ),
                PointerOutcome::Consumed,
                "appui hors contrôle consommé par {}",
                window.name()
            );
            assert_eq!(nav.wheel(), Some(window));
        }
    }

    #[test]
    fn modal_priority_order_matches_main_guards() {
        assert!(Window::Popup.rank() > Window::Quest.rank());
        assert!(Window::Quest.rank() > Window::Arcade.rank());
        assert!(Window::Arcade.rank() > Window::Panel(Panel::Vip).rank());
        assert!(Window::Panel(Panel::Vip).rank() > Window::Menu.rank());
        assert_eq!(Navigation::new().priority(), 0);
        let mut nav = Navigation::new();
        nav.open(Window::Panel(Panel::Help));
        assert_eq!(nav.priority(), Window::Panel(Panel::Help).rank());
        nav.open(Window::Arcade);
        assert_eq!(nav.priority(), Window::Arcade.rank());
        nav.back();
        assert_eq!(nav.priority(), Window::Panel(Panel::Help).rank());
        // Chaque panneau a un nom de diagnostic non vide.
        for panel in [
            Panel::Shop,
            Panel::Quests,
            Panel::Nursery,
            Panel::Collections,
            Panel::Achievements,
            Panel::Unlocks,
            Panel::Status,
            Panel::Vip,
            Panel::Events,
            Panel::Help,
            Panel::Guide,
            Panel::Options,
        ] {
            assert!(!panel.name().is_empty());
            assert!(!Window::Panel(panel).name().is_empty());
        }
    }

    #[test]
    fn focus_never_crosses_a_modal() {
        let mut nav = Navigation::new();
        nav.cycle_focus(false, 5);
        assert_eq!(nav.focus(), None, "pas de focus sans fenêtre");
        nav.open(Window::Panel(Panel::Shop));
        nav.cycle_focus(false, 5);
        assert_eq!(nav.focus(), Some(0));
        nav.cycle_focus(false, 5);
        assert_eq!(nav.focus(), Some(1));
        nav.cycle_focus(true, 5);
        assert_eq!(nav.focus(), Some(0));
        nav.cycle_focus(true, 5);
        assert_eq!(nav.focus(), Some(4));
        assert_eq!(nav.activate_focus(), Some(4));
        // Nouveau niveau : le focus ne traverse pas la modale.
        nav.open(Window::Panel(Panel::Collections));
        assert_eq!(nav.focus(), None);
        assert_eq!(nav.activate_focus(), None);
        // Retour : l'ancien focus n'est pas restauré implicitement.
        nav.set_focus(Some(2));
        nav.back();
        assert_eq!(nav.focus(), None);
        nav.open(Window::Panel(Panel::Guide));
        nav.cycle_focus(false, 0);
        assert_eq!(nav.focus(), None);
    }

    fn approx(a: [f32; 2], b: [f32; 2]) {
        assert!(
            (a[0] - b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001,
            "{a:?} != {b:?}"
        );
    }

    #[test]
    fn screen_map_round_trips_both_references_and_large_format() {
        let rect = RenderRect {
            origin: [100., 60.],
            size: [200., 44.],
        };
        // 938×522 : canevas de référence, transformation identité.
        let reference = ScreenMap::new([938, 522]).unwrap();
        assert_eq!(reference.window(), [938, 522]);
        approx(reference.scene([120., 80.]).unwrap(), [120., 80.]);
        // 1280×720, 1920×1080 et un format large 3440×1440.
        for window in [[1280, 720], [1920, 1080], [3440, 1440]] {
            let map = ScreenMap::new(window).unwrap();
            let physical = map.screen(rect);
            // Aller-retour : un point du canevas projeté puis relu.
            let point = [140., 72.];
            let probe = map.screen(RenderRect {
                origin: point,
                size: [1., 1.],
            });
            approx(map.scene([probe.x, probe.y]).unwrap(), point);
            // Le centre de la boîte projetée touche la boîte de scène.
            let center = [physical.x + physical.w * 0.5, physical.y + physical.h * 0.5];
            assert!(map.hits(rect, center), "centre hors cible en {window:?}");
            assert!(!map.hits(rect, [physical.x - 20., center[1]]));
        }
        // Bande noire (letterbox) : aucun clic ne touche une cible.
        let wide = ScreenMap::new([3440, 1440]).unwrap();
        assert_eq!(wide.scene([10., 700.]), None);
        assert!(!wide.hits(rect, [10., 700.]));
        let hd = ScreenMap::new([1280, 720]).unwrap();
        assert_eq!(hd.scene([640., 0.]), None);
        assert!(!hd.hits(rect, [640., 0.]));
    }
}
