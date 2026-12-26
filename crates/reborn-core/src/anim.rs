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
