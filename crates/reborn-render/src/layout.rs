/// Top-left origin, positive Y downwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub origin: [f32; 2],
    pub size: [f32; 2],
}

impl Rect {
    pub fn center(self) -> [f32; 2] {
        std::array::from_fn(|i| self.origin[i] + self.size[i] / 2.)
    }
}

/// Fixed landmarks from research/30 §5 (capture, ±2 px).
#[derive(Clone, Copy, Debug)]
pub enum Hud {
    TopBar,
    Vip,
    Badge,
    Goals,
    Stuff,
}

impl Hud {
    pub fn rect(self) -> Rect {
        let [x, y, right, bottom] = match self {
            Self::TopBar => [83., 0., 777., 44.],
            Self::Vip => [282., 7., 400., 37.],
            Self::Badge => [65., 439., 96., 469.],
            Self::Goals => [14., 442., 83., 511.],
            Self::Stuff => [854., 458., 923., 508.],
        };
        Rect {
            origin: [x, y],
            size: [right - x, bottom - y],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Viewport([f32; 2]);

impl Viewport {
    pub fn new(reference: [u32; 2], target: [u32; 2]) -> Option<Self> {
        if reference.contains(&0) || target.contains(&0) {
            return None;
        }
        Some(Self(std::array::from_fn(|i| {
            target[i] as f32 / reference[i] as f32
        })))
    }

    pub fn hud(target: [u32; 2]) -> Option<Self> {
        Self::new([938, 522], target)
    }

    pub fn project(self, rect: Rect) -> Rect {
        let scale = |p: [f32; 2]| [p[0] * self.0[0], p[1] * self.0[1]];
        Rect {
            origin: scale(rect.origin),
            size: scale(rect.size),
        }
    }
}

/// Linear clock with D2 quadratic ease-out. Slide is in reference pixels.
#[derive(Clone, Copy, Debug)]
pub struct Transition {
    pub duration_ms: u64,
    pub slide: [f32; 2],
}

impl Transition {
    /// Provisional D2 settings, research/30 §11 (low confidence).
    pub const PANEL: Self = Self {
        duration_ms: 220,
        slide: [0., 40.],
    };

    pub fn sample(self, elapsed_ms: u64, opening: bool) -> Effect {
        let fraction = if elapsed_ms >= self.duration_ms {
            1.
        } else {
            elapsed_ms as f32 / self.duration_ms as f32
        };
        let closed = if opening { 1. - fraction } else { fraction };
        let hidden = closed * closed;
        Effect {
            alpha: 1. - hidden,
            offset: self.slide.map(|v| v * hidden),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub alpha: f32,
    pub offset: [f32; 2],
}

impl Effect {
    pub const VISIBLE: Self = Self {
        alpha: 1.,
        offset: [0.; 2],
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_axes_and_empty_windows() {
        assert!(Viewport::hud([0, 522]).is_none());
        let v = Viewport::hud([1876, 522]).unwrap();
        assert_eq!(
            v.project(Hud::Goals.rect()),
            Rect {
                origin: [28., 442.],
                size: [138., 69.]
            }
        );
        assert_eq!(Hud::Stuff.rect().center(), [888.5, 483.]);
    }

    #[test]
    fn reversible_panel_and_instant_cut() {
        let t = Transition::PANEL;
        assert_eq!(
            t.sample(110, true),
            Effect {
                alpha: 0.75,
                offset: [0., 10.]
            }
        );
        assert_eq!(t.sample(55, true), t.sample(165, false));
        assert_eq!(t.sample(u64::MAX, false).alpha, 0.);
        assert_eq!(
            Transition {
                duration_ms: 0,
                ..t
            }
            .sample(0, true),
            Effect::VISIBLE
        );
    }
}
