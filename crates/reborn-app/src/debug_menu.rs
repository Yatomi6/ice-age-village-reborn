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

/// Champ du panneau dont on peut saisir la valeur au clavier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Coins,
    Acorns,
    Hearts,
    XpMult,
    CoinMult,
    Div(Kind),
    Level,
}

/// Valeur affichée dans un champ, tirée de l'état de session et du jeu.
fn field_text(field: Field, view: &View, state: &State) -> String {
    match field {
        Field::Coins => view.coins.to_string(),
        Field::Acorns => view.acorns.to_string(),
        Field::Hearts => view.hearts.to_string(),
        Field::XpMult => state.xp_mult.to_string(),
        Field::CoinMult => state.coin_mult.to_string(),
        Field::Div(kind) => state.div(kind).to_string(),
        Field::Level => view.level.to_string(),
    }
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
    /// Champ en cours de saisie et son texte.
    edit: Option<(Field, String)>, // (champ, texte saisi)
    /// Vrai tant que rien n'a été tapé depuis l'ouverture du champ : le
    /// premier chiffre remplace la valeur affichée.
    fresh: bool,
    /// Vrai après la première image : `REBORN_DEBUG_MENU=open` n'ouvre le
    /// panneau qu'une fois, `F1` garde ensuite la main.
    started: bool,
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
            edit: None,
            fresh: false,
            started: false,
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
    /// Commande produite par la validation d'un champ (`Entrée`).
    static QUEUED: Cell<Option<Command>> = const { Cell::new(None) };
    /// Dernier état lu du jeu, pour amorcer un champ cliqué.
    static LAST: Cell<Option<View>> = const { Cell::new(None) };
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
        let started = s.started;
        *s = State {
            open,
            shots,
            started,
            ..State::default()
        }
    });
}

// ---------------------------------------------------------------------------
// Panneau

/// Ce que le panneau affiche de l'état du jeu (lecture seule).
#[derive(Clone, Copy)]
pub struct View {
    pub coins: i64,
    pub acorns: i64,
    pub hearts: i64,
    pub level: u32,
    pub xp: u64,
    pub threshold: u64,
    pub stage: &'static str,
}

/// Vue vide, quand le panneau n'a encore rien lu du jeu.
const EMPTY: View = View {
    coins: 0,
    acorns: 0,
    hearts: 0,
    level: 1,
    xp: 0,
    threshold: 1,
    stage: "",
};

/// Réglage qui touche l'état du jeu : appliqué par l'appelant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    SkipTutorial,
    LevelUp,
    LevelDown,
    FillXp,
    /// Niveau visé, atteint en rejouant les montées et descentes de niveau.
    SetLevel(u32),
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
    /// Ouvre la saisie d'un champ (« indiquer la valeur que l'on veut »).
    Edit(Field),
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
const W: f32 = 560.;
const ROW: f32 = 30.;
const PAD: f32 = 12.;
/// Hauteur réservée au titre au-dessus de la première ligne.
const TITLE: f32 = 26.;
/// Colonne des boutons, à partir du bord gauche du panneau.
const COLUMN: f32 = 322.;
const BUTTON_H: f32 = 24.;
/// Colonne et largeur des champs de saisie.
const FIELD_X: f32 = X + 230.;
const FIELD_W: f32 = 74.;
const BUTTON_PAD: f32 = 8.;
const BUTTON_GAP: f32 = 5.;
/// Longueur maximale d'une valeur saisie, et niveau le plus haut du panneau.
const MAX_DIGITS: usize = 9;
const MAX_LEVEL: u32 = 99;

/// Un bouton du panneau, dans l'espace de référence.
pub struct Button {
    pub label: String,
    pub rect: Rect,
}

/// Champ de saisie d'une ligne : sa valeur et son rectangle.
pub struct FieldBox {
    pub text: String,
    pub rect: Rect,
    /// Vrai quand la saisie est en cours (le client l'éclaire).
    pub focused: bool,
}

/// Une ligne du panneau : son texte, son champ et ses boutons.
pub struct Row {
    pub label: String,
    pub y: f32,
    pub field: Option<FieldBox>,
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
        field: None,
        buttons: Vec::new(),
    });
}

/// Ajoute le champ de saisie d'une ligne et retient son rectangle.
fn push_field(row: &mut Row, hits: &mut Vec<Hit>, field: Field, text: String, focused: bool) {
    let rect = Rect::new(FIELD_X, row.y, FIELD_W, BUTTON_H);
    row.field = Some(FieldBox {
        text,
        rect,
        focused,
    });
    hits.push(Hit {
        rect,
        action: Action::Edit(field),
    });
}

/// Mise en page, sans fenêtre ni variable d'environnement : c'est elle que
/// les tests vérifient.
fn lay(view: &View, state: &State, measure: &dyn Fn(&str) -> f32) -> (Layout, Vec<Hit>) {
    let mut rows = Vec::new();
    let mut hits = Vec::new();
    let mut y = Y + TITLE + ROW;
    let editing = state.edit.as_ref().map(|(field, _)| *field);
    // Texte d'un champ : la saisie en cours, sinon la valeur courante.
    let text = |field: Field| match &state.edit {
        Some((edited, buffer)) if *edited == field => buffer.clone(),
        _ => field_text(field, view, state),
    };
    // Ressources : champ du solde, puis − / + / 0.
    for (field, resource, label, step) in [
        (Field::Coins, Resource::Coins, "Pièces", COINS_STEP),
        (Field::Acorns, Resource::Acorns, "Glands", ACORNS_STEP),
        (Field::Hearts, Resource::Hearts, "Coeurs", HEART_STEP),
    ] {
        push_row(&mut rows, label.to_owned(), y);
        let row = rows.last_mut().expect("ligne ajoutée");
        push_field(row, &mut hits, field, text(field), editing == Some(field));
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
    for (field, gain, label) in [
        (Field::XpMult, Gain::Xp, "XP gagnée ×"),
        (Field::CoinMult, Gain::Coins, "Pièces récoltées ×"),
    ] {
        push_row(&mut rows, label.to_owned(), y);
        let row = rows.last_mut().expect("ligne ajoutée");
        push_field(row, &mut hits, field, text(field), editing == Some(field));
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
    for (kind, label) in [
        (Kind::Animal, "Durée animaux ÷"),
        (Kind::Attraction, "Durée attractions ÷"),
        (Kind::Decoration, "Durée décors ÷"),
    ] {
        let field = Field::Div(kind);
        push_row(&mut rows, label.to_owned(), y);
        let row = rows.last_mut().expect("ligne ajoutée");
        push_field(row, &mut hits, field, text(field), editing == Some(field));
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
    // Niveau : champ du niveau, XP courant en libellé.
    push_row(
        &mut rows,
        format!("Niveau {} (XP {}/{})", view.level, view.xp, view.threshold),
        y,
    );
    let row = rows.last_mut().expect("ligne ajoutée");
    push_field(
        row,
        &mut hits,
        Field::Level,
        text(Field::Level),
        editing == Some(Field::Level),
    );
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
    LAST.with(|last| last.set(Some(*view)));
    let start_open = mode()?;
    // `=open` n'ouvre qu'à la première image : ensuite `F1` garde la main.
    let first = with(|s| {
        let first = !s.started;
        s.started = true;
        first
    });
    if start_open && first {
        with(|s| s.open = true);
    }
    if is_key_pressed(KeyCode::F1) {
        with(|s| s.open = !s.open);
    }
    let state = with(|s| s.clone());
    if !state.open {
        return None;
    }
    keys(view);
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
        Action::Edit(field) => {
            let view = LAST.with(|last| last.get()).unwrap_or(EMPTY);
            with(|s| {
                let text = field_text(field, &view, s);
                s.edit = Some((field, text));
                s.fresh = true;
            });
            Click::Consumed
        }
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

/// Clavier du panneau : chiffres dans le champ en cours, `Entrée` valide,
/// `Échap` annule, `Retour arrière` efface. Sans champ ouvert, rien n'est lu
/// (la file de caractères reste au jeu).
fn keys(view: &View) {
    let Some((field, mut text)) = with(|s| s.edit.clone()) else {
        return;
    };
    if is_key_pressed(KeyCode::Escape) {
        with(|s| s.edit = None);
        note(format_args!("saisie annulée"));
        return;
    }
    let mut changed = false;
    if is_key_pressed(KeyCode::Backspace) {
        text.pop();
        changed = true;
    }
    let fresh = with(|s| s.fresh);
    while let Some(c) = get_char_pressed() {
        if c.is_ascii_digit() && text.len() < MAX_DIGITS {
            if fresh {
                // Premier chiffre : il remplace la valeur affichée.
                text.clear();
                with(|s| s.fresh = false);
            }
            text.push(c);
            changed = true;
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        with(|s| s.fresh = false);
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
        let effect = parse(field, &text, view);
        with(|s| s.edit = None);
        if let Some(command) = run(effect) {
            QUEUED.with(|queued| queued.set(Some(command)));
        }
        return;
    }
    if changed {
        with(|s| s.edit = Some((field, text)));
    }
}

/// Ce qu'une valeur saisie déclenche.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Effect {
    /// Solde visé : la différence est ajoutée au porte-monnaie.
    Grant(Resource, i64),
    Mult(Gain, u32),
    Div(Kind, u32),
    Level(u32),
    Nothing,
}

/// Valeur saisie → effet. Hors bornes ou illisible : aucun effet.
fn parse(field: Field, text: &str, view: &View) -> Effect {
    let Ok(value) = text.trim().parse::<i64>() else {
        return Effect::Nothing;
    };
    match field {
        Field::Coins => Effect::Grant(Resource::Coins, value - view.coins),
        Field::Acorns => Effect::Grant(Resource::Acorns, value - view.acorns),
        Field::Hearts => Effect::Grant(Resource::Hearts, value - view.hearts),
        Field::XpMult => Effect::Mult(Gain::Xp, clamp_setting(value)),
        Field::CoinMult => Effect::Mult(Gain::Coins, clamp_setting(value)),
        Field::Div(kind) => Effect::Div(kind, clamp_setting(value)),
        Field::Level => Effect::Level(value.clamp(1, MAX_LEVEL as i64) as u32),
    }
}

/// Un multiplicateur ou un diviseur reste au moins à 1 : à 0 le calcul de
/// durée et de gain n'a plus de sens.
fn clamp_setting(value: i64) -> u32 {
    value.clamp(1, 10_000) as u32
}

/// Applique un effet de saisie ; rend la commande à faire jouer au jeu.
fn run(effect: Effect) -> Option<Command> {
    match effect {
        Effect::Nothing => None,
        Effect::Grant(resource, delta) => {
            if delta == 0 {
                note(format_args!("{resource:?} déjà à cette valeur"));
                return None;
            }
            let value = with(|s| {
                let slot = s.grant_mut(resource);
                *slot = slot.saturating_add(delta);
                *slot
            });
            note(format_args!("{resource:?} ajusté de {delta:+} → {value}"));
            None
        }
        Effect::Mult(gain, value) => {
            with(|s| *s.mult_mut(gain) = value);
            note(format_args!("{gain:?} ×{value}"));
            None
        }
        Effect::Div(kind, value) => {
            with(|s| *s.div_mut(kind) = value);
            note(format_args!("{kind:?} ÷{value}"));
            None
        }
        Effect::Level(level) => Some(Command::SetLevel(level)),
    }
}

/// Commande produite par la validation d'un champ, consommée par l'appelant.
pub fn take_command() -> Option<Command> {
    QUEUED.with(|queued| queued.replace(None))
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
        // Chaque bouton et chaque champ a son rectangle de clic.
        let fields = layout.rows.iter().filter(|r| r.field.is_some()).count();
        assert_eq!(fields, 9);
        assert_eq!(
            hits.len(),
            layout.rows.iter().map(|r| r.buttons.len()).sum::<usize>() + fields
        );
        assert_eq!(layout.rows[0].label, "Pièces");
        assert_eq!(
            layout.rows[0].field.as_ref().map(|f| f.text.as_str()),
            Some("1500")
        );
        assert!(layout.rows[3].label.contains('×'));
        assert!(layout.rows[8].label.contains("Terminé"));
        assert!(layout.rows[9].label.contains("Niveau"));
        assert_eq!(
            layout.rows[9].field.as_ref().map(|f| f.text.as_str()),
            Some("2")
        );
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

    /// Une valeur saisie dans un champ règle exactement ce que l'on veut.
    #[test]
    fn a_typed_value_sets_the_exact_setting() {
        set(|_| {});
        let view = View {
            coins: 1_000,
            acorns: 5,
            hearts: 0,
            level: 3,
            xp: 0,
            threshold: 20,
            stage: "Terminé",
        };
        assert_eq!(
            parse(Field::Coins, "25000", &view),
            Effect::Grant(Resource::Coins, 24_000)
        );
        assert_eq!(
            parse(Field::Acorns, "5", &view),
            Effect::Grant(Resource::Acorns, 0),
            "solde déjà à cette valeur : aucun ajout"
        );
        assert_eq!(
            parse(Field::XpMult, "50", &view),
            Effect::Mult(Gain::Xp, 50)
        );
        assert_eq!(
            parse(Field::Div(Kind::Animal), "1000", &view),
            Effect::Div(Kind::Animal, 1_000)
        );
        assert_eq!(parse(Field::Level, "12", &view), Effect::Level(12));
        // Illisible ou absurde : aucun effet, jamais de repli inventé.
        assert_eq!(parse(Field::Coins, "", &view), Effect::Nothing);
        assert_eq!(parse(Field::Coins, "abc", &view), Effect::Nothing);
        assert_eq!(parse(Field::XpMult, "0", &view), Effect::Mult(Gain::Xp, 1));
        assert_eq!(parse(Field::Level, "0", &view), Effect::Level(1));
        // Application : le solde visé devient un ajout au porte-monnaie.
        assert_eq!(run(Effect::Grant(Resource::Coins, 24_000)), None);
        assert_eq!(grants()[0], 24_000);
        assert_eq!(run(Effect::Mult(Gain::Xp, 50)), None);
        assert_eq!(xp_gain(2), 100);
        assert_eq!(
            run(Effect::Level(12)),
            Some(Command::SetLevel(12)),
            "le niveau passe par le jeu"
        );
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
