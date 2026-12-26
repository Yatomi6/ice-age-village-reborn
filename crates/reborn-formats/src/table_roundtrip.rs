//! Encoders and byte-exact validation for decoded `21_0xx` tables.
//!
//! The source bytes are parsed first, then rebuilt field-by-field. Unknown
//! payloads remain opaque; schemas which discarded source information fail
//! the byte-exact check rather than silently normalizing it.

use crate::{
    animal_levels::{self, AnimalTierDef},
    collections::{self, AchievementDef, CollectionDef},
    npcs::{self, NpcVillageDef},
    projects::{self, ProjectLevelDef},
    quests::{self, Prereq, QuestDef, TaskDef},
    tables::{
        self, CurrencyDef, ElementDef, EventDef, FrenzyBracket, FrenzyConfig, FrenzyOutcome,
        GroupDef, IndexedFloat, LevelProgressDef, LevelStep, ShopEntry,
    },
    tables_extra::{
        self, HelpTableRecord, OpaqueTable, Table006Record, Table020Record, Table028Record,
    },
    vip::{self, LabelDef, VipBenefitDef, VipBenefitInfo, VipLevelDef},
};

/// Table IDs with a decoder in `reborn-formats` and an encoder here.
pub const ENCODED_TABLE_IDS: &[u16] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 16, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30,
];

/// Known parser losses that prevent reconstructing these shipped files.
pub const NON_ROUNDTRIP_TABLE_IDS: &[u16] = &[3];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundTripError {
    UnsupportedTable(u16),
    InvalidTable(u16),
    NotByteExact(u16),
}

#[derive(Default)]
struct Writer(Vec<u8>);

impl Writer {
    fn u8(&mut self, value: u8) {
        self.0.push(value);
    }

    fn u16(&mut self, value: u16) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }

    fn u32(&mut self, value: u32) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }

    fn u64(&mut self, value: u64) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }

    fn f32(&mut self, value: f32) {
        self.u32(value.to_bits());
    }

    fn f64(&mut self, value: f64) {
        self.u64(value.to_bits());
    }

    fn string(&mut self, value: &str) -> Option<()> {
        self.u16(u16::try_from(value.len()).ok()?);
        self.0.extend_from_slice(value.as_bytes());
        Some(())
    }

    fn count(&mut self, count: usize) -> Option<()> {
        self.u32(u32::try_from(count).ok()?);
        Some(())
    }
}

fn encode_000(values: &[IndexedFloat]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.u32(v.index);
        w.f32(v.value);
    }
    Some(w.0)
}

fn encode_001(values: &[ElementDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.name)?;
        w.u16(v.type_);
        w.u16(v.subtype);
        w.string(&v.loc_key)?;
        for n in [
            v.sprite_id,
            v.anim,
            v.v12c,
            v.v12e,
            v.v130,
            v.v132,
            v.v134,
            v.v136,
        ] {
            w.u16(n);
        }
        w.string(&v.a0)?;
        for n in v.ints {
            w.u32(n);
        }
        w.u16(v.width);
        w.u16(v.height);
        w.u8(v.v144);
        w.u32(v.v110);
        for n in v.flags_a {
            w.u32(n);
        }
        w.u32(v.b64);
        w.u16(u16::try_from(v.list_a.len()).ok()?);
        for n in &v.list_a {
            w.u16(*n);
        }
        w.u32(v.flag142);
        w.count(v.list_strings.len())?;
        for s in &v.list_strings {
            w.string(s)?;
        }
        w.u32(v.v108);
        w.u32(v.v10c);
        w.u32(v.b60);
        w.string(&v.holiday)?;
        w.u16(v.v138);
        w.u32(v.flag143);
        w.u32(v.v114);
        w.u32(v.v118);
        for n in v.extra {
            w.u32(n);
        }
        w.u32(v.v128);
    }
    Some(w.0)
}

fn encode_002(values: &[ShopEntry]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.u32(v.tag);
        w.string(&v.name)?;
        w.u32(v.price);
        w.u8(v.flags);
        w.u32(v.price2);
        w.u16(v.category);
        w.u32(v.field_44);
        w.u32(v.id);
        w.u32(v.field_5c);
        w.u32(v.field_48);
        w.u32(v.field_4c);
    }
    Some(w.0)
}

fn encode_003(values: &[QuestDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.name)?;
        w.u32(v.a);
        w.u32(v.b);
        w.u16(u16::try_from(v.prereqs.len()).ok()?);
        for p in &v.prereqs {
            encode_prereq(&mut w, p)?;
        }
        w.u16(u16::try_from(v.tasks.len()).ok()?);
        for s in &v.tasks {
            w.string(s)?;
        }
        w.u32(v.reward_a);
        w.u32(v.reward_b);
        w.u32(v.reward_c);
        w.string(&v.entity)?;
        w.string(&v.loc_intro)?;
        w.u32(v.intro_flag);
        w.string(&v.loc_title)?;
        w.string(&v.loc_hint)?;
        w.string(&v.loc_end)?;
        w.u32(v.quest_id);
        w.string(&v.condition)?;
        for n in v.flags {
            w.u32(n);
        }
        w.u16(u16::try_from(v.extra_u16.len()).ok()?);
        for n in &v.extra_u16 {
            w.u16(*n);
        }
        for n in v.tail {
            w.u32(n);
        }
    }
    Some(w.0)
}

fn encode_prereq(w: &mut Writer, v: &Prereq) -> Option<()> {
    w.u16(v.mode);
    w.string(&v.value)?;
    w.u16(v.extra);
    w.string(&v.quest)
}

fn encode_004(values: &[TaskDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.name)?;
        w.u32(v.a);
        w.u16(v.kind);
        w.u16(v.c);
        w.u16(v.d);
        w.u32(v.e);
        w.string(&v.loc_key)?;
        w.u16(v.f0);
        w.u32(v.f1);
        w.string(&v.pack)?;
        w.string(&v.entity)?;
        w.count(v.entities.len())?;
        for s in &v.entities {
            w.string(s)?;
        }
    }
    Some(w.0)
}

fn encode_005(values: &[AchievementDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.name)?;
        w.u32(v.a);
        w.string(&v.loc_title)?;
        w.string(&v.loc_desc)?;
        w.string(&v.reference)?;
        for n in v.vals {
            w.u32(n);
        }
    }
    Some(w.0)
}

fn encode_006(values: &[Table006Record]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        for n in v.fields {
            w.u32(n);
        }
    }
    Some(w.0)
}

fn encode_empty_stub(reserved: &[u8; 4]) -> Option<Vec<u8>> {
    if reserved != &[0; 4] {
        return None;
    }
    Some([0u8; 8].to_vec())
}

fn encode_009(values: &[GroupDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.u32(v.index);
        w.string(&v.name)?;
        w.u32(v.v1);
        w.0.extend_from_slice(&v.tag);
        w.u32(v.z);
        for n in v.vals {
            w.u32(n);
        }
    }
    Some(w.0)
}

fn encode_011(values: &[LevelStep]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.u32(v.level);
        w.u32(v.xp_to_next);
    }
    Some(w.0)
}

fn encode_012(values: &[CollectionDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        if v.animals.len() > 4 {
            return None;
        }
        w.string(&v.name)?;
        w.string(&v.loc_name)?;
        w.string(&v.loc_desc)?;
        for i in 0..4 {
            w.string(v.animals.get(i).map_or("", String::as_str))?;
        }
        w.u32(v.tier);
        w.u32(v.reward);
        w.string(&v.bonus)?;
        w.u32(v.id);
    }
    Some(w.0)
}

fn encode_013(values: &[NpcVillageDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.u16(v.id);
        w.string(&v.char_message_key)?;
        w.string(&v.npc_message_key)?;
        for n in [v.a, v.b, v.c, v.d] {
            w.u16(n);
        }
        w.u16(u16::try_from(v.file.len()).ok()?);
        w.0.extend_from_slice(v.file.as_bytes());
    }
    Some(w.0)
}

fn encode_014(values: &[EventDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.name)?;
        w.u32(v.a);
        w.u16(v.b);
        w.u32(v.c);
    }
    Some(w.0)
}

fn encode_015(v: &FrenzyConfig) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.f32(v.head_f_a);
    w.u32(v.head_u_b);
    for n in [v.head_f_c, v.head_f_d, v.head_f_e] {
        w.f32(n);
    }
    w.u32(v.head_u_f);
    for n in [v.head_f_g, v.head_f_h, v.head_f_i] {
        w.f32(n);
    }
    for n in [v.head_u_j, v.head_u_k, v.head_u_l] {
        w.u32(n);
    }
    w.count(v.pairs.len())?;
    for (index, value) in &v.pairs {
        w.u32(*index);
        w.f32(*value);
    }
    w.count(v.brackets.len())?;
    for b in &v.brackets {
        encode_bracket(&mut w, b)?;
    }
    Some(w.0)
}

fn encode_bracket(w: &mut Writer, v: &FrenzyBracket) -> Option<()> {
    for n in [v.f_a, v.f_b] {
        w.f32(n);
    }
    for n in [v.u_a, v.u_b] {
        w.u32(n);
    }
    for n in [
        v.f_c, v.f_d, v.f_e, v.f_f, v.f_g, v.f_h, v.f_i, v.f_j, v.f_k,
    ] {
        w.f32(n);
    }
    w.u32(v.u_c);
    w.count(v.outcomes.len())?;
    for outcome in &v.outcomes {
        encode_outcome(w, outcome)?;
    }
    Some(())
}

fn encode_outcome(w: &mut Writer, v: &FrenzyOutcome) -> Option<()> {
    w.f32(v.f_a);
    w.f32(v.f_b);
    w.u32(v.u_a);
    w.count(v.labels.len())?;
    for (index, label) in &v.labels {
        w.u32(*index);
        w.string(label)?;
    }
    Some(())
}

fn encode_016(values: &[ProjectLevelDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.entity)?;
        for n in [v.level, v.requirement, v.price, v.order] {
            w.u32(n);
        }
    }
    Some(w.0)
}

fn encode_019(values: &[CurrencyDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.name)?;
        w.u16(v.id);
        w.u16(v.kind);
    }
    Some(w.0)
}

fn encode_020(v: &Table020Record) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.u32(1);
    w.string(&v.name)?;
    w.0.extend_from_slice(&v.opaque);
    Some(w.0)
}

fn encode_opaque(v: &OpaqueTable) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.u32(v.count);
    w.0.extend_from_slice(&v.payload);
    Some(w.0)
}

fn encode_022(values: &[VipLevelDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        if v.rewards.len() != 4 || v.tail.len() != 7 {
            return None;
        }
        w.u16(v.level);
        w.string(&v.name)?;
        w.u32(v.threshold);
        for reward in &v.rewards {
            w.string(&reward.category)?;
            w.u32(reward.amount);
            w.u16(reward.id);
        }
        for n in &v.tail {
            w.u32(*n);
        }
    }
    Some(w.0)
}

fn encode_023(values: &[VipBenefitDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.name)?;
        w.u32(v.kind);
        w.u32(v.value as u32);
        w.string(&v.loc_key)?;
        w.string(&v.vip_level)?;
        w.u16(v.flag);
    }
    Some(w.0)
}

fn encode_024(values: &[VipBenefitInfo]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.id)?;
        w.string(&v.loc_key)?;
        w.string(&v.desc_key)?;
        w.string(&v.desc_max_key)?;
        w.u32(v.value);
        w.string(&v.category)?;
        w.u32(v.ui_id);
    }
    Some(w.0)
}

fn encode_025(values: &[LabelDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.key)?;
        w.string(&v.group)?;
        w.string(&v.value)?;
    }
    Some(w.0)
}

fn encode_026(values: &[HelpTableRecord]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        for n in v.leading {
            w.u32(n);
        }
        w.string(&v.text_a)?;
        w.string(&v.text_b)?;
        for n in v.after_text {
            w.u32(n);
        }
        w.u32(v.value_bits);
        for n in v.trailing {
            w.u32(n);
        }
    }
    Some(w.0)
}

fn encode_028(values: &[Table028Record]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        w.string(&v.name)?;
        for n in v.fields {
            w.u16(n);
        }
    }
    Some(w.0)
}

fn encode_029(values: &[LevelProgressDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        for n in [
            v.index,
            v.resource_id,
            v.level,
            v.resource_id_2,
            v.level_2,
            v.amount,
        ] {
            w.u32(n);
        }
    }
    Some(w.0)
}

fn encode_030(values: &[AnimalTierDef]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for v in values {
        if v.ids_a.len() != 5 || v.ids_c.len() != 4 {
            return None;
        }
        w.u32(v.id);
        w.string(&v.name)?;
        for n in [v.level_min, v.level_max, v.next_min, v.next_max] {
            w.u32(n);
        }
        for n in &v.ids_a {
            w.u32(*n);
        }
        w.count(v.ids_b.len())?;
        for n in &v.ids_b {
            w.u32(*n);
        }
        for n in &v.ids_c {
            w.u32(*n);
        }
        for n in v.pair_a.into_iter().chain(v.pair_b) {
            w.u32(n);
        }
        for n in v.floats {
            w.f64(n);
        }
        for n in v.tail {
            w.u32(n);
        }
    }
    Some(w.0)
}

/// Encode the `21_000` indexed-float records without a file suffix.
pub fn encode_indexed_floats(values: &[IndexedFloat]) -> Option<Vec<u8>> {
    encode_000(values)
}

/// Encode the `21_001` element records without a file suffix.
pub fn encode_elements(values: &[ElementDef]) -> Option<Vec<u8>> {
    encode_001(values)
}

/// Encode the `21_002` shop records without a file suffix.
pub fn encode_shop_entries(values: &[ShopEntry]) -> Option<Vec<u8>> {
    encode_002(values)
}

/// Encode the `21_003` quest records without a file suffix.
pub fn encode_quests(values: &[QuestDef]) -> Option<Vec<u8>> {
    encode_003(values)
}

/// Encode the `21_004` task records without a file suffix.
pub fn encode_tasks(values: &[TaskDef]) -> Option<Vec<u8>> {
    encode_004(values)
}

/// Encode the `21_005` achievement records without a file suffix.
pub fn encode_achievements(values: &[AchievementDef]) -> Option<Vec<u8>> {
    encode_005(values)
}

/// Encode the opaque five-word records of `21_006`.
pub fn encode_21_006(values: &[Table006Record]) -> Option<Vec<u8>> {
    encode_006(values)
}

/// Encode an empty-table stub (`21_007` or `21_008`).
pub fn encode_empty_table_stub(reserved: &[u8; 4]) -> Option<Vec<u8>> {
    encode_empty_stub(reserved)
}

/// Encode the `21_009` group records without a file suffix.
pub fn encode_groups(values: &[GroupDef]) -> Option<Vec<u8>> {
    encode_009(values)
}

/// Encode the `21_011` level records without a file suffix.
pub fn encode_levels(values: &[LevelStep]) -> Option<Vec<u8>> {
    encode_011(values)
}

/// Encode the `21_012` collection records without a file suffix.
pub fn encode_collections(values: &[CollectionDef]) -> Option<Vec<u8>> {
    encode_012(values)
}

/// Encode the `21_013` NPC village records without a file suffix.
pub fn encode_npc_villages(values: &[NpcVillageDef]) -> Option<Vec<u8>> {
    encode_013(values)
}

/// Encode the `21_014` event records without a file suffix.
pub fn encode_events(values: &[EventDef]) -> Option<Vec<u8>> {
    encode_014(values)
}

/// Encode the `21_015` frenzy configuration without a file suffix.
pub fn encode_frenzy_config(value: &FrenzyConfig) -> Option<Vec<u8>> {
    encode_015(value)
}

/// Encode the `21_016` project level records without a file suffix.
pub fn encode_project_levels(values: &[ProjectLevelDef]) -> Option<Vec<u8>> {
    encode_016(values)
}

/// Encode the `21_019` currency records without a file suffix.
pub fn encode_currencies(values: &[CurrencyDef]) -> Option<Vec<u8>> {
    encode_019(values)
}

/// Encode the partially decoded `21_020` record.
pub fn encode_21_020(value: &Table020Record) -> Option<Vec<u8>> {
    encode_020(value)
}

/// Encode the count and uninterpreted payload of `21_021` or `21_027`.
pub fn encode_opaque_table(value: &OpaqueTable) -> Option<Vec<u8>> {
    encode_opaque(value)
}

/// Encode the `21_022` VIP level records without a file suffix.
pub fn encode_vip_levels(values: &[VipLevelDef]) -> Option<Vec<u8>> {
    encode_022(values)
}

/// Encode the `21_023` VIP benefit records without a file suffix.
pub fn encode_vip_benefits(values: &[VipBenefitDef]) -> Option<Vec<u8>> {
    encode_023(values)
}

/// Encode the `21_024` VIP benefit metadata without a file suffix.
pub fn encode_vip_benefit_info(values: &[VipBenefitInfo]) -> Option<Vec<u8>> {
    encode_024(values)
}

/// Encode the `21_025` VIP label records without a file suffix.
pub fn encode_vip_labels(values: &[LabelDef]) -> Option<Vec<u8>> {
    encode_025(values)
}

/// Encode the `21_026` help records without a file suffix.
pub fn encode_21_026(values: &[HelpTableRecord]) -> Option<Vec<u8>> {
    encode_026(values)
}

/// Encode the `21_028` raw twelve-word records without a file suffix.
pub fn encode_21_028(values: &[Table028Record]) -> Option<Vec<u8>> {
    encode_028(values)
}

/// Encode the `21_029` level progression records without a file suffix.
pub fn encode_level_progress(values: &[LevelProgressDef]) -> Option<Vec<u8>> {
    encode_029(values)
}

/// Encode the `21_030` animal tier records without a file suffix.
pub fn encode_animal_tiers(values: &[AnimalTierDef]) -> Option<Vec<u8>> {
    encode_030(values)
}

/// Parse and encode a decoded table, preserving an all-zero source suffix.
///
/// Returns an error if the ID has no serializer, parsing fails, or a decoded
/// field cannot reproduce the source bytes exactly.
pub fn encode_table(table_id: u16, data: &[u8]) -> Result<Vec<u8>, RoundTripError> {
    let body = match table_id {
        0 => encode_000(
            &tables::parse_indexed_floats(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        1 => {
            encode_001(&tables::parse_elements(data).ok_or(RoundTripError::InvalidTable(table_id))?)
        }
        2 => encode_002(
            &tables::parse_shop_entries(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        3 => encode_003(&quests::parse_quests(data).ok_or(RoundTripError::InvalidTable(table_id))?),
        4 => encode_004(&quests::parse_tasks(data).ok_or(RoundTripError::InvalidTable(table_id))?),
        5 => encode_005(
            &collections::parse_achievements(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        6 => encode_006(
            &tables_extra::parse_21_006(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        7 => encode_empty_stub(
            &tables_extra::parse_21_007(data)
                .ok_or(RoundTripError::InvalidTable(table_id))?
                .reserved,
        ),
        8 => encode_empty_stub(
            &tables_extra::parse_21_008(data)
                .ok_or(RoundTripError::InvalidTable(table_id))?
                .reserved,
        ),
        9 => encode_009(&tables::parse_groups(data).ok_or(RoundTripError::InvalidTable(table_id))?),
        11 => {
            encode_011(&tables::parse_levels(data).ok_or(RoundTripError::InvalidTable(table_id))?)
        }
        12 => encode_012(
            &collections::parse_collections(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        13 => encode_013(
            &npcs::parse_npc_villages(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        14 => {
            encode_014(&tables::parse_events(data).ok_or(RoundTripError::InvalidTable(table_id))?)
        }
        15 => encode_015(
            &tables::parse_frenzy_config(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        16 => encode_016(
            &projects::parse_project_levels(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        19 => encode_019(
            &tables::parse_currencies(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        20 => encode_020(
            &tables_extra::parse_21_020(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        21 => encode_opaque(
            &tables_extra::parse_21_021(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        22 => {
            encode_022(&vip::parse_vip_levels(data).ok_or(RoundTripError::InvalidTable(table_id))?)
        }
        23 => encode_023(
            &vip::parse_vip_benefits(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        24 => encode_024(
            &vip::parse_vip_benefit_info(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        25 => encode_025(&vip::parse_labels(data).ok_or(RoundTripError::InvalidTable(table_id))?),
        26 => encode_026(
            &tables_extra::parse_21_026(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        27 => encode_opaque(
            &tables_extra::parse_21_027(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        28 => encode_028(
            &tables_extra::parse_21_028(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        29 => encode_029(
            &tables::parse_level_progress(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        30 => encode_030(
            &animal_levels::parse_animal_tiers(data)
                .ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        _ => return Err(RoundTripError::UnsupportedTable(table_id)),
    }
    .ok_or(RoundTripError::InvalidTable(table_id))?;

    if !data.starts_with(&body) {
        return Err(RoundTripError::NotByteExact(table_id));
    }
    let suffix = &data[body.len()..];
    if suffix.len() > 8 || suffix.iter().any(|byte| *byte != 0) {
        return Err(RoundTripError::NotByteExact(table_id));
    }
    let mut encoded = body;
    encoded.extend_from_slice(suffix);
    if encoded != data {
        return Err(RoundTripError::NotByteExact(table_id));
    }
    Ok(encoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u16_bytes(out: &mut Vec<u8>, value: u16) {
        out.extend_from_slice(&value.to_le_bytes());
    }

    fn u32_bytes(out: &mut Vec<u8>, value: u32) {
        out.extend_from_slice(&value.to_le_bytes());
    }

    fn string(out: &mut Vec<u8>, value: &str) {
        u16_bytes(out, value.len() as u16);
        out.extend_from_slice(value.as_bytes());
    }

    #[test]
    fn roundtrips_synthetic_simple_tables_and_opaque_data() {
        let mut data = Vec::new();
        u32_bytes(&mut data, 1);
        string(&mut data, "key");
        u32_bytes(&mut data, 7);
        u16_bytes(&mut data, 9);
        u32_bytes(&mut data, 11);
        data.extend_from_slice(&[0; 3]);
        assert_eq!(encode_table(14, &data).unwrap(), data);
        let records = tables::parse_events(&data).unwrap();
        assert_eq!(
            encode_events(&records),
            Some(data[..data.len() - 3].to_vec())
        );

        let opaque = [2, 0, 0, 0, 9, 8, 7];
        assert_eq!(encode_table(21, &opaque).unwrap(), opaque);
        assert_eq!(encode_table(27, &opaque).unwrap(), opaque);
        let records = tables_extra::parse_21_021(&opaque).unwrap();
        assert_eq!(encode_opaque_table(&records), Some(opaque.to_vec()));
    }

    #[test]
    fn preserves_float_bits_and_rejects_nonzero_trailer() {
        let mut data = Vec::new();
        u32_bytes(&mut data, 1);
        u32_bytes(&mut data, 3);
        u32_bytes(&mut data, 0x7fc0_1234);
        data.extend_from_slice(&[0; 3]);
        assert_eq!(encode_table(0, &data).unwrap(), data);

        let mut invalid = data;
        *invalid.last_mut().unwrap() = 1;
        assert_eq!(
            encode_table(0, &invalid),
            Err(RoundTripError::NotByteExact(0))
        );
    }

    #[test]
    fn reports_unsupported_and_malformed_tables() {
        assert_eq!(
            encode_table(10, &[0; 4]),
            Err(RoundTripError::UnsupportedTable(10))
        );
        assert_eq!(
            encode_table(14, &[0; 3]),
            Err(RoundTripError::InvalidTable(14))
        );
    }

    #[test]
    fn verifies_local_cached_tables_read_only_when_available() {
        let root = std::env::var_os("IAV_CACHE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("HOME")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_default()
                    .join("iav-cache")
            });
        let dir = root.join("tables");
        if !dir.is_dir() {
            eprintln!("skip local table round-trip: cache is not present");
            return;
        }

        for &id in ENCODED_TABLE_IDS {
            let path = dir.join(format!("21_{id:03}.bin"));
            if !path.is_file() {
                continue;
            }
            let data = std::fs::read(&path).expect("read-only cache table");
            let result = encode_table(id, &data);
            if NON_ROUNDTRIP_TABLE_IDS.contains(&id) {
                assert_eq!(
                    result,
                    Err(RoundTripError::NotByteExact(id)),
                    "21_{id:03} parser loss changed; update the coverage report"
                );
            } else {
                assert!(
                    matches!(result, Ok(ref encoded) if encoded.as_slice() == data.as_slice()),
                    "21_{id:03} did not round-trip byte-for-byte: {result:?}"
                );
            }
        }
    }
}
