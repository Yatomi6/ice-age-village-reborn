//! C6 UI Reborn — VIP, achats IAP, bonus quotidien et événements.
//!
//! Écrans reconstruits avec le kit `ui_reborn` d'après les captures
//! originales #17 (VIP), #18/#19 (IAP pièces/glands) et les gabarits de
//! `docs/design/ui-reborn-ecrans.md` §7. Bonus quotidien et événements ne
//! sont pas capturés : leurs modales réutilisent les gabarits #24/#22
//! (décision de design documentée, à confirmer).
//!
//! Provenance (aucune valeur de gameplay inventée) :
//! - niveaux/paliers VIP : `21_022` (`threshold` = points VIP), clés `.LANG`
//!   `VIP_Level_*` ; avantages `21_023` + descriptions `21_024` + niveaux
//!   `21_025` ; la progression utilise `Game::acorns` (clés `VIP_Level_Progress`
//!   et `VIP_BuyAcornsIncreaseLevel`), compteur exact à confirmer ;
//! - IAP : clés `MessageIAP_*` (`Coin_Pack_*`, `Cash_Pack_*`, `Popup_*`) ;
//!   aucun paiement réel ni crédit de monnaie ; quantités des packs non
//!   décodées (« à confirmer ») ;
//! - bonus quotidien : clés `DailyBonus_*` / `MessageDaily*` ; état
//!   réclamé/non réclamé persisté dans un sidecar local
//!   `IceAgeDailyBonus.reborn.json` (transaction atomique) ; le format
//!   original `IceAgeDailyBonus` (64 octets) reste en lecture seule via
//!   `reborn_formats::daily_bonus` ; récompenses chiffrées non décodées
//!   (jamais inventées, affichage `?`) ;
//! - événements : `21_014` (thèmes), `21_017` (objets), `21_016` (projets) ;
//!   titres/descriptions mappés vers des clés `.LANG` existantes
//!   (`MainLiveOps*`, `MainComm*`, `MainCommunityEvent*`), voir
//!   `research/54-vip-evenements.md`.

use super::ui_reborn::{self, Bounds, ButtonState};
use super::*;
use reborn_core::vip::{
    active_benefits, benefits_for_level, event_description_key, event_items, event_title_key,
    project_groups, tier_name_key, vip_progress, BenefitRow, ClaimOutcome, DailyBonusState,
    IapState, VipProgress, DAILY_CYCLE_DAYS, IAP_ACORN_PACK_KEYS, IAP_COIN_PACK_KEYS,
};
use reborn_formats::daily_bonus::DailyBonusFile;
use reborn_formats::projects::{parse_project_levels, ProjectLevelDef};
use reborn_formats::tables::{parse_currencies, parse_events, CurrencyDef, EventDef};
use reborn_formats::tables_extra::{parse_21_017, Table017Event};
use reborn_formats::vip::{
    parse_labels, parse_vip_benefit_info, parse_vip_benefits, parse_vip_levels, LabelDef,
    VipBenefitDef, VipBenefitInfo, VipLevelDef,
};
use std::collections::HashMap;
use std::path::Path;

/// Hitbox minimale tactile/souris (px de référence 938×522).
pub(super) const MIN_HITBOX: f32 = 44.0;
/// Lignes visibles dans les listes à défilement (molette).
pub(super) const VISIBLE_ROWS: usize = 5;
/// Nom du sidecar local d'état du bonus quotidien (hors dépôt).
pub(super) const DAILY_SIDECAR: &str = "IceAgeDailyBonus.reborn.json";

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

fn relative(parent: Bounds, x: f32, y: f32, w: f32, h: f32) -> Bounds {
    Bounds {
        x: parent.x + parent.w * x,
        y: parent.y + parent.h * y,
        w: parent.w * w,
        h: parent.h * h,
    }
}

fn gold() -> Color {
    rgba(221, 172, 0, 250)
}

fn purple() -> Color {
    rgba(119, 31, 119, 250)
}

fn orange() -> Color {
    rgba(224, 125, 18, 250)
}

fn orange_panel() -> Color {
    rgba(255, 141, 27, 250)
}

fn green() -> Color {
    rgba(87, 184, 0, 250)
}

fn white_card() -> Color {
    rgba(241, 241, 241, 250)
}

fn dark_text() -> Color {
    rgba(28, 110, 156, 255)
}

// =====================================================================
// Données (cache local) et état d'écran
// =====================================================================

/// Tables et clés locales utilisées par C6. Vide sans cache : aucun écran
/// n'affiche d'identifiant brut, les sections restent simplement vides.
#[derive(Default)]
pub(super) struct VipData {
    pub levels: Vec<VipLevelDef>,
    pub benefits: Vec<VipBenefitDef>,
    pub info: Vec<VipBenefitInfo>,
    pub labels: Vec<LabelDef>,
    pub currencies: Vec<CurrencyDef>,
    pub events: Vec<EventDef>,
    pub event_items: Vec<Table017Event>,
    pub projects: Vec<ProjectLevelDef>,
}

impl VipData {
    pub(super) fn load(cache: &Path) -> Self {
        let read = |name: &str| std::fs::read(cache.join("tables").join(name)).ok();
        Self {
            levels: read("21_022.bin")
                .and_then(|d| parse_vip_levels(&d))
                .unwrap_or_default(),
            benefits: read("21_023.bin")
                .and_then(|d| parse_vip_benefits(&d))
                .unwrap_or_default(),
            info: read("21_024.bin")
                .and_then(|d| parse_vip_benefit_info(&d))
                .unwrap_or_default(),
            labels: read("21_025.bin")
                .and_then(|d| parse_labels(&d))
                .unwrap_or_default(),
            currencies: read("21_019.bin")
                .and_then(|d| parse_currencies(&d))
                .unwrap_or_default(),
            events: read("21_014.bin")
                .and_then(|d| parse_events(&d))
                .unwrap_or_default(),
            event_items: read("21_017.bin")
                .and_then(|d| parse_21_017(&d))
                .unwrap_or_default(),
            projects: read("21_016.bin")
                .and_then(|d| parse_project_levels(&d))
                .unwrap_or_default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VipTab {
    Vip,
    Iap,
    Daily,
    Events,
}

impl VipTab {
    pub(super) const ALL: [VipTab; 4] = [VipTab::Vip, VipTab::Iap, VipTab::Daily, VipTab::Events];

    /// Clé `.LANG` du libellé d'onglet.
    pub(super) fn label_key(self) -> &'static str {
        match self {
            VipTab::Vip => "VIP_Title_VIP",
            VipTab::Iap => "IOS_IAPL_RealMoney",
            VipTab::Daily => "DailyBonus_Title",
            VipTab::Events => "OpenGraph_OpenGraph_LiveOpsEvent",
        }
    }
}

pub(super) struct VipScreen {
    pub tab: VipTab,
    pub selected: usize,
    pub scroll: usize,
    detail: Option<usize>,
    pub iap_acorns: bool,
    pub iap_pack: Option<usize>,
    pub iap_state: IapState,
    provider: OfflineProvider,
    pub calendar: Option<reborn_core::collections::EventCalendar>,
    pub daily: DailyBonusState,
    pub daily_claimed_once: bool,
}

impl VipScreen {
    pub(super) fn load(save_path: &Path) -> Self {
        Self {
            tab: VipTab::Vip,
            selected: 0,
            scroll: 0,
            detail: None,
            iap_acorns: false,
            iap_pack: None,
            iap_state: IapState::Idle,
            provider: OfflineProvider::default(),
            calendar: None,
            daily: load_daily_state(save_path),
            daily_claimed_once: false,
        }
    }
}

/// Onglet effectif selon le panneau ouvert : `E` ouvre toujours Événements,
/// `V` affiche l'onglet courant (VIP par défaut).
pub(super) fn effective_tab(panel: Panel, tab: VipTab) -> VipTab {
    match panel {
        Panel::Events => VipTab::Events,
        _ => match tab {
            VipTab::Events => VipTab::Vip,
            other => other,
        },
    }
}

fn sidecar_path(save_path: &Path) -> PathBuf {
    save_path.with_file_name(DAILY_SIDECAR)
}

fn load_daily_state(save_path: &Path) -> DailyBonusState {
    let path = sidecar_path(save_path);
    let Ok(bytes) = std::fs::read(&path) else {
        return DailyBonusState::default();
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return DailyBonusState::default();
    };
    if value.get("version").and_then(|v| v.as_u64()) != Some(1) {
        return DailyBonusState::default();
    }
    let day_u32 = |key: &str| {
        value
            .get(key)
            .and_then(|v| v.as_u64())
            .and_then(|v| u32::try_from(v).ok())
    };
    DailyBonusState {
        next_day: day_u32("next_day").unwrap_or(1),
        last_claim_day: value
            .get("last_claim_day")
            .and_then(|v| v.as_u64())
            .and_then(|v| u32::try_from(v).ok()),
        last_reward_day: day_u32("last_reward_day"),
    }
    .normalized()
}

// Prévisualiser sur une copie via le cœur, y compris après un jour manqué.
fn proposed_claim(state: &DailyBonusState, now: u64) -> Option<(DailyBonusState, u32)> {
    if state
        .last_claim_day
        .is_some_and(|last| last >= reborn_core::vip::day_index(now))
    {
        return None;
    }
    let mut next = state.clone();
    match next.claim(now) {
        ClaimOutcome::Claimed { day } => Some((next, day)),
        _ => None,
    }
}
fn save_claim(
    state: &mut DailyBonusState,
    now: u64,
    persist: impl FnOnce(&DailyBonusState) -> Result<(), String>,
) -> Result<Option<u32>, String> {
    let Some((next, day)) = proposed_claim(state, now) else {
        return Ok(None);
    };
    persist(&next)?;
    *state = next;
    Ok(Some(day))
}

// Seules des échéances fournies par le modèle peuvent alimenter le décompte.
pub(super) fn remaining_ms(end: Option<u64>, now: u64) -> Option<u64> {
    end.map(|e| e.saturating_sub(now))
}

fn persist_daily_state(
    state: &DailyBonusState,
    save_path: &Path,
    save_tx: &transaction::Session,
) -> Result<(), String> {
    let path = sidecar_path(save_path);
    let body = serde_json::json!({
        "version": 1,
        "next_day": state.next_day,
        "last_claim_day": state.last_claim_day,
        "last_reward_day": state.last_reward_day,
    });
    let bytes = serde_json::to_vec(&body).map_err(|e| e.to_string())?;
    let mut batch = transaction::Batch::default();
    batch.stage(&path, &bytes).map_err(|e| e.to_string())?;
    batch.commit(save_tx).map_err(|e| e.to_string())
}

/// Lecture seule du fichier original `IceAgeDailyBonus` s'il existe (64
/// octets observés). Les récompenses ne sont pas affichées : leur jour
/// n'est pas décodé.
#[allow(dead_code)]
pub(super) fn original_daily_bonus(save_path: &Path) -> Option<DailyBonusFile> {
    std::fs::read(save_path.with_file_name("IceAgeDailyBonus"))
        .ok()
        .and_then(|b| DailyBonusFile::decode_encrypted(&b))
}

// =====================================================================
// Localisation (aucun identifiant brut)
// =====================================================================

fn loc(lang: &HashMap<String, String>, key: &str) -> Option<String> {
    ui_reborn::localized(lang, key)
}

fn loc_args(lang: &HashMap<String, String>, key: &str, args: &[String]) -> Option<String> {
    let raw = lang.get(key)?;
    let text = format_lang(raw, lang, args)?;
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Texte localisé d'un avantage VIP (`21_024` -> clé `VIP_Benefit_*`) avec
/// sa valeur absolue (`21_023`). `None` si la clé manque : la ligne est
/// masquée, jamais remplacée par l'identifiant technique.
pub(super) fn benefit_text(lang: &HashMap<String, String>, row: &BenefitRow) -> Option<String> {
    let use_max = row.value <= -100 && row.max_key.is_some();
    let key = if use_max {
        row.max_key.as_deref()?
    } else {
        row.loc_key.as_deref()?
    };
    let raw = lang.get(key)?;
    let args: Vec<String> = if use_max || !raw.contains('%') {
        Vec::new()
    } else {
        vec![row.value.unsigned_abs().to_string()]
    };
    let text = format_lang(raw, lang, &args)?.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Progression VIP et lignes d'avantages affichables pour les points donnés.
pub(super) fn vip_view(
    data: &VipData,
    lang: &HashMap<String, String>,
    points: u32,
) -> (VipProgress, u32, bool, Vec<String>) {
    let progress = vip_progress(&data.levels, points);
    let current = progress.level.unwrap_or(0);
    let (level, preview) = if current >= 1 {
        (current, false)
    } else {
        (
            progress
                .next_level
                .or_else(|| data.levels.iter().map(|l| l.level).filter(|l| *l > 0).min())
                .unwrap_or(0),
            true,
        )
    };
    if tier_name_key(&data.levels, level).is_none() {
        return (progress, level.into(), preview, Vec::new());
    }
    let level_u32 = level as u32;
    let rows = if preview {
        benefits_for_level(&data.benefits, &data.info, &data.labels, level_u32)
    } else {
        active_benefits(&data.benefits, &data.info, &data.labels, level_u32)
    };
    let texts = rows
        .iter()
        .filter_map(|row| benefit_text(lang, row))
        .collect();
    (progress, level_u32, preview, texts)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum EventDisplay {
    Theme {
        title: String,
        description: Option<String>,
        items: usize,
    },
    Project {
        name: String,
        detail: Option<String>,
    },
}

/// Lignes localisées de l'onglet Événements (`21_014`, `21_017`, `21_016`).
/// Un thème inconnu ou un élément sans nom localisé est masqué.
pub(super) fn event_rows(
    data: &VipData,
    lang: &HashMap<String, String>,
    catalog: Option<&Catalog>,
) -> Vec<EventDisplay> {
    timed_rows(data, lang, catalog, None)
}

fn timed_rows(
    data: &VipData,
    lang: &HashMap<String, String>,
    catalog: Option<&Catalog>,
    clock: Option<(&reborn_core::collections::EventCalendar, u64)>,
) -> Vec<EventDisplay> {
    let mut rows = Vec::new();
    for theme in &data.events {
        let Some(title_key) = event_title_key(&theme.name) else {
            continue;
        };
        let Some(mut title) = loc(lang, title_key) else {
            continue;
        };
        // Catalogue stable pour la molette, décompte uniquement pendant la fenêtre active.
        if let Some((calendar, now)) = clock {
            if let Some(window) = calendar.window(&theme.name).filter(|w| w.contains(now)) {
                let seconds = remaining_ms(Some(window.end_ms), now)
                    .unwrap_or_default()
                    .div_ceil(1000);
                title = format!(
                    "{:02}:{:02}:{:02}  {title}",
                    seconds / 3600,
                    seconds / 60 % 60,
                    seconds % 60
                );
            }
        }
        let description = event_description_key(&theme.name).and_then(|key| loc(lang, key));
        let items = event_items(&data.event_items, &theme.name)
            .map(|event| event.items.len())
            .unwrap_or(0);
        rows.push(EventDisplay::Theme {
            title,
            description,
            items,
        });
    }
    let coins_key = "MessageIAP_Num_Coins";
    for group in project_groups(&data.projects) {
        let Some(catalog) = catalog else {
            continue;
        };
        let Some(name) = super::element_name(lang, catalog, &group.entity) else {
            continue;
        };
        let detail = group
            .levels
            .first()
            .and_then(|level| loc_args(lang, coins_key, &[scene_ui::counter(level.price)]));
        rows.push(EventDisplay::Project { name, detail });
    }
    rows
}

// Adaptateur local sans portefeuille. Une demande a un seul résultat terminal.
#[derive(Default)]
struct OfflineProvider {
    serial: u64,
    pending: Option<u64>,
    restoring: bool,
}
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Request {
    Offer {
        acorns: bool,
        index: usize,
        price: Option<u64>,
    },
    Restore,
}
#[allow(dead_code)]
#[derive(Clone, Copy)]
enum Reply {
    Confirmed,
    Restored,
    Denied,
    Cancelled,
    Unavailable,
}
#[allow(dead_code)]
impl OfflineProvider {
    fn start(&mut self, request: Request) -> Result<u64, IapState> {
        if self.pending.is_some() {
            return Err(IapState::Buying);
        }
        if let Request::Offer {
            acorns,
            index,
            price,
        } = request
        {
            if price.is_none() || iap_pack_keys(acorns).get(index).is_none() {
                return Err(IapState::ConnectionFailed);
            }
        }
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or(IapState::ConnectionFailed)?;
        self.pending = Some(self.serial);
        self.restoring = matches!(request, Request::Restore);
        Ok(self.serial)
    }
    fn finish(&mut self, id: u64, reply: Reply) -> Option<IapState> {
        if self.pending != Some(id) {
            return None;
        }
        let state = match reply {
            Reply::Confirmed if !self.restoring => IapState::Complete,
            Reply::Restored if self.restoring => IapState::Complete,
            Reply::Cancelled | Reply::Denied => IapState::Cancelled,
            Reply::Unavailable => IapState::ConnectionFailed,
            _ => return None,
        };
        self.pending = None;
        Some(state)
    }
}
fn iap_pack_keys(acorns: bool) -> &'static [&'static str; 6] {
    if acorns {
        &IAP_ACORN_PACK_KEYS
    } else {
        &IAP_COIN_PACK_KEYS
    }
}

fn iap_pack_label(lang: &HashMap<String, String>, acorns: bool, index: usize) -> Option<String> {
    let key = iap_pack_keys(acorns).get(index)?;
    loc(lang, key)
}

pub(super) fn daily_day_key(day: u32) -> String {
    format!("DailyBonus_Day{}", day.clamp(1, DAILY_CYCLE_DAYS))
}

// =====================================================================
// Disposition (canvas logique 938×522, hitboxes >= 44 px)
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct VipLayout {
    pub panel: Bounds,
    pub close: Bounds,
    pub tabs: [Bounds; 4],
    pub body: Bounds,
}

impl VipLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let panel = Bounds::percent(width, height, [5.5, 3.0, 89.0, 89.0]);
        let close = Bounds {
            x: panel.x + panel.w - MIN_HITBOX - 6.0,
            y: panel.y + 6.0,
            w: MIN_HITBOX,
            h: MIN_HITBOX,
        };
        let gap = 6.0;
        let start = panel.x + 10.0;
        let total = (close.x - 8.0) - start;
        let tab_w = ((total - gap * 3.0) / 4.0).max(MIN_HITBOX);
        let tabs = std::array::from_fn(|index| Bounds {
            x: start + index as f32 * (tab_w + gap),
            y: panel.y + 6.0,
            w: tab_w,
            h: MIN_HITBOX,
        });
        let body = Bounds {
            x: panel.x + 14.0,
            y: panel.y + 58.0,
            w: panel.w - 28.0,
            h: panel.h - 70.0,
        };
        Self {
            panel,
            close,
            tabs,
            body,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct IapLayout {
    pub subtabs: [Bounds; 2],
    pub header: Bounds,
    pub cards: [Bounds; 6],
    pub modal: Bounds,
    pub modal_title: Bounds,
    pub modal_states: [Bounds; 4],
    pub modal_close: Bounds,
}

impl IapLayout {
    pub(super) fn from_body(body: Bounds) -> Self {
        let gap = 6.0;
        let sub_w = (body.w - gap) / 2.0;
        let subtabs = std::array::from_fn(|index| Bounds {
            x: body.x + index as f32 * (sub_w + gap),
            y: body.y,
            w: sub_w,
            h: MIN_HITBOX,
        });
        let header = Bounds {
            x: body.x + 4.0,
            y: body.y + MIN_HITBOX + 4.0,
            w: body.w - 8.0,
            h: 24.0,
        };
        let grid = Bounds {
            x: body.x,
            y: header.y + header.h + 4.0,
            w: body.w,
            h: (body.y + body.h) - (header.y + header.h + 4.0),
        };
        let cell_w = (grid.w - gap) / 2.0;
        let cell_h = ((grid.h - gap * 2.0) / 3.0).max(MIN_HITBOX);
        let cards = std::array::from_fn(|index| {
            let col = index % 2;
            let row = index / 2;
            Bounds {
                x: grid.x + col as f32 * (cell_w + gap),
                y: grid.y + row as f32 * (cell_h + gap),
                w: cell_w,
                h: cell_h,
            }
        });
        let modal = relative(body, 0.12, 0.10, 0.76, 0.80);
        let modal_title = relative(modal, 0.06, 0.04, 0.80, 0.14);
        let modal_close = Bounds {
            x: modal.x + modal.w - MIN_HITBOX - 4.0,
            y: modal.y + 4.0,
            w: MIN_HITBOX,
            h: MIN_HITBOX,
        };
        let states_top = modal_title.y + modal_title.h + 6.0;
        let state_gap = 4.0;
        let available = (modal.y + modal.h - 12.0) - states_top;
        let state_h = ((available - state_gap * 3.0) / 4.0).max(MIN_HITBOX);
        let modal_states = std::array::from_fn(|index| Bounds {
            x: modal.x + 14.0,
            y: states_top + index as f32 * (state_h + state_gap),
            w: modal.w - 28.0,
            h: state_h,
        });
        Self {
            subtabs,
            header,
            cards,
            modal,
            modal_title,
            modal_states,
            modal_close,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DailyLayout {
    pub title: Bounds,
    pub hint: Bounds,
    pub day: Bounds,
    pub reward: Bounds,
    pub state: Bounds,
    pub action: Bounds,
    pub restore: Bounds,
}

impl DailyLayout {
    pub(super) fn from_body(body: Bounds) -> Self {
        let title = relative(body, 0.04, 0.02, 0.92, 0.14);
        let hint = relative(body, 0.04, 0.16, 0.92, 0.12);
        let day = relative(body, 0.04, 0.30, 0.92, 0.12);
        let reward = relative(body, 0.04, 0.42, 0.92, 0.10);
        let state = relative(body, 0.04, 0.52, 0.92, 0.10);
        let action = relative(body, 0.28, 0.66, 0.44, 0.14);
        let restore = relative(body, 0.04, 0.82, 0.92, 0.16);
        Self {
            title,
            hint,
            day,
            reward,
            state,
            action,
            restore,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ListLayout {
    pub header: Bounds,
    pub rows: Bounds,
}

impl ListLayout {
    pub(super) fn from_body(body: Bounds) -> Self {
        let header = Bounds {
            x: body.x + 4.0,
            y: body.y,
            w: body.w - 8.0,
            h: 54.0,
        };
        let rows = Bounds {
            x: body.x,
            y: header.y + header.h + 4.0,
            w: body.w,
            h: (body.y + body.h) - (header.y + header.h + 4.0),
        };
        Self { header, rows }
    }
}

pub(super) fn list_row_bounds(rows: Bounds, slot: usize, row_height: f32) -> Bounds {
    Bounds {
        x: rows.x,
        y: rows.y + slot as f32 * (row_height + 4.0),
        w: rows.w,
        h: row_height.max(MIN_HITBOX),
    }
}

// =====================================================================
// Interaction
// =====================================================================

fn highest(progress: &VipProgress) -> bool {
    progress.level.is_some_and(|level| level > 0)
        && progress.next_level.is_none()
        && progress
            .level_key
            .as_deref()
            .is_some_and(|k| k.starts_with("VIP_Level_"))
}
impl VipScreen {
    pub(super) fn benefit_action(&mut self, selection: Selection) -> bool {
        match selection {
            Selection::Row(i) => {
                self.selected = i;
                self.detail = Some(0);
            }
            Selection::Info(start) if self.detail.is_some() => self.detail = Some(start),
            Selection::Close | Selection::DetailClose if self.detail.is_some() => {
                self.detail = None
            }
            _ => return false,
        }
        true
    }
}

/// Molette sur les listes (avantages VIP, événements). Sans effet hors liste.
pub(super) fn on_wheel(
    screen: &mut VipScreen,
    panel: Panel,
    data: &VipData,
    lang: &HashMap<String, String>,
    catalog: Option<&Catalog>,
    sess: &Session,
    wheel: f32,
) {
    if wheel == 0.0 {
        return;
    }
    let tab = effective_tab(panel, screen.tab);
    if tab == VipTab::Vip && screen.detail.is_some() {
        return;
    }
    let delta: isize = if wheel > 0.0 { -1 } else { 1 };
    let count = match tab {
        VipTab::Vip => {
            let points = sess.simulation().game().acorns.min(u32::MAX as u64) as u32;
            vip_view(data, lang, points).3.len()
        }
        VipTab::Events => event_rows(data, lang, catalog).len(),
        VipTab::Iap | VipTab::Daily => 0,
    };
    if count == 0 {
        screen.scroll = 0;
        return;
    }
    screen.scroll = scroll_by(screen.scroll, delta, count);
}

/// Défilement borné des listes : repart de la position réellement affichée
/// (`min(max_start)`) pour qu'une liste raccourcie ne bloque pas la molette.
pub(super) fn scroll_by(scroll: usize, delta: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let max_start = count.saturating_sub(VISIBLE_ROWS);
    let start = scroll.min(max_start) as isize;
    (start + delta).clamp(0, max_start as isize) as usize
}

/// Clic sur un élément de l'écran VIP/Événements. Aucune monnaie n'est
/// créditée : l'IAP ne fait que changer l'état affiché, le bonus quotidien
/// ne persiste que l'état réclamé, les onglets basculent l'écran.
#[allow(clippy::too_many_arguments)]
pub(super) fn on_click(
    screen: &mut VipScreen,
    data: &VipData,
    lang: &HashMap<String, String>,
    catalog: Option<&Catalog>,
    save_path: &Path,
    save_tx: &transaction::Session,
    panel: Panel,
    selection: Selection,
    panel_state: &mut Option<Panel>,
    panel_fade: &mut Fade,
    now_ms: u64,
) {
    let _ = (data, catalog);
    let tab = effective_tab(panel, screen.tab);
    if tab == VipTab::Vip && screen.benefit_action(selection) {
        return;
    }
    match selection {
        Selection::Close => {
            screen.iap_pack = None;
            screen.iap_state = IapState::Idle;
            close_panel(panel_state, panel_fade, &mut None, "sfx_ui_back");
        }
        Selection::Category(index) => {
            if let Some(next) = VipTab::ALL.get(index).copied() {
                screen.detail = None;
                screen.tab = next;
                screen.selected = 0;
                screen.scroll = 0;
                screen.iap_pack = None;
                screen.iap_state = IapState::Idle;
                *panel_state = Some(match next {
                    VipTab::Events => Panel::Events,
                    _ => Panel::Vip,
                });
            }
        }
        Selection::Row(index) => {
            if matches!(tab, VipTab::Vip | VipTab::Events) {
                screen.selected = index;
            }
        }
        Selection::InventoryTab if tab == VipTab::Iap => {
            screen.iap_acorns = false;
            screen.iap_pack = None;
            screen.iap_state = IapState::Idle;
        }
        Selection::CollectionsTab if tab == VipTab::Iap => {
            screen.iap_acorns = true;
            screen.iap_pack = None;
            screen.iap_state = IapState::Idle;
        }
        Selection::Info(index) if tab == VipTab::Iap => {
            if iap_pack_label(lang, screen.iap_acorns, index).is_some() {
                screen.iap_pack = Some(index);
                // Aucun prix vérifié dans le catalogue local.
                screen.iap_state = match screen.provider.start(Request::Offer {
                    acorns: screen.iap_acorns,
                    index,
                    price: None,
                }) {
                    Ok(_) => IapState::Buying,
                    Err(state) => state,
                };
            }
        }
        Selection::DetailClose if tab == VipTab::Iap => {
            screen.iap_pack = None;
            screen.iap_state = IapState::Idle;
        }
        Selection::Confirm if tab == VipTab::Daily => {
            match save_claim(&mut screen.daily, now_ms, |next| {
                persist_daily_state(next, save_path, save_tx)
            }) {
                Ok(Some(day)) => {
                    screen.daily_claimed_once = true;
                    event!(3, "daily bonus claimed day {day} (sidecar saved)");
                }
                Ok(None) => {}
                Err(e) => {
                    event!(1, "daily bonus save error: {e}");
                }
            }
        }
        _ => {}
    }
}

// =====================================================================
// Dessin
// =====================================================================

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
    if text.is_empty() || bounds.w <= 0.0 || bounds.h <= 0.0 {
        return;
    }
    let available = (bounds.w - 4.0).max(1.0);
    let scale = hud_label_scale(ui.font.line_width(text), available, preferred).max(0.05);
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

fn draw_panel(ui: &Ui<'_, '_>, bounds: Bounds, fill: Color, border: Color) {
    ui.rectangle(bounds.rect(), fill);
    ui.outline(bounds.rect(), 2.0, border);
}

fn draw_focus(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    draw_rectangle_lines(
        pixel.x - 2.0,
        pixel.y - 2.0,
        pixel.w + 4.0,
        pixel.h + 4.0,
        2.5,
        with_alpha(gold(), fx.alpha),
    );
}

fn draw_button(
    ui: &Ui<'_, '_>,
    bounds: Bounds,
    label: Option<&str>,
    primary: bool,
    focused: bool,
    fx: Effect,
) {
    let a = fx.alpha;
    let state = hovered_state(ui, bounds);
    let base = if primary {
        if state.pressed {
            rgba(54, 134, 0, 255)
        } else if state.hovered {
            rgba(103, 202, 30, 255)
        } else {
            green()
        }
    } else if state.pressed {
        rgba(170, 92, 10, 255)
    } else if state.hovered {
        rgba(240, 148, 40, 255)
    } else {
        orange()
    };
    ui.rectangle(bounds.rect(), with_alpha(base, a));
    ui.outline(bounds.rect(), 1.5, with_alpha(WHITE, a * 0.9));
    if let Some(label) = label {
        text_in(
            ui,
            bounds,
            label,
            0.55,
            with_alpha(WHITE, a),
            Align::Center,
            fx,
        );
    }
    if focused {
        draw_focus(ui, bounds, fx);
    }
}

fn draw_close(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let a = fx.alpha;
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let radius = pixel.w.min(pixel.h) * 0.46;
    draw_circle(cx, cy, radius, with_alpha(WHITE, a));
    draw_circle(cx, cy, radius * 0.78, with_alpha(rgba(210, 40, 40, 255), a));
    draw_circle_lines(cx, cy, radius * 0.78, 2.0, with_alpha(WHITE, a));
    let d = radius * 0.3;
    let white = with_alpha(WHITE, a);
    draw_line(cx - d, cy - d, cx + d, cy + d, 3.0, white);
    draw_line(cx + d, cy - d, cx - d, cy + d, 3.0, white);
}

fn draw_check(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let green = with_alpha(rgba(87, 184, 0, 255), fx.alpha);
    let x0 = pixel.x + pixel.w * 0.12;
    let x1 = pixel.x + pixel.w * 0.4;
    let x2 = pixel.x + pixel.w * 0.88;
    let y0 = pixel.y + pixel.h * 0.52;
    let y1 = pixel.y + pixel.h * 0.84;
    let y2 = pixel.y + pixel.h * 0.18;
    let thickness = (pixel.w.min(pixel.h) * 0.14).max(2.0);
    draw_line(x0, y0, x1, y1, thickness, green);
    draw_line(x1, y1, x2, y2, thickness, green);
}

#[allow(clippy::too_many_arguments)]
fn row_card(
    ui: &Ui<'_, '_>,
    hits: &mut Rows,
    bounds: Bounds,
    selected: bool,
    hovered: bool,
    focused: bool,
    fx: Effect,
    fill: Color,
    selection: Selection,
) {
    let a = fx.alpha;
    let state = hovered_state(ui, bounds);
    let base = if state.pressed {
        with_alpha(rgba(220, 220, 220, 250), a)
    } else if state.hovered || hovered {
        with_alpha(rgba(252, 252, 252, 250), a)
    } else {
        with_alpha(fill, a)
    };
    ui.rectangle(bounds.rect(), base);
    ui.outline(
        bounds.rect(),
        if selected { 2.5 } else { 1.5 },
        if selected {
            with_alpha(gold(), a)
        } else {
            with_alpha(rgba(14, 18, 18, 80), a)
        },
    );
    if focused && selected {
        draw_focus(ui, bounds, fx);
    }
    hits.add(bounds.rect(), selection);
}

#[allow(clippy::too_many_arguments)]
fn draw_tabs(
    ui: &Ui<'_, '_>,
    hits: &mut Rows,
    layout: &VipLayout,
    tab: VipTab,
    keyboard_focus: bool,
    fx: Effect,
) {
    let a = fx.alpha;
    for (index, entry) in VipTab::ALL.iter().enumerate() {
        let bounds = layout.tabs[index];
        let active = *entry == tab;
        let state = hovered_state(ui, bounds);
        let base = if active {
            if state.hovered {
                rgba(255, 170, 70, 250)
            } else {
                orange_panel()
            }
        } else if state.pressed {
            rgba(20, 110, 155, 250)
        } else if state.hovered {
            rgba(60, 180, 235, 250)
        } else {
            rgba(35, 150, 200, 250)
        };
        ui.rectangle(bounds.rect(), with_alpha(base, a));
        ui.outline(bounds.rect(), 1.5, with_alpha(WHITE, a * 0.85));
        if let Some(label) = loc(ui.lang, entry.label_key()) {
            text_in(
                ui,
                bounds,
                &label,
                0.42,
                with_alpha(WHITE, a),
                Align::Center,
                fx,
            );
        }
        if keyboard_focus && active {
            draw_focus(ui, bounds, fx);
        }
        hits.add(bounds.rect(), Selection::Category(index));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_vip_tab(
    ui: &Ui<'_, '_>,
    hits: &mut Rows,
    data: &VipData,
    screen: &VipScreen,
    points: u32,
    layout: &VipLayout,
    keyboard_focus: bool,
    fx: Effect,
) {
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let list = ListLayout::from_body(layout.body);
    let (progress, _level, preview, texts) = vip_view(data, ui.lang, points);

    // Bandeau de niveau : « Member Level: <palier> » + progression.
    let fill = with_alpha(purple(), a * 0.92);
    draw_panel(ui, list.header, fill, with_alpha(gold(), a));
    let tier = progress
        .level
        .filter(|level| *level >= 1)
        .and_then(|level| tier_name_key(&data.levels, level))
        .and_then(|key| loc(ui.lang, key));
    let next_tier = progress
        .next_level
        .and_then(|level| tier_name_key(&data.levels, level))
        .and_then(|key| loc(ui.lang, key));
    let title_line = if let Some(tier) = tier.as_deref() {
        let label = loc(ui.lang, "VIP_MemberLevel").unwrap_or_default();
        format!("{label} {tier}").trim().to_string()
    } else {
        loc(ui.lang, "VIP_StartVIPMembership")
            .or_else(|| loc(ui.lang, "VIP_Title_VIP"))
            .unwrap_or_default()
    };
    let title_bounds = relative(list.header, 0.04, 0.04, 0.92, 0.42);
    text_in(
        ui,
        title_bounds,
        &title_line,
        0.46,
        white,
        Align::Center,
        fx,
    );

    // Ligne de progression (« %d/%d Acorns towards %s ») et jauge.
    let mut has_progress = false;
    if let (Some(next), Some(next_tier)) = (progress.next_threshold, next_tier.as_deref()) {
        if let Some(progress_line) = loc_args(
            ui.lang,
            "VIP_Level_Progress",
            &[points.to_string(), next.to_string(), next_tier.to_string()],
        ) {
            has_progress = true;
            let progress_bounds = relative(list.header, 0.04, 0.48, 0.92, 0.22);
            text_in(
                ui,
                progress_bounds,
                &progress_line,
                0.36,
                white,
                Align::Center,
                fx,
            );
            let bar = relative(list.header, 0.06, 0.76, 0.88, 0.14);
            ui.rectangle(bar.rect(), with_alpha(rgba(40, 16, 40, 200), a));
            let cur = progress.current_threshold.unwrap_or(0);
            let span = next.saturating_sub(cur).max(1);
            let fraction = points.saturating_sub(cur) as f32 / span as f32;
            let filled = Bounds {
                w: bar.w * fraction.clamp(0.0, 1.0),
                ..bar
            };
            ui.rectangle(filled.rect(), with_alpha(gold(), a));
        }
    }
    if !has_progress {
        if let Some(line) = loc(ui.lang, "VIP_HighestLevel").filter(|_| highest(&progress)) {
            let hint = relative(list.header, 0.04, 0.50, 0.92, 0.30);
            text_in(ui, hint, &line, 0.36, white, Align::Center, fx);
        }
    }
    if preview && !has_progress && next_tier.is_some() {
        if let Some(hint) = loc_args(
            ui.lang,
            "VIP_ReachVIPToUnlock",
            &[next_tier.clone().unwrap_or_default()],
        )
        .or_else(|| loc(ui.lang, "VIP_BuyAcornsIncreaseLevel"))
        {
            let bounds = relative(list.header, 0.04, 0.74, 0.92, 0.22);
            text_in(
                ui,
                bounds,
                &hint,
                0.32,
                with_alpha(rgba(255, 240, 200, 255), a),
                Align::Center,
                fx,
            );
        }
    }

    // Liste d'avantages (défilement molette, sélection clavier/souris).
    if let Some(offset) = screen.detail {
        if let Some(text) = texts.get(screen.selected) {
            let lines =
                ui_reborn::wrap_label(text, list.rows.w - 16., 0.42, &|s| ui.font.line_width(s));
            let start = if offset < lines.len() { offset } else { 0 };
            let h = list.rows.h / VISIBLE_ROWS as f32;
            for (slot, line) in lines.iter().skip(start).take(VISIBLE_ROWS).enumerate() {
                let row = Bounds {
                    y: list.rows.y + slot as f32 * h,
                    h,
                    ..list.rows
                };
                text_in(ui, row, line, 0.42, white, Align::Left, fx);
            }
            let end = start + VISIBLE_ROWS;
            hits.add(
                list.rows.rect(),
                if end < lines.len() {
                    Selection::Info(end)
                } else {
                    Selection::DetailClose
                },
            );
            return;
        }
    }
    let total = texts.len();
    let max_start = total.saturating_sub(VISIBLE_ROWS);
    let start = screen.scroll.min(max_start);
    let row_h = ((list.rows.h - 4.0 * VISIBLE_ROWS as f32) / VISIBLE_ROWS as f32).max(MIN_HITBOX);
    for (slot, text) in texts.iter().skip(start).take(VISIBLE_ROWS).enumerate() {
        let index = start + slot;
        let bounds = list_row_bounds(list.rows, slot, row_h);
        let selected = index == screen.selected.min(total.saturating_sub(1));
        row_card(
            ui,
            hits,
            bounds,
            selected,
            false,
            keyboard_focus,
            fx,
            white_card(),
            Selection::Row(index),
        );
        text_in(
            ui,
            Bounds {
                x: bounds.x + 8.0,
                y: bounds.y,
                w: bounds.w - 16.0,
                h: bounds.h,
            },
            text,
            0.42,
            with_alpha(dark_text(), a),
            Align::Left,
            fx,
        );
    }
    if total > VISIBLE_ROWS {
        let track = relative(list.rows, 0.985, 0.0, 0.012, 1.0);
        ui.rectangle(track.rect(), with_alpha(rgba(14, 18, 18, 120), a));
        let thumb_h = (track.h * VISIBLE_ROWS as f32 / total as f32).max(4.0);
        let travel = (track.h - thumb_h).max(0.0);
        let fraction = start as f32 / max_start.max(1) as f32;
        ui.rectangle(
            Bounds {
                y: track.y + travel * fraction,
                h: thumb_h,
                ..track
            }
            .rect(),
            with_alpha(gold(), a),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_iap_tab(
    ui: &Ui<'_, '_>,
    hits: &mut Rows,
    screen: &VipScreen,
    layout: &VipLayout,
    keyboard_focus: bool,
    fx: Effect,
) {
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let iap = IapLayout::from_body(layout.body);
    let modal = screen.iap_state != IapState::Idle && screen.iap_pack.is_some();

    // Sous-onglets pièces / glands.
    for (index, (label_key, acorns)) in [
        ("MessageIAP_Main_Button_GoToCoin", false),
        ("MessageIAP_Main_Button_GoToCash", true),
    ]
    .into_iter()
    .enumerate()
    {
        let bounds = iap.subtabs[index];
        let active = screen.iap_acorns == acorns;
        let state = hovered_state(ui, bounds);
        if !modal {
            if index == 0 {
                hits.add(bounds.rect(), Selection::InventoryTab);
            } else {
                hits.add(bounds.rect(), Selection::CollectionsTab);
            }
        }
        let base = if active {
            if state.hovered {
                rgba(255, 170, 70, 250)
            } else {
                orange_panel()
            }
        } else if state.pressed {
            rgba(20, 110, 155, 250)
        } else if state.hovered {
            rgba(60, 180, 235, 250)
        } else {
            rgba(35, 150, 200, 250)
        };
        ui.rectangle(bounds.rect(), with_alpha(base, a));
        ui.outline(bounds.rect(), 1.5, with_alpha(WHITE, a * 0.85));
        if let Some(label) = loc(ui.lang, label_key) {
            text_in(ui, bounds, &label, 0.44, white, Align::Center, fx);
        }
        if keyboard_focus && active {
            draw_focus(ui, bounds, fx);
        }
    }

    let header_label = if screen.iap_acorns {
        "MessageIAP_Main_WhichCash"
    } else {
        "MessageIAP_Main_WhichCoin"
    };
    if let Some(text) = loc(ui.lang, header_label) {
        text_in(
            ui,
            relative(iap.header, 0., 0., 0.6, 1.),
            &text,
            0.44,
            white,
            Align::Left,
            fx,
        );
    }
    if let Some(real) = IapState::ConnectionFailed
        .message_key()
        .and_then(|k| loc(ui.lang, k))
    {
        let right = Bounds {
            x: iap.header.x + iap.header.w * 0.62,
            y: iap.header.y,
            w: iap.header.w * 0.38,
            h: iap.header.h,
        };
        text_in(
            ui,
            right,
            &real,
            0.3,
            with_alpha(gold(), a),
            Align::Right,
            fx,
        );
    }

    // Grille 2×3 de packs (noms localisés `MessageIAP_*_Pack_N`).
    let mut slot = 0usize;
    let mut inactive = Rows::new(false);
    for pack in 0..6usize {
        let Some(label) = iap_pack_label(ui.lang, screen.iap_acorns, pack) else {
            continue;
        };
        let bounds = iap.cards[slot];
        slot += 1;
        let selected = screen.iap_pack == Some(pack);
        row_card(
            ui,
            if modal { &mut inactive } else { hits },
            bounds,
            selected,
            false,
            keyboard_focus,
            fx,
            white_card(),
            Selection::Info(pack),
        );
        text_in(
            ui,
            Bounds {
                x: bounds.x + 8.0,
                y: bounds.y,
                w: bounds.w - 16.0,
                h: bounds.h,
            },
            &label,
            0.46,
            with_alpha(dark_text(), a),
            Align::Center,
            fx,
        );
    }

    if modal {
        let Some(pack) = screen.iap_pack else {
            return;
        };
        let Some(pack_name) = iap_pack_label(ui.lang, screen.iap_acorns, pack) else {
            return;
        };
        // Voile + modale verte (#24). Les états sont des messages localisés :
        // aucun paiement réel, aucun crédit de monnaie.
        ui.rectangle(
            Bounds {
                x: layout.panel.x + 6.0,
                y: layout.panel.y + 6.0,
                w: layout.panel.w - 12.0,
                h: layout.panel.h - 12.0,
            }
            .rect(),
            with_alpha(rgba(14, 18, 18, 130), a),
        );
        draw_panel(ui, iap.modal, with_alpha(green(), a), with_alpha(WHITE, a));
        text_in(
            ui,
            iap.modal_title,
            &pack_name,
            0.5,
            white,
            Align::Center,
            fx,
        );
        if let Some(message) = screen.iap_state.message_key().and_then(|k| loc(ui.lang, k)) {
            text_in(
                ui,
                iap.modal_states[1],
                &message,
                0.38,
                white,
                Align::Center,
                fx,
            );
        }
        hits.add(iap.modal_close.rect(), Selection::DetailClose);
        draw_close(ui, iap.modal_close, fx);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_daily_tab(
    ui: &Ui<'_, '_>,
    hits: &mut Rows,
    screen: &VipScreen,
    layout: &VipLayout,
    keyboard_focus: bool,
    fx: Effect,
    now_ms: u64,
) {
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let daily = DailyLayout::from_body(layout.body);
    draw_panel(
        ui,
        layout.body,
        with_alpha(rgba(41, 172, 255, 240), a),
        with_alpha(WHITE, a * 0.8),
    );
    if let Some(title) = loc(ui.lang, "DailyBonus_Title") {
        text_in(ui, daily.title, &title, 0.9, white, Align::Center, fx);
    }
    if let Some(hint) = loc(ui.lang, "DailyBonus_Hint") {
        text_in(ui, daily.hint, &hint, 0.38, white, Align::Center, fx);
    }
    let proposal = proposed_claim(&screen.daily, now_ms);
    let day = proposal
        .as_ref()
        .map(|p| p.1)
        .unwrap_or_else(|| screen.daily.display_day(now_ms));
    if let Some(day_label) = loc(ui.lang, &daily_day_key(day)) {
        text_in(
            ui,
            daily.day,
            &day_label,
            0.8,
            with_alpha(gold(), a),
            Align::Center,
            fx,
        );
    }
    // Récompense du jour : montant non décodé -> jamais figé, affichage `?`.
    if let Some(reward_label) = loc(ui.lang, "DailyBonus_Reward") {
        let placeholder = loc(ui.lang, "MessageQuestionMark").unwrap_or_else(|| "?".into());
        let amount = loc_args(ui.lang, "DailyBonus_RewardCoins", &[placeholder]);
        let text = match amount {
            Some(amount) => format!("{reward_label} {amount}"),
            None => reward_label,
        };
        text_in(ui, daily.reward, &text, 0.46, white, Align::Center, fx);
    }
    let claimed = screen.daily.claimed_today(now_ms);
    let state_bounds = daily.state;
    if claimed {
        let check = Bounds {
            x: state_bounds.x + state_bounds.w * 0.30,
            y: state_bounds.y + state_bounds.h * 0.15,
            w: (state_bounds.h * 0.7).max(MIN_HITBOX * 0.5),
            h: (state_bounds.h * 0.7).max(MIN_HITBOX * 0.5),
        };
        draw_check(ui, check, fx);
    } else if proposal.is_some() {
        let label = loc(ui.lang, "MainCollectButton");
        draw_button(ui, daily.action, label.as_deref(), true, keyboard_focus, fx);
        hits.add(daily.action.rect(), Selection::Confirm);
    }
    let missed = screen.daily.missed_days(now_ms);
    if missed > 0 {
        if let Some(line) = loc(ui.lang, "MessageDailyBonusRestoreMessage1") {
            text_in(
                ui,
                Bounds {
                    h: daily.restore.h * 0.45,
                    ..daily.restore
                },
                &line,
                0.36,
                with_alpha(rgba(255, 240, 200, 255), a),
                Align::Center,
                fx,
            );
        }
        let restore_day = screen
            .daily
            .last_reward_day
            .unwrap_or(1)
            .clamp(1, DAILY_CYCLE_DAYS);
        if let Some(line) = loc_args(
            ui.lang,
            "MessageDailyBonusRestoreMessage2",
            &[restore_day.to_string()],
        ) {
            text_in(
                ui,
                Bounds {
                    y: daily.restore.y + daily.restore.h * 0.45,
                    h: daily.restore.h * 0.55,
                    ..daily.restore
                },
                &line.replace('\n', " "),
                0.36,
                with_alpha(rgba(255, 240, 200, 255), a),
                Align::Center,
                fx,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_events_tab(
    ui: &Ui<'_, '_>,
    hits: &mut Rows,
    data: &VipData,
    screen: &VipScreen,
    catalog: Option<&Catalog>,
    layout: &VipLayout,
    keyboard_focus: bool,
    now_ms: u64,
    fx: Effect,
) {
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let list = ListLayout::from_body(layout.body);
    if let Some(title) = loc(ui.lang, "OpenGraph_OpenGraph_LiveOpsEvent") {
        text_in(ui, list.header, &title, 0.7, white, Align::Center, fx);
    }
    let rows = timed_rows(
        data,
        ui.lang,
        catalog,
        screen.calendar.as_ref().map(|calendar| (calendar, now_ms)),
    );
    let total = rows.len();
    if total == 0 {
        if let Some(empty) = loc(ui.lang, "MainCommunityEventComeBackSoon") {
            text_in(ui, list.rows, &empty, 0.4, white, Align::Center, fx);
        }
        return;
    }
    let max_start = total.saturating_sub(VISIBLE_ROWS);
    let start = screen.scroll.min(max_start);
    let row_h = ((list.rows.h - 4.0 * VISIBLE_ROWS as f32) / VISIBLE_ROWS as f32).max(MIN_HITBOX);
    for (slot, row) in rows.iter().skip(start).take(VISIBLE_ROWS).enumerate() {
        let index = start + slot;
        let bounds = list_row_bounds(list.rows, slot, row_h);
        let selected = index == screen.selected.min(total.saturating_sub(1));
        row_card(
            ui,
            hits,
            bounds,
            selected,
            false,
            keyboard_focus,
            fx,
            white_card(),
            Selection::Row(index),
        );
        match row {
            EventDisplay::Theme {
                title, description, ..
            } => {
                text_in(
                    ui,
                    Bounds {
                        x: bounds.x + 8.0,
                        y: bounds.y + bounds.h * 0.05,
                        w: bounds.w - 16.0,
                        h: bounds.h * 0.45,
                    },
                    title,
                    0.46,
                    with_alpha(dark_text(), a),
                    Align::Left,
                    fx,
                );
                if let Some(description) = description {
                    text_in(
                        ui,
                        Bounds {
                            x: bounds.x + 8.0,
                            y: bounds.y + bounds.h * 0.50,
                            w: bounds.w - 16.0,
                            h: bounds.h * 0.42,
                        },
                        description,
                        0.3,
                        with_alpha(rgba(60, 80, 100, 255), a),
                        Align::Left,
                        fx,
                    );
                }
            }
            EventDisplay::Project { name, detail } => {
                text_in(
                    ui,
                    Bounds {
                        x: bounds.x + 8.0,
                        y: bounds.y,
                        w: bounds.w * 0.6,
                        h: bounds.h,
                    },
                    name,
                    0.42,
                    with_alpha(dark_text(), a),
                    Align::Left,
                    fx,
                );
                if let Some(detail) = detail {
                    text_in(
                        ui,
                        Bounds {
                            x: bounds.x + bounds.w * 0.58,
                            y: bounds.y,
                            w: bounds.w * 0.4 - 8.0,
                            h: bounds.h,
                        },
                        detail,
                        0.36,
                        with_alpha(rgba(60, 80, 100, 255), a),
                        Align::Right,
                        fx,
                    );
                }
            }
        }
    }
    if total > VISIBLE_ROWS {
        let track = relative(list.rows, 0.985, 0.0, 0.012, 1.0);
        ui.rectangle(track.rect(), with_alpha(rgba(14, 18, 18, 120), a));
        let thumb_h = (track.h * VISIBLE_ROWS as f32 / total as f32).max(4.0);
        let travel = (track.h - thumb_h).max(0.0);
        let fraction = start as f32 / max_start.max(1) as f32;
        ui.rectangle(
            Bounds {
                y: track.y + travel * fraction,
                h: thumb_h,
                ..track
            }
            .rect(),
            with_alpha(gold(), a),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    sess: &Session,
    catalog: Option<&Catalog>,
    data: &VipData,
    screen: &VipScreen,
    panel: Panel,
    keyboard_focus: bool,
    fx: Effect,
    debug: bool,
    now_ms: u64,
) {
    let a = fx.alpha;
    let layout = VipLayout::new(ui.w, ui.h);
    let tab = effective_tab(panel, screen.tab);
    let fill = if tab == VipTab::Vip {
        purple()
    } else {
        orange_panel()
    };
    draw_panel(
        ui,
        layout.panel,
        with_alpha(fill, a * 0.97),
        with_alpha(gold(), a),
    );
    draw_tabs(ui, hits, &layout, tab, keyboard_focus, fx);
    hits.add(layout.close.rect(), Selection::Close);
    draw_close(ui, layout.close, fx);

    match tab {
        VipTab::Vip => {
            let points = sess.simulation().game().acorns.min(u32::MAX as u64) as u32;
            draw_vip_tab(ui, hits, data, screen, points, &layout, keyboard_focus, fx);
        }
        VipTab::Iap => draw_iap_tab(ui, hits, screen, &layout, keyboard_focus, fx),
        VipTab::Daily => draw_daily_tab(ui, hits, screen, &layout, keyboard_focus, fx, now_ms),
        VipTab::Events => draw_events_tab(
            ui,
            hits,
            data,
            screen,
            catalog,
            &layout,
            keyboard_focus,
            now_ms,
            fx,
        ),
    }

    if debug {
        let line = format!(
            "[C6] tab={:?} sel={} scroll={} iap={:?} daily_day={} claimed={} events={} currencies={}",
            tab,
            screen.selected,
            screen.scroll,
            screen.iap_state,
            screen.daily.display_day(now_ms),
            screen.daily.claimed_today(now_ms),
            data.events.len(),
            data.currencies.len()
        );
        text_in(
            ui,
            Bounds {
                x: layout.panel.x + 6.0,
                y: layout.panel.y + layout.panel.h - 24.0,
                w: layout.panel.w - 12.0,
                h: 18.0,
            },
            &line,
            0.3,
            with_alpha(WHITE, a),
            Align::Left,
            fx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lang(keys: &[&str]) -> HashMap<String, String> {
        keys.iter()
            .map(|key| ((*key).to_string(), format!("text-{key}")))
            .collect()
    }

    fn level(level: u16, name: &str, threshold: u32) -> VipLevelDef {
        VipLevelDef {
            level,
            name: name.into(),
            threshold,
            rewards: Vec::new(),
            tail: Vec::new(),
        }
    }

    fn benefit(name: &str, kind: u32, value: i32, loc: &str, vip: &str) -> VipBenefitDef {
        VipBenefitDef {
            name: name.into(),
            kind,
            value,
            loc_key: loc.into(),
            vip_level: vip.into(),
            flag: 0,
        }
    }

    fn info(id: &str, desc: &str, max: &str) -> VipBenefitInfo {
        VipBenefitInfo {
            id: id.into(),
            loc_key: id.into(),
            desc_key: desc.into(),
            desc_max_key: max.into(),
            value: 500,
            category: "UI".into(),
            ui_id: 0,
        }
    }

    fn sample_data() -> VipData {
        let labels = (0..=5)
            .map(|n| LabelDef {
                key: format!("VIP_LEVEL_{n}"),
                group: "VIP".into(),
                value: n.to_string(),
            })
            .collect();
        VipData {
            levels: vec![
                level(0, "NONE", 0),
                level(1, "VIP_Level_Copper", 20),
                level(2, "VIP_Level_Bronze", 260),
            ],
            benefits: vec![
                benefit("coin_quest_2", 12, 4, "Coin_Quest", "VIP_LEVEL_2"),
                benefit("daily", 6, 25, "DailyRewardCoin_Increase", "VIP_LEVEL_1"),
            ],
            info: vec![
                info(
                    "DailyRewardCoin_Increase",
                    "VIP_Benefit_DailyRewardBonus",
                    "",
                ),
                info("Coin_Quest", "VIP_Benefit_MoreQuestCoins", ""),
            ],
            labels,
            events: vec![EventDef {
                name: "XMAS".into(),
                a: 401,
                b: 150,
                c: 900,
            }],
            ..VipData::default()
        }
    }

    #[test]
    fn tier_boundaries() {
        let mut data = sample_data();
        let mut language = lang(&["VIP_Benefit_DailyRewardBonus"]);
        let key = "VIP_Benefit_DailyRewardBonus";
        language.insert(key.into(), "word ".repeat(200));
        let threshold = data.levels[1].threshold;
        let (locked, _, preview, _) = vip_view(&data, &language, threshold - 1);
        assert!(preview && !highest(&locked));
        let (active, level, preview, rows) = vip_view(&data, &language, threshold);
        assert!(!preview && !highest(&active));
        assert_eq!(level, 1);
        assert_eq!(active.current_threshold, Some(threshold));
        assert!(
            ui_reborn::wrap_label(&rows[0], 100., 0.42, &|s| s.len() as f32 * 10.).len()
                > VISIBLE_ROWS
        );
        let max = data.levels[2].threshold;
        assert!(highest(&vip_view(&data, &language, max).0));
        data.levels[2].name.clear();
        let (unknown, _, _, rows) = vip_view(&data, &language, max);
        assert!(rows.is_empty() && !highest(&unknown));
        let (empty, _, _, rows) = vip_view(&VipData::default(), &language, max);
        assert!(rows.is_empty() && !highest(&empty));
    }
    #[test]
    fn detail_return() {
        let mut screen = VipScreen::load(&std::env::temp_dir().join("nonexistent-vip-test/map"));
        screen.scroll = 2;
        assert!(!screen.benefit_action(Selection::Info(3)));
        assert!(screen.benefit_action(Selection::Row(3)));
        assert!(screen.benefit_action(Selection::Info(6)));
        assert!(screen.benefit_action(Selection::Close));
        assert_eq!(
            (screen.selected, screen.scroll, screen.detail),
            (3, 2, None)
        );
        assert!(!screen.benefit_action(Selection::Close));
    }
    #[test]
    fn layout_respects_hitbox_and_stays_inside_panel() {
        for (w, h) in [
            (938., 522.),
            (1168., 730.),
            (1280., 720.),
            (1024., 768.),
            (1920., 800.),
        ] {
            let layout = VipLayout::new(w, h);
            assert!(layout.close.w >= MIN_HITBOX && layout.close.h >= MIN_HITBOX);
            for tab in layout.tabs {
                assert!(tab.h >= MIN_HITBOX);
                assert!(
                    tab.x >= layout.panel.x && tab.x + tab.w <= layout.panel.x + layout.panel.w
                );
            }
            for pair in layout.tabs.windows(2) {
                assert!(pair[0].x + pair[0].w <= pair[1].x);
            }
            assert!(layout.body.y > layout.tabs[0].y + layout.tabs[0].h);
            let rows = ListLayout::from_body(layout.body).rows;
            let first = list_row_bounds(rows, 0, 44.0);
            let second = list_row_bounds(rows, 1, 44.0);
            assert!(first.h >= MIN_HITBOX);
            assert!(first.y + first.h <= second.y);
            let iap = IapLayout::from_body(layout.body);
            for card in iap.cards {
                assert!(card.h >= MIN_HITBOX);
                assert!(card.y + card.h <= layout.body.y + layout.body.h + 0.01);
            }
            for state in iap.modal_states {
                assert!(state.h >= MIN_HITBOX);
                assert!(state.y + state.h <= iap.modal.y + iap.modal.h + 0.01);
            }
            let daily = DailyLayout::from_body(layout.body);
            assert!(daily.action.h >= MIN_HITBOX);
            assert!(daily.action.y + daily.action.h <= layout.body.y + layout.body.h);
        }
    }

    #[test]
    fn wheel_scroll_clamps_from_the_displayed_start() {
        // Liste raccourcie après changement de langue : la position affichée
        // vaut max_start, la première molette remonte donc réellement d'une ligne.
        assert_eq!(scroll_by(7, -1, 7), 1);
        assert_eq!(scroll_by(7, 1, 7), 2);
        assert_eq!(scroll_by(0, -1, 7), 0);
        assert_eq!(scroll_by(2, 1, 7), 2);
        assert_eq!(scroll_by(5, -1, 4), 0);
        assert_eq!(scroll_by(3, 1, 0), 0);
        // Langue longue : les titres restent entiers avant ajustement de police.
        let mut data = sample_data();
        data.events.push(EventDef {
            name: "EASTER".into(),
            a: 404,
            b: 193,
            c: 902,
        });
        let long = "Sonderangebot: Mammutschutzgebühr Übergangsrabatt für alle Bewohner";
        let language = HashMap::from([
            (
                "MainLiveOpsSeasonalChristmasAll_Title".to_string(),
                long.to_string(),
            ),
            (
                "MainLiveOpsSeasonalCurrencyEaster_Title".to_string(),
                "Pâques".to_string(),
            ),
        ]);
        let rows = event_rows(&data, &language, None);
        assert_eq!(rows.len(), 2);
        assert!(matches!(&rows[0], EventDisplay::Theme { title, .. } if title == long));
        assert_eq!(scroll_by(usize::MAX, 1, rows.len()), 0);
    }

    #[test]
    fn daily_reward_is_claimable_once_and_not_lost_on_refusal() {
        use reborn_core::vip::{day_index, MS_PER_DAY as D};
        let day = 10 * D;
        let mut state = DailyBonusState::default();
        // Écriture refusée : l'état reste immuable et la récompense reste offerte.
        assert!(save_claim(&mut state, day, |_| Err("refusé".into())).is_err());
        assert_eq!(state, DailyBonusState::default());
        assert_eq!(proposed_claim(&state, day).map(|p| p.1), Some(1));
        assert_eq!(save_claim(&mut state, day, |_| Ok(())).unwrap(), Some(1));
        // Même jour (y compris au bord de minuit) : aucune seconde présentation.
        assert_eq!(proposed_claim(&state, day), None);
        assert_eq!(proposed_claim(&state, day + D - 1), None);
        assert_eq!(day_index(day + D), 11);
        assert_eq!(proposed_claim(&state, day + D).map(|p| p.1), Some(2));
    }

    #[test]
    fn benefits_are_localized_and_never_show_raw_ids() {
        let data = sample_data();
        let language = lang(&[
            "VIP_Benefit_DailyRewardBonus",
            "VIP_Benefit_MoreQuestCoins",
            "VIP_Benefit_DiscountHabitats",
            "VIP_Benefit_DiscountHabitats_Max",
        ]);
        let (_, _, preview, rows) = vip_view(&data, &language, 30);
        assert!(!preview);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0], "text-VIP_Benefit_DailyRewardBonus");
        let (_, _, preview, rows) = vip_view(&data, &language, 300);
        assert!(!preview);
        assert_eq!(rows.len(), 2);
        for row in &rows {
            assert!(!row.contains("VIP_LEVEL_"));
            assert!(!row.contains("coin_quest"));
            assert!(!row.contains("daily_reward"));
        }
        // Prévisualisation du palier suivant pour un joueur sans VIP.
        let (progress, level, preview, rows) = vip_view(&data, &language, 0);
        assert_eq!(progress.level, Some(0));
        assert_eq!(level, 1);
        assert!(preview);
        assert_eq!(rows, ["text-VIP_Benefit_DailyRewardBonus"]);
        // Clé absente -> ligne masquée, jamais d'identifiant brut.
        let (_, _, _, rows) = vip_view(&data, &HashMap::new(), 300);
        assert!(rows.is_empty());

        let row = BenefitRow {
            family: "Habitat".into(),
            kind: reborn_formats::vip::VipBenefitKind::HabitatCustomizationDiscount,
            value: -100,
            level: 5,
            loc_key: Some("VIP_Benefit_DiscountHabitats".into()),
            max_key: Some("VIP_Benefit_DiscountHabitats_Max".into()),
        };
        assert_eq!(
            benefit_text(&language, &row).as_deref(),
            Some("text-VIP_Benefit_DiscountHabitats_Max")
        );
    }

    #[test]
    fn events_use_localized_titles_and_skip_unknown_themes() {
        let mut data = sample_data();
        data.events.push(EventDef {
            name: "UNKNOWN_THEME".into(),
            a: 0,
            b: 0,
            c: 0,
        });
        data.events.push(EventDef {
            name: "EASTER".into(),
            a: 404,
            b: 193,
            c: 902,
        });
        data.event_items.push(Table017Event {
            event: "EASTER".into(),
            items: vec![],
        });
        data.projects.push(ProjectLevelDef {
            entity: "spe_pp_snowman".into(),
            level: 1,
            requirement: 1,
            price: 950,
            order: 0,
        });
        let language = lang(&[
            "MainLiveOpsSeasonalChristmasAll_Title",
            "MainComm_Event_CollectGenericDesc1",
            "MainLiveOpsSeasonalCurrencyEaster_Title",
            "MessageIAP_Num_Coins",
        ]);
        let rows = event_rows(&data, &language, None);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0],
            EventDisplay::Theme {
                title: "text-MainLiveOpsSeasonalChristmasAll_Title".into(),
                description: Some("text-MainComm_Event_CollectGenericDesc1".into()),
                items: 0,
            }
        );
        assert_eq!(
            rows[1],
            EventDisplay::Theme {
                title: "text-MainLiveOpsSeasonalCurrencyEaster_Title".into(),
                description: Some("text-MainComm_Event_CollectGenericDesc1".into()),
                items: 0,
            }
        );
        use reborn_core::collections::{DateWindow, EventCalendar};
        let bytes = reborn_formats::table_roundtrip::encode_events(&data.events).unwrap();
        let mut calendar = EventCalendar::from_table(&bytes).unwrap();
        for (theme, end_ms) in [("XMAS", 2000), ("EASTER", 3000)] {
            assert!(calendar.set_window(
                theme,
                DateWindow {
                    start_ms: 1000,
                    end_ms
                }
            ));
        }
        let at = |now| timed_rows(&data, &language, None, Some((&calendar, now)));
        assert_eq!(at(999), rows);
        let both = at(1000);
        assert!(matches!(&both[0],EventDisplay::Theme{title,..} if title.starts_with("00:00:01")));
        assert!(matches!(&both[1],EventDisplay::Theme{title,..} if title.starts_with("00:00:02")));
        assert_eq!(at(2000)[0], rows[0]);
        assert_ne!(at(2000)[1], rows[1]);
        assert_eq!(at(3000), rows);
        let empty = event_rows(&data, &HashMap::new(), None);
        assert!(empty.is_empty());
    }

    #[test]
    fn iap_pack_labels_and_daily_keys_are_localized() {
        let language = lang(&[
            "MessageIAP_Coin_Pack_1",
            "MessageIAP_Coin_Pack_3",
            "MessageIAP_Cash_Pack_1",
            "MessageIAP_Cash_Pack_6",
        ]);
        assert_eq!(
            iap_pack_label(&language, false, 0).as_deref(),
            Some("text-MessageIAP_Coin_Pack_1")
        );
        assert_eq!(iap_pack_label(&language, false, 1), None);
        assert_eq!(
            iap_pack_label(&language, false, 2).as_deref(),
            Some("text-MessageIAP_Coin_Pack_3")
        );
        assert_eq!(
            iap_pack_label(&language, true, 5).as_deref(),
            Some("text-MessageIAP_Cash_Pack_6")
        );
        assert_eq!(daily_day_key(1), "DailyBonus_Day1");
        assert_eq!(daily_day_key(9), "DailyBonus_Day5");
    }

    #[test]
    fn effective_tab_follows_panel() {
        assert_eq!(effective_tab(Panel::Events, VipTab::Vip), VipTab::Events);
        assert_eq!(effective_tab(Panel::Vip, VipTab::Events), VipTab::Vip);
        assert_eq!(effective_tab(Panel::Vip, VipTab::Iap), VipTab::Iap);
        assert_eq!(effective_tab(Panel::Vip, VipTab::Daily), VipTab::Daily);
    }

    #[test]
    fn daily_state_roundtrips_through_atomic_sidecar() {
        let dir = std::env::temp_dir().join(format!("reborn-vip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let save_path = dir.join("IceAgeMap");
        std::fs::write(&save_path, b"map").unwrap();
        let session = transaction::Session::open(&save_path).unwrap();
        let mut screen = VipScreen::load(&save_path);
        assert_eq!(screen.daily, DailyBonusState::default());
        let now = 2 * reborn_core::vip::MS_PER_DAY;
        let outcome = screen.daily.claim(now);
        assert_eq!(outcome, ClaimOutcome::Claimed { day: 1 });
        persist_daily_state(&screen.daily, &save_path, &session).unwrap();
        let mut reloaded = VipScreen::load(&save_path);
        assert_eq!(reloaded.daily, screen.daily);
        assert!(reloaded.daily.claimed_today(now));
        assert!(!reloaded
            .daily
            .claimed_today(now + reborn_core::vip::MS_PER_DAY));
        reloaded.daily.claim(now + reborn_core::vip::MS_PER_DAY);
        assert_eq!(reloaded.daily.next_day, 3);
        // Un sidecar invalide retombe sur l'état par défaut (pas de panique).
        std::fs::write(sidecar_path(&save_path), b"not-json").unwrap();
        assert_eq!(
            VipScreen::load(&save_path).daily,
            DailyBonusState::default()
        );
        drop(session);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn midnight_and_rollback() {
    use reborn_core::vip::MS_PER_DAY as D;
    let mut s = DailyBonusState::default();
    assert_eq!(save_claim(&mut s, D - 1, |_| Ok(())).unwrap(), Some(1));
    let old = s.clone();
    assert!(save_claim(&mut s, D, |_| Err("test".into())).is_err());
    assert_eq!(s, old);
    assert_eq!(save_claim(&mut s, D, |_| Ok(())).unwrap(), Some(2));
    let old = s.clone();
    for now in [D, D - 1, D + 1] {
        assert_eq!(save_claim(&mut s, now, |_| panic!()).unwrap(), None);
        assert_eq!(s, old);
    }
    assert_eq!(s.missed_days(3 * D), 1);
    assert_eq!(proposed_claim(&s, 3 * D).unwrap().1, 1);
    assert_eq!(save_claim(&mut s, 3 * D, |_| Ok(())).unwrap(), Some(1));
}
#[test]
fn concurrent_deadlines() {
    assert!(event_rows(&VipData::default(), &HashMap::new(), None).is_empty());
    assert_eq!(remaining_ms(None, 10), None);
    for (now, a, b) in [(9, 1, 3), (10, 0, 2), (11, 0, 1), (13, 0, 0)] {
        assert_eq!(remaining_ms(Some(10), now), Some(a));
        assert_eq!(remaining_ms(Some(12), now), Some(b));
    }
}

#[test]
fn offline_catalog() {
    let mut p = OfflineProvider::default();
    for acorns in [true, false] {
        let offer = |price| Request::Offer {
            acorns,
            index: 0,
            price,
        };
        assert_eq!(p.start(offer(None)), Err(IapState::ConnectionFailed));
        assert_eq!(p.pending, None);
        let id = p.start(offer(Some(5))).unwrap();
        assert_eq!(p.start(Request::Restore), Err(IapState::Buying));
        assert_eq!(p.finish(id + 1, Reply::Confirmed), None);
        assert_eq!(p.finish(id, Reply::Cancelled), Some(IapState::Cancelled));
        let restore = p.start(Request::Restore).unwrap();
        assert_eq!(p.finish(id, Reply::Confirmed), None);
        assert_eq!(p.finish(restore, Reply::Confirmed), None);
        assert_eq!(p.finish(restore, Reply::Restored), Some(IapState::Complete));
        assert_eq!(p.finish(restore, Reply::Restored), None);
        for (reply, state) in [
            (Reply::Denied, IapState::Cancelled),
            (Reply::Unavailable, IapState::ConnectionFailed),
            (Reply::Confirmed, IapState::Complete),
        ] {
            let id = p.start(offer(Some(5))).unwrap();
            assert_eq!(p.finish(id, reply), Some(state));
            assert_eq!(p.finish(id, reply), None);
        }
    }
}
