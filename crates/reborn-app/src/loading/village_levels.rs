//! Progression du profil local, hors variantes en ligne. Voir recherche 260.
use super::*;
use reborn_formats::tables::IndexedFloat;
use std::cell::RefCell;
use std::num::NonZeroU64;

// 006ed124 et 01672d40. Indices de 21_000, pas les montants d'XP.
fn threshold_key(level: u32) -> u32 {
    match level {
        1..=60 => 209 + level - 1,
        61..=65 => 490 + level - 61,
        66..=70 => 681 + level - 66,
        71..=75 => 716 + level - 71,
        76..=80 => 747 + level - 76,
        81..=85 => 805 + level - 81,
        86..=90 => 849 + level - 86,
        91..=110 => 966 + level - 91,
        111..=147 => 1064 + level - 111,
        _ => 1101,
    }
}

// Option de test locale de ./dev run, extérieure aux données du profil.
fn xp_multiplier(mut args: impl Iterator<Item = std::ffi::OsString>) -> Option<NonZeroU64> {
    if args.any(|arg| arg == "--xp") {
        args.next()?.to_str()?.parse().ok()
    } else {
        Some(NonZeroU64::MIN)
    }
}

pub(super) struct Levels {
    multiplier: NonZeroU64,
    pub(super) thresholds: Vec<u64>,
    settings: Vec<IndexedFloat>,
    percentage: Cell<Option<(u64, i32)>>,
    gains: Cell<[i64; 2]>,
    pub(super) opened: Cell<Option<u64>>,
    story: RefCell<Option<Story>>,
}
struct Story {
    dialogue: super::super::Dialogue,
    focus: Cell<Option<u32>>,
    start: u64,
}

fn fade(left: i32) -> [f32; 2] {
    [left, -left].map(|v| (255. * (v as f32 / 500.).clamp(0., 1.)).trunc() / 255.)
}

impl Levels {
    pub(super) fn load(settings: Vec<IndexedFloat>) -> Option<Self> {
        let thresholds = (1..=148)
            .map(|level| {
                let value = settings
                    .iter()
                    .find(|r| r.index == threshold_key(level))?
                    .value;
                (value.is_finite() && value >= 1.).then_some(value as u64)
            })
            .collect::<Option<_>>()?;
        let multiplier = xp_multiplier(std::env::args_os().skip(2))?;
        if multiplier.get() != 1 {
            eprintln!("Mode test, gains d’XP ×{multiplier}.");
        }
        Some(Self {
            multiplier,
            thresholds,
            settings,
            percentage: Cell::new(None),
            gains: Cell::new([0; 2]),
            opened: Cell::new(None),
            story: RefCell::new(None),
        })
    }
    pub(super) fn threshold(&self, level: u32) -> u64 {
        self.thresholds[level.min(148) as usize - 1]
    }
    /// Valeur de `21_000` par indice (`0067cd78` dans le jeu).
    pub(super) fn setting(&self, key: u32) -> Option<f32> {
        self.settings
            .iter()
            .find(|record| record.index == key)
            .map(|record| record.value)
    }
    // 00510318, 005c3df0 et 0059a844. Intensités XP puis nom.
    pub(super) fn intensities(&self, now: u64) -> [f32; 2] {
        let Some((last, remaining)) = self.percentage.get() else {
            return [0., 1.];
        };
        let left = remaining - now.saturating_sub(last).min(200) as i32;
        self.percentage.set((left > -500).then_some((now, left)));
        fade(left)
    }
    pub(super) fn blocked(&self) -> bool {
        self.opened.get().is_some() || self.story.borrow().is_some()
    }
    pub(super) fn draw_story(&self, screen: &LoadingScreen, size: [u32; 2], now: u64) -> bool {
        let slot = self.story.borrow();
        let Some(story) = slot.as_ref() else {
            return false;
        };
        if let (Some(actor), Some(scene)) = (story.focus.take(), &screen.projection) {
            scene.focus_story_actor(actor)
        }
        if now >= story.start {
            story.dialogue.draw(screen, size, now)
        }
        true
    }
    pub(super) fn add_prizes(&self, wallet: &mut [i64; 3]) {
        for (balance, prize) in wallet.iter_mut().zip(self.gains.get()) {
            *balance += prize
        }
    }
}

impl Habitat {
    // 00510318 → 006ed124 → 00526f88. Seul le panneau de sortie
    // du premier tutoriel appartient à TutorialExit.
    pub(super) fn gain_xp(&self, xp: u64, now: u64) {
        let mut game = self.game.borrow_mut();
        // Les gains de récolte et de quête passent ici une seule fois.
        // TutorialExit garde sa transition imposée au niveau 2.
        // Le facteur `--xp` puis le multiplicateur du panneau de debug.
        let received = crate::debug_menu::xp_gain(xp.saturating_mul(self.levels.multiplier.get()));
        game.xp = game.xp.saturating_add(received);
        self.levels.percentage.set(Some((now, 1500)));
        if game.xp < self.levels.threshold(game.level) {
            return;
        }
        let level = game.level + 1;
        let get = |key| {
            self.levels
                .settings
                .iter()
                .find(|r| r.index == key)
                .map(|r| r.value)
        };
        let Some([nuts, coins]) = level_up::prize(level, get) else {
            return;
        };
        game.level = level;
        game.xp = 0;
        let [c, n] = self.levels.gains.get();
        self.levels
            .gains
            .set([c + i64::from(coins), n + i64::from(nuts)]);
        if let Some(panel) = &self.level_up {
            panel.refresh(&self.quest_cache, &self.quest_lang, level);
            self.levels.opened.set(Some(now));
        }
    }

    pub(super) fn release_level(&self, p: Vec2, width: i32, now: u64) -> bool {
        let mut story = self.levels.story.borrow_mut();
        if let Some(active) = story.as_mut() {
            if now >= active.start && active.dialogue.advance() && active.dialogue.closed() {
                *story = None
            }
            return true;
        }
        if self.levels.opened.get().is_none() {
            return false;
        }
        if self
            .level_up
            .as_ref()
            .is_some_and(|panel| panel.hit(p, width, REFERENCE_HEIGHT as i32))
        {
            self.levels.opened.set(None);
            let level = self.game.borrow().level;
            if self.quest_def.get().is_none() {
                self.open_quests()
            }
            *story = self.story_for(level, now);
        }
        true
    }

    fn story_for(&self, level: u32, now: u64) -> Option<Story> {
        // 004e7784, table 0165903c. (portrait, côté) par appel à 006f36cc.
        let (series, lines, actor): (u32, &[(usize, usize)], Option<u32>) = match level {
            4 => (3, &[(2, 1), (1, 0), (2, 1), (2, 1), (2, 1)], Some(2)),
            6 => (
                4,
                &[(4, 1), (1, 0), (4, 1), (1, 0), (4, 1), (1, 0)],
                Some(4),
            ),
            10 => (6, &[(2, 1), (0, 0), (2, 1), (0, 0)], None),
            13 => (7, &[(3, 1), (1, 0), (3, 1), (1, 0), (3, 1), (1, 0)], None),
            15 => (
                8,
                &[(3, 1), (1, 0), (2, 1), (4, 0), (2, 1), (4, 0), (3, 1)],
                None,
            ),
            18 => (
                9,
                &[(3, 1), (1, 0), (2, 1), (1, 0), (2, 1), (1, 0), (0, 1)],
                None,
            ),
            19 => (10, &[(0, 1), (1, 0), (0, 1)], None),
            23 => (
                11,
                &[(0, 1), (1, 0), (0, 1), (2, 0), (0, 1), (2, 0), (0, 1)],
                None,
            ),
            25 => (12, &[(3, 1), (1, 0), (3, 1), (1, 0), (3, 1)], None),
            27 => (
                13,
                &[
                    (1, 1),
                    (0, 0),
                    (1, 1),
                    (0, 0),
                    (0, 0),
                    (1, 1),
                    (0, 0),
                    (1, 1),
                ],
                None,
            ),
            30 => (14, &[(4, 1), (2, 0), (4, 1), (0, 0), (2, 0), (4, 1)], None),
            _ => return None,
        };
        let start = if actor.is_some() { now + 1000 } else { now };
        let mut dialogue = super::super::Dialogue::level_story(
            &self.quest_cache,
            &self.quest_lang,
            series,
            lines,
        )?;
        dialogue.reopen(start);
        Some(Story {
            dialogue,
            start,
            focus: Cell::new(actor),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multiplier_requires_a_positive_integer() {
        let parse = |args: &[&str]| {
            xp_multiplier(args.iter().map(std::ffi::OsString::from)).map(NonZeroU64::get)
        };
        assert_eq!(parse(&[]), Some(1));
        assert_eq!(parse(&["--xp", "10"]), Some(10));
        assert_eq!(parse(&["--xp"]), None);
        for bad in ["0", "-1", "1.5", "x", "18446744073709551616"] {
            assert_eq!(parse(&["--xp", bad]), None);
        }
    }

    #[test]
    fn xp_then_name_fade() {
        assert_eq!(fade(1500), [1., 0.]);
        assert_eq!(fade(250), [127. / 255., 0.]);
        assert_eq!(fade(0), [0., 0.]);
        assert_eq!(fade(-250), [0., 127. / 255.]);
        assert_eq!(fade(-500), [0., 1.]);
    }

    #[test]
    fn native_xp_table_switches_bands() {
        for (level, key) in [
            (1, 209),
            (2, 210),
            (60, 268),
            (61, 490),
            (90, 853),
            (110, 985),
            (111, 1064),
            (147, 1100),
            (148, 1101),
            (149, 1101),
        ] {
            assert_eq!(threshold_key(level), key)
        }
    }
}

#[test]
#[ignore = "cache privé et écran virtuel"]
fn level_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut family = screen.projection.as_ref().unwrap().family().unwrap();
        family.stage = Stage::Exhausted;
        hud.step = Stage::Exhausted;
        hud.family.set(Some(family));
        hud.tutorial_over.set(true);
        hud.game.borrow_mut().level = 2;
        let size = [screen_width() as u32, screen_height() as u32];
        let button = vec2(screen_width() / 2., screen_height() * 0.88);
        let mut now = 10000;
        // Mode de test : deux gains multipliés, un seul franchissement,
        // sans crédit de pièces tant que le seuil n'est pas atteint.
        hud.levels.multiplier = NonZeroU64::new(10).unwrap();
        let wallet = hud.wallet(family);
        hud.gain_xp(1, now);
        assert_eq!(hud.game.borrow().xp, 10);
        assert_eq!(hud.wallet(family), wallet);
        assert!(!hud.level_up_open());
        for level in 3..=30 {
            let xp = hud.levels.threshold(level - 1);
            if level != 3 {
                hud.gain_xp(xp - 1, now);
            }
            assert!(!hud.level_up_open());
            if level == 3 {
                hud.gain_xp(1, now);
                hud.levels.multiplier = NonZeroU64::MIN;
            } else {
                hud.gain_xp(2, now);
            }
            assert_eq!(hud.game.borrow().level, level);
            assert_eq!(hud.game.borrow().xp, 0);
            assert!(hud.level_up_open());
            assert!(hud.release_at(size, Vec2::ZERO, now, None));
            assert!(hud.level_up_open());
            now += 1000;
            clear_background(BLACK);
            hud.draw(&screen, size, now, None);
            get_screen_data().export_png(&format!("{root}/niveau-{level}.png"));
            assert!(hud.release_at(size, button, now, None));
            assert!(!hud.level_up_open());
            let expected = match level {
                4 | 25 => 5,
                6 | 13 | 30 => 6,
                10 => 4,
                15 | 18 | 23 => 7,
                19 => 3,
                27 => 8,
                _ => 0,
            };
            if matches!(level, 4 | 6) {
                hud.release_at(size, button, now + 999, None);
                now += 1000;
            }
            for i in 0..expected {
                assert!(hud.levels.blocked(), "niveau {level} ligne {i}");
                clear_background(BLACK);
                hud.draw(&screen, size, now + 500, None);
                if i == 0 {
                    get_screen_data().export_png(&format!("{root}/suite-{level}.png"))
                }
                now += 1000;
                hud.release_at(size, button, now, None);
            }
            assert!(!hud.levels.blocked());
        }
    })
}
