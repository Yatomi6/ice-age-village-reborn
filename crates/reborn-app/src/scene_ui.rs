//! Client bindings for R5. Keep the R7 title prompt at 58% of the viewport.
use super::ui_hud::{HudLayout, HudState};
use super::ui_reborn::Bounds;
use super::*;
use reborn_render::scenes::{Action, Kind, Navigation, Node, Scene, Screen};

// Grouping seen on the 938 × 522 reference HUD (research/30 §5).
pub fn counter(amount: impl std::fmt::Display) -> String {
    let digits = amount.to_string();
    let mut result = String::new();
    for (i, c) in digits.char_indices() {
        if i > 0
            && (digits.len() - i).is_multiple_of(3)
            && digits.as_bytes()[i - 1].is_ascii_digit()
        {
            result.push(',');
        }
        result.push(c);
    }
    result
}

// research/30 §4 and 22.pak_000/001. Bind by action, independent of fallback text.
fn caption<'a>(
    lang: &'a HashMap<String, String>,
    screen: Screen,
    action: &Action,
    fallback: &'a str,
) -> &'a str {
    use Screen::*;
    let key = match action {
        Action::Back if screen == Help => "MainResume",
        Action::Back => "MainHelp_Button_Back",
        Action::Open(Guide) => "MainHelp",
        Action::Open(Options) => "MainOptions",
        Action::Open(Shop) => "MessageHUD_Tools_Shop",
        Action::Open(Quests) => "MessageHUD_Quest",
        Action::Open(Nursery) => "MessageBreedingMenu_Title",
        Action::Open(Collections) => "MessageCollection_Title",
        Action::Open(VillageStatus) => "MessageVillageStatus_Title",
        Action::Open(Vip) => "VIP_Title_VIP",
        Action::Open(Help) => "MessageHUD_Tools_Menu",
        Action::Command(id) => match (screen, id.as_str()) {
            (_, "prev") | (Nursery, "left") => "MainButtonPrevious",
            (_, "next") | (Nursery, "right") => "Network_WorldMap_Next",
            (Options, "mute") => "MainSounds",
            (Options, "language") => "MainLanguage",
            (Shop, "confirm") => "MainMiscBuy",
            (Quests, "confirm") => "Quest_AcceptBTN",
            _ => return fallback,
        },
        _ => return fallback,
    };
    lang.get(key)
        .filter(|s| !s.is_empty())
        .map_or(fallback, String::as_str)
}

/// The atlas viewer and benchmark do not require a playable village.
pub(super) fn startup_ready(viewer: bool, world: bool, session: bool) -> bool {
    viewer || (world && session)
}

pub fn intro(loading: bool) -> Scene {
    let (screen, key, next) = if loading {
        (Screen::Loading, "MainMiscTapToCont", Screen::Title)
    } else {
        (Screen::Title, "MainContinue", Screen::Village)
    };
    Scene::new(screen, Node::button(key, Action::Open(next)))
}

pub fn pointer(scene: &mut Scene) -> Option<Action> {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    let view = Viewport::hud([screen_width() as u32, screen_height() as u32])?;
    let point = view.unproject(mouse_position().into())?;
    scene.click(point, Scene::REFERENCE).cloned()
}

pub fn advance(scene: &mut Scene) -> Option<Screen> {
    let action = if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        scene.activate().cloned()
    } else {
        pointer(scene)
    };
    match action {
        Some(Action::Open(screen)) => Some(screen),
        _ => None,
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> RenderRect {
    RenderRect {
        origin: [x, y],
        size: [w, h],
    }
}

fn link(label: &str, screen: Screen) -> Node {
    Node::button(label, Action::Open(screen))
}

fn command(label: &str, id: &str) -> Node {
    Node::button(label, Action::Command(id.into()))
}

// R5 supplies measured HUD locations. The menu and action strip use client
// conventions in the free space beside the top bar and above the XP line.
fn page_close() -> RenderRect {
    rect(882., 36., ui_reborn::TARGET, ui_reborn::TARGET)
}

// research/63-hud-code.md, 619cb0/5e0850 (clés et callbacks élevés,
// association M). Ordre de la capture #5.
/// Borrowed local snapshots only. No account, session or write capability.
#[derive(Default)]
pub(super) struct Community {
    open: bool,
    visiting: Option<usize>,
}

impl Community {
    pub(super) fn active(&self) -> bool {
        self.open
    }

    pub(super) fn open(&mut self) {
        self.open = true;
        self.visiting = None;
    }

    fn update<'a>(
        &mut self,
        neighbors: Option<&[Option<&'a str>]>,
        visit: Option<usize>,
        back: bool,
    ) -> Option<&'a str> {
        if !self.open {
            return None;
        }
        if back || (neighbors.is_none() && self.visiting.is_some()) {
            *self = Self::default();
            return None;
        }
        let index = visit.or(self.visiting)?;
        let name = neighbors?.get(index).copied().flatten()?;
        self.visiting = Some(index);
        Some(name)
    }

    pub(super) fn draw(&mut self, lang: &HashMap<String, String>) {
        let (w, h) = (screen_width(), screen_height());
        let panel = Rect::new(w * 0.2, h * 0.3, w * 0.6, h * 0.4);
        let side = (panel.h * 0.24).min(panel.w * 0.2);
        let close = Rect::new(panel.right() - side, panel.y, side, side);
        draw_rectangle(0., 0., w, h, Color::new(0., 0., 0., 0.6));
        ui_reborn::surface(panel, ui_reborn::INK, WHITE);
        ui_reborn::close_disc(close, 1.);
        let back = is_key_pressed(KeyCode::Escape)
            || (is_mouse_button_pressed(MouseButton::Left) && close.contains(mouse_position().into()));
        // No neighbor provider yet. Do not invent a timeout or a profile.
        self.update(None, None, back);
        for (key, y) in [("Network_WorldMap_Title", 0.4), ("MessageItemIsLocked", 0.6)] {
            let text = banner_label(lang, key);
            let width = measure_text(&text, None, 32, 1.).width.max(1.);
            let scale = (panel.w * 0.8 / width).min(panel.h / 240.);
            draw_text(
                &text,
                (w - width * scale) * 0.5,
                panel.y + panel.h * y,
                32. * scale,
                WHITE,
            );
        }
    }
}

/// Projection hors ligne pour C65. Aucun statut en ligne déduit du cache.
#[allow(dead_code)]
pub(super) mod friends {
    use std::num::NonZeroUsize;

    #[derive(Debug, Default, PartialEq, Eq)]
    pub(crate) struct Profile<'a> {
        pub name: Option<&'a str>,
        pub rank: Option<u32>,
        pub avatar: Option<&'a str>,
        pub last_known_online: Option<bool>,
    }

    pub(crate) fn page<'a, 'p>(
        profiles: &'a [Profile<'p>],
        index: usize,
        capacity: NonZeroUsize,
    ) -> &'a [Profile<'p>] {
        let start = index.saturating_mul(capacity.get()).min(profiles.len());
        &profiles[start..start.saturating_add(capacity.get()).min(profiles.len())]
    }

    impl Profile<'_> {
        pub(crate) fn label(&self, fallback: &str, width: f32, measure: &dyn Fn(&str) -> f32) -> String {
            let name = self.name.map(str::trim).filter(|s| !s.is_empty()).unwrap_or(fallback);
            super::fit_text(name, width, 1., measure)
        }
    }
}

// SOC01 : la route sociale décodée (`493de0`, note 64 §4) n'est pas établie
// et aucun écran ni service social n'existe côté client (SRC08). La 4e entrée
// ne présente donc plus « Amis » pour ouvrir les succès : elle devient une
// entrée explicitement libellée Succès, qui reste ainsi accessible au clic,
// au focus et par la touche K. Les amis reviennent avec SOC02/C65.
pub(super) const HUD_ACTIONS: [(&str, Screen); 5] = [
    ("MessageHUD_Tools_Shop", Screen::Shop),
    ("MessageHUD_Tools_Breeding", Screen::Nursery),
    ("MessageHUD_Tools_Collection", Screen::Collections),
    ("Achievement_Popup_Complete", Screen::Achievements),
    // C24 : le bouton HUD i=91 (`49e3a4` → `497640(UI, 0x0c)`) ouvre P=12.
    ("MessageHUD_Tools_Menu", Screen::Help),
];

/// Contrôles du HUD village, boîtes logiques (hauteur 640) et action
/// décodée, dans l'ordre de dessin (dernier = dessus).
/// Callbacks : fiches 83/85/87/91 → panneaux 0x1e/0x13/0x0d/0x0c (C21 §4,
/// élevée) ; 52 et 79 basculent UI+a28/a27 (tiroirs, M) ; 6/11 → mode 0/1
/// boutique (attribution par devise M, client : Shop pour les deux) ; 74 et 95
/// conservent les cibles client (Menu P=12 élevée pour 91 ; avatar M).
fn village_controls(hud: &HudLayout, state: &HudState) -> Vec<(Bounds, Action)> {
    let mut actions = vec![
        Action::Open(Screen::Vip),
        Action::Open(Screen::Shop),
        Action::Open(Screen::Shop),
        Action::Open(Screen::Help),
        Action::Open(Screen::VillageStatus),
        Action::Command("hud_goals".into()),
        Action::Command("hud_tools".into()),
    ];
    if state.goals_open {
        actions.push(Action::Open(Screen::Quests));
    }
    if state.tools_open {
        actions.extend([2usize, 1, 0, 4, 3].map(|i| Action::Open(HUD_ACTIONS[i].1)));
    }
    hud.controls(state).into_iter().zip(actions).collect()
}

/// Clic physique sur le HUD village : bornes incluses (`6642c0`), priorité
/// au dernier contrôle dessiné, puis héritage zoom/plein écran (938×522).
pub(super) fn village_hit(
    hud: &HudLayout,
    state: &HudState,
    point_px: [f32; 2],
    window: [u32; 2],
) -> Option<Action> {
    let view = Viewport::hud(window)?;
    // Décodé P=0 prioritaire sur l'héritage client hors P=0.
    if let Some(action) =
        village_controls(hud, state)
            .into_iter()
            .rev()
            .find_map(|(hit, action)| {
                let px = hud.px(hit);
                let inside = point_px[0] >= px.x
                    && point_px[0] <= px.x + px.w
                    && point_px[1] >= px.y
                    && point_px[1] <= px.y + px.h;
                inside.then_some(action)
            })
    {
        return Some(action);
    }
    // Héritage client hors P=0 (mêmes boîtes que la scène 938×522).
    if !state.diagnostics {
        return None;
    }
    for (bounds, command) in hud
        .legacy_controls()
        .into_iter()
        .zip(["zoom_out", "zoom_in", "fullscreen"])
        .rev()
    {
        let r = view.project(bounds.render_rect());
        if point_px[0] >= r.origin[0]
            && point_px[0] <= r.origin[0] + r.size[0]
            && point_px[1] >= r.origin[1]
            && point_px[1] <= r.origin[1] + r.size[1]
        {
            return Some(Action::Command(command.into()));
        }
    }
    None
}

/// Scène village pour une fenêtre et un état de tiroirs donnés. Les boîtes
/// de scène sont l'inverse de `Viewport::hud` des hitboxes physiques.
fn village_layout(window: [u32; 2], state: &HudState) -> Scene {
    let hud = HudLayout::new(window[0].max(1) as f32, window[1].max(1) as f32);
    let mut nodes = Vec::new();
    // Héritage client sous les contrôles décodés (ne doit pas bloquer la
    // colonne d'actions, qui le recouvre dans le coin bas-droit).
    if state.diagnostics {
        nodes.push(
            Node::button("", Action::Command("zoom_out".into())).at(hud.zoom_out.render_rect()),
        );
        nodes.push(
            Node::button("", Action::Command("zoom_in".into())).at(hud.zoom_in.render_rect()),
        );
        nodes.push(
            Node::button("", Action::Command("fullscreen".into())).at(hud.fullscreen.render_rect()),
        );
    }
    for (hit, action) in village_controls(&hud, state) {
        nodes.push(Node::button("", action).at(hud.scene_rect(hit, window)));
    }
    Scene::new(Screen::Village, Node::Panel(nodes))
}

#[cfg(test)]
fn layout_at(screen: Screen, window: [u32; 2], state: &HudState) -> Scene {
    if screen == Screen::Village {
        return village_layout(window, state);
    }
    layout(screen)
}

fn layout(screen: Screen) -> Scene {
    use Screen::*;
    let previous = || command("Prec.", "prev");
    let next = || command("Suiv.", "next");
    let confirm = |s: &str| command(s, "confirm");
    let mut buttons = match screen {
        Loading | Title => return intro(screen == Loading),
        Village => return village_layout([938, 522], &HudState::default()),
        Shop => vec![
            command("Cat. -", "left"),
            command("Cat. +", "right"),
            previous(),
            next(),
            command("Info", "info"),
            confirm("Acheter"),
        ],
        // C14 : le panneau GOALS et les dialogues portent leurs propres
        // boutons localisés (`ui_quests`) ; plus de raccourcis en dur ici.
        Quests => Vec::new(),
        Collections => vec![previous(), next(), confirm("Details")],
        Nursery => vec![
            command("Prec.", "left"),
            command("Suiv.", "right"),
            confirm("Choisir"),
        ],
        Achievements => vec![previous(), next()],
        // C13 : le menu des mini-jeux (ui_minigames) porte ses propres
        // boutons localisés ; plus de raccourcis texte `[1]`/`[2]` ici.
        MiniGames => Vec::new(),
        VillageStatus => vec![
            command("Deblocages", "unlocks"),
            link("Succes", Achievements),
        ],
        Vip => vec![previous(), next(), link("Evenements", Events)],
        Events => vec![link("Collections", Collections), link("Quetes", Quests)],
        Help => vec![link("Aide", Guide), link("Options", Options)],
        Guide => vec![previous(), next()],
        Options => vec![
            command("-", "minus"),
            command("Son", "mute"),
            command("+", "plus"),
            command("Langue", "language"),
        ],
    };
    buttons.push(Node::button("Retour", Action::Back));
    let mut nodes = vec![Node::Row(buttons).at(rect(110., 442., 720., 44.))];
    if !matches!(screen, Shop | Collections | Nursery | Quests | MiniGames) {
        nodes.push(Node::button("", Action::Back).at(page_close()));
    }
    if screen == Help {
        nodes.push(
            Node::Column(vec![
                Node::Row(vec![
                    link("Boutique", Shop),
                    link("Quetes", Quests),
                    link("Nurserie", Nursery),
                ]),
                Node::Row(vec![
                    link("Collections", Collections),
                    link("Succes", Achievements),
                    link("Mini-jeux", MiniGames),
                ]),
                Node::Row(vec![
                    link("Village", VillageStatus),
                    link("VIP", Vip),
                    link("Evenements", Events),
                ]),
            ])
            .at(rect(110., 196., 720., 180.)),
        );
    }
    Scene::new(screen, Node::Panel(nodes))
}

impl Panel {
    fn screen(self) -> Screen {
        match self {
            Self::Shop => Screen::Shop,
            Self::Quests => Screen::Quests,
            Self::Nursery => Screen::Nursery,
            Self::Collections => Screen::Collections,
            Self::Achievements => Screen::Achievements,
            Self::Unlocks | Self::Status => Screen::VillageStatus,
            Self::Help => Screen::Help,
            Self::Guide => Screen::Guide,
            Self::Options => Screen::Options,
            Self::Vip => Screen::Vip,
            Self::Events => Screen::Events,
        }
    }
}

pub struct Controls {
    nav: Navigation,
    focused: bool,
    hud_window: [u32; 2],
    hud_state: HudState,
}

impl Controls {
    pub fn new() -> Self {
        Self {
            nav: Navigation::new(layout(Screen::Village)),
            focused: false,
            hud_window: [938, 522],
            hud_state: HudState::default(),
        }
    }

    /// Reconstruit la scène village quand la fenêtre ou les tiroirs changent.
    pub fn sync_hud(&mut self, window: [u32; 2], state: HudState) {
        // Le fondu du nom ne modifie aucune cible de navigation.
        if self.hud_window == window
            && self.hud_state.tools_open == state.tools_open
            && self.hud_state.goals_open == state.goals_open
            && self.hud_state.diagnostics == state.diagnostics
        {
            return;
        }
        self.hud_window = window;
        self.hud_state = state;
        if self.nav.current().screen == Screen::Village {
            *self.nav.current_mut() = village_layout(window, &state);
            self.focused = false;
        }
    }

    // The existing client uses one replaceable panel over the village.
    pub fn sync(&mut self, panel: Option<Panel>, arcade: bool) {
        let target = if arcade {
            Screen::MiniGames
        } else {
            panel.map_or(Screen::Village, Panel::screen)
        };
        if self.nav.current().screen == target {
            return;
        }
        self.nav.back();
        if target == Screen::Village {
            *self.nav.current_mut() = village_layout(self.hud_window, &self.hud_state);
        }
        if target != Screen::Village {
            self.nav.open(layout(target));
        }
        self.focused = false;
    }

    pub fn enable(&mut self, id: &str, available: bool) {
        self.nav.current_mut().enable_command(id, available);
    }

    pub fn keyboard_focused(&self) -> bool {
        self.focused
    }

    pub fn is_focused(&self, rect: reborn_render::Rect) -> bool {
        self.focused
            && self
                .nav
                .current()
                .focus()
                .and_then(|index| self.nav.current().elements().get(index))
                .is_some_and(|element| element.rect == rect)
    }

    pub fn read(
        &mut self,
        audio: &mut Option<AudioEngine>,
        click: Option<[f32; 2]>,
    ) -> Option<Action> {
        let scene = self.nav.current_mut();
        // C24 : le panneau P=12 (ui_menu) gère ses propres hitboxes/clavier.
        if scene.screen == Screen::Help {
            return None;
        }
        if is_key_pressed(KeyCode::F6) {
            let reverse = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            if self.focused || reverse {
                scene.cycle(reverse);
            }
            self.focused = true;
            if let Some(a) = audio {
                a.play_label("sfx_ui_select", 0.6);
            }
        }
        if self.focused && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) {
            return scene.activate().cloned();
        }
        if is_mouse_button_pressed(MouseButton::Left)
            || [KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down]
                .into_iter()
                .any(is_key_pressed)
        {
            self.focused = false;
        }
        // Les panneaux spécialisés dessinent et testent leurs propres lignes.
        if matches!(
            scene.screen,
            Screen::Nursery
                | Screen::Shop
                | Screen::Collections
                | Screen::Quests
                | Screen::Vip
                | Screen::Events
        ) {
            return None;
        }
        if scene.screen == Screen::Village {
            let origin = click?;
            let window = [
                screen_width().round().max(1.) as u32,
                screen_height().round().max(1.) as u32,
            ];
            let hud = HudLayout::new(screen_width(), screen_height());
            let action = village_hit(&hud, &self.hud_state, mouse_position().into(), window)?;
            if village_hit(&hud, &self.hud_state, origin, window) != Some(action.clone()) {
                return None;
            }
            self.focused = false;
            return Some(action);
        }
        let map = ui_reborn::ScreenMap::new(self.hud_window)?;
        let first = scene.click(map.scene(click?)?, Scene::REFERENCE)?.clone();
        let last = scene.click(map.scene(mouse_position().into())?, Scene::REFERENCE)?;
        (*last == first).then_some(first)
    }

    pub fn draw(
        &self,
        skin: &textures::Skin,
        font: Option<&RenderFont>,
        atlases: &[Atlas],
        lang: &HashMap<String, String>,
        alpha: f32,
    ) {
        let scene = self.nav.current();
        let Some((view, scale)) = hud_viewport(screen_width(), screen_height()) else {
            return;
        };
        for (i, e) in scene.elements().iter().enumerate() {
            if scene.screen == Screen::Village {
                continue;
            }
            let Kind::Button {
                label,
                action,
                enabled,
            } = &e.kind
            else {
                continue;
            };
            let label = caption(lang, scene.screen, action, label);
            let r = hud_rect(view, e.rect);
            if *enabled && r.contains(mouse_position().into()) {
                macroquad::miniquad::window::set_mouse_cursor(
                    macroquad::miniquad::CursorIcon::Pointer,
                );
            }
            if e.rect == page_close() {
                ui_reborn::close_disc(r, alpha);
                if self.focused && scene.focus() == Some(i) {
                    ui_reborn::focus(r);
                }
                continue;
            }
            if font.is_none()
                || scene.screen != Screen::Village
                || action == &Action::Open(Screen::Help)
            {
                let box_rect = Rect::new(r.x + 2., r.y + 2., r.w - 4., r.h - 4.);
                let down = scene.focus() == Some(i)
                    && ((self.focused && is_key_down(KeyCode::Enter))
                        || (is_mouse_button_down(MouseButton::Left)
                            && r.contains(mouse_position().into())));
                let tint = if !enabled {
                    GRAY
                } else if down {
                    LIGHTGRAY
                } else {
                    WHITE
                };
                skin.control(box_rect, with_alpha(tint, alpha));
                let ink = with_alpha(if *enabled { WHITE } else { LIGHTGRAY }, alpha);
                let [x, y] = e.rect.center();
                if let Some(f) = font {
                    let sc = hud_label_scale(f.line_width(label), e.rect.size[0] - 14., 0.58);
                    draw_label(
                        atlases,
                        &[],
                        view,
                        f,
                        label,
                        [x, y + 6.],
                        sc,
                        ink,
                        Align::Center,
                    );
                } else {
                    let size = (16. * scale[1]).max(1.);
                    let width = measure_text(label, None, size as u16, 1.).width;
                    draw_text(
                        label,
                        r.x + (r.w - width) * 0.5,
                        r.y + r.h * 0.65,
                        size,
                        ink,
                    );
                }
            }
            if self.focused && scene.focus() == Some(i) {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 4., with_alpha(GOLD, alpha));
            }
        }
    }
}

const SHORTCUTS: [(KeyCode, Panel); 12] = [
    (KeyCode::P, Panel::Shop),
    (KeyCode::G, Panel::Quests),
    (KeyCode::N, Panel::Nursery),
    (KeyCode::O, Panel::Collections),
    (KeyCode::K, Panel::Achievements),
    (KeyCode::H, Panel::Help),
    (KeyCode::F1, Panel::Guide),
    (KeyCode::F7, Panel::Options),
    (KeyCode::V, Panel::Vip),
    (KeyCode::E, Panel::Events),
    (KeyCode::B, Panel::Status),
    (KeyCode::L, Panel::Unlocks),
];

pub fn panel_target(pressed: impl Fn(KeyCode) -> bool) -> Option<Panel> {
    SHORTCUTS
        .into_iter()
        .find_map(|(key, panel)| pressed(key).then_some(panel))
}

pub fn key(action: &Action) -> Option<KeyCode> {
    use KeyCode::*;
    Some(match action {
        Action::Back => Escape,
        Action::Open(Screen::MiniGames) => M,
        Action::Open(screen) => SHORTCUTS
            .into_iter()
            .find_map(|(k, p)| (p != Panel::Unlocks && p.screen() == *screen).then_some(k))?,
        Action::Command(s) => match s.as_str() {
            "prev" => Up,
            "next" => Down,
            "left" => Left,
            "right" => Right,
            "confirm" => Enter,
            "game1" => Key1,
            "game2" => Key2,
            "info" => I,
            "unlocks" => L,
            "minus" => Minus,
            "plus" => Equal,
            "mute" => F8,
            "language" => R,
            "zoom_out" => Minus,
            "zoom_in" => Equal,
            "fullscreen" => F11,
            // C28 : commandes des tiroirs (touches client, non décodées).
            "hud_goals" => F9,
            "hud_tools" => F10,
            _ => return None,
        },
    })
}

pub fn draw_page(
    ui: &Ui,
    page: Panel,
    sess: &Session,
    tables: &ProgressionTables,
    events: &[String],
    menu: &menu::Menu,
    fx: Effect,
) {
    let g = sess.simulation().game();
    let local = |key: &str| ui.lang.get(key).map(String::as_str);
    let (title, lines) = match page {
        Panel::Guide => (local("MainHelp").unwrap_or("Aide"), menu.guide(ui)),
        Panel::Options => {
            let volume = match menu.audio {
                Some((false, v)) => format!("{:.0} %", v * 100.),
                Some((true, _)) => "0 %".into(),
                None => local("MainOffLabel").unwrap_or("-").to_owned(),
            };
            (
                local("MainOptions").unwrap_or("Options"),
                vec![
                    format!("{}    {volume}", local("MainSounds").unwrap_or("Son")),
                    format!(
                        "{}    {}",
                        local("MainLanguage").unwrap_or("Langue"),
                        menu.language
                    ),
                ],
            )
        }
        Panel::Help => (local("MessageHUD_Tools_Menu").unwrap_or("Menu"), Vec::new()),
        Panel::Status => (
            local("MessageVillageStatus_Title").unwrap_or("Village"),
            vec![
                format!("Niveau {}    XP {}", g.level, g.xp),
                format!(
                    "Pièces   {}      Glands   {}",
                    counter(g.coins),
                    counter(g.acorns)
                ),
                format!(
                    "Objets   {}      Succès   {} / {}",
                    g.objects.len(),
                    sess.achievements().unlocked_count(),
                    sess.achievements().defs().len()
                ),
            ],
        ),
        Panel::Events => {
            let rows = localized_event_names(events, ui.lang);
            ("Evenements", rows)
        }
        Panel::Vip => {
            let mut rows: Vec<_> = tables
                .benefits
                .iter()
                .skip(menu.vip_start)
                .take(10)
                .map(|b| {
                    let tier = menu
                        .tiers
                        .get(&b.vip_level)
                        .and_then(|k| local(k))
                        .unwrap_or("—");
                    let key = menu.descriptions.get(&b.loc_key).unwrap_or(&b.loc_key);
                    let text = menu::benefit(local(key).unwrap_or("-"), b.value);
                    format!("{tier}   {text}")
                })
                .collect();
            if rows.is_empty() {
                rows.push("Avantages indisponibles".into());
            }
            (local("VIP_Title_VIP").unwrap_or("VIP"), rows)
        }
        _ => return,
    };
    let (x, y, w, h) = ui.panel(fx, title, page == Panel::Vip);
    if matches!(page, Panel::Status | Panel::Options) {
        let pitch = (h - 74.) / lines.len().max(1) as f32;
        for (index, line) in lines.iter().enumerate() {
            let row = ui_reborn::Bounds {
                x: x + w * 0.15,
                y: y + 51. + pitch * (index as f32 + 0.5) - 32.,
                w: w * 0.70,
                h: 64.,
            };
            ui_reborn::draw_panel(
                ui,
                row,
                with_alpha(ui_reborn::INK, fx.alpha * 0.78),
                with_alpha(WHITE, fx.alpha * 0.9),
            );
            ui.paragraph(
                row,
                line,
                0.93,
                with_alpha(WHITE, fx.alpha),
                Align::Center,
                fx,
            );
        }
        return;
    }
    let count = lines.len() as f32;
    let scene = Scene::new(
        page.screen(),
        Node::Column(lines.into_iter().map(Node::Text).collect()),
    );
    let step = ((h - 60.) / count).min(26.);
    for element in scene.elements() {
        if let Kind::Text(line) = &element.kind {
            let row = element.rect.origin[1] / element.rect.size[1];
            ui.text(
                &ui.fit(line, w - 44., 0.62),
                x + 18.,
                y + 56. + row * step,
                0.62,
                with_alpha(WHITE, fx.alpha),
                Align::Left,
                fx,
            );
        }
    }
}

fn localized_event_names(events: &[String], lang: &HashMap<String, String>) -> Vec<String> {
    events
        .iter()
        .filter_map(|key| lang.get(key))
        .filter(|name| !name.trim().is_empty())
        .cloned()
        .collect()
}

// Survol et clic suivent les mêmes rectangles. Sélectionner une ligne ne valide aucun achat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Selection {
    Category(usize),
    Row(usize),
    Info(usize),
    Buy(usize),
    Place(usize),
    TabUp,
    TabDown,
    Close,
    DetailClose,
    Confirm,
    Cancel,
    InventoryTab,
    CollectionsTab,
    NurseryAction(usize),
    NurseryDetail(usize),
    MinigameCard(usize),
    MinigamePlay(usize),
    MinigamePractice(usize),
    MinigameClose,
    MinigamePause,
    MinigameField,
    MinigameResume,
    MinigameQuit,
    MinigameReplay,
    MinigameMenu,
    QuestAccept,
    QuestGuide,
    QuestNext,
    QuestGo,
    QuestSkip,
    QuestConfirmYes,
    QuestConfirmNo,
    QuestClose,
    /// C24 : fiche bouton du panneau P=12 (`ui_menu`).
    MenuAction(usize),
}

#[derive(Default)]
pub struct Rows {
    enabled: bool,
    entries: Vec<(Rect, Selection)>,
}

impl Rows {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
        }
    }
    pub fn add(&mut self, bounds: Rect, selection: Selection) {
        if self.enabled {
            self.entries.push((bounds, selection));
        }
    }

    pub fn clicked(
        &self,
        captured: &mut Option<Selection>,
        event: PointerEvent,
        click: Option<[f32; 2]>,
        panel: Panel,
        point: [f32; 2],
        window: [u32; 2],
    ) -> Option<Selection> {
        if !self.enabled {
            return None;
        }
        let Some(selection) = self.hit(panel, point, window) else {
            // Glissement hors cible : la capture de l'appui précédent est
            // abandonnée ici, sinon un relâchement ultérieur pourrait
            // déclencher une seconde action.
            if !matches!(event, PointerEvent::Down { .. }) {
                *captured = None;
            }
            return None;
        };
        #[cfg(not(test))]
        macroquad::miniquad::window::set_mouse_cursor(macroquad::miniquad::CursorIcon::Pointer);
        // L'appui capture la ligne, il n'active rien.
        if matches!(event, PointerEvent::Down { .. }) {
            *captured = Some(selection);
            return None;
        }
        // Une seule action : le relâchement vise la même ligne que l'appui et
        // la capture est consommée dans tous les cas (jamais rejouée).
        let held = captured.take();
        let released = click.and_then(|released| self.hit(panel, released, window));
        (released == Some(selection) && held == Some(selection)).then_some(selection)
    }

    pub fn hit(&self, _panel: Panel, point: [f32; 2], window: [u32; 2]) -> Option<Selection> {
        if self.entries.is_empty() {
            return None;
        }
        let point = ui_reborn::ScreenMap::new(window)?.scene(point)?;
        // Dernier élément dessiné au premier plan (bouton sur fiche).
        self.entries
            .iter()
            .rev()
            .find_map(|(rect, selection)| rect.contains(point.into()).then_some(*selection))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minigame_scene_has_no_duplicate_shortcut_buttons() {
        // C13 : seuls les boutons du kit ui_minigames restent visibles ; la
        // scène générique ne porte plus que Retour (aucun `[1]`/`[2]`).
        let scene = layout(Screen::MiniGames);
        assert_eq!(scene.activate(), Some(&Action::Back));
        assert!(scene
            .elements()
            .iter()
            .filter(|e| e.action().is_some())
            .all(|e| e.action() == Some(&Action::Back)));
        assert!(scene.elements().iter().all(|e| match &e.kind {
            Kind::Button { label, .. } => label != "1" && label != "2",
            _ => true,
        }));
    }

    #[test]
    fn localized_controls_and_hud_numbers() {
        let lang = HashMap::from([
            ("Quest_AcceptBTN".into(), "test".into()),
            ("MessageHUD_Tools_Menu".into(), "Menu original".into()),
        ]);
        let confirm = Action::Command("confirm".into());
        assert_eq!(caption(&lang, Screen::Quests, &confirm, "-"), "test");
        assert_eq!(caption(&lang, Screen::Shop, &confirm, "-"), "-");
        assert_eq!(
            caption(&lang, Screen::Village, &Action::Open(Screen::Help), "-"),
            "Menu original"
        );
        assert_eq!(counter(123), "123");
        assert_eq!(counter(1234567), "1,234,567");
        assert_eq!(counter(-123), "-123");
    }

    #[test]
    fn event_names_require_a_nonempty_localized_value() {
        let events = vec!["LiveOps_Winter".into(), "untranslated-id".into()];
        let lang = HashMap::from([
            ("LiveOps_Winter".into(), "Winter".into()),
            ("untranslated-id".into(), "  ".into()),
        ]);
        assert_eq!(localized_event_names(&events, &lang), ["Winter"]);
        assert!(localized_event_names(&events, &HashMap::new()).is_empty());
    }

    #[test]
    fn partial_startup_retries_until_world_and_session_are_ready() {
        for (world, session) in [(false, false), (true, false), (false, true)] {
            assert!(!startup_ready(false, world, session));
            assert!(startup_ready(true, world, session));
        }
        assert!(startup_ready(false, true, true));
    }

    #[test]
    fn ext01_retry_then_enter_only_after_complete_startup() {
        for [w, h] in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let buttons = recovery_buttons(w as f32, h as f32);
            assert!(!buttons[0].overlaps(&buttons[1]));
            for (atlases, world, session) in [(0, true, true), (1, false, true), (1, true, false)] {
                assert!(needs_recovery(atlases) || !startup_ready(false, world, session));
                assert_eq!(
                    recovery_action(false, false, Some(buttons[0].center()), buttons),
                    Some(Recovery::Retry)
                );
                assert_eq!(recovery_action(true, true, None, buttons), Some(Recovery::Exit));
            }
            assert!(!needs_recovery(1) && startup_ready(false, true, true));
            let view = Viewport::hud([w, h]).unwrap();
            let point = view.unproject([w as f32 * 0.5, h as f32 * 0.58]).unwrap();
            assert_eq!(intro(true).activate(), Some(&Action::Open(Screen::Title)));
            assert_eq!(
                intro(false).click(point, Scene::REFERENCE),
                Some(&Action::Open(Screen::Village))
            );
        }
    }

    #[test]
    fn intro_accepts_taps_and_confirmation() {
        for (loading, next) in [(true, Screen::Title), (false, Screen::Village)] {
            let mut scene = intro(loading);
            let expected = Action::Open(next);
            assert_eq!(scene.activate(), Some(&expected));
            let view = Viewport::hud([1280, 720]).unwrap();
            let point = view.unproject([640., 418.]).unwrap();
            assert_eq!(scene.click(point, Scene::REFERENCE), Some(&expected));
        }
    }

    #[test]
    fn all_views_reachable_and_actions_bound() {
        let mut queue = vec![Screen::Loading];
        let mut visited = Vec::new();
        while let Some(screen) = queue.pop() {
            if visited.contains(&screen) {
                continue;
            }
            visited.push(screen);
            let scene = layout(screen);
            assert!(scene.activate().is_some());
            for e in scene.elements() {
                let Some(action) = e.action() else { continue };
                if let Action::Open(next) = action {
                    queue.push(*next);
                }
                if matches!(screen, Screen::Loading | Screen::Title) {
                    continue;
                }
                let k = key(action).expect("unbound scene button");
                if let Action::Open(next) = action {
                    let panel = panel_target(|candidate| candidate == k);
                    let mut controls = Controls::new();
                    controls.sync(panel, k == KeyCode::M);
                    assert_eq!(controls.nav.current().screen, *next);
                }
            }
        }
        assert_eq!(visited.len(), Screen::ALL.len());
    }

    #[test]
    fn hud_action_keys_click_margins_and_keyboard_agree() {
        let state = HudState {
            tools_open: true,
            ..HudState::default()
        };
        let hud = HudLayout::new(938., 522.);
        let mut scene = layout_at(Screen::Village, [938, 522], &state);
        for b in [hud.coins_plus, hud.acorns_plus] {
            let hit = hud.px(hud.hit(b, 0.));
            assert_eq!(
                scene.click(hit.center(), Scene::REFERENCE),
                Some(&Action::Open(Screen::Shop))
            );
        }
        for (i, (label, target)) in [
            ("MessageHUD_Tools_Shop", Screen::Shop),
            ("MessageHUD_Tools_Breeding", Screen::Nursery),
            ("MessageHUD_Tools_Collection", Screen::Collections),
            ("Achievement_Popup_Complete", Screen::Achievements),
            ("MessageHUD_Tools_Menu", Screen::Help),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(HUD_ACTIONS[i].0, label);
            let hit = hud.px(hud.hit(hud.actions[i], 10.));
            let expected = Action::Open(target);
            // Marge décodée ±2 + 10 en X : le point dans la marge gauche clique.
            assert_eq!(
                scene.click([hit.x + 2., hit.center()[1]], Scene::REFERENCE),
                Some(&expected)
            );
            scene.cycle(true);
            scene.cycle(false);
            assert_eq!(scene.activate(), Some(&expected));
            assert_eq!(
                scene.elements()[scene.focus().unwrap()].rect,
                hud.scene_rect(hud.hit(hud.actions[i], 10.), [938, 522])
            );
            // Clic, focus et raccourci désignent le même écran.
            let key = key(&expected).expect("raccourci HUD");
            let panel = panel_target(|candidate| candidate == key).expect("panneau HUD");
            assert_eq!(panel.screen(), target);
        }
    }

    #[test]
    fn community_visits_are_read_only_and_disconnect_returns_home() {
        let profiles = [None, Some("fixture")];
        let mut map = Community::default();
        map.open();
        assert_eq!(map.update(Some(&[]), Some(0), false), None);
        assert_eq!(map.update(Some(&profiles), Some(0), false), None);
        assert_eq!(map.update(Some(&profiles), Some(1), false), Some("fixture"));
        assert_eq!(map.update(None, None, false), None);
        assert!(!map.active());
        map.open();
        assert_eq!(map.update(Some(&profiles), Some(1), true), None);
        assert!(!map.active());
        assert_eq!(profiles, [None, Some("fixture")]);
    }

    #[test]
    fn soc02_offline_pages_keep_missing_fields_and_bound_long_names() {
        use friends::{page, Profile};
        let capacity = std::num::NonZeroUsize::new(2).unwrap();
        assert!(page(&[], 0, capacity).is_empty());
        let long = "Schneeflockenüberraschung".repeat(12);
        let profiles = [
            Profile {
                name: Some(&long),
                rank: Some(7),
                avatar: Some("synthetic"),
                last_known_online: Some(false),
            },
            Profile::default(),
            Profile { name: Some("Zig-03"), ..Default::default() },
        ];
        let first = page(&profiles, 0, capacity);
        assert_eq!(first, &profiles[..2]);
        assert_eq!(page(&profiles, 1, capacity), &profiles[2..]);
        assert!(page(&profiles, usize::MAX, capacity).is_empty());
        let measure = |s: &str| s.chars().count() as f32 * 8.;
        assert_eq!(first[1].label("?", 80., &measure), "?");
        assert_eq!(first[1].last_known_online, None);
        let label = first[0].label("?", 80., &measure);
        assert!(!label.is_empty() && measure(&label) <= 80.);
        assert_eq!(first[0].name, Some(long.as_str()));
    }

    #[test]
    fn social_label_never_opens_achievements_and_success_stays_explicit() {
        // Aucune entrée « Amis » du HUD ne pointe vers les succès.
        assert!(HUD_ACTIONS
            .iter()
            .all(|(key, screen)| !(*key == "MessageHUD_Tools_Social"
                && *screen == Screen::Achievements)));
        // Entrée Succès explicite au HUD : libellé et destination concordent.
        let success = HUD_ACTIONS
            .iter()
            .find(|(_, screen)| *screen == Screen::Achievements)
            .copied()
            .expect("entrée Succès du HUD");
        assert_eq!(success.0, "Achievement_Popup_Complete");
        // Le raccourci K ouvre aussi Panel::Achievements.
        assert_eq!(
            panel_target(|candidate| candidate == KeyCode::K),
            Some(Panel::Achievements)
        );
        // La page Aide conserve son entrée explicite vers les succès.
        let help = layout(Screen::Help);
        assert!(help
            .elements()
            .iter()
            .any(|element| element.action() == Some(&Action::Open(Screen::Achievements))));
    }

    #[test]
    fn hud_priority_and_back_preserve_focus() {
        for window in [[938, 522], [1280, 720]] {
            let mut controls = Controls::new();
            let state = HudState::default();
            controls.sync_hud(window, state);
            let hud = HudLayout::new(window[0] as f32, window[1] as f32);
            let px = |b: Bounds| hud.px(b).center();
            for (hit, target) in [
                (hud.hit(hud.vip, 0.), Action::Open(Screen::Vip)),
                (hud.hit(hud.goals, 10.), Action::Command("hud_goals".into())),
                (hud.hit(hud.stuff, 10.), Action::Command("hud_tools".into())),
                (hud.hit(hud.avatar, 0.), Action::Open(Screen::VillageStatus)),
            ] {
                assert_eq!(village_hit(&hud, &state, px(hit), window), Some(target));
            }
            assert_eq!(village_hit(&hud, &state, [0., 0.], window), None);
            // Focus sur VIP (fiche 67) puis pile de panneaux : au retour,
            // la scène village restaurée doit garder ce focus.
            let vip_rect = controls
                .nav
                .current()
                .elements()
                .iter()
                .find(|e| e.action() == Some(&Action::Open(Screen::Vip)))
                .unwrap()
                .rect;
            assert_eq!(
                controls
                    .nav
                    .current_mut()
                    .click(vip_rect.center(), Scene::REFERENCE),
                Some(&Action::Open(Screen::Vip))
            );
            controls.sync(Some(Panel::Shop), false);
            controls.sync(Some(Panel::Help), false);
            controls.sync(None, false);
            assert_eq!(controls.nav.current().screen, Screen::Village);
            assert_eq!(
                controls.nav.current().activate(),
                Some(&Action::Open(Screen::Vip))
            );
        }
    }

    #[test]
    fn hud_actions_hidden_when_drawer_closed_and_priority_decoded() {
        for window in [[938, 522], [1280, 720]] {
            let hud = HudLayout::new(window[0] as f32, window[1] as f32);
            let closed = HudState::default();
            let open = HudState {
                tools_open: true,
                ..closed
            };
            let center = |i: usize| hud.px(hud.actions[i]).center();
            // Tiroir fermé : la colonne est masquée et ne répond pas.
            assert_eq!(village_hit(&hud, &closed, center(0), window), None);
            assert_eq!(
                village_hit(&hud, &open, center(0), window),
                Some(Action::Open(Screen::Shop))
            );
            // Recouvrement des marges verticales : la fiche 85 (Breeding)
            // est au-dessus de la fiche 83 (Collection).
            let overlap = [
                center(1)[0],
                hud.px(hud.actions[1]).y + hud.actions[1].h * hud.scale - 0.5,
            ];
            assert_eq!(
                village_hit(&hud, &open, [center(1)[0], overlap[1]], window),
                Some(Action::Open(Screen::Nursery))
            );
            // STUFF et GOALS basculent les tiroirs.
            assert_eq!(
                village_hit(
                    &hud,
                    &closed,
                    hud.px(hud.hit(hud.stuff, 10.)).center(),
                    window
                ),
                Some(Action::Command("hud_tools".into()))
            );
            assert_eq!(
                village_hit(
                    &hud,
                    &closed,
                    hud.px(hud.hit(hud.goals, 10.)).center(),
                    window
                ),
                Some(Action::Command("hud_goals".into()))
            );
        }
    }

    #[test]
    fn controls_project_and_cycle_in_both_directions() {
        for screen in Screen::ALL {
            let mut scene = layout(screen);
            for (index, e) in scene.elements().to_vec().iter().enumerate() {
                if e.action().is_none() {
                    continue;
                }
                if screen == Screen::Village {
                    assert_eq!(scene.click(e.rect.center(), Scene::REFERENCE), e.action());
                    scene.cycle(false);
                    scene.cycle(true);
                    assert_eq!(scene.focus(), Some(index));
                    continue;
                }
                for window in [[938, 522], [1280, 720]] {
                    let view = Viewport::hud(window).unwrap();
                    let p = view.unproject(view.project(e.rect).center()).unwrap();
                    assert_eq!(scene.click(p, Scene::REFERENCE), e.action());
                    scene.cycle(false);
                    scene.cycle(true);
                    assert_eq!(scene.focus(), Some(index));
                }
            }
        }
    }

    #[test]
    fn secondary_close_matches_escape() {
        for panel in [
            Panel::Vip,
            Panel::Help,
            Panel::Guide,
            Panel::Options,
            Panel::Status,
            Panel::Events,
            Panel::Achievements,
            Panel::Unlocks,
        ] {
            for w in [[938, 522], [1280, 720]] {
                let view = Viewport::hud(w).unwrap();
                let p = view.unproject(view.project(page_close()).center()).unwrap();
                assert_eq!(
                    layout(panel.screen()).click(p, Scene::REFERENCE),
                    Some(&Action::Back)
                );
            }
        }
    }

    #[test]
    fn actions_win_over_the_card_beneath_them() {
        let mut rows = Rows::new(true);
        rows.add(Rect::new(100., 100., 180., 200.), Selection::Row(1));
        rows.add(Rect::new(108., 250., 164., 44.), Selection::Buy(1));
        for w in [[938, 522], [1280, 720]] {
            let view = Viewport::hud(w).unwrap();
            let point = view.project(rect(108., 250., 164., 44.)).center();
            assert_eq!(rows.hit(Panel::Shop, point, w), Some(Selection::Buy(1)));
        }
    }

    #[test]
    fn rows_select_the_visible_index_and_ignore_gaps_and_modals() {
        let mut rows = Rows::new(true);
        rows.add(Rect::new(44., 110., 150., 24.), Selection::Category(3));
        rows.add(Rect::new(44., 160., 430., 16.), Selection::Row(57));
        for w in [[938, 522], [1280, 720]] {
            let view = Viewport::hud(w).unwrap();
            let point = |x, y| view.project(rect(x, y, 1., 1.)).center();
            assert_eq!(
                rows.hit(Panel::Shop, point(60., 120.), w),
                Some(Selection::Category(3))
            );
            assert_eq!(rows.hit(Panel::Shop, point(60., 150.), w), None);
            assert_eq!(
                rows.hit(Panel::Shop, point(60., 162.), w),
                Some(Selection::Row(57))
            );
        }
        let mut modal = Rows::new(false);
        modal.add(Rect::new(44., 110., 150., 24.), Selection::Row(1));
        assert_eq!(modal.hit(Panel::Shop, [60., 120.], [938, 522]), None);
    }

    /// Centre d'un rectangle de scène projeté en pixels physiques.
    fn scene_center(map: &ui_reborn::ScreenMap, r: Rect) -> [f32; 2] {
        let p = map.screen(RenderRect {
            origin: [r.x, r.y],
            size: [r.w, r.h],
        });
        [p.x + p.w * 0.5, p.y + p.h * 0.5]
    }

    #[test]
    fn rows_hit_center_borders_and_outside_match_the_projected_box() {
        let row = Rect::new(44., 160., 430., 16.);
        let mut rows = Rows::new(true);
        rows.add(row, Selection::Row(57));
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let map = ui_reborn::ScreenMap::new(window).unwrap();
            let p = map.screen(RenderRect {
                origin: [row.x, row.y],
                size: [row.w, row.h],
            });
            // Centre et quatre bordures (bornes incluses, `6642c0`). La
            // projection f32 ramène le bord à ~3e-5 px du canevas : on vise
            // 0,05 px à l'intérieur, puis 0,05 px au-delà.
            let e = 0.05;
            for point in [
                [p.x + p.w * 0.5, p.y + p.h * 0.5],
                [p.x + e, p.y + p.h * 0.5],
                [p.x + p.w - e, p.y + p.h * 0.5],
                [p.x + p.w * 0.5, p.y + e],
                [p.x + p.w * 0.5, p.y + p.h - e],
            ] {
                assert_eq!(
                    rows.hit(Panel::Shop, point, window),
                    Some(Selection::Row(57)),
                    "{window:?} {point:?}"
                );
            }
            // Un point physique hors de la boîte projetée ne touche rien.
            for point in [
                [p.x - e, p.y + p.h * 0.5],
                [p.x + p.w + e, p.y + p.h * 0.5],
                [p.x + p.w * 0.5, p.y - e],
                [p.x + p.w * 0.5, p.y + p.h + e],
            ] {
                assert_eq!(rows.hit(Panel::Shop, point, window), None, "{window:?}");
            }
        }
    }

    #[test]
    fn village_hit_center_borders_and_outside_match_the_drawn_boxes() {
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let hud = HudLayout::new(window[0] as f32, window[1] as f32);
            let state = HudState::default();
            // Tiroirs fermés : les sept contrôles de base ne se recouvrent pas.
            for (hit, action) in village_controls(&hud, &state) {
                let px = hud.px(hit);
                for point in [
                    [px.x + px.w * 0.5, px.y + px.h * 0.5],
                    [px.x, px.y + px.h * 0.5],
                    [px.x + px.w, px.y + px.h * 0.5],
                    [px.x + px.w * 0.5, px.y],
                    [px.x + px.w * 0.5, px.y + px.h],
                ] {
                    assert_eq!(
                        village_hit(&hud, &state, point, window),
                        Some(action.clone()),
                        "{window:?} {:?} {point:?}",
                        action
                    );
                }
                for point in [
                    [px.x - 1., px.y + px.h * 0.5],
                    [px.x + px.w + 1., px.y + px.h * 0.5],
                    [px.x + px.w * 0.5, px.y - 1.],
                    [px.x + px.w * 0.5, px.y + px.h + 1.],
                ] {
                    assert_eq!(
                        village_hit(&hud, &state, point, window),
                        None,
                        "{window:?} {:?} {point:?}",
                        action
                    );
                }
            }
        }
    }

    #[test]
    fn overlapping_hud_actions_resolve_to_a_single_decoded_action() {
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let hud = HudLayout::new(window[0] as f32, window[1] as f32);
            let state = HudState {
                tools_open: true,
                ..HudState::default()
            };
            let hits = hud.action_hits();
            // Priorité décodée (5e05ac) : 83 < 85 < 87 < 91 < 99, soit
            // Collection < Breeding < Shop < Menu < Social dans les marges
            // qui se recouvrent (indices 2 < 1 < 0 < 4 < 3).
            for (a, b, winner) in [
                (0usize, 1usize, Screen::Shop),
                (1, 2, Screen::Nursery),
                (2, 3, Screen::Achievements),
                (3, 4, Screen::Achievements),
            ] {
                let (pa, pb) = (hud.px(hits[a]), hud.px(hits[b]));
                let top = pa.y.max(pb.y);
                let bottom = (pa.y + pa.h).min(pb.y + pb.h);
                assert!(bottom > top, "{window:?} {a}-{b} sans recouvrement");
                let point = [pa.x + pa.w * 0.5, (top + bottom) * 0.5];
                assert_eq!(
                    village_hit(&hud, &state, point, window),
                    Some(Action::Open(winner)),
                    "{window:?} {a}-{b} {point:?}"
                );
            }
        }
    }

    #[test]
    fn overlapping_rows_and_a_replayed_release_fire_one_action() {
        let mut rows = Rows::new(true);
        rows.add(Rect::new(100., 100., 180., 200.), Selection::Row(1));
        rows.add(Rect::new(108., 250., 164., 44.), Selection::Buy(1));
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let map = ui_reborn::ScreenMap::new(window).unwrap();
            let point = scene_center(&map, Rect::new(108., 250., 164., 44.));
            // Chevauchement : la dernière ligne ajoutée (dessinée au-dessus) l'emporte.
            assert_eq!(
                rows.hit(Panel::Shop, point, window),
                Some(Selection::Buy(1))
            );
            let mut captured = None;
            let down = PointerEvent::Down { pointer: 1, point };
            let up = PointerEvent::Up { pointer: 1, point };
            assert_eq!(
                rows.clicked(&mut captured, down, None, Panel::Shop, point, window),
                None
            );
            assert_eq!(captured, Some(Selection::Buy(1)));
            assert_eq!(
                rows.clicked(&mut captured, up, Some(point), Panel::Shop, point, window),
                Some(Selection::Buy(1))
            );
            assert_eq!(captured, None);
            // Rejeu du même relâchement : aucune seconde action.
            assert_eq!(
                rows.clicked(&mut captured, up, Some(point), Panel::Shop, point, window),
                None
            );
        }
    }

    #[test]
    fn dragging_off_a_row_cancels_the_capture_and_never_replays_it() {
        let row = Rect::new(44., 160., 430., 16.);
        let mut rows = Rows::new(true);
        rows.add(row, Selection::Row(57));
        let window = [1280, 720];
        let map = ui_reborn::ScreenMap::new(window).unwrap();
        let point = scene_center(&map, row);
        let outside = scene_center(&map, Rect::new(44., 400., 430., 16.));
        let mut captured = None;
        let down = PointerEvent::Down { pointer: 1, point };
        assert_eq!(
            rows.clicked(&mut captured, down, None, Panel::Shop, point, window),
            None
        );
        assert_eq!(captured, Some(Selection::Row(57)));
        // Glissement hors cible : le geste est annulé et la capture libérée.
        let up_out = PointerEvent::Up {
            pointer: 1,
            point: outside,
        };
        assert_eq!(
            rows.clicked(&mut captured, up_out, None, Panel::Shop, outside, window),
            None
        );
        assert_eq!(captured, None, "capture conservée hors cible");
        // Un relâchement ultérieur sur la ligne ne déclenche rien sans appui.
        let up = PointerEvent::Up { pointer: 1, point };
        assert_eq!(
            rows.clicked(&mut captured, up, Some(point), Panel::Shop, point, window),
            None
        );
        // Nouvel appui puis relâchement dans la ligne : exactement une action.
        assert_eq!(
            rows.clicked(&mut captured, down, None, Panel::Shop, point, window),
            None
        );
        assert_eq!(
            rows.clicked(&mut captured, up, Some(point), Panel::Shop, point, window),
            Some(Selection::Row(57))
        );
        assert_eq!(captured, None);
    }

    #[test]
    fn resize_during_a_press_cancels_or_keeps_a_single_action() {
        let row = Rect::new(44., 160., 430., 16.);
        let mut rows = Rows::new(true);
        rows.add(row, Selection::Row(57));
        let small = [938, 522];
        let vertical = [1024, 768];
        let map = ui_reborn::ScreenMap::new(small).unwrap();
        let point = scene_center(&map, row);
        let mut captured = None;
        let down = PointerEvent::Down { pointer: 1, point };
        let up = PointerEvent::Up { pointer: 1, point };
        assert_eq!(
            rows.clicked(&mut captured, down, None, Panel::Shop, point, small),
            None
        );
        assert_eq!(captured, Some(Selection::Row(57)));
        // La fenêtre change pendant l'appui : le point d'appui ne tombe plus
        // sur la ligne, aucune action n'est déclenchée et la capture tombe.
        assert_eq!(rows.hit(Panel::Shop, point, vertical), None);
        assert_eq!(
            rows.clicked(&mut captured, up, Some(point), Panel::Shop, point, vertical),
            None
        );
        assert_eq!(captured, None);
        // Après redimensionnement, la ligne reste unique et cliquable.
        let moved = scene_center(&ui_reborn::ScreenMap::new(vertical).unwrap(), row);
        assert_eq!(
            rows.clicked(&mut captured, down, None, Panel::Shop, moved, vertical),
            None
        );
        assert_eq!(
            rows.clicked(&mut captured, up, Some(moved), Panel::Shop, moved, vertical),
            Some(Selection::Row(57))
        );
        assert_eq!(captured, None);
    }

    #[test]
    fn long_language_labels_keep_the_list_geometry_and_hits() {
        let label =
            "Sonderangebot: Mammutschutzgebühr Übergangsrabatt für alle Bewohner der Eishöhle";
        let row = Rect::new(44., 160., 430., 16.);
        let mut rows = Rows::new(true);
        rows.add(row, Selection::Row(3));
        // Largeur synthétique (aucun cache, aucune police) : 8 px par glyphe.
        let width = |s: &str| s.chars().count() as f32 * 8.;
        let (scale, fitted) =
            ui_reborn::fit_label(label, row.w - 8., 0.8, ui_reborn::MIN_LABEL_SCALE, &width);
        assert!(scale < 0.8, "le libellé long n'est pas réduit");
        assert!(fitted == label || fitted.ends_with("..."));
        assert!(fitted.starts_with("Sonderangebot"));
        assert!(width(&fitted) * scale <= row.w - 8. + 0.01);
        for window in [[938, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let map = ui_reborn::ScreenMap::new(window).unwrap();
            let point = scene_center(&map, row);
            assert_eq!(
                rows.hit(Panel::Shop, point, window),
                Some(Selection::Row(3))
            );
            assert_eq!(
                rows.hit(Panel::Shop, [point[0], point[1] + 30.], window),
                None
            );
        }
    }
}

// Called by the village loop once the coordinator connects world input and drawing.
#[allow(dead_code)]
pub(super) mod world {
    use super::*;
    use reborn_core::{simulation::Cost, PlacedObject};

    // The save exposes no stable instance id. Fail closed if a removal shifts
    // another object into this slot. A new production deadline is not a new target.
    #[derive(Debug, PartialEq, Eq)]
    pub(crate) struct Target {
        index: usize,
        name: String,
        tile: (i32, i32),
    }

    impl Target {
        pub(crate) fn select(
            objects: &[PlacedObject],
            index: usize,
            visible: bool,
        ) -> Option<Self> {
            let o = objects.get(index)?;
            visible.then(|| Self {
                index,
                name: o.name.clone(),
                tile: (o.x, o.y),
            })
        }

        pub(crate) fn resolve(&self, objects: &[PlacedObject]) -> Option<usize> {
            let o = objects.get(self.index)?;
            (o.name == self.name && (o.x, o.y) == self.tile).then_some(self.index)
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    enum Kind {
        Animal,
        Habitat,
        Object,
    }

    fn kind(name: &str, ty: u16) -> Kind {
        // Simulation::quote uses type 0. research/24 §3 identifies habitats by prefix.
        if ty == 0 {
            Kind::Animal
        } else if name.starts_with("hab_") {
            Kind::Habitat
        } else {
            Kind::Object
        }
    }

    fn card_bounds(view: Viewport, anchor: [f32; 2]) -> Option<Bounds> {
        let [x, y] = view.unproject(anchor)?;
        let (w, h) = (268., 96.);
        let top = if y >= h + 36. { y - h - 36. } else { y + 24. };
        Some(Bounds {
            x: (x - w / 2.).clamp(0., 938.0 - w),
            y: top,
            w,
            h,
        })
    }

    // Only a quote, never a purchase or an upgrade. Family completion, animal
    // level and next-level benefits cannot be inferred from PlacedObject.state.
    fn companion(kind: Kind, quote: impl FnOnce() -> Option<Cost>) -> Option<Cost> {
        if kind != Kind::Animal {
            return None;
        }
        quote().filter(|cost| matches!(cost.slot, 0 | 1))
    }

    /// Returns the occupied screen area for input exclusion. Keep selection
    /// while panning out of frame, clear it separately on failed resolve().
    pub(crate) fn draw_card(
        ui: &Ui<'_, '_>,
        sim: &Simulation<'_>,
        cat: &Catalog,
        target: &Target,
        anchor: [f32; 2],
        projects: &[ProjectGroup],
        completed: Option<u32>,
    ) -> Option<Rect> {
        let objects = &sim.game().objects;
        let name = &objects[target.resolve(objects)?].name;
        let ty = cat.elements.get(name)?.type_;
        let title = element_name(ui.lang, cat, name)
            .or_else(|| ui_reborn::localized(ui.lang, "MessageQuestionMark"))?;
        let b = card_bounds(ui.view, anchor)?;
        ui_reborn::draw_panel(ui, b, Color::from_rgba(19, 58, 87, 244), WHITE);
        let line = |s: &str, y: f32, color| {
            ui.text(
                &ui.fit(s, b.w - 24., 0.65),
                b.x + b.w / 2.,
                b.y + y,
                0.65,
                color,
                Align::Center,
                Effect::VISIBLE,
            )
        };
        line(&title, 28., WHITE);
        let role = kind(name, ty);
        let category = match role {
            Kind::Animal => Some("Mainstore_category_animals"),
            Kind::Habitat => Some("Mainstore_category_habitat"),
            Kind::Object => None,
        };
        if let Some(seconds) =
            remaining(&objects[target.index], sim.game().now_ms).filter(|s| *s > 0)
        {
            let timer = format!(
                "{:02}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            );
            line(&timer, 54., SKYBLUE);
        } else if let Some(label) = category.and_then(|key| ui_reborn::localized(ui.lang, key)) {
            line(&label, 54., SKYBLUE);
        }
        if role == Kind::Object {
            if let Some(text) = target
                .project(objects, projects, completed)
                .and_then(|info| project_caption(ui.lang, &info))
            {
                line(&text, 82., WHITE);
            }
        }
        if let Some((cost, label)) = companion(role, || sim.quote(name, 1).ok())
            .zip(ui_reborn::localized(ui.lang, "MessageContextButtonBuy"))
        {
            let icon = ui.pixel_rect(Rect::new(b.x + 12., b.y + 65., 20., 20.));
            ui.skin.currency(
                cost.slot == 1,
                icon.x + icon.w / 2.,
                icon.y + icon.h / 2.,
                icon.w / 3.2,
                GOLD,
            );
            let amount = counter(cost.amount);
            let width = ui.font.line_width(&amount) * 0.6;
            ui.text(
                &ui.fit(&label, b.w - 62. - width, 0.6),
                b.x + 40.,
                b.y + 82.,
                0.6,
                WHITE,
                Align::Left,
                Effect::VISIBLE,
            );
            ui.text(
                &amount,
                b.x + b.w - 12.,
                b.y + 82.,
                0.6,
                GOLD,
                Align::Right,
                Effect::VISIBLE,
            );
        }
        Some(ui.pixel_rect(b.rect()))
    }

    use ui_reborn::PointerEvent;

    // As in Game::ready_count, zero means unscheduled, not immediately ready.
    fn remaining(o: &PlacedObject, now: u64) -> Option<u64> {
        (o.next_ready_ms != 0).then(|| o.next_ready_ms.saturating_sub(now).div_ceil(1000))
    }

    #[derive(Clone, PartialEq, Debug)]
    pub(crate) struct Bubble {
        index: usize,
        center: [f32; 2],
        radius: f32,
        deadline: u64,
    }

    // Same physical units as main's currency sprite. Resolve ties by draw order.
    pub(crate) fn bubbles(
        game: &Game,
        scale: f32,
        project: impl Fn(usize, &PlacedObject) -> Option<[f32; 2]>,
    ) -> Vec<Bubble> {
        let scale = scale.max(0.5);
        let mut result: Vec<_> = game
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, o)| {
                if remaining(o, game.now_ms) != Some(0) {
                    return None;
                }
                let [x, y] = project(index, o)?;
                Some(Bubble {
                    index,
                    center: [x, y - 26. * scale],
                    radius: 9. * scale,
                    deadline: o.next_ready_ms,
                })
            })
            .collect();
        result.sort_by_key(|b| {
            let o = &game.objects[b.index];
            (i64::from(o.x) + i64::from(o.y), o.x)
        });
        result
    }

    fn top(list: &[Bubble], point: [f32; 2]) -> Option<&Bubble> {
        list.iter()
            .rev()
            .find(|b| (0..2).all(|i| (b.center[i] - point[i]).abs() <= 1.6 * b.radius))
    }

    pub(crate) fn draw_bubbles(
        skin: &textures::Skin<'_>,
        list: &[Bubble],
        pointer: [f32; 2],
    ) -> bool {
        let hover = top(list, pointer);
        for b in list {
            let [x, y] = b.center;
            skin.currency(false, x, y, b.radius, GOLD);
            if Some(b) == hover {
                draw_circle_lines(x, y, b.radius * 1.45, 1.5, WHITE);
            }
        }
        hover.is_some()
    }

    #[derive(Default)]
    pub(crate) struct BubbleInput {
        pressed: Option<(u64, Target, Bubble)>,
    }
    impl BubbleInput {
        // Rebuild list after any camera change or collection. Consume the press
        // before returning an index, even on an invalid release.
        pub(crate) fn read(
            &mut self,
            event: PointerEvent,
            game: &Game,
            list: &[Bubble],
        ) -> ui_reborn::PointerOutcome {
            use ui_reborn::PointerOutcome as Out;
            if let Some((id, target, b)) = &self.pressed {
                let (pointer, point, up) = match event {
                    PointerEvent::Down { .. } => return Out::Ignored,
                    PointerEvent::Move { pointer, point } => (pointer, Some(point), false),
                    PointerEvent::Up { pointer, point } => (pointer, Some(point), true),
                    PointerEvent::Cancel { pointer } => (pointer, None, false),
                };
                if *id != pointer {
                    return Out::Ignored;
                }
                let index = b.index;
                let valid = point.and_then(|pt| top(list, pt)) == Some(b)
                    && target.resolve(&game.objects) == Some(index)
                    && game.objects[index].next_ready_ms == b.deadline
                    && remaining(&game.objects[index], game.now_ms) == Some(0);
                if up || !valid {
                    self.pressed = None;
                }
                if up && valid {
                    return Out::Activate(index);
                }
                return if valid { Out::Consumed } else { Out::Cancelled };
            }
            if let PointerEvent::Down { pointer, point } = event {
                if let Some(b) = top(list, point) {
                    if let Some(target) = Target::select(&game.objects, b.index, true) {
                        self.pressed = Some((pointer, target, b.clone()));
                        return Out::Captured(b.index);
                    }
                    return Out::Cancelled;
                }
                return Out::World;
            }
            Out::Ignored
        }
    }

    use reborn_core::vip::ProjectGroup;

    /// A table is a list of possible levels, not the player's progress.
    /// No contribution, completion or wallet can be inferred from its last row.
    #[derive(Debug, PartialEq, Eq)]
    pub(crate) struct ProjectInfo {
        current: Option<u32>,
        next_price: Option<u32>,
    }

    impl Target {
        // research/24 §5: look up the exact next level, never the first
        // market price. A duplicate row is ambiguous even at equal prices.
        pub(crate) fn project(
            &self,
            objects: &[PlacedObject],
            groups: &[ProjectGroup],
            completed: Option<u32>,
        ) -> Option<ProjectInfo> {
            let entity = &objects[self.resolve(objects)?].name;
            let group = groups
                .iter()
                .find(|g| g.entity == *entity && !g.levels.is_empty())?;
            let unique = |level| {
                let mut rows = group
                    .levels
                    .iter()
                    .filter(|r| r.level == level && r.entity == *entity);
                let row = rows.next()?;
                rows.next().is_none().then_some(row)
            };
            let current = completed.filter(|&level| level == 0 || unique(level).is_some());
            let next_price = current
                .and_then(|n| n.checked_add(1))
                .and_then(unique)
                .map(|row| row.price);
            Some(ProjectInfo {
                current,
                next_price,
            })
        }
    }

    fn project_caption(lang: &HashMap<String, String>, info: &ProjectInfo) -> Option<String> {
        if let Some(level) = info.current {
            if let Some(text) = lang
                .get("MainPlayerProjectLevel")
                .and_then(|raw| format_lang(raw, lang, &[counter(level)]))
                .filter(|s| !s.trim().is_empty())
            {
                return Some(text);
            }
        }
        ui_reborn::localized(lang, "MainHelp_Gameplay_PlayerProject_Title")
    }

    #[cfg(test)]
    mod cases {
        use super::*;

        use ui_reborn::PointerOutcome as Out;
        fn village() -> Game {
            let mut game = Game::new(&reborn_formats::village::Village {
                bounds: [0, 0, 10, 10],
                plots: vec![],
                objects: vec![],
            });
            game.tick(5000);
            for x in [2, 1] {
                let mut o = PlacedObject::new("producer", x, 0);
                o.next_ready_ms = game.now_ms;
                game.objects.push(o);
            }
            game
        }
        fn tap(down: bool, point: [f32; 2]) -> PointerEvent {
            if down {
                PointerEvent::Down { pointer: 7, point }
            } else {
                PointerEvent::Up { pointer: 7, point }
            }
        }

        fn projects() -> Vec<ProjectGroup> {
            let rows = [(2, 29), (1, 17)].map(|(level, price)| {
                reborn_formats::projects::ProjectLevelDef {
                    entity: "producer".into(),
                    level,
                    price,
                    requirement: 0,
                    order: 0,
                }
            });
            reborn_core::vip::project_groups(&rows)
        }

        #[test]
        fn project_requires_exact_entity_and_keeps_context() {
            let mut g = village();
            let target = Target::select(&g.objects, 0, true).unwrap();
            let groups = projects();
            assert!(target.project(&g.objects, &[], None).is_none());
            let before = g.objects.clone();
            assert_eq!(
                target.project(&g.objects, &groups, None),
                Some(ProjectInfo {
                    current: None,
                    next_price: None
                })
            );
            assert_eq!(target.resolve(&g.objects), Some(0));
            assert_eq!(g.objects, before);
            g.objects[0].name.push('x');
            assert!(target.project(&g.objects, &groups, Some(1)).is_none());
            let other = Target::select(&g.objects, 0, true).unwrap();
            assert!(other.project(&g.objects, &groups, None).is_none());
        }

        #[test]
        fn completed_step_looks_up_only_next_cost() {
            let g = village();
            let target = Target::select(&g.objects, 0, true).unwrap();
            let mut groups = projects();
            let info = target.project(&g.objects, &groups, Some(1)).unwrap();
            assert_eq!(info.next_price, Some(29));
            let lang = HashMap::from([("MainPlayerProjectLevel".into(), "L %s".into())]);
            assert_eq!(project_caption(&lang, &info).as_deref(), Some("L 1"));
            assert!(project_caption(&HashMap::new(), &info).is_none());
            for current in [None, Some(2), Some(u32::MAX)] {
                assert_eq!(
                    target
                        .project(&g.objects, &groups, current)
                        .unwrap()
                        .next_price,
                    None
                );
            }
            let duplicate = groups[0].levels[1].clone();
            groups[0].levels.push(duplicate);
            assert_eq!(
                target
                    .project(&g.objects, &groups, Some(1))
                    .unwrap()
                    .next_price,
                None
            );
        }

        #[test]
        #[ignore = "optional read-only cache audit, set REBORN_AUDIT_TABLES"]
        fn project_table_links() {
            let path = std::path::PathBuf::from(std::env::var_os("REBORN_AUDIT_TABLES").unwrap());
            let read = |name: &str| std::fs::read(path.join(name)).unwrap();
            let cat = Catalog::from_elements(&read("21_001.bin")).unwrap();
            let market =
                reborn_formats::shop::parse_market_prices(&read("21_002.bin"), false).unwrap();
            let rows = reborn_formats::projects::parse_project_levels(&read("21_016.bin")).unwrap();
            let groups = reborn_core::vip::project_groups(&rows);
            assert!(!groups.is_empty());
            let elements = groups
                .iter()
                .filter(|g| cat.elements.contains_key(&g.entity))
                .count();
            let listed = groups
                .iter()
                .filter(|g| market.iter().any(|m| m.base.name == g.entity))
                .count();
            let linked = groups
                .iter()
                .filter(|g| {
                    cat.elements
                        .get(&g.entity)
                        .is_some_and(|e| kind(&g.entity, e.type_) == Kind::Object)
                        && market.iter().any(|m| m.base.name == g.entity)
                })
                .count();
            assert!(linked > 0);
            eprintln!(
                "groups {} elements {elements} market {listed} linked objects {linked}",
                groups.len()
            );
        }

        #[test]
        fn overlap_hits_last_drawn_visible_bubble() {
            let game = village();
            for [w, h] in [[938., 522.], [1280., 720.], [3440., 1440.]] {
                let list = bubbles(&game, 1., |_, _| Some([w / 2., h / 2.]));
                assert_eq!(top(&list, [w / 2., h / 2. - 26.]).unwrap().index, 0);
                let list = bubbles(&game, 1., |i, _| (i != 0).then_some([w / 2., h / 2.]));
                assert_eq!(list.len(), 1);
                assert_eq!(list[0].index, 1);
            }
        }
        #[test]
        fn camera_move_exit_and_cancel_consume_press() {
            let g = village();
            let list = bubbles(&g, 1., |_, _| Some([50., 76.]));
            let moved = bubbles(&g, 1., |_, _| Some([52., 76.]));
            let mut input = BubbleInput::default();
            let pt = [50., 50.];
            for event in [
                tap(false, [0., 0.]),
                PointerEvent::Cancel { pointer: 7 },
                PointerEvent::Move {
                    pointer: 7,
                    point: [0., 0.],
                },
            ] {
                input.read(tap(true, pt), &g, &list);
                assert_eq!(input.read(event, &g, &list), Out::Cancelled);
                assert_eq!(input.read(tap(false, pt), &g, &list), Out::Ignored);
            }
            input.read(tap(true, pt), &g, &list);
            assert_eq!(input.read(tap(false, pt), &g, &moved), Out::Cancelled);
        }

        #[test]
        fn zero_countdown_and_double_release_credit_once() {
            use reborn_formats::tables::ElementDef;
            let mut g = village();
            let o = &mut g.objects[1];
            o.next_ready_ms = 0;
            assert_eq!(remaining(o, g.now_ms), None);
            o.next_ready_ms = g.now_ms + 1;
            assert_eq!(remaining(o, g.now_ms), Some(1));
            assert_eq!(remaining(&g.objects[0], g.now_ms), Some(0));
            let e = ElementDef {
                name: "producer".into(),
                type_: 0,
                subtype: 0,
                loc_key: String::new(),
                sprite_id: 0,
                anim: 0,
                v12c: 0,
                v12e: 0,
                v130: 0,
                v132: 0,
                v134: 0,
                v136: 0,
                a0: String::new(),
                ints: [0, 2000, 0, 0, 13, 0, 0, 0],
                width: 1,
                height: 1,
                v144: 0,
                v110: 0,
                flags_a: [0; 4],
                b64: 0,
                list_a: vec![],
                flag142: 0,
                list_strings: vec![],
                v108: 0,
                v10c: 0,
                b60: 0,
                holiday: String::new(),
                v138: 0,
                flag143: 0,
                v114: 0,
                v118: 0,
                extra: [0; 2],
                v128: 0,
            };
            let cat = Catalog {
                elements: HashMap::from([(e.name.clone(), e)]),
                prices: HashMap::new(),
            };
            let list = bubbles(&g, 1., |_, _| Some([50., 76.]));
            assert_eq!(list.len(), 1);
            let before = g.coins;
            let mut input = BubbleInput::default();
            for down in [true, false, false, true, false] {
                if let Out::Activate(i) = input.read(tap(down, [50., 50.]), &g, &list) {
                    assert_eq!(g.collect(&cat, i), Ok(13));
                }
            }
            assert_eq!(g.coins, before + 13);
            assert_eq!(remaining(&g.objects[0], g.now_ms), Some(2));
            assert!(bubbles(&g, 1., |_, _| Some([50., 76.])).is_empty());
        }

        #[test]
        fn rapid_switch_hidden_and_removed() {
            let mut objects = vec![PlacedObject::new("a", 0, 0), PlacedObject::new("b", 1, 2)];
            let mut selected = Target::select(&objects, 1, true);
            assert_eq!(selected.unwrap().resolve(&objects), Some(1));
            selected = Target::select(&objects, 0, true);
            assert!(Target::select(&objects, 1, false).is_none());
            objects[0].next_ready_ms = 123;
            assert_eq!(selected.as_ref().unwrap().resolve(&objects), Some(0));
            objects.remove(0);
            assert_eq!(selected.unwrap().resolve(&objects), None);
            assert!(Target::select(&objects, 1, true).is_none());
        }

        #[test]
        fn camera_reprojects_and_clips_card() {
            for window in [[938, 522], [1280, 720], [3440, 1440]] {
                let v = Viewport::hud(window).unwrap();
                let at = |x, y| card_bounds(v, v.project(rect(x, y, 1., 1.)).origin);
                assert!(at(300., 300.).unwrap().x < at(330., 300.).unwrap().x);
                for (x, y) in [(1., 1.), (937., 521.)] {
                    let b = at(x, y).unwrap();
                    assert!(b.x >= 0. && b.y >= 0. && b.x + b.w <= 938. && b.y + b.h <= 522.);
                }
                assert!(at(-10., 100.).is_none());
            }
        }

        #[test]
        fn quote_refusal_never_becomes_an_upgrade_or_free_offer() {
            let price = Cost {
                slot: 1,
                amount: 123,
            };
            assert_eq!(companion(kind("a", 0), || Some(price)), Some(price));
            assert_eq!(companion(Kind::Animal, || None), None);
            assert_eq!(
                companion(Kind::Animal, || Some(Cost { slot: 5, ..price })),
                None
            );
            assert_eq!(kind("hab_test", 1), Kind::Habitat);
            for role in [kind("hab_test", 1), kind("other", 2)] {
                assert!(companion(role, || panic!()).is_none());
            }
        }
    }
}
