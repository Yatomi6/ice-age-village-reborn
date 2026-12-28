//! Render-free BSPRITE sampling. Provenance and limits: research/32-rendu-animations.md.
use reborn_formats::bsprite::{AFrame, Anim, FModule};

/// Constructor default (0x8563cc, 0x167d230), in presumed milliseconds.
pub const DEFAULT_TICK_MS: u32 = 33;

/// Compact AFrame and ordinary FModule references (0x78b9a0, 0x78b684).
pub fn packed_index(low: u8, flags: u8) -> usize {
    usize::from(low) | (usize::from(flags >> 6) << 8)
}

/// Maps external transform codes to internal flags (0x85686c).
pub fn transform_flags(code: u8) -> Option<u8> {
    [0, 2, 1, 3, 5, 4, 7, 6].get(usize::from(code)).copied()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pose {
    pub rank: usize,
    /// Missing targets still consume time.
    pub frame: Option<usize>,
    pub step: AFrame,
    pub finished: bool,
}

impl Pose {
    /// Zero pivot, as used by 0x856964. Returns frame origin and internal flags.
    pub fn placement(
        self,
        origin: [f32; 2],
        scale: [f32; 2],
        sprite_scale: f32,
        parent: u8,
    ) -> ([f32; 2], u8) {
        let x = sprite_scale * (f32::from(self.step.x) * scale[0]);
        let y = sprite_scale * (f32::from(self.step.y) * scale[1]);
        (
            [
                origin[0] + if parent & 1 == 0 { x } else { -x },
                origin[1] + if parent & 2 == 0 { y } else { -y },
            ],
            parent ^ (self.step.flags & 15),
        )
    }
}

/// Relative top left before scaling, plus composed flags (0x78c64c).
/// Supply dimensions of the resolved module, after any remapping.
pub fn module_placement(module: FModule, [w, h]: [u16; 2], parent: u8) -> ([i32; 2], u8) {
    let x = i32::from(module.x);
    let y = i32::from(module.y);
    let dx = if parent & 1 == 0 {
        x
    } else {
        -x - i32::from(w)
    };
    let dy = if parent & 2 == 0 {
        y
    } else {
        -y - i32::from(h)
    };
    let offset = if parent & 4 == 0 {
        [dx, dy]
    } else {
        [-dy - i32::from(h), dx]
    };
    (offset, parent ^ (module.flags & 15))
}

/// Validated view over one animation in the sprite's shared AFrame table.
#[derive(Debug)]
pub struct Timeline<'a> {
    steps: &'a [AFrame],
    frame_count: usize,
    tick_ms: u64,
    cycle_ms: u64,
}

impl<'a> Timeline<'a> {
    /// Reject empty or invalid ranges and zero durations. The native reader
    /// keeps the low count byte and uses a signed start (0x78ad70, 0x78be48).
    pub fn new(anim: Anim, table: &'a [AFrame], frame_count: usize, tick_ms: u32) -> Option<Self> {
        let start = usize::try_from(anim.first_aframe as i16).ok()?;
        let count = usize::from(anim.aframe_count as u8);
        let steps = table.get(start..start + count)?;
        if steps.is_empty() || tick_ms == 0 || steps.iter().any(|s| s.time == 0) {
            return None;
        }
        let tick_ms = u64::from(tick_ms);
        let cycle_ms = steps.iter().map(|s| u64::from(s.time)).sum::<u64>() * tick_ms;
        Some(Self {
            steps,
            frame_count,
            tick_ms,
            cycle_ms,
        })
    }

    pub fn cycle_ms(&self) -> u64 {
        self.cycle_ms
    }

    /// Main player (0x8569e8), elapsed since restart at rank zero.
    /// Zero plays repeats forever. Finite playback holds its final pose.
    ///
    /// The result depends only on `elapsed_ms` and `plays`, never on how the
    /// caller's clock reached that instant, so 30, 60 and 120 frames per second
    /// give the same pose at the same elapsed time. Step intervals are half-open:
    /// at the exact sum of the durations the loop starts rank zero of the next
    /// cycle, and at exactly `plays * cycle_ms` finite playback marks `finished`
    /// on the last rank without changing it.
    pub fn sample(&self, elapsed_ms: u64, plays: u32) -> Pose {
        let finished = plays != 0 && elapsed_ms / self.cycle_ms >= u64::from(plays);
        let mut remaining = if finished {
            self.cycle_ms - 1
        } else {
            elapsed_ms % self.cycle_ms
        };
        for (rank, &step) in self.steps.iter().enumerate() {
            let duration = u64::from(step.time) * self.tick_ms;
            if remaining < duration {
                let index = packed_index(step.frame, step.flags);
                return Pose {
                    rank,
                    frame: (index < self.frame_count).then_some(index),
                    step,
                    finished,
                };
            }
            remaining -= duration;
        }
        unreachable!("remaining time is strictly below the validated cycle duration")
    }
}

/// For depth ordering use [crate::village::building_key], [crate::village::villager_key]
/// and [crate::village::insertion_index] on world coordinates before camera projection.
/// Runtime grid factors from 0x1986848..54, supplied by the caller.
#[derive(Debug, Clone, Copy)]
pub struct IsoGrid {
    pub half: [i32; 2],
    pub full: [i32; 2],
}

impl IsoGrid {
    /// Fractional cell path (0x65bfe4, 0x65c014).
    pub fn project(self, [x, y]: [f32; 2]) -> [i32; 2] {
        [
            ((x - y) * self.half[0] as f32) as i32,
            ((x + y) * self.half[1] as f32) as i32,
        ]
    }

    pub fn cell(self, [x, y]: [i32; 2]) -> Option<[i32; 2]> {
        if self.full.contains(&0) {
            return None;
        }
        let a = x as f32 / self.full[0] as f32;
        let b = y as f32 / self.full[1] as f32;
        Some([(a + b) as i32, (b - a) as i32])
    }
}

/// Camera transform (0x869bcc).
pub fn screen(world: [f32; 2], origin: [f32; 2], zoom: f32, anchor: [f32; 2]) -> [f32; 2] {
    std::array::from_fn(|i| (world[i] - origin[i]) * zoom + anchor[i])
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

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
    const SECOND: AFrame = AFrame {
        frame: 0,
        time: 1,
        x: 5,
        y: -6,
        flags: 0xc2,
    };
    /// Synthetic table: invalid row zero duration, then ranks 2 and 1 ticks.
    const TABLE: [AFrame; 3] = [AFrame { time: 0, ..FIRST }, FIRST, SECOND];
    const CYCLE_MS: u64 = 99;

    /// Observable pose: rank, frame index, end flag, placement and flags.
    fn observed(
        line: &Timeline<'_>,
        elapsed_ms: u64,
        plays: u32,
    ) -> (usize, Option<usize>, bool, [f32; 2], u8) {
        let pose = line.sample(elapsed_ms, plays);
        let (origin, flags) = pose.placement([10., 20.], [2., 3.], 0.5, 1);
        (pose.rank, pose.frame, pose.finished, origin, flags)
    }

    #[test]
    fn identical_instants_match_at_30_60_and_120_fps() {
        let line = Timeline::new(ANIM, &TABLE, 600, DEFAULT_TICK_MS).unwrap();
        assert_eq!(line.cycle_ms(), CYCLE_MS);
        // Every millisecond of two cycles plus the exact boundaries and their neighbours.
        let mut probes: Vec<u64> = (0..=2 * CYCLE_MS).collect();
        probes.extend([1, CYCLE_MS + 1, 2 * CYCLE_MS + 1]);
        probes.sort_unstable();
        probes.dedup();
        let reference: BTreeMap<u64, _> = probes
            .iter()
            .map(|&ms| (ms, observed(&line, ms, 2)))
            .collect();
        assert_eq!(reference[&0], (0, Some(511), false, [13., 26.], 4));
        assert_eq!(reference[&(CYCLE_MS - 1)], (1, None, false, [5., 11.], 3));
        // Exact loop boundary: rank zero of the next cycle, not the last tick of the old one.
        assert_eq!(reference[&CYCLE_MS], (0, Some(511), false, [13., 26.], 4));
        assert_eq!(
            reference[&(2 * CYCLE_MS - 1)],
            (1, None, false, [5., 11.], 3)
        );
        // Exact end of the second play: last pose held and marked finished.
        assert_eq!(reference[&(2 * CYCLE_MS)], (1, None, true, [5., 11.], 3));

        // Injected clock: the frame index alone fixes the elapsed time fed to sample.
        for fps in [30_u64, 60, 120] {
            let last = 2 * CYCLE_MS * fps / 1000;
            let mut shared = 0;
            for frame in 0..=last {
                let ms = frame * 1000 / fps;
                let Some(expected) = reference.get(&ms) else {
                    continue;
                };
                assert_eq!(observed(&line, ms, 2), *expected, "fps {fps} at {ms} ms");
                shared += 1;
            }
            assert!(shared > 0, "fps {fps} shares no probe instant");
        }
    }

    #[test]
    fn loop_and_end_events_never_precede_the_exact_boundary() {
        let line = Timeline::new(ANIM, &TABLE, 600, DEFAULT_TICK_MS).unwrap();
        const BOUNDARIES: [u64; 4] = [66, CYCLE_MS, 165, 2 * CYCLE_MS];
        for fps in [30_u64, 60, 120] {
            let last = 400 * fps / 1000;
            let mut previous = observed(&line, 0, 2);
            let mut next = 0;
            for frame in 1..=last {
                let ms = frame * 1000 / fps;
                let current = observed(&line, ms, 2);
                if (current.0, current.2) != (previous.0, previous.2) {
                    let boundary = BOUNDARIES[next];
                    assert!(
                        ms >= boundary,
                        "fps {fps} switched at {ms} ms before {boundary}"
                    );
                    assert!(
                        (frame - 1) * 1000 / fps < boundary,
                        "fps {fps} missed the first frame at {boundary} ms"
                    );
                    next += 1;
                }
                previous = current;
            }
            assert_eq!(next, BOUNDARIES.len(), "fps {fps}");
        }
    }

    #[test]
    fn plays_count_cycles_and_hold_the_last_pose() {
        let line = Timeline::new(ANIM, &TABLE, 600, DEFAULT_TICK_MS).unwrap();
        let rows = |plays| -> Vec<(u64, usize, bool)> {
            [0, 65, 66, 98, 99, 164, 165, 197, 198, 199, 296, 297]
                .into_iter()
                .map(|ms| {
                    let pose = line.sample(ms, plays);
                    (ms, pose.rank, pose.finished)
                })
                .collect()
        };
        // Instant playback: the first cycle ends at its own boundary, then holds rank one.
        assert_eq!(
            rows(1),
            [
                (0, 0, false),
                (65, 0, false),
                (66, 1, false),
                (98, 1, false),
                (99, 1, true),
                (164, 1, true),
                (165, 1, true),
                (197, 1, true),
                (198, 1, true),
                (199, 1, true),
                (296, 1, true),
                (297, 1, true),
            ]
        );
        // Two plays add exactly one cycle before the held pose.
        assert_eq!(
            rows(2),
            [
                (0, 0, false),
                (65, 0, false),
                (66, 1, false),
                (98, 1, false),
                (99, 0, false),
                (164, 0, false),
                (165, 1, false),
                (197, 1, false),
                (198, 1, true),
                (199, 1, true),
                (296, 1, true),
                (297, 1, true),
            ]
        );
        // Zero plays loops forever, including on exact boundaries.
        assert_eq!(
            rows(0),
            [
                (0, 0, false),
                (65, 0, false),
                (66, 1, false),
                (98, 1, false),
                (99, 0, false),
                (164, 0, false),
                (165, 1, false),
                (197, 1, false),
                (198, 0, false),
                (199, 0, false),
                (296, 1, false),
                (297, 0, false),
            ]
        );
        // Saturation: any huge elapsed time stays on the held pose.
        assert!(line.sample(u64::MAX, 1).finished);
        assert_eq!(line.sample(u64::MAX, 1).rank, 1);
    }

    #[test]
    fn injected_clock_and_restart_are_reproducible() {
        let line = Timeline::new(ANIM, &TABLE, 600, DEFAULT_TICK_MS).unwrap();
        // Fixed deltas from a synthetic clock, accumulated without a machine timer.
        let mut elapsed = 0_u64;
        for delta in [16_u64, 17, 33, 33, 33, 33, 7, 50] {
            elapsed += delta;
            let first = line.sample(elapsed, 3);
            assert_eq!(first, line.sample(elapsed, 3));
            let fresh = Timeline::new(ANIM, &TABLE, 600, DEFAULT_TICK_MS).unwrap();
            assert_eq!(first, fresh.sample(elapsed, 3));
            assert_eq!(observed(&line, elapsed, 3), observed(&fresh, elapsed, 3));
        }
        // Missing targets consume their time: rank one lasts 33 ms with no frame.
        let missing = line.sample(66, 0);
        assert_eq!(
            (missing.rank, missing.frame, missing.finished),
            (1, None, false)
        );
        assert_eq!(line.sample(98, 0).rank, 1);
        assert_eq!(line.sample(99, 0).rank, 0);
    }

    #[test]
    fn zero_duration_and_invalid_ranges_are_refused() {
        let build = |anim: Anim, table: &[AFrame], frames: usize, tick: u32| {
            Timeline::new(anim, table, frames, tick).map(|line| line.cycle_ms())
        };
        let valid = |time| AFrame { time, ..FIRST };
        let two = [valid(2), valid(1)];
        let anim = Anim {
            first_aframe: 0,
            aframe_count: 2,
        };
        // Baseline and tick scaling.
        assert_eq!(build(anim, &two, 1, 1), Some(3));
        assert_eq!(build(anim, &two, 1, 33), Some(99));
        // A zero duration anywhere in the selected range refuses the animation.
        for table in [
            [valid(0), valid(1)],
            [valid(2), valid(0)],
            [valid(0), valid(0)],
        ] {
            assert_eq!(build(anim, &table, 1, 33), None);
        }
        // Zero tick, empty range, negative start and out-of-table ranges.
        assert_eq!(build(anim, &two, 1, 0), None);
        assert_eq!(
            build(
                Anim {
                    first_aframe: 0,
                    aframe_count: 0
                },
                &two,
                1,
                33
            ),
            None
        );
        assert_eq!(
            build(
                Anim {
                    first_aframe: u16::MAX,
                    aframe_count: 1
                },
                &two,
                1,
                33
            ),
            None
        );
        assert_eq!(
            build(
                Anim {
                    first_aframe: 1,
                    aframe_count: 2
                },
                &two,
                1,
                33
            ),
            None
        );
        // The low count byte is kept and the signed start is bounded.
        assert_eq!(
            build(
                Anim {
                    first_aframe: 1,
                    aframe_count: 257
                },
                &TABLE,
                1,
                33
            ),
            Some(66)
        );
    }
}
