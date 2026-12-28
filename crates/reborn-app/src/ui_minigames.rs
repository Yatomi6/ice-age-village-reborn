//! C13 UI Reborn — Mini-jeux (Kung Fu Scrat, Sid's Egg Rescue).
//!
//! Écrans reconstruits avec le kit `ui_reborn` d'après les captures
//! originales #27 (menu Kung Fu Scrat / « SLICE PIRANHAS! ») et les notes
//! `docs/design/ui-reborn-ecrans.md` §5. L'écran de résultat n'a pas de
//! capture (R16) : gabarit défini par R14 (modale centrée, PC-20).
//!
//! Provenance (aucune valeur de gameplay inventée) :
//! - déblocages : niveaux `21_018` via `UnlockRules` (confiance élevée,
//!   `research/28-mini-jeux-dino.md` §5.1) ;
//! - score, stats, record : `reborn-core::minigames` (W1, `MiniGameRun`,
//!   `MiniGameProgress`) ;
//! - récompenses : uniquement `RunResult::payout` issu de `RewardScale`
//!   (vide tant qu'aucun barème n'est décodé : C4 `docs/progress/decompilation-recompenses.md`,
//!   PC-20). La valeur masquée est notée `?` par `MessageQuestionMark` ;
//! - coût d'entrée : non décodé (réglages distants `FUN_004929b8`, C4 §2.2) ;
//!   le bouton `Play` reste donc inactif et le coût affiche `?` ;
//! - libellés : clés `.LANG` existantes (`Minigame_KungFuScrat_*`,
//!   `Minigame_SidDiving*`, `Minigame_SidseggRescue`, `MainResume`,
//!   `MainQuit`, `MainHelp_Button_Back`, `MarketItemUnlockLevel`,
//!   `MessageQuestionMark`). Aucun texte de bouton n'est codé en dur et
//!   aucun doublon `[1]`/`[2]` n'est affiché.

use super::ui_reborn::{self, draw_close, draw_panel, Bounds, ButtonState};
use super::*;
use reborn_core::minigames::{
    Currency, MiniGame, MiniGameProgress, MiniGameRun, PlayMode, RewardBundle, RunResult, RunStats,
    UnlockRules,
};

/// Ordre d'affichage des cartes du menu (même ordre que W1).
pub(super) const GAMES: [MiniGame; 2] = [MiniGame::KungFuScrat, MiniGame::SidEggRescue];

/// Valeur non décodée (PC-20) : remplacée par `MessageQuestionMark`.
pub(super) const UNDECODED_VALUE: &str = "?";

/// Aucun coût d'entrée n'est décodé dans l'APK (C4 §2.2, confiance nulle sur
/// les valeurs). Tant que ce drapeau est faux, le bouton `Play` payant reste
/// inactif : seul `Practice` lance une partie (aucune récompense).
pub(super) const ENTRY_COST_DECODED: bool = false;

pub(super) fn practice_card(index: usize, selected: &mut usize) -> Option<MiniGame> {
    let game = *GAMES.get(index)?;
    *selected = index;
    Some(game)
}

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

fn grid_bounds(area: Bounds, columns: usize, rows: usize, gap: f32) -> Vec<Bounds> {
    ui_reborn::grid(area.rect(), columns, rows, gap)
        .into_iter()
        .map(|r| Bounds {
            x: r.x,
            y: r.y,
            w: r.w,
            h: r.h,
        })
        .collect()
}

// =====================================================================
// Données (libellés, déblocages, résultat, HUD)
// =====================================================================

pub(super) fn title_key(game: MiniGame) -> &'static str {
    match game {
        MiniGame::KungFuScrat => "Minigame_KungFuScrat_Tuto_Title",
        MiniGame::SidEggRescue => "Minigame_SidseggRescue",
    }
}

pub(super) fn rule_keys(game: MiniGame) -> [&'static str; 2] {
    match game {
        MiniGame::KungFuScrat => [
            "Minigame_KungFuScrat_Tuto_Content1",
            "Minigame_KungFuScrat_Tuto_Content2",
        ],
        MiniGame::SidEggRescue => [
            "Minigame_SidDivingInstructions1",
            "Minigame_SidDivingInstructions2",
        ],
    }
}

pub(super) fn play_key(game: MiniGame) -> &'static str {
    match game {
        MiniGame::KungFuScrat => "Minigame_KungFuScrat_PlayLabel",
        MiniGame::SidEggRescue => "Minigame_KungFuScrat_Tuto_Play",
    }
}

pub(super) fn practice_key() -> &'static str {
    "Minigame_KungFuScrat_Tuto_Practice"
}

pub(super) fn result_title_key() -> &'static str {
    "Minigame_KungFuScrat_Win_Title"
}

pub(super) fn reward_label_key() -> &'static str {
    "Minigame_KungFuScrat_Win_Subtitle2"
}

pub(super) fn replay_key() -> &'static str {
    "Minigame_KungFuScrat_Lose_Button_Rertry"
}

pub(super) fn back_key() -> &'static str {
    "MainHelp_Button_Back"
}

pub(super) fn close_key() -> &'static str {
    "MainHelp_Button_Back"
}

pub(super) fn pause_text_key() -> &'static str {
    "Minigame_KungFuScrat_Pause"
}

pub(super) fn pause_title_key() -> &'static str {
    "MainResume"
}

pub(super) fn resume_key() -> &'static str {
    "MainResume"
}

pub(super) fn quit_key() -> &'static str {
    "MainQuit"
}

pub(super) fn hud_score_key() -> &'static str {
    "Minigame_KungFuScrat_HUD_Score"
}

pub(super) fn hud_hit_key() -> &'static str {
    "Minigame_KungFuScrat_HUD_Hit"
}

pub(super) fn hud_miss_key() -> &'static str {
    "Minigame_KungFuScrat_HUD_Miss"
}

pub(super) fn hud_combo_key() -> &'static str {
    "Minigame_KungFuScrat_HUD_Combo"
}

pub(super) fn record_key() -> &'static str {
    "Minigame_Minigame_KungFuScrat_HighScoreText"
}

pub(super) fn new_record_key() -> &'static str {
    "Minigame_SidDiving_NewRecord"
}

/// Niveau de déblocage lu dans `21_018` (`UnlockRules`), `None` si la table
/// locale manque.
pub(super) fn unlock_level(rules: Option<&UnlockRules>, game: MiniGame) -> Option<u32> {
    let rules = rules?;
    Some(match game {
        MiniGame::KungFuScrat => rules.kung_fu_scrat.value,
        MiniGame::SidEggRescue => rules.sid_egg_rescue.value,
    })
}

pub(super) fn is_unlocked(rules: Option<&UnlockRules>, game: MiniGame, level: u32) -> bool {
    rules.is_some_and(|rules| rules.is_mini_game_unlocked(game, level))
}

/// Badge de déblocage `MarketItemUnlockLevel` (« Level %i »).
pub(super) fn unlock_badge(lang: &HashMap<String, String>, level: u32) -> Option<String> {
    let raw = lang.get("MarketItemUnlockLevel")?;
    format_lang(raw, lang, &[level.to_string()])
}

/// Placeholder localisé `MessageQuestionMark` (PC-20) : une valeur non
/// décodée est affichée `?`, jamais un montant inventé.
pub(super) fn undecoded_label(lang: &HashMap<String, String>) -> String {
    ui_reborn::localized(lang, "MessageQuestionMark").unwrap_or_else(|| UNDECODED_VALUE.to_string())
}

fn with_arg(
    lang: &HashMap<String, String>,
    key: &str,
    arg: impl std::fmt::Display,
) -> Option<String> {
    let raw = lang.get(key)?;
    format_lang(raw, lang, &[arg.to_string()])
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ResultRow {
    pub label: &'static str,
    pub value: String,
}

/// Lignes de score de l'écran de résultat, dérivées des stats W1.
/// Pour Sid, seules les clés de score existent dans `.LANG` : les bulles et la
/// profondeur restent visibles dans le HUD de partie (icônes, sans texte
/// inventé). La récompense n'est jamais calculée ici (voir `reward_lines`).
pub(super) fn result_rows(result: &RunResult) -> Vec<ResultRow> {
    let mut rows = Vec::new();
    match (&result.game, &result.stats) {
        (
            MiniGame::KungFuScrat,
            RunStats::KungFuScrat {
                hits, max_combo, ..
            },
        ) => {
            rows.push(ResultRow {
                label: "Minigame_KungFuScrat_Win_Content1",
                value: scene_ui::counter(hits),
            });
            rows.push(ResultRow {
                label: "Minigame_KungFuScrat_Win_Content2",
                value: scene_ui::counter(max_combo),
            });
        }
        (MiniGame::SidEggRescue, RunStats::SidEggRescue { .. }) => {}
        _ => {}
    }
    rows.push(ResultRow {
        label: "Minigame_KungFuScrat_Win_Content3",
        value: scene_ui::counter(result.score),
    });
    rows
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RewardLine {
    pub currency: Currency,
    pub amount: u64,
}

/// Récompenses issues uniquement du `payout` fourni par `RewardScale`
/// (tables locales / profil décodé). Un payout absent ne produit aucune ligne :
/// l'appelant affiche `?` (PC-20) au lieu d'un barème inventé.
pub(super) fn reward_lines(payout: Option<&RewardBundle>) -> Vec<RewardLine> {
    payout
        .map(|bundle| {
            bundle
                .amounts
                .iter()
                .map(|amount| RewardLine {
                    currency: amount.currency,
                    amount: amount.amount,
                })
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HudIcon {
    Score,
    Combo,
    Hit,
    Miss,
    Bubble,
    Depth,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HudEntry {
    pub icon: HudIcon,
    pub label: Option<String>,
    pub value: String,
}

/// Entrées du HUD de partie : score formaté via `.LANG` (`HUD_Score` = `%d`),
/// combo via `HUD_Combo` (`x%d`), libellés `HUD_Hit`/`HUD_Miss` localisés.
/// Pour Sid, bulles et profondeur sont des compteurs à icône (aucune clé texte
/// dédiée dans le `.LANG`).
pub(super) fn hud_entries(lang: &HashMap<String, String>, run: &MiniGameRun) -> Vec<HudEntry> {
    let score = with_arg(lang, hud_score_key(), scene_ui::counter(run.score))
        .unwrap_or_else(|| scene_ui::counter(run.score));
    let mut entries = vec![HudEntry {
        icon: HudIcon::Score,
        label: None,
        value: score,
    }];
    match run.stats() {
        RunStats::KungFuScrat {
            hits,
            misses,
            max_combo,
        } => {
            if let Some(label) = ui_reborn::localized(lang, hud_hit_key()) {
                entries.push(HudEntry {
                    icon: HudIcon::Hit,
                    label: Some(label),
                    value: scene_ui::counter(hits),
                });
            }
            if let Some(label) = ui_reborn::localized(lang, hud_miss_key()) {
                entries.push(HudEntry {
                    icon: HudIcon::Miss,
                    label: Some(label),
                    value: scene_ui::counter(misses),
                });
            }
            let combo = with_arg(lang, hud_combo_key(), max_combo)
                .unwrap_or_else(|| format!("x{}", scene_ui::counter(max_combo)));
            entries.push(HudEntry {
                icon: HudIcon::Combo,
                label: None,
                value: combo,
            });
        }
        RunStats::SidEggRescue {
            bubbles,
            deepest_distance,
        } => {
            entries.push(HudEntry {
                icon: HudIcon::Bubble,
                label: None,
                value: scene_ui::counter(bubbles),
            });
            entries.push(HudEntry {
                icon: HudIcon::Depth,
                label: None,
                value: deepest_distance
                    .map(scene_ui::counter)
                    .unwrap_or_else(|| "-".to_string()),
            });
        }
    }
    entries
}

/// Remplissage de la barre de progression du plateau : aucune durée ni cible
/// n'est décodée (C4 §2.2, réglages distants `0x2d1`/`0x77+3L`). La barre reste
/// une piste vide ; aucune valeur n'est inventée.
pub(super) fn bar_fraction(_run: &MiniGameRun) -> Option<f32> {
    None
}

pub(super) fn hint_keys(game: MiniGame) -> [&'static str; 5] {
    match game {
        MiniGame::KungFuScrat => ["SPACE", "X", "P", "ENTER", "ESC"],
        MiniGame::SidEggRescue => ["SPACE", "DOWN", "P", "ENTER", "ESC"],
    }
}

// =====================================================================
// Layouts
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MenuLayout {
    pub panel: Bounds,
    pub header: Bounds,
    pub cards: [Bounds; 2],
    pub back: Bounds,
    pub close: Bounds,
}

impl MenuLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        // Capture #27 : panneau bleu clair 28,8–89,4 % x, 21,0–94,9 % y ;
        // X rouge 86,9–93,3 % x, 13,0–23,3 % y (confiance moyenne/élevée).
        let panel = area([28.8, 21.0, 60.6, 73.9]);
        let header = area([27.8, 19.5, 62.4, 8.0]);
        let card_area = relative(panel, 0.04, 0.11, 0.92, 0.72);
        let gap = panel.w * 0.03;
        let cells = grid_bounds(card_area, 2, 1, gap);
        let cards: [Bounds; 2] = std::array::from_fn(|i| cells[i]);
        let back = relative(panel, 0.34, 0.85, 0.32, 0.12);
        let close = area([86.9, 13.0, 6.4, 10.3]);
        Self {
            panel,
            header,
            cards,
            back,
            close,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MenuCardLayout {
    pub card: Bounds,
    pub name: Bounds,
    pub art: Bounds,
    pub rules: [Bounds; 2],
    pub record: Bounds,
    pub cost: Bounds,
    pub play: Bounds,
    pub practice: Bounds,
}

impl MenuCardLayout {
    pub(super) fn new(card: Bounds) -> Self {
        Self {
            card,
            name: relative(card, 0.05, 0.02, 0.9, 0.09),
            art: relative(card, 0.14, 0.12, 0.72, 0.26),
            rules: [
                relative(card, 0.05, 0.39, 0.9, 0.08),
                relative(card, 0.05, 0.47, 0.9, 0.08),
            ],
            record: relative(card, 0.05, 0.56, 0.9, 0.08),
            cost: relative(card, 0.05, 0.64, 0.9, 0.08),
            play: relative(card, 0.51, 0.75, 0.47, 0.22),
            practice: relative(card, 0.02, 0.75, 0.47, 0.22),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlayLayout {
    pub board: Bounds,
    pub hud: Bounds,
    pub title: Bounds,
    pub chips: [Bounds; 4],
    pub pause: Bounds,
    pub field: Bounds,
    pub hint: Bounds,
    pub progress: Bounds,
}

impl PlayLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        let board = area([0.0, 0.0, 100.0, 100.0]);
        let hud = area([4.0, 2.0, 92.0, 14.0]);
        let inner = relative(hud, 0.02, 0.14, 0.96, 0.72);
        let title = relative(inner, 0.0, 0.0, 0.24, 1.0);
        let chips_area = relative(inner, 0.25, 0.0, 0.62, 1.0);
        let gap = inner.w * 0.008;
        let cells = grid_bounds(chips_area, 4, 1, gap);
        let chips: [Bounds; 4] = std::array::from_fn(|i| cells[i]);
        let pause = relative(inner, 0.88, 0.08, 0.11, 0.84);
        // Décision de design R14 : plateau plein cadre, barre en bas 6–94 % /
        // 93–97 % (capture #14 partielle, à confirmer).
        let field = area([5.0, 19.0, 90.0, 66.0]);
        let hint = area([6.0, 87.2, 88.0, 4.0]);
        let progress = area([6.0, 93.0, 88.0, 4.0]);
        Self {
            board,
            hud,
            title,
            chips,
            pause,
            field,
            hint,
            progress,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PauseLayout {
    pub modal: Bounds,
    pub title: Bounds,
    pub text: Bounds,
    pub resume: Bounds,
    pub quit: Bounds,
    pub close: Bounds,
}

impl PauseLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        // Modale centrée, décision de design R14 (aucune capture).
        let modal = area([30.0, 24.0, 40.0, 44.0]);
        Self {
            modal,
            title: relative(modal, 0.08, 0.07, 0.78, 0.13),
            text: relative(modal, 0.08, 0.23, 0.84, 0.30),
            resume: relative(modal, 0.08, 0.64, 0.39, 0.2),
            quit: relative(modal, 0.53, 0.64, 0.39, 0.2),
            close: ui_reborn::corner(modal),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ResultLayout {
    pub modal: Bounds,
    pub title: Bounds,
    pub record: Bounds,
    pub labels: [Bounds; 3],
    pub values: [Bounds; 3],
    pub reward_label: Bounds,
    pub reward_value: Bounds,
    pub replay: Bounds,
    pub back: Bounds,
    pub close: Bounds,
}

impl ResultLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        // Décision de design R14 : modale centrée x 25–75 %, y 22–70 %.
        let modal = area([25.0, 22.0, 50.0, 48.0]);
        let labels: [Bounds; 3] =
            std::array::from_fn(|i| relative(modal, 0.08, 0.24 + i as f32 * 0.08, 0.46, 0.07));
        let values: [Bounds; 3] =
            std::array::from_fn(|i| relative(modal, 0.56, 0.24 + i as f32 * 0.08, 0.36, 0.07));
        Self {
            modal,
            title: relative(modal, 0.08, 0.04, 0.78, 0.11),
            record: relative(modal, 0.10, 0.15, 0.80, 0.07),
            labels,
            values,
            reward_label: relative(modal, 0.10, 0.49, 0.80, 0.08),
            reward_value: relative(modal, 0.10, 0.57, 0.80, 0.11),
            replay: relative(modal, 0.10, 0.75, 0.36, 0.19),
            back: relative(modal, 0.54, 0.75, 0.36, 0.19),
            close: ui_reborn::corner(modal),
        }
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

fn draw_lock(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let color = with_alpha(rgba(120, 80, 30, 255), fx.alpha);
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

#[allow(clippy::too_many_arguments)]
fn draw_button(
    ui: &Ui<'_, '_>,
    bounds: Bounds,
    label: Option<&str>,
    primary: bool,
    enabled: bool,
    focused: bool,
    fx: Effect,
) {
    let a = fx.alpha;
    let state = if enabled {
        hovered_state(ui, bounds)
    } else {
        ButtonState::default()
    };
    ui_reborn::action(ui, bounds, primary, enabled, state, a);
    if let Some(label) = label {
        let lines: Vec<_> = label.lines().filter(|l| !l.trim().is_empty()).collect();
        let height = 1. / lines.len().max(1) as f32;
        for (i, line) in lines.iter().enumerate() {
            text_in(
                ui,
                relative(bounds, 0., height * i as f32, 1., height),
                line,
                if lines.len() > 1 { 0.44 } else { 0.56 },
                with_alpha(WHITE, a),
                Align::Center,
                fx,
            );
        }
    }
    if focused {
        draw_focus(ui, bounds, fx);
    }
}

fn draw_icon(ui: &Ui<'_, '_>, bounds: Bounds, icon: HudIcon, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let r = pixel.w.min(pixel.h) * 0.34;
    let a = fx.alpha;
    match icon {
        HudIcon::Score => {
            draw_circle(cx, cy, r, with_alpha(rgba(255, 196, 48, 255), a));
            draw_circle_lines(cx, cy, r, 1.5, with_alpha(WHITE, a));
        }
        HudIcon::Combo => {
            draw_poly(cx, cy, 5, r, -18.0, with_alpha(ui_reborn::SHOP, a));
            draw_poly_lines(cx, cy, 5, r, -18.0, 1.2, with_alpha(WHITE, a));
        }
        HudIcon::Hit => {
            draw_circle(cx, cy, r, with_alpha(ui_reborn::GREEN, a));
            draw_line(
                cx - r * 0.5,
                cy - r * 0.5,
                cx + r * 0.5,
                cy + r * 0.5,
                2.0,
                with_alpha(WHITE, a),
            );
            draw_line(
                cx + r * 0.5,
                cy - r * 0.5,
                cx - r * 0.5,
                cy + r * 0.5,
                2.0,
                with_alpha(WHITE, a),
            );
        }
        HudIcon::Miss => {
            draw_circle(cx, cy, r, with_alpha(rgba(210, 40, 40, 255), a));
        }
        HudIcon::Bubble => {
            draw_circle(cx, cy, r, with_alpha(rgba(170, 220, 255, 230), a));
            draw_circle_lines(cx, cy, r, 1.5, with_alpha(WHITE, a));
        }
        HudIcon::Depth => {
            draw_line(
                cx,
                cy - r,
                cx,
                cy + r,
                2.0,
                with_alpha(rgba(235, 245, 255, 255), a),
            );
            draw_line(
                cx - r * 0.6,
                cy + r * 0.3,
                cx,
                cy + r,
                2.0,
                with_alpha(rgba(235, 245, 255, 255), a),
            );
            draw_line(
                cx + r * 0.6,
                cy + r * 0.3,
                cx,
                cy + r,
                2.0,
                with_alpha(rgba(235, 245, 255, 255), a),
            );
        }
    }
}

fn draw_art(ui: &Ui<'_, '_>, bounds: Bounds, game: MiniGame, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let a = fx.alpha;
    let r = pixel.w.min(pixel.h) * 0.42;
    match game {
        MiniGame::KungFuScrat => {
            // Piranha stylisée et trait de coupe (illustration de carte).
            draw_ellipse(cx, cy, r * 0.9, r * 0.5, 0.0, with_alpha(ui_reborn::ICE, a));
            draw_ellipse_lines(cx, cy, r * 0.9, r * 0.5, 0.0, 1.5, with_alpha(WHITE, a));
            draw_triangle(
                vec2(cx + r * 0.7, cy),
                vec2(cx + r * 1.25, cy - r * 0.45),
                vec2(cx + r * 1.25, cy + r * 0.45),
                with_alpha(ui_reborn::ICE, a),
            );
            draw_circle(cx - r * 0.35, cy - r * 0.1, r * 0.1, with_alpha(WHITE, a));
            draw_line(
                cx - r * 1.1,
                cy + r * 0.9,
                cx + r * 1.1,
                cy - r * 0.9,
                3.0,
                with_alpha(rgba(255, 214, 90, 255), a),
            );
        }
        MiniGame::SidEggRescue => {
            // Œuf et bulles d'eau (illustration de carte).
            draw_rectangle(
                pixel.x + pixel.w * 0.12,
                pixel.y + pixel.h * 0.76,
                pixel.w * 0.76,
                pixel.h * 0.1,
                with_alpha(ui_reborn::ICE, a),
            );
            draw_ellipse(
                cx,
                cy + r * 0.15,
                r * 0.55,
                r * 0.75,
                0.0,
                with_alpha(rgba(245, 240, 230, 255), a),
            );
            draw_ellipse_lines(
                cx,
                cy + r * 0.15,
                r * 0.55,
                r * 0.75,
                0.0,
                1.5,
                with_alpha(rgba(120, 110, 95, 255), a),
            );
            draw_circle(
                cx + r * 0.7,
                cy - r * 0.55,
                r * 0.18,
                with_alpha(rgba(170, 220, 255, 230), a),
            );
            draw_circle(
                cx - r * 0.75,
                cy - r * 0.2,
                r * 0.12,
                with_alpha(rgba(170, 220, 255, 230), a),
            );
        }
    }
}

fn draw_currency_line(
    ui: &Ui<'_, '_>,
    bounds: Bounds,
    currency: Currency,
    amount: &str,
    fx: Effect,
) {
    let pixel = ui.pixel_rect(bounds.rect());
    let radius = pixel.w.min(pixel.h) * 0.26;
    let cx = pixel.x + radius * 1.2;
    let cy = pixel.y + pixel.h * 0.5;
    let a = fx.alpha;
    match currency {
        Currency::Coins => {
            ui.skin.currency(
                false,
                cx,
                cy,
                radius,
                with_alpha(rgba(255, 196, 48, 255), a),
            );
        }
        Currency::Acorns => {
            ui.skin
                .currency(true, cx, cy, radius, with_alpha(rgba(170, 116, 60, 255), a));
        }
        Currency::Tokens => {
            draw_circle(cx, cy, radius, with_alpha(rgba(119, 31, 119, 255), a));
            draw_circle_lines(cx, cy, radius, 1.5, with_alpha(WHITE, a));
        }
    }
    let text_area = Bounds {
        x: bounds.x + radius * 2.4,
        y: bounds.y,
        w: (bounds.w - radius * 2.4).max(0.0),
        h: bounds.h,
    };
    text_in(
        ui,
        text_area,
        amount,
        0.72,
        with_alpha(WHITE, a),
        Align::Left,
        fx,
    );
}

/// Menu des mini-jeux : panneau bleu clair, deux cartes illustrées (titre,
/// règles `.LANG`, record + badge de déblocage `21_018`, coût `?` PC-20,
/// boutons `Play` inactif faute de coût décodé et `Practice` actif), bouton
/// Retour et X rouge. Aucun raccourci `[1]`/`[2]`.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_menu(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    sess: &Session,
    unlock_rules: Option<&UnlockRules>,
    selected: usize,
    keyboard_focus: bool,
    fx: Effect,
    debug: bool,
) {
    let layout = MenuLayout::new(ui.w, ui.h);
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let dark = with_alpha(rgba(28, 110, 156, 255), a);
    let gold = with_alpha(rgba(255, 214, 90, 255), a);
    let level = sess.simulation().game().level;
    let selected = selected.min(GAMES.len() - 1);

    ui.rectangle(
        Rect::new(0.0, 0.0, ui.w, ui.h),
        with_alpha(rgba(6, 12, 24, 125), a),
    );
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

    for (index, card_bounds) in layout.cards.iter().enumerate() {
        let game = GAMES[index];
        let card = MenuCardLayout::new(*card_bounds);
        let unlocked = is_unlocked(unlock_rules, game, level);
        let is_selected = index == selected;
        let state = hovered_state(ui, card.card);

        hits.add(card.card.rect(), Selection::MinigameCard(index));
        let fill = if unlocked {
            ui_reborn::CARD
        } else {
            rgba(35, 150, 200, 250)
        };
        ui.rectangle(card.card.rect(), with_alpha(fill, a));
        if state.hovered {
            ui.rectangle(card.card.rect(), with_alpha(WHITE, a * 0.12));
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

        let text_color = if unlocked { dark } else { white };
        if let Some(title) = ui_reborn::localized(ui.lang, title_key(game)) {
            let heading = Bounds {
                y: layout.header.y,
                h: layout.header.h,
                ..card.name
            };
            text_in(ui, heading, &title, 0.82, white, Align::Center, fx);
        }
        draw_art(ui, card.art, game, fx);

        for (slot, key) in rule_keys(game).into_iter().enumerate() {
            if let Some(rule) = ui_reborn::localized(ui.lang, key) {
                text_in(
                    ui,
                    card.rules[slot],
                    &rule,
                    0.48,
                    text_color,
                    Align::Center,
                    fx,
                );
            }
        }

        if unlocked {
            let label = ui_reborn::localized(ui.lang, record_key());
            let value = sess
                .progress(game)
                .high_score
                .map(scene_ui::counter)
                .unwrap_or_else(|| UNDECODED_VALUE.to_string());
            let line = match label {
                Some(label) => format!("{label} {value}"),
                None => value,
            };
            text_in(ui, card.record, &line, 0.5, text_color, Align::Center, fx);
            let cost = format!(
                "{} {}",
                ui_reborn::localized(ui.lang, "MainHelp_Resources_Coins_Title").unwrap_or_default(),
                undecoded_label(ui.lang)
            );
            text_in(
                ui,
                card.cost,
                cost.trim(),
                0.5,
                with_alpha(rgba(255, 214, 90, 255), a),
                Align::Center,
                fx,
            );
        } else if let Some(required) = unlock_level(unlock_rules, game) {
            let lock_side = card.record.h;
            let lock_area = Bounds {
                x: card.record.x,
                y: card.record.y,
                w: lock_side,
                h: lock_side,
            };
            draw_lock(ui, lock_area, fx);
            if let Some(badge) = unlock_badge(ui.lang, required) {
                let text_area = Bounds {
                    x: lock_area.x + lock_area.w + 2.0,
                    y: card.record.y,
                    w: (card.record.w - lock_area.w - 2.0).max(0.0),
                    h: card.record.h,
                };
                text_in(ui, text_area, &badge, 0.48, white, Align::Left, fx);
            }
        }

        let play_label = ui_reborn::localized(ui.lang, play_key(game));
        let play_enabled = unlocked && ENTRY_COST_DECODED;
        draw_button(
            ui,
            card.play,
            play_label.as_deref(),
            true,
            play_enabled,
            false,
            fx,
        );
        if play_enabled {
            hits.add(card.play.rect(), Selection::MinigamePlay(index));
        }
        let practice_label = ui_reborn::localized(ui.lang, practice_key());
        draw_button(
            ui,
            card.practice,
            practice_label.as_deref(),
            false,
            unlocked,
            keyboard_focus && is_selected && unlocked,
            fx,
        );
        if unlocked {
            hits.add(card.practice.rect(), Selection::MinigamePractice(index));
        }
    }

    let back_label = ui_reborn::localized(ui.lang, close_key());
    draw_button(
        ui,
        layout.back,
        back_label.as_deref(),
        false,
        true,
        false,
        fx,
    );
    hits.add(layout.back.rect(), Selection::MinigameClose);
    hits.add(layout.close.rect(), Selection::MinigameClose);
    draw_close(ui, layout.close, fx);

    if debug {
        let line = format!(
            "[C13] menu sel={} niveau={} cout_decode={}",
            selected, level, ENTRY_COST_DECODED
        );
        text_in(
            ui,
            Bounds {
                x: layout.header.x + 6.0,
                y: layout.header.y + layout.header.h * 0.35,
                w: layout.header.w - 12.0,
                h: layout.header.h * 0.5,
            },
            &line,
            0.4,
            white,
            Align::Left,
            fx,
        );
    }
}

/// HUD de partie et plateau : en-tête bleu lisible (titre, score/stats à
/// icônes, bouton pause), plateau plein cadre, piste de progression en bas
/// (sans valeur inventée) et rappel des touches en puces.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_play(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    run: &MiniGameRun,
    keyboard_focus: bool,
    fx: Effect,
    debug: bool,
) {
    let layout = PlayLayout::new(ui.w, ui.h);
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let dim = with_alpha(rgba(190, 220, 245, 255), a);

    ui.rectangle(layout.board.rect(), with_alpha(rgba(6, 18, 34, 245), a));
    draw_panel(
        ui,
        layout.field,
        with_alpha(rgba(14, 72, 130, 235), a),
        with_alpha(rgba(41, 172, 255, 220), a),
    );
    draw_art(
        ui,
        relative(layout.field, 0.36, 0.24, 0.28, 0.5),
        run.game,
        fx,
    );
    draw_panel(
        ui,
        layout.hud,
        with_alpha(ui_reborn::ICE, a),
        with_alpha(rgba(245, 247, 254, 240), a),
    );
    if let Some(title) = ui_reborn::localized(ui.lang, title_key(run.game)) {
        text_in(ui, layout.title, &title, 0.72, white, Align::Left, fx);
    }
    let entries = hud_entries(ui.lang, run);
    for (chip_bounds, entry) in layout.chips.iter().zip(entries.iter()) {
        ui.rectangle(chip_bounds.rect(), with_alpha(rgba(14, 72, 130, 220), a));
        ui.outline(chip_bounds.rect(), 1.0, with_alpha(WHITE, a * 0.5));
        let chip = *chip_bounds;
        let icon_area = relative(chip, 0.04, 0.2, 0.24, 0.6);
        draw_icon(ui, icon_area, entry.icon, fx);
        let value_area = relative(chip, 0.3, 0.05, 0.68, 0.9);
        if let Some(label) = &entry.label {
            let label_area = relative(chip, 0.3, 0.05, 0.68, 0.42);
            text_in(ui, label_area, label, 0.38, dim, Align::Left, fx);
            let value_bottom = relative(chip, 0.3, 0.44, 0.68, 0.5);
            text_in(ui, value_bottom, &entry.value, 0.6, white, Align::Left, fx);
        } else {
            text_in(ui, value_area, &entry.value, 0.68, white, Align::Left, fx);
        }
    }

    // Bouton pause (icône « II », focus clavier).
    let pause_state = hovered_state(ui, layout.pause);
    let pause_fill = if pause_state.pressed {
        rgba(54, 134, 0, 255)
    } else if pause_state.hovered {
        rgba(103, 202, 30, 255)
    } else {
        ui_reborn::GREEN
    };
    ui.rectangle(layout.pause.rect(), with_alpha(pause_fill, a));
    ui.outline(layout.pause.rect(), 1.5, with_alpha(WHITE, a * 0.9));
    let pp = ui.pixel_rect(layout.pause.rect());
    for offset in [-0.18f32, 0.18f32] {
        draw_rectangle(
            pp.x + pp.w * (0.5 + offset) - pp.w * 0.07,
            pp.y + pp.h * 0.28,
            pp.w * 0.14,
            pp.h * 0.44,
            white,
        );
    }
    if keyboard_focus {
        draw_focus(ui, layout.pause, fx);
    }
    hits.add(layout.pause.rect(), Selection::MinigamePause);
    hits.add(layout.field.rect(), Selection::MinigameField);

    // Piste de progression (aucun barème décodé : remplissage seulement si
    // une fraction est fournie par les tables locales).
    ui.rectangle(
        layout.progress.rect(),
        with_alpha(rgba(14, 72, 130, 220), a),
    );
    ui.outline(layout.progress.rect(), 1.0, with_alpha(WHITE, a * 0.7));
    if let Some(fraction) = bar_fraction(run) {
        let filled = Bounds {
            x: layout.progress.x,
            y: layout.progress.y,
            w: layout.progress.w * fraction.clamp(0.0, 1.0),
            h: layout.progress.h,
        };
        ui.rectangle(filled.rect(), with_alpha(ui_reborn::ICE, a));
    }

    // Rappel des touches : puces techniques (aucun texte de jeu codé en dur).
    let keys = hint_keys(run.game);
    let hint_area = layout.hint;
    let chip_gap = hint_area.w * 0.01;
    let chip_w = (hint_area.w - chip_gap * (keys.len() as f32 - 1.0)) / keys.len() as f32;
    for (index, key) in keys.into_iter().enumerate() {
        let chip = Bounds {
            x: hint_area.x + index as f32 * (chip_w + chip_gap),
            y: hint_area.y,
            w: chip_w,
            h: hint_area.h,
        };
        ui.rectangle(chip.rect(), with_alpha(rgba(14, 72, 130, 170), a));
        ui.outline(chip.rect(), 1.0, with_alpha(WHITE, a * 0.4));
        text_in(ui, chip, key, 0.42, dim, Align::Center, fx);
    }

    if debug {
        let line = format!(
            "[C13] partie {:?} score {} etat {:?} phase {:?}",
            run.game, run.score, run.state, run.phase
        );
        text_in(
            ui,
            Bounds {
                x: layout.field.x + 6.0,
                y: layout.field.y + layout.field.h - 14.0,
                w: layout.field.w - 12.0,
                h: 12.0,
            },
            &line,
            0.35,
            dim,
            Align::Left,
            fx,
        );
    }
}

/// Modale de pause : texte `Minigame_KungFuScrat_Pause`, boutons Reprendre
/// (`MainResume`) et Quitter (`MainQuit`), X rouge.
pub(super) fn draw_pause(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    selected: usize,
    keyboard_focus: bool,
    fx: Effect,
) {
    let layout = PauseLayout::new(ui.w, ui.h);
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);

    ui.rectangle(
        Rect::new(0.0, 0.0, ui.w, ui.h),
        with_alpha(rgba(6, 12, 24, 150), a),
    );
    draw_panel(
        ui,
        layout.modal,
        with_alpha(ui_reborn::ICE, a),
        with_alpha(WHITE, a),
    );
    if let Some(title) = ui_reborn::localized(ui.lang, pause_title_key()) {
        text_in(ui, layout.title, &title, 0.72, white, Align::Center, fx);
    }
    if let Some(text) = ui_reborn::localized(ui.lang, pause_text_key()) {
        text_in(ui, layout.text, &text, 0.62, white, Align::Center, fx);
    }
    let resume = ui_reborn::localized(ui.lang, resume_key());
    let quit = ui_reborn::localized(ui.lang, quit_key());
    draw_button(
        ui,
        layout.resume,
        resume.as_deref(),
        true,
        true,
        keyboard_focus && selected == 0,
        fx,
    );
    draw_button(
        ui,
        layout.quit,
        quit.as_deref(),
        false,
        true,
        keyboard_focus && selected == 1,
        fx,
    );
    hits.add(layout.resume.rect(), Selection::MinigameResume);
    hits.add(layout.quit.rect(), Selection::MinigameQuit);
    hits.add(layout.close.rect(), Selection::MinigameResume);
    draw_close(ui, layout.close, fx);
}

/// Écran de résultat : titre `Results`, stats W1, récompense issue du payout
/// local (ou `?` PC-20 si le barème n'est pas décodé), boutons Rejouer
/// (`Minigame_KungFuScrat_Lose_Button_Rertry`) et Retour.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_result(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    result: &RunResult,
    selected: usize,
    keyboard_focus: bool,
    fx: Effect,
    debug: bool,
) {
    let layout = ResultLayout::new(ui.w, ui.h);
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let gold = with_alpha(rgba(255, 214, 90, 255), a);
    let selected = selected.min(1);

    ui.rectangle(
        Rect::new(0.0, 0.0, ui.w, ui.h),
        with_alpha(rgba(6, 12, 24, 170), a),
    );
    draw_panel(
        ui,
        layout.modal,
        with_alpha(ui_reborn::ICE, a),
        with_alpha(WHITE, a),
    );
    if let Some(title) = ui_reborn::localized(ui.lang, result_title_key()) {
        text_in(ui, layout.title, &title, 0.85, white, Align::Center, fx);
    }
    if result.new_record {
        if let Some(record) = ui_reborn::localized(ui.lang, new_record_key()) {
            text_in(ui, layout.record, &record, 0.62, gold, Align::Center, fx);
        }
    }
    let rows = result_rows(result);
    for (slot, (label_bounds, value_bounds)) in
        layout.labels.iter().zip(layout.values.iter()).enumerate()
    {
        let Some(row) = rows.get(slot) else {
            break;
        };
        if let Some(label) = ui_reborn::localized(ui.lang, row.label) {
            text_in(ui, *label_bounds, &label, 0.56, white, Align::Left, fx);
        }
        text_in(ui, *value_bounds, &row.value, 0.68, gold, Align::Right, fx);
    }

    if let Some(label) = ui_reborn::localized(ui.lang, reward_label_key()) {
        text_in(
            ui,
            layout.reward_label,
            &label,
            0.54,
            with_alpha(rgba(235, 245, 255, 255), a),
            Align::Center,
            fx,
        );
    }
    let lines = reward_lines(result.payout.as_ref());
    if lines.is_empty() {
        text_in(
            ui,
            layout.reward_value,
            &undecoded_label(ui.lang),
            0.78,
            white,
            Align::Center,
            fx,
        );
    } else {
        let count = lines.len() as f32;
        let slot_w = layout.reward_value.w / count;
        for (slot, line) in lines.iter().enumerate() {
            let area = Bounds {
                x: layout.reward_value.x + slot as f32 * slot_w,
                y: layout.reward_value.y,
                w: slot_w,
                h: layout.reward_value.h,
            };
            draw_currency_line(ui, area, line.currency, &scene_ui::counter(line.amount), fx);
        }
    }

    let replay = ui_reborn::localized(ui.lang, replay_key());
    let back = ui_reborn::localized(ui.lang, back_key());
    draw_button(
        ui,
        layout.replay,
        replay.as_deref(),
        true,
        true,
        keyboard_focus && selected == 0,
        fx,
    );
    draw_button(
        ui,
        layout.back,
        back.as_deref(),
        false,
        true,
        keyboard_focus && selected == 1,
        fx,
    );
    hits.add(layout.replay.rect(), Selection::MinigameReplay);
    hits.add(layout.back.rect(), Selection::MinigameMenu);
    hits.add(layout.close.rect(), Selection::MinigameMenu);
    draw_close(ui, layout.close, fx);

    if debug {
        let line = format!(
            "[C13] resultat {:?} score {} record={} recompenses={}",
            result.game,
            result.score,
            result.new_record,
            lines.len()
        );
        let debug_area = Bounds {
            x: layout.modal.x + 6.0,
            y: layout.modal.y + layout.modal.h - 12.0,
            w: layout.modal.w - 12.0,
            h: 10.0,
        };
        text_in(ui, debug_area, &line, 0.32, white, Align::Center, fx);
    }
}

// =====================================================================
// C71 — navigation clavier, reprise et rejeu (séparés du rendu)
// =====================================================================

/// État de navigation clavier d'un écran de mini-jeu (menu, pause, résultat).
/// Séparé du rendu : `main.rs` détient un `Nav` par écran et le passe à
/// `draw_menu`, `draw_pause` et `draw_result`. La perte de focus efface le
/// drapeau pour qu'aucune activation différée ne se produise au retour dans
/// la fenêtre ; `activate` n'accepte donc que si le focus est actif.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Nav {
    pub focus: bool,
    pub selected: usize,
}

#[allow(dead_code)]
impl Nav {
    /// Fiche activable au clavier, ou `None` si le focus n'est pas actif.
    pub(super) fn activate(&self) -> Option<usize> {
        self.focus.then_some(self.selected)
    }

    /// Perte de focus (clic souris, sortie de fenêtre, interruption) : efface
    /// le drapeau, la sélection résiduelle n'est plus activable.
    pub(super) fn focus_lost(&mut self) {
        self.focus = false;
    }

    /// Sélection directe (clic souris) : borne l'index, sans focus clavier.
    pub(super) fn select(&mut self, index: usize, len: usize) -> usize {
        self.selected = index.min(len.saturating_sub(1));
        self.focus = false;
        self.selected
    }

    /// Navigation suivante : repart de la première fiche sans focus actif.
    pub(super) fn next(&mut self, len: usize) -> Option<usize> {
        if len == 0 {
            self.selected = 0;
            self.focus = false;
            return None;
        }
        let current = if self.focus && self.selected < len {
            self.selected
        } else {
            len - 1
        };
        self.selected = (current + 1) % len;
        self.focus = true;
        Some(self.selected)
    }

    /// Navigation précédente : repart de la dernière fiche sans focus actif.
    pub(super) fn prev(&mut self, len: usize) -> Option<usize> {
        if len == 0 {
            self.selected = 0;
            self.focus = false;
            return None;
        }
        let current = if self.focus && self.selected < len {
            self.selected
        } else {
            0
        };
        self.selected = (current + len - 1) % len;
        self.focus = true;
        Some(self.selected)
    }
}

/// Nouvelle partie depuis l'écran de résultat (P=52 « Rejoue ») : repart en
/// entraînement, sans récompense possible, avec des compteurs neufs. Le gain
/// de la partie précédente n'est jamais rejoué par le rendu : il est crédité
/// une seule fois par l'appelant sur `RunResult::payout`.
pub(super) fn replay(progress: &MiniGameProgress) -> MiniGameRun {
    progress.start(PlayMode::Practice)
}

/// Vrai quand tous les compteurs de la partie sont à zéro (score, coups,
/// combo, bulles, profondeur).
pub(super) fn counters_are_zero(run: &MiniGameRun) -> bool {
    run.score == 0
        && match run.stats() {
            RunStats::KungFuScrat {
                hits,
                misses,
                max_combo,
            } => *hits == 0 && *misses == 0 && *max_combo == 0,
            RunStats::SidEggRescue {
                bubbles,
                deepest_distance,
            } => *bubbles == 0 && deepest_distance.is_none(),
        }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_core::minigames::{
        Confidence, MiniGameProgress, PlayMode, RewardAmount, RewardScale, RunResult, Sourced,
    };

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

    fn rules(kung_fu: u32, sid: u32) -> UnlockRules {
        UnlockRules {
            kung_fu_scrat: Sourced::new(kung_fu, "21_018 KUNG_FU_SCRAT", Confidence::High),
            sid_egg_rescue: Sourced::new(sid, "21_018 SID_DIVING_MINIGAME", Confidence::High),
            dino_world_access: Sourced::new(25, "21_018 DINO_WORLD", Confidence::High),
            dino_world_free_unlock: Sourced::new(35, "21_018 DINO_WORLD_UNLOCK", Confidence::High),
        }
    }

    #[test]
    fn layouts_fit_reference_and_window_sizes() {
        for (width, height) in [(938.0, 522.0), (1280.0, 720.0)] {
            let menu = MenuLayout::new(width, height);
            for bounds in [menu.panel, menu.header, menu.back, menu.close] {
                within(bounds, width, height);
            }
            for (index, card_bounds) in menu.cards.iter().enumerate() {
                inside(*card_bounds, menu.panel);
                for other in &menu.cards[index + 1..] {
                    assert!(!card_bounds.overlaps(*other));
                }
                let card = MenuCardLayout::new(*card_bounds);
                for part in [
                    card.name,
                    card.art,
                    card.rules[0],
                    card.rules[1],
                    card.record,
                    card.cost,
                    card.play,
                    card.practice,
                ] {
                    inside(part, card.card);
                    inside(part, menu.panel);
                }
                assert!(!card.name.overlaps(card.art));
                assert!(!card.art.overlaps(card.rules[0]));
                assert!(!card.rules[0].overlaps(card.rules[1]));
                assert!(!card.rules[1].overlaps(card.record));
                assert!(!card.record.overlaps(card.cost));
                assert!(!card.cost.overlaps(card.play));
                assert!(!card.play.overlaps(card.practice));
                assert!(card.play.h >= ui_reborn::TARGET && card.practice.h >= ui_reborn::TARGET);
            }
            inside(menu.back, menu.panel);

            let play = PlayLayout::new(width, height);
            within(play.board, width, height);
            for bounds in [play.hud, play.field, play.hint, play.progress] {
                within(bounds, width, height);
                assert!(!bounds.overlaps(play.hud) || bounds == play.hud);
            }
            inside(play.title, play.hud);
            inside(play.pause, play.hud);
            assert!(!play.title.overlaps(play.pause));
            for (index, chip) in play.chips.iter().enumerate() {
                inside(*chip, play.hud);
                for other in &play.chips[index + 1..] {
                    assert!(!chip.overlaps(*other));
                }
            }
            assert!(play.field.y >= play.hud.y + play.hud.h - 0.01);
            assert!(play.hint.y >= play.field.y + play.field.h - 0.01);
            assert!(play.progress.y >= play.hint.y + play.hint.h - 0.01);

            let pause = PauseLayout::new(width, height);
            within(pause.modal, width, height);
            for part in [pause.title, pause.text, pause.resume, pause.quit] {
                inside(part, pause.modal);
            }
            assert!(!pause.resume.overlaps(pause.quit));
            assert!(!pause.title.overlaps(pause.text));

            let result = ResultLayout::new(width, height);
            within(result.modal, width, height);
            for part in [
                result.title,
                result.record,
                result.reward_label,
                result.reward_value,
                result.replay,
                result.back,
                result.close,
            ] {
                inside(part, result.modal);
            }
            for index in 0..3 {
                inside(result.labels[index], result.modal);
                inside(result.values[index], result.modal);
                assert!(!result.labels[index].overlaps(result.values[index]));
                if index > 0 {
                    assert!(!result.labels[index - 1].overlaps(result.labels[index]));
                    assert!(!result.values[index - 1].overlaps(result.values[index]));
                }
            }
            assert!(!result.replay.overlaps(result.back));
            assert!(result.replay.y >= result.reward_value.y + result.reward_value.h - 0.01);
        }
    }

    #[test]
    fn unlock_levels_come_from_21_018_rules() {
        let rules = rules(3, 30);
        assert_eq!(unlock_level(Some(&rules), MiniGame::KungFuScrat), Some(3));
        assert_eq!(unlock_level(Some(&rules), MiniGame::SidEggRescue), Some(30));
        assert!(is_unlocked(Some(&rules), MiniGame::KungFuScrat, 3));
        assert!(!is_unlocked(Some(&rules), MiniGame::KungFuScrat, 2));
        assert!(!is_unlocked(Some(&rules), MiniGame::SidEggRescue, 29));
        assert!(is_unlocked(Some(&rules), MiniGame::SidEggRescue, 30));
        assert!(!is_unlocked(None, MiniGame::KungFuScrat, 99));
        assert_eq!(unlock_level(None, MiniGame::KungFuScrat), None);

        let lang = HashMap::from([
            ("MarketItemUnlockLevel".to_string(), "Level %i".to_string()),
            ("MessageQuestionMark".to_string(), "?".to_string()),
        ]);
        assert_eq!(unlock_badge(&lang, 30).as_deref(), Some("Level 30"));
        assert_eq!(unlock_badge(&HashMap::new(), 30), None);
        assert_eq!(undecoded_label(&lang), "?");
        assert_eq!(undecoded_label(&HashMap::new()), UNDECODED_VALUE);
    }

    fn run_result(
        game: MiniGame,
        stats: RunStats,
        score: u64,
        payout: Option<RewardBundle>,
    ) -> RunResult {
        RunResult {
            game,
            score,
            elapsed_ms: 1_500,
            new_record: true,
            stats,
            payout,
        }
    }

    #[test]
    fn result_rows_use_run_stats_and_never_invent_a_reward() {
        let kung_fu = run_result(
            MiniGame::KungFuScrat,
            RunStats::KungFuScrat {
                hits: 4,
                misses: 2,
                max_combo: 3,
            },
            40,
            None,
        );
        let rows = result_rows(&kung_fu);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].label, "Minigame_KungFuScrat_Win_Content1");
        assert_eq!(rows[0].value, "4");
        assert_eq!(rows[1].label, "Minigame_KungFuScrat_Win_Content2");
        assert_eq!(rows[1].value, "3");
        assert_eq!(rows[2].label, "Minigame_KungFuScrat_Win_Content3");
        assert_eq!(rows[2].value, "40");
        assert!(reward_lines(kung_fu.payout.as_ref()).is_empty());

        let sid = run_result(
            MiniGame::SidEggRescue,
            RunStats::SidEggRescue {
                bubbles: 12,
                deepest_distance: Some(7),
            },
            1_250,
            None,
        );
        let rows = result_rows(&sid);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].label, "Minigame_KungFuScrat_Win_Content3");
        assert_eq!(rows[0].value, "1,250");
    }

    #[test]
    fn reward_lines_follow_the_local_payout_only() {
        assert!(reward_lines(None).is_empty());
        let bundle = RewardBundle {
            amounts: vec![
                RewardAmount {
                    currency: Currency::Coins,
                    amount: 120,
                },
                RewardAmount {
                    currency: Currency::Acorns,
                    amount: 3,
                },
            ],
        };
        assert_eq!(
            reward_lines(Some(&bundle)),
            vec![
                RewardLine {
                    currency: Currency::Coins,
                    amount: 120
                },
                RewardLine {
                    currency: Currency::Acorns,
                    amount: 3
                },
            ]
        );
        // Un RewardScale vide (aucun barème décodé) ne produit aucun payout.
        let empty = RewardScale::default();
        assert_eq!(empty.payout_for(100), None);
    }

    #[test]
    fn hud_entries_format_from_lang_and_run_stats() {
        let lang = HashMap::from([
            (
                "Minigame_KungFuScrat_HUD_Score".to_string(),
                "%d".to_string(),
            ),
            (
                "Minigame_KungFuScrat_HUD_Hit".to_string(),
                "HIT".to_string(),
            ),
            (
                "Minigame_KungFuScrat_HUD_Miss".to_string(),
                "MISS".to_string(),
            ),
            (
                "Minigame_KungFuScrat_HUD_Combo".to_string(),
                "x%d".to_string(),
            ),
        ]);
        let mut kung_fu = MiniGameProgress::new(MiniGame::KungFuScrat).start(PlayMode::Practice);
        kung_fu.start(0).unwrap();
        kung_fu.kung_fu_begin_waves(100).unwrap();
        kung_fu.kung_fu_hit(200, 10, 2).unwrap();
        kung_fu.kung_fu_miss(300).unwrap();
        let entries = hud_entries(&lang, &kung_fu);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].icon, HudIcon::Score);
        assert_eq!(entries[0].value, "10");
        assert_eq!(entries[1].label.as_deref(), Some("HIT"));
        assert_eq!(entries[1].value, "1");
        assert_eq!(entries[2].label.as_deref(), Some("MISS"));
        assert_eq!(entries[2].value, "1");
        assert_eq!(entries[3].value, "x2");
        for entry in &entries {
            assert!(!entry.value.contains('%') && !entry.value.contains('\\'));
        }
        assert_eq!(bar_fraction(&kung_fu), None);

        let mut sid = MiniGameProgress::new(MiniGame::SidEggRescue).start(PlayMode::Practice);
        sid.start(0).unwrap();
        sid.sid_bubble(100, 10).unwrap();
        sid.sid_depth(200, 4).unwrap();
        let entries = hud_entries(&lang, &sid);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].value, "10");
        assert_eq!(entries[1].icon, HudIcon::Bubble);
        assert_eq!(entries[1].value, "1");
        assert_eq!(entries[2].icon, HudIcon::Depth);
        assert_eq!(entries[2].value, "4");
        assert_eq!(bar_fraction(&sid), None);
        // Sans clés `.LANG`, seuls score et combo (repli) restent, sans jeton brut.
        let empty: Vec<_> = hud_entries(&HashMap::new(), &kung_fu)
            .into_iter()
            .map(|entry| entry.value)
            .collect();
        assert_eq!(empty, vec!["10".to_string(), "x2".to_string()]);
        assert!(empty.iter().all(|value| !value.contains('%')));
    }

    #[test]
    fn labels_are_lang_keys_without_duplicate_shortcuts() {
        let mut keys = vec![
            title_key(MiniGame::KungFuScrat),
            title_key(MiniGame::SidEggRescue),
            play_key(MiniGame::KungFuScrat),
            play_key(MiniGame::SidEggRescue),
            practice_key(),
            result_title_key(),
            reward_label_key(),
            replay_key(),
            back_key(),
            close_key(),
            pause_text_key(),
            pause_title_key(),
            resume_key(),
            quit_key(),
            hud_score_key(),
            hud_hit_key(),
            hud_miss_key(),
            hud_combo_key(),
            record_key(),
            new_record_key(),
        ];
        for game in GAMES {
            keys.extend(rule_keys(game));
            for hint in hint_keys(game) {
                assert!(!hint.contains('[') && !hint.contains(']'), "{hint}");
                assert!(!hint.contains("game1") && !hint.contains("game2"), "{hint}");
            }
        }
        for key in keys {
            assert!(
                key.starts_with("Minigame_") || key.starts_with("Main"),
                "{key}"
            );
            assert!(!key.contains('[') && !key.contains(']'), "{key}");
            assert!(!key.contains("game1") && !key.contains("game2"), "{key}");
        }
    }

    #[test]
    fn practice_keeps_its_card_on_return_and_rejects_stale_indices() {
        let mut selected = 0;
        for (i, game) in GAMES.into_iter().enumerate() {
            assert_eq!(practice_card(i, &mut selected), Some(game));
            assert_eq!(practice_card(GAMES.len(), &mut selected), None);
            assert_eq!(selected, i);
        }
    }
}

#[cfg(test)]
mod c71_tests {
    use super::*;
    use reborn_core::minigames::{MiniGameProgress, PlayMode, RewardAmount, RunError};

    fn kung_fu_progress() -> MiniGameProgress {
        MiniGameProgress::new(MiniGame::KungFuScrat)
    }

    /// Partie complète de Kung Fu Scrat avec un score injecté.
    fn finished_run(
        progress: &mut MiniGameProgress,
        mode: PlayMode,
        score: u64,
        payout: Option<RewardBundle>,
    ) -> RunResult {
        let mut run = progress.start(mode);
        run.start(0).unwrap();
        run.kung_fu_begin_waves(0).unwrap();
        run.kung_fu_hit(100, score, 1).unwrap();
        run.kung_fu_show_results(200).unwrap();
        run.finish(progress, 200, payout).unwrap()
    }

    #[test]
    fn tie_is_not_a_new_record_and_a_higher_score_is_one() {
        let mut progress = MiniGameProgress::new(MiniGame::SidEggRescue);
        // Première partie : record établi à 20.
        let mut run = progress.start(PlayMode::Free);
        run.start(0).unwrap();
        run.sid_bubble(100, 20).unwrap();
        run.sid_show_results(100).unwrap();
        let first = run.finish(&mut progress, 100, None).unwrap();
        assert!(first.new_record);
        assert_eq!(progress.high_score, Some(20));
        assert_eq!(progress.completed_runs, 1);

        // Égalité : même score, aucun nouveau record, record inchangé.
        let mut tie = progress.start(PlayMode::Free);
        tie.start(0).unwrap();
        tie.sid_bubble(100, 20).unwrap();
        tie.sid_show_results(100).unwrap();
        let tied = tie.finish(&mut progress, 100, None).unwrap();
        assert!(!tied.new_record);
        assert_eq!(tied.score, 20);
        assert_eq!(progress.high_score, Some(20));
        assert_eq!(progress.completed_runs, 2);

        // Score inférieur : jamais un record.
        let mut lower = progress.start(PlayMode::Free);
        lower.start(0).unwrap();
        lower.sid_bubble(100, 19).unwrap();
        lower.sid_show_results(100).unwrap();
        let below = lower.finish(&mut progress, 100, None).unwrap();
        assert!(!below.new_record);
        assert_eq!(progress.high_score, Some(20));

        // Score supérieur : nouveau record et record mis à jour.
        let mut higher = progress.start(PlayMode::Free);
        higher.start(0).unwrap();
        higher.sid_bubble(100, 21).unwrap();
        higher.sid_show_results(100).unwrap();
        let record = higher.finish(&mut progress, 100, None).unwrap();
        assert!(record.new_record);
        assert_eq!(progress.high_score, Some(21));
        assert_eq!(progress.completed_runs, 4);
    }

    #[test]
    fn last_instant_hit_counts_and_later_hit_is_refused() {
        let mut progress = kung_fu_progress();
        let mut run = progress.start(PlayMode::Paid);
        run.start(0).unwrap();
        run.kung_fu_begin_waves(0).unwrap();
        // Dernier instant de la fenêtre de jeu : le coup est compté.
        run.kung_fu_hit(1_000, 7, 1).unwrap();
        run.kung_fu_show_results(1_000).unwrap();
        // Au-delà, la phase n'accepte plus aucun coup.
        assert_eq!(run.kung_fu_hit(1_000, 7, 2), Err(RunError::InvalidState));
        assert_eq!(run.kung_fu_miss(1_000), Err(RunError::InvalidState));
        let result = run.finish(&mut progress, 1_000, None).unwrap();
        assert_eq!(result.score, 7);
        assert_eq!(result.elapsed_ms, 1_000);
        assert_eq!(
            result.stats,
            RunStats::KungFuScrat {
                hits: 1,
                misses: 0,
                max_combo: 1
            }
        );
    }

    #[test]
    fn pause_and_resume_keep_the_chronometer_without_paused_time() {
        let mut progress = kung_fu_progress();
        let mut run = progress.start(PlayMode::Paid);
        run.start(0).unwrap();
        run.kung_fu_begin_waves(0).unwrap();
        run.kung_fu_hit(100, 3, 1).unwrap();
        // Pause au dernier instant, reprise plus tard : le temps en pause
        // n'est pas compté dans le chronomètre.
        run.pause(200).unwrap();
        assert_eq!(run.state, RunState::Paused);
        assert_eq!(run.kung_fu_hit(250, 1, 2), Err(RunError::InvalidState));
        assert_eq!(run.resume(700), Ok(()));
        assert_eq!(run.state, RunState::Running);
        run.kung_fu_show_results(1_000).unwrap();
        let result = run.finish(&mut progress, 1_000, None).unwrap();
        assert_eq!(result.elapsed_ms, 500);
        assert_eq!(result.score, 3);

        // Une reprise sans pause est refusée (aucun double décompte).
        let mut fresh = progress.start(PlayMode::Paid);
        fresh.start(10).unwrap();
        assert_eq!(fresh.resume(20), Err(RunError::InvalidState));
    }

    #[test]
    fn focus_loss_blocks_deferred_activation_until_new_navigation() {
        let mut nav = Nav::default();
        assert_eq!(nav.activate(), None);
        assert_eq!(nav.next(3), Some(0));
        assert!(nav.focus);
        assert_eq!(nav.activate(), Some(0));
        assert_eq!(nav.next(3), Some(1));
        assert_eq!(nav.prev(3), Some(0));

        // Perte de focus : plus aucune activation possible.
        nav.focus_lost();
        assert!(!nav.focus);
        assert_eq!(nav.activate(), None);
        // Même une sélection résiduelle n'est pas activable sans focus.
        nav.selected = 2;
        assert_eq!(nav.activate(), None);

        // Le clic souris borne l'index et ne rend pas le focus clavier.
        assert_eq!(nav.select(9, 3), 2);
        assert!(!nav.focus);
        assert_eq!(nav.activate(), None);

        // Une nouvelle navigation rend le focus et repart du début.
        assert_eq!(nav.next(3), Some(0));
        assert_eq!(nav.activate(), Some(0));
        assert_eq!(nav.prev(3), Some(2));
        assert_eq!(nav.activate(), Some(2));

        // Liste vide : aucune fiche activable.
        assert_eq!(nav.next(0), None);
        assert_eq!(nav.activate(), None);
    }

    #[test]
    fn replay_resets_counters_and_never_repeats_the_previous_gain() {
        let mut progress = kung_fu_progress();
        let payout = RewardBundle {
            amounts: vec![RewardAmount {
                currency: Currency::Coins,
                amount: 12,
            }],
        };
        // Première partie payante : le gain est accordé une seule fois.
        let first = finished_run(&mut progress, PlayMode::Paid, 40, Some(payout.clone()));
        let mut granted: u64 = 0;
        if let Some(bundle) = &first.payout {
            granted += bundle
                .amounts
                .iter()
                .map(|amount| amount.amount)
                .sum::<u64>();
        }
        assert_eq!(granted, 12);
        assert_eq!(progress.high_score, Some(40));

        // Rejouer (P=52) : nouvelle partie en entraînement, compteurs à zéro.
        let mut again = replay(&progress);
        assert_eq!(again.mode, PlayMode::Practice);
        assert_eq!(again.state, RunState::Ready);
        assert_eq!(again.score, 0);
        assert!(counters_are_zero(&again));
        assert!(!counters_are_zero(&replay_after_hit(&progress)));

        again.start(1_000).unwrap();
        again.kung_fu_begin_waves(1_000).unwrap();
        again.kung_fu_hit(1_100, 5, 1).unwrap();
        again.kung_fu_show_results(1_200).unwrap();
        // Le gain précédent n'est jamais rejoué : un payout est refusé en
        // entraînement, et la fin sans payout n'ajoute rien au total.
        assert_eq!(
            again.finish(&mut progress, 1_200, Some(payout)),
            Err(RunError::PracticeReward)
        );
        let second = again.finish(&mut progress, 1_200, None).unwrap();
        assert_eq!(second.payout, None);
        assert_eq!(second.score, 5);
        // Le record reste celui de la première partie (pas de cumul).
        assert_eq!(progress.high_score, Some(40));
        assert!(!second.new_record);
        assert!(granted == 12);
    }

    /// Petite partie avec un coup, pour distinguer une partie neuve d'une
    /// partie déjà jouée dans le test de rejeu.
    fn replay_after_hit(progress: &MiniGameProgress) -> MiniGameRun {
        let mut run = progress.start(PlayMode::Practice);
        run.start(0).unwrap();
        run.kung_fu_begin_waves(0).unwrap();
        run.kung_fu_hit(10, 1, 1).unwrap();
        run
    }
}
