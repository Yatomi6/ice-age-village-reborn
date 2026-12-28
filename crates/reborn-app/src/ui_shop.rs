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
    pub confirm_cost: Bounds,
    pub confirm_balance: Bounds,
    pub confirm_currency: Bounds,
    pub confirm_capacity: Bounds,
    pub confirm_reason: Bounds,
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
        // Les lignes s'arrêtent avant le coin de fermeture (marge de 4 px) :
        // sans ce retrait, le titre et le coût recouvraient la croix à
        // 938×522 (et le titre à 1024×768).
        let line_x = confirm.x + confirm.w * 0.08;
        let line_w = (confirm_close.x - line_x - 4.0).max(0.0);
        let line = |y: f32, h: f32| Bounds {
            x: line_x,
            y: confirm.y + confirm.h * y,
            w: line_w,
            h: confirm.h * h,
        };
        let confirm_text = line(0.06, 0.15);
        let confirm_cost = line(0.22, 0.08);
        let confirm_balance = line(0.31, 0.08);
        let confirm_currency = line(0.40, 0.08);
        let confirm_capacity = line(0.49, 0.08);
        let confirm_reason = line(0.58, 0.08);
        let confirm_cancel = relative(confirm, 0.09, 0.70, 0.38, 0.24);
        let confirm_yes = relative(confirm, 0.53, 0.70, 0.38, 0.24);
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
            confirm_cost,
            confirm_balance,
            confirm_currency,
            confirm_capacity,
            confirm_reason,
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
        // L'aperçu s'arrête avant le bouton info (colonne droite) : la largeur
        // 0,68 recouvrait le bouton de 1 px à 938×522.
        let art = relative(cell, 0.06, 0.22, 0.66, 0.49);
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

/// Variante de `entry_status` qui intègre la capacité de placement (famille /
/// grille) : une entrée dont la place manque est désactivée avec le même
/// motif localisé que le résumé d'achat, pour que la carte, l'icône et la
/// disponibilité ne se contredisent pas. `placeable == None` (empreinte
/// inconnue) ne bloque pas.
#[allow(clippy::too_many_arguments)]
pub(super) fn entry_status_with_capacity(
    lang: &HashMap<String, String>,
    ql: Option<&QuestLog>,
    refusal: Option<&UnlockRefusal>,
    quote: Option<u64>,
    listed: Option<u32>,
    placeable: Option<bool>,
) -> ShopEntryStatus {
    let mut status = entry_status(lang, ql, refusal, quote, listed);
    if !status.locked && placeable == Some(false) {
        status.locked = true;
        status.reason = Some(capacity_label(lang, false));
    }
    status
}

/// Emplacement de portefeuille d'une entrée `21_002` sans devis, d'après
/// `ShopEntry::flags` (`research/33` §2, élevée) : 0 pièces, 1 glands,
/// 2 coût spécial (slot 5), 3 événement (slot 3), 5 slot 5.
fn listed_currency_slot(entry: Option<&ShopEntry>) -> Option<u8> {
    match entry?.flags {
        0 => Some(0),
        1 => Some(1),
        2 => Some(5),
        3 => Some(3),
        5 => Some(5),
        _ => None,
    }
}

/// Devise affichée pour une entrée : le slot du devis du cœur fait foi ;
/// à défaut de devis (entrée verrouillée ou indisponible), le drapeau de la
/// table `21_002` garde la bonne icône au lieu de retomber sur les pièces.
pub(super) fn entry_currency_slot(
    quote: Option<(u8, u64)>,
    tables: &ProgressionTables,
    name: &str,
) -> Option<u8> {
    quote
        .map(|(slot, _)| slot)
        .or_else(|| listed_currency_slot(tables.shop.get(name)))
}

/// Vrai si l'emplacement affiche l'icône de gland (slot 1). Les autres
/// emplacements gardent l'icône de pièce tant qu'aucun visuel dédié n'est
/// décodé ; l'étiquette de devise reste portée par `currency_label`.
fn currency_is_acorn(slot: Option<u8>) -> bool {
    slot == Some(1)
}

/// Libellé localisé de la devise d'un emplacement de portefeuille (0 pièces,
/// 1 glands, autres cœurs). Clés `.LANG` existantes `MarketBuyWithCoins`,
/// `MarketBuyWithCash`, `MarketBuyWithHearts` ; `None` si la clé manque.
pub(super) fn currency_label(lang: &HashMap<String, String>, slot: u8) -> Option<String> {
    let key = match slot {
        0 => "MarketBuyWithCoins",
        1 => "MarketBuyWithCash",
        _ => "MarketBuyWithHearts",
    };
    ui_reborn::localized(lang, key)
}

/// Motif localisé d'un solde insuffisant (`MarketNeedMoreCoins` /
/// `MarketNeedMoreCash`) ; repli localisé pour les autres slots.
pub(super) fn insufficient_label(lang: &HashMap<String, String>, slot: u8) -> String {
    let keys: &[&str] = match slot {
        0 => &["MarketNeedMoreCoins"],
        1 => &["MarketNeedMoreCash"],
        _ => &[],
    };
    keys.iter()
        .find_map(|key| ui_reborn::localized(lang, key))
        .unwrap_or_else(|| unavailable_label(lang))
}

/// Libellé localisé de capacité de placement : `MessagePlace` si le village a
/// de la place, sinon `MainHolidayGift_NotEnoughSpace` (repli localisé).
pub(super) fn capacity_label(lang: &HashMap<String, String>, placeable: bool) -> String {
    if placeable {
        ui_reborn::localized(lang, "MessagePlace")
    } else {
        ui_reborn::localized(lang, "MainHolidayGift_NotEnoughSpace")
    }
    .unwrap_or_else(|| unavailable_label(lang))
}

/// Capacité de placement déduite de la grille du cœur (`Grid::first_free`,
/// règle V1) et de l'empreinte de l'élément (`21_001`). `None` si l'élément
/// n'a pas d'empreinte connue ; aucune valeur de grille codée en dur.
pub(super) fn placement_capacity(grid: &Grid, footprint: Option<(u16, u16)>) -> Option<bool> {
    let (width, height) = footprint?;
    let rect = GridRect {
        x: 0,
        y: 0,
        width: width.max(1) as u32,
        height: height.max(1) as u32,
    };
    Some(grid.first_free(rect, Mask::Object(0), u32::MAX).is_some())
}

/// Résumé d'achat affiché avant confirmation : coût, solde, devise, capacité
/// et motif de refus. Toutes les chaînes viennent de `.LANG` (aucun libellé
/// codé en dur) ; le devis et le solde viennent du cœur.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PurchaseSummary {
    /// Montant du devis (ou tarif indicatif si verrouillé), formaté.
    pub cost: String,
    /// Solde courant du portefeuille concerné, formaté.
    pub balance: String,
    /// Libellé localisé de la devise (`MarketBuyWithCoins`, etc.).
    pub currency: String,
    /// Capacité de placement localisée (`None` si inconnue).
    pub capacity: Option<String>,
    /// Motif de refus localisé (`None` si l'achat est possible).
    pub reason: Option<String>,
    /// Vrai seulement si toutes les vérifications passent.
    pub can_buy: bool,
    /// Emplacement de portefeuille du devis.
    pub slot: Option<u8>,
}

/// Construit le résumé d'achat à partir du devis du cœur et de l'état de
/// déblocage. Priorité des motifs : déblocage, devis absent, solde
/// insuffisant, capacité de placement.
#[allow(clippy::too_many_arguments)]
pub(super) fn purchase_summary(
    lang: &HashMap<String, String>,
    ql: Option<&QuestLog>,
    refusal: Option<&UnlockRefusal>,
    quote: Option<(u8, u64)>,
    balance: Option<u64>,
    placeable: Option<bool>,
    listed: Option<u32>,
) -> PurchaseSummary {
    let status = entry_status(lang, ql, refusal, quote.map(|(_, amount)| amount), listed);
    let slot = quote.map(|(slot, _)| slot);
    let currency = slot
        .and_then(|slot| currency_label(lang, slot))
        .unwrap_or_default();
    let balance_text = balance.map(scene_ui::counter).unwrap_or_default();
    let capacity = placeable.map(|ok| capacity_label(lang, ok));
    let affordable = match (quote, balance) {
        (Some((_, amount)), Some(have)) => !status.locked && have >= amount,
        _ => false,
    };
    let reason = if status.locked {
        status.reason
    } else if quote.is_none() {
        Some(unavailable_label(lang))
    } else if placeable == Some(false) {
        Some(capacity.clone().unwrap_or_else(|| unavailable_label(lang)))
    } else if !affordable {
        Some(
            slot.map(|slot| insufficient_label(lang, slot))
                .unwrap_or_else(|| unavailable_label(lang)),
        )
    } else {
        None
    };
    let can_buy = reason.is_none() && affordable && quote.is_some() && placeable != Some(false);
    PurchaseSummary {
        cost: status.price,
        balance: balance_text,
        currency,
        capacity,
        reason,
        can_buy,
        slot,
    }
}

/// Devis courant fourni par le cœur au moment d'une activation d'achat.
/// `balance` est le solde du portefeuille `slot` ; `placeable` la capacité de
/// placement ; `locked` un refus de déblocage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct PurchaseOffer {
    pub slot: u8,
    pub amount: u64,
    pub balance: u64,
    pub placeable: bool,
    pub locked: bool,
}

/// Achat en attente de confirmation (premier appui sur « Acheter »).
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct ArmedPurchase {
    pub name: String,
    pub slot: u8,
    pub amount: u64,
}

/// Refus d'une demande d'achat (aucun débit).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum PurchaseRefusal {
    Locked,
    Unavailable,
    Insufficient { cost: u64, balance: u64 },
    PriceChanged { armed: u64, current: u64 },
    SlotChanged { armed: u8, current: u8 },
    NoCapacity,
    WriteFailed,
}

/// Résultat d'une activation : armement, refus ou transaction validée.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum PurchaseOutcome {
    Armed(ArmedPurchase),
    Refused(PurchaseRefusal),
    Committed { slot: u8, amount: u64 },
}

/// Confirmation d'achat en deux temps avec revalidation systématique du devis
/// du cœur (prix, devise, solde, capacité) avant l'unique transaction.
///
/// Le premier appui arme, le second appui sur le même article appelle `commit`
/// **une seule fois**. Un prix ou une devise modifiés désarment et refusent
/// sans débit ; un échec d'écriture laisse l'état désarmé (aucun débit).
#[derive(Default, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct PurchaseState {
    pending: Option<ArmedPurchase>,
}

#[allow(dead_code)]
impl PurchaseState {
    pub(super) fn pending(&self) -> Option<&ArmedPurchase> {
        self.pending.as_ref()
    }

    pub(super) fn cancel(&mut self) {
        self.pending = None;
    }

    /// Traite une activation. `offer` est le devis relu dans le cœur, `commit`
    /// la transaction atomique (débit + écriture) qui ne s'exécute qu'après
    /// toutes les vérifications et au plus une fois.
    pub(super) fn request<F>(
        &mut self,
        name: &str,
        offer: Option<PurchaseOffer>,
        commit: F,
    ) -> PurchaseOutcome
    where
        F: FnOnce() -> Result<(), ()>,
    {
        let Some(offer) = offer else {
            self.pending = None;
            return PurchaseOutcome::Refused(PurchaseRefusal::Unavailable);
        };
        if offer.locked {
            self.pending = None;
            return PurchaseOutcome::Refused(PurchaseRefusal::Locked);
        }
        if !offer.placeable {
            self.pending = None;
            return PurchaseOutcome::Refused(PurchaseRefusal::NoCapacity);
        }
        let pending = self.pending.take();
        if let Some(armed) = pending.as_ref().filter(|armed| armed.name == name) {
            if armed.slot != offer.slot {
                return PurchaseOutcome::Refused(PurchaseRefusal::SlotChanged {
                    armed: armed.slot,
                    current: offer.slot,
                });
            }
            if armed.amount != offer.amount {
                return PurchaseOutcome::Refused(PurchaseRefusal::PriceChanged {
                    armed: armed.amount,
                    current: offer.amount,
                });
            }
            if offer.balance < offer.amount {
                return PurchaseOutcome::Refused(PurchaseRefusal::Insufficient {
                    cost: offer.amount,
                    balance: offer.balance,
                });
            }
            return match commit() {
                Ok(()) => PurchaseOutcome::Committed {
                    slot: offer.slot,
                    amount: offer.amount,
                },
                Err(()) => PurchaseOutcome::Refused(PurchaseRefusal::WriteFailed),
            };
        }
        if offer.balance < offer.amount {
            return PurchaseOutcome::Refused(PurchaseRefusal::Insufficient {
                cost: offer.amount,
                balance: offer.balance,
            });
        }
        let armed = ArmedPurchase {
            name: name.to_string(),
            slot: offer.slot,
            amount: offer.amount,
        };
        self.pending = Some(armed.clone());
        PurchaseOutcome::Armed(armed)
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

// =====================================================================
// Inventaire : disponibilité, placement et vente (P=21 / P=33)
// =====================================================================

/// État d'un objet de l'inventaire et du village, dérivé du cœur : unités
/// disponibles en stock (`Commerce::stock`), exemplaires placés
/// (`Game::objects`) et montant de vente par exemplaire (`shop::sell_refund_coins`).
/// Aucune valeur de jeu n'est codée ici ; tout vient du catalogue et des états
/// fournis par `reborn-core`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct InventoryEntry {
    /// Identifiant d'élément (jamais l'index de la liste).
    pub name: String,
    /// Unités disponibles à la pose (`Simulation::stock`).
    pub available: u32,
    /// Exemplaires actuellement placés dans le village (`Game::objects`).
    pub placed: u32,
    /// Pièces rendues par exemplaire placé (`shop::sell_refund_coins`).
    pub refund: u32,
    /// Faux si l'objet n'a aucune valeur de vente (non vendable).
    pub sellable: bool,
}

/// Inventaire complet (stock et objets placés) trié par identifiant. Ne liste
/// que les éléments présents en stock ou placés dans le village : un élément
/// absent des deux est omis, jamais synthétisé.
#[allow(dead_code)]
pub(super) fn inventory_entries(sim: &Simulation<'_>, catalog: &Catalog) -> Vec<InventoryEntry> {
    let objects = &sim.game().objects;
    let mut names: Vec<String> = catalog
        .elements
        .keys()
        .cloned()
        .chain(objects.iter().map(|o| o.name.clone()))
        .filter(|name| sim.stock(name) > 0 || objects.iter().any(|o| &o.name == name))
        .collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .map(|name| {
            let placed = objects.iter().filter(|o| o.name == name).count() as u32;
            let refund = catalog
                .elements
                .get(&name)
                .map(reborn_formats::shop::sell_refund_coins)
                .unwrap_or(0);
            InventoryEntry {
                available: sim.stock(&name),
                name,
                placed,
                refund,
                sellable: refund > 0,
            }
        })
        .collect()
}

/// Sélection d'inventaire ancrée sur l'identifiant plutôt que sur l'index :
/// un placement, une vente ou une sauvegarde/reprise peut retirer ou décaler
/// des entrées sans faire glisser la sélection sur un autre objet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct InventorySelection {
    name: Option<String>,
    index: usize,
}

#[allow(dead_code)]
impl InventorySelection {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub(super) fn index(&self) -> usize {
        self.index
    }

    /// Sélectionne une entrée par index et mémorise son identifiant.
    pub(super) fn select<'a>(
        &mut self,
        entries: &'a [InventoryEntry],
        index: usize,
    ) -> Option<&'a InventoryEntry> {
        let entry = entries.get(index)?;
        self.name = Some(entry.name.clone());
        self.index = index;
        Some(entry)
    }

    /// Resynchronise l'index avec l'identifiant mémorisé après un changement
    /// de liste (pose, vente, reprise). L'identifiant reste sélectionné s'il
    /// existe encore ; sinon l'index est borné au dernier élément.
    pub(super) fn reconcile(&mut self, entries: &[InventoryEntry]) -> Option<usize> {
        if entries.is_empty() {
            self.name = None;
            self.index = 0;
            return None;
        }
        if let Some(name) = self.name.as_deref() {
            if let Some(found) = entries.iter().position(|entry| entry.name == name) {
                self.index = found;
                return Some(found);
            }
        }
        let clamped = self.index.min(entries.len() - 1);
        self.index = clamped;
        self.name = Some(entries[clamped].name.clone());
        Some(clamped)
    }

    /// Entrée sélectionnée, retrouvée par son identifiant (jamais par le seul
    /// index) afin que la quantité affichée corresponde au bon objet.
    pub(super) fn selected<'a>(&self, entries: &'a [InventoryEntry]) -> Option<&'a InventoryEntry> {
        let name = self.name.as_deref()?;
        entries.iter().find(|entry| entry.name == name)
    }
}

/// Objet placé proposé à la vente/rangement (P=33). `index` cible l'entrée de
/// `Game::objects`, `name` est l'identifiant de l'élément (jamais un index
/// nu) et `refund` le montant relu dans le cœur.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct SaleOffer {
    pub name: String,
    pub index: usize,
    pub refund: u32,
}

/// Devis de vente relu dans le cœur pour un objet placé ; `None` si l'objet
/// n'existe pas ou n'a pas de modèle d'élément.
#[allow(dead_code)]
pub(super) fn sale_offer(
    sim: &Simulation<'_>,
    catalog: &Catalog,
    index: usize,
) -> Option<SaleOffer> {
    let object = sim.game().objects.get(index)?;
    let refund = catalog
        .elements
        .get(&object.name)
        .map(reborn_formats::shop::sell_refund_coins)?;
    Some(SaleOffer {
        name: object.name.clone(),
        index,
        refund,
    })
}

/// Vente armée en attente du second appui (confirmation explicite P=33).
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct ArmedSale {
    pub name: String,
    pub index: usize,
    pub refund: u32,
}

/// Refus d'une demande de vente (aucun crédit, aucun retrait).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum SaleRefusal {
    /// Objet absent ou inconnu du catalogue.
    Unavailable,
    /// Objet sans valeur de vente (`refund == 0`) : non vendable.
    NonSellable,
    /// La cible placée a changé entre l'armement et la confirmation.
    IndexChanged { armed: usize, current: usize },
    /// Le montant relu du cœur a changé entre l'armement et la confirmation.
    RefundChanged { armed: u32, current: u32 },
    /// Échec de la transaction (écriture) : aucun crédit appliqué.
    WriteFailed,
}

/// Résultat d'une activation de vente : armement, refus ou transaction validée.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum SaleOutcome {
    Armed(ArmedSale),
    Refused(SaleRefusal),
    Committed {
        name: String,
        index: usize,
        refund: u32,
    },
}

/// Confirmation de vente en deux temps (P=33, `MessageSell` /
/// `MessageSellItemConfirm`). Le premier appui arme, le second appui sur le
/// même objet relit le devis puis appelle `commit` **une seule fois**. Un
/// objet non vendable, une cible déplacée ou un montant modifié désarment et
/// refusent sans transaction ; `cancel` ne vend rien.
#[derive(Default, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct SaleState {
    pending: Option<ArmedSale>,
}

#[allow(dead_code)]
impl SaleState {
    pub(super) fn pending(&self) -> Option<&ArmedSale> {
        self.pending.as_ref()
    }

    pub(super) fn cancel(&mut self) {
        self.pending = None;
    }

    /// Traite une activation. `offer` est le devis relu dans le cœur, `commit`
    /// la transaction atomique (retrait + crédit + écriture) qui ne s'exécute
    /// qu'après toutes les vérifications et au plus une fois.
    pub(super) fn request<F>(
        &mut self,
        name: &str,
        offer: Option<SaleOffer>,
        commit: F,
    ) -> SaleOutcome
    where
        F: FnOnce() -> Result<(), ()>,
    {
        let Some(offer) = offer.filter(|offer| offer.name == name) else {
            self.pending = None;
            return SaleOutcome::Refused(SaleRefusal::Unavailable);
        };
        if offer.refund == 0 {
            self.pending = None;
            return SaleOutcome::Refused(SaleRefusal::NonSellable);
        }
        let pending = self.pending.take();
        if let Some(armed) = pending.as_ref().filter(|armed| armed.name == name) {
            if armed.index != offer.index {
                return SaleOutcome::Refused(SaleRefusal::IndexChanged {
                    armed: armed.index,
                    current: offer.index,
                });
            }
            if armed.refund != offer.refund {
                return SaleOutcome::Refused(SaleRefusal::RefundChanged {
                    armed: armed.refund,
                    current: offer.refund,
                });
            }
            return match commit() {
                Ok(()) => SaleOutcome::Committed {
                    name: offer.name,
                    index: offer.index,
                    refund: offer.refund,
                },
                Err(()) => SaleOutcome::Refused(SaleRefusal::WriteFailed),
            };
        }
        let armed = ArmedSale {
            name: offer.name,
            index: offer.index,
            refund: offer.refund,
        };
        self.pending = Some(armed.clone());
        SaleOutcome::Armed(armed)
    }
}

/// Libellé localisé de l'action de vente (`MessageSell`), ou repli localisé.
#[allow(dead_code)]
pub(super) fn sale_action_label(lang: &HashMap<String, String>) -> String {
    ui_reborn::localized(lang, "MessageSell").unwrap_or_else(|| unavailable_label(lang))
}

/// Libellé localisé de la confirmation de vente pour un montant donné
/// (`MessageSellItemConfirm`, « Are you sure you want to sell this item for
/// %d coins? ») ; `None` si la clé `.LANG` manque.
#[allow(dead_code)]
pub(super) fn sale_confirm_label(lang: &HashMap<String, String>, refund: u32) -> Option<String> {
    let raw = lang.get("MessageSellItemConfirm")?;
    format_lang(raw, lang, &[refund.to_string()])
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
        let outer = area([6.0, 3.2, 86.8, 91.0]);
        Self {
            inventory_tab: area([7.4, 4.1, 36.0, 11.0]),
            collections_tab: area([44.5, 4.1, 37.3, 11.0]),
            // Coin haut-droit contenu dans le conteneur partagé (GEO02) :
            // l'ancien rectangle [89.0, 7.5, 6.5, 10.3] dépassait `outer` à
            // droite (95,5 % contre 92,8 %).
            close: ui_reborn::corner(outer),
            outer,
        }
    }
}

/// Zones cliquables du cadre partagé, dans l'ordre d'empilement du dessin :
/// les deux onglets restent toujours visibles, puis la fermeture.
pub(super) fn store_frame_hits(frame: StoreFrame) -> [(Bounds, Selection); 3] {
    [
        (frame.inventory_tab, Selection::InventoryTab),
        (frame.collections_tab, Selection::CollectionsTab),
        (frame.close, Selection::Close),
    ]
}

/// Fenêtre de pagination de l'inventaire : 8 cartes (4×2), la rangée suit la
/// sélection courante sans jamais produire de page vide.
pub(super) fn inventory_window(
    items_len: usize,
    inv_sel: usize,
    page: usize,
) -> std::ops::Range<usize> {
    let row = inv_sel / 4;
    let start_row = if items_len > page {
        row.saturating_sub(1)
    } else {
        0
    };
    shop_page_window(items_len, start_row * 4, page)
}

/// Index actif de la galerie : dernière ligne si la sélection dépasse la
/// liste, `None` si la galerie est vide (l'en-tête du détail et la ligne
/// surlignée lisent tous deux cet index).
pub(super) fn active_collection(defs_len: usize, coll_sel: usize) -> Option<usize> {
    (defs_len > 0).then(|| coll_sel.min(defs_len - 1))
}

/// Fenêtre visible de la galerie : 5 lignes autour de la sélection.
pub(super) fn collection_window(
    defs_len: usize,
    coll_sel: usize,
    page: usize,
) -> std::ops::Range<usize> {
    let selected = active_collection(defs_len, coll_sel).unwrap_or(0);
    let start = scroll_to_show(0, selected, defs_len, page);
    shop_page_window(defs_len, start, page)
}

/// Zones cliquables de l'onglet Inventaire : cartes visibles (`Row`) puis
/// bouton de pose (`Place`). Rien n'est enregistré pour l'onglet masqué.
pub(super) fn inventory_content_hits(
    layout: &InventoryLayout,
    items_len: usize,
    inv_sel: usize,
) -> Vec<(Bounds, Selection)> {
    let window = inventory_window(items_len, inv_sel, layout.cards.len());
    let mut hits = Vec::new();
    for (slot, cell) in layout.cards.iter().enumerate() {
        let index = window.start + slot;
        if !window.contains(&index) {
            break;
        }
        let card = InventoryCardLayout::from_cell(*cell);
        hits.push((card.card, Selection::Row(index)));
        hits.push((card.place, Selection::Place(index)));
    }
    hits
}

/// Zones cliquables de l'onglet Inventaire avec l'état de pose de chaque
/// entrée : chaque carte visible (`Row`) puis, seulement si la grille du cœur
/// peut l'accueillir, son bouton de pose (`Place`). Même ordre d'empilement
/// que `inventory_content_hits` (la pose reste au-dessus de la carte).
pub(super) fn inventory_page_hits(
    layout: &InventoryLayout,
    placeable: &[bool],
    inv_sel: usize,
) -> Vec<(Bounds, Selection)> {
    let window = inventory_window(placeable.len(), inv_sel, layout.cards.len());
    let mut hits = Vec::new();
    for (slot, cell) in layout.cards.iter().enumerate() {
        let index = window.start + slot;
        if !window.contains(&index) {
            break;
        }
        let card = InventoryCardLayout::from_cell(*cell);
        hits.push((card.card, Selection::Row(index)));
        if placeable.get(index).copied().unwrap_or(false) {
            hits.push((card.place, Selection::Place(index)));
        }
    }
    hits
}

/// Bouton de pose d'une carte d'inventaire (INV02, SRC06 C7) : actif
/// seulement si la grille du cœur offre un emplacement pour l'empreinte de
/// l'élément (`placement_capacity`, règle V1). Une empreinte inconnue laisse
/// la main au cœur, qui refusera la pose (même règle que `purchase_summary`).
pub(super) fn inventory_place_enabled(grid: &Grid, footprint: Option<(u16, u16)>) -> bool {
    placement_capacity(grid, footprint) != Some(false)
}

/// Zones cliquables de l'onglet Collections : lignes visibles (`Row`).
pub(super) fn collection_content_hits(
    layout: &CollectionsLayout,
    defs_len: usize,
    coll_sel: usize,
) -> Vec<(Bounds, Selection)> {
    let window = collection_window(defs_len, coll_sel, layout.list_rows.len());
    let mut hits = Vec::new();
    for (slot, row) in layout.list_rows.iter().enumerate() {
        let index = window.start + slot;
        if !window.contains(&index) {
            break;
        }
        hits.push((*row, Selection::Row(index)));
    }
    hits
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

/// État de découverte d'un emplacement de collection (`IceAgeCollections`,
/// quatre `u32` par collection, `research/14-collections.md` et
/// `FUN_00830dcc`/`FUN_00830d64`).
///
/// - `0` : emplacement vide, membre pas encore découvert ;
/// - `4` (`SLOT_COMPLETE_STATE`) : emplacement complet (décoration ou animal
///   évolutif arrivé au dernier stade) ;
/// - toute autre valeur positive : stade d'un animal évolutif, donc membre
///   déjà découvert mais collection encore incomplète.
///
/// Confiance élevée sur la table et les valeurs ; le marqueur visuel d'un
/// emplacement intermédiaire n'a aucune source de dessin (aucun indice dans
/// `research/14` ni `research/31`) : il reste sans cadenas ni coche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CollectionMemberState {
    Missing,
    Discovered,
    Complete,
}

/// État de la récompense d'une collection pour la galerie, dérivé du cœur
/// (`CollectionLog::is_complete` et `CollectionLog::rewards`).
///
/// - `InProgress` : collection incomplète, aucune récompense due ;
/// - `Due` : collection complète, la récompense est encore en file dans le
///   cœur (`CollectionLog::rewards`), donc pas encore attribuée par le client ;
/// - `Received` : collection complète dont la file du cœur ne porte plus la
///   récompense : elle a été créditée puis retirée (`take_rewards`). Le cœur
///   ignorant désormais toute collection complète (`on_event`), aucune
///   nouvelle remise n'est possible, même après un aller-retour dans la vue.
///
/// Différence assumée avec `ui_completion::reward_status`, qui répond `Due`
/// après `take_rewards` (le cœur ne garde aucun marqueur « déjà vue ») : la
/// galerie a besoin d'un état stable après retour.
///
/// Limite connue : une collection complète dont le crédit est bloqué par un
/// drapeau monde (`CollectionLog::on_event`) n'émet jamais de récompense et
/// apparaît donc `Received` alors qu'elle n'a rien versé (confiance moyenne).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CollectionRewardState {
    InProgress,
    Due,
    Received,
}

/// État de la récompense de la collection `name`, strictement relu dans le
/// cœur. `None` si la collection est inconnue du journal.
pub(super) fn collection_reward_state(
    log: &CollectionLog,
    name: &str,
) -> Option<CollectionRewardState> {
    if log.def(name).is_none() {
        return None;
    }
    if !log.is_complete(name) {
        return Some(CollectionRewardState::InProgress);
    }
    if log.rewards().iter().any(|r| r.collection == name) {
        Some(CollectionRewardState::Due)
    } else {
        Some(CollectionRewardState::Received)
    }
}

/// Fraction de progression de la barre : `present / total` borné à `[0, 1]`.
/// Une collection sans emplacement requis (`total == 0`) reste à zéro et la
/// barre ne dépasse jamais sa largeur, même si la sauvegarde contient plus
/// d'emplacements complets que prévu.
pub(super) fn collection_fraction(present: usize, total: usize) -> f32 {
    if total == 0 {
        0.0
    } else {
        (present as f32 / total as f32).clamp(0.0, 1.0)
    }
}

/// État de découverte de l'emplacement `slot` (0..4). `None` (sauvegarde
/// absente) ou un index hors bornes valent emplacement manquant.
pub(super) fn collection_member_state(
    states: Option<[u32; 4]>,
    slot: usize,
) -> CollectionMemberState {
    let Some(state) = states.and_then(|s| s.get(slot).copied()) else {
        return CollectionMemberState::Missing;
    };
    if state == reborn_formats::collections::SLOT_COMPLETE_STATE {
        CollectionMemberState::Complete
    } else if state != 0 {
        CollectionMemberState::Discovered
    } else {
        CollectionMemberState::Missing
    }
}

/// Vignettes de membres d'une collection : chaque carte reçoit l'identifiant
/// de son propre emplacement (`21_012`, quatre emplacements) et l'état de
/// découverte du **même** index. Les emplacements au-delà de quatre ou vides
/// de la table ne produisent aucune carte.
pub(super) fn collection_member_cards<'a>(
    animals: &'a [String],
    states: Option<[u32; 4]>,
) -> Vec<(usize, &'a str, CollectionMemberState)> {
    animals
        .iter()
        .enumerate()
        .take(4)
        .map(|(slot, name)| (slot, name.as_str(), collection_member_state(states, slot)))
        .collect()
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
    /// Marqueur « récompense déjà reçue », à droite des deux montants.
    pub reward_check: Bounds,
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
        // COL04 : coche « déjà reçue » hors des deux montants (les glands
        // s'arrêtent à 0,86 de la barre).
        let reward_check = relative(reward_bar, 0.87, 0.2, 0.1, 0.6);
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
            reward_check,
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

/// Zone du montant à droite de l'icône de devise. L'icône occupe le carré
/// `0.10..0.74` de `min(w, h)` (centre 0.42, demi-côté 0.32) ; le texte
/// commence à 0.84 : aucun recouvrement possible.
fn currency_text_area(bounds: Bounds) -> Bounds {
    let side = bounds.h.min(bounds.w);
    Bounds {
        x: bounds.x + side * 0.84,
        y: bounds.y,
        w: (bounds.w - side * 0.84).max(0.0),
        h: bounds.h,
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
    let text_area = currency_text_area(bounds);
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

#[allow(clippy::too_many_arguments)]
fn purchase_summary_for(
    lang: &HashMap<String, String>,
    sim: &Simulation<'_>,
    catalog: &Catalog,
    prog_tables: &ProgressionTables,
    shop_prices: &HashMap<String, u32>,
    name: &str,
    level: u32,
    ql: Option<&QuestLog>,
) -> PurchaseSummary {
    let refusal = shop_unlock_refusal(prog_tables, name, level);
    let quote = item_cost(sim, name);
    let listed = shop_prices.get(name).copied();
    let placeable = placement_capacity(
        sim.grid(),
        catalog.elements.get(name).map(|e| (e.width, e.height)),
    );
    let balance = quote.and_then(|(slot, _)| sim.balance(slot));
    purchase_summary(
        lang,
        ql,
        refusal.as_ref(),
        quote,
        balance,
        placeable,
        listed,
    )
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

/// Contenu d'aperçu d'un élément résolu : l'animation de l'élément si la
/// feuille en possède une, sinon la frame 0 de la feuille (élément sans
/// animation, comme la visionneuse du client). `None` traduit une entrée sans
/// variante exploitable (animation hors bornes, feuille sans frame) : l'aperçu
/// retombe alors sur le pictogramme client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PreviewContent {
    Animation(usize),
    Frame(usize),
}

/// Choix d'aperçu à partir de l'en-tête BSPRITE de la feuille résolue.
/// Aucun type d'élément n'entre dans la décision : animal, habitat et décor
/// gardent la même règle (l'identité vient du nom d'élément résolu par
/// `World::resolve`, research/75 et SRC03).
pub(super) fn preview_content(
    anim: usize,
    animations: usize,
    frames: usize,
) -> Option<PreviewContent> {
    if frames == 0 {
        return None;
    }
    if animations == 0 {
        return Some(PreviewContent::Frame(0));
    }
    (anim < animations).then_some(PreviewContent::Animation(anim))
}

/// Vrai si le frame `index` du BSPRITE produit au moins une commande de
/// dessin : même règle que `reborn_render` (module `Image` dans les bornes de
/// l'atlas, largeur et hauteur non nulles). Un frame sans module, un module
/// marqueur ou un indice hors bornes ne dessine rien.
pub(super) fn frame_drawable(header: &BspriteHeader, index: usize) -> bool {
    let Some(frame) = header.frames.get(index) else {
        return false;
    };
    let start = usize::from(frame.first_fmodule);
    let Some(end) = start.checked_add(usize::from(frame.fmodule_count)) else {
        return false;
    };
    let Some(modules) = header.fmodules.get(start..end) else {
        return false;
    };
    modules.iter().any(|fm| {
        let packed = reborn_core::anim::packed_index(fm.module, fm.flags);
        let Some(&reborn_formats::bsprite::Module::Image { x, y, w, h }) =
            header.modules.get(packed)
        else {
            return false;
        };
        x >= 0
            && y >= 0
            && w > 0
            && h > 0
            && i32::from(x) + i32::from(w) <= i32::from(header.width)
            && i32::from(y) + i32::from(h) <= i32::from(header.height)
    })
}

/// Pose retenue pour la vignette de vente (FAU04). La vignette reste **fixe**
/// (aucun temps de jeu : `elapsed_ms` vaut 0 pour une séquence valide au rang
/// 0), mais une première pose **vide** glisse vers la première pose non vide
/// de la **même** séquence : le repli appartient toujours à la séquence
/// demandée, jamais à une autre animation ni à un autre élément. Une feuille
/// sans animation n'a pas de séquence de repli : sa frame 0 vide rend `None`
/// et `card_preview` affiche le pictogramme client.
///
/// `None` aussi pour une référence invalide (animation ou frame hors bornes,
/// séquence vide ou à durée nulle : `Timeline::new` refuse alors la séquence,
/// SRC07 C5, propriétaire ANI01).
pub(super) fn preview_pose(
    header: &BspriteHeader,
    content: PreviewContent,
) -> Option<(PreviewContent, u64)> {
    match content {
        PreviewContent::Frame(index) => frame_drawable(header, index).then_some((content, 0)),
        PreviewContent::Animation(index) => {
            let anim = *header.anims.get(index)?;
            // Même validation que le lecteur de rendu.
            reborn_core::anim::Timeline::new(
                anim,
                &header.aframes,
                header.frames.len(),
                WORLD_TICK_MS,
            )?;
            let start = usize::try_from(anim.first_aframe as i16).ok()?;
            let count = usize::from(anim.aframe_count as u8);
            let steps = header.aframes.get(start..start.checked_add(count)?)?;
            let mut elapsed = 0u64;
            for step in steps {
                let frame = reborn_core::anim::packed_index(step.frame, step.flags);
                if frame_drawable(header, frame) {
                    return Some((content, elapsed));
                }
                elapsed += u64::from(step.time) * u64::from(WORLD_TICK_MS);
            }
            None
        }
    }
}

/// Ajuste les commandes d'aperçu dans `dst` : la pose entière est centrée et
/// son ratio conservé, quelles que soient les origines négatives. `None` si
/// aucune commande n'est produite ou si la zone d'accueil est dégénérée.
pub(super) fn fit_preview(draws: &mut [RenderDraw], dst: Rect) -> Option<(Vec2, f32)> {
    let src = draws
        .iter()
        .map(|d| {
            let r = d.destination;
            Rect::new(r.origin[0], r.origin[1], r.size[0], r.size[1])
        })
        .reduce(|a, b| a.combine_with(b))?;
    let (offset, scale) = preview_transform(src, dst)?;
    for d in draws {
        let r = &mut d.destination;
        r.origin = [
            r.origin[0] * scale + offset.x,
            r.origin[1] * scale + offset.y,
        ];
        r.size = [r.size[0] * scale, r.size[1] * scale];
    }
    Some((offset, scale))
}

/// Zone d'aperçu de la fiche de détail : même article que la carte, seule la
/// zone d'accueil change (l'identité vient du nom d'élément transmis).
fn detail_art(detail: Bounds) -> Bounds {
    relative(detail, 0.12, 0.21, 0.76, 0.31)
}

// Une animation vide ne doit ni laisser une case blanche ni faire croire
// que l'article est verrouillé. Pictogramme client d'aperçu manquant.
fn card_preview(ui: &Ui<'_, '_>, world: &mut World, name: &str, area: Bounds, fx: Effect) {
    if preview(ui, world, name, area, fx) {
        return;
    }
    let rect = ui.pixel_rect(area.rect());
    let c = rect.center();
    let r = rect.w.min(rect.h) * 0.28;
    let ink = with_alpha(ui_reborn::INK, fx.alpha * 0.52);
    let stroke = (r * 0.09).max(1.);
    draw_rectangle_lines(c.x - r, c.y - r * 0.8, r * 2., r * 1.6, stroke * 2., ink);
    draw_circle(c.x - r * 0.5, c.y - r * 0.36, r * 0.16, ink);
    draw_triangle(
        vec2(c.x - r * 0.8, c.y + r * 0.6),
        vec2(c.x + r * 0.8, c.y + r * 0.6),
        vec2(c.x + r * 0.24, c.y - r * 0.25),
        ink,
    );
    draw_line(
        c.x - r * 1.12,
        c.y + r,
        c.x + r * 1.12,
        c.y - r,
        stroke,
        ink,
    );
}

fn preview(ui: &Ui<'_, '_>, world: &mut World, name: &str, area: Bounds, fx: Effect) -> bool {
    let Some(sprite) = world.resolve(name) else {
        return false;
    };
    let Some(atlas) = render_atlas(ui.atlases, &world.extra, sprite.sheet) else {
        return false;
    };
    let header = atlas.header;
    // Un élément sans animation (feuille sans animation) garde son aperçu :
    // frame 0 statique, comme la visionneuse. Une variante hors bornes reste
    // un repli (SRC03 F4).
    // FAU04 : pose fixe, au rang 0 si sa pose dessine quelque chose ; sinon
    // première pose non vide de la même séquence (jamais une autre).
    let Some((content, elapsed_ms)) =
        preview_content(sprite.anim, header.anims.len(), header.frames.len())
            .and_then(|content| preview_pose(header, content))
    else {
        return false;
    };
    let content = match content {
        PreviewContent::Animation(index) => Content::Animation {
            atlas,
            index,
            elapsed_ms,
            tick_ms: WORLD_TICK_MS,
            plays: 0,
        },
        PreviewContent::Frame(index) => Content::Frame(atlas, index),
    };
    let item = Item::new(content, [0., 0.]);
    let mut draws = compose(ui.view, &[item]);
    if fit_preview(&mut draws, ui.pixel_rect(area.rect())).is_none() {
        return false;
    }
    flush_draws(
        ui.atlases,
        &world.extra,
        &draws,
        with_alpha(WHITE, fx.alpha),
    );
    true
}

/// Zone de touche de la fermeture de la boutique : disponible hors modale et
/// indépendante de la page défilée (`shop_scroll`/`start` ne la déplacent pas).
pub(super) fn shop_close_hit(layout: &ShopLayout, modal: bool) -> Option<Bounds> {
    (!modal).then_some(layout.close)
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
    if let Some(close) = shop_close_hit(&layout, modal) {
        hits.add(close.rect(), Selection::Close);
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
        card_preview(ui, world, name, card.art, fx);
        draw_info(ui, card.info, fx);
        if !modal {
            hits.add(card.info.rect(), Selection::Info(index));
        }
        let refusal = shop_unlock_refusal(prog_tables, name, level);
        let quote_pair = item_cost(sess.simulation(), name);
        let quote = quote_pair.map(|(_, amount)| amount);
        let listed = shop_prices.get(name).copied();
        let placeable = placement_capacity(
            sess.simulation().grid(),
            catalog.elements.get(name).map(|e| (e.width, e.height)),
        );
        let status = entry_status_with_capacity(
            ui.lang,
            Some(ql),
            refusal.as_ref(),
            quote,
            listed,
            placeable,
        );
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
        let acorn = currency_is_acorn(entry_currency_slot(quote_pair, prog_tables, name));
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
            card_preview(ui, world, name, detail_art(layout.detail), fx);
            if let Some(desc) = item_description(ui.lang, &loc) {
                ui.paragraph(layout.detail_desc, &desc, 0.55, dark, Align::Left, fx);
            }
            let summary = purchase_summary_for(
                ui.lang,
                sess.simulation(),
                catalog,
                prog_tables,
                shop_prices,
                name,
                level,
                Some(ql),
            );
            if let Some(reason) = summary.reason.as_deref() {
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
            let buy_enabled = summary.can_buy;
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
        let summary = items.get(shop_idx).copied().map(|name| {
            purchase_summary_for(
                ui.lang,
                sess.simulation(),
                catalog,
                prog_tables,
                shop_prices,
                name,
                level,
                Some(ql),
            )
        });
        let acorn = currency_is_acorn(summary.as_ref().and_then(|summary| summary.slot).or_else(
            || {
                items.get(shop_idx).copied().and_then(|name| {
                    entry_currency_slot(item_cost(sess.simulation(), name), prog_tables, name)
                })
            },
        ));
        let can_buy = summary.as_ref().is_some_and(|summary| summary.can_buy);
        if let Some(summary) = summary.as_ref() {
            if !summary.cost.is_empty() {
                draw_currency(ui, layout.confirm_cost, acorn, &summary.cost, white, fx);
            }
            if !summary.balance.is_empty() {
                draw_currency(
                    ui,
                    layout.confirm_balance,
                    acorn,
                    &summary.balance,
                    white,
                    fx,
                );
            }
            if !summary.currency.is_empty() {
                text_in(
                    ui,
                    layout.confirm_currency,
                    &summary.currency,
                    0.5,
                    white,
                    Align::Center,
                    fx,
                );
            }
            if let Some(capacity) = summary.capacity.as_deref() {
                text_in(
                    ui,
                    layout.confirm_capacity,
                    capacity,
                    0.48,
                    white,
                    Align::Center,
                    fx,
                );
            }
            if let Some(reason) = summary.reason.as_deref() {
                text_in(
                    ui,
                    layout.confirm_reason,
                    reason,
                    0.48,
                    white,
                    Align::Center,
                    fx,
                );
            }
        }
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
        draw_button(ui, layout.confirm_yes, yes.as_deref(), true, can_buy, fx);
        hits.add(layout.confirm_cancel.rect(), Selection::Cancel);
        if can_buy {
            hits.add(layout.confirm_yes.rect(), Selection::Confirm);
        }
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
    }
    for (bounds, selection) in store_frame_hits(frame) {
        hits.add(bounds.rect(), selection);
    }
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
            let grid = sess.simulation().grid();
            let items = inventory_items(sess.simulation(), catalog);
            if items.is_empty() {
                // INV01 / SRC06 C6 : même libellé localisé de liste vide que
                // la boutique, jamais un titre suivi d'un compteur « (0) ».
                let text = empty_list_label(ui.lang);
                text_in(ui, layout.panel, &text, 0.9, white, Align::Center, fx);
            }
            let page = layout.cards.len();
            let window = inventory_window(items.len(), inv_sel, page);
            let start = window.start;
            let place_label = ui_reborn::localized(ui.lang, "MainLottery_Button_Place");
            // INV02 / SRC06 C7 : le bouton de pose n'est actif que si la grille
            // du cœur peut accueillir l'empreinte de l'élément ; sans place,
            // aucune zone de touche `Place` n'est enregistrée.
            let placeable: Vec<bool> = items
                .iter()
                .map(|(name, _)| {
                    inventory_place_enabled(
                        grid,
                        catalog
                            .elements
                            .get(name.as_str())
                            .map(|e| (e.width, e.height)),
                    )
                })
                .collect();
            for (bounds, selection) in inventory_page_hits(&layout, &placeable, inv_sel) {
                hits.add(bounds.rect(), selection);
            }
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
                card_preview(ui, world, name, card.art, fx);
                let qty = format!("x{count}");
                text_in(ui, card.qty, &qty, 0.62, dark, Align::Center, fx);
                let enabled = placeable.get(index).copied().unwrap_or(false);
                draw_button(ui, card.place, place_label.as_deref(), true, enabled, fx);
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
            let selected = active_collection(defs.len(), coll_sel).unwrap_or(0);
            let page = layout.list_rows.len();
            let window = collection_window(defs.len(), selected, page);
            let start = window.start;
            for (bounds, selection) in collection_content_hits(&layout, defs.len(), selected) {
                hits.add(bounds.rect(), selection);
            }
            for (slot, row_bounds) in layout.list_rows.iter().enumerate() {
                let index = start + slot;
                if !window.contains(&index) {
                    break;
                }
                let Some(def) = defs.get(index) else {
                    break;
                };
                let is_selected = index == selected;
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
                // COL04 : fraction bornée, la barre ne déborde jamais.
                let fraction = collection_fraction(present, total);
                let fill = Bounds {
                    x: layout.progress_bar.x,
                    y: layout.progress_bar.y,
                    w: layout.progress_bar.w * fraction,
                    h: layout.progress_bar.h,
                };
                ui.rectangle(fill.rect(), with_alpha(ui_reborn::GREEN, a));
                for (slot, animal, discovery) in collection_member_cards(&def.animals, states) {
                    let cell = layout.animal_cards[slot];
                    let card = CollectionCardLayout::from_cell(cell);
                    ui.rectangle(card.card.rect(), with_alpha(ui_reborn::CARD, a));
                    ui.outline(card.card.rect(), 1.5, with_alpha(rgba(14, 18, 18, 80), a));
                    let loc = element_label(ui.lang, Some(catalog), animal);
                    text_in(ui, card.name, &loc, 0.55, dark, Align::Center, fx);
                    let art = relative(cell, 0.07, 0.34, 0.86, 0.6);
                    let status = if preview(ui, world, animal, art, fx) {
                        relative(cell, 0.7, 0.65, 0.28, 0.32)
                    } else {
                        card.status
                    };
                    // COL03 : la coche ne marque que l'emplacement complet,
                    // le cadenas que l'emplacement vide. Un membre découvert
                    // à un stade intermédiaire n'affiche plus de cadenas.
                    match discovery {
                        CollectionMemberState::Complete => draw_check(ui, status, fx),
                        CollectionMemberState::Missing => draw_lock(ui, status, fx),
                        CollectionMemberState::Discovered => {}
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
                // Récompense déjà reçue : montants atténués et coche, sans
                // nouvelle clé `.LANG` (aucune clé « déjà reçue » prouvée).
                let received = collection_reward_state(sess.collections(), &def.name)
                    == Some(CollectionRewardState::Received);
                let reward_fx = Effect {
                    alpha: if received { a * 0.55 } else { a },
                    ..fx
                };
                draw_currency(
                    ui,
                    layout.reward_coins,
                    false,
                    &coins,
                    ui_reborn::INK,
                    reward_fx,
                );
                draw_currency(
                    ui,
                    layout.reward_acorns,
                    true,
                    &acorns,
                    ui_reborn::INK,
                    reward_fx,
                );
                if received {
                    draw_check(ui, layout.reward_check, fx);
                }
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

    fn preview_draw(texture: u32, x: f32, y: f32, w: f32, h: f32) -> RenderDraw {
        RenderDraw {
            texture,
            source: RenderRect {
                origin: [0., 0.],
                size: [w, h],
            },
            destination: RenderRect {
                origin: [x, y],
                size: [w, h],
            },
            flags: 0,
            alpha: 1.,
        }
    }

    fn preview_draw_flipped(texture: u32, x: f32, y: f32, w: f32, h: f32) -> RenderDraw {
        let mut draw = preview_draw(texture, x, y, w, h);
        draw.flags = 1;
        draw
    }

    fn drawn_bounds(draws: &[RenderDraw]) -> Rect {
        draws
            .iter()
            .map(|d| {
                let r = d.destination;
                Rect::new(r.origin[0], r.origin[1], r.size[0], r.size[1])
            })
            .reduce(|a, b| a.combine_with(b))
            .unwrap()
    }

    #[test]
    fn preview_content_distinguishes_three_species_and_a_still_element() {
        // Trois éléments synthétiques : animal, habitat et décor, chacun avec
        // sa propre archive et sa variante (type_ délibérément différent).
        let kinds = [
            ("ani_alpha", 0u16, 1001u16, 2u16),
            ("hab_beta", 4, 1102, 5),
            ("deco_gamma", 2, 1203, 0),
        ];
        let mut contents = Vec::new();
        for (name, type_, sprite_id, anim) in kinds {
            let mut element = shop_element(name, type_, 0);
            element.sprite_id = sprite_id;
            element.anim = anim;
            let blob = reborn_formats::tables::sprite_archive(element.sprite_id).unwrap();
            let content = preview_content(element.anim as usize, 6, 8).unwrap();
            contents.push((blob, content));
        }
        // Les trois archives et les trois variantes restent distinctes, quel
        // que soit le type d'élément (animal, habitat, décor).
        assert_ne!(contents[0].0, contents[1].0);
        assert_ne!(contents[1].0, contents[2].0);
        assert_ne!(contents[0].1, contents[1].1);
        assert_eq!(contents[0].1, PreviewContent::Animation(2));
        assert_eq!(contents[1].1, PreviewContent::Animation(5));
        assert_eq!(contents[2].1, PreviewContent::Animation(0));
        // Un élément sans animation (feuille à frames seules) affiche sa
        // frame 0 au lieu du pictogramme d'aperçu manquant.
        let still = preview_content(0, 0, 3);
        assert_eq!(still, Some(PreviewContent::Frame(0)));
        assert!(contents.iter().all(|(_, c)| Some(*c) != still));
        // Feuille sans frame ou variante hors bornes : repli explicite.
        assert_eq!(preview_content(0, 0, 0), None);
        assert_eq!(preview_content(6, 6, 8), None);
    }

    /// En-tête BSPRITE synthétique : un module image valide, trois frames
    /// (vide, module valide, module hors bornes) et une animation à trois
    /// poses. Aucun fichier de cache n'est lu.
    fn preview_header() -> BspriteHeader {
        use reborn_formats::bsprite::{AFrame, Anim, FModule, Frame, Module};
        let frame = |first, count| Frame {
            first_fmodule: first,
            fmodule_count: count,
            rect_count: 0,
            bounds: None,
            collision: None,
        };
        BspriteHeader {
            flags: 0,
            modules: vec![Module::Image {
                x: 0,
                y: 0,
                w: 8,
                h: 8,
            }],
            fmodules: vec![FModule {
                module: 0,
                x: -4,
                y: -8,
                flags: 0,
            }],
            rects: vec![],
            // frame 0 : aucun module ; frame 2 : module hors bornes.
            frames: vec![frame(0, 0), frame(0, 1), frame(0, 1)],
            aframes: vec![
                AFrame {
                    frame: 0,
                    time: 3,
                    x: 0,
                    y: 0,
                    flags: 0,
                },
                AFrame {
                    frame: 2,
                    time: 2,
                    x: 0,
                    y: 0,
                    flags: 0,
                },
                AFrame {
                    frame: 1,
                    time: 1,
                    x: 0,
                    y: 0,
                    flags: 0,
                },
            ],
            anims: vec![Anim {
                first_aframe: 0,
                aframe_count: 3,
            }],
            width: 16,
            height: 16,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        }
    }

    #[test]
    fn preview_pose_skips_empty_poses_inside_the_same_sequence_only() {
        // FAU04 : vignette fixe, première pose vide, séquence valide,
        // référence invalide. La pose de repli appartient à la séquence.
        use reborn_formats::bsprite::{Anim, FModule, Module};
        let mut header = preview_header();
        // La frame 2 pointe un module inexistant (indice 5).
        header.fmodules.push(FModule {
            module: 5,
            x: 0,
            y: 0,
            flags: 0,
        });
        header.frames[2].first_fmodule = 1;
        assert!(!frame_drawable(&header, 0));
        assert!(frame_drawable(&header, 1));
        assert!(!frame_drawable(&header, 2));
        // Séquence valide : rang 0 vide, rang 1 hors bornes, rang 2 dessinable.
        let content = PreviewContent::Animation(0);
        let (picked, elapsed) = preview_pose(&header, content).unwrap();
        assert_eq!(picked, content, "le repli reste dans la même séquence");
        assert_eq!(elapsed, 5);
        // Le lecteur de rendu échantillonne bien le rang 2 (frame 1) à cet
        // instant, et la vignette ne bouge pas : le même appel redonne 5.
        let timeline = reborn_core::anim::Timeline::new(
            header.anims[0],
            &header.aframes,
            header.frames.len(),
            WORLD_TICK_MS,
        )
        .unwrap();
        let pose = timeline.sample(elapsed, 0);
        assert_eq!(pose.rank, 2);
        assert_eq!(pose.frame, Some(1));
        assert_eq!(preview_pose(&header, content), Some((content, elapsed)));
        // Première pose valide (frame 1 en rang 0) : rien à décaler.
        let mut ready = preview_header();
        ready.aframes[0].frame = 1;
        assert_eq!(
            preview_pose(&ready, content),
            Some((content, 0)),
            "une séquence valide au rang 0 reste fixe"
        );
        // Séquence entièrement vide : aucun repli, pictogramme client.
        let mut empty = preview_header();
        for step in &mut empty.aframes {
            step.frame = 0;
        }
        assert_eq!(preview_pose(&empty, content), None);
        // Référence invalide : animation hors bornes, frame hors bornes.
        assert_eq!(preview_pose(&header, PreviewContent::Animation(9)), None);
        assert_eq!(preview_pose(&header, PreviewContent::Frame(99)), None);
        // Feuille sans animation : seule la frame 0 est candidate.
        let still = BspriteHeader {
            anims: vec![],
            ..preview_header()
        };
        assert_eq!(
            preview_pose(&still, PreviewContent::Frame(0)),
            None,
            "frame 0 vide sans séquence : pas de repli inventé"
        );
        assert_eq!(
            preview_pose(&still, PreviewContent::Frame(1)),
            Some((PreviewContent::Frame(1), 0))
        );
        // Durée nulle : le lecteur refuse la séquence (SRC07 C5), la vignette
        // ne choisit donc aucune pose.
        let mut zero = preview_header();
        zero.aframes[1].time = 0;
        zero.anims = vec![Anim {
            first_aframe: 0,
            aframe_count: 3,
        }];
        assert_eq!(preview_pose(&zero, content), None);
        // Module dans les bornes mais de taille nulle : jamais dessinable.
        let mut degenerate = preview_header();
        degenerate.modules = vec![Module::Image {
            x: 0,
            y: 0,
            w: 0,
            h: 8,
        }];
        assert!(!frame_drawable(&degenerate, 1));
        assert_eq!(
            preview_pose(&degenerate, PreviewContent::Animation(0)),
            None
        );
    }

    #[test]
    fn preview_fits_tall_wide_flipped_and_negative_origin_animals_without_covering_controls() {
        // FAU03 : cadrage depuis les commandes de rendu et la zone réservée.
        // Quatre poses synthétiques : haute, large, retournée (flags) et
        // origine négative, dans les quatre tailles utiles.
        let make_poses = || {
            vec![
                // (draws, haut/large, retourné)
                (vec![preview_draw(1, -25., -180., 50., 360.)], true, false),
                (vec![preview_draw(2, -160., -15., 320., 30.)], false, false),
                (
                    vec![preview_draw_flipped(3, -60., -40., 120., 80.)],
                    false,
                    true,
                ),
                (
                    vec![
                        preview_draw(4, -90., -70., 120., 60.),
                        preview_draw(4, -20., -10., 110., 80.),
                    ],
                    false,
                    false,
                ),
            ]
        };
        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
            let layout = ShopLayout::new(width, height);
            let card = ShopCardLayout::from_cell(layout.grid[0]);
            // Le nom, le prix et le bouton info restent dégagés de l'aperçu.
            assert!(!card.art.overlaps(card.name), "{width}x{height}");
            assert!(!card.art.overlaps(card.price), "{width}x{height}");
            assert!(!card.art.overlaps(card.info), "{width}x{height}");
            assert!(!card.name.overlaps(card.info), "{width}x{height}");
            assert!(!card.price.overlaps(card.info), "{width}x{height}");
            inside(card.art, card.card);
            inside(card.info, card.card);
            for (draws, tall, flipped) in make_poses() {
                let mut fitted: Vec<RenderDraw> = draws
                    .iter()
                    .map(|d| RenderDraw {
                        texture: d.texture,
                        source: RenderRect {
                            origin: d.source.origin,
                            size: d.source.size,
                        },
                        destination: RenderRect {
                            origin: d.destination.origin,
                            size: d.destination.size,
                        },
                        flags: d.flags,
                        alpha: d.alpha,
                    })
                    .collect();
                let original = drawn_bounds(&fitted);
                let original_ratio = original.w / original.h;
                let original_flags: Vec<u8> = draws.iter().map(|d| d.flags).collect();
                let (_, scale) = fit_preview(&mut fitted, card.art.rect()).unwrap();
                assert!(scale > 0., "{width}x{height}");
                let bounds = drawn_bounds(&fitted);
                // Proportions conservées (haut/large inchangés).
                assert!(
                    (bounds.w / bounds.h - original_ratio).abs() < 1e-4,
                    "{width}x{height} tall={tall} ratio"
                );
                if tall {
                    assert!(bounds.h > bounds.w);
                }
                if !tall && !flipped && original.w > original.h {
                    assert!(bounds.w > bounds.h);
                }
                // Pose centrée dans la zone et contenue dedans.
                let zone = card.art;
                assert!((bounds.center().x - zone.rect().center().x).abs() < 0.01);
                assert!((bounds.center().y - zone.rect().center().y).abs() < 0.01);
                assert!(bounds.w <= zone.w + 0.01);
                assert!(bounds.h <= zone.h + 0.01);
                assert!(bounds.x >= zone.x - 0.01 && bounds.y >= zone.y - 0.01);
                assert!(bounds.x + bounds.w <= zone.x + zone.w + 0.01);
                assert!(bounds.y + bounds.h <= zone.y + zone.h + 0.01);
                // Aucun recouvrement du nom, du prix ni du bouton info.
                for control in [card.name, card.price, card.info] {
                    let r = control.rect();
                    assert!(
                        bounds.x + bounds.w <= r.x + 0.01
                            || r.x + r.w <= bounds.x + 0.01
                            || bounds.y + bounds.h <= r.y + 0.01
                            || r.y + r.h <= bounds.y + 0.01,
                        "{width}x{height} aperçu sur contrôle {control:?}"
                    );
                }
                // Le retournement (flags) est porté par la commande, jamais
                // perdu ni transformé en taille négative.
                assert_eq!(
                    fitted.iter().map(|d| d.flags).collect::<Vec<_>>(),
                    original_flags
                );
                assert!(fitted
                    .iter()
                    .all(|d| d.destination.size[0] >= 0. && d.destination.size[1] >= 0.));
            }
            // Origine entièrement négative : union centrée, jamais rognée.
            let mut negative = vec![preview_draw(5, -500., -400., 40., 30.)];
            let fit = fit_preview(&mut negative, card.art.rect()).unwrap();
            assert!(fit.1 > 0.);
            let bounds = drawn_bounds(&negative);
            assert!((bounds.center().x - card.art.center()[0]).abs() < 0.01);
            assert!((bounds.center().y - card.art.center()[1]).abs() < 0.01);
        }
    }

    #[test]
    fn card_and_detail_keep_the_same_preview_identity() {
        let shop: Vec<String> = ["ani_alpha", "ani_beta", "ani_gamma", "ani_still"]
            .into_iter()
            .map(String::from)
            .collect();
        let layout = ShopLayout::new(1168., 730.);
        let items = category_items(&shop, 3);
        assert_eq!(items.len(), 4);
        let window = shop_page_window(items.len(), 0, SHOP_PAGE);
        for (slot, index) in window.enumerate() {
            let card = ShopCardLayout::from_cell(layout.grid[slot]);
            // La carte (via l'index de la grille) et le détail (via `shop_idx`)
            // désignent la même entrée de la même liste filtrée.
            let card_name = items.get(index).map(|s| s.as_str());
            let detail_name = items.get(index).map(|s| s.as_str());
            assert_eq!(card_name, detail_name);
            assert_eq!(card_name, Some(shop[index].as_str()));
            // Même pose source que la carte : seule la zone d'accueil change.
            let mut card_draws = vec![
                preview_draw(7, -30., -20., 60., 40.),
                preview_draw(7, 10., 5., 25., 25.),
            ];
            let mut detail_draws = vec![
                preview_draw(7, -30., -20., 60., 40.),
                preview_draw(7, 10., 5., 25., 25.),
            ];
            let card_fit = fit_preview(&mut card_draws, card.art.rect()).unwrap();
            let detail_fit =
                fit_preview(&mut detail_draws, detail_art(layout.detail).rect()).unwrap();
            for (draw, other) in card_draws.iter().zip(&detail_draws) {
                assert_eq!(draw.texture, other.texture);
                assert_eq!(draw.flags, other.flags);
                let ratio = |d: &RenderDraw| d.destination.size[0] / d.destination.size[1];
                assert!((ratio(draw) - ratio(other)).abs() < 1e-5);
            }
            assert!(card_fit.1 > 0. && detail_fit.1 > 0.);
            for (draws, zone) in [
                (&card_draws, card.art.rect()),
                (&detail_draws, detail_art(layout.detail).rect()),
            ] {
                let bounds = drawn_bounds(draws);
                assert!((bounds.center().x - zone.center().x).abs() < 0.01);
                assert!((bounds.center().y - zone.center().y).abs() < 0.01);
                assert!(bounds.w <= zone.w + 0.01 && bounds.h <= zone.h + 0.01);
            }
        }
        // Liste vide : ni carte ni détail, aucune identité inventée.
        assert!(fit_preview(&mut [], layout.grid[0].rect()).is_none());
    }

    #[test]
    fn shop_layout_fits_reference_and_window_sizes() {
        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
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
            // Zones du cadre principal disjointes entre elles.
            assert!(!layout.title.overlaps(layout.tabs));
            assert!(!layout.title.overlaps(layout.panel));
            assert!(!layout.tabs.overlaps(layout.panel));
            assert!(!layout.title.overlaps(layout.close));
            assert!(!layout.tabs.overlaps(layout.close));
            assert!(!layout.panel.overlaps(layout.close));
            // Les compteurs de soldes ne recouvrent ni le titre ni la fermeture.
            for x in [50.0, 69.0] {
                let counter = Bounds::percent(width, height, [x, 0.3, 18.0, 7.5]);
                assert!(!counter.overlaps(layout.close));
                assert!(!counter.overlaps(layout.title));
                assert!(!counter.overlaps(layout.panel));
            }
            for slot in layout.tab_slots {
                inside(slot, layout.tabs);
                assert!(!slot.overlaps(layout.tab_up));
                assert!(!slot.overlaps(layout.tab_down));
            }
            for (index, cell) in layout.grid.iter().enumerate() {
                inside(*cell, layout.content);
                inside(*cell, layout.panel);
                assert!(!cell.overlaps(layout.scrollbar));
                assert!(!cell.overlaps(layout.close));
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
            assert!(!layout.detail_name.overlaps(layout.detail_close));
            assert!(!layout.detail_desc.overlaps(layout.detail_close));
            assert!(!layout.detail_buy.overlaps(layout.detail_close));
            for bounds in [
                layout.confirm_text,
                layout.confirm_cost,
                layout.confirm_balance,
                layout.confirm_currency,
                layout.confirm_capacity,
                layout.confirm_reason,
                layout.confirm_cancel,
                layout.confirm_yes,
                layout.confirm_close,
            ] {
                inside(bounds, layout.confirm);
            }
            // Le titre de la modale s'arrête avant la croix de fermeture.
            assert!(!layout.confirm_text.overlaps(layout.confirm_close));
            for line in [
                layout.confirm_cost,
                layout.confirm_balance,
                layout.confirm_currency,
                layout.confirm_capacity,
                layout.confirm_reason,
            ] {
                assert!(!line.overlaps(layout.confirm_cancel));
                assert!(!line.overlaps(layout.confirm_yes));
                assert!(!line.overlaps(layout.confirm_text));
                assert!(!line.overlaps(layout.confirm_close));
            }
            assert!(!layout.confirm_cancel.overlaps(layout.confirm_yes));
            assert!(!layout.confirm_cancel.overlaps(layout.confirm_close));
            assert!(!layout.confirm_yes.overlaps(layout.confirm_close));
            assert!(layout.panel.x > layout.tabs.x + layout.tabs.w * 0.5);
        }
    }

    #[test]
    fn shop_close_stays_reachable_while_the_grid_scrolls() {
        // Le panneau est instancié sur le canevas de scène 938×522 puis projeté
        // dans chaque fenêtre utile par `Viewport::hud`.
        let layout = ShopLayout::new(938.0, 522.0);
        for window in [[938u32, 522], [1168, 730], [1280, 720], [1024, 768]] {
            let map = ui_reborn::ScreenMap::new(window).unwrap();
            for bounds in [
                layout.title,
                layout.tabs,
                layout.panel,
                layout.close,
                layout.confirm,
                layout.detail,
            ] {
                let projected = map.screen(bounds.render_rect());
                assert!(projected.x >= -0.01 && projected.y >= -0.01, "{window:?}");
                assert!(projected.x + projected.w <= window[0] as f32 + 0.01);
                assert!(projected.y + projected.h <= window[1] as f32 + 0.01);
            }
            let close = map.screen(layout.close.render_rect());
            let point = [close.x + close.w * 0.5, close.y + close.h * 0.5];
            for scroll in [0usize, 3, 14, 999] {
                let page = shop_page_window(20, scroll, SHOP_PAGE);
                let mut hits = Rows::new(true);
                if let Some(close) = shop_close_hit(&layout, false) {
                    hits.add(close.rect(), Selection::Close);
                }
                hits.add(layout.tab_up.rect(), Selection::TabUp);
                hits.add(layout.tab_down.rect(), Selection::TabDown);
                for (slot, bounds) in layout.tab_slots.iter().enumerate() {
                    hits.add(bounds.rect(), Selection::Category(slot));
                }
                for (slot, cell) in layout.grid.iter().enumerate() {
                    let index = page.start + slot;
                    if !page.contains(&index) {
                        break;
                    }
                    let card = ShopCardLayout::from_cell(*cell);
                    assert!(!layout.close.overlaps(card.card));
                    hits.add(card.card.rect(), Selection::Row(index));
                    hits.add(card.info.rect(), Selection::Info(index));
                    hits.add(card.price.rect(), Selection::Buy(index));
                }
                // Le défilement ne déplace ni ne masque la fermeture.
                assert_eq!(
                    hits.hit(Panel::Shop, point, window),
                    Some(Selection::Close),
                    "{window:?} scroll={scroll}"
                );
            }
            // Modale ouverte : la croix du panneau n'est plus enregistrée.
            assert!(shop_close_hit(&layout, true).is_none());
        }
    }

    #[test]
    fn shop_long_labels_fit_title_and_tab_widths() {
        let long = "Sammlungsverwaltung und Sonderangebote";
        let width_of = |text: &str| text.chars().count() as f32 * 14.;
        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
            let layout = ShopLayout::new(width, height);
            for bounds in [layout.title, layout.tab_slots[0]] {
                let available = (bounds.w - 4.0).max(1.0);
                let (scale, shown) = ui_reborn::fit_label(
                    long,
                    available,
                    0.82,
                    ui_reborn::MIN_LABEL_SCALE,
                    &width_of,
                );
                assert!(scale >= ui_reborn::MIN_LABEL_SCALE);
                assert!(
                    width_of(&shown) * scale <= available + 0.01,
                    "{width}x{height} {shown}"
                );
                assert!(shown.chars().count() > 3 && shown.ends_with("..."));
            }
        }
    }

    #[test]
    fn store_layout_fits_reference_and_window_sizes() {
        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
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
            // Le bouton de fermeture reste dans le conteneur partagé et hors
            // des onglets (ancien débordement : 95,5 % contre 92,8 %).
            inside(inventory.frame.close, inventory.frame.outer);
            inside(inventory.frame.inventory_tab, inventory.frame.outer);
            inside(inventory.frame.collections_tab, inventory.frame.outer);
            assert!(!inventory
                .frame
                .close
                .overlaps(inventory.frame.inventory_tab));
            assert!(!inventory
                .frame
                .close
                .overlaps(inventory.frame.collections_tab));
            assert!(inventory.frame.close.w >= ui_reborn::TARGET);
            assert!(inventory.frame.close.h >= ui_reborn::TARGET);
            assert_eq!(inventory.frame.close.w, inventory.frame.close.h);
            for (bounds, _) in store_frame_hits(inventory.frame) {
                inside(bounds, inventory.frame.outer);
            }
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
            inside(collections.frame.close, collections.frame.outer);
            assert!(!collections
                .frame
                .close
                .overlaps(collections.frame.collections_tab));
            inside(collections.list, collections.panel);
            inside(collections.detail, collections.panel);
            assert!(!collections.list.overlaps(collections.detail));
            assert!(!collections.panel.overlaps(collections.reward_bar));
            for row in collections.list_rows {
                assert!(row.h >= ui_reborn::TARGET);
                inside(row, collections.list);
                assert!(!row.overlaps(collections.detail));
                assert!(!row.overlaps(collections.frame.close));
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
    fn store_tabs_keep_selection_through_ten_switches_and_ignore_hidden_tab() {
        // Dix bascules d'onglet : chaque onglet garde sa propre sélection.
        let mut state = CollectionsState::new();
        assert_eq!(state.tab(), CollectionsTab::Collections);
        state.select_row(2);
        state.toggle_tab();
        assert_eq!(state.tab(), CollectionsTab::Inventory);
        state.select_row(5);
        for round in 0..10 {
            let before = state.tab();
            assert_eq!(state.toggle_tab(), before.toggled());
            assert_eq!(state.tab(), before.toggled());
            // Les sélections des deux onglets restent inchangées.
            assert_eq!(
                (state.inventory_selection(), state.collection_selection()),
                (5, 2),
                "bascule {round}"
            );
            assert_eq!(
                state.row_selection(),
                match state.tab() {
                    CollectionsTab::Inventory => 5,
                    CollectionsTab::Collections => 2,
                }
            );
        }

        // Clic sur le contenu de l'onglet masqué : jamais attribué à Place.
        let window = [1280u32, 720];
        let map = ui_reborn::ScreenMap::new(window).unwrap();
        let inventory = InventoryLayout::new(938.0, 522.0);
        let collections = CollectionsLayout::new(938.0, 522.0);
        let center = |bounds: Bounds| {
            let r = map.screen(bounds.render_rect());
            [r.x + r.w * 0.5, r.y + r.h * 0.5]
        };
        let inventory_hits = inventory_content_hits(&inventory, 12, 5);
        let collection_hits = collection_content_hits(&collections, 12, 2);
        assert!(inventory_hits
            .iter()
            .any(|(_, s)| matches!(s, Selection::Place(_))));
        assert!(collection_hits
            .iter()
            .all(|(_, s)| matches!(s, Selection::Row(_))));
        assert!(!collection_hits.is_empty());

        // Onglet Collections affiché : seuls le cadre et les lignes de la
        // galerie répondent ; un clic sur un bouton Place masqué n'achète rien.
        let mut hits: Vec<(Bounds, Selection)> = store_frame_hits(collections.frame).to_vec();
        hits.extend(collection_hits.iter().copied());
        let mut rows = Rows::new(true);
        for (bounds, selection) in &hits {
            rows.add(bounds.rect(), *selection);
        }
        for (bounds, selection) in &inventory_hits {
            if !matches!(selection, Selection::Place(_)) {
                continue;
            }
            let got = rows.hit(Panel::Collections, center(*bounds), window);
            assert!(!matches!(got, Some(Selection::Place(_))), "{bounds:?}");
        }
        // Un clic sur une ligne visible sélectionne la galerie uniquement.
        let (row_bounds, row_sel) = collection_hits[1];
        let mut state = CollectionsState::new();
        state.toggle_tab();
        state.select_row(5);
        state.toggle_tab();
        assert_eq!(state.tab(), CollectionsTab::Collections);
        assert_eq!(
            rows.hit(Panel::Collections, center(row_bounds), window),
            Some(row_sel)
        );
        if let Selection::Row(index) = row_sel {
            state.select_row(index);
        }
        assert_eq!(state.inventory_selection(), 5);
        assert_eq!(state.collection_selection(), 1);

        // Onglet Inventaire affiché : la galerie est masquée, aucun Place
        // n'est enregistré pour une ligne de collection.
        let mut rows = Rows::new(true);
        for (bounds, selection) in store_frame_hits(inventory.frame)
            .into_iter()
            .chain(inventory_hits.iter().copied())
        {
            rows.add(bounds.rect(), selection);
        }
        let (hidden_row, _) = collection_hits[4];
        let got = rows.hit(Panel::Collections, center(hidden_row), window);
        assert!(
            !matches!(got, Some(Selection::Row(index)) if index >= inventory.cards.len()),
            "ligne masquée hors grille: {got:?}"
        );
        // L'onglet actif reste toujours dessiné et cliquable (toujours visible).
        assert_eq!(
            rows.hit(
                Panel::Collections,
                center(inventory.frame.inventory_tab),
                window
            ),
            Some(Selection::InventoryTab)
        );
        assert_eq!(
            rows.hit(
                Panel::Collections,
                center(inventory.frame.collections_tab),
                window
            ),
            Some(Selection::CollectionsTab)
        );
        assert_eq!(
            rows.hit(Panel::Collections, center(inventory.frame.close), window),
            Some(Selection::Close)
        );
    }

    #[test]
    fn store_tab_labels_fit_long_language_widths() {
        let long: String = "Sammlungsverwaltung und Sonderangebote ".repeat(3);
        let width_of = |text: &str| text.chars().count() as f32 * 14.;
        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
            let frame = StoreFrame::new(width, height);
            for bounds in [frame.inventory_tab, frame.collections_tab] {
                let available = (bounds.w - 4.0).max(1.0);
                let (scale, shown) = ui_reborn::fit_label(
                    &long,
                    available,
                    0.82,
                    ui_reborn::MIN_LABEL_SCALE,
                    &width_of,
                );
                assert!(scale >= ui_reborn::MIN_LABEL_SCALE);
                assert!(width_of(&shown) * scale <= available + 0.01);
                assert!(shown.ends_with("..."));
            }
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

    #[test]
    fn shop_grid_handles_zero_one_six_seven_and_catalogue_end_without_ghost_cards() {
        // BOUT03 : 0, 1, 6, 7 éléments et fin de catalogue, sans carte fantôme
        // ni sélection hors page.
        assert!(shop_page_window(0, 0, SHOP_PAGE).is_empty());
        assert!(shop_page_window(0, 99, SHOP_PAGE).is_empty());
        assert_eq!(shop_page_window(1, 0, SHOP_PAGE), 0..1);
        assert_eq!(shop_page_window(1, 99, SHOP_PAGE), 0..1);
        assert_eq!(shop_page_window(6, 0, SHOP_PAGE), 0..6);
        assert_eq!(shop_page_window(6, 99, SHOP_PAGE), 0..6);
        // 7 éléments : première page pleine, dernière page ancrée 1..7.
        assert_eq!(shop_page_window(7, 0, SHOP_PAGE), 0..6);
        assert_eq!(shop_page_window(7, 1, SHOP_PAGE), 1..7);
        assert_eq!(shop_page_window(7, 99, SHOP_PAGE), 1..7);
        assert_eq!(shop_page_window(13, 99, SHOP_PAGE), 7..13);

        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
            let layout = ShopLayout::new(width, height);
            for total in [0usize, 1, 6, 7, 13] {
                for scroll in [0usize, 1, 5, 6, 99] {
                    let window = shop_page_window(total, scroll, SHOP_PAGE);
                    assert!(window.len() <= SHOP_PAGE, "{width}x{height}");
                    assert!(window.end <= total, "{width}x{height}");
                    let expected_len = total.min(SHOP_PAGE);
                    assert_eq!(window.len(), expected_len, "{width}x{height}");
                    if total == 0 {
                        assert!(window.is_empty());
                    }
                    let mut slots = 0usize;
                    for (slot, cell) in layout.grid.iter().enumerate() {
                        let index = window.start + slot;
                        if !window.contains(&index) {
                            // Aucune carte fantôme au-delà de la dernière
                            // entrée ou de la dernière cellule utile.
                            assert!(index >= window.end);
                            break;
                        }
                        let card = ShopCardLayout::from_cell(*cell);
                        inside(card.card, layout.panel);
                        assert!(!card.card.overlaps(layout.close));
                        assert!(!card.info.overlaps(card.price));
                        assert!(!card.badge.overlaps(card.name));
                        slots += 1;
                    }
                    assert_eq!(slots, expected_len, "{width}x{height} {window:?}");
                    // Les zones de touche ne portent que les index de la
                    // fenêtre visible (aucune carte fantôme).
                    let hits: Vec<Selection> = (window.start..window.start + slots)
                        .map(Selection::Row)
                        .collect();
                    assert_eq!(hits.len(), expected_len);
                    assert!(hits.iter().all(|selection| match selection {
                        Selection::Row(index) => window.contains(index),
                        _ => false,
                    }));
                }
            }
        }
        // Toute sélection reste sur la page calculée, y compris la dernière
        // ligne d'un catalogue de 7 ou 13 entrées.
        for total in 1..=15usize {
            for selected in 0..total {
                let start = scroll_to_show(0, selected, total, SHOP_PAGE);
                let window = shop_page_window(total, start, SHOP_PAGE);
                assert!(
                    window.contains(&selected),
                    "total={total} selected={selected} window={window:?}"
                );
            }
        }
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

    #[test]
    fn shop_category_tabs_handle_empty_partial_full_and_rapid_switches() {
        // BOUT02 : catégorie vide (Nouveautés 2, Amis 5), partielle puis pleine,
        // compteur de déblocages et filtre conservé pendant dix bascules.
        let shop: Vec<String> = ["deco_a", "deco_b", "ani_c", "deco_vip_d", "fun_ignored"]
            .into_iter()
            .map(String::from)
            .collect();
        for empty in [2usize, 5] {
            assert!(category_items(&shop, empty).is_empty());
            assert_eq!(
                category_unlocked(&shop, &ProgressionTables::default(), 1, empty),
                (0, 0)
            );
        }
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
                ("deco_a".to_string(), entry("deco_a", 1)),
                ("deco_b".to_string(), entry("deco_b", 4)),
                ("ani_c".to_string(), entry("ani_c", 2)),
                ("deco_vip_d".to_string(), entry("deco_vip_d", 5)),
            ]),
            ..Default::default()
        };
        // Onglet Décoration partiellement débloqué (1/2) puis plein (2/2).
        assert_eq!(category_unlocked(&shop, &tables, 1, 0), (1, 2));
        assert_eq!(category_unlocked(&shop, &tables, 5, 0), (2, 2));
        assert_eq!(category_unlocked(&shop, &tables, 1, 3), (0, 1));
        assert_eq!(category_unlocked(&shop, &tables, 2, 3), (1, 1));
        let lang = HashMap::from([("MarketUnlocked".to_string(), "unlocked".into())]);
        assert_eq!(
            unlocked_counter(&lang, 1, 2).as_deref(),
            Some("1/2 unlocked")
        );
        assert_eq!(
            unlocked_counter(&lang, 2, 2).as_deref(),
            Some("2/2 unlocked")
        );
        assert_eq!(
            unlocked_counter(&lang, 0, 0).as_deref(),
            Some("0/0 unlocked")
        );
        assert_eq!(unlocked_counter(&HashMap::new(), 1, 2), None);

        // Changement rapide : le curseur (onglet actif) reste toujours dans la
        // fenêtre de 4 slots et la liste filtrée correspond exactement à
        // l'onglet actif, sans fuite d'un filtre précédent.
        for round in 0..10 {
            let active = (round * 7 + 3) % 9;
            let start = tab_window(active, 9, 4);
            assert!(
                active >= start && active < start + 4,
                "tour {round}: onglet {active}, fenêtre {start}"
            );
            assert!(start <= 9 - 4);
            let items = category_items(&shop, active);
            assert!(
                items.iter().all(|name| shop_category(name) == active),
                "tour {round}"
            );
            // La fenêtre d'articles ne déborde jamais du filtre actif.
            let window = shop_page_window(items.len(), 0, SHOP_PAGE);
            assert!(window.end <= items.len());
        }
        // Fenêtre d'onglets exacte aussi pour 0, 2 et 4 onglets.
        for total in 0..=4 {
            for active in 0..total.max(1) {
                assert_eq!(tab_window(active, total, 4), 0);
            }
        }
    }

    #[test]
    fn shop_currency_slot_reads_quote_before_listed_flags() {
        // BOUT04 : le devis du cœur fixe la devise ; sans devis, les drapeaux
        // `21_002` conservent l'icône de gland au lieu de retomber sur pièces.
        let entry = |name: &str, flags: u8| ShopEntry {
            tag: 0,
            name: name.to_string(),
            price: 100,
            flags,
            price2: 0,
            category: 0,
            field_44: 0,
            id: 1,
            field_5c: 0,
            field_48: 0,
            field_4c: 0,
        };
        let tables = ProgressionTables {
            shop: HashMap::from([
                ("coins".to_string(), entry("coins", 0)),
                ("acorns".to_string(), entry("acorns", 1)),
                ("event".to_string(), entry("event", 3)),
                ("special".to_string(), entry("special", 2)),
            ]),
            ..Default::default()
        };
        // Le devis gagne toujours, même si la table indique autre chose.
        assert_eq!(
            entry_currency_slot(Some((1, 500)), &tables, "coins"),
            Some(1)
        );
        assert_eq!(
            entry_currency_slot(Some((0, 500)), &tables, "acorns"),
            Some(0)
        );
        assert_eq!(entry_currency_slot(None, &tables, "coins"), Some(0));
        assert_eq!(entry_currency_slot(None, &tables, "acorns"), Some(1));
        assert_eq!(entry_currency_slot(None, &tables, "event"), Some(3));
        assert_eq!(entry_currency_slot(None, &tables, "special"), Some(5));
        assert_eq!(entry_currency_slot(None, &tables, "absente"), None);
    }

    #[test]
    fn shop_price_states_cover_free_long_promotion_and_insufficient_funds() {
        let lang = purchase_lang();
        // Gratuit (devis à 0) : affiché « 0 », achetable, aucun motif.
        let free = entry_status(&lang, None, None, Some(0), Some(42));
        assert_eq!(free.price, "0");
        assert!(!free.locked);
        assert_eq!(free.reason, None);
        let free_summary = purchase_summary(
            &lang,
            None,
            None,
            Some((0, 0)),
            Some(0),
            Some(true),
            Some(42),
        );
        assert_eq!(free_summary.cost, "0");
        assert!(free_summary.can_buy);
        assert_eq!(free_summary.reason, None);
        // Indisponible (aucun devis) ≠ gratuit : verrouillé et motivé.
        let unavailable = entry_status(&lang, None, None, None, Some(0));
        assert!(unavailable.locked);
        assert_eq!(unavailable.reason.as_deref(), Some("Item locked"));
        assert_ne!(unavailable.locked, free.locked);
        // Entier long : séparateur de milliers, aucun crochet, échelle bornée.
        let long = entry_status(&lang, None, None, Some(u64::MAX), Some(u32::MAX));
        assert_eq!(long.price, "18,446,744,073,709,551,615");
        assert!(!long.locked);
        let long_summary = purchase_summary(
            &lang,
            None,
            None,
            Some((1, u64::MAX)),
            Some(u64::MAX),
            Some(true),
            None,
        );
        assert_eq!(long_summary.balance, "18,446,744,073,709,551,615");
        assert_eq!(long_summary.currency, "Buy with Acorns");
        assert!(long_summary.can_buy);
        // Promotion : le montant affiché est le devis réduit, pas le tarif de
        // la table (3 000 → 2 000).
        let promo = entry_status(&lang, None, None, Some(2_000), Some(3_000));
        assert_eq!(promo.price, "2,000");
        assert!(!promo.locked);
        let promo_summary = purchase_summary(
            &lang,
            None,
            None,
            Some((0, 2_000)),
            Some(2_000),
            Some(true),
            Some(3_000),
        );
        assert_eq!(promo_summary.cost, "2,000");
        assert!(promo_summary.can_buy);
        // Fonds insuffisants : prix et devise exacts, motif dédié, aucun achat.
        let poor = purchase_summary(
            &lang,
            None,
            None,
            Some((1, 2_000)),
            Some(1_999),
            Some(true),
            Some(3_000),
        );
        assert_eq!(poor.cost, "2,000");
        assert_eq!(poor.currency, "Buy with Acorns");
        assert_eq!(poor.reason.as_deref(), Some("Need more Acorns"));
        assert!(!poor.can_buy);
    }

    #[test]
    fn shop_currency_icon_and_amount_never_overlap_across_layouts() {
        // BOUT04 : icône à gauche (0.10..0.74 de la hauteur), texte à partir de
        // 0.84 ; le montant long reste dans la zone texte aux quatre tailles.
        let long = scene_ui::counter(u64::MAX);
        let width_of = |text: &str| text.chars().count() as f32 * 12.;
        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
            let layout = ShopLayout::new(width, height);
            let cell = layout.grid[0];
            let card = ShopCardLayout::from_cell(cell);
            for area in [card.price, layout.confirm_cost, layout.confirm_balance] {
                let text_area = currency_text_area(area);
                let side = area.h.min(area.w);
                let icon_right = area.x + side * 0.74;
                assert!(text_area.x >= icon_right + 0.01, "{width}x{height}");
                assert!(text_area.x >= area.x);
                assert!(text_area.x + text_area.w <= area.x + area.w + 0.01);
                let available = (text_area.w - 4.0).max(1.0);
                let (scale, shown) = ui_reborn::fit_label(
                    &long,
                    available,
                    0.72,
                    ui_reborn::MIN_LABEL_SCALE,
                    &width_of,
                );
                assert!(scale >= ui_reborn::MIN_LABEL_SCALE, "{width}x{height}");
                assert!(width_of(&shown) * scale <= available + 0.01);
            }
        }
    }

    fn purchase_lang() -> HashMap<String, String> {
        HashMap::from([
            (
                "MarketBuyWithCoins".to_string(),
                "Buy with Coins".to_string(),
            ),
            (
                "MarketBuyWithCash".to_string(),
                "Buy with Acorns".to_string(),
            ),
            (
                "MarketNeedMoreCoins".to_string(),
                "Need more Coins".to_string(),
            ),
            (
                "MarketNeedMoreCash".to_string(),
                "Need more Acorns".to_string(),
            ),
            ("MarketItemUnlockLevel".to_string(), "Level %i".to_string()),
            ("MessageItemIsLocked".to_string(), "Item locked".to_string()),
            ("MessagePlace".to_string(), "Place".to_string()),
            (
                "MainHolidayGift_NotEnoughSpace".to_string(),
                "Not enough space".to_string(),
            ),
            ("MessageQuestionMark".to_string(), "?".to_string()),
        ])
    }

    fn offer(amount: u64, balance: u64) -> PurchaseOffer {
        PurchaseOffer {
            slot: 0,
            amount,
            balance,
            placeable: true,
            locked: false,
        }
    }

    #[derive(Default)]
    struct TestWallet {
        balance: u64,
        attempts: u32,
        debited: u64,
    }

    impl TestWallet {
        fn new(balance: u64) -> Self {
            Self {
                balance,
                ..Self::default()
            }
        }

        fn commit(&mut self, amount: u64, fail: bool) -> Result<(), ()> {
            self.attempts += 1;
            if fail {
                return Err(());
            }
            if self.balance < amount {
                return Err(());
            }
            self.balance -= amount;
            self.debited += amount;
            Ok(())
        }
    }

    #[test]
    fn exact_balance_purchase_commits_once_and_debits_once() {
        let mut state = PurchaseState::default();
        let mut wallet = TestWallet::new(500);
        // Premier appui : armement, aucun débit, aucune transaction.
        let first = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(500, 500)), || {
                commit.commit(500, false)
            })
        };
        assert!(matches!(first, PurchaseOutcome::Armed(_)));
        assert_eq!(wallet.attempts, 0);
        assert_eq!(wallet.debited, 0);
        assert_eq!(wallet.balance, 500);
        // Second appui : solde juste suffisant (500 == 500), une transaction.
        let second = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(500, 500)), || {
                commit.commit(500, false)
            })
        };
        assert_eq!(
            second,
            PurchaseOutcome::Committed {
                slot: 0,
                amount: 500
            }
        );
        assert_eq!(wallet.attempts, 1);
        assert_eq!(wallet.debited, 500);
        assert_eq!(wallet.balance, 0);
        assert!(state.pending().is_none());
    }

    #[test]
    fn insufficient_balance_refuses_without_debit_or_pending() {
        let mut state = PurchaseState::default();
        let mut wallet = TestWallet::new(499);
        let outcome = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(500, 499)), || {
                commit.commit(500, false)
            })
        };
        assert_eq!(
            outcome,
            PurchaseOutcome::Refused(PurchaseRefusal::Insufficient {
                cost: 500,
                balance: 499
            })
        );
        assert_eq!(wallet.attempts, 0);
        assert_eq!(wallet.debited, 0);
        assert_eq!(wallet.balance, 499);
        assert!(state.pending().is_none());
    }

    #[test]
    fn price_change_requires_a_new_confirmation_and_debits_nothing() {
        let mut state = PurchaseState::default();
        let mut wallet = TestWallet::new(1_000);
        let armed = state.request("deco_sign", Some(offer(500, 1_000)), || Ok(()));
        assert!(matches!(armed, PurchaseOutcome::Armed(_)));
        // Le cœur annonce un nouveau prix au moment de confirmer.
        let changed = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(600, 1_000)), || {
                commit.commit(600, false)
            })
        };
        assert_eq!(
            changed,
            PurchaseOutcome::Refused(PurchaseRefusal::PriceChanged {
                armed: 500,
                current: 600
            })
        );
        assert_eq!(wallet.attempts, 0);
        assert_eq!(wallet.debited, 0);
        assert_eq!(wallet.balance, 1_000);
        assert!(state.pending().is_none());
        // Il faut réarmer au nouveau prix puis confirmer.
        let rearmed = state.request("deco_sign", Some(offer(600, 1_000)), || Ok(()));
        assert!(matches!(rearmed, PurchaseOutcome::Armed(_)));
        let confirmed = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(600, 1_000)), || {
                commit.commit(600, false)
            })
        };
        assert_eq!(
            confirmed,
            PurchaseOutcome::Committed {
                slot: 0,
                amount: 600
            }
        );
        assert_eq!(wallet.attempts, 1);
        assert_eq!(wallet.debited, 600);
        assert_eq!(wallet.balance, 400);
    }

    #[test]
    fn cancel_clears_confirmation_without_any_debit() {
        let mut state = PurchaseState::default();
        let mut wallet = TestWallet::new(500);
        let armed = state.request("deco_sign", Some(offer(500, 500)), || Ok(()));
        assert!(matches!(armed, PurchaseOutcome::Armed(_)));
        state.cancel();
        assert!(state.pending().is_none());
        // Après annulation, un appui réarme sans acheter.
        let again = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(500, 500)), || {
                commit.commit(500, false)
            })
        };
        assert!(matches!(again, PurchaseOutcome::Armed(_)));
        assert_eq!(wallet.attempts, 0);
        assert_eq!(wallet.balance, 500);
    }

    #[test]
    fn double_activation_commits_exactly_one_transaction() {
        let mut state = PurchaseState::default();
        let mut wallet = TestWallet::new(500);
        let mut outcomes = Vec::new();
        // Double appui : armement puis validation, une seule transaction.
        for _ in 0..2 {
            let commit = &mut wallet;
            outcomes.push(state.request("deco_sign", Some(offer(500, 500)), || {
                commit.commit(500, false)
            }));
        }
        assert!(matches!(outcomes[0], PurchaseOutcome::Armed(_)));
        assert!(matches!(outcomes[1], PurchaseOutcome::Committed { .. }));
        assert_eq!(wallet.attempts, 1);
        assert_eq!(wallet.debited, 500);
        assert_eq!(wallet.balance, 0);
        // Un troisième appui (même devis périmé) ne rachète pas : il réarme.
        let third = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(500, 500)), || {
                commit.commit(500, false)
            })
        };
        assert!(matches!(third, PurchaseOutcome::Armed(_)));
        assert_eq!(wallet.attempts, 1);
        assert_eq!(wallet.debited, 500);
    }

    #[test]
    fn write_failure_leaves_balance_untouched_and_requires_rearm() {
        let mut state = PurchaseState::default();
        let mut wallet = TestWallet::new(500);
        let armed = state.request("deco_sign", Some(offer(500, 500)), || Ok(()));
        assert!(matches!(armed, PurchaseOutcome::Armed(_)));
        let failed = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(500, 500)), || {
                commit.commit(500, true)
            })
        };
        assert_eq!(
            failed,
            PurchaseOutcome::Refused(PurchaseRefusal::WriteFailed)
        );
        assert_eq!(wallet.attempts, 1);
        assert_eq!(wallet.debited, 0);
        assert_eq!(wallet.balance, 500);
        assert!(state.pending().is_none());
        // Reprise : réarmer puis confirmer avec une écriture réussie.
        let rearm = state.request("deco_sign", Some(offer(500, 500)), || Ok(()));
        assert!(matches!(rearm, PurchaseOutcome::Armed(_)));
        let retried = {
            let commit = &mut wallet;
            state.request("deco_sign", Some(offer(500, 500)), || {
                commit.commit(500, false)
            })
        };
        assert!(matches!(retried, PurchaseOutcome::Committed { .. }));
        assert_eq!(wallet.attempts, 2);
        assert_eq!(wallet.debited, 500);
        assert_eq!(wallet.balance, 0);
    }

    #[test]
    fn locked_unavailable_and_no_capacity_never_arm_or_debit() {
        let mut state = PurchaseState::default();
        let mut wallet = TestWallet::new(1_000);
        let commit = |wallet: &mut TestWallet| wallet.commit(500, false);
        assert_eq!(
            state.request("deco_sign", None, || commit(&mut wallet)),
            PurchaseOutcome::Refused(PurchaseRefusal::Unavailable)
        );
        let mut locked = offer(500, 1_000);
        locked.locked = true;
        assert_eq!(
            state.request("deco_sign", Some(locked), || commit(&mut wallet)),
            PurchaseOutcome::Refused(PurchaseRefusal::Locked)
        );
        let mut blocked = offer(500, 1_000);
        blocked.placeable = false;
        assert_eq!(
            state.request("deco_sign", Some(blocked), || commit(&mut wallet)),
            PurchaseOutcome::Refused(PurchaseRefusal::NoCapacity)
        );
        assert_eq!(wallet.attempts, 0);
        assert_eq!(wallet.balance, 1_000);
        assert!(state.pending().is_none());
    }

    #[test]
    fn purchase_summary_shows_cost_balance_currency_capacity_and_reason() {
        let lang = purchase_lang();
        // Cas nominal : solde juste suffisant, place disponible.
        let ready = purchase_summary(
            &lang,
            None,
            None,
            Some((0, 500)),
            Some(500),
            Some(true),
            Some(999),
        );
        assert_eq!(ready.cost, "500");
        assert_eq!(ready.balance, "500");
        assert_eq!(ready.currency, "Buy with Coins");
        assert_eq!(ready.capacity.as_deref(), Some("Place"));
        assert_eq!(ready.reason, None);
        assert!(ready.can_buy);
        // Solde insuffisant : motif localisé, achat désactivé, aucun débit.
        let poor = purchase_summary(
            &lang,
            None,
            None,
            Some((0, 500)),
            Some(499),
            Some(true),
            Some(999),
        );
        assert!(!poor.can_buy);
        assert_eq!(poor.reason.as_deref(), Some("Need more Coins"));
        let poor_cash = purchase_summary(
            &lang,
            None,
            None,
            Some((1, 500)),
            Some(499),
            Some(true),
            None,
        );
        assert_eq!(poor_cash.currency, "Buy with Acorns");
        assert_eq!(poor_cash.reason.as_deref(), Some("Need more Acorns"));
        // Capacité insuffisante : motif localisé dédié.
        let full = purchase_summary(
            &lang,
            None,
            None,
            Some((0, 500)),
            Some(1_000),
            Some(false),
            None,
        );
        assert!(!full.can_buy);
        assert_eq!(full.capacity.as_deref(), Some("Not enough space"));
        assert_eq!(full.reason.as_deref(), Some("Not enough space"));
        // Devis absent : motif localisé, achat désactivé.
        let none = purchase_summary(&lang, None, None, None, None, Some(true), Some(42));
        assert!(!none.can_buy);
        assert_eq!(none.reason.as_deref(), Some("Item locked"));
        // Niveau requis : motif de déblocage prioritaire.
        let level = UnlockRefusal::LevelTooLow {
            required: 7,
            current: 1,
        };
        let locked = purchase_summary(
            &lang,
            None,
            Some(&level),
            Some((0, 500)),
            Some(1_000),
            Some(true),
            None,
        );
        assert!(!locked.can_buy);
        assert_eq!(locked.reason.as_deref(), Some("Level 7"));
    }

    #[test]
    fn animal_purchase_status_links_family_capacity_discount_and_lock() {
        // FAU05 : achat possible, famille/grille pleine, réduction et verrou
        // portent le même motif sur la carte, l'icône et le résumé d'achat.
        let lang = purchase_lang();
        let level = UnlockRefusal::LevelTooLow {
            required: 7,
            current: 1,
        };
        // Achat possible : devis du cœur, place disponible.
        let ready =
            entry_status_with_capacity(&lang, None, None, Some(1_000), Some(1_200), Some(true));
        assert_eq!(ready.price, "1,000");
        assert!(!ready.locked);
        assert_eq!(ready.reason, None);
        let ready_summary = purchase_summary(
            &lang,
            None,
            None,
            Some((0, 1_000)),
            Some(5_000),
            Some(true),
            Some(1_200),
        );
        assert!(ready_summary.can_buy);
        assert_eq!(ready_summary.reason, None);
        // Réduction (remise membre/VIP) : le devis réduit fait foi sur le
        // tarif indicatif, libellé et disponibilité restent cohérents.
        let reduced =
            entry_status_with_capacity(&lang, None, None, Some(850), Some(1_000), Some(true));
        assert_eq!(reduced.price, "850");
        assert!(!reduced.locked);
        assert_eq!(reduced.reason, None);
        let reduced_summary = purchase_summary(
            &lang,
            None,
            None,
            Some((0, 850)),
            Some(1_000),
            Some(true),
            Some(1_000),
        );
        assert!(reduced_summary.can_buy);
        assert_eq!(reduced_summary.cost, "850");
        // Famille/grille pleine : carte et résumé désactivés avec le même
        // libellé localisé de capacité.
        let full =
            entry_status_with_capacity(&lang, None, None, Some(1_000), Some(1_200), Some(false));
        assert!(full.locked);
        assert_eq!(full.price, "1,000");
        assert_eq!(full.reason.as_deref(), Some("Not enough space"));
        let full_summary = purchase_summary(
            &lang,
            None,
            None,
            Some((0, 1_000)),
            Some(5_000),
            Some(false),
            Some(1_200),
        );
        assert!(!full_summary.can_buy);
        assert_eq!(full_summary.reason, full.reason);
        assert_eq!(full_summary.capacity.as_deref(), Some("Not enough space"));
        // Place inconnue (empreinte absente) : pas de faux verrou, le devis
        // garde la main.
        let unknown = entry_status_with_capacity(&lang, None, None, Some(1_000), Some(1_200), None);
        assert!(!unknown.locked);
        assert_eq!(unknown.reason, None);
        // Verrou de niveau : refus prioritaire, prix indicatif lisible, aucun
        // achat ni icône de monnaie incohérente.
        let locked =
            entry_status_with_capacity(&lang, None, Some(&level), None, Some(1_200), Some(true));
        assert!(locked.locked);
        assert_eq!(locked.reason.as_deref(), Some("Level 7"));
        assert_eq!(locked.price, "1,200");
        let locked_summary = purchase_summary(
            &lang,
            None,
            Some(&level),
            None,
            Some(5_000),
            Some(true),
            Some(1_200),
        );
        assert!(!locked_summary.can_buy);
        assert_eq!(locked_summary.reason, locked.reason);
        // Icône de devise sur l'entrée verrouillée sans devis : le drapeau
        // `21_002` garde l'icône de gland et le libellé de devise associé.
        let entry = |name: &str, flags: u8| ShopEntry {
            tag: 0,
            name: name.to_string(),
            price: 1_200,
            flags,
            price2: 0,
            category: 7,
            field_44: 0,
            id: 1,
            field_5c: 0,
            field_48: 0,
            field_4c: 0,
        };
        let tables = ProgressionTables {
            shop: HashMap::from([("ani_locked".to_string(), entry("ani_locked", 1))]),
            ..Default::default()
        };
        assert_eq!(entry_currency_slot(None, &tables, "ani_locked"), Some(1));
        assert!(currency_is_acorn(entry_currency_slot(
            None,
            &tables,
            "ani_locked"
        )));
        assert_eq!(currency_label(&lang, 1).as_deref(), Some("Buy with Acorns"));
    }

    #[test]
    fn placement_capacity_follows_the_core_grid() {
        let free = Grid::new(2, 2, vec![1; 4]).unwrap();
        assert_eq!(placement_capacity(&free, Some((1, 1))), Some(true));
        // Empreinte plus grande que la grille : aucune place.
        assert_eq!(placement_capacity(&free, Some((3, 3))), Some(false));
        // Grille entièrement occupée : aucune place pour la moindre empreinte.
        let full = Grid::new(2, 2, vec![2; 4]).unwrap();
        assert_eq!(placement_capacity(&full, Some((1, 1))), Some(false));
        // Empreinte inconnue : capacité non déterminable.
        assert_eq!(placement_capacity(&free, None), None);
        // Libellé localisé de capacité.
        let lang = purchase_lang();
        assert_eq!(capacity_label(&lang, true), "Place");
        assert_eq!(capacity_label(&lang, false), "Not enough space");
        assert_eq!(capacity_label(&HashMap::new(), false), "?");
    }

    // -----------------------------------------------------------------
    // C42 — inventaire, rangement et vente
    // -----------------------------------------------------------------

    fn shop_element(name: &str, type_: u16, refund: u32) -> reborn_formats::tables::ElementDef {
        reborn_formats::tables::ElementDef {
            name: name.into(),
            type_,
            subtype: 0,
            loc_key: name.into(),
            sprite_id: 0,
            anim: 0,
            v12c: 0,
            v12e: 0,
            v130: 0,
            v132: 0,
            v134: 0,
            v136: 0,
            a0: String::new(),
            ints: [0, 0, 0, refund, 0, 0, 0, 0],
            width: 1,
            height: 1,
            v144: 0,
            v110: 0,
            flags_a: [0; 4],
            b64: 0,
            list_a: Vec::new(),
            flag142: 0,
            list_strings: Vec::new(),
            v108: 0,
            v10c: 0,
            b60: 0,
            holiday: String::new(),
            v138: 0,
            flag143: 0,
            v114: 0,
            v118: 0,
            extra: [0; 2],
            v128: 0,
        }
    }

    fn inventory_catalog() -> Catalog {
        let mut elements = HashMap::new();
        for (name, type_, refund) in [
            ("deco_alpha", 2u16, 25u32),
            ("deco_beta", 2u16, 25u32),
            ("deco_gift", 2u16, 0u32),
        ] {
            let element = shop_element(name, type_, refund);
            elements.insert(element.name.clone(), element);
        }
        Catalog {
            elements,
            prices: HashMap::new(),
        }
    }

    fn empty_quests() -> QuestLog {
        QuestLog::from_data(&0u32.to_le_bytes(), &0u32.to_le_bytes()).unwrap()
    }

    /// Profil jetable en mémoire : aucun fichier, aucun cache utilisateur.
    fn inventory_simulation<'a>(catalog: &'a Catalog) -> Simulation<'a> {
        let village = parse_village("0 0 100 100\n0\n0\n").unwrap();
        let game = Game::new(&village);
        let grid = Grid::new(8, 4, vec![1; 32]).unwrap();
        let nursery = Nursery::new(BreedingFile {
            slots: std::array::from_fn(|_| NurserySlot::empty()),
            padding: Vec::new(),
        });
        Commerce::new(Vec::new(), 0.0, &[], Vip::default())
            .unwrap()
            .start(
                catalog,
                game,
                empty_quests(),
                grid,
                nursery,
                Vec::new(),
                1_000,
            )
            .unwrap()
    }

    fn place_at(x: i16) -> Placement {
        Placement {
            position: (x, 0),
            footprint: GridRect {
                x: i32::from(x),
                y: 0,
                width: 1,
                height: 1,
            },
            collision: Mask::Object(2),
            occupation: 2,
        }
    }

    fn entry(name: &str, available: u32, placed: u32, refund: u32) -> InventoryEntry {
        InventoryEntry {
            name: name.into(),
            available,
            placed,
            refund,
            sellable: refund > 0,
        }
    }

    fn collection_test_table(names: &[&str]) -> Vec<u8> {
        fn push_string(out: &mut Vec<u8>, value: &str) {
            out.extend_from_slice(&(value.len() as u16).to_le_bytes());
            out.extend_from_slice(value.as_bytes());
        }
        let mut out = Vec::new();
        out.extend_from_slice(&(names.len() as u32).to_le_bytes());
        for (index, name) in names.iter().enumerate() {
            push_string(&mut out, name);
            push_string(&mut out, &format!("Collection_{index}_Name"));
            push_string(&mut out, &format!("Collection_{index}_Desc"));
            for slot in 0..4 {
                let animal = if slot == 0 {
                    format!("ani_{index}")
                } else {
                    String::new()
                };
                push_string(&mut out, &animal);
            }
            out.extend_from_slice(&1u32.to_le_bytes());
            out.extend_from_slice(&(5_000u32 * (index as u32 + 1)).to_le_bytes());
            push_string(&mut out, "");
            out.extend_from_slice(&(20_587u32 + index as u32).to_le_bytes());
        }
        out
    }

    #[test]
    fn collection_list_handles_empty_short_long_and_last_row_with_matching_header() {
        // COL02 : la galerie lit sa propre source (`CollectionLog` / 21_012),
        // pas P=30. Noms, ordre, marqueurs verrouillés et dernière ligne.
        let names: Vec<String> = (1..=7).map(|i| format!("collect_{i:02}")).collect();
        let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let log = CollectionLog::from_table(&collection_test_table(&name_refs)).unwrap();
        assert_eq!(
            log.defs()
                .iter()
                .map(|d| d.name.as_str())
                .collect::<Vec<_>>(),
            name_refs
        );
        let lang: HashMap<String, String> = (0..7)
            .map(|i| {
                (
                    format!("Collection_{i}_Name"),
                    format!("Collection {}", i + 1),
                )
            })
            .collect();
        for (index, def) in log.defs().iter().enumerate() {
            assert_eq!(
                collection_label(&lang, &def.loc_name),
                format!("Collection {}", index + 1)
            );
            // Sauvegarde absente : toutes les lignes sont verrouillées (pas
            // encore complètes), aucun marqueur coché inventé.
            assert!(!log.is_complete(&def.name));
        }
        // Clé absente : repli générique localisé, jamais `collect_*`.
        assert_eq!(
            collection_label(
                &HashMap::from([("MessageQuestionMark".into(), "?".into())]),
                "missing"
            ),
            "?"
        );

        // Galerie vide : aucune ligne active, fenêtre vide.
        assert_eq!(active_collection(0, 0), None);
        assert_eq!(collection_window(0, 0, 5), 0..0);
        assert!(collection_content_hits(&CollectionsLayout::new(938., 522.), 0, 0).is_empty());
        // Liste courte (3 < 5) : toutes les lignes tiennent, dernière incluse.
        assert_eq!(active_collection(3, 99), Some(2));
        assert_eq!(collection_window(3, 2, 5), 0..3);
        let hit_rows = collection_content_hits(&CollectionsLayout::new(938., 522.), 3, 2);
        assert_eq!(hit_rows.len(), 3);
        assert!(hit_rows.iter().any(|(_, s)| *s == Selection::Row(2)));
        // Liste longue (7) : dernière ligne sélectionnée, page ancrée 2..7.
        let last = active_collection(7, 6).unwrap();
        assert_eq!(last, 6);
        assert_eq!(collection_window(7, 6, 5), 2..7);
        let hit_rows = collection_content_hits(&CollectionsLayout::new(938., 522.), 7, 6);
        assert_eq!(hit_rows.len(), 5);
        assert!(hit_rows
            .iter()
            .filter_map(|(_, s)| match s {
                Selection::Row(index) => Some(*index),
                _ => None,
            })
            .eq(2..7));
        // L'en-tête du détail lit la même ligne active que la ligne surlignée.
        let def = &log.defs()[last];
        assert_eq!(def.name, "collect_07");
        assert_eq!(collection_label(&lang, &def.loc_name), "Collection 7");
        // Sélection hors liste : repli sur la dernière ligne et sa page.
        assert_eq!(active_collection(7, 999), Some(6));
        assert!(collection_window(7, 999, 5).contains(&6));
        // Dernière page incomplète : total 12, dernière ligne 11 → 7..12.
        assert_eq!(collection_window(12, 11, 5), 7..12);
        // Quatre tailles utiles : les 5 lignes et leur cible restent dans le
        // panneau et disjointes du détail.
        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
            let layout = CollectionsLayout::new(width, height);
            for (bounds, selection) in collection_content_hits(&layout, 7, 6) {
                assert!(matches!(selection, Selection::Row(_)));
                inside(bounds, layout.panel);
                assert!(!bounds.overlaps(layout.detail));
            }
        }
    }

    /// Table `21_012` synthétique à emplacements explicites (4 par
    /// collection), pour vérifier l'appariement membre ↔ état.
    fn collection_slot_table(rows: &[(&str, [&str; 4])]) -> Vec<u8> {
        fn push_string(out: &mut Vec<u8>, value: &str) {
            out.extend_from_slice(&(value.len() as u16).to_le_bytes());
            out.extend_from_slice(value.as_bytes());
        }
        let mut out = Vec::new();
        out.extend_from_slice(&(rows.len() as u32).to_le_bytes());
        for (index, (name, slots)) in rows.iter().enumerate() {
            push_string(&mut out, name);
            push_string(&mut out, &format!("Collection_{index}_Name"));
            push_string(&mut out, &format!("Collection_{index}_Desc"));
            for slot in slots {
                push_string(&mut out, slot);
            }
            out.extend_from_slice(&1u32.to_le_bytes());
            out.extend_from_slice(&(5_000u32 * (index as u32 + 1)).to_le_bytes());
            push_string(&mut out, "");
            out.extend_from_slice(&(20_587u32 + index as u32).to_le_bytes());
        }
        out
    }

    #[test]
    fn collection_member_cards_bind_each_slot_to_its_own_member_and_discovery_state() {
        // COL03 : la galerie lit sa propre source (`21_012` + sauvegarde
        // `IceAgeCollections`). Deux membres proches, un inconnu du
        // catalogue, un emplacement vide ; l'état de découverte vient de la
        // sauvegarde du cœur, pas du nom ni de l'ordre d'affichage.
        let table = collection_slot_table(&[(
            "collect_01",
            ["deco_alpha", "deco_beta", "ani_inconnu", ""],
        )]);
        let mut log = CollectionLog::from_table(&table).unwrap();
        let def = log.defs().first().unwrap().clone();
        // La table conserve les quatre emplacements dans l'ordre ; le
        // dernier (vide) est retiré du modèle, donc jamais listé.
        let names: Vec<&str> = def.animals.iter().map(String::as_str).collect();
        assert_eq!(names, vec!["deco_alpha", "deco_beta", "ani_inconnu"]);
        // Sauvegarde absente (table seule) : tous les emplacements à 0.
        let states = log.slot_states(&def.name);
        assert_eq!(states, Some([0, 0, 0, 0]));
        let cards = collection_member_cards(&def.animals, states);
        assert_eq!(cards.len(), 3);
        assert!(cards
            .iter()
            .all(|(_, _, state)| *state == CollectionMemberState::Missing));
        // Chaque carte porte l'identifiant de son propre emplacement.
        assert_eq!(cards[0].0, 0);
        assert_eq!(cards[0].1, "deco_alpha");
        assert_eq!(cards[1].0, 1);
        assert_eq!(cards[1].1, "deco_beta");
        assert_eq!(cards[2].1, "ani_inconnu");
        // Les deux membres proches restent distincts (nom localisé et
        // identifiant), sans confusion avec l'inconnu.
        let catalog = inventory_catalog();
        let lang: HashMap<String, String> = HashMap::from([
            ("deco_alpha".to_string(), "Souche".to_string()),
            ("deco_beta".to_string(), "Souche longue".to_string()),
            ("MessageQuestionMark".to_string(), "?".to_string()),
        ]);
        assert_eq!(element_label(&lang, Some(&catalog), "deco_alpha"), "Souche");
        assert_eq!(
            element_label(&lang, Some(&catalog), "deco_beta"),
            "Souche longue"
        );
        assert_eq!(element_label(&lang, Some(&catalog), "ani_inconnu"), "?");
        // Découverte puis complétion par événements du cœur : les états des
        // emplacements suivent la sauvegarde, index par index.
        log.on_event("deco_alpha", 0, 2, CollWorld::Ice); // stade 2
        let states = log.slot_states(&def.name);
        assert_eq!(states, Some([2, 0, 0, 0]));
        let cards = collection_member_cards(&def.animals, states);
        assert_eq!(cards[0].2, CollectionMemberState::Discovered);
        assert_eq!(cards[1].2, CollectionMemberState::Missing);
        assert_eq!(cards[2].2, CollectionMemberState::Missing);
        // Le premier membre repasse au stade supérieur sans toucher les autres.
        log.on_event("deco_beta", 0, 1, CollWorld::Ice);
        let cards = collection_member_cards(&def.animals, log.slot_states(&def.name));
        assert_eq!(cards[0].2, CollectionMemberState::Discovered);
        assert_eq!(cards[1].2, CollectionMemberState::Discovered);
        assert_eq!(cards[2].2, CollectionMemberState::Missing);
        // Complétion : `4` (`SLOT_COMPLETE_STATE`) vaut coché.
        log.on_event("deco_alpha", 1, 0, CollWorld::Ice);
        log.on_event("deco_beta", 1, 0, CollWorld::Ice);
        let states = log.slot_states(&def.name);
        assert_eq!(states, Some([4, 4, 0, 0]));
        let cards = collection_member_cards(&def.animals, states);
        assert_eq!(cards[0].2, CollectionMemberState::Complete);
        assert_eq!(cards[1].2, CollectionMemberState::Complete);
        assert_eq!(cards[2].2, CollectionMemberState::Missing);
        // Emplacement hors bornes : jamais un état inventé.
        assert_eq!(
            collection_member_state(Some([4, 4, 0, 0]), 4),
            CollectionMemberState::Missing
        );
        assert_eq!(
            collection_member_state(None, 0),
            CollectionMemberState::Missing
        );
    }

    #[test]
    fn collection_progress_bar_reward_and_received_state_follow_the_core() {
        // COL04 : barre, fraction, montants et état « déjà reçue » relus dans
        // le cœur (`CollectionLog` / 21_012), jamais codés en dur.
        let table = collection_slot_table(&[("collect_01", ["deco_alpha", "deco_beta", "", ""])]);
        let mut log = CollectionLog::from_table(&table).unwrap();
        let def = log.defs().first().unwrap().clone();
        assert_eq!(def.animals.len(), 2);
        // Les montants affichés sont ceux de la table.
        assert_eq!((def.reward, def.acorns()), (5_000, 1));
        let progress = |log: &CollectionLog| {
            let states = log.slot_states(&def.name);
            let (present, total) = collection_progress(states, def.animals.len());
            (
                present,
                total,
                collection_fraction(present, total),
                collection_reward_state(log, &def.name),
            )
        };
        // 1. Vide / en cours : aucune récompense due, barre à zéro.
        assert_eq!(
            progress(&log),
            (0, 2, 0.0, Some(CollectionRewardState::InProgress))
        );
        log.on_event("deco_alpha", 0, 2, CollWorld::Ice);
        assert_eq!(
            progress(&log),
            (0, 2, 0.0, Some(CollectionRewardState::InProgress))
        );
        // Un emplacement complet sur deux : fraction 0,5, toujours incomplète.
        log.on_event("deco_alpha", 1, 0, CollWorld::Ice);
        assert_eq!(
            progress(&log),
            (1, 2, 0.5, Some(CollectionRewardState::InProgress))
        );
        // 2. Complète : la récompense est due, encore dans la file du cœur.
        log.on_event("deco_beta", 1, 0, CollWorld::Ice);
        assert_eq!(
            progress(&log),
            (2, 2, 1.0, Some(CollectionRewardState::Due))
        );
        assert_eq!(log.rewards().len(), 1);
        assert_eq!(log.rewards()[0].collection, def.name);
        assert_eq!(
            (log.rewards()[0].coins, log.rewards()[0].acorns),
            (def.reward, def.acorns())
        );
        // 3. Déjà remise : après le retour (acquittement du client), la file
        // du cœur est vide, l'état reste stable et la barre pleine.
        let drained = log.take_rewards();
        assert_eq!(drained.len(), 1);
        assert!(log.rewards().is_empty());
        assert_eq!(
            progress(&log),
            (2, 2, 1.0, Some(CollectionRewardState::Received))
        );
        // Aucune nouvelle remise : rejouer un événement sur une collection
        // complète ne produit ni récompense ni changement d'état.
        assert!(log.on_event("deco_alpha", 1, 0, CollWorld::Ice).is_empty());
        assert!(log.take_rewards().is_empty());
        assert_eq!(log.slot_states(&def.name), Some([4, 4, 0, 0]));
        assert_eq!(
            progress(&log),
            (2, 2, 1.0, Some(CollectionRewardState::Received))
        );
        // Collection inconnue : aucun état inventé.
        assert_eq!(collection_reward_state(&log, "collect_99"), None);
        // 4. Barre bornée : jamais au-delà de la largeur ni sous zéro.
        assert_eq!(collection_fraction(0, 4), 0.0);
        assert_eq!(collection_fraction(3, 4), 0.75);
        assert_eq!(collection_fraction(4, 4), 1.0);
        assert_eq!(collection_fraction(9, 4), 1.0);
        assert_eq!(collection_fraction(0, 0), 0.0);
        assert_eq!(collection_fraction(3, 0), 0.0);
        // 5. Le marqueur « déjà reçue » reste dans la barre et hors des deux
        // montants, aux quatre tailles utiles (langue longue comprise).
        let long = "Sammlungsverwaltung und Sonderangebote ".repeat(3);
        for (width, height) in [
            (938.0, 522.0),
            (1168.0, 730.0),
            (1280.0, 720.0),
            (1024.0, 768.0),
        ] {
            let layout = CollectionsLayout::new(width, height);
            within(layout.reward_check, width, height);
            inside(layout.reward_check, layout.reward_bar);
            assert!(!layout.reward_check.overlaps(layout.reward_coins));
            assert!(!layout.reward_check.overlaps(layout.reward_acorns));
            assert!(!layout.reward_check.overlaps(layout.reward_label));
            let fill = layout.progress_bar.w * collection_fraction(9, 4);
            assert!(fill <= layout.progress_bar.w + 0.01);
            // Le libellé de récompense reste borné par sa zone, même en
            // langue longue (plancher C37 puis ellipse).
            let width_of = |text: &str| text.chars().count() as f32 * 14.;
            let (scale, shown) = ui_reborn::fit_label(
                &long,
                (layout.reward_label.w - 4.0).max(1.0),
                0.62,
                ui_reborn::MIN_LABEL_SCALE,
                &width_of,
            );
            assert!(scale >= ui_reborn::MIN_LABEL_SCALE);
            assert!(width_of(&shown) * scale <= layout.reward_label.w + 0.01);
            assert!(shown.ends_with("..."));
        }
    }

    #[test]
    fn inventory_cards_cover_two_pages_and_keep_the_last_item_across_languages() {
        // INV02 : deux pages synthétiques, dernier objet sélectionné, puis
        // changement de langue : la sélection ne glisse pas sur un autre
        // article. Le bouton de pose suit la capacité de la grille.
        let mut catalog = inventory_catalog();
        for index in 0..12 {
            let name = format!("deco_item_{index:02}");
            let element = shop_element(&name, 2, 25);
            catalog.elements.insert(element.name.clone(), element);
        }
        let mut sim = inventory_simulation(&catalog);
        let items: Vec<(String, u32)> = (0..12)
            .map(|index| (format!("deco_item_{index:02}"), 1 + index as u32))
            .collect();
        for (name, count) in &items {
            sim.add_stock(name, *count).unwrap();
        }
        // Ordre déterministe par identifiant, quantités exactes.
        let listed = inventory_items(&sim, &catalog);
        assert_eq!(listed.len(), items.len());
        assert_eq!(listed, items);
        // Page 1 : les 8 premiers articles, sélection sur le premier.
        assert_eq!(inventory_window(listed.len(), 0, 8), 0..8);
        // Deuxième page : dernier objet sélectionné (index 11), la fenêtre
        // s'ancre sur la fin sans page vide (4..12).
        let last = listed.len() - 1;
        assert_eq!(inventory_window(listed.len(), last, 8), 4..12);
        let layout = InventoryLayout::new(938., 522.);
        let placeable = vec![true; listed.len()];
        let hits = inventory_page_hits(&layout, &placeable, last);
        assert_eq!(hits.len(), 16);
        let rows: Vec<usize> = hits
            .iter()
            .filter_map(|(_, s)| match s {
                Selection::Row(index) => Some(*index),
                _ => None,
            })
            .collect();
        assert_eq!(rows, (4..12).collect::<Vec<_>>());
        let places: Vec<usize> = hits
            .iter()
            .filter_map(|(_, s)| match s {
                Selection::Place(index) => Some(*index),
                _ => None,
            })
            .collect();
        assert_eq!(places, (4..12).collect::<Vec<_>>());
        // Chaque carte visible porte son nom, son aperçu, sa quantité et son
        // bouton de pose, tous dans la carte et disjoints entre eux.
        for cell in layout.cards {
            let card = InventoryCardLayout::from_cell(cell);
            for part in [card.name, card.art, card.qty, card.place] {
                inside(part, card.card);
            }
            assert!(!card.name.overlaps(card.art));
            assert!(!card.art.overlaps(card.qty));
            assert!(!card.qty.overlaps(card.place));
        }
        // La sélection mémorise l'identifiant ; changer de langue change les
        // libellés mais ni l'ordre ni l'article sélectionné.
        let entries = inventory_entries(&sim, &catalog);
        let mut selection = InventorySelection::new();
        selection.select(&entries, last).unwrap();
        assert_eq!(selection.name(), Some("deco_item_11"));
        let short: HashMap<String, String> = entries
            .iter()
            .map(|e| (e.name.clone(), format!("Court {}", e.name)))
            .collect();
        let long: HashMap<String, String> = entries
            .iter()
            .map(|e| {
                (
                    e.name.clone(),
                    format!("{} (langue longue)", "Sammlungsverwaltung ".repeat(3)),
                )
            })
            .collect();
        let before = element_label(&short, Some(&catalog), "deco_item_11");
        let after = element_label(&long, Some(&catalog), "deco_item_11");
        assert_ne!(before, after);
        let index = selection.reconcile(&entries).unwrap();
        assert_eq!(index, last);
        assert_eq!(selection.selected(&entries).unwrap().name, "deco_item_11");
        assert_eq!(selection.selected(&entries).unwrap().available, 12);
        // Le libellé long reste borné par la zone de nom de la carte.
        let width_of = |text: &str| text.chars().count() as f32 * 14.;
        let card = InventoryCardLayout::from_cell(layout.cards[0]);
        let (scale, shown) = ui_reborn::fit_label(
            &after,
            (card.name.w - 4.0).max(1.0),
            0.6,
            ui_reborn::MIN_LABEL_SCALE,
            &width_of,
        );
        assert!(scale >= ui_reborn::MIN_LABEL_SCALE);
        assert!(width_of(&shown) * scale <= card.name.w + 0.01);
        assert!(shown.ends_with("..."));
        // Bouton de pose : actif tant que la grille a une place, inactif
        // quand elle est pleine (empreinte 1×1). Sans place, aucune zone
        // `Place` n'est enregistrée pour les cartes.
        let free = Grid::new(2, 1, vec![1, 1]).unwrap();
        assert!(inventory_place_enabled(&free, Some((1, 1))));
        // Cellules bloquantes (`COMMON_BLOCKERS` = 0x606, `research/26`).
        let full = Grid::new(2, 1, vec![0x606, 0x606]).unwrap();
        assert!(!inventory_place_enabled(&full, Some((1, 1))));
        assert!(!inventory_place_enabled(&full, Some((2, 1))));
        // Empreinte inconnue : le cœur reste seul juge (pas de blocage).
        assert!(inventory_place_enabled(&full, None));
        let blocked = vec![false; listed.len()];
        let hits = inventory_page_hits(&layout, &blocked, last);
        assert_eq!(hits.len(), 8);
        assert!(hits.iter().all(|(_, s)| matches!(s, Selection::Row(_))));
    }

    #[test]
    fn inventory_tabs_are_distinct_and_labelled() {
        assert_eq!(StoreTab::Inventory.toggled(), StoreTab::Collections);
        assert_eq!(StoreTab::Collections.toggled(), StoreTab::Inventory);
        let frame = StoreFrame::new(1280.0, 720.0);
        assert!(!frame.inventory_tab.overlaps(frame.collections_tab));
        let lang = HashMap::from([
            (
                "MessageInventory_Title".to_string(),
                "INVENTORY".to_string(),
            ),
            (
                "MessageCollection_Title".to_string(),
                "COLLECTIONS".to_string(),
            ),
        ]);
        assert_eq!(
            ui_reborn::localized(&lang, "MessageInventory_Title").as_deref(),
            Some("INVENTORY")
        );
        assert_eq!(
            ui_reborn::localized(&lang, "MessageCollection_Title").as_deref(),
            Some("COLLECTIONS")
        );
    }

    #[test]
    fn empty_inventory_then_two_similar_items_keep_identifier_and_quantity() {
        let catalog = inventory_catalog();
        let mut sim = inventory_simulation(&catalog);
        // Inventaire vide : aucune entrée, aucun objet fantôme, sélection vide.
        assert!(inventory_entries(&sim, &catalog).is_empty());
        assert!(inventory_items(&sim, &catalog).is_empty());
        let mut selection = InventorySelection::new();
        assert_eq!(selection.reconcile(&[]), None);
        assert!(selection.selected(&[]).is_none());
        // Deux objets semblables (même type, même valeur de vente) mais
        // identifiants et quantités distincts.
        sim.add_stock("deco_alpha", 2).unwrap();
        sim.add_stock("deco_beta", 1).unwrap();
        let entries = inventory_entries(&sim, &catalog);
        assert_eq!(
            entries
                .iter()
                .map(|e| (e.name.as_str(), e.available, e.placed, e.refund, e.sellable))
                .collect::<Vec<_>>(),
            vec![
                ("deco_alpha", 2, 0, 25, true),
                ("deco_beta", 1, 0, 25, true),
            ]
        );
        assert_eq!(
            inventory_items(&sim, &catalog),
            vec![("deco_alpha".to_string(), 2), ("deco_beta".to_string(), 1)]
        );
        // La sélection mémorise l'identifiant, pas seulement l'index.
        let selected = selection.select(&entries, 1).unwrap();
        assert_eq!(selected.name, "deco_beta");
        assert_eq!(selected.available, 1);
        // Pose d'un exemplaire de beta : le stock est consommé mais
        // l'identifiant reste sélectionné avec la bonne quantité.
        let placed = sim.place_from_stock("deco_beta", place_at(0)).unwrap();
        let entries = inventory_entries(&sim, &catalog);
        let index = selection.reconcile(&entries).unwrap();
        let current = selection.selected(&entries).unwrap();
        assert_eq!(current.name, "deco_beta");
        assert_eq!(current.available, 0);
        assert_eq!(current.placed, 1);
        assert_eq!(entries[index].name, "deco_beta");
        // Le devis de vente désigne le bon objet placé.
        let offer = sale_offer(&sim, &catalog, placed).unwrap();
        assert_eq!(offer.name, "deco_beta");
        assert_eq!(offer.refund, 25);
        // Alpha n'a pas été touché par la pose de beta.
        let alpha = entries.iter().find(|e| e.name == "deco_alpha").unwrap();
        assert_eq!(alpha.available, 2);
        assert_eq!(alpha.placed, 0);
    }

    #[test]
    fn inventory_handles_empty_single_multiple_and_last_withdrawal_without_locked_confusion() {
        let catalog = inventory_catalog();
        let mut sim = inventory_simulation(&catalog);
        // Vide : aucune entrée, libellé localisé de liste vide (jamais un
        // titre suivi de « (0) »), distinct d'une entrée verrouillée.
        assert!(inventory_items(&sim, &catalog).is_empty());
        let lang = HashMap::from([
            (
                "MessageCollectionItemLocked".to_string(),
                "Bientot disponible".to_string(),
            ),
            (
                "MessageInventory_Title".to_string(),
                "INVENTAIRE".to_string(),
            ),
        ]);
        assert_eq!(empty_list_label(&lang), "Bientot disponible");
        assert!(!empty_list_label(&lang).contains("(0)"));
        assert_ne!(empty_list_label(&lang), "INVENTAIRE");
        // Objets présents au catalogue mais sans stock : jamais listés comme
        // quantité zéro (pas confondus avec un état vide ou verrouillé).
        assert!(inventory_items(&sim, &catalog).iter().all(|(_, n)| *n > 0));
        // Quantité 1 : une seule entrée, quantité exacte.
        sim.add_stock("deco_alpha", 1).unwrap();
        assert_eq!(
            inventory_items(&sim, &catalog),
            vec![("deco_alpha".to_string(), 1)]
        );
        // Plusieurs exemplaires : un seul identifiant, compteur cumulé.
        sim.add_stock("deco_alpha", 2).unwrap();
        sim.add_stock("deco_beta", 1).unwrap();
        assert_eq!(
            inventory_items(&sim, &catalog),
            vec![("deco_alpha".to_string(), 3), ("deco_beta".to_string(), 1)]
        );
        // Dernier retrait (pose de l'unique exemplaire) : beta sort du stock
        // affiché, alpha garde 3 ; l'objet placé reste connu du modèle
        // `inventory_entries`, sans devenir une carte d'inventaire fantôme.
        let placed = sim.place_from_stock("deco_beta", place_at(0)).unwrap();
        assert_eq!(
            inventory_items(&sim, &catalog),
            vec![("deco_alpha".to_string(), 3)]
        );
        let entries = inventory_entries(&sim, &catalog);
        let beta = entries.iter().find(|e| e.name == "deco_beta").unwrap();
        assert_eq!((beta.available, beta.placed, beta.sellable), (0, 1, true));
        assert_eq!(
            sale_offer(&sim, &catalog, placed).unwrap().name,
            "deco_beta"
        );
        // Dernier exemplaire de tout le stock : inventaire vide, sélection
        // réconciliée à vide, jamais un objet verrouillé ou synthétisé.
        for _ in 0..3 {
            let x = sim.game().objects.len() as i16;
            sim.place_from_stock("deco_alpha", place_at(x)).unwrap();
        }
        assert!(inventory_items(&sim, &catalog).is_empty());
        let mut selection = InventorySelection::new();
        assert_eq!(selection.reconcile(&[]), None);
        assert!(selection.selected(&[]).is_none());
        // Un élément sans valeur de vente n'est pas « vide » : il garde sa
        // quantité et sa marque non vendable.
        sim.add_stock("deco_gift", 1).unwrap();
        assert_eq!(
            inventory_items(&sim, &catalog),
            vec![("deco_gift".to_string(), 1)]
        );
        let entries = inventory_entries(&sim, &catalog);
        let gift = entries.iter().find(|e| e.name == "deco_gift").unwrap();
        assert_eq!((gift.available, gift.sellable), (1, false));
    }

    #[test]
    fn selection_follows_identifier_when_the_list_shrinks() {
        let mut selection = InventorySelection::new();
        let before = vec![
            entry("deco_alpha", 1, 0, 25),
            entry("deco_beta", 2, 0, 25),
            entry("deco_gift", 1, 0, 0),
        ];
        selection.select(&before, 1).unwrap();
        assert_eq!(selection.name(), Some("deco_beta"));
        // Alpha disparaît (vendue) : beta glisse à l'index 0 mais reste
        // sélectionnée avec sa quantité, pas l'objet voisin.
        let after = vec![entry("deco_beta", 2, 0, 25), entry("deco_gift", 1, 0, 0)];
        let index = selection.reconcile(&after).unwrap();
        assert_eq!(index, 0);
        assert_eq!(selection.index(), 0);
        assert_eq!(selection.selected(&after).unwrap().name, "deco_beta");
        assert_eq!(selection.selected(&after).unwrap().available, 2);
        // L'objet sélectionné disparaît à son tour : repli borné explicite.
        let only_gift = vec![entry("deco_gift", 1, 0, 0)];
        let index = selection.reconcile(&only_gift).unwrap();
        assert_eq!(index, 0);
        assert_eq!(selection.name(), Some("deco_gift"));
        assert_eq!(selection.reconcile(&[]), None);
        assert_eq!(selection.name(), None);
    }

    #[test]
    fn sale_cancel_confirm_once_and_reopen_after_save() {
        let catalog = inventory_catalog();
        let mut sim = inventory_simulation(&catalog);
        sim.add_stock("deco_alpha", 2).unwrap();
        sim.add_stock("deco_beta", 1).unwrap();
        let placed = sim.place_from_stock("deco_beta", place_at(0)).unwrap();
        let entries = inventory_entries(&sim, &catalog);
        let mut selection = InventorySelection::new();
        selection.select(&entries, 0).unwrap();
        assert_eq!(selection.name(), Some("deco_alpha"));
        let offer = sale_offer(&sim, &catalog, placed).unwrap();
        assert_eq!(offer.name, "deco_beta");
        let mut state = SaleState::default();
        let mut calls = 0u32;
        // 1er appui : armement seul, aucune vente.
        let armed = {
            let calls = &mut calls;
            let sim = &mut sim;
            state.request("deco_beta", Some(offer.clone()), || {
                *calls += 1;
                sim.sell(placed).map(|_| ()).map_err(|_| ())
            })
        };
        assert!(matches!(armed, SaleOutcome::Armed(_)));
        assert_eq!(calls, 0);
        assert_eq!(sim.game().objects.len(), 1);
        assert_eq!(sim.game().coins, 500);
        // Annulation explicite : rien n'est vendu, rien n'est crédité.
        state.cancel();
        assert!(state.pending().is_none());
        assert_eq!(sim.game().objects.len(), 1);
        assert_eq!(sim.game().coins, 500);
        // Réarmement puis confirmation : une seule transaction, un seul crédit.
        let rearmed = {
            let calls = &mut calls;
            let sim = &mut sim;
            state.request("deco_beta", Some(offer.clone()), || {
                *calls += 1;
                sim.sell(placed).map(|_| ()).map_err(|_| ())
            })
        };
        assert!(matches!(rearmed, SaleOutcome::Armed(_)));
        let confirmed = {
            let calls = &mut calls;
            let sim = &mut sim;
            state.request("deco_beta", Some(offer.clone()), || {
                *calls += 1;
                sim.sell(placed).map(|_| ()).map_err(|_| ())
            })
        };
        assert_eq!(
            confirmed,
            SaleOutcome::Committed {
                name: "deco_beta".to_string(),
                index: placed,
                refund: 25,
            }
        );
        assert_eq!(calls, 1);
        assert_eq!(sim.game().objects.len(), 0);
        assert_eq!(sim.game().coins, 525);
        assert!(state.pending().is_none());
        // Sauvegarde du profil jetable puis réouverture : le solde et
        // l'inventaire restent cohérents, la sélection garde son identifiant.
        let checkpoint = sim.checkpoint(None).unwrap();
        let reopened = checkpoint.resume(&catalog, empty_quests(), 1_000).unwrap();
        assert_eq!(reopened.game().coins, 525);
        let entries = inventory_entries(&reopened, &catalog);
        assert!(entries.iter().all(|e| e.name != "deco_beta"));
        let index = selection.reconcile(&entries).unwrap();
        assert_eq!(selection.name(), Some("deco_alpha"));
        assert_eq!(entries[index].name, "deco_alpha");
        assert_eq!(entries[index].available, 2);
        assert_eq!(selection.selected(&entries).unwrap().available, 2);
    }

    #[test]
    fn non_sellable_and_unavailable_objects_never_commit() {
        let catalog = inventory_catalog();
        let mut sim = inventory_simulation(&catalog);
        sim.add_stock("deco_gift", 1).unwrap();
        let placed = sim.place_from_stock("deco_gift", place_at(0)).unwrap();
        let entries = inventory_entries(&sim, &catalog);
        let gift = entries.iter().find(|e| e.name == "deco_gift").unwrap();
        assert_eq!(gift.refund, 0);
        assert_eq!(gift.placed, 1);
        assert!(!gift.sellable);
        let offer = sale_offer(&sim, &catalog, placed).unwrap();
        assert_eq!(offer.refund, 0);
        let mut state = SaleState::default();
        let mut calls = 0u32;
        let refused = {
            let calls = &mut calls;
            state.request("deco_gift", Some(offer), || {
                *calls += 1;
                Ok(())
            })
        };
        assert_eq!(refused, SaleOutcome::Refused(SaleRefusal::NonSellable));
        assert_eq!(calls, 0);
        assert!(state.pending().is_none());
        // Objet absent du cœur : refus sans armement.
        let missing = {
            let calls = &mut calls;
            state.request("deco_gift", None, || {
                *calls += 1;
                Ok(())
            })
        };
        assert_eq!(missing, SaleOutcome::Refused(SaleRefusal::Unavailable));
        assert_eq!(calls, 0);
        // Index hors du village : aucun devis.
        assert!(sale_offer(&sim, &catalog, 99).is_none());
    }

    #[test]
    fn sale_confirmation_revalidates_target_and_refund() {
        let offer = |index: usize, refund: u32| SaleOffer {
            name: "deco_beta".to_string(),
            index,
            refund,
        };
        let mut state = SaleState::default();
        let mut calls = 0u32;
        let first = {
            let calls = &mut calls;
            state.request("deco_beta", Some(offer(3, 25)), || {
                *calls += 1;
                Ok(())
            })
        };
        assert!(matches!(first, SaleOutcome::Armed(_)));
        // La cible placée a changé : refus, aucune transaction.
        let moved = {
            let calls = &mut calls;
            state.request("deco_beta", Some(offer(4, 25)), || {
                *calls += 1;
                Ok(())
            })
        };
        assert_eq!(
            moved,
            SaleOutcome::Refused(SaleRefusal::IndexChanged {
                armed: 3,
                current: 4
            })
        );
        assert_eq!(calls, 0);
        assert!(state.pending().is_none());
        // Réarmement puis montant modifié : refus, aucune transaction.
        let rearmed = state.request("deco_beta", Some(offer(4, 25)), || Ok(()));
        assert!(matches!(rearmed, SaleOutcome::Armed(_)));
        let changed = {
            let calls = &mut calls;
            state.request("deco_beta", Some(offer(4, 30)), || {
                *calls += 1;
                Ok(())
            })
        };
        assert_eq!(
            changed,
            SaleOutcome::Refused(SaleRefusal::RefundChanged {
                armed: 25,
                current: 30
            })
        );
        assert_eq!(calls, 0);
        assert!(state.pending().is_none());
    }

    #[test]
    fn sale_double_activation_commits_once_and_write_failure_requires_rearm() {
        let offer = SaleOffer {
            name: "deco_beta".to_string(),
            index: 2,
            refund: 25,
        };
        let mut state = SaleState::default();
        let mut attempts = 0u32;
        let mut outcomes = Vec::new();
        for _ in 0..2 {
            let attempts = &mut attempts;
            outcomes.push(state.request("deco_beta", Some(offer.clone()), || {
                *attempts += 1;
                Ok(())
            }));
        }
        assert!(matches!(outcomes[0], SaleOutcome::Armed(_)));
        assert_eq!(
            outcomes[1],
            SaleOutcome::Committed {
                name: "deco_beta".to_string(),
                index: 2,
                refund: 25,
            }
        );
        assert_eq!(attempts, 1);
        // Un troisième appui réarme sans revendre.
        let third = {
            let attempts = &mut attempts;
            state.request("deco_beta", Some(offer.clone()), || {
                *attempts += 1;
                Ok(())
            })
        };
        assert!(matches!(third, SaleOutcome::Armed(_)));
        assert_eq!(attempts, 1);
        // Échec d'écriture : désarmé, aucun crédit, nouvel armement requis.
        let failed = {
            let attempts = &mut attempts;
            state.request("deco_beta", Some(offer.clone()), || {
                *attempts += 1;
                Err(())
            })
        };
        assert_eq!(failed, SaleOutcome::Refused(SaleRefusal::WriteFailed));
        assert_eq!(attempts, 2);
        assert!(state.pending().is_none());
        let retried = state.request("deco_beta", Some(offer), || Ok(()));
        assert!(matches!(retried, SaleOutcome::Armed(_)));
    }

    #[test]
    fn sale_labels_come_from_lang_without_hardcoded_text() {
        let lang = HashMap::from([
            ("MessageSell".to_string(), "Sell".to_string()),
            (
                "MessageSellItemConfirm".to_string(),
                "Sell this item for %d coins?".to_string(),
            ),
            ("MessageItemIsLocked".to_string(), "Locked".to_string()),
        ]);
        assert_eq!(sale_action_label(&lang), "Sell");
        assert_eq!(
            sale_confirm_label(&lang, 25).as_deref(),
            Some("Sell this item for 25 coins?")
        );
        assert_eq!(sale_confirm_label(&HashMap::new(), 25), None);
        let fallback = HashMap::from([("MessageItemIsLocked".to_string(), "Locked".to_string())]);
        assert_eq!(sale_action_label(&fallback), "Locked");
        assert_eq!(sale_action_label(&HashMap::new()), "?");
    }
}
