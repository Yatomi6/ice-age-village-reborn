//! Quest definitions decoded from the original tables.
//!
//! - `21_003` — quest definitions (1 320 records): name, up to 3 task slots,
//   rewards, target entity, 4 localization keys (Quest_Intro/Title/Hint/End),
//   a unique quest id, condition string and 7 trailing flags.
// - `21_004` — task definitions (1 518 records): task name, counters, loc key,
//   DLC pack, target entity and up to N extra entity names.
// - `IceAgeQuestStatuses` (see `save.rs`) — per-player quest state.
//!
//! Provenance and confidence: `research/12-quests.md`.

use crate::tables::Reader;

/// One prerequisite slot of a quest definition (4 slots per quest).
///
/// Decoded from Ghidra (`FUN_0073a5e0` / `FUN_008bec80` / `FUN_006ca0c0`):
/// each slot is `u16 mode, str value, u16 extra, str quest`.
/// - `mode` 0 or 3: ignored by the unlock check;
/// - `mode` 1: the quest named in `quest` must be completed;
/// - `mode` 2: the player level must be at least `value.parse()`;
/// - `mode` 4: another check (not found in the shipped table).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prereq {
    pub mode: u16,
    pub value: String,
    pub extra: u16,
    pub quest: String,
}

impl Prereq {
    /// Minimum player level required by this slot, if it is a level gate.
    pub fn min_level(&self) -> Option<u32> {
        if self.mode == 2 {
            self.value.parse().ok()
        } else {
            None
        }
    }

    /// Required quest name, if this slot is a quest gate.
    pub fn required_quest(&self) -> Option<&str> {
        if self.mode == 1 && !self.quest.is_empty() {
            Some(&self.quest)
        } else {
            None
        }
    }
}

/// One quest record from `21_003`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestDef {
    pub name: String,
    /// First two u32 fields after the name (unknown semantics, kept verbatim).
    pub a: u32,
    pub b: u32,
    /// 4 prerequisite slots (level gate + quest gates).
    pub prereqs: Vec<Prereq>,
    /// Task names (`<Name>_TaskN`); empty slots are omitted.
    pub tasks: Vec<String>,
    /// Reward fields as stored in `21_003` (`FUN_006cb96c` applies them):
    /// - `reward_a` (`+0xf8`): coins, multiplied by `Coin_Quest`;
    /// - `reward_b` (`+0xfc`): secondary wallet currency (index 1);
    /// - `reward_c` (`+0x100`): XP, multiplied by `XP_Game_Enhanced` and
    ///   `XP_Quest`.
    ///
    /// See `research/23-quest-rewards.md` (confidence high).
    pub reward_a: u32,
    pub reward_b: u32,
    pub reward_c: u32,
    /// Target entity (`deco_sign`, `ani_*`, or empty).
    pub entity: String,
    pub loc_intro: String,
    pub intro_flag: u32,
    pub loc_title: String,
    pub loc_hint: String,
    pub loc_end: String,
    /// Unique quest id (e.g. `23306` for `Decoration1`).
    pub quest_id: u32,
    pub condition: String,
    /// Four trailing u32 flags (usually `1, 1, 1, 1`).
    pub flags: [u32; 4],
    /// Variable-length u16 list stored after `flags`.
    pub extra_u16: Vec<u16>,
    /// Two trailing u32 fields.
    pub tail: [u32; 2],
}

impl QuestDef {
    /// Coins granted on completion (`reward_a`, boosted by `Coin_Quest`).
    pub fn reward_coins(&self) -> u32 {
        self.reward_a
    }

    /// XP granted on completion (`reward_c`, boosted by `XP_Game_Enhanced`
    /// and `XP_Quest`).
    pub fn reward_xp(&self) -> u32 {
        self.reward_c
    }

    /// Acorns (wallet index 1, FUN_006cb96c and FUN_004cbb10, research/50).
    pub fn reward_currency(&self) -> u32 {
        self.reward_b
    }

    /// Task localization keys, e.g. `Quest_Task_<Name>_TaskN`.
    pub fn task_loc_keys(&self) -> Vec<String> {
        self.tasks
            .iter()
            .map(|t| format!("Quest_Task_{t}"))
            .collect()
    }
}

/// Lossless serialized form of one `21_003` record.
///
/// `definition.tasks` remains the gameplay-facing list of non-empty names;
/// `task_slots` preserves empty entries that are present in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestRecord {
    pub definition: QuestDef,
    pub task_slots: Vec<String>,
}

/// Task kind (`21_004`, low 16 bits of the kind/c/d/e block).
///
/// Decoded from the progress dispatcher `FUN_006c6428` (Ghidra) and the
/// periodic dispatcher `FUN_006caac0`; see `research/12-quests.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskKind {
    FindElement,
    BuyAnimal,
    ReachLevel,
    MoveElement,
    CollectCoins,
    VisitFriend,
    ExpandVillage,
    FindScratInFriendVillage,
    CollectProduction,
    BuyBaby,
    PlaceBaby,
    CompleteFamily,
    GlobalStars,
    AnimalStars,
    ReputationStars,
    AttractionStars,
    SizeStars,
    FeedAnimal,
    CollectCoinsTotal,
    ClearSnowPiles,
    CompleteCollection,
    TapVillager,
    CatchScrat,
    Unused24,
    LikeFriendVillage,
    PlayMinigame,
    VisitScratVillage,
    FindScratInVillage,
    RotateElement,
    WatchMovie,
    CollectHearts,
    AddRandomFriend,
    MakeFriends,
    VisitDinoWorld,
    ReturnFromDinoWorld,
    CollectFever,
    OpenInventory,
    PlaceInventoryItem,
    KungFuScratHighScore,
    KungFuScratScore,
    UseCollectFever,
    CollectFeverScore,
    CollectFeverBuildings,
    SpecialEntityList,
    Unknown45,
    HomeTreeProduction,
    FriendHomeTreeProduction,
    CustomizeHabitat,
    CrossPromo,
    PlaySidDiving,
    PirateShipProduction,
    UpgradePlayerProject,
    Other(u16),
}

impl TaskKind {
    pub fn from_u16(v: u16) -> Self {
        use TaskKind::*;
        match v {
            1 => FindElement,
            2 => BuyAnimal,
            3 => ReachLevel,
            4 => MoveElement,
            5 => CollectCoins,
            6 => VisitFriend,
            7 => ExpandVillage,
            8 => FindScratInFriendVillage,
            9 => CollectProduction,
            10 => BuyBaby,
            11 => PlaceBaby,
            12 => CompleteFamily,
            13 => GlobalStars,
            14 => AnimalStars,
            15 => ReputationStars,
            16 => AttractionStars,
            17 => SizeStars,
            18 => FeedAnimal,
            19 => CollectCoinsTotal,
            20 => ClearSnowPiles,
            21 => CompleteCollection,
            22 => TapVillager,
            23 => CatchScrat,
            24 => Unused24,
            25 => LikeFriendVillage,
            26 => PlayMinigame,
            27 => VisitScratVillage,
            28 => FindScratInVillage,
            29 => RotateElement,
            30 => WatchMovie,
            31 => CollectHearts,
            32 => AddRandomFriend,
            33 => MakeFriends,
            34 => VisitDinoWorld,
            35 => ReturnFromDinoWorld,
            36 => CollectFever,
            37 => OpenInventory,
            38 => PlaceInventoryItem,
            39 => KungFuScratHighScore,
            40 => KungFuScratScore,
            41 => UseCollectFever,
            42 => CollectFeverScore,
            43 => CollectFeverBuildings,
            44 => SpecialEntityList,
            45 => Unknown45,
            46 => HomeTreeProduction,
            47 => FriendHomeTreeProduction,
            48 => CustomizeHabitat,
            49 => CrossPromo,
            50 => PlaySidDiving,
            51 => PirateShipProduction,
            52 => UpgradePlayerProject,
            other => Other(other),
        }
    }
}

/// One task record from `21_004`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDef {
    pub name: String,
    /// Empirically XP-like value, kept raw.
    pub a: u32,
    /// Task kind (see [`TaskKind`], decoded from `FUN_006c6428` in Ghidra).
    pub kind: u16,
    /// Sub-value (animal stage / decoration flag; kept raw).
    pub c: u16,
    pub d: u16,
    /// Secondary value (e.g. coin amount for `kind == 19`).
    pub e: u32,
    pub loc_key: String,
    pub f0: u16,
    /// Raw auxiliary task value; the P8 skip/display guard reads task `+0x80`
    /// in `006ce860` (runtime mapping still has medium confidence).
    pub f1: u32,
    pub pack: String,
    pub entity: String,
    pub entities: Vec<String>,
}

impl TaskDef {
    pub fn kind_enum(&self) -> TaskKind {
        TaskKind::from_u16(self.kind)
    }
}

/// Parse `21_003` (quest definitions).
pub fn parse_quests(data: &[u8]) -> Option<Vec<QuestDef>> {
    parse_quest_records(data).map(|records| {
        records
            .into_iter()
            .map(|record| record.definition)
            .collect()
    })
}

/// Parse `21_003`, retaining empty task slots for exact re-encoding.
pub fn parse_quest_records(data: &[u8]) -> Option<Vec<QuestRecord>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    if count > 100_000 || count > r.remaining() / 72 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let name = r.utf8_string()?;
        let a = r.u32()?;
        let b = r.u32()?;
        let np = r.u16()? as usize;
        if np > 100_000 || np > r.remaining() / 8 {
            return None;
        }
        let mut prereqs = Vec::with_capacity(np);
        for _ in 0..np {
            let mode = r.u16()?;
            let value = r.utf8_string()?;
            let extra = r.u16()?;
            let quest = r.utf8_string()?;
            prereqs.push(Prereq {
                mode,
                value,
                extra,
                quest,
            });
        }
        let nt = r.u16()? as usize;
        if nt > 100_000 || nt > r.remaining() / 2 {
            return None;
        }
        let mut task_slots = Vec::with_capacity(nt);
        for _ in 0..nt {
            task_slots.push(r.utf8_string()?);
        }
        let tasks = task_slots
            .iter()
            .filter(|task| !task.is_empty())
            .cloned()
            .collect();
        let reward_a = r.u32()?;
        let reward_b = r.u32()?;
        let reward_c = r.u32()?;
        let entity = r.utf8_string()?;
        let loc_intro = r.utf8_string()?;
        let intro_flag = r.u32()?;
        let loc_title = r.utf8_string()?;
        let loc_hint = r.utf8_string()?;
        let loc_end = r.utf8_string()?;
        let quest_id = r.u32()?;
        let condition = r.utf8_string()?;
        let mut flags = [0u32; 4];
        for f in flags.iter_mut() {
            *f = r.u32()?;
        }
        let ne = r.u16()? as usize;
        if ne > 100_000 || ne > r.remaining() / 2 {
            return None;
        }
        let mut extra_u16 = Vec::with_capacity(ne);
        for _ in 0..ne {
            extra_u16.push(r.u16()?);
        }
        let tail = [r.u32()?, r.u32()?];
        out.push(QuestRecord {
            definition: QuestDef {
                name,
                a,
                b,
                prereqs,
                tasks,
                reward_a,
                reward_b,
                reward_c,
                entity,
                loc_intro,
                intro_flag,
                loc_title,
                loc_hint,
                loc_end,
                quest_id,
                condition,
                flags,
                extra_u16,
                tail,
            },
            task_slots,
        });
    }
    let suffix = data.get(r.pos()..)?;
    if suffix.len() > 8 || suffix.iter().any(|byte| *byte != 0) {
        return None;
    }
    Some(out)
}

fn read_str(data: &[u8], p: usize) -> Option<(String, usize)> {
    if p + 2 > data.len() {
        return None;
    }
    let len = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
    if p + 2 + len > data.len() {
        return None;
    }
    let s = String::from_utf8_lossy(&data[p + 2..p + 2 + len]).into_owned();
    Some((s, p + 2 + len))
}

/// Parse `21_004` (task definitions).
pub fn parse_tasks(data: &[u8]) -> Option<Vec<TaskDef>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    let mut pos = r.pos();
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let (name, q) = read_str(data, pos)?;
        pos = q;
        if pos + 22 > data.len() {
            return None;
        }
        let a = u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?);
        let kind = u16::from_le_bytes([data[pos + 4], data[pos + 5]]);
        let c = u16::from_le_bytes([data[pos + 6], data[pos + 7]]);
        let d = u16::from_le_bytes([data[pos + 8], data[pos + 9]]);
        let e = u32::from_le_bytes(data[pos + 10..pos + 14].try_into().ok()?);
        pos += 14;
        let (loc_key, q) = read_str(data, pos)?;
        pos = q;
        if pos + 2 + 4 > data.len() {
            return None;
        }
        let f0 = u16::from_le_bytes([data[pos], data[pos + 1]]);
        let f1 = u32::from_le_bytes(data[pos + 2..pos + 6].try_into().ok()?);
        pos += 6;
        let (pack, q) = read_str(data, pos)?;
        pos = q;
        let (entity, q) = read_str(data, pos)?;
        pos = q;
        if pos + 4 > data.len() {
            return None;
        }
        let nextra = u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?) as usize;
        pos += 4;
        let mut entities = Vec::with_capacity(nextra);
        for _ in 0..nextra {
            let (s, q) = read_str(data, pos)?;
            pos = q;
            entities.push(s);
        }
        out.push(TaskDef {
            name,
            a,
            kind,
            c,
            d,
            e,
            loc_key,
            f0,
            f1,
            pack,
            entity,
            entities,
        });
    }
    if data.len().saturating_sub(pos) > 8 {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_str(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(&(s.len() as u16).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
    }

    fn synthetic_quest() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "Test1");
        d.extend_from_slice(&39u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        // 4 prerequisite slots: (mode, value, extra, quest)
        d.extend_from_slice(&4u16.to_le_bytes());
        for (mode, value, quest) in [
            (2u16, "17", ""),
            (1, "0", "Test0"),
            (0, "0", ""),
            (0, "0", ""),
        ] {
            d.extend_from_slice(&mode.to_le_bytes());
            put_str(&mut d, value);
            d.extend_from_slice(&0u16.to_le_bytes());
            put_str(&mut d, quest);
        }
        // task block: marker 3, 3 slots, 3 rewards, entity
        d.extend_from_slice(&3u16.to_le_bytes());
        put_str(&mut d, "Test1_Task1");
        put_str(&mut d, "");
        put_str(&mut d, "");
        d.extend_from_slice(&1000u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&2u32.to_le_bytes());
        put_str(&mut d, "deco_sign");
        put_str(&mut d, "Quest_Intro_Test1");
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "Quest_Title_Test1");
        put_str(&mut d, "Quest_Hint_Test1");
        put_str(&mut d, "Quest_End_Test1");
        d.extend_from_slice(&23306u32.to_le_bytes());
        put_str(&mut d, "0_Always");
        for _ in 0..4 {
            d.extend_from_slice(&1u32.to_le_bytes());
        }
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&0u16.to_le_bytes());
        for _ in 0..2 {
            d.extend_from_slice(&0u32.to_le_bytes());
        }
        d.extend_from_slice(&[0, 0, 0]);
        d
    }

    #[test]
    fn parses_quest_definition() {
        let qs = parse_quests(&synthetic_quest()).unwrap();
        assert_eq!(qs.len(), 1);
        let q = &qs[0];
        assert_eq!(q.name, "Test1");
        assert_eq!(q.tasks, vec!["Test1_Task1"]);
        assert_eq!((q.reward_a, q.reward_b, q.reward_c), (1000, 0, 2));
        assert_eq!(q.entity, "deco_sign");
        assert_eq!(q.loc_title, "Quest_Title_Test1");
        assert_eq!(q.quest_id, 23306);
        assert_eq!(q.condition, "0_Always");
        assert_eq!(q.flags, [1, 1, 1, 1]);
        assert_eq!(q.extra_u16, vec![0]);
        assert_eq!(q.tail, [0, 0]);
        assert_eq!(q.prereqs.len(), 4);
        assert_eq!(q.prereqs[0].min_level(), Some(17));
        assert_eq!(q.prereqs[1].required_quest(), Some("Test0"));
        assert_eq!(q.prereqs[2].required_quest(), None);
        assert_eq!(q.reward_coins(), 1000);
        assert_eq!(q.reward_xp(), 2);
        assert_eq!(q.reward_currency(), 0);
    }

    #[test]
    fn covers_all_52_task_kinds() {
        for raw in 1u16..=52 {
            assert!(
                !matches!(TaskKind::from_u16(raw), TaskKind::Other(_)),
                "kind {raw} missing"
            );
        }
        assert_eq!(TaskKind::from_u16(24), TaskKind::Unused24);
        assert_eq!(TaskKind::from_u16(45), TaskKind::Unknown45);
        assert_eq!(TaskKind::from_u16(53), TaskKind::Other(53));
    }

    fn synthetic_tasks() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "Test1_Task1");
        d.extend_from_slice(&78u32.to_le_bytes());
        d.extend_from_slice(&2u16.to_le_bytes());
        d.extend_from_slice(&2u16.to_le_bytes());
        d.extend_from_slice(&0u16.to_le_bytes());
        d.extend_from_slice(&5u32.to_le_bytes());
        put_str(&mut d, "Quest_Task_Test1_Task1");
        d.extend_from_slice(&2u16.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        put_str(&mut d, "");
        put_str(&mut d, "ani_aardvark");
        d.extend_from_slice(&0u32.to_le_bytes());
        d.push(0);
        d
    }

    #[test]
    fn parses_task_definition() {
        let ts = parse_tasks(&synthetic_tasks()).unwrap();
        assert_eq!(ts.len(), 1);
        let t = &ts[0];
        assert_eq!(t.name, "Test1_Task1");
        assert_eq!(t.kind, 2);
        assert_eq!(t.entity, "ani_aardvark");
        assert_eq!(t.loc_key, "Quest_Task_Test1_Task1");
    }
}
