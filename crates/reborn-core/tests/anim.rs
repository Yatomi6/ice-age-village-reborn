use reborn_core::{anim::*, village};
use reborn_formats::bsprite::{AFrame, Anim, FModule};

const ANIM: Anim = Anim {
    first_aframe: 1,
    aframe_count: 2,
};
const FIRST: AFrame = AFrame {
    frame: 255,
    time: 2,
    x: -3,
    y: 4,
    flags: 0x45,
};
const TABLE: [AFrame; 3] = [
    AFrame { time: 0, ..FIRST },
    FIRST,
    AFrame {
        time: 1,
        frame: 0,
        flags: 0xc0,
        ..FIRST
    },
];

#[test]
fn boundaries_repeats_and_resume() {
    let line = Timeline::new(ANIM, &TABLE, 600, DEFAULT_TICK_MS).unwrap();
    assert_eq!(line.cycle_ms(), 99);
    for (ms, rank, done) in [
        (0, 0, false),
        (65, 0, false),
        (66, 1, false),
        (98, 1, false),
        (99, 0, false),
        (165, 1, false),
        (197, 1, false),
        (198, 1, true),
        (u64::MAX, 1, true),
    ] {
        let pose = line.sample(ms, 2);
        assert_eq!((pose.rank, pose.finished), (rank, done));
        assert_eq!(pose.frame, if rank == 0 { Some(511) } else { None });
    }
    assert!(line.sample(99, 1).finished);
    let restored = Timeline::new(ANIM, &TABLE, 600, DEFAULT_TICK_MS).unwrap();
    assert_eq!(restored.sample(u64::MAX, 0), line.sample(u64::MAX % 99, 0));
    assert_eq!(restored.sample(99, 0), line.sample(0, 0));
}

#[test]
fn native_count_and_invalid_inputs() {
    let build = |first_aframe, aframe_count, tick| {
        Timeline::new(
            Anim {
                first_aframe,
                aframe_count,
            },
            &TABLE,
            1,
            tick,
        )
    };
    assert_eq!(build(1, 257, 7).unwrap().cycle_ms(), 14);
    for (start, count, tick) in [(1, 256, 1), (0, 2, 1), (2, 2, 1), (65535, 1, 1), (1, 2, 0)] {
        assert!(build(start, count, tick).is_none());
    }
}

#[test]
fn parent_flags_act_before_local_flags() {
    let pose = Timeline::new(ANIM, &TABLE, 600, 1).unwrap().sample(0, 1);
    assert_eq!(
        pose.placement([10., 20.], [2., 3.], 0.5, 1),
        ([13., 26.], 4)
    );
    let m = FModule {
        module: 255,
        x: 2,
        y: -3,
        flags: 0xc2,
    };
    assert_eq!(packed_index(m.module, m.flags), 1023);
    for (parent, offset) in [
        [2, -3],
        [-7, -3],
        [2, -4],
        [-7, -4],
        [-4, 2],
        [-4, -7],
        [-3, 2],
        [-3, -7],
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            module_placement(m, [5, 7], parent as u8),
            (offset, parent as u8 ^ 2)
        );
    }
    assert_eq!(transform_flags(4), Some(5));
    assert_eq!(transform_flags(8), None);
}

#[test]
fn projection_camera_and_signed_order() {
    let grid = IsoGrid {
        half: [8, 4],
        full: [16, 8],
    };
    let world = grid.project([2., 5.]);
    assert_eq!(world, [-24, 28]);
    assert_eq!(grid.cell(world), Some([2, 5]));
    assert_eq!(grid.cell([-15, 0]), Some([0, 0]));
    assert_eq!(screen([-24., 28.], [-4., 8.], 1.5, [100., 50.]), [70., 80.]);
    let key = village::building_key(0, (2, 5), (0., 0.), (grid.half[0], grid.half[1]));
    assert_eq!(
        key,
        village::villager_key(0, world[0] as f32, world[1] as f32)
    );
    assert_eq!(village::insertion_index(&[-5, key, key], key), 1);
}
