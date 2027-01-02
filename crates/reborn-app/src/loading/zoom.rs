//! Zoom centré du village. Profil standard et adaptation Linux, research/255.
use super::*;

// 00487dc0 et 00487dc8, DAT_019ac291 nul.
const MIN: f32 = 0.7;
const MAX: f32 = 2.5;

// 0052f260, approximation entière de la distance des deux doigts.
fn distance(a: Vec2, b: Vec2) -> i64 {
    let d = (a.trunc() - b.trunc()).abs();
    let (long, short) = (d.max_element() as i64, d.min_element() as i64);
    if long == 0 {
        return 0;
    }
    long + ((short * short * 0x6e / long) >> 8)
}

fn wheel_zoom(current: f32, steps: f32) -> f32 {
    // Une rangée visible en moins par cran montant, en plus en descendant.
    let rows = REFERENCE_HEIGHT / GRID.full[1] as f32;
    rows / (rows / current - steps).clamp(rows / MAX, rows / MIN)
}

#[derive(Default)]
pub(super) struct Pinch {
    start: Option<(i64, f32)>,
    pub(super) consuming: bool,
}

impl Pinch {
    fn update(&mut self, current: f32, fingers: &[Vec2]) -> Option<f32> {
        if fingers.is_empty() {
            *self = Self::default();
            return None;
        }
        let [a, b, ..] = fingers else {
            self.start = None;
            return None;
        };
        self.consuming = true;
        let span = distance(*a, *b);
        if span == 0 {
            return None;
        }
        let (initial, zoom) = *self.start.get_or_insert((span, current));
        // 0052ef18 : le rapport porte sur l'écart de départ, pas sur l'image précédente.
        ((span - initial).abs() >= 0xb)
            .then(|| (zoom * (span as f32 / initial as f32)).clamp(MIN, MAX))
    }
}

impl Projection {
    pub(in crate::loading) fn zoom_input(&mut self, size: [u32; 2]) -> bool {
        let Some(current) = self.passage.last_zoom.get() else {
            return false;
        };
        let touches = touches();
        let fingers: Vec<_> = touches
            .iter()
            .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
            .map(|t| village_point(size, t.position).0)
            .collect();
        // La dernière levée peut aussi produire un relâchement de souris simulé.
        if self.pinch.consuming
            && fingers.is_empty()
            && (!touches.is_empty() || is_mouse_button_released(MouseButton::Left))
        {
            return true;
        }
        if let Some(zoom) = self.pinch.update(current, &fingers) {
            self.passage.last_zoom.set(Some(zoom));
        }
        if self.pinch.consuming {
            self.drag = None;
            return true;
        }
        // Un événement X11 vaut un cran. Wayland livre une distance (recherche 283).
        let wheel = mouse_wheel().1.clamp(-1., 1.);
        if wheel != 0. && self.drag.is_none() {
            self.passage.last_zoom.set(Some(wheel_zoom(current, wheel)));
        }
        false
    }

    pub(in crate::loading) fn pinching(&self) -> bool {
        self.pinch.consuming
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wheel_reverses_and_respects_both_limits() {
        let smaller = wheel_zoom(2.2, -1.);
        assert!(smaller < 2.2);
        assert!((wheel_zoom(smaller, 1.) - 2.2).abs() < 0.00001);
        assert_eq!(wheel_zoom(1., 100.), MAX);
        assert_eq!(wheel_zoom(1., -100.), MIN);
    }

    #[test]
    fn pinch_uses_original_distance_and_swallows_the_last_finger() {
        let mut pinch = Pinch::default();
        let pair = |x| [Vec2::ZERO, vec2(x, 0.)];
        assert_eq!(distance(Vec2::ZERO, vec2(100., 50.)), 110);
        assert_eq!(pinch.update(1., &pair(100.)), None);
        assert_eq!(pinch.update(1., &pair(110.)), None);
        assert_eq!(pinch.update(1., &pair(111.)), Some(1.11));
        assert_eq!(pinch.update(1.11, &pair(200.)), Some(2.));
        assert_eq!(pinch.update(2., &pair(400.)), Some(MAX));
        assert_eq!(pinch.update(MAX, &pair(30.)), Some(MIN));
        pinch.update(MIN, &[Vec2::ZERO]);
        assert!(pinch.consuming);
        pinch.update(MIN, &[]);
        assert!(!pinch.consuming);
    }
}
