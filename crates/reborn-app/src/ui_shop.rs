//! C10 UI Reborn — Boutique, inventaire et collections.
//!
//! Layouts exprimés en pourcentage de la résolution (R14, captures 1168×730),
//! aidés du kit `ui_reborn` (`Bounds`, `grid`, `ButtonState`, `localized`,
//! `focus`). Tous les libellés viennent des clés `.LANG` existantes
//! (`Mainstore_category_*`, `MarketUnlocked`, `MarketItemUnlockLevel`,
//! `MessageInventory_Title`, `MainLottery_Button_Place`, `MessageCollection_Title`,
//! `MarketCollectionReward_Reward`, `MainMiscBuy`, `MessageCoppa_Confirm`,
//! `MessageCashConfirmYes`, `MessageCashConfirmCancel`, `MainItem_World`,
//! R13 `docs/design/ui-reborn-libelles.md`). Aucune valeur de gameplay n'est
//! codée en dur.

use super::ui_reborn::{self, draw_close, draw_panel, Bounds, ButtonState};
use super::*;

/// Nombre d'objets visibles par page de la grille boutique (3 colonnes × 2).
pub(super) const SHOP_PAGE: usize = 6;
pub(super) const SHOP_COLUMNS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StoreTab {
    Inventory,
    Collections,
}

impl StoreTab {
    pub(super) fn toggled(self) -> Self {
        match self {
            Self::Inventory => Self::Collections,
            Self::Collections => Self::Inventory,
        }
    }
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
// Boutique
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ShopLayout {
    pub title: Bounds,
    pub tabs: Bounds,
    pub tab_up: Bounds,
    pub tab_down: Bounds,
    pub tab_slots: [Bounds; 4],
    pub panel: Bounds,
    pub content: Bounds,
    pub grid: [Bounds; 6],
    pub scrollbar: Bounds,
    pub close: Bounds,
    pub detail: Bounds,
    pub detail_name: Bounds,
    pub detail_desc: Bounds,
    pub detail_buy: Bounds,
    pub detail_close: Bounds,
    pub confirm: Bounds,
    pub confirm_text: Bounds,
    pub confirm_cancel: Bounds,
    pub confirm_yes: Bounds,
    pub confirm_close: Bounds,
}

impl ShopLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        let title = area([4.1, 0.5, 22.4, 8.4]);
        let tabs = area([4.1, 9.6, 22.4, 84.9]);
        let arrow_h = (tabs.h * 0.05).max(ui_reborn::TARGET);
        let gap = tabs.h * 0.015;
        let list_y = tabs.y + arrow_h + gap;
        let list_h = (tabs.h - 2.0 * (arrow_h + gap)).max(0.0);
        let slot_h = (list_h - 3.0 * gap).max(0.0) / 4.0;
        let tab_up = Bounds {
            x: tabs.x,
            y: tabs.y,
            w: tabs.w,
            h: arrow_h,
        };
        let tab_down = Bounds {
            x: tabs.x,
            y: tabs.y + tabs.h - arrow_h,
            w: tabs.w,
            h: arrow_h,
        };
        let tab_slots = std::array::from_fn(|i| Bounds {
            x: tabs.x,
            y: list_y + i as f32 * (slot_h + gap),
            w: tabs.w,
            h: slot_h,
        });
        let panel = area([27.3, 14.2, 64.8, 76.4]);
        let close = area([89.5, 3.4, 6.3, 10.2]);
        let pad_x = panel.w * 0.03;
        let pad_y = panel.h * 0.04;
        let scrollbar_w = (panel.w * 0.014).max(1.0);
        let gap_x = panel.w * 0.02;
        let content = Bounds {
            x: panel.x + pad_x,
            y: panel.y + pad_y,
            w: (panel.w - 2.0 * pad_x - scrollbar_w - gap_x).max(0.0),
            h: (panel.h - 2.0 * pad_y).max(0.0),
        };
        let scrollbar = Bounds {
            x: panel.x + panel.w - pad_x - scrollbar_w,
            y: panel.y + pad_y,
            w: scrollbar_w,
            h: (panel.h - 2.0 * pad_y).max(0.0),
        };
        let cell_gap = content.w * 0.025;
        let cells = grid_bounds(content, SHOP_COLUMNS, 2, cell_gap);
        let grid: [Bounds; 6] = std::array::from_fn(|i| cells[i]);
        let detail = area([27.0, 20.0, 46.0, 60.0]);
        let detail_close = ui_reborn::corner(detail);
        let detail_buy = relative(detail, 0.12, 0.81, 0.76, 0.15);
        let detail_name = relative(detail, 0.06, 0.08, 0.8, 0.12);
        let detail_desc = relative(detail, 0.06, 0.54, 0.88, 0.12);
        let confirm = area([23.9, 22.2, 53.4, 32.9]);
        let confirm_close = ui_reborn::corner(confirm);
        let confirm_text = relative(confirm, 0.08, 0.12, 0.84, 0.28);
        let confirm_cancel = relative(confirm, 0.09, 0.62, 0.38, 0.27);
        let confirm_yes = relative(confirm, 0.53, 0.62, 0.38, 0.27);
        Self {
            title,
            tabs,
            tab_up,
            tab_down,
            tab_slots,
            panel,
            content,
            grid,
            scrollbar,
            close,
            detail,
            detail_name,
            detail_desc,
            detail_buy,
            detail_close,
            confirm,
            confirm_text,
            confirm_cancel,
            confirm_yes,
            confirm_close,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ShopCardLayout {
    pub card: Bounds,
    pub name: Bounds,
    pub art: Bounds,
    pub info: Bounds,
    pub price: Bounds,
    pub badge: Bounds,
}

impl ShopCardLayout {
    pub(super) fn from_cell(cell: Bounds) -> Self {
        let name = relative(cell, 0.05, 0.04, 0.9, 0.16);
        let art = relative(cell, 0.06, 0.22, 0.68, 0.49);
        let price = relative(cell, 0.02, 0.74, 0.96, 0.25);
        let side = ui_reborn::TARGET;
        let info = Bounds {
            x: cell.x + cell.w * 0.86 - side * 0.5,
            y: cell.y + cell.h * 0.73 - side,
            w: side,
            h: side,
        };
        let badge = relative(cell, 0.05, 0.22, 0.9, 0.12);
        Self {
            card: cell,
            name,
            art,
            info,
            price,
            badge,
        }
    }
}

/// Fenêtre de défilement : garde `selected` visible dans une page.
pub(super) fn scroll_to_show(start: usize, selected: usize, total: usize, page: usize) -> usize {
    let max_start = total.saturating_sub(page);
    let start = start.min(max_start);
    if selected >= start + page {
        (selected + 1 - page).min(max_start)
    } else if selected < start {
        selected.min(max_start)
    } else {
        start
    }
}

/// Défilement par rangées de colonnes, borné au contenu.
pub(super) fn scroll_by(
    start: usize,
    rows: i32,
    total: usize,
    page: usize,
    columns: usize,
) -> usize {
    let max_start = total.saturating_sub(page);
    let step = columns.max(1);
    let next = if rows >= 0 {
        start.saturating_add(step.saturating_mul(rows as usize))
    } else {
        start.saturating_sub(step.saturating_mul(rows.unsigned_abs() as usize))
    };
    next.min(max_start)
}

/// Fenêtre d'articles visible dans la grille : bornée au contenu, sans page
/// vide au-delà de la dernière entrée. La dernière page est ancrée sur la fin
/// de la liste (`start = total - page`), la première page peut être incomplète
/// quand `total < page`.
pub(super) fn shop_page_window(total: usize, scroll: usize, page: usize) -> std::ops::Range<usize> {
    if total == 0 || page == 0 {
        return 0..0;
    }
    let start = scroll.min(total.saturating_sub(page));
    let end = (start + page).min(total);
    start..end
}

/// Premier onglet visible dans la colonne de catégories : l'onglet actif
/// reste toujours dans la fenêtre `visible` (0 si tout tient à l'écran).
pub(super) fn tab_window(active: usize, total: usize, visible: usize) -> usize {
    if visible == 0 || total <= visible {
        return 0;
    }
    if active >= visible {
        (active + 1 - visible).min(total - visible)
    } else {
        0
    }
}

/// Articles d'un onglet de la boutique (filtre par `shop_category`).
pub(super) fn category_items(shop: &[String], category: usize) -> Vec<&String> {
    shop.iter()
        .filter(|name| shop_category(name) == category)
        .collect()
}

/// État d'affichage d'une entrée de boutique.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ShopEntryStatus {
    /// Libellé de prix (séparateur de milliers, jamais de crochets).
    pub price: String,
    /// Entrée désactivée : aucun achat possible.
    pub locked: bool,
    /// Motif affiché sur la carte et la fiche ; `None` si achetable.
    pub reason: Option<String>,
}

/// Motif localisé d'une entrée sans devis (aucun débit possible) ; jamais de
/// chaîne en dur : `MessageItemIsLocked`, sinon `MarketItemSoldOut`, sinon le
/// repli localisé `MessageQuestionMark`.
pub(super) fn unavailable_label(lang: &HashMap<String, String>) -> String {
    ui_reborn::localized(lang, "MessageItemIsLocked")
        .or_else(|| ui_reborn::localized(lang, "MarketItemSoldOut"))
        .unwrap_or_else(|| label(lang, "MessageQuestionMark", "?"))
}

/// Libellé localisé d'une liste vide (catégorie sans article, inventaire vide).
pub(super) fn empty_list_label(lang: &HashMap<String, String>) -> String {
    ui_reborn::localized(lang, "MessageCollectionItemLocked")
        .unwrap_or_else(|| label(lang, "MessageQuestionMark", "?"))
}

/// État d'une entrée de boutique : prix effectif, verrouillage et motif. Un
/// refus de déblocage ou un devis indisponible désactive l'achat et affiche
/// toujours un motif localisé (jamais de libellé technique).
pub(super) fn entry_status(
    lang: &HashMap<String, String>,
    ql: Option<&QuestLog>,
    refusal: Option<&UnlockRefusal>,
    quote: Option<u64>,
    listed: Option<u32>,
) -> ShopEntryStatus {
    let locked = refusal.is_some() || quote.is_none();
    let price = shop_price_label(quote, listed, refusal.is_some());
    let reason = match refusal {
        Some(refusal) => Some(match refusal_level(refusal) {
            Some(required) => {
                lock_badge(lang, required).unwrap_or_else(|| unlock_refusal_text(refusal, lang, ql))
            }
            None => unlock_refusal_text(refusal, lang, ql),
        }),
        None if quote.is_none() => Some(unavailable_label(lang)),
        None => None,
    };
    ShopEntryStatus {
        price,
        locked,
        reason,
    }
}

/// Compteur « X/Y Unlocked » composé (R13 §4 : seule `MarketUnlocked` existe).
pub(super) fn unlocked_counter(
    lang: &HashMap<String, String>,
    unlocked: usize,
    total: usize,
) -> Option<String> {
    let word = ui_reborn::localized(lang, "MarketUnlocked")?;
    Some(format!("{unlocked}/{total} {word}"))
}

/// Badge de déblocage `MarketItemUnlockLevel` (« Level %i » / « Niveau %i »).
pub(super) fn lock_badge(lang: &HashMap<String, String>, required: u32) -> Option<String> {
    let raw = lang.get("MarketItemUnlockLevel")?;
    format_lang(raw, lang, &[required.to_string()])
}

/// Description localisée d'un objet via `MainItem_World` (« This is a(n) %s item. »),
/// sans jamais afficher l'identifiant technique.
pub(super) fn item_description(lang: &HashMap<String, String>, name: &str) -> Option<String> {
    let raw = lang.get("MainItem_World")?;
    format_lang(raw, lang, &[name.to_string()])
}

/// Nom localisé d'une collection ; repli sur le libellé générique localisé.
pub(super) fn collection_label(lang: &HashMap<String, String>, key: &str) -> String {
    ui_reborn::localized(lang, key).unwrap_or_else(|| label(lang, "MessageQuestionMark", "?"))
}

/// Éléments en stock dans l'inventaire (`IceAgeInventory` → `Commerce::stock`),
/// triés par nom pour un affichage déterministe.
pub(super) fn inventory_items(sim: &Simulation<'_>, catalog: &Catalog) -> Vec<(String, u32)> {
    let mut items: Vec<(String, u32)> = catalog
        .elements
        .keys()
        .filter_map(|name| {
            let count = sim.stock(name);
            (count > 0).then(|| (name.clone(), count))
        })
        .collect();
    items.sort_by(|a, b| a.0.cmp(&b.0));
    items
}

pub(super) fn category_unlocked(
    shop: &[String],
    tables: &ProgressionTables,
    level: u32,
    category: usize,
) -> (usize, usize) {
    let mut total = 0usize;
    let mut unlocked = 0usize;
    for name in category_items(shop, category) {
        total += 1;
        if shop_unlock_refusal(tables, name, level).is_none() {
            unlocked += 1;
        }
    }
    (unlocked, total)
}

// =====================================================================
// Inventaire / collections
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StoreFrame {
    pub inventory_tab: Bounds,
    pub collections_tab: Bounds,
    pub outer: Bounds,
    pub close: Bounds,
}

impl StoreFrame {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        Self {
            inventory_tab: area([7.4, 4.1, 36.0, 11.0]),
            collections_tab: area([44.5, 4.1, 37.3, 11.0]),
            outer: area([6.0, 3.2, 86.8, 91.0]),
            close: area([89.0, 7.5, 6.5, 10.3]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct InventoryCardLayout {
    pub card: Bounds,
    pub name: Bounds,
    pub art: Bounds,
    pub qty: Bounds,
    pub place: Bounds,
}

impl InventoryCardLayout {
    pub(super) fn from_cell(cell: Bounds) -> Self {
        Self {
            card: cell,
            name: relative(cell, 0.05, 0.03, 0.9, 0.16),
            art: relative(cell, 0.1, 0.2, 0.8, 0.37),
            qty: relative(cell, 0.1, 0.58, 0.8, 0.12),
            place: relative(cell, 0.02, 0.72, 0.96, 0.27),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct InventoryLayout {
    pub frame: StoreFrame,
    pub panel: Bounds,
    pub cards: [Bounds; 8],
}

impl InventoryLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let frame = StoreFrame::new(width, height);
        let panel = Bounds::percent(width, height, [7.2, 19.3, 84.5, 74.0]);
        let inner = relative(panel, 0.03, 0.04, 0.94, 0.92);
        let gap = inner.w * 0.022;
        let cells = grid_bounds(inner, 4, 2, gap);
        let cards: [Bounds; 8] = std::array::from_fn(|i| cells[i]);
        Self {
            frame,
            panel,
            cards,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CollectionCardLayout {
    pub card: Bounds,
    pub name: Bounds,
    pub status: Bounds,
}

impl CollectionCardLayout {
    pub(super) fn from_cell(cell: Bounds) -> Self {
        Self {
            card: cell,
            name: relative(cell, 0.05, 0.05, 0.9, 0.3),
            status: relative(cell, 0.2, 0.45, 0.6, 0.4),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CollectionsLayout {
    pub frame: StoreFrame,
    pub panel: Bounds,
    pub list: Bounds,
    pub list_rows: [Bounds; 5],
    pub detail: Bounds,
    pub name: Bounds,
    pub desc: Bounds,
    pub progress: Bounds,
    pub progress_bar: Bounds,
    pub animal_cards: [Bounds; 4],
    pub reward_bar: Bounds,
    pub reward_label: Bounds,
    pub reward_coins: Bounds,
    pub reward_acorns: Bounds,
}

impl CollectionsLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let frame = StoreFrame::new(width, height);
        let panel = Bounds::percent(width, height, [7.2, 19.7, 84.5, 51.0]);
        let list = relative(panel, 0.025, 0.06, 0.28, 0.88);
        let row_gap = list.h * 0.015;
        let row_h = (list.h - 4.0 * row_gap).max(0.0) / 5.0;
        let list_rows = std::array::from_fn(|i| Bounds {
            x: list.x,
            y: list.y + i as f32 * (row_h + row_gap),
            w: list.w,
            h: row_h,
        });
        let detail = relative(panel, 0.33, 0.06, 0.645, 0.88);
        let name = relative(detail, 0.04, 0.02, 0.92, 0.14);
        let desc = relative(detail, 0.04, 0.17, 0.92, 0.14);
        let progress = relative(detail, 0.04, 0.33, 0.92, 0.1);
        let progress_bar = relative(detail, 0.04, 0.44, 0.92, 0.05);
        let cards_area = relative(detail, 0.02, 0.53, 0.96, 0.44);
        let gap = cards_area.w * 0.03;
        let cells = grid_bounds(cards_area, 4, 1, gap);
        let animal_cards: [Bounds; 4] = std::array::from_fn(|i| cells[i]);
        let reward_bar = Bounds::percent(width, height, [6.4, 74.0, 85.8, 10.7]);
        let reward_label = relative(reward_bar, 0.02, 0.15, 0.2, 0.7);
        let reward_coins = relative(reward_bar, 0.24, 0.15, 0.3, 0.7);
        let reward_acorns = relative(reward_bar, 0.56, 0.15, 0.3, 0.7);
        Self {
            frame,
            panel,
            list,
            list_rows,
            detail,
            name,
            desc,
            progress,
            progress_bar,
            animal_cards,
            reward_bar,
            reward_label,
            reward_coins,
            reward_acorns,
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

fn draw_button(
    ui: &Ui<'_, '_>,
    bounds: Bounds,
    label: Option<&str>,
    primary: bool,
    enabled: bool,
    fx: Effect,
) {
    let a = fx.alpha;
    let state = hovered_state(ui, bounds);
    ui_reborn::action(ui, bounds, primary, enabled, state, a);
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

fn draw_check(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let green = with_alpha(ui_reborn::GREEN, fx.alpha);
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

fn draw_info(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let radius = pixel.w.min(pixel.h) * 0.42;
    let green = with_alpha(ui_reborn::GREEN, fx.alpha);
    let white = with_alpha(WHITE, fx.alpha);
    draw_circle(cx, cy, radius, green);
    draw_circle_lines(cx, cy, radius, 1.5, white);
    let dot = (radius * 0.16).max(1.0);
    draw_circle(cx, cy - radius * 0.42, dot, white);
    draw_line(
        cx,
        cy - radius * 0.1,
        cx,
        cy + radius * 0.5,
        dot * 1.6,
        white,
    );
}

fn draw_chevron(ui: &Ui<'_, '_>, bounds: Bounds, up: bool, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let w = pixel.w * 0.24;
    let h = pixel.h * 0.22;
    let white = with_alpha(WHITE, fx.alpha);
    let thickness = (pixel.h * 0.12).max(1.5);
    if up {
        draw_line(cx - w, cy + h * 0.5, cx, cy - h * 0.5, thickness, white);
        draw_line(cx, cy - h * 0.5, cx + w, cy + h * 0.5, thickness, white);
    } else {
        draw_line(cx - w, cy - h * 0.5, cx, cy + h * 0.5, thickness, white);
        draw_line(cx, cy + h * 0.5, cx + w, cy - h * 0.5, thickness, white);
    }
}

fn draw_currency(
    ui: &Ui<'_, '_>,
    bounds: Bounds,
    acorn: bool,
    amount: &str,
    ink: Color,
    fx: Effect,
) {
    let pixel = ui.pixel_rect(bounds.rect());
    let radius = pixel.w.min(pixel.h) * 0.3;
    let cx = pixel.x + radius * 1.1;
    let cy = pixel.y + pixel.h * 0.5;
    let fallback = if acorn {
        rgba(170, 116, 60, 255)
    } else {
        rgba(255, 196, 48, 255)
    };
    ui.skin
        .currency(acorn, cx, cy, radius, with_alpha(fallback, fx.alpha));
    let text_area = Bounds {
        x: bounds.x + bounds.h.min(bounds.w) * 0.74,
        y: bounds.y,
        w: (bounds.w - bounds.h.min(bounds.w) * 0.74).max(0.0),
        h: bounds.h,
    };
    text_in(
        ui,
        text_area,
        amount,
        0.72,
        with_alpha(ink, fx.alpha),
        Align::Left,
        fx,
    );
}

fn refusal_level(refusal: &UnlockRefusal) -> Option<u32> {
    match refusal {
        UnlockRefusal::LevelTooLow { required, .. } => Some(*required),
        _ => None,
    }
}

// Centrer la pose entière, y compris les modules situés avant son origine.
fn preview_transform(src: Rect, dst: Rect) -> Option<(Vec2, f32)> {
    if src.w <= 0. || src.h <= 0. || dst.w <= 0. || dst.h <= 0. {
        return None;
    }
    let scale = (dst.w / src.w).min(dst.h / src.h);
    Some((dst.center() - src.center() * scale, scale))
}

fn preview(ui: &Ui<'_, '_>, world: &mut World, name: &str, area: Bounds, fx: Effect) -> bool {
    let Some(sprite) = world.resolve(name) else {
        return false;
    };
    let Some(atlas) = render_atlas(ui.atlases, &world.extra, sprite.sheet) else {
        return false;
    };
    let item = Item::new(
        Content::Animation {
            atlas,
            index: sprite.anim,
            elapsed_ms: 0,
            tick_ms: WORLD_TICK_MS,
            plays: 0,
        },
        [0., 0.],
    );
    let mut draws = compose(ui.view, &[item]);
    let Some(src) = draws
        .iter()
        .map(|d| {
            let r = d.destination;
            Rect::new(r.origin[0], r.origin[1], r.size[0], r.size[1])
        })
        .reduce(|a, b| a.combine_with(b))
    else {
        return false;
    };
    let Some((offset, scale)) = preview_transform(src, ui.pixel_rect(area.rect())) else {
        return false;
    };
    for d in &mut draws {
        let r = &mut d.destination;
        r.origin = [
            r.origin[0] * scale + offset.x,
            r.origin[1] * scale + offset.y,
        ];
        r.size = [r.size[0] * scale, r.size[1] * scale];
    }
    flush_draws(
        ui.atlases,
        &world.extra,
        &draws,
        with_alpha(WHITE, fx.alpha),
    );
    true
}

/// Écran Boutique : onglets latéraux, grille 3×2, prix avec séparateur de
/// milliers, badge de déblocage, détail localisé et confirmation d'achat.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_shop(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    sess: &Session,
    world: &mut World,
    catalog: &Catalog,
    prog_tables: &ProgressionTables,
    shop: &[String],
    shop_prices: &HashMap<String, u32>,
    categories: &[String],
    shop_cat: usize,
    shop_idx: usize,
    shop_scroll: usize,
    detail_open: bool,
    confirming: bool,
    fx: Effect,
    debug: bool,
) {
    let layout = ShopLayout::new(ui.w, ui.h);
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let gold = with_alpha(rgba(255, 214, 90, 255), a);
    let dark = with_alpha(rgba(28, 110, 156, 255), a);
    let dim = with_alpha(rgba(170, 190, 215, 255), a);
    let modal = detail_open || confirming;
    draw_panel(ui, layout.title, with_alpha(ui_reborn::ICE, a), white);
    ui_reborn::balances(ui, sess, fx);

    if let Some(title) = ui_reborn::localized(ui.lang, "MessageHUD_Tools_Shop") {
        text_in(ui, layout.title, &title, 1.0, white, Align::Center, fx);
    }
    if !modal {
        hits.add(layout.close.rect(), Selection::Close);
    }

    // Onglets latéraux : 4 visibles, défilement autour de l'onglet actif.
    let level = sess.simulation().game().level;
    let ql = sess.simulation().quests();
    let tab_count = categories.len().max(1);
    let visible_tabs = layout.tab_slots.len().min(tab_count);
    let tab_start = tab_window(shop_cat, tab_count, visible_tabs);
    // Chevrons désactivés (aucune zone de touche) quand tous les onglets
    // tiennent dans la colonne.
    let tabs_scrollable = tab_count > visible_tabs;
    draw_panel(
        ui,
        layout.tabs,
        with_alpha(ui_reborn::ICE, a),
        with_alpha(WHITE, a * 0.8),
    );
    if tabs_scrollable {
        if !modal {
            hits.add(layout.tab_up.rect(), Selection::TabUp);
            hits.add(layout.tab_down.rect(), Selection::TabDown);
        }
        draw_chevron(ui, layout.tab_up, true, fx);
        draw_chevron(ui, layout.tab_down, false, fx);
    } else {
        let dim_fx = Effect {
            alpha: a * 0.35,
            ..fx
        };
        draw_chevron(ui, layout.tab_up, true, dim_fx);
        draw_chevron(ui, layout.tab_down, false, dim_fx);
    }
    for (slot, bounds) in layout.tab_slots.iter().enumerate() {
        if slot >= visible_tabs {
            break;
        }
        let category = tab_start + slot;
        if category >= categories.len() {
            break;
        }
        let active = category == shop_cat;
        let fill = if active {
            ui_reborn::SHOP
        } else {
            rgba(35, 150, 200, 245)
        };
        if !modal {
            hits.add(bounds.rect(), Selection::Category(category));
        }
        ui.rectangle(bounds.rect(), with_alpha(fill, a));
        ui.outline(bounds.rect(), 1.5, with_alpha(WHITE, a * 0.7));
        let label_height = bounds.h * 0.55;
        let label_area = Bounds {
            x: bounds.x + 2.0,
            y: bounds.y,
            w: bounds.w - 4.0,
            h: label_height,
        };
        text_in(
            ui,
            label_area,
            &categories[category],
            0.62,
            white,
            Align::Center,
            fx,
        );
        let (unlocked, total) = category_unlocked(shop, prog_tables, level, category);
        if let Some(counter) = unlocked_counter(ui.lang, unlocked, total) {
            let counter_area = Bounds {
                x: bounds.x + 2.0,
                y: bounds.y + label_height,
                w: bounds.w - 4.0,
                h: bounds.h - label_height,
            };
            text_in(ui, counter_area, &counter, 0.4, white, Align::Center, fx);
        }
    }

    draw_panel(
        ui,
        layout.panel,
        with_alpha(ui_reborn::SHOP, a),
        with_alpha(rgba(14, 18, 18, 160), a),
    );

    let items = category_items(shop, shop_cat);
    if items.is_empty() {
        let text = empty_list_label(ui.lang);
        text_in(ui, layout.content, &text, 0.6, white, Align::Center, fx);
    }
    let window = shop_page_window(items.len(), shop_scroll, SHOP_PAGE);
    let start = window.start;
    for (slot, cell) in layout.grid.iter().enumerate() {
        let index = start + slot;
        if !window.contains(&index) {
            break;
        }
        let Some(name) = items.get(index).copied() else {
            break;
        };
        let card = ShopCardLayout::from_cell(*cell);
        let selected = index == shop_idx;
        if !modal {
            hits.add(card.card.rect(), Selection::Row(index));
        }
        ui.rectangle(card.card.rect(), with_alpha(ui_reborn::CARD, a));
        ui.outline(
            card.card.rect(),
            if selected { 2.5 } else { 1.5 },
            if selected {
                gold
            } else {
                with_alpha(rgba(14, 18, 18, 80), a)
            },
        );
        let loc = element_label(ui.lang, Some(catalog), name);
        text_in(ui, card.name, &loc, 0.62, dark, Align::Center, fx);
        preview(ui, world, name, card.art, fx);
        draw_info(ui, card.info, fx);
        if !modal {
            hits.add(card.info.rect(), Selection::Info(index));
        }
        let refusal = shop_unlock_refusal(prog_tables, name, level);
        let quote = item_cost(sess.simulation(), name).map(|(_, amount)| amount);
        let listed = shop_prices.get(name).copied();
        let status = entry_status(ui.lang, Some(ql), refusal.as_ref(), quote, listed);
        ui_reborn::action(
            ui,
            card.price,
            true,
            !status.locked,
            hovered_state(ui, card.price),
            a,
        );
        if !modal && !status.locked {
            hits.add(card.price.rect(), Selection::Buy(index));
        }
        let acorn = item_cost(sess.simulation(), name)
            .map(|(slot, _)| slot != 0)
            .unwrap_or(false);
        if !status.price.is_empty() {
            draw_currency(ui, card.price, acorn, &status.price, WHITE, fx);
        }
        // Entrée indisponible : cadenas et motif localisé (niveau requis,
        // condition non décodée ou devis indisponible).
        if let Some(reason) = status.reason.as_deref() {
            ui.rectangle(card.badge.rect(), with_alpha(rgba(14, 72, 130, 220), a));
            let lock_area = Bounds {
                x: card.badge.x + 2.0,
                y: card.badge.y,
                w: card.badge.h,
                h: card.badge.h,
            };
            draw_lock(ui, lock_area, fx);
            let text_area = Bounds {
                x: lock_area.x + lock_area.w,
                y: card.badge.y,
                w: (card.badge.w - lock_area.w - 2.0).max(0.0),
                h: card.badge.h,
            };
            text_in(ui, text_area, reason, 0.44, white, Align::Left, fx);
        }
    }
    // Barre de défilement des fiches (molette) et compteur de page.
    ui.rectangle(
        layout.scrollbar.rect(),
        with_alpha(rgba(14, 72, 130, 160), a),
    );
    let page = SHOP_PAGE;
    if items.len() > page && layout.scrollbar.h > 0.0 {
        let max_start = items.len().saturating_sub(page);
        let fraction = start as f32 / max_start.max(1) as f32;
        let thumb_h = (layout.scrollbar.h * page as f32 / items.len() as f32).max(4.0);
        let travel = (layout.scrollbar.h - thumb_h).max(0.0);
        let thumb = Bounds {
            x: layout.scrollbar.x,
            y: layout.scrollbar.y + travel * fraction,
            w: layout.scrollbar.w,
            h: thumb_h,
        };
        ui.rectangle(thumb.rect(), gold);
    }

    draw_close(ui, layout.close, fx);
    // Fiche détail localisée.
    if detail_open {
        if let Some(name) = items.get(shop_idx).copied() {
            ui.rectangle(
                Rect::new(0.0, 0.0, ui.w, ui.h),
                with_alpha(rgba(14, 18, 18, 120), a),
            );
            draw_panel(
                ui,
                layout.detail,
                with_alpha(rgba(241, 241, 241, 252), a),
                with_alpha(ui_reborn::SHOP, a),
            );
            let loc = element_label(ui.lang, Some(catalog), name);
            text_in(ui, layout.detail_name, &loc, 0.85, dark, Align::Center, fx);
            preview(
                ui,
                world,
                name,
                relative(layout.detail, 0.12, 0.21, 0.76, 0.31),
                fx,
            );
            if let Some(desc) = item_description(ui.lang, &loc) {
                text_in(ui, layout.detail_desc, &desc, 0.55, dark, Align::Left, fx);
            }
            let refusal = shop_unlock_refusal(prog_tables, name, level);
            let quote = item_cost(sess.simulation(), name).map(|(_, amount)| amount);
            let listed = shop_prices.get(name).copied();
            let status = entry_status(ui.lang, Some(ql), refusal.as_ref(), quote, listed);
            if let Some(reason) = status.reason.as_deref() {
                let badge_area = relative(layout.detail, 0.08, 0.68, 0.84, 0.1);
                draw_lock(ui, relative(badge_area, 0., 0., 0.10, 1.), fx);
                text_in(
                    ui,
                    relative(badge_area, 0.12, 0., 0.88, 1.),
                    reason,
                    0.55,
                    dark,
                    Align::Left,
                    fx,
                );
            }
            let buy_label = ui_reborn::localized(ui.lang, "MainMiscBuy");
            let buy_enabled = !status.locked;
            // Le bouton reste libellé même désactivé : le motif est visible
            // au-dessus et l'état inactif est explicite.
            draw_button(
                ui,
                layout.detail_buy,
                buy_label.as_deref(),
                true,
                buy_enabled,
                fx,
            );
            if !confirming {
                if buy_enabled {
                    hits.add(layout.detail_buy.rect(), Selection::Buy(shop_idx));
                }
                hits.add(layout.detail_close.rect(), Selection::DetailClose);
            }
            draw_close(ui, layout.detail_close, fx);
        }
    }

    // Modale de confirmation d'achat (PC-11, gabarit #24).
    if confirming {
        ui.rectangle(
            Rect::new(0.0, 0.0, ui.w, ui.h),
            with_alpha(rgba(14, 18, 18, 140), a),
        );
        draw_panel(
            ui,
            layout.confirm,
            with_alpha(ui_reborn::GREEN, a),
            with_alpha(WHITE, a),
        );
        let item_name = items
            .get(shop_idx)
            .copied()
            .map(|name| element_label(ui.lang, Some(catalog), name))
            .unwrap_or_default();
        let text = match ui_reborn::localized(ui.lang, "MessageCoppa_Confirm") {
            Some(confirm) if !item_name.is_empty() => format!("{confirm} : {item_name}"),
            Some(confirm) => confirm,
            None => item_name,
        };
        text_in(
            ui,
            layout.confirm_text,
            &text,
            0.75,
            white,
            Align::Center,
            fx,
        );
        let yes = ui_reborn::localized(ui.lang, "MessageCashConfirmYes");
        let cancel = ui_reborn::localized(ui.lang, "MessageCashConfirmCancel");
        draw_button(
            ui,
            layout.confirm_cancel,
            cancel.as_deref(),
            false,
            true,
            fx,
        );
        draw_button(ui, layout.confirm_yes, yes.as_deref(), true, true, fx);
        hits.add(layout.confirm_cancel.rect(), Selection::Cancel);
        hits.add(layout.confirm_yes.rect(), Selection::Confirm);
        hits.add(layout.confirm_close.rect(), Selection::Cancel);
        draw_close(ui, layout.confirm_close, fx);
    }

    if debug {
        let line = format!(
            "[C10] boutique cat={} idx={} scroll={} detail={} confirm={}",
            shop_cat, shop_idx, start, detail_open, confirming
        );
        text_in(
            ui,
            Bounds {
                x: layout.title.x,
                y: layout.tabs.y + layout.tabs.h - 14.0,
                w: layout.tabs.w,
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

fn draw_store_tabs(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    frame: StoreFrame,
    active: StoreTab,
    fx: Effect,
) {
    let a = fx.alpha;
    let dark = with_alpha(rgba(28, 110, 156, 255), a);
    draw_panel(
        ui,
        frame.outer,
        with_alpha(ui_reborn::CARD, a),
        with_alpha(rgba(14, 18, 18, 100), a),
    );
    for (bounds, tab, key) in [
        (
            frame.inventory_tab,
            StoreTab::Inventory,
            "MessageInventory_Title",
        ),
        (
            frame.collections_tab,
            StoreTab::Collections,
            "MessageCollection_Title",
        ),
    ] {
        let selected = active == tab;
        let fill = if selected {
            rgba(255, 255, 255, 252)
        } else {
            rgba(214, 232, 246, 240)
        };
        ui.rectangle(bounds.rect(), with_alpha(fill, a));
        ui.outline(bounds.rect(), 1.5, with_alpha(rgba(35, 150, 200, 255), a));
        if let Some(label) = ui_reborn::localized(ui.lang, key) {
            text_in(ui, bounds, &label, 0.82, dark, Align::Center, fx);
        }
        let selection = match tab {
            StoreTab::Inventory => Selection::InventoryTab,
            StoreTab::Collections => Selection::CollectionsTab,
        };
        hits.add(bounds.rect(), selection);
    }
    hits.add(frame.close.rect(), Selection::Close);
    draw_close(ui, frame.close, fx);
}

/// Écran Inventaire / Collections : onglets horizontaux, quantités et bouton
/// `Place` pour l'inventaire, progression, récompenses et icônes d'état
/// (coche verte / cadenas, plus de marqueur `[x]`) pour les collections.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_collections(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    sess: &Session,
    world: &mut World,
    catalog: &Catalog,
    tab: StoreTab,
    coll_sel: usize,
    inv_sel: usize,
    fx: Effect,
    debug: bool,
) {
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let dark = with_alpha(rgba(28, 110, 156, 255), a);
    let gold = with_alpha(rgba(255, 214, 90, 255), a);

    match tab {
        StoreTab::Inventory => {
            let layout = InventoryLayout::new(ui.w, ui.h);
            draw_store_tabs(hits, ui, layout.frame, tab, fx);
            draw_panel(
                ui,
                layout.panel,
                with_alpha(ui_reborn::SHOP, a),
                with_alpha(rgba(14, 18, 18, 120), a),
            );
            let items = inventory_items(sess.simulation(), catalog);
            if items.is_empty() {
                let text = empty_list_label(ui.lang);
                text_in(ui, layout.panel, &text, 0.6, white, Align::Center, fx);
            }
            let page = layout.cards.len();
            let row = inv_sel / 4;
            let start_row = if items.len() > page {
                row.saturating_sub(1)
            } else {
                0
            };
            let window = shop_page_window(items.len(), start_row * 4, page);
            let start = window.start;
            let place_label = ui_reborn::localized(ui.lang, "MainLottery_Button_Place");
            for (slot, cell) in layout.cards.iter().enumerate() {
                let index = start + slot;
                if !window.contains(&index) {
                    break;
                }
                let Some((name, count)) = items.get(index) else {
                    break;
                };
                let card = InventoryCardLayout::from_cell(*cell);
                let selected = index == inv_sel;
                hits.add(card.card.rect(), Selection::Row(index));
                ui.rectangle(card.card.rect(), with_alpha(ui_reborn::CARD, a));
                ui.outline(
                    card.card.rect(),
                    if selected { 2.5 } else { 1.5 },
                    if selected {
                        gold
                    } else {
                        with_alpha(rgba(14, 18, 18, 80), a)
                    },
                );
                let loc = element_label(ui.lang, Some(catalog), name);
                text_in(ui, card.name, &loc, 0.6, dark, Align::Center, fx);
                preview(ui, world, name, card.art, fx);
                let qty = format!("x{count}");
                text_in(ui, card.qty, &qty, 0.62, dark, Align::Center, fx);
                draw_button(ui, card.place, place_label.as_deref(), true, true, fx);
                hits.add(card.place.rect(), Selection::Place(index));
            }
            if debug {
                let line = format!("[C10] inventaire {} objet(s) sel={}", items.len(), inv_sel);
                text_in(
                    ui,
                    Bounds {
                        x: layout.panel.x,
                        y: layout.panel.y + layout.panel.h - 14.0,
                        w: layout.panel.w,
                        h: 12.0,
                    },
                    &line,
                    0.35,
                    white,
                    Align::Center,
                    fx,
                );
            }
        }
        StoreTab::Collections => {
            let layout = CollectionsLayout::new(ui.w, ui.h);
            draw_store_tabs(hits, ui, layout.frame, tab, fx);
            draw_panel(
                ui,
                layout.panel,
                with_alpha(ui_reborn::SHOP, a),
                with_alpha(rgba(14, 18, 18, 120), a),
            );
            draw_panel(
                ui,
                layout.reward_bar,
                with_alpha(ui_reborn::CARD, a),
                with_alpha(rgba(14, 18, 18, 100), a),
            );
            let defs = sess.collections().defs();
            let selected = coll_sel.min(defs.len().saturating_sub(1));
            let page = layout.list_rows.len();
            let start = scroll_to_show(0, selected, defs.len(), page);
            for (slot, row_bounds) in layout.list_rows.iter().enumerate() {
                let index = start + slot;
                let Some(def) = defs.get(index) else {
                    break;
                };
                let is_selected = index == selected;
                hits.add(row_bounds.rect(), Selection::Row(index));
                if is_selected {
                    ui.rectangle(row_bounds.rect(), with_alpha(rgba(255, 214, 90, 220), a));
                }
                let marker = Bounds {
                    x: row_bounds.x + 2.0,
                    y: row_bounds.y + row_bounds.h * 0.1,
                    w: row_bounds.h * 0.8,
                    h: row_bounds.h * 0.8,
                };
                if sess.collections().is_complete(&def.name) {
                    draw_check(ui, marker, fx);
                } else {
                    draw_lock(ui, marker, fx);
                }
                let name = collection_label(ui.lang, &def.loc_name);
                let text_area = Bounds {
                    x: marker.x + marker.w,
                    y: row_bounds.y,
                    w: (row_bounds.w - marker.w - 4.0).max(0.0),
                    h: row_bounds.h,
                };
                text_in(
                    ui,
                    text_area,
                    &name,
                    0.5,
                    if is_selected { dark } else { white },
                    Align::Left,
                    fx,
                );
            }
            if let Some(def) = defs.get(selected) {
                let states = sess.collections().slot_states(&def.name);
                let (present, total) = collection_progress(states, def.animals.len());
                let name = collection_label(ui.lang, &def.loc_name);
                text_in(ui, layout.name, &name, 0.85, white, Align::Center, fx);
                if let Some(desc) = ui_reborn::localized(ui.lang, &def.loc_desc) {
                    text_in(ui, layout.desc, &desc, 0.52, white, Align::Center, fx);
                }
                let progress_text = format!("{present}/{total}");
                text_in(
                    ui,
                    layout.progress,
                    &progress_text,
                    0.62,
                    white,
                    Align::Center,
                    fx,
                );
                ui.rectangle(
                    layout.progress_bar.rect(),
                    with_alpha(rgba(14, 72, 130, 180), a),
                );
                let fraction = if total == 0 {
                    0.0
                } else {
                    present as f32 / total as f32
                };
                let fill = Bounds {
                    x: layout.progress_bar.x,
                    y: layout.progress_bar.y,
                    w: layout.progress_bar.w * fraction.clamp(0.0, 1.0),
                    h: layout.progress_bar.h,
                };
                ui.rectangle(fill.rect(), with_alpha(ui_reborn::GREEN, a));
                let complete_state = reborn_formats::collections::SLOT_COMPLETE_STATE;
                for (slot, animal) in def.animals.iter().enumerate().take(4) {
                    let cell = layout.animal_cards[slot];
                    let card = CollectionCardLayout::from_cell(cell);
                    ui.rectangle(card.card.rect(), with_alpha(ui_reborn::CARD, a));
                    ui.outline(card.card.rect(), 1.5, with_alpha(rgba(14, 18, 18, 80), a));
                    let loc = element_label(ui.lang, Some(catalog), animal);
                    text_in(ui, card.name, &loc, 0.55, dark, Align::Center, fx);
                    let done = states.map(|s| s[slot] == complete_state).unwrap_or(false);
                    let art = relative(cell, 0.07, 0.34, 0.86, 0.6);
                    let status = if preview(ui, world, animal, art, fx) {
                        relative(cell, 0.7, 0.65, 0.28, 0.32)
                    } else {
                        card.status
                    };
                    if done {
                        draw_check(ui, status, fx);
                    } else {
                        draw_lock(ui, status, fx);
                    }
                }
                if let Some(reward_label) =
                    ui_reborn::localized(ui.lang, "MarketCollectionReward_Reward").or_else(|| {
                        ui_reborn::localized(ui.lang, "MessageCollectionComplete_Reward")
                    })
                {
                    text_in(
                        ui,
                        layout.reward_label,
                        &reward_label,
                        0.62,
                        dark,
                        Align::Left,
                        fx,
                    );
                }
                let coins = scene_ui::counter(def.reward);
                let acorns = scene_ui::counter(def.acorns());
                draw_currency(ui, layout.reward_coins, false, &coins, ui_reborn::INK, fx);
                draw_currency(ui, layout.reward_acorns, true, &acorns, ui_reborn::INK, fx);
            }
            if debug {
                let line = format!(
                    "[C10] collections {} entree(s) sel={}",
                    defs.len(),
                    selected
                );
                text_in(
                    ui,
                    Bounds {
                        x: layout.panel.x,
                        y: layout.panel.y + layout.panel.h - 12.0,
                        w: layout.panel.w,
                        h: 10.0,
                    },
                    &line,
                    0.3,
                    white,
                    Align::Center,
                    fx,
                );
            }
        }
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

    #[test]
    fn preview_preserves_aspect_and_centers_negative_origins() {
        let src = Rect::new(-70., -90., 100., 50.);
        let dst = Rect::new(220., 120., 80., 90.);
        let (offset, scale) = preview_transform(src, dst).unwrap();
        assert_eq!(scale, 0.8);
        assert_eq!(src.center() * scale + offset, dst.center());
        assert!(preview_transform(Rect::default(), dst).is_none());
    }

    #[test]
    fn shop_layout_fits_reference_and_window_sizes() {
        for (width, height) in [(938.0, 522.0), (1280.0, 720.0)] {
            let layout = ShopLayout::new(width, height);
            for bounds in [
                layout.title,
                layout.tabs,
                layout.tab_up,
                layout.tab_down,
                layout.panel,
                layout.content,
                layout.scrollbar,
                layout.close,
                layout.detail,
                layout.confirm,
            ] {
                within(bounds, width, height);
            }
            for slot in layout.tab_slots {
                inside(slot, layout.tabs);
                assert!(!slot.overlaps(layout.tab_up));
                assert!(!slot.overlaps(layout.tab_down));
            }
            for (index, cell) in layout.grid.iter().enumerate() {
                inside(*cell, layout.content);
                inside(*cell, layout.panel);
                for other in layout.grid.iter().skip(index + 1) {
                    assert!(!cell.overlaps(*other));
                }
                let card = ShopCardLayout::from_cell(*cell);
                for part in [card.name, card.art, card.info, card.price, card.badge] {
                    inside(part, card.card);
                    inside(part, layout.panel);
                }
                assert!(card.price.h >= ui_reborn::TARGET);
                assert!(!card.info.overlaps(card.price));
                assert!(!card.badge.overlaps(card.name));
            }
            inside(layout.detail_name, layout.detail);
            inside(layout.detail_desc, layout.detail);
            inside(layout.detail_buy, layout.detail);
            inside(layout.detail_close, layout.detail);
            inside(layout.confirm_text, layout.confirm);
            inside(layout.confirm_cancel, layout.confirm);
            inside(layout.confirm_yes, layout.confirm);
            inside(layout.confirm_close, layout.confirm);
            assert!(!layout.confirm_cancel.overlaps(layout.confirm_yes));
            assert!(layout.panel.x > layout.tabs.x + layout.tabs.w * 0.5);
        }
    }

    #[test]
    fn store_layout_fits_reference_and_window_sizes() {
        for (width, height) in [(938.0, 522.0), (1280.0, 720.0)] {
            let inventory = InventoryLayout::new(width, height);
            for bounds in [
                inventory.frame.inventory_tab,
                inventory.frame.collections_tab,
                inventory.frame.outer,
                inventory.frame.close,
                inventory.panel,
            ] {
                within(bounds, width, height);
            }
            assert!(!inventory
                .frame
                .inventory_tab
                .overlaps(inventory.frame.collections_tab));
            inside(inventory.panel, inventory.frame.outer);
            for (index, cell) in inventory.cards.iter().enumerate() {
                inside(*cell, inventory.panel);
                for other in inventory.cards.iter().skip(index + 1) {
                    assert!(!cell.overlaps(*other));
                }
                let card = InventoryCardLayout::from_cell(*cell);
                for part in [card.name, card.art, card.qty, card.place] {
                    inside(part, card.card);
                }
                assert!(card.place.h >= ui_reborn::TARGET);
                assert!(!card.qty.overlaps(card.place));
            }
            let collections = CollectionsLayout::new(width, height);
            for bounds in [
                collections.panel,
                collections.list,
                collections.detail,
                collections.reward_bar,
            ] {
                within(bounds, width, height);
            }
            inside(collections.panel, collections.frame.outer);
            inside(collections.list, collections.panel);
            inside(collections.detail, collections.panel);
            assert!(!collections.list.overlaps(collections.detail));
            assert!(!collections.panel.overlaps(collections.reward_bar));
            for row in collections.list_rows {
                assert!(row.h >= ui_reborn::TARGET);
                inside(row, collections.list);
                assert!(!row.overlaps(collections.detail));
            }
            for (index, cell) in collections.animal_cards.iter().enumerate() {
                inside(*cell, collections.detail);
                for other in collections.animal_cards.iter().skip(index + 1) {
                    assert!(!cell.overlaps(*other));
                }
            }
            within(collections.name, width, height);
            within(collections.desc, width, height);
            within(collections.progress, width, height);
            within(collections.progress_bar, width, height);
            within(collections.reward_label, width, height);
            within(collections.reward_coins, width, height);
            within(collections.reward_acorns, width, height);
            inside(collections.reward_label, collections.reward_bar);
            inside(collections.reward_coins, collections.reward_bar);
            inside(collections.reward_acorns, collections.reward_bar);
            assert!(!collections.reward_coins.overlaps(collections.reward_acorns));
        }
    }

    #[test]
    fn labels_come_from_lang_without_technical_or_bracket_markers() {
        let lang = HashMap::from([
            ("MessageHUD_Tools_Shop".to_string(), "SHOP".to_string()),
            ("Mainstore_category_new".to_string(), "New".to_string()),
            (
                "Mainstore_category_animals".to_string(),
                "Animals".to_string(),
            ),
            ("MarketUnlocked".to_string(), "Unlocked".to_string()),
            ("MarketItemUnlockLevel".to_string(), "Level %i".to_string()),
            (
                "MessageInventory_Title".to_string(),
                "INVENTORY".to_string(),
            ),
            ("MainLottery_Button_Place".to_string(), "Place".to_string()),
            (
                "MessageCollection_Title".to_string(),
                "COLLECTIONS".to_string(),
            ),
            (
                "MarketCollectionReward_Reward".to_string(),
                "Reward".to_string(),
            ),
            ("MainMiscBuy".to_string(), "Buy".to_string()),
            ("MessageCoppa_Confirm".to_string(), "Confirm".to_string()),
            ("MessageCashConfirmYes".to_string(), "Yes".to_string()),
            (
                "MessageCashConfirmCancel".to_string(),
                "Not Now".to_string(),
            ),
            (
                "MainItem_World".to_string(),
                "This is a(n) %s item.".to_string(),
            ),
            ("MessageQuestionMark".to_string(), "?".to_string()),
        ]);
        for key in [
            "MessageHUD_Tools_Shop",
            "Mainstore_category_new",
            "Mainstore_category_animals",
            "MarketUnlocked",
            "MessageInventory_Title",
            "MainLottery_Button_Place",
            "MessageCollection_Title",
            "MarketCollectionReward_Reward",
            "MainMiscBuy",
            "MessageCoppa_Confirm",
            "MessageCashConfirmYes",
            "MessageCashConfirmCancel",
        ] {
            assert!(ui_reborn::localized(&lang, key).is_some(), "{key}");
        }
        assert_eq!(
            unlocked_counter(&lang, 70, 75).as_deref(),
            Some("70/75 Unlocked")
        );
        assert_eq!(unlocked_counter(&HashMap::new(), 1, 2), None);
        assert_eq!(lock_badge(&lang, 12).as_deref(), Some("Level 12"));
        assert_eq!(lock_badge(&HashMap::new(), 5), None);
        assert_eq!(
            item_description(&lang, "Beaver").as_deref(),
            Some("This is a(n) Beaver item.")
        );
        assert_eq!(item_description(&HashMap::new(), "Beaver"), None);
        assert_eq!(collection_label(&lang, "missing_key"), "?");
        assert_eq!(collection_label(&lang, "Mainstore_category_new"), "New");
        assert!(!collection_label(&lang, "missing_key").contains("ani_"));
        let marker: String = ['[', 'x', ']'].iter().collect();
        let open_marker: String = ['[', ' ', ']'].iter().collect();
        for value in lang.values() {
            assert!(!value.contains(&marker));
            assert!(!value.contains(&open_marker));
        }
    }

    #[test]
    fn shop_prices_use_thousands_separator_and_drop_brackets() {
        assert_eq!(shop_price_label(Some(35000), None, false), "35,000");
        assert_eq!(shop_price_label(Some(2000), Some(3000), false), "2,000");
        assert_eq!(shop_price_label(None, Some(35000), false), "35,000");
        assert_eq!(shop_price_label(Some(31), Some(42), true), "31");
        assert_eq!(shop_price_label(Some(0), Some(42), false), "0");
        assert_eq!(shop_price_label(None, None, false), "");
        for text in [
            shop_price_label(Some(35000), None, false),
            shop_price_label(None, Some(5000), true),
        ] {
            assert!(!text.contains('['));
            assert!(!text.contains(']'));
        }
    }

    #[test]
    fn shop_scroll_keeps_selection_visible_and_clamps() {
        assert_eq!(scroll_to_show(0, 7, 20, SHOP_PAGE), 2);
        assert_eq!(scroll_to_show(5, 1, 20, SHOP_PAGE), 1);
        assert_eq!(scroll_to_show(0, 0, 4, SHOP_PAGE), 0);
        assert_eq!(scroll_by(0, -1, 20, SHOP_PAGE, SHOP_COLUMNS), 0);
        assert_eq!(scroll_by(0, 1, 20, SHOP_PAGE, SHOP_COLUMNS), 3);
        assert_eq!(scroll_by(15, 1, 20, SHOP_PAGE, SHOP_COLUMNS), 14);
        assert_eq!(scroll_by(15, -1, 20, SHOP_PAGE, SHOP_COLUMNS), 12);
    }

    fn sample_shop() -> Vec<String> {
        [
            "deco_sign",
            "deco_vip_gift",
            "spe_pp_snowman",
            "ani_sloth",
            "ani_beaver",
            "fun_stonedrawingwall",
            "hab_ice",
            "dino_tree_shrub_006",
            "env_rock1",
        ]
        .into_iter()
        .map(String::from)
        .collect()
    }

    #[test]
    fn shop_tabs_cover_every_category_in_order() {
        let shop = sample_shop();
        let mut seen = 0usize;
        for category in 0..9 {
            let items = category_items(&shop, category);
            for name in &items {
                assert_eq!(shop_category(name), category, "{name}");
            }
            seen += items.len();
            // L'onglet actif reste toujours dans la colonne de 4 slots.
            let start = tab_window(category, 9, 4);
            assert!(
                category >= start && category < start + 4,
                "onglet {category} hors fenêtre {start}"
            );
            assert!(start <= 9 - 4);
        }
        // Partition exacte : chaque article appartient à un seul onglet.
        assert_eq!(seen, shop.len());
        // Nouveautés (2) et Amis (5) n'ont aucun article par préfixe : listes
        // vides explicites, jamais une grille muette.
        assert!(category_items(&shop, 2).is_empty());
        assert!(category_items(&shop, 5).is_empty());
        // Sans défilement nécessaire, la fenêtre d'onglets reste à 0.
        assert_eq!(tab_window(3, 4, 4), 0);
        assert_eq!(tab_window(7, 4, 6), 0);
        assert_eq!(tab_window(0, 0, 4), 0);
    }

    #[test]
    fn empty_list_shows_a_localized_placeholder() {
        let lang = HashMap::from([(
            "MessageCollectionItemLocked".to_string(),
            "Bientot disponible".to_string(),
        )]);
        assert_eq!(empty_list_label(&lang), "Bientot disponible");
        // Clé absente : repli localisé `?`, jamais une chaîne technique.
        assert_eq!(empty_list_label(&HashMap::new()), "?");
        assert!(shop_page_window(0, 0, SHOP_PAGE).is_empty());
        assert!(shop_page_window(0, 5, SHOP_PAGE).is_empty());
    }

    #[test]
    fn first_and_last_pages_never_overflow_the_grid() {
        // Première page incomplète : moins d'articles que de cellules.
        assert_eq!(shop_page_window(4, 0, SHOP_PAGE), 0..4);
        // Page pleine, puis dernière page ancrée sur la fin de la liste.
        assert_eq!(shop_page_window(20, 0, SHOP_PAGE), 0..6);
        assert_eq!(shop_page_window(20, 9, SHOP_PAGE), 9..15);
        assert_eq!(shop_page_window(20, 999, SHOP_PAGE), 14..20);
        // Liste de 7 : la dernière page reste pleine (1..7), jamais une page
        // vide ou un unique article orphelin.
        assert_eq!(shop_page_window(7, 999, SHOP_PAGE), 1..7);
        assert_eq!(shop_page_window(6, 0, SHOP_PAGE), 0..6);
        // Aucune page vide, aucune cellule hors grille (6 emplacements).
        for total in 0..25 {
            for scroll in 0..30 {
                let window = shop_page_window(total, scroll, SHOP_PAGE);
                assert!(window.start <= window.end);
                assert!(window.end <= total);
                assert!(window.len() <= SHOP_PAGE);
                if total > 0 {
                    assert!(!window.is_empty(), "total={total} scroll={scroll}");
                }
            }
        }
    }

    #[test]
    fn returning_from_a_detail_keeps_the_page_scroll() {
        let shop: Vec<String> = (0..20).map(|i| format!("deco_item{i}")).collect();
        let items = category_items(&shop, 0);
        assert_eq!(items.len(), 20);
        // Défilement obtenu au clavier jusqu'au 12e article.
        let scroll = scroll_to_show(0, 11, items.len(), SHOP_PAGE);
        assert_eq!(scroll, 6);
        let selected = 11usize;
        let before = shop_page_window(items.len(), scroll, SHOP_PAGE);
        assert_eq!(before, 6..12);
        assert!(before.contains(&selected));
        // Ouvrir la fiche (Info) puis revenir (DetailClose) ne change ni la
        // sélection ni le défilement : la même page est réaffichée.
        let after = shop_page_window(items.len(), scroll, SHOP_PAGE);
        assert_eq!(before, after);
        assert!(after.contains(&selected));
        // Une fiche ouverte sur la dernière page incomplète garde le même
        // ancrage (pas de retour à la première page).
        let tail_scroll = scroll_to_show(0, 19, items.len(), SHOP_PAGE);
        assert_eq!(tail_scroll, 14);
        assert_eq!(
            shop_page_window(items.len(), tail_scroll, SHOP_PAGE),
            14..20
        );
    }

    #[test]
    fn unavailable_entries_are_disabled_with_a_localized_reason() {
        let lang = HashMap::from([
            ("MarketItemUnlockLevel".to_string(), "Niveau %i".to_string()),
            (
                "MessageItemIsLocked".to_string(),
                "Objet verrouille".to_string(),
            ),
            ("MessageQuestionMark".to_string(), "?".to_string()),
        ]);
        // Entrée achetable : prix effectif, aucun motif, achat autorisé.
        let ready = entry_status(&lang, None, None, Some(35_000), Some(42));
        assert_eq!(ready.price, "35,000");
        assert!(!ready.locked);
        assert_eq!(ready.reason, None);
        // Niveau requis : désactivée, motif localisé, prix toujours lisible.
        let level = UnlockRefusal::LevelTooLow {
            required: 7,
            current: 1,
        };
        let locked = entry_status(&lang, None, Some(&level), Some(30), Some(42));
        assert!(locked.locked);
        assert_eq!(locked.reason.as_deref(), Some("Niveau 7"));
        assert_eq!(locked.price, "30");
        // Devis indisponible sans condition de déblocage : désactivée avec
        // motif localisé au lieu d'un prix muet.
        let no_quote = entry_status(&lang, None, None, None, Some(50));
        assert!(no_quote.locked);
        assert_eq!(no_quote.reason.as_deref(), Some("Objet verrouille"));
        assert_eq!(no_quote.price, "50");
        // Refus de quête ou condition inconnue : repli localisé `?`.
        let quest = UnlockRefusal::QuestNotCompleted("q_test".into());
        let refused = entry_status(&lang, None, Some(&quest), Some(10), None);
        assert!(refused.locked);
        assert_eq!(refused.reason.as_deref(), Some("?"));
        let unknown = UnlockRefusal::UnsupportedCondition(9);
        let refused = entry_status(&lang, None, Some(&unknown), Some(10), None);
        assert!(refused.locked);
        assert_eq!(refused.reason.as_deref(), Some("?"));
        // Sans libellé de verrou, l'entrée reste explicitement motivée.
        let bare = entry_status(
            &HashMap::from([("MessageQuestionMark".to_string(), "?".to_string())]),
            None,
            None,
            None,
            None,
        );
        assert!(bare.locked);
        assert_eq!(bare.reason.as_deref(), Some("?"));
        assert_eq!(bare.price, "");
        // Second repli d'indisponibilité : `MarketItemSoldOut`.
        let sold_out = unavailable_label(&HashMap::from([(
            "MarketItemSoldOut".to_string(),
            "Deja construit".to_string(),
        )]));
        assert_eq!(sold_out, "Deja construit");
    }

    #[test]
    fn shop_tab_is_distinct_from_the_price_tier() {
        // Le champ `category` de `21_002` est un palier (prix/niveau lu par
        // `check_element_unlock`), pas l'onglet : un onglet porte plusieurs
        // paliers et un palier se répartit sur plusieurs onglets.
        let entry = |name: &str, tier: u16| ShopEntry {
            tag: 0,
            name: name.to_string(),
            price: 100,
            flags: 0,
            price2: 0,
            category: tier,
            field_44: 0,
            id: 1,
            field_5c: 0,
            field_48: 0,
            field_4c: 0,
        };
        let tables = ProgressionTables {
            shop: HashMap::from([
                ("deco_tier5".to_string(), entry("deco_tier5", 5)),
                ("deco_tier30".to_string(), entry("deco_tier30", 30)),
                ("ani_tier5".to_string(), entry("ani_tier5", 5)),
            ]),
            ..Default::default()
        };
        let shop: Vec<String> = ["deco_tier5", "deco_tier30", "ani_tier5"]
            .into_iter()
            .map(String::from)
            .collect();
        // Onglet Décoration (0) : deux paliers distincts.
        assert_eq!(category_items(&shop, 0).len(), 2);
        assert_eq!(category_items(&shop, 3).len(), 1);
        // Palier 5 : partagé par deux onglets différents.
        let tier5: Vec<&String> = shop
            .iter()
            .filter(|n| tables.shop.get(*n).map(|e| e.category) == Some(5))
            .collect();
        assert_eq!(tier5.len(), 2);
        assert_ne!(shop_category(tier5[0]), shop_category(tier5[1]));
        // Le palier ne pilote que le déverrouillage (niveau minimum).
        assert_eq!(category_unlocked(&shop, &tables, 1, 0), (0, 2));
        assert_eq!(category_unlocked(&shop, &tables, 30, 0), (2, 2));
        assert!(shop_unlock_refusal(&tables, "deco_tier5", 5).is_none());
        assert!(shop_unlock_refusal(&tables, "deco_tier5", 4).is_some());
    }
}
