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
    /// 004da8c4 (borne, 00531dc4 puis 0065d4f0), appelée par 004d68c0 et
    /// 00498d84, suivie du second 0065d4f0 de limite 100. Voir research/81
    /// et research/97.
    pub fn market_anchor(&self, rect: Rect, mask: Mask) -> Option<(i32, i32)> {
        self.first_free(self.placement_anchor(rect, mask)?, mask, 100)
    }

    /// 004ad490 et 004ad5b8 ne relancent pas la seconde recherche du marché.
    pub fn placement_anchor(&self, mut rect: Rect, mask: Mask) -> Option<Rect> {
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
        // 00531dc4 renvoie l'origine bornée quand aucune empreinte n'est
        // libre de 0x400 ; la recherche de collision enchaîne ensuite.
        let (x, y) = nearest.map_or((x0, y0), |(_, x, y)| (x, y));
        rect.x = x;
        rect.y = y;
        let limit = (rect.width.max(rect.height) + 1).max(4);
        if let Some((x, y)) = self.first_free(rect, mask, limit) {
            rect.x = x;
            rect.y = y;
        }
        Some(rect)
    }

    /// 0073b570(modèle, 1) puis 0065d178.
    pub fn can_place(&self, rect: Rect, bits: u32) -> bool {
        let strict = if bits & 4 != 0 { bits | 0x10 } else { bits };
        !self.blocked(rect, Mask::Object(strict), Bounds::Strict)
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

#[cfg(test)]
mod placement_tests {
    use super::*;

    // Masque 00665054/0073b570 d'un modèle de type 0 (ani_sloth).
    const WALL: Mask = Mask::Object(0x46);

    fn cell(x: i32, y: i32) -> Rect {
        Rect {
            x,
            y,
            width: 1,
            height: 1,
        }
    }

    /// 0065d4f0 : i de 0 à limite exclu, j de 0 à limite inclus, ordre
    /// (+i,+j), (-i,+j), (+i,-j), (-i,-j). Colonne privilégiée, sans
    /// minimiser la distance (research/26).
    #[test]
    fn probe_order_visits_column_first_then_positive_side() {
        let mut grid = Grid::new(12, 12, vec![0x46; 144]).unwrap();
        let origin = cell(5, 5);
        assert_eq!(grid.first_free(origin, WALL, 4), None);
        // Même i, j = 1 : +j avant -j.
        let mut g = grid.clone();
        g.release(cell(5, 6), 0x46);
        g.release(cell(5, 4), 0x46);
        assert_eq!(g.first_free(origin, WALL, 4), Some((5, 6)));
        // Même j : +i avant -i.
        let mut g = grid.clone();
        g.release(cell(6, 5), 0x46);
        g.release(cell(4, 5), 0x46);
        assert_eq!(g.first_free(origin, WALL, 4), Some((6, 5)));
        // i croissant passe avant j croissant.
        let mut g = grid.clone();
        g.release(cell(5, 4), 0x46);
        g.release(cell(6, 5), 0x46);
        assert_eq!(g.first_free(origin, WALL, 4), Some((5, 4)));
    }

    /// Limite nulle, i exclu et j inclus.
    #[test]
    fn search_limit_is_exclusive_in_i_and_inclusive_in_j() {
        let mut grid = Grid::new(12, 12, vec![0x46; 144]).unwrap();
        let origin = cell(5, 5);
        grid.release(cell(6, 5), 0x46);
        assert_eq!(grid.first_free(origin, WALL, 0), None);
        assert_eq!(grid.first_free(origin, WALL, 1), None);
        assert_eq!(grid.first_free(origin, WALL, 2), Some((6, 5)));
        let mut grid = Grid::new(12, 12, vec![0x46; 144]).unwrap();
        grid.release(cell(5, 8), 0x46);
        assert_eq!(grid.first_free(origin, WALL, 3), Some((5, 8)));
        assert_eq!(grid.first_free(origin, WALL, 2), None);
    }

    /// Mode strict : l'empreinte hors grille est bloquée (0065d178).
    #[test]
    fn strict_bounds_reject_a_footprint_outside_the_grid() {
        let grid = Grid::new(10, 10, vec![1; 100]).unwrap();
        let rect = Rect {
            x: 8,
            y: 8,
            width: 3,
            height: 3,
        };
        assert!(grid.blocked(rect, WALL, Bounds::Strict));
        assert!(!grid.blocked(rect, WALL, Bounds::Clip));
        assert_eq!(grid.first_free(rect, WALL, 4), Some((7, 7)));
    }

    /// 00531dc4 : balayage x puis y, minimum strict, bit 0x400 seul.
    #[test]
    fn nearest_cell_keeps_the_first_minimum_across_a_tie() {
        let mut grid = Grid::new(12, 12, vec![0x401; 144]).unwrap();
        grid.release(
            Rect {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            },
            0x400,
        );
        grid.release(
            Rect {
                x: 2,
                y: 2,
                width: 2,
                height: 2,
            },
            0x400,
        );
        // (1,1) et (2,2) sont à distance 1 de (1,2) : x le plus petit gagne.
        assert_eq!(grid.market_anchor(cell(1, 2), WALL), Some((1, 1)));
    }

    /// Grille du profil neuf : 98 x 98 à 0x401, deux parcelles ouvertes en
    /// (0,0) et (7,0). 004bba68 les libère sur 7 x 7 ; 004c743c les reprend
    /// avec l'empreinte du modèle (99,0), 7 x 14 (`0068455c`, research 126),
    /// donc la zone ouverte descend jusqu'à `y = 13`.
    fn fresh_profile(parcel: (u32, u32)) -> Grid {
        let mut grid = Grid::new(98, 98, vec![0x401; 98 * 98]).unwrap();
        for (x, y) in [(0, 0), (7, 0)] {
            grid.release(
                Rect {
                    x,
                    y,
                    width: parcel.0,
                    height: parcel.1,
                },
                0x400,
            );
        }
        grid.occupy(
            Rect {
                x: 4,
                y: 3,
                width: 3,
                height: 3,
            },
            0x46,
        );
        // env_tree_m (0, 0), env_tree_balls (1, 2) et env_tree_s (0, 10).
        grid.occupy(cell(0, 0), 0x46);
        grid.occupy(cell(1, 2), 0x46);
        grid.occupy(cell(0, 10), 0x46);
        for y in 3..=6 {
            grid.occupy(cell(7, y), 0x802);
        }
        for x in 0..=7 {
            grid.occupy(cell(x, 6), 0x802);
        }
        grid
    }

    /// Départ (4, 7) : 00497504 lit le centre caméra DAT_019ac348, que
    /// 00552ddc remplit avec l'ancre du village (-56, 147) quand le panneau
    /// 0x0d s'ouvre avec le compteur à zéro. Cible ani_sloth 4 x 4.
    /// C'est la case de `ani_sloth` dans la sauvegarde d'origine.
    #[test]
    fn fresh_profile_replay_proposes_4_7() {
        let grid = fresh_profile((7, 14));
        let target = Rect {
            x: 4,
            y: 7,
            width: 4,
            height: 4,
        };
        // 00531dc4 garde l'origine (distance nulle) et 0065d4f0 la valide.
        assert_eq!(grid.market_anchor(target, WALL), Some((4, 7)));
    }

    /// Les quatre cases « en dessous à gauche de la peinture » de la consigne
    /// (`(4,4)`, `(3,5)`, `(4,5)`, `(5,5)`) ne sont jamais rendues : leur
    /// empreinte 4 x 4 recouvre le mur `(4..6, 3..5)` ou les routes.
    #[test]
    fn the_four_candidates_are_never_proposed() {
        let grid = fresh_profile((7, 14));
        let mut seen = std::collections::BTreeSet::new();
        for y in -20..25 {
            for x in -20..25 {
                let rect = Rect {
                    x,
                    y,
                    width: 4,
                    height: 4,
                };
                if let Some(found) = grid.market_anchor(rect, WALL) {
                    seen.insert(found);
                }
            }
        }
        for candidate in [(4, 4), (3, 5), (4, 5), (5, 5)] {
            assert!(!seen.contains(&candidate), "{candidate:?} rendu");
        }
        assert!(seen.contains(&(4, 7)));
    }

    /// Masque effectif de 0065d0d4 : `masque | 0x606` (assembleur
    /// 0x0065d0fc / 0x0065d110, `mov w8, #0x606` puis `orr w8, w3, w8`).
    /// `0x606` contient `0x400`, donc une case dont le bit `0x400` n'a pas
    /// été effacé est toujours refusée : toute case rendue reste dans la
    /// zone ouverte par 004bba68 (7 x 7) puis 004c743c (7 x 14), soit
    /// `x ∈ [0, 13]`, `y ∈ [0, 13]`. Voir research/142.
    #[test]
    fn fresh_profile_stays_inside_the_opened_parcels() {
        let grid = fresh_profile((7, 14));
        // Départs : ancre du village (4,7), cadrage du panneau (-18,-12),
        // centre de la grille, coins, et le voisinage de la cible.
        let starts = [
            (4, 7),
            (-18, -12),
            (0, 0),
            (2, 2),
            (11, 5),
            (94, 94),
            (-5, 40),
            (40, -5),
            (4, 8),
            (3, 9),
        ];
        for (x, y) in starts {
            let rect = Rect {
                x,
                y,
                width: 4,
                height: 4,
            };
            let found = grid.market_anchor(rect, WALL);
            if let Some((x, y)) = found {
                assert!(
                    y <= 13,
                    "départ ({}, {}) → case ({}, {})",
                    rect.x,
                    rect.y,
                    x,
                    y
                );
                assert!(
                    x <= 13,
                    "départ ({}, {}) → case ({}, {})",
                    rect.x,
                    rect.y,
                    x,
                    y
                );
            }
        }
    }

    /// 004d68c0 relance 0065d4f0 avec la limite 100 quand la première passe
    /// échoue : la seconde parcelle reste atteignable.
    #[test]
    fn second_search_uses_limit_100_when_the_first_fails() {
        let mut grid = Grid::new(98, 98, vec![0x401; 98 * 98]).unwrap();
        grid.release(
            Rect {
                x: 0,
                y: 0,
                width: 7,
                height: 7,
            },
            0x400,
        );
        grid.occupy(
            Rect {
                x: 3,
                y: 0,
                width: 4,
                height: 7,
            },
            0x46,
        );
        grid.occupy(
            Rect {
                x: 0,
                y: 3,
                width: 3,
                height: 4,
            },
            0x46,
        );
        grid.release(
            Rect {
                x: 20,
                y: 20,
                width: 7,
                height: 7,
            },
            0x400,
        );
        let target = Rect {
            x: 4,
            y: 7,
            width: 4,
            height: 4,
        };
        assert_eq!(grid.market_anchor(target, WALL), Some((20, 20)));
    }
}
