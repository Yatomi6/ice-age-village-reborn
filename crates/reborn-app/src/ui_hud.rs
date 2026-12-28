//! HUD du village, 1:1 depuis les fiches `P=0` décodées (C27).
//!
//! Source : `research/68-hud-1to1.md` (dossier C27), complété par
//! `research/63-hud-code.md` (C19) et `research/64-ui-panneaux.md`.
//! Adresses citées en espace Ghidra (`vaddr + 0x100000`). Chaque constante
//! porte son adresse et sa confiance (élevée / M moyenne / B basse).
//!
//! Repère : coordonnées **logiques** de hauteur 640, largeur
//! `tronc(W_écran × 640 / H_écran)`. Conversion physique : `× H_écran / 640`
//! sur les deux axes (`743f98`, `74409c`, `73f004`, `4c135c`, élevée).
//! Les éléments ancrés à droite reçoivent `Δ = largeur_logique − 960`
//! (`4c135c` : `UI[824] = largeur_logique / 960.0` ; ancrage mesuré sur
//! captures, confiance M, §1 de 68).
//!
//! Les ressources non rapprochées dans C27 (sprites 903, 501, 500, 200, 201,
//! 202) gardent le skin client actuel à leur emplacement et sont signalées.

use super::ui_reborn::{
    button, color, fit_label, focus, localized, Bounds, ButtonState, GREEN, MIN_LABEL_SCALE,
};
use super::*;

/// Hauteur logique de référence (`743f98`, `74409c`, élevée).
pub(super) const LOGICAL_HEIGHT: f32 = 640.0; // 743f98/74409c, élevée

/// Hauteur logique par résolution — table **prouvée** `743f98` (research/68 §1,
/// élevée) : 768 pour 1024×768 et 2048×1536, 720 pour 1024×720 et 1280×960,
/// 640 ailleurs. La correspondance se fait sur les pixels arrondis : convention
/// du client, hors table toute autre taille retombe sur 640.
pub(super) fn logical_height_for(width: f32, height: f32) -> f32 {
    match (width.round() as u32, height.round() as u32) {
        (1024, 768) | (2048, 1536) => 768.,
        (1024, 720) | (1280, 960) => 720.,
        _ => LOGICAL_HEIGHT,
    }
}

/// **Adaptation du client** (fenêtre étroite, SRC04 « marges en fenêtre
/// étroite »), absente de `743f98` : la hauteur logique est relevée pour que
/// la largeur logique (`tronc(W × LH / H)`) ne descende pas sous la largeur
/// de référence 960 et que la rangée ancrée à droite reste dans le cadre.
fn narrow_window_floor(width: f32, height: f32) -> f32 {
    (REFERENCE_LOGICAL_WIDTH * height / width.max(1.0)).ceil()
}

/// **Adaptation du client** (C29 §2.1, mesure unique 1168×730, confiance M) :
/// la rangée haute est recentrée de la moitié du surplus `delta`. Les éléments
/// ancrés à droite (menu, STUFF, colonne d'actions) gardent l'ancrage décodé
/// `x_fiche + delta` (`4c135c`, research/68 §1, M).
fn top_row_inset(delta: f32) -> f32 {
    delta.max(0.) * 0.5
}

/// Ancrage à droite **décodé** (`4c135c` : `x_fiche + Δ`, research/68 §1, M).
fn anchored_right(x: f32, delta: f32) -> f32 {
    x + delta
}

/// Largeur logique de référence des ancrages (`4c135c`, élevée).
pub(super) const REFERENCE_LOGICAL_WIDTH: f32 = 960.0; // 4c135c, élevée
/// Bornes de fondu (`1658794` = 255.0, `1658798` = 500.0, élevée).
const FADE_SPAN: f32 = 500.0; // 1658798, élevée
const FADE_LEVEL: f32 = 255.0; // 1658794, élevée
/// Valeur initiale de `UI[a00]` et `UI[a04]` (`5e0850`, élevée).
pub(super) const FADE_INIT: f32 = -500.0; // 5e0850, élevée

/// État du HUD (curseurs décodés).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HudState {
    /// `UI+a28` : tiroir gauche GOALS basculé par le bouton 52 (`4e3858`, M).
    pub goals_open: bool,
    /// `UI+a27` : tiroir droit STUFF basculé par le bouton 79 (`4e3b1c`, M).
    pub tools_open: bool,
    /// `UI+a00` : compteur de fondu, `5e0850` l'initialise à −500 (élevée).
    pub a00: f32,
    pub diagnostics: bool,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            goals_open: false,
            tools_open: false,
            a00: FADE_INIT,
            diagnostics: false,
        }
    }
}

#[allow(dead_code)] // appelés par l'intégration main.rs (tiroirs, changement de monde)
impl HudState {
    /// Bascule le tiroir gauche (`UI+a28`) une seule fois et renvoie son état.
    pub(super) fn toggle_goals(&mut self) -> bool {
        self.goals_open = !self.goals_open;
        self.goals_open
    }

    /// Bascule le tiroir droit (`UI+a27`) une seule fois et renvoie son état.
    pub(super) fn toggle_tools(&mut self) -> bool {
        self.tools_open = !self.tools_open;
        self.tools_open
    }

    /// Ferme les deux tiroirs sans toucher au fondu `UI+a00`. À appeler par le
    /// client lors d'un changement de monde (C51) : une destination hors du
    /// village ne doit pas rouvrir les tiroirs restés ouverts.
    pub(super) fn close_drawers(&mut self) {
        self.goals_open = false;
        self.tools_open = false;
    }
}

/// Pas de décroissance du fondu : `UI[a00] = UI[a00] − UI[cc0]` à chaque
/// passe (`5c3df0`, élevée, `research/68` §5). Le client transmet ici un delta
/// en secondes et retient une unité par milliseconde.
///
/// **Hypothèse isolée** : la valeur de `UI[cc0]` pour un delta donné n'est pas
/// prouvée (`research/68` §5 : le pas reste à confirmer, propriétaire RG1).
/// Toute la temporisation du fondu passe par cette seule constante ; un tick
/// différent n'affecte ni les bornes `name_alpha`/`xp_alpha` ni les seuils.
pub(super) const FLASH_DECAY_PER_SECOND: f32 = 1000.0;

/// Durée supposée d'un fondu complet, de `FADE_SPAN` (500) à `FADE_INIT`
/// (−500) : `600 / 1000` = 1,0 s. Le nom ne redevient pleinement visible
/// qu'à la fin (voir `name_alpha`), la barre XP disparaît dès la moitié.
pub(super) const FLASH_DURATION_S: f32 = (FADE_SPAN - FADE_INIT) / FLASH_DECAY_PER_SECOND;

// Horloge du client en millisecondes. Le pas original reste à confirmer (RG1).
// Un gain relance le fondu, y compris si le niveau change et que l’XP repart à zéro.
// Le temps est injecté (`seconds`), comme pour le reste du cœur : le client ne
// lit pas l'horloge ici.
#[derive(Default)]
pub(super) struct ProgressFlash(Option<(u32, u64)>);
impl ProgressFlash {
    pub fn tick(&mut self, state: &mut HudState, progress: (u32, u64), seconds: f32) {
        if self.0.replace(progress).is_some_and(|last| progress > last) {
            state.a00 = FADE_SPAN;
        } else {
            // `f32::max` renvoie l'autre opérande sur NaN : un delta non
            // numérique ne fait pas avancer le fondu. Un delta infini le
            // termine (`FADE_INIT`).
            let step = seconds.max(0.) * FLASH_DECAY_PER_SECOND;
            state.a00 = (state.a00 - step).max(FADE_INIT);
        }
    }
}

/// Fondu du nom : `255 × borne(−UI[a00]/500, 0, 1)` avec les bornes du code
/// `49a844–4a9cac` (élevée) : plein sous −500, linéaire de −499 à 0, nul au-delà.
pub(super) fn name_alpha(a00: f32) -> f32 {
    if a00 <= -FADE_SPAN {
        FADE_LEVEL
    } else if a00 <= 0.0 {
        FADE_LEVEL * (-a00) / FADE_SPAN
    } else {
        0.0
    }
}

/// Fondu de la barre XP : `4c3df0–4c3e30` et `4c4568–4c4578` (élevée) :
/// linéaire de 1 à 500, plein au-delà, nul sinon.
pub(super) fn xp_alpha(a00: f32) -> f32 {
    if a00 > FADE_SPAN {
        FADE_LEVEL
    } else if a00 > 0.0 {
        FADE_LEVEL * a00 / FADE_SPAN
    } else {
        0.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HudLayout {
    /// Hauteur logique retenue pour cette fenêtre (`743f98`, élevée).
    pub logical_height: f32,
    /// Échelle écran `s = H_écran / hauteur_logique` (`74409c`, élevée).
    pub scale: f32,
    /// Largeur logique `tronc(W × hauteur_logique / H)` (`74409c`, élevée).
    pub logical_width: f32,
    /// Décalage d'ancrage à droite : largeur_logique − 960 (4c135c, M).
    pub delta: f32,
    pub width: f32,
    pub height: f32,

    // ---- Fiches P=0, coordonnées logiques (boîte = fiche + ancre de frame).
    // research/68-hud-1to1.md §4 (élevée) ; ancrage à droite Δ (§1, M).
    /// Fiche 0, frame 539, (441,0) → boîte (7,0) 869×57 (élevée).
    pub top_bar: Bounds,
    /// Fiche 7, frame 269, (7,0) → (9,0) 232×57 (élevée).
    pub top_bar_left: Bounds,
    /// Fiche 5, frame 3, (683,0) → (464,0) 428×57 (élevée).
    pub top_bar_right: Bounds,
    /// Fiche 8, frame 64, (21,10) → fond XP (23,10) 208×33 (élevée).
    pub xp_bar: Bounds,
    /// Fiche 9 : zone XP (31,9) 200×36 (élevée).
    pub xp_zone: Bounds,
    /// Fiche 10, texte (59,13) 170×28 (élevée).
    pub player_name: Bounds,
    /// Fiche 12, frame 1, (31,26) → pastille (7,2) 50×48 (élevée).
    pub level_badge: Bounds,
    /// Fiche 16, texte (17,17) 30×23 (élevée).
    pub level: Bounds,
    /// Fiche 67, frame 159/var 162, (335,27) → bouton VIP (272,11) 132×32 (M).
    pub vip: Bounds,
    /// Fiche 69, texte VIP (272,12) 132×32 (M).
    pub vip_label: Bounds,
    /// Fiche 95, frame 187/var 189, (467,33) → médaillon (416,−18) 102×102 (M).
    pub avatar: Bounds,
    /// Fiche 59, texte pièces (558,18) 122×20 (élevée).
    pub coins: Bounds,
    /// Fiche 6, frame 45/var 312, (696,28) → `+` gauche (680,11) 33×34 (élevée).
    pub coins_plus: Bounds,
    /// Fiche 60, texte glands (745,18) 110×20 (élevée).
    pub acorns: Bounds,
    /// Fiche 11, frame 45/var 312, (870,28) → `+` droite (854,11) 33×34 (élevée).
    pub acorns_plus: Bounds,
    /// Fiche 74, frame 271/var 272, (928,32) → menu (900,6) 58×53 (élevée).
    pub menu: Bounds,
    /// Fiche 52, frame 20/var 21, (60,587) → GOALS (10,536) 100×100 (élevée).
    pub goals: Bounds,
    /// Fiche 58, texte GOALS (16,606) 88×19 (élevée).
    pub goals_label: Bounds,
    /// Fiche 55, frame 489, (96,556) → badge quêtes (71,530) 53×53 (élevée).
    pub goals_badge: Bounds,
    /// Fiche 56, texte badge (78,542) 41×37 (élevée).
    pub goals_badge_text: Bounds,
    /// Fiche 79, frame 6/var 5, (899,583) → STUFF (850+Δ,532) 100×100 (M).
    pub stuff: Bounds,
    /// Fiche 82, texte STUFF (859+Δ,599) 80×24 (M).
    pub stuff_label: Bounds,
    /// Fiche 57, clip de la colonne d'actions (849+Δ,99) 102×458 (M).
    pub actions_clip: Bounds,
    /// Fiches 87/85/83/99/91 : 5 actions 99×88 (Shop, Breeding, Collection,
    /// Social, Menu) à (850+Δ, y) (élevée sur les données, M sur Δ).
    pub actions: [Bounds; 5],
    /// Fiches 90/86/84/100/98 : libellés 82×19 (M sur Δ).
    pub action_labels: [Bounds; 5],
    // ---- Héritage client C9/C20, hors P=0 (C27 §9), conservé tel quel.
    // Coordonnées dans le canevas historique 938×522 (`Viewport::hud`).
    pub zoom_out: Bounds,
    pub zoom_in: Bounds,
    pub fullscreen: Bounds,
    pub footer: Bounds,
}

/// Boîte logique → pixels physiques (`x_px = x_log × s`, `73f004`/`74409c`).
impl HudLayout {
    pub fn new(width: f32, height: f32) -> Self {
        let height = height.max(1.0);
        let width = width.max(1.0);
        // Constante prouvée `743f98`, puis plancher client en fenêtre étroite.
        let logical_height =
            logical_height_for(width, height).max(narrow_window_floor(width, height));
        let dy = logical_height - LOGICAL_HEIGHT;
        let scale = height / logical_height; // 74409c, élevée
                                             // 74409c : tronc(w_phys × hauteur_logique / h_phys), élevée.
        let logical_width = (width * logical_height / height).trunc();
        // 4c135c : Δ = largeur_logique − 960 (ancrage à droite, mesuré, M).
        let delta = logical_width - REFERENCE_LOGICAL_WIDTH;
        // Adaptation client C29 §2.1 : la rangée haute est recentrée de
        // `inset = Δ/2` ; le menu et les éléments ancrés à droite gardent
        // l'ancrage décodé `x_fiche + Δ`. Les deux règles sont distinctes.
        let inset = top_row_inset(delta);
        let top = |x: f32, y, w, h| Bounds {
            x: x + inset,
            y,
            w,
            h,
        };
        let bottom = |x: f32, y: f32, w: f32, h: f32| Bounds { x, y: y + dy, w, h };
        let actions = [
            bottom(850. + delta, 93., 99., 91.),  // fiche 87, Shop (élevée)
            bottom(850. + delta, 183., 99., 88.), // fiche 85, Breeding (élevée)
            bottom(850. + delta, 271., 99., 88.), // fiche 83, Collection (élevée)
            bottom(850. + delta, 359., 99., 88.), // fiche 99, Social (élevée)
            bottom(850. + delta, 444., 99., 88.), // fiche 91, Menu (élevée)
        ];
        let action_labels = [
            bottom(860. + delta, 163., 82., 19.), // fiche 90, élevée
            bottom(858. + delta, 251., 82., 19.), // fiche 86, élevée
            bottom(858. + delta, 338., 82., 19.), // fiche 84, élevée
            bottom(858. + delta, 432., 82., 19.), // fiche 100, élevée
            bottom(858. + delta, 510., 82., 19.), // fiche 98, élevée
        ];
        // Héritage client (pourcentages C9/C20), hors fiches P=0.
        let area = |values| Bounds::percent(938., 522., values);
        Self {
            logical_height,
            scale,
            logical_width,
            delta,
            width,
            height,
            top_bar: top(7., 0., 869., 57.),      // fiche 0, élevée
            top_bar_left: top(9., 0., 232., 57.), // fiche 7, élevée
            top_bar_right: top(464., 0., 428., 57.), // fiche 5, élevée
            xp_bar: top(23., 10., 208., 33.),     // fiche 8, élevée
            xp_zone: top(31., 9., 200., 36.),     // fiche 9, élevée
            player_name: top(59., 13., 170., 28.), // fiche 10, élevée
            level_badge: top(7., 2., 50., 48.),   // fiche 12, élevée
            level: top(17., 17., 30., 23.),       // fiche 16, élevée
            vip: top(248., 5., 155., 45.),        // fiche 67, M
            vip_label: top(296., 12., 104., 32.), // fiche 69, élevée
            avatar: top(416., -18., 102., 102.),  // fiche 95, M
            coins: top(558., 18., 122., 20.),     // fiche 59, élevée
            coins_plus: top(680., 11., 33., 34.), // fiche 6, élevée
            acorns: top(745., 18., 110., 20.),    // fiche 60, élevée
            acorns_plus: top(854., 11., 33., 34.), // fiche 11, élevée
            menu: Bounds {
                x: anchored_right(900., delta),
                y: 6.,
                w: 58.,
                h: 53.,
            }, // fiche 74, ancre droite décodée, élevée
            goals: bottom(10., 536., 100., 100.), // fiche 52, élevée
            goals_label: bottom(16., 606., 88., 19.), // fiche 58, élevée
            goals_badge: bottom(71., 530., 53., 53.), // fiche 55, élevée
            goals_badge_text: bottom(78., 542., 41., 37.), // fiche 56, élevée
            stuff: bottom(850. + delta, 532., 100., 100.),
            stuff_label: bottom(859. + delta, 599., 80., 24.),
            actions_clip: bottom(849. + delta, 99., 102., 458.),
            actions,
            action_labels,
            zoom_out: area([87.0, 73.0, 4.8, 8.5]), // hérité C9, hors P=0
            zoom_in: area([92.5, 73.0, 4.8, 8.5]),  // hérité C9, hors P=0
            fullscreen: area([94.7, 63.8, 4.8, 8.5]), // hérité C9, hors P=0
            footer: area([14.0, 96.2, 72.0, 1.8]),  // hérité C20, hors P=0
        }
    }

    /// Projette une boîte logique en pixels physiques (`× s`).
    pub fn px(&self, logical: Bounds) -> Bounds {
        Bounds {
            x: logical.x * self.scale,
            y: logical.y * self.scale,
            w: logical.w * self.scale,
            h: logical.h * self.scale,
        }
    }

    /// Bornes incluses : `[a−2, a+w+2] × [b−2, b+h+2]` (`6642c0`/`663d7c`,
    /// élevée) ; élargissement de 10 en X pour 52,79,83,85,87,91,99 quand
    /// `*1982e88 = 0` (branche statique, élevée sur le code, non vérifiée à
    /// l'exécution). Borné à la zone logique du HUD.
    pub fn hit(&self, visual: Bounds, widen_x: f32) -> Bounds {
        let x0 = (visual.x - 2. - widen_x).max(0.);
        let y0 = (visual.y - 2.).max(0.);
        let x1 = (visual.x + visual.w + 2. + widen_x).min(self.logical_width);
        let y1 = (visual.y + visual.h + 2.).min(self.logical_height);
        Bounds {
            x: x0,
            y: y0,
            w: (x1 - x0).max(0.),
            h: (y1 - y0).max(0.),
        }
    }

    pub fn journal(&self) -> Bounds {
        Bounds {
            y: self.goals.y - 115.,
            w: 265.,
            h: 78.,
            ..self.goals
        }
    }

    pub fn action_hits(&self) -> [Bounds; 5] {
        std::array::from_fn(|i| self.hit(self.actions[i], 10.))
    }

    /// Hitboxes logiques des contrôles visibles, dans l'ordre de priorité du
    /// dessin (dernier = dessus).
    pub fn controls(&self, state: &HudState) -> Vec<Bounds> {
        // Ordre de dessin (68 §9) : barre haute, avatar, bas GOALS/STUFF,
        // puis colonne d'actions. Priorité décodée des actions (5e05ac,
        // visite en ordre inverse des boutons) : 83 < 85 < 87 < 91 < 99,
        // soit les indices 2, 1, 0, 4, 3 (le dernier est au-dessus).
        let mut out = vec![
            self.hit(self.vip, 0.),
            self.hit(self.coins_plus, 0.),
            self.hit(self.acorns_plus, 0.),
            self.hit(self.menu, 0.),
            self.hit(self.avatar, 0.),
            self.hit(self.goals, 10.),
            self.hit(self.stuff, 10.),
        ];
        if state.goals_open {
            out.push(self.journal());
        }
        if state.tools_open {
            let hits = self.action_hits();
            for index in [2usize, 1, 0, 4, 3] {
                out.push(hits[index]);
            }
        }
        out
    }

    /// Héritage client hors P=0, boîtes dans le canevas 938×522.
    pub fn legacy_controls(&self) -> [Bounds; 3] {
        [self.zoom_out, self.zoom_in, self.fullscreen]
    }

    /// Boîte logique → canevas de scène 938×522 (inverse de `Viewport::hud`).
    /// Les bords hors canevas sont bornés comme `Node::Boxed`.
    pub fn scene_rect(&self, logical: Bounds, window: [u32; 2]) -> RenderRect {
        let px = self.px(logical);
        let (scale, offset) = letterbox(window);
        let map = |origin: f32, size: f32, o: f32, max: f32| {
            let start = ((origin - o) / scale).clamp(0., max);
            let end = ((origin + size - o) / scale).clamp(0., max);
            (start, (end - start).max(0.))
        };
        let (x, w) = map(px.x, px.w, offset[0], 938.);
        let (y, h) = map(px.y, px.h, offset[1], 522.);
        RenderRect {
            origin: [x, y],
            size: [w, h],
        }
    }
}

/// Échelle et décalage de `Viewport::hud` (938×522 centré, uniforme).
pub(super) fn letterbox(window: [u32; 2]) -> (f32, [f32; 2]) {
    let w = window[0].max(1) as f32;
    let h = window[1].max(1) as f32;
    let scale = (w / 938.).min(h / 522.);
    (scale, [(w - 938. * scale) * 0.5, (h - 522. * scale) * 0.5])
}

/// Tiroirs GOALS (gauche) et STUFF (droit) : clés prouvées (élevée) et
/// ajustements de largeur/échelle (`59b140–59b260`, `599cb0–599e08`, élevée).
const GOALS_KEY: &str = "MessageHUD_Quest";
const STUFF_KEY: &str = "MessageHUD_Tools";
fn drawer_style(goals: bool, width: f32, mode: Option<u32>) -> (f32, f32) {
    if goals {
        (if mode == Some(12) { width - 2. } else { width }, 0.7)
    } else {
        (width, if mode == Some(6) { 0.9 } else { 1. })
    }
}

fn action_clip(rect: Option<Rect>) {
    let clip = rect.map(|r| {
        let dpi = screen_dpi_scale();
        (
            (r.x * dpi).floor() as i32,
            (r.y * dpi).floor() as i32,
            (r.w * dpi).ceil() as i32,
            (r.h * dpi).ceil() as i32,
        )
    });
    // SAFETY: appel synchrone sur le thread de rendu, sans conserver
    // de référence au contexte entre deux commandes Macroquad.
    unsafe { macroquad::window::get_internal_gl().quad_gl.scissor(clip) }
}

// research/63-hud-code.md, 5a9cb0/646818/4663ec (élevée).
// Une unité de quatre octets correspond ici à un scalaire Unicode.
fn hud_name(name: Option<&str>, lang: &HashMap<String, String>) -> Option<String> {
    let Some(value) = name.filter(|s| !s.trim().is_empty()) else {
        return localized(lang, "MessageHUD_Name");
    };
    let mut chars = value.chars();
    let mut short: String = chars.by_ref().take(7).collect();
    if chars.next().is_some() {
        short.push_str("...");
    }
    Some(short)
}

// research/63-hud-code.md, 59abd4–59ac0c, 5c3d6c–5c3dc8 et
// 5c48e4–5c4978 (élevée). Zone utile fiche 9 (31,9) 200×36 ; texte
// `x + tronc(L/2) + 5, Y + 2` ; niveau 1 et niveau 2 à 0 % omis.
fn xp_geometry(layout: &HudLayout, level: u32, fraction: f32) -> (Bounds, Option<u32>, [f32; 2]) {
    // Une valeur non finie (NaN) est ramenée à 0 ; ±∞ sont bornés.
    let ratio = if fraction.is_nan() {
        0.
    } else {
        fraction.clamp(0., 1.)
    };
    let zone = layout.xp_zone;
    let fill = Bounds {
        x: zone.x,
        y: zone.y,
        w: (zone.w * ratio).trunc(),
        h: zone.h,
    };
    let percent = (100. * ratio).trunc() as u32;
    let visible = level != 1 && (level != 2 || percent != 0);
    let pen = [zone.x + (zone.w / 2.).trunc() + 5., zone.y + zone.h * 0.75];
    (fill, visible.then_some(percent), pen)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_hud(
    layout: HudLayout,
    view: Viewport,
    skin: &textures::Skin<'_>,
    atlases: &[Atlas],
    font: Option<&RenderFont>,
    lang: &HashMap<String, String>,
    name: Option<&str>,
    level: u32,
    coins: impl std::fmt::Display,
    acorns: impl std::fmt::Display,
    goals_count: usize,
    quest_title: Option<&str>,
    xp_fraction: Option<f32>,
    state: &HudState,
    controls: &scene_ui::Controls,
) -> bool {
    let mut clips = ui_reborn::ClipStack::new(layout.width, layout.height);
    let mouse: [f32; 2] = mouse_position().into();
    let window = [
        layout.width.round().max(1.) as u32,
        layout.height.round().max(1.) as u32,
    ];
    // Vue logique (hauteur 640) → pixels physiques : Viewport::new(640,640)
    // donne l'échelle uniforme H/640 sur les deux axes (`74409c`, élevée).
    let logical_height = layout.logical_height.round().max(1.) as u32;
    let logical_view = Viewport::new([logical_height, logical_height], [window[1], window[1]])
        .filter(|_| layout.scale > 0.);

    let state_of = |logical_hit: Bounds| -> ButtonState {
        let px = layout.px(logical_hit);
        let hovered = Bounds {
            x: px.x,
            y: px.y,
            w: px.w,
            h: px.h,
        }
        .contains(mouse);
        ButtonState {
            hovered,
            pressed: hovered && is_mouse_button_down(MouseButton::Left),
            focused: controls.is_focused(layout.scene_rect(logical_hit, window)),
        }
    };
    let mut hovered_any = false;

    // Ordre de dessin (research/63 §9 et 68 §9) : barre haute et pièces,
    // textes, bas (GOALS/STUFF), tiroirs/colonne par-dessus, héritage après.
    // 1. Barre haute : fiches 0, 5, 7, épingles 104/105, pastille 93.
    // (élevée sur les fiches ; épingles 104/105 visibilité à confirmer.)
    let dx = layout.top_bar.x - 7.;
    let dy = layout.logical_height - LOGICAL_HEIGHT;
    skin.hud_frame(539, [441. + dx, 0.], layout.scale, WHITE);
    skin.hud_frame(110, [354. + dx, 32.], layout.scale, WHITE);
    skin.hud_frame(3, [683. + dx, 0.], layout.scale, WHITE);
    skin.hud_frame(269, [7. + dx, 0.], layout.scale, WHITE);
    // La plaque générique 903 recouvrait les compteurs. Ne pas la substituer.

    // 2. Nom (fiche 10) et barre XP (fiches 8/9).
    if let Some(view) = logical_view {
        if let Some(player_name) = hud_name(name, lang) {
            let alpha = name_alpha(state.a00) / FADE_LEVEL;
            if alpha > 0.0 {
                draw_hud_text(
                    atlases,
                    view,
                    font,
                    &player_name,
                    layout.player_name.pen(0.72),
                    layout.player_name.w - 10.,
                    0.7,
                    with_alpha(WHITE, alpha),
                );
            }
        }
        if let Some(fraction) = xp_fraction {
            let alpha = xp_alpha(state.a00) / FADE_LEVEL;
            if alpha > 0.0 {
                let (fill, percent, _) = xp_geometry(&layout, level, fraction);
                // Remplissage = clip horizontal (0,0,x+tronc(L×R),h_écran)
                // puis sprite 8 (fiche 8, frame 64) (59abd4, élevée) : le
                // scissor part du bord gauche de l'écran jusqu'au bord du
                // remplissage (x = 31, L = 200).
                action_clip(Some(
                    clips
                        .push(ui_reborn::Clip::from_rect(Rect::new(
                            0.,
                            0.,
                            (fill.x + fill.w) * layout.scale,
                            layout.height,
                        )))
                        .rect(),
                ));
                skin.hud_frame(64, [21. + dx, 10.], layout.scale, with_alpha(WHITE, alpha));
                let previous = clips.pop();
                action_clip((clips.depth() > 0).then(|| previous.rect()));
                if let Some(percent) = percent {
                    let (_, _, pen) = xp_geometry(&layout, level, fraction);
                    draw_hud_text(
                        atlases,
                        view,
                        font,
                        &format!("{percent}%"),
                        pen,
                        layout.xp_zone.w,
                        1.,
                        with_alpha(WHITE, alpha),
                    );
                }
            }
        }
    }

    // 3. Niveau (fiche 12 + texte 16) et VIP (fiches 67/69, M).
    skin.hud_frame(1, [31. + dx, 26.], layout.scale, WHITE); // fiche 12
    if let Some(view) = logical_view {
        draw_hud_text(
            atlases,
            view,
            font,
            &level.to_string(),
            layout.level.pen(0.72),
            layout.level.w - 4.0,
            0.8,
            WHITE,
        );
    }
    let vip_state = state_of(layout.hit(layout.vip, 0.));
    hovered_any |= vip_state.hovered;
    skin.vip(layout.px(layout.vip).rect());
    if let Some(view) = logical_view {
        draw_localized(
            atlases,
            view,
            font,
            lang,
            "VIP_Title_VIP",
            layout.vip_label.pen(0.72),
            layout.vip_label.w - 8.0,
            0.88,
            WHITE,
        );
    }
    if vip_state.focused {
        focus(layout.px(layout.hit(layout.vip, 0.)).rect());
    }

    // 4. Soldes (fiches 59/60) et boutons `+` (fiches 6/11, frame 45/var 312).
    // Les icônes sont déjà dans la frame 3.
    if let Some(view) = logical_view {
        for (bounds, value) in [
            (layout.coins, scene_ui::counter(coins)),
            (layout.acorns, scene_ui::counter(acorns)),
        ] {
            draw_hud_text(
                atlases,
                view,
                font,
                &value,
                bounds.pen(0.68),
                bounds.w - 6.,
                0.81,
                WHITE,
            );
        }
    }
    for plus in [layout.coins_plus, layout.acorns_plus] {
        let hit = layout.hit(plus, 0.);
        let st = state_of(hit);
        hovered_any |= st.hovered;
        let frame = if st.hovered || st.pressed || st.focused {
            312
        } else {
            45
        };
        skin.hud_frame(frame, [plus.x + 16., plus.y + 17.], layout.scale, WHITE);
        if st.focused {
            focus(layout.px(hit).rect());
        }
    }

    // 5. Menu supérieur (fiche 74, frame 271/var 272).
    let menu_hit = layout.hit(layout.menu, 0.);
    let menu_state = state_of(menu_hit);
    hovered_any |= menu_state.hovered;
    let menu_frame = if menu_state.hovered || menu_state.pressed || menu_state.focused {
        272
    } else {
        271
    };
    skin.hud_frame(menu_frame, [928. + layout.delta, 32.], layout.scale, WHITE);
    if menu_state.focused {
        focus(layout.px(menu_hit).rect());
    }

    // 6. Avatar / médaillon (fiche 95, frame 187/var 189, appartenance M).
    let avatar_hit = layout.hit(layout.avatar, 0.);
    let avatar_state = state_of(avatar_hit);
    hovered_any |= avatar_state.hovered;
    let avatar_frame = if avatar_state.hovered || avatar_state.pressed || avatar_state.focused {
        189
    } else {
        187
    };
    skin.profile_icon(layout.px(layout.avatar).rect());
    skin.hud_frame(avatar_frame, [467. + dx, 33.], layout.scale, WHITE);
    if avatar_state.focused {
        focus(layout.px(avatar_hit).rect());
    }

    // Raccourci du journal. Les six tuiles identiques de repli ne
    // représentaient aucune quête et ne recevaient pas les clics.
    if state.goals_open {
        let journal = layout.journal();
        let st = state_of(journal);
        hovered_any |= st.hovered;
        super::ui_reborn::button(layout.px(journal).rect(), false, st);
        if let Some(view) = logical_view {
            let heading = localized(lang, GOALS_KEY);
            for (text, baseline) in journal_entries(heading.as_deref(), quest_title) {
                draw_hud_text(
                    atlases,
                    view,
                    font,
                    text,
                    journal.pen(baseline),
                    journal.w - 20.,
                    0.75,
                    WHITE,
                );
            }
        }
        if st.focused {
            focus(layout.px(journal).rect());
        }
    }

    // 8. Bouton GOALS (fiche 52, frame 20/var 21) + libellé 58 + badge 55/56.
    let goals_hit = layout.hit(layout.goals, 10.);
    let goals_state = state_of(goals_hit);
    hovered_any |= goals_state.hovered;
    let goals_frame =
        if goals_state.hovered || goals_state.pressed || goals_state.focused || state.goals_open {
            21
        } else {
            20
        };
    skin.hud_frame(goals_frame, [60., 587. + dy], layout.scale, WHITE);
    if let Some(view) = logical_view {
        let (width, scale) = drawer_style(true, layout.goals_label.w, None);
        draw_localized(
            atlases,
            view,
            font,
            lang,
            GOALS_KEY,
            layout.goals_label.pen(0.82),
            width,
            scale,
            WHITE,
        );
    }
    if goals_state.focused {
        focus(layout.px(goals_hit).rect());
    }
    let badge_text = goals_badge_label(goals_count);
    if badge_text.is_some() {
        skin.hud_frame(489, [96., 556. + dy], layout.scale, WHITE);
    } // fiche 55
    if let (Some(view), Some(badge_text)) = (logical_view, badge_text.as_deref()) {
        draw_hud_text(
            atlases,
            view,
            font,
            badge_text,
            layout.goals_badge_text.pen(0.72),
            layout.goals_badge_text.w - 2.0,
            0.72,
            WHITE,
        );
    }

    // 9. Bouton STUFF (fiche 79, frame 6/var 5) + libellé 82.
    let stuff_hit = layout.hit(layout.stuff, 10.);
    let stuff_state = state_of(stuff_hit);
    hovered_any |= stuff_state.hovered;
    let stuff_frame =
        if stuff_state.hovered || stuff_state.pressed || stuff_state.focused || state.tools_open {
            5
        } else {
            6
        };
    skin.hud_frame(
        stuff_frame,
        [899. + layout.delta, 583. + dy],
        layout.scale,
        WHITE,
    );
    if let Some(view) = logical_view {
        let (width, scale) = drawer_style(false, layout.stuff_label.w, None);
        draw_localized(
            atlases,
            view,
            font,
            lang,
            STUFF_KEY,
            layout.stuff_label.pen(0.82),
            width,
            scale,
            WHITE,
        );
    }
    if stuff_state.focused {
        focus(layout.px(stuff_hit).rect());
    }

    if state.diagnostics {
        // 11. Héritage client hors P=0 (dessiné sous les contrôles décodés) (C27 §9) : zoom ±, plein écran, pied XP.
        // Conservé tel quel et documenté comme limite ; aucun fiche P=0 ne les cite.
        let screen_rect = |bounds: Bounds| {
            let r = bounds.rect();
            hud_rect(
                view,
                RenderRect {
                    origin: [r.x, r.y],
                    size: [r.w, r.h],
                },
            )
        };
        for (bounds, kind) in [
            (layout.zoom_out, 0),
            (layout.zoom_in, 1),
            (layout.fullscreen, 2),
        ] {
            let rect = screen_rect(bounds);
            let active = ButtonState {
                hovered: rect.contains(mouse.into()),
                pressed: rect.contains(mouse.into()) && is_mouse_button_down(MouseButton::Left),
                focused: false,
            };
            hovered_any |= active.hovered;
            button(rect, false, active);
            if kind < 2 {
                let center = rect.center();
                draw_line(
                    center[0] - rect.w * 0.22,
                    center[1],
                    center[0] + rect.w * 0.22,
                    center[1],
                    2.0,
                    WHITE,
                );
                if kind == 1 {
                    draw_line(
                        center[0],
                        center[1] - rect.h * 0.22,
                        center[0],
                        center[1] + rect.h * 0.22,
                        2.0,
                        WHITE,
                    );
                }
            } else {
                draw_rectangle_lines(
                    rect.x + rect.w * 0.24,
                    rect.y + rect.h * 0.24,
                    rect.w * 0.52,
                    rect.h * 0.52,
                    1.5,
                    WHITE,
                );
            }
        }
        let footer = screen_rect(layout.footer);
        draw_rectangle(
            footer.x,
            footer.y,
            footer.w,
            footer.h,
            color(14, 72, 130, 210),
        );
        if let Some(fraction) = xp_fraction {
            // Une valeur non finie (NaN) est ramenée à 0 ; ±∞ sont bornés.
            let ratio = if fraction.is_nan() {
                0.
            } else {
                fraction.clamp(0., 1.)
            };
            let fill_w = (layout.footer.w * ratio).trunc();
            let fill = screen_rect(Bounds {
                w: fill_w,
                ..layout.footer
            });
            draw_rectangle(fill.x, fill.y, fill.w, fill.h, GREEN);
            let percent = (100. * ratio).trunc() as u32;
            let visible = level != 1 && (level != 2 || percent != 0);
            if visible {
                draw_hud_text(
                    atlases,
                    view,
                    font,
                    &format!("{percent}%"),
                    layout.footer.pen(0.82),
                    layout.footer.w,
                    1.,
                    WHITE,
                );
            }
        }
    }
    // 10. Tiroir droit / colonne d'actions (fiche 57 clip 102×458 + 5 actions).
    if state.tools_open {
        let clip_px = layout.px(layout.actions_clip);
        let clip_rect = Rect::new(clip_px.x, clip_px.y, clip_px.w, clip_px.h);
        action_clip(Some(
            clips.push(ui_reborn::Clip::from_rect(clip_rect)).rect(),
        ));
        // Fond du tiroir : ressource non décodée dans C27, skin actuel.
        super::ui_reborn::surface(clip_rect, color(27, 139, 186, 250), WHITE);
        // Frames : Shop 51/318, Breeding 50/317, Collection 49/316,
        // Social 48/315, Menu 47/314 (research/68 §8, élevée).
        const FRAMES: [(usize, usize); 5] = [(51, 318), (50, 317), (49, 316), (48, 315), (47, 314)];
        // Origines des fiches 87/85/83/99/91 : (899, y).
        const ORIGINS_Y: [f32; 5] = [138., 227., 315., 403., 488.];
        let action_hits = layout.action_hits();
        for (index, (key, _)) in scene_ui::HUD_ACTIONS.iter().enumerate() {
            let hit = action_hits[index];
            let st = state_of(hit);
            hovered_any |= st.hovered;
            let (normal, pressed) = FRAMES[index];
            let frame = if st.hovered || st.pressed || st.focused {
                pressed
            } else {
                normal
            };
            skin.hud_frame(
                frame,
                [
                    (899. + layout.delta) / 0.88,
                    (ORIGINS_Y[index] + dy - 6.) / 0.88,
                ],
                layout.scale * 0.88,
                WHITE,
            );
            if st.focused {
                focus(layout.px(layout.actions[index]).rect());
            }
            if let Some(view) = logical_view {
                // Découpe décodée : la colonne entière (fiche 57), pas la
                // boîte de l'icône. Le libellé 100 (y 432..451) dépasse de
                // 4 unités sous l'icône 99 (359..447) : le découper à la
                // boîte de l'action coupait sa dernière ligne.
                draw_localized(
                    atlases,
                    view,
                    font,
                    lang,
                    key,
                    layout.action_labels[index].pen(0.78),
                    layout.action_labels[index].w,
                    0.75,
                    WHITE,
                );
            }
        }
        let previous = clips.pop();
        action_clip((clips.depth() > 0).then(|| previous.rect()));
    }

    hovered_any
}

#[allow(clippy::too_many_arguments)]
fn draw_localized(
    atlases: &[Atlas],
    view: Viewport,
    font: Option<&RenderFont>,
    lang: &HashMap<String, String>,
    key: &str,
    center: [f32; 2],
    max_width: f32,
    preferred: f32,
    tint: Color,
) {
    if let Some(text) = localized(lang, key) {
        let text = font.map_or(text.clone(), |f| super::renderable(&text, f, lang));
        draw_hud_text(
            atlases, view, font, &text, center, max_width, preferred, tint,
        );
    }
}

/// Échelle et texte affichés d'un libellé HUD : réutilise le plancher et la
/// troncature C37 (`fit_label`, `MIN_LABEL_SCALE`). Un compteur long ne
/// rétrécit donc pas sans fin : il reste lisible puis se termine par `...`.
fn hud_text_layout(
    text: &str,
    max_width: f32,
    preferred: f32,
    width_of: &dyn Fn(&str) -> f32,
) -> (f32, String) {
    fit_label(text, max_width, preferred, MIN_LABEL_SCALE, width_of)
}

#[allow(clippy::too_many_arguments)]
fn draw_hud_text(
    atlases: &[Atlas],
    view: Viewport,
    font: Option<&RenderFont>,
    text: &str,
    center: [f32; 2],
    max_width: f32,
    preferred: f32,
    tint: Color,
) {
    let Some(font) = font else {
        return;
    };
    let (scale, shown) = hud_text_layout(text, max_width, preferred, &|s| font.line_width(s));
    if shown.is_empty() {
        return;
    }
    for (pen, ink) in hud_text_passes(center, tint) {
        super::draw_label(
            atlases,
            &[],
            view,
            font,
            &shown,
            pen,
            scale,
            ink,
            Align::Center,
        );
    }
}

// Tiroir gauche : deux lignes au plus (titre et quête active). Une entrée
// absente ou vide n'invente pas de ligne, et un titre identique au libellé
// n'est pas répété (aucun doublon factice).
fn journal_entries<'a>(heading: Option<&'a str>, title: Option<&'a str>) -> Vec<(&'a str, f32)> {
    let mut rows = Vec::new();
    if let Some(heading) = heading.filter(|text| !text.trim().is_empty()) {
        rows.push((heading, 0.39));
    }
    if let Some(title) = title.filter(|text| !text.trim().is_empty()) {
        if rows.iter().all(|(existing, _)| *existing != title) {
            rows.push((title, 0.78));
        }
    }
    rows
}

/// Nombre affiché sur le badge de quêtes : 0 masque le badge (fiche 55/56,
/// research/68 §6), un nombre positif affiche la valeur décimale.
fn goals_badge_label(count: usize) -> Option<String> {
    (count > 0).then(|| count.to_string())
}

// research/63-hud-code.md, 542f48/5e0300/5e0050 (élevée).
// Décalage logique avant projection, alignement 3 interprété comme centré (M).
fn hud_text_passes([x, y]: [f32; 2], tint: Color) -> [([f32; 2], Color); 2] {
    let alpha = (255. * tint.a).round() as u8;
    [
        ([x + 1., y + 1.], color(0, 0, 0, alpha / 3)),
        ([x, y], tint),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_shadow_precedes_text_in_logical_space() {
        assert_eq!(
            hud_text_passes([20., 12.], WHITE),
            [([21., 13.], color(0, 0, 0, 85)), ([20., 12.], WHITE)]
        );
        assert_eq!(
            hud_text_passes([0., 0.], color(255, 255, 255, 128))[0].1,
            color(0, 0, 0, 42)
        );
    }

    #[test]
    fn hud_name_counts_unicode_scalars_and_uses_localized_fallback() {
        let lang = HashMap::from([("MessageHUD_Name".into(), "12345678".into())]);
        for (name, expected) in [
            (Some("é🙂"), "é🙂"),
            (Some("123456é"), "123456é"),
            (Some("é🙂34567x"), "é🙂34567..."),
            (Some(""), "12345678"),
            (None, "12345678"),
        ] {
            assert_eq!(hud_name(name, &lang).as_deref(), Some(expected));
        }
        assert_eq!(hud_name(None, &HashMap::new()), None);
    }

    #[test]
    fn hud_name_and_level_fit_their_zones_without_arbitrary_cut() {
        // HUD05 : nom (défaut localisé, accents, >7 unités décodées 646818 /
        // 4663ec), niveau à plusieurs chiffres centré dans la fiche 16.
        let lang = HashMap::from([("MessageHUD_Name".into(), "Village été".into())]);
        assert_eq!(hud_name(None, &lang).as_deref(), Some("Village été"));
        assert_eq!(hud_name(Some("   "), &lang).as_deref(), Some("Village été"));
        assert_eq!(hud_name(Some("Éléphan"), &lang).as_deref(), Some("Éléphan"));
        assert_eq!(
            hud_name(Some("Éléphant"), &lang).as_deref(),
            Some("Éléphan...")
        );
        // Exactement 7 scalaires : conservé sans ellipse ; au-delà : 7 + `...`.
        assert_eq!(hud_name(Some("1234567"), &lang).as_deref(), Some("1234567"));
        assert_eq!(
            hud_name(Some("12345678"), &lang).as_deref(),
            Some("1234567...")
        );
        let width_of = |text: &str| text.chars().count() as f32 * 8.;
        for (w, h) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
            let layout = HudLayout::new(w, h);
            // Nom utile (7 scalaires + accents) : pas de seconde troncature.
            let name = hud_name(Some("Éléphan"), &lang).unwrap();
            let available = (layout.player_name.w - 10.).max(1.);
            let (scale, shown) = hud_text_layout(&name, available, 0.7, &width_of);
            assert!(scale >= MIN_LABEL_SCALE, "{w}x{h}");
            assert!(!shown.contains("..."), "{w}x{h} {shown}");
            assert!(width_of(&shown) * scale <= available + 0.01, "{w}x{h}");
            // Libellé localisé long (langue longue) : borné puis tronqué.
            let long = "Village des âges glaciaires et des mammouths";
            let (scale, shown) = hud_text_layout(long, available, 0.7, &width_of);
            assert!(scale >= MIN_LABEL_SCALE, "{w}x{h}");
            assert!(width_of(&shown) * scale <= available + 0.01, "{w}x{h}");
            // Niveau 1..147 : lisible sans troncature, centré sur la fiche 16.
            for level in [1u32, 9, 12, 147] {
                let text = level.to_string();
                let available = (layout.level.w - 4.).max(1.);
                let (scale, shown) = hud_text_layout(&text, available, 0.8, &width_of);
                assert!(scale >= MIN_LABEL_SCALE, "{w}x{h} niveau {level}");
                assert_eq!(shown, text, "{w}x{h} niveau {level}");
                assert!(
                    width_of(&shown) * scale <= available + 0.01,
                    "{w}x{h} niveau {level}"
                );
                let pen = layout.level.pen(0.72);
                assert!((pen[0] - layout.level.center()[0]).abs() < 0.01);
                assert!(pen[0] >= layout.level.x && pen[0] <= layout.level.x + layout.level.w);
            }
        }
    }

    #[test]
    fn hud_xp_truncates_and_hides_early_percentages() {
        let layout = HudLayout::new(938., 522.);
        let (fill, percent, pen) = xp_geometry(&layout, 3, 0.379);
        assert_eq!(fill.x, layout.xp_zone.x);
        assert_eq!(fill.y, 9.);
        assert_eq!(fill.w, 75.); // tronc(200 × 0.379) = 75
        assert_eq!(fill.h, 36.);
        assert_eq!(percent, Some(37));
        assert_eq!(pen, [fill.x + 105., 36.]);
        assert_eq!(xp_geometry(&layout, 1, 0.5).1, None);
        assert_eq!(xp_geometry(&layout, 2, 0.009).1, None);
        assert_eq!(xp_geometry(&layout, 3, 0.).1, Some(0));
    }

    #[test]
    fn hud_fades_match_decoded_bounds() {
        // 49a844–4a9cac : nom plein sous −500, linéaire jusqu'à 0, nul après.
        assert_eq!(name_alpha(-500.), 255.);
        assert_eq!(name_alpha(-1000.), 255.);
        assert_eq!(name_alpha(-250.), 127.5);
        assert_eq!(name_alpha(0.), 0.);
        assert_eq!(name_alpha(10.), 0.);
        // 4c3df0–4c3e30 / 4c4568 : XP nul avant 1, linéaire 1..500, plein après.
        assert_eq!(xp_alpha(-500.), 0.);
        assert_eq!(xp_alpha(0.), 0.);
        assert_eq!(xp_alpha(250.), 127.5);
        assert_eq!(xp_alpha(500.), 255.);
        assert_eq!(xp_alpha(900.), 255.);
    }

    #[test]
    fn hud_drawer_language_keys_and_width_limits() {
        assert_eq!(
            (GOALS_KEY, STUFF_KEY),
            ("MessageHUD_Quest", "MessageHUD_Tools")
        );
        assert_eq!(drawer_style(true, 90., None), (90., 0.7));
        assert_eq!(drawer_style(true, 90., Some(12)), (88., 0.7));
        assert_eq!(drawer_style(false, 90., None), (90., 1.));
        assert_eq!(drawer_style(false, 90., Some(6)), (90., 0.9));
    }

    #[test]
    fn hud_logical_reference_cases_match_c27() {
        // 938×522 : s = 522/640 = 0.815625, largeur logique 1150 (68 §4).
        let l = HudLayout::new(938., 522.);
        assert!((l.scale - 522. / 640.).abs() < 1e-6);
        assert_eq!(l.logical_width, 1150.);
        // Groupe haut recentré avec une marge de 95 unités.
        let bar = l.px(l.top_bar);
        assert!((bar.x - 83.194).abs() < 0.01 && (bar.w - 708.78).abs() < 0.05);
        // La barre XP suit le même décalage.
        let xp = l.px(l.xp_bar);
        assert!((xp.x - 96.244).abs() < 0.05 && (xp.w - 169.68).abs() < 0.05);
        // Colonne ancrée à droite : (849+190,99) 102×458 → 848,81 83×374.
        let clip = l.px(l.actions_clip);
        assert!((clip.x - 847.5).abs() < 0.1);
        assert!((clip.y - 80.75).abs() < 0.05);
        assert!((clip.w - 83.19).abs() < 0.05);
        // STUFF ancré : (850+190,532) → 848,434.
        let stuff = l.px(l.stuff);
        assert!((stuff.x - 848.25).abs() < 0.05 && (stuff.y - 433.9).abs() < 0.05);

        // 1280×720 : s = 1.125, largeur logique tronc(1280×640/720) = 1137.
        let l = HudLayout::new(1280., 720.);
        assert!((l.scale - 1.125).abs() < 1e-6);
        assert_eq!(l.logical_width, 1137.);
        // Le groupe haut se décale de 88,5 unités.
        let bar = l.px(l.top_bar);
        assert!((bar.x - 107.4375).abs() < 0.01 && (bar.w - 977.625).abs() < 0.01);
        // Actions y = 93/183/271/359/444 → 105/206/305/404/500 (table §4).
        let ys: Vec<f32> = l.actions.iter().map(|a| l.px(*a).y).collect();
        for (got, want) in ys.iter().zip([104.6, 205.9, 304.9, 403.9, 499.5]) {
            assert!((got - want).abs() < 0.6, "{ys:?}");
        }
        // Δ = 1137 − 960 = 177 pour l'ancrage à droite (M).
        assert_eq!(l.stuff.x, 850. + 177.);
        assert_eq!(l.actions_clip.x, 849. + 177.);
    }

    #[test]
    fn hud_hitboxes_use_decoded_margins_and_widen_actions() {
        let l = HudLayout::new(938., 522.);
        // Fiche 52 GOALS : boîte (10,536) 100×100, marges ±2 + 10 en X (6642c0).
        let goals = l.hit(l.goals, 10.);
        assert_eq!(goals.x, 0.); // 10 − 12 borné à 0
        assert_eq!(goals.y, 534.);
        assert_eq!(goals.x + goals.w, 122.); // 10 + 100 + 2 + 10
        assert_eq!(goals.y + goals.h, 638.);
        // Fiches action : ±2 en Y, ±12 en X (borné à la largeur logique).
        let hits = l.action_hits();
        for (hit, visual) in hits.into_iter().zip(l.actions) {
            assert_eq!(hit.x, visual.x - 12.);
            assert_eq!(hit.y, visual.y - 2.);
            let right = (visual.x + visual.w + 12.).min(l.logical_width);
            assert_eq!(hit.w, right - hit.x);
            assert_eq!(hit.h, visual.h + 4.);
            assert!(hit.contains(visual.center()));
        }
        // Les marges verticales décodées se recouvrent entre actions voisines
        // (91…186 et 181…273) : priorité au-dessus, pas de partage inventé.
        assert!(hits[0].y + hits[0].h > hits[1].y);
        // Les marges restent dans la zone logique.
        for hit in l.controls(&HudState::default()) {
            assert!(hit.x >= 0. && hit.y >= 0.);
            assert!(hit.x + hit.w <= l.logical_width);
            assert!(hit.y + hit.h <= LOGICAL_HEIGHT);
        }
    }

    #[test]
    fn hud_controls_exclude_closed_drawer_actions() {
        let l = HudLayout::new(938., 522.);
        let closed = l.controls(&HudState::default());
        let open = l.controls(&HudState {
            tools_open: true,
            ..HudState::default()
        });
        assert_eq!(open.len(), closed.len() + 5);
        // Raccourci client vers le journal uniquement quand le tiroir est ouvert.
        let goals = l.controls(&HudState {
            goals_open: true,
            ..HudState::default()
        });
        assert_eq!(goals.last(), Some(&l.journal()));
        assert_eq!(goals.len(), closed.len() + 1);
    }

    #[test]
    fn hud_boxes_fit_both_reference_windows() {
        for (w, h) in [
            (938.0, 522.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
            (3440.0, 1440.0),
            (800.0, 800.0),
            (1168.0, 730.0),
        ] {
            let l = HudLayout::new(w, h);
            let logical = [
                l.top_bar,
                l.top_bar_left,
                l.top_bar_right,
                l.xp_bar,
                l.xp_zone,
                l.player_name,
                l.level_badge,
                l.level,
                l.vip,
                l.vip_label,
                l.coins,
                l.coins_plus,
                l.acorns,
                l.acorns_plus,
                l.menu,
                l.goals,
                l.goals_label,
                l.goals_badge,
                l.goals_badge_text,
                l.stuff,
                l.stuff_label,
                l.actions_clip,
            ]
            .into_iter()
            .chain(l.actions)
            .chain(l.action_labels);
            for rect in logical {
                let px = l.px(rect);
                assert!(px.x >= -0.01 && px.y >= -0.01, "{rect:?}");
                assert!(px.x + px.w <= w + 0.01, "{rect:?} > {w}");
                assert!(px.y + px.h <= h + 0.01, "{rect:?} > {h}");
                assert!(rect.contains(rect.center()));
            }
            assert!(l.top_bar_right.x + l.top_bar_right.w <= l.menu.x);
            assert!((l.logical_height - l.goals.y - l.goals.h - 4.).abs() < 0.01);
            assert!((l.logical_height - l.stuff.y - l.stuff.h - 8.).abs() < 0.01);
            // Le pseudo et la barre XP restent dans la barre haute.
            assert!(l.player_name.y >= l.top_bar.y);
            assert!(l.player_name.y + l.player_name.h <= l.top_bar.y + l.top_bar.h);
            assert!(l.xp_bar.y >= l.top_bar.y);
            assert!(l.xp_bar.y + l.xp_bar.h <= l.top_bar.y + l.top_bar.h);
            // La colonne d'actions reste dans le clip décodé.
            for (a, label) in l.actions.into_iter().zip(l.action_labels) {
                assert!(a.x >= l.actions_clip.x);
                assert!(a.x + a.w <= l.actions_clip.x + l.actions_clip.w);
                // La fiche 87 (Shop) commence à y=93, 6 px au-dessus du clip
                // 57 (y=99) : le clip décodé coupe ce haut.
                assert!(a.y + a.h <= l.actions_clip.y + l.actions_clip.h);
                assert!(label.x >= l.actions_clip.x);
                assert!(label.x + label.w <= l.actions_clip.x + l.actions_clip.w);
            }
        }
    }

    #[test]
    fn hud_scene_rect_inverts_the_letterbox_mapping() {
        for window in [[938u32, 522u32], [1280, 720]] {
            let l = HudLayout::new(window[0] as f32, window[1] as f32);
            let view = Viewport::hud(window).unwrap();
            for logical in [l.vip, l.goals, l.stuff, l.menu, l.actions[0]] {
                let scene = l.scene_rect(logical, window);
                let projected = view.project(scene);
                let px = l.px(logical);
                // Tolérance : bords bornés au canevas 938×522 par Node::Boxed.
                for (got, want) in [
                    (projected.origin[0], px.x),
                    (projected.origin[1], px.y),
                    (projected.size[0], px.w),
                    (projected.size[1], px.h),
                ] {
                    assert!((got - want).abs() < 0.05, "{window:?} {logical:?}");
                }
            }
        }
    }

    #[test]
    fn hud_long_counters_and_labels_stop_at_minimum_scale_then_truncate() {
        let width_of = |text: &str| text.chars().count() as f32 * 10.;
        // Compteur nul : échelle préférée, aucun texte perdu.
        let (scale, shown) = hud_text_layout("0", 98., 0.66, &width_of);
        assert_eq!((scale, shown.as_str()), (0.66, "0"));
        // Compteur long : plancher C37 puis troncature, jamais de dépassement.
        let long = scene_ui::counter(u64::MAX);
        let (scale, shown) = hud_text_layout(&long, 98., 0.66, &width_of);
        assert_eq!(scale, MIN_LABEL_SCALE);
        assert!(shown.ends_with("..."));
        assert!(width_of(&shown) * scale <= 98.);
        // Boîte nulle ou trop étroite : rien à dessiner, pas de panique.
        let (scale, shown) = hud_text_layout("0", 0., 0.66, &width_of);
        assert_eq!(scale, MIN_LABEL_SCALE);
        assert!(shown.is_empty());
    }

    #[test]
    fn hud_counters_cover_zero_long_and_simultaneous_gain() {
        assert_eq!(scene_ui::counter(0u64), "0");
        assert_eq!(scene_ui::counter(999u64), "999");
        assert_eq!(scene_ui::counter(1_000u64), "1,000");
        assert_eq!(scene_ui::counter(u64::MAX), "18,446,744,073,709,551,615");
        // Gain simultané : pièces, glands et jauge relus au même instant.
        let (coins, acorns) = (12_345u64, 9_876_543u64);
        assert_eq!(scene_ui::counter(coins), "12,345");
        assert_eq!(scene_ui::counter(acorns), "9,876,543");
        let l = HudLayout::new(938., 522.);
        let (fill, percent, _) = xp_geometry(&l, 5, 1.0);
        assert_eq!((fill.w, percent), (200., Some(100)));
        let (fill, percent, _) = xp_geometry(&l, 5, 0.);
        assert_eq!((fill.w, percent), (0., Some(0)));
        // Niveau 2 : 0 % masqué, valeur non nulle affichée.
        assert_eq!(xp_geometry(&l, 2, 0.0).1, None);
        assert_eq!(xp_geometry(&l, 2, 0.5).1, Some(50));
        // Bornes : NaN → 0, ±∞ bornés à [0,1].
        assert_eq!(xp_geometry(&l, 3, f32::NAN).0.w, 0.);
        assert_eq!(xp_geometry(&l, 3, f32::INFINITY).0.w, 200.);
        assert_eq!(xp_geometry(&l, 3, -3.0).0.w, 0.);
        assert_eq!(xp_geometry(&l, 3, 3.0).0.w, 200.);
    }

    #[test]
    fn hud_extreme_ratios_keep_the_menu_anchored_and_every_box_inside() {
        let sizes = [
            (3840.0, 1080.0), // 32:9
            (2560.0, 1080.0), // 21:9
            (3440.0, 1440.0),
            (1920.0, 1200.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
            (938.0, 522.0),
            (1168.0, 730.0),
            (1024.0, 720.0),
            (1280.0, 960.0),
            (2048.0, 1536.0),
            (800.0, 800.0),  // 1:1
            (640.0, 480.0),  // 4:3 étroit
            (600.0, 1000.0), // portrait
            (400.0, 1200.0), // portrait extrême
            (3000.0, 500.0), // bandeau extrême
        ];
        for (w, h) in sizes {
            let l = HudLayout::new(w, h);
            // Largeur logique = formule prouvée `74409c`, jamais sous 960.
            assert_eq!(
                l.logical_width,
                (w * l.logical_height / h).trunc(),
                "{w}x{h}"
            );
            assert!(l.logical_height >= LOGICAL_HEIGHT, "{w}x{h}");
            assert!(l.logical_width >= REFERENCE_LOGICAL_WIDTH, "{w}x{h}");
            assert_eq!(l.delta, l.logical_width - REFERENCE_LOGICAL_WIDTH);
            assert!(l.delta >= 0., "{w}x{h}");
            // Plancher fenêtre étroite (adaptation client) : la largeur tombe
            // exactement à 960, sans delta négatif.
            if l.logical_height > logical_height_for(w, h) {
                assert_eq!(l.logical_width, REFERENCE_LOGICAL_WIDTH, "{w}x{h}");
                assert_eq!(l.logical_height, narrow_window_floor(w, h), "{w}x{h}");
            }
            // Menu : ancrage droite décodé `x_fiche + Δ`, 2 unités de marge.
            assert_eq!(l.menu.x, anchored_right(900., l.delta), "{w}x{h}");
            assert_eq!(l.menu.x + l.menu.w, l.logical_width - 2., "{w}x{h}");
            for neighbour in [
                l.top_bar,
                l.top_bar_right,
                l.vip,
                l.avatar,
                l.acorns_plus,
                l.coins_plus,
            ] {
                assert!(!l.menu.overlaps(neighbour), "{w}x{h} menu {neighbour:?}");
            }
            // Toutes les boîtes restent dans la zone logique. Seul l'avatar
            // dépasse en haut (fiche 95 décodée à (416, −18), research/68 §4).
            let boxes = [
                l.top_bar,
                l.top_bar_left,
                l.top_bar_right,
                l.xp_bar,
                l.xp_zone,
                l.player_name,
                l.level_badge,
                l.level,
                l.vip,
                l.vip_label,
                l.coins,
                l.coins_plus,
                l.acorns,
                l.acorns_plus,
                l.menu,
                l.goals,
                l.goals_label,
                l.goals_badge,
                l.goals_badge_text,
                l.stuff,
                l.stuff_label,
                l.actions_clip,
            ];
            for bounds in boxes.into_iter().chain(l.actions).chain(l.action_labels) {
                assert!(
                    bounds.x >= -0.01
                        && bounds.y >= -0.01
                        && bounds.x + bounds.w <= l.logical_width + 0.01
                        && bounds.y + bounds.h <= l.logical_height + 0.01,
                    "{w}x{h} {bounds:?}"
                );
            }
            assert_eq!(l.avatar.y, -18., "{w}x{h}");
            assert_eq!(l.avatar.x + l.avatar.w, 518. + top_row_inset(l.delta));
            // Marges basses décodées : 4 (GOALS) et 8 (STUFF).
            assert!((l.logical_height - l.goals.y - l.goals.h - 4.).abs() < 0.01);
            assert!((l.logical_height - l.stuff.y - l.stuff.h - 8.).abs() < 0.01);
            // Hitboxes bornées à la zone logique, tiroirs ouverts.
            let state = HudState {
                goals_open: true,
                tools_open: true,
                ..HudState::default()
            };
            for hit in l.controls(&state) {
                assert!(hit.x >= 0. && hit.y >= 0., "{w}x{h} {hit:?}");
                assert!(
                    hit.x + hit.w <= l.logical_width + 0.01
                        && hit.y + hit.h <= l.logical_height + 0.01,
                    "{w}x{h} {hit:?}"
                );
            }
        }
    }

    #[test]
    fn hud_resolution_exceptions_and_client_floors_are_explicit() {
        // Table prouvée `743f98` (research/68 §1, élevée).
        for (w, h, lh, lw, s, delta) in [
            (1024., 768., 768., 1024., 1., 64.),
            (2048., 1536., 768., 1024., 2., 64.),
            (1024., 720., 720., 1024., 1., 64.),
            (1280., 960., 720., 960., 960. / 720., 0.),
        ] {
            let l = HudLayout::new(w, h);
            assert_eq!(
                (l.logical_height, l.logical_width, l.delta),
                (lh, lw, delta),
                "{w}x{h}"
            );
            assert!((l.scale - s).abs() < 1e-6, "{w}x{h}");
        }
        // Hors table, le plancher client (adaptation) ramène la largeur à 960 :
        // 1025×768 et 1152×864 (même 4:3) sautent à Δ = 0 par rapport aux
        // exceptions décodées. Discontinuité assumée, pas une valeur 1:1.
        for (w, h) in [(1025., 768.), (1152., 864.), (800., 600.), (640., 480.)] {
            let l = HudLayout::new(w, h);
            assert_eq!(l.logical_width, 960., "{w}x{h}");
            assert_eq!(l.delta, 0., "{w}x{h}");
            assert!(l.logical_height > logical_height_for(w, h), "{w}x{h}");
            assert_eq!(l.menu.x, 900., "{w}x{h}");
        }
        // La seule exception décodée 4:3 (1024×768) garde Δ = 64.
        assert_eq!(HudLayout::new(1024., 768.).menu.x, 964.);
        // La formule prouvée `tronc(W × LH / H)` donne 1137 à 1280×720 ; la
        // table de research/68 §1 écrit 1138 (arrondi de la note, la formule
        // fait foi, `74409c`).
        assert_eq!(HudLayout::new(1280., 720.).logical_width, 1137.);
    }

    #[test]
    fn hud_top_row_anchor_separates_proven_delta_from_client_inset() {
        for (w, h) in [
            (1280., 960.),
            (1024., 768.),
            (938., 522.),
            (1280., 720.),
            (3440., 1440.),
            (3840., 1080.),
        ] {
            let l = HudLayout::new(w, h);
            // Ancrage décodé : menu, STUFF et colonne d'actions = x_fiche + Δ.
            assert_eq!(l.menu.x, anchored_right(900., l.delta));
            assert_eq!(l.stuff.x, anchored_right(850., l.delta));
            assert_eq!(l.actions_clip.x, anchored_right(849., l.delta));
            for action in l.actions {
                assert_eq!(action.x, anchored_right(850., l.delta));
            }
            // Adaptation client : la rangée haute est décalée de Δ/2.
            assert_eq!(l.top_bar.x, 7. + top_row_inset(l.delta));
            assert_eq!(l.acorns_plus.x, 854. + top_row_inset(l.delta));
            // Écart résultant entre le dernier `+` et le menu : il croît avec Δ
            // et n'est pas une constante décodée.
            let gap = l.menu.x - (l.acorns_plus.x + l.acorns_plus.w);
            assert!(
                (gap - (13. + 0.5 * l.delta)).abs() < 0.01,
                "{w}x{h} gap={gap}"
            );
            if l.delta == 0. {
                // À Δ = 0, la rangée est exactement la fiche 960 de référence.
                assert_eq!(l.top_bar.x, 7.);
                assert_eq!(l.menu.x, 900.);
                assert_eq!(gap, 13.);
            }
        }
        // Plancher étroit et inset sont des adaptations déclarées, pas 743f98.
        assert_eq!(narrow_window_floor(600., 1000.), 1600.);
        assert_eq!(top_row_inset(-40.), 0.);
        assert_eq!(top_row_inset(190.), 95.);
    }

    #[test]
    fn hud_long_labels_shrink_then_truncate_at_extreme_ratios() {
        let width_of = |text: &str| text.chars().count() as f32 * 12.;
        let long: String = "Sammlungsverwaltung und Sonderangebote ".repeat(4);
        for (w, h) in [
            (938., 522.),
            (1024., 768.),
            (1280., 720.),
            (1168., 730.),
            (600., 1000.),
            (3840., 1080.),
        ] {
            let l = HudLayout::new(w, h);
            for bounds in [
                l.coins,
                l.acorns,
                l.player_name,
                l.goals_label,
                l.stuff_label,
            ] {
                let available = (bounds.w - 6.).max(1.);
                let (scale, shown) = hud_text_layout(&long, available, 0.81, &width_of);
                assert!(scale >= MIN_LABEL_SCALE, "{w}x{h}");
                assert!(width_of(&shown) * scale <= available + 0.01, "{w}x{h}");
                assert!(shown.ends_with("..."), "{w}x{h} {shown}");
            }
        }
    }

    #[test]
    fn hud_logical_height_uses_decoded_resolution_exceptions() {
        for (w, h, logical_height, logical_width, scale) in [
            (938., 522., 640., 1150., 522. / 640.),
            (1280., 720., 640., 1137., 720. / 640.),
            (1024., 768., 768., 1024., 1.),
            (2048., 1536., 768., 1024., 2.),
            (1024., 720., 720., 1024., 1.),
            (1280., 960., 720., 960., 960. / 720.),
            (3440., 1440., 640., 1528., 2.25),
        ] {
            let l = HudLayout::new(w, h);
            assert_eq!(l.logical_height, logical_height, "{w}x{h}");
            assert_eq!(l.logical_width, logical_width, "{w}x{h}");
            assert!((l.scale - scale).abs() < 1e-6, "{w}x{h}");
            assert_eq!(l.delta, logical_width - REFERENCE_LOGICAL_WIDTH, "{w}x{h}");
        }
        // 1024×768 : échelle 1, la boîte logique reste en pixels physiques.
        let l = HudLayout::new(1024., 768.);
        assert_eq!(l.px(l.top_bar), l.top_bar);
        // Le bornage des hitboxes suit la hauteur logique retenue.
        let hit = l.hit(
            Bounds {
                x: 900.,
                y: 750.,
                w: 100.,
                h: 100.,
            },
            0.,
        );
        assert_eq!(hit.y + hit.h, 768.);
    }

    #[test]
    fn hud_reaches_every_destination_once_and_maps_back_by_shortcut() {
        use reborn_render::scenes::{Action, Screen};
        for window in [[938u32, 522u32], [1280, 720]] {
            let l = HudLayout::new(window[0] as f32, window[1] as f32);
            let closed = HudState::default();
            let open = HudState {
                tools_open: true,
                ..closed
            };
            let center = |bounds: Bounds| {
                let px = l.px(bounds);
                [px.x + px.w * 0.5, px.y + px.h * 0.5]
            };
            let cases = [
                (l.hit(l.vip, 0.), Action::Open(Screen::Vip)),
                (l.hit(l.coins_plus, 0.), Action::Open(Screen::Shop)),
                (l.hit(l.acorns_plus, 0.), Action::Open(Screen::Shop)),
                (l.hit(l.menu, 0.), Action::Open(Screen::Help)),
                (l.hit(l.goals, 10.), Action::Command("hud_goals".into())),
                (l.hit(l.stuff, 10.), Action::Command("hud_tools".into())),
                (l.hit(l.avatar, 0.), Action::Open(Screen::VillageStatus)),
            ];
            for (bounds, expected) in cases {
                assert_eq!(
                    scene_ui::village_hit(&l, &closed, center(bounds), window),
                    Some(expected.clone()),
                    "{window:?} {bounds:?}"
                );
            }
            let mut screens = Vec::new();
            for (index, (_, screen)) in scene_ui::HUD_ACTIONS.iter().enumerate() {
                let expected = Action::Open(*screen);
                assert_eq!(
                    scene_ui::village_hit(&l, &open, center(l.action_hits()[index]), window),
                    Some(expected.clone())
                );
                // Tiroir fermé : aucune action de la colonne ne répond (un
                // clic au même endroit peut encore toucher l'héritage client
                // zoom/plein écran, mais jamais la destination du tiroir).
                assert_ne!(
                    scene_ui::village_hit(&l, &closed, center(l.action_hits()[index]), window),
                    Some(expected.clone())
                );
                // Chaque destination est distincte et a sa touche.
                assert!(!screens.contains(screen));
                screens.push(*screen);
                let key = scene_ui::key(&expected).expect("raccourci HUD");
                assert!(scene_ui::panel_target(|candidate| candidate == key).is_some());
            }
            // L'ordre de contrôles suit la priorité décodée des actions.
            let controls = l.controls(&open);
            let hits = l.action_hits();
            assert_eq!(
                controls[controls.len() - 5..],
                [hits[2], hits[1], hits[0], hits[4], hits[3]]
            );
            // GOALS/STUFF : touches distinctes ; double bascule = état initial.
            let goals = Action::Command("hud_goals".into());
            let tools = Action::Command("hud_tools".into());
            assert_ne!(scene_ui::key(&goals), scene_ui::key(&tools));
            let mut state = open;
            assert!(state.toggle_goals());
            assert!(!state.toggle_goals());
            assert!(state.tools_open);
            assert!(!state.toggle_tools());
            assert!(state.toggle_tools());
            // Retour : Échap est lié une seule fois à Back, sans doublon avec
            // une destination du HUD.
            let back = scene_ui::key(&Action::Back);
            assert_eq!(back, Some(macroquad::input::KeyCode::Escape));
            assert!(screens
                .iter()
                .all(|screen| scene_ui::key(&Action::Open(*screen)) != back));
        }
    }

    #[test]
    fn hud_edge_touches_are_inclusive_and_clamped_to_logical_area() {
        use reborn_render::scenes::{Action, Screen};
        let eps = 0.01;
        for window in [[938u32, 522u32], [1280, 720]] {
            let l = HudLayout::new(window[0] as f32, window[1] as f32);
            let state = HudState::default();
            let cases = [
                (l.hit(l.vip, 0.), Action::Open(Screen::Vip)),
                (l.hit(l.coins_plus, 0.), Action::Open(Screen::Shop)),
                (l.hit(l.acorns_plus, 0.), Action::Open(Screen::Shop)),
                (l.hit(l.menu, 0.), Action::Open(Screen::Help)),
                (l.hit(l.goals, 10.), Action::Command("hud_goals".into())),
                (l.hit(l.stuff, 10.), Action::Command("hud_tools".into())),
                (l.hit(l.avatar, 0.), Action::Open(Screen::VillageStatus)),
            ];
            for (logical, action) in cases {
                let p = l.px(logical);
                let corners = [
                    [p.x, p.y],
                    [p.x + p.w, p.y],
                    [p.x, p.y + p.h],
                    [p.x + p.w, p.y + p.h],
                ];
                for point in corners {
                    assert_eq!(
                        scene_ui::village_hit(&l, &state, point, window).as_ref(),
                        Some(&action),
                        "{window:?} {logical:?} {point:?}"
                    );
                }
                // Un epsilon hors cible ne déclenche aucun contrôle (bords
                // non bornés à la zone logique uniquement).
                if logical.x > 0. {
                    assert_eq!(
                        scene_ui::village_hit(&l, &state, [p.x - eps, p.y + eps], window),
                        None,
                        "gauche {logical:?}"
                    );
                }
                if logical.y > 0. {
                    assert_eq!(
                        scene_ui::village_hit(&l, &state, [p.x + eps, p.y - eps], window),
                        None,
                        "haut {logical:?}"
                    );
                }
                if logical.x + logical.w < l.logical_width {
                    assert_eq!(
                        scene_ui::village_hit(&l, &state, [p.x + p.w + eps, p.y + eps], window),
                        None,
                        "droite {logical:?}"
                    );
                }
                if logical.y + logical.h < l.logical_height {
                    assert_eq!(
                        scene_ui::village_hit(&l, &state, [p.x + eps, p.y + p.h + eps], window),
                        None,
                        "bas {logical:?}"
                    );
                }
            }
            // Hors fenêtre : rien.
            let w = window[0] as f32;
            let h = window[1] as f32;
            assert_eq!(scene_ui::village_hit(&l, &state, [-1., -1.], window), None);
            assert_eq!(
                scene_ui::village_hit(&l, &state, [w + 1., h + 1.], window),
                None
            );
        }
    }

    #[test]
    fn progress_flash_is_restarted_and_returns_to_name() {
        let mut clock = ProgressFlash::default();
        let mut hud = HudState::default();
        clock.tick(&mut hud, (3, 1), 0.);
        assert_eq!(hud.a00, FADE_INIT);
        clock.tick(&mut hud, (3, 2), 0.);
        clock.tick(&mut hud, (3, 2), 0.25);
        assert_eq!(hud.a00, 250.);
        clock.tick(&mut hud, (4, 0), 0.);
        assert_eq!(hud.a00, FADE_SPAN);
        clock.tick(&mut hud, (4, 0), 2.);
        assert_eq!(hud.a00, FADE_INIT);
    }

    #[test]
    fn progress_flash_handles_two_gains_level_up_pause_and_maximum() {
        // HUD07 : horloge injectée (`seconds`), deux gains, montée de niveau,
        // pause (aucun tick) et maximum. Aucune durée n'est codée ailleurs que
        // dans `FLASH_DECAY_PER_SECOND`.
        let mut clock = ProgressFlash::default();
        let mut hud = HudState::default();
        // Premier tick : pas de gain, le nom reste pleinement visible.
        clock.tick(&mut hud, (3, 10), 1. / 60.);
        assert_eq!(hud.a00, FADE_INIT);
        assert_eq!(name_alpha(hud.a00), FADE_LEVEL);
        assert_eq!(xp_alpha(hud.a00), 0.);
        // Premier gain : le fondu repart de 500 (nom masqué, barre XP pleine).
        clock.tick(&mut hud, (3, 12), 1. / 60.);
        assert_eq!(hud.a00, FADE_SPAN);
        assert_eq!(name_alpha(hud.a00), 0.);
        assert_eq!(xp_alpha(hud.a00), FADE_LEVEL);
        // Décroissance : une seconde de ticks à 60 i/s ramène le nom, la
        // barre XP disparaît dès la moitié.
        let before = hud.a00;
        clock.tick(&mut hud, (3, 12), 0.25);
        assert_eq!(hud.a00, before - 250.);
        assert_eq!(xp_alpha(hud.a00), 127.5);
        assert_eq!(name_alpha(hud.a00), 0.);
        for _ in 0..45 {
            clock.tick(&mut hud, (3, 12), 1. / 60.);
        }
        assert!(
            (hud.a00 - FADE_INIT).abs() < 0.01,
            "accumulation flottante : {}",
            hud.a00
        );
        // Un dernier pas plus long borne exactement à `FADE_INIT`.
        clock.tick(&mut hud, (3, 12), 5.);
        assert_eq!(hud.a00, FADE_INIT);
        assert_eq!(name_alpha(hud.a00), FADE_LEVEL);
        assert_eq!(xp_alpha(hud.a00), 0.);
        // Deuxième gain pendant la décroissance : le fondu est relancé, pas
        // cumulé (jamais au-delà de `FADE_SPAN`).
        clock.tick(&mut hud, (3, 14), 0.);
        clock.tick(&mut hud, (3, 14), 0.3);
        assert_eq!(hud.a00, 200.);
        clock.tick(&mut hud, (3, 15), 0.3);
        assert_eq!(hud.a00, FADE_SPAN);
        // Montée de niveau : (4, 0) > (3, 15) malgré la remise à zéro de
        // l'XP, donc nouveau fondu.
        clock.tick(&mut hud, (3, 15), 0.1);
        assert_eq!(hud.a00, 400.);
        clock.tick(&mut hud, (4, 0), 0.1);
        assert_eq!(hud.a00, FADE_SPAN);
        // Pause : le client n'appelle plus `tick` ; l'état reste figé.
        let frozen = hud.a00;
        clock.tick(&mut hud, (4, 0), 0.2);
        let paused = hud.a00;
        assert_eq!(paused, frozen - 200.);
        // Reprise : la décroissance repart de la valeur figée (pas de saut)
        // et un gain survenu pendant la pause déclenche le fondu à la reprise.
        clock.tick(&mut hud, (4, 0), 0.05);
        assert_eq!(hud.a00, paused - 50.);
        clock.tick(&mut hud, (4, 3), 0.05);
        assert_eq!(hud.a00, FADE_SPAN);
        for _ in 0..60 {
            clock.tick(&mut hud, (4, 3), 1. / 60.);
        }
        assert!((hud.a00 - FADE_INIT).abs() < 0.01, "{}", hud.a00);
        clock.tick(&mut hud, (4, 3), 5.);
        assert_eq!(hud.a00, FADE_INIT);
        // Maximum : progression figée ou nulle ne relance rien, le nom reste
        // visible, la barre XP n'est plus dessinée (fraction absente côté HUD).
        for _ in 0..10 {
            clock.tick(&mut hud, (4, 3), 0.5);
        }
        assert_eq!(hud.a00, FADE_INIT);
        assert_eq!(name_alpha(hud.a00), FADE_LEVEL);
        let layout = HudLayout::new(1280., 720.);
        // Fraction maximale : remplissage complet, 100 %, jamais au-delà.
        let (fill, percent, _) = xp_geometry(&layout, 147, 1.0);
        assert_eq!(fill.w, layout.xp_zone.w.trunc());
        assert_eq!(percent, Some(100));
        // Deltas dégénérés : négatif ou NaN ne font pas avancer le fondu,
        // un delta infini le termine.
        clock.tick(&mut hud, (4, 3), -1.0);
        assert_eq!(hud.a00, FADE_INIT);
        clock.tick(&mut hud, (4, 4), 0.5);
        assert_eq!(hud.a00, FADE_SPAN);
        clock.tick(&mut hud, (4, 4), f32::NAN);
        assert_eq!(hud.a00, FADE_SPAN);
        clock.tick(&mut hud, (4, 4), f32::INFINITY);
        assert_eq!(hud.a00, FADE_INIT);
        // Géométrie XP aux quatre tailles utiles : remplissage borné à la
        // zone utile, pourcentage plafonné à 100, stylo dans la zone.
        for (w, h) in [(938., 522.), (1168., 730.), (1280., 720.), (1024., 768.)] {
            let layout = HudLayout::new(w, h);
            let zone = layout.xp_zone;
            for ratio in [0., 0.379, 1.0] {
                let (fill, percent, pen) = xp_geometry(&layout, 5, ratio);
                assert!(fill.x >= zone.x - 0.01, "{w}x{h}");
                assert!(fill.x + fill.w <= zone.x + zone.w + 0.01, "{w}x{h}");
                assert!(percent.unwrap_or(0) <= 100, "{w}x{h}");
                assert!(
                    pen[0] >= zone.x && pen[0] <= zone.x + zone.w + 5.01,
                    "{w}x{h}"
                );
            }
        }
        // Durée supposée isolée : 500 unités à 1000 unités par seconde.
        assert_eq!(FLASH_DECAY_PER_SECOND, 1000.);
        assert_eq!(FLASH_DURATION_S, 1.0);
    }

    #[test]
    fn hud_hidden_diagnostics_do_not_consume_clicks() {
        let window = [1280, 720];
        let l = HudLayout::new(1280., 720.);
        let mut state = HudState::default();
        let r = Viewport::hud(window)
            .unwrap()
            .project(l.zoom_out.render_rect());
        let point = [r.origin[0] + r.size[0] * 0.5, r.origin[1] + r.size[1] * 0.5];
        assert!(scene_ui::village_hit(&l, &state, point, window).is_none());
        state.diagnostics = true;
        assert!(scene_ui::village_hit(&l, &state, point, window).is_some());
        state.toggle_goals();
        assert_eq!(
            scene_ui::village_hit(&l, &state, l.px(l.journal()).center(), window),
            Some(reborn_render::scenes::Action::Open(
                reborn_render::scenes::Screen::Quests
            ))
        );
    }

    #[test]
    fn hud_currency_boxes_keep_values_plus_buttons_and_targets_distinct() {
        use reborn_render::scenes::{Action, Screen};
        // HUD06 : zéro, grands nombres et gain simultané, aux quatre tailles
        // demandées et avec un libellé de langue longue synthétique.
        let long = "Sammlungsverwaltung und Sonderangebote ".repeat(4);
        let width_of = |text: &str| text.chars().count() as f32 * 11.;
        for (w, h) in [(938., 522.), (1168., 730.), (1280., 720.), (1024., 768.)] {
            let l = HudLayout::new(w, h);
            let coins_hit = l.hit(l.coins_plus, 0.);
            let acorns_hit = l.hit(l.acorns_plus, 0.);
            // Les deux cibles sont distinctes : le centre de l'une n'est pas
            // dans la marge de l'autre, ni dans le texte du solde voisin.
            assert!(!coins_hit.contains(l.acorns_plus.center()), "{w}x{h}");
            assert!(!acorns_hit.contains(l.coins_plus.center()), "{w}x{h}");
            for (balance, plus) in [(l.coins, l.coins_plus), (l.acorns, l.acorns_plus)] {
                // Fiches 59/60 et 6/11 : les boîtes décodées se touchent au
                // plus sur 1 unité (glands 745+110=855, `+` à 854), mais le
                // texte centré sur `w - 6` s'arrête avant le bouton.
                let available = balance.w - 6.;
                let text_x = balance.x + (balance.w - available) * 0.5;
                assert!(text_x >= balance.x, "{w}x{h}");
                assert!(
                    text_x + available <= plus.x + 0.01,
                    "{w}x{h} {balance:?} {plus:?}"
                );
                assert!(
                    (balance.x + balance.w - plus.x).max(0.) <= 1.01,
                    "{w}x{h} {balance:?} {plus:?}"
                );
                for value in [
                    scene_ui::counter(0u64),
                    scene_ui::counter(u64::MAX),
                    long.clone(),
                ] {
                    let (scale, shown) = hud_text_layout(&value, available, 0.68, &width_of);
                    assert!(scale >= MIN_LABEL_SCALE, "{w}x{h}");
                    assert!(width_of(&shown) * scale <= available + 0.01, "{w}x{h}");
                }
            }
            // Gain simultané : les deux soldes sont formatés au même instant,
            // sans inversion (pièces puis glands).
            let state = HudState::default();
            let window = [w as u32, h as u32];
            let coins_center = l.px(coins_hit).center();
            let acorns_center = l.px(acorns_hit).center();
            assert_eq!(
                scene_ui::village_hit(&l, &state, coins_center, window),
                Some(Action::Open(Screen::Shop)),
                "{w}x{h}"
            );
            assert_eq!(
                scene_ui::village_hit(&l, &state, acorns_center, window),
                Some(Action::Open(Screen::Shop)),
                "{w}x{h}"
            );
            assert_eq!(scene_ui::counter(12_345u64), "12,345");
            assert_eq!(scene_ui::counter(9_876_543u64), "9,876,543");
        }
    }

    #[test]
    fn hud_goals_journal_lists_no_fake_duplicates_and_tracks_quest_changes() {
        // HUD08 : liste vide, plusieurs lignes, changement de quête, doublon
        // de libellé filtré.
        assert!(journal_entries(None, None).is_empty());
        assert!(journal_entries(Some(""), Some("   ")).is_empty());
        let heading = "MessageHUD_Quest";
        let single = journal_entries(Some(heading), Some("Première quête"));
        assert_eq!(single, vec![(heading, 0.39), ("Première quête", 0.78)]);
        // Changement de quête : seule la nouvelle quête est affichée.
        let next = journal_entries(Some(heading), Some("Deuxième quête"));
        assert_eq!(next[1], ("Deuxième quête", 0.78));
        assert_ne!(single[1].0, next[1].0);
        // Un titre identique au libellé n'est pas affiché deux fois.
        let same = journal_entries(Some("Quêtes"), Some("Quêtes"));
        assert_eq!(same, vec![("Quêtes", 0.39)]);
        // Badge : 0 masque, un nombre positif affiche sa valeur décimale.
        assert_eq!(goals_badge_label(0), None);
        assert_eq!(goals_badge_label(1).as_deref(), Some("1"));
        assert_eq!(goals_badge_label(3).as_deref(), Some("3"));
        // Géométrie : le volet reste dans le cadre aux quatre tailles et ne
        // recouvre ni le bouton GOALS ni son badge.
        for (w, h) in [(938., 522.), (1168., 730.), (1280., 720.), (1024., 768.)] {
            let l = HudLayout::new(w, h);
            let journal = l.journal();
            assert!(journal.x >= 0. && journal.y >= 0., "{w}x{h}");
            assert!(journal.x + journal.w <= l.logical_width, "{w}x{h}");
            assert!(journal.y + journal.h <= l.logical_height, "{w}x{h}");
            assert!(!journal.overlaps(l.goals), "{w}x{h}");
            assert!(!journal.overlaps(l.goals_badge), "{w}x{h}");
            assert!(!journal.overlaps(l.goals_label), "{w}x{h}");
            // Ordre des contrôles : le journal est ajouté avant les actions
            // du volet droit, et GOALS/STUFF restent en dessous.
            let state = HudState {
                goals_open: true,
                tools_open: true,
                ..HudState::default()
            };
            let controls = l.controls(&state);
            let journal_index = controls
                .iter()
                .position(|hit| *hit == journal)
                .expect("volet gauche");
            assert_eq!(controls.len(), 7 + 1 + 5, "{w}x{h}: aucun contrôle factice");
            assert!(journal_index >= 7);
            // Retour : basculer deux fois referme le volet sans toucher au
            // volet droit.
            let mut toggled = state;
            assert!(!toggled.toggle_goals());
            assert!(toggled.tools_open);
            assert!(!l.controls(&toggled).contains(&journal));
        }
    }

    #[test]
    fn hud_stuff_column_draws_whole_labels_and_keeps_last_targets() {
        use reborn_render::scenes::{Action, Screen};
        // HUD09 : la découpe des libellés est la colonne (fiche 57), pas la
        // boîte de l'action. Le libellé 4 dépasse sous son icône de 4 unités
        // et doit rester entièrement dans la colonne.
        let l = HudLayout::new(938., 522.);
        assert!(l.action_labels[3].overlaps(l.actions[3]));
        assert!(l.action_labels[3].y + l.action_labels[3].h > l.actions[3].y + l.actions[3].h);
        for (index, label) in l.action_labels.iter().enumerate() {
            assert!(
                label.y >= l.actions_clip.y
                    && label.y + label.h <= l.actions_clip.y + l.actions_clip.h,
                "libellé {index} hors colonne"
            );
            assert!(label.x >= l.actions_clip.x);
            assert!(label.x + label.w <= l.actions_clip.x + l.actions_clip.w);
        }
        // Quatre tailles, langue longue : chaque libellé tronqué tient dans
        // sa boîte et la colonne reste clippée.
        let long = "Sonderangebot Mammutschutzgebühr Übergangsrabatt ".repeat(3);
        let width_of = |text: &str| text.chars().count() as f32 * 12.;
        for (w, h) in [(938., 522.), (1168., 730.), (1280., 720.), (1024., 768.)] {
            let l = HudLayout::new(w, h);
            for label in l.action_labels {
                let (scale, shown) = hud_text_layout(&long, label.w, 0.75, &width_of);
                assert!(scale >= MIN_LABEL_SCALE, "{w}x{h}");
                assert!(width_of(&shown) * scale <= label.w + 0.01, "{w}x{h}");
            }
        }
        // Dernière entrée (Menu) et fermeture du volet : pointeur, clavier et
        // touche désignent la même destination, et refermer retire les cinq
        // cibles.
        for window in [[938u32, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let l = HudLayout::new(window[0] as f32, window[1] as f32);
            let open = HudState {
                tools_open: true,
                ..HudState::default()
            };
            let closed = HudState::default();
            let last = 4usize;
            let center = l.px(l.action_hits()[last]).center();
            assert_eq!(
                scene_ui::village_hit(&l, &open, center, window),
                Some(Action::Open(Screen::Help)),
                "{window:?}"
            );
            assert_ne!(
                scene_ui::village_hit(&l, &closed, center, window),
                Some(Action::Open(Screen::Help)),
                "{window:?}"
            );
            // La cible du Menu reste dans la zone logique, et l'icône
            // dessinée reste dans la colonne clippée.
            let hit = l.action_hits()[last];
            assert!(hit.y + hit.h <= l.logical_height + 0.01, "{window:?}");
            assert!(l.actions[last].x >= l.actions_clip.x, "{window:?}");
            assert!(
                l.actions[last].y + l.actions[last].h <= l.actions_clip.y + l.actions_clip.h,
                "{window:?}"
            );
            // Chaque ligne du volet a une cible unique au pointeur.
            let mut targets = Vec::new();
            for index in 0..5 {
                let action =
                    scene_ui::village_hit(&l, &open, l.px(l.action_hits()[index]).center(), window)
                        .expect("cible du volet");
                assert!(!targets.contains(&action), "{window:?} {action:?}");
                targets.push(action);
            }
        }
    }

    #[test]
    fn hud_world_switch_closes_both_drawers_and_keeps_fade() {
        let mut state = HudState {
            goals_open: true,
            tools_open: true,
            a00: -250.,
            ..Default::default()
        };
        state.close_drawers();
        assert!(!state.goals_open && !state.tools_open);
        assert_eq!(state.a00, -250.);
        let l = HudLayout::new(938., 522.);
        let closed = l.controls(&state).len();
        let reopened = HudState {
            tools_open: true,
            ..state
        };
        assert_eq!(l.controls(&reopened).len(), closed + 5);
    }
}
