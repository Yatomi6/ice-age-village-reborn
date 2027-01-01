//! Menu de triche/débogage — **outil de développement**, hors règles du jeu.
//!
//! Aucune valeur de ce module ne vient des tables : les pas des boutons et
//! les multiplicateurs sont des commodités de test, gardées **en session**
//! seulement. Sans `REBORN_DEBUG_MENU`, rien n'est dessiné ni consommé : le
//! jeu normal est inchangé. Voir `docs/progress/relais-menu-debug.md`.
//!
//! Activation : `REBORN_DEBUG_MENU=1` autorise le menu, `F1` l'ouvre ou le
//! ferme ; `REBORN_DEBUG_MENU=open` l'ouvre dès le lancement.
use macroquad::prelude::*;
use std::cell::{Cell, RefCell};
use std::env;
use std::sync::OnceLock;

/// Variable d'environnement qui autorise le menu (fermé par défaut).
pub const ENV: &str = "REBORN_DEBUG_MENU";

/// Catégorie d'objet dont la durée de production est modifiable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Animal,
    Attraction,
    Decoration,
}

/// Ressource du porte-monnaie (`[pièces, glands, cœurs]`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Resource {
    Coins = 0,
    Acorns = 1,
    Hearts = 2,
}

/// Gain d'une récolte dont le multiplicateur est réglable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gain {
    Xp,
    Coins,
}

/// Pas des boutons − / +. Outils de test, jamais des valeurs de jeu.
const COINS_STEP: i64 = 1_000;
const ACORNS_STEP: i64 = 10;
const HEART_STEP: i64 = 1;
/// Gains (XP, pièces de récolte) : multiplicateurs proposés.
const GAIN_STEPS: [u32; 5] = [1, 2, 5, 10, 100];
/// Durées de production : diviseurs proposés (÷10 = ×0,1).
const TIME_STEPS: [u32; 4] = [1, 2, 10, 100];

/// Réglages de la session. `Default` = aucun effet sur le jeu.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub open: bool,
    /// Ressources ajoutées au porte-monnaie : pièces, glands, cœurs.
    pub coins: i64,
    pub acorns: i64,
    pub hearts: i64,
    pub xp_mult: u32,
    pub coin_mult: u32,
    pub animal_div: u32,
    pub attraction_div: u32,
    pub deco_div: u32,
    /// Rang de la prochaine capture, pour ne pas écraser la précédente.
    pub shots: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: false,
            coins: 0,
            acorns: 0,
            hearts: 0,
            xp_mult: 1,
            coin_mult: 1,
            animal_div: 1,
            attraction_div: 1,
            deco_div: 1,
            shots: 0,
        }
    }
}

impl State {
    fn grant_mut(&mut self, resource: Resource) -> &mut i64 {
        match resource {
            Resource::Coins => &mut self.coins,
            Resource::Acorns => &mut self.acorns,
            Resource::Hearts => &mut self.hearts,
        }
    }
    fn mult_mut(&mut self, gain: Gain) -> &mut u32 {
        match gain {
            Gain::Xp => &mut self.xp_mult,
            Gain::Coins => &mut self.coin_mult,
        }
    }
    fn div(&self, kind: Kind) -> u32 {
        match kind {
            Kind::Animal => self.animal_div,
            Kind::Attraction => self.attraction_div,
            Kind::Decoration => self.deco_div,
        }
    }
    fn div_mut(&mut self, kind: Kind) -> &mut u32 {
        match kind {
            Kind::Animal => &mut self.animal_div,
            Kind::Attraction => &mut self.attraction_div,
            Kind::Decoration => &mut self.deco_div,
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
    static HITS: RefCell<Vec<Hit>> = const { RefCell::new(Vec::new()) };
    static PANEL: Cell<Rect> = const { Cell::new(Rect::new(0., 0., 0., 0.)) };
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|state| f(&mut state.borrow_mut()))
}

/// Autorisation donnée au lancement. `Some(true)` ouvre le panneau tout de suite.
fn mode() -> Option<bool> {
    static MODE: OnceLock<Option<bool>> = OnceLock::new();
    *MODE.get_or_init(|| {
        let value = env::var(ENV).ok()?;
        let value = value.trim().to_ascii_lowercase();
        match value.as_str() {
            "" | "0" | "off" | "false" | "non" => None,
            "open" | "opened" | "ouvert" => Some(true),
            _ => Some(false),
        }
    })
}

/// Le menu est-il autorisé par l'environnement ?
pub fn enabled() -> bool {
    mode().is_some()
}

// ---------------------------------------------------------------------------
// Lecture par le jeu : chaque multiplicateur est relu au moment du calcul.

/// Ressources ajoutées au porte-monnaie de la session : pièces, glands, cœurs.
pub fn grants() -> [i64; 3] {
    with(|s| [s.coins, s.acorns, s.hearts])
}

/// Pièces d'une récolte, multipliées par le réglage de session.
pub fn coin_gain(amount: u64) -> u64 {
    with(|s| amount.saturating_mul(u64::from(s.coin_mult)))
}

/// XP d'une récolte ou d'une quête, multipliée par le réglage de session.
pub fn xp_gain(amount: u64) -> u64 {
    with(|s| amount.saturating_mul(u64::from(s.xp_mult)))
}

/// Durée de production d'une catégorie, divisée par le réglage de session.
/// Une durée non nulle reste non nulle : le minuteur existe encore.
pub fn production_ms(kind: Kind, duration: i64) -> i64 {
    if duration <= 0 {
        return duration;
    }
    (duration / i64::from(with(|s| s.div(kind)))).max(1)
}

/// Réglage direct d'un champ de l'état, pour les tests d'un autre module
/// que celui du panneau : le multiplicateur doit être lu au point de calcul.
#[cfg(test)]
pub fn force(f: impl FnOnce(&mut State)) {
    with(f);
}

/// Remet tous les réglages de session à zéro (aucun effet sur le jeu lui-même).
pub fn reset() {
    with(|s| {
        let open = s.open;
        let shots = s.shots;
        *s = State {
            open,
            shots,
            ..State::default()
        }
    });
}

// ---------------------------------------------------------------------------
// Panneau

/// Ce que le panneau affiche de l'état du jeu (lecture seule).
pub struct View {
    pub coins: i64,
    pub acorns: i64,
    pub hearts: i64,
    pub level: u32,
    pub xp: u64,
    pub threshold: u64,
    pub stage: &'static str,
}

/// Réglage qui touche l'état du jeu : appliqué par l'appelant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    SkipTutorial,
    LevelUp,
    LevelDown,
    FillXp,
}

/// Résultat d'un clic sur le panneau.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Click {
    /// Le panneau est fermé ou le point est dehors : le clic reste au jeu.
    Pass,
    /// Le panneau a consommé le clic sans rien déclencher.
    Consumed,
    Command(Command),
}

/// Ce qu'un bouton du panneau déclenche.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    /// `reset` vrai remet la ressource à zéro.
    Grant(Resource, i64, bool),
    Mult(Gain, bool),
    Div(Kind, bool),
    One(Command),
    Shot,
    Zero,
}

#[derive(Clone, Copy)]
struct Hit {
    rect: Rect,
    action: Action,
}

/// Espace de référence du HUD (960 × 640), comme les panneaux du jeu.
const X: f32 = 16.;
const Y: f32 = 74.;
const W: f32 = 520.;
const ROW: f32 = 30.;
const PAD: f32 = 12.;
/// Hauteur réservée au titre au-dessus de la première ligne.
const TITLE: f32 = 26.;
/// Colonne des boutons, à partir du bord gauche du panneau.
const COLUMN: f32 = 282.;
const BUTTON_H: f32 = 24.;
const BUTTON_PAD: f32 = 8.;
const BUTTON_GAP: f32 = 5.;

/// Un bouton du panneau, dans l'espace de référence.
pub struct Button {
    pub label: String,
    pub rect: Rect,
}

/// Une ligne du panneau : son texte et ses boutons.
pub struct Row {
    pub label: String,
    pub y: f32,
    pub buttons: Vec<Button>,
}

/// Mise en page complète, en unités de référence. Le client la peint avec
/// les plaques et la police du jeu ; les rectangles servent aussi au clic.
pub struct Layout {
    pub rect: Rect,
    pub title: String,
    pub rows: Vec<Row>,
}

fn step_up(value: u32, steps: &[u32]) -> u32 {
    steps.iter().find(|&&v| v > value).copied().unwrap_or(value)
}

fn step_down(value: u32, steps: &[u32]) -> u32 {
    steps
        .iter()
        .rev()
        .find(|&&v| v < value)
        .copied()
        .unwrap_or(value)
}

/// Range un bouton à droite du précédent et retient son rectangle.
fn push_button(
    row: &mut Row,
    hits: &mut Vec<Hit>,
    x: &mut f32,
    label: &str,
    action: Action,
    measure: &dyn Fn(&str) -> f32,
) {
    let width = measure(label) + BUTTON_PAD * 2.;
    let rect = Rect::new(*x, row.y, width, BUTTON_H);
    row.buttons.push(Button {
        label: label.to_owned(),
        rect,
    });
    hits.push(Hit { rect, action });
    *x += width + BUTTON_GAP;
}

/// Ajoute une ligne au panneau.
fn push_row(rows: &mut Vec<Row>, label: String, y: f32) {
    rows.push(Row {
        label,
        y,
        buttons: Vec::new(),
    });
}

/// Mise en page, sans fenêtre ni variable d'environnement : c'est elle que
/// les tests vérifient.
fn lay(view: &View, state: &State, measure: &dyn Fn(&str) -> f32) -> (Layout, Vec<Hit>) {
    let mut rows = Vec::new();
    let mut hits = Vec::new();
    let mut y = Y + TITLE + ROW;
    // Ressources : solde courant puis − / + / 0.
    for (resource, label, value, step) in [
        (Resource::Coins, "Pièces", view.coins, COINS_STEP),
        (Resource::Acorns, "Glands", view.acorns, ACORNS_STEP),
        (Resource::Hearts, "Coeurs", view.hearts, HEART_STEP),
    ] {
        push_row(&mut rows, format!("{label} {value}"), y);
        let row = rows.last_mut().expect("ligne ajoutée");
        let mut x = X + COLUMN;
        push_button(
            row,
            &mut hits,
            &mut x,
            "-",
            Action::Grant(resource, -step, false),
            measure,
        );
        push_button(
            row,
            &mut hits,
            &mut x,
            "+",
            Action::Grant(resource, step, false),
            measure,
        );
        push_button(
            row,
            &mut hits,
            &mut x,
            "0",
            Action::Grant(resource, 0, true),
            measure,
        );
        y += ROW;
    }
    // Gains : multiplicateur des pièces de récolte et de l'XP.
    for (gain, label, value) in [
        (Gain::Xp, "XP gagnée", state.xp_mult),
        (Gain::Coins, "Pièces récoltées", state.coin_mult),
    ] {
        push_row(&mut rows, format!("{label} ×{value}"), y);
        let row = rows.last_mut().expect("ligne ajoutée");
        let mut x = X + COLUMN;
        push_button(
            row,
            &mut hits,
            &mut x,
            "-",
            Action::Mult(gain, false),
            measure,
        );
        push_button(
            row,
            &mut hits,
            &mut x,
            "+",
            Action::Mult(gain, true),
            measure,
        );
        y += ROW;
    }
    // Durées de production : diviseur par catégorie.
    for (kind, label, value) in [
        (Kind::Animal, "Durée animaux", state.animal_div),
        (Kind::Attraction, "Durée attractions", state.attraction_div),
        (Kind::Decoration, "Durée décors", state.deco_div),
    ] {
        push_row(&mut rows, format!("{label} ÷{value}"), y);
        let row = rows.last_mut().expect("ligne ajoutée");
        let mut x = X + COLUMN;
        push_button(
            row,
            &mut hits,
            &mut x,
            "-",
            Action::Div(kind, false),
            measure,
        );
        push_button(
            row,
            &mut hits,
            &mut x,
            "+",
            Action::Div(kind, true),
            measure,
        );
        y += ROW;
    }
    // Tutoriel.
    push_row(&mut rows, format!("Tutoriel : {}", view.stage), y);
    let row = rows.last_mut().expect("ligne ajoutée");
    let mut x = X + COLUMN;
    push_button(
        row,
        &mut hits,
        &mut x,
        "Sauter le tuto",
        Action::One(Command::SkipTutorial),
        measure,
    );
    y += ROW;
    // Niveau.
    push_row(
        &mut rows,
        format!("Niveau {}  XP {}/{}", view.level, view.xp, view.threshold),
        y,
    );
    let row = rows.last_mut().expect("ligne ajoutée");
    let mut x = X + COLUMN;
    push_button(
        row,
        &mut hits,
        &mut x,
        "+1",
        Action::One(Command::LevelUp),
        measure,
    );
    push_button(
        row,
        &mut hits,
        &mut x,
        "-1",
        Action::One(Command::LevelDown),
        measure,
    );
    push_button(
        row,
        &mut hits,
        &mut x,
        "XP plein",
        Action::One(Command::FillXp),
        measure,
    );
    y += ROW;
    // Actions générales : pas de libellé, les boutons se suffisent.
    push_row(&mut rows, String::new(), y);
    let row = rows.last_mut().expect("ligne ajoutée");
    let mut x = X + PAD;
    push_button(row, &mut hits, &mut x, "capture", Action::Shot, measure);
    push_button(
        row,
        &mut hits,
        &mut x,
        "réinitialiser",
        Action::Zero,
        measure,
    );
    let height = rows.last().map_or(ROW, |r| r.y + BUTTON_H) - Y + PAD;
    (
        Layout {
            rect: Rect::new(X, Y, W, height),
            title: "MENU DEBUG - outil de développement (F1)".to_owned(),
            rows,
        },
        hits,
    )
}

/// Bascule `F1` puis rend la mise en page. Sans autorisation ou panneau
/// fermé, rend `None` : le client ne peint rien et ne garde aucun clic.
pub fn layout(view: &View, measure: &dyn Fn(&str) -> f32) -> Option<Layout> {
    HITS.with(|hits| hits.borrow_mut().clear());
    PANEL.with(|panel| panel.set(Rect::new(0., 0., 0., 0.)));
    let start_open = mode()?;
    if start_open {
        with(|s| s.open = true);
    }
    if is_key_pressed(KeyCode::F1) {
        with(|s| s.open = !s.open);
    }
    let state = with(|s| s.clone());
    if !state.open {
        return None;
    }
    let (layout, hits) = lay(view, &state, measure);
    PANEL.with(|panel| panel.set(layout.rect));
    HITS.with(|store| store.replace(hits));
    Some(layout)
}

/// Bouton sous le point, sans rien déclencher.
fn action_at(point: Vec2) -> Option<Action> {
    HITS.with(|hits| {
        hits.borrow()
            .iter()
            .find(|hit| hit.rect.contains(point))
            .map(|hit| hit.action)
    })
}

/// Vrai quand le panneau garde le clic : ouvert et couvrant le point. Aucun
/// réglage ne bouge, c'est la contrepartie de la relâche que le jeu ne doit
/// pas recevoir.
pub fn retains(point: Vec2) -> bool {
    enabled() && inside(point)
}

fn retains_panel(point: Vec2) -> bool {
    inside(point)
}

/// Appui sur le panneau : applique le bouton sous le point. `Click::Pass`
/// laisse le clic au jeu.
pub fn press(point: Vec2) -> Click {
    if !enabled() {
        return Click::Pass;
    }
    press_panel(point)
}

fn press_panel(point: Vec2) -> Click {
    if !inside(point) {
        return Click::Pass;
    }
    let Some(action) = action_at(point) else {
        return Click::Consumed;
    };
    match action {
        Action::One(cmd) => Click::Command(cmd),
        Action::Grant(resource, delta, zero) => {
            let value = with(|s| {
                let slot = s.grant_mut(resource);
                *slot = if zero { 0 } else { slot.saturating_add(delta) };
                *slot
            });
            note(format_args!("{resource:?} ajouté = {value}"));
            Click::Consumed
        }
        Action::Mult(gain, up) => {
            let value = with(|s| {
                let slot = s.mult_mut(gain);
                *slot = if up {
                    step_up(*slot, &GAIN_STEPS)
                } else {
                    step_down(*slot, &GAIN_STEPS)
                };
                *slot
            });
            note(format_args!("{gain:?} ×{value}"));
            Click::Consumed
        }
        Action::Div(kind, up) => {
            let value = with(|s| {
                let slot = s.div_mut(kind);
                *slot = if up {
                    step_up(*slot, &TIME_STEPS)
                } else {
                    step_down(*slot, &TIME_STEPS)
                };
                *slot
            });
            note(format_args!("{kind:?} ÷{value}"));
            Click::Consumed
        }
        Action::Zero => {
            reset();
            note(format_args!("réglages remis à zéro"));
            Click::Consumed
        }
        Action::Shot => {
            let rank = with(|s| {
                s.shots += 1;
                s.shots
            });
            shot(rank);
            Click::Consumed
        }
    }
}

fn inside(point: Vec2) -> bool {
    PANEL.with(|panel| panel.get().contains(point))
}

/// Journal d'un réglage : chaque changement du panneau est écrit sur la
/// sortie d'erreurs, comme les autres messages du client.
fn note(args: std::fmt::Arguments<'_>) {
    eprintln!("Menu debug : {args}");
}

fn shot(rank: u32) {
    let path = format!("/tmp/reborn-debug-{rank}.png");
    get_screen_data().export_png(&path);
    eprintln!("Menu debug : capture écrite dans {path}.");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Remet l'état de session à zéro avant chaque scénario.
    fn set(f: impl FnOnce(&mut State)) {
        with(|s| {
            let open = s.open;
            let shots = s.shots;
            *s = State {
                open,
                shots,
                ..State::default()
            };
            f(s);
        });
    }

    #[test]
    fn default_state_changes_nothing() {
        set(|_| {});
        assert_eq!(grants(), [0, 0, 0]);
        assert_eq!(xp_gain(7), 7);
        assert_eq!(coin_gain(9), 9);
        for kind in [Kind::Animal, Kind::Attraction, Kind::Decoration] {
            assert_eq!(production_ms(kind, 4_000), 4_000);
        }
    }

    #[test]
    fn resource_grants_are_summed_per_kind() {
        set(|s| {
            s.coins = 2_500;
            s.acorns = 30;
            s.hearts = 4;
        });
        assert_eq!(grants(), [2_500, 30, 4]);
        reset();
        assert_eq!(grants(), [0, 0, 0]);
    }

    #[test]
    fn gain_multipliers_apply_to_the_amount() {
        set(|s| {
            s.xp_mult = 10;
            s.coin_mult = 100;
        });
        assert_eq!(xp_gain(3), 30);
        assert_eq!(coin_gain(3), 300);
        // Le multiplicateur est relu à chaque calcul : le changer change le
        // résultat suivant, sans cache.
        set(|s| s.xp_mult = 2);
        assert_eq!(xp_gain(3), 6);
        assert_eq!(xp_gain(0), 0);
    }

    #[test]
    fn production_divisors_are_per_category() {
        set(|s| {
            s.animal_div = 10;
            s.attraction_div = 2;
        });
        assert_eq!(production_ms(Kind::Animal, 60_000), 6_000);
        assert_eq!(production_ms(Kind::Attraction, 60_000), 30_000);
        assert_eq!(production_ms(Kind::Decoration, 60_000), 60_000);
    }

    #[test]
    fn a_short_production_still_counts_as_one() {
        set(|s| s.animal_div = 100);
        assert_eq!(production_ms(Kind::Animal, 5), 1);
        // Une durée nulle reste nulle : l'objet ne produit toujours pas.
        assert_eq!(production_ms(Kind::Animal, 0), 0);
        assert_eq!(production_ms(Kind::Animal, -1), -1);
    }

    #[test]
    fn gain_steps_walk_the_proposed_values() {
        assert_eq!(step_up(1, &GAIN_STEPS), 2);
        assert_eq!(step_up(10, &GAIN_STEPS), 100);
        assert_eq!(step_up(100, &GAIN_STEPS), 100);
        assert_eq!(step_down(100, &GAIN_STEPS), 10);
        assert_eq!(step_down(1, &GAIN_STEPS), 1);
        assert_eq!(step_up(1, &TIME_STEPS), 2);
        assert_eq!(step_up(2, &TIME_STEPS), 10);
        assert_eq!(step_down(100, &TIME_STEPS), 10);
    }

    #[test]
    fn reset_keeps_the_panel_state() {
        set(|s| {
            s.open = true;
            s.shots = 3;
            s.coins = 10;
            s.xp_mult = 10;
        });
        reset();
        with(|s| {
            assert!(s.open);
            assert_eq!(s.shots, 3);
            assert_eq!(s.coins, 0);
            assert_eq!(s.xp_mult, 1);
        });
    }

    /// La mise en page tient dans le panneau et chaque bouton a son
    /// rectangle : c'est ce que le client peint et ce que le clic teste.
    #[test]
    fn the_layout_keeps_every_button_inside_the_panel() {
        set(|s| s.open = true);
        let view = View {
            coins: 1_500,
            acorns: 22,
            hearts: 0,
            level: 2,
            xp: 7,
            threshold: 15,
            stage: "Terminé",
        };
        let (layout, hits) = lay(&view, &with(|s| s.clone()), &|text| text.len() as f32 * 8.);
        assert_eq!(layout.rows.len(), 11);
        assert_eq!(
            hits.len(),
            layout.rows.iter().map(|r| r.buttons.len()).sum::<usize>()
        );
        assert!(layout.rows[0].label.starts_with("Pièces 1500"));
        assert!(layout.rows[3].label.contains("×1"));
        assert!(layout.rows[8].label.contains("Terminé"));
        assert!(layout.rows[9].label.contains("Niveau 2"));
        for hit in &hits {
            let inside = |x: f32, y: f32| layout.rect.contains(Vec2::new(x, y));
            assert!(
                inside(hit.rect.x, hit.rect.y)
                    && inside(hit.rect.x + hit.rect.w, hit.rect.y + hit.rect.h),
                "bouton hors du panneau : {:?}",
                hit.rect
            );
        }
        for row in &layout.rows {
            assert!(row.y > layout.rect.y && row.y < layout.rect.bottom());
        }
    }

    /// Fermé, le panneau ne vole aucun clic et n'applique rien.
    #[test]
    fn a_closed_panel_lets_every_click_through() {
        set(|s| s.open = false);
        PANEL.with(|panel| panel.set(Rect::new(0., 0., 0., 0.)));
        assert!(!retains_panel(vec2(100., 100.)));
        assert!(matches!(press_panel(vec2(100., 100.)), Click::Pass));
        assert_eq!(grants(), [0, 0, 0]);
    }

    /// Un appui sur un bouton s'applique une fois ; le survol, jamais.
    #[test]
    fn only_a_press_applies_a_button() {
        set(|_| {});
        PANEL.with(|panel| panel.set(Rect::new(0., 0., 200., 40.)));
        HITS.with(|hits| {
            hits.borrow_mut().push(Hit {
                rect: Rect::new(10., 10., 30., 20.),
                action: Action::Grant(Resource::Coins, 1_000, false),
            });
        });
        let point = vec2(15., 15.);
        for _ in 0..5 {
            assert!(retains_panel(point));
        }
        assert_eq!(grants(), [0, 0, 0]);
        assert!(matches!(press_panel(point), Click::Consumed));
        assert_eq!(grants(), [1_000, 0, 0]);
        reset();
        HITS.with(|hits| hits.borrow_mut().clear());
        PANEL.with(|panel| panel.set(Rect::new(0., 0., 0., 0.)));
    }
}
