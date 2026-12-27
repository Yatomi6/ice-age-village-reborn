//! Client bindings for R5. Keep the R7 title prompt at 58% of the viewport.
use super::ui_hud::HudLayout;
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
// association M). Ordre de la capture #5. Social non implémenté (C12).
pub(super) const HUD_ACTIONS: [(&str, Screen); 5] = [
    ("MessageHUD_Tools_Shop", Screen::Shop),
    ("MessageHUD_Tools_Breeding", Screen::Nursery),
    ("MessageHUD_Tools_Collection", Screen::Collections),
    ("MessageHUD_Tools_Social", Screen::Achievements),
    // C24 : le bouton HUD i=91 (`49e3a4` → `497640(UI, 0x0c)`) ouvre P=12.
    ("MessageHUD_Tools_Menu", Screen::Help),
];

fn layout(screen: Screen) -> Scene {
    use Screen::*;
    let previous = || command("Prec.", "prev");
    let next = || command("Suiv.", "next");
    let confirm = |s: &str| command(s, "confirm");
    let mut buttons = match screen {
        Loading | Title => return intro(screen == Loading),
        Village => {
            let hud = HudLayout::new(938.0, 522.0);
            let mut nodes = Vec::new();
            for (bounds, target) in [
                (hud.vip, Screen::Vip),
                (hud.coins_plus, Screen::Shop),
                (hud.acorns_plus, Screen::Shop),
                (hud.menu, Screen::Help),
                (hud.goals, Screen::Quests),
                (hud.stuff, Screen::Shop),
            ]
            .into_iter()
            .chain(
                hud.action_hits
                    .into_iter()
                    .zip(HUD_ACTIONS.map(|(_, screen)| screen)),
            ) {
                nodes.push(Node::button("", Action::Open(target)).at(bounds.render_rect()));
            }
            nodes.push(
                Node::button("", Action::Open(Screen::VillageStatus)).at(hud.avatar.render_rect()),
            );
            nodes.push(
                Node::button("", Action::Command("zoom_out".into())).at(hud.zoom_out.render_rect()),
            );
            nodes.push(
                Node::button("", Action::Command("zoom_in".into())).at(hud.zoom_in.render_rect()),
            );
            nodes.push(
                Node::button("", Action::Command("fullscreen".into()))
                    .at(hud.fullscreen.render_rect()),
            );
            return Scene::new(screen, Node::Panel(nodes));
        }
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
}

impl Controls {
    pub fn new() -> Self {
        Self {
            nav: Navigation::new(layout(Screen::Village)),
            focused: false,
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

    pub fn read(&mut self, audio: &mut Option<AudioEngine>) -> Option<Action> {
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
            Screen::Nursery | Screen::Shop | Screen::Collections | Screen::Quests
        ) {
            return None;
        }
        pointer(scene)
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
                None => "—".into(),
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
                format!("Pieces : {}    Glands : {}", g.coins, g.acorns),
                format!(
                    "Objets : {}    Succes : {} / {}",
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

    pub fn clicked(&self, panel: Panel, point: [f32; 2], window: [u32; 2]) -> Option<Selection> {
        let selection = self.hit(panel, point, window)?;
        macroquad::miniquad::window::set_mouse_cursor(macroquad::miniquad::CursorIcon::Pointer);
        is_mouse_button_pressed(MouseButton::Left).then_some(selection)
    }

    pub fn hit(&self, _panel: Panel, point: [f32; 2], window: [u32; 2]) -> Option<Selection> {
        if self.entries.is_empty() {
            return None;
        }
        let point = Viewport::hud(window)?.unproject(point)?;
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
        let hud = HudLayout::new(938., 522.);
        let mut scene = layout(Screen::Village);
        for b in [hud.coins_plus, hud.acorns_plus] {
            assert_eq!(
                scene.click(b.center(), Scene::REFERENCE),
                Some(&Action::Open(Screen::Shop))
            );
        }
        for (i, (suffix, target)) in [
            ("Shop", Screen::Shop),
            ("Breeding", Screen::Nursery),
            ("Collection", Screen::Collections),
            ("Social", Screen::Achievements),
                            ("Menu", Screen::Help),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(HUD_ACTIONS[i].0, format!("MessageHUD_Tools_{suffix}"));
            let b = hud.actions[i];
            let expected = Action::Open(target);
            assert_eq!(
                scene.click([b.x - 11., b.center()[1]], Scene::REFERENCE),
                Some(&expected)
            );
            scene.cycle(true);
            scene.cycle(false);
            assert_eq!(scene.activate(), Some(&expected));
            assert_eq!(
                scene.elements()[scene.focus().unwrap()].rect,
                hud.action_hits[i].render_rect()
            );
        }
    }

    #[test]
    fn hud_priority_and_back_preserve_focus() {
        for window in [[938, 522], [1280, 720]] {
            let mut controls = Controls::new();
            let view = Viewport::hud(window).unwrap();
            for (hud, target) in [
                (Hud::TopBar, Screen::VillageStatus),
                (Hud::Vip, Screen::Vip),
                (Hud::Goals, Screen::Quests),
                (Hud::Stuff, Screen::Shop),
            ] {
                let p = view.project(hud.rect()).center();
                let reference_point = view.unproject(p).unwrap();
                assert_eq!(
                    controls
                        .nav
                        .current_mut()
                        .click(reference_point, Scene::REFERENCE),
                    Some(&Action::Open(target))
                );
            }
            assert_eq!(controls.nav.current_mut().click([300., 250.], window), None);
            controls.sync(Some(Panel::Shop), false);
            controls.sync(Some(Panel::Help), false);
            controls.sync(None, false);
            assert_eq!(
                controls.nav.current().activate(),
                Some(&Action::Open(Screen::Shop))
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
}
