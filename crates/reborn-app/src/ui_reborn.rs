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

/// Coin haut-droit child (fermeture) ancré dans le parent. Un parent plus
/// petit que `TARGET` réduit le coin au lieu de le faire déborder.
pub(super) fn corner(panel: Bounds) -> Bounds {
    let pw = panel.w.max(0.);
    let ph = panel.h.max(0.);
    let w = TARGET.min(pw);
    let h = TARGET.min(ph);
    Bounds {
        x: panel.x + pw - w,
        y: panel.y,
        w,
        h,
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

/// Rayon et contour d'un cadre, bornés à la taille disponible : un cadre
/// plus petit que les marges garde un corps non négatif (taille minimale).
/// Mesures des fiches V3/V5 (`research/63`), plafonds inchangés.
pub(super) fn surface_metrics(w: f32, h: f32) -> (f32, f32) {
    let w = w.max(0.);
    let h = h.max(0.);
    let radius = (h * 0.12).clamp(3., 16.).min(w * 0.5).min(h * 0.5);
    let stroke = (h * 0.025).clamp(1.5, 4.).min(w * 0.25).min(h * 0.25);
    (radius, stroke)
}

pub(super) fn surface(r: Rect, fill: Color, edge: Color) {
    let (radius, stroke) = surface_metrics(r.w, r.h);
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

/// Rendu logique d'un bouton d'action : aplat, reflet et anneau de focus.
/// Extrait de `action` pour être mesuré sans contexte GL. Aucun champ ne
/// dépend des dimensions : les cinq états ne déplacent ni le bouton ni son
/// libellé.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ActionLook {
    pub fill: Color,
    pub highlight: bool,
    pub focus: bool,
}

pub(super) fn action_look(primary: bool, enabled: bool, state: ButtonState) -> ActionLook {
    ActionLook {
        fill: action_color(primary, enabled, state),
        highlight: enabled && !state.pressed,
        focus: state.focused,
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
    let look = action_look(primary, enabled, state);
    surface(r, with_alpha(look.fill, a), with_alpha(WHITE, a));
    if look.highlight {
        draw_rectangle(
            r.x + 4.,
            r.y + 3.,
            r.w - 8.,
            r.h * 0.22,
            with_alpha(WHITE, a * 0.18),
        );
    }
    // État de focus : même anneau doré que `button`/`tab` et les appelants
    // (`ui_menu`), dessiné hors des bornes : aucune géométrie ne change.
    if look.focus {
        focus(r);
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
    // Un intervalle plus grand que le parent est réduit pour garder toutes
    // les cellules non négatives et à l'intérieur du parent.
    let gap = gap.max(0.);
    let max_gap_x = if columns > 1 {
        bounds.w.max(0.) / (columns - 1) as f32
    } else {
        f32::INFINITY
    };
    let max_gap_y = if rows > 1 {
        bounds.h.max(0.) / (rows - 1) as f32
    } else {
        f32::INFINITY
    };
    let gap_x = gap.min(max_gap_x);
    let gap_y = gap.min(max_gap_y);
    let cell_w = ((bounds.w.max(0.) - gap_x * (columns - 1) as f32) / columns as f32).max(0.);
    let cell_h = ((bounds.h.max(0.) - gap_y * (rows - 1) as f32) / rows as f32).max(0.);
    (0..rows)
        .flat_map(|row| {
            (0..columns).map(move |col| {
                Rect::new(
                    bounds.x + col as f32 * (cell_w + gap_x),
                    bounds.y + row as f32 * (cell_h + gap_y),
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

/// Libellé `.LANG` formaté sans argument. Rend `None` si la clé manque, si la
/// valeur est vide ou un substituant sans valeur (PC-08), et si la valeur
/// recopie la clé technique demandée : une table incomplète ne doit jamais
/// afficher `MessageHUD_Quest` ou un identifiant du même genre (même garde que
/// `banner_label` dans `main.rs`). Aucun cache : la table passée est relue à
/// chaque appel, un changement de langue est donc pris en compte à chaud.
pub(super) fn localized(lang: &HashMap<String, String>, key: &str) -> Option<String> {
    localized_args(lang, key, &[])
}

/// Libellé `.LANG` formaté avec ses arguments, dans l'ordre des substituants
/// `%i`/`%d`/`%s` de la chaîne (pluriels, compteurs, nombres longs). Mêmes
/// rejets que `localized` : clé absente, texte vide, argument manquant ou
/// valeur égale à la clé technique. Sans argument, un libellé paramétré reste
/// masqué plutôt que d'exposer un jeton brut ; l'appelant fournit les valeurs
/// pour obtenir un libellé affichable (jamais une action anonyme).
#[allow(dead_code)]
pub(super) fn localized_args(
    lang: &HashMap<String, String>,
    key: &str,
    args: &[String],
) -> Option<String> {
    let raw = lang.get(key)?;
    let value = super::format_lang(raw, lang, args)?;
    let shown = value.trim();
    if shown.is_empty() || shown == key {
        return None;
    }
    Some(value)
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

/// Keep the sub-millisecond remainder across frames, including high refresh rates.
#[derive(Default)]
pub(super) struct FrameClock(f64);

impl FrameClock {
    pub(super) fn advance(&mut self, seconds: f32) -> u64 {
        if !seconds.is_finite() || seconds <= 0. {
            return 0;
        }
        let ms = self.0 + f64::from(seconds) * 1000.;
        let whole = ms.round();
        self.0 = ms - whole;
        whole as u64
    }
}

/// A held response must not carry into a newly exposed dialog.
#[derive(Default)]
pub(super) struct ResponseKeys(bool);

impl ResponseKeys {
    pub(super) fn sample(&mut self, down: bool) -> bool {
        let fresh = down && !self.0;
        self.0 = down;
        fresh
    }
}

struct WindowState {
    window: Window,
    focus: Option<usize>,
    details: Vec<(Detail, Option<usize>)>,
}

/// Pile de fenêtres, focus, capture du pointeur et priorité modale.
///
/// Remplace `panel: Option<Panel>` et les gardes dispersées de main.rs :
/// une seule structure décide qui reçoit clic, molette, glissement, clavier
/// et retour. Le rendu et la simulation restent hors de ce module.
#[allow(dead_code)]
#[derive(Default)]
pub(super) struct Navigation {
    windows: Vec<WindowState>,
    press: Option<Press>,
}

#[allow(dead_code)]
impl Navigation {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn top(&self) -> Option<Window> {
        self.windows.last().map(|state| state.window)
    }

    pub(super) fn depth(&self) -> usize {
        self.windows.len()
    }

    pub(super) fn detail(&self) -> Option<Detail> {
        self.windows.last()?.details.last().map(|entry| entry.0)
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
        if self.top() == Some(window) {
            return false;
        }
        let state = match self.windows.iter().position(|state| state.window == window) {
            Some(i) => self.windows.remove(i),
            None => WindowState { window, focus: None, details: Vec::new() },
        };
        self.windows.push(state);
        self.reset_input();
        true
    }

    /// Bascule d'un raccourci (`toggle_panel`) : la fenêtre du sommet se
    /// referme, sinon elle s'ouvre au sommet.
    pub(super) fn toggle(&mut self, window: Window) -> bool {
        if self.top() == Some(window) {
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
        self.windows.retain(|state| state.window != window);
        if self.windows.len() == before {
            return false;
        }
        self.reset_input();
        true
    }

    /// Ouvre un sous-niveau de la fenêtre supérieure (fiche, confirmation).
    pub(super) fn open_detail(&mut self, detail: Detail) -> bool {
        let Some(state) = self.windows.last_mut() else {
            return false;
        };
        if state.details.last().is_some_and(|entry| entry.0 == detail) {
            return false;
        }
        state.details.push((detail, None));
        self.reset_input();
        true
    }

    /// Retour : referme d'abord le sous-niveau interne, puis la fenêtre du
    /// sommet. Une fenêtre sous-jacente reste ouverte et bloque toujours le
    /// village : deux niveaux ouverts demandent deux retours avant le village.
    pub(super) fn back(&mut self) -> Back {
        self.reset_input();
        if let Some((detail, _)) = self.windows.last_mut().and_then(|state| state.details.pop()) {
            return Back::Detail(detail);
        }
        match self.windows.pop() {
            Some(state) => Back::Window(state.window),
            None => Back::Village,
        }
    }

    /// Molette : seule la fenêtre du sommet la consomme. `None` désigne le
    /// village (zoom caméra), seulement quand aucune fenêtre n'est ouverte.
    pub(super) fn wheel(&self) -> Option<Window> {
        self.top()
    }

    /// Chaque niveau garde son focus pendant qu’il est recouvert.
    pub(super) fn focus(&self) -> Option<usize> {
        let state = self.windows.last()?;
        state.details.last().map_or(state.focus, |entry| entry.1)
    }

    pub(super) fn set_focus(&mut self, index: Option<usize>) {
        if let Some(state) = self.windows.last_mut() {
            match state.details.last_mut() {
                Some(entry) => entry.1 = index,
                None => state.focus = index,
            }
        }
    }

    /// Cyclage `F6` borné aux contrôles de la fenêtre supérieure.
    pub(super) fn cycle_focus(&mut self, reverse: bool, count: usize) {
        if self.top().is_none() || count == 0 {
            self.set_focus(None);
            return;
        }
        self.set_focus(Some(match (self.focus(), reverse) {
            (Some(index), false) => (index + 1) % count,
            (Some(index), true) => (index + count - 1) % count,
            (None, false) => 0,
            (None, true) => count - 1,
        }));
    }

    /// Activation clavier : uniquement sur la fenêtre supérieure et son focus.
    pub(super) fn activate_focus(&self) -> Option<usize> {
        self.focus()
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

// =====================================================================
// C37 — composants, images et typographie.
//
// Provenance : mesures des fiches V3/V5 (`research/63`, `research/64`),
// `Viewport::hud` (référence 938×522) et conventions déjà utilisées par
// `main.rs` (`hud_label_scale`, `fit_text`). Aucune valeur de jeu :
// géométrie, texte et entrées client uniquement.
// =====================================================================

/// Taille de police minimale d'un libellé de contrôle. Aucune constante lue
/// dans l'original : convention client provisoire, confiance basse.
#[allow(dead_code)]
pub(super) const MIN_LABEL_SCALE: f32 = 0.55;

/// Échelle d'un libellé : réduit `preferred` pour tenir dans `available`,
/// sans descendre sous `minimum` (taille minimale lisible). Un libellé encore
/// trop large à cette taille est tronqué par `fit_label`.
#[allow(dead_code)]
pub(super) fn label_scale(width: f32, available: f32, preferred: f32, minimum: f32) -> f32 {
    let minimum = minimum.clamp(0., preferred.max(0.));
    preferred
        .min(available.max(0.) / width.max(1.))
        .max(minimum)
}

/// Échelle et texte affichés d'un libellé dans la largeur disponible.
/// Réutilise `fit_text` de `main.rs` (même troncature `...`, aucun doublon).
#[allow(dead_code)]
pub(super) fn fit_label(
    text: &str,
    available_px: f32,
    preferred: f32,
    minimum: f32,
    width_of: &dyn Fn(&str) -> f32,
) -> (f32, String) {
    let scale = label_scale(width_of(text), available_px, preferred, minimum);
    (scale, super::fit_text(text, available_px, scale, width_of))
}

/// Retour à la ligne aux espaces pour tenir dans `max_px` à `scale`.
/// Les sauts de ligne explicites sont conservés ; un mot plus large que la
/// ligne reste seul sur sa ligne (l'appelant le tronque par `fit_label`).
#[allow(dead_code)]
pub(super) fn wrap_label(
    text: &str,
    max_px: f32,
    scale: f32,
    width_of: &dyn Fn(&str) -> f32,
) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let fits = |line: &str| width_of(line) * scale <= max_px;
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if line.is_empty() || fits(&candidate) {
                line = candidate;
            } else {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            }
        }
        lines.push(line);
    }
    lines
}

/// Remplace les caractères sans glyphe par `fallback` (repli localisé fourni
/// par l'appelant, jamais une chaîne en dur ici). Toute espace est conservée :
/// sauts de ligne, tabulations, espace ordinaire, espace insécable U+00A0 et
/// espace fine U+202F, qui n'ont pas de glyphe dédié dans l'atlas `1_000`
/// (`research/25`) et ne doivent jamais devenir le caractère de repli.
#[allow(dead_code)]
pub(super) fn replace_missing_glyphs(
    text: &str,
    has_glyph: impl Fn(char) -> bool,
    fallback: char,
) -> String {
    text.chars()
        .map(|c| {
            if c.is_whitespace() || has_glyph(c) {
                c
            } else {
                fallback
            }
        })
        .collect()
}

/// Rectangle de découpe en pixels physiques (letterbox compris), jamais
/// négatif. `push` intersecte, `pop` restaure le clip précédent.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Clip {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[allow(dead_code)]
impl Clip {
    pub(super) fn full(width: f32, height: f32) -> Self {
        Self {
            x: 0.,
            y: 0.,
            w: width.max(0.),
            h: height.max(0.),
        }
    }

    pub(super) fn from_rect(rect: Rect) -> Self {
        Self {
            x: rect.x,
            y: rect.y,
            w: rect.w.max(0.),
            h: rect.h.max(0.),
        }
    }

    pub(super) fn empty(self) -> bool {
        self.w <= 0. || self.h <= 0.
    }

    pub(super) fn intersect(self, other: Self) -> Self {
        let right = (self.x + self.w).min(other.x + other.w);
        let bottom = (self.y + self.h).min(other.y + other.h);
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        Self {
            x,
            y,
            w: (right - x).max(0.),
            h: (bottom - y).max(0.),
        }
    }

    pub(super) fn rect(self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }

    /// Test de point en pixels physiques, bornes incluses comme les
    /// hitboxes décodées (`6642c0`, `village_hit`). Un clip vide ne contient
    /// aucun point, pas même celui de son origine.
    pub(super) fn contains(self, point: [f32; 2]) -> bool {
        !self.empty()
            && point[0] >= self.x
            && point[0] <= self.x + self.w
            && point[1] >= self.y
            && point[1] <= self.y + self.h
    }
}

/// Pile de clips imbriqués : chaque `push` intersecte le clip courant, chaque
/// `pop` restaure exactement le clip précédent. Deux clips imbriqués puis
/// deux `pop` rendent le clip initial. Modèle pur : l'application au scissor
/// GL reste dans le module de dessin appelant.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ClipStack {
    base: Clip,
    stack: Vec<Clip>,
}

#[allow(dead_code)]
impl ClipStack {
    pub(super) fn new(width: f32, height: f32) -> Self {
        Self {
            base: Clip::full(width, height),
            stack: Vec::new(),
        }
    }

    pub(super) fn base(&self) -> Clip {
        self.base
    }

    pub(super) fn current(&self) -> Clip {
        self.stack.last().copied().unwrap_or(self.base)
    }

    pub(super) fn push(&mut self, clip: Clip) -> Clip {
        let next = self.current().intersect(clip);
        self.stack.push(next);
        next
    }

    pub(super) fn pop(&mut self) -> Clip {
        self.stack.pop();
        self.current()
    }

    pub(super) fn clear(&mut self) {
        self.stack.clear();
    }

    pub(super) fn depth(&self) -> usize {
        self.stack.len()
    }

    /// Un point hors du clip courant — ou dans un clip vide — n'atteint
    /// aucun enfant : un enfant masqué par la découpe ne prend aucun clic.
    /// Même convention de bornes incluses que `Clip::contains`.
    pub(super) fn visible(&self, point: [f32; 2]) -> bool {
        self.current().contains(point)
    }

    /// Rectangle visible d'un enfant dans le clip courant : intersection du
    /// clip courant et du clip de l'enfant. Un enfant défilé sous la bordure
    /// garde sa partie visible, un enfant sorti de la fenêtre est vide.
    pub(super) fn visible_rect(&self, child: Clip) -> Clip {
        self.current().intersect(child)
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

    /// Luminance relative WCAG 2.x d'une couleur macroquad (composantes 0..1).
    fn luminance(c: Color) -> f32 {
        let lin = |v: f32| {
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (l1, l2) = (luminance(a), luminance(b));
        (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
    }

    #[test]
    fn action_states_show_five_visuals_without_moving() {
        let normal = ButtonState::default();
        let hover = ButtonState {
            hovered: true,
            ..normal
        };
        let pressed = ButtonState {
            hovered: true,
            pressed: true,
            focused: false,
        };
        let focused = ButtonState {
            focused: true,
            ..normal
        };
        for primary in [true, false] {
            let base = action_look(primary, true, normal);
            let over = action_look(primary, true, hover);
            let down = action_look(primary, true, pressed);
            let key = action_look(primary, true, focused);
            let off = action_look(primary, false, normal);
            // Cinq états distincts : normal, survol, pression, focus, désactivé.
            assert_ne!(base, over);
            assert_ne!(over, down);
            assert_ne!(base, key);
            assert_ne!(off, base);
            for look in [base, over, down] {
                assert!(!look.focus);
            }
            assert!(key.focus);
            assert_eq!(key.fill, base.fill, "le focus ne change pas l'aplat");
            assert!(!down.highlight, "le reflet disparaît à la pression");
            assert!(base.highlight && over.highlight && key.highlight);
            // Un bouton désactivé ignore survol et pression : il ne réagit plus.
            for state in [normal, hover, pressed, focused] {
                let off = action_look(primary, false, state);
                assert_eq!(off.fill, action_look(primary, false, normal).fill);
                assert!(!off.highlight);
            }
            // Aucun état ne touche la géométrie : la boîte et le stylo du
            // libellé sont les mêmes dans tous les cas.
            let b = Bounds::percent(938., 522., [12., 30., 24., 9.]);
            let pen = b.pen(0.72);
            let rect = b.rect();
            for state in [normal, hover, pressed, focused] {
                for enabled in [true, false] {
                    let _ = action_look(primary, enabled, state);
                    assert_eq!(b.pen(0.72), pen);
                    assert_eq!(b.rect(), rect);
                }
            }
            // Langue longue : le libellé se réduit puis se tronque dans la
            // même boîte, sans déplacer le bouton ni son stylo.
            let long = "Sonderangebot: Mammutschutzgebühr Übergangsrabatt für alle Bewohner";
            let width = |s: &str| s.chars().count() as f32 * 8.;
            let (scale, fitted) = fit_label(long, b.w - 8., 0.6, MIN_LABEL_SCALE, &width);
            assert!(scale >= MIN_LABEL_SCALE);
            assert!(width(&fitted) * scale <= b.w - 8. + 0.01);
            assert!(fitted.ends_with("..."));
            assert_eq!(b.pen(0.72), pen);
            assert_eq!(b.rect(), rect);
        }
    }

    #[test]
    fn action_label_contrast_per_state() {
        let normal = ButtonState::default();
        let hover = ButtonState {
            hovered: true,
            ..normal
        };
        let pressed = ButtonState {
            hovered: true,
            pressed: true,
            focused: false,
        };
        // Aplats mesurés sur les PNG R12 : le libellé blanc du client reste
        // inchangé (1:1). Contrastes WCAG relevés, non retouchés.
        for (primary, expected) in [(true, [2.54, 2.09, 4.60]), (false, [2.95, 2.31, 4.95])] {
            for (state, want) in [
                (normal, expected[0]),
                (hover, expected[1]),
                (pressed, expected[2]),
            ] {
                let fill = action_look(primary, true, state).fill;
                let ratio = contrast(WHITE, fill);
                assert!((ratio - want).abs() < 0.01, "{ratio} != {want}");
            }
        }
        // État désactivé : le libellé blanc garde un contraste AA (>= 4,5).
        let off = action_look(true, false, normal).fill;
        assert!((contrast(WHITE, off) - 4.99).abs() < 0.01);
        assert!(contrast(WHITE, off) >= 4.5);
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
    // ART07 — libellés localisés : clé technique, pluriel, nombre long,
    // texte large et changement de langue à chaud.
    // ---------------------------------------------------------------

    #[test]
    fn localized_never_shows_the_technical_key_and_formats_numbers() {
        // Table synthétique : une entrée non traduite recopie la clé, un
        // compteur porte un substituant, le repli générique existe.
        let lang = HashMap::from([
            (
                "MessageHUD_Quest".to_string(),
                "MessageHUD_Quest".to_string(),
            ),
            ("HUD_Count".to_string(), "Count %i".to_string()),
            ("MessageQuestionMark".to_string(), "?".to_string()),
        ]);
        // Chaîne absente ou valeur égale à la clé technique : rien à
        // afficher, jamais `MessageHUD_Quest` à l'écran.
        assert_eq!(localized(&lang, "missing_label"), None);
        assert_eq!(localized(&lang, "MessageHUD_Quest"), None);
        assert_eq!(localized(&lang, "  missing_label  "), None);
        // Le libellé générique reste disponible pour l'appelant : une action
        // n'est jamais anonyme par défaut.
        assert_eq!(
            localized(&lang, "MessageQuestionMark").as_deref(),
            Some("?")
        );
        // Pluriel : le libellé paramétré est formaté, pas masqué.
        assert_eq!(
            localized_args(&lang, "HUD_Count", &["1".to_string()]).as_deref(),
            Some("Count 1")
        );
        // Nombre long : les chiffres sont conservés en entier.
        let long = "1234567890123456789";
        assert_eq!(
            localized_args(&lang, "HUD_Count", &[long.to_string()]).as_deref(),
            Some(format!("Count {long}").as_str())
        );
        // Sans argument, le substituant est masqué (PC-08) : jamais de `%i`
        // brut à l'écran, ni de bouton sans texte par accident.
        assert_eq!(localized(&lang, "HUD_Count"), None);
        assert_eq!(localized_args(&lang, "HUD_Count", &[]), None);
        // Une valeur vide ou réduite à un substituant masqué ne s'affiche pas.
        let blank = HashMap::from([
            ("Empty".to_string(), "   ".to_string()),
            ("TokenOnly".to_string(), "%s".to_string()),
        ]);
        assert_eq!(localized(&blank, "Empty"), None);
        assert_eq!(localized(&blank, "TokenOnly"), None);
    }

    #[test]
    fn localized_labels_follow_a_hot_language_change_without_cache() {
        // Deux tables synthétiques : la seconde est substituée à chaud.
        let first = HashMap::from([
            ("MessageHUD_Quest".to_string(), "Quetes".to_string()),
            ("HUD_Count".to_string(), "Encore %i".to_string()),
            ("OnlyFirst".to_string(), "Ancienne langue".to_string()),
        ]);
        let second = HashMap::from([
            ("MessageHUD_Quest".to_string(), "Quests".to_string()),
            ("HUD_Count".to_string(), "%i left".to_string()),
            ("OnlyFirst".to_string(), "".to_string()),
        ]);
        assert_eq!(
            localized(&first, "MessageHUD_Quest").as_deref(),
            Some("Quetes")
        );
        // Changement à chaud : la nouvelle table est relue, sans cache.
        assert_eq!(
            localized(&second, "MessageHUD_Quest").as_deref(),
            Some("Quests")
        );
        assert_eq!(
            localized_args(&second, "HUD_Count", &["7".to_string()]).as_deref(),
            Some("7 left")
        );
        assert_eq!(
            localized_args(&first, "HUD_Count", &["7".to_string()]).as_deref(),
            Some("Encore 7")
        );
        // Clé vidée dans la nouvelle langue : masquée, jamais l'ancienne.
        assert_eq!(localized(&second, "OnlyFirst"), None);
        assert_eq!(
            localized(&first, "OnlyFirst").as_deref(),
            Some("Ancienne langue")
        );
    }

    #[test]
    fn wide_localized_labels_and_long_numbers_fit_the_child_width() {
        let lang = HashMap::from([
            ("HUD_Count".to_string(), "Count %i".to_string()),
            (
                "Wide".to_string(),
                "ein langes deutsches Wortpaar fuer breite Texte".to_string(),
            ),
        ]);
        // Nombre long : mesuré, réduit puis tronqué, jamais débordant, et
        // jamais remplacé par une clé technique.
        let counted = localized_args(&lang, "HUD_Count", &["123456789012345".to_string()]).unwrap();
        assert!(counted.ends_with("123456789012345"));
        let (scale, fitted) = fit_label(&counted, 90., 0.75, MIN_LABEL_SCALE, &width_of);
        assert!(width_of(&fitted) * scale <= 90. + 0.001);
        assert!(fitted.ends_with("..."));
        // Texte large : replié sur plusieurs lignes dans la largeur de
        // l'enfant, chaque mot conservé.
        let wide = localized(&lang, "Wide").unwrap();
        let lines = wrap_label(&wide, 100., 1., &width_of);
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|line| width_of(line) <= 100.));
        assert_eq!(lines.join(" "), wide);
    }

    #[test]
    fn glyph_replacement_keeps_every_whitespace_character() {
        // Un espace insécable (fréquent en français) ou une espace fine
        // n'ont pas de glyphe dédié dans l'atlas 1_000 : ils restent des
        // espaces, jamais le caractère de repli.
        let letters = |c: char| c == 'a' || c == 'b' || c == '1';
        assert_eq!(replace_missing_glyphs("a\u{a0}b", letters, '?'), "a\u{a0}b");
        assert_eq!(
            replace_missing_glyphs("a\u{202f}1", letters, '?'),
            "a\u{202f}1"
        );
        assert_eq!(replace_missing_glyphs("a  b", letters, '?'), "a  b");
        // Un caractère réellement absent reste remplacé un pour un.
        assert_eq!(replace_missing_glyphs("a\u{20ac}b", letters, '?'), "a?b");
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
    fn geo05_focus_returns_one_level_at_a_time() {
        let mut nav = Navigation::new();
        let shop = Window::Panel(Panel::Shop);
        nav.open(shop);
        nav.set_focus(Some(4));
        nav.open_detail(Detail::Sheet);
        assert_eq!(nav.focus(), None);
        nav.set_focus(Some(1));
        nav.open_detail(Detail::Confirm);
        assert_eq!(nav.activate_focus(), None);
        nav.set_focus(Some(0));
        for (detail, focus) in [(Detail::Confirm, 1), (Detail::Sheet, 4)] {
            let point = [40., 40.];
            nav.pointer(PointerEvent::Down { pointer: 1, point }, inside);
            assert_eq!(nav.back(), Back::Detail(detail));
            assert_eq!(nav.activate_focus(), Some(focus));
            assert!(!nav.world_receives());
            assert_eq!(
                nav.pointer(PointerEvent::Up { pointer: 1, point }, inside),
                PointerOutcome::Consumed
            );
        }
        assert_eq!(nav.back(), Back::Window(shop));
        assert!(nav.world_receives());
        assert_eq!(nav.focus(), None);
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
        // Retour au contrôle de la fenêtre recouverte.
        nav.set_focus(Some(2));
        nav.back();
        assert_eq!(nav.focus(), Some(4));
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

    // ---------------------------------------------------------------
    // C37 — cas de recette : typographie, découpe imbriquée, zones de
    // touche après redimensionnement, taille minimale des cadres.
    // ---------------------------------------------------------------

    /// Largeur synthétique : 10 px par caractère, accents compris.
    fn width_of(text: &str) -> f32 {
        text.chars().count() as f32 * 10.
    }

    #[test]
    fn labels_shrink_to_the_minimum_then_truncate() {
        // Texte nominal : échelle préférée conservée.
        assert_eq!(label_scale(100., 200., 1., MIN_LABEL_SCALE), 1.);
        assert_eq!(label_scale(100., 100., 1., MIN_LABEL_SCALE), 1.);
        // Chaîne longue : réduction jusqu'au plancher, jamais en dessous.
        assert_eq!(label_scale(100., 50., 1., MIN_LABEL_SCALE), MIN_LABEL_SCALE);
        assert_eq!(label_scale(100., 0., 1., MIN_LABEL_SCALE), MIN_LABEL_SCALE);
        assert_eq!(label_scale(100., 10., 0.9, 0.), 0.1);
        // Taille minimale atteinte : l'échelle reste au plancher et le texte
        // est tronqué, il ne rétrécit plus.
        let (scale, text) = fit_label("abcdefghij", 20., 1., MIN_LABEL_SCALE, &width_of);
        assert_eq!(scale, MIN_LABEL_SCALE);
        assert_eq!(text, "...");
        assert!(width_of(&text) * scale <= 20.);
        // Libellé qui tient : inchangé.
        let (scale, text) = fit_label("abc", 100., 1., MIN_LABEL_SCALE, &width_of);
        assert_eq!((scale, text.as_str()), (1., "abc"));
        // Rien ne tient même à l'échelle minimale : chaîne vide, jamais de
        // débordement ni de panique.
        let (scale, text) = fit_label("abc", 1., 1., MIN_LABEL_SCALE, &width_of);
        assert_eq!(scale, MIN_LABEL_SCALE);
        assert!(text.is_empty());
    }

    #[test]
    fn accented_text_and_large_numbers_wrap_without_loss() {
        // Accents : comptés et mesurés comme un caractère, jamais coupés en
        // deux octets.
        let lines = wrap_label("Éléphant enneigé", 90., 1., &width_of);
        assert_eq!(lines, ["Éléphant", "enneigé"]);
        assert_eq!(lines.join(" "), "Éléphant enneigé");
        // Chaîne longue : retour à la ligne à chaque mot qui dépasse.
        let long = "un deux trois quatre cinq six sept";
        let lines = wrap_label(long, 70., 1., &width_of);
        assert!(lines.iter().all(|line| width_of(line) <= 70.));
        assert_eq!(lines.join(" "), long);
        // Nombre large : plusieurs groupes restent des lignes distinctes.
        let lines = wrap_label("1234567890 9876543210", 80., 1., &width_of);
        assert_eq!(lines, ["1234567890", "9876543210"]);
        let (scale, text) = fit_label("123456789", 40., 1., MIN_LABEL_SCALE, &width_of);
        assert!(width_of(&text) * scale <= 40.);
        assert!(text.ends_with("..."));
        // Un mot plus large que la ligne reste seul (pas de découpe au
        // milieu d'un mot).
        assert_eq!(
            wrap_label("anticonstitutionnellement", 50., 1., &width_of),
            ["anticonstitutionnellement"]
        );
        // Saut explicite et texte vide.
        assert_eq!(wrap_label("a\nb", 100., 1., &width_of), ["a", "b"]);
        assert!(wrap_label("", 100., 1., &width_of).is_empty());
    }

    #[test]
    fn missing_glyph_keeps_the_pen_and_takes_the_fallback() {
        use reborn_formats::bsprite::{BspriteHeader, Frame};
        let frame = || Frame {
            first_fmodule: 0,
            fmodule_count: 0,
            rect_count: 0,
            bounds: None,
            collision: None,
        };
        let header = BspriteHeader {
            flags: 0,
            modules: vec![],
            fmodules: vec![],
            rects: vec![],
            frames: (0..6).map(|_| frame()).collect(),
            aframes: vec![],
            anims: vec![],
            width: 1,
            height: 1,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        };
        // Cadres 0-1 : marqueurs d'avance ; 2 = espace, 3 = « e »,
        // 4 = « 1 », 5 = « E ».
        let mapping = [None, None, Some(32), Some(101), Some(49), Some(69)];
        let advances = [0., 0., 6., 10., 8., 12.];
        let font = RenderFont::new(
            RenderAtlas {
                id: 0,
                header: &header,
            },
            Some(&mapping),
            &advances,
            6.,
            24.,
        );
        // Texte accentué : replié sur la lettre de base (C3/F1), casse
        // conservée : « é » → « e », « É » → « E ».
        assert_eq!(font.glyph('é'), Some(3));
        assert_eq!(font.glyph('É'), Some(5));
        assert_eq!(font.line_width("é"), font.line_width("e"));
        assert_eq!(font.line_width("É"), font.line_width("E"));
        // Nombre large : chaque chiffre mappé avance.
        assert_eq!(font.line_width("111"), 24.);
        // Glyphe absent : rien à dessiner, avance de repli constante ; un
        // libellé affiché peut le remplacer par le repli localisé.
        assert_eq!(font.glyph('€'), None);
        assert_eq!(font.line_width("€€"), 12.);
        assert_eq!(
            replace_missing_glyphs("1€", |c| font.glyph(c).is_some() || c == ' ', '?'),
            "1?"
        );
        assert_eq!(replace_missing_glyphs("a\nb", |_| true, '?'), "a\nb");
    }

    #[test]
    fn nested_clips_restore_the_initial_clip() {
        let mut clips = ClipStack::new(1280., 720.);
        let initial = clips.current();
        assert_eq!(initial, Clip::full(1280., 720.));
        assert!(clips.base() == initial);
        let first = clips.push(Clip::from_rect(Rect::new(100., 50., 400., 300.)));
        assert_eq!(
            first,
            Clip {
                x: 100.,
                y: 50.,
                w: 400.,
                h: 300.
            }
        );
        let second = clips.push(Clip::from_rect(Rect::new(200., 100., 800., 600.)));
        assert_eq!(
            second,
            Clip {
                x: 200.,
                y: 100.,
                w: 300.,
                h: 250.
            }
        );
        assert_eq!(clips.depth(), 2);
        // Deux clips imbriqués, deux pop : le clip initial est restauré.
        assert_eq!(clips.pop(), first);
        assert_eq!(clips.pop(), initial);
        assert_eq!(clips.depth(), 0);
        assert_eq!(clips.current(), initial);
        // pop sur pile vide : le clip initial reste.
        assert_eq!(clips.pop(), initial);
        // Clip hors zone : vide, puis restauration exacte.
        assert!(clips
            .push(Clip::from_rect(Rect::new(2000., 900., 10., 10.)))
            .empty());
        assert_eq!(clips.pop(), initial);
        // Un clip déjà vide ne rétrécit plus le suivant.
        clips.push(Clip {
            x: 0.,
            y: 0.,
            w: 0.,
            h: 0.,
        });
        assert!(clips
            .push(Clip::from_rect(Rect::new(10., 10., 20., 20.)))
            .empty());
        clips.clear();
        assert_eq!((clips.depth(), clips.current()), (0, initial));
        // Le clip se convertit sans perte en rectangle de dessin.
        assert_eq!(first.rect(), Rect::new(100., 50., 400., 300.));
    }

    /// Centre d'un rectangle macroquad en coordonnées de point.
    fn middle(r: Rect) -> [f32; 2] {
        let c = r.center();
        [c.x, c.y]
    }

    #[test]
    fn masked_child_under_a_clip_never_takes_a_click() {
        // Liste défilante synthétique : fenêtre 300×200 du canevas 938×522,
        // lignes de 30 px. Le clip est en pixels physiques (letterbox compris),
        // comme le scissor GL appliqué par `ui_hud::action_clip`.
        let viewport = Rect::new(100., 80., 300., 200.);
        let row = |index: usize, scroll: f32| {
            Rect::new(100., 80. + index as f32 * 30. - scroll, 300., 30.)
        };
        let same = |a: Clip, b: Clip| {
            (a.x - b.x).abs() < 0.01
                && (a.y - b.y).abs() < 0.01
                && (a.w - b.w).abs() < 0.01
                && (a.h - b.h).abs() < 0.01
        };
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let map = ScreenMap::new(window).unwrap();
            let mut clips = ClipStack::new(window[0] as f32, window[1] as f32);
            let physical = |r: Rect| {
                let p = map.screen(RenderRect {
                    origin: [r.x, r.y],
                    size: [r.w, r.h],
                });
                Rect::new(p.x, p.y, p.w, p.h)
            };
            let clip = Clip::from_rect(physical(viewport));
            // Bornes incluses (`6642c0`) : le bord du clip accepte le clic.
            assert!(clip.contains([clip.x, clip.y]));
            assert!(!clip.contains([clip.x - 1., clip.y]));
            assert!(same(clips.push(clip), clip));
            // Un enfant visible prend le clic.
            assert!(clips.visible(middle(physical(row(2, 0.)))), "{window:?}");
            // Enfant sorti par le bas de la fenêtre : masqué, aucun clic.
            let cut = physical(row(8, 0.));
            assert!(cut.y > clip.y + clip.h, "{window:?}");
            assert!(!clips.visible(middle(cut)), "{window:?} : ligne masquée");
            assert!(clips.visible_rect(Clip::from_rect(cut)).empty());
            // Enfant à cheval sur la bordure basse (270..300) : le centre
            // complet tombe hors clip, la partie visible reste cliquable.
            let partial = physical(row(7, 20.));
            let visible = clips.visible_rect(Clip::from_rect(partial));
            assert!(!visible.empty(), "{window:?}");
            assert!(!clips.visible(middle(partial)));
            assert!(visible.contains([visible.x + visible.w * 0.5, visible.y + visible.h * 0.5,]));
            assert!(!clips.visible([clip.x + clip.w * 0.5, clip.y + clip.h + 1.,]));
            // Défilement : la ligne 8 revient dans la fenêtre et redevient cliquable.
            assert!(clips.visible(middle(physical(row(8, 150.)))), "{window:?}");
            // Deuxième clip imbriqué (colonne plus étroite) puis retrait : la
            // découpe précédente est restaurée à l'identique.
            let inner = Clip::from_rect(Rect::new(clip.x + 20., clip.y, 40., clip.h));
            let nested = clips.push(inner);
            assert!(same(nested, clip.intersect(inner)));
            assert!(!clips.visible(middle(physical(row(2, 0.)))));
            assert!(clips.visible([nested.x + 1., nested.y + 1.]));
            assert!(same(clips.pop(), clip));
            assert!(clips.visible(middle(physical(row(2, 0.)))));
            // Découpe vide : plus aucun clic, même sur l'origine du clip vide.
            let empty = clips.push(Clip::from_rect(Rect::new(2000., 900., 10., 10.)));
            assert!(empty.empty());
            assert!(clips
                .visible_rect(Clip::from_rect(physical(row(2, 0.))))
                .empty());
            assert!(!clips.visible([empty.x, empty.y]));
            assert!(same(clips.pop(), clip));
            assert!(clips.visible(middle(physical(row(2, 0.)))));
            // Fermeture anticipée : `clear` referme tous les clips ouverts.
            clips.push(inner);
            clips.push(inner);
            clips.clear();
            assert_eq!((clips.depth(), clips.current()), (0, clips.base()));
            assert!(clips.visible(middle(physical(row(2, 0.)))));
            // `pop` sur pile vide rend la base sans jamais la perdre.
            assert_eq!(clips.pop(), clips.base());
            assert_eq!(clips.pop(), clips.base());
            // Le clip ne rétrécit jamais un enfant déjà vide au-delà de zéro.
            assert_eq!(
                clip.intersect(Clip::from_rect(Rect::new(0., 0., 0., 0.))).w,
                0.
            );
        }
    }

    #[test]
    fn touch_zones_follow_window_resize() {
        // Contrôle exprimé en pourcentage du canevas de scène 938×522.
        let zone = Bounds::percent(938., 522., [50., 0.3, 18., 7.5]);
        let rect = zone.render_rect();
        let mut widths = Vec::new();
        for window in [[938, 522], [1280, 720], [3440, 1440]] {
            let map = ScreenMap::new(window).unwrap();
            let physical = map.screen(rect);
            widths.push((window, physical.w));
            // Centre et coins intérieurs touchent la cible.
            for point in [
                [physical.x + physical.w * 0.5, physical.y + physical.h * 0.5],
                [physical.x + 1., physical.y + 1.],
                [physical.right() - 1., physical.bottom() - 1.],
            ] {
                assert!(map.hits(rect, point), "{window:?} {point:?} hors cible");
            }
            // Juste à l'extérieur : aucun clic.
            assert!(!map.hits(rect, [physical.right() + 1., physical.y + physical.h * 0.5]));
        }
        // La zone suit l'échelle uniforme de la fenêtre (Viewport::hud),
        // pas la taille en pixels.
        let reference = widths[0].1;
        for (window, width) in widths.iter().skip(1) {
            let scale = (window[0] as f32 / 938.).min(window[1] as f32 / 522.);
            assert!(
                (width - reference * scale).abs() < 0.01,
                "{window:?} : {width} != {reference}×{scale}"
            );
        }
        // Taille minimale : une zone de 0,5 % reste atteignable au centre.
        let tiny = Bounds::percent(938., 522., [10., 10., 0.5, 0.5]);
        let tiny_rect = tiny.render_rect();
        let map = ScreenMap::new([1280, 720]).unwrap();
        let p = map.screen(tiny_rect);
        assert!(map.hits(tiny_rect, [p.x + p.w * 0.5, p.y + p.h * 0.5]));
    }

    #[test]
    fn frame_metrics_keep_a_visible_body_at_minimum_size() {
        for (w, h) in [(1., 1.), (2., 6.), (8., 8.), (24., 24.), (200., 300.)] {
            let (radius, stroke) = surface_metrics(w, h);
            assert!(stroke >= 0. && stroke * 2. <= w && stroke * 2. <= h);
            assert!(radius >= 0. && radius <= w * 0.5 && radius <= h * 0.5);
            assert!(w - 2. * stroke >= 0. && h - 2. * stroke >= 0.);
        }
        // Grand cadre : rayon et contour restent plafonnés comme avant.
        assert_eq!(surface_metrics(400., 300.), (16., 4.));
        // Taille nulle : aucune dimension négative.
        assert_eq!(surface_metrics(0., 0.), (0., 0.));
    }

    fn fits_inside(child: Bounds, parent: Bounds) -> bool {
        child.x >= parent.x - 0.001
            && child.y >= parent.y - 0.001
            && child.x + child.w <= parent.x + parent.w + 0.001
            && child.y + child.h <= parent.y + parent.h + 0.001
    }

    #[test]
    fn corner_stays_inside_narrow_and_short_parents() {
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let parent = Bounds {
                x: 40.,
                y: 60.,
                w: 260.,
                h: 120.,
            };
            let close = corner(parent);
            assert_eq!(close.w, TARGET);
            assert_eq!(close.h, TARGET);
            assert_eq!(close.x + close.w, parent.x + parent.w);
            assert_eq!(close.y, parent.y);
            assert!(fits_inside(close, parent), "{window:?} coin hors parent");
        }
        // Parent étroit et bas : le coin se réduit au lieu de déborder.
        for (w, h) in [(20., 20.), (8., 60.), (60., 8.), (0., 0.)] {
            let parent = Bounds {
                x: 10.,
                y: 20.,
                w,
                h,
            };
            let close = corner(parent);
            assert!(close.w >= 0. && close.h >= 0.);
            assert!(fits_inside(close, parent), "{w}×{h} coin hors parent");
        }
    }

    #[test]
    fn grid_cells_stay_inside_narrow_parent_with_large_gap() {
        let parent = Bounds::percent(938., 522., [25., 20., 50., 60.]).rect();
        for (columns, rows, gap) in [(3, 2, 6.), (2, 2, 5000.), (1, 3, 40.), (4, 5, 30.)] {
            let cells = grid(parent, columns, rows, gap);
            assert_eq!(cells.len(), columns * rows);
            for cell in cells {
                assert!(cell.w >= 0. && cell.h >= 0.);
                assert!(cell.x >= parent.x - 0.001);
                assert!(cell.y >= parent.y - 0.001);
                assert!(cell.right() <= parent.right() + 0.001);
                assert!(cell.bottom() <= parent.bottom() + 0.001);
            }
        }
    }

    /// Grille paginée du catalogue 3×2 (`ui_shop`), mesurée sans cache ni
    /// police : gouttières, colonnes, marge de défilement, conservation de la
    /// sélection et dernière ligne accessible pour zéro, une, une page pleine
    /// et une page plus une entrée.
    #[test]
    fn paged_grid_keeps_columns_gutters_and_the_last_row_reachable() {
        let long_label = "Sonderangebot: Mammutschutzgebuehr Uebergangsrabatt";
        let width_of = |text: &str| text.chars().count() as f32 * 8.0;
        let page = crate::ui_shop::SHOP_PAGE;
        // Le client pose les panneaux sur le canevas de référence 938×522
        // (`Ui { w: 938.0, h: 522.0 }`), puis `ScreenMap` projette vers la
        // fenêtre physique avec ses bandes noires.
        let layout = crate::ui_shop::ShopLayout::new(938., 522.);
        let cells = layout.grid;
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            assert_eq!(cells.len(), page, "{window:?}");
            // Gouttières : colonnes de même largeur, alignées en colonne,
            // intervalle horizontal égal à l'intervalle vertical.
            let col_gap = cells[1].x - (cells[0].x + cells[0].w);
            let row_gap = cells[3].y - (cells[0].y + cells[0].h);
            assert!(col_gap > 0. && row_gap > 0., "{window:?} gouttière nulle");
            assert!((col_gap - row_gap).abs() < 0.001, "{window:?} gouttières");
            for col in 0..3 {
                assert!((cells[col].w - cells[0].w).abs() < 0.001);
                assert!((cells[col + 3].x - cells[col].x).abs() < 0.001);
                assert!((cells[col + 3].w - cells[col].w).abs() < 0.001);
                assert!((cells[col + 3].h - cells[col].h).abs() < 0.001);
            }
            for row in 0..2 {
                for col in 0..3 {
                    let cell = cells[row * 3 + col];
                    // Contenue dans la zone de contenu et dans le panneau.
                    assert!(fits_inside(cell, layout.content), "{window:?}");
                    assert!(fits_inside(cell, layout.panel), "{window:?}");
                    // Marge de défilement : la grille s'arrête avant la barre.
                    assert!(cell.x + cell.w <= layout.scrollbar.x - 0.001);
                }
            }
            // Aucune paire de cellules ne se chevauche.
            for (i, a) in cells.iter().enumerate() {
                for b in cells.iter().skip(i + 1) {
                    let overlap =
                        a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;
                    assert!(!overlap, "{window:?} : cellules {i} en chevauchement");
                }
            }
            // Découpe de la zone de contenu en pixels physiques (GEO03).
            let map = ScreenMap::new(window).unwrap();
            let mut clips = ClipStack::new(window[0] as f32, window[1] as f32);
            let clip = clips.push(Clip::from_rect(map.screen(layout.content.render_rect())));
            assert!(!clip.empty(), "{window:?}");
            // Un point sous la dernière ligne sort de la grille et du clip.
            let last_cell = cells[5].render_rect();
            let last_phys = map.screen(last_cell);
            let below = [
                last_phys.x + last_phys.w * 0.5,
                last_phys.y + last_phys.h + 1.,
            ];
            assert!(!map.hits(last_cell, below), "{window:?}");
            assert!(!clips.visible(below), "{window:?}");
            // Zéro, une, une page pleine, une page plus une entrée.
            for total in [0usize, 1, page, page + 1] {
                let empty = crate::ui_shop::shop_page_window(total, 0, page);
                if total == 0 {
                    assert!(empty.is_empty(), "{window:?} : liste vide");
                } else {
                    assert!(!empty.is_empty(), "{window:?} total={total}");
                }
                for selected in 0..total {
                    let scroll = crate::ui_shop::scroll_to_show(0, selected, total, page);
                    let range = crate::ui_shop::shop_page_window(total, scroll, page);
                    // Conservation de la sélection : l'entrée choisie reste
                    // toujours dans la fenêtre affichée.
                    assert!(
                        range.contains(&selected),
                        "{window:?} total={total} selected={selected} fenêtre={range:?}"
                    );
                    assert!(range.len() <= cells.len());
                    for (slot, _index) in range.clone().enumerate() {
                        let cell = cells[slot];
                        let rect = cell.render_rect();
                        let physical = map.screen(rect);
                        let center = [physical.x + physical.w * 0.5, physical.y + physical.h * 0.5];
                        // Dernière ligne accessible : la cellule placée reste
                        // dans la zone de contenu, prend le clic en son centre
                        // et reste visible sous la découpe.
                        assert!(fits_inside(cell, layout.content));
                        assert!(map.hits(rect, center), "{window:?} slot {slot}");
                        let visible = clips.visible_rect(Clip::from_rect(physical));
                        assert!(!visible.empty());
                        assert!(visible.contains(center));
                        // Juste hors de la boîte : aucun clic.
                        assert!(!map.hits(rect, [physical.x - 1., center[1]]));
                        assert!(!map.hits(rect, [center[0], physical.y + physical.h + 1.]));
                    }
                }
            }
            // Langue longue : le libellé de la carte tient dans la boîte de
            // nom de la dernière cellule, sans déplacer la grille.
            let card = crate::ui_shop::ShopCardLayout::from_cell(cells[5]);
            assert!(fits_inside(card.name, cells[5]));
            let available = (card.name.w - 4.).max(1.);
            let (scale, fitted) =
                fit_label(long_label, available, 0.62, MIN_LABEL_SCALE, &width_of);
            assert!(width_of(&fitted) * scale <= available + 0.001);
        }
    }

    #[test]
    fn long_language_labels_fit_child_width_at_useful_sizes() {
        // Largeur synthétique proportionnelle à la longueur du libellé ; le
        // libellé long (allemand) doit se replier dans la largeur du parent.
        let width_of = |text: &str| text.chars().count() as f32 * 9.5;
        let label = "Freundesbesuchsverwaltungs Uebersichtsseite fuer Besuche";
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let map = ScreenMap::new(window).unwrap();
            let parent = Bounds::percent(938., 522., [10., 20., 40., 12.]);
            let child = corner(parent);
            assert!(fits_inside(child, parent));
            // Le libellé replié reste dans la largeur du parent.
            let max_px = parent.w - 16.;
            let lines = wrap_label(label, max_px, 1., &width_of);
            assert!(!lines.is_empty());
            assert!(lines
                .iter()
                .all(|line| width_of(line) <= max_px || line == label));
            let (scale, fitted) = fit_label(label, max_px, 0.75, MIN_LABEL_SCALE, &width_of);
            assert!(width_of(&fitted) * scale <= max_px + 0.001);
            // Les coins du parent restent cliquables après projection.
            let rect = parent.render_rect();
            let physical = map.screen(rect);
            assert!(map.hits(rect, [physical.x + 1., physical.y + 1.]));
            assert!(map.hits(rect, [physical.right() - 1., physical.bottom() - 1.]));
        }
    }

    #[test]
    fn ext12_unavailable_menu_services_leave_a_working_exit() {
        use ui_menu::{MenuOutcome, MenuTarget};
        for (id, target) in [(5, MenuTarget::Consent), (7, MenuTarget::Dlc)] {
            assert_eq!(ui_menu::outcome(id), Some(MenuOutcome::Unavailable(target)));
            let mut panel = Some(Panel::Help);
            let mut fade = Fade {
                elapsed_ms: Transition::PANEL.duration_ms,
                open: true,
            };
            for _ in 0..2 {
                ui_menu::activate(id, &mut panel, &mut fade, &mut None);
                assert_eq!(panel, Some(Panel::Help));
                assert!(!ui_menu::transition_locked(&fade));
            }
            ui_menu::activate(0, &mut panel, &mut fade, &mut None);
            assert_eq!(panel, None);
            assert!(!fade.open);
        }
    }

    #[test]
    fn alerts_keep_their_own_details_and_require_release() {
        let mut keys = ResponseKeys::default();
        let mut nav = Navigation::new();
        nav.open(Window::Quest);
        assert!(nav.open_detail(Detail::Confirm));
        assert!(!nav.open_detail(Detail::Confirm));
        nav.open(Window::Popup);
        assert_eq!(nav.activate_focus(), None);
        assert_eq!(nav.detail(), None);
        assert!(keys.sample(true));
        assert_eq!(nav.back(), Back::Window(Window::Popup));
        assert!(!keys.sample(true));
        assert_eq!(nav.detail(), Some(Detail::Confirm));
        assert!(!keys.sample(false));
        assert!(keys.sample(true));
        assert_eq!(nav.back(), Back::Detail(Detail::Confirm));
        assert_eq!(nav.top(), Some(Window::Quest));
    }

    #[test]
    fn fade_is_continuous_on_reversal_and_independent_of_refresh() {
        for hz in [30, 60, 120, 144, 2000] {
            let mut clock = FrameClock::default();
            let mut fade = Fade::default();
            fade.set(true);
            assert!(ui_menu::transition_locked(&fade));
            assert_eq!(fade.progress(), 0.);
            let mut total = 0;
            for frame in 0..hz {
                let ms = clock.advance(1. / hz as f32);
                total += ms;
                fade.update(ms);
                if frame == hz / 10 {
                    let alpha = fade.progress();
                    assert!(alpha > 0. && alpha < 1.);
                    fade.set(false);
                    assert!((fade.progress() - alpha).abs() < 1e-6);
                    fade.update(clock.advance(0.));
                    fade.set(true);
                    assert!((fade.progress() - alpha).abs() < 1e-6);
                }
            }
            assert_eq!(total, 1000);
            assert_eq!(fade.progress(), 1.);
            assert!(!ui_menu::transition_locked(&fade));
            fade.set(false);
            fade.update(u64::MAX);
            assert!(!fade.visible());
        }
    }

    #[test]
    fn closing_twice_only_requests_one_feedback_and_cancels_the_press() {
        let mut panel = Some(Panel::Nursery);
        let mut fade = Fade {
            open: true,
            ..Fade::default()
        };
        let mut gesture = Gesture::default();
        let top = panel.map(Window::Panel);
        let point = [10., 10.];
        assert!(gesture.read(top, PointerEvent::Down { pointer: 0, point }, 1.).is_none());
        for expected in [true, false] {
            assert_eq!(close_panel(&mut panel, &mut fade, &mut None, "test"), expected);
        }
        assert!(fade.visible());
        gesture.read(top, PointerEvent::Cancel { pointer: 0 }, 1.);
        fade.update(Transition::PANEL.duration_ms);
        assert!(gesture.read(None, PointerEvent::Up { pointer: 0, point }, 1.).is_none());
        assert!(!fade.visible());
    }
}
