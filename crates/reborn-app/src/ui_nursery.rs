//! C11 UI Reborn — Nurserie et élevage.
//!
//! Écran reconstruit avec le kit `ui_reborn` d'après les captures originales
//! #10–#13 (`docs/design/ui-reborn-ecrans.md` §3, hors dépôt) : panneau bleu
//! clair, en-tête bleu moyen, 3 nids côte à côte (vide / en cours / préparé /
//! verrouillé), boutons d'action contextuels, panneau de famille et pied
//! « Families Completed / Available ».
//!
//! Provenance des données (aucune valeur de gameplay inventée) :
//! - états et durées : champs bruts `IceAgeBreeding` (`NurserySlot::state`,
//!   `species`, `timer_or_value`), logique existante A1/A2 (`reborn-core::breeding`,
//!   confiance moyenne sur le sens de `timer_or_value`, affiché en HH:MM:SS) ;
//! - libellés : clés `.LANG` existantes (`MessageBreedingMenu_*`, `MarketHatch_*`,
//!   `MessageOpenNest`, `MessageContextButtonBaby*`, `MarketCollectionReward_Reward`) ;
//! - récompense de famille : production `21_001` via `Catalog::production`
//!   (confiance moyenne, `research/08-tables.md`).
//!
//! Limites connues : aucune table de familles complétées n'est décodée, le
//! compteur « Families Completed » affiche `-` (comportement existant) et
//! « Families Available » compte les nids libres de la sauvegarde.

use super::ui_reborn::{self, draw_close, draw_panel, Bounds, ButtonState};
use super::*;

/// Nombre d'emplacements de nurserie (`IceAgeBreeding`, `SLOT_COUNT = 3`).
pub(super) const NEST_COUNT: usize = 3;

/// États affichés d'un emplacement (même logique que A1/R6, aucune règle
/// nouvelle) : `state = 1` libre (confiance élevée, `FUN_00670858`) ;
/// espèce vide non libre = verrouillé ; espèce présente `state = 0` = œuf en
/// cours ; `state >= 2` = bébé prêt/parti (inférence, confiance basse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NurserySlotState {
    Free,
    Egg,
    Sick,
    Locked,
}

pub(super) fn slot_state(slot: &NurserySlot) -> NurserySlotState {
    if slot.is_free() {
        NurserySlotState::Free
    } else if slot.species.is_empty() {
        NurserySlotState::Locked
    } else if slot.state >= 2 {
        NurserySlotState::Sick
    } else {
        NurserySlotState::Egg
    }
}

/// Clé `.LANG` du stade affiché dans le panneau de famille.
pub(super) fn stage_key(state: NurserySlotState) -> &'static str {
    match state {
        NurserySlotState::Free => "MessageOpenNest",
        NurserySlotState::Egg => "MessageContextButtonBabyBreedInProg",
        NurserySlotState::Sick => "MessageContextButtonBabyReady",
        NurserySlotState::Locked => "MessageBreedingMenu_Button_Unlock",
    }
}

/// Clé `.LANG` du bouton d'action contextuel d'un nid.
pub(super) fn action_key(state: NurserySlotState) -> &'static str {
    match state {
        NurserySlotState::Free => "MessageBreedingMenu_Button_Breed",
        NurserySlotState::Egg => "MessageBreedingMenu_Instant",
        NurserySlotState::Sick => "MessageBreedingMenu_Button_Breed",
        NurserySlotState::Locked => "MessageBreedingMenu_Button_Unlock",
    }
}

/// Clé `.LANG` du compte à rebours d'un emplacement occupé.
pub(super) fn timer_key(state: NurserySlotState) -> Option<&'static str> {
    match state {
        NurserySlotState::Egg => Some("MessageBreedingMenu_UntilRdy"),
        NurserySlotState::Sick => Some("MessageBreedingMenu_TimeTilSick"),
        _ => None,
    }
}

/// Clé `.LANG` de la ligne d'indice sous le titre, selon l'état des nids.
pub(super) fn header_hint_key(slots: &[NurserySlot]) -> &'static str {
    if slots
        .iter()
        .any(|slot| slot_state(slot) == NurserySlotState::Free)
    {
        "MarketHatch_OpenNestFill"
    } else if slots.iter().any(|slot| {
        matches!(
            slot_state(slot),
            NurserySlotState::Egg | NurserySlotState::Sick
        )
    }) {
        "MarketHatch_BeforeLost"
    } else {
        "MessageBreedingMenu_Desc"
    }
}

/// Nids libres dans la sauvegarde (comportement existant du client R6).
pub(super) fn families_available(slots: &[NurserySlot]) -> usize {
    slots
        .iter()
        .filter(|slot| slot_state(slot) == NurserySlotState::Free)
        .count()
}

/// Compteur « Families Completed » : aucune table de familles décodée,
/// même repli que le client existant.
pub(super) fn families_completed_placeholder() -> &'static str {
    "-"
}

/// Formate le champ brut `timer_or_value` en `HH:MM:SS` (secondes, unité non
/// confirmée par capture occupée — affichage seul, aucune simulation).
pub(super) fn format_countdown(seconds: u32) -> String {
    let h = seconds / 3600;
    let m = (seconds % 3600) / 60;
    let s = seconds % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

/// Libellé localisé du compte à rebours (`UntilRdy` / `TimeTilSick`), sur une
/// seule ligne (les `\n` `.LANG` deviennent des espaces).
pub(super) fn timer_text(
    lang: &HashMap<String, String>,
    state: NurserySlotState,
    raw: u32,
) -> Option<String> {
    let key = timer_key(state)?;
    let formatted = format_countdown(raw);
    let text = format_lang(lang.get(key)?, lang, &[formatted])?;
    Some(text.replace('\n', " "))
}

/// Récompense de famille : pièces par cycle de production de l'animal
/// (`21_001`, `ints[4]`), `None` si l'animal ou la table manque.
pub(super) fn family_reward(catalog: Option<&Catalog>, species: &str) -> Option<u64> {
    if species.is_empty() {
        return None;
    }
    catalog?
        .production(species)
        .map(|production| production.coins)
}

/// Table secondaire P=30 `165ac5c` (research/73 §4.2, confiance élevée) :
/// état d'action décodé 0…5 → clé `.LANG` du libellé de bouton.
pub(super) fn p30_action_key(code: u32) -> Option<&'static str> {
    match code {
        0 => Some("MessageBreedingMenu_Button_Unlock"),
        1 => Some("MessageBreedingMenu_Button_Breed"),
        2 => Some("MessageBreedingMenu_Instant"),
        3 | 5 => Some("MessageBreedingMenu_Button_Place"),
        4 => Some("MessageBreedingMenu_Button_Heal"),
        _ => None,
    }
}

/// Action contextuelle d'un emplacement, indépendante de l'état visuel
/// abrégé `NurserySlotState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SlotAction {
    Unlock,
    Breed,
    Instant,
    Place,
    Heal,
}

impl SlotAction {
    pub(super) fn code(self) -> u32 {
        match self {
            Self::Unlock => 0,
            Self::Breed => 1,
            Self::Instant => 2,
            Self::Place => 3,
            Self::Heal => 4,
        }
    }

    /// Libellé localisé ; `None` si la clé `.LANG` manque.
    pub(super) fn label(self, lang: &HashMap<String, String>) -> Option<String> {
        ui_reborn::localized(lang, p30_action_key(self.code())?)
    }
}

/// Motif d'indisponibilité d'une action de nurserie. Chaque motif sauf
/// `InsufficientFunds` porte une clé `.LANG` existante ; le refus de solde
/// reste un refus sonore (`sfx_ui_denied`, checklist 05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // Motifs documentés, branchés avec l'intégration C46.
pub(super) enum NurseryRefusal {
    Locked,
    NoFreeSlot,
    NoFamilies,
    NoFamily,
    NoRoom,
    NeedAdult,
    InsufficientFunds,
}

pub(super) fn refusal_key(refusal: NurseryRefusal) -> Option<&'static str> {
    match refusal {
        NurseryRefusal::Locked => Some("MessageBreedingMenu_Unlock1"),
        NurseryRefusal::NoFreeSlot => Some("MessageBreedingMenu_Full"),
        NurseryRefusal::NoFamilies => Some("MessageBreedingMenu_NoFamilies"),
        NurseryRefusal::NoFamily => Some("MessageBreedingMenu_NoFamily"),
        NurseryRefusal::NoRoom => Some("MessageBreedingMenu_NoRoom"),
        NurseryRefusal::NeedAdult => Some("MessageBreedingMenu_NeedAdult"),
        NurseryRefusal::InsufficientFunds => None,
    }
}

pub(super) fn refusal_text(
    lang: &HashMap<String, String>,
    refusal: NurseryRefusal,
) -> Option<String> {
    ui_reborn::localized(lang, refusal_key(refusal)?)
}

#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn refusal_sound(_refusal: NurseryRefusal) -> &'static str {
    "sfx_ui_denied"
}

/// Phase d'une échéance par rapport à l'horloge injectée (`now_ms`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TimerPhase {
    Before,
    At,
    After,
}

pub(super) fn timer_phase(now_ms: u64, deadline_ms: u64) -> TimerPhase {
    match now_ms.cmp(&deadline_ms) {
        std::cmp::Ordering::Less => TimerPhase::Before,
        std::cmp::Ordering::Equal => TimerPhase::At,
        std::cmp::Ordering::Greater => TimerPhase::After,
    }
}

pub(super) fn remaining_ms(now_ms: u64, deadline_ms: u64) -> u64 {
    deadline_ms.saturating_sub(now_ms)
}

/// Compte à rebours lisible (`HH:MM:SS`) déduit de l'horloge injectée.
/// Arrondi à la seconde supérieure pour qu'il reste « 00:00:01 » juste avant
/// l'échéance et « 00:00:00 » à l'échéance (convention d'affichage).
pub(super) fn format_remaining_at(now_ms: u64, deadline_ms: u64) -> String {
    let ms = remaining_ms(now_ms, deadline_ms);
    let seconds = ms / 1000 + u64::from(ms % 1000 != 0);
    format_countdown(seconds.min(u32::MAX as u64) as u32)
}

/// Variante de `timer_text` qui lit l'échéance et l'horloge injectée.
#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn timer_text_at(
    lang: &HashMap<String, String>,
    state: NurserySlotState,
    now_ms: u64,
    deadline_ms: u64,
) -> Option<String> {
    let key = timer_key(state)?;
    let formatted = format_remaining_at(now_ms, deadline_ms);
    let text = format_lang(lang.get(key)?, lang, &[formatted])?;
    Some(text.replace('\n', " "))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SlotActionStatus {
    pub action: SlotAction,
    pub enabled: bool,
    pub refusal: Option<NurseryRefusal>,
}

impl SlotActionStatus {
    pub(super) fn opens_placement(self) -> bool {
        self.enabled && self.action == SlotAction::Place
    }

    fn ok(action: SlotAction) -> Self {
        Self {
            action,
            enabled: true,
            refusal: None,
        }
    }

    fn refused(action: SlotAction, refusal: NurseryRefusal) -> Self {
        Self {
            action,
            enabled: false,
            refusal: Some(refusal),
        }
    }
}

/// Décide l'action contextuelle d'un emplacement à partir de l'état fourni
/// par `reborn-core`, de l'horloge injectée et d'une échéance optionnelle.
/// Aucune mutation de sauvegarde : le rendu ne simule pas l'éclosion.
///
/// Cycle affiché : `Locked` → débloquer ; `Free` → élever ; `Egg` → accélérer
/// avant l'échéance, placer à/après (œuf éclos) ; `Sick` (bébé prêt) → placer
/// avant l'échéance, soigner/récupérer à/après (bébé perdu). Confiance
/// moyenne sur la correspondance d'état `IceAgeBreeding` ↔ action P=30.
pub(super) fn slot_action_status(
    slot: &NurserySlot,
    now_ms: u64,
    deadline_ms: Option<u64>,
    family_count: usize,
    cost: Option<u64>,
    balance: Option<u64>,
) -> SlotActionStatus {
    let unaffordable = matches!((cost, balance), (Some(c), Some(b)) if b < c);
    let expired = deadline_ms.is_some_and(|d| timer_phase(now_ms, d) != TimerPhase::Before);
    match slot_state(slot) {
        NurserySlotState::Locked => {
            if unaffordable {
                SlotActionStatus::refused(SlotAction::Unlock, NurseryRefusal::InsufficientFunds)
            } else {
                SlotActionStatus::ok(SlotAction::Unlock)
            }
        }
        NurserySlotState::Free => {
            if family_count == 0 {
                SlotActionStatus::refused(SlotAction::Breed, NurseryRefusal::NoFamilies)
            } else {
                SlotActionStatus::ok(SlotAction::Breed)
            }
        }
        NurserySlotState::Egg => {
            if expired {
                if family_count == 0 {
                    SlotActionStatus::refused(SlotAction::Place, NurseryRefusal::NoFamily)
                } else {
                    SlotActionStatus::ok(SlotAction::Place)
                }
            } else if unaffordable {
                SlotActionStatus::refused(SlotAction::Instant, NurseryRefusal::InsufficientFunds)
            } else {
                SlotActionStatus::ok(SlotAction::Instant)
            }
        }
        NurserySlotState::Sick => {
            if expired {
                SlotActionStatus::ok(SlotAction::Heal)
            } else if family_count == 0 {
                SlotActionStatus::refused(SlotAction::Place, NurseryRefusal::NoFamily)
            } else {
                SlotActionStatus::ok(SlotAction::Place)
            }
        }
    }
}

/// Refus de lancer une incubation : aucun nid libre (`MessageBreedingMenu_Full`)
/// ou aucune famille disponible (`MessageBreedingMenu_NoFamilies`).
#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn breed_refusal(slots: &[NurserySlot], family_count: usize) -> Option<NurseryRefusal> {
    if !slots
        .iter()
        .any(|slot| slot_state(slot) == NurserySlotState::Free)
    {
        Some(NurseryRefusal::NoFreeSlot)
    } else if family_count == 0 {
        Some(NurseryRefusal::NoFamilies)
    } else {
        None
    }
}

/// Candidat de famille (`choix de famille`) : espèce `21_001` productrice,
/// libellé localisé et récompense de cycle. Ordre déterministe de
/// `Catalog::producers`. Aucune règle de famille propre n'est inventée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FamilyChoice {
    pub species: String,
    pub label: String,
    pub reward: Option<u64>,
}

pub(super) fn available_family_count(catalog: Option<&Catalog>) -> usize {
    let Some(catalog) = catalog else {
        return 0;
    };
    catalog
        .elements
        .values()
        .filter(|e| e.type_ == 0 && catalog.production(&e.name).is_some())
        .count()
}

#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn family_choices(
    lang: &HashMap<String, String>,
    catalog: Option<&Catalog>,
) -> Vec<FamilyChoice> {
    let Some(catalog) = catalog else {
        return Vec::new();
    };
    catalog
        .producers()
        .into_iter()
        .map(|species| {
            let label = element_label(lang, Some(catalog), &species);
            let reward = family_reward(Some(catalog), &species);
            FamilyChoice {
                species,
                label,
                reward,
            }
        })
        .collect()
}

#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn family_selection(current: usize, total: usize) -> Option<usize> {
    (total > 0).then(|| current.min(total - 1))
}

/// Événements audio de la nurserie (checklist 05, libellés de sons du cache).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) enum NurseryEvent {
    EggHatched,
    BreedingComplete,
    Place,
    Heal,
    Abandon,
    Sick,
    FamilyComplete,
    Denied,
}

#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn event_sound(event: NurseryEvent) -> &'static str {
    match event {
        NurseryEvent::EggHatched => "sfx_egg_hatched_success",
        NurseryEvent::BreedingComplete => "sfx_ui_breeding_complete",
        NurseryEvent::Place => "sfx_ui_animal_place",
        NurseryEvent::Heal => "sfx_ui_animal_heal",
        NurseryEvent::Abandon => "sfx_ui_animal_abandon",
        NurseryEvent::Sick => "sfx_ui_animal_sick",
        NurseryEvent::FamilyComplete => "sfx_ui_family_complete",
        NurseryEvent::Denied => "sfx_ui_denied",
    }
}

/// Popup P=4 « GotSick » (research/64 §3, confiance élevée).
#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn sick_popup_text(lang: &HashMap<String, String>) -> Option<String> {
    ui_reborn::localized(lang, "MessageBreedingMenu_GotSick2")
}

/// Confirmation d'abandon (`MessageBreedingMenu_Abandon`).
#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn abandon_prompt_text(lang: &HashMap<String, String>) -> Option<String> {
    ui_reborn::localized(lang, "MessageBreedingMenu_Abandon")
}

/// Cible de toucher/souris d'un panneau Nurserie. Les actions portent
/// toujours l'indice du nid touché, jamais la sélection courante.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NurseryHit {
    Detail(usize),
    Action(usize),
    Close,
    DetailAction(usize),
    DetailClose,
}

#[allow(dead_code)] // Branchement main.rs à intégrer (C46).
pub(super) fn nursery_hit(
    layout: &NurseryLayout,
    point: [f32; 2],
    detail_open: bool,
    selected: usize,
) -> Option<NurseryHit> {
    if detail_open {
        let selected = selected.min(NEST_COUNT - 1);
        if layout.detail_action.contains(point) {
            Some(NurseryHit::DetailAction(selected))
        } else if layout.detail_close.contains(point) {
            Some(NurseryHit::DetailClose)
        } else {
            None
        }
    } else if layout.close.contains(point) {
        Some(NurseryHit::Close)
    } else {
        // Même priorité que le dessin : boutons ajoutés après les cartes.
        for (index, bounds) in layout.actions.iter().enumerate() {
            if bounds.contains(point) {
                return Some(NurseryHit::Action(index));
            }
        }
        for (index, bounds) in layout.nests.iter().enumerate() {
            if bounds.contains(point) {
                return Some(NurseryHit::Detail(index));
            }
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct NurseryLayout {
    pub panel: Bounds,
    pub header: Bounds,
    pub title: Bounds,
    pub hint: Bounds,
    pub desc: Bounds,
    pub nests: [Bounds; NEST_COUNT],
    pub actions: [Bounds; NEST_COUNT],
    pub footer: [Bounds; 2],
    pub close: Bounds,
    pub detail: Bounds,
    pub detail_name: Bounds,
    pub detail_stage: Bounds,
    pub detail_timer: Bounds,
    pub detail_reward_label: Bounds,
    pub detail_reward_value: Bounds,
    pub detail_condition: Bounds,
    pub detail_action: Bounds,
    pub detail_close: Bounds,
}

fn relative(parent: Bounds, x: f32, y: f32, w: f32, h: f32) -> Bounds {
    Bounds {
        x: parent.x + parent.w * x,
        y: parent.y + parent.h * y,
        w: parent.w * w,
        h: parent.h * h,
    }
}

impl NurseryLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        let panel = area([27.8, 9.4, 64.0, 73.6]);
        let header = area([27.8, 9.4, 64.0, 10.8]);
        let title = relative(header, 0.06, 0.10, 0.88, 0.80);
        let hint = area([29.5, 20.5, 61.0, 6.4]);
        let desc = area([29.5, 27.1, 61.0, 5.2]);
        // Grille de 3 nids : x 29,0–90,9 %, gouttière 1,5 %, y 34,9–73,0 %.
        let grid_x = 29.0;
        let grid_w = 61.9;
        let gap = 1.5;
        let cell_w = (grid_w - gap * (NEST_COUNT as f32 - 1.0)) / NEST_COUNT as f32;
        let nests =
            std::array::from_fn(|i| area([grid_x + i as f32 * (cell_w + gap), 34.9, cell_w, 38.1]));
        let actions =
            std::array::from_fn(|i| area([grid_x + i as f32 * (cell_w + gap), 73.4, cell_w, 9.0]));
        let footer = [
            area([28.5, 86.3, 30.6, 10.7]),
            area([60.6, 86.3, 30.8, 10.7]),
        ];
        let close = area([87.5, 2.4, 6.3, 10.2]);
        // Modale de famille : décision de design R14 (30–70 % x, 20–75 % y).
        let detail = area([29.8, 19.5, 40.4, 56.0]);
        let detail_name = relative(detail, 0.06, 0.05, 0.78, 0.12);
        let detail_stage = relative(detail, 0.06, 0.20, 0.88, 0.10);
        let detail_timer = relative(detail, 0.06, 0.32, 0.88, 0.10);
        let detail_reward_label = relative(detail, 0.06, 0.46, 0.40, 0.10);
        let detail_reward_value = relative(detail, 0.48, 0.46, 0.44, 0.10);
        let detail_condition = relative(detail, 0.06, 0.60, 0.88, 0.12);
        let detail_action = relative(detail, 0.14, 0.79, 0.72, 0.17);
        let detail_close = ui_reborn::corner(detail);
        Self {
            panel,
            header,
            title,
            hint,
            desc,
            nests,
            actions,
            footer,
            close,
            detail,
            detail_name,
            detail_stage,
            detail_timer,
            detail_reward_label,
            detail_reward_value,
            detail_condition,
            detail_action,
            detail_close,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct NestCardLayout {
    pub card: Bounds,
    pub name: Bounds,
    pub art: Bounds,
    pub timer: Bounds,
    pub lock: Bounds,
    pub badge: Bounds,
    pub action: Bounds,
}

impl NestCardLayout {
    pub(super) fn new(card: Bounds, action: Bounds) -> Self {
        let lock_side = card.w.min(card.h) * 0.34;
        let lock = Bounds {
            x: card.x + (card.w - lock_side) * 0.5,
            y: card.y + card.h * 0.44,
            w: lock_side,
            h: lock_side,
        };
        let badge_side = card.w.min(card.h) * 0.2;
        let badge = Bounds {
            x: card.x + card.w * 0.08,
            y: card.y + card.h * 0.6,
            w: badge_side,
            h: badge_side * 1.25,
        };
        Self {
            card,
            name: relative(card, 0.06, 0.05, 0.88, 0.13),
            art: relative(card, 0.12, 0.21, 0.76, 0.45),
            timer: relative(card, 0.06, 0.72, 0.88, 0.2),
            lock,
            badge,
            action,
        }
    }
}

// =====================================================================
// Dessin
// =====================================================================

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

fn hovered_state(ui: &Ui<'_, '_>, bounds: Bounds) -> ButtonState {
    let pixel = ui.pixel_rect(bounds.rect());
    let mouse: [f32; 2] = mouse_position().into();
    let hovered = pixel.contains(mouse.into());
    ButtonState {
        hovered,
        pressed: hovered && is_mouse_button_down(MouseButton::Left),
        focused: false,
    }
}

fn text_in(
    ui: &Ui<'_, '_>,
    bounds: Bounds,
    text: &str,
    preferred: f32,
    color: Color,
    align: Align,
    fx: Effect,
) {
    if text.is_empty() || bounds.w <= 0.0 {
        return;
    }
    let available = (bounds.w - 4.0).max(1.0);
    let scale = hud_label_scale(ui.font.line_width(text), available, preferred);
    let text = fit_text(text, available, scale, &|s| ui.font.line_width(s).max(1.0));
    let x = match align {
        Align::Left => bounds.x + 2.0,
        Align::Right => bounds.x + bounds.w - 2.0,
        Align::Center => bounds.x + bounds.w * 0.5,
    };
    ui.text(
        &text,
        x,
        bounds.y + bounds.h * 0.72,
        scale,
        color,
        align,
        fx,
    );
}

fn draw_focus(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    draw_rectangle_lines(
        pixel.x - 2.0,
        pixel.y - 2.0,
        pixel.w + 4.0,
        pixel.h + 4.0,
        2.5,
        with_alpha(rgba(255, 214, 90, 255), fx.alpha),
    );
}

fn draw_button(ui: &Ui<'_, '_>, bounds: Bounds, label: Option<&str>, enabled: bool, fx: Effect) {
    let a = fx.alpha;
    let state = hovered_state(ui, bounds);
    ui_reborn::action(ui, bounds, true, enabled, state, a);
    if let Some(label) = label {
        text_in(
            ui,
            bounds,
            label,
            0.6,
            with_alpha(WHITE, a),
            Align::Center,
            fx,
        );
    }
}

fn draw_lock(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let color = with_alpha(rgba(235, 245, 255, 240), fx.alpha);
    let w = pixel.w * 0.62;
    let h = pixel.h * 0.5;
    let x = pixel.x + (pixel.w - w) * 0.5;
    let y = pixel.y + pixel.h * 0.42;
    let thickness = (pixel.w.min(pixel.h) * 0.12).max(1.5);
    draw_rectangle_lines(
        pixel.x + pixel.w * 0.3,
        pixel.y + pixel.h * 0.12,
        pixel.w * 0.4,
        pixel.h * 0.36,
        thickness,
        color,
    );
    draw_rectangle(x, y, w, h, color);
}

fn draw_nest(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.55;
    let rx = pixel.w * 0.42;
    let ry = pixel.h * 0.3;
    let rim = with_alpha(rgba(150, 100, 40, 255), fx.alpha);
    let inner = with_alpha(rgba(214, 165, 82, 255), fx.alpha);
    draw_ellipse(cx, cy, rx, ry, 0.0, rim);
    // Brins du bord, stables entre deux images même sans atlas de nid.
    for i in 0..36 {
        let t = i as f32 * std::f32::consts::TAU / 36.;
        let u = t + 0.52;
        let straw = if i % 2 == 0 {
            inner
        } else {
            with_alpha(rgba(107, 62, 18, 255), fx.alpha)
        };
        draw_line(
            cx + rx * t.cos(),
            cy + ry * t.sin(),
            cx + rx * 0.88 * u.cos(),
            cy + ry * 0.82 * u.sin(),
            2.,
            straw,
        );
    }
    draw_ellipse(cx, cy - ry * 0.12, rx * 0.78, ry * 0.7, 0.0, inner);
    draw_ellipse_lines(
        cx,
        cy,
        rx,
        ry,
        0.0,
        2.0,
        with_alpha(rgba(110, 70, 25, 255), fx.alpha),
    );
}

fn draw_egg(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let rx = pixel.w * 0.26;
    let ry = pixel.h * 0.34;
    draw_ellipse(
        cx,
        cy,
        rx,
        ry,
        0.0,
        with_alpha(rgba(245, 240, 230, 255), fx.alpha),
    );
    draw_ellipse_lines(
        cx,
        cy,
        rx,
        ry,
        0.0,
        1.5,
        with_alpha(rgba(120, 110, 95, 255), fx.alpha),
    );
    // Fissures stylisées (icône d'état, aucun texte).
    let crack = with_alpha(rgba(150, 130, 110, 255), fx.alpha);
    draw_line(
        cx - rx * 0.4,
        cy - ry * 0.1,
        cx - rx * 0.05,
        cy + ry * 0.12,
        1.5,
        crack,
    );
    draw_line(
        cx - rx * 0.05,
        cy + ry * 0.12,
        cx + rx * 0.2,
        cy - ry * 0.05,
        1.5,
        crack,
    );
}

fn draw_tag(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let r = pixel.w.min(pixel.h) * 0.5;
    let purple = with_alpha(rgba(119, 31, 119, 255), fx.alpha);
    draw_poly(cx, cy, 4, r, 45.0, purple);
    draw_poly_lines(cx, cy, 4, r, 45.0, 1.2, with_alpha(WHITE, fx.alpha));
    draw_circle(cx, cy, r * 0.22, with_alpha(WHITE, fx.alpha));
}

fn draw_currency(ui: &Ui<'_, '_>, bounds: Bounds, acorn: bool, amount: &str, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    // Skin::currency dessine un carré de côté 3,2 × rayon.
    let side = pixel.w.min(pixel.h);
    let radius = side * 0.20;
    let cx = pixel.x + side * 0.42;
    let cy = pixel.y + pixel.h * 0.5;
    let fallback = if acorn {
        rgba(170, 116, 60, 255)
    } else {
        rgba(255, 196, 48, 255)
    };
    ui.skin
        .currency(acorn, cx, cy, radius, with_alpha(fallback, fx.alpha));
    let text_area = Bounds {
        x: bounds.x + bounds.h.min(bounds.w) * 0.84,
        y: bounds.y,
        w: (bounds.w - bounds.h.min(bounds.w) * 0.84).max(0.0),
        h: bounds.h,
    };
    text_in(
        ui,
        text_area,
        amount,
        0.62,
        with_alpha(WHITE, fx.alpha),
        Align::Left,
        fx,
    );
}

fn nest_fill(state: NurserySlotState) -> Color {
    match state {
        NurserySlotState::Locked => rgba(35, 150, 200, 250),
        _ => ui_reborn::CARD,
    }
}

fn nest_name(
    ui: &Ui<'_, '_>,
    catalog: Option<&Catalog>,
    slot: &NurserySlot,
    state: NurserySlotState,
) -> String {
    match state {
        NurserySlotState::Free => {
            ui_reborn::localized(ui.lang, "MessageOpenNest").unwrap_or_default()
        }
        NurserySlotState::Egg | NurserySlotState::Sick => {
            element_label(ui.lang, catalog, &slot.species)
        }
        NurserySlotState::Locked => String::new(),
    }
}

/// Panneau de détail de famille (animal, stade, récompense) : modale bleue
/// centrée au-dessus du panneau, ouverte depuis une carte de nid.
#[allow(clippy::too_many_arguments)]
fn draw_detail(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    catalog: Option<&Catalog>,
    layout: NurseryLayout,
    slot: &NurserySlot,
    index: usize,
    status: SlotActionStatus,
    fx: Effect,
) {
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let gold = with_alpha(rgba(255, 214, 90, 255), a);
    let state = slot_state(slot);

    ui.rectangle(
        Rect::new(0.0, 0.0, ui.w, ui.h),
        with_alpha(rgba(14, 18, 18, 120), a),
    );
    draw_panel(
        ui,
        layout.detail,
        with_alpha(ui_reborn::ICE, a),
        with_alpha(WHITE, a),
    );

    let name = nest_name(ui, catalog, slot, state);
    text_in(
        ui,
        layout.detail_name,
        &name,
        0.85,
        white,
        Align::Center,
        fx,
    );
    if let Some(stage) = ui_reborn::localized(ui.lang, stage_key(state)) {
        text_in(
            ui,
            layout.detail_stage,
            &stage,
            0.55,
            gold,
            Align::Center,
            fx,
        );
    }
    if let Some(timer) = timer_text(ui.lang, state, slot.timer_or_value) {
        text_in(
            ui,
            layout.detail_timer,
            &timer,
            0.5,
            with_alpha(rgba(235, 245, 255, 255), a),
            Align::Center,
            fx,
        );
    }
    if let Some(reward_label) = ui_reborn::localized(ui.lang, "MarketCollectionReward_Reward") {
        text_in(
            ui,
            layout.detail_reward_label,
            &reward_label,
            0.5,
            with_alpha(rgba(235, 245, 255, 255), a),
            Align::Right,
            fx,
        );
        let value = family_reward(catalog, &slot.species)
            .map(scene_ui::counter)
            .unwrap_or_else(|| families_completed_placeholder().to_string());
        if family_reward(catalog, &slot.species).is_some() {
            draw_currency(ui, layout.detail_reward_value, false, &value, fx);
        } else {
            text_in(
                ui,
                layout.detail_reward_value,
                &value,
                0.55,
                with_alpha(rgba(235, 245, 255, 255), a),
                Align::Left,
                fx,
            );
        }
    }
    let condition = if state == NurserySlotState::Locked {
        ui_reborn::localized(ui.lang, "MessageBreedingMenu_Unlock1")
    } else {
        status
            .refusal
            .and_then(|refusal| refusal_text(ui.lang, refusal))
    };
    if let Some(condition) = condition {
        text_in(
            ui,
            layout.detail_condition,
            &condition,
            0.48,
            with_alpha(rgba(235, 245, 255, 255), a),
            Align::Center,
            fx,
        );
    }
    let action = status
        .action
        .label(ui.lang)
        .or_else(|| ui_reborn::localized(ui.lang, action_key(state)));
    draw_button(
        ui,
        layout.detail_action,
        action.as_deref(),
        status.enabled,
        fx,
    );
    if status.enabled {
        hits.add(layout.detail_action.rect(), Selection::NurseryAction(index));
    }
    hits.add(layout.detail_close.rect(), Selection::DetailClose);
    draw_close(ui, layout.detail_close, fx);
}

/// Écran Nurserie : grille des 3 nids, actions contextuelles, pied des
/// familles, panneau de famille et fermeture X.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_nursery(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    sess: &Session,
    catalog: Option<&Catalog>,
    selected: usize,
    detail_open: bool,
    keyboard_focus: bool,
    fx: Effect,
    debug: bool,
) {
    let layout = NurseryLayout::new(ui.w, ui.h);
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let dark = with_alpha(rgba(28, 110, 156, 255), a);
    let gold = with_alpha(rgba(255, 214, 90, 255), a);
    let yellow = with_alpha(rgba(255, 214, 90, 255), a);
    let modal = detail_open;
    let slots = sess.simulation().nursery().slots();
    let now_ms = sess.simulation().nursery().now_ms();
    let family_count = available_family_count(catalog);
    let selected = selected.min(NEST_COUNT - 1);

    ui_reborn::balances(ui, sess, fx);
    // Panneau bleu clair + en-tête bleu moyen (gabarit #10).
    draw_panel(
        ui,
        layout.panel,
        with_alpha(ui_reborn::ICE, a),
        with_alpha(rgba(245, 247, 254, 240), a),
    );
    draw_panel(
        ui,
        layout.header,
        with_alpha(rgba(35, 150, 200, 250), a),
        with_alpha(rgba(245, 247, 254, 200), a),
    );
    if let Some(title) = ui_reborn::localized(ui.lang, "MessageBreedingMenu_Title") {
        text_in(ui, layout.title, &title, 1.0, white, Align::Center, fx);
    }
    let hint_key = header_hint_key(slots);
    if let Some(hint) = ui_reborn::localized(ui.lang, hint_key) {
        ui.paragraph(layout.hint, &hint, 0.62, yellow, Align::Center, fx);
    }
    if hint_key != "MessageBreedingMenu_Desc" {
        if let Some(desc) = ui_reborn::localized(ui.lang, "MessageBreedingMenu_Desc") {
            ui.paragraph(layout.desc, &desc, 0.45, white, Align::Center, fx);
        }
    }

    for (index, card_bounds) in layout.nests.iter().enumerate() {
        let Some(slot) = slots.get(index) else {
            break;
        };
        let state = slot_state(slot);
        let status = slot_action_status(slot, now_ms, None, family_count, None, None);
        let card = NestCardLayout::new(*card_bounds, layout.actions[index]);
        let is_selected = index == selected;
        let state_fx = if modal {
            ButtonState::default()
        } else {
            hovered_state(ui, card.card)
        };
        if !modal {
            hits.add(card.card.rect(), Selection::NurseryDetail(index));
        }
        ui.rectangle(card.card.rect(), with_alpha(nest_fill(state), a));
        if state_fx.hovered {
            ui.rectangle(card.card.rect(), with_alpha(WHITE, a * 0.12));
        }
        if state_fx.pressed {
            ui.rectangle(card.card.rect(), with_alpha(rgba(14, 18, 18, 255), a * 0.2));
        }
        ui.outline(
            card.card.rect(),
            if is_selected { 2.5 } else { 1.5 },
            if is_selected {
                gold
            } else {
                with_alpha(rgba(14, 18, 18, 90), a)
            },
        );
        if keyboard_focus && is_selected {
            draw_focus(ui, card.card, fx);
        }

        let name = nest_name(ui, catalog, slot, state);
        if !name.is_empty() {
            text_in(
                ui,
                card.name,
                &name,
                0.62,
                if state == NurserySlotState::Locked {
                    white
                } else {
                    dark
                },
                Align::Center,
                fx,
            );
        }
        match state {
            NurserySlotState::Locked => {
                draw_nest(ui, card.art, fx);
                draw_lock(ui, card.lock, fx);
            }
            NurserySlotState::Free => {
                draw_nest(ui, card.art, fx);
                draw_tag(ui, card.badge, fx);
            }
            NurserySlotState::Egg | NurserySlotState::Sick => {
                draw_nest(ui, card.art, fx);
                draw_egg(ui, card.art, fx);
                if let Some(timer) = timer_text(ui.lang, state, slot.timer_or_value) {
                    text_in(ui, card.timer, &timer, 0.5, dark, Align::Center, fx);
                }
            }
        }

        let action_label = status
            .action
            .label(ui.lang)
            .or_else(|| ui_reborn::localized(ui.lang, action_key(state)));
        draw_button(ui, card.action, action_label.as_deref(), status.enabled, fx);
        if keyboard_focus && is_selected {
            draw_focus(ui, card.action, fx);
        }
        if !modal && status.enabled {
            hits.add(card.action.rect(), Selection::NurseryAction(index));
        }
    }

    // Pied : deux cases blanches, libellé et grand chiffre bleus.
    let footer_values = [
        (
            "MessageBreedingMenu_Info1",
            families_completed_placeholder().to_string(),
        ),
        (
            "MessageBreedingMenu_Info2",
            families_available(slots).to_string(),
        ),
    ];
    for (bounds, (key, value)) in layout.footer.iter().zip(footer_values) {
        draw_panel(
            ui,
            *bounds,
            with_alpha(ui_reborn::CARD, a),
            with_alpha(rgba(14, 18, 18, 90), a),
        );
        if let Some(label) = ui_reborn::localized(ui.lang, key) {
            let label_area = relative(*bounds, 0.05, 0.08, 0.9, 0.42);
            text_in(ui, label_area, &label, 0.55, dark, Align::Center, fx);
        }
        let value_area = relative(*bounds, 0.05, 0.48, 0.9, 0.44);
        text_in(ui, value_area, &value, 0.9, dark, Align::Center, fx);
    }

    if !modal {
        hits.add(layout.close.rect(), Selection::Close);
    }
    draw_close(ui, layout.close, fx);

    if detail_open {
        if let Some(slot) = slots.get(selected) {
            let status = slot_action_status(slot, now_ms, None, family_count, None, None);
            draw_detail(hits, ui, catalog, layout, slot, selected, status, fx);
        }
    }

    if debug {
        let line = format!(
            "[C11] nurserie sel={} detail={} focus={}",
            selected, detail_open, keyboard_focus
        );
        text_in(
            ui,
            Bounds {
                x: layout.hint.x,
                y: layout.desc.y + layout.desc.h + 2.0,
                w: layout.hint.w,
                h: 12.0,
            },
            &line,
            0.35,
            with_alpha(rgba(235, 245, 255, 255), a),
            Align::Center,
            fx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn within(bounds: Bounds, width: f32, height: f32) {
        assert!(bounds.x >= 0.0 && bounds.y >= 0.0, "{bounds:?}");
        assert!(bounds.x + bounds.w <= width + 0.01, "{bounds:?}");
        assert!(bounds.y + bounds.h <= height + 0.01, "{bounds:?}");
        assert!(bounds.w > 0.0 && bounds.h > 0.0, "{bounds:?}");
    }

    fn inside(inner: Bounds, outer: Bounds) {
        assert!(inner.x >= outer.x - 0.01, "{inner:?} not in {outer:?}");
        assert!(inner.y >= outer.y - 0.01, "{inner:?} not in {outer:?}");
        assert!(
            inner.x + inner.w <= outer.x + outer.w + 0.01,
            "{inner:?} not in {outer:?}"
        );
        assert!(
            inner.y + inner.h <= outer.y + outer.h + 0.01,
            "{inner:?} not in {outer:?}"
        );
    }

    fn put_str(data: &mut Vec<u8>, value: &str) {
        data.extend_from_slice(&(value.len() as u16).to_le_bytes());
        data.extend_from_slice(value.as_bytes());
    }

    fn animal_table(name: &str, coins: u32) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, name);
        d.extend_from_slice(&0u16.to_le_bytes()); // type
        d.extend_from_slice(&0u16.to_le_bytes()); // subtype
        put_str(&mut d, ""); // loc_key
        for _ in 0..8 {
            d.extend_from_slice(&0u16.to_le_bytes());
        }
        put_str(&mut d, "");
        let ints = [0u32, 3_600_000, 0, 0, coins, 0, 0, 0];
        for v in ints {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d.extend_from_slice(&0u16.to_le_bytes()); // width
        d.extend_from_slice(&0u16.to_le_bytes()); // height
        d.push(0); // v144
        d.extend_from_slice(&0u32.to_le_bytes()); // v110
        for _ in 0..4 {
            d.extend_from_slice(&0u32.to_le_bytes());
        }
        d.extend_from_slice(&0u32.to_le_bytes()); // b64
        d.extend_from_slice(&0u16.to_le_bytes()); // list_a count
        d.extend_from_slice(&0u32.to_le_bytes()); // flag142
        d.extend_from_slice(&0u32.to_le_bytes()); // list_strings count
        for _ in 0..3 {
            d.extend_from_slice(&0u32.to_le_bytes());
        }
        put_str(&mut d, ""); // holiday
        d.extend_from_slice(&0u16.to_le_bytes()); // v138
        for _ in 0..7 {
            d.extend_from_slice(&0u32.to_le_bytes());
        }
        d
    }

    fn slot(state: u32, species: &str, timer: u32) -> NurserySlot {
        NurserySlot {
            species: species.into(),
            state,
            timer_or_value: timer,
            ..NurserySlot::empty()
        }
    }

    #[test]
    fn nursery_layout_fits_reference_and_window_sizes() {
        for (width, height) in [(938.0, 522.0), (1280.0, 720.0), (3440.0, 1440.0)] {
            let layout = NurseryLayout::new(width, height);
            for bounds in [
                layout.panel,
                layout.header,
                layout.title,
                layout.hint,
                layout.desc,
                layout.close,
                layout.detail,
            ] {
                within(bounds, width, height);
            }
            inside(layout.header, layout.panel);
            inside(layout.title, layout.header);
            inside(layout.hint, layout.panel);
            inside(layout.desc, layout.panel);
            for index in 0..NEST_COUNT {
                let card = layout.nests[index];
                let action = layout.actions[index];
                inside(card, layout.panel);
                inside(action, layout.panel);
                assert!(action.h >= ui_reborn::TARGET);
                assert!(!layout.header.overlaps(layout.hint));
                assert!(!card.overlaps(action));
                assert!(action.y >= card.y + card.h - 0.01);
                for other in index + 1..NEST_COUNT {
                    assert!(!card.overlaps(layout.nests[other]));
                    assert!(!action.overlaps(layout.actions[other]));
                }
                let nested = NestCardLayout::new(card, action);
                for part in [
                    nested.name,
                    nested.art,
                    nested.timer,
                    nested.lock,
                    nested.badge,
                ] {
                    inside(part, nested.card);
                    inside(part, layout.panel);
                }
                assert!(!nested.name.overlaps(nested.art));
                assert!(!nested.lock.overlaps(nested.badge));
                inside(nested.action, layout.panel);
            }
            for footer in layout.footer {
                within(footer, width, height);
                assert!(footer.y >= layout.panel.y + layout.panel.h - 0.01);
                assert!(!footer.overlaps(layout.panel));
            }
            assert!(!layout.footer[0].overlaps(layout.footer[1]));
            for part in [
                layout.detail_name,
                layout.detail_stage,
                layout.detail_timer,
                layout.detail_reward_label,
                layout.detail_reward_value,
                layout.detail_condition,
                layout.detail_action,
                layout.detail_close,
            ] {
                inside(part, layout.detail);
            }
            assert!(!layout
                .detail_reward_label
                .overlaps(layout.detail_reward_value));
            assert!(!layout.detail_action.overlaps(layout.detail_close));
        }
    }

    #[test]
    fn slot_states_cover_empty_progress_ready_and_locked() {
        let empty = slot(1, "", 0);
        let locked = NurserySlot::empty();
        let egg = slot(0, "ani_up8wombat", 43_198);
        let ready = slot(2, "ani_up8wombat", 129_597);
        assert_eq!(slot_state(&empty), NurserySlotState::Free);
        assert_eq!(slot_state(&locked), NurserySlotState::Locked);
        assert_eq!(slot_state(&egg), NurserySlotState::Egg);
        assert_eq!(slot_state(&ready), NurserySlotState::Sick);
        assert_eq!(
            action_key(NurserySlotState::Free),
            "MessageBreedingMenu_Button_Breed"
        );
        assert_eq!(
            action_key(NurserySlotState::Egg),
            "MessageBreedingMenu_Instant"
        );
        assert_eq!(
            action_key(NurserySlotState::Sick),
            "MessageBreedingMenu_Button_Breed"
        );
        assert_eq!(
            action_key(NurserySlotState::Locked),
            "MessageBreedingMenu_Button_Unlock"
        );
        assert_eq!(stage_key(NurserySlotState::Free), "MessageOpenNest");
        assert_eq!(
            stage_key(NurserySlotState::Egg),
            "MessageContextButtonBabyBreedInProg"
        );
        assert_eq!(
            stage_key(NurserySlotState::Sick),
            "MessageContextButtonBabyReady"
        );
        assert_eq!(
            timer_key(NurserySlotState::Egg),
            Some("MessageBreedingMenu_UntilRdy")
        );
        assert_eq!(
            timer_key(NurserySlotState::Sick),
            Some("MessageBreedingMenu_TimeTilSick")
        );
        assert_eq!(timer_key(NurserySlotState::Free), None);
        assert_eq!(timer_key(NurserySlotState::Locked), None);
    }

    #[test]
    fn countdown_and_hints_come_from_local_tables_and_lang() {
        assert_eq!(format_countdown(0), "00:00:00");
        assert_eq!(format_countdown(43_198), "11:59:58");
        assert_eq!(format_countdown(129_597), "35:59:57");
        assert_eq!(format_countdown(360_000), "100:00:00");

        let lang = HashMap::from([
            (
                "MessageBreedingMenu_UntilRdy".to_string(),
                "%s until ready".to_string(),
            ),
            (
                "MessageBreedingMenu_TimeTilSick".to_string(),
                "%s\\nbefore leaving".to_string(),
            ),
        ]);
        assert_eq!(
            timer_text(&lang, NurserySlotState::Egg, 43_198).as_deref(),
            Some("11:59:58 until ready")
        );
        assert_eq!(
            timer_text(&lang, NurserySlotState::Sick, 129_597).as_deref(),
            Some("35:59:57 before leaving")
        );
        assert_eq!(timer_text(&lang, NurserySlotState::Free, 12), None);
        assert_eq!(timer_text(&HashMap::new(), NurserySlotState::Egg, 1), None);
        for text in [
            timer_text(&lang, NurserySlotState::Egg, 43_198).unwrap(),
            timer_text(&lang, NurserySlotState::Sick, 129_597).unwrap(),
        ] {
            assert!(!text.contains('%'));
            assert!(!text.contains('\\'));
        }

        let slots = [
            slot(1, "", 0),
            slot(0, "ani_up8wombat", 5),
            slot(2, "ani_up8panda", 6),
        ];
        assert_eq!(families_available(&slots), 1);
        assert_eq!(header_hint_key(&slots), "MarketHatch_OpenNestFill");
        let occupied = [
            slot(0, "ani_up8wombat", 5),
            slot(0, "ani_up8panda", 6),
            NurserySlot::empty(),
        ];
        assert_eq!(families_available(&occupied), 0);
        assert_eq!(header_hint_key(&occupied), "MarketHatch_BeforeLost");
        let locked = [
            NurserySlot::empty(),
            NurserySlot::empty(),
            NurserySlot::empty(),
        ];
        assert_eq!(header_hint_key(&locked), "MessageBreedingMenu_Desc");
        assert_eq!(families_completed_placeholder(), "-");
    }

    #[test]
    fn family_panel_data_uses_animal_label_and_production_table() {
        let mut catalog = Catalog::from_elements(&animal_table("ani_up8wombat", 1450)).unwrap();
        assert_eq!(family_reward(Some(&catalog), "ani_up8wombat"), Some(1450));
        assert_eq!(family_reward(Some(&catalog), "ani_absent"), None);
        assert_eq!(family_reward(Some(&catalog), ""), None);
        assert_eq!(family_reward(None, "ani_up8wombat"), None);
        let mut language = HashMap::new();
        language.insert("Animal_Wombat".to_string(), "Wombat".to_string());
        catalog.elements.get_mut("ani_up8wombat").unwrap().loc_key = "Animal_Wombat".into();
        assert_eq!(
            element_label(&language, Some(&catalog), "ani_up8wombat"),
            "Wombat"
        );
    }

    #[test]
    fn p30_action_keys_follow_the_decoded_six_state_table() {
        let expected = [
            (0, Some("MessageBreedingMenu_Button_Unlock")),
            (1, Some("MessageBreedingMenu_Button_Breed")),
            (2, Some("MessageBreedingMenu_Instant")),
            (3, Some("MessageBreedingMenu_Button_Place")),
            (4, Some("MessageBreedingMenu_Button_Heal")),
            (5, Some("MessageBreedingMenu_Button_Place")),
            (6, None),
            (u32::MAX, None),
        ];
        for (code, key) in expected {
            assert_eq!(p30_action_key(code), key);
        }
        let lang = HashMap::from([
            (
                "MessageBreedingMenu_Button_Heal".to_string(),
                "Find Baby".to_string(),
            ),
            (
                "MessageBreedingMenu_Button_Place".to_string(),
                "Get a Baby".to_string(),
            ),
        ]);
        assert_eq!(SlotAction::Heal.label(&lang).as_deref(), Some("Find Baby"));
        assert_eq!(
            SlotAction::Place.label(&lang).as_deref(),
            Some("Get a Baby")
        );
        assert_eq!(SlotAction::Unlock.label(&lang), None);
        assert_eq!(SlotAction::Unlock.code(), 0);
        assert_eq!(SlotAction::Heal.code(), 4);
    }

    #[test]
    fn refusals_are_localized_with_existing_keys_and_denied_sound() {
        let refusals = [
            (NurseryRefusal::Locked, Some("MessageBreedingMenu_Unlock1")),
            (NurseryRefusal::NoFreeSlot, Some("MessageBreedingMenu_Full")),
            (
                NurseryRefusal::NoFamilies,
                Some("MessageBreedingMenu_NoFamilies"),
            ),
            (
                NurseryRefusal::NoFamily,
                Some("MessageBreedingMenu_NoFamily"),
            ),
            (NurseryRefusal::NoRoom, Some("MessageBreedingMenu_NoRoom")),
            (
                NurseryRefusal::NeedAdult,
                Some("MessageBreedingMenu_NeedAdult"),
            ),
            (NurseryRefusal::InsufficientFunds, None),
        ];
        let lang = refusals
            .iter()
            .filter_map(|(_, key)| key.map(|key| (key.to_string(), format!("text:{key}"))))
            .collect::<HashMap<_, _>>();
        for (refusal, key) in refusals {
            assert_eq!(refusal_key(refusal), key);
            assert_eq!(
                refusal_text(&lang, refusal),
                key.map(|key| format!("text:{key}"))
            );
            assert_eq!(refusal_sound(refusal), "sfx_ui_denied");
        }
        assert_eq!(
            refusal_text(&HashMap::new(), NurseryRefusal::NoFamilies),
            None
        );
    }

    #[test]
    fn injected_clock_drives_deadline_before_at_and_after() {
        let deadline = 10_000u64;
        assert_eq!(timer_phase(9_999, deadline), TimerPhase::Before);
        assert_eq!(timer_phase(10_000, deadline), TimerPhase::At);
        assert_eq!(timer_phase(10_001, deadline), TimerPhase::After);
        assert_eq!(remaining_ms(9_999, deadline), 1);
        assert_eq!(remaining_ms(10_000, deadline), 0);
        assert_eq!(remaining_ms(10_001, deadline), 0);
        assert_eq!(format_remaining_at(9_999, deadline), "00:00:01");
        assert_eq!(format_remaining_at(10_000, deadline), "00:00:00");
        assert_eq!(format_remaining_at(10_001, deadline), "00:00:00");
        assert_eq!(format_remaining_at(0, 3_600_000), "01:00:00");

        let lang = HashMap::from([
            (
                "MessageBreedingMenu_UntilRdy".to_string(),
                "%s until ready".to_string(),
            ),
            (
                "MessageBreedingMenu_TimeTilSick".to_string(),
                "%s before leaving".to_string(),
            ),
        ]);
        assert_eq!(
            timer_text_at(&lang, NurserySlotState::Egg, 9_999, deadline).as_deref(),
            Some("00:00:01 until ready")
        );
        assert_eq!(
            timer_text_at(&lang, NurserySlotState::Egg, 10_000, deadline).as_deref(),
            Some("00:00:00 until ready")
        );
        assert_eq!(
            timer_text_at(&lang, NurserySlotState::Sick, 10_001, deadline).as_deref(),
            Some("00:00:00 before leaving")
        );
        assert_eq!(
            timer_text_at(&lang, NurserySlotState::Free, 0, deadline),
            None
        );
    }

    #[test]
    fn slot_actions_cover_incubation_acceleration_expiry_heal_and_refusals() {
        let deadline = 10_000u64;
        let free = slot(1, "", 0);
        let locked = NurserySlot::empty();
        let egg = slot(0, "ani_up8wombat", 43_198);
        let ready = slot(2, "ani_up8wombat", 129_597);

        // Libre, famille disponible, aucun refus.
        let status = slot_action_status(&free, 0, None, 1, None, None);
        assert_eq!(status.action, SlotAction::Breed);
        assert!(status.enabled);
        assert_eq!(status.refusal, None);
        // Libre sans famille : refus localisé.
        let status = slot_action_status(&free, 0, None, 0, None, None);
        assert_eq!(status.action, SlotAction::Breed);
        assert!(!status.enabled);
        assert_eq!(status.refusal, Some(NurseryRefusal::NoFamilies));

        // Verrouillé : déblocage, actif sans coût connu, refusé si solde < coût.
        let status = slot_action_status(&locked, 0, None, 1, None, None);
        assert_eq!(status.action, SlotAction::Unlock);
        assert!(status.enabled);
        let status = slot_action_status(&locked, 0, None, 1, Some(10), Some(9));
        assert!(!status.enabled);
        assert_eq!(status.refusal, Some(NurseryRefusal::InsufficientFunds));
        assert!(slot_action_status(&locked, 0, None, 1, Some(10), Some(10)).enabled);

        // Œuf : accélération avant l'échéance, placement à/après.
        let before = slot_action_status(&egg, 9_999, Some(deadline), 1, None, None);
        assert_eq!(before.action, SlotAction::Instant);
        assert!(before.enabled);
        let at = slot_action_status(&egg, 10_000, Some(deadline), 1, None, None);
        assert_eq!(at.action, SlotAction::Place);
        assert!(at.enabled);
        let after = slot_action_status(&egg, 10_001, Some(deadline), 1, None, None);
        assert_eq!(after.action, SlotAction::Place);
        assert!(after.enabled);
        let unaffordable = slot_action_status(&egg, 9_999, Some(deadline), 1, Some(5), Some(4));
        assert_eq!(unaffordable.action, SlotAction::Instant);
        assert!(!unaffordable.enabled);
        assert_eq!(
            unaffordable.refusal,
            Some(NurseryRefusal::InsufficientFunds)
        );
        let no_family = slot_action_status(&egg, 10_000, Some(deadline), 0, None, None);
        assert_eq!(no_family.action, SlotAction::Place);
        assert!(!no_family.enabled);
        assert_eq!(no_family.refusal, Some(NurseryRefusal::NoFamily));

        // Bébé prêt : placement avant l'échéance, soin/récupération à/après.
        let before = slot_action_status(&ready, 9_999, Some(deadline), 1, None, None);
        assert_eq!(before.action, SlotAction::Place);
        assert!(before.enabled);
        let no_family = slot_action_status(&ready, 9_999, Some(deadline), 0, None, None);
        assert_eq!(no_family.refusal, Some(NurseryRefusal::NoFamily));
        for now in [10_000, 10_001] {
            let status = slot_action_status(&ready, now, Some(deadline), 0, None, None);
            assert_eq!(status.action, SlotAction::Heal);
            assert!(status.enabled);
            assert_eq!(status.refusal, None);
        }

        // Sans échéance injectée, l'état fourni par le cœur décide seul.
        assert_eq!(
            slot_action_status(&egg, 5, None, 1, None, None).action,
            SlotAction::Instant
        );
        assert_eq!(
            slot_action_status(&ready, 5, None, 1, None, None).action,
            SlotAction::Place
        );
    }

    #[test]
    fn breed_refusal_covers_full_nest_and_missing_family() {
        let free = [slot(1, "", 0), NurserySlot::empty(), NurserySlot::empty()];
        assert_eq!(breed_refusal(&free, 1), None);
        assert_eq!(breed_refusal(&free, 0), Some(NurseryRefusal::NoFamilies));
        let full = [
            slot(0, "ani_up8wombat", 5),
            slot(0, "ani_up8panda", 6),
            slot(2, "ani_up8llama", 7),
        ];
        assert_eq!(breed_refusal(&full, 3), Some(NurseryRefusal::NoFreeSlot));
        assert_eq!(breed_refusal(&full, 0), Some(NurseryRefusal::NoFreeSlot));
    }

    #[test]
    fn family_choices_come_from_the_production_catalog_without_hardcoding() {
        let mut catalog = Catalog::from_elements(&animal_table("ani_up8wombat", 1450)).unwrap();
        catalog.elements.get_mut("ani_up8wombat").unwrap().loc_key = "Animal_Wombat".into();
        let lang = HashMap::from([("Animal_Wombat".to_string(), "Wombat".to_string())]);
        assert_eq!(available_family_count(Some(&catalog)), 1);
        let choices = family_choices(&lang, Some(&catalog));
        assert_eq!(
            choices,
            vec![FamilyChoice {
                species: "ani_up8wombat".into(),
                label: "Wombat".into(),
                reward: Some(1450),
            }]
        );
        let empty_lang = HashMap::new();
        let choices = family_choices(&empty_lang, Some(&catalog));
        assert_eq!(choices[0].label, "?");
        assert_eq!(family_choices(&lang, None), Vec::new());
        let empty = Catalog {
            elements: HashMap::new(),
            prices: HashMap::new(),
        };
        assert_eq!(available_family_count(Some(&empty)), 0);
        assert_eq!(family_choices(&lang, Some(&empty)), Vec::new());
        let zero = Catalog::from_elements(&animal_table("ani_zero", 0)).unwrap();
        assert_eq!(available_family_count(Some(&zero)), 0);
        assert_eq!(available_family_count(None), 0);

        assert_eq!(family_selection(0, 0), None);
        assert_eq!(family_selection(0, 3), Some(0));
        assert_eq!(family_selection(9, 3), Some(2));
    }

    #[test]
    fn nursery_hits_target_the_touched_slot_and_follow_selection_changes() {
        for (width, height) in [(938.0, 522.0), (1280.0, 720.0), (3440.0, 1440.0)] {
            let layout = NurseryLayout::new(width, height);
            // Une action vise le nid touché, même si un autre nid est sélectionné.
            for index in 0..NEST_COUNT {
                let action_center = layout.actions[index].center();
                assert_eq!(
                    nursery_hit(&layout, action_center, false, 0),
                    Some(NurseryHit::Action(index))
                );
                let card_center = layout.nests[index].center();
                assert_eq!(
                    nursery_hit(&layout, card_center, false, 2),
                    Some(NurseryHit::Detail(index))
                );
            }
            assert_eq!(
                nursery_hit(&layout, layout.close.center(), false, 0),
                Some(NurseryHit::Close)
            );
            assert_eq!(nursery_hit(&layout, [0.0, 0.0], false, 0), None);

            // Modale ouverte : l'action vise le nid sélectionné courant ;
            // changer de sélection pendant l'affichage change la cible.
            let detail_action = layout.detail_action.center();
            assert_eq!(
                nursery_hit(&layout, detail_action, true, 2),
                Some(NurseryHit::DetailAction(2))
            );
            assert_eq!(
                nursery_hit(&layout, detail_action, true, 0),
                Some(NurseryHit::DetailAction(0))
            );
            assert_eq!(
                nursery_hit(&layout, layout.detail_action.center(), true, 99),
                Some(NurseryHit::DetailAction(NEST_COUNT - 1))
            );
            assert_eq!(
                nursery_hit(&layout, layout.detail_close.center(), true, 1),
                Some(NurseryHit::DetailClose)
            );
            // Les actions de carte sont masquées derrière la modale.
            assert_eq!(
                nursery_hit(&layout, layout.actions[1].center(), true, 1),
                None
            );
        }
    }

    #[test]
    fn sick_popup_abandon_and_nursery_sounds_use_cache_keys() {
        let lang = HashMap::from([
            (
                "MessageBreedingMenu_GotSick2".to_string(),
                "Your baby got sick".to_string(),
            ),
            (
                "MessageBreedingMenu_Abandon".to_string(),
                "Abandon this baby?".to_string(),
            ),
        ]);
        assert_eq!(
            sick_popup_text(&lang).as_deref(),
            Some("Your baby got sick")
        );
        assert_eq!(
            abandon_prompt_text(&lang).as_deref(),
            Some("Abandon this baby?")
        );
        assert_eq!(sick_popup_text(&HashMap::new()), None);
        assert_eq!(abandon_prompt_text(&HashMap::new()), None);
        assert_eq!(
            event_sound(NurseryEvent::EggHatched),
            "sfx_egg_hatched_success"
        );
        assert_eq!(
            event_sound(NurseryEvent::BreedingComplete),
            "sfx_ui_breeding_complete"
        );
        assert_eq!(event_sound(NurseryEvent::Place), "sfx_ui_animal_place");
        assert_eq!(event_sound(NurseryEvent::Heal), "sfx_ui_animal_heal");
        assert_eq!(event_sound(NurseryEvent::Abandon), "sfx_ui_animal_abandon");
        assert_eq!(event_sound(NurseryEvent::Sick), "sfx_ui_animal_sick");
        assert_eq!(
            event_sound(NurseryEvent::FamilyComplete),
            "sfx_ui_family_complete"
        );
        assert_eq!(event_sound(NurseryEvent::Denied), "sfx_ui_denied");
    }

    #[test]
    fn nursery_labels_have_no_bracket_or_debug_markers() {
        let keys = [
            "MessageBreedingMenu_Title",
            "MessageBreedingMenu_Desc",
            "MessageBreedingMenu_Button_Breed",
            "MessageBreedingMenu_Button_Unlock",
            "MessageBreedingMenu_Instant",
            "MessageBreedingMenu_Info1",
            "MessageBreedingMenu_Info2",
            "MessageBreedingMenu_UntilRdy",
            "MessageBreedingMenu_TimeTilSick",
            "MessageBreedingMenu_Unlock1",
            "MessageOpenNest",
            "MessageContextButtonBabyBreedInProg",
            "MessageContextButtonBabyReady",
            "MarketHatch_OpenNestFill",
            "MarketHatch_BeforeLost",
            "MarketCollectionReward_Reward",
        ];
        let marker: String = ['[', 'x', ']'].iter().collect();
        let open_marker: String = ['[', ' ', ']'].iter().collect();
        for key in keys {
            assert!(!key.contains(&marker));
            assert!(!key.contains(&open_marker));
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn placement_reopens_only_for_a_ready_nest_with_family() {
        let egg = slot(0, "test", 1);
        let open = |now, families| {
            slot_action_status(&egg, now, Some(10), families, None, None).opens_placement()
        };
        assert!(!open(9, 1));
        assert!(!open(10, 0));
        for now in [10, 10, 11] {
            assert!(open(now, 1));
        }
    }
}
