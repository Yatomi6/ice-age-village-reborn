//! Objets de ramassage de 006d726c, recherche 260.
use super::*;
use std::cell::RefCell;

const TRAIL: usize = 15;
#[derive(Clone, Copy, PartialEq)]
enum Gain {
    SnowRare,
    Acorns,
    Coins,
    Xp,
    /// Jetons de Kung Fu Scrat (`spe_kungfuscrat`, `21_001` `ints[4]`).
    Tokens,
}

struct Drop {
    kind: Gain,
    amount: u64,
    automatic: bool,
    anim: usize,
    world: Vec2,
    // Taille au zoom unitaire, indépendante de la caméra (recherche 260, U069).
    screen_scale: f32,
    velocity: Vec2,
    ascent: f32,
    descent: f32,
    bounces: u32,
    fade: u32,
    age: u64,
    flight: Option<(Vec2, u64)>,
    trail: std::collections::VecDeque<(Vec2, u64)>,
    last: u64,
}
struct Physics {
    gravity: f32,
    angle: [f32; 2],
    speed: f32,
    bounces: u32,
    loss: f32,
    spread: f32,
    duration: u64,
    coins: [f32; 2],
    xp: [f32; 2],
}
struct Random(u32);
impl Random {
    // 007297b8, 007297f4, 0072ac14 et 0072ac1c.
    fn next(&mut self, limit: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 % limit
    }
    fn fraction(&mut self) -> f32 {
        self.next(100) as f32 / 100.
    }
    fn sign(&mut self) -> f32 {
        if self.next(0x7fff_ffff) % 1000 <= 500 {
            1.
        } else {
            -1.
        }
    }
}

impl Physics {
    fn anim(&self, kind: Gain, value: u64) -> usize {
        let (thresholds, indices) = match kind {
            Gain::SnowRare => return 17,
            Gain::Acorns => return 16, // 0071ffa0
            Gain::Coins | Gain::Tokens => (self.coins, [7, 13, 14]),
            Gain::Xp => (self.xp, [4, 5, 6]),
        };
        indices[thresholds.partition_point(|&v| value as f32 >= v)]
    }
    fn launch(&self, rng: &mut Random) -> Vec2 {
        let angle = (self.angle[0] + (self.angle[1] - self.angle[0]) * rng.fraction()).to_radians();
        vec2(angle.cos() * rng.sign(), -angle.sin()) * self.speed
    }
}

impl Drop {
    // 00720640 : intégration semi-implicite et rebond après la descente.
    fn bounce(&mut self, dt: f32, cfg: &Physics, rng: &mut Random) {
        if self.bounces > cfg.bounces {
            return;
        }
        self.velocity.y += dt * cfg.gravity;
        self.world += self.velocity * dt;
        if self.velocity.y <= 0. {
            self.ascent -= self.velocity.y;
        } else {
            if self.descent == 0. {
                self.ascent *= 1. - rng.sign() * cfg.spread * rng.fraction()
            }
            self.descent += self.velocity.y;
            if self.descent > self.ascent {
                self.velocity.y = -self.velocity.y;
                self.velocity *= 1. - cfg.loss;
                self.bounces += 1;
                self.ascent = 0.;
                self.descent = 0.;
            }
        }
    }
}

pub(super) struct Drops {
    sprite: Sprite,
    cfg: Physics,
    pending: RefCell<Vec<Drop>>,
    rng: RefCell<Random>,
}

fn timeline(sprite: &Sprite, anim: usize) -> Option<Timeline<'_>> {
    let h = &sprite.header;
    Timeline::new(
        *h.anims.get(anim)?,
        &h.aframes,
        h.frames.len(),
        DEFAULT_TICK_MS,
    )
}

impl Drops {
    pub(super) fn load(cache: &Path, get: impl Fn(u32) -> Option<f32>) -> Option<Self> {
        let sprite = Sprite::load(cache, 0, &[])?;
        for anim in [4, 5, 6, 7, 13, 14, 16, 17, TRAIL] {
            timeline(&sprite, anim)?;
        }
        let cfg = Physics {
            gravity: get(185)?,
            angle: [get(186)?, get(187)?],
            speed: get(188)?,
            bounces: get(189)? as u32,
            loss: get(190)?,
            spread: get(191)?,
            duration: get(194)? as u64,
            coins: [get(195)?, get(196)?],
            xp: [get(197)?, get(198)?],
        };
        if cfg.duration == 0 {
            return None;
        }
        Some(Self {
            sprite,
            cfg,
            pending: RefCell::new(Vec::new()),
            rng: RefCell::new(Random(crate::loading::p6_clock::now_ms() as u32)),
        })
    }
    pub(super) fn spawn(
        &self,
        world: Vec2,
        scale: f32,
        action: Production,
        amount: u64,
        elapsed: u64,
    ) {
        if amount == 0 {
            return;
        }
        let kind = match action {
            Production::Feed => Gain::Xp,
            Production::Attraction | Production::Collect => Gain::Coins,
        };
        self.enqueue(
            world,
            scale,
            kind,
            amount,
            matches!(action, Production::Attraction),
            elapsed,
        )
    }

    // 00712240 → 004e15ac, ramassage automatique seulement pour les pièces.
    pub(super) fn snow_reward(
        &self,
        world: Vec2,
        coins: i64,
        acorns: i64,
        rare: i64,
        elapsed: u64,
    ) {
        for (amount, kind, auto) in [
            (coins, Gain::Coins, true),
            (acorns, Gain::Acorns, false),
            (rare, Gain::SnowRare, false),
        ] {
            if amount > 0 {
                self.enqueue(world, 0.5, kind, amount as u64, auto, elapsed);
            }
        }
    }

    fn enqueue(
        &self,
        world: Vec2,
        scale: f32,
        kind: Gain,
        amount: u64,
        automatic: bool,
        elapsed: u64,
    ) {
        self.pending.borrow_mut().push(Drop {
            world,
            screen_scale: scale,
            kind,
            amount,
            automatic,
            age: 0,
            last: elapsed,
            anim: self.cfg.anim(kind, amount),
            velocity: self.cfg.launch(&mut self.rng.borrow_mut()),
            ascent: 0.,
            descent: 0.,
            bounces: 0,
            fade: 0,
            flight: None,
            trail: Default::default(),
        });
    }
    /// Ramassage de jetons du bâtiment `spe_kungfuscrat` (type 3, attraction :
    /// ramassage automatique comme une pièce d'attraction).
    pub(super) fn spawn_tokens(
        &self,
        world: Vec2,
        scale: f32,
        amount: u64,
        elapsed: u64,
    ) {
        if amount == 0 {
            return;
        }
        let kind = Gain::Tokens;
        self.pending.borrow_mut().push(Drop {
            world,
            screen_scale: scale,
            kind,
            amount,
            automatic: true,
            age: 0,
            last: elapsed,
            anim: self.cfg.anim(kind, amount),
            velocity: self.cfg.launch(&mut self.rng.borrow_mut()),
            ascent: 0.,
            descent: 0.,
            bounces: 0,
            fade: 0,
            flight: None,
            trail: Default::default(),
        });
    }
    fn paint(&self, anim: usize, age: u64, p: Vec2, scale: f32, unit: Vec2, alpha: f32) {
        let Some(t) = timeline(&self.sprite, anim) else {
            return;
        };
        let pose = t.sample(age, u32::from(anim == TRAIL));
        if pose.finished {
            return;
        }
        if let Some(frame) = pose.frame {
            let (origin, flags) = pose.placement(p.to_array(), [scale; 2], 1., 0);
            self.sprite.draw_flags_alpha(
                frame,
                Vec2::from_array(origin) * unit,
                unit * scale,
                flags,
                alpha,
            )
        }
    }
}

impl Habitat {
    fn take_drop(&self, drop: &mut Drop, at: Vec2, now: u64) {
        if drop.flight.is_some() {
            return;
        }
        match drop.kind {
            Gain::SnowRare => self
                .snow_balance
                .set(self.snow_balance.get() + drop.amount as i64),
            Gain::Coins => {
                let Some(family) = self.family.get() else {
                    return;
                };
                let room = reborn_core::simulation::WALLET_MAX as i64 - self.wallet(family)[0];
                self.collected
                    .set(self.collected.get() + room.min(drop.amount as i64));
            }
            Gain::Acorns => self
                .clutter_acorns
                .set(self.clutter_acorns.get() + drop.amount as i64),
            Gain::Xp => self.gain_xp(drop.amount, now),
            Gain::Tokens => {
                self.tokens_gained
                    .set(self.tokens_gained.get() + drop.amount as i64);
            }
        }
        drop.flight = Some((at, drop.age));
    }

    pub(in crate::loading) fn pickup(
        &self,
        p: Vec2,
        center: Vec2,
        zoom: f32,
        anchor: Vec2,
        now: u64,
    ) -> bool {
        for drop in self.drops.pending.borrow_mut().iter_mut().rev() {
            if drop.flight.is_some() {
                continue;
            }
            let at = (drop.world - center) * zoom + anchor;
            let Some(frame) =
                timeline(&self.drops.sprite, drop.anim).and_then(|t| t.sample(drop.age, 0).frame)
            else {
                continue;
            };
            if self
                .drops
                .sprite
                .bounds(frame, Vec2::ZERO)
                .is_some_and(|b| b.contains((p - at) / drop.screen_scale))
            {
                self.take_drop(drop, at, now);
                return true;
            }
        }
        false
    }

    pub(in crate::loading) fn draw_drops(
        &self,
        now: u64,
        center: Vec2,
        zoom: f32,
        width: i32,
        unit: Vec2,
    ) {
        let drops = &self.drops;
        let cfg = &drops.cfg;
        let anchor = vec2(width as f32 * 0.5, REFERENCE_HEIGHT * 0.5);
        let mut list = drops.pending.borrow_mut();
        let paused = self.menu_open()
            || self.levels.blocked()
            || self.quest_panel.borrow().is_some()
            || self.habitat_panel_open();
        list.retain_mut(|d| {
            let dt = now.saturating_sub(d.last);
            d.last = now;
            if paused || self.levels.blocked() {
                return true;
            }
            d.age += dt;
            if d.flight.is_none() {
                if !d.automatic {
                    d.bounce(dt.min(200) as f32 / 1000., cfg, &mut drops.rng.borrow_mut());
                }
                let p = (d.world - center) * zoom + anchor;
                if (d.bounces > cfg.bounces && d.age > 5000) || d.automatic {
                    self.take_drop(d, p, now);
                } else {
                    if d.bounces > cfg.bounces && d.age > 3000 && d.fade < 48 {
                        d.fade += 1
                    }
                    let alpha = ((1. - d.fade as f32 / 80.) * 100.).trunc() / 100.;
                    drops.paint(d.anim, d.age, p, d.screen_scale, unit, alpha);
                    return true;
                }
            }
            let Some((from, start)) = d.flight else {
                return true;
            };
            let t = (d.age - start) as f32 / cfg.duration as f32;
            if t < 1. {
                let target = bar_position(
                    &self.rows,
                    match d.kind {
                        Gain::Coins | Gain::Tokens => 59,
                        Gain::Acorns => 60,
                        Gain::SnowRare | Gain::Xp => 16,
                    },
                    width,
                );
                let mut p = from.lerp(target, t);
                p.x += 200. * (std::f32::consts::PI * t).sin();
                drops.paint(d.anim, d.age, p, d.screen_scale, unit, 1.);
                if dt as f32 / cfg.duration as f32 > 0.05 {
                    if d.trail.len() == 10 {
                        d.trail.pop_front();
                    }
                    d.trail.push_back((p, d.age));
                }
            }
            d.trail.retain(|&(p, birth)| {
                let age = d.age - birth;
                drops.paint(TRAIL, age, p, 1., unit, 1.);
                timeline(&drops.sprite, TRAIL).is_some_and(|a| age < a.cycle_ms())
            });
            t < 1. || !d.trail.is_empty()
        })
    }
}

#[test]
#[ignore = "cache privé et écran virtuel"]
fn harvest_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut scene = screen.projection.take().unwrap();
        let mut family = scene.family().unwrap();
        family.stage = Stage::Exhausted;
        hud.step = Stage::Exhausted;
        hud.family.set(Some(family));
        hud.tutorial_over.set(true);
        hud.members.set(4);
        hud.game.borrow_mut().level = 2;
        let size = [screen_width() as u32, screen_height() as u32];
        let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as i32;
        scene.passage.begin(0);
        let now = 10000;
        scene.update_camera(now, Stage::Exhausted, false).unwrap();
        let badge = scene.ready_for_test(now, width);
        assert!(hud.can_edit());
        let before = hud.wallet(family);
        let origin = scene.habitat_start();
        let mut coins = 0;
        let mut xp = 0;
        for (step, kind) in [(0, Gain::Coins), (1, Gain::Xp)] {
            let at = now + step * 6000;
            scene.pick(badge, width, at, &mut hud, at).unwrap();
            {
                let items = hud.drops.pending.borrow();
                assert_eq!(items.len(), 1);
                let d = &items[0];
                assert!(d.kind == kind && d.amount > 0);
                match kind {
                    Gain::Coins => {
                        coins = d.amount;
                        assert_eq!(scene.habitat_start(), origin);
                    }
                    Gain::SnowRare | Gain::Acorns => panic!("gain inattendu"),
                    Gain::Xp => {
                        xp = d.amount;
                        assert_ne!(scene.habitat_start(), origin);
                    }
                    Gain::Tokens => unreachable!(),
                }
            }
            // Centrer la caméra sur le gain pour isoler sa taille de sa position.
            let (world, edge) = {
                let items = hud.drops.pending.borrow();
                let d = &items[0];
                let frame = timeline(&hud.drops.sprite, d.anim)
                    .unwrap()
                    .sample(0, 0)
                    .frame
                    .unwrap();
                let bounds = hud.drops.sprite.bounds(frame, Vec2::ZERO).unwrap();
                (d.world, (bounds.x + bounds.w) * d.screen_scale)
            };
            let anchor = vec2(width as f32, REFERENCE_HEIGHT) * 0.5;
            let render = |zoom| {
                clear_background(BLACK);
                hud.draw_drops(at, world, zoom, width, Vec2::ONE);
                let image = get_screen_data();
                image.export_png(&format!("{root}/isole-{step}-{zoom}.png"));
                image.bytes
            };
            next_frame().await;
            let pixels = render(1.);
            next_frame().await;
            assert!(pixels.chunks_exact(4).any(|p| p[..3] != [0; 3]));
            assert!(pixels == render(2.), "le zoom a modifié la taille du gain");
            assert!(!hud.pickup(anchor + vec2(edge * 1.5, 0.), world, 2., anchor, at));
            assert_eq!(hud.game.borrow().xp, 0);
            for i in 0..=180 {
                let elapsed = at + 33 * i;
                let capture = [0, 8, 24, 90, 154, 158, 163, 180].contains(&i);
                if capture {
                    clear_background(BLACK);
                    scene
                        .draw(size, elapsed, Stage::Exhausted, false, false, false, None)
                        .unwrap();
                }
                scene.draw_drops(&hud, size, elapsed);
                if capture {
                    hud.draw(&screen, size, elapsed, None);
                    get_screen_data().export_png(&format!("{root}/gain-{step}-{i}.png"));
                }
                if i == 24 {
                    // Même instant du rebond avec deux valeurs du zoom d'introduction.
                    scene.passage.sample(1500).unwrap();
                    clear_background(BLACK);
                    scene
                        .draw(size, elapsed, Stage::Exhausted, false, false, false, None)
                        .unwrap();
                    scene.draw_drops(&hud, size, elapsed);
                    hud.draw(&screen, size, elapsed, None);
                    get_screen_data().export_png(&format!("{root}/zoom-{step}.png"));
                    scene.passage.sample(1000).unwrap();
                }
            }
            assert_eq!(hud.wallet(family)[0], before[0] + coins as i64);
            assert_eq!(hud.game.borrow().xp, xp);
            assert!(hud.drops.pending.borrow().is_empty());
        }
        // Deuxième cycle : deux clics immédiats puis ramassage manuel.
        let now = now + 12000;
        let badge = scene.ready_for_test(now, width);
        scene.pick(badge, width, now, &mut hud, now).unwrap();
        assert_eq!(hud.drops.pending.borrow().len(), 1);
        scene.pick(badge, width, now, &mut hud, now).unwrap();
        assert_eq!(hud.drops.pending.borrow().len(), 2);
        let world = hud.drops.pending.borrow()[0].world;
        let center = vec2(width as f32 / 2., REFERENCE_HEIGHT / 2.);
        let need = hud.levels.threshold(2);
        hud.game.borrow_mut().xp = need - xp;
        assert!(hud.pickup(center, world, 1., center, now));
        assert!(hud.level_up_open());
        assert_eq!(hud.game.borrow().level, 3);
        assert!(hud.release_at(
            size,
            vec2(screen_width() / 2., screen_height() * 0.88),
            now + 1000,
            None
        ));
        let balance = hud.wallet(family);
        assert!(hud.pickup(center, world, 1., center, now + 1000));
        assert!(!hud.pickup(center, world, 1., center, now + 1000));
        assert_eq!(hud.wallet(family)[0], balance[0] + coins as i64);
        assert_eq!(hud.game.borrow().xp, 0);
    })
}
