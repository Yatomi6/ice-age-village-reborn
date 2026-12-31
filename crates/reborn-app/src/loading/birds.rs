//! Critter 0, village ordinaire de start.data. Voir research/115-v2-oiseaux.md.
use super::GRID;

pub(super) const SHEET: u16 = 602; // 00712dec : /58 entrée 2
/// `00712dec` cas 1 : même archive `/58` entrée 2, mais animation **4** fixe
/// (la silhouette grise que l'original laisse voir au sol), alpha `0xff`.
/// Le gestionnaire `0067672c` la tire une fois sur trois : `1.0 <= random*3.0`
/// donne le type 0 (animations 0..2), sinon le type 1.
pub(super) const SHADOW_ANIMATION: usize = 4;
/// Échelle de scène des sprites du village (`004c78b8`), la même que pour les
/// objets de `map.objects` : le critter 0 a une emprise de `(120, 60)`
/// (`+0x2c0`/`+0x2c4`), la frame de `58_002` est deux fois plus grande.
/// `00713b44` transmet `zoom x UI+0x11e50` au lecteur ; ce facteur de scène
/// s'applique par-dessus, comme pour les autres sprites du village.
pub(super) const SCALE: f32 = 0.5;

// 00662980, 00663794
fn bounds() -> ([f32; 2], [f32; 2]) {
    let low = GRID.project([-48., 18.]);
    let high = GRID.project([105., 18.]);
    (
        low.map(|v| v as f32),
        std::array::from_fn(|i| (high[i] + 3 * GRID.full[i]) as f32),
    )
}

pub(super) struct Bird {
    pub world: [f32; 2],
    pub animation: usize,
    pub age: u64,
}

impl Bird {
    // 00713e40, 004a4cc8
    pub fn key(&self) -> i32 {
        let [x, y] = self.world.map(|v| v as i32);
        (7 << 24) + (y << 12) + ((x + 128) >> 8)
    }

    // 00713830, 00739708 : troncature signée puis octet bas.
    pub fn alpha(&self) -> f32 {
        let dy = self.world[1] - bounds().0[1];
        if dy >= 0. {
            1.
        } else {
            ((dy * 255. / 170.) as i32 as u8) as f32 / 255.
        }
    }

    fn advance(&mut self, ms: u64) -> bool {
        self.age += ms;
        let dt = ms as f32 / 1000.;
        self.world[0] += 120. * dt;
        self.world[1] -= 60. * dt;
        self.world[0].abs() <= 10000. && self.world[1] >= bounds().0[1] - 170.
    }
}

struct Random(u32);
impl Random {
    // 007297b8, 0072ac1c
    fn draw(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 % 100) as f32 / 100.
    }
    fn delay(&mut self) -> u64 {
        let base = (4000. * self.draw() + 3000.) as i32;
        (0.3 * f64::from(base)) as u64
    }
    fn bird(&mut self, initial: bool) -> Bird {
        let animation = (3. * self.draw()) as usize;
        let ([x, y], [right, bottom]) = bounds();
        let world = if initial {
            // 00677468 : écarts seuls, sans décalage d'origine.
            [(right - x) * self.draw(), (bottom - y) * self.draw()]
        } else {
            self.draw(); // 00676ce4 : direction annulée en 00677300.
            let rx = self.draw();
            let ry = self.draw();
            if (2. * self.draw()) as i32 == 1 {
                [x, y + (bottom - y) * ry]
            } else {
                [x + (right - x) * rx, bottom]
            }
        };
        Bird {
            world,
            animation,
            age: 0,
        }
    }
}

pub(super) struct Sky {
    pub birds: Vec<Bird>,
    random: Random,
    remaining: u64,
    last: u64,
}
impl Sky {
    pub fn new(seed: u32) -> Self {
        let mut random = Random(seed);
        let remaining = random.delay();
        let birds = (0..25).map(|_| random.bird(true)).collect();
        Self {
            birds,
            random,
            remaining,
            last: 0,
        }
    }
    // 0067672c : au plus une création par mise à jour, sans rattrapage.
    pub fn update(&mut self, elapsed: u64) {
        let ms = elapsed.saturating_sub(self.last);
        self.last = elapsed;
        self.birds.retain_mut(|b| b.advance(ms));
        self.remaining = self.remaining.saturating_sub(ms);
        if self.remaining == 0 {
            // 0067672c : le tirage des lanternes précède la lecture de l'option
            // et décide du type de la créature (0 ou 1).
            let roll = self.random.draw();
            let mut bird = self.random.bird(false);
            if 3. * roll < 1. {
                bird.animation = SHADOW_ANIMATION;
            }
            self.birds.push(bird);
            self.remaining = self.random.delay();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn birds_start_inside_the_extent_then_enter_on_either_edge() {
        assert_eq!(bounds(), ([-1584., -360.], [2232., 1548.]));
        let mut sky = Sky::new(1);
        assert_eq!(sky.birds.len(), 25);
        assert!(sky.birds.iter().all(|b| b.animation < 3
            && (0.0..3816.).contains(&b.world[0])
            && (0.0..1908.).contains(&b.world[1])));
        let t = sky.remaining;
        sky.update(t - 1);
        assert_eq!(sky.birds.len(), 25);
        sky.update(t);
        sky.update(t);
        assert_eq!(sky.birds.len(), 26);
        assert_eq!(sky.birds[25].age, 0);
        let mut edges = [false; 2];
        for _ in 0..100 {
            let [x, y] = sky.random.bird(false).world;
            assert!(x == -1584. || y == 1548.);
            edges[0] |= x == -1584.;
            edges[1] |= y == 1548.;
        }
        assert_eq!(edges, [true, true]);
    }
    #[test]
    fn birds_cross_the_tutorial_camera_after_renewal() {
        use super::super::{screen, CENTER};
        let mut sky = Sky::new(1);
        // Isoler les renouvellements sans dépendre de la population de départ.
        sky.birds.clear();
        let mut visible = false;
        for elapsed in (0..120_000).step_by(50) {
            sky.update(elapsed);
            for bird in &sky.birds {
                let [x, y] = screen(bird.world, CENTER, 2.2, [480., 320.]);
                if (0.0..960.).contains(&x) && (0.0..640.).contains(&y) {
                    assert!(bird.age > 0);
                    assert_eq!(bird.alpha(), 1.);
                    visible = true;
                }
            }
        }
        assert!(visible);
    }

    #[test]
    fn one_renewal_in_three_is_the_shadow_creature() {
        // 0067672c : tirage < 1/3 → type 1, animation 4 fixe (`00712dec` cas 1).
        let mut sky = Sky::new(7);
        sky.birds.clear();
        let mut shadows = 0;
        let mut birds = 0;
        for elapsed in (0..200_000).step_by(50) {
            sky.update(elapsed);
            for bird in &sky.birds {
                if bird.animation == SHADOW_ANIMATION {
                    shadows += 1;
                } else {
                    assert!(bird.animation < 3);
                    birds += 1;
                }
            }
        }
        assert!(shadows > 0, "aucune créature d'ombre tirée");
        assert!(birds > 0);
    }

    #[test]
    fn birds_move_sort_and_leave() {
        let mut bird = Bird {
            world: [-129.5, 0.5],
            animation: 0,
            age: 0,
        };
        assert_eq!(bird.key(), (7 << 24) - 1);
        assert!(bird.advance(500));
        assert_eq!(bird.world, [-69.5, -29.5]);
        assert_eq!(bird.key(), (7 << 24) - (29 << 12));
        assert_eq!(
            super::super::draw_order(&[7 << 24, bird.key(), 6 << 24]),
            [2, 1, 0]
        );
        bird.world = [0., -445.];
        assert_eq!(bird.alpha(), 129. / 255.);
        assert!(!bird.advance(1500));
        bird.world = [10000., 0.];
        assert!(!bird.advance(1));
    }
}
