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

impl Tables<'_> {
    fn logs(&self, blocks: Blocks<'_>) -> Result<(CollectionLog, AchievementLog), &'static str> {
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
    pub fn adopt(&mut self, baby: Baby) -> Result<usize, AdoptionError> {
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
