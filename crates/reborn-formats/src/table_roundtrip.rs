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
    quests::{self, Prereq, QuestDef, QuestRecord, TaskDef},
    tables::{
        self, CurrencyDef, ElementDef, EventDef, FrenzyBracket, FrenzyConfig, FrenzyOutcome,
        GroupDef, IndexedFloat, LevelProgressDef, LevelStep, ShopEntry,
    },
    tables_extra::{
        self, HelpTableRecord, OpaqueTable, Table006Record, Table010Record, Table017Event,
        Table018Record, Table020Record, Table028Record,
    },
    vip::{self, LabelDef, VipBenefitDef, VipBenefitInfo, VipLevelDef},
};

/// Table IDs with a decoder in `reborn-formats` and an encoder here.
pub const ENCODED_TABLE_IDS: &[u16] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30,
];

/// Known parser losses that prevent reconstructing these shipped files.
pub const NON_ROUNDTRIP_TABLE_IDS: &[u16] = &[];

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
    let records: Vec<_> = values
        .iter()
        .map(|definition| QuestRecord {
            definition: definition.clone(),
            task_slots: definition.tasks.clone(),
        })
        .collect();
    encode_quest_records_inner(&records)
}

fn encode_quest_records_inner(values: &[QuestRecord]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for record in values {
        let v = &record.definition;
        w.string(&v.name)?;
        w.u32(v.a);
        w.u32(v.b);
        w.u16(u16::try_from(v.prereqs.len()).ok()?);
        for p in &v.prereqs {
            encode_prereq(&mut w, p)?;
        }
        w.u16(u16::try_from(record.task_slots.len()).ok()?);
        for s in &record.task_slots {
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

fn encode_010(value: &Table010Record) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.0.extend_from_slice(&value.header[..4]);
    w.count(value.languages.len())?;
    for language in &value.languages {
        w.string(&language.code)?;
        w.count(language.words.len())?;
        for word in &language.words {
            w.string(word)?;
        }
    }
    Some(w.0)
}

fn encode_017(values: &[Table017Event]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for event in values {
        w.string(&event.event)?;
        w.count(event.items.len())?;
        for item in &event.items {
            w.string(&item.name)?;
            w.string(&item.purchase_currency)?;
            w.u32(item.purchase_amount);
            w.u32(item.duration_seconds);
            w.count(item.cost_tokens.len())?;
            for (currency, amount) in &item.cost_tokens {
                w.string(currency)?;
                w.u32(*amount);
            }
            w.count(item.reward_tokens.len())?;
            for (currency, amount) in &item.reward_tokens {
                w.string(currency)?;
                w.u32(*amount);
            }
        }
    }
    Some(w.0)
}

fn encode_018(values: &[Table018Record]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(values.len())?;
    for record in values {
        w.string(&record.name)?;
        w.string(&record.description)?;
        w.string(&record.category)?;
        for field in record.fields {
            w.u16(field);
        }
        w.u16(u16::try_from(record.values.len()).ok()?);
        for value in &record.values {
            w.u16(*value);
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

pub fn encode_020_fields(rows: &[tables_extra::Table020Fields]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(rows.len())?;
    for row in rows {
        w.string(&row.name)?;
        w.u32(row.value);
        for code in &row.codes {
            w.string(code)?;
        }
    }
    Some(w.0)
}

pub fn encode_credits(rows: &[tables_extra::CreditRow]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(rows.len())?;
    for row in rows {
        w.u32(row.index);
        w.string(&row.text)?;
        for field in row.fields {
            w.u32(field);
        }
    }
    Some(w.0)
}

pub fn encode_countries(rows: &[tables_extra::CountryRow]) -> Option<Vec<u8>> {
    let mut w = Writer::default();
    w.count(rows.len())?;
    for row in rows {
        w.string(&row.name)?;
        w.string(&row.description)?;
        w.string(&row.code)?;
        for field in row.fields {
            w.u32(field);
        }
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

/// Encode the lossless serialized form of `21_003`, including empty task slots.
pub fn encode_quest_records(values: &[QuestRecord]) -> Option<Vec<u8>> {
    encode_quest_records_inner(values)
}

/// Encode the plaintext `21_010` word list without a file suffix.
pub fn encode_21_010(value: &Table010Record) -> Option<Vec<u8>> {
    encode_010(value)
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

/// Encode the `21_017` event item records without a file suffix.
pub fn encode_21_017(values: &[Table017Event]) -> Option<Vec<u8>> {
    encode_017(values)
}

/// Encode the `21_018` unlock records without a file suffix.
pub fn encode_21_018(values: &[Table018Record]) -> Option<Vec<u8>> {
    encode_018(values)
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
    // Older readers reserve count entries before the first read. Every
    // counted row takes at least one byte, except the non-counted headers.
    if table_id <= 30 && !matches!(table_id, 10 | 15) {
        let (word, body) = data
            .split_first_chunk::<4>()
            .ok_or(RoundTripError::InvalidTable(table_id))?;
        if u32::from_le_bytes(*word) as usize > body.len() {
            return Err(RoundTripError::InvalidTable(table_id));
        }
    }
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
        3 => encode_quest_records_inner(
            &quests::parse_quest_records(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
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
        10 => encode_010(
            &tables_extra::parse_21_010(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        11 => {
            encode_011(&tables::parse_levels(data).ok_or(RoundTripError::InvalidTable(table_id))?)
        }
        12 => encode_012(
            &collections::parse_collection_slots(data)
                .ok_or(RoundTripError::InvalidTable(table_id))?,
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
        17 => encode_017(
            &tables_extra::parse_21_017(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        18 => encode_018(
            &tables_extra::parse_21_018(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        19 => encode_019(
            &tables::parse_currencies(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        20 => encode_020_fields(
            &tables_extra::parse_020_fields(data).ok_or(RoundTripError::InvalidTable(table_id))?,
        ),
        21 => encode_credits(
            &tables_extra::parse_credits(data).ok_or(RoundTripError::InvalidTable(table_id))?,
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
        27 => encode_countries(
            &tables_extra::parse_countries(data).ok_or(RoundTripError::InvalidTable(table_id))?,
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

    fn quest_table(task_slots: &[&str]) -> Vec<u8> {
        let mut data = Vec::new();
        u32_bytes(&mut data, 1);
        string(&mut data, "synthetic");
        u32_bytes(&mut data, 1);
        u32_bytes(&mut data, 2);
        u16_bytes(&mut data, 0);
        u16_bytes(&mut data, task_slots.len() as u16);
        for task in task_slots {
            string(&mut data, task);
        }
        for value in [3, 4, 5] {
            u32_bytes(&mut data, value);
        }
        for value in ["entity", "intro"] {
            string(&mut data, value);
        }
        u32_bytes(&mut data, 6);
        for value in ["title", "hint", "end"] {
            string(&mut data, value);
        }
        u32_bytes(&mut data, 7);
        string(&mut data, "condition");
        for value in [8, 9, 10, 11] {
            u32_bytes(&mut data, value);
        }
        u16_bytes(&mut data, 0);
        u32_bytes(&mut data, 12);
        u32_bytes(&mut data, 13);
        data
    }

    #[test]
    fn preserves_empty_quest_task_slots_without_changing_gameplay_tasks() {
        let data = quest_table(&["", "task", ""]);
        let parsed = quests::parse_quests(&data).unwrap();
        assert_eq!(parsed[0].tasks, vec!["task"]);

        let records = quests::parse_quest_records(&data).unwrap();
        assert_eq!(records[0].task_slots, vec!["", "task", ""]);
        assert_eq!(encode_quest_records(&records), Some(data.clone()));
        assert_eq!(encode_table(3, &data).unwrap(), data);
    }

    #[test]
    fn roundtrips_newly_covered_tables_and_rejects_malformed_lengths() {
        let word_list = Table010Record {
            header: *b"1234\x02\0\0\0",
            languages: vec![
                tables_extra::Table010Language {
                    code: "EN".into(),
                    words: vec!["alpha".into(), String::new(), "é".into()],
                },
                tables_extra::Table010Language {
                    code: "EN".into(),
                    words: vec!["beta".into()],
                },
            ],
        };
        let bytes = encode_21_010(&word_list).unwrap();
        assert_eq!(tables_extra::parse_21_010(&bytes), Some(word_list));
        assert_eq!(encode_table(10, &bytes).unwrap(), bytes);

        let events = vec![Table017Event {
            event: "event".into(),
            items: vec![tables_extra::Table017Item {
                name: "free".into(),
                purchase_currency: String::new(),
                purchase_amount: 0,
                duration_seconds: 1,
                cost_tokens: vec![],
                reward_tokens: vec![("token".into(), 2)],
            }],
        }];
        let bytes = encode_21_017(&events).unwrap();
        assert_eq!(tables_extra::parse_21_017(&bytes), Some(events));
        assert_eq!(encode_table(17, &bytes).unwrap(), bytes);

        let unlocks = vec![Table018Record {
            name: "feature".into(),
            description: String::new(),
            category: "group".into(),
            fields: [1, 2, 3, u16::MAX],
            values: vec![0, u16::MAX],
        }];
        let bytes = encode_21_018(&unlocks).unwrap();
        assert_eq!(unlocks[0].unlock_level(), u16::MAX);
        assert_eq!(tables_extra::parse_21_018(&bytes), Some(unlocks));
        assert_eq!(encode_table(18, &bytes).unwrap(), bytes);

        assert!(tables_extra::parse_21_010(b"short").is_none());
        assert!(tables_extra::parse_21_017(&[1, 0, 0, 0]).is_none());
        assert!(tables_extra::parse_21_018(&[1, 0, 0, 0]).is_none());
    }

    #[test]
    fn rejects_invalid_utf8_and_bad_terminators_in_new_schemas() {
        let invalid_utf8 = [1u8, 0, 0, 0, 1, 0, 0xff];
        assert!(tables_extra::parse_21_018(&invalid_utf8).is_none());

        let mut data = quest_table(&[]);
        data.extend_from_slice(&[0, 0, 0]);
        assert_eq!(encode_table(3, &data).unwrap(), data);

        let mut bad_suffix = quest_table(&[]);
        bad_suffix.extend_from_slice(&[0, 0, 1]);
        assert_eq!(
            encode_table(3, &bad_suffix),
            Err(RoundTripError::InvalidTable(3))
        );
        let mut long_suffix = quest_table(&[]);
        long_suffix.extend_from_slice(&[0; 9]);
        assert_eq!(
            encode_table(3, &long_suffix),
            Err(RoundTripError::InvalidTable(3))
        );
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
        assert!(encode_table(21, &opaque).is_err());
        assert!(encode_table(27, &opaque).is_err());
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
            encode_table(31, &[0; 4]),
            Err(RoundTripError::UnsupportedTable(31))
        );
        assert_eq!(
            encode_table(14, &[0; 3]),
            Err(RoundTripError::InvalidTable(14))
        );
    }

    #[test]
    fn preserves_empty_collection_slots_without_exposing_them_to_gameplay() {
        let row = CollectionDef {
            name: "test".into(),
            loc_name: String::new(),
            loc_desc: String::new(),
            animals: vec![String::new(), "x".into(), String::new(), "y".into()],
            tier: 3,
            reward: 4,
            bonus: String::new(),
            id: 8,
        };
        let bytes = encode_collections(&[row]).unwrap();
        assert_eq!(
            collections::parse_collections(&bytes).unwrap()[0].animals,
            ["x", "y"]
        );
        assert_eq!(encode_table(12, &bytes).unwrap(), bytes);
        assert!(encode_table(12, &bytes[..bytes.len() - 1]).is_err());
    }

    #[test]
    fn structured_rows_require_exact_lengths_and_bounded_padding() {
        use tables_extra::*;
        let a = encode_020_fields(&[Table020Fields {
            name: "x".into(),
            value: 7,
            codes: ["y".into(), "π".into()],
        }])
        .unwrap();
        let b = encode_credits(&[CreditRow {
            index: 5,
            text: "é".into(),
            fields: [1, 2, 3],
        }])
        .unwrap();
        let c = encode_countries(&[CountryRow {
            name: "x".into(),
            description: String::new(),
            code: "ZZ".into(),
            fields: [4, 5],
        }])
        .unwrap();
        for (id, mut bytes, text_offset) in [(20, a, 6), (21, b, 10), (27, c, 6)] {
            for end in 0..bytes.len() {
                assert!(encode_table(id, &bytes[..end]).is_err());
            }
            assert!(encode_table(id, &u32::MAX.to_le_bytes()).is_err());
            let mut invalid = bytes.clone();
            invalid[text_offset] = 255;
            assert!(encode_table(id, &invalid).is_err());
            bytes.extend([0; 8]);
            assert_eq!(encode_table(id, &bytes).unwrap(), bytes);
            bytes.push(0);
            assert!(encode_table(id, &bytes).is_err());
            bytes.truncate(bytes.len() - 8);
            *bytes.last_mut().unwrap() = 1;
            assert!(encode_table(id, &bytes).is_err());
        }
        for &id in ENCODED_TABLE_IDS {
            assert!(encode_table(id, &u32::MAX.to_le_bytes()).is_err());
        }
        let mut header = [0; 8];
        header[4] = 1;
        assert!(parse_21_010(&header).is_none());
        assert!(parse_21_010(&[0; 14]).is_none());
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
            if !path.is_file() && std::env::var_os("IAV_CACHE").is_none() {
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
                    "21_{id:03} did not round-trip byte-for-byte"
                );
            }
        }
    }
}

/// Aggregate evidence only. No local identifiers or row contents in diagnostics.
#[cfg(test)]
mod evidence {
    use super::*;
    use std::collections::BTreeSet;

    fn distinct<T: Ord>(values: impl Iterator<Item = T>) -> usize {
        values.collect::<BTreeSet<_>>().len()
    }

    #[test]
    #[ignore = "requires an explicit IAV_CACHE, see research/50"]
    fn local_schema_evidence() {
        let root = std::path::PathBuf::from(std::env::var_os("IAV_CACHE").expect("IAV_CACHE"));
        let read = |id: u16| std::fs::read(root.join(format!("tables/21_{id:03}.bin"))).unwrap();
        let elements = tables::parse_elements(&read(1)).unwrap();
        for i in [1, 2, 3, 6, 7] {
            eprintln!(
                "ints[{i}] distinct={} nonzero={}",
                distinct(elements.iter().map(|e| e.ints[i])),
                elements.iter().filter(|e| e.ints[i] != 0).count()
            );
        }
        eprintln!(
            "v114/v118 distinct={}/{}",
            distinct(elements.iter().map(|e| e.v114)),
            distinct(elements.iter().map(|e| e.v118))
        );
        let prices = tables::parse_shop_entries(&read(2)).unwrap();
        eprintln!(
            "tag/flags distinct={}/{}",
            distinct(prices.iter().map(|e| e.tag)),
            distinct(prices.iter().map(|e| e.flags))
        );
        let quests = quests::parse_quests(&read(3)).unwrap();
        eprintln!(
            "nonzero wallet 1={}",
            quests.iter().filter(|q| q.reward_currency() != 0).count()
        );
        let tasks = quests::parse_tasks(&read(4)).unwrap();
        assert!(!tasks.is_empty() && tasks.iter().all(|t| !matches!(t.kind, 24 | 45)));
        eprintln!("tasks={}", tasks.len());
        let achievements = collections::parse_achievements(&read(5)).unwrap();
        eprintln!(
            "icons/badge/extras distinct={}/{}/{}/{}/{}",
            distinct(achievements.iter().map(|e| e.icon_ids().0)),
            distinct(achievements.iter().map(|e| e.icon_ids().1)),
            distinct(achievements.iter().map(|e| e.badge_id())),
            distinct(achievements.iter().map(|e| e.extra_ids().0)),
            distinct(achievements.iter().map(|e| e.extra_ids().1))
        );
        let npcs = npcs::parse_npc_villages(&read(13)).unwrap();
        eprintln!(
            "npc b/c/d distinct={}/{}/{}",
            distinct(npcs.iter().map(|e| e.b)),
            distinct(npcs.iter().map(|e| e.c)),
            distinct(npcs.iter().map(|e| e.d))
        );
        let unlocks = tables_extra::parse_21_018(&read(18)).unwrap();
        eprintln!(
            "unlock distinct={:?}, lists={}",
            [0, 1, 2, 3].map(|i| distinct(unlocks.iter().map(|e| e.fields[i]))),
            distinct(unlocks.iter().map(|e| &e.values))
        );
        let credits = tables_extra::parse_credits(&read(21)).unwrap();
        assert!(credits
            .iter()
            .enumerate()
            .all(|(i, r)| r.index as usize == i));
        let vip = vip::parse_vip_levels(&read(22)).unwrap();
        eprintln!(
            "VIP tail distinct={:?}",
            [0, 1, 2, 3, 4, 5, 6].map(|i| distinct(vip.iter().map(|e| e.tail[i])))
        );
        let help = tables_extra::parse_21_026(&read(26)).unwrap();
        assert!(help
            .iter()
            .all(|r| f32::from_bits(r.value_bits).is_finite()));
        eprintln!(
            "help ids={} rows={} fractions={}",
            distinct(help.iter().map(|e| e.leading[0])),
            help.len(),
            help.iter()
                .filter(|r| f32::from_bits(r.value_bits).fract() != 0.)
                .count()
        );
        let countries = tables_extra::parse_countries(&read(27)).unwrap();
        assert!(countries
            .iter()
            .all(|r| r.code.len() == 2 && r.code.bytes().all(|b| b.is_ascii_uppercase())));
        assert_eq!(countries.len(), distinct(countries.iter().map(|r| &r.code)));
        let tiers = animal_levels::parse_animal_tiers(&read(30)).unwrap();
        eprintln!(
            "tier arrays distinct={}/{}/{}",
            distinct(tiers.iter().map(|t| &t.ids_a)),
            distinct(tiers.iter().map(|t| &t.ids_b)),
            distinct(tiers.iter().map(|t| &t.ids_c))
        );
    }
}
