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

