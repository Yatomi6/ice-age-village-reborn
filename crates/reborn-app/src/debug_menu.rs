//! Menu de triche/débogage — **outil de développement**, hors règles du jeu.
//!
//! Aucune valeur de ce module ne vient des tables : les pas des boutons, les
//! multiplicateurs, les avances d'horloge sont des commodités de test, gardées
//! **en session** seulement. Sans `REBORN_DEBUG_MENU`, rien n'est dessiné ni
//! consommé : le jeu normal est inchangé. Voir
//! `docs/progress/relais-menu-debug.md`.
//!
//! Activation : `REBORN_DEBUG_MENU=1` autorise le menu, `F1` l'ouvre ou le
//! ferme ; `REBORN_DEBUG_MENU=open` l'ouvre dès le lancement.
//!
//! Le panneau est découpé en **onglets** (Ressources, Gains, Temps,
//! Progression, Session) ; la ligne d'état sous les onglets montre l'horloge
//! de jeu (date UTC) et l'état des réglages actifs.
//!
//! L'horloge de jeu passe par `p6_clock::now_ms()`, qui lit [`clock`] ici :
//! gel, avance et accélération s'appliquent donc partout à la fois.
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
    /// Avance de l'horloge de jeu, en minutes.
    Advance,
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
        Field::Advance => (state.advance_ms / MINUTE).to_string(),
    }
}

/// Gain d'une récolte dont le multiplicateur est réglable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gain {
    Xp,
    Coins,
}

/// Onglet du panneau.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Resources = 0,
    Gains = 1,
    Time = 2,
    Progression = 3,
    Session = 4,
}

impl Tab {
    /// Ordre d'affichage et des touches `1`…`5`.
    pub const ALL: [Tab; 5] = [
        Tab::Resources,
        Tab::Gains,
        Tab::Time,
        Tab::Progression,
        Tab::Session,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Tab::Resources => "Ressources",
            Tab::Gains => "Gains",
            Tab::Time => "Temps",
            Tab::Progression => "Progression",
            Tab::Session => "Session",
        }
    }

    fn index(self) -> usize {
        Tab::ALL.iter().position(|tab| *tab == self).unwrap_or(0)
    }

    fn next(self) -> Tab {
        Tab::ALL[(self.index() + 1) % Tab::ALL.len()]
    }
}

/// Champs saisissables d'un onglet, dans l'ordre d'affichage : `Tab` passe de
/// l'un à l'autre pendant une saisie.
fn fields(tab: Tab) -> &'static [Field] {
    const RESOURCES: [Field; 3] = [Field::Coins, Field::Acorns, Field::Hearts];
    const GAINS: [Field; 2] = [Field::XpMult, Field::CoinMult];
    const TIME: [Field; 4] = [
        Field::Advance,
        Field::Div(Kind::Animal),
        Field::Div(Kind::Attraction),
        Field::Div(Kind::Decoration),
    ];
    const PROGRESSION: [Field; 1] = [Field::Level];
    match tab {
        Tab::Resources => &RESOURCES,
        Tab::Gains => &GAINS,
        Tab::Time => &TIME,
        Tab::Progression => &PROGRESSION,
        Tab::Session => &[],
    }
}

/// Pas des boutons − / +. Outils de test, jamais des valeurs de jeu.
const COINS_STEP: i64 = 1_000;
const ACORNS_STEP: i64 = 10;
const HEART_STEP: i64 = 1;
/// Gains (XP, pièces de récolte) : multiplicateurs proposés.
const GAIN_STEPS: [u32; 5] = [1, 2, 5, 10, 100];
/// Durées de production : diviseurs proposés (÷10 = ×0,1).
const TIME_STEPS: [u32; 4] = [1, 2, 10, 100];
/// Vitesses de l'horloge de jeu : nombre × proposé par le panneau.
const SPEED_STEPS: [u32; 4] = [1, 2, 10, 60];
/// Avances d'horloge proposées par les boutons (millisecondes).
const ADVANCE_STEPS: [(&str, i64); 4] = [
    ("+1 min", 60_000),
    ("+10 min", 600_000),
    ("+1 h", 3_600_000),
    ("+24 h", 86_400_000),
];
/// Bornes d'une avance saisie au clavier, en minutes.
const MAX_ADVANCE_MINUTES: i64 = 525_600;
const MINUTE: i64 = 60_000;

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
    /// Onglet affiché.
    pub tab: Tab,
    /// Multiplicateur de l'écoulement de l'horloge de jeu (×1 = temps réel).
    pub speed: u32,
    /// Instant **virtuel** du gel : tant qu'il est posé, l'horloge de jeu ne
    /// bouge plus que par les avances.
    pub frozen: Option<u64>,
    /// Total des avances manuelles, pour l'affichage seulement.
    pub advance_ms: i64,
    /// Point d'ancrage `(instant réel, instant virtuel)` du dernier changement
    /// de régime (vitesse, gel, avance). Vide : l'horloge suit le temps réel.
    anchor: Option<(u64, u64)>,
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
            tab: Tab::Resources,
            speed: 1,
            frozen: None,
            advance_ms: 0,
            anchor: None,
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

    // -- Horloge de jeu ---------------------------------------------------
    // L'horloge virtuelle suit le temps réel multiplié par `speed`, à partir
    // du dernier ancrage. Gelée, elle vaut l'instant du gel, que les avances
    // déplacent. Le temps ne recule jamais.

    /// Instant de jeu correspondant à l'instant réel `real`.
    fn clock(&self, real: u64) -> u64 {
        if let Some(frozen) = self.frozen {
            return frozen;
        }
        match self.anchor {
            Some((a_real, a_virt)) => a_virt.saturating_add(
                real.saturating_sub(a_real)
                    .saturating_mul(u64::from(self.speed)),
            ),
            None => real,
        }
    }

    /// Ré-ancrage à `real` sans saut de l'horloge de jeu.
    fn rebase(&mut self, real: u64) -> u64 {
        let value = self.clock(real);
        self.anchor = Some((real, value));
        value
    }

    fn freeze(&mut self, real: u64) {
        let value = self.clock(real);
        self.anchor.get_or_insert((real, value));
        self.frozen = Some(value);
    }

    fn unfreeze(&mut self, real: u64) {
        if let Some(value) = self.frozen.take() {
            self.anchor = Some((real, value));
        }
    }

    fn set_speed(&mut self, real: u64, mult: u32) {
        self.rebase(real);
        self.speed = mult.max(1);
    }

    fn advance(&mut self, real: u64, ms: i64) {
        if ms <= 0 {
            return;
        }
        let shifted = self.clock(real).saturating_add(ms as u64);
        self.advance_ms = self.advance_ms.saturating_add(ms);
        match &mut self.frozen {
            Some(frozen) => *frozen = shifted,
            None => self.anchor = Some((real, shifted)),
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
    /// Vrai quand le panneau a traité `Échap` à cette image : le client ne
    /// doit pas quitter.
    static TOOK_ESCAPE: Cell<bool> = const { Cell::new(false) };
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

// ---------------------------------------------------------------------------
// Horloge de jeu : gel, avance, accélération.
//
// `p6_clock::now_ms()` (équivalent de `00825060`) appelle [`clock`] : un seul
// point d'entrée, donc productions, œufs, quêtes et badges suivent ensemble.
// Les animations lisent `get_time()` de macroquad et ne sont pas touchées.

/// Heure murale en millisecondes epoch, la même source que `00825060`.
fn real_now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Instant de jeu pour l'instant réel `real`. Pure : c'est ce que les tests
/// vérifient sans attendre.
pub fn game_time(real: u64) -> u64 {
    with(|s| s.clock(real))
}

/// Horloge de jeu courante : ce que `p6_clock::now_ms` rend au jeu.
pub fn clock() -> u64 {
    game_time(real_now_ms())
}

/// Fige l'horloge de jeu (le rendu et les entrées continuent).
pub fn freeze_at(real: u64) {
    with(|s| s.freeze(real));
}

/// Rend l'horloge de jeu au temps réel, sans saut.
pub fn unfreeze_at(real: u64) {
    with(|s| s.unfreeze(real));
}

/// Pose le multiplicateur d'écoulement de l'horloge de jeu (×1 = temps réel).
pub fn set_speed_at(real: u64, mult: u32) {
    with(|s| s.set_speed(real, mult));
}

/// Avance l'horloge de jeu de `ms` millisecondes.
pub fn advance_at(real: u64, ms: i64) {
    with(|s| s.advance(real, ms));
}

/// Vrai quand le panneau a traité `Échap` à cette image (annulation de saisie
/// ou fermeture du panneau) : le client ne quitte pas.
pub fn took_escape() -> bool {
    TOOK_ESCAPE.with(|flag| flag.replace(false))
}

/// Réglage direct d'un champ de l'état, pour les tests d'un autre module
/// que celui du panneau : le multiplicateur doit être lu au point de calcul.
#[cfg(test)]
pub fn force(f: impl FnOnce(&mut State)) {
    with(f);
}

/// Remet tous les réglages de session à zéro (aucun effet sur le jeu lui-même).
/// L'horloge de jeu revient au temps réel.
pub fn reset() {
    with(|s| {
        let open = s.open;
        let shots = s.shots;
        let started = s.started;
        let tab = s.tab;
        *s = State {
            open,
            shots,
            started,
            tab,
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
    /// Affiche un onglet.
    Show(Tab),
    /// `true` gèle l'horloge de jeu, `false` la rend au temps réel.
    Freeze(bool),
    /// Multiplicateur d'écoulement de l'horloge de jeu.
    Speed(u32),
    /// Avance de l'horloge de jeu, en millisecondes.
    Advance(i64),
}

#[derive(Clone, Copy)]
struct Hit {
    rect: Rect,
    action: Action,
}

/// Espace de référence du HUD (960 × 640), comme les panneaux du jeu.
const X: f32 = 16.;
const Y: f32 = 74.;
const W: f32 = 600.;
/// Largeur maximale du panneau, dans l'espace de référence du HUD (960 × 640).
const MAX_W: f32 = 900.;
/// Largeur forfaitaire d'un caractère de la ligne d'état, pour que la plaque
/// reste plus large que le texte rendu (la mesure de la police sous-estime
/// les chiffres).
const STATUS_CHAR: f32 = 11.;
/// Marge sur la largeur mesurée d'un libellé de bouton ou d'onglet.
const LABEL_FIT: f32 = 1.12;
const ROW: f32 = 30.;
const PAD: f32 = 12.;
/// Hauteur réservée au titre au-dessus de la barre d'onglets.
const TITLE: f32 = 26.;
/// Ordonnée de la barre d'onglets, sous le titre du panneau.
const TABS_Y: f32 = Y + TITLE + 8.;
/// Décalage de la colonne des boutons depuis le bord gauche du panneau.
const COLUMN: f32 = 300.;
const BUTTON_H: f32 = 24.;
/// Colonne et largeur des champs de saisie.
const FIELD_X: f32 = X + 216.;
/// Colonne de départ d'une ligne sans champ (boutons seuls).
const FREE_X: f32 = X + 196.;
const FIELD_W: f32 = 74.;
const BUTTON_PAD: f32 = 8.;
const BUTTON_GAP: f32 = 5.;
/// Longueur maximale d'une valeur saisie, et niveau le plus haut du panneau.
const MAX_DIGITS: usize = 9;
const MAX_LEVEL: u32 = 99;
/// Touches `1`…`5` qui choisissent l'onglet.
const TAB_KEYS: [KeyCode; 5] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
];

/// Un bouton du panneau, dans l'espace de référence.
pub struct Button {
    pub label: String,
    pub rect: Rect,
}

/// Bouton de la barre d'onglets : libellé, rectangle et onglet affiché.
pub struct TabButton {
    pub label: String,
    pub rect: Rect,
    pub active: bool,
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
    pub tabs: Vec<TabButton>,
    /// Ligne d'état : horloge de jeu et réglages actifs, et sa hauteur.
    pub status: String,
    pub status_y: f32,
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
    // La mesure de la police sous-estime les chiffres d'environ 10 % : le
    // bouton prend une marge pour que son libellé reste dans la plaque.
    let width = measure(label) * LABEL_FIT + BUTTON_PAD * 2.;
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

/// Date et heure UTC lisibles pour un instant en millisecondes epoch.
/// Conversion calendaire (jours → date grégorienne), sans table ni valeur de
/// jeu : c'est un affichage du panneau.
fn date_text(ms: u64) -> String {
    let secs = ms / 1_000;
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe as i64 + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        rest / 3_600,
        (rest % 3_600) / 60
    )
}

/// Durée lisible en jours, heures et minutes (« 1 h 20 min »).
fn span_text(ms: i64) -> String {
    let minutes = ms / MINUTE;
    let days = minutes / 1_440;
    let hours = (minutes % 1_440) / 60;
    let mins = minutes % 60;
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days} j"));
    }
    if hours > 0 {
        parts.push(format!("{hours} h"));
    }
    if mins > 0 || parts.is_empty() {
        parts.push(format!("{mins} min"));
    }
    parts.join(" ")
}

/// Ligne d'état du panneau : horloge de jeu et réglages actifs.
fn status_text(state: &State, real: u64) -> String {
    let mut parts = vec![
        format!("Horloge {}", date_text(state.clock(real))),
        if state.frozen.is_some() {
            "gelé".to_owned()
        } else {
            "en marche".to_owned()
        },
        format!("x{}", state.speed),
    ];
    if state.advance_ms > 0 {
        parts.push(format!("+{}", span_text(state.advance_ms)));
    }
    parts.join(" | ")
}

/// Mise en page, sans fenêtre ni variable d'environnement : c'est elle que
/// les tests vérifient.
fn lay(view: &View, state: &State, real: u64, measure: &dyn Fn(&str) -> f32) -> (Layout, Vec<Hit>) {
    let mut rows: Vec<Row> = Vec::new();
    let mut hits: Vec<Hit> = Vec::new();
    let mut tabs: Vec<TabButton> = Vec::new();
    let editing = state.edit.as_ref().map(|(field, _)| *field);
    // Texte d'un champ : la saisie en cours, sinon la valeur courante.
    let text = |field: Field| match &state.edit {
        Some((edited, buffer)) if *edited == field => buffer.clone(),
        _ => field_text(field, view, state),
    };
    // Barre d'onglets, sous le titre.
    let mut x = X + PAD;
    for tab in Tab::ALL {
        let label = tab.title();
        let width = measure(label) * LABEL_FIT + BUTTON_PAD * 2.;
        let rect = Rect::new(x, TABS_Y, width, BUTTON_H);
        tabs.push(TabButton {
            label: label.to_owned(),
            rect,
            active: tab == state.tab,
        });
        hits.push(Hit {
            rect,
            action: Action::Show(tab),
        });
        x += width + BUTTON_GAP;
    }
    // Les lignes commencent sous la barre d'onglets et la ligne d'état.
    let mut y = TABS_Y + ROW * 2.;
    match state.tab {
        // Solde du porte-monnaie : champ de la valeur voulue, puis − / + / 0.
        Tab::Resources => {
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
        }
        // Multiplicateurs de gains : XP et pièces de récolte.
        Tab::Gains => {
            for (field, gain, label) in [
                (Field::XpMult, Gain::Xp, "XP gagnée x"),
                (Field::CoinMult, Gain::Coins, "Pièces récoltées x"),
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
        }
        // Horloge de jeu : gel, vitesse, avances, puis diviseurs de durée.
        Tab::Time => {
            let frozen = state.frozen.is_some();
            push_row(
                &mut rows,
                format!("Gel : {}", if frozen { "gelé" } else { "en marche" }),
                y,
            );
            let row = rows.last_mut().expect("ligne ajoutée");
            let mut x = X + COLUMN;
            push_button(
                row,
                &mut hits,
                &mut x,
                if frozen { "Dégeler" } else { "Geler" },
                Action::Freeze(!frozen),
                measure,
            );
            y += ROW;

            push_row(&mut rows, format!("Vitesse : x{}", state.speed), y);
            let row = rows.last_mut().expect("ligne ajoutée");
            let mut x = X + COLUMN;
            for mult in SPEED_STEPS {
                push_button(
                    row,
                    &mut hits,
                    &mut x,
                    &format!("x{mult}"),
                    Action::Speed(mult),
                    measure,
                );
            }
            y += ROW;

            push_row(&mut rows, "Avance".to_owned(), y);
            let row = rows.last_mut().expect("ligne ajoutée");
            let mut x = FREE_X;
            for (label, ms) in ADVANCE_STEPS {
                push_button(row, &mut hits, &mut x, label, Action::Advance(ms), measure);
            }
            y += ROW;

            push_row(&mut rows, "Avance (minutes)".to_owned(), y);
            let row = rows.last_mut().expect("ligne ajoutée");
            push_field(
                row,
                &mut hits,
                Field::Advance,
                text(Field::Advance),
                editing == Some(Field::Advance),
            );
            y += ROW;

            for (kind, label) in [
                (Kind::Animal, "Durée animaux /"),
                (Kind::Attraction, "Durée attractions /"),
                (Kind::Decoration, "Durée décors /"),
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
        }
        // Niveau et tutoriel.
        Tab::Progression => {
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
        }
        // Actions générales de la session.
        Tab::Session => {
            push_row(&mut rows, String::new(), y);
            let row = rows.last_mut().expect("ligne ajoutée");
            let mut x = FREE_X;
            push_button(row, &mut hits, &mut x, "capture", Action::Shot, measure);
            push_button(
                row,
                &mut hits,
                &mut x,
                "réinitialiser",
                Action::Zero,
                measure,
            );
            y += ROW;
            push_row(
                &mut rows,
                "Réglages de session : rien n'est écrit sur disque.".to_owned(),
                y,
            );
            y += ROW;
        }
    }
    let height = y - Y + PAD;
    let status = status_text(state, real);
    // La ligne d'état peut être longue (date, gel, vitesse, avance) : la
    // plaque s'élargit pour la contenir, sans dépasser l'espace de référence.
    let width = W
        .max(measure(&status).max(status.chars().count() as f32 * STATUS_CHAR) + 2. * PAD + 14.)
        .min(MAX_W);
    (
        Layout {
            rect: Rect::new(X, Y, width, height),
            title: "MENU DEBUG - outil de développement (F1)".to_owned(),
            tabs,
            status,
            status_y: TABS_Y + ROW,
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
    TOOK_ESCAPE.with(|flag| flag.set(false));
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
    hotkeys();
    keys(view);
    // L'état a pu changer (onglet, saisie) : on relit avant de mettre en page.
    let state = with(|s| s.clone());
    let (layout, hits) = lay(view, &state, real_now_ms(), measure);
    PANEL.with(|panel| panel.set(layout.rect));
    HITS.with(|store| store.replace(hits));
    Some(layout)
}

/// Raccourcis du panneau : `1`…`5` choisissent l'onglet, `Tab` passe au
/// suivant, `Échap` ferme. Pendant une saisie, le clavier appartient au champ.
fn hotkeys() {
    if with(|s| s.edit.is_some()) {
        return;
    }
    for (index, key) in TAB_KEYS.iter().enumerate() {
        if is_key_pressed(*key) {
            let tab = Tab::ALL[index];
            with(|s| s.tab = tab);
            note(format_args!("onglet {}", tab.title()));
        }
    }
    if is_key_pressed(KeyCode::Tab) {
        let next = with(|s| {
            let next = s.tab.next();
            s.tab = next;
            next
        });
        note(format_args!("onglet {}", next.title()));
    }
    if is_key_pressed(KeyCode::Escape) {
        with(|s| {
            s.open = false;
            s.edit = None;
        });
        TOOK_ESCAPE.with(|flag| flag.set(true));
        note(format_args!("panneau fermé"));
    }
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
            open_field(field, &view);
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
            note(format_args!("{gain:?} x{value}"));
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
            note(format_args!("{kind:?} /{value}"));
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
        Action::Show(tab) => {
            with(|s| s.tab = tab);
            note(format_args!("onglet {}", tab.title()));
            Click::Consumed
        }
        Action::Freeze(freeze) => {
            if freeze {
                freeze_at(real_now_ms());
            } else {
                unfreeze_at(real_now_ms());
            }
            note(format_args!(
                "horloge de jeu : {}",
                if freeze { "gelée" } else { "en marche" }
            ));
            Click::Consumed
        }
        Action::Speed(mult) => {
            set_speed_at(real_now_ms(), mult);
            note(format_args!("horloge de jeu x{mult}"));
            Click::Consumed
        }
        Action::Advance(ms) => {
            advance_at(real_now_ms(), ms);
            note(format_args!("horloge de jeu avancée de {}", span_text(ms)));
            Click::Consumed
        }
    }
}

/// Ouvre la saisie d'un champ, amorcée avec sa valeur courante.
fn open_field(field: Field, view: &View) {
    with(|s| {
        let text = field_text(field, view, s);
        s.edit = Some((field, text));
        s.fresh = true;
    });
}

/// Clavier du panneau : chiffres dans le champ en cours, `Entrée` valide,
/// `Échap` annule, `Retour arrière` efface, `Tab` valide et passe au champ
/// suivant. Sans champ ouvert, rien n'est lu (la file de caractères reste au
/// jeu).
fn keys(view: &View) {
    let Some((field, mut text)) = with(|s| s.edit.clone()) else {
        return;
    };
    if is_key_pressed(KeyCode::Escape) {
        with(|s| {
            s.edit = None;
            s.fresh = false;
        });
        TOOK_ESCAPE.with(|flag| flag.set(true));
        note(format_args!("saisie annulée"));
        return;
    }
    if is_key_pressed(KeyCode::Tab) {
        // Valide la valeur puis ouvre le champ suivant de l'onglet.
        commit(field, &text, view);
        let next = with(|s| {
            let tab = s.tab;
            let order = fields(tab);
            let at = order.iter().position(|f| *f == field)?;
            order.get((at + 1) % order.len()).copied()
        });
        if let Some(next) = next {
            open_field(next, view);
        }
        return;
    }
    let mut changed = false;
    if is_key_pressed(KeyCode::Backspace) {
        text.pop();
        changed = true;
        with(|s| s.fresh = false);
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
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
        commit(field, &text, view);
        return;
    }
    if changed {
        with(|s| s.edit = Some((field, text)));
    }
}

/// Valide le texte d'un champ : applique l'effet et referme la saisie.
fn commit(field: Field, text: &str, view: &View) {
    let effect = parse(field, text, view);
    with(|s| {
        s.edit = None;
        s.fresh = false;
    });
    if let Some(command) = run(effect) {
        QUEUED.with(|queued| queued.set(Some(command)));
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
    /// Avance de l'horloge de jeu, en millisecondes.
    Advance(i64),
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
        Field::Advance => Effect::Advance(value.clamp(0, MAX_ADVANCE_MINUTES) * MINUTE),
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
            note(format_args!("{gain:?} x{value}"));
            None
        }
        Effect::Div(kind, value) => {
            with(|s| *s.div_mut(kind) = value);
            note(format_args!("{kind:?} /{value}"));
            None
        }
        Effect::Level(level) => Some(Command::SetLevel(level)),
        Effect::Advance(ms) => {
            if ms <= 0 {
                note(format_args!("avance nulle : horloge inchangée"));
                return None;
            }
            advance_at(real_now_ms(), ms);
            note(format_args!("horloge de jeu avancée de {}", span_text(ms)));
            None
        }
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

    /// Largeur d'un texte pour la mise en page des tests : proportionnelle à
    /// sa longueur, comme la police du jeu.
    fn measure(text: &str) -> f32 {
        text.len() as f32 * 8.
    }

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

    fn view() -> View {
        View {
            coins: 1_500,
            acorns: 22,
            hearts: 0,
            level: 2,
            xp: 7,
            threshold: 15,
            stage: "Terminé",
        }
    }

    fn center(rect: Rect) -> Vec2 {
        vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5)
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
        // Horloge de jeu : temps réel, sans gel ni avance.
        assert_eq!(game_time(1_000), 1_000);
        assert_eq!(game_time(5_000), 5_000);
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
        // Vitesses proposées par l'onglet Temps : x1 x2 x10 x60.
        assert_eq!(SPEED_STEPS, [1, 2, 10, 60]);
    }

    #[test]
    fn reset_keeps_the_panel_state() {
        set(|s| {
            s.open = true;
            s.shots = 3;
            s.coins = 10;
            s.xp_mult = 10;
            s.tab = Tab::Time;
        });
        reset();
        with(|s| {
            assert!(s.open);
            assert_eq!(s.shots, 3);
            assert_eq!(s.coins, 0);
            assert_eq!(s.xp_mult, 1);
            assert_eq!(s.tab, Tab::Time, "l'onglet affiché reste le même");
        });
    }

    // -- Horloge de jeu ---------------------------------------------------

    /// Gel : l'horloge rend l'instant du gel, plus les avances manuelles,
    /// même quand le temps réel continue.
    #[test]
    fn frozen_clock_returns_the_frozen_instant_plus_advances() {
        set(|_| {});
        freeze_at(20_000);
        assert_eq!(game_time(20_000), 20_000);
        assert_eq!(game_time(90_000), 20_000, "le temps réel ne bouge plus");
        advance_at(90_000, 60_000);
        assert_eq!(game_time(90_000), 80_000);
        assert_eq!(game_time(500_000), 80_000, "toujours figé après avance");
        // Dégelé : le temps réel repart de l'instant atteint, sans saut.
        unfreeze_at(500_000);
        assert_eq!(game_time(500_000), 80_000);
        assert_eq!(game_time(501_000), 81_000);
    }

    /// ×10 : une seconde réelle vaut dix secondes de jeu.
    #[test]
    fn accelerated_clock_runs_ten_times_faster() {
        set(|_| {});
        set_speed_at(0, 10);
        assert_eq!(game_time(0), 0);
        assert_eq!(game_time(1_000), 10_000);
        // Changer de vitesse ré-ancre sans saut : rien n'est perdu.
        assert_eq!(game_time(2_000), 20_000);
        set_speed_at(2_000, 1);
        assert_eq!(game_time(2_000), 20_000);
        assert_eq!(game_time(3_000), 21_000);
    }

    /// Avance sans gel : l'horloge saute de la durée demandée puis repart au
    /// rythme courant (×1 ici).
    #[test]
    fn an_advance_shifts_the_clock_and_keeps_running() {
        set(|_| {});
        advance_at(1_000, 3_600_000);
        assert_eq!(game_time(1_000), 3_601_000);
        assert_eq!(game_time(2_000), 3_602_000);
        with(|s| assert_eq!(s.advance_ms, 3_600_000));
    }

    /// `[réinitialiser]` remet le gel, l'accélération et les avances à zéro :
    /// l'horloge de jeu revient au temps réel.
    #[test]
    fn reset_clears_freeze_speed_and_advances() {
        set(|s| {
            s.open = true;
        });
        freeze_at(10_000);
        set_speed_at(10_000, 60);
        advance_at(10_000, 600_000);
        assert_eq!(game_time(10_000), 610_000);
        reset();
        assert_eq!(game_time(10_000), 10_000);
        with(|s| {
            assert!(s.open, "le panneau reste ouvert");
            assert_eq!(s.frozen, None);
            assert_eq!(s.speed, 1);
            assert_eq!(s.advance_ms, 0);
        });
    }

    #[test]
    fn the_clock_state_reads_as_a_date_and_a_setting() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Time;
        });
        freeze_at(0);
        advance_at(0, 3_600_000);
        let (layout, _) = lay(&view(), &with(|s| s.clone()), 0, &measure);
        assert!(
            layout.status.contains("1970-01-01 01:00 UTC"),
            "{}",
            layout.status
        );
        assert!(layout.status.contains("gelé"), "{}", layout.status);
        assert!(layout.status.contains("x1"), "{}", layout.status);
        assert!(layout.status.contains("+1 h"), "{}", layout.status);
        assert_eq!(date_text(0), "1970-01-01 00:00 UTC");
        assert_eq!(span_text(3_600_000), "1 h");
        assert_eq!(span_text(90_000), "1 min");
    }

    // -- Panneau ----------------------------------------------------------

    /// Chaque onglet a sa table de lignes, toutes dans le panneau et dans
    /// l'espace de référence 960 × 640 du HUD.
    #[test]
    fn every_tab_keeps_its_rows_inside_the_panel() {
        for tab in Tab::ALL {
            set(|s| {
                s.open = true;
                s.tab = tab;
            });
            let (layout, hits) = lay(&view(), &with(|s| s.clone()), 0, &measure);
            assert_eq!(layout.tabs.len(), 5, "cinq onglets");
            assert_eq!(
                layout.tabs.iter().filter(|t| t.active).count(),
                1,
                "un seul onglet actif"
            );
            assert!(
                layout.rect.bottom() <= 640.,
                "onglet {} : panneau trop haut ({})",
                tab.title(),
                layout.rect.bottom()
            );
            assert!(
                layout.rect.right() <= 960.,
                "onglet {} : panneau trop large",
                tab.title()
            );
            let fields = layout.rows.iter().filter(|r| r.field.is_some()).count();
            assert_eq!(
                hits.len(),
                layout.tabs.len()
                    + fields
                    + layout.rows.iter().map(|r| r.buttons.len()).sum::<usize>(),
                "chaque bouton et chaque champ a son rectangle de clic ({})",
                tab.title()
            );
            for hit in &hits {
                assert!(
                    layout.rect.contains(vec2(hit.rect.x, hit.rect.y))
                        && layout
                            .rect
                            .contains(vec2(hit.rect.x + hit.rect.w, hit.rect.y + hit.rect.h)),
                    "contrôle hors du panneau dans {} : {:?}",
                    tab.title(),
                    hit.rect
                );
            }
            for row in &layout.rows {
                assert!(row.y > layout.rect.y && row.y < layout.rect.bottom());
            }
        }
    }

    /// Les lignes de chaque onglet sont celles attendues, dans l'ordre, avec
    /// la valeur courante du jeu dans les champs.
    #[test]
    fn each_tab_shows_its_own_settings() {
        let labels = |tab: Tab| -> Vec<String> {
            set(|s| {
                s.open = true;
                s.tab = tab;
            });
            lay(&view(), &with(|s| s.clone()), 0, &measure)
                .0
                .rows
                .iter()
                .map(|r| r.label.clone())
                .collect()
        };
        assert_eq!(labels(Tab::Resources), ["Pièces", "Glands", "Coeurs"]);
        assert_eq!(labels(Tab::Gains), ["XP gagnée x", "Pièces récoltées x"]);
        let time = labels(Tab::Time);
        assert_eq!(time[0], "Gel : en marche");
        assert_eq!(time[1], "Vitesse : x1");
        assert_eq!(time[2], "Avance");
        assert_eq!(time[3], "Avance (minutes)");
        assert_eq!(
            &time[4..],
            ["Durée animaux /", "Durée attractions /", "Durée décors /"]
        );
        let progression = labels(Tab::Progression);
        assert_eq!(progression[0], "Niveau 2 (XP 7/15)");
        assert_eq!(progression[1], "Tutoriel : Terminé");

        // Valeur courante dans le champ de saisie.
        set(|s| {
            s.open = true;
            s.tab = Tab::Resources;
        });
        let (layout, _) = lay(&view(), &with(|s| s.clone()), 0, &measure);
        assert_eq!(
            layout.rows[0].field.as_ref().map(|f| f.text.as_str()),
            Some("1500")
        );
    }

    /// Un onglet se choisit au clic, un champ s'ouvre au clic, et le panneau
    /// garde le clic.
    #[test]
    fn tabs_and_fields_answer_the_click() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Resources;
        });
        let (layout, hits) = lay(&view(), &with(|s| s.clone()), 0, &measure);
        PANEL.with(|panel| panel.set(layout.rect));
        HITS.with(|store| store.replace(hits));
        LAST.with(|last| last.set(Some(view())));
        // Les cinq onglets sont cliquables et changent l'onglet affiché.
        for (index, tab) in Tab::ALL.iter().enumerate() {
            let point = center(layout.tabs[index].rect);
            assert!(retains_panel(point));
            assert!(matches!(press_panel(point), Click::Consumed));
            with(|s| assert_eq!(s.tab, *tab));
        }
        // Un clic sur un champ ouvre sa saisie avec la valeur courante.
        with(|s| s.tab = Tab::Resources);
        let (layout, hits) = lay(&view(), &with(|s| s.clone()), 0, &measure);
        PANEL.with(|panel| panel.set(layout.rect));
        HITS.with(|store| store.replace(hits));
        LAST.with(|last| last.set(Some(view())));
        let field = layout.rows[0].field.as_ref().expect("champ des pièces");
        assert!(matches!(press_panel(center(field.rect)), Click::Consumed));
        with(|s| {
            assert_eq!(s.edit.as_ref().map(|(f, _)| *f), Some(Field::Coins));
            assert_eq!(s.edit.as_ref().map(|(_, t)| t.as_str()), Some("1500"));
        });
    }

    /// Fermé, le panneau ne vole aucun clic : ni sur un onglet, ni sur un
    /// champ, ni ailleurs.
    #[test]
    fn a_closed_panel_lets_every_click_through() {
        set(|s| s.open = false);
        PANEL.with(|panel| panel.set(Rect::new(0., 0., 0., 0.)));
        HITS.with(|hits| hits.borrow_mut().clear());
        assert!(!retains_panel(vec2(100., 100.)));
        assert!(matches!(press_panel(vec2(100., 100.)), Click::Pass));
        assert_eq!(grants(), [0, 0, 0]);
        // Fermé, la mise en page n'existe pas : aucun rectangle n'est retenu.
        assert!(!retains(vec2(300., 120.)));
        assert!(matches!(press(vec2(300., 120.)), Click::Pass));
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

    /// Les boutons de l'onglet Temps agissent sur l'horloge de jeu.
    #[test]
    fn the_time_tab_buttons_move_freeze_and_speed_the_clock() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Time;
        });
        let (layout, hits) = lay(&view(), &with(|s| s.clone()), 0, &measure);
        PANEL.with(|panel| panel.set(layout.rect));
        HITS.with(|store| store.replace(hits));
        let button = |layout: &Layout, label: &str| {
            layout
                .rows
                .iter()
                .flat_map(|row| row.buttons.iter())
                .find(|b| b.label == label)
                .unwrap_or_else(|| panic!("bouton {label} absent"))
                .rect
        };
        // Geler, puis avancer de 24 h : l'horloge de jeu rend la valeur gelée.
        assert!(matches!(
            press_panel(center(button(&layout, "Geler"))),
            Click::Consumed
        ));
        let frozen = with(|s| s.frozen.expect("horloge gelée"));
        assert!(matches!(
            press_panel(center(button(&layout, "+24 h"))),
            Click::Consumed
        ));
        assert_eq!(game_time(u64::MAX), frozen + 86_400_000);
        // x60 : le multiplicateur est posé tel quel.
        assert!(matches!(
            press_panel(center(button(&layout, "x60"))),
            Click::Consumed
        ));
        with(|s| assert_eq!(s.speed, 60));
        // Dégeler rend l'horloge au temps réel, depuis l'instant atteint.
        let (layout, hits) = lay(&view(), &with(|s| s.clone()), 0, &measure);
        PANEL.with(|panel| panel.set(layout.rect));
        HITS.with(|store| store.replace(hits));
        assert!(matches!(
            press_panel(center(button(&layout, "Dégeler"))),
            Click::Consumed
        ));
        with(|s| assert_eq!(s.frozen, None));
        reset();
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
        // Le champ « Avance (minutes) » se lit en minutes.
        assert_eq!(
            parse(Field::Advance, "90", &view),
            Effect::Advance(5_400_000)
        );
        assert_eq!(parse(Field::Advance, "0", &view), Effect::Advance(0));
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
        // Une avance nulle ne touche à rien.
        assert_eq!(run(Effect::Advance(0)), None);
        with(|s| assert_eq!(s.advance_ms, 0));
        assert_eq!(
            run(Effect::Level(12)),
            Some(Command::SetLevel(12)),
            "le niveau passe par le jeu"
        );
    }

    /// Le champ amorcé se remplit comme prévu : premier chiffre remplace.
    #[test]
    fn a_field_starts_from_the_current_value_and_keeps_digits() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Gains;
            s.xp_mult = 10;
        });
        let (layout, hits) = lay(&view(), &with(|s| s.clone()), 0, &measure);
        PANEL.with(|panel| panel.set(layout.rect));
        HITS.with(|store| store.replace(hits));
        let field = layout.rows[0].field.as_ref().expect("champ de l'XP");
        assert_eq!(field.text, "10");
        assert!(matches!(press_panel(center(field.rect)), Click::Consumed));
        with(|s| {
            assert_eq!(s.edit.as_ref().map(|(f, _)| *f), Some(Field::XpMult));
            assert!(s.fresh, "le premier chiffre remplace la valeur");
        });
        // Tab valide puis ouvre le champ suivant du même onglet.
        commit(Field::XpMult, "5", &view());
        assert_eq!(xp_gain(1), 5);
        with(|s| assert!(s.edit.is_none()));
    }

    /// `Tab` parcourt les champs de l'onglet, dans l'ordre d'affichage.
    #[test]
    fn tab_walks_the_fields_of_the_tab() {
        for tab in Tab::ALL {
            let order = fields(tab);
            for (index, field) in order.iter().enumerate() {
                let next = order[(index + 1) % order.len()];
                assert_eq!(
                    tab_fields_next(tab, *field),
                    Some(next),
                    "{} : {:?}",
                    tab.title(),
                    field
                );
            }
        }
        // L'onglet Session n'a aucun champ : Tab n'y ouvre rien.
        assert_eq!(fields(Tab::Session).len(), 0);
    }

    /// Le champ suivant d'un onglet, comme le fait `Tab` pendant une saisie.
    fn tab_fields_next(tab: Tab, field: Field) -> Option<Field> {
        let order = fields(tab);
        let at = order.iter().position(|f| *f == field)?;
        order.get((at + 1) % order.len()).copied()
    }
}
