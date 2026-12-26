// The coordinator owns lib.rs. Exercise the exact module until it is exported.
#[path = "../src/village.rs"]
mod village;

use village::{insertion_index, Bounds::*, Grid, Mask::*, Rect};

fn cell(x: i32, y: i32) -> Rect {
    Rect {
        x,
        y,
        width: 1,
        height: 1,
    }
}

#[test]
fn dimensions_and_edges() {
    assert!(Grid::new(-1, 0, vec![]).is_none());
    assert!(Grid::new(2, 3, vec![1; 5]).is_none());
    let g = Grid::new(3, 2, vec![1; 6]).unwrap();
    let mask = Object(0);
    assert!(!g.blocked(cell(2, 1), mask, Strict));
    assert!(!g.blocked(
        Rect {
            width: 0,
            height: 0,
            ..cell(3, 2)
        },
        mask,
        Strict
    ));
    for r in [
        cell(-1, 0),
        cell(0, -1),
        cell(3, 0),
        cell(0, 2),
        cell(i32::MAX, 0),
        Rect {
            width: u32::MAX,
            ..cell(1, 1)
        },
    ] {
        assert!(g.blocked(r, mask, Strict));
        assert!(!g.blocked(r, mask, Clip));
    }
}

#[test]
fn updates_clip_and_keep_unrelated_bits() {
    let mut g = Grid::new(3, 2, vec![0x401; 6]).unwrap();
    let r = Rect {
        width: 3,
        height: 2,
        ..cell(-1, 1)
    };
    g.release(r, 0x400);
    g.occupy(r, 2);
    g.occupy(r, 2);
    g.occupy(cell(1, 1), 0x40);
    assert_eq!(g.cells(), &[0x401, 0x401, 0x401, 2, 0x42, 0x401]);
    g.release(r, 2);
    assert_eq!(g.cells(), &[0x401, 0x401, 0x401, 1, 0x40, 0x401]);
    assert!(g.blocked(r, Object(0x40), Clip));
    assert!(!g.blocked(r, Object(0), Clip));
}

#[test]
fn override_replaces_common_bits_but_never_skips_strict_bounds() {
    for bit in 0..32 {
        let word = 1u32 << bit;
        let g = Grid::new(1, 1, vec![word]).unwrap();
        assert_eq!(g.blocked(cell(0, 0), Object(0), Strict), word & 0x606 != 0);
        assert!(g.blocked(cell(0, 0), Override(word), Strict));
        assert!(!g.blocked(cell(0, 0), Override(0), Strict));
        assert!(g.blocked(cell(1, 0), Override(0), Strict));
    }
}

#[test]
fn ranked_search_matches_column_probes() {
    for bits in 0..64 {
        let g = Grid::new(
            3,
            2,
            (0..6)
                .map(|k| if bits & (1 << k) == 0 { 1 } else { 2 })
                .collect(),
        )
        .unwrap();
        for x in -2..=3 {
            for y in -1..=2 {
                for limit in 0..=3 {
                    let mut expected = None;
                    'probe: for i in 0..limit {
                        for j in 0..=limit {
                            for (a, b, guard) in [
                                (x + i, y + j, x + j),
                                (x - i, y + j, x + j),
                                (x + i, y - j, y - j),
                                (x - i, y - j, y - j),
                            ] {
                                if guard >= 0 && !g.blocked(cell(a, b), Object(0), Strict) {
                                    expected = Some((a, b));
                                    break 'probe;
                                }
                            }
                        }
                    }
                    assert_eq!(g.first_free(cell(x, y), Object(0), limit as u32), expected);
                }
            }
        }
    }
}

#[test]
fn entire_footprint_must_fit() {
    let g = Grid::new(3, 2, vec![1, 1, 1, 2, 1, 1]).unwrap();
    let r = Rect {
        width: 2,
        height: 2,
        ..cell(0, 0)
    };
    assert_eq!(g.first_free(r, Object(0), 1), None);
    assert_eq!(g.first_free(r, Object(0), 2), Some((1, 0)));
    assert_eq!(
        g.first_free(
            Rect {
                width: u32::MAX,
                ..r
            },
            Object(0),
            2
        ),
        None
    );
}

#[test]
fn insert_before_equal_signed_keys_in_a_layer() {
    assert_eq!(insertion_index(&[], 0), 0);
    let keys = [-4, -1, -1, 7];
    assert_eq!(insertion_index(&keys, -1), 1);
    assert_eq!(insertion_index(&keys, i32::MIN), 0);
    assert_eq!(insertion_index(&keys, i32::MAX), 4);
}

#[test]
fn signed_depth_buckets_and_priority() {
    use village::villager_key;
    assert_eq!(villager_key(0, -129.0, 0.0), -1);
    assert_eq!(villager_key(0, -128.9, 0.0), 0);
    assert_eq!(villager_key(0, 127.9, 0.0), 0);
    assert_eq!(villager_key(0, 128.0, -1.9), -4095);
    assert_eq!(villager_key(-1, 0.0, 0.0), -(1 << 24));
    assert_eq!(villager_key(128, 0.0, 0.0), i32::MIN);
}

#[test]
fn building_offsets_precede_projection_and_sentinel_is_specific() {
    use village::building_key;
    let key = |p| building_key(p, (2, 1), (0.5, -0.25), (80, 2));
    assert_eq!(key(-1), 0);
    assert_eq!(key(1), (1 << 24) + (6 << 12) + 1);
}
