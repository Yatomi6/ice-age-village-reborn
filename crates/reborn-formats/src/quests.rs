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

/// One quest record from `21_003`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestDef {
    pub name: String,
    /// First two u32 fields after the name (unknown semantics, kept verbatim).
    pub a: u32,
    pub b: u32,
    /// Raw undecoded prelude (the prerequisite graph, see research notes).
    pub prelude: Vec<u8>,
    /// Up to 3 task names (`<Name>_TaskN`); empty slots are omitted.
    pub tasks: Vec<String>,
    /// Three u32 reward/target fields (empirically: XP-like, 0, coins-like).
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
    pub flags: [u32; 7],
}

impl QuestDef {
    /// Task localization keys, e.g. `Quest_Task_<Name>_TaskN`.
    pub fn task_loc_keys(&self) -> Vec<String> {
        self.tasks
            .iter()
            .map(|t| format!("Quest_Task_{t}"))
            .collect()
    }
}

/// One task record from `21_004`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDef {
    pub name: String,
    /// Empirically XP-like value, kept raw.
    pub a: u32,
    /// Task kind: 2 = acquire/place element, 9 = collect production,
    /// 12 = complete family, 18 = feed, 19 = collect coins…
    /// (confidence medium, see `research/12-quests.md`).
    pub kind: u16,
    /// Sub-value (animal stage / decoration flag; kept raw).
    pub c: u16,
    pub d: u16,
    /// Secondary value (e.g. coin amount for `kind == 19`).
    pub e: u32,
    pub loc_key: String,
    pub f0: u16,
    pub f1: u32,
    pub pack: String,
    pub entity: String,
    pub entities: Vec<String>,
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

fn find_intro(data: &[u8], from: usize) -> Option<usize> {
    let mut best: Option<usize> = None;
    for pat in [b"Quest_Intro_".as_slice(), b"Quest2_Intro_".as_slice(), b"Quest3_Intro_".as_slice()] {
        if let Some(rel) = data[from..].windows(pat.len()).position(|w| w == pat) {
            let abs = from + rel;
            if best.map_or(true, |b| abs < b) {
                best = Some(abs);
            }
        }
    }
    best
}

/// Parse `21_003` (quest definitions).
pub fn parse_quests(data: &[u8]) -> Option<Vec<QuestDef>> {
    let mut r = Reader::new(data);
    let count = r.u32()? as usize;
    let mut pos = r.pos();
    let mut out = Vec::with_capacity(count);

    for _ in 0..count {
        let (name, after_name) = read_str(data, pos)?;
        let mut p = after_name;
        if p + 8 > data.len() {
            return None;
        }
        let a = u32::from_le_bytes(data[p..p + 4].try_into().ok()?);
        let b = u32::from_le_bytes(data[p + 4..p + 8].try_into().ok()?);
        p += 8;
        let prelude_start = p;

        // Locate the intro localization key after the prelude.
        let intro_text = find_intro(data, p)?;
        if intro_text < 2 {
            return None;
        }
        let istart = intro_text - 2; // length prefix of the intro string

        // Walk backwards to find the task block: u16 3, three length-prefixed
        // strings (empty allowed), then 3 u32 and the entity string, reaching
        // exactly the intro string.
        let mut marker = None;
        let mut scan = istart;
        while scan > p {
            scan -= 1;
            if scan + 2 > istart || data[scan] != 3 || data[scan + 1] != 0 {
                continue;
            }
            let mut q = scan + 2;
            let mut slots: Vec<String> = Vec::with_capacity(3);
            let mut ok = true;
            for _ in 0..3 {
                if q + 2 > istart {
                    ok = false;
                    break;
                }
                let len = u16::from_le_bytes([data[q], data[q + 1]]) as usize;
                if len == 0 {
                    slots.push(String::new());
                    q += 2;
                } else {
                    if len > 60 || q + 2 + len > istart {
                        ok = false;
                        break;
                    }
                    slots.push(String::from_utf8_lossy(&data[q + 2..q + 2 + len]).into_owned());
                    q += 2 + len;
                }
            }
            if !ok || q + 12 > istart {
                continue;
            }
            let reward_a = u32::from_le_bytes(data[q..q + 4].try_into().ok()?);
            let reward_b = u32::from_le_bytes(data[q + 4..q + 8].try_into().ok()?);
            let reward_c = u32::from_le_bytes(data[q + 8..q + 12].try_into().ok()?);
            let q2 = q + 12;
            if q2 + 2 > istart {
                continue;
            }
            let elen = u16::from_le_bytes([data[q2], data[q2 + 1]]) as usize;
            if q2 + 2 + elen != istart {
                continue;
            }
            marker = Some((scan, slots, reward_a, reward_b, reward_c, q2, elen));
            break;
        }
        let (marker_pos, slots, reward_a, reward_b, reward_c, ent_off, elen) = marker?;
        let tasks = slots.into_iter().filter(|s| !s.is_empty()).collect();
        let entity = String::from_utf8_lossy(&data[ent_off + 2..ent_off + 2 + elen]).into_owned();
        let prelude = data[prelude_start..marker_pos].to_vec();

        // Forward parse from the intro string to the end of the record.
        let (loc_intro, mut q) = read_str(data, istart)?;
        if q + 4 > data.len() {
            return None;
        }
        let intro_flag = u32::from_le_bytes(data[q..q + 4].try_into().ok()?);
        q += 4;
        let (loc_title, q2) = read_str(data, q)?;
        let (loc_hint, q3) = read_str(data, q2)?;
        let (loc_end, q4) = read_str(data, q3)?;
        q = q4;
        if q + 4 > data.len() {
            return None;
        }
        let quest_id = u32::from_le_bytes(data[q..q + 4].try_into().ok()?);
        q += 4;
        let (condition, q5) = read_str(data, q)?;
        q = q5;
        if q + 28 > data.len() {
            return None;
        }
        let mut flags = [0u32; 7];
        for (i, f) in flags.iter_mut().enumerate() {
            *f = u32::from_le_bytes(data[q + i * 4..q + i * 4 + 4].try_into().ok()?);
        }
        q += 28;

        out.push(QuestDef {
            name,
            a,
            b,
            prelude,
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
        });
        pos = q;
    }
    // The file ends with a 3-byte zero terminator.
    if data.len().saturating_sub(pos) > 8 {
        return None;
    }
    Some(out)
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
        // prelude
        d.extend_from_slice(&[4, 0, 0, 0]);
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
        for _ in 0..5 {
            d.extend_from_slice(&1u32.to_le_bytes());
        }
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
        assert_eq!(q.flags, [1, 1, 1, 1, 1, 0, 0]);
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
