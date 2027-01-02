//! Deterministic, render-free game state for Ice Age Village: Reborn.
//!
//! Everything time-related is passed in (`now_ms`) so tests and the client are
//! reproducible. Gameplay values (prices, categories, names) come from the
//! original tables loaded from the local asset cache via `reborn-formats`.

use reborn_formats::prices::{parse_prices, PriceDef};
use reborn_formats::save::{SaveFile, SaveObject};
use reborn_formats::tables::{parse_elements, ElementDef};
use reborn_formats::village::Village;
use std::collections::HashMap;
use std::path::Path;

pub mod anim;
pub mod audio;
pub mod breeding;
pub mod collections;
pub mod game;
pub mod kung_fu;
pub mod land;
pub mod minigames;
pub mod progression;
pub mod quests;
pub mod shop;
pub mod simulation;
pub mod tutorial;
pub mod village;
pub mod vip;
pub use quests::QuestLog;

/// Animal production cycle, taken from the original element template
/// (`21_001`, see `research/08-tables.md`).
///
/// - `timer_ms` = `ints[1]` — cycle duration in milliseconds
///   (aardvark 1 h, dodo 3 h, mammoth 15 min, sabertooth 6 h…).
/// - `coins` = `ints[4]` — coins collected at the end of a cycle
///   (aardvark 1050, mammoth 1450, dodo 3750…).
///
/// Confidence: medium — derived from the table layout, still to be confirmed
/// by a timed in-game test on the original APK.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Production {
    pub timer_ms: u64,
    pub coins: u64,
}

/// Read-only catalog built from the original tables (`21_001`, `21_002`).
pub struct Catalog {
    pub elements: HashMap<String, ElementDef>,
    pub prices: HashMap<String, PriceDef>,
}

impl Catalog {
    pub fn from_tables(elements: &[u8], prices: &[u8]) -> Result<Self, String> {
        let mut catalog = Self::from_elements(elements)?;
        let price_list = parse_prices(prices).ok_or("21_002 parse failed")?;
        catalog.prices = price_list.into_iter().map(|p| (p.name.clone(), p)).collect();
        Ok(catalog)
    }

    /// E3 uses the complete market records in simulation::Commerce. Avoid
    /// parsing 21_002 a second time with the legacy, shifted prices layout.
    pub fn from_elements(elements: &[u8]) -> Result<Self, String> {
        let elems = parse_elements(elements).ok_or("21_001 parse failed")?;
        Ok(Self {
            elements: elems.into_iter().map(|e| (e.name.clone(), e)).collect(),
            prices: HashMap::new(),
        })
    }

    pub fn load(cache: &Path) -> Result<Self, String> {
        let e = std::fs::read(cache.join("tables/21_001.bin")).map_err(|e| e.to_string())?;
        let p = std::fs::read(cache.join("tables/21_002.bin")).map_err(|e| e.to_string())?;
        Self::from_tables(&e, &p)
    }

    pub fn price(&self, name: &str) -> Option<u32> {
        self.prices.get(name).map(|p| p.price)
    }

    pub fn category(&self, name: &str) -> Option<u8> {
        self.prices.get(name).map(|p| p.category)
    }

    /// Production cycle of an animal (`ani_*`) if the element has one.
    pub fn production(&self, name: &str) -> Option<Production> {
        let e = self.elements.get(name)?;
        let timer_ms = e.ints[1] as u64;
        let coins = e.ints[4] as u64;
        if timer_ms == 0 || coins == 0 {
            return None;
        }
        Some(Production { timer_ms, coins })
    }

    /// All names whose name starts with `prefix`, sorted, with a price entry.
    pub fn names_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut v: Vec<String> = self
            .prices
            .keys()
            .filter(|n| n.starts_with(prefix))
            .cloned()
            .collect();
        v.sort();
        v
    }

    /// Elements that produce coins (animals), sorted by name.
    pub fn producers(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .elements
            .values()
            .filter(|e| e.type_ == 0 && self.production(&e.name).is_some())
            .map(|e| e.name.clone())
            .collect();
        v.sort();
        v
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedObject {
    pub name: String,
    pub x: i32,
    pub y: i32,
    /// Next production collection time (unix ms). 0 = not scheduled yet.
    pub next_ready_ms: u64,
    /// Opaque 18-byte per-object state from the original save record
    /// (preserved verbatim, see `reborn_formats::save`).
    pub state: [u8; 18],
}

impl PlacedObject {
    pub fn new(name: impl Into<String>, x: i32, y: i32) -> Self {
        Self {
            name: name.into(),
            x,
            y,
            next_ready_ms: 0,
            state: [0u8; 18],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuyError {
    UnknownElement,
    NotEnoughCoins { price: u64, have: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectError {
    NoSuchObject,
    NoProduction,
    TimeOverflow,
    NotReady { ready_in_ms: u64 },
}

/// Complete save-state of a village (original format support is a later phase).
#[derive(Debug, Clone)]
pub struct Game {
    /// Coins (the main currency, "acorns" in the original UI).
    pub coins: u64,
    /// Premium acorns.
    pub acorns: u64,
    /// Experience (progress within the current level) and level.
    pub xp: u64,
    pub level: u32,
    /// XP required for each level up, indexed from level 1 (`21_011`).
    xp_steps: Vec<u64>,
    /// Last injected time, milliseconds since epoch.
    pub now_ms: u64,
    pub objects: Vec<PlacedObject>,
}

impl Game {
    /// Start a new game with the original `start.data` village layout.
    pub fn new(start: &Village) -> Self {
        let mut g = Self {
            // Solde initial non décodé (UNKNOWN U021) : aucune valeur inventée.
            coins: 0,
            acorns: 0,
            xp: 0,
            level: 1,
            xp_steps: Vec::new(),
            now_ms: 0,
            objects: start
                .objects
                .iter()
                .map(|o| PlacedObject::new(o.name.clone(), o.x, o.y))
                .collect(),
        };
        g.now_ms = 0;
        g
    }

    /// Load game state from a decrypted original `IceAgeMap` save.
    /// The village layout comes from the save itself. Coins, acorns, XP and
    /// level in the opaque header are not decoded yet (UNKNOWN U021): ils
    /// restent à zéro plutôt que d'inventer un solde.
    pub fn from_save(save: &SaveFile) -> Self {
        Self {
            coins: 0,
            acorns: 0,
            xp: 0,
            level: 1,
            xp_steps: Vec::new(),
            now_ms: 0,
            objects: save
                .objects
                .iter()
                .map(|o| PlacedObject {
                    name: o.name.clone(),
                    x: o.x as i32,
                    y: o.y as i32,
                    next_ready_ms: o.timestamp_ms(),
                    state: o.raw,
                })
                .collect(),
        }
    }

    /// Build the original-format save, keeping the header of `base` when given
    /// (so opaque per-save data survives) and writing each object's timestamp.
    pub fn to_save(&self, base: Option<&SaveFile>) -> SaveFile {
        let header = match base {
            Some(b) => b.header.clone(),
            None => {
                let mut h = vec![0u8; reborn_formats::save::HEADER_LEN];
                h[8..12].copy_from_slice(&10u32.to_le_bytes());
                h
            }
        };
        let objects = self
            .objects
            .iter()
            .map(|o| {
                let mut raw = o.state;
                if o.next_ready_ms != 0 {
                    raw[7..15].copy_from_slice(&o.next_ready_ms.to_le_bytes());
                }
                SaveObject {
                    name: o.name.clone(),
                    x: o.x as i16,
                    y: o.y as i16,
                    raw,
                }
            })
            .collect();
        SaveFile { header, objects }
    }

    /// Inject the current time (deterministic tests pass fixed values).
    pub fn tick(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    /// Schedule production cycles for all placed animals (idempotent).
    /// Call after `tick` and after buying an animal.
    pub fn schedule_production(&mut self, catalog: &Catalog) {
        for o in self.objects.iter_mut() {
            if o.next_ready_ms == 0 {
                if let Some(p) = catalog.production(&o.name) {
                    o.next_ready_ms = self.now_ms + p.timer_ms;
                }
            }
        }
    }

    /// Number of objects ready to be collected at `now_ms`.
    pub fn ready_count(&self, now_ms: u64) -> usize {
        self.objects.iter().filter(|o| o.next_ready_ms != 0 && o.next_ready_ms <= now_ms).count()
    }

    /// Collect one animal's production: adds its coins and starts a new cycle.
    pub fn collect(&mut self, catalog: &Catalog, idx: usize) -> Result<u64, CollectError> {
        let now = self.now_ms;
        let obj = self.objects.get(idx).ok_or(CollectError::NoSuchObject)?;
        let prod = catalog.production(&obj.name).ok_or(CollectError::NoProduction)?;
        if obj.next_ready_ms == 0 {
            // First cycle hasn't started yet: start it now.
            if let Some(o) = self.objects.get_mut(idx) {
                o.next_ready_ms = now + prod.timer_ms;
            }
            return Err(CollectError::NotReady { ready_in_ms: prod.timer_ms });
        }
        if obj.next_ready_ms > now {
            return Err(CollectError::NotReady { ready_in_ms: obj.next_ready_ms - now });
        }
        if let Some(o) = self.objects.get_mut(idx) {
            o.next_ready_ms = now + prod.timer_ms;
        }
        self.coins = self.coins.saturating_add(prod.coins);
        Ok(prod.coins)
    }

    /// Collect every ready animal, returning the total coins gained.
    pub fn collect_all(&mut self, catalog: &Catalog) -> u64 {
        let mut total = 0;
        let indices: Vec<usize> = (0..self.objects.len()).collect();
        for i in indices {
            if let Ok(c) = self.collect(catalog, i) {
                total += c;
            }
        }
        total
    }

    pub fn can_afford(&self, catalog: &Catalog, name: &str) -> bool {
        match catalog.price(name) {
            Some(p) => self.coins >= p as u64,
            None => false,
        }
    }

    /// Buy an element and place it on the village grid.
    pub fn buy_and_place(
        &mut self,
        catalog: &Catalog,
        name: &str,
        x: i32,
        y: i32,
    ) -> Result<usize, BuyError> {
        if !catalog.prices.contains_key(name) {
            return Err(BuyError::UnknownElement);
        }
        let price = catalog.price(name).unwrap() as u64;
        if self.coins < price {
            return Err(BuyError::NotEnoughCoins { price, have: self.coins });
        }
        self.coins -= price;
        let mut obj = PlacedObject::new(name, x, y);
        if let Some(p) = catalog.production(name) {
            obj.next_ready_ms = self.now_ms + p.timer_ms;
        }
        self.objects.push(obj);
        Ok(self.objects.len() - 1)
    }

    pub fn move_object(&mut self, idx: usize, x: i32, y: i32) -> bool {
        if let Some(o) = self.objects.get_mut(idx) {
            o.x = x;
            o.y = y;
            true
        } else {
            false
        }
    }

    /// Remove a placed object and refund its price through `catalog`.
    pub fn remove_object(&mut self, catalog: &Catalog, idx: usize) -> Option<PlacedObject> {
        if idx >= self.objects.len() {
            return None;
        }
        let o = self.objects.remove(idx);
        if let Some(p) = catalog.price(&o.name) {
            self.coins = self.coins.saturating_add(p as u64);
        }
        Some(o)
    }

    /// Per-level XP thresholds from the original `21_011` table.
    /// `steps[0]` is the XP needed to go from level 1 to level 2, and so on.
    pub fn set_level_steps(&mut self, steps: Vec<u64>) -> bool {
        if steps.is_empty() || steps.iter().any(|&s| s == 0) {
            return false;
        }
        self.xp_steps = steps;
        self.add_xp(0);
        true
    }

    /// Add XP and level up as in the original: each level up subtracts the
    /// current threshold from the XP and carries the remainder over.
    pub fn add_xp(&mut self, amount: u64) -> u32 {
        self.xp = self.xp.saturating_add(amount);
        loop {
            if self.level == 0 {
                self.level = 1;
            }
            let Some(&need) = self.xp_steps.get((self.level - 1) as usize) else {
                break;
            };
            if self.xp < need {
                break;
            }
            self.xp -= need;
            self.level += 1;
        }
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_formats::village::Village;

    fn empty_village() -> Village {
        Village { bounds: [0, 0, 10, 10], plots: vec![], objects: vec![] }
    }

    fn element_record(name: &str, ty: u16, ints: [u32; 8]) -> Vec<u8> {
        let mut e = Vec::new();
        e.extend_from_slice(&(name.len() as u16).to_le_bytes());
        e.extend_from_slice(name.as_bytes());
        e.extend_from_slice(&ty.to_le_bytes()); // type
        e.extend_from_slice(&0u16.to_le_bytes()); // subtype
        e.extend_from_slice(&0u16.to_le_bytes()); // loc_key ""
        for _ in 0..8 { e.extend_from_slice(&0u16.to_le_bytes()); } // sprite/anim/v12c..v136
        e.extend_from_slice(&0u16.to_le_bytes()); // a0 ""
        for v in ints { e.extend_from_slice(&v.to_le_bytes()); }
        e.extend_from_slice(&0u16.to_le_bytes()); // width
        e.extend_from_slice(&0u16.to_le_bytes()); // height
        e.push(0); // v144
        e.extend_from_slice(&0u32.to_le_bytes()); // v110
        for _ in 0..4 { e.extend_from_slice(&0u32.to_le_bytes()); } // flags_a
        e.extend_from_slice(&0u32.to_le_bytes()); // b64
        e.extend_from_slice(&0u16.to_le_bytes()); // list_a count
        e.extend_from_slice(&0u32.to_le_bytes()); // flag142
        e.extend_from_slice(&0u32.to_le_bytes()); // list_strings count
        e.extend_from_slice(&0u32.to_le_bytes()); // v108
        e.extend_from_slice(&0u32.to_le_bytes()); // v10c
        e.extend_from_slice(&0u32.to_le_bytes()); // b60
        e.extend_from_slice(&0u16.to_le_bytes()); // holiday ""
        e.extend_from_slice(&0u16.to_le_bytes()); // v138
        e.extend_from_slice(&0u32.to_le_bytes()); // flag143
        e.extend_from_slice(&0u32.to_le_bytes()); // v114
        e.extend_from_slice(&0u32.to_le_bytes()); // v118
        e.extend_from_slice(&0u32.to_le_bytes()); // extra[0]
        e.extend_from_slice(&0u32.to_le_bytes()); // extra[1]
        e.extend_from_slice(&0u32.to_le_bytes()); // v128
        e
    }

    fn price_record(name: &str, price: u32) -> Vec<u8> {
        let mut p = Vec::new();
        p.extend_from_slice(&(name.len() as u16).to_le_bytes());
        p.extend_from_slice(name.as_bytes());
        p.extend_from_slice(&price.to_le_bytes());
        p.push(0);
        p.extend_from_slice(&price.to_le_bytes());
        p.push(13);
        p.extend_from_slice(&[0u8; 5]);
        p.extend_from_slice(&1u32.to_le_bytes());
        p.extend_from_slice(&[0u8; 12]);
        p.extend_from_slice(&10u32.to_le_bytes());
        p
    }

    pub(crate) fn tiny_catalog() -> Catalog {
        let mut e = Vec::new();
        e.extend_from_slice(&2u32.to_le_bytes()); // count
        e.extend_from_slice(&element_record("deco_test", 2, [0; 8]));
        // animal: 1h cycle, 300 coins
        e.extend_from_slice(&element_record("ani_test", 0, [0, 3_600_000, 0, 50, 300, 50, 1, 0]));
        let mut p = Vec::new();
        p.extend_from_slice(&2u32.to_le_bytes());
        p.extend_from_slice(&0u32.to_le_bytes());
        p.extend_from_slice(&price_record("deco_test", 300));
        p.extend_from_slice(&price_record("ani_test", 1000));
        Catalog::from_tables(&e, &p).unwrap()
    }

    #[test]
    fn buy_deducts_and_places() {
        let cat = tiny_catalog();
        let mut g = Game::new(&empty_village());
        g.coins = 500;
        assert!(g.can_afford(&cat, "deco_test"));
        let idx = g.buy_and_place(&cat, "deco_test", 3, 4).unwrap();
        assert_eq!(g.coins, 200);
        assert_eq!(g.objects[idx].x, 3);
        assert!(matches!(
            g.buy_and_place(&cat, "deco_test", 1, 1),
            Err(BuyError::NotEnoughCoins { .. })
        ));
    }

    #[test]
    fn remove_refunds() {
        let cat = tiny_catalog();
        let mut g = Game::new(&empty_village());
        g.coins = 500;
        g.buy_and_place(&cat, "deco_test", 1, 1).unwrap();
        let removed = g.remove_object(&cat, 0).unwrap();
        assert_eq!(removed.name, "deco_test");
        assert_eq!(g.coins, 500);
    }

    #[test]
    fn time_is_injected() {
        let mut g = Game::new(&empty_village());
        g.tick(123456);
        assert_eq!(g.now_ms, 123456);
    }

    #[test]
    fn animal_produces_after_cycle() {
        let cat = tiny_catalog();
        let mut g = Game::new(&empty_village());
        g.coins = 2000;
        let idx = g.buy_and_place(&cat, "ani_test", 1, 1).unwrap();
        // timer starts at buy time (0) + 1h
        assert_eq!(g.objects[idx].next_ready_ms, 3_600_000);
        g.tick(3_599_999);
        assert_eq!(g.ready_count(g.now_ms), 0);
        assert!(matches!(g.collect(&cat, idx), Err(CollectError::NotReady { .. })));
        g.tick(3_600_000);
        assert_eq!(g.ready_count(g.now_ms), 1);
        let before = g.coins;
        let got = g.collect(&cat, idx).unwrap();
        assert_eq!(got, 300);
        assert_eq!(g.coins, before + 300);
        assert_eq!(g.objects[idx].next_ready_ms, 3_600_000 + 3_600_000);
        assert_eq!(g.collect(&cat, idx), Err(CollectError::NotReady { ready_in_ms: 3_600_000 }));
    }

    #[test]
    fn save_roundtrip_preserves_village_and_timers() {
        let cat = tiny_catalog();
        let mut g = Game::new(&empty_village());
        g.coins = 5000;
        g.tick(1000);
        g.buy_and_place(&cat, "ani_test", 7, 8).unwrap();
        let base = SaveFile { header: vec![3u8; reborn_formats::save::HEADER_LEN], objects: vec![] };
        let save = g.to_save(Some(&base));
        let enc = save.encode_encrypted();
        let back = SaveFile::decode(&enc).unwrap();
        assert_eq!(back.header, base.header);
        let g2 = Game::from_save(&back);
        assert_eq!(g2.objects.len(), 1);
        assert_eq!(g2.objects[0].name, "ani_test");
        assert_eq!((g2.objects[0].x, g2.objects[0].y), (7, 8));
        assert_eq!(g2.objects[0].next_ready_ms, 1000 + 3_600_000);
    }

    #[test]
    fn levels_use_original_steps_with_rollover() {
        let mut g = Game::new(&empty_village());
        g.level = 2;
        // Without a decoded table, XP accumulates but the level does not move.
        assert_eq!(g.add_xp(4038), 2);
        assert!(!g.set_level_steps(vec![]));
        assert!(!g.set_level_steps(vec![1, 0]));
        g.level = 1;
        g.xp = 0;
        assert!(g.set_level_steps(vec![1, 3, 5]));
        assert_eq!(g.add_xp(1), 2);
        assert_eq!(g.xp, 0);
        assert_eq!(g.add_xp(4), 3);
        assert_eq!(g.xp, 1);
        assert_eq!(g.add_xp(u64::MAX), 4);
        assert!(g.level == 4 && g.xp >= 5);
    }

    #[test]
    fn offline_cycle_pays_once_after_reload() {
        let cat = tiny_catalog();
        let mut g = Game::new(&empty_village());
        g.coins = 1000;
        g.buy_and_place(&cat, "ani_test", 0, 0).unwrap();
        let mut loaded = Game::from_save(&g.to_save(None));
        loaded.tick(9_000_000);
        loaded.schedule_production(&cat);
        assert_eq!(loaded.collect_all(&cat), 300);
        let mut again = Game::from_save(&loaded.to_save(None));
        again.tick(9_000_000);
        assert_eq!(again.collect_all(&cat), 0);
    }
}
