//! Synthetic only. Neither a cache nor a profile is needed.
use reborn_formats::{breeding::BreedingFile, collections::*, save::*, shop::parse_inventory_save};

fn map() -> SaveFile {
    SaveFile {
        header: (0..HEADER_LEN as u8).collect(),
        objects: vec![SaveObject {
            name: "é".repeat(32),
            x: i16::MIN,
            y: i16::MAX,
            raw: [0xab; 18],
        }],
    }
}

fn quests() -> Vec<QuestStatus> {
    let mut status = QuestStatus::new("unknown", u32::MAX, 42, u64::MAX);
    status.raw[17] = 0xff;
    vec![status, QuestStatus::new("ñ", 0, 0, 0)]
}

fn collections(version: &str) -> Vec<u8> {
    encode_collections_save(&CollectionsSave {
        version: version.into(),
        entries: vec![CollectionSaveEntry {
            name: "opaque".into(),
            raw: [0x95; 16],
        }],
    })
}

fn inventory(version: i32) -> Vec<u8> {
    let mut data = Vec::new();
    if version != 1 {
        data.extend((-version).to_le_bytes());
    }
    data.extend(1u32.to_le_bytes());
    data.extend(b"\x01\x00I");
    data.extend(4i32.to_le_bytes());
    if version > 1 {
        data.extend(1u32.to_le_bytes());
        data.extend(b"\x01\x00K\x01\x00V");
    }
    data
}

fn rejects_prefixes<T>(bytes: &[u8], parse: impl Fn(&[u8]) -> Option<T>) {
    assert!(parse(bytes).is_some());
    for end in 0..bytes.len() {
        assert!(
            parse(&bytes[..end]).is_none(),
            "accepted prefix {end}/{}",
            bytes.len()
        );
    }
}

#[test]
fn required_fields_are_atomic() {
    rejects_prefixes(&map().encode(), SaveFile::parse);
    rejects_prefixes(&map().encode_encrypted(), SaveFile::decode);
    rejects_prefixes(&encode_quests(&quests()), parse_quests);
    rejects_prefixes(&collections(COLLECTIONS_VERSION), parse_collections_save);
    rejects_prefixes(
        &encode_new_achievements_states(&[("a".into(), true)]),
        parse_new_achievements_states,
    );
    rejects_prefixes(&[0; 117], BreedingFile::parse);
    rejects_prefixes(&[0; 56], dt_words);
    for v in [1, 2, 3, 32768, 65535] {
        let data = inventory(v);
        rejects_prefixes(&data, parse_inventory_save);
        let parsed = parse_inventory_save(&data).unwrap();
        assert_eq!(parsed.version, v as u16);
        assert_eq!(parsed.metadata.len(), usize::from(v > 1));
    }
}

#[test]
fn malformed_counts_names_and_trailers() {
    let mut bytes = map().encode();
    bytes[HEADER_LEN + 2] = 0xff;
    assert!(SaveFile::parse(&bytes).is_none());
    bytes[HEADER_LEN..HEADER_LEN + 2].fill(0);
    assert!(SaveFile::parse(&bytes).is_none());
    let mut bytes = map().encode();
    bytes.push(0);
    assert!(SaveFile::parse(&bytes).is_none());

    let offset = QUEST_STATUS_VERSION.len() + 2;
    let mut data = encode_quests(&quests());
    for count in [0u32, 1, 3, u32::MAX] {
        data[offset..offset + 4].copy_from_slice(&count.to_le_bytes());
        assert!(parse_quests(&data).is_none());
    }
    let mut data = collections(COLLECTIONS_VERSION);
    let offset = COLLECTIONS_VERSION.len() + 2;
    data[offset..offset + 4].fill(255);
    assert!(parse_collections_save_with_flags(&data).is_none());
    assert!(parse_new_achievements_states(&[255; 4]).is_none());
    assert!(parse_new_achievements_states(b"\x01\0\0\0\x01\0a\x02").is_none());
    for first in [i32::MIN, -65536, -65537] {
        let mut bytes = first.to_le_bytes().to_vec();
        bytes.extend([0; 8]);
        assert!(parse_inventory_save(&bytes).is_none());
    }
}

#[test]
fn version_and_extension_policy() {
    for version in ["2.1.0", "2.3.0"] {
        let mut data = encode_quests(&quests());
        let end = 2 + QUEST_STATUS_VERSION.len();
        data[end - 5..end].copy_from_slice(version.as_bytes());
        assert!(parse_quests(&data).is_none());
    }
    for v in [
        "Collections-Version:1.1.6",
        COLLECTIONS_VERSION,
        "Collections-Version:1.1.8",
    ] {
        let mut data = collections(v);
        data.extend([1, 0, 9, 8]);
        let (save, tail) = parse_collections_save_with_tail(&data).unwrap();
        assert_eq!(tail, [1, 0, 9, 8]);
        assert_eq!(
            [encode_collections_save(&save), tail.to_vec()].concat(),
            data
        );
        assert_eq!(
            parse_collections_save_with_flags(&data).unwrap().1,
            (v == COLLECTIONS_VERSION).then_some([1, 0])
        );
    }
    let mut player = vec![0; 48];
    assert_eq!(parse_player(&player).unwrap().name, "");
    player.extend([0xf2; 1200]);
    assert!(player_fields(&player).is_none());
    assert_eq!(patch_player(&player, 1, 2, 3)[20..], player[20..]);
}

#[test]
fn checked_writes_preserve_opaque_fields_or_fail() {
    let mut m = map();
    assert_eq!(SaveFile::decode(&m.encode_encrypted()), Some(m.clone()));
    m.objects[0].name.push('a');
    assert!(m.try_encode().is_none());
    m.objects[0].name.clear();
    assert!(m.try_encode().is_none());
    m.objects.clear();
    m.header.pop();
    assert!(m.try_encode().is_none());
    let mut q = quests();
    q[0].set_state(3, 10);
    assert_eq!(
        parse_quests(&try_encode_quests(&q).unwrap()),
        Some(q.clone())
    );
    q[0].flag += 1;
    assert!(try_encode_quests(&q).is_none());
    q[0].flag -= 1;
    q[0].name = "x".repeat(u16::MAX as usize);
    assert!(try_encode_quests(&q).is_some());
    q[0].name.push('x');
    assert!(try_encode_quests(&q).is_none());
}

fn fuzz_inputs(mut check: impl FnMut(&[u8])) {
    let runs = std::env::var("REBORN_FUZZ_RUNS")
        .map(|s| s.parse::<usize>().unwrap())
        .unwrap_or(2048);
    let seeds = [
        map().encode(),
        map().encode_encrypted(),
        encode_quests(&quests()),
        collections(COLLECTIONS_VERSION),
        inventory(2),
        encode_new_achievements_states(&[("id".into(), true)]),
        vec![0; 117],
        vec![0; 56],
        vec![0; 1176],
    ];
    let mut state = 0x53a7_69c1u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    for i in 0..runs {
        let mut data = seeds[next() % seeds.len()].clone();
        match i % 4 {
            0 => data = (0..next() % 512).map(|_| next() as u8).collect(),
            1 => data.truncate(next() % data.len()),
            2 => data.extend((0..next() % 16).map(|_| next() as u8)),
            _ => {
                for _ in 0..=next() % 4 {
                    let p = next() % data.len();
                    data[p] ^= 1 << (next() % 8);
                }
            }
        }
        check(&data);
    }
}

#[test]
fn fuzz_map_quests_and_profile() {
    fuzz_inputs(|data| {
        if let Some(m) = SaveFile::parse(data) {
            assert_eq!(m.try_encode().unwrap(), data);
        }
        if let Some(m) = SaveFile::decode(data) {
            assert_eq!(m.encode_encrypted(), data);
        }
        if let Some(q) = parse_quests(data) {
            assert_eq!(try_encode_quests(&q).unwrap(), data);
        }
        let _ = (parse_player(data), player_fields(data), dt_words(data));
        let patched = patch_player(data, 1, 2, 3);
        assert_eq!(patched.get(20..), data.get(20..));
    });
}

#[test]
fn fuzz_auxiliary_saves() {
    fuzz_inputs(|data| {
        let _ = (
            parse_inventory_save(data),
            parse_collections_save_with_flags(data),
        );
        if let Some((save, tail)) = parse_collections_save_with_tail(data) {
            let mut out = encode_collections_save(&save);
            out.extend(tail);
            assert_eq!(out, data);
        }
        if let Some(entries) = parse_new_achievements_states(data) {
            assert_eq!(encode_new_achievements_states(&entries), data);
        }
        if let Some(file) = BreedingFile::parse(data) {
            assert_eq!(file.encode(), data);
        }
    });
}
