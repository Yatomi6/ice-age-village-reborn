//! Critter 0, village ordinaire de start.data. Voir research/115-v2-oiseaux.md.
use super::GRID;

pub(super) const SHEET: u16 = 602; // 00712dec : /58 entrée 2
/// Échelle de scène des sprites du village (`004c78b8`), la même que pour les
/// objets de `map.objects` : le critter 0 a une emprise de `(120, 60)`
/// (`+0x2c0`/`+0x2c4`), la frame de `58_002` est deux fois plus grande.
/// `00713b44` transmet `zoom x UI+0x11e50` au lecteur ; ce facteur de scène
/// s'applique par-dessus, comme pour les autres sprites du village.
pub(super) const SCALE: f32 = 0.5;
/// `00713b44` (second rendu) : l'ombre est le **même** sprite, teinté
/// `(0.1372549, 0, 0.2196078)` = `(35, 0, 56)` sur 255 (`.rodata` `0x15743a8`,
/// `0`, `0x15743ac`).
pub(super) const SHADOW_TINT: [f32; 3] = [35. / 255., 0., 56. / 255.];
/// Décalage vertical de l'ombre : `[0x1558658]` = `300.0f` (`.rodata`),
/// appliqué à l'échelle du nœud, c'est-à-dire `300.0 × v × [UI+0x11e50]` —
/// `v` = `[*(0x1882358)+0x38]` = `DAT_019ac320`, le zoom monde que porte déjà
/// `zoom` (`world_zoom`).
///
/// Disassembly (ELF arm64) : `0x613d34` `s0 = [x21+0x38]` ; `0x613d38`
/// `s1 = [0x1558658]` ; `0x613d40` `s10 = s0 × s1` ; `0x613d58` `s0 = s10 ×
/// [UI+0x11e50]` ; `0x613d5c` `s1 = node.y + s0`. La projection `0x769bcc`
/// multiplie, elle, par `v` seul.
pub(super) const SHADOW_DROP: f32 = 300.;

/// Décalage écran de l'ombre : `300.0 × v × [UI+0x11e50]`. Dans notre moteur,
/// `zoom` porte `v` (`DAT_019ac320`, l'échelle de projection de `0x769bcc`) et
/// `SCALE` porte `[UI+0x11e50]`, le facteur que `00713b44` transmet au lecteur
/// (`zoom x UI+0x11e50`). Le décalage se lit donc `300 × zoom × SCALE` :
/// 330 px logiques au zoom 2,2 du village, soit 5 hauteurs de sprite.
pub(super) fn shadow_drop(zoom: f32) -> f32 {
    SHADOW_DROP * SCALE * zoom
}

/// `00713b44` : alpha de l'ombre, tirée de `[this+0x244]` ; `0x157242c` = −200,
/// `0x15743b0` = −400, `0x1558630` = 100. Rend la valeur entière 0..100.
pub(super) fn shadow_alpha(world: [f32; 2]) -> f32 {
    let dy = world[1] - bounds().0[1];
    if dy >= -200. {
        100.
    } else if dy <= -400. {
        0.
    } else {
        (dy + 400.) * 0.5
    }
}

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
            self.random.draw(); // test des lanternes, avant lecture de l'option
            self.birds.push(self.random.bird(false));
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
    fn shadow_alpha_follows_the_drift_thresholds() {
        let low = bounds().0[1];
        let at = |dy: f32| shadow_alpha([0., low + dy]);
        assert_eq!(at(0.), 100.);
        assert_eq!(at(-200.), 100.);
        assert_eq!(at(-300.), 50.);
        assert_eq!(at(-400.), 0.);
        assert_eq!(at(-900.), 0.);
    }

    #[test]
    fn shadow_alpha_never_zeroes_during_a_flight() {
        // `Bird::advance` arrête le vol à dy = −170, au-dessus du seuil −200 :
        // l'alpha de l'ombre reste 100/255 tant que l'oiseau vole.
        let low = bounds().0[1];
        for step in 0..=170 {
            assert_eq!(shadow_alpha([0., low - step as f32]), 100.);
        }
    }

    #[test]
    fn shadow_tint_is_the_rodata_triplet() {
        assert!((SHADOW_TINT[0] - 0.137_254_91).abs() < 1e-7);
        assert_eq!(SHADOW_TINT[1], 0.);
        assert!((SHADOW_TINT[2] - 0.219_607_84).abs() < 1e-7);
    }

    #[test]
    fn the_shadow_drop_is_the_rodata_times_the_sprite_scale() {
        // Aucune distance inventée : `.rodata` 0x1558658 = 300.0, multiplié par
        // `v` (`zoom` de projection) et par `[UI+0x11e50]` (notre `SCALE`).
        assert_eq!(SHADOW_DROP, 300.);
        assert_eq!(SCALE, 0.5);
        for zoom in [0.7_f32, 1., 2.2] {
            assert_eq!(shadow_drop(zoom), 300. * 0.5 * zoom);
        }
        assert_eq!(shadow_drop(2.2), 330.);
    }

    #[test]
    fn the_shadow_pass_is_painted_after_the_world() {
        use super::super::{Pass, PAINT_ORDER};
        assert_eq!(PAINT_ORDER, [Pass::World, Pass::Shadows]);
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
