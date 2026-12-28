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
pub struct Viewport {
    reference: [f32; 2],
    scale: [f32; 2],
    offset: [f32; 2],
}

impl Viewport {
    pub fn new(reference: [u32; 2], target: [u32; 2]) -> Option<Self> {
        if reference.contains(&0) || target.contains(&0) {
            return None;
        }
        Some(Self {
            reference: reference.map(|v| v as f32),
            scale: std::array::from_fn(|i| target[i] as f32 / reference[i] as f32),
            offset: [0.0; 2],
        })
    }

    pub fn hud(target: [u32; 2]) -> Option<Self> {
        if target.contains(&0) {
            return None;
        }
        let scale = (target[0] as f32 / 938.0).min(target[1] as f32 / 522.0);
        let used = [938.0 * scale, 522.0 * scale];
        Some(Self {
            reference: [938.0, 522.0],
            scale: [scale; 2],
            offset: [
                (target[0] as f32 - used[0]) * 0.5,
                (target[1] as f32 - used[1]) * 0.5,
            ],
        })
    }

    pub fn project(self, rect: Rect) -> Rect {
        Rect {
            origin: std::array::from_fn(|i| self.offset[i] + rect.origin[i] * self.scale[i]),
            size: std::array::from_fn(|i| rect.size[i] * self.scale[i]),
        }
    }

    /// Inverse de [`Viewport::project`], restreinte au canevas de référence :
    /// les bandes de letterbox (hors canevas) sont rejetées.
    ///
    /// La tolérance d'un demi-point physique par axe absorbe l'arrondi f32 du
    /// bord. Sans elle, un point projeté exactement sur le bord du canevas —
    /// cas des hitboxes à bornes incluses (`village_hit`, `663...`) — retombait
    /// juste au-delà de la référence et était rejeté : à 1024×768, `y = 522`
    /// donne `522.00006` et `unproject` rendait `None` pour toute la rangée
    /// basse. Le résultat est borné au canevas, donc l'erreur aller-retour
    /// reste inférieure à un point physique.
    pub fn unproject(self, point: [f32; 2]) -> Option<[f32; 2]> {
        let point: [f32; 2] = std::array::from_fn(|i| (point[i] - self.offset[i]) / self.scale[i]);
        let tolerance: [f32; 2] = std::array::from_fn(|i| 0.5 / self.scale[i]);
        (0..2)
            .all(|i| point[i] >= -tolerance[i] && point[i] <= self.reference[i] + tolerance[i])
            .then(|| std::array::from_fn(|i| point[i].clamp(0., self.reference[i])))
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
                origin: [483., 442.],
                size: [69., 69.]
            }
        );
        assert_eq!(Hud::Stuff.rect().center(), [888.5, 483.]);
    }

    #[test]
    fn hud_fits_uniformly_and_rejects_letterbox_clicks() {
        let view = Viewport::hud([1280, 720]).unwrap();
        let projected = view.project(Hud::Goals.rect());
        assert_eq!(projected.size[0], projected.size[1]);
        let scale = 1280.0 / 938.0;
        assert!((projected.origin[0] - 14.0 * scale).abs() < 0.001);
        assert!(
            (projected.origin[1] - (720.0 - 522.0 * scale) * 0.5 - 442.0 * scale).abs() < 0.001
        );
        assert_eq!(view.unproject([640., 0.]), None);
        let reference = view.unproject(projected.center()).unwrap();
        assert!((reference[0] - 48.5).abs() < 0.001);
        assert!((reference[1] - 476.5).abs() < 0.001);
    }

    /// Résolutions utiles de la fiche GEO01 (recherche 30 §5, 65 §1).
    const WINDOWS: [[u32; 2]; 4] = [[938, 522], [1168, 730], [1280, 720], [1024, 768]];

    /// Carré de côté nul : projette un point de référence en pixels.
    fn project_point(view: Viewport, point: [f32; 2]) -> [f32; 2] {
        view.project(Rect {
            origin: point,
            size: [0., 0.],
        })
        .origin
    }

    #[test]
    fn hud_coins_center_and_resize_round_trip_under_one_physical_pixel() {
        for window in WINDOWS {
            let view = Viewport::hud(window).unwrap();
            let scale = view.scale;
            // Coins, centre, bord bas et bord droit (bornes incluses).
            for reference in [
                [0., 0.],
                [938., 0.],
                [0., 522.],
                [938., 522.],
                [469., 261.],
                [937., 521.],
            ] {
                let physical = project_point(view, reference);
                let back = view
                    .unproject(physical)
                    .unwrap_or_else(|| panic!("{reference:?} rejeté à {window:?}"));
                for axis in 0..2 {
                    // Erreur aller-retour en pixels physiques (< 1 px).
                    assert!(
                        (back[axis] - reference[axis]).abs() * scale[axis] < 1.0,
                        "{window:?} {reference:?} axe {axis} : {back:?}"
                    );
                    let again = project_point(view, back)[axis];
                    assert!((again - physical[axis]).abs() < 1.0);
                }
            }
            // Un même rectangle de référence retombe sur ses hitboxes après
            // redimensionnement (centre du bouton GOALS).
            let goals = Hud::Goals.rect();
            let centre = view.unproject(view.project(goals).center()).unwrap();
            for axis in 0..2 {
                assert!((centre[axis] - goals.center()[axis]).abs() * scale[axis] < 1.0);
            }
        }
    }

    #[test]
    fn wide_window_side_bands_and_outer_box_are_rejected() {
        // 1400×600 : rapport plus large que 938×522 → bandes latérales.
        let view = Viewport::hud([1400, 600]).unwrap();
        let scale = 600.0 / 522.0;
        let left = (1400.0 - 938.0 * scale) / 2.0;
        assert!(left > 1.0);
        // Un point des bandes latérales n'appartient à aucun contrôle.
        assert_eq!(view.unproject([left - 1.0, 300.]), None);
        assert_eq!(view.unproject([left + 938.0 * scale + 1.0, 300.]), None);
        assert_eq!(view.unproject([700., -2.]), None);
        // Le coin haut-gauche du canevas reste inversible.
        let corner = view.unproject([left, 0.]).unwrap();
        assert!(corner[0].abs() < 1e-3 && corner[1].abs() < 1e-3);
        let inside = view.unproject([left + 10.0, 300.]).unwrap();
        assert!((inside[0] - 10.0 / scale).abs() < 1e-2);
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
