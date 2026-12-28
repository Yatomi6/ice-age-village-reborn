//! Panneau P=12 « Menu / pause » (dossier C23, `research/66-panneau-ui.md`).
//!
//! Implémentation 1:1 du corps décoded par C23, adaptée aux composants et au
//! skin actuels du client (aucun asset propriétaire dans le dépôt) :
//! - identifiant `P=12` (`0x0c`) ouvert par le bouton Menu du HUD (`49e3a4`),
//!   fermé par `4bcc38(UI, 0x0c, 0)` ;
//! - ordre de dessin : fiches `0…13` (boutons), puis `27…37` (libellés) par
//!   indice croissant (boucle `55e500`, confiance élevée) ;
//! - 14 fiches bouton (callbacks/cibles/sons de `5e0850` cas `0x0c`),
//!   11 fiches texte (clés `.LANG`, polices `0x51a/0x51b/0x51c/0x51f`) ;
//! - états survol/appui/focus et hitboxes `[a−2, a+w+2] × [b−2, b+h+2]`
//!   (`663d7c`, marges 5,5, confiance élevée sur la formule).
//!
//! Limites documentées par C23 §3, §10 et §12 :
//! - les rectangles absolus (`x/y/L/H`) vivent dans les données de panneau
//!   (`UI+1190[12]`), absentes du binaire et non extraites dans le cache :
//!   `MenuLayout` utilise une disposition de repli du client, aux coordonnées
//!   de référence 938×522 (`Défaut client, confiance basse`) ;
//! - les sprites/BSPRITE et la correspondance des polices internes avec les
//!   fichiers du cache ne sont pas établis : le kit `ui_reborn` et la police
//!   du client sont réutilisés ;
//! - la console de debug (`UI+1200f != 0`) n'est pas activée (activation non
//!   tracée, hors périmètre 1:1) ;
//! - les conditions `UI+b3e`/`641c8c()+0x31` (fiche 5) et la préférence QA
//!   `unlockDlcQA`/`64437c()+0x1c6` (fiche 7) sont exposées par `MenuState`.
//!
//! Conventions : `research/65-ui-socle.md`. Le kit commun reste dans
//! `ui_reborn.rs`.

use super::ui_reborn::{self, Bounds, ButtonState};
use super::*;

/// Identifiant de panneau `P=12` (`0x0c`), `497640(UI, 0x0c, 0, 1)` (§1).
#[allow(dead_code)]
pub(super) const PANEL_ID: u32 = 0x0c;

/// Nombre de fiches déclarées par la boucle `55e500` pour P=12 : boutons
/// `0…13` et libellés `27…37` (les fiches 14…17 et 19 restent masquées, §8).
#[allow(dead_code)]
pub(super) const FICHE_COUNT: usize = 38;

/// Échelle des textes dans le moteur d'origine : `1.0` (`0x3f800000`),
/// §6, confiance élevée. La police Reborn n'étant pas appariée à `0x51a`…
/// `0x51f` (C23 §12.7), `draw` adapte l'échelle avec `REBORN_FONT_SCALE`.
#[allow(dead_code)]
pub(super) const TEXT_SCALE: f32 = 1.0;
/// Échelle de la police bitmap du client (convention des panneaux Reborn,
/// ex. `ui_shop` : 0,6) pour tenir dans les lignes de 28 px de repli.
pub(super) const REBORN_FONT_SCALE: f32 = 0.6;
/// Ancre verticale de la police du client (convention `ui_shop::text_in`).
pub(super) const REBORN_TEXT_BASELINE: f32 = 0.72;
/// Alpha 255 des textes (§6, confiance élevée).
pub(super) const TEXT_ALPHA: u8 = 255;
/// Alignement 3 = centré (§6, confiance élevée).
#[allow(dead_code)]
pub(super) const TEXT_ALIGN_CENTER: u8 = 3;
/// Ombre noire en `(X+1, Y+1)` (`X+1`/`Y+1`), §6.
pub(super) const SHADOW_OFFSET: [f32; 2] = [1.0, 1.0];
/// Intensité de l'ombre `alpha × 1/3` (`DAT_165873c = 1/3`), soit 85 pour
/// 255 (§6, confiance élevée).
pub(super) const SHADOW_ALPHA: u8 = 85;
/// Couleur variante 0 = blanc `(1, 1, 1)` (`53f910` cas 0), §4/§6.
pub(super) const TEXT_WHITE: [u8; 3] = [255, 255, 255];
/// Variante 1 de la police `0x51c` (bleu-gris, `1658710/14/18`), §4.
#[allow(dead_code)]
pub(super) const FONT_C_VARIANT_1: [f32; 3] = [0.133, 0.588, 0.788];
/// Variante 10 de la police `0x51c` (vert, `16586dc/e0`), §4.
#[allow(dead_code)]
pub(super) const FONT_C_VARIANT_10: [f32; 3] = [0.341, 0.722, 0.0];

/// Polices internes `UI+1cf8` citées par P=12 (§4/§6/§10). La correspondance
/// avec un fichier du cache n'est pas établie (confiance basse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MenuFont {
    /// `0x51a` (préambule blanc via `78e550`, police des entrées 29, 32, 37).
    A,
    /// `0x51b` (entrées 27, 28).
    B,
    /// `0x51c` (entrées 30, 31, 34/36 selon le coefficient).
    C,
    /// `0x51f` (entrées 35, 36 selon le coefficient).
    F,
}

impl MenuFont {
    #[allow(dead_code)]
    pub(super) fn id(self) -> u16 {
        match self {
            Self::A => 0x51a,
            Self::B => 0x51b,
            Self::C => 0x51c,
            Self::F => 0x51f,
        }
    }
}

/// Source du libellé d'une fiche texte (§6). Toutes viennent d'une clé `.LANG`
/// sauf `DLC` (fiche 32), littéral hors `.LANG` à `1662bc4` (§6/§10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LabelSource {
    Lang(&'static str),
    Literal(&'static str),
}

/// Cible d'un callback de bouton (§8). Les cibles sans écran Reborn dédié
/// sont signalées par `activate` (journal, son décodé, aucune invention).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MenuTarget {
    Close,
    Settings,
    Contact,
    Help,
    Consent,
    AccountDeletion,
    Dlc,
    Credits,
    Privacy,
    Terms,
    Cookies,
}

/// État du panneau. Les drapeaux non résolus par C23 restent explicites.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct MenuState {
    missing_labels: [bool; 14],
    /// Fiche 5/27 : `UI+b3e != 0` et `641c8c()+0x31 == 0` (§8, non évalué).
    pub consent_visible: bool,
    /// Fiche 7/32 : préférence QA `unlockDlcQA` et `64437c()+0x1c6 != 0` (§8).
    pub dlc_visible: bool,
    /// `UI+11e84` : choisit la police de 34 (`== 3`) et 36 (`== 2`) (§6).
    pub layout_coefficient: u32,
    /// Fiche sélectionnée au clavier (parmi les boutons visibles avec callback).
    pub selected: Option<u16>,
    /// Vrai si le focus clavier est actif (sinon survol souris seul).
    pub keyboard_focus: bool,
}

/// Callback décodé d'une fiche bouton (`5e0850` cas `0x0c`, `6563b4`), §8.
/// Les fiches 1, 8 et 9 n'ont aucune liaison (`ret` pour 8/9).
pub(super) fn callback(fiche: u16) -> Option<MenuTarget> {
    match fiche {
        0 => Some(MenuTarget::Close),
        2 => Some(MenuTarget::Settings),
        3 => Some(MenuTarget::Contact),
        4 => Some(MenuTarget::Help),
        5 => Some(MenuTarget::Consent),
        6 => Some(MenuTarget::AccountDeletion),
        7 => Some(MenuTarget::Dlc),
        10 => Some(MenuTarget::Credits),
        11 => Some(MenuTarget::Privacy),
        12 => Some(MenuTarget::Terms),
        13 => Some(MenuTarget::Cookies),
        _ => None,
    }
}

/// Son du callback (§8/§9). Fiches 1, 8, 9 sans liaison et fiche 7 sans son.
pub(super) fn callback_sound(fiche: u16) -> Option<&'static str> {
    match fiche {
        0 => Some("sfx_ui_close"),
        2 | 3 | 10 => Some("sfx_ui_confirm"),
        4 | 5 | 6 | 11 | 12 | 13 => Some("sfx_ui_select"),
        _ => None,
    }
}

/// Pages web ouvertes par `3b2520`/`6f36cc` (fiches 4, 6, 11, 12, 13) :
/// échec hors réseau → `sfx_ui_denied` (§8).
pub(super) fn is_web_page(fiche: u16) -> bool {
    matches!(fiche, 4 | 6 | 11 | 12 | 13)
}

pub(super) const WEB_FAILURE_SOUND: &str = "sfx_ui_denied";

/// Son de retour d'une sous-page vers P=12 (`sfx_ui_back`, research/08).
pub(super) const BACK_SOUND: &str = "sfx_ui_back";

/// Issue d'une action du menu de pause P=12 (C39). Trois actions restent
/// distinctes : la fermeture du menu (fiche 0, retour au village), le retour
/// d'une sous-page vers P=12, et la sortie explicite du client. Aucune fiche
/// de P=12 ne déclenche la sortie du client (C23 §8).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MenuOutcome {
    /// Fiche 0 : fermeture du menu, retour au village (`sfx_ui_close`).
    Close,
    /// Retour d'une sous-page vers P=12 (`sfx_ui_back`).
    Back,
    /// Sous-page existante du client (Options ou Guide).
    OpenSubpage(Panel),
    /// Cible sans écran Reborn (journal, son décodé).
    Unavailable(MenuTarget),
    /// Sortie explicite du client, jamais produite par une fiche de P=12.
    ExitClient,
}

#[allow(dead_code)]
impl MenuOutcome {
    /// Son décodé associé à l'issue (`5e0850` cas 0x0c, research/66 §8/§9).
    pub(super) fn sound(self, fiche: u16) -> Option<&'static str> {
        match self {
            Self::Close => callback_sound(fiche),
            Self::Back => Some(BACK_SOUND),
            Self::OpenSubpage(_) => callback_sound(fiche),
            Self::Unavailable(_) if is_web_page(fiche) => Some(WEB_FAILURE_SOUND),
            Self::Unavailable(_) => callback_sound(fiche),
            Self::ExitClient => None,
        }
    }
}

/// Issue décidée par une fiche du panneau P=12, sans effet de bord. `None`
/// pour une fiche sans callback (1, 8, 9, 14…).
#[allow(dead_code)]
pub(super) fn outcome(fiche: u16) -> Option<MenuOutcome> {
    let target = callback(fiche)?;
    Some(match target {
        MenuTarget::Close => MenuOutcome::Close,
        // P=15/16/17 (MainSettings) : écran Proche = Options du client.
        MenuTarget::Settings => MenuOutcome::OpenSubpage(Panel::Options),
        // Fiche 4 (MainHelp) ouvre les pages web dans l'original ; le client
        // ouvre l'aide locale (Guide) à la place.
        MenuTarget::Help => MenuOutcome::OpenSubpage(Panel::Guide),
        other => MenuOutcome::Unavailable(other),
    })
}

/// Demande de sortie explicite du client, séparée de la fermeture du menu et
/// du retour. Aucune fiche de P=12 ne la produit ; l'appelant la consomme
/// pour fermer la fenêtre (branchement `main.rs` à faire par le coordinateur).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ExitRequest(bool);

#[allow(dead_code)]
impl ExitRequest {
    pub(super) fn request(&mut self) -> MenuOutcome {
        self.0 = true;
        MenuOutcome::ExitClient
    }

    pub(super) fn take(&mut self) -> bool {
        std::mem::take(&mut self.0)
    }

    pub(super) fn pending(&self) -> bool {
        self.0
    }
}

/// Visibilité d'une fiche bouton (`5e0850`, `4cbf70`/`4e3c54`, §8).
/// Fiches 14, 15, 16, 17 et 19 toujours masquées à l'ouverture.
pub(super) fn button_visible(fiche: u16, state: &MenuState) -> bool {
    if state.missing_labels.get(fiche as usize) == Some(&true) {
        return false;
    }
    match fiche {
        0 | 2 | 3 | 4 | 6 | 10 | 11 | 12 | 13 => true,
        5 => state.consent_visible,
        7 => state.dlc_visible,
        // 1 : aucune liaison ; 8, 9 : `ret` ; rôle des sprites non établi (§12.3).
        1 | 8 | 9 => false,
        _ => false,
    }
}

/// Visibilité d'une fiche texte (§6/§8). 27 suit la fiche 5 ; 32 suit la
/// fiche 7 (`fiche 7 +0x14 == 1`) ; 33 est un emplacement vide.
pub(super) fn text_visible(fiche: u16, state: &MenuState) -> bool {
    match fiche {
        27 => button_visible(5, state),
        32 => button_visible(7, state),
        33 => false,
        28..=37 => true,
        _ => false,
    }
}

/// Fiche bouton associée à une fiche texte (§6/§8). Appariement confirmé
/// pour 27/5, 28/6, 32/7 ; sémantique (confiance moyenne) pour les autres.
pub(super) fn label_button(fiche: u16) -> Option<u16> {
    match fiche {
        27 => Some(5),
        28 => Some(6),
        29 => Some(2),
        30 => Some(3),
        31 => Some(4),
        32 => Some(7),
        34 => Some(10),
        35 => Some(11),
        36 => Some(12),
        37 => Some(13),
        _ => None,
    }
}

/// Source, police et fonction de dessin d'une fiche texte (§6). La police de
/// 34 vaut `0x51a` si `UI+11e84 == 3`, sinon `0x51c` ; celle de 36 vaut
/// `0x51f` si `UI+11e84 == 2`, sinon `0x51a`.
/// Lignes visibles (texte, bouton) dans l'ordre visuel de `draw`: fiches
/// texte 27…37 filtrées par la visibilité du bouton apparié. Ordre unique
/// partagé par le dessin et la navigation clavier.
pub(super) fn visible_rows(state: &MenuState) -> Vec<(u16, u16)> {
    (27..=37)
        .filter_map(|text| {
            let button = label_button(text)?;
            button_visible(button, state).then_some((text, button))
        })
        .collect()
}

pub(super) fn text_label(fiche: u16, layout_coefficient: u32) -> Option<(LabelSource, MenuFont)> {
    match fiche {
        27 => Some((LabelSource::Lang("MessageDidomigate_Title"), MenuFont::B)),
        28 => Some((LabelSource::Lang("MainAccount_Deletion"), MenuFont::B)),
        29 => Some((LabelSource::Lang("MainSettings"), MenuFont::A)),
        30 => Some((LabelSource::Lang("MainCustomerSupport"), MenuFont::C)),
        31 => Some((LabelSource::Lang("MainHelp"), MenuFont::C)),
        32 => Some((LabelSource::Literal("DLC"), MenuFont::A)),
        34 => Some((
            LabelSource::Lang("MainAbout"),
            if layout_coefficient == 3 {
                MenuFont::A
            } else {
                MenuFont::C
            },
        )),
        35 => Some((LabelSource::Lang("MainPrivacyPolicy"), MenuFont::F)),
        36 => Some((
            LabelSource::Lang("MainTermsOfUse"),
            if layout_coefficient == 2 {
                MenuFont::F
            } else {
                MenuFont::A
            },
        )),
        37 => Some((
            LabelSource::Lang("MessageDisclaimer_CookiesPolicy"),
            MenuFont::A,
        )),
        _ => None,
    }
}

/// Couleur du texte des armements normaux : variante 0 blanche (§6). Les
/// variantes 1/10 de `0x51c` sont la préparation du préambule (§4) ; les
/// fonctions de dessin rappellent la variante 0.
pub(super) fn text_color(_font: MenuFont) -> Color {
    ui_reborn::color(TEXT_WHITE[0], TEXT_WHITE[1], TEXT_WHITE[2], TEXT_ALPHA)
}

/// Résout le libellé : clé `.LANG` via le cache ou littéral décodé `DLC`.
pub(super) fn localized_label(
    source: LabelSource,
    lang: &HashMap<String, String>,
) -> Option<String> {
    match source {
        LabelSource::Lang(key) => ui_reborn::localized(lang, key),
        LabelSource::Literal(text) => Some(text.to_string()),
    }
}

/// Disposition de repli du panneau P=12 aux coordonnées de référence 938×522.
/// **Défaut client, confiance basse** : les `x/y/L/H` de `UI+1190[12]` ne sont
/// pas disponibles dans le cache local (C23 §3 et §12.1). Les constantes
/// ci-dessous ne sont donc pas issues de Ghidra ; elles gardent l'ordre des
/// fiches et les formules de hitbox/centre de C23.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MenuLayout {
    pub panel: Bounds,
    /// Fiche 0 : retour (coin haut droit). Fiches 1, 8, 9 sans boîte dessinée.
    pub buttons: [Option<Bounds>; 14],
    /// Fiches texte 27…37 (indice `fiche - 27`), 33 vide.
    pub texts: [Option<Bounds>; 11],
}

#[allow(dead_code)]
pub(super) const REFERENCE_WIDTH: f32 = 938.0;
#[allow(dead_code)]
pub(super) const REFERENCE_HEIGHT: f32 = 522.0;
pub(super) const FALLBACK_PANEL: Bounds = Bounds {
    x: 24.0,
    y: 56.0,
    w: 890.0,
    h: 378.0,
};
pub(super) const FALLBACK_ROW_WIDTH: f32 = 340.0;
pub(super) const FALLBACK_ROW_HEIGHT: f32 = 28.0;
pub(super) const FALLBACK_ROW_GAP: f32 = 4.0;
pub(super) const FALLBACK_ROW_TOP: f32 = 32.0;
pub(super) const FALLBACK_CLOSE: [f32; 4] = [32.0, 32.0, 0.0, 8.0];

impl MenuLayout {
    pub(super) fn new() -> Self {
        let panel = FALLBACK_PANEL;
        let row_x = panel.x + (panel.w - FALLBACK_ROW_WIDTH) / 2.0;
        let row = |index: usize| Bounds {
            x: row_x,
            y: panel.y + FALLBACK_ROW_TOP + index as f32 * (FALLBACK_ROW_HEIGHT + FALLBACK_ROW_GAP),
            w: FALLBACK_ROW_WIDTH,
            h: FALLBACK_ROW_HEIGHT,
        };
        // Lignes appariées texte ↔ bouton (ordre des fiches texte 27…37).
        let row_of = |fiche: u16| -> Option<usize> {
            match fiche {
                5 | 27 => Some(0),
                6 | 28 => Some(1),
                2 | 29 => Some(2),
                3 | 30 => Some(3),
                4 | 31 => Some(4),
                7 | 32 => Some(5),
                10 | 34 => Some(6),
                11 | 35 => Some(7),
                12 | 36 => Some(8),
                13 | 37 => Some(9),
                _ => None,
            }
        };
        let mut buttons = [None; 14];
        for fiche in 0..14u16 {
            if let Some(index) = row_of(fiche) {
                buttons[fiche as usize] = Some(row(index));
            }
        }
        // Fiche 0 : bouton retour, coin haut droit (marges client).
        buttons[0] = Some(Bounds {
            x: panel.x + panel.w - FALLBACK_CLOSE[0] - 12.0,
            y: panel.y + FALLBACK_CLOSE[3],
            w: FALLBACK_CLOSE[0],
            h: FALLBACK_CLOSE[1],
        });
        let mut texts = [None; 11];
        for fiche in 27..=37u16 {
            if fiche == 33 {
                continue;
            }
            let target = label_button(fiche).unwrap_or(fiche);
            if let Some(index) = row_of(target) {
                texts[(fiche - 27) as usize] = Some(row(index));
            }
        }
        Self {
            panel,
            buttons,
            texts,
        }
    }

    pub(super) fn button(&self, fiche: u16) -> Option<Bounds> {
        self.buttons.get(fiche as usize).copied().flatten()
    }

    pub(super) fn text(&self, fiche: u16) -> Option<Bounds> {
        fiche
            .checked_sub(27)
            .and_then(|i| self.texts.get(i as usize).copied().flatten())
    }
}

/// Hitbox bouton : marges 5,5 centrées (`6642c0`/`663d7c`) ramenées au
/// rectangle `[a−2, a+w+2] × [b−2, b+h+2]` (§8, confiance élevée sur la
/// formule ; aucune extension propre à P=12).
pub(super) fn hitbox(bounds: Bounds) -> Bounds {
    Bounds {
        x: bounds.x - 2.0,
        y: bounds.y - 2.0,
        w: bounds.w + 4.0,
        h: bounds.h + 4.0,
    }
}

/// Centre d'une fiche texte : `X = x + (L>>1)`, `Y = T + (H>>1) + Y3(12,i)`
/// (§2/§6). `y3` vaut 0 en repli (décalages `4db290` absents des données).
pub(super) fn text_position(bounds: Bounds, y3: f32) -> [f32; 2] {
    [
        bounds.x + (bounds.w * 0.5).floor(),
        bounds.y + (bounds.h * 0.5).floor() + y3,
    ]
}

/// États d'un bouton à partir du survol, de l'appui et du focus (kit actuel ;
/// équivalence survol/focus des états 3/4/5/6 de C23 §8, confiance moyenne).
pub(super) fn button_state(hovered: bool, down: bool, focused: bool) -> ButtonState {
    ButtonState {
        hovered,
        pressed: hovered && down,
        focused,
    }
}

impl MenuState {
    pub fn sync_language(&mut self, lang: &HashMap<String, String>) {
        for text in 27..=37 {
            if let (Some(button), Some((source, _))) = (
                label_button(text),
                text_label(text, self.layout_coefficient),
            ) {
                self.missing_labels[button as usize] = localized_label(source, lang).is_none();
            }
        }
        if self.selected.is_some_and(|id| !button_visible(id, self)) {
            self.focus_lost();
        }
    }

    /// Boutons visibles avec callback, dans l'ordre visuel : fermeture en
    /// tête puis lignes compactes 27…37 (même ordre que `draw`, clavier).
    pub(super) fn visible_actions(&self) -> Vec<u16> {
        let mut actions = Vec::new();
        if button_visible(0, self) && callback(0).is_some() {
            actions.push(0);
        }
        actions.extend(
            visible_rows(self)
                .into_iter()
                .map(|(_, button)| button)
                .filter(|&button| callback(button).is_some()),
        );
        actions
    }

    pub(super) fn select_next(&mut self) {
        let actions = self.visible_actions();
        if actions.is_empty() {
            self.selected = None;
            return;
        }
        let current = if self.keyboard_focus {
            self.selected
        } else {
            None
        };
        let next = match current.and_then(|s| actions.iter().position(|&f| f == s)) {
            Some(index) => actions[(index + 1) % actions.len()],
            None => actions[0],
        };
        self.selected = Some(next);
        self.keyboard_focus = true;
    }

    pub(super) fn select_prev(&mut self) {
        let actions = self.visible_actions();
        if actions.is_empty() {
            self.selected = None;
            return;
        }
        let current = if self.keyboard_focus {
            self.selected
        } else {
            None
        };
        let prev = match current.and_then(|s| actions.iter().position(|&f| f == s)) {
            Some(index) => actions[(index + actions.len() - 1) % actions.len()],
            None => actions[actions.len() - 1],
        };
        self.selected = Some(prev);
        self.keyboard_focus = true;
    }

    /// Fiche activable au clavier (`None` si le focus clavier est perdu ou si
    /// la sélection est devenue masquée).
    pub(super) fn selected_action(&self) -> Option<u16> {
        if !self.keyboard_focus {
            return None;
        }
        self.selected
            .filter(|&fiche| button_visible(fiche, self) && callback(fiche).is_some())
    }

    /// Perte de focus (clic souris, sortie de fenêtre, interruption) : efface
    /// la sélection clavier pour qu'aucune activation différée ne se produise.
    #[allow(dead_code)]
    pub(super) fn focus_lost(&mut self) {
        self.keyboard_focus = false;
        self.selected = None;
    }
}

fn open_panel(panel: &mut Option<Panel>, fade: &mut Fade, target: Panel) {
    *panel = Some(target);
    fade.elapsed_ms = 0;
    fade.open = true;
}

/// Un fondu de panneau est en cours (`Fade::open` et durée non écoulée).
/// Pendant cette transition, aucune activation ni aucun retour ne passe.
pub(super) fn transition_locked(fade: &Fade) -> bool {
    fade.open && fade.elapsed_ms < Transition::PANEL.duration_ms
}

/// Vrai quand le panneau est entièrement affiché (`fx.alpha == 1.0`) :
/// seules les zones tactiles de cette phase captent un clic. `draw` et le
/// verrou `Rows` de `main.rs` partagent la même règle.
pub(super) fn input_ready(fx: Effect) -> bool {
    fx.alpha >= 1.0
}

/// Vrai si l'entrée peut encore atteindre le village. Faux dès qu'un panneau
/// est ouvert, en particulier P=12 ou une de ses sous-pages : aucun clic,
/// molette ou raccourci ne doit fuir vers le village.
#[allow(dead_code)]
pub(super) fn world_receives_input(panel: Option<Panel>) -> bool {
    panel.is_none()
}

/// Cible d'un retour depuis une sous-page du menu de pause.
#[allow(dead_code)]
pub(super) fn back_target(panel: Panel) -> Option<Panel> {
    match panel {
        Panel::Options | Panel::Guide => Some(Panel::Help),
        _ => None,
    }
}

/// Retour d'une sous-page vers P=12. Distinct de la fermeture du menu
/// (fiche 0) et de la sortie du client : la pile reste dans le menu et le
/// son est `sfx_ui_back`. Refusé pendant la transition ; rend `true` si une
/// sous-page a été refermée.
#[allow(dead_code)]
pub(super) fn back(
    panel: &mut Option<Panel>,
    fade: &mut Fade,
    audio: &mut Option<AudioEngine>,
) -> bool {
    let Some(current) = *panel else {
        return false;
    };
    let Some(target) = back_target(current) else {
        return false;
    };
    if transition_locked(fade) {
        return false;
    }
    *panel = Some(target);
    fade.open = true;
    if let Some(a) = audio.as_mut() {
        a.play_label(BACK_SOUND, 0.6);
    }
    true
}

/// Applique un callback de bouton (§8/§9). Les cibles sans écran Reborn
/// (P=25, P=34, P=41, pages web) sont traitées sans inventer de contenu :
/// journal + son décodé ; les pages web échouent avec `sfx_ui_denied` (pas de
/// navigateur intégré). Une activation pendant la transition est ignorée.
pub(super) fn activate(
    fiche: u16,
    panel: &mut Option<Panel>,
    fade: &mut Fade,
    audio: &mut Option<AudioEngine>,
) {
    if panel.is_some() && transition_locked(fade) {
        return;
    }
    let Some(outcome) = outcome(fiche) else {
        return;
    };
    match outcome {
        MenuOutcome::Close => {
            *panel = None;
            fade.set(false);
        }
        MenuOutcome::OpenSubpage(target) => open_panel(panel, fade, target),
        MenuOutcome::Unavailable(target) => {
            event!(
                3,
                "menu P=12 fiche {} cible {:?} non disponible dans Reborn",
                fiche,
                target
            );
        }
        MenuOutcome::Back | MenuOutcome::ExitClient => {}
    }
    if let (Some(label), Some(a)) = (outcome.sound(fiche), audio.as_mut()) {
        a.play_label(label, 0.6);
    }
}

/// Dessine le panneau P=12 : boutons `0…13` puis libellés `27…37` (§2).
pub(super) fn draw(hits: &mut Rows, ui: &Ui<'_, '_>, state: &MenuState, fx: Effect) {
    let mut layout = MenuLayout::new();
    // Même grille compacte pour le dessin et la saisie après filtrage de la langue.
    let visible = visible_rows(state);
    let pitch = (layout.panel.h - 2. * FALLBACK_ROW_TOP) / visible.len().max(1) as f32;
    for (row, (text, id)) in visible.into_iter().enumerate() {
        if let Some(bounds) = layout.buttons[id as usize].as_mut() {
            bounds.y = layout.panel.y + FALLBACK_ROW_TOP + row as f32 * pitch;
            bounds.h = pitch - FALLBACK_ROW_GAP;
            layout.texts[(text - 27) as usize] = Some(*bounds);
        }
    }
    let a = fx.alpha;
    let mouse: [f32; 2] = mouse_position().into();
    let ready = input_ready(fx);
    let down = ready && is_mouse_button_down(MouseButton::Left);
    // Aucune texture propre (C23 §10) : cadre du kit commun.
    ui_reborn::draw_panel(
        ui,
        layout.panel,
        with_alpha(ui_reborn::ICE, a),
        with_alpha(WHITE, a),
    );
    for fiche in 0..14u16 {
        if !button_visible(fiche, state) {
            continue;
        }
        let Some(bounds) = layout.button(fiche) else {
            continue;
        };
        let hit = hitbox(bounds);
        let pixel = ui.pixel_rect(hit.rect());
        let hovered = ready && pixel.contains(mouse.into());
        let focused = ready && state.keyboard_focus && state.selected == Some(fiche);
        let visual = button_state(hovered, down, focused);
        if fiche == 0 {
            ui_reborn::draw_close(ui, bounds, fx);
            if focused {
                ui_reborn::focus(ui.pixel_rect(bounds.rect()));
            }
        } else {
            ui_reborn::action(ui, bounds, false, true, visual, a);
            if focused {
                ui_reborn::focus(ui.pixel_rect(bounds.rect()));
            }
        }
        if ready {
            hits.add(hit.rect(), Selection::MenuAction(fiche as usize));
        }
    }
    for fiche in 27..=37u16 {
        if !text_visible(fiche, state) {
            continue;
        }
        let Some((source, font)) = text_label(fiche, state.layout_coefficient) else {
            continue;
        };
        let Some(bounds) = layout.text(fiche) else {
            continue;
        };
        let Some(label) = localized_label(source, ui.lang) else {
            continue;
        };
        let cx = text_position(bounds, 0.0)[0];
        // Adaptation au client : l'échelle 1.0 décodée vaut pour la police
        // d'origine ; la police Reborn utilise la convention des panneaux.
        let available = (bounds.w - 8.0).max(1.0);
        let scale = hud_label_scale(ui.font.line_width(&label), available, REBORN_FONT_SCALE);
        let label = ui.fit(&label, available, scale);
        let cy = bounds.y + bounds.h * REBORN_TEXT_BASELINE;
        let shadow = with_alpha(Color::from_rgba(0, 0, 0, SHADOW_ALPHA), a);
        ui.text(
            &label,
            cx + SHADOW_OFFSET[0],
            cy + SHADOW_OFFSET[1],
            scale,
            shadow,
            Align::Center,
            fx,
        );
        ui.text(
            &label,
            cx,
            cy,
            scale,
            with_alpha(text_color(font), a),
            Align::Center,
            fx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn language() -> HashMap<String, String> {
        [
            "MessageDidomigate_Title",
            "MainAccount_Deletion",
            "MainSettings",
            "MainCustomerSupport",
            "MainHelp",
            "MainAbout",
            "MainPrivacyPolicy",
            "MainTermsOfUse",
            "MessageDisclaimer_CookiesPolicy",
        ]
        .into_iter()
        .enumerate()
        .map(|(index, key)| (key.to_string(), format!("Localized {index}")))
        .collect()
    }

    #[test]
    fn layout_boxes_and_hitboxes_follow_decoded_margins() {
        let layout = MenuLayout::new();
        let screen = Bounds {
            x: 0.0,
            y: 0.0,
            w: REFERENCE_WIDTH,
            h: REFERENCE_HEIGHT,
        };
        assert!(layout.panel.x >= 0.0 && layout.panel.y >= 0.0);
        assert!(layout.panel.x + layout.panel.w <= screen.w);
        assert!(layout.panel.y + layout.panel.h <= screen.h);
        let mut row_hits = Vec::new();
        for fiche in 0..14u16 {
            let Some(bounds) = layout.button(fiche) else {
                assert!(matches!(fiche, 1 | 8 | 9));
                continue;
            };
            assert!(bounds.x >= layout.panel.x && bounds.y >= layout.panel.y);
            assert!(bounds.x + bounds.w <= layout.panel.x + layout.panel.w);
            assert!(bounds.y + bounds.h <= layout.panel.y + layout.panel.h);
            let hit = hitbox(bounds);
            assert_eq!(hit.x, bounds.x - 2.0);
            assert_eq!(hit.y, bounds.y - 2.0);
            assert_eq!(hit.w, bounds.w + 4.0);
            assert_eq!(hit.h, bounds.h + 4.0);
            assert!(hit.x >= 0.0 && hit.y >= 0.0);
            assert!(hit.x + hit.w <= screen.w && hit.y + hit.h <= screen.h);
            if fiche != 0 {
                for other in &row_hits {
                    assert!(!hit.overlaps(*other));
                }
                row_hits.push(hit);
            }
        }
        assert_eq!(row_hits.len(), 10);
        for fiche in 27..=37u16 {
            if fiche == 33 {
                assert!(layout.text(fiche).is_none());
                continue;
            }
            let bounds = layout.text(fiche).expect("texte apparié");
            assert!(
                bounds.x >= layout.panel.x
                    && bounds.x + bounds.w <= layout.panel.x + layout.panel.w
            );
            let [x, y] = text_position(bounds, 0.0);
            assert_eq!(x, bounds.x + (bounds.w * 0.5).floor());
            assert_eq!(y, bounds.y + (bounds.h * 0.5).floor());
            assert_eq!(text_position(bounds, 6.0)[1], y + 6.0);
        }
        assert_eq!(layout.button(14), None);
    }

    #[test]
    fn normal_texts_use_decoded_lang_keys_and_fonts() {
        let lang = language();
        for (fiche, _key) in [
            (27, "MessageDidomigate_Title"),
            (28, "MainAccount_Deletion"),
            (29, "MainSettings"),
            (30, "MainCustomerSupport"),
            (31, "MainHelp"),
            (34, "MainAbout"),
            (35, "MainPrivacyPolicy"),
            (36, "MainTermsOfUse"),
            (37, "MessageDisclaimer_CookiesPolicy"),
        ] {
            let (source, _) = text_label(fiche, 0).expect("spec");
            assert_eq!(source, LabelSource::Lang(_key));
            assert!(localized_label(source, &lang).is_some());
            assert_eq!(localized_label(source, &HashMap::new()), None);
        }
        let (source, font) = text_label(32, 0).unwrap();
        assert_eq!(source, LabelSource::Literal("DLC"));
        assert_eq!(font, MenuFont::A);
        assert_eq!(
            localized_label(source, &HashMap::new()).as_deref(),
            Some("DLC")
        );
        assert_eq!(text_label(33, 0), None);
        // 34 : 0x51a si UI+11e84 == 3, sinon 0x51c.
        assert_eq!(text_label(34, 0).unwrap().1, MenuFont::C);
        assert_eq!(text_label(34, 3).unwrap().1, MenuFont::A);
        // 36 : 0x51f si UI+11e84 == 2, sinon 0x51a.
        assert_eq!(text_label(36, 0).unwrap().1, MenuFont::A);
        assert_eq!(text_label(36, 2).unwrap().1, MenuFont::F);
        assert_eq!(
            [
                text_label(27, 0).unwrap().1,
                text_label(28, 0).unwrap().1,
                text_label(29, 0).unwrap().1,
                text_label(30, 0).unwrap().1,
                text_label(31, 0).unwrap().1,
                text_label(35, 0).unwrap().1,
                text_label(37, 0).unwrap().1,
            ],
            [
                MenuFont::B,
                MenuFont::B,
                MenuFont::A,
                MenuFont::C,
                MenuFont::C,
                MenuFont::F,
                MenuFont::A
            ]
        );
        assert_eq!(MenuFont::A.id(), 0x51a);
        assert_eq!(MenuFont::B.id(), 0x51b);
        assert_eq!(MenuFont::C.id(), 0x51c);
        assert_eq!(MenuFont::F.id(), 0x51f);
        assert_eq!(TEXT_SCALE, 1.0);
        assert_eq!(REBORN_FONT_SCALE, 0.6);
        assert_eq!(REBORN_TEXT_BASELINE, 0.72);
        assert_eq!(TEXT_ALPHA, 255);
        assert_eq!(TEXT_ALIGN_CENTER, 3);
        assert_eq!(SHADOW_OFFSET, [1.0, 1.0]);
        assert_eq!(SHADOW_ALPHA, 85);
        assert_eq!(FONT_C_VARIANT_1, [0.133, 0.588, 0.788]);
        assert_eq!(FONT_C_VARIANT_10, [0.341, 0.722, 0.0]);
    }

    #[test]
    fn visibility_hides_consent_dlc_and_masked_fiches() {
        let state = MenuState::default();
        assert!(!button_visible(5, &state));
        assert!(!button_visible(7, &state));
        assert!(!text_visible(27, &state));
        assert!(!text_visible(32, &state));
        assert!(text_visible(28, &state) && text_visible(29, &state));
        for fiche in [14, 15, 16, 17, 19] {
            assert!(!button_visible(fiche, &state));
        }
        for fiche in [1, 8, 9] {
            assert!(!button_visible(fiche, &state));
            assert_eq!(callback(fiche), None);
        }
        let consent = MenuState {
            consent_visible: true,
            ..state.clone()
        };
        assert!(button_visible(5, &consent));
        assert!(text_visible(27, &consent));
        let dlc = MenuState {
            dlc_visible: true,
            ..state
        };
        assert!(button_visible(7, &dlc));
        assert!(text_visible(32, &dlc));
    }

    #[test]
    fn callbacks_targets_and_sounds_match_dossier() {
        let expected = [
            (0, Some(MenuTarget::Close), Some("sfx_ui_close")),
            (1, None, None),
            (2, Some(MenuTarget::Settings), Some("sfx_ui_confirm")),
            (3, Some(MenuTarget::Contact), Some("sfx_ui_confirm")),
            (4, Some(MenuTarget::Help), Some("sfx_ui_select")),
            (5, Some(MenuTarget::Consent), Some("sfx_ui_select")),
            (6, Some(MenuTarget::AccountDeletion), Some("sfx_ui_select")),
            (7, Some(MenuTarget::Dlc), None),
            (8, None, None),
            (9, None, None),
            (10, Some(MenuTarget::Credits), Some("sfx_ui_confirm")),
            (11, Some(MenuTarget::Privacy), Some("sfx_ui_select")),
            (12, Some(MenuTarget::Terms), Some("sfx_ui_select")),
            (13, Some(MenuTarget::Cookies), Some("sfx_ui_select")),
        ];
        for (fiche, target, sound) in expected {
            assert_eq!(callback(fiche), target);
            assert_eq!(callback_sound(fiche), sound);
        }
        for fiche in 14..=37u16 {
            assert_eq!(callback(fiche), None);
        }
        for fiche in [4, 6, 11, 12, 13] {
            assert!(is_web_page(fiche));
        }
        for fiche in [0, 2, 3, 5, 7, 10] {
            assert!(!is_web_page(fiche));
        }
        assert_eq!(WEB_FAILURE_SOUND, "sfx_ui_denied");
    }

    #[test]
    fn keyboard_cycles_visible_actions_and_skips_hidden() {
        let mut state = MenuState::default();
        assert_eq!(state.selected_action(), None);
        state.select_next();
        assert_eq!(state.selected, Some(0));
        assert!(state.keyboard_focus);
        assert_eq!(state.visible_actions(), vec![0, 6, 2, 3, 4, 10, 11, 12, 13]);
        for expected in [6, 2, 3, 4, 10, 11, 12, 13, 0] {
            state.select_next();
            assert_eq!(state.selected, Some(expected));
        }
        state.select_prev();
        assert_eq!(state.selected, Some(13));
        state.consent_visible = true;
        state.dlc_visible = true;
        assert_eq!(
            state.visible_actions(),
            vec![0, 5, 6, 2, 3, 4, 7, 10, 11, 12, 13]
        );
        state.selected = Some(5);
        assert_eq!(state.selected_action(), Some(5));
        state.consent_visible = false;
        assert_eq!(state.selected_action(), None);
    }

    #[test]
    fn activate_closes_or_routes_existing_panels() {
        let mut audio: Option<AudioEngine> = None;
        let ready = || Fade {
            elapsed_ms: Transition::PANEL.duration_ms,
            open: true,
        };
        let mut panel = Some(Panel::Help);
        let mut fade = ready();
        activate(0, &mut panel, &mut fade, &mut audio);
        assert_eq!(panel, None);
        assert!(!fade.open);

        let mut panel = Some(Panel::Help);
        let mut fade = ready();
        activate(2, &mut panel, &mut fade, &mut audio);
        assert_eq!(panel, Some(Panel::Options));
        assert!(fade.open && fade.elapsed_ms == 0);

        let mut panel = Some(Panel::Help);
        let mut fade = ready();
        activate(4, &mut panel, &mut fade, &mut audio);
        assert_eq!(panel, Some(Panel::Guide));

        for fiche in [3, 5, 6, 7, 10, 11, 12, 13] {
            let mut panel = Some(Panel::Help);
            let mut fade = ready();
            activate(fiche, &mut panel, &mut fade, &mut audio);
            assert_eq!(panel, Some(Panel::Help), "fiche {fiche}");
        }
        for fiche in [1, 8, 9, 14] {
            let mut panel = Some(Panel::Help);
            let mut fade = ready();
            activate(fiche, &mut panel, &mut fade, &mut audio);
            assert_eq!(panel, Some(Panel::Help));
        }
    }

    #[test]
    fn button_states_distinguish_hover_press_and_focus() {
        let normal = button_state(false, false, false);
        let hover = button_state(true, false, false);
        let press = button_state(true, true, false);
        let focus = button_state(false, false, true);
        assert_eq!(normal, ButtonState::default());
        assert!(hover.hovered && !hover.pressed);
        assert!(press.hovered && press.pressed);
        assert!(focus.focused && !focus.pressed);
        assert!(!button_state(false, true, false).pressed);
    }

    #[test]
    fn visible_rows_and_keyboard_order_follow_display() {
        let mut state = MenuState {
            consent_visible: true,
            dlc_visible: true,
            ..MenuState::default()
        };
        let rows: Vec<u16> = visible_rows(&state).into_iter().map(|(_, b)| b).collect();
        assert_eq!(rows, vec![5, 6, 2, 3, 4, 7, 10, 11, 12, 13]);
        assert_eq!(state.visible_actions()[1..], rows[..]);
        // Masquer une entrée sans traduction retire aussi sa ligne visuelle.
        let lang: HashMap<String, String> = language()
            .into_iter()
            .filter(|(key, _)| key != "MainSettings")
            .collect();
        state.sync_language(&lang);
        assert!(!button_visible(2, &state));
        assert_eq!(visible_rows(&state).len() + 1, rows.len());
        assert_eq!(
            state.visible_actions(),
            vec![0, 5, 6, 3, 4, 7, 10, 11, 12, 13]
        );
        // Restaurer la langue remet l'entrée à sa place visuelle.
        state.sync_language(&language());
        assert!(button_visible(2, &state));
        assert_eq!(state.visible_actions()[1..], rows[..]);
        // Focus sur une entrée masquée puis restauration de langue.
        state.selected = Some(2);
        state.keyboard_focus = true;
        state.sync_language(&lang);
        assert_eq!(state.selected_action(), None);
        state.sync_language(&language());
        assert_eq!(state.selected_action(), None);
        state.select_next();
        assert_eq!(state.selected_action(), Some(0));
        for expected in [5, 6, 2, 3, 4, 7, 10, 11, 12, 13] {
            state.select_next();
            assert_eq!(state.selected_action(), Some(expected));
        }
    }

    #[test]
    fn menu_geometry_stays_inside_required_viewports() {
        let layout = MenuLayout::new();
        for (w, h) in [(938., 522.), (1168., 730.), (1280., 720.), (1024., 768.)] {
            assert!(layout.panel.x >= 0.0 && layout.panel.y >= 0.0);
            assert!(layout.panel.x + layout.panel.w <= w);
            assert!(layout.panel.y + layout.panel.h <= h);
            let mut hits = Vec::new();
            for fiche in [0u16, 5, 6, 2, 3, 4, 7, 10, 11, 12, 13] {
                let bounds = layout.button(fiche).expect("bouton placé");
                let hit = hitbox(bounds);
                assert!(hit.x >= 0.0 && hit.y >= 0.0);
                assert!(hit.x + hit.w <= w && hit.y + hit.h <= h);
                if fiche != 0 {
                    assert!(hits.iter().all(|other: &Bounds| !hit.overlaps(*other)));
                    hits.push(hit);
                }
            }
        }
    }

    #[test]
    fn missing_labels_are_not_keyboard_targets() {
        let mut state = MenuState::default();
        state.sync_language(&HashMap::from([("MainSettings".into(), "Example".into())]));
        assert_eq!(state.visible_actions(), vec![0, 2]);
        state.sync_language(&HashMap::new());
        assert_eq!(state.visible_actions(), vec![0]);
    }

    #[test]
    fn localized_labels_never_expose_raw_keys_or_markers() {
        let lang = language();
        let marker: String = ['[', 'x', ']'].into_iter().collect();
        for fiche in 27..=37u16 {
            let Some((source, _)) = text_label(fiche, 0) else {
                continue;
            };
            if let Some(label) = localized_label(source, &lang) {
                assert!(!label.contains(&marker), "fiche {fiche}");
                if let LabelSource::Lang(key) = source {
                    assert_ne!(label, key, "fiche {fiche} expose la cle brute");
                }
            }
        }
        // Clé absente du cache : aucun texte brut n'est inventé.
        assert!(localized_label(
            LabelSource::Lang("MessageDidomigate_Title"),
            &HashMap::new()
        )
        .is_none());
        assert_eq!(
            localized_label(LabelSource::Literal("DLC"), &HashMap::new()).as_deref(),
            Some("DLC")
        );
    }

    #[test]
    fn two_cycles_open_subpage_back_close_reset_cleanly() {
        let mut audio: Option<AudioEngine> = None;
        let cycle = |subpage_fiche: u16, audio: &mut Option<AudioEngine>| {
            let mut fade = Fade::default();
            // Ouverture de P=12 (convention d'intégration du client).
            let mut panel: Option<Panel> = Some(Panel::Help);
            fade.open = true;
            fade.elapsed_ms = Transition::PANEL.duration_ms;
            assert!(!world_receives_input(panel));

            // Sous-page : Options (fiche 2) puis Guide (fiche 4).
            activate(subpage_fiche, &mut panel, &mut fade, audio);
            assert!(matches!(panel, Some(Panel::Options | Panel::Guide)));
            assert!(!world_receives_input(panel));
            fade.elapsed_ms = Transition::PANEL.duration_ms;

            // Retour : la pile reste dans le menu, le village reste bloqué.
            assert!(back(&mut panel, &mut fade, audio));
            assert_eq!(panel, Some(Panel::Help));
            assert_eq!(fade.elapsed_ms, Transition::PANEL.duration_ms);
            assert!(!world_receives_input(panel));

            // Fermeture : retour au village, seul état qui rend l'entrée.
            activate(0, &mut panel, &mut fade, audio);
            assert_eq!(panel, None);
            assert!(!fade.open);
            assert!(world_receives_input(panel));
        };
        cycle(2, &mut audio);
        cycle(4, &mut audio);
    }

    #[test]
    fn close_back_and_exit_client_are_distinct_outcomes() {
        assert_eq!(outcome(0), Some(MenuOutcome::Close));
        assert_eq!(MenuOutcome::Close.sound(0), Some("sfx_ui_close"));
        assert_eq!(outcome(2), Some(MenuOutcome::OpenSubpage(Panel::Options)));
        assert_eq!(outcome(4), Some(MenuOutcome::OpenSubpage(Panel::Guide)));
        assert_eq!(MenuOutcome::Back.sound(0), Some(BACK_SOUND));
        assert_ne!(MenuOutcome::Close, MenuOutcome::Back);
        assert_ne!(MenuOutcome::Close, MenuOutcome::ExitClient);
        assert_ne!(MenuOutcome::Back, MenuOutcome::ExitClient);
        for fiche in 0..=37u16 {
            assert_ne!(
                outcome(fiche),
                Some(MenuOutcome::ExitClient),
                "fiche {fiche}"
            );
        }
        assert_eq!(back_target(Panel::Options), Some(Panel::Help));
        assert_eq!(back_target(Panel::Guide), Some(Panel::Help));
        assert_eq!(back_target(Panel::Help), None);
        assert_eq!(back_target(Panel::Shop), None);

        // Un retour sur P=12 ne ferme pas le menu ; fiche 0 seule ferme.
        let mut panel = Some(Panel::Help);
        let mut fade = Fade {
            elapsed_ms: Transition::PANEL.duration_ms,
            open: true,
        };
        let mut audio: Option<AudioEngine> = None;
        assert!(!back(&mut panel, &mut fade, &mut audio));
        assert_eq!(panel, Some(Panel::Help));

        // Sortie explicite : demande séparée, consommée une seule fois.
        let mut exit = ExitRequest::default();
        assert!(!exit.pending());
        assert_eq!(exit.request(), MenuOutcome::ExitClient);
        assert!(exit.pending());
        assert!(exit.take());
        assert!(!exit.pending());

        for fiche in [1, 8, 9, 14, 15, 16, 17, 19] {
            assert_eq!(outcome(fiche), None, "fiche {fiche}");
        }
    }

    #[test]
    fn lost_focus_blocks_keyboard_activation_until_new_navigation() {
        let mut state = MenuState::default();
        state.select_next();
        assert_eq!(state.selected_action(), Some(0));
        state.focus_lost();
        assert!(!state.keyboard_focus);
        assert_eq!(state.selected, None);
        assert_eq!(state.selected_action(), None);
        // Une sélection résiduelle sans focus clavier n'est jamais activable.
        state.selected = Some(2);
        assert_eq!(state.selected_action(), None);
        state.select_next();
        assert_eq!(state.selected_action(), Some(0));
    }

    #[test]
    fn rapid_click_during_transition_is_ignored() {
        let mut panel = Some(Panel::Help);
        let mut fade = Fade {
            elapsed_ms: 0,
            open: true,
        };
        let mut audio: Option<AudioEngine> = None;
        assert!(transition_locked(&fade));
        assert!(!input_ready(Effect {
            alpha: 0.5,
            offset: [0.0, 0.0]
        }));
        activate(0, &mut panel, &mut fade, &mut audio);
        assert_eq!(panel, Some(Panel::Help));
        activate(2, &mut panel, &mut fade, &mut audio);
        assert_eq!(panel, Some(Panel::Help));

        // Une sous-page ouverte pendant son fondu refuse aussi le retour.
        fade.elapsed_ms = Transition::PANEL.duration_ms;
        assert!(input_ready(Effect::VISIBLE));
        assert!(!transition_locked(&fade));
        activate(2, &mut panel, &mut fade, &mut audio);
        assert_eq!(panel, Some(Panel::Options));
        assert!(transition_locked(&fade));
        assert!(!back(&mut panel, &mut fade, &mut audio));
        assert_eq!(panel, Some(Panel::Options));

        // Transition terminée : le retour redevient possible.
        fade.elapsed_ms = Transition::PANEL.duration_ms;
        assert!(back(&mut panel, &mut fade, &mut audio));
        assert_eq!(panel, Some(Panel::Help));
    }

    #[test]
    fn village_never_receives_input_while_pause_layer_is_open() {
        assert!(world_receives_input(None));
        for panel in [
            Some(Panel::Help),
            Some(Panel::Options),
            Some(Panel::Guide),
            Some(Panel::Shop),
        ] {
            assert!(!world_receives_input(panel));
        }
        // Un clic sur une cible indisponible ou sans callback n'atteint pas
        // le village : l'issue reste interne au menu et ne ferme rien.
        let mut panel = Some(Panel::Help);
        let mut fade = Fade {
            elapsed_ms: Transition::PANEL.duration_ms,
            open: true,
        };
        let mut audio: Option<AudioEngine> = None;
        for fiche in [3u16, 5, 6, 7, 10, 11, 12, 13, 1, 8, 9, 14] {
            activate(fiche, &mut panel, &mut fade, &mut audio);
            assert_eq!(panel, Some(Panel::Help), "fiche {fiche}");
            assert!(!world_receives_input(panel));
        }
    }
}

pub(super) mod reading {
    use super::*;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Page {
        Guide,
        Credits,
        Contact,
        ContactAlternate,
        Policy,
        /// Contenu P=114/115 (research/64 §3). Aucun appelant décodé.
        #[allow(dead_code)]
        Notice,
        /// Contenu P=99/115. Ni P=113 ni le consentement P=12 ne prouvent une entrée.
        #[allow(dead_code)]
        Disclaimer,
    }
    /// P=12, research/66 §8. Seuls ces callbacks ont un contenu local.
    pub fn local_page(fiche: u16) -> Option<Page> {
        match callback(fiche)? {
            MenuTarget::Help => Some(Page::Guide),
            MenuTarget::Credits => Some(Page::Credits),
            MenuTarget::Contact => Some(Page::Contact),
            MenuTarget::Privacy => Some(Page::Policy),
            _ => None,
        }
    }

    #[test]
    fn offline_web_pages() {
        let lang = HashMap::new();
        let cache = Path::new("unused");
        let guide = local_page(4).unwrap();
        assert_eq!(guide.content(cache, &lang, Some("A")).as_deref(), Some("A"));
        assert!(local_page(11)
            .unwrap()
            .content(cache, &lang, None)
            .is_none());
        for fiche in [6, 12, 13] {
            assert!(is_web_page(fiche) && local_page(fiche).is_none());
        }
    }

    impl Page {
        pub fn content(
            self,
            cache: &Path,
            lang: &HashMap<String, String>,
            topic: Option<&str>,
        ) -> Option<String> {
            use reborn_formats::tables_extra::{parse_countries, parse_credits};
            let table = |file: &str| std::fs::read(cache.join("tables").join(file)).ok();
            let body = match self {
                Self::Guide => topic?.to_owned(),
                Self::Credits => parse_credits(&table("21_021.bin")?)?
                    .into_iter()
                    .map(|r| r.text)
                    .collect::<Vec<_>>()
                    .join("\n"),
                Self::Contact | Self::ContactAlternate => parse_countries(&table("21_027.bin")?)?
                    .into_iter()
                    .map(|r| format!("{}\n{}", r.name, r.description))
                    .collect::<Vec<_>>()
                    .join("\n"),
                Self::Policy => lang.get("Android_IAPL_GameloftPolicy_Pub")?.clone(),
                Self::Notice => lang.get("notice.content.notice")?.clone(),
                Self::Disclaimer => lang.get("MessageDisclaimer_Text3")?.clone(),
            };
            (!body.trim().is_empty()).then_some(body)
        }
    }
    #[derive(Default)]
    pub struct Reader {
        stack: Vec<(Page, usize)>,
        pending: bool,
    }
    impl Reader {
        pub fn open(&mut self, page: Page) {
            if !self.pending && self.current() != Some(page) {
                self.stack.push((page, 0));
            }
        }
        pub fn current(&self) -> Option<Page> {
            self.stack.last().map(|p| p.0)
        }
        pub fn visible<'a>(
            &mut self,
            lines: &'a [String],
            rows: usize,
            delta: isize,
        ) -> &'a [String] {
            let Some((_, offset)) = self.stack.last_mut() else {
                return &[];
            };
            if !self.pending && rows > 0 {
                *offset = offset.saturating_add_signed(delta);
            }
            *offset = (*offset).min(lines.len().saturating_sub(rows));
            &lines[*offset..][..rows.min(lines.len() - *offset)]
        }
        // Aucun navigateur. La confirmation ne retourne qu'une intention à l'hôte.
        pub fn request_link(&mut self, available: bool) -> bool {
            if self.pending || !available || self.current().is_none() {
                return false;
            }
            self.pending = true;
            true
        }
        pub fn confirm(&mut self) -> Option<Page> {
            if std::mem::take(&mut self.pending) {
                self.current()
            } else {
                None
            }
        }
        pub fn back(&mut self) -> bool {
            std::mem::take(&mut self.pending) || self.stack.pop().is_some()
        }
    }
    #[test]
    fn notice_content_has_no_menu_route() {
        for fiche in 0..=u16::MAX {
            assert!(!matches!(
                local_page(fiche),
                Some(Page::Notice | Page::Disclaimer)
            ));
        }
        let mut reader = Reader::default();
        reader.open(Page::Guide);
        for page in [Page::Notice, Page::Disclaimer] {
            reader.open(page);
            reader.open(page);
            assert!(reader.back());
            assert_eq!(reader.current(), Some(Page::Guide));
        }
    }

    #[test]
    fn long_page_back_restores_scroll_offset() {
        let mut r = Reader::default();
        let lines: Vec<String> = (0..200).map(|i| format!("ligne {i}")).collect();
        r.open(Page::Guide);
        assert_eq!(r.visible(&lines, 4, isize::MAX), &lines[196..]);
        r.open(Page::Credits);
        assert_eq!(r.visible(&lines, 4, 0), &lines[0..4]);
        assert!(r.back());
        assert_eq!(r.current(), Some(Page::Guide));
        assert_eq!(r.visible(&lines, 4, 0), &lines[196..]);
    }

    #[test]
    fn reading_history() {
        let mut r = Reader::default();
        let lines = menu::wrap_guide_body(&"abc ".repeat(200), 4., 1., &|s| s.len() as f32);
        assert_eq!(lines.len(), 200);
        r.open(Page::Guide);
        assert_eq!(r.visible(&lines, 3, isize::MAX), &lines[197..]);
        assert_eq!(r.stack.last().unwrap().1, 197);
        for page in [
            Page::Contact,
            Page::ContactAlternate,
            Page::Credits,
            Page::Policy,
            Page::Notice,
            Page::Disclaimer,
        ] {
            r.open(page);
            assert_eq!(r.current(), Some(page));
            assert!(!r.request_link(false));
            assert!(r.request_link(true));
            assert!(!r.request_link(true));
            assert!(r.back());
            assert_eq!(r.confirm(), None);
            assert_eq!(r.current(), Some(page));
            assert!(r.request_link(true));
            assert_eq!(r.confirm(), Some(page));
            assert_eq!(r.confirm(), None);
            assert!(r.back());
            assert_eq!(r.stack.last(), Some(&(Page::Guide, 197)));
        }
        assert!(r.visible(&[], 3, 0).is_empty());
        assert!(r.back());
        assert!(!r.back());
    }
    #[test]
    fn local_pages() {
        let base = std::env::temp_dir().join(format!("reading-{}", std::process::id()));
        std::fs::create_dir(&base).unwrap();
        let tables = base.join("tables");
        std::fs::create_dir(&tables).unwrap();
        let lang = HashMap::new();
        assert!(Page::Credits.content(&base, &lang, None).is_none());
        use reborn_formats::{table_roundtrip::*, tables_extra::*};
        std::fs::write(
            tables.join("21_021.bin"),
            encode_credits(&[CreditRow {
                index: 0,
                text: "abc".into(),
                fields: [0; 3],
            }])
            .unwrap(),
        )
        .unwrap();
        std::fs::write(
            tables.join("21_027.bin"),
            encode_countries(&[CountryRow {
                name: "x".into(),
                description: "y".into(),
                code: "z".into(),
                fields: [0; 2],
            }])
            .unwrap(),
        )
        .unwrap();
        assert_eq!(Page::Credits.content(&base, &lang, None).unwrap(), "abc");
        for page in [Page::Contact, Page::ContactAlternate] {
            assert_eq!(page.content(&base, &lang, None).unwrap(), "x\ny");
        }
        std::fs::remove_dir_all(base).unwrap();
    }
}

#[allow(dead_code)]
pub(super) mod identity {
    use super::*;
    #[derive(Debug, PartialEq)]
    pub enum Error {
        Empty,
        Control,
        UnknownLimit,
        TooLong,
    }
    #[derive(Default)]
    pub struct Editor {
        draft: String,
        reviewed: bool,
    }
    impl Editor {
        pub fn edit(&mut self, text: &str) {
            self.draft = text.into();
            self.reviewed = false;
        }
        pub fn review(&mut self, byte_limit: Option<usize>) -> Result<&str, Error> {
            self.reviewed = false;
            let name = self.draft.trim();
            if name.is_empty() {
                return Err(Error::Empty);
            }
            if name.chars().any(char::is_control) {
                return Err(Error::Control);
            }
            if name.len() > byte_limit.ok_or(Error::UnknownLimit)? {
                return Err(Error::TooLong);
            }
            self.reviewed = true;
            Ok(name)
        }
        pub fn cancel(&mut self) {
            *self = Self::default();
        }
        pub fn confirm(&mut self) -> Option<String> {
            if !self.reviewed {
                return None;
            }
            let name = self.draft.trim().to_owned();
            self.cancel();
            Some(name)
        }
    }
    // Remonter la rangée de boutons au-dessus du clavier, ou demander son retrait.
    pub fn actions(mut row: Bounds, field_bottom: f32, keyboard_top: f32) -> Option<Bounds> {
        row.y = row.y.min(keyboard_top - row.h);
        (row.y >= field_bottom).then_some(row)
    }
    #[test]
    fn name_review() {
        let mut editor = Editor::default();
        let profile = PlayerProfile {
            name: "old".into(),
            level: 1,
            xp: 0,
            acorns: 0,
        };
        for s in ["", "  ", "\u{a0}"] {
            editor.edit(s);
            assert_eq!(editor.review(None), Err(Error::Empty));
        }
        for name in ["é", "e\u{301}"] {
            editor.edit(name);
            assert_eq!(editor.review(None), Err(Error::UnknownLimit));
            assert_eq!(editor.review(Some(name.len() - 1)), Err(Error::TooLong));
            assert_eq!(editor.review(Some(name.len())), Ok(name));
            editor.cancel();
            assert_eq!(editor.confirm(), None);
            assert_eq!(profile.name, "old");
            editor.edit(name);
            editor.review(Some(name.len())).unwrap();
            editor.edit("changed");
            assert_eq!(editor.confirm(), None);
            editor.edit(name);
            editor.review(Some(name.len())).unwrap();
            assert_eq!(editor.confirm().as_deref(), Some(name));
            assert_eq!(editor.confirm(), None);
        }
    }
    #[test]
    fn keyboard_overlap() {
        for (w, h) in [(1280., 720.), (938., 522.), (1920., 800.)] {
            let row = Bounds {
                x: 0.,
                y: h * 0.8,
                w,
                h: 40.,
            };
            let moved = actions(row, 100., h * 0.5).unwrap();
            assert!(moved.y + moved.h <= h * 0.5);
            assert!(actions(row, 100., 120.).is_none());
        }
    }
}

/// C66 — messagerie et connexion sociale (P=28 boîte de réception, P=45
/// connexion SNS, P=82 confirmation de connexion, P=83 envoi de message).
///
/// Doublures locales uniquement : aucun identifiant, aucun appel réseau,
/// aucun jeton n'est conservé. Les clés `.LANG` observées dans les bras
/// (`MessageMessagesTitle`, `SNS_Login_Button_Text`, `MessageCashConfirmCancel`,
/// `MessageConnect`, `MessageSend`) sont présentes dans le cache local
/// (`research/64-ui-panneaux.md`, confiance élevée sur la présence).
#[allow(dead_code)]
pub(super) mod messaging {
    use super::*;

    /// Identifiants d'audit C21 des quatre panneaux couverts.
    pub const INBOX_PANEL: u32 = 28;
    pub const LOGIN_PANEL: u32 = 45;
    pub const CONNECT_CONFIRM_PANEL: u32 = 82;
    pub const SEND_PANEL: u32 = 83;

    /// Clés `.LANG` lues dans chaque bras (P=28, 45, 82, 83).
    pub const INBOX_TITLE_KEY: &str = "MessageMessagesTitle";
    pub const LOGIN_BUTTON_KEY: &str = "SNS_Login_Button_Text";
    pub const CANCEL_KEY: &str = "MessageCashConfirmCancel";
    pub const CONNECT_KEY: &str = "MessageConnect";
    pub const SEND_KEY: &str = "MessageSend";

    /// État de la session sociale locale. Aucun identifiant n'est demandé ni
    /// stocké : la connexion est une doublure de test.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum SessionState {
        Disconnected,
        Connected,
        Expired,
    }

    /// Refus d'envoi (P=83). Le brouillon reste intact dans tous les cas.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Refusal {
        /// Message vide : rien à envoyer.
        Empty,
        /// Service non connecté : aucun envoi.
        Disconnected,
        /// Session expirée : reconnexion requise avant tout envoi.
        SessionExpired,
        /// Échec de transport simulé : brouillon conservé.
        Transport,
    }

    /// Issue d'une demande d'annulation de composition : la perte du brouillon
    /// n'a lieu que sur confirmation explicite.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Cancel {
        /// Brouillon non vide : confirmation requise, rien n'est effacé.
        NeedsConfirmation,
        /// Confirmation donnée : brouillon effacé.
        Discarded,
        /// Aucun brouillon à perdre.
        Empty,
    }

    /// Message local (doublure de la boîte de réception P=28).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Mail {
        pub id: u32,
        /// Clé `.LANG` du corps, jamais un texte propriétaire.
        pub key: String,
        pub read: bool,
    }

    /// Boîte de réception locale : compte les non-lus et ignore une
    /// notification répétée (même identifiant) sans doubler le compteur.
    #[derive(Default, Debug, PartialEq, Eq)]
    pub struct Inbox {
        mails: Vec<Mail>,
    }

    impl Inbox {
        /// Enregistre une notification. Rend `true` si elle est nouvelle ; une
        /// notification répétée est ignorée (aucun doublon, compteur inchangé).
        pub fn receive(&mut self, id: u32, key: &str) -> bool {
            if self.mails.iter().any(|mail| mail.id == id) {
                return false;
            }
            self.mails.push(Mail {
                id,
                key: key.to_string(),
                read: false,
            });
            true
        }

        pub fn len(&self) -> usize {
            self.mails.len()
        }

        pub fn unread(&self) -> usize {
            self.mails.iter().filter(|mail| !mail.read).count()
        }

        /// Ouvre un message (marque comme lu) et rend sa clé.
        pub fn open(&mut self, id: u32) -> Option<&Mail> {
            let mail = self.mails.iter_mut().find(|mail| mail.id == id)?;
            mail.read = true;
            Some(mail)
        }

        /// Efface tout (action « tout effacer » observée au bras `w25=0x16`).
        pub fn dismiss_all(&mut self) {
            self.mails.clear();
        }
    }

    /// Composition d'un message (P=83). Le brouillon survit à une sortie, à un
    /// refus et à une perte de session ; seule une annulation confirmée
    /// l'efface.
    #[derive(Default, Debug, PartialEq, Eq)]
    pub struct Composer {
        draft: String,
    }

    impl Composer {
        pub fn edit(&mut self, text: &str) {
            self.draft = text.to_string();
        }

        pub fn draft(&self) -> &str {
            &self.draft
        }

        pub fn is_dirty(&self) -> bool {
            self.draft.trim().len() > 0
        }

        /// Sortie de l'écran sans annulation : le brouillon est conservé pour
        /// la prochaine ouverture (aucune perte de rédaction).
        pub fn leave(&self) {}

        /// Demande d'annulation. Sans confirmation, le brouillon reste intact.
        pub fn cancel(&mut self, confirmed: bool) -> Cancel {
            if !self.is_dirty() {
                return Cancel::Empty;
            }
            if !confirmed {
                return Cancel::NeedsConfirmation;
            }
            self.draft.clear();
            Cancel::Discarded
        }
    }

    /// Doublure locale du service social : session, boîte et composition.
    #[derive(Debug, PartialEq, Eq)]
    pub struct Social {
        state: SessionState,
        pub inbox: Inbox,
        pub composer: Composer,
        sent: Vec<String>,
    }

    impl Default for Social {
        fn default() -> Self {
            Self {
                state: SessionState::Disconnected,
                inbox: Inbox::default(),
                composer: Composer::default(),
                sent: Vec::new(),
            }
        }
    }

    impl Social {
        pub fn state(&self) -> SessionState {
            self.state
        }

        /// Connexion locale (P=82 confirmé). Aucun identifiant transmis.
        pub fn connect(&mut self) {
            self.state = SessionState::Connected;
        }

        /// Déconnexion : la boîte et le brouillon sont conservés.
        pub fn disconnect(&mut self) {
            self.state = SessionState::Disconnected;
        }

        /// Expiration de session (retour au premier plan après délai).
        pub fn expire(&mut self) {
            if self.state == SessionState::Connected {
                self.state = SessionState::Expired;
            }
        }

        /// Nombre de messages envoyés par la doublure.
        pub fn sent(&self) -> &[String] {
            &self.sent
        }

        /// Envoi d'un message (P=83). `transport_ok` simule le réseau. En cas
        /// de refus ou d'échec, le brouillon reste intact et rien n'est envoyé.
        pub fn send(&mut self, transport_ok: bool) -> Result<&str, Refusal> {
            if !self.composer.is_dirty() {
                return Err(Refusal::Empty);
            }
            match self.state {
                SessionState::Disconnected => return Err(Refusal::Disconnected),
                SessionState::Expired => return Err(Refusal::SessionExpired),
                SessionState::Connected => {}
            }
            if !transport_ok {
                return Err(Refusal::Transport);
            }
            let text = self.composer.draft().trim().to_string();
            self.sent.push(text);
            self.composer.draft.clear();
            Ok(self.sent.last().map(String::as_str).unwrap_or_default())
        }
    }

    #[test]
    fn inbox_counts_unread_and_ignores_repeated_notification() {
        let mut inbox = Inbox::default();
        assert_eq!(inbox.unread(), 0);
        assert!(inbox.receive(1, INBOX_TITLE_KEY));
        assert!(inbox.receive(2, CONNECT_KEY));
        assert_eq!(inbox.len(), 2);
        assert_eq!(inbox.unread(), 2);
        // Notification répétée : aucun doublon, compteur inchangé.
        assert!(!inbox.receive(2, CONNECT_KEY));
        assert!(!inbox.receive(1, INBOX_TITLE_KEY));
        assert_eq!(inbox.len(), 2);
        assert_eq!(inbox.unread(), 2);
        // Ouvrir marque comme lu et ne décrémente qu'une fois.
        assert_eq!(
            inbox.open(2).map(|mail| mail.key.as_str()),
            Some(CONNECT_KEY)
        );
        assert_eq!(inbox.unread(), 1);
        assert!(inbox.open(2).is_some());
        assert_eq!(inbox.unread(), 1);
        assert_eq!(inbox.open(99), None);
        inbox.dismiss_all();
        assert_eq!(inbox.len(), 0);
        assert_eq!(inbox.unread(), 0);
    }

    #[test]
    fn composition_never_loses_the_draft_without_confirmation() {
        let mut composer = Composer::default();
        assert!(!composer.is_dirty());
        assert_eq!(composer.cancel(false), Cancel::Empty);
        composer.edit("brouillon");
        assert!(composer.is_dirty());
        // Sortie en cours de rédaction : le brouillon reste disponible.
        composer.leave();
        assert_eq!(composer.draft(), "brouillon");
        // Annulation non confirmée : refus, brouillon intact.
        assert_eq!(composer.cancel(false), Cancel::NeedsConfirmation);
        assert_eq!(composer.draft(), "brouillon");
        // Annulation confirmée : seul cas d'effacement.
        assert_eq!(composer.cancel(true), Cancel::Discarded);
        assert_eq!(composer.draft(), "");
        assert!(!composer.is_dirty());
    }

    #[test]
    fn send_refuses_offline_expired_or_failed_transport_and_keeps_draft() {
        let mut social = Social::default();
        assert_eq!(social.state(), SessionState::Disconnected);
        social.composer.edit("salut");
        // Hors session : refus, brouillon conservé, aucun envoi.
        assert_eq!(social.send(true), Err(Refusal::Disconnected));
        assert_eq!(social.composer.draft(), "salut");
        assert!(social.sent().is_empty());

        social.connect();
        assert_eq!(social.state(), SessionState::Connected);
        // Échec de transport simulé : refus, brouillon conservé.
        assert_eq!(social.send(false), Err(Refusal::Transport));
        assert_eq!(social.composer.draft(), "salut");
        assert!(social.sent().is_empty());

        // Expiration de session : refus distinct, brouillon conservé.
        social.expire();
        assert_eq!(social.state(), SessionState::Expired);
        assert_eq!(social.send(true), Err(Refusal::SessionExpired));
        assert_eq!(social.composer.draft(), "salut");
        // Message vide : refus, aucun envoi.
        social.connect();
        social.composer.edit("   ");
        assert_eq!(social.send(true), Err(Refusal::Empty));
        social.composer.edit("salut");
        social.connect();
        assert_eq!(social.send(true), Ok("salut"));
        assert_eq!(social.sent().len(), 1);
        assert_eq!(social.composer.draft(), "");
        // Un second envoi sans nouvelle saisie est refusé.
        assert_eq!(social.send(true), Err(Refusal::Empty));
        assert_eq!(social.sent().len(), 1);
    }

    #[test]
    fn disconnect_keeps_inbox_and_draft_and_blocks_sending() {
        let mut social = Social::default();
        social.inbox.receive(7, INBOX_TITLE_KEY);
        social.composer.edit("en cours");
        social.connect();
        social.disconnect();
        assert_eq!(social.state(), SessionState::Disconnected);
        assert_eq!(social.inbox.unread(), 1);
        assert_eq!(social.composer.draft(), "en cours");
        assert_eq!(social.send(true), Err(Refusal::Disconnected));
        assert_eq!(social.composer.draft(), "en cours");
        // Reconnexion : le brouillon peut enfin partir, une seule fois.
        social.connect();
        assert_eq!(social.send(true), Ok("en cours"));
        assert_eq!(social.sent(), ["en cours"]);
    }

    #[test]
    fn social_panels_reference_localized_lang_keys() {
        assert_eq!(
            [INBOX_PANEL, LOGIN_PANEL, CONNECT_CONFIRM_PANEL, SEND_PANEL],
            [28, 45, 82, 83]
        );
        let lang = HashMap::from([
            (INBOX_TITLE_KEY.to_string(), "Boîte".to_string()),
            (LOGIN_BUTTON_KEY.to_string(), "Connexion".to_string()),
            (CANCEL_KEY.to_string(), "Plus tard".to_string()),
            (CONNECT_KEY.to_string(), "Connexion".to_string()),
            (SEND_KEY.to_string(), "Envoyer".to_string()),
        ]);
        for key in [
            INBOX_TITLE_KEY,
            LOGIN_BUTTON_KEY,
            CANCEL_KEY,
            CONNECT_KEY,
            SEND_KEY,
        ] {
            assert!(ui_reborn::localized(&lang, key).is_some(), "{key}");
            assert!(
                ui_reborn::localized(&HashMap::new(), key).is_none(),
                "{key}"
            );
        }
    }
}

/// C67 — conflits de sauvegarde et restauration (P=59 connexion, P=60 erreur
/// cloud, P=61 plus de sauvegardes, P=63 conflit, P=64 récupération).
///
/// Aucun compte n'est jamais connecté : la copie distante est fournie par
/// l'appelant (ici une copie synthétique) et toutes les écritures passent par
/// `crate::transaction` (journal, puis remplacement). Les clés `.LANG` sont
/// celles des bras relus (`research/64-ui-panneaux.md` lignes 59 à 64),
/// vérifiées dans le cache local.
#[allow(dead_code)]
pub(super) mod cloud {
    use super::*;
    use crate::transaction::{Batch, Session};
    use std::path::Path;

    pub const CONNECT_FACEBOOK_PANEL: u32 = 59;
    pub const ERROR_PANEL: u32 = 60;
    pub const NO_MORE_SAVES_PANEL: u32 = 61;
    pub const CONFLICT_PANEL: u32 = 63;
    pub const RECOVERY_PANEL: u32 = 64;

    pub const KEEP_CURRENT_KEY: &str = "Cloud_KeepCurrent";
    pub const OVERWRITE_KEY: &str = "Cloud_DownloadAndOverwrite";
    pub const EXPANSIONS_KEY: &str = "Cloud_ExpansionsNotSupported";
    pub const CORRUPTED_KEY: &str = "Cloud_SaveCorrupted";
    pub const NO_MORE_SAVES_KEY: &str = "Cloud_NoMoreSaves";
    pub const CONNECT_KEY: &str = "Cloud_ConnectToFacebook";
    pub const CONNECT_ERROR_KEY: &str = "Cloud_ProblemConnectingFacebook";
    pub const CLOUD_ERROR_KEY: &str = "Cloud_ProblemConnectingCloud";

    /// Empreinte courte d'une copie (CRC32). Sert à prouver qu'une annulation
    /// ou un refus ne modifie aucune copie.
    pub fn fingerprint(bytes: &[u8]) -> String {
        format!("{:08x}", crc32fast::hash(bytes))
    }

    /// Copie de sauvegarde locale ou distante. `version` et `saved_at` sont
    /// optionnels : leur absence est une métadonnée manquante, pas une valeur
    /// par défaut.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Copy {
        pub bytes: Vec<u8>,
        pub version: Option<u32>,
        pub saved_at: Option<u64>,
    }

    impl Copy {
        pub fn fingerprint(&self) -> String {
            fingerprint(&self.bytes)
        }

        pub fn has_metadata(&self) -> bool {
            self.version.is_some() && self.saved_at.is_some()
        }

        /// Copie lisible : non vide et version connue.
        pub fn is_readable(&self) -> bool {
            !self.bytes.is_empty() && self.version.is_some()
        }
    }

    /// Choix proposé par l'écran de conflit P=63.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Choice {
        KeepCurrent,
        DownloadAndOverwrite,
    }

    /// Motif de refus affiché par P=60, P=61 ou P=63.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum CloudError {
        /// P=60 : problème de connexion au cloud.
        Connect,
        /// P=61 : aucune autre sauvegarde disponible.
        NoMoreSaves,
        /// P=63 bras 3 : version incompatible avec l'appareil.
        ExpansionsNotSupported,
        /// P=63 bras 4 : sauvegarde corrompue.
        SaveCorrupted,
        /// Métadonnée absente (version ou date) : conflit non tranchable.
        MissingMetadata,
    }

    /// Issue d'une résolution acceptée.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Resolution {
        KeptLocal,
        Downloaded,
    }

    /// Récupération cloud (P=64) : l'écran d'attente précède l'application du
    /// choix. Un échec renvoie l'erreur P=60 et ne touche à aucune copie.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum RecoveryState {
        Attempting,
        Succeeded,
        Failed,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Recovery(RecoveryState);

    impl Default for Recovery {
        fn default() -> Self {
            Self(RecoveryState::Attempting)
        }
    }

    impl Recovery {
        pub fn state(&self) -> RecoveryState {
            self.0
        }

        pub fn finish(&mut self, ok: bool) -> Result<(), CloudError> {
            if ok {
                self.0 = RecoveryState::Succeeded;
                Ok(())
            } else {
                self.0 = RecoveryState::Failed;
                Err(CloudError::Connect)
            }
        }
    }

    /// Conflit entre la copie locale et la copie distante (P=63).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct CloudConflict {
        pub local: Copy,
        pub remote: Copy,
    }

    impl CloudConflict {
        /// Deux copies divergentes : les empreintes diffèrent.
        pub fn diverged(&self) -> bool {
            self.local.fingerprint() != self.remote.fingerprint()
        }

        /// Refuse un conflit non tranchable sans rien modifier.
        pub fn check(&self, supported_version: u32) -> Result<(), CloudError> {
            if !self.local.is_readable() || !self.remote.is_readable() {
                return Err(
                    match (self.local.bytes.is_empty(), self.remote.bytes.is_empty()) {
                        (false, false) => CloudError::MissingMetadata,
                        _ => CloudError::SaveCorrupted,
                    },
                );
            }
            if !self.local.has_metadata() || !self.remote.has_metadata() {
                return Err(CloudError::MissingMetadata);
            }
            let remote = self.remote.version.unwrap_or_default();
            let local = self.local.version.unwrap_or_default();
            if remote > supported_version || local > supported_version {
                return Err(CloudError::ExpansionsNotSupported);
            }
            Ok(())
        }

        /// Valide le choix sans écrire : l'appelant peut abandonner ici
        /// (annulation ou interruption avant validation), sans aucun effet.
        pub fn decide(
            &self,
            choice: Choice,
            supported_version: u32,
        ) -> Result<Resolution, CloudError> {
            self.check(supported_version)?;
            Ok(match choice {
                Choice::KeepCurrent => Resolution::KeptLocal,
                Choice::DownloadAndOverwrite => Resolution::Downloaded,
            })
        }

        /// Applique le choix validé sur la copie locale `save` via le journal
        /// de `transaction`. En cas de refus, `save` reste inchangé.
        pub fn apply(
            &self,
            save: &Path,
            choice: Choice,
            supported_version: u32,
        ) -> Result<Resolution, CloudError> {
            let resolution = self.decide(choice, supported_version)?;
            let bytes = match resolution {
                Resolution::KeptLocal => &self.local.bytes,
                Resolution::Downloaded => &self.remote.bytes,
            };
            // Erreur d'écriture remontée comme problème de connexion (P=60) :
            // aucune copie n'est modifiée, le journal n'est pas publié.
            let session = Session::open(save).map_err(|_| CloudError::Connect)?;
            let mut batch = Batch::default();
            batch.stage(save, bytes).map_err(|_| CloudError::Connect)?;
            batch.commit(&session).map_err(|_| CloudError::Connect)?;
            Ok(resolution)
        }
    }

    /// Contrôle des empreintes des deux copies (aucune écriture).
    pub fn copies_unchanged(before: &CloudConflict, after: &CloudConflict) -> bool {
        before.local.fingerprint() == after.local.fingerprint()
            && before.remote.fingerprint() == after.remote.fingerprint()
    }

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ui-menu-cloud-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn local_copy(bytes: &[u8]) -> Copy {
        Copy {
            bytes: bytes.to_vec(),
            version: Some(1),
            saved_at: Some(1_000),
        }
    }

    #[test]
    fn two_divergent_copies_keep_or_overwrite_with_traceable_digests() {
        let dir = temp_dir("divergent");
        let save = dir.join("IceAgeMap");
        std::fs::write(&save, b"local-village").unwrap();
        let conflict = CloudConflict {
            local: local_copy(b"local-village"),
            remote: Copy {
                bytes: b"remote-village".to_vec(),
                version: Some(1),
                saved_at: Some(2_000),
            },
        };
        assert!(conflict.diverged());
        assert_ne!(conflict.local.fingerprint(), conflict.remote.fingerprint());
        assert_eq!(
            conflict.local.fingerprint(),
            fingerprint(&std::fs::read(&save).unwrap())
        );

        // Choix local : la copie locale reste identique.
        let before = conflict.clone();
        assert_eq!(
            conflict.apply(&save, Choice::KeepCurrent, 1),
            Ok(Resolution::KeptLocal)
        );
        assert_eq!(std::fs::read(&save).unwrap(), b"local-village");
        assert!(copies_unchanged(&before, &conflict));

        // Choix distant : la copie locale prend l'empreinte distante.
        assert_eq!(
            conflict.apply(&save, Choice::DownloadAndOverwrite, 1),
            Ok(Resolution::Downloaded)
        );
        let written = std::fs::read(&save).unwrap();
        assert_eq!(fingerprint(&written), conflict.remote.fingerprint());
        assert_ne!(fingerprint(&written), conflict.local.fingerprint());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn invalid_or_incompatible_copies_are_refused_without_writing() {
        let dir = temp_dir("invalid");
        let save = dir.join("IceAgeMap");
        std::fs::write(&save, b"local-village").unwrap();
        let before = std::fs::read(&save).unwrap();

        // Fichier invalide (vide) : refus, aucune écriture.
        let empty_remote = CloudConflict {
            local: local_copy(b"local-village"),
            remote: Copy {
                bytes: Vec::new(),
                version: Some(1),
                saved_at: Some(2_000),
            },
        };
        assert_eq!(
            empty_remote.apply(&save, Choice::DownloadAndOverwrite, 1),
            Err(CloudError::SaveCorrupted)
        );
        assert_eq!(std::fs::read(&save).unwrap(), before);

        // Version incompatible (plus haute que le client) : refus.
        let future = CloudConflict {
            local: local_copy(b"local-village"),
            remote: Copy {
                bytes: b"remote-village".to_vec(),
                version: Some(7),
                saved_at: Some(2_000),
            },
        };
        assert_eq!(
            future.decide(Choice::DownloadAndOverwrite, 1),
            Err(CloudError::ExpansionsNotSupported)
        );
        assert_eq!(
            future.apply(&save, Choice::DownloadAndOverwrite, 1),
            Err(CloudError::ExpansionsNotSupported)
        );
        assert_eq!(std::fs::read(&save).unwrap(), before);

        // Métadonnée manquante (date absente) : conflit non tranchable.
        let no_date = CloudConflict {
            local: local_copy(b"local-village"),
            remote: Copy {
                bytes: b"remote-village".to_vec(),
                version: Some(1),
                saved_at: None,
            },
        };
        assert!(!no_date.remote.has_metadata());
        assert_eq!(
            no_date.apply(&save, Choice::KeepCurrent, 1),
            Err(CloudError::MissingMetadata)
        );
        assert_eq!(std::fs::read(&save).unwrap(), before);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn interruption_before_validation_and_cancel_leave_copies_untouched() {
        let dir = temp_dir("cancel");
        let save = dir.join("IceAgeMap");
        std::fs::write(&save, b"local-village").unwrap();
        let before = std::fs::read(&save).unwrap();
        let conflict = CloudConflict {
            local: local_copy(b"local-village"),
            remote: Copy {
                bytes: b"remote-village".to_vec(),
                version: Some(1),
                saved_at: Some(2_000),
            },
        };
        // Décision validée mais non appliquée (interruption avant validation,
        // ou annulation de l'écran P=63) : aucune copie ne bouge.
        let pending = conflict.decide(Choice::DownloadAndOverwrite, 1);
        assert_eq!(pending, Ok(Resolution::Downloaded));
        assert_eq!(std::fs::read(&save).unwrap(), before);
        assert_eq!(
            fingerprint(&std::fs::read(&save).unwrap()),
            conflict.local.fingerprint()
        );
        assert_eq!(conflict.local.fingerprint(), fingerprint(&before));

        // Un lot préparé puis abandonné (jamais validé) ne remplace rien.
        {
            let session = Session::open(&save).unwrap();
            let mut batch = Batch::default();
            batch.stage(&save, b"remote-village").unwrap();
            drop(batch);
            drop(session);
        }
        assert_eq!(std::fs::read(&save).unwrap(), before);

        // Un refus de connexion simulé ne modifie rien non plus.
        let mut recovery = Recovery::default();
        assert_eq!(recovery.state(), RecoveryState::Attempting);
        assert_eq!(recovery.finish(false), Err(CloudError::Connect));
        assert_eq!(recovery.state(), RecoveryState::Failed);
        assert_eq!(std::fs::read(&save).unwrap(), before);
        // Récupération réussie : l'écran de résultat est atteint.
        let mut ok = Recovery::default();
        assert_eq!(ok.finish(true), Ok(()));
        assert_eq!(ok.state(), RecoveryState::Succeeded);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cloud_panels_reference_localized_lang_keys() {
        assert_eq!(
            [
                CONNECT_FACEBOOK_PANEL,
                ERROR_PANEL,
                NO_MORE_SAVES_PANEL,
                CONFLICT_PANEL,
                RECOVERY_PANEL
            ],
            [59, 60, 61, 63, 64]
        );
        let lang: HashMap<String, String> = [
            KEEP_CURRENT_KEY,
            OVERWRITE_KEY,
            EXPANSIONS_KEY,
            CORRUPTED_KEY,
            NO_MORE_SAVES_KEY,
            CONNECT_KEY,
            CONNECT_ERROR_KEY,
            CLOUD_ERROR_KEY,
        ]
        .into_iter()
        .map(|key| (key.to_string(), "texte".to_string()))
        .collect();
        for key in [
            KEEP_CURRENT_KEY,
            OVERWRITE_KEY,
            EXPANSIONS_KEY,
            CORRUPTED_KEY,
            NO_MORE_SAVES_KEY,
            CONNECT_KEY,
            CONNECT_ERROR_KEY,
            CLOUD_ERROR_KEY,
        ] {
            assert!(ui_reborn::localized(&lang, key).is_some(), "{key}");
            assert!(
                ui_reborn::localized(&HashMap::new(), key).is_none(),
                "{key}"
            );
        }
    }
}

/// C68 — consentement et restrictions (P=14 COPPA invalide, P=98 mention
/// Italie ANMP, P=99 mention/COPPA, P=113 mention « continuer »).
///
/// Aucun profil réel : les tests n'utilisent que des saisies fictives, sans
/// donnée personnelle. L'absence de réponse (fermeture, abandon, expiration)
/// ne vaut jamais accord : seul `answer(Some(true))` accorde le consentement.
#[allow(dead_code)]
pub(super) mod consent {
    use super::*;

    pub const COPPA_INVALID_PANEL: u32 = 14;
    pub const ITALY_DISCLAIMER_PANEL: u32 = 98;
    pub const DISCLAIMER_PANEL: u32 = 99;
    pub const ACCEPT_CONTINUE_PANEL: u32 = 113;

    pub const INVALID_AGE_KEY: &str = "MessageCoppa_invalid";
    pub const AGE_PROMPT_KEY: &str = "MessageCoppa_Begin";
    pub const ACCEPT_KEY: &str = "MessageDisclaimer_Accept";
    pub const DISCLAIMER_TEXT_KEY: &str = "MessageDisclaimer_Text3";
    pub const ITALY_KEY: &str = "Android_Italy_Disclaimer_ANMP";
    pub const NOTICE_KEY: &str = "Android_Disclaimer_Text_ANMP";
    /// Clé du bras `w25=4` de P=113. **Absente** des seize blocs `.LANG` du
    /// cache local (contrôle en lecture seule) : aucun libellé n'est inventé.
    pub const ACCEPT_CONTINUE_KEY: &str = "MessageDisclaimer_AcceptContinue";

    /// État de consentement. `Undecided` n'autorise aucune action.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Consent {
        Undecided,
        Granted,
        Refused,
    }

    /// Actions soumises au consentement et au service.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Action {
        Play,
        AccountDeletion,
        OnlineFeatures,
    }

    /// Refus de saisie d'âge (P=14 `MessageCoppa_invalid`).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum AgeError {
        Empty,
        NotANumber,
        OutOfRange,
    }

    /// Saisie d'âge (P=99 `MessageCoppa_Begin`). Les bornes `min`/`max` sont
    /// des **paramètres** : la règle réelle du jeu n'est pas décodée et reste
    /// isolée pour revue (aucune valeur codée en dur).
    pub fn parse_age(input: &str, min: u32, max: u32) -> Result<u32, AgeError> {
        let text = input.trim();
        if text.is_empty() {
            return Err(AgeError::Empty);
        }
        if !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(AgeError::NotANumber);
        }
        let age: u32 = text.parse().map_err(|_| AgeError::OutOfRange)?;
        if age < min || age > max {
            return Err(AgeError::OutOfRange);
        }
        Ok(age)
    }

    /// Portail de consentement : état, fenêtre en attente et service.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Gate {
        consent: Consent,
        service_enabled: bool,
        pending: bool,
    }

    impl Gate {
        pub fn new(service_enabled: bool) -> Self {
            Self {
                consent: Consent::Undecided,
                service_enabled,
                pending: false,
            }
        }

        pub fn consent(&self) -> Consent {
            self.consent
        }

        pub fn service_enabled(&self) -> bool {
            self.service_enabled
        }

        /// La fenêtre est-elle ouverte sans réponse ?
        pub fn pending(&self) -> bool {
            self.pending
        }

        /// Ouvre (ou rouvre) la fenêtre de consentement P=99. N'accorde rien.
        pub fn open_prompt(&mut self) {
            self.pending = true;
        }

        /// Abandon ou fermeture sans réponse : l'état de consentement est
        /// conservé tel quel (jamais promu à `Granted`).
        pub fn abandon(&mut self) {
            self.pending = false;
        }

        /// Réponse explicite. `None` représente l'absence de réponse (fenêtre
        /// fermée, délai écoulé) : elle laisse l'état inchangé.
        pub fn answer(&mut self, accepted: Option<bool>) -> Consent {
            self.pending = false;
            match accepted {
                Some(true) => self.consent = Consent::Granted,
                Some(false) => self.consent = Consent::Refused,
                None => {}
            }
            self.consent
        }

        /// Le service peut être désactivé puis réactivé par le client.
        pub fn set_service(&mut self, enabled: bool) {
            self.service_enabled = enabled;
        }

        /// Action autorisée seulement si l'accord est donné **et** que le
        /// service est actif. Tant que ce n'est pas le cas, elle reste bloquée.
        pub fn allows(&self, action: Action) -> bool {
            let _ = action;
            self.consent == Consent::Granted && self.service_enabled
        }
    }

    #[test]
    fn absence_of_answer_never_grants_consent() {
        let mut gate = Gate::new(true);
        assert_eq!(gate.consent(), Consent::Undecided);
        gate.open_prompt();
        assert!(gate.pending());
        // Fenêtre ouverte : aucune action n'est autorisée.
        assert!(!gate.allows(Action::Play));
        // Abandon : la fenêtre se ferme, le consentement reste indécis.
        gate.abandon();
        assert!(!gate.pending());
        assert_eq!(gate.consent(), Consent::Undecided);
        assert!(!gate.allows(Action::Play));
        // Absence de réponse explicite (`None`) : toujours indécis.
        gate.open_prompt();
        assert_eq!(gate.answer(None), Consent::Undecided);
        assert!(!gate.allows(Action::Play));
        // Seule une réponse positive accorde.
        gate.open_prompt();
        assert_eq!(gate.answer(Some(true)), Consent::Granted);
        assert!(gate.allows(Action::Play));
        assert!(gate.allows(Action::AccountDeletion));
        assert!(gate.allows(Action::OnlineFeatures));
    }

    #[test]
    fn refusal_and_resume_keep_blocked_actions_blocked() {
        let mut gate = Gate::new(true);
        gate.open_prompt();
        assert_eq!(gate.answer(Some(false)), Consent::Refused);
        for action in [
            Action::Play,
            Action::AccountDeletion,
            Action::OnlineFeatures,
        ] {
            assert!(!gate.allows(action), "{action:?}");
        }
        // Reprise : rouvrir la fenêtre ne change pas l'état refusé.
        gate.open_prompt();
        assert!(gate.pending());
        assert_eq!(gate.consent(), Consent::Refused);
        assert!(!gate.allows(Action::Play));
        gate.abandon();
        assert_eq!(gate.consent(), Consent::Refused);
        assert!(!gate.allows(Action::Play));
        // Un accord ultérieur explicite débloque les actions.
        gate.open_prompt();
        assert_eq!(gate.answer(Some(true)), Consent::Granted);
        assert!(gate.allows(Action::Play));
    }

    #[test]
    fn disabled_service_keeps_actions_blocked_even_when_granted() {
        let mut gate = Gate::new(true);
        gate.open_prompt();
        gate.answer(Some(true));
        assert!(gate.allows(Action::Play));
        // Service désactivé : l'accord reste donné mais rien n'est autorisé.
        gate.set_service(false);
        assert_eq!(gate.consent(), Consent::Granted);
        for action in [
            Action::Play,
            Action::AccountDeletion,
            Action::OnlineFeatures,
        ] {
            assert!(!gate.allows(action), "{action:?}");
        }
        // Réactivation : les actions redeviennent disponibles.
        gate.set_service(true);
        assert!(gate.allows(Action::Play));
        // Un portail né avec le service désactivé ne l'active pas.
        let mut offline = Gate::new(false);
        offline.open_prompt();
        offline.answer(Some(true));
        assert!(!offline.allows(Action::Play));
    }

    #[test]
    fn invalid_age_is_rejected_and_never_grants_consent() {
        // Bornes de test synthétiques : la règle réelle n'est pas décodée.
        for input in ["", "   ", "abc", "-1", "12.5", "13a"] {
            assert!(parse_age(input, 13, 120).is_err(), "{input:?}");
        }
        assert_eq!(parse_age("", 13, 120), Err(AgeError::Empty));
        assert_eq!(parse_age("abc", 13, 120), Err(AgeError::NotANumber));
        assert_eq!(parse_age("12", 13, 120), Err(AgeError::OutOfRange));
        assert_eq!(parse_age("121", 13, 120), Err(AgeError::OutOfRange));
        assert_eq!(parse_age(" 13 ", 13, 120), Ok(13));

        let mut gate = Gate::new(true);
        gate.open_prompt();
        // Saisie invalide : la fenêtre reste ouverte, aucun accord n'est créé.
        assert!(parse_age("12", 13, 120).is_err());
        assert_eq!(gate.consent(), Consent::Undecided);
        assert!(!gate.allows(Action::Play));
        // Seule une saisie valide suivie d'une réponse positive accorde.
        let age = parse_age("14", 13, 120).unwrap();
        assert!(age >= 13);
        gate.open_prompt();
        assert_eq!(gate.answer(Some(true)), Consent::Granted);
        assert!(gate.allows(Action::Play));
    }

    #[test]
    fn consent_panels_reference_localized_lang_keys() {
        assert_eq!(
            [
                COPPA_INVALID_PANEL,
                ITALY_DISCLAIMER_PANEL,
                DISCLAIMER_PANEL,
                ACCEPT_CONTINUE_PANEL
            ],
            [14, 98, 99, 113]
        );
        let lang: HashMap<String, String> = [
            INVALID_AGE_KEY,
            AGE_PROMPT_KEY,
            ACCEPT_KEY,
            DISCLAIMER_TEXT_KEY,
            ITALY_KEY,
            NOTICE_KEY,
        ]
        .into_iter()
        .map(|key| (key.to_string(), "texte".to_string()))
        .collect();
        for key in [
            INVALID_AGE_KEY,
            AGE_PROMPT_KEY,
            ACCEPT_KEY,
            DISCLAIMER_TEXT_KEY,
            ITALY_KEY,
            NOTICE_KEY,
        ] {
            assert!(ui_reborn::localized(&lang, key).is_some(), "{key}");
            assert!(
                ui_reborn::localized(&HashMap::new(), key).is_none(),
                "{key}"
            );
        }
        // La clé du bras P=113 n'a pas de traduction dans le cache local :
        // aucun texte de repli n'est inventé ici.
        assert!(ui_reborn::localized(&lang, ACCEPT_CONTINUE_KEY).is_none());
    }
}

/// C69 — cinéma et contenus optionnels (P=56 théâtre de film, P=84 « Jouer ! »).
///
/// Aucun fournisseur publicitaire ni média réel : le contenu lu est une
/// chaîne synthétique fournie par l'appelant, et l'indisponibilité du lecteur
/// est simulée par un drapeau. La récompense n'est accordée qu'à la fin
/// normale d'une lecture, une seule fois.
#[allow(dead_code)]
pub(super) mod cinema {
    use super::*;

    pub const THEATER_PANEL: u32 = 56;
    pub const PLAY_NOW_PANEL: u32 = 84;

    pub const INTRO_KEY: &str = "MessageMovieTheater_Intro";
    pub const MOVIE_NAME_KEY: &str = "ElementName_Spe_Movie";
    pub const PLAY_NOW_KEY: &str = "MessagePlayNow";

    /// Étape visible du contenu optionnel.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Stage {
        /// Offre affichée (P=84), rien n'est encore lu.
        Offered,
        /// Lecture en cours.
        Playing,
        /// Lecture terminée normalement (récompense accordée une fois).
        Finished,
        /// Lecture interrompue ou annulée : aucune récompense.
        Cancelled,
        /// Aucun lecteur disponible : l'offre est refusée.
        Unavailable,
    }

    /// Refus de lancement.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PlaybackError {
        /// Lecteur absent ou service indisponible.
        NoPlayer,
        /// Aucune offre active (déjà terminée ou jamais offerte).
        NotOffered,
    }

    /// Issue d'une notification de fin de lecture.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum End {
        /// Fin normale : la récompense est accordée.
        Rewarded,
        /// Notification de fin reçue en double : ignorée, aucune récompense.
        Duplicate,
        /// Fin reçue hors lecture (annulée, jamais lancée).
        NotPlaying,
    }

    /// Contenu optionnel et son état de lecture.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Cinema {
        /// Contenu synthétique de test : jamais un média propriétaire.
        pub clip: String,
        pub reward_acorns: u64,
        available: bool,
        stage: Stage,
        claimed: u64,
    }

    impl Cinema {
        pub fn new(clip: &str, reward_acorns: u64, available: bool) -> Self {
            Self {
                clip: clip.to_string(),
                reward_acorns,
                available,
                stage: if available {
                    Stage::Offered
                } else {
                    Stage::Unavailable
                },
                claimed: 0,
            }
        }

        pub fn stage(&self) -> Stage {
            self.stage
        }

        /// Total des récompenses effectivement accordées (jamais négatif).
        pub fn claimed(&self) -> u64 {
            self.claimed
        }

        /// Lance la lecture. Refusé si aucun lecteur n'est disponible.
        pub fn play(&mut self) -> Result<(), PlaybackError> {
            match self.stage {
                Stage::Offered => {
                    self.stage = Stage::Playing;
                    Ok(())
                }
                Stage::Unavailable => Err(PlaybackError::NoPlayer),
                _ => Err(PlaybackError::NotOffered),
            }
        }

        /// Interruption (retour, perte de focus, annulation) : aucune
        /// récompense, l'état repasse par `Cancelled`.
        pub fn interrupt(&mut self) {
            if self.stage == Stage::Playing {
                self.stage = Stage::Cancelled;
            }
        }

        /// Notification de fin de lecture. La récompense n'est accordée qu'une
        /// fois : une seconde notification est ignorée.
        pub fn finish(&mut self) -> End {
            match self.stage {
                Stage::Playing => {
                    self.stage = Stage::Finished;
                    self.claimed = self.claimed.saturating_add(self.reward_acorns);
                    End::Rewarded
                }
                Stage::Finished => End::Duplicate,
                _ => End::NotPlaying,
            }
        }

        /// Retour à l'écran précédent : l'état de lecture est effacé, le total
        /// déjà accordé est conservé tel quel (aucune récompense ajoutée).
        pub fn leave(&mut self) {
            self.stage = if self.available {
                Stage::Offered
            } else {
                Stage::Unavailable
            };
        }
    }

    #[test]
    fn no_player_refuses_playback_and_grants_nothing() {
        let mut cinema = Cinema::new("clip-de-test", 5, false);
        assert_eq!(cinema.stage(), Stage::Unavailable);
        assert_eq!(cinema.play(), Err(PlaybackError::NoPlayer));
        assert_eq!(cinema.stage(), Stage::Unavailable);
        assert_eq!(cinema.claimed(), 0);
        // Une fin sans lecture n'accorde rien.
        assert_eq!(cinema.finish(), End::NotPlaying);
        assert_eq!(cinema.claimed(), 0);
        // Retour : l'offre reste indisponible, rien n'est accordé.
        cinema.leave();
        assert_eq!(cinema.stage(), Stage::Unavailable);
        assert_eq!(cinema.claimed(), 0);
        // Un lecteur qui revient rend l'offre jouable.
        let mut back = Cinema::new("clip-de-test", 5, true);
        assert_eq!(back.stage(), Stage::Offered);
        assert_eq!(back.play(), Ok(()));
        assert_eq!(back.stage(), Stage::Playing);
    }

    #[test]
    fn interruption_returns_without_reward() {
        let mut cinema = Cinema::new("clip-de-test", 5, true);
        assert_eq!(cinema.play(), Ok(()));
        // Interruption en cours de lecture : annulation, aucune récompense.
        cinema.interrupt();
        assert_eq!(cinema.stage(), Stage::Cancelled);
        assert_eq!(cinema.claimed(), 0);
        // Une fin tardive après annulation ne crédite rien.
        assert_eq!(cinema.finish(), End::NotPlaying);
        assert_eq!(cinema.claimed(), 0);
        // Retour : l'offre redevient disponible sans gain.
        cinema.leave();
        assert_eq!(cinema.stage(), Stage::Offered);
        assert_eq!(cinema.claimed(), 0);
        // Double interruption : sans effet.
        cinema.interrupt();
        assert_eq!(cinema.stage(), Stage::Offered);
        assert_eq!(cinema.claimed(), 0);
    }

    #[test]
    fn normal_end_rewards_once_and_duplicate_end_is_ignored() {
        let mut cinema = Cinema::new("clip-de-test", 5, true);
        assert_eq!(cinema.play(), Ok(()));
        assert_eq!(cinema.finish(), End::Rewarded);
        assert_eq!(cinema.stage(), Stage::Finished);
        assert_eq!(cinema.claimed(), 5);
        // Notification de fin reçue en double : ignorée.
        assert_eq!(cinema.finish(), End::Duplicate);
        assert_eq!(cinema.finish(), End::Duplicate);
        assert_eq!(cinema.claimed(), 5);
        // Retour : le total déjà accordé est conservé, aucune récompense en plus.
        cinema.leave();
        assert_eq!(cinema.stage(), Stage::Offered);
        assert_eq!(cinema.claimed(), 5);
        // Lancer à nouveau sans finir n'ajoute rien.
        assert_eq!(cinema.play(), Ok(()));
        assert_eq!(cinema.claimed(), 5);
        cinema.interrupt();
        assert_eq!(cinema.claimed(), 5);
        // Une nouvelle lecture complète n'accorde qu'une seule récompense.
        cinema.leave();
        assert_eq!(cinema.play(), Ok(()));
        assert_eq!(cinema.finish(), End::Rewarded);
        assert_eq!(cinema.finish(), End::Duplicate);
        assert_eq!(cinema.claimed(), 10);
    }

    #[test]
    fn cinema_panels_reference_localized_lang_keys() {
        assert_eq!([THEATER_PANEL, PLAY_NOW_PANEL], [56, 84]);
        let lang: HashMap<String, String> = [INTRO_KEY, MOVIE_NAME_KEY, PLAY_NOW_KEY]
            .into_iter()
            .map(|key| (key.to_string(), "texte".to_string()))
            .collect();
        for key in [INTRO_KEY, MOVIE_NAME_KEY, PLAY_NOW_KEY] {
            assert!(ui_reborn::localized(&lang, key).is_some(), "{key}");
            assert!(
                ui_reborn::localized(&HashMap::new(), key).is_none(),
                "{key}"
            );
        }
    }
}
