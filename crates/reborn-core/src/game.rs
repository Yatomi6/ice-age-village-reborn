//! One E3 session. Original plaintext blocks stay separate from the in-memory
//! supplement. The caller owns tables, I/O, and the clock.
use crate::breeding::{AdoptionError, Baby, Nursery};
use crate::collections::{AchievementLog, CollectionLog, CollectionReward, World};
use crate::minigames::{
    Currency, KungFuScoringRules, MiniGame, MiniGameProgress, MiniGameRun, PlayMode, RewardScale,
    RunError, RunResult, Sourced, UnlockRules,
};
use crate::simulation::{
    Checkpoint, Commerce, PlaceError, Placement, Simulation, Site, Stage, TradeError,
};
use crate::village::Grid;
use crate::{Catalog, CollectError, Game, QuestLog};
use reborn_formats::save::{encode_quests, parse_quests, SaveFile};

#[derive(Clone, Copy)]
pub struct Blocks<'a> {
    pub map: &'a [u8],
    pub statuses: &'a [u8],
    pub nursery: &'a [u8],
    pub collections: &'a [u8],
    pub achievements: &'a [u8],
}

pub struct Tables<'a> {
    pub catalog: &'a Catalog,
    pub quests: QuestLog,
    pub collections: &'a [u8],
    pub achievements: &'a [u8],
}

/// Explicit inputs for fields that cannot be recovered from the five blocks.
/// Supply an occupied grid and sites in map order, as in Commerce::start.
pub struct Initial {
    pub commerce: Commerce,
    pub grid: Grid,
    pub sites: Vec<Site>,
    pub coins: u64,
    pub acorns: u64,
    pub level: u32,
    pub xp: u64,
    pub steps: Vec<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Snapshot {
    simulation: Checkpoint,
    collections: Vec<u8>,
    achievements: Vec<u8>,
    arcade: Arcade,
}

impl Snapshot {
    pub fn blocks(&self) -> Blocks<'_> {
        Blocks {
            map: &self.simulation.map,
            statuses: &self.simulation.statuses,
            nursery: &self.simulation.nursery,
            collections: &self.collections,
            achievements: &self.achievements,
        }
    }

    /// Reuse the same tables. Time is injected again, including offline elapsed time.
    pub fn resume<'a>(self, tables: Tables<'a>, now_ms: u64) -> Result<Session<'a>, &'static str> {
        let (collections, achievements) = tables.logs(self.blocks())?;
        let simulation = self
            .simulation
            .resume(tables.catalog, tables.quests, now_ms)?;
        Ok(Session {
            simulation,
            collections,
            achievements,
            arcade: self.arcade,
        })
    }
}

// The format parsers reserve capacity from the declared count. Bound it
// before parsing, even when a truncated block would later fail re-encoding.
fn check_count(bytes: &[u8], version: Option<&str>, minimum: usize) -> Result<(), &'static str> {
    let mut data = bytes;
    if let Some(version) = version {
        data = data
            .strip_prefix(&(version.len() as u16).to_le_bytes())
            .and_then(|tail| tail.strip_prefix(version.as_bytes()))
            .ok_or("unsupported save version")?;
    }
    let (count, records) = data
        .split_first_chunk::<4>()
        .ok_or("missing record count")?;
    if u32::from_le_bytes(*count) as usize > records.len() / minimum {
        return Err("truncated save records");
    }
    Ok(())
}

impl Tables<'_> {
    fn logs(&self, blocks: Blocks<'_>) -> Result<(CollectionLog, AchievementLog), &'static str> {
        check_count(
            blocks.collections,
            Some(reborn_formats::collections::COLLECTIONS_VERSION),
            2 + 16,
        )?;
        check_count(blocks.achievements, None, 2 + 1)?;
        let collections = CollectionLog::from_plaintext(self.collections, blocks.collections)
            .ok_or("invalid collections")?;
        let achievements = AchievementLog::from_plaintext(self.achievements, blocks.achievements)
            .ok_or("invalid achievements")?;
        // Never silently discard unknown entries or reset an unsupported version.
        if collections.to_plaintext() != blocks.collections
            || achievements.to_plaintext() != blocks.achievements
        {
            return Err("non-canonical logs or mismatched tables");
        }
        Ok((collections, achievements))
    }
}

pub struct Session<'a> {
    simulation: Simulation<'a>,
    collections: CollectionLog,
    achievements: AchievementLog,
    arcade: Arcade,
}

impl<'a> Session<'a> {
    /// Cold import. E3 initializes missing production deadlines and activates
    /// the first pending quest. Partial tasks and mini-game records start empty.
    pub fn load(
        blocks: Blocks<'_>,
        mut tables: Tables<'a>,
        initial: Initial,
        now_ms: u64,
    ) -> Result<Self, &'static str> {
        let map = SaveFile::parse(blocks.map).ok_or("invalid map")?;
        check_count(
            blocks.statuses,
            Some(reborn_formats::save::QUEST_STATUS_VERSION),
            2 + 35,
        )?;
        let statuses = parse_quests(blocks.statuses).ok_or("invalid quest statuses")?;
        let nursery = Nursery::from_plaintext(blocks.nursery).map_err(|_| "invalid nursery")?;
        if map.encode() != blocks.map
            || encode_quests(&statuses) != blocks.statuses
            || nursery.to_plaintext() != blocks.nursery
        {
            return Err("lossy or non-canonical input");
        }
        let (collections, achievements) = tables.logs(blocks)?;
        let mut game = Game::from_save(&map);
        game.coins = initial.coins;
        game.acorns = initial.acorns;
        game.level = initial.level;
        game.xp = initial.xp;
        if !game.set_level_steps(initial.steps) || game.level != initial.level {
            return Err("invalid level or XP steps");
        }
        tables.quests.done_tasks.clear();
        tables.quests.collected.clear();
        tables.quests.progress.clear();
        let mut simulation = initial.commerce.start(
            tables.catalog,
            game,
            tables.quests.with_statuses(statuses),
            initial.grid,
            nursery,
            initial.sites,
            now_ms,
        )?;
        simulation.set_map_header(map.header);
        Ok(Self {
            simulation,
            collections,
            achievements,
            arcade: Arcade::new(),
        })
    }

    pub fn snapshot(&self) -> Result<Snapshot, &'static str> {
        Ok(Snapshot {
            simulation: self.simulation.checkpoint(None)?,
            collections: self.collections.to_plaintext(),
            achievements: self.achievements.to_plaintext(),
            arcade: self.arcade.clone(),
        })
    }

    pub fn simulation(&self) -> &Simulation<'a> {
        &self.simulation
    }
    /// Accepte une quête (C14) : marque son statut activé et la rend active.
    pub fn accept_quest(&mut self, name: &str, now_ms: u64) -> bool {
        self.simulation.accept_quest(name, now_ms)
    }
    pub fn collections(&self) -> &CollectionLog {
        &self.collections
    }
    pub fn achievements(&self) -> &AchievementLog {
        &self.achievements
    }
    pub fn take_sns_notifications(&mut self) -> Vec<(u16, String)> {
        self.achievements.take_sns_notifications()
    }
    pub fn tick(&mut self, now_ms: u64) {
        self.simulation.tick(now_ms);
    }

    fn level_changed(&mut self, previous: u32) {
        let level = self.simulation.game().level;
        if level != previous {
            self.achievements.on_level(level);
        }
    }

    pub fn buy_and_place(&mut self, name: &str, placement: Placement) -> Result<usize, PlaceError> {
        let level = self.simulation.game().level;
        let index = self.simulation.buy_and_place(name, placement)?;
        self.level_changed(level);
        Ok(index)
    }

    pub fn place_from_stock(
        &mut self,
        name: &str,
        placement: Placement,
    ) -> Result<usize, PlaceError> {
        let level = self.simulation.game().level;
        let index = self.simulation.place_from_stock(name, placement)?;
        self.level_changed(level);
        Ok(index)
    }

    pub fn store(&mut self, index: usize, units: u32) -> Result<(), TradeError> {
        self.simulation.store(index, units)
    }
    pub fn sell(&mut self, index: usize) -> Result<u64, TradeError> {
        self.simulation.sell(index)
    }
    pub fn adopt(&mut self, mut baby: Baby) -> Result<usize, AdoptionError> {
        // Match Nursery::from_plaintext so resuming cannot rename a new adoption.
        baby.species = reborn_formats::breeding::normalize_species_name(&baby.species).to_owned();
        self.simulation.adopt(baby)
    }

    pub fn collect(&mut self, index: usize, stage: Stage) -> Result<u64, CollectError> {
        let level = self.simulation.game().level;
        let coins = self.simulation.collect_at_stage(index, stage)?;
        self.level_changed(level);
        Ok(coins)
    }

    /// Supply the resolved T1 event explicitly. Completion and reward gating
    /// are distinct. Coins/acorns are already credited, bonuses are reported only.
    pub fn collection_event(
        &mut self,
        entity: &str,
        template_flag: u16,
        stage: u16,
        world: World,
    ) -> Vec<CollectionReward> {
        let pending: Vec<_> = self
            .collections
            .defs()
            .iter()
            .filter(|d| {
                d.animals.iter().any(|a| a == entity) && !self.collections.is_complete(&d.name)
            })
            .map(|d| d.name.clone())
            .collect();
        let rewards = self
            .collections
            .on_event(entity, template_flag, stage, world);
        for name in pending {
            if self.collections.is_complete(&name) {
                self.achievements.on_collection_completed(&name);
            }
        }
        for r in &rewards {
            self.simulation.credit(r.coins.into(), r.acorns.into());
        }
        // Kind 21: completed collections count (absolute value).
        let completed = self
            .collections
            .defs()
            .iter()
            .filter(|d| self.collections.is_complete(&d.name))
            .count() as u32;
        self.simulation.advance_absolute(21, completed);
        self.collections.take_rewards();
        self.collections.take_notifications();
        rewards
    }

    pub fn progress(&self, game: MiniGame) -> &MiniGameProgress {
        match game {
            MiniGame::KungFuScrat => &self.arcade.kung_fu,
            MiniGame::SidEggRescue => &self.arcade.sid,
        }
    }

    pub fn run(&self) -> Option<&MiniGameRun> {
        self.arcade.run.as_ref()
    }

    /// One run per session. Entry costs are resolved outside W1.
    pub fn start_run(
        &mut self,
        game: MiniGame,
        mode: PlayMode,
        rules: &UnlockRules,
    ) -> Result<(), StartError> {
        if self.run().is_some() {
            return Err(StartError::Busy);
        }
        if !rules.is_mini_game_unlocked(game, self.simulation.game().level) {
            return Err(StartError::Locked);
        }
        let mut run = self.progress(game).start(mode);
        run.start(self.simulation.game().now_ms)
            .map_err(StartError::Run)?;
        self.arcade.run = Some(run);
        // Kind 26: play a mini-game (default increment).
        self.simulation.advance_increment(26, 1);
        Ok(())
    }

    pub fn play(&mut self, action: Input<'_>) -> Result<(), RunError> {
        let now = self.simulation.game().now_ms;
        let run = self.arcade.run.as_mut().ok_or(RunError::InvalidState)?;
        match action {
            Input::Pause => run.pause(now),
            Input::Resume => run.resume(now),
            Input::Waves => run.kung_fu_begin_waves(now),
            Input::Hit { score, combo } => run.kung_fu_hit(now, score, combo),
            Input::Miss => run.kung_fu_miss(now),
            Input::Jackpot(rules, duration) => {
                run.kung_fu_begin_jackpot_bonus(now, rules, duration)
            }
            Input::EndJackpot => run.kung_fu_end_jackpot_bonus(now),
            Input::Cleanup => run.kung_fu_cleanup(now),
            Input::Bubble(score) => run.sid_bubble(now, score),
            Input::Depth(distance) => run.sid_depth(now, distance),
            Input::Results => match run.game {
                MiniGame::KungFuScrat => run.kung_fu_show_results(now),
                MiniGame::SidEggRescue => run.sid_show_results(now),
            },
        }
    }

    /// W1 reports tokens without identifying their E3 slot. Only coins and
    /// acorns in the result have already been applied.
    pub fn finish_run(&mut self, scale: &RewardScale) -> Result<RunResult, RunError> {
        let run = self.arcade.run.as_mut().ok_or(RunError::InvalidState)?;
        let game = run.game;
        let progress = match run.game {
            MiniGame::KungFuScrat => &mut self.arcade.kung_fu,
            MiniGame::SidEggRescue => &mut self.arcade.sid,
        };
        let payout = if run.mode == PlayMode::Practice {
            None
        } else {
            scale.payout_for(run.score).map(|p| p.value.clone())
        };
        let result = run.finish(progress, self.simulation.game().now_ms, payout)?;
        self.arcade.run = None;
        if game == MiniGame::KungFuScrat {
            // Kind 39: Kung-Fu Scrat high score (absolute value).
            if let Some(score) = self.arcade.kung_fu.high_score {
                self.simulation
                    .advance_absolute(39, score.min(u32::MAX as u64) as u32);
            }
        }
        if let Some(bundle) = &result.payout {
            for reward in &bundle.amounts {
                match reward.currency {
                    Currency::Coins => self.simulation.credit(reward.amount, 0),
                    Currency::Acorns => self.simulation.credit(0, reward.amount),
                    Currency::Tokens => {}
                }
            }
        }
        Ok(result)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum StartError {
    Locked,
    Busy,
    Run(RunError),
}

pub enum Input<'a> {
    Pause,
    Resume,
    Waves,
    Hit { score: u64, combo: u64 },
    Miss,
    Jackpot(&'a KungFuScoringRules, &'a Sourced<u64>),
    EndJackpot,
    Cleanup,
    Bubble(u64),
    Depth(u64),
    Results,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Arcade {
    kung_fu: MiniGameProgress,
    sid: MiniGameProgress,
    run: Option<MiniGameRun>,
}

impl Arcade {
    fn new() -> Self {
        Self {
            kung_fu: MiniGameProgress::new(MiniGame::KungFuScrat),
            sid: MiniGameProgress::new(MiniGame::SidEggRescue),
            run: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::tests::{achievement_table, collection_table};
    use crate::minigames::{Confidence, RewardAmount, RewardBand, RewardBundle};
    use crate::simulation::tests::{baby, catalog_e3, market, placement, quests};
    use reborn_formats::breeding::{BreedingFile, NurserySlot};
    use reborn_formats::save::HEADER_LEN;

    // Synthetic tables, events and balances only.
    struct Fixture {
        catalog: Catalog,
        collections: Vec<u8>,
        achievements: Vec<u8>,
    }
    impl Fixture {
        fn new() -> Self {
            Self {
                catalog: catalog_e3(),
                collections: collection_table(),
                achievements: achievement_table(),
            }
        }

        fn tables(&self) -> Tables<'_> {
            let mut quests = quests();
            quests.tasks.get_mut("Test1_Task1").unwrap().entity = "deco".into();
            Tables {
                catalog: &self.catalog,
                quests,
                collections: &self.collections,
                achievements: &self.achievements,
            }
        }

        fn initial(&self) -> Initial {
            Initial {
                commerce: market(),
                grid: Grid::new(6, 1, vec![1; 6]).unwrap(),
                sites: vec![],
                coins: 400,
                acorns: 60,
                level: 4,
                xp: 0,
                steps: vec![5; 4],
            }
        }

        fn load(&self) -> Session<'_> {
            let mut slots = std::array::from_fn(|_| NurserySlot::empty());
            slots[0].state = 1;
            let blocks = Blocks {
                map: &SaveFile {
                    header: vec![0xab; HEADER_LEN],
                    objects: vec![],
                }
                .encode(),
                statuses: &encode_quests(&[]),
                nursery: &BreedingFile {
                    slots,
                    padding: vec![0; 3],
                }
                .encode(),
                collections: &CollectionLog::from_table(&self.collections)
                    .unwrap()
                    .to_plaintext(),
                achievements: &AchievementLog::from_table(&self.achievements)
                    .unwrap()
                    .to_plaintext(),
            };
            Session::load(blocks, self.tables(), self.initial(), 1000).unwrap()
        }
    }

    fn source<T>(value: T) -> Sourced<T> {
        Sourced::new(value, "synthetic", Confidence::High)
    }
    fn rules(level: u32) -> UnlockRules {
        UnlockRules {
            kung_fu_scrat: source(level),
            sid_egg_rescue: source(level),
            dino_world_access: source(level),
            dino_world_free_unlock: source(level),
        }
    }

    fn scenario(resume: bool) -> Snapshot {
        let f = Fixture::new();
        let mut s = f.load();
        assert_eq!(s.buy_and_place("deco", placement(0)), Ok(0));
        assert!(s.achievements().is_unlocked("level_05"));
        assert!(s.simulation().quests().is_task_done("Test1", "Test1_Task1"));
        assert_eq!(s.buy_and_place("ani_test", placement(2)), Ok(1));
        assert_eq!(s.adopt(baby()), Ok(0));
        s.collection_event("ani_a", 0, 4, World::Ice);
        s.start_run(MiniGame::SidEggRescue, PlayMode::Free, &rules(5))
            .unwrap();
        s.play(Input::Bubble(17)).unwrap();
        s.tick(1500);
        s.collect(1, Stage::Base).unwrap();
        s.play(Input::Pause).unwrap();
        let snap = s.snapshot().unwrap();
        assert_eq!(&snap.blocks().map[..HEADER_LEN], &[0xab; HEADER_LEN]);
        if resume {
            s = snap.resume(f.tables(), 2000).unwrap();
        } else {
            s.tick(2000);
        }
        assert_eq!(s.simulation().nursery().now_ms(), 2000);
        assert_eq!(s.simulation().nursery().slots()[0].species, "test");
        s.play(Input::Resume).unwrap();
        s.play(Input::Results).unwrap();
        let scale = RewardScale::new(vec![RewardBand {
            minimum_score: source(17),
            payout: source(RewardBundle {
                amounts: vec![RewardAmount {
                    currency: Currency::Coins,
                    amount: 7,
                }],
            }),
        }])
        .unwrap();
        let before = s.simulation().game().coins;
        assert_eq!(s.finish_run(&scale).unwrap().elapsed_ms, 500);
        assert_eq!(s.finish_run(&scale), Err(RunError::InvalidState));
        assert_eq!(s.progress(MiniGame::SidEggRescue).high_score, Some(17));
        assert_eq!(s.collection_event("ani_b", 0, 4, World::Ice).len(), 1);
        assert!(s.collection_event("ani_b", 0, 4, World::Ice).is_empty());
        assert_eq!(s.simulation().game().coins, before + 7 + 5000);
        assert!(s.achievements().is_unlocked("collect_a_ach"));
        s.collect(1, Stage::Base).unwrap();
        s.tick(2500);
        s.collect(1, Stage::Base).unwrap();
        assert_ne!(s.simulation().quests().active.as_deref(), Some("Test1"));
        s.store(0, 1).unwrap();
        assert_eq!(s.simulation().stock("deco"), 1);
        let expected = s.snapshot().unwrap();
        let loaded = s.snapshot().unwrap().resume(f.tables(), 2500).unwrap();
        assert_eq!(loaded.snapshot().unwrap(), expected);
        expected
    }

    #[test]
    fn offline_resume_matches_continuous_play() {
        assert_eq!(scenario(false), scenario(true));
    }

    #[test]
    fn failed_actions_preserve_session() {
        let f = Fixture::new();
        let mut s = f.load();
        let game = MiniGame::KungFuScrat;
        assert_eq!(
            s.start_run(game, PlayMode::Practice, &rules(5)),
            Err(StartError::Locked)
        );
        s.start_run(game, PlayMode::Practice, &rules(4)).unwrap();
        let before = s.snapshot().unwrap();
        assert_eq!(s.play(Input::Bubble(99)), Err(RunError::InvalidState));
        assert_eq!(
            s.finish_run(&RewardScale::default()),
            Err(RunError::InvalidState)
        );
        assert_eq!(
            s.buy_and_place("deco", placement(6)),
            Err(PlaceError::Blocked)
        );
        assert_eq!(s.snapshot().unwrap(), before);
        s.play(Input::Waves).unwrap();
        s.play(Input::Hit {
            score: 12,
            combo: 1,
        })
        .unwrap();
        s.play(Input::Results).unwrap();
        assert_eq!(s.finish_run(&RewardScale::default()).unwrap().score, 12);
    }

    #[test]
    fn canonical_blocks_reload_and_lossy_inputs_fail() {
        let f = Fixture::new();
        let snap = f.load().snapshot().unwrap();
        let blocks = snap.blocks();
        let loaded = Session::load(blocks, f.tables(), f.initial(), 1000).unwrap();
        assert_eq!(loaded.snapshot().unwrap(), snap);
        let mut bad = blocks;
        bad.statuses = &blocks.statuses[..blocks.statuses.len() - 1];
        assert!(Session::load(bad, f.tables(), f.initial(), 1000).is_err());
        bad = blocks;
        let count = u32::MAX.to_le_bytes();
        bad.achievements = &count;
        assert!(Session::load(bad, f.tables(), f.initial(), 1000).is_err());
        let mut extra = blocks.map.to_vec();
        extra.push(55);
        assert!(Session::load(
            Blocks {
                map: &extra,
                ..blocks
            },
            f.tables(),
            f.initial(),
            1000
        )
        .is_err());
    }
}
