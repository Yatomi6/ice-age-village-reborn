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
    fn mult(&self, gain: Gain) -> u32 {
        match gain {
            Gain::Xp => self.xp_mult,
            Gain::Coins => self.coin_mult,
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
    NextStage,
    RestartTutorial,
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

const X: f32 = 12.;
const Y: f32 = 96.;
const W: f32 = 470.;
const ROW: f32 = 28.;
const FONT: f32 = 18.;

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

/// Bascule `F1` puis peint le panneau. Sans autorisation, ne fait rien.
pub fn draw(view: &View) {
    HITS.with(|hits| hits.borrow_mut().clear());
    PANEL.with(|panel| panel.set(Rect::new(0., 0., 0., 0.)));
    let Some(start_open) = mode() else {
        return;
    };
    if start_open {
        with(|s| s.open = true);
    }
    if is_key_pressed(KeyCode::F1) {
        with(|s| s.open = !s.open);
    }
    let state = with(|s| s.clone());
    if !state.open {
        return;
    }
    let mut hits = Vec::new();
    let height = ROW * 12. + 16.;
    draw_rectangle(X, Y, W, height, Color::from_rgba(12, 16, 24, 240));
    draw_rectangle_lines(X, Y, W, height, 1.5, Color::from_rgba(120, 150, 200, 255));
    PANEL.with(|panel| panel.set(Rect::new(X, Y, W, height)));
    let mut y = Y + 6.;
    let mut at = y;
    draw_text(
        "MENU DEBUG - outil de développement (F1)",
        X + 10.,
        at + 20.,
        FONT,
        Color::from_rgba(255, 214, 102, 255),
    );
    y += ROW;
    // Ressources : le solde courant puis − / + / 0.
    for (resource, label, value, step) in [
        (Resource::Coins, "Pièces", view.coins, COINS_STEP),
        (Resource::Acorns, "Glands", view.acorns, ACORNS_STEP),
        (Resource::Hearts, "Coeurs", view.hearts, HEART_STEP),
    ] {
        at = y;
        y += ROW;
        draw_text(&format!("{label} {value}"), X + 10., at + 20., FONT, WHITE);
        let mut bx = X + 250.;
        bx = button(
            bx,
            at,
            "-",
            Action::Grant(resource, -step, false),
            &mut hits,
        );
        bx = button(bx, at, "+", Action::Grant(resource, step, false), &mut hits);
        button(bx, at, "0", Action::Grant(resource, 0, true), &mut hits);
    }
    // Gains : multiplicateur des pièces de récolte et de l'XP.
    for (gain, label, value) in [
        (Gain::Xp, "XP gagnée", state.xp_mult),
        (Gain::Coins, "Pièces récoltées", state.coin_mult),
    ] {
        at = y;
        y += ROW;
        draw_text(&format!("{label} ×{value}"), X + 10., at + 20., FONT, WHITE);
        let mut bx = X + 250.;
        bx = button(bx, at, "-", Action::Mult(gain, false), &mut hits);
        button(bx, at, "+", Action::Mult(gain, true), &mut hits);
    }
    // Durées de production : diviseur par catégorie.
    for (kind, label, value) in [
        (Kind::Animal, "Durée animaux", state.animal_div),
        (Kind::Attraction, "Durée attractions", state.attraction_div),
        (Kind::Decoration, "Durée décors", state.deco_div),
    ] {
        at = y;
        y += ROW;
        draw_text(&format!("{label} ÷{value}"), X + 10., at + 20., FONT, WHITE);
        let mut bx = X + 250.;
        bx = button(bx, at, "-", Action::Div(kind, false), &mut hits);
        button(bx, at, "+", Action::Div(kind, true), &mut hits);
    }
    // Tutoriel.
    at = y;
    y += ROW;
    draw_text(
        &format!("Tutoriel : {}", view.stage),
        X + 10.,
        at + 20.,
        FONT,
        WHITE,
    );
    let mut bx = X + 250.;
    bx = button(
        bx,
        at,
        "Sauter",
        Action::One(Command::SkipTutorial),
        &mut hits,
    );
    bx = button(bx, at, "Suiv.", Action::One(Command::NextStage), &mut hits);
    button(
        bx,
        at,
        "Rejouer",
        Action::One(Command::RestartTutorial),
        &mut hits,
    );
    // Niveau.
    at = y;
    y += ROW;
    draw_text(
        &format!("Niveau {}  XP {}/{}", view.level, view.xp, view.threshold),
        X + 10.,
        at + 20.,
        16.,
        WHITE,
    );
    bx = X + 250.;
    bx = button(bx, at, "+1", Action::One(Command::LevelUp), &mut hits);
    bx = button(bx, at, "-1", Action::One(Command::LevelDown), &mut hits);
    button(bx, at, "XP plein", Action::One(Command::FillXp), &mut hits);
    // Actions générales.
    at = y;
    bx = X + 10.;
    bx = button(bx, at, "[ capture PNG ]", Action::Shot, &mut hits);
    button(bx, at, "[ réinitialiser ]", Action::Zero, &mut hits);
    HITS.with(|store| store.replace(hits));
}

fn button(x: f32, y: f32, label: &str, action: Action, hits: &mut Vec<Hit>) -> f32 {
    let width = measure_text(label, None, FONT as u16, 1.).width + 14.;
    let rect = Rect::new(x, y + 3., width, 22.);
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::from_rgba(52, 66, 92, 240),
    );
    draw_text(label, rect.x + 7., y + 20., FONT, WHITE);
    hits.push(Hit { rect, action });
    x + width + 6.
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
