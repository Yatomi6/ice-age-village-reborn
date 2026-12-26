//! Shop, pricing, selling, inventory, decoration aura, and fun building rules.
//!
//! Every struct, field, and formula in this module is data-driven and traced to
//! read-only Ghidra decompilation of `lib/arm64-v8a/libiceage.so` (base
//! `0x100000`) and the shipped `21_000`/`21_001`/`21_002` tables.
//! See `research/33-boutique-inventaire.md` for full provenance and confidence.

use crate::tables::{vip_adjust_percent, ElementDef, Reader, ShopEntry};

/// Default expansion margin (in tiles) added to every side of a decoration's
/// footprint to form its bonus aura rectangle.
///
/// Provenance: `FUN_00499c54 @ 0x499c54` (`x - 3, y - 3, w + 6, h + 6`).
/// Confidence: **high**.
pub const DECO_AURA_MARGIN_TILES: i32 = 3;

/// Number of inventory units consumed when placing an animal (`type == 0`).
///
/// Provenance: `FUN_0069e680 @ 0x69e680`.
/// Confidence: **high**.
pub const ANIMAL_INVENTORY_CONSUME: u32 = 4;

/// `21_000` keys holding the animal family member discount percentages
/// for members 1, 2, and 3.
///
/// Provenance: `FUN_0049ab18 @ 0x49ab18` (`0x31e = 798`, `799`, `800`).
/// Confidence: **high**.
pub const FAMILY_DISCOUNT_KEYS: [u32; 3] = [798, 799, 800];

/// Extended `21_002` / `IceAgeMarketPrices` marker value (`FUN_006681ac`).
const EXTENDED_RECORD_MARKER: u32 = 1_000_000;

/// Currency slot selector stored at `ShopEntry::flags` (`+0x6c`).
///
/// Provenance: `FUN_004e2bd0 @ 0x4e2bd0` (buy animal family member) and
/// `FUN_004dcfd0 @ 0x4dcfd0` (place/buy building or decoration).
/// Confidence: **high**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopCurrency {
    /// Coins (`flags == 0`, wallet slot `0`).
    Coins,
    /// Acorns (`flags == 1`, wallet slot `1`).
    Acorns,
    /// Alternate/special price (`flags == 2`, routed to wallet slot `5` using
    /// `field_5c` when `tag == 2` in `FUN_004dcfd0`).
    SpecialSlot5,
    /// Wallet slot `3` (`flags == 3`, event currency).
    Slot3,
    /// Wallet slot `5` (`flags == 5`).
    Slot5,
    /// Unrecognized flag byte, preserved verbatim.
    Other(u8),
}

impl ShopCurrency {
    pub fn from_flag(flag: u8) -> Self {
        match flag {
            0 => Self::Coins,
            1 => Self::Acorns,
            2 => Self::SpecialSlot5,
            3 => Self::Slot3,
            5 => Self::Slot5,
            other => Self::Other(other),
        }
    }

    pub fn wallet_slot(self) -> u8 {
        match self {
            Self::Coins => 0,
            Self::Acorns => 1,
            Self::SpecialSlot5 | Self::Slot5 => 5,
            Self::Slot3 => 3,
            Self::Other(v) => v,
        }
    }
}

/// One record from `IceAgeMarketPrices` (extended `21_002` format,
/// `FUN_006681ac` with `param_3 = 0` or `tag == 1_000_000`) or from the
/// shipped `21_002.bin` (`param_3 = 1`).
///
/// Provenance: `FUN_006681ac @ 0x6681ac`, `FUN_006ae35c @ 0x6ae35c`,
/// `FUN_004b8598 @ 0x4b8598`.
/// Confidence: **high** (layout), **medium** (semantics of `flag_68`/`flag_69`/`flag_6b`
/// and `start_ts`/`end_ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopItemExtended {
    pub base: ShopEntry,
    /// Whether this record came from the extended layout (with timestamps).
    pub is_extended: bool,
    /// Raw `u8` at `+0x68` (set to `1` for base `21_002.bin` entries in `FUN_006ae35c`).
    pub flag_68: u8,
    /// Optional start timestamp (`+0x08`, `u64`, only in extended layout).
    pub start_ts: Option<u64>,
    /// Optional end timestamp (`+0x10`, `u64`, only in extended layout).
    pub end_ts: Option<u64>,
    /// Raw `u8` at `+0x69` (only in extended layout, default `0`).
    pub flag_69: u8,
    /// Visibility/enabled flag at `+0x6b` (initialized to `1` by `FUN_00667f20`).
    pub visible: bool,
}

impl ShopItemExtended {
    /// Currency descriptor decoded from `base.flags` (`+0x6c`).
    pub fn currency(&self) -> ShopCurrency {
        ShopCurrency::from_flag(self.base.flags)
    }

    /// Check whether this item is available at `now_unix` for `player_level`.
    ///
    /// - Requires `self.visible` (`+0x6b`).
    /// - If `start_ts` / `end_ts` are non-zero, requires `start_ts <= now_unix <= end_ts`.
    /// - `base.category` (`+0x64`) acts as minimum level when non-zero.
    ///
    /// Provenance: fields from `FUN_006681ac @ 0x6681ac` and `21_002.bin`
    /// distribution (`0..90`).
    /// Confidence: **medium** (UI lock check caller not decompiled).
    pub fn is_available(&self, now_unix: u64, player_level: u16) -> bool {
        if !self.visible {
            return false;
        }
        if let Some(start) = self.start_ts {
            if start != 0 && now_unix < start {
                return false;
            }
        }
        if let Some(end) = self.end_ts {
            if end != 0 && now_unix > end {
                return false;
            }
        }
        if self.base.category != 0 && player_level < self.base.category {
            return false;
        }
        true
    }
}

/// Parse a `21_002` or `IceAgeMarketPrices` buffer supporting both the short
/// shipped layout (`extended_mode = false`) and the extended LiveOps layout
/// (`extended_mode = true`, matching `FUN_006ae35c(mgr, stream, 0)`).
///
/// Individual records starting with `1_000_000` also select the extended layout,
/// matching `bVar2 = (tag != 1000000)` in `FUN_006681ac @ 0x6681ac`.
pub fn parse_market_prices(data: &[u8], extended_mode: bool) -> Option<Vec<ShopItemExtended>> {
    let mut r = Reader::new(data);
    let mut count = r.u32()?;
    if count == EXTENDED_RECORD_MARKER {
        count = r.u32()?;
    }
    let count = count as usize;
    if count == 0 || count > 10_000 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let mut tag = r.u32()?;
        let has_marker = tag == EXTENDED_RECORD_MARKER;
        if has_marker {
            tag = r.u32()?;
        }
        let read_extended = has_marker || extended_mode;
        let name = r.string()?;
        let price = r.u32()?;
        let flags = r.u8()?;
        let price2 = r.u32()?;
        let category = r.u16()?;
        let field_44 = r.u32()?;
        let id = r.u32()?;

        let (flag_68, start_ts, end_ts, flag_69, field_5c, visible) = if read_extended {
            let f68 = r.u8()?;
            let s_lo = r.u32()? as u64;
            let s_hi = r.u32()? as u64;
            let e_lo = r.u32()? as u64;
            let e_hi = r.u32()? as u64;
            let f69 = r.u8()?;
            let f5c = r.u32()?;
            let f6b = r.u8()?;
            (
                f68,
                Some(s_lo | (s_hi << 32)),
                Some(e_lo | (e_hi << 32)),
                f69,
                f5c,
                f6b != 0,
            )
        } else {
            let f5c = r.u32()?;
            // Base table loader (`FUN_006ae35c`, `param_3 = 1`) sets `+0x68 = 1`;
            // constructor (`FUN_00667f20`) initializes `+0x6b = 1`.
            (1, None, None, 0, f5c, true)
        };

        let field_48 = r.u32()?;
        let field_4c = r.u32()?;
        out.push(ShopItemExtended {
            base: ShopEntry {
                tag,
                name,
                price,
                flags,
                price2,
                category,
                field_44,
                id,
                field_5c,
                field_48,
                field_4c,
            },
            is_extended: read_extended,
            flag_68,
            start_ts,
            end_ts,
            flag_69,
            visible,
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}

/// Compute the effective shop price with the global sale percentage
/// (`shop_mgr + 0x108`, normally `100.0`).
///
/// Provenance: `FUN_00668864 @ 0x668864` with `DAT_01658630 = 100.0f`.
/// Confidence: **high**.
pub fn effective_shop_price(price: u32, price2: u32, sale_pct: f32) -> i64 {
    let scale = sale_pct / 100.0f32;
    if price < price2 {
        let scaled = (price2 as f32 * scale) as i64;
        if (price as i64) <= scaled {
            price as i64
        } else {
            scaled
        }
    } else {
        (price as f32 * scale) as i64
    }
}

/// Compute `(wallet_slot, cost)` charged when placing/buying an item.
///
/// Provenance: `FUN_004dcfd0 @ 0x4dcfd0`. When `entry.tag == 2` (`*piVar17 == 2`),
/// the game charges `entry.field_5c` (`+0x5c`) in wallet slot `5`. Otherwise it
/// charges `effective_shop_price(price, price2, sale_pct)` in the slot given
/// by `entry.flags` (`+0x6c`).
/// Confidence: **high**.
pub fn placement_cost(entry: &ShopEntry, sale_pct: f32) -> (u8, i64) {
    if entry.tag == 2 {
        (5, entry.field_5c as i64)
    } else {
        (
            entry.flags,
            effective_shop_price(entry.price, entry.price2, sale_pct),
        )
    }
}

/// Compute the price of an animal family member after table `21_000` scaling
/// (keys `798`/`799`/`800`) and VIP `AnimalFamilyMembersPrice_Discount`.
///
/// Provenance: `FUN_0049ab18 @ 0x49ab18` (`DAT_01658650 = 0.01f`) followed by
/// `FUN_0049ac34 @ 0x49ac34` (called from `FUN_004e2bd0 @ 0x4e2bd0`).
/// Confidence: **high**.
pub fn family_member_price(
    base_price: i64,
    member_index: i32,
    discounts_798_800: &[f32; 3],
    vip_discount_pct: i32,
) -> i64 {
    let pct = match member_index {
        1 => discounts_798_800[0],
        2 => discounts_798_800[1],
        3 => discounts_798_800[2],
        _ => 0.0,
    };
    let factor = pct * 0.01f32;
    let scaled = base_price - (factor * base_price as f32) as i64;
    vip_adjust_percent(scaled, vip_discount_pct)
}

/// Coin refund granted when selling a placed element.
///
/// Provenance: `FUN_006f1a90 @ 0x6f1a90` credits wallet slot `0` (COINS) with
/// `*(int *)(template + 0xf4)`, which is `ints[3]` in `21_001` (`FUN_006658e4`).
/// In the shipped table this equals 5% of buy price for 113/153 coin items,
/// 50 coins flat for animals, and 5 coins flat for acorn deco/fun items.
/// Confidence: **high**.
pub fn sell_refund_coins(element: &ElementDef) -> u32 {
    element.ints[3]
}

/// Whether an element type/subtype receives decoration aura bonuses.
///
/// Provenance: `FUN_00499c54 @ 0x499c54` (`type == 0 || type == 1 ||
/// (type == 3 && (subtype == 0 || subtype == 7 || subtype == 9))`).
/// Confidence: **high**.
pub fn receives_deco_bonus(element_type: u16, subtype: u16) -> bool {
    element_type < 2 || (element_type == 3 && matches!(subtype, 0 | 7 | 9))
}

/// Decoration bonus aura rectangle constructed by `FUN_008696e4 @ 0x8696e4`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecorationAura {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// Raw decoration bonus percentage (`21_001` `ints[7]`, offset `+0x104`).
    pub bonus_pct: i32,
}

impl DecorationAura {
    /// Build an aura expanded by `margin` tiles on every side
    /// (`FUN_00499c54`: `margin = DECO_AURA_MARGIN_TILES = 3`).
    pub fn from_decoration(x: i32, y: i32, width: i32, height: i32, bonus_pct: i32, margin: i32) -> Self {
        Self {
            x: x - margin,
            y: y - margin,
            width: width + margin * 2,
            height: height + margin * 2,
            bonus_pct,
        }
    }

    /// Strict AABB overlap check matching `FUN_008696fc @ 0x8696fc`.
    pub fn intersects(&self, tx: i32, ty: i32, tw: i32, th: i32) -> bool {
        self.x < tx + tw
            && tx < self.x + self.width
            && self.y < ty + th
            && ty < self.y + self.height
    }
}

/// Sum decoration bonus percentages overlapping a target footprint, applying
/// VIP `DecoBonus_Increase` (`FUN_0049a1fc`) to each aura and rounding with
/// `boost::math::iround` semantics (half away from zero).
///
/// Provenance: `FUN_00499c54 @ 0x499c54` + `FUN_0049a1fc @ 0x49a1fc`.
/// Confidence: **high**.
pub fn compute_deco_bonus_pct(
    target_x: i32,
    target_y: i32,
    target_w: i32,
    target_h: i32,
    auras: &[DecorationAura],
    vip_deco_increase_pct: i32,
) -> i32 {
    let mut total = 0.0f32;
    for aura in auras {
        if aura.bonus_pct != 0 && aura.intersects(target_x, target_y, target_w, target_h) {
            let base = aura.bonus_pct as f32;
            total += (base * vip_deco_increase_pct as f32) / 100.0f32 + base;
        }
    }
    if total >= 0.0 {
        (total + 0.5) as i32
    } else {
        (total - 0.5) as i32
    }
}

/// Whether an element type can be stored in `IceAgeInventory`.
///
/// Provenance: `FUN_0069dd68 @ 0x69dd68` (`if (3 < type) return;`).
/// Habitats (`type == 4`) are excluded.
/// Confidence: **high**.
pub fn is_inventory_eligible(element_type: u16) -> bool {
    element_type <= 3
}

/// Number of inventory units removed when placing an element.
///
/// Provenance: `FUN_0069e680 @ 0x69e680`. Animals (`type == 0`) consume 4 units
/// (or zero out if fewer than 4 remain); other types consume `requested`.
/// Confidence: **high**.
pub fn inventory_consume_amount(element_type: u16, requested: u32) -> u32 {
    if element_type == 0 {
        ANIMAL_INVENTORY_CONSUME
    } else {
        requested
    }
}

/// One `(name, count)` entry in an XTEA-decrypted `IceAgeInventory` stream.
///
/// Provenance: `FUN_00832e9c @ 0x832e9c`.
/// Confidence: **high**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryEntry {
    pub name: String,
    pub count: i32,
}

/// Parsed XTEA-decrypted `IceAgeInventory` save file.
///
/// Provenance: `FUN_00787c7c @ 0x787c7c` (reader) / `FUN_0069edb4 @ 0x69edb4` (writer).
/// Confidence: **high**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventorySave {
    pub version: u16,
    pub items: Vec<InventoryEntry>,
    pub metadata: Vec<(String, String)>,
}

/// Parse an XTEA-decrypted `IceAgeInventory` buffer.
pub fn parse_inventory_save(data: &[u8]) -> Option<InventorySave> {
    let (first, mut records) = data.split_first_chunk::<4>()?;
    let first = i32::from_le_bytes(*first);
    let (version, count) = if first < 0 {
        let version = u16::try_from(first.unsigned_abs()).ok()?;
        let (count, tail) = records.split_first_chunk::<4>()?;
        records = tail;
        (version, u32::from_le_bytes(*count) as usize)
    } else {
        (1u16, first as usize)
    };
    if count > 100_000 || count > records.len() / 6 {
        return None;
    }
    let mut items = Vec::new();
    for _ in 0..count {
        let name = crate::save::take_string(&mut records)?.to_owned();
        let (qty, tail) = records.split_first_chunk::<4>()?;
        items.push(InventoryEntry {
            name,
            count: i32::from_le_bytes(*qty),
        });
        records = tail;
    }
    let mut metadata = Vec::new();
    if version > 1 {
        let (count, mut pairs) = records.split_first_chunk::<4>()?;
        let kv_count = u32::from_le_bytes(*count) as usize;
        if kv_count > 100_000 || kv_count > pairs.len() / 4 {
            return None;
        }
        for _ in 0..kv_count {
            let k = crate::save::take_string(&mut pairs)?.to_owned();
            let v = crate::save::take_string(&mut pairs)?.to_owned();
            metadata.push((k, v));
        }
    }
    Some(InventorySave {
        version,
        items,
        metadata,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    fn make_element(type_: u16, subtype: u16, ints: [u32; 8]) -> ElementDef {
        ElementDef {
            name: String::from("test_elem"),
            type_,
            subtype,
            loc_key: String::new(),
            sprite_id: 0,
            anim: 0,
            v12c: 0,
            v12e: 0,
            v130: 0,
            v132: 0,
            v134: 0,
            v136: 0,
            a0: String::new(),
            ints,
            width: 3,
            height: 3,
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

    #[test]
    fn parses_short_and_extended_market_prices() {
        // Short layout (21_002.bin, extended_mode = false)
        let mut s = Vec::new();
        s.extend_from_slice(&1u32.to_le_bytes());
        s.extend_from_slice(&34u32.to_le_bytes()); // tag
        put_str(&mut s, "fun_test");
        s.extend_from_slice(&6000u32.to_le_bytes()); // price
        s.push(0); // flags = coins
        s.extend_from_slice(&6000u32.to_le_bytes()); // price2
        s.extend_from_slice(&4u16.to_le_bytes()); // category/unlock_level
        s.extend_from_slice(&0u32.to_le_bytes()); // f44
        s.extend_from_slice(&4536u32.to_le_bytes()); // id
        s.extend_from_slice(&0u32.to_le_bytes()); // f5c
        s.extend_from_slice(&0u32.to_le_bytes()); // f48
        s.extend_from_slice(&0u32.to_le_bytes()); // f4c
        s.extend_from_slice(&[0u8; 3]); // terminator padding

        let parsed = parse_market_prices(&s, false).unwrap();
        assert_eq!(parsed.len(), 1);
        assert!(!parsed[0].is_extended);
        assert_eq!(parsed[0].currency(), ShopCurrency::Coins);
        assert_eq!(parsed[0].flag_68, 1);
        assert!(parsed[0].visible);
        assert!(!parsed[0].is_available(1000, 3));
        assert!(parsed[0].is_available(1000, 4));

        // Extended layout (IceAgeMarketPrices, extended_mode = true)
        let mut e = Vec::new();
        e.extend_from_slice(&EXTENDED_RECORD_MARKER.to_le_bytes());
        e.extend_from_slice(&1u32.to_le_bytes()); // count
        e.extend_from_slice(&EXTENDED_RECORD_MARKER.to_le_bytes());
        e.extend_from_slice(&99u32.to_le_bytes()); // tag
        put_str(&mut e, "deco_event");
        e.extend_from_slice(&20u32.to_le_bytes()); // price
        e.push(1); // flags = acorns
        e.extend_from_slice(&0u32.to_le_bytes()); // price2
        e.extend_from_slice(&5u16.to_le_bytes()); // unlock_level
        e.extend_from_slice(&0u32.to_le_bytes()); // f44
        e.extend_from_slice(&75019u32.to_le_bytes()); // id
        e.push(0); // flag_68
        e.extend_from_slice(&100u64.to_le_bytes()); // start_ts
        e.extend_from_slice(&200u64.to_le_bytes()); // end_ts
        e.push(1); // flag_69
        e.extend_from_slice(&50u32.to_le_bytes()); // f5c
        e.push(1); // visible
        e.extend_from_slice(&2u32.to_le_bytes()); // f48
        e.extend_from_slice(&0u32.to_le_bytes()); // f4c

        let parsed_ext = parse_market_prices(&e, true).unwrap();
        assert_eq!(parsed_ext.len(), 1);
        let item = &parsed_ext[0];
        assert!(item.is_extended);
        assert_eq!(item.currency(), ShopCurrency::Acorns);
        assert_eq!((item.start_ts, item.end_ts), (Some(100), Some(200)));
        assert_eq!((item.flag_68, item.flag_69, item.base.field_5c), (0, 1, 50));
        assert!(!item.is_available(99, 10));
        assert!(item.is_available(150, 5));
        assert!(!item.is_available(201, 10));
    }

    #[test]
    fn currency_slots_and_placement_cost() {
        assert_eq!(ShopCurrency::from_flag(0).wallet_slot(), 0);
        assert_eq!(ShopCurrency::from_flag(1).wallet_slot(), 1);
        assert_eq!(ShopCurrency::from_flag(2).wallet_slot(), 5);
        assert_eq!(ShopCurrency::from_flag(3).wallet_slot(), 3);
        assert_eq!(ShopCurrency::from_flag(5).wallet_slot(), 5);

        let entry = ShopEntry {
            tag: 2,
            name: String::from("special"),
            price: 1000,
            flags: 0,
            price2: 0,
            category: 0,
            field_44: 0,
            id: 1,
            field_5c: 75,
            field_48: 0,
            field_4c: 0,
        };
        assert_eq!(placement_cost(&entry, 100.0), (5, 75));

        let mut regular = entry;
        regular.tag = 34;
        regular.price2 = 2000;
        // price < price2: min(price, price2 * sale_pct / 100)
        assert_eq!(effective_shop_price(1000, 2000, 100.0), 1000);
        assert_eq!(effective_shop_price(1000, 2000, 40.0), 800);
        assert_eq!(placement_cost(&regular, 50.0), (0, 1000));
    }

    #[test]
    fn family_scaling_and_sell_refund() {
        let discounts = [10.0, 20.0, 30.0];
        assert_eq!(family_member_price(1000, 0, &discounts, 0), 1000);
        // Matches game f32 truncation: (10.0f32 * 0.01f32) * 1000.0f32 = 99.99999 -> (int) 99.
        assert_eq!(family_member_price(1000, 1, &discounts, 0), 901);
        // 1000 - 199 = 801, then vip_adjust_percent(801, -15) = 801 - 120 = 681.
        assert_eq!(family_member_price(1000, 2, &discounts, -15), 681);
        // 30.0f32 * 0.01f32 * 1000.0f32 = 299.99997 -> (int) 299.
        assert_eq!(family_member_price(1000, 3, &discounts, 0), 701);
        assert_eq!(family_member_price(1000, 4, &discounts, 0), 1000);

        let elem = make_element(1, 0, [900_000, 0, 0, 300, 350, 0, 1, 0]);
        assert_eq!(sell_refund_coins(&elem), 300);
    }

    #[test]
    fn decoration_aura_overlap_and_vip_bonus() {
        assert!(receives_deco_bonus(0, 0));
        assert!(receives_deco_bonus(1, 0));
        assert!(receives_deco_bonus(3, 0));
        assert!(receives_deco_bonus(3, 7));
        assert!(receives_deco_bonus(3, 9));
        assert!(!receives_deco_bonus(2, 1));
        assert!(!receives_deco_bonus(3, 4));

        // 2x2 deco at (10, 10) -> aura covers [7..15, 7..15]
        let a1 = DecorationAura::from_decoration(10, 10, 2, 2, 15, DECO_AURA_MARGIN_TILES);
        assert!(a1.intersects(14, 14, 2, 2)); // overlaps [14, 15)
        assert!(!a1.intersects(15, 15, 2, 2)); // touching corner only, strict overlap is false

        // Two overlapping auras: 15% + 10% = 25%; with VIP +25%: 18.75 + 12.5 = 31.25 -> 31
        let a2 = DecorationAura::from_decoration(11, 11, 1, 1, 10, DECO_AURA_MARGIN_TILES);
        assert_eq!(compute_deco_bonus_pct(10, 10, 2, 2, &[a1, a2], 0), 25);
        assert_eq!(compute_deco_bonus_pct(10, 10, 2, 2, &[a1, a2], 25), 31);
    }

    #[test]
    fn inventory_eligibility_and_save_parsing() {
        assert!(is_inventory_eligible(0));
        assert!(is_inventory_eligible(3));
        assert!(!is_inventory_eligible(4)); // habitats excluded
        assert_eq!(inventory_consume_amount(0, 1), 4);
        assert_eq!(inventory_consume_amount(2, 1), 1);

        // Version 2 inventory save: negative header version, 2 items, 1 metadata pair
        let mut d = Vec::new();
        d.extend_from_slice(&(-2i32).to_le_bytes());
        d.extend_from_slice(&2u32.to_le_bytes());
        put_str(&mut d, "deco_tree");
        d.extend_from_slice(&3i32.to_le_bytes());
        put_str(&mut d, "ani_dodo");
        d.extend_from_slice(&4i32.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "key_a");
        put_str(&mut d, "val_a");

        let inv = parse_inventory_save(&d).unwrap();
        assert_eq!(inv.version, 2);
        assert_eq!(inv.items.len(), 2);
        assert_eq!(inv.items[0].name, "deco_tree");
        assert_eq!(inv.items[0].count, 3);
        assert_eq!(inv.metadata, vec![("key_a".to_string(), "val_a".to_string())]);

        // Truncated input is rejected.
        assert!(parse_inventory_save(&d[..8]).is_none());
    }
}
