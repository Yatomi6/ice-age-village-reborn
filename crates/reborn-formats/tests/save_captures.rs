use reborn_formats::collections::{
    encode_collections_save, encode_new_achievements, parse_collections_save,
    parse_new_achievements,
};
use reborn_formats::{breeding::BreedingFile, save::*, xor32};

#[test]
fn views_preserve_unrecognized_bytes() {
    let mut data: Vec<u8> = (0..HEADER_LEN as u8).collect();
    data.extend_from_slice(b"\x01\x00X\x00\x00\x00\x00");
    data.extend_from_slice(&[255, 255]);
    data.extend(2..18);
    data.extend([0; 7]);
    let mut map = SaveFile::parse(&data).unwrap();
    assert_eq!(map.header_words().unwrap()[5], 0x17161514);
    let block = map.header_block().unwrap();
    assert_eq!(block.words[0], 0x0b0a0908);
    assert_eq!(block.opaque, &data[24..104]);
    let state = map.objects[0].state();
    assert_eq!(state.word_0, -1);
    assert_eq!(state.word_2, 0x0302);
    assert_eq!(state.bytes_4, [4, 5, 6]);
    assert_eq!(state.timestamp_ms, 0x0e0d0c0b0a090807);
    assert_eq!(state.bytes_15, [15, 16, 17]);
    assert_eq!(map.encode(), data);
    map.header.truncate(103);
    assert!(map.header_words().is_none() && map.header_block().is_none());
    assert!(dt_words(&[0; 55]).is_none());
    let mut dt = [0; 56];
    dt[49] = 1;
    assert_eq!(dt_words(&dt).unwrap()[5], 1 << 56);
}

#[test]
fn profile_layout_and_patch_boundaries() {
    let mut data = [0xab; 1176];
    data[37..45].copy_from_slice(b"\x06\x00Player");
    for (i, n) in [(61, 6u16), (486, 10), (533, 7), (542, 7), (1100, 9)] {
        data[i..i + 2].copy_from_slice(&n.to_le_bytes());
    }
    data[63..69].copy_from_slice(b"Sample");
    data[239..243].copy_from_slice(&7u32.to_le_bytes());
    data[375..383].copy_from_slice(&999u64.to_le_bytes());
    data[649..653].copy_from_slice(&42u32.to_le_bytes());
    data[1085..1089].copy_from_slice(&123u32.to_le_bytes());
    let patched = patch_player(&data, 1, 2, 3);
    let fields = player_fields(&patched).unwrap();
    assert_eq!(fields.prefix, [0xabababab, 1, 0xabababab, 2, 3]);
    assert_eq!(fields.block.words[0], 7);
    assert_eq!(fields.timestamp_ms, 999);
    assert_eq!(fields.pair_649, [42, 0xabababab]);
    assert_eq!(fields.elapsed_ms, 123);
    assert_eq!(patched[20..], data[20..]);
    assert!(player_fields(&data[..1175]).is_none());
    data[61] = 5;
    assert!(player_fields(&data).is_none());
    assert_eq!(parse_player(&data).unwrap().name, "Sampl");
}

#[test]
#[ignore = "set REBORN_CAPTURE_DIR to the directory containing the original files"]
fn original_files() {
    let dir = std::path::PathBuf::from(std::env::var_os("REBORN_CAPTURE_DIR").unwrap());
    for name in [
        "IceAgeCollections",
        "IceAgeNewAchievements",
        "IceAgeMap",
        "IceAgePlayerVO",
        "IceAgeQuestStatuses",
        "IceAgeBreeding",
        "IceAgeDTData",
    ] {
        let disk = std::fs::read(dir.join(name)).unwrap();
        let data = xor32::decode(&disk);
        let rebuilt = match name {
            "IceAgeCollections" => {
                let mut out = encode_collections_save(&parse_collections_save(&data).unwrap());
                assert_eq!(out.len(), 927);
                assert!(data.get(927..) == Some(&[0; 9][..]));
                out.extend_from_slice(&data[927..]);
                out
            }
            "IceAgeNewAchievements" => {
                encode_new_achievements(&parse_new_achievements(&data).unwrap())
            }
            "IceAgeMap" => {
                let map = SaveFile::decode(&disk).unwrap();
                assert_eq!(map.objects.len(), 456);
                assert!(map.header_block().is_some());
                assert!(map.encode_encrypted() == disk);
                map.encode()
            }
            "IceAgePlayerVO" => {
                let profile = parse_player(&data).unwrap();
                assert_eq!(profile.name.len(), 6);
                let fields = player_fields(&data).unwrap();
                assert_eq!(fields.prefix[3..], fields.pair_649);
                patch_player(&data, profile.level, profile.xp, profile.acorns)
            }
            "IceAgeQuestStatuses" => encode_quests(&parse_quests(&data).unwrap()),
            "IceAgeBreeding" => BreedingFile::parse(&data).unwrap().encode(),
            "IceAgeDTData" => {
                let mut out = data[..2].to_vec();
                for value in dt_words(&data).unwrap() {
                    out.extend(value.to_le_bytes());
                }
                out.extend_from_slice(&data[50..]);
                out
            }
            _ => unreachable!(),
        };
        assert!(rebuilt == data, "{name} plaintext mismatch");
        assert!(xor32::encode(&rebuilt) == disk, "{name} encrypted mismatch");
    }
}
