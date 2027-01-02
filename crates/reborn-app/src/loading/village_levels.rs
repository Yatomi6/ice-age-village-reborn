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
    // Drapeaux de récit « déjà vu » (006869b0 lecture, 006869b4 écriture),
    // indexés par l'entier passé à 00834544/00834598. research/277.
    story_flags: RefCell<Vec<u32>>,
    /// Variante de carte (`UI+0xa10`, table `003c8280`) : 1 au profil neuf,
    /// 2 / 3 / 4 après les cinématiques de transition de décor, de
    /// l'agrandissement du territoire et de la seconde extension
    /// (`0050b494` marque la clé 19, 20 ou 21 puis recharge la carte).
    map_level: Cell<u8>,
}
struct Story {
    dialogue: super::super::Dialogue,
    focus: Cell<Option<u32>>,
    start: u64,
    transition: Option<Transition>,
    popup: Option<land_dialog::Dialog>,
}

/// Ce que `004e7784` met en file pour un niveau : série `.LANG`, couples
/// (portrait, côté) des appels `006f36cc`, acteur cadré par `006f3dfc` et
/// attente `006f3c24`.
struct Plan {
    series: u32,
    lines: &'static [(usize, usize)],
    actor: Option<u32>,
    wait: u64,
    flag: Option<u32>,
}

// 004e7784 : table 0165903c (ELF 0x155903c), indexée par niveau − 8 pour les
// niveaux 8 à 30. Chaque ligne donne (niveau, série, répliques, acteur,
// attente en ms). Les couples (portrait, côté) sont les arguments 12 et 14
// des appels 006f36cc (0x3e79c4 à 0x3f6a14) ; 006f3dfc cadre l'acteur et
// 006f3c24 pose l'attente de 1000 ms. research/260 et 277.
#[rustfmt::skip]
const LEVEL_STORY: [(u32, u32, &[(usize, usize)], Option<u32>, u64); 12] = [
    (4, 3, &[(2, 1), (1, 0), (2, 1), (2, 1), (2, 1)], Some(2), 1000),
    (6, 4, &[(4, 1), (1, 0), (4, 1), (1, 0), (4, 1), (1, 0)], Some(4), 1000),
    (8, 5, &[(1, 0), (3, 1), (1, 0), (0, 0), (3, 1), (3, 1)], Some(3), 1000),
    (10, 6, &[(2, 1), (0, 0), (2, 1), (0, 0)], None, 0),
    (13, 7, &[(3, 1), (1, 0), (3, 1), (1, 0), (3, 1), (1, 0)], None, 0),
    (15, 8, &[(3, 1), (1, 0), (2, 1), (4, 0), (2, 1), (4, 0), (3, 1)], None, 0),
    (18, 9, &[(3, 1), (1, 0), (2, 1), (1, 0), (2, 1), (1, 0), (0, 1)], None, 0),
    (19, 10, &[(0, 1), (1, 0), (0, 1)], None, 0),
    (23, 11, &[(0, 1), (1, 0), (0, 1), (2, 0), (0, 1), (2, 0), (0, 1)], None, 0),
    (25, 12, &[(3, 1), (1, 0), (3, 1), (1, 0), (3, 1)], None, 0),
    (27, 13, &[(1, 1), (0, 0), (1, 1), (0, 0), (0, 0), (1, 1), (0, 0), (1, 1)], None, 0),
    (30, 14, &[(4, 1), (2, 0), (4, 1), (0, 0), (2, 0), (4, 1)], None, 0),
];

// 004e7784, chaîne de conditions après la table (ELF 0x3e9cb0 à 0x3f06c8).
// Chaque branche teste un niveau minimum puis un drapeau de récit
// (006869b0/006869b4). Les séries 100, 101 et 102 sont passées par
// `00505f54` (cas 2, 3 et 4) et nomment leurs répliques autrement que
// `Dialog_NewStoryDialog_*` (voir `intro::story_key`). Les branches
// `DinoWorldDialog1` (00501ca8), `HabitatCustomization` (00507048) et
// `QuestStoryDialog` ne sont pas encore implémentées : research/281 et
// UNKNOWNS. (niveau, drapeau, série, répliques).
#[rustfmt::skip]
const CHAIN_STORY: [(u32, u32, u32, &[(usize, usize)]); 8] = [
    (9, 0x10, 15, &[(1, 1), (5, 0), (1, 1), (5, 0), (3, 0), (1, 1), (5, 0)]),
    // 005080fc..00508e30, SP+18 et SP+28, popup inclus (recherche 282 §14).
    (11, 0x13, 100, &[(1, 1), (1, 1), (5, 0), (0, 1), (5, 0), (2, 1), (1, 0), (4, 1)]),
    // 00505f54 cas 3 -> 005094cc : agrandissement du territoire, niveau > 42.
    (43, 0x14, 101, &[(0, 1), (1, 1), (0, 0), (1, 1), (0, 0), (1, 1), (0, 0)]),
    // 00505f54 cas 4 -> 0050a68c : seconde extension, niveau >= 50.
    (50, 0x15, 102, &[(4, 1), (1, 1), (2, 0), (0, 1), (4, 0)]),
    (14, 0x17, 18, &[(6, 1), (1, 0), (6, 1), (5, 0), (6, 1), (6, 1), (6, 1), (1, 0), (6, 1), (1, 0), (5, 0)]),
    (20, 0x18, 19, &[(7, 1), (0, 0), (0, 0), (2, 1), (0, 0), (1, 1), (0, 0), (7, 1)]),
    (32, 0x11, 16, &[(2, 1), (0, 0), (2, 1), (0, 0)]),
    (34, 0x12, 17, &[(5, 1), (1, 0), (2, 1), (1, 0), (5, 1), (1, 0)]),
];

/// 004e7784 : table `0165903c` pour les niveaux exacts, puis la chaîne de
/// conditions (niveau minimum et drapeau de récit libre). `seen` répond comme
/// `006869b0` : le drapeau est déjà pris.
fn story_plan(level: u32, seen: impl Fn(u32) -> bool) -> Option<Plan> {
    if let Some(&(_, series, lines, actor, wait)) = LEVEL_STORY
        .iter()
        .find(|row: &&(u32, u32, &[(usize, usize)], Option<u32>, u64)| row.0 == level)
    {
        return Some(Plan {
            series,
            lines,
            actor,
            wait,
            flag: None,
        });
    }
    CHAIN_STORY
        .iter()
        .filter(|row| level >= row.0 && !seen(row.1))
        // Le palier de carte prime sur les conversations en retard.
        .min_by_key(|row| !(row.0 == level && matches!(row.2, 100..=102)))
        .map(|&(_, flag, series, lines)| Plan {
            series,
            lines,
            actor: None,
            wait: 0,
            flag: Some(flag),
        })
}

// File de 00507fac, 005094cc et 0050a68c. Voir recherche 282 §14.
struct Transition {
    map: u8,
    flag: u32,
    targets: &'static [(i32, i32)],
    began: Option<u64>,
    scrat_ms: u64,
    origin: Cell<Option<(Vec2, f32)>>,
}

impl Transition {
    fn new(series: u32, flag: u32) -> Option<Self> {
        let (map, targets): (_, &[_]) = match series {
            100 => (2, &[(-16, 21)]),
            101 => (3, &[(64, 64)]),
            102 => (4, &[(0, 85), (105, 105), (77, -6)]),
            _ => return None,
        };
        Some(Self {
            map,
            flag,
            targets,
            began: None,
            scrat_ms: 0,
            origin: Cell::new(None),
        })
    }
    fn switch_at(&self) -> u64 {
        if self.map == 2 {
            1000 + self.scrat_ms.max(2500)
        } else {
            0
        }
    }
    fn resume_at(&self) -> u64 {
        self.switch_at() + 1500 + self.targets.len() as u64 * 2500 + 1000
    }

    fn camera(&self, scene: &super::super::village::Projection, age: u64, clock: u64) {
        use super::super::village::cell_world;
        let point = |(x, y)| Vec2::from(cell_world(x, y));
        if age < self.switch_at() {
            let Some((from, zoom)) = self.origin.get().or_else(|| scene.story_origin()) else {
                return;
            };
            self.origin.set(Some((from, zoom)));
            let t = age.min(1000) as f32 / 1000.;
            scene.story_camera(
                from.lerp(point((-4, 7)), t),
                zoom + (2.2 - zoom) * t,
                (1000..3500).contains(&age),
            );
            if age >= 1000 {
                scene.scrat_at(clock.saturating_sub(age - 1000));
            }
            return;
        }
        let elapsed = age - self.switch_at();
        let travel = elapsed.saturating_sub(1500);
        let mut center = point((-6, -6));
        for (i, &target) in self.targets.iter().enumerate() {
            let step = travel.saturating_sub(i as u64 * 2500);
            if step == 0 {
                break;
            }
            center = center.lerp(point(target), step.min(2500) as f32 / 2500.);
        }
        scene.story_camera(center, 0.7, self.map != 2 && elapsed < 900);
    }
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
            story_flags: RefCell::new(Vec::new()),
            map_level: Cell::new(1),
        })
    }
    /// Variante de carte courante (`UI+0xa10`).
    pub(super) fn map_level(&self) -> u8 {
        self.map_level.get()
    }

    /// 006869b0 : ce récit a-t-il déjà été mis en file ?
    fn story_flag(&self, id: u32) -> bool {
        self.story_flags.borrow().contains(&id)
    }

    /// 006869b4 : marque le récit comme vu (00834598, octet +0x38).
    fn set_story_flag(&self, id: u32) {
        self.story_flags.borrow_mut().push(id)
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
    pub(super) fn draw_story(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        size: [u32; 2],
        now: u64,
    ) -> bool {
        let slot = self.story.borrow();
        let Some(story) = slot.as_ref() else {
            return false;
        };
        if let (Some(actor), Some(scene)) = (story.focus.take(), &screen.projection) {
            scene.focus_story_actor(actor)
        }
        if let Some(popup) = &story.popup {
            popup.draw_at(hud, screen, size, now.saturating_sub(story.start));
        } else if now >= story.start {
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
    pub(in crate::loading) fn abort_transition(&self, shown: u8) {
        if let Some(t) = self
            .levels
            .story
            .borrow_mut()
            .take()
            .and_then(|s| s.transition)
        {
            self.levels
                .story_flags
                .borrow_mut()
                .retain(|&flag| flag != t.flag);
            self.levels.map_level.set(shown);
        }
    }

    // Avant le dessin du monde, sur la même horloge que release_level.
    pub(in crate::loading) fn transition_frame(
        &self,
        scene: &super::super::village::Projection,
        clock: u64,
        now: u64,
    ) {
        let slot = self.levels.story.borrow();
        let Some(t) = slot.as_ref().and_then(|s| s.transition.as_ref()) else {
            return;
        };
        let Some(start) = t.began else { return };
        let age = now.saturating_sub(start);
        if age >= t.switch_at() && !self.levels.story_flag(t.flag) {
            self.levels.set_story_flag(t.flag);
            self.levels.map_level.set(t.map);
        }
        t.camera(scene, age, clock);
    }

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
            if active.popup.take().is_some() {
                if let Some(t) = active.transition.as_mut() {
                    t.began = Some(now);
                    active.start = now + t.resume_at();
                    active.dialogue.reopen(active.start);
                }
            } else if now >= active.start && active.dialogue.advance() && active.dialogue.closed() {
                *story = None;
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
            self.open_quests();
            *story = self.story_for(level, now);
        }
        true
    }

    // Un saut QA franchit les paliers précédents sans rejouer leurs dialogues.
    // Au niveau exact, c'est la transition qui doit encore changer la carte.
    pub(super) fn debug_map_level(&self, level: u32, now: u64) {
        let mut map = 1;
        let mut play = false;
        for (threshold, flag, next) in [(11, 0x13, 2), (43, 0x14, 3), (50, 0x15, 4)] {
            if level > threshold || (level == threshold && self.levels.story_flag(flag)) {
                if !self.levels.story_flag(flag) {
                    self.levels.set_story_flag(flag);
                }
                map = next;
            } else {
                self.levels.story_flags.borrow_mut().retain(|&f| f != flag);
                play |= level == threshold;
            }
        }
        self.levels.map_level.set(map);
        self.levels.opened.set(None);
        *self.levels.story.borrow_mut() = if play {
            self.story_for(level, now)
        } else {
            None
        };
    }

    fn story_for(&self, level: u32, now: u64) -> Option<Story> {
        let plan = story_plan(level, |id| self.levels.story_flag(id))?;
        let start = now + plan.wait;
        let mut transition = plan
            .flag
            .and_then(|flag| Transition::new(plan.series, flag));
        if let Some(t) = transition.as_mut().filter(|t| t.map == 2) {
            use reborn_core::anim::{Timeline, DEFAULT_TICK_MS};
            let header = super::super::load_header(&self.quest_cache, "58_004")
                .or_else(|| super::super::load_header(&self.quest_cache, "58.pak_004"))?;
            t.scrat_ms = Timeline::new(
                *header.anims.first()?,
                &header.aframes,
                header.frames.len(),
                DEFAULT_TICK_MS,
            )?
            .cycle_ms();
        }
        let (popup, lines) = if transition.is_some() {
            let key = if plan.series == 100 {
                "Dialog_BGTransition_Popup".to_owned()
            } else {
                super::super::story_key(plan.series, 1)
            };
            (
                Some(land_dialog::Dialog::story_notice(
                    &self.quest_cache,
                    &self.quest_lang,
                    &key,
                    plan.lines[0].0,
                )?),
                &plan.lines[1..],
            )
        } else {
            (None, plan.lines)
        };
        let dialogue = super::super::Dialogue::level_story(
            &self.quest_cache,
            &self.quest_lang,
            plan.series,
            lines,
        );
        if dialogue.is_none() {
            eprintln!(
                "Transition : repliques de la serie {} absentes",
                plan.series
            );
        }
        let mut dialogue = dialogue?;
        dialogue.reopen(start);
        if let Some(flag) = plan.flag.filter(|_| transition.is_none()) {
            self.levels.set_story_flag(flag)
        }
        Some(Story {
            dialogue,
            start,
            focus: Cell::new(plan.actor),
            transition,
            popup,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// `006e21f8` : échelles des planches du décor Dino (`/58` et `/60`).
    #[test]
    fn les_planches_du_decor_dino_suivent_006e21f8() {
        use super::super::village::sheet_factor;
        assert_eq!(sheet_factor(606), Some(2.));
        assert_eq!(sheet_factor(700), Some(2.));
        assert_eq!(sheet_factor(710), Some(2.));
        assert_eq!(sheet_factor(707), Some(1.33));
        assert_eq!(sheet_factor(711), Some(1.33));
        assert_eq!(sheet_factor(701), Some(1.));
        assert_eq!(sheet_factor(708), Some(1.));
        assert_eq!(sheet_factor(607), Some(1.));
        // Hors table : refusé, comme avant.
        assert_eq!(sheet_factor(702), Some(1.));
        assert_eq!(sheet_factor(999), None);
    }

    #[test]
    fn transitions_prioritaires_sans_dialogue_prealable() {
        for (level, series) in [(11, 100), (43, 101), (50, 102)] {
            assert_eq!(story_plan(level, |_| false).unwrap().series, series);
        }
    }

    #[test]
    fn transitions_respectent_les_seuils_et_les_pauses() {
        let mut flags = Vec::new();
        let mut events = Vec::new();
        for level in 3..=51 {
            if let Some(plan) = story_plan(level, |id| flags.contains(&id)) {
                if let Some(flag) = plan.flag {
                    flags.push(flag);
                    if let Some(t) = Transition::new(plan.series, flag) {
                        events.push((level, t.map, t.switch_at(), t.resume_at()));
                    }
                }
            }
        }
        assert_eq!(
            events,
            [(11, 2, 3500, 8500), (43, 3, 0, 5000), (50, 4, 0, 10000)]
        );
    }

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

    /// Table 0165903c : un niveau de la table ouvre exactement sa série, avec
    /// le nombre de répliques relevé sur les appels 006f36cc.
    #[test]
    fn la_table_ouvre_la_serie_du_niveau() {
        for (level, series, count) in [
            (4, 3, 5),
            (6, 4, 6),
            (8, 5, 6),
            (10, 6, 4),
            (13, 7, 6),
            (15, 8, 7),
            (18, 9, 7),
            (19, 10, 3),
            (23, 11, 7),
            (25, 12, 5),
            (27, 13, 8),
            (30, 14, 6),
        ] {
            let plan = story_plan(level, |_| false).expect("série attendue");
            assert_eq!(plan.series, series, "niveau {level}");
            assert_eq!(plan.lines.len(), count, "niveau {level}");
            assert!(
                plan.flag.is_none(),
                "niveau {level} : la table n'arme aucun drapeau"
            );
        }
    }

    /// Chaîne de 004e7784 : niveau minimum, puis drapeau de récit (006869b0).
    /// Chaque série n'est mise en file qu'une fois, et la branche suivante
    /// prend la main quand le drapeau est déjà posé.
    #[test]
    fn la_chaine_n_ouvre_qu_une_fois_par_drapeau() {
        for (level, series, count, flag, taken) in [
            (9, 15, 7, 0x10u32, Vec::new()),
            (11, 100, 8, 0x13, vec![0x10]),
            (43, 101, 7, 0x14, vec![0x10, 0x13]),
            (50, 102, 5, 0x15, vec![0x10, 0x13, 0x14]),
            (14, 18, 11, 0x17, vec![0x10, 0x13, 0x14, 0x15]),
            (20, 19, 8, 0x18, vec![0x10, 0x13, 0x14, 0x15, 0x17]),
            (32, 16, 4, 0x11, vec![0x10, 0x13, 0x14, 0x15, 0x17, 0x18]),
            (
                34,
                17,
                6,
                0x12,
                vec![0x10, 0x13, 0x14, 0x15, 0x17, 0x18, 0x11],
            ),
        ] {
            let plan = story_plan(level, |id| taken.contains(&id)).expect("série attendue");
            assert_eq!(plan.series, series, "niveau {level}");
            assert_eq!(plan.lines.len(), count, "niveau {level}");
            assert_eq!(plan.flag, Some(flag));
            assert_eq!(plan.wait, 0, "niveau {level} : pas d'attente 006f3c24");
            assert_eq!(plan.actor, None, "niveau {level} : pas d'acteur 006f3dfc");
            // Drapeau pris : cette série ne revient pas.
            assert_ne!(
                story_plan(level, |id| id == flag || taken.contains(&id)).map(|p| p.series),
                Some(series)
            );
        }
    }

    /// Les niveaux hors table et hors chaîne n'ouvrent rien, même drapeaux
    /// libres ; 9 et 14 gardent leur propre série. Le niveau 11 ouvre désormais
    /// la transition de décor (`00505f54` cas 2), le 43 l'agrandissement du
    /// territoire et le 50 la seconde extension.
    #[test]
    fn un_niveau_sans_histoire_n_ouvre_rien() {
        for level in [
            1, 2, 3, 5, 7, 9, 12, 16, 17, 21, 22, 24, 26, 28, 29, 31, 40, 45, 49,
        ] {
            let plan = story_plan(level, |_| true);
            assert!(plan.is_none(), "niveau {level}");
        }
    }

    /// 004e7784 cadre l'acteur par 006f3dfc et attend 1000 ms par 006f3c24
    /// pour les niveaux 4, 6 et 8 seulement.
    #[test]
    fn les_trois_seuls_niveaux_a_acteur_et_attente() {
        for (level, actor) in [(4, 2), (6, 4), (8, 3)] {
            let plan = story_plan(level, |_| false).unwrap();
            assert_eq!(plan.actor, Some(actor), "niveau {level}");
            assert_eq!(plan.wait, 1000, "niveau {level}");
        }
        for level in [10, 13, 15, 18, 19, 23, 25, 27, 30] {
            let plan = story_plan(level, |_| false).unwrap();
            assert_eq!(plan.actor, None, "niveau {level}");
            assert_eq!(plan.wait, 0, "niveau {level}");
        }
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
            // research/277 : la table 0165903c ajoute le niveau 8 (série 5)
            // et la chaîne de 004e7784 les séries 15 (9), 18 (14) et 19 (20).
            let expected = match level {
                4 | 25 => 5,
                6 | 8 | 13 | 30 => 6,
                10 => 4,
                9 | 15 | 18 | 23 => 7,
                19 => 3,
                14 => 11,
                11 | 20 => 8,
                27 => 8,
                _ => 0,
            };
            if matches!(level, 4 | 6 | 8) {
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
                if level == 11 && i == 0 {
                    now += 10224;
                    hud.transition_frame(screen.projection.as_ref().unwrap(), now, now);
                }
            }
            assert!(!hud.levels.blocked());
        }
    })
}

#[test]
#[ignore = "cache privé et écran virtuel"]
fn transitions_en_jeu() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        screen.profile_path = None;
        let size = [screen_width() as u32, screen_height() as u32];
        let scene = screen.projection.as_mut().unwrap();
        scene.passage.begin(0);
        scene.update_camera(1900, Stage::Exhausted, false).unwrap();
        let plots = scene.open_plots().to_vec();

        let mut now = 10000;
        for (level, map, switch, resume, count) in [
            (11, 2, 5224, 10224, 7),
            (43, 3, 0, 5000, 6),
            (50, 4, 0, 10000, 4),
        ] {
            let hud = screen.preview.as_mut().unwrap();
            hud.debug_command(crate::debug_menu::Command::SetLevel(level), now, None);
            let hud = screen.preview.as_ref().unwrap();
            assert_eq!(hud.map_level(), map - 1);
            let capture = |screen: &LoadingScreen, age: u64, label: &str| {
                let scene = screen.projection.as_ref().unwrap();
                let clock = now + age + 2000;
                let (ms, _) = scene
                    .draw(size, clock, Stage::Exhausted, false, false, false, None)
                    .unwrap();
                assert_eq!(ms, Some(now + age));
                screen.preview.as_ref().unwrap().levels.draw_story(
                    screen.preview.as_ref().unwrap(),
                    screen,
                    size,
                    now + age,
                );
                get_screen_data().export_png(&format!("{root}/transition-{level}-{label}.png"));
            };
            capture(&screen, 0, "intro");
            assert!(hud.release_level(Vec2::ZERO, 960, now));
            for age in [
                0,
                1500,
                3499,
                switch.max(3500) - 1,
                switch.max(3500),
                resume - 1000,
                resume,
            ] {
                screen.reload_map_if_needed(now + age + 2000);
                assert_eq!(screen.map_shown, if age < switch { map - 1 } else { map });
                let scene = screen.projection.as_ref().unwrap();
                assert!(scene.family().is_some());
                assert!(plots.iter().all(|p| scene.open_plots().contains(p)));
                if map == 2 && age >= switch {
                    assert!(scene.placement_world("spe_pirate").is_some());
                }
                if age == 1500
                    || age == 3499
                    || age == switch
                    || age + 1 == switch
                    || age == resume - 1000
                    || age == resume
                {
                    capture(&screen, age, &age.to_string());
                }
            }
            let hud = screen.preview.as_ref().unwrap();
            now += resume;
            assert!(hud.release_level(Vec2::ZERO, 960, now - 1));
            for _ in 0..count {
                assert!(hud.levels.blocked());
                assert!(hud.release_level(Vec2::ZERO, 960, now));
                now += 1000;
            }
            assert!(!hud.levels.blocked());
        }
    })
}
