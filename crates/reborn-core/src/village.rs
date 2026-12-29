//! Pure village rules. See research/26-village-rules.md for ARM64 sources.
//! Dimensions, object masks and layer keys come from the caller.

use std::ops::Range;

const EMPTY: u32 = 1;
const COMMON_BLOCKERS: u32 = 0x606;

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug)]
pub enum Mask {
    Object(u32),
    Override(u32),
}

#[derive(Clone, Copy, Debug)]
pub enum Bounds {
    Strict,
    Clip,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    width: i32,
    height: i32,
    cells: Vec<u32>,
}

fn clip(start: i32, size: u32, bound: i32) -> Range<i32> {
    start.max(0)..start.saturating_add_unsigned(size).min(bound)
}

impl Grid {
    /// Reject negative dimensions or storage inconsistent with the row stride.
    pub fn new(width: i32, height: i32, cells: Vec<u32>) -> Option<Self> {
        let len = usize::try_from(width)
            .ok()?
            .checked_mul(usize::try_from(height).ok()?)?;
        (len == cells.len()).then_some(Self {
            width,
            height,
            cells,
        })
    }

    pub fn cells(&self) -> &[u32] {
        &self.cells
    }

    fn indices(&self, rect: Rect) -> impl Iterator<Item = usize> + use<> {
        let stride = self.width as usize;
        let xs = clip(rect.x, rect.width, self.width);
        let mut ys = clip(rect.y, rect.height, self.height);
        if xs.is_empty() {
            ys.end = ys.start;
        }
        ys.flat_map(move |y| xs.clone().map(move |x| y as usize * stride + x as usize))
    }

    /// The original marks bits, without counting overlapping owners.
    pub fn occupy(&mut self, rect: Rect, mask: u32) {
        for i in self.indices(rect) {
            let word = self.cells[i] | mask;
            self.cells[i] = if word > EMPTY { word & !EMPTY } else { word };
        }
    }

    pub fn release(&mut self, rect: Rect, mask: u32) {
        for i in self.indices(rect) {
            self.cells[i] = (self.cells[i] & !mask).max(EMPTY);
        }
    }

    pub fn blocked(&self, rect: Rect, mask: Mask, bounds: Bounds) -> bool {
        if matches!(bounds, Bounds::Strict)
            && (rect.x < 0
                || rect.y < 0
                || i64::from(rect.x) + i64::from(rect.width) > i64::from(self.width)
                || i64::from(rect.y) + i64::from(rect.height) > i64::from(self.height))
        {
            return true;
        }
        let bits = match mask {
            Mask::Object(bits) => bits | COMMON_BLOCKERS,
            Mask::Override(bits) => bits,
        };
        self.indices(rect).any(|i| self.cells[i] & bits != 0)
    }

    /// 0x65d4f0. Supply the resolved limit. Bound work by the grid even for
    /// distant origins by ranking legal anchors in the original probe order.
    pub fn first_free(&self, rect: Rect, mask: Mask, limit: u32) -> Option<(i32, i32)> {
        if limit == 0 {
            return None;
        }
        let max_x = self.width - i32::try_from(rect.width).ok()?;
        let max_y = self.height - i32::try_from(rect.height).ok()?;
        let mut best = None;
        for x in 0..=max_x {
            let i = x.abs_diff(rect.x);
            if i >= limit {
                continue;
            }
            for y in 0..=max_y {
                let j = y.abs_diff(rect.y);
                // The positive-y probes also test origin.x + j. At j=0
                // the negative-y probes still visit the same coordinate.
                if j > limit || (y > rect.y && rect.x.saturating_add_unsigned(j) < 0) {
                    continue;
                }
                let rank = (i, j, y < rect.y, x < rect.x);
                if best.is_none_or(|(old, _)| rank < old)
                    && !self.blocked(Rect { x, y, ..rect }, mask, Bounds::Strict)
                {
                    best = Some((rank, (x, y)));
                }
            }
        }
        best.map(|(_, point)| point)
    }
}

/// 0x52fd10. Keys must already be ordered within one layer.
pub fn insertion_index(keys: &[i32], key: i32) -> usize {
    keys.partition_point(|&existing| existing < key)
}

/// 0x71c298 and 0x4a4cc8. Projected coordinates, with signed rounding
/// of the horizontal component. The ARM64 operations use 32-bit registers.
pub fn villager_key(priority: i32, x: f32, y: f32) -> i32 {
    let column = (x as i32).wrapping_add(128) >> 8;
    (priority << 24)
        .wrapping_add((y as i32) << 12)
        .wrapping_add(column)
}

/// 0x73dd6c. Building, Producer, ResourceElement and Road share this slot.
pub fn building_key(
    priority: i32,
    cell: (i16, i16),
    offset: (f32, f32),
    factors: (i32, i32),
) -> i32 {
    if priority == -1 {
        return 0;
    }
    let u = f32::from(cell.0) + offset.0;
    let v = f32::from(cell.1) + offset.1;
    villager_key(
        priority,
        (u - v) * factors.0 as f32,
        (u + v) * factors.1 as f32,
    )
}

impl Grid {
    /// 004da8c4, 00531dc4 puis 004d692c. Voir research/81.
    pub fn market_anchor(&self, mut rect: Rect, mask: Mask) -> Option<(i32, i32)> {
        let xmax = self.width.checked_sub(i32::try_from(rect.width).ok()?)?;
        let ymax = self.height.checked_sub(i32::try_from(rect.height).ok()?)?;
        if xmax < 0 || ymax < 0 || rect.width == 0 || rect.height == 0 {
            return None;
        }
        let x0 = rect.x.clamp(0, xmax);
        let y0 = rect.y.clamp(0, ymax);
        let mut nearest = None;
        for x in 0..=xmax {
            for y in 0..=ymax {
                let d = i64::from(x - x0).pow(2) + i64::from(y - y0).pow(2);
                if nearest.is_none_or(|(best, _, _)| d < best)
                    && !self.blocked(Rect { x, y, ..rect }, Mask::Override(0x400), Bounds::Strict)
                {
                    nearest = Some((d, x, y));
                }
            }
        }
        let (_, x, y) = nearest?;
        rect.x = x;
        rect.y = y;
        let limit = (rect.width.max(rect.height) + 1).max(4);
        if let Some((x, y)) = self.first_free(rect, mask, limit) {
            rect.x = x;
            rect.y = y;
        }
        self.first_free(rect, mask, 100)
    }
}

#[cfg(test)]
mod market_tests {
    use super::*;
    #[test]
    fn unlocked_anchor_uses_x_first_and_collision_search_runs_again() {
        let mut grid = Grid::new(12, 12, vec![0x401; 144]).unwrap();
        let r = Rect {
            x: 5,
            y: 5,
            width: 1,
            height: 1,
        };
        let m = Mask::Object(0x46);
        assert_eq!(grid.market_anchor(r, m), None);
        for x in [4, 6] {
            grid.release(Rect { x, ..r }, 0x400);
        }
        assert_eq!(grid.market_anchor(r, m), Some((4, 5)));
        grid.occupy(Rect { x: 4, ..r }, 2);
        grid.occupy(Rect { x: 6, ..r }, 2);
        grid.release(Rect { x: 11, ..r }, 0x400);
        assert_eq!(grid.market_anchor(r, m), Some((11, 5)));
    }
}
