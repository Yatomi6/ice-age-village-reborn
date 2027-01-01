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
//! Le panneau est un **outil sombre** : barre de titre (nom, version, badges
//! des réglages actifs, aide, croix), barre d'onglets (onglet actif souligné,
//! badge, compteur), ligne d'état (horloge de jeu), grille de lignes (libellé
//! à gauche, valeur ou champ aligné, unité, contrôles à droite) et pied d'aide
//! contextuelle. Le clavier navigue de ligne en ligne (`Haut`/`Bas`), ajuste la
//! valeur (`Gauche`/`Droite`), saisit (`Entrée`) ; la molette change d'onglet.
//!
//! L'horloge de jeu passe par `p6_clock::now_ms()`, qui lit [`clock`] ici :
//! gel, avance et accélération s'appliquent donc partout à la fois.
use macroquad::prelude::*;
use std::cell::{Cell, RefCell};
use std::env;
use std::sync::OnceLock;

/// Variable d'environnement qui autorise le menu (fermé par défaut).
pub const ENV: &str = "REBORN_DEBUG_MENU";

/// Version du client, suivie du SHA court quand `REBORN_BUILD_SHA` est posé à
/// la compilation. Affichée dans la barre de titre du panneau.
pub fn version_text() -> &'static str {
    static VALUE: OnceLock<String> = OnceLock::new();
    VALUE.get_or_init(|| {
        let base = concat!("v", env!("CARGO_PKG_VERSION"));
        match option_env!("REBORN_BUILD_SHA") {
            Some(sha) if !sha.is_empty() => format!("{base} {}", &sha[..sha.len().min(7)]),
            _ => base.to_owned(),
        }
    })
}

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

/// Nombre d'onglets du panneau.
pub const TAB_COUNT: usize = 5;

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
    pub const ALL: [Tab; TAB_COUNT] = [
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

    fn previous(self) -> Tab {
        Tab::ALL[(self.index() + Tab::ALL.len() - 1) % Tab::ALL.len()]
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
/// Bornes d'un multiplicateur ou d'un diviseur saisi au clavier.
const SETTING_MAX: i64 = 10_000;

/// Préréglage de session : n'utilise que les réglages existants du panneau.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    /// Niveau 10, 50 000 pièces, 1 000 glands.
    FreePlay,
    /// Horloge de jeu à ×10.
    FastTime,
    /// Tous les réglages de session à zéro, horloge comprise.
    ResetAll,
}

impl Preset {
    pub fn title(self) -> &'static str {
        match self {
            Preset::FreePlay => "Profil jeu libre",
            Preset::FastTime => "Temps x10",
            Preset::ResetAll => "Tout remettre à zéro",
        }
    }
}

/// Niveau et soldes visés par le préréglage « Profil jeu libre ».
const FREE_LEVEL: u32 = 10;
const FREE_COINS: i64 = 50_000;
const FREE_ACORNS: i64 = 1_000;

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
    /// Ligne sélectionnée par onglet (navigation clavier), gardée en session.
    selected: [usize; TAB_COUNT],
    /// Aide-mémoire affiché (touche `?` ou bouton).
    help: bool,
    /// Décalage du panneau, en unités de référence (glisser la barre de titre).
    offset: (f32, f32),
    /// Appui maintenu : action répétée et instant du prochain rappel (ms).
    repeat: Option<(Action, u64)>,
    /// Bouton actuellement appuyé (état `appuyé`).
    pressed: Option<Action>,
    /// Glissement en cours : décalage et pointeur au départ.
    drag: Option<(f32, f32, f32, f32)>,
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
            selected: [0; TAB_COUNT],
            help: false,
            offset: (0., 0.),
            repeat: None,
            pressed: None,
            drag: None,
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
    fn grant(&self, resource: Resource) -> i64 {
        match resource {
            Resource::Coins => self.coins,
            Resource::Acorns => self.acorns,
            Resource::Hearts => self.hearts,
        }
    }
    fn mult_mut(&mut self, gain: Gain) -> &mut u32 {
        match gain {
            Gain::Xp => &mut self.xp_mult,
            Gain::Coins => &mut self.coin_mult,
        }
    }
    fn mult(&self, gain: Gain) -> u32 {
        match gain {
            Gain::Xp => self.xp_mult,
            Gain::Coins => self.coin_mult,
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

    /// Vrai quand aucun réglage de session ne s'écarte du défaut : le
    /// préréglage « Tout remettre à zéro » n'a alors rien à faire.
    fn at_defaults(&self) -> bool {
        self.coins == 0
            && self.acorns == 0
            && self.hearts == 0
            && self.xp_mult == 1
            && self.coin_mult == 1
            && self.animal_div == 1
            && self.attraction_div == 1
            && self.deco_div == 1
            && self.speed == 1
            && self.frozen.is_none()
            && self.advance_ms == 0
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
/// L'horloge de jeu revient au temps réel. La mémoire de session du panneau
/// (onglet, ligne sélectionnée, position, aide) est conservée.
pub fn reset() {
    with(|s| {
        let open = s.open;
        let shots = s.shots;
        let started = s.started;
        let tab = s.tab;
        let selected = s.selected;
        let help = s.help;
        let offset = s.offset;
        *s = State {
            open,
            shots,
            started,
            tab,
            selected,
            help,
            offset,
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

/// État visuel d'un bouton ou d'un onglet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Normal,
    Hover,
    Pressed,
    /// Option en cours (vitesse active, onglet affiché, réglage posé).
    Active,
    /// Contrôle sans effet possible ici (grisé, insensible au clic).
    Disabled,
}

/// Ce qu'un bouton du panneau déclenche.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Ouvre la saisie d'un champ (« indiquer la valeur que l'on veut »).
    Edit(Field),
    /// `zero` vrai remet la ressource à zéro.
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
    Preset(Preset),
    /// Sélectionne une ligne (navigation clavier et pied d'aide).
    Select(usize),
    /// Ouvre ou ferme l'aide-mémoire.
    Help,
    /// Ferme le panneau.
    Close,
    /// Glisse le panneau par sa barre de titre.
    Drag,
    /// Ramène le panneau à sa position d'origine.
    Recenter,
}

impl Action {
    /// Vrai quand l'action se répète tant que le bouton est maintenu.
    fn repeats(self) -> bool {
        matches!(
            self,
            Action::Grant(_, _, false)
                | Action::Mult(_, _)
                | Action::Div(_, _)
                | Action::Speed(_)
                | Action::Advance(_)
        )
    }
}

#[derive(Clone, Copy)]
struct Hit {
    rect: Rect,
    action: Action,
}

// -- Grille ---------------------------------------------------------------
//
// Espace de référence du HUD : 960 x 640 comme les panneaux du jeu, la
// largeur réelle dépend du rapport de la fenêtre (`bounds`).

const X: f32 = 16.;
const Y: f32 = 74.;
/// Largeur de base du panneau, et bornes (unités de référence).
const W: f32 = 800.;
const MIN_W: f32 = 560.;
const MAX_W: f32 = 900.;
const PAD: f32 = 14.;
const TITLE_H: f32 = 34.;
const TABS_H: f32 = 30.;
const STATUS_H: f32 = 26.;
const ROW_H: f32 = 34.;
const SECTION_H: f32 = 26.;
const BUTTON_H: f32 = 22.;
const BUTTON_PAD: f32 = 6.;
const BUTTON_GAP: f32 = 5.;
/// Marge sur la largeur mesurée d'un libellé : la mesure de la police
/// sous-estime les chiffres d'environ 10 %.
const LABEL_FIT: f32 = 1.12;
/// Colonnes de la grille, depuis le bord gauche du panneau.
const COL_LABEL: f32 = 14.;
const COL_VALUE: f32 = 350.;
const COL_UNIT: f32 = 360.;
const COL_CTRL: f32 = 470.;
const FIELD_W: f32 = 110.;
const FIELD_PAD: f32 = 6.;
const BADGE_PAD: f32 = 8.;
const BADGE_GAP: f32 = 6.;
const BUTTON_W: f32 = 24.;
/// Échelle du texte du corps par rapport à la police de jeu ; le titre, la
/// version et le nom du panneau restent à 1.
pub const BODY: f32 = 0.8;
pub const TITLE_SCALE: f32 = 1.;
/// Hauteur d'une ligne de texte du corps, déduite de la police : c'est la
/// même pour tout le panneau.
fn body_line(line_height: f32) -> f32 {
    line_height * BODY
}
/// Longueur maximale d'une valeur saisie, et niveau le plus haut du panneau.
const MAX_DIGITS: usize = 9;
const MAX_LEVEL: u32 = 99;
/// Délai avant répétition d'un bouton maintenu, et période des rappels (ms).
const REPEAT_DELAY_MS: u64 = 420;
const REPEAT_PERIOD_MS: u64 = 60;
/// Touches `1`…`5` qui choisissent l'onglet.
const TAB_KEYS: [KeyCode; 5] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
];

/// Aide-mémoire : le tableau des touches du panneau.
const HELP_KEYS: [(&str, &str); 11] = [
    ("F1", "ouvrir / fermer le panneau"),
    ("Haut / Bas", "ligne sélectionnée (Tab / Maj+Tab aussi)"),
    ("Gauche / Droite", "ajuster la valeur de la ligne"),
    ("Entrée", "saisir la valeur, ou activer la ligne"),
    ("Espace", "basculer le réglage à deux états (gel)"),
    ("Échap", "annuler la saisie, puis fermer"),
    ("1 à 5", "onglet (ou clic sur l'onglet)"),
    ("Molette", "onglet précédent / suivant"),
    ("Ctrl+C", "copier libellé et valeur (sortie standard)"),
    ("?", "cette aide"),
    ("Clic", "sélectionner une ligne, appuyer sur un bouton"),
];

/// Un bouton du panneau, dans l'espace de référence.
pub struct Button {
    pub label: String,
    pub rect: Rect,
    pub tone: Tone,
    /// Origine du libellé : x au centre du bouton, y en haut du texte.
    pub label_at: [f32; 2],
}

/// Bouton de la barre d'onglets : libellé, rectangle et onglet affiché.
pub struct TabButton {
    pub label: String,
    pub rect: Rect,
    pub active: bool,
    /// Vrai quand un réglage de cet onglet s'écarte du défaut.
    pub badge: bool,
    /// Vrai quand le pointeur est sur l'onglet.
    pub hovered: bool,
    pub label_at: [f32; 2],
}

/// Champ de saisie d'une ligne : sa valeur et son rectangle.
pub struct FieldBox {
    pub text: String,
    pub rect: Rect,
    /// Vrai quand la saisie est en cours (le client l'éclaire).
    pub focused: bool,
    /// Vrai quand la valeur s'écarte du défaut (accent).
    pub changed: bool,
    /// Origine du texte : aligné à droite du champ.
    pub text_at: [f32; 2],
}

/// Badge des réglages actifs, dans la barre de titre.
pub struct Badge {
    pub text: String,
    pub rect: Rect,
    /// x au centre du badge, y en haut du texte.
    pub text_at: [f32; 2],
}

/// Titre de section, avec le filet qui le sépare de la section précédente.
pub struct Section {
    pub title: String,
    pub rect: Rect,
    pub at: [f32; 2],
}

/// Une ligne du panneau : son texte, son champ et ses boutons.
pub struct Row {
    pub index: usize,
    pub label: String,
    /// Origine du libellé (aligné à gauche).
    pub label_at: [f32; 2],
    /// Valeur affichée à droite du libellé quand la ligne n'a pas de champ.
    pub value: String,
    /// Origine de la valeur (alignée à droite).
    pub value_at: [f32; 2],
    /// Unité affichée après la valeur ou le champ.
    pub unit: String,
    pub unit_at: [f32; 2],
    /// Zone entière de la ligne : clic, survol et sélection.
    pub rect: Rect,
    pub field: Option<FieldBox>,
    pub buttons: Vec<Button>,
    pub selected: bool,
    pub hovered: bool,
    /// Vrai quand la valeur s'écarte du défaut (accent).
    pub changed: bool,
    /// Vrai quand la ligne entière est grisée.
    pub disabled: bool,
    /// Aide contextuelle de la ligne (pied du panneau).
    pub hint: String,
    /// Effet en une ligne, pour l'aide-mémoire.
    pub effect: String,
}

/// Ligne de l'aide-mémoire : une touche et son effet.
pub struct HelpLine {
    pub key: String,
    pub key_at: [f32; 2],
    pub effect: String,
    pub effect_at: [f32; 2],
}

/// Aide-mémoire affiché par-dessus le panneau.
pub struct HelpPanel {
    pub rect: Rect,
    /// Bandeau de titre de la fenêtre d'aide.
    pub head: Rect,
    pub title: String,
    pub title_at: [f32; 2],
    /// Croix de fermeture de l'aide.
    pub close: Rect,
    pub close_at: [f32; 2],
    pub lines: Vec<HelpLine>,
}

/// Pied du panneau : aide de la ligne survolée ou sélectionnée, puis le
/// rappel des touches.
pub struct Footer {
    pub rect: Rect,
    /// Lignes de l'aide contextuelle, déjà enveloppées à la largeur du panneau.
    pub hint: Vec<(String, [f32; 2])>,
    pub keys: String,
    pub keys_at: [f32; 2],
}

/// Mise en page complète, en unités de référence. Le client la peint ; les
/// rectangles servent aussi au clic.
pub struct Layout {
    pub rect: Rect,
    pub title_bar: Rect,
    pub title: String,
    pub title_at: [f32; 2],
    pub version: String,
    pub version_at: [f32; 2],
    pub help_button: Rect,
    pub close: Rect,
    /// Origine du libellé de la croix et du bouton d'aide.
    pub close_at: [f32; 2],
    pub help_at: [f32; 2],
    pub badges: Vec<Badge>,
    pub tabs: Vec<TabButton>,
    pub tab_count: String,
    pub tab_count_at: [f32; 2],
    /// Ligne d'état : horloge de jeu et réglages actifs, et sa hauteur.
    pub status: String,
    pub status_at: [f32; 2],
    /// Bande de la ligne d'état (fond et filets).
    pub status_rect: Rect,
    /// Vrai quand le pointeur est sur le bouton d'aide ou la croix.
    pub help_hovered: bool,
    pub close_hovered: bool,
    pub sections: Vec<Section>,
    pub rows: Vec<Row>,
    pub footer: Footer,
    pub help: Option<HelpPanel>,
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

/// Nombre avec séparateur de milliers par une espace (« 5 000 »).
fn grouped(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, c) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    if value < 0 {
        out.insert(0, '-');
    }
    out
}

/// Nombre signé pour un badge (« +5 000 »).
fn signed(value: i64) -> String {
    if value >= 0 {
        format!("+{}", grouped(value))
    } else {
        grouped(value)
    }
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

/// Badges de la barre de titre : les réglages de session actifs, du plus
/// lisible au plus discret. Au-delà de la place disponible, le panneau en
/// garde autant qu'il peut et compte les autres (`+2`).
fn active_badges(state: &State) -> Vec<String> {
    let mut out = Vec::new();
    if state.frozen.is_some() {
        out.push("gelé".to_owned());
    }
    if state.speed != 1 {
        out.push(format!("x{}", state.speed));
    }
    if state.advance_ms > 0 {
        out.push(format!("+{}", span_text(state.advance_ms)));
    }
    if state.xp_mult != 1 {
        out.push(format!("XP x{}", state.xp_mult));
    }
    if state.coin_mult != 1 {
        out.push(format!("récolte x{}", state.coin_mult));
    }
    for (kind, label) in [
        (Kind::Animal, "animaux"),
        (Kind::Attraction, "attractions"),
        (Kind::Decoration, "décors"),
    ] {
        let div = state.div(kind);
        if div != 1 {
            out.push(format!("{label} /{div}"));
        }
    }
    for (resource, label) in [
        (Resource::Coins, "pièces"),
        (Resource::Acorns, "glands"),
        (Resource::Hearts, "coeurs"),
    ] {
        let grant = state.grant(resource);
        if grant != 0 {
            out.push(format!("{label} {}", signed(grant)));
        }
    }
    out
}

/// Un bouton et son état, avant mise en page.
#[derive(Clone, Debug, PartialEq)]
struct SpecButton {
    label: String,
    action: Action,
    tone: Tone,
}

/// Ligne du panneau avant mise en page : c'est la source unique de la grille
/// et du clavier (`Haut`/`Bas`, `Gauche`/`Droite`, `Entrée`, `Espace`).
#[derive(Clone, Debug, PartialEq)]
struct RowSpec {
    label: String,
    value: String,
    unit: String,
    /// Aide longue du pied de panneau (bornes, défaut, détail).
    hint: String,
    /// Effet en une ligne, pour l'aide-mémoire (`?`).
    effect: String,
    field: Option<Field>,
    buttons: Vec<SpecButton>,
    dec: Option<Action>,
    inc: Option<Action>,
    activate: Option<Action>,
    changed: bool,
    disabled: bool,
}

/// Contenu d'un onglet : titres de section et lignes, dans l'ordre.
#[derive(Clone, Debug, PartialEq)]
enum Content {
    Section(&'static str),
    Row(RowSpec),
}

fn tone(disabled: bool) -> Tone {
    if disabled {
        Tone::Disabled
    } else {
        Tone::Normal
    }
}

/// Multiplicateur ou diviseur : la valeur s'écarte-t-elle du défaut (1) ?
fn moved(value: u32) -> bool {
    value != 1
}

/// Lignes d'un onglet. Pure : la mise en page et le clavier la lisent tous les
/// deux, les tests la vérifient sans fenêtre.
fn specs(tab: Tab, view: &View, state: &State) -> Vec<Content> {
    let mut out: Vec<Content> = Vec::new();
    match tab {
        // Solde du porte-monnaie : champ de la valeur voulue, puis − / + / 0.
        Tab::Resources => {
            out.push(Content::Section("Porte-monnaie"));
            for (field, resource, label, unit, step) in [
                (
                    Field::Coins,
                    Resource::Coins,
                    "Pièces",
                    "pièces",
                    COINS_STEP,
                ),
                (
                    Field::Acorns,
                    Resource::Acorns,
                    "Glands",
                    "glands",
                    ACORNS_STEP,
                ),
                (
                    Field::Hearts,
                    Resource::Hearts,
                    "Coeurs",
                    "coeurs",
                    HEART_STEP,
                ),
            ] {
                let granted = state.grant(resource);
                out.push(Content::Row(RowSpec {
                    label: label.to_owned(),
                    value: String::new(),
                    unit: unit.to_owned(),
                    effect: "solde visé, différence ajoutée au portefeuille".to_owned(),
                    hint: format!(
                        "{label} : saisir le solde visé, la différence est ajoutée au porte-monnaie. \
                         Les boutons empilent un ajout de session ({}/{}).",
                        signed(step),
                        signed(-step)
                    ),
                    field: Some(field),
                    buttons: vec![
                        SpecButton {
                            label: "-".to_owned(),
                            action: Action::Grant(resource, -step, false),
                            tone: Tone::Normal,
                        },
                        SpecButton {
                            label: "+".to_owned(),
                            action: Action::Grant(resource, step, false),
                            tone: Tone::Normal,
                        },
                        SpecButton {
                            label: "0".to_owned(),
                            action: Action::Grant(resource, 0, true),
                            tone: tone(granted == 0),
                        },
                    ],
                    dec: Some(Action::Grant(resource, -step, false)),
                    inc: Some(Action::Grant(resource, step, false)),
                    activate: None,
                    changed: granted != 0,
                    disabled: false,
                }));
            }
        }
        // Multiplicateurs de gains : XP et pièces de récolte.
        Tab::Gains => {
            out.push(Content::Section("Multiplicateurs de gains"));
            for (field, gain, label, what) in [
                (Field::XpMult, Gain::Xp, "XP gagnée", "l'XP des récoltes"),
                (
                    Field::CoinMult,
                    Gain::Coins,
                    "Pièces récoltées",
                    "les pièces d'une récolte",
                ),
            ] {
                let value = state.mult(gain);
                out.push(Content::Row(RowSpec {
                    label: label.to_owned(),
                    value: String::new(),
                    unit: "x".to_owned(),
                    effect: "multiplicateur de gain (1…10 000)".to_owned(),
                    hint: format!(
                        "{label} : multiplie {what}. 1…{}, défaut 1.",
                        grouped(SETTING_MAX)
                    ),
                    field: Some(field),
                    buttons: vec![
                        SpecButton {
                            label: "-".to_owned(),
                            action: Action::Mult(gain, false),
                            tone: tone(value == GAIN_STEPS[0]),
                        },
                        SpecButton {
                            label: "+".to_owned(),
                            action: Action::Mult(gain, true),
                            tone: tone(value == *GAIN_STEPS.last().unwrap_or(&1)),
                        },
                    ],
                    dec: Some(Action::Mult(gain, false)),
                    inc: Some(Action::Mult(gain, true)),
                    activate: None,
                    changed: moved(value),
                    disabled: false,
                }));
            }
        }
        // Horloge de jeu : gel, vitesse, avances, puis diviseurs de durée.
        Tab::Time => {
            let frozen = state.frozen.is_some();
            out.push(Content::Section("Horloge de jeu"));
            let toggle = Action::Freeze(!frozen);
            out.push(Content::Row(RowSpec {
                label: "Gel".to_owned(),
                value: if frozen { "gelé" } else { "en marche" }.to_owned(),
                unit: String::new(),
                effect: "fige l'horloge de jeu (Espace)".to_owned(),
                hint:
                    "Gel : fige l'horloge de jeu, donc les productions, les oeufs, les quêtes et \
                       les badges. Défaut : en marche. Espace bascule ce réglage."
                        .to_owned(),
                field: None,
                buttons: vec![SpecButton {
                    label: if frozen { "Dégeler" } else { "Geler" }.to_owned(),
                    action: toggle,
                    tone: if frozen { Tone::Active } else { Tone::Normal },
                }],
                dec: None,
                inc: None,
                activate: Some(toggle),
                changed: frozen,
                disabled: false,
            }));
            out.push(Content::Row(RowSpec {
                label: "Vitesse".to_owned(),
                value: format!("x{}", state.speed),
                unit: String::new(),
                effect: "multiplie l'écoulement de l'horloge".to_owned(),
                hint: "Vitesse : multiplie l'écoulement de l'horloge de jeu (x1 = temps réel, \
                       x60 = une minute de jeu par seconde). Défaut 1."
                    .to_owned(),
                field: None,
                buttons: SPEED_STEPS
                    .iter()
                    .map(|&mult| SpecButton {
                        label: format!("x{mult}"),
                        action: Action::Speed(mult),
                        tone: if state.speed == mult {
                            Tone::Active
                        } else {
                            Tone::Normal
                        },
                    })
                    .collect(),
                dec: (state.speed > SPEED_STEPS[0])
                    .then(|| Action::Speed(step_down(state.speed, &SPEED_STEPS))),
                inc: (state.speed < *SPEED_STEPS.last().unwrap_or(&1))
                    .then(|| Action::Speed(step_up(state.speed, &SPEED_STEPS))),
                activate: None,
                changed: moved(state.speed),
                disabled: false,
            }));
            out.push(Content::Row(RowSpec {
                label: "Avance".to_owned(),
                value: if state.advance_ms > 0 {
                    format!("+{}", span_text(state.advance_ms))
                } else {
                    String::new()
                },
                unit: String::new(),
                effect: "décale l'horloge de la durée choisie".to_owned(),
                hint: "Avance : décale l'horloge de jeu de la durée choisie, gelée ou non. \
                       Défaut 0, jamais de recul."
                    .to_owned(),
                field: None,
                buttons: ADVANCE_STEPS
                    .iter()
                    .map(|(label, ms)| SpecButton {
                        label: (*label).to_owned(),
                        action: Action::Advance(*ms),
                        tone: Tone::Normal,
                    })
                    .collect(),
                dec: None,
                inc: None,
                activate: None,
                changed: state.advance_ms > 0,
                disabled: false,
            }));
            out.push(Content::Row(RowSpec {
                label: "Avance (minutes)".to_owned(),
                value: String::new(),
                unit: "min".to_owned(),
                effect: "minutes ajoutées à l'horloge de jeu".to_owned(),
                hint: format!(
                    "Avance (minutes) : minutes ajoutées à l'horloge de jeu. 0…{}, défaut 0.",
                    grouped(MAX_ADVANCE_MINUTES)
                ),
                field: Some(Field::Advance),
                buttons: Vec::new(),
                dec: Some(Action::Advance(-MINUTE)),
                inc: Some(Action::Advance(MINUTE)),
                activate: None,
                changed: state.advance_ms > 0,
                disabled: false,
            }));
            out.push(Content::Section("Durées de production"));
            for (kind, label, what) in [
                (Kind::Animal, "Durée animaux", "des habitats"),
                (Kind::Attraction, "Durée attractions", "des attractions"),
                (Kind::Decoration, "Durée décors", "des décors"),
            ] {
                let value = state.div(kind);
                out.push(Content::Row(RowSpec {
                    label: label.to_owned(),
                    value: String::new(),
                    unit: "/".to_owned(),
                    effect: "divise la durée de production".to_owned(),
                    hint: format!(
                        "{label} : divise la durée de production {what}. 1…{}, défaut 1.",
                        grouped(SETTING_MAX)
                    ),
                    field: Some(Field::Div(kind)),
                    buttons: vec![
                        SpecButton {
                            label: "-".to_owned(),
                            action: Action::Div(kind, false),
                            tone: tone(value == TIME_STEPS[0]),
                        },
                        SpecButton {
                            label: "+".to_owned(),
                            action: Action::Div(kind, true),
                            tone: tone(value == *TIME_STEPS.last().unwrap_or(&1)),
                        },
                    ],
                    dec: Some(Action::Div(kind, false)),
                    inc: Some(Action::Div(kind, true)),
                    activate: None,
                    changed: moved(value),
                    disabled: false,
                }));
            }
        }
        // Niveau et tutoriel.
        Tab::Progression => {
            out.push(Content::Section("Progression"));
            let over = view.level >= MAX_LEVEL;
            out.push(Content::Row(RowSpec {
                label: "Niveau".to_owned(),
                value: String::new(),
                unit: format!("1…{MAX_LEVEL}"),
                effect: "niveau visé, posé directement".to_owned(),
                hint: format!(
                    "Niveau {} (XP {}/{}). Saisir le niveau visé : il est posé directement, \
                     comme une descente. +1 passe par la vraie montée de niveau.",
                    view.level, view.xp, view.threshold
                ),
                field: Some(Field::Level),
                buttons: vec![
                    SpecButton {
                        label: "+1".to_owned(),
                        action: Action::One(Command::LevelUp),
                        tone: tone(over),
                    },
                    SpecButton {
                        label: "-1".to_owned(),
                        action: Action::One(Command::LevelDown),
                        tone: tone(view.level <= 1),
                    },
                    SpecButton {
                        label: "XP plein".to_owned(),
                        action: Action::One(Command::FillXp),
                        tone: tone(view.xp + 1 >= view.threshold),
                    },
                ],
                dec: Some(Action::One(Command::LevelDown)),
                inc: Some(Action::One(Command::LevelUp)),
                activate: None,
                changed: false,
                disabled: false,
            }));
            out.push(Content::Section("Tutoriel"));
            let done = view.stage == "Terminé";
            out.push(Content::Row(RowSpec {
                label: "Tutoriel".to_owned(),
                value: view.stage.to_owned(),
                unit: String::new(),
                effect: "rejoue les étapes du tutoriel".to_owned(),
                hint: "Tutoriel : rejoue toutes les étapes avec les fonctions du jeu (famille, \
                       habitat, oeuf, niveau 2). Sans effet si la famille est déjà installée."
                    .to_owned(),
                field: None,
                buttons: vec![SpecButton {
                    label: "Sauter le tuto".to_owned(),
                    action: Action::One(Command::SkipTutorial),
                    tone: tone(done),
                }],
                dec: None,
                inc: None,
                activate: Some(Action::One(Command::SkipTutorial)),
                changed: false,
                disabled: done,
            }));
        }
        // Préréglages et actions générales de la session.
        Tab::Session => {
            out.push(Content::Section("Préréglages de session"));
            for (preset, hint, effect) in [
                (
                    Preset::FreePlay,
                    format!(
                        "Profil jeu libre : niveau {}, {} pièces et {} glands, par les mêmes \
                         réglages que les onglets.",
                        FREE_LEVEL,
                        grouped(FREE_COINS),
                        grouped(FREE_ACORNS)
                    ),
                    "niveau 10, 50 000 pièces, 1 000 glands",
                ),
                (
                    Preset::FastTime,
                    "Temps x10 : pose la vitesse de l'horloge de jeu à x10.".to_owned(),
                    "pose la vitesse de l'horloge à x10",
                ),
                (
                    Preset::ResetAll,
                    "Tout remettre à zéro : annule tous les réglages de session, horloge \
                     comprise."
                        .to_owned(),
                    "annule tous les réglages de session",
                ),
            ] {
                let idle = preset == Preset::ResetAll && state.at_defaults();
                out.push(Content::Row(RowSpec {
                    label: preset.title().to_owned(),
                    value: String::new(),
                    unit: String::new(),
                    effect: effect.to_owned(),
                    hint,
                    field: None,
                    buttons: vec![SpecButton {
                        label: "Appliquer".to_owned(),
                        action: Action::Preset(preset),
                        tone: tone(idle),
                    }],
                    dec: None,
                    inc: None,
                    activate: None,
                    changed: false,
                    disabled: idle,
                }));
            }
            out.push(Content::Section("Session"));
            out.push(Content::Row(RowSpec {
                label: "Capture".to_owned(),
                value: String::new(),
                unit: String::new(),
                effect: "écrit /tmp/reborn-debug-<n>.png".to_owned(),
                hint: "Capture : écrit la copie de l'écran dans /tmp/reborn-debug-<n>.png."
                    .to_owned(),
                field: None,
                buttons: vec![SpecButton {
                    label: "capture PNG".to_owned(),
                    action: Action::Shot,
                    tone: Tone::Normal,
                }],
                dec: None,
                inc: None,
                activate: None,
                changed: false,
                disabled: false,
            }));
            out.push(Content::Row(RowSpec {
                label: "Réinitialiser".to_owned(),
                value: String::new(),
                unit: String::new(),
                effect: "remet les réglages de session à zéro".to_owned(),
                hint: "Réinitialiser : remet tous les réglages de session à zéro, horloge \
                       comprise ; le panneau reste ouvert et l'onglet ne change pas."
                    .to_owned(),
                field: None,
                buttons: vec![SpecButton {
                    label: "réinitialiser".to_owned(),
                    action: Action::Zero,
                    tone: tone(state.at_defaults()),
                }],
                dec: None,
                inc: None,
                activate: None,
                changed: false,
                disabled: false,
            }));
            out.push(Content::Row(RowSpec {
                label: "Panneau".to_owned(),
                value: format!("{}, {}", X + state.offset.0, Y + state.offset.1),
                unit: String::new(),
                effect: "glisser la barre de titre pour déplacer".to_owned(),
                hint: "Panneau : glisser la barre de titre pour le déplacer ; la position reste \
                       en session et n'est jamais écrite sur disque."
                    .to_owned(),
                field: None,
                buttons: vec![SpecButton {
                    label: "Recentrer".to_owned(),
                    action: Action::Recenter,
                    tone: if state.offset == (0., 0.) {
                        Tone::Disabled
                    } else {
                        Tone::Normal
                    },
                }],
                dec: None,
                inc: None,
                activate: None,
                changed: state.offset != (0., 0.),
                disabled: false,
            }));
            out.push(Content::Row(RowSpec {
                label: "Aide".to_owned(),
                value: String::new(),
                unit: String::new(),
                effect: "affiche ce tableau des touches".to_owned(),
                hint: "Aide : tableau des touches et effet de chaque réglage de l'onglet affiché."
                    .to_owned(),
                field: None,
                buttons: vec![SpecButton {
                    label: "?".to_owned(),
                    action: Action::Help,
                    tone: if state.help {
                        Tone::Active
                    } else {
                        Tone::Normal
                    },
                }],
                dec: None,
                inc: None,
                activate: Some(Action::Help),
                changed: false,
                disabled: false,
            }));
        }
    }
    out
}

/// Largeur mesurée d'un texte du corps, avec la marge des chiffres.
fn body_width(text: &str, measure: &dyn Fn(&str) -> f32) -> f32 {
    measure(text) * BODY * LABEL_FIT
}

/// Largeur d'un bouton ou d'un onglet pour son libellé.
fn control_width(label: &str, measure: &dyn Fn(&str) -> f32) -> f32 {
    body_width(label, measure) + BUTTON_PAD * 2.
}

/// Enveloppe un texte à la largeur donnée : découpe aux espaces, sans jamais
/// couper un mot plus long que la ligne (il reste seul sur sa ligne).
fn wrap(text: &str, width: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if current.is_empty() || body_width(&candidate, measure) <= width {
            current = candidate;
        } else {
            lines.push(std::mem::take(&mut current));
            current = word.to_owned();
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

/// Métriques verticales de la police des dialogues : hauteur de ligne et
/// montée (distance du haut de la ligne à la ligne de base, où le texte est
/// posé). Lues dans l'atlas `1_000` par le client.
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub line_height: f32,
    pub ascent: f32,
}

/// Origine (ligne de base) d'un texte de `scale` centré verticalement dans
/// une bande de `height` qui commence en `top`.
fn baseline(top: f32, height: f32, metrics: Metrics, scale: f32) -> f32 {
    top + ((height - metrics.line_height * scale) * 0.5).max(0.) + metrics.ascent * scale
}

/// Ligne de base d'un texte du corps centré dans une bande.
fn body_baseline(top: f32, height: f32, metrics: Metrics) -> f32 {
    baseline(top, height, metrics, BODY)
}

/// Ligne de base d'un texte de titre centré dans une bande.
fn title_baseline(top: f32, height: f32, metrics: Metrics) -> f32 {
    baseline(top, height, metrics, TITLE_SCALE)
}

/// Touche de navigation ou d'activation du panneau.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Nav {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Space,
}

/// Mise en page, sans fenêtre ni variable d'environnement : c'est elle que
/// les tests vérifient.
fn lay(
    view: &View,
    state: &State,
    real: u64,
    hover: Option<Vec2>,
    bounds: Vec2,
    metrics: Metrics,
    measure: &dyn Fn(&str) -> f32,
) -> (Layout, Vec<Hit>) {
    let mut hits: Vec<Hit> = Vec::new();
    let contents = specs(state.tab, view, state);
    let editing = state.edit.as_ref().map(|(field, _)| *field);
    let pressed = state.pressed;
    // Texte d'un champ : la saisie en cours, sinon la valeur courante.
    let text = |field: Field| match &state.edit {
        Some((edited, buffer)) if *edited == field => buffer.clone(),
        _ => field_text(field, view, state),
    };
    let status = status_text(state, real);
    let title = "Menu debug".to_owned();
    let version = version_text().to_owned();
    let badges_text = active_badges(state);

    // -- Largeur : le contenu le plus large décide, borné par l'espace de
    // référence et par la largeur maximale du panneau.
    let widest_controls = contents
        .iter()
        .filter_map(|content| match content {
            Content::Row(row) => Some(row),
            Content::Section(_) => None,
        })
        .map(|row| {
            row.buttons
                .iter()
                .map(|button| control_width(&button.label, measure))
                .sum::<f32>()
                + BUTTON_GAP * (row.buttons.len().saturating_sub(1)) as f32
        })
        .fold(0., f32::max);
    let title_w = measure(&title) * LABEL_FIT + 18. + 8.;
    let version_w = body_width(&version, measure) + 10.;
    let badges_w: f32 = badges_text
        .iter()
        .map(|badge| body_width(badge, measure) + 2. * BADGE_PAD)
        .sum::<f32>()
        + BADGE_GAP * (badges_text.len().saturating_sub(1)) as f32;
    let title_needed = title_w + version_w + badges_w + 10. + 2. * (BUTTON_W + 6.) + PAD;
    let status_w = measure(&status) * LABEL_FIT + 2. * PAD + 4.;
    let mut width = W
        .max(status_w)
        .max(COL_CTRL + widest_controls + PAD)
        .max(title_needed)
        .clamp(MIN_W, MAX_W);
    // Jamais plus large que l'espace de référence disponible : `bounds.x` est
    // la largeur du canevas pour le rapport de la fenêtre.
    width = width.min((bounds.x - X - 4.).max(MIN_W));

    let ox = X + state.offset.0;
    let oy = Y + state.offset.1;
    let title_bar = Rect::new(ox, oy, width, TITLE_H);
    let close = Rect::new(
        ox + width - PAD - BUTTON_W + 4.,
        oy + (TITLE_H - BUTTON_W) * 0.5,
        BUTTON_W,
        BUTTON_W,
    );
    let help_button = Rect::new(close.x - 6. - BUTTON_W, close.y, BUTTON_W, BUTTON_W);
    // La barre de titre se glisse : le hit est posé avant les boutons pour
    // qu'un bouton reste prioritaire.
    hits.push(Hit {
        rect: title_bar,
        action: Action::Drag,
    });
    hits.push(Hit {
        rect: help_button,
        action: Action::Help,
    });
    hits.push(Hit {
        rect: close,
        action: Action::Close,
    });

    // Badges des réglages actifs, alignés sur la droite avant les boutons.
    let left_of_badges = help_button.x - 10.;
    let width_of = |text: &str| body_width(text, measure) + 2. * BADGE_PAD;
    // Combien de badges tiennent dans `available` ?
    let fit = |available: f32| -> usize {
        let mut used = 0.;
        let mut count = 0;
        for text in &badges_text {
            let step = if count == 0 {
                width_of(text)
            } else {
                width_of(text) + BADGE_GAP
            };
            if used + step > available {
                break;
            }
            used += step;
            count += 1;
        }
        count
    };
    let available = (left_of_badges - (ox + title_w + version_w)).max(0.);
    let mut kept = fit(available);
    let mut counter = (kept < badges_text.len()).then(|| badges_text.len() - kept);
    if let Some(count) = counter {
        // Le compteur « +N » prend la place d'un badge.
        let reserve = width_of(&format!("+{count}")) + BADGE_GAP;
        kept = fit((available - reserve).max(0.));
        counter = Some(badges_text.len() - kept);
    }
    let mut badges: Vec<Badge> = Vec::new();
    let mut shown: Vec<String> = badges_text.iter().take(kept).cloned().collect();
    if let Some(count) = counter {
        shown.push(format!("+{count}"));
    }
    let total: f32 = shown.iter().map(|text| width_of(text)).sum::<f32>()
        + BADGE_GAP * (shown.len().saturating_sub(1)) as f32;
    let mut badge_x = (left_of_badges - total).max(ox + title_w + version_w);
    for badge in shown {
        let w = width_of(&badge);
        let rect = Rect::new(badge_x, oy + (TITLE_H - 18.) * 0.5, w, 18.);
        badges.push(Badge {
            text: badge,
            rect,
            text_at: [rect.x + w * 0.5, body_baseline(rect.y, rect.h, metrics)],
        });
        badge_x += w + BADGE_GAP;
    }

    // -- Barre d'onglets.
    let tabs_y = oy + TITLE_H;
    let mut tabs: Vec<TabButton> = Vec::new();
    let mut x = ox + PAD;
    for tab in Tab::ALL {
        let label = tab.title();
        let w = control_width(label, measure);
        let rect = Rect::new(x, tabs_y + 3., w, TABS_H - 6.);
        tabs.push(TabButton {
            label: label.to_owned(),
            rect,
            active: tab == state.tab,
            badge: tab_has_setting(tab, state),
            hovered: hover.is_some_and(|point| rect.contains(point)),
            label_at: [rect.x + w * 0.5, body_baseline(rect.y, rect.h, metrics)],
        });
        hits.push(Hit {
            rect,
            action: Action::Show(tab),
        });
        x += w + BUTTON_GAP;
    }
    let tab_count = format!("{}/{}", state.tab.index() + 1, Tab::ALL.len());
    let tab_count_at = [ox + width - PAD, body_baseline(tabs_y, TABS_H, metrics)];

    // -- Ligne d'état (horloge de jeu).
    let status_y = tabs_y + TABS_H;
    let status_at = [ox + PAD, body_baseline(status_y, STATUS_H, metrics)];

    // -- Lignes : une par réglage, sur la grille.
    let mut rows: Vec<Row> = Vec::new();
    let mut sections: Vec<Section> = Vec::new();
    let selected = state.selected[state.tab.index()];
    let mut y = status_y + STATUS_H + 6.;
    for content in contents {
        match content {
            Content::Section(title) => {
                sections.push(Section {
                    title: title.to_owned(),
                    rect: Rect::new(ox + 4., y, width - 8., SECTION_H),
                    at: [ox + COL_LABEL, body_baseline(y, SECTION_H, metrics)],
                });
                y += SECTION_H;
            }
            Content::Row(spec) => {
                let index = rows.len();
                let rect = Rect::new(ox + 4., y, width - 8., ROW_H);
                // Le clic sur la ligne la sélectionne : posé avant les
                // contrôles, il ne les masque pas (`action_at` lit la liste à
                // l'envers).
                hits.push(Hit {
                    rect,
                    action: Action::Select(index),
                });
                let field = spec.field.map(|field| {
                    let box_rect = Rect::new(
                        ox + COL_VALUE - FIELD_W,
                        y + (ROW_H - BUTTON_H) * 0.5,
                        FIELD_W,
                        BUTTON_H,
                    );
                    hits.push(Hit {
                        rect: box_rect,
                        action: Action::Edit(field),
                    });
                    FieldBox {
                        text: text(field),
                        rect: box_rect,
                        focused: editing == Some(field),
                        changed: spec.changed,
                        text_at: [
                            ox + COL_VALUE - FIELD_PAD,
                            body_baseline(box_rect.y, box_rect.h, metrics),
                        ],
                    }
                });
                let mut buttons: Vec<Button> = Vec::new();
                let mut button_x = ox + COL_CTRL;
                for button in &spec.buttons {
                    let w = control_width(&button.label, measure);
                    let rect = Rect::new(button_x, y + (ROW_H - BUTTON_H) * 0.5, w, BUTTON_H);
                    let tone = if button.tone == Tone::Disabled {
                        Tone::Disabled
                    } else if pressed == Some(button.action) {
                        Tone::Pressed
                    } else if hover.is_some_and(|point| rect.contains(point)) {
                        Tone::Hover
                    } else {
                        button.tone
                    };
                    buttons.push(Button {
                        label: button.label.clone(),
                        rect,
                        tone,
                        label_at: [rect.x + w * 0.5, body_baseline(rect.y, rect.h, metrics)],
                    });
                    hits.push(Hit {
                        rect,
                        action: button.action,
                    });
                    button_x += w + BUTTON_GAP;
                }
                rows.push(Row {
                    index,
                    label: spec.label,
                    label_at: [ox + COL_LABEL, body_baseline(y, ROW_H, metrics)],
                    value: spec.value,
                    value_at: [ox + COL_VALUE, body_baseline(y, ROW_H, metrics)],
                    unit: spec.unit,
                    unit_at: [ox + COL_UNIT, body_baseline(y, ROW_H, metrics)],
                    rect,
                    field,
                    buttons,
                    selected: false,
                    hovered: false,
                    changed: spec.changed,
                    disabled: spec.disabled,
                    hint: spec.hint,
                    effect: spec.effect,
                });
                y += ROW_H;
            }
        }
    }
    // Les index de ligne ne sont connus qu'après le parcours : on applique
    // enfin la sélection et le survol.
    let last = rows.len().saturating_sub(1);
    let selected = selected.min(last.max(0));
    let hover_row = hover.and_then(|point| rows.iter().position(|row| row.rect.contains(point)));
    let any = !rows.is_empty();
    for row in rows.iter_mut() {
        row.selected = any && row.index == selected;
        row.hovered = hover_row == Some(row.index);
    }

    // -- Pied du panneau : aide de la ligne survolée, sinon de la sélection.
    let hint = hover_row
        .and_then(|index| rows.get(index))
        .or_else(|| rows.get(selected))
        .map(|row| row.hint.clone())
        .unwrap_or_else(|| "Choisir un onglet (1 à 5) pour régler la session.".to_owned());
    let content_bottom = y;
    // Un filet et une marge séparent le pied de la dernière ligne.
    let footer_y = content_bottom + 12.;
    let inner = width - 2. * PAD;
    let hint_lines = wrap(&hint, inner, measure);
    let gap = body_line(metrics.line_height) + 2.;
    let descent = (metrics.line_height - metrics.ascent).max(0.) * BODY;
    let mut hint_at: Vec<(String, [f32; 2])> = Vec::new();
    // Le texte est posé sur sa ligne de base : la première commence une
    // montée sous le haut du pied.
    let mut base = footer_y + metrics.ascent * BODY;
    for line in hint_lines {
        hint_at.push((line, [ox + PAD, base]));
        base += gap;
    }
    let keys = keys_reminder(inner, measure);
    let keys_at = [ox + PAD, base];
    let keys_bottom = base + descent;
    let footer = Footer {
        rect: Rect::new(
            ox + 4.,
            footer_y - 7.,
            width - 8.,
            keys_bottom - footer_y + 7.,
        ),
        hint: hint_at,
        keys,
        keys_at,
    };
    let height = keys_bottom - oy + PAD;

    // -- Aide-mémoire : tableau des touches, puis l'effet des lignes de
    // l'onglet affiché.
    let help = state.help.then(|| {
        let mut lines: Vec<HelpLine> = Vec::new();
        let key_x = ox + COL_LABEL + 150.;
        let effect_x = key_x + 12.;
        let effect_w = width - (effect_x - ox) - PAD;
        let mut hy = oy + TITLE_H + 6. + metrics.ascent * BODY;
        for (key, effect) in HELP_KEYS {
            lines.push(HelpLine {
                key: key.to_owned(),
                key_at: [key_x, hy],
                effect: effect.to_owned(),
                effect_at: [effect_x, hy],
            });
            hy += body_line(metrics.line_height) + 2.;
        }
        hy += 6.;
        for row in &rows {
            let mut first = true;
            for part in wrap(
                &format!("{} : {}", row.label, row.effect),
                effect_w,
                measure,
            ) {
                lines.push(HelpLine {
                    key: String::new(),
                    key_at: [key_x, hy],
                    effect: part,
                    effect_at: if first {
                        [effect_x, hy]
                    } else {
                        [effect_x + 8., hy]
                    },
                });
                first = false;
                hy += body_line(metrics.line_height) + 2.;
            }
        }
        hy += (metrics.line_height - metrics.ascent).max(0.) * BODY;
        let bottom = (hy + PAD).min(bounds.y - 8.);
        let close = Rect::new(
            ox + width - PAD - BUTTON_W + 4.,
            oy + (TITLE_H - BUTTON_W) * 0.5,
            BUTTON_W,
            BUTTON_W,
        );
        HelpPanel {
            rect: Rect::new(ox, oy, width, bottom - oy),
            head: Rect::new(ox, oy, width, TITLE_H),
            title: "Aide - touches et réglages".to_owned(),
            title_at: [ox + PAD, title_baseline(oy, TITLE_H, metrics)],
            close,
            close_at: [
                close.x + BUTTON_W * 0.5,
                title_baseline(close.y, close.h, metrics),
            ],
            lines,
        }
    });

    // L'aide recouvre le panneau : seule sa croix répond, le reste de la
    // fenêtre consomme le clic sans rien déclencher.
    if let Some(panel) = &help {
        hits.clear();
        hits.push(Hit {
            rect: panel.close,
            action: Action::Help,
        });
    }

    let layout = Layout {
        rect: Rect::new(ox, oy, width, height),
        title_bar,
        title,
        title_at: [ox + 18., title_baseline(oy, TITLE_H, metrics)],
        version,
        version_at: [ox + title_w + 6., title_baseline(oy, TITLE_H, metrics)],
        help_button,
        close,
        close_at: [
            close.x + BUTTON_W * 0.5,
            title_baseline(close.y, close.h, metrics),
        ],
        help_at: [
            help_button.x + BUTTON_W * 0.5,
            title_baseline(help_button.y, help_button.h, metrics),
        ],
        badges,
        tabs,
        tab_count,
        tab_count_at,
        status,
        status_at,
        status_rect: Rect::new(ox + 1., status_y, width - 2., STATUS_H),
        help_hovered: hover.is_some_and(|point| help_button.contains(point)),
        close_hovered: hover.is_some_and(|point| close.contains(point)),
        sections,
        rows,
        footer,
        help,
    };
    (layout, hits)
}

/// Vrai quand un réglage de cet onglet s'écarte du défaut : c'est le badge de
/// l'onglet dans la barre d'onglets.
fn tab_has_setting(tab: Tab, state: &State) -> bool {
    match tab {
        Tab::Resources => state.coins != 0 || state.acorns != 0 || state.hearts != 0,
        Tab::Gains => state.xp_mult != 1 || state.coin_mult != 1,
        Tab::Time => {
            state.frozen.is_some()
                || state.speed != 1
                || state.advance_ms > 0
                || state.animal_div != 1
                || state.attraction_div != 1
                || state.deco_div != 1
        }
        Tab::Progression => false,
        Tab::Session => false,
    }
}

/// Rappel des touches du pied de panneau : la première variante qui tient
/// dans la largeur disponible (jamais de troncature silencieuse).
fn keys_reminder(width: f32, measure: &dyn Fn(&str) -> f32) -> String {
    for candidate in [
        "[Haut/Bas] ligne   [Gauche/Droite] valeur   [Entrée] saisir   [Échap] fermer   [?] aide",
        "[Haut/Bas] ligne   [Gauche/Droite] valeur   [Entrée] saisir   [?] aide",
        "[Haut/Bas] ligne   [?] aide",
    ] {
        if body_width(candidate, measure) <= width {
            return candidate.to_owned();
        }
    }
    "?".to_owned()
}

/// Bascule `F1` puis rend la mise en page. Sans autorisation ou panneau
/// fermé, rend `None` : le client ne peint rien et ne garde aucun clic.
///
/// `bounds` est la taille de l'espace de référence (largeur du canevas, 640)
/// et `point` le pointeur dans ce même espace.
pub fn layout(
    view: &View,
    bounds: Vec2,
    point: Vec2,
    metrics: Metrics,
    measure: &dyn Fn(&str) -> f32,
) -> Option<Layout> {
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
    drag(point);
    wheel(point);
    hotkeys(view);
    keys(view);
    // L'état a pu changer (onglet, saisie) : on relit avant de mettre en page.
    let state = with(|s| s.clone());
    let (layout, hits) = lay(
        view,
        &state,
        real_now_ms(),
        Some(point),
        bounds,
        metrics,
        measure,
    );
    // Le panneau reste dans l'espace de référence : le décalage est ramené
    // dans ses bornes pour l'image suivante.
    let max_x = (bounds.x - layout.rect.w - 4. - X).max(0.);
    let max_y = (bounds.y - layout.rect.h - 4. - Y).max(0.);
    with(|s| {
        if s.drag.is_none() {
            s.offset = (
                s.offset.0.clamp(-X + 4., max_x),
                s.offset.1.clamp(-Y + 4., max_y),
            );
        }
    });
    // La zone qui garde les clics est le panneau, élargi à l'aide quand elle
    // est ouverte (elle peut dépasser le bas du panneau).
    let taken = match &layout.help {
        Some(help) => Rect::new(
            layout.rect.x.min(help.rect.x),
            layout.rect.y.min(help.rect.y),
            layout.rect.right().max(help.rect.right()) - layout.rect.x.min(help.rect.x),
            layout.rect.bottom().max(help.rect.bottom()) - layout.rect.y.min(help.rect.y),
        ),
        None => layout.rect,
    };
    PANEL.with(|panel| panel.set(taken));
    HITS.with(|store| store.replace(hits));
    Some(layout)
}

/// Glissement du panneau par sa barre de titre : la position reste en session.
fn drag(point: Vec2) {
    if let Some((bx, by, px, py)) = with(|s| s.drag) {
        if is_mouse_button_down(MouseButton::Left) {
            with(|s| s.offset = (bx + point.x - px, by + point.y - py));
        } else {
            with(|s| s.drag = None);
        }
    }
}

/// Molette : onglet précédent ou suivant, quand le pointeur est sur le
/// panneau. Les listes ne débordent pas (mesuré au 1280 × 720), il n'y a donc
/// rien à faire défiler.
fn wheel(point: Vec2) {
    if with(|s| s.edit.is_some() || s.help) || !inside(point) {
        return;
    }
    let dy = mouse_wheel().1;
    if dy == 0. {
        return;
    }
    let tab = with(|s| {
        s.tab = wheel_tab(s.tab, dy);
        s.tab
    });
    note(format_args!("onglet {}", tab.title()));
}

/// Onglet atteint par un cran de molette : vers le bas, l'onglet suivant.
fn wheel_tab(tab: Tab, dy: f32) -> Tab {
    if dy > 0. {
        tab.next()
    } else {
        tab.previous()
    }
}

/// Raccourcis du panneau : `1`…`5` choisissent l'onglet, `Haut`/`Bas` et
/// `Tab` déplacent la ligne sélectionnée, `Gauche`/`Droite` ajustent sa
/// valeur, `Entrée` saisit ou active, `Espace` bascule, `?` ouvre l'aide,
/// `Ctrl+C` copie la ligne, `Échap` ferme. Pendant une saisie, le clavier
/// appartient au champ.
fn hotkeys(view: &View) {
    if with(|s| s.edit.is_some()) {
        return;
    }
    if with(|s| s.help) {
        if is_key_pressed(KeyCode::Escape) {
            with(|s| s.help = false);
            TOOK_ESCAPE.with(|flag| flag.set(true));
            note(format_args!("aide fermée"));
        } else if is_key_pressed(KeyCode::Slash) {
            with(|s| s.help = false);
        }
        return;
    }
    for (index, key) in TAB_KEYS.iter().enumerate() {
        if is_key_pressed(*key) {
            let tab = Tab::ALL[index];
            with(|s| s.tab = tab);
            note(format_args!("onglet {}", tab.title()));
            return;
        }
    }
    if is_key_pressed(KeyCode::Slash) {
        with(|s| s.help = true);
        note(format_args!("aide"));
        return;
    }
    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
    let nav = if is_key_pressed(KeyCode::Up) {
        Some(Nav::Up)
    } else if is_key_pressed(KeyCode::Down) {
        Some(Nav::Down)
    } else if is_key_pressed(KeyCode::Tab) {
        Some(if shift { Nav::Up } else { Nav::Down })
    } else if is_key_pressed(KeyCode::Left) {
        Some(Nav::Left)
    } else if is_key_pressed(KeyCode::Right) {
        Some(Nav::Right)
    } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
        Some(Nav::Enter)
    } else if is_key_pressed(KeyCode::Space) {
        Some(Nav::Space)
    } else {
        None
    };
    if let Some(key) = nav {
        if let Click::Command(command) = navigate(view, key) {
            QUEUED.with(|queued| queued.set(Some(command)));
        }
        return;
    }
    if (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
        && is_key_pressed(KeyCode::C)
    {
        copy_row(view);
        return;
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

/// Navigation clavier sur les lignes de l'onglet affiché. Pure : les tests
/// l'utilisent sans fenêtre.
fn navigate(view: &View, key: Nav) -> Click {
    let state = with(|s| s.clone());
    let contents = specs(state.tab, view, &state);
    let rows: Vec<&RowSpec> = contents
        .iter()
        .filter_map(|content| match content {
            Content::Row(row) => Some(row),
            Content::Section(_) => None,
        })
        .collect();
    if rows.is_empty() {
        return Click::Consumed;
    }
    let at = state.selected[state.tab.index()].min(rows.len() - 1);
    match key {
        Nav::Up | Nav::Down => {
            let next = if key == Nav::Up {
                (at + rows.len() - 1) % rows.len()
            } else {
                (at + 1) % rows.len()
            };
            with(|s| s.selected[s.tab.index()] = next);
            Click::Consumed
        }
        Nav::Left | Nav::Right => {
            let row = rows[at];
            let action = if key == Nav::Left { row.dec } else { row.inc };
            match action {
                Some(action) if !row.disabled => apply(action, view),
                _ => Click::Consumed,
            }
        }
        Nav::Enter | Nav::Space => {
            let row = rows[at];
            if let Some(field) = row.field {
                if key == Nav::Enter {
                    open_field(field, view);
                    return Click::Consumed;
                }
                return Click::Consumed;
            }
            match row.activate {
                Some(action) if !row.disabled => apply(action, view),
                _ => Click::Consumed,
            }
        }
    }
}

/// Copie la ligne sélectionnée sur la sortie standard (« libellé = valeur »).
fn copy_row(view: &View) {
    if let Some(line) = copy_text(view) {
        println!("Menu debug : {line}");
    }
}

/// Texte copié pour la ligne sélectionnée : libellé, valeur et unité.
fn copy_text(view: &View) -> Option<String> {
    let state = with(|s| s.clone());
    let contents = specs(state.tab, view, &state);
    let rows: Vec<&RowSpec> = contents
        .iter()
        .filter_map(|content| match content {
            Content::Row(row) => Some(row),
            Content::Section(_) => None,
        })
        .collect();
    let row = rows.get(state.selected[state.tab.index()])?;
    let value = match row.field {
        Some(field) => field_text(field, view, &state),
        None => row.value.clone(),
    };
    Some(if row.unit.is_empty() {
        format!("{} = {value}", row.label)
    } else {
        format!("{} = {value} {}", row.label, row.unit)
    })
}

/// Bouton sous le point, sans rien déclencher.
fn action_at(point: Vec2) -> Option<Action> {
    HITS.with(|hits| {
        hits.borrow()
            .iter()
            .rev()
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

#[cfg(test)]
fn retains_panel(point: Vec2) -> bool {
    inside(point)
}

/// Appui sur le panneau : applique le bouton sous le point. `Click::Pass`
/// laisse le clic au jeu.
pub fn press(point: Vec2) -> Click {
    if !enabled() {
        return Click::Pass;
    }
    press_at(point, real_now_ms())
}

fn press_at(point: Vec2, now: u64) -> Click {
    if !inside(point) {
        return Click::Pass;
    }
    let Some(action) = action_at(point) else {
        return Click::Consumed;
    };
    let view = LAST.with(|last| last.get()).unwrap_or(EMPTY);
    match action {
        Action::Edit(field) => {
            open_field(field, &view);
            return Click::Consumed;
        }
        Action::Select(index) => {
            with(|s| s.selected[s.tab.index()] = index);
            return Click::Consumed;
        }
        Action::Drag => {
            with(|s| s.drag = Some((s.offset.0, s.offset.1, point.x, point.y)));
            return Click::Consumed;
        }
        Action::Close => {
            with(|s| {
                s.open = false;
                s.edit = None;
            });
            note(format_args!("panneau fermé"));
            return Click::Consumed;
        }
        Action::Help => {
            with(|s| s.help = !s.help);
            return Click::Consumed;
        }
        Action::Recenter => {
            with(|s| s.offset = (0., 0.));
            note(format_args!("panneau recentré"));
            return Click::Consumed;
        }
        _ => {}
    }
    with(|s| {
        s.pressed = Some(action);
        if action.repeats() {
            s.repeat = Some((action, now + REPEAT_DELAY_MS));
        }
    });
    apply(action, &view)
}

/// Bouton maintenu : répète l'action après le délai, sans la journaliser une
/// seconde fois.
pub fn held(point: Vec2) -> Click {
    if !enabled() {
        return Click::Pass;
    }
    held_at(point, real_now_ms())
}

fn held_at(point: Vec2, now: u64) -> Click {
    if !inside(point) {
        return Click::Pass;
    }
    let Some(action) = action_at(point) else {
        return Click::Consumed;
    };
    let due = with(|s| match &mut s.repeat {
        Some((repeat, next)) if *repeat == action && now >= *next => {
            *next = now + REPEAT_PERIOD_MS;
            true
        }
        _ => false,
    });
    if !due {
        return Click::Consumed;
    }
    let view = LAST.with(|last| last.get()).unwrap_or(EMPTY);
    apply_quiet(action, &view)
}

/// Relâchement : la répétition et l'état `appuyé` s'arrêtent.
pub fn released() {
    with(|s| {
        s.repeat = None;
        s.pressed = None;
        s.drag = None;
    });
}

/// Applique une action du panneau. Journalise une fois, à l'appui.
fn apply(action: Action, view: &View) -> Click {
    apply_with(action, view, true)
}

/// Applique une action sans la journaliser : c'est la répétition d'un bouton
/// maintenu, déjà journalisée à l'appui.
fn apply_quiet(action: Action, view: &View) -> Click {
    apply_with(action, view, false)
}

/// Applique une action ; `log` faux tait le journal.
fn apply_with(action: Action, view: &View, log: bool) -> Click {
    let note = |args: std::fmt::Arguments<'_>| {
        if log {
            note(args);
        }
    };
    match action {
        Action::One(command) => {
            note(format_args!("{command:?}"));
            Click::Command(command)
        }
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
        Action::Preset(preset) => preset_apply(preset, view),
        Action::Edit(_)
        | Action::Select(_)
        | Action::Help
        | Action::Close
        | Action::Drag
        | Action::Recenter => Click::Consumed,
    }
}

/// Applique un préréglage de session : uniquement les réglages existants.
fn preset_apply(preset: Preset, view: &View) -> Click {
    match preset {
        Preset::FreePlay => {
            with(|s| {
                s.coins = s.coins.saturating_add(FREE_COINS - view.coins);
                s.acorns = s.acorns.saturating_add(FREE_ACORNS - view.acorns);
            });
            note(format_args!(
                "préréglage {} : niveau {FREE_LEVEL}, {} pièces, {} glands",
                preset.title(),
                grouped(FREE_COINS),
                grouped(FREE_ACORNS)
            ));
            Click::Command(Command::SetLevel(FREE_LEVEL))
        }
        Preset::FastTime => {
            set_speed_at(real_now_ms(), 10);
            note(format_args!("préréglage {} : horloge x10", preset.title()));
            Click::Consumed
        }
        Preset::ResetAll => {
            reset();
            note(format_args!("préréglage {}", preset.title()));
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
    value.clamp(1, SETTING_MAX) as u32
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

    /// Métriques de la police, pour les tests (une ligne de 10 unités).
    const LINE: Metrics = Metrics {
        line_height: 10.,
        ascent: 8.,
    };

    /// Espace de référence d'un 1280 x 720 (canevas 960 x 640).
    const BOUNDS: Vec2 = Vec2::new(960., 640.);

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

    /// Met en page le panneau courant dans l'espace de référence d'un
    /// 1280 x 720, sans pointeur.
    fn page() -> (Layout, Vec<Hit>) {
        let state = with(|s| s.clone());
        lay(&view(), &state, 0, None, BOUNDS, LINE, &measure)
    }

    /// Met en page avec un pointeur donné (survol).
    fn page_at(point: Vec2) -> (Layout, Vec<Hit>) {
        let state = with(|s| s.clone());
        lay(&view(), &state, 0, Some(point), BOUNDS, LINE, &measure)
    }

    /// Installe une mise en page comme le fait `layout` : rectangles de clic
    /// retenus et zone du panneau.
    fn install(layout: &Layout, hits: Vec<Hit>) {
        PANEL.with(|panel| panel.set(layout.rect));
        HITS.with(|store| store.replace(hits));
        LAST.with(|last| last.set(Some(view())));
    }

    /// Largeur d'un texte du corps, comme la mise en page la calcule.
    fn body(text: &str) -> f32 {
        body_width(text, &measure)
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
        with(|s| {
            assert!(s.at_defaults(), "aucun réglage n'est posé au départ");
            assert_eq!(s.selected, [0; TAB_COUNT]);
            assert!(!s.help);
            assert_eq!(s.offset, (0., 0.));
        });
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
        // Nombres lisibles : séparateur de milliers, signe des badges.
        assert_eq!(grouped(5_000), "5 000");
        assert_eq!(grouped(-30), "-30");
        assert_eq!(signed(1_000), "+1 000");
        assert_eq!(signed(-1), "-1");
    }

    #[test]
    fn reset_keeps_the_panel_state() {
        set(|s| {
            s.open = true;
            s.shots = 3;
            s.coins = 10;
            s.xp_mult = 10;
            s.tab = Tab::Time;
            s.selected[Tab::Time.index()] = 2;
            s.help = true;
            s.offset = (40., 20.);
        });
        reset();
        with(|s| {
            assert!(s.open);
            assert_eq!(s.shots, 3);
            assert_eq!(s.coins, 0);
            assert_eq!(s.xp_mult, 1);
            assert_eq!(s.tab, Tab::Time, "l'onglet affiché reste le même");
            assert_eq!(
                s.selected[Tab::Time.index()],
                2,
                "la ligne sélectionnée reste"
            );
            assert!(s.help, "l'aide reste ouverte");
            assert_eq!(s.offset, (40., 20.), "la position reste");
            assert!(s.at_defaults());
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
        let (layout, _) = page();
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
        // Les réglages actifs se lisent aussi en badges dans la barre de titre.
        let badges: Vec<&str> = layout.badges.iter().map(|b| b.text.as_str()).collect();
        assert!(badges.contains(&"gelé"), "{badges:?}");
        assert!(badges.contains(&"+1 h"), "{badges:?}");
    }

    // -- Panneau ----------------------------------------------------------

    /// Chaque onglet tient dans l'espace de référence 960 × 640 du HUD.
    #[test]
    fn every_tab_keeps_its_rows_inside_the_panel() {
        for tab in Tab::ALL {
            set(|s| {
                s.open = true;
                s.tab = tab;
            });
            let (layout, hits) = page();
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
            assert_eq!(
                layout.tab_count,
                format!("{}/5", tab.index() + 1),
                "compteur d'onglet"
            );
            let fields = layout.rows.iter().filter(|r| r.field.is_some()).count();
            assert_eq!(
                hits.len(),
                layout.tabs.len()
                    + fields
                    + layout.rows.iter().map(|r| r.buttons.len()).sum::<usize>()
                    + layout.rows.len()
                    + 3,
                "chaque bouton, chaque champ, chaque ligne et la barre de titre ont leur rectangle ({})",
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
                assert!(row.rect.y > layout.rect.y && row.rect.y < layout.rect.bottom());
            }
        }
    }

    /// La grille ne se chevauche pas : lignes, champs, boutons et textes
    /// restent dans leur colonne et dans le panneau.
    #[test]
    fn the_grid_never_overlaps() {
        for tab in Tab::ALL {
            set(|s| {
                s.open = true;
                s.tab = tab;
            });
            let (layout, _) = page();
            let mut previous_bottom = f32::MIN;
            for row in &layout.rows {
                assert!(
                    row.rect.y >= previous_bottom,
                    "{} : deux lignes se chevauchent en {}",
                    tab.title(),
                    row.rect.y
                );
                previous_bottom = row.rect.y + row.rect.h;
                // Le libellé tient avant la valeur, le champ avant l'unité.
                let label_end = row.label_at[0] + body(&row.label);
                let value_left = row
                    .field
                    .as_ref()
                    .map(|field| field.rect.x)
                    .unwrap_or(row.value_at[0] - body(&row.value));
                assert!(
                    label_end <= value_left - 4.,
                    "{} : libellé « {} » trop long ({label_end} > {value_left})",
                    tab.title(),
                    row.label
                );
                let unit_end = row.unit_at[0] + body(&row.unit);
                let control_left = row
                    .buttons
                    .first()
                    .map(|button| button.rect.x)
                    .unwrap_or(layout.rect.right() - PAD + 2.);
                assert!(
                    unit_end <= control_left,
                    "{} : unité « {} » trop longue ({unit_end} > {control_left})",
                    tab.title(),
                    row.unit
                );
                if let Some(field) = &row.field {
                    assert!(
                        field.rect.x + field.rect.w <= layout.rect.right(),
                        "{} : champ hors panneau",
                        tab.title()
                    );
                }
                // Les boutons d'une ligne ne se chevauchent pas et restent
                // dans le panneau.
                let mut edge = f32::MIN;
                for button in &row.buttons {
                    assert!(
                        button.rect.x >= edge,
                        "{} : boutons « {} » qui se chevauchent",
                        tab.title(),
                        button.label
                    );
                    edge = button.rect.x + button.rect.w;
                    assert!(
                        edge <= layout.rect.right() - 2.,
                        "{} : bouton « {} » hors panneau ({edge})",
                        tab.title(),
                        button.label
                    );
                    // Le libellé du bouton reste dans son rectangle.
                    let half = body(&button.label) * 0.5;
                    assert!(button.label_at[0] - half >= button.rect.x - 0.5);
                    assert!(button.label_at[0] + half <= button.rect.x + button.rect.w + 0.5);
                }
            }
            // Titre, version, badges, onglets, état et pied restent dans le
            // panneau et ne se chevauchent pas.
            let title_end = layout.title_at[0] + measure(&layout.title);
            assert!(title_end <= layout.version_at[0], "titre et version");
            let version_end = layout.version_at[0] + body(&layout.version);
            assert!(
                version_end
                    <= layout
                        .badges
                        .first()
                        .map_or(layout.rect.right(), |b| b.rect.x)
                    || layout.badges.is_empty()
            );
            for badge in &layout.badges {
                assert!(badge.rect.right() <= layout.rect.right());
                assert!(badge.rect.x >= version_end - 1.);
            }
            let mut tab_edge = f32::MIN;
            for tab_button in &layout.tabs {
                assert!(tab_button.rect.x >= tab_edge, "onglets qui se chevauchent");
                tab_edge = tab_button.rect.x + tab_button.rect.w;
                let half = body(&tab_button.label) * 0.5;
                assert!(tab_button.label_at[0] - half >= tab_button.rect.x - 0.5);
                assert!(
                    tab_button.label_at[0] + half <= tab_button.rect.x + tab_button.rect.w + 0.5
                );
            }
            assert!(tab_edge <= layout.tab_count_at[0] - body(&layout.tab_count));
            assert!(body(&layout.status) <= layout.rect.w);
            for (line, _) in &layout.footer.hint {
                assert!(
                    body(line) <= layout.rect.w - 2. * PAD + 0.5,
                    "{} : ligne d'aide trop large : {line}",
                    tab.title()
                );
            }
            assert!(
                body(&layout.footer.keys) <= layout.rect.w - 2. * PAD + 0.5,
                "{} : rappel des touches trop large",
                tab.title()
            );
            assert!(layout.footer.rect.bottom() <= layout.rect.bottom());
        }
    }

    /// L'onglet sous le pointeur est marqué pour le survol, et lui seul.
    #[test]
    fn the_tab_under_the_pointer_is_marked_hovered() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Resources;
        });
        let (layout, _) = page();
        let target = layout.tabs[2].rect;
        let (hovered, _) = page_at(vec2(target.x + target.w * 0.5, target.y + target.h * 0.5));
        let marked: Vec<bool> = hovered.tabs.iter().map(|tab| tab.hovered).collect();
        assert_eq!(marked, [false, false, true, false, false]);
        let (layout, _) = page();
        assert!(layout.tabs.iter().all(|tab| !tab.hovered), "sans pointeur");
        // L'aide est une fenêtre : bandeau de titre et croix de fermeture.
        with(|s| s.help = true);
        let (layout, _) = page();
        let help = layout.help.as_ref().expect("aide");
        assert_eq!(help.head.h, layout.title_bar.h);
        assert!(help.close.x + help.close.w <= help.rect.right());
        assert!(help.close.y >= help.rect.y);
        reset();
    }

    /// La barre de titre garde autant de badges que la place le permet et
    /// compte les autres : jamais de chevauchement ni de débordement.
    #[test]
    fn the_title_bar_counts_the_badges_that_do_not_fit() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Resources;
            s.frozen = Some(0);
            s.speed = 60;
            s.advance_ms = 86_400_000;
            s.xp_mult = 10;
            s.coin_mult = 100;
            s.animal_div = 10;
            s.attraction_div = 10;
            s.deco_div = 10;
            s.coins = 5_000;
            s.acorns = 1_000;
            s.hearts = 1;
        });
        assert_eq!(active_badges(&with(|s| s.clone())).len(), 11);
        let (layout, _) = page();
        assert!(!layout.badges.is_empty(), "au moins un badge");
        let last = layout.badges.last().expect("badge");
        assert!(
            last.text.starts_with('+'),
            "les badges en trop sont comptés : {:?}",
            layout
                .badges
                .iter()
                .map(|badge| badge.text.as_str())
                .collect::<Vec<_>>()
        );
        let mut edge = f32::MIN;
        for badge in &layout.badges {
            assert!(
                badge.rect.x >= edge,
                "badges qui se chevauchent : {}",
                badge.text
            );
            edge = badge.rect.x + badge.rect.w;
            assert!(
                badge.rect.x >= layout.version_at[0] + body(&layout.version) - 1.,
                "badge « {} » sur la version",
                badge.text
            );
        }
        assert!(
            edge <= layout.help_button.x,
            "badge hors de la barre de titre ({edge} > {})",
            layout.help_button.x
        );
        // Avec deux réglages seulement, tous les badges tiennent.
        set(|s| {
            s.open = true;
            s.speed = 10;
            s.frozen = Some(0);
        });
        let (layout, _) = page();
        let texts: Vec<&str> = layout
            .badges
            .iter()
            .map(|badge| badge.text.as_str())
            .collect();
        assert_eq!(texts, ["gelé", "x10"]);
        reset();
    }

    /// Les lignes de chaque onglet sont celles attendues, dans l'ordre, avec
    /// la valeur courante du jeu.
    #[test]
    fn each_tab_shows_its_own_settings() {
        let rows = |tab: Tab| -> Vec<(String, String)> {
            set(|s| {
                s.open = true;
                s.tab = tab;
            });
            page()
                .0
                .rows
                .iter()
                .map(|r| (r.label.clone(), r.value.clone()))
                .collect()
        };
        let labels =
            |tab: Tab| -> Vec<String> { rows(tab).into_iter().map(|(label, _)| label).collect() };
        assert_eq!(labels(Tab::Resources), ["Pièces", "Glands", "Coeurs"]);
        assert_eq!(labels(Tab::Gains), ["XP gagnée", "Pièces récoltées"]);
        let time = rows(Tab::Time);
        assert_eq!(time[0], ("Gel".to_owned(), "en marche".to_owned()));
        assert_eq!(time[1], ("Vitesse".to_owned(), "x1".to_owned()));
        assert_eq!(time[2].0, "Avance");
        assert_eq!(time[3].0, "Avance (minutes)");
        assert_eq!(
            &labels(Tab::Time)[4..],
            ["Durée animaux", "Durée attractions", "Durée décors"]
        );
        let progression = rows(Tab::Progression);
        assert_eq!(progression[0].0, "Niveau");
        assert_eq!(
            progression[1],
            ("Tutoriel".to_owned(), "Terminé".to_owned())
        );
        // L'onglet Session porte les préréglages et les actions générales.
        let session = labels(Tab::Session);
        assert_eq!(
            &session[..3],
            ["Profil jeu libre", "Temps x10", "Tout remettre à zéro"]
        );
        assert!(session.contains(&"Capture".to_owned()));
        assert!(session.contains(&"Réinitialiser".to_owned()));
        assert!(session.contains(&"Aide".to_owned()));
        // Titres de section : ils précèdent leurs lignes.
        assert_eq!(
            page().0.sections.len(),
            2,
            "onglet Session : préréglages puis session"
        );

        // Valeur courante dans le champ de saisie.
        set(|s| {
            s.open = true;
            s.tab = Tab::Resources;
        });
        let (layout, _) = page();
        assert_eq!(
            layout.rows[0].field.as_ref().map(|f| f.text.as_str()),
            Some("1500")
        );
    }

    /// Les unités et les bornes sont affichées à côté des champs.
    #[test]
    fn units_and_bounds_are_written_next_to_the_fields() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Time;
        });
        let (layout, _) = page();
        assert_eq!(layout.rows[3].unit, "min", "avance en minutes");
        assert_eq!(layout.rows[4].unit, "/", "diviseur de durée");
        assert_eq!(
            layout.rows[3].hint.contains("0…525 600"),
            true,
            "{}",
            layout.rows[3].hint
        );
        set(|s| {
            s.open = true;
            s.tab = Tab::Gains;
        });
        let (layout, _) = page();
        assert_eq!(layout.rows[0].unit, "x");
        assert!(
            layout.rows[0].hint.contains("1…10 000"),
            "{}",
            layout.rows[0].hint
        );
        assert!(
            layout.rows[0].hint.contains("défaut 1"),
            "{}",
            layout.rows[0].hint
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
        let (layout, hits) = page();
        install(&layout, hits);
        // Les cinq onglets sont cliquables et changent l'onglet affiché.
        for (index, tab) in Tab::ALL.iter().enumerate() {
            let point = center(layout.tabs[index].rect);
            assert!(retains_panel(point));
            assert!(matches!(press_at(point, 0), Click::Consumed));
            with(|s| assert_eq!(s.tab, *tab));
        }
        // Un clic sur un champ ouvre sa saisie avec la valeur courante.
        with(|s| s.tab = Tab::Resources);
        let (layout, hits) = page();
        install(&layout, hits);
        let field = layout.rows[0].field.as_ref().expect("champ des pièces");
        assert!(matches!(press_at(center(field.rect), 0), Click::Consumed));
        with(|s| {
            assert_eq!(s.edit.as_ref().map(|(f, _)| *f), Some(Field::Coins));
            assert_eq!(s.edit.as_ref().map(|(_, t)| t.as_str()), Some("1500"));
        });
        // Un clic sur le fond d'une ligne la sélectionne.
        with(|s| {
            s.edit = None;
            s.tab = Tab::Resources;
        });
        let (layout, hits) = page();
        install(&layout, hits);
        let row = &layout.rows[2];
        assert!(matches!(
            press_at(vec2(layout.rect.x + 6., row.rect.y + 4.), 0),
            Click::Consumed
        ));
        with(|s| assert_eq!(s.selected[Tab::Resources.index()], 2));
        // La croix ferme le panneau.
        let (layout, hits) = page();
        install(&layout, hits);
        assert!(matches!(press_at(center(layout.close), 0), Click::Consumed));
        with(|s| assert!(!s.open));
        reset();
    }

    /// Le bouton `?` de la barre de titre ouvre l'aide-mémoire, qui liste les
    /// touches et l'effet des réglages de l'onglet affiché.
    #[test]
    fn the_help_button_lists_the_keys_and_the_settings() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Time;
        });
        let (layout, hits) = page();
        assert!(layout.help.is_none(), "pas d'aide au départ");
        install(&layout, hits);
        assert!(matches!(
            press_at(center(layout.help_button), 0),
            Click::Consumed
        ));
        with(|s| assert!(s.help));
        let (layout, _) = page();
        let help = layout.help.as_ref().expect("aide affichée");
        let keys: Vec<&str> = help.lines.iter().map(|line| line.key.as_str()).collect();
        for key in [
            "F1",
            "Haut / Bas",
            "Gauche / Droite",
            "Entrée",
            "Espace",
            "Échap",
            "Ctrl+C",
        ] {
            assert!(keys.contains(&key), "touche {key} absente de l'aide");
        }
        let text: String = help
            .lines
            .iter()
            .map(|line| line.effect.clone())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            text.contains("Gel :"),
            "l'aide décrit les réglages : {text}"
        );
        assert!(text.contains("Vitesse :"), "{text}");
        // L'aide tient dans l'espace de référence.
        assert!(help.rect.bottom() <= 640., "{}", help.rect.bottom());
        assert!(help.rect.right() <= 960.);
        for line in &help.lines {
            assert!(
                line.effect_at[0] + body(&line.effect) <= help.rect.right() - 2.,
                "ligne d'aide trop large : {}",
                line.effect
            );
        }
        // La croix referme l'aide ; un clic ailleurs sur la fenêtre ne
        // déclenche rien du panneau caché (l'onglet ne change pas).
        let (layout, hits) = page();
        let cross = layout.help.as_ref().expect("aide").close;
        install(&layout, hits);
        assert!(matches!(
            press_at(center(layout.help_button), 0),
            Click::Consumed
        ));
        with(|s| {
            assert!(s.help, "un clic derrière l'aide ne la ferme pas");
            assert_eq!(s.tab, Tab::Time, "l'onglet caché n'a pas bougé");
        });
        let (layout, hits) = page();
        install(&layout, hits);
        assert!(matches!(press_at(center(cross), 0), Click::Consumed));
        with(|s| assert!(!s.help));
        reset();
    }

    /// Fermé, le panneau ne vole aucun clic : ni sur un onglet, ni sur un
    /// champ, ni ailleurs.
    #[test]
    fn a_closed_panel_lets_every_click_through() {
        set(|s| s.open = false);
        PANEL.with(|panel| panel.set(Rect::new(0., 0., 0., 0.)));
        HITS.with(|hits| hits.borrow_mut().clear());
        assert!(!retains_panel(vec2(100., 100.)));
        assert!(matches!(press_at(vec2(100., 100.), 0), Click::Pass));
        assert_eq!(grants(), [0, 0, 0]);
        // Fermé, la mise en page n'existe pas : aucun rectangle n'est retenu.
        assert!(!retains(vec2(300., 120.)));
        assert!(matches!(press(vec2(300., 120.)), Click::Pass));
        assert!(matches!(held(vec2(300., 120.)), Click::Pass));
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
        assert!(matches!(press_at(point, 0), Click::Consumed));
        assert_eq!(grants(), [1_000, 0, 0]);
        reset();
        HITS.with(|hits| hits.borrow_mut().clear());
        PANEL.with(|panel| panel.set(Rect::new(0., 0., 0., 0.)));
    }

    /// Un bouton maintenu répète son action après le délai, sans la
    /// journaliser deux fois : l'appui pose le premier pas, `held` les autres.
    #[test]
    fn a_held_button_repeats_its_action() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Resources;
        });
        let (layout, hits) = page();
        install(&layout, hits);
        let plus = layout.rows[0]
            .buttons
            .iter()
            .find(|b| b.label == "+")
            .expect("bouton +")
            .rect;
        let point = center(plus);
        // Appui : +1 000 une fois, la répétition est armée.
        assert!(matches!(press_at(point, 1_000), Click::Consumed));
        assert_eq!(grants()[0], 1_000);
        with(|s| {
            assert_eq!(
                s.pressed,
                Some(Action::Grant(Resource::Coins, 1_000, false))
            );
            assert_eq!(
                s.repeat,
                Some((
                    Action::Grant(Resource::Coins, 1_000, false),
                    1_000 + REPEAT_DELAY_MS
                ))
            );
        });
        // Avant le délai : rien de plus.
        assert!(matches!(held_at(point, 1_100), Click::Consumed));
        assert_eq!(grants()[0], 1_000);
        // Après le délai : un pas, puis un pas par période.
        assert!(matches!(held_at(point, 1_500), Click::Consumed));
        assert_eq!(grants()[0], 2_000);
        assert!(matches!(held_at(point, 1_501), Click::Consumed));
        assert_eq!(grants()[0], 2_000, "la période n'est pas écoulée");
        assert!(matches!(held_at(point, 1_600), Click::Consumed));
        assert_eq!(grants()[0], 3_000);
        // Relâchement : plus rien.
        released();
        assert!(matches!(held_at(point, 9_000), Click::Consumed));
        assert_eq!(grants()[0], 3_000);
        reset();
    }

    /// Les boutons de l'onglet Temps agissent sur l'horloge de jeu.
    #[test]
    fn the_time_tab_buttons_move_freeze_and_speed_the_clock() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Time;
        });
        let (layout, hits) = page();
        install(&layout, hits);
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
            press_at(center(button(&layout, "Geler")), 0),
            Click::Consumed
        ));
        let frozen = with(|s| s.frozen.expect("horloge gelée"));
        assert!(matches!(
            press_at(center(button(&layout, "+24 h")), 0),
            Click::Consumed
        ));
        assert_eq!(game_time(u64::MAX), frozen + 86_400_000);
        // x60 : le multiplicateur est posé tel quel.
        assert!(matches!(
            press_at(center(button(&layout, "x60")), 0),
            Click::Consumed
        ));
        with(|s| assert_eq!(s.speed, 60));
        // Dégeler rend l'horloge au temps réel, depuis l'instant atteint.
        let (layout, hits) = page();
        install(&layout, hits);
        assert!(matches!(
            press_at(center(button(&layout, "Dégeler")), 0),
            Click::Consumed
        ));
        with(|s| assert_eq!(s.frozen, None));
        // L'option retenue est marquée « active » : x60 est en surbrillance.
        let (layout, _) = page();
        let speed = layout
            .rows
            .iter()
            .find(|row| row.label == "Vitesse")
            .expect("ligne Vitesse");
        assert_eq!(speed.value, "x60");
        assert_eq!(
            speed
                .buttons
                .iter()
                .find(|b| b.label == "x60")
                .map(|b| b.tone),
            Some(Tone::Active)
        );
        reset();
    }

    /// Le clavier déplace la ligne sélectionnée et ajuste sa valeur.
    #[test]
    fn the_keyboard_walks_rows_and_adjusts_values() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Time;
        });
        let view = view();
        // Bas / Haut : la sélection fait le tour des lignes de l'onglet.
        assert!(matches!(navigate(&view, Nav::Down), Click::Consumed));
        with(|s| assert_eq!(s.selected[Tab::Time.index()], 1));
        assert!(matches!(navigate(&view, Nav::Up), Click::Consumed));
        assert!(matches!(navigate(&view, Nav::Up), Click::Consumed));
        with(|s| {
            assert_eq!(
                s.selected[Tab::Time.index()],
                6,
                "le tour revient sur la dernière ligne"
            );
        });
        // Gauche / Droite sur « Vitesse » : les valeurs proposées.
        with(|s| s.selected[Tab::Time.index()] = 1);
        assert!(matches!(navigate(&view, Nav::Right), Click::Consumed));
        with(|s| assert_eq!(s.speed, 2));
        assert!(matches!(navigate(&view, Nav::Right), Click::Consumed));
        with(|s| assert_eq!(s.speed, 10));
        assert!(matches!(navigate(&view, Nav::Left), Click::Consumed));
        with(|s| assert_eq!(s.speed, 2));
        // Gauche / Droite sur un champ : le diviseur monte et descend.
        with(|s| s.selected[Tab::Time.index()] = 4);
        assert!(matches!(navigate(&view, Nav::Right), Click::Consumed));
        with(|s| assert_eq!(s.animal_div, 2));
        assert!(matches!(navigate(&view, Nav::Left), Click::Consumed));
        with(|s| assert_eq!(s.animal_div, 1));
        // Une ligne sans réglage (Gel) ne bouge pas avec Gauche / Droite.
        with(|s| s.selected[Tab::Time.index()] = 0);
        assert!(matches!(navigate(&view, Nav::Left), Click::Consumed));
        with(|s| assert_eq!(s.frozen, None));
        // Entrée sur un champ ouvre sa saisie.
        with(|s| s.selected[Tab::Time.index()] = 3);
        assert!(matches!(navigate(&view, Nav::Enter), Click::Consumed));
        with(|s| {
            assert_eq!(s.edit.as_ref().map(|(f, _)| *f), Some(Field::Advance));
            s.edit = None;
        });
        // Espace bascule le gel (seul réglage à deux états de la ligne).
        with(|s| s.selected[Tab::Time.index()] = 0);
        assert!(matches!(navigate(&view, Nav::Space), Click::Consumed));
        with(|s| assert!(s.frozen.is_some(), "Espace gèle l'horloge"));
        assert!(matches!(navigate(&view, Nav::Space), Click::Consumed));
        with(|s| assert_eq!(s.frozen, None, "Espace dégèle l'horloge"));
        // Entrée sur « Sauter le tuto » produit la commande attendue.
        with(|s| {
            s.tab = Tab::Progression;
            s.selected[Tab::Progression.index()] = 0;
        });
        assert_eq!(
            navigate(
                &View {
                    stage: "Outils",
                    ..view
                },
                Nav::Enter
            ),
            Click::Consumed,
            "la ligne Niveau a un champ : Entrée ouvre la saisie"
        );
        with(|s| {
            s.edit = None;
            s.selected[Tab::Progression.index()] = 1;
        });
        assert_eq!(
            navigate(
                &View {
                    stage: "Outils",
                    ..view
                },
                Nav::Enter
            ),
            Click::Command(Command::SkipTutorial)
        );
        reset();
    }

    /// La ligne sélectionnée et la ligne survolée décident de l'aide du pied.
    #[test]
    fn the_footer_describes_the_selected_row() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Gains;
            s.selected[Tab::Gains.index()] = 1;
        });
        let (layout, _) = page();
        let hint: String = layout
            .footer
            .hint
            .iter()
            .map(|(line, _)| line.clone())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(hint.contains("Pièces récoltées"), "{hint}");
        assert!(hint.contains("défaut 1"), "{hint}");
        // Le rappel des touches est présent.
        assert!(
            layout.footer.keys.contains("Haut/Bas"),
            "{}",
            layout.footer.keys
        );
        assert!(
            layout.footer.keys.contains("[?] aide"),
            "{}",
            layout.footer.keys
        );
        // Survol : la ligne sous le pointeur l'emporte sur la sélection.
        let row = layout.rows[0].clone_rect();
        let (hovered, _) = page_at(center(row));
        let hint: String = hovered
            .footer
            .hint
            .iter()
            .map(|(line, _)| line.clone())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(hint.contains("XP gagnée"), "{hint}");
        reset();
    }

    /// La molette change d'onglet, dans les deux sens, en boucle.
    #[test]
    fn the_wheel_changes_the_tab() {
        assert_eq!(wheel_tab(Tab::Resources, 1.), Tab::Gains);
        assert_eq!(wheel_tab(Tab::Session, 1.), Tab::Resources);
        assert_eq!(wheel_tab(Tab::Resources, -1.), Tab::Session);
        assert_eq!(wheel_tab(Tab::Time, -1.), Tab::Gains);
        // Un badge signale l'onglet qui porte un réglage actif.
        set(|s| {
            s.open = true;
            s.tab = Tab::Resources;
            s.xp_mult = 10;
        });
        let (layout, _) = page();
        let badges: Vec<bool> = layout.tabs.iter().map(|t| t.badge).collect();
        assert_eq!(badges, [false, true, false, false, false]);
        set(|s| {
            s.open = true;
            s.tab = Tab::Resources;
            s.coins = 1_000;
        });
        let (layout, _) = page();
        assert!(layout.tabs[0].badge, "l'onglet Ressources porte un badge");
        reset();
    }

    /// Les préréglages n'utilisent que les réglages existants du panneau.
    #[test]
    fn the_presets_use_the_existing_settings_only() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Session;
        });
        let start = view();
        // « Profil jeu libre » : niveau 10, 50 000 pièces, 1 000 glands.
        assert_eq!(
            preset_apply(Preset::FreePlay, &start),
            Click::Command(Command::SetLevel(10))
        );
        assert_eq!(
            grants(),
            [48_500, 978, 0],
            "la différence avec le solde visé"
        );
        // « Temps x10 » : la même action que le bouton x10 de l'onglet Temps.
        assert_eq!(preset_apply(Preset::FastTime, &start), Click::Consumed);
        with(|s| assert_eq!(s.speed, 10));
        // « Tout remettre à zéro » : plus aucun réglage de session.
        assert_eq!(preset_apply(Preset::ResetAll, &start), Click::Consumed);
        with(|s| {
            assert!(s.at_defaults());
            assert_eq!(s.speed, 1);
            assert_eq!(s.tab, Tab::Session, "l'onglet ne change pas");
        });
        // Le préréglage « Tout remettre à zéro » est grisé quand il n'y a rien
        // à remettre : le bouton est désactivé.
        let (layout, _) = page();
        let row = layout
            .rows
            .iter()
            .find(|row| row.label == "Tout remettre à zéro")
            .expect("ligne du préréglage");
        assert_eq!(row.buttons[0].tone, Tone::Disabled);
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
        // Valeurs bornées : multiplicateur 1…10 000, niveau 1…99, avance 0…un an.
        assert_eq!(parse(Field::XpMult, "0", &view), Effect::Mult(Gain::Xp, 1));
        assert_eq!(
            parse(Field::XpMult, "99999", &view),
            Effect::Mult(Gain::Xp, 10_000)
        );
        assert_eq!(
            parse(Field::Div(Kind::Decoration), "-3", &view),
            Effect::Div(Kind::Decoration, 1)
        );
        assert_eq!(parse(Field::Level, "0", &view), Effect::Level(1));
        assert_eq!(parse(Field::Level, "999", &view), Effect::Level(99));
        assert_eq!(parse(Field::Advance, "-10", &view), Effect::Advance(0));
        assert_eq!(
            parse(Field::Advance, "99999999", &view),
            Effect::Advance(MAX_ADVANCE_MINUTES * MINUTE)
        );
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
        let (layout, hits) = page();
        install(&layout, hits);
        let field = layout.rows[0].field.as_ref().expect("champ de l'XP");
        assert_eq!(field.text, "10");
        assert!(matches!(press_at(center(field.rect), 0), Click::Consumed));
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

    /// La copie d'une ligne donne libellé, valeur et unité.
    #[test]
    fn copying_a_row_writes_its_label_and_value() {
        set(|s| {
            s.open = true;
            s.tab = Tab::Time;
            s.selected[Tab::Time.index()] = 1;
        });
        assert_eq!(copy_text(&view()), Some("Vitesse = x1".to_owned()));
        with(|s| s.selected[Tab::Time.index()] = 4);
        assert_eq!(
            copy_text(&view()),
            Some("Durée animaux = 1 /".to_owned()),
            "le champ donne sa valeur courante"
        );
        reset();
    }

    /// L'aide-mémoire et le pied n'écrivent que des caractères que la police
    /// du jeu sait dessiner (ASCII, accents, `…`).
    #[test]
    fn every_panel_text_uses_the_font_glyphs() {
        fn supported(c: char) -> bool {
            c.is_ascii() || "éèàçùôîêëïâûÉÈÀÇÙÔÎÊËÏÂÛ…".contains(c)
        }
        for tab in Tab::ALL {
            set(|s| {
                s.open = true;
                s.tab = tab;
            });
            let (layout, _) = page();
            let mut texts = vec![
                layout.title.clone(),
                layout.version.clone(),
                layout.status.clone(),
                layout.tab_count.clone(),
                layout.footer.keys.clone(),
            ];
            texts.extend(layout.footer.hint.iter().map(|(line, _)| line.clone()));
            texts.extend(layout.badges.iter().map(|badge| badge.text.clone()));
            texts.extend(layout.tabs.iter().map(|t| t.label.clone()));
            texts.extend(layout.sections.iter().map(|s| s.title.clone()));
            for row in &layout.rows {
                texts.push(row.label.clone());
                texts.push(row.value.clone());
                texts.push(row.unit.clone());
                texts.push(row.hint.clone());
                texts.extend(row.buttons.iter().map(|b| b.label.clone()));
                if let Some(field) = &row.field {
                    texts.push(field.text.clone());
                }
            }
            for text in texts {
                for c in text.chars() {
                    assert!(
                        supported(c),
                        "onglet {} : caractère {c:?} hors police dans {text:?}",
                        tab.title()
                    );
                }
            }
        }
    }

    /// Le champ suivant d'un onglet, comme le fait `Tab` pendant une saisie.
    fn tab_fields_next(tab: Tab, field: Field) -> Option<Field> {
        let order = fields(tab);
        let at = order.iter().position(|f| *f == field)?;
        order.get((at + 1) % order.len()).copied()
    }

    impl Row {
        fn clone_rect(&self) -> Rect {
            self.rect
        }
    }
}
