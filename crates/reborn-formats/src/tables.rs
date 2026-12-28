//! Binary data tables (`21_0xx.bin`, XTEA-decrypted by `reborn-import`).
//!
//! Common format: all integers/floats are little-endian; strings are
//! `u16 length + ascii bytes`; files begin with a `u32` record count and end
//! with a 3-byte zero terminator. Each file has its own fixed record schema
//! (documented per parser below).

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    pub fn pos(&self) -> usize {
        self.pos
    }
    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }
    pub fn u8(&mut self) -> Option<u8> {
        let v = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(v)
    }
    pub fn u16(&mut self) -> Option<u16> {
        let b = self.data.get(self.pos..self.pos + 2)?;
        self.pos += 2;
        Some(u16::from_le_bytes([b[0], b[1]]))
    }
    pub fn u32(&mut self) -> Option<u32> {
        let b = self.data.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    pub fn f32(&mut self) -> Option<f32> {
        self.u32().map(f32::from_bits)
    }
    pub fn string(&mut self) -> Option<String> {
        let len = self.u16()? as usize;
        let b = self.data.get(self.pos..self.pos + len)?;
        self.pos += len;
        Some(String::from_utf8_lossy(b).into_owned())
    }
    pub fn utf8_string(&mut self) -> Option<String> {
        let len = self.u16()? as usize;
        let b = self.data.get(self.pos..self.pos + len)?;
        let value = std::str::from_utf8(b).ok()?.to_owned();
        self.pos += len;
        Some(value)
    }
    pub fn tag4(&mut self) -> Option<[u8; 4]> {
        let b = self.data.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some([b[0], b[1], b[2], b[3]])
    }
}

/// `21_014` — seasonal/event definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDef {
    pub name: String,
    pub a: u32,
    pub b: u16,
    pub c: u32,
}

pub fn parse_events(data: &[u8]) -> Option<Vec<EventDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(EventDef {
            name: r.string()?,
            a: r.u32()?,
            b: r.u16()?,
            c: r.u32()?,
        });
    }
    Some(out)
}

/// `21_019` — resource/currency identifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrencyDef {
    pub name: String,
    pub id: u16,
    pub kind: u16,
}

pub fn parse_currencies(data: &[u8]) -> Option<Vec<CurrencyDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(CurrencyDef {
            name: r.string()?,
            id: r.u16()?,
            kind: r.u16()?,
        });
    }
    Some(out)
}

/// `21_009` — element groups (animals by category, plus resource pseudo-entries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupDef {
    pub index: u32,
    pub name: String,
    pub v1: u32,
    /// 4-byte tag (`mele` = element, `roca` = acorn, `nioc` = coin).
    pub tag: [u8; 4],
    pub z: u32,
    pub vals: [u32; 4],
}

pub fn parse_groups(data: &[u8]) -> Option<Vec<GroupDef>> {
    let mut r = Reader::new(data);
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let index = r.u32()?;
        let name = r.string()?;
        let v1 = r.u32()?;
        let tag = r.tag4()?;
        let z = r.u32()?;
        let vals = [r.u32()?, r.u32()?, r.u32()?, r.u32()?];
        out.push(GroupDef {
            index,
            name,
            v1,
            tag,
            z,
            vals,
        });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_currency_records() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&6u16.to_le_bytes());
        d.extend_from_slice(b"ACORNS");
        d.extend_from_slice(&701u16.to_le_bytes());
        d.extend_from_slice(&14u16.to_le_bytes());
        let c = parse_currencies(&d).unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].name, "ACORNS");
        assert_eq!((c[0].id, c[0].kind), (701, 14));
    }
}

/// One element template from `21_001` (see `research/10-ghidra-element-tables.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementDef {
    pub name: String,
    pub type_: u16,
    pub subtype: u16,
    pub loc_key: String,
    /// Sprite image id (`+0x5e`), resolved as archive `46 + 2*(id/100)`,
    /// blob `id % 100`, animation at `anim`.
    pub sprite_id: u16,
    pub anim: u16,
    pub v12c: u16,
    pub v12e: u16,
    pub v130: u16,
    pub v132: u16,
    pub v134: u16,
    pub v136: u16,
    pub a0: String,
    pub ints: [u32; 8],
    pub width: u16,
    pub height: u16,
    pub v144: u8,
    pub v110: u32,
    pub flags_a: [u32; 4],
    pub b64: u32,
    pub list_a: Vec<u16>,
    pub flag142: u32,
    pub list_strings: Vec<String>,
    pub v108: u32,
    pub v10c: u32,
    pub b60: u32,
    pub holiday: String,
    pub v138: u16,
    pub flag143: u32,
    pub v114: u32,
    pub v118: u32,
    pub extra: [u32; 2],
    pub v128: u32,
}

/// Resolve a sprite image id to `(archive, blob, anim)` naming from the asset
/// packages, e.g. `1001` -> `("66_001.bin", 44)` with the anim index given
/// separately by the template.
pub fn sprite_archive(sprite_id: u16) -> Option<String> {
    let bucket = sprite_id / 100;
    if bucket > 12 {
        return None;
    }
    let archive = 46 + 2 * bucket;
    let slot = sprite_id % 100;
    Some(format!("{archive}_{slot:03}.bin"))
}

/// Stable identity of one `21_001` record, independent of translated labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementIdentity {
    /// Logical element name (`21_001`), the join key with `21_002` entries.
    pub key: String,
    /// Record position in the table (keeps two records distinguishable even
    /// when their logical names or translated `loc_key` collide).
    pub record_index: usize,
    /// `(sprite_id, anim)` variant carried by the template.
    pub variant: (u16, u16),
}

/// Build one stable identity per parsed element record. Never derives identity
/// from `loc_key` (a translated label key can be shared by several species).
pub fn element_identities(elements: &[ElementDef]) -> Vec<ElementIdentity> {
    elements
        .iter()
        .enumerate()
        .map(|(record_index, e)| ElementIdentity {
            key: e.name.clone(),
            record_index,
            variant: (e.sprite_id, e.anim),
        })
        .collect()
}

/// Link from one `21_002` shop card to its `21_001` element, preserving the
/// card even when no element exists. The join key is the logical element name
/// carried by both tables; `ShopEntry::id` is not reliable (duplicates and
/// gaps in the shipped table) and `loc_key` is a translated label key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementCardLink<'a> {
    pub shop_index: usize,
    pub key: &'a str,
    pub element_index: Option<usize>,
    pub element: Option<&'a ElementDef>,
    pub shop: &'a ShopEntry,
}

/// Join every shop entry to the first element with the same logical name.
/// Output order follows the shop table and never filters out unresolved cards.
pub fn link_shop_cards<'a>(
    elements: &'a [ElementDef],
    shops: &'a [ShopEntry],
) -> Vec<ElementCardLink<'a>> {
    shops
        .iter()
        .enumerate()
        .map(|(shop_index, shop)| {
            let matched = elements
                .iter()
                .enumerate()
                .find(|(_, element)| element.name == shop.name);
            ElementCardLink {
                shop_index,
                key: &shop.name,
                element_index: matched.map(|(index, _)| index),
                element: matched.map(|(_, element)| element),
                shop,
            }
        })
        .collect()
}

/// Resolve an animal level tier by its numeric inclusive bounds only. The
/// tier's translated `name` (e.g. an `ANIMAL_LEVEL_Tier_Name*` label) is never
/// used to infer a species or a level. Malformed ranges (`min > max`) and
/// absent levels return `None`.
pub fn animal_tier_for_level(
    tiers: &[crate::animal_levels::AnimalTierDef],
    level: u32,
) -> Option<&crate::animal_levels::AnimalTierDef> {
    tiers.iter().find(|tier| {
        tier.level_min <= tier.level_max && level >= tier.level_min && level <= tier.level_max
    })
}

/// `21_001` — element templates (768 records).
pub fn parse_elements(data: &[u8]) -> Option<Vec<ElementDef>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let name = r.string()?;
        let type_ = r.u16()?;
        let subtype = r.u16()?;
        let loc_key = r.string()?;
        let sprite_id = r.u16()?;
        let anim = r.u16()?;
        let v12c = r.u16()?;
        let v12e = r.u16()?;
        let v130 = r.u16()?;
        let v132 = r.u16()?;
        let v134 = r.u16()?;
        let v136 = r.u16()?;
        let a0 = r.string()?;
        let mut ints = [0u32; 8];
        for v in ints.iter_mut() {
            *v = r.u32()?;
        }
        let width = r.u16()?;
        let height = r.u16()?;
        let v144 = r.u8()?;
        let v110 = r.u32()?;
        let mut flags_a = [0u32; 4];
        for v in flags_a.iter_mut() {
            *v = r.u32()?;
        }
        let b64 = r.u32()?;
        let n = r.u16()? as usize;
        let mut list_a = Vec::with_capacity(n);
        for _ in 0..n {
            list_a.push(r.u16()?);
        }
        let flag142 = r.u32()?;
        let ns = r.u32()? as usize;
        let mut list_strings = Vec::with_capacity(ns);
        for _ in 0..ns {
            list_strings.push(r.string()?);
        }
        let v108 = r.u32()?;
        let v10c = r.u32()?;
        let b60 = r.u32()?;
        let holiday = r.string()?;
        let v138 = r.u16()?;
        let flag143 = r.u32()?;
        let v114 = r.u32()?;
        let v118 = r.u32()?;
        let extra = [r.u32()?, r.u32()?];
        let v128 = r.u32()?;
        out.push(ElementDef {
            name,
            type_,
            subtype,
            loc_key,
            sprite_id,
            anim,
            v12c,
            v12e,
            v130,
            v132,
            v134,
            v136,
            a0,
            ints,
            width,
            height,
            v144,
            v110,
            flags_a,
            b64,
            list_a,
            flag142,
            list_strings,
            v108,
            v10c,
            b60,
            holiday,
            v138,
            flag143,
            v114,
            v118,
            extra,
            v128,
        });
    }
    if r.remaining() > 4 {
        return None;
    }
    Some(out)
}

/// One record of `21_002` — shop/economy metadata for an element.
///
/// Exact layout from the game's record parser `FUN_006681ac` (read-only Ghidra
/// decompilation, 26 Dec 2026), confirmed on all 621 records + terminator:
/// `u32 tag (+0x30), str name (+0x18), u32 price (+0x34), u8 flags (+0x6c),
///  u32 price2 (+0x38), u16 category (+0x64), u32 f44 (+0x44), u32 id (+0x40),
///  u32 f5c (+0x5c), u32 f48 (+0x48), u32 f4c (+0x4c)`.
/// The game computes the effective price at `+0x50 = price2 if price2 != 0
/// else price`. Only `+0x34`/`+0x38` are converted through the wallet
/// obfuscation (`FUN_0080951c`) when loaded (`FUN_006ae35c`).
///
/// Note: the older `prices::parse_prices` parser is shifted by one `u32` per
/// record (its `max` is the next record's `tag`); this parser is canonical.
/// Records tagged `1_000_000` use the extended layout (not present in the
/// shipped table) and are rejected here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopEntry {
    /// Leading `u32` (`+0x30`), role not confirmed (low confidence).
    pub tag: u32,
    pub name: String,
    /// Primary price (`+0x34`).
    pub price: u32,
    /// Flags (`+0x6c`): 0 = coins price, 1 = alternates, 3 = event items.
    pub flags: u8,
    /// Secondary price (`+0x38`); `0` means "use `price`".
    pub price2: u32,
    /// Shop category (`+0x64`, u16).
    pub category: u16,
    /// Raw `u32` at `+0x44`.
    pub field_44: u32,
    /// Internal element id (`+0x40`).
    pub id: u32,
    /// Raw `u32` at `+0x5c` (fallback price in the habitat customization UI).
    pub field_5c: u32,
    /// Raw `u32` at `+0x48`.
    pub field_48: u32,
    /// Raw `u32` at `+0x4c`.
    pub field_4c: u32,
}

impl ShopEntry {
    /// Effective price chosen by the game (`+0x50`): `price2` if non-zero,
    /// otherwise `price`.
    pub fn effective_price(&self) -> u32 {
        if self.price2 != 0 {
            self.price2
        } else {
            self.price
        }
    }
}

/// Parse `21_002` (621 shop entries).
///
/// Shipped records use the short (file) layout; a leading `tag` of
/// `1_000_000` selects an extended layout with timestamps that is not present
/// in the shipped table and is rejected.
pub fn parse_shop_entries(data: &[u8]) -> Option<Vec<ShopEntry>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    if count == 0 || count > 10_000 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let tag = r.u32()?;
        if tag == 1_000_000 {
            return None;
        }
        let name = r.string()?;
        let price = r.u32()?;
        let flags = r.u8()?;
        let price2 = r.u32()?;
        let category = r.u16()?;
        let field_44 = r.u32()?;
        let id = r.u32()?;
        let field_5c = r.u32()?;
        let field_48 = r.u32()?;
        let field_4c = r.u32()?;
        out.push(ShopEntry {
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
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}

/// One record of `21_000`: an indexed `f32` value.
///
/// Layout from `FUN_0067cf20`/`FUN_0067ce68` (loader `FUN_004a5bb0` →
/// `FUN_0067cfb0`): `u32 count`, then `count × (u32 index, f32 value)`.
/// The table has 1 106 entries; its role is not yet confirmed
/// (indexed thresholds: `(2, 10)`, `(3, 10000)`, …; confidence low).
#[derive(Debug, Clone, PartialEq)]
pub struct IndexedFloat {
    pub index: u32,
    pub value: f32,
}

/// Parse `21_000` (indexed float values).
pub fn parse_indexed_floats(data: &[u8]) -> Option<Vec<IndexedFloat>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    if count == 0 || count > 100_000 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(IndexedFloat {
            index: r.u32()?,
            value: r.f32()?,
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}

/// One record of `21_029` (25 entries: `index, resource_id, level, resource_id,
/// level, amount`).
///
/// Layout from `FUN_0082e520` (loader `FUN_007fa11c`, index 0x1d): six `u32`.
/// In the shipped table the fields are `(0..24, 903, 0..24, 903, 0..24, amount)`
/// with amounts `0, 1, 4, 8, 16, 25, 50, 75, …`. Role of `903` and the amount
/// column not confirmed in game (low confidence).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelProgressDef {
    pub index: u32,
    pub resource_id: u32,
    pub level: u32,
    pub resource_id_2: u32,
    pub level_2: u32,
    pub amount: u32,
}

/// Parse `21_029` (level-indexed progression amounts).
pub fn parse_level_progress(data: &[u8]) -> Option<Vec<LevelProgressDef>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    if count == 0 || count > 10_000 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(LevelProgressDef {
            index: r.u32()?,
            resource_id: r.u32()?,
            level: r.u32()?,
            resource_id_2: r.u32()?,
            level_2: r.u32()?,
            amount: r.u32()?,
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(out)
}

/// `21_015` — global economy/frenzy parameters (one header, a threshold→value
/// list and three bracket records with outcome sequences).
///
/// Layout from `FUN_00727168` (loader), `FUN_008734e8` (bracket) and
/// `FUN_00727c9c` (outcome). Parsed exactly on the shipped 4 352-byte file
/// (0 bytes remaining). Semantics of the floats/ints are not confirmed in game
/// (confidence low; structure confidence high).
#[derive(Debug, Clone, PartialEq)]
pub struct FrenzyBracket {
    /// 14 raw bracket fields in file order (floats kept bit-exact).
    pub f_a: f32,
    pub f_b: f32,
    pub u_a: u32,
    pub u_b: u32,
    pub f_c: f32,
    pub f_d: f32,
    pub f_e: f32,
    pub f_f: f32,
    pub f_g: f32,
    pub f_h: f32,
    pub f_i: f32,
    pub f_j: f32,
    pub f_k: f32,
    pub u_c: u32,
    pub outcomes: Vec<FrenzyOutcome>,
}

/// One outcome of a bracket: two floats, two `u32`, then `n` indexed labels.
#[derive(Debug, Clone, PartialEq)]
pub struct FrenzyOutcome {
    pub f_a: f32,
    pub f_b: f32,
    pub u_a: u32,
    pub u_b: u32,
    pub labels: Vec<(u32, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrenzyConfig {
    pub head_f_a: f32,
    pub head_u_b: u32,
    pub head_f_c: f32,
    pub head_f_d: f32,
    pub head_f_e: f32,
    pub head_u_f: u32,
    pub head_f_g: f32,
    pub head_f_h: f32,
    pub head_f_i: f32,
    pub head_u_j: u32,
    pub head_u_k: u32,
    pub head_u_l: u32,
    /// `(u32, f32)` pairs (shipped: `(100, 85.0), (200, 0.0), (300, 15.0)`).
    pub pairs: Vec<(u32, f32)>,
    pub brackets: Vec<FrenzyBracket>,
}

/// Parse `21_015`.
pub fn parse_frenzy_config(data: &[u8]) -> Option<FrenzyConfig> {
    let mut r = Reader::new(data);
    let head_f_a = r.f32()?;
    let head_u_b = r.u32()?;
    let head_f_c = r.f32()?;
    let head_f_d = r.f32()?;
    let head_f_e = r.f32()?;
    let head_u_f = r.u32()?;
    let head_f_g = r.f32()?;
    let head_f_h = r.f32()?;
    let head_f_i = r.f32()?;
    let head_u_j = r.u32()?;
    let head_u_k = r.u32()?;
    let head_u_l = r.u32()?;
    let npairs = r.u32()? as usize;
    if npairs > 10_000 {
        return None;
    }
    let mut pairs = Vec::with_capacity(npairs);
    for _ in 0..npairs {
        pairs.push((r.u32()?, r.f32()?));
    }
    let nbrackets = r.u32()? as usize;
    if nbrackets > 1_000 {
        return None;
    }
    let mut brackets = Vec::with_capacity(nbrackets);
    for _ in 0..nbrackets {
        let f_a = r.f32()?;
        let f_b = r.f32()?;
        let u_a = r.u32()?;
        let u_b = r.u32()?;
        let f_c = r.f32()?;
        let f_d = r.f32()?;
        let f_e = r.f32()?;
        let f_f = r.f32()?;
        let f_g = r.f32()?;
        let f_h = r.f32()?;
        let f_i = r.f32()?;
        let f_j = r.f32()?;
        let f_k = r.f32()?;
        let u_c = r.u32()?;
        let nout = r.u32()? as usize;
        if nout > 10_000 {
            return None;
        }
        let mut outcomes = Vec::with_capacity(nout);
        for _ in 0..nout {
            let oa = r.f32()?;
            let ob = r.f32()?;
            let ou_a = r.u32()?;
            let nlabels = r.u32()? as usize;
            if nlabels > 1_000 {
                return None;
            }
            let mut labels = Vec::with_capacity(nlabels);
            for _ in 0..nlabels {
                labels.push((r.u32()?, r.string()?));
            }
            outcomes.push(FrenzyOutcome {
                f_a: oa,
                f_b: ob,
                u_a: ou_a,
                u_b: nlabels as u32,
                labels,
            });
        }
        brackets.push(FrenzyBracket {
            f_a,
            f_b,
            u_a,
            u_b,
            f_c,
            f_d,
            f_e,
            f_f,
            f_g,
            f_h,
            f_i,
            f_j,
            f_k,
            u_c,
            outcomes,
        });
    }
    if r.remaining() > 8 {
        return None;
    }
    Some(FrenzyConfig {
        head_f_a,
        head_u_b,
        head_f_c,
        head_f_d,
        head_f_e,
        head_u_f,
        head_f_g,
        head_f_h,
        head_f_i,
        head_u_j,
        head_u_k,
        head_u_l,
        pairs,
        brackets,
    })
}

/// Apply a VIP percentage modifier as the game does.
///
/// All `21_023` discount/increase modifier routines (`FUN_0049a1fc`,
/// `FUN_0049ac34`, `FUN_0049ace0`, `FUN_0049ad8c`, `FUN_0049ae38`,
/// `FUN_0049aee4`, `FUN_0049af88`, `FUN_0049b034`, `FUN_0049b184`,
/// `FUN_0049b230`) compute `base + (int)((float(base) * float(pct)) / 100.0f)`
/// (with `DAT_01658630 = 100.0f`). Negative `pct` is a discount/reduction.
/// The float product is truncated toward zero (C `(int)` cast).
pub fn vip_adjust_percent(base: i64, pct: i32) -> i64 {
    let delta = (base as f32 * pct as f32) / 100.0f32;
    base + delta as i64
}

/// `21_011` — player level XP thresholds (25 records: `level`, `xp_to_next`).
///
/// Confirmed by Ghidra: the level-up routine (`FUN_0071590c`) subtracts the
/// threshold of the current level (`FUN_007156e8` reads record `[level]`,
/// where the first field is a sanity `level + 1`) and increments the level.
/// Record 0 (`level 1, 0`) is unused; records 1..24 hold the XP needed to go
/// from level `L` to `L + 1` (max level 25).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelStep {
    pub level: u32,
    pub xp_to_next: u32,
}

pub fn parse_levels(data: &[u8]) -> Option<Vec<LevelStep>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    if count == 0 || count > 1000 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let level = r.u32()?;
        let xp_to_next = r.u32()?;
        // The first field is a sequential sanity check (1, 2, 3, …).
        if level != i as u32 + 1 {
            return None;
        }
        out.push(LevelStep { level, xp_to_next });
    }
    Some(out)
}

/// Convert the `21_011` record list to per-level XP steps, indexed from
/// level 1 (`steps[0]` = XP needed from level 1 to 2, …).
pub fn level_steps(entries: &[LevelStep]) -> Option<Vec<u64>> {
    if entries.len() < 2 || entries[0].level != 1 {
        return None;
    }
    Some(entries[1..].iter().map(|e| e.xp_to_next as u64).collect())
}

#[cfg(test)]
mod level_tests {
    use super::*;

    #[test]
    fn parses_level_thresholds() {
        let mut d = Vec::new();
        d.extend_from_slice(&3u32.to_le_bytes());
        for (lvl, xp) in [(1u32, 0u32), (2, 1), (3, 3)] {
            d.extend_from_slice(&lvl.to_le_bytes());
            d.extend_from_slice(&xp.to_le_bytes());
        }
        let entries = parse_levels(&d).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(
            entries[2],
            LevelStep {
                level: 3,
                xp_to_next: 3
            }
        );
        assert_eq!(level_steps(&entries).unwrap(), vec![1, 3]);
        // Out-of-order level column is rejected.
        let mut bad = d.clone();
        bad[4] = 9;
        assert!(parse_levels(&bad).is_none());
    }
}

#[cfg(test)]
mod economy_tests {
    use super::*;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn parses_shop_entry_and_effective_price() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        // tag, name, price, flags, price2, category, f44, id, f5c, f48, f4c
        d.extend_from_slice(&170u32.to_le_bytes());
        put_str(&mut d, "ani_aardvark2");
        d.extend_from_slice(&30u32.to_le_bytes());
        d.push(1);
        d.extend_from_slice(&30u32.to_le_bytes());
        d.extend_from_slice(&17u16.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&4308u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&2u32.to_le_bytes());
        d.extend_from_slice(&[0u8; 4]); // terminator padding
        let v = parse_shop_entries(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].name, "ani_aardvark2");
        assert_eq!((v[0].price, v[0].flags, v[0].price2), (30, 1, 30));
        assert_eq!((v[0].category, v[0].id), (17, 4308));
        assert_eq!(v[0].field_48, 1);
        assert_eq!(v[0].field_4c, 2);
        assert_eq!(v[0].effective_price(), 30);
        // price2 == 0 falls back to price.
        let mut odd = v[0].clone();
        odd.price2 = 0;
        assert_eq!(odd.effective_price(), 30);
        odd.price = 1000;
        assert_eq!(odd.effective_price(), 1000);
    }

    #[test]
    fn rejects_shop_extended_and_truncated() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&1_000_000u32.to_le_bytes());
        assert!(parse_shop_entries(&d).is_none());
        // Truncated record.
        let mut t = Vec::new();
        t.extend_from_slice(&1u32.to_le_bytes());
        t.extend_from_slice(&7u32.to_le_bytes());
        put_str(&mut t, "ani_x");
        assert!(parse_shop_entries(&t).is_none());
    }

    #[test]
    fn parses_indexed_floats() {
        let mut d = Vec::new();
        d.extend_from_slice(&2u32.to_le_bytes());
        d.extend_from_slice(&2u32.to_le_bytes());
        d.extend_from_slice(&10.0f32.to_le_bytes());
        d.extend_from_slice(&3u32.to_le_bytes());
        d.extend_from_slice(&10000.0f32.to_le_bytes());
        d.extend_from_slice(&[0u8; 3]);
        let v = parse_indexed_floats(&d).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(
            v[0],
            IndexedFloat {
                index: 2,
                value: 10.0
            }
        );
        assert_eq!(v[1].value, 10000.0);
        assert!(parse_indexed_floats(&d[..d.len() - 6]).is_none());
    }

    #[test]
    fn parses_level_progress() {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&4u32.to_le_bytes());
        d.extend_from_slice(&903u32.to_le_bytes());
        d.extend_from_slice(&4u32.to_le_bytes());
        d.extend_from_slice(&903u32.to_le_bytes());
        d.extend_from_slice(&4u32.to_le_bytes());
        d.extend_from_slice(&16u32.to_le_bytes());
        d.extend_from_slice(&[0u8; 4]);
        let v = parse_level_progress(&d).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].index, 4);
        assert_eq!(v[0].resource_id, 903);
        assert_eq!(v[0].amount, 16);
    }

    #[test]
    fn parses_frenzy_config_with_outcomes() {
        let mut d = Vec::new();
        // head: f32, u32, f32, f32, f32, u32, f32, f32, f32, u32, u32, u32, count
        d.extend_from_slice(&30.0f32.to_bits().to_le_bytes());
        d.extend_from_slice(&5u32.to_le_bytes());
        for v in [375.0f32, 900.0, 4.0] {
            d.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        d.extend_from_slice(&1u32.to_le_bytes()); // head_u_f
        for v in [5.0f32, 3.0, 3.0] {
            d.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        for u in [1u32, 3, 3, 1] {
            d.extend_from_slice(&u.to_le_bytes()); // last is pair count
        }
        d.extend_from_slice(&100u32.to_le_bytes());
        d.extend_from_slice(&85.0f32.to_le_bytes());
        // one bracket
        d.extend_from_slice(&1u32.to_le_bytes());
        for v in [10.0f32, 1.0] {
            d.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        d.extend_from_slice(&3u32.to_le_bytes());
        d.extend_from_slice(&5u32.to_le_bytes());
        for v in [200.0f32, 350.0, 5.0, 0.0, 0.0, 0.1, 0.1, 650.0, 1.0] {
            d.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        d.extend_from_slice(&0u32.to_le_bytes()); // u_c
        d.extend_from_slice(&1u32.to_le_bytes()); // outcome count
                                                  // outcome: f32, f32, u32, nlabels, labels
        d.extend_from_slice(&0.0f32.to_le_bytes());
        d.extend_from_slice(&10.0f32.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&2u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        put_str(&mut d, "bf");
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "c");
        let cfg = parse_frenzy_config(&d).unwrap();
        assert_eq!(cfg.head_f_a, 30.0);
        assert_eq!(cfg.pairs, vec![(100, 85.0)]);
        assert_eq!(cfg.brackets.len(), 1);
        let b = &cfg.brackets[0];
        assert_eq!((b.u_a, b.u_b), (3, 5));
        assert_eq!(b.outcomes.len(), 1);
        let o = &b.outcomes[0];
        assert_eq!((o.f_b, o.u_a, o.u_b), (10.0, 1, 2));
        assert_eq!(o.labels[0], (0, "bf".to_string()));
        assert_eq!(o.labels[1], (1, "c".to_string()));
    }

    #[test]
    fn vip_percent_matches_game_truncation() {
        // Discounts: -30% on 10000 -> 7000; -50% on 21 -> 11 (trunc).
        assert_eq!(vip_adjust_percent(10000, -30), 7000);
        assert_eq!(vip_adjust_percent(21, -50), 11);
        // Boosts: +25% on 200 -> 250.
        assert_eq!(vip_adjust_percent(200, 25), 250);
        assert_eq!(vip_adjust_percent(500, 0), 500);
    }
}


#[cfg(test)]
mod identity_tests {
    use super::*;
    use crate::animal_levels::AnimalTierDef;

    fn element(name: &str, loc_key: &str, sprite_id: u16, anim: u16) -> ElementDef {
        ElementDef {
            name: name.into(),
            type_: 0,
            subtype: 0,
            loc_key: loc_key.into(),
            sprite_id,
            anim,
            v12c: 0,
            v12e: 0,
            v130: 0,
            v132: 0,
            v134: 0,
            v136: 0,
            a0: String::new(),
            ints: [0; 8],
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

    fn shop(name: &str, id: u32) -> ShopEntry {
        ShopEntry {
            tag: 0,
            name: name.into(),
            price: 10,
            flags: 0,
            price2: 0,
            category: 0,
            field_44: 0,
            id,
            field_5c: 0,
            field_48: 0,
            field_4c: 0,
        }
    }

    fn tier(id: u32, name: &str, min: u32, max: u32) -> AnimalTierDef {
        AnimalTierDef {
            id,
            name: name.into(),
            level_min: min,
            level_max: max,
            next_min: 0,
            next_max: 0,
            ids_a: Vec::new(),
            ids_b: Vec::new(),
            ids_c: Vec::new(),
            pair_a: [0; 2],
            pair_b: [0; 2],
            floats: [0.0; 3],
            tail: [0; 6],
        }
    }

    #[test]
    fn homonyms_baby_and_adult_keep_one_stable_identity_per_record() {
        // Same translated label for three different records (homonym risk),
        // same shop id for two cards (id collision risk).
        let elements = vec![
            element("ani_a", "Label_Same", 1001, 2),
            element("ani_b", "Label_Same", 1002, 5),
            element("ani_a_baby", "Label_Same", 1001, 2),
        ];
        let shops = vec![
            shop("ani_a", 900),
            shop("ani_b", 900),
            shop("ani_a_baby", 1),
            shop("ani_missing", 2),
        ];
        let identities = element_identities(&elements);
        assert_eq!(identities.len(), 3);
        assert_eq!(
            identities
                .iter()
                .map(|i| (i.key.as_str(), i.record_index, i.variant))
                .collect::<Vec<_>>(),
            vec![
                ("ani_a", 0, (1001, 2)),
                ("ani_b", 1, (1002, 5)),
                ("ani_a_baby", 2, (1001, 2)),
            ]
        );
        let links = link_shop_cards(&elements, &shops);
        assert_eq!(links.len(), 4);
        assert_eq!(
            links
                .iter()
                .map(|l| (l.shop_index, l.key, l.element_index, l.shop.id))
                .collect::<Vec<_>>(),
            vec![
                (0, "ani_a", Some(0), 900),
                (1, "ani_b", Some(1), 900),
                (2, "ani_a_baby", Some(2), 1),
                (3, "ani_missing", None, 2),
            ]
        );
        assert_eq!(links[0].element.unwrap().sprite_id, 1001);
        assert_eq!(links[1].element.unwrap().sprite_id, 1002);
        assert_eq!(links[2].element.unwrap().sprite_id, 1001);
        assert!(links[3].element.is_none());
    }

    #[test]
    fn animal_tiers_resolve_by_level_and_missing_level_is_none() {
        let tiers = vec![
            tier(1, "ANIMAL_LEVEL_Tier_Name1", 1, 10),
            tier(2, "ANIMAL_LEVEL_Tier_Name1", 21, 30),
            tier(9, "Malformed", 40, 35),
        ];
        assert_eq!(animal_tier_for_level(&tiers, 1).map(|t| t.id), Some(1));
        assert_eq!(animal_tier_for_level(&tiers, 10).map(|t| t.id), Some(1));
        assert_eq!(animal_tier_for_level(&tiers, 15).map(|t| t.id), None);
        assert_eq!(animal_tier_for_level(&tiers, 21).map(|t| t.id), Some(2));
        assert_eq!(animal_tier_for_level(&tiers, 30).map(|t| t.id), Some(2));
        assert_eq!(animal_tier_for_level(&tiers, 0).map(|t| t.id), None);
        assert_eq!(animal_tier_for_level(&tiers, 36).map(|t| t.id), None);
        // A malformed range is never selected, even inside its endpoints.
        assert_eq!(animal_tier_for_level(&tiers, 37).map(|t| t.id), None);
    }
}
