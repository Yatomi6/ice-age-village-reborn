//! Deterministic orchestration for synthetic scenarios. All actions use the
//! last injected time. No client, clock, filesystem or cache access.

use crate::breeding::{AdoptionError, Baby, Nursery};
use crate::village::{Bounds, Grid, Mask, Rect};
use crate::{BuyError, Catalog, CollectError, Game, QuestLog};
use reborn_formats::save::{parse_quests, try_encode_quests, SaveFile};
use std::collections::HashMap;

use reborn_formats::shop::{self, DecorationAura, InventorySave, ShopItemExtended};
use reborn_formats::tables::{vip_adjust_percent, IndexedFloat};
use reborn_formats::vip::{VipBenefitDef, VipBenefitKind};

// FUN_008085cc, research/24 §2 (high).
pub const WALLET_MAX: u64 = 0x7ff89ec0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cost {
    pub slot: u8,
    pub amount: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TradeError {
    MissingMarket,
    UnknownElement,
    Unavailable,
    InvalidPrice,
    UnsupportedSlot(u8),
    Insufficient { cost: Cost, have: u64 },
    Ineligible,
    OutOfStock,
    StockOverflow,
    NoSuchObject,
    TimeOverflow,
}

/// Only active benefits from 21_023. Level resolution is external (21_022).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Vip {
    family: i32,
    deco: i32,
    timer: i32,
    coins: i32,
    xp: i32,
    enhanced: i32,
    quest_coins: i32,
    quest_xp: i32,
}

impl Vip {
    /// Pièces et XP d'une production arrivée à terme, avant plafonnement du solde.
    pub fn harvest_reward(
        &self,
        e: &reborn_formats::tables::ElementDef,
        bonus_pct: i32,
        stage: Stage,
    ) -> (u64, u64) {
        // FUN_00710a04 and FUN_0070d9e0, research/24 §3.4.
        let base = i64::from(e.ints[4]);
        let decorated = base + base * i64::from(bonus_pct) / 100;
        let coins = adjust(decorated, self.coins);
        let xp = i64::from(e.ints[5]);
        let xp = match stage {
            Stage::Base => xp,
            Stage::Two => xp * 5 / 4,
            Stage::Three => xp * 3 / 2,
            Stage::Four { bonus } => (xp + i64::from(bonus)) * 2,
        };
        let enhanced = (i128::from(xp) + i128::from(xp) * i128::from(self.enhanced) / 100)
            .clamp(0, i64::MAX.into()) as i64;
        (coins, adjust(enhanced, self.xp))
    }

    /// Exact level keys, not a sum over all lower levels. ENHANCEMENT
    /// shares kind 1 with MysteryBox (research/24 §3.2).
    pub fn for_level(rows: &[VipBenefitDef], level: &str, enhanced: bool) -> Self {
        use VipBenefitKind::*;
        let mut vip = Self::default();
        for row in rows {
            if enhanced && row.vip_level == "ENHANCEMENT" && row.kind == 1 {
                vip.enhanced = row.value;
            }
            if row.vip_level != level {
                continue;
            }
            let target = match VipBenefitKind::from_u32(row.kind) {
                AnimalFamilyDiscount => &mut vip.family,
                DecoBonusIncrease => &mut vip.deco,
                TimerReduction => &mut vip.timer,
                AnimalFunCoins => &mut vip.coins,
                AnimalFunXp => &mut vip.xp,
                QuestCoins => &mut vip.quest_coins,
                QuestXp => &mut vip.quest_xp,
                _ => continue,
            };
            *target = row.value;
        }
        vip
    }
}

/// One active world. Slots 0 and 1 always live in Game.
/// Market and discounts are decoded by parse_market_prices and
/// parse_indexed_floats respectively (research/33 §§1–3, high).
#[derive(Debug, Clone, PartialEq)]
pub struct Commerce {
    market: HashMap<String, ShopItemExtended>,
    sale_pct: f32,
    discounts: [Option<f32>; 3],
    vip: Vip,
    pub slot3: u64,
    pub slot5: u64,
    stock: HashMap<String, u32>,
    sites: Vec<Site>,
}

// Private float fields are validated as finite on construction.
impl Eq for Commerce {}

/// Tile geometry is explicit even for starting objects. Save coordinates
/// alone cannot identify the tile mask. Stored in Game.objects order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    occupation: u32,
}

impl Site {
    pub fn new(rect: Rect, occupation: u32) -> Self {
        Self {
            x: rect.x,
            y: rect.y,
            width: rect.width,
            height: rect.height,
            occupation,
        }
    }
    fn rect(self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }
    fn valid(self, grid: &Grid) -> bool {
        let max = i32::MAX - 2 * shop::DECO_AURA_MARGIN_TILES;
        self.width > 0
            && self.height > 0
            && self.x.saturating_add_unsigned(self.width) <= max
            && self.y.saturating_add_unsigned(self.height) <= max
            && !grid.blocked(self.rect(), Mask::Override(0), Bounds::Strict)
    }
}

impl Commerce {
    pub fn new(
        items: Vec<ShopItemExtended>,
        sale_pct: f32,
        values: &[IndexedFloat],
        vip: Vip,
    ) -> Result<Self, TradeError> {
        let discounts = shop::FAMILY_DISCOUNT_KEYS
            .map(|key| values.iter().find(|r| r.index == key).map(|r| r.value));
        if !sale_pct.is_finite()
            || sale_pct < 0.0
            || discounts
                .iter()
                .flatten()
                .any(|v| !v.is_finite() || !(0.0..=100.0).contains(v))
        {
            return Err(TradeError::InvalidPrice);
        }
        let mut market = HashMap::new();
        for item in items {
            if market.insert(item.base.name.clone(), item).is_some() {
                return Err(TradeError::InvalidPrice);
            }
        }
        Ok(Self {
            market,
            sale_pct,
            discounts,
            vip,
            slot3: 0,
            slot5: 0,
            stock: HashMap::new(),
            sites: Vec::new(),
        })
    }

    /// The caller supplies the already occupied starting grid and one site
    /// per object. Preserve absolute deadlines on offline resume.
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        self,
        catalog: &Catalog,
        game: Game,
        quests: QuestLog,
        grid: Grid,
        nursery: Nursery,
        sites: Vec<Site>,
        now_ms: u64,
    ) -> Result<Simulation<'_>, &'static str> {
        let mut commerce = self;
        commerce.sites = sites;
        Simulation::initialize(catalog, game, quests, grid, nursery, now_ms, Some(commerce))
    }

    fn duration(&self, catalog: &Catalog, name: &str) -> Option<u64> {
        let e = catalog.elements.get(name)?;
        // 21_001, research/33 §6 (fun, high), research/24 §1.2
        // (animal, medium). No inferred production for special buildings.
        if e.type_ > 1 || (e.ints[4] == 0 && e.ints[5] == 0) {
            return None;
        }
        let ms = vip_adjust_percent(e.ints[0].into(), self.vip.timer);
        (ms > 0).then_some(ms as u64)
    }

    fn deadline(&self, catalog: &Catalog, name: &str, now: u64) -> Option<u64> {
        match self.duration(catalog, name) {
            Some(ms) => now.checked_add(ms),
            None => Some(0),
        }
    }

    fn add(&mut self, catalog: &Catalog, name: &str, units: u32) -> Result<(), TradeError> {
        let e = catalog
            .elements
            .get(name)
            .ok_or(TradeError::UnknownElement)?;
        if !shop::is_inventory_eligible(e.type_) {
            return Err(TradeError::Ineligible);
        }
        let count = self
            .stock
            .get(name)
            .copied()
            .unwrap_or_default()
            .checked_add(units)
            .filter(|n| *n <= i32::MAX as u32)
            .ok_or(TradeError::StockOverflow)?;
        if count > 0 {
            self.stock.insert(name.to_owned(), count);
        }
        Ok(())
    }

    pub fn with_inventory(
        mut self,
        catalog: &Catalog,
        save: &InventorySave,
    ) -> Result<Self, TradeError> {
        for item in &save.items {
            self.add(
                catalog,
                &item.name,
                item.count
                    .try_into()
                    .map_err(|_| TradeError::StockOverflow)?,
            )?;
        }
        Ok(self)
    }
}

/// Research/24 §3.4. The extra stage-four reward must be supplied.
#[derive(Debug, Clone, Copy)]
pub enum Stage {
    Base,
    Two,
    Three,
    Four { bonus: u32 },
}

fn adjust(base: i64, pct: i32) -> u64 {
    // For oversized inputs use the same f32 truncation with a saturating
    // addition. Normal table inputs use the shared E1 helper.
    if base <= i64::from(u32::MAX) {
        return vip_adjust_percent(base, pct).max(0) as u64;
    }
    base.saturating_add((base as f32 * pct as f32 / 100.0) as i64)
        .max(0) as u64
}

impl From<TradeError> for PlaceError {
    fn from(error: TradeError) -> Self {
        Self::Trade(error)
    }
}

/// Map coordinates and grid footprint are independent inputs until their
/// conversion is established (research/26-village-rules.md).
pub struct Placement {
    pub position: (i16, i16),
    pub footprint: Rect,
    pub collision: Mask,
    pub occupation: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlaceError {
    Blocked,
    Buy(BuyError),
    Trade(TradeError),
}

pub struct Simulation<'a> {
    catalog: &'a Catalog,
    game: Game,
    map_header: Option<Vec<u8>>,
    quests: QuestLog,
    grid: Grid,
    commerce: Option<Commerce>,
    nursery: Nursery,
}

impl<'a> Simulation<'a> {
    /// Legacy J1 path. Use Commerce::start for E3.
    /// Supply a configured Game (including balances and 21_011 steps), a
    /// grid already marked for starting objects and resolved coin prices.
    /// Production follows Catalog::production (medium confidence, research/24).
    pub fn start(
        catalog: &'a Catalog,
        game: Game,
        quests: QuestLog,
        grid: Grid,
        nursery: Nursery,
        now_ms: u64,
    ) -> Self {
        Self::initialize(catalog, game, quests, grid, nursery, now_ms, None)
            .expect("legacy initialization")
    }

    fn initialize(
        catalog: &'a Catalog,
        mut game: Game,
        quests: QuestLog,
        grid: Grid,
        nursery: Nursery,
        now_ms: u64,
        commerce: Option<Commerce>,
    ) -> Result<Self, &'static str> {
        if let Some(c) = &commerce {
            if c.sites.len() != game.objects.len() || c.sites.iter().any(|s| !s.valid(&grid)) {
                return Err("invalid starting sites");
            }
            if [game.coins, game.acorns, c.slot3, c.slot5]
                .into_iter()
                .any(|b| b > WALLET_MAX)
            {
                return Err("wallet out of range");
            }
            for obj in &mut game.objects {
                if obj.next_ready_ms == 0 {
                    obj.next_ready_ms = c
                        .deadline(catalog, &obj.name, now_ms)
                        .ok_or("time overflow")?;
                }
            }
        }
        let mut sim = Self {
            commerce,
            catalog,
            game,
            map_header: None,
            quests,
            grid,
            nursery,
        };
        sim.tick(now_ms);
        if sim.commerce.is_none() {
            sim.game.schedule_production(catalog);
        }
        sim.quests.active = sim.quests.pick_active();
        sim.quests.ensure_active_status(now_ms);
        Ok(sim)
    }

    pub(crate) fn set_map_header(&mut self, header: Vec<u8>) {
        self.map_header = Some(header);
    }

    pub(crate) fn credit(&mut self, coins: u64, acorns: u64) {
        use crate::collections::credit_capped;
        self.game.coins = credit_capped(self.game.coins, coins);
        self.game.acorns = credit_capped(self.game.acorns, acorns);
        let now = self.game.now_ms;
        let total = self.game.coins.min(u32::MAX as u64) as u32;
        let done = self.quests.on_absolute_event(5, total, now);
        self.reward(done);
    }

    /// Deterministic quest hook used by the session layer (`reborn-core::game`).
    pub(crate) fn advance_absolute(&mut self, kind: u16, value: u32) {
        let now = self.game.now_ms;
        let done = self.quests.on_absolute_event(kind, value, now);
        self.reward(done);
    }

    pub(crate) fn advance_increment(&mut self, kind: u16, delta: u32) {
        let now = self.game.now_ms;
        let done = self.quests.on_increment_event(kind, delta, now);
        self.reward(done);
    }

    pub fn game(&self) -> &Game {
        &self.game
    }
    pub fn quests(&self) -> &QuestLog {
        &self.quests
    }
    /// Accepte une quête : état actif et statut `raw[0..4] = 1` (C14).
    pub fn accept_quest(&mut self, name: &str, now_ms: u64) -> bool {
        self.quests.accept(name, now_ms)
    }
    pub fn grid(&self) -> &Grid {
        &self.grid
    }
    pub fn nursery(&self) -> &Nursery {
        &self.nursery
    }

    pub fn tick(&mut self, now_ms: u64) {
        self.game.tick(now_ms);
        self.nursery.tick(now_ms);
    }

    pub fn adopt(&mut self, baby: Baby) -> Result<usize, AdoptionError> {
        let (slot, done) = self.quests.adopt(&mut self.nursery, baby, self.game.now_ms)?;
        self.reward(done);
        Ok(slot)
    }

    pub fn balance(&self, slot: u8) -> Option<u64> {
        match slot {
            0 => Some(self.game.coins),
            1 => Some(self.game.acorns),
            3 => Some(self.commerce.as_ref()?.slot3),
            5 => Some(self.commerce.as_ref()?.slot5),
            _ => None,
        }
    }

    /// Animal placement is a single confirmed purchase (member zero).
    /// Other member quotes do not change the family or its stage.
    pub fn quote(&self, name: &str, member: u8) -> Result<Cost, TradeError> {
        let c = self.commerce.as_ref().ok_or(TradeError::MissingMarket)?;
        let e = self
            .catalog
            .elements
            .get(name)
            .ok_or(TradeError::UnknownElement)?;
        let item = c.market.get(name).ok_or(TradeError::Unavailable)?;
        if !item.is_available(
            self.game.now_ms / 1000,
            self.game.level.min(u16::MAX.into()) as u16,
        ) {
            return Err(TradeError::Unavailable);
        }
        let (slot, mut amount) = shop::placement_cost(&item.base, c.sale_pct);
        if self.balance(slot).is_none() {
            return Err(TradeError::UnsupportedSlot(slot));
        }
        if amount > i64::from(u32::MAX) {
            return Err(TradeError::InvalidPrice);
        }
        if e.type_ == 0 {
            if member != 0
                && c.discounts
                    .get(usize::from(member - 1))
                    .copied()
                    .flatten()
                    .is_none()
            {
                return Err(TradeError::InvalidPrice);
            }
            amount = shop::family_member_price(
                amount,
                member.into(),
                &c.discounts.map(Option::unwrap_or_default),
                c.vip.family,
            );
        } else if member != 0 {
            return Err(TradeError::Ineligible);
        }
        Ok(Cost {
            slot,
            amount: amount.try_into().map_err(|_| TradeError::InvalidPrice)?,
        })
    }

    pub fn stock(&self, name: &str) -> u32 {
        self.commerce
            .as_ref()
            .and_then(|c| c.stock.get(name))
            .copied()
            .unwrap_or_default()
    }

    pub fn add_stock(&mut self, name: &str, units: u32) -> Result<(), TradeError> {
        self.commerce
            .as_mut()
            .ok_or(TradeError::MissingMarket)?
            .add(self.catalog, name, units)
    }

    pub fn place_from_stock(
        &mut self,
        name: &str,
        placement: Placement,
    ) -> Result<usize, PlaceError> {
        self.trade_place(name, placement, true)
    }

    fn trade_place(
        &mut self,
        name: &str,
        p: Placement,
        from_stock: bool,
    ) -> Result<usize, PlaceError> {
        let site = Site::new(p.footprint, p.occupation);
        if !site.valid(&self.grid) || self.grid.blocked(p.footprint, p.collision, Bounds::Strict) {
            return Err(PlaceError::Blocked);
        }
        let c = self.commerce.as_ref().ok_or(TradeError::MissingMarket)?;
        let e = self
            .catalog
            .elements
            .get(name)
            .ok_or(TradeError::UnknownElement)?;
        let mut obj = crate::PlacedObject::new(name, p.position.0.into(), p.position.1.into());
        obj.next_ready_ms = c
            .deadline(self.catalog, name, self.game.now_ms)
            .ok_or(TradeError::TimeOverflow)?;
        if from_stock {
            if !shop::is_inventory_eligible(e.type_) {
                return Err(TradeError::Ineligible.into());
            }
            let stock = self.stock(name);
            if stock == 0 {
                return Err(TradeError::OutOfStock.into());
            }
            let remaining = stock.saturating_sub(shop::inventory_consume_amount(e.type_, 1));
            self.commerce
                .as_mut()
                .unwrap()
                .stock
                .insert(name.into(), remaining);
        } else {
            let cost = self.quote(name, 0)?;
            let c = self.commerce.as_mut().unwrap();
            let balance = match cost.slot {
                0 => &mut self.game.coins,
                1 => &mut self.game.acorns,
                3 => &mut c.slot3,
                5 => &mut c.slot5,
                slot => return Err(TradeError::UnsupportedSlot(slot).into()),
            };
            *balance = balance
                .checked_sub(cost.amount)
                .ok_or(TradeError::Insufficient {
                    cost,
                    have: *balance,
                })?;
            self.game.add_xp(e.ints[3].into());
        }
        let index = self.game.objects.len();
        self.game.objects.push(obj);
        self.commerce.as_mut().unwrap().sites.push(site);
        self.placed(name, p, from_stock);
        Ok(index)
    }

    fn placed(&mut self, name: &str, placement: Placement, from_stock: bool) {
        self.grid.occupy(placement.footprint, placement.occupation);
        let now = self.game.now_ms;
        let mut done = self.quests.on_placed(name, now);
        if done.is_none() {
            // Kind 1 (decor, research 12/23). A grid placement does not
            // transfer a baby from the nursery (kind 11, research 178).
            done = self.quests.on_entity_event(1, name, 1, now);
        }
        if done.is_none() && from_stock {
            // Kind 38: place an inventory item (default increment).
            done = self.quests.on_increment_event(38, 1, now);
        }
        if done.is_none() {
            // Kind 3: player level (absolute value).
            done = self.quests.on_absolute_event(3, self.game.level, now);
        }
        self.reward(done);
    }

    /// Removal shifts all later object indices, as in Game::remove_object.
    fn remove(&mut self, index: usize) {
        let site = self.commerce.as_mut().unwrap().sites.remove(index);
        self.grid.release(site.rect(), site.occupation);
        self.game.objects.remove(index);
    }

    pub fn sell(&mut self, index: usize) -> Result<u64, TradeError> {
        self.commerce.as_ref().ok_or(TradeError::MissingMarket)?;
        let obj = self
            .game
            .objects
            .get(index)
            .ok_or(TradeError::NoSuchObject)?;
        let e = self
            .catalog
            .elements
            .get(&obj.name)
            .ok_or(TradeError::UnknownElement)?;
        let refund = shop::sell_refund_coins(e) as u64;
        self.remove(index);
        self.game.coins = self.game.coins.saturating_add(refund).min(WALLET_MAX);
        let now = self.game.now_ms;
        let coins = self.game.coins.min(u32::MAX as u64) as u32;
        let done = self.quests.on_absolute_event(5, coins, now);
        self.reward(done);
        Ok(refund)
    }

    /// Supply the actual family size for animals (the map state is opaque).
    pub fn store(&mut self, index: usize, units: u32) -> Result<(), TradeError> {
        let obj = self
            .game
            .objects
            .get(index)
            .ok_or(TradeError::NoSuchObject)?;
        let e = self
            .catalog
            .elements
            .get(&obj.name)
            .ok_or(TradeError::UnknownElement)?;
        if units == 0 || units > shop::inventory_consume_amount(e.type_, 1) {
            return Err(TradeError::Ineligible);
        }
        self.commerce
            .as_mut()
            .ok_or(TradeError::MissingMarket)?
            .add(self.catalog, &obj.name, units)?;
        self.remove(index);
        Ok(())
    }

    /// Recompute current auras in object order (research/33 §5, high).
    pub fn deco_bonus_pct(&self, index: usize) -> Option<i32> {
        let c = self.commerce.as_ref()?;
        let target = c.sites.get(index)?;
        let e = self.catalog.elements.get(&self.game.objects[index].name)?;
        if !shop::receives_deco_bonus(e.type_, e.subtype) {
            return Some(0);
        }
        let auras: Vec<_> = self
            .game
            .objects
            .iter()
            .zip(&c.sites)
            .filter_map(|(o, s)| {
                let d = self.catalog.elements.get(&o.name)?;
                (d.type_ == 2 && d.ints[7] != 0).then(|| {
                    DecorationAura::from_decoration(
                        s.x,
                        s.y,
                        s.width as i32,
                        s.height as i32,
                        d.ints[7] as i32,
                        shop::DECO_AURA_MARGIN_TILES,
                    )
                })
            })
            .collect();
        Some(shop::compute_deco_bonus_pct(
            target.x,
            target.y,
            target.width as i32,
            target.height as i32,
            &auras,
            c.vip.deco,
        ))
    }

    fn harvest(&mut self, index: usize, stage: Stage) -> Result<u64, CollectError> {
        let c = self.commerce.as_ref().unwrap();
        let obj = self
            .game
            .objects
            .get(index)
            .ok_or(CollectError::NoSuchObject)?;
        let duration = c
            .duration(self.catalog, &obj.name)
            .ok_or(CollectError::NoProduction)?;
        let now = self.game.now_ms;
        if obj.next_ready_ms > now {
            return Err(CollectError::NotReady {
                ready_in_ms: obj.next_ready_ms - now,
            });
        }
        let deadline = now
            .checked_add(duration)
            .ok_or(CollectError::TimeOverflow)?;
        let e = &self.catalog.elements[&obj.name];
        let (coins, xp) = c
            .vip
            .harvest_reward(e, self.deco_bonus_pct(index).unwrap(), stage);
        self.game.add_xp(xp);
        self.game.coins = self.game.coins.saturating_add(coins).min(WALLET_MAX);
        self.game.objects[index].next_ready_ms = deadline;
        Ok(coins)
    }

    pub fn buy_and_place(&mut self, name: &str, placement: Placement) -> Result<usize, PlaceError> {
        if self.commerce.is_some() {
            return self.trade_place(name, placement, false);
        }
        if self
            .grid
            .blocked(placement.footprint, placement.collision, Bounds::Strict)
        {
            return Err(PlaceError::Blocked);
        }
        let (x, y) = placement.position;
        let index = self
            .game
            .buy_and_place(self.catalog, name, x.into(), y.into())
            .map_err(PlaceError::Buy)?;
        self.placed(name, placement, false);
        Ok(index)
    }

    /// Return production alone, excluding any quest reward.
    pub fn collect(&mut self, index: usize) -> Result<u64, CollectError> {
        self.collect_at_stage(index, Stage::Base)
    }

    pub fn collect_at_stage(&mut self, index: usize, stage: Stage) -> Result<u64, CollectError> {
        let amount = if self.commerce.is_some() {
            self.harvest(index, stage)?
        } else {
            self.game.collect(self.catalog, index)?
        };
        let now = self.game.now_ms;
        let entity = self.game.objects[index].name.clone();
        let mut completed = self.quests.harvest(&entity, amount, now);
        if completed.is_none() {
            // Kind 5: total coins (absolute value).
            let coins = self.game.coins.min(u32::MAX as u64) as u32;
            completed = self.quests.on_absolute_event(5, coins, now);
        }
        if completed.is_none() {
            // Kind 3: player level (absolute value).
            completed = self.quests.on_absolute_event(3, self.game.level, now);
        }
        self.reward(completed);
        Ok(amount)
    }

    // Quest rewards (research/23 §2) with E1 coin and XP adjustments (§3.2).
    fn reward(&mut self, completed: Option<String>) {
        let Some(def) = completed.as_deref().and_then(|name| self.quests.def(name)) else {
            return;
        };
        let (coins, xp, max) = self.commerce.as_ref().map_or((0, 0, u64::MAX), |c| {
            (c.vip.quest_coins, c.vip.quest_xp, WALLET_MAX)
        });
        self.game.coins = self
            .game
            .coins
            .saturating_add(adjust(def.reward_coins().into(), coins))
            .min(max);
        self.game.acorns = self
            .game
            .acorns
            .saturating_add(def.reward_currency().into())
            .min(max);
        self.game.add_xp(adjust(def.reward_xp().into(), xp));
        self.quests.ensure_active_status(self.game.now_ms);
    }

    /// Encode the three known blocks. Reject lossy map conversions (notably
    /// coordinates outside i16) instead of silently moving objects on reload.
    pub fn checkpoint(&self, base: Option<&SaveFile>) -> Result<Checkpoint, &'static str> {
        let mut map = self.game.to_save(base);
        if base.is_none() {
            if let Some(header) = &self.map_header {
                map.header.clone_from(header);
            }
        }
        let bytes = map.try_encode().ok_or("unrepresentable map")?;
        if map.objects.iter().zip(&self.game.objects).any(|(s, o)| {
            (i32::from(s.x), i32::from(s.y), s.timestamp_ms()) != (o.x, o.y, o.next_ready_ms)
        }) {
            return Err("unrepresentable map");
        }
        let statuses =
            try_encode_quests(&self.quests.statuses).ok_or("unrepresentable quest statuses")?;
        Ok(Checkpoint {
            map: bytes,
            statuses,
            nursery: self.nursery.to_plaintext(),
            grid: self.grid.clone(),
            commerce: self.commerce.clone(),
            coins: self.game.coins,
            acorns: self.game.acorns,
            xp: self.game.xp,
            level: self.game.level,
            steps: self.game.xp_steps.clone(),
            collected: self.quests.collected.clone(),
            progress: self.quests.progress.clone(),
            done_tasks: self.quests.done_tasks.clone(),
        })
    }
}

/// In-memory supplement to the original blocks. Wallet, XP, occupancy and
/// partial tasks are not inferred from opaque fields or written into them.
#[derive(Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub(crate) map: Vec<u8>,
    pub(crate) statuses: Vec<u8>,
    pub(crate) nursery: Vec<u8>,
    grid: Grid,
    commerce: Option<Commerce>,
    coins: u64,
    acorns: u64,
    xp: u64,
    level: u32,
    steps: Vec<u64>,
    collected: HashMap<String, u64>,
    progress: HashMap<String, u32>,
    done_tasks: HashMap<String, Vec<String>>,
}

impl Checkpoint {
    /// Resume with the same catalog and quest definitions at an explicit time.
    pub fn resume<'a>(
        self,
        catalog: &'a Catalog,
        mut quests: QuestLog,
        now_ms: u64,
    ) -> Result<Simulation<'a>, &'static str> {
        let map = SaveFile::parse(&self.map).ok_or("invalid map")?;
        let mut game = Game::from_save(&map);
        game.coins = self.coins;
        game.acorns = self.acorns;
        game.xp = self.xp;
        game.level = self.level;
        game.xp_steps = self.steps;
        quests.statuses = parse_quests(&self.statuses).ok_or("invalid quest statuses")?;
        quests.collected = self.collected;
        quests.progress = self.progress;
        quests.done_tasks = self.done_tasks;
        let nursery = Nursery::from_plaintext(&self.nursery).map_err(|_| "invalid nursery")?;
        let mut sim = Simulation::initialize(
            catalog,
            game,
            quests,
            self.grid,
            nursery,
            now_ms,
            self.commerce,
        )?;
        sim.map_header = Some(map.header);
        Ok(sim)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::quests::tests::{quest_table, task_table};
    use crate::tests::tiny_catalog;
    use reborn_formats::breeding::{BreedingFile, NurserySlot};
    use reborn_formats::village::parse_village;

    // Synthetic inputs only. Combine the existing unit fixtures into one
    // quest with placement, production and a two-harvest coin threshold.
    pub(crate) fn quests() -> QuestLog {
        let mut log = QuestLog::from_data(&quest_table(), &task_table()).unwrap();
        log.defs[0].reward_b = 7;
        let place = log.tasks.get_mut("Test1_Task1").unwrap();
        place.entity = "deco_test".into();
        let template = place.clone();
        for (name, kind) in [("produce", 9), ("coins", 19)] {
            let mut task = template.clone();
            task.name = name.into();
            task.kind = kind;
            task.entity = "ani_test".into();
            // `006ce860` (recherche 278) : pour kind 19 avec f0 = 2, la cible
            // est le compteur `c`, pas `e`.
            task.c = 600;
            task.e = 600;
            log.defs[0].tasks.push(name.into());
            log.tasks.insert(name.into(), task);
        }
        log
    }

    fn start(catalog: &Catalog) -> Simulation<'_> {
        let village = parse_village("0 0 100 100\n0\n1\nani_test 12 20 0 0 0 0\n").unwrap();
        let mut game = Game::new(&village);
        game.coins = 400;
        assert!(game.set_level_steps(vec![1, 5]));
        let grid = Grid::new(3, 1, vec![2, 1, 1]).unwrap();
        let mut slots = std::array::from_fn(|_| NurserySlot::empty());
        slots[1].state = 1;
        let nursery = Nursery::new(BreedingFile {
            slots,
            padding: vec![],
        });
        Simulation::start(catalog, game, quests(), grid, nursery, 100)
    }

    pub(crate) fn placement(x: i32) -> Placement {
        Placement {
            position: (30, 20),
            footprint: Rect {
                x,
                y: 0,
                width: 2,
                height: 1,
            },
            collision: Mask::Object(2),
            occupation: 2,
        }
    }

    pub(crate) fn baby() -> Baby {
        Baby {
            species: "test".into(),
            baby_id: 23,
            template_value_a: 4,
            template_value_b: 5,
            value_90: 6,
            action_code: 1,
        }
    }

    #[test]
    fn failed_actions_preserve_all_blocks_and_counters() {
        let catalog = tiny_catalog();
        let mut sim = start(&catalog);
        let before = sim.checkpoint(None).unwrap();
        for x in [0, 2] {
            assert_eq!(
                sim.buy_and_place("deco_test", placement(x)),
                Err(PlaceError::Blocked)
            );
        }
        assert!(matches!(
            sim.buy_and_place("ani_test", placement(1)),
            Err(PlaceError::Buy(BuyError::NotEnoughCoins { .. }))
        ));
        sim.tick(3_600_099);
        assert_eq!(
            sim.collect(0),
            Err(CollectError::NotReady { ready_in_ms: 1 })
        );
        assert_eq!(sim.collect(1), Err(CollectError::NoSuchObject));
        assert_eq!(before, sim.checkpoint(None).unwrap());
    }

    #[test]
    fn quest_grid_placement_does_not_install_a_baby() {
        let catalog = tiny_catalog();
        let mut sim = start(&catalog);
        let key = sim.quests.defs[0].tasks[0].clone();
        let task = sim.quests.tasks.get_mut(&key).unwrap();
        task.kind = 11;
        task.entity = "deco_test".into();
        task.c = 1;
        task.d = 0;
        task.e = 0;
        task.f0 = 2;
        assert_eq!(sim.buy_and_place("deco_test", placement(1)), Ok(1));
        assert!(!sim.quests.is_task_done("Test1", &key));
        sim.quests.on_entity_event(11, "deco_test", 1, sim.game.now_ms);
        assert!(sim.quests.is_task_done("Test1", &key));
    }

    fn play(resume: bool) -> Checkpoint {
        let catalog = tiny_catalog();
        let mut sim = start(&catalog);
        assert_eq!(sim.quests().status("Test1").unwrap().timestamp_ms, 100);
        assert_eq!(sim.buy_and_place("deco_test", placement(1)), Ok(1));
        assert_eq!(sim.grid().cells(), &[2, 2, 2]);
        assert_eq!(sim.game().coins, 100);
        sim.tick(3_600_100);
        assert_eq!(sim.collect(0), Ok(300));
        assert_eq!(sim.game().coins, 400);
        assert_eq!(sim.adopt(baby()), Ok(1));
        if resume {
            sim = sim
                .checkpoint(None)
                .unwrap()
                .resume(&catalog, quests(), 7_200_100)
                .unwrap();
        } else {
            sim.tick(7_200_100);
        }
        assert_eq!(sim.nursery().now_ms(), sim.game().now_ms);
        assert_eq!(sim.nursery().slots()[1].timer_or_value, 6);
        assert_eq!(sim.adopt(baby()), Err(AdoptionError::NoFreeSlot));
        assert_eq!(
            sim.buy_and_place("deco_test", placement(1)),
            Err(PlaceError::Blocked)
        );
        assert!(sim.quests().is_task_done("Test1", "Test1_Task1"));
        assert!(sim.quests().is_task_done("Test1", "produce"));
        assert_eq!(sim.quests().collected["Test1"], 300);
        assert_eq!(sim.collect(0), Ok(300));
        assert_eq!(sim.game().coins, 1700);
        assert_eq!(sim.game().acorns, 7);
        assert_eq!((sim.game().level, sim.game().xp), (2, 1));
        assert_eq!(
            sim.quests().status("Test1").unwrap().timestamp_ms,
            7_200_100
        );
        let done = sim.checkpoint(None).unwrap();
        let mut loaded = done.resume(&catalog, quests(), 7_200_100).unwrap();
        assert!(loaded.quests().active.is_none());
        assert!(matches!(
            loaded.collect(0),
            Err(CollectError::NotReady { .. })
        ));
        loaded.tick(10_800_100);
        assert_eq!(loaded.collect(0), Ok(300));
        assert_eq!(loaded.game().coins, 2000);
        assert_eq!(loaded.game().acorns, 7);
        loaded.checkpoint(None).unwrap()
    }

    #[test]
    fn uninterrupted_and_resumed_runs_match() {
        assert_eq!(play(false), play(true));
    }

    #[test]
    fn preserve_header_and_reject_truncated_coordinates() {
        let catalog = tiny_catalog();
        let mut sim = start(&catalog);
        let mut base = sim.game().to_save(None);
        base.header[0] = 45;
        let checkpoint = sim.checkpoint(Some(&base)).unwrap();
        let loaded = checkpoint.resume(&catalog, quests(), 100).unwrap();
        assert_eq!(loaded.checkpoint(None).unwrap().map, base.encode());
        sim.game.objects[0].x = i32::MAX;
        assert!(sim.checkpoint(None).is_err());
    }

    // Synthetic E3 inputs. Deliberately different legacy prices and timers.
    pub(crate) fn catalog_e3() -> Catalog {
        let mut cat = tiny_catalog();
        for (name, kind, ints) in [
            ("fun", 1, [1000, 77, 0, 9, 101, 11, 0, 0]),
            ("deco", 2, [0, 0, 0, 5, 0, 0, 0, 10]),
            ("hab", 4, [0; 8]),
            ("ani_test", 0, [500, 1, 0, 0, 200, 20, 0, 0]),
        ] {
            let mut e = cat.elements["deco_test"].clone();
            e.name = name.into();
            e.type_ = kind;
            e.ints = ints;
            cat.elements.insert(e.name.clone(), e);
        }
        cat
    }

    fn offer(name: &str, flags: u8) -> ShopItemExtended {
        ShopItemExtended {
            base: reborn_formats::tables::ShopEntry {
                tag: 7,
                name: name.into(),
                price: 100,
                price2: 120,
                flags,
                category: 1,
                field_44: 0,
                id: 0,
                field_5c: 37,
                field_48: 0,
                field_4c: 0,
            },
            is_extended: true,
            flag_68: 1,
            start_ts: Some(1),
            end_ts: Some(2),
            flag_69: 0,
            visible: true,
        }
    }

    pub(crate) fn market() -> Commerce {
        let rows: Vec<_> = [(4, -20), (8, 25), (9, -10), (10, 10), (11, 20), (1, 100)]
            .into_iter()
            .map(|(kind, value)| VipBenefitDef {
                kind,
                value,
                name: String::new(),
                loc_key: String::new(),
                vip_level: if kind == 1 { "ENHANCEMENT" } else { "level" }.into(),
                flag: 0,
            })
            .collect();
        let mut special = offer("hab", 2);
        special.base.tag = 2;
        let mut c = Commerce::new(
            vec![
                offer("fun", 0),
                offer("deco", 1),
                offer("ani_test", 3),
                special,
            ],
            50.0,
            &[IndexedFloat {
                index: 798,
                value: 50.0,
            }],
            Vip::for_level(&rows, "level", true),
        )
        .unwrap();
        c.slot3 = 48;
        c.slot5 = 37;
        c
    }

    fn economy(cat: &Catalog, c: Commerce) -> Simulation<'_> {
        let mut initial = start(cat);
        initial.game.objects.clear();
        initial.game.xp_steps.clear();
        initial.game.acorns = 60;
        c.start(
            cat,
            initial.game,
            quests(),
            Grid::new(12, 1, vec![1; 12]).unwrap(),
            initial.nursery,
            vec![],
            1000,
        )
        .unwrap()
    }

    #[test]
    fn market_slots_refunds_and_released_tiles() {
        let cat = catalog_e3();
        let mut s = economy(&cat, market());
        assert_eq!(
            s.quote("ani_test", 1),
            Ok(Cost {
                slot: 3,
                amount: 24
            })
        );
        assert_eq!(s.quote("ani_test", 2), Err(TradeError::InvalidPrice));
        assert_eq!(s.buy_and_place("ani_test", placement(0)), Ok(0));
        assert_eq!(s.balance(3), Some(0));
        assert_eq!(s.buy_and_place("hab", placement(2)), Ok(1));
        assert_eq!(s.balance(5), Some(0));
        assert_eq!(s.buy_and_place("deco", placement(4)), Ok(2));
        assert_eq!(s.balance(1), Some(0));
        assert_eq!(s.game().xp, 5);
        assert_eq!(s.sell(2), Ok(5));
        assert_eq!(s.balance(0), Some(405));
        assert_eq!(s.buy_and_place("fun", placement(4)), Ok(2));
        assert_eq!(s.balance(0), Some(345));
        assert_eq!(s.game().xp, 14);
    }

    #[test]
    fn stock_partial_family_and_resume() {
        use reborn_formats::shop::InventoryEntry;
        let cat = catalog_e3();
        let save = InventorySave {
            version: 1,
            items: vec![InventoryEntry {
                name: "ani_test".into(),
                count: 6,
            }],
            metadata: vec![],
        };
        let mut s = economy(&cat, market().with_inventory(&cat, &save).unwrap());
        assert_eq!(s.place_from_stock("ani_test", placement(0)), Ok(0));
        assert_eq!(s.stock("ani_test"), 2);
        let mut s = s
            .checkpoint(None)
            .unwrap()
            .resume(&cat, quests(), 3000)
            .unwrap();
        assert_eq!(s.place_from_stock("ani_test", placement(2)), Ok(1));
        assert_eq!(s.stock("ani_test"), 0);
        assert_eq!(s.balance(3), Some(48));
        assert_eq!(s.collect_at_stage(0, Stage::Four { bonus: 5 }), Ok(220));
        assert_eq!(s.game().xp, 120);
        s.store(0, 4).unwrap();
        assert_eq!(s.stock("ani_test"), 4);
        assert_eq!(s.game().objects[0].next_ready_ms, 3450);
        assert_eq!(&s.grid().cells()[..4], &[1, 1, 2, 2]);
    }

    fn offline(resume: bool) -> Checkpoint {
        let cat = catalog_e3();
        let mut s = economy(&cat, market());
        s.buy_and_place("fun", placement(0)).unwrap();
        s.add_stock("deco", 2).unwrap();
        s.place_from_stock("deco", placement(4)).unwrap();
        s.place_from_stock("deco", placement(6)).unwrap();
        assert_eq!(s.deco_bonus_pct(0), Some(13)); // 12.5 rounded, second aura out of range
        s.tick(1899);
        assert_eq!(s.collect(0), Err(CollectError::NotReady { ready_in_ms: 1 }));
        if resume {
            s = s
                .checkpoint(None)
                .unwrap()
                .resume(&cat, quests(), 10000)
                .unwrap();
        } else {
            s.tick(10000);
        }
        assert_eq!(s.collect(0), Ok(125)); // 101 + 13, then +11
        assert_eq!(s.game().xp, 35); // placement 9, enhanced 22 + 4
        assert_eq!(
            s.collect(0),
            Err(CollectError::NotReady { ready_in_ms: 900 })
        );
        s.store(1, 1).unwrap();
        assert_eq!(s.deco_bonus_pct(0), Some(0));
        s.tick(10900);
        assert_eq!(s.collect(0), Ok(111));
        s.checkpoint(None).unwrap()
    }

    #[test]
    fn fun_vip_and_offline_match_continuous_play() {
        assert_eq!(offline(true), offline(false));
    }

    #[test]
    fn rejected_trades_preserve_checkpoint() {
        let cat = catalog_e3();
        let mut c = market();
        c.market.get_mut("fun").unwrap().base.category = 2;
        c.market.get_mut("ani_test").unwrap().base.flags = 99;
        let mut s = economy(&cat, c);
        s.buy_and_place("deco", placement(0)).unwrap();
        s.add_stock("deco", i32::MAX as u32).unwrap();
        let before = s.checkpoint(None).unwrap();
        assert_eq!(s.store(0, 1), Err(TradeError::StockOverflow));
        assert_eq!(
            s.place_from_stock("deco", placement(0)),
            Err(PlaceError::Blocked)
        );
        assert_eq!(s.add_stock("hab", 1), Err(TradeError::Ineligible));
        assert_eq!(
            s.place_from_stock("fun", placement(2)),
            Err(TradeError::OutOfStock.into())
        );
        assert_eq!(s.sell(1), Err(TradeError::NoSuchObject));
        assert_eq!(s.collect(0), Err(CollectError::NoProduction));
        assert_eq!(
            s.buy_and_place("fun", placement(2)),
            Err(TradeError::Unavailable.into())
        );
        assert_eq!(
            s.buy_and_place("ani_test", placement(2)),
            Err(TradeError::UnsupportedSlot(99).into())
        );
        assert!(matches!(
            s.buy_and_place("deco", placement(2)),
            Err(PlaceError::Trade(TradeError::Insufficient { .. }))
        ));
        s.tick(3000);
        assert_eq!(
            s.buy_and_place("hab", placement(2)),
            Err(TradeError::Unavailable.into())
        );
        assert_eq!(before, s.checkpoint(None).unwrap());
    }

    #[test]
    fn initial_sites_quest_vip_and_wallet_cap() {
        let cat = catalog_e3();
        let initial = start(&cat);
        let mut game = initial.game;
        game.coins = WALLET_MAX - 1101;
        game.xp_steps.clear();
        let mut c = market();
        c.vip.quest_coins = 10;
        c.vip.quest_xp = 50;
        let mut log = QuestLog::from_data(&quest_table(), &task_table()).unwrap();
        log.tasks.get_mut("Test1_Task1").unwrap().entity = "deco_test".into();
        let mut rect = placement(0).footprint;
        rect.width = 1;
        let mut s = c
            .start(
                &cat,
                game,
                log,
                initial.grid,
                initial.nursery,
                vec![Site::new(rect, 2)],
                1000,
            )
            .unwrap();
        s.add_stock("deco_test", 1).unwrap();
        s.place_from_stock("deco_test", placement(1)).unwrap();
        assert_eq!(s.game().coins, WALLET_MAX - 1);
        assert_eq!(s.game().xp, 3);
        s.tick(1450);
        assert_eq!(s.collect(0), Ok(220));
        assert_eq!(s.game().coins, WALLET_MAX);
    }

    fn kind1_quests() -> QuestLog {
        let mut q = QuestLog::from_data(&quest_table(), &task_table()).unwrap();
        let td = q.tasks.get_mut("Test1_Task1").unwrap();
        td.kind = 1;
        td.c = 2;
        td.entity = "deco_test".into();
        td.e = 2;
        q
    }

    #[test]
    fn partial_generic_progress_survives_checkpoint() {
        let catalog = tiny_catalog();
        let mut sim = start(&catalog);
        sim.grid = Grid::new(6, 1, vec![1; 6]).unwrap();
        sim.game.coins = 2000;
        sim.quests = kind1_quests();
        sim.quests.active = sim.quests.pick_active();
        sim.quests.ensure_active_status(100);
        assert_eq!(sim.buy_and_place("deco_test", placement(0)), Ok(1));
        assert_eq!(sim.quests().progress.get("Test1_Task1"), Some(&1));
        assert!(!sim.quests().is_task_done("Test1", "Test1_Task1"));
        let before = sim.checkpoint(None).unwrap();
        let expected = sim.checkpoint(None).unwrap();
        let mut resumed = before.resume(&catalog, kind1_quests(), 100).unwrap();
        assert_eq!(resumed.checkpoint(None).unwrap(), expected);
        assert_eq!(resumed.buy_and_place("deco_test", placement(2)), Ok(2));
        assert!(resumed.quests().is_task_done("Test1", "Test1_Task1"));
        assert!(resumed.quests().is_completed("Test1"));
        assert_eq!(resumed.buy_and_place("deco_test", placement(4)), Ok(3));
    }

    #[test]
    fn deadline_overflow_never_debits_or_collects() {
        let cat = catalog_e3();
        let mut s = economy(&cat, market());
        s.buy_and_place("fun", placement(0)).unwrap();
        s.add_stock("fun", 1).unwrap();
        s.tick(u64::MAX);
        let before = s.checkpoint(None).unwrap();
        assert_eq!(s.collect(0), Err(CollectError::TimeOverflow));
        assert_eq!(
            s.place_from_stock("fun", placement(2)),
            Err(TradeError::TimeOverflow.into())
        );
        assert_eq!(s.checkpoint(None).unwrap(), before);
    }
}
