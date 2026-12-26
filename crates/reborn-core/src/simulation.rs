//! Deterministic orchestration for synthetic scenarios. All actions use the
//! last injected time. No client, clock, filesystem or cache access.

use crate::breeding::{AdoptionError, Baby, Nursery};
use crate::village::{Bounds, Grid, Mask, Rect};
use crate::{BuyError, Catalog, CollectError, Game, QuestLog};
use reborn_formats::save::{encode_quests, parse_quests, SaveFile};
use std::collections::HashMap;

/// Map coordinates and grid footprint are independent inputs until their
/// conversion is established (research/26-village-rules.md).
pub struct Placement {
    pub position: (i16, i16),
    pub footprint: Rect,
    pub collision: Mask,
    pub occupation: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlaceError {
    Blocked,
    Buy(BuyError),
}

pub struct Simulation<'a> {
    catalog: &'a Catalog,
    game: Game,
    map_header: Option<Vec<u8>>,
    quests: QuestLog,
    grid: Grid,
    nursery: Nursery,
}

impl<'a> Simulation<'a> {
    /// Supply a configured Game (including balances and 21_011 steps), a
    /// grid already marked for starting objects and resolved coin prices.
    /// Production follows Catalog::production (medium confidence, research/24).
    pub fn start(
        catalog: &'a Catalog,
        game: Game,
        quests: QuestLog,
        grid: Grid,
        nursery: Nursery,
        now_ms: u64,
    ) -> Self {
        let mut sim = Self {
            catalog,
            game,
            map_header: None,
            quests,
            grid,
            nursery,
        };
        sim.tick(now_ms);
        sim.game.schedule_production(catalog);
        sim.quests.active = sim.quests.pick_active();
        sim.quests.ensure_active_status(now_ms);
        sim
    }

    pub fn game(&self) -> &Game {
        &self.game
    }
    pub fn quests(&self) -> &QuestLog {
        &self.quests
    }
    pub fn grid(&self) -> &Grid {
        &self.grid
    }
    pub fn nursery(&self) -> &Nursery {
        &self.nursery
    }

    pub fn tick(&mut self, now_ms: u64) {
        self.game.tick(now_ms);
        self.nursery.tick(now_ms);
    }

    pub fn adopt(&mut self, baby: Baby) -> Result<usize, AdoptionError> {
        self.nursery.adopt(baby)
    }

    pub fn buy_and_place(&mut self, name: &str, placement: Placement) -> Result<usize, PlaceError> {
        if self
            .grid
            .blocked(placement.footprint, placement.collision, Bounds::Strict)
        {
            return Err(PlaceError::Blocked);
        }
        let (x, y) = placement.position;
        let index = self
            .game
            .buy_and_place(self.catalog, name, x.into(), y.into())
            .map_err(PlaceError::Buy)?;
        self.grid.occupy(placement.footprint, placement.occupation);
        let completed = self.quests.on_placed(name, self.game.now_ms);
        self.reward(completed);
        Ok(index)
    }

    /// Return production alone, excluding any quest reward.
    pub fn collect(&mut self, index: usize) -> Result<u64, CollectError> {
        let amount = self.game.collect(self.catalog, index)?;
        let completed =
            self.quests
                .harvest(&self.game.objects[index].name, amount, self.game.now_ms);
        self.reward(completed);
        Ok(amount)
    }

    // Base rewards only (research/23 §2). Game.acorns holds wallet index 1
    // here, whose actual currency name remains uncertain.
    fn reward(&mut self, completed: Option<String>) {
        let Some(def) = completed.as_deref().and_then(|name| self.quests.def(name)) else {
            return;
        };
        self.game.coins = self.game.coins.saturating_add(def.reward_coins().into());
        self.game.acorns = self
            .game
            .acorns
            .saturating_add(def.reward_currency().into());
        self.game.add_xp(def.reward_xp().into());
        self.quests.ensure_active_status(self.game.now_ms);
    }

    /// Encode the three known blocks. Reject lossy map conversions (notably
    /// coordinates outside i16) instead of silently moving objects on reload.
    pub fn checkpoint(&self, base: Option<&SaveFile>) -> Result<Checkpoint, &'static str> {
        let mut map = self.game.to_save(base);
        if base.is_none() {
            if let Some(header) = &self.map_header {
                map.header.clone_from(header);
            }
        }
        let bytes = map.encode();
        if SaveFile::parse(&bytes).as_ref() != Some(&map)
            || map.objects.iter().zip(&self.game.objects).any(|(s, o)| {
                (i32::from(s.x), i32::from(s.y), s.timestamp_ms()) != (o.x, o.y, o.next_ready_ms)
            })
        {
            return Err("unrepresentable map");
        }
        let statuses = encode_quests(&self.quests.statuses);
        if parse_quests(&statuses).as_ref() != Some(&self.quests.statuses) {
            return Err("unrepresentable quest statuses");
        }
        Ok(Checkpoint {
            map: bytes,
            statuses,
            nursery: self.nursery.to_plaintext(),
            grid: self.grid.clone(),
            coins: self.game.coins,
            acorns: self.game.acorns,
            xp: self.game.xp,
            level: self.game.level,
            steps: self.game.xp_steps.clone(),
            collected: self.quests.collected.clone(),
            done_tasks: self.quests.done_tasks.clone(),
        })
    }
}

/// In-memory supplement to the original blocks. Wallet, XP, occupancy and
/// partial tasks are not inferred from opaque fields or written into them.
#[derive(Debug, PartialEq, Eq)]
pub struct Checkpoint {
    map: Vec<u8>,
    statuses: Vec<u8>,
    nursery: Vec<u8>,
    grid: Grid,
    coins: u64,
    acorns: u64,
    xp: u64,
    level: u32,
    steps: Vec<u64>,
    collected: HashMap<String, u64>,
    done_tasks: HashMap<String, Vec<String>>,
}

impl Checkpoint {
    /// Resume with the same catalog and quest definitions at an explicit time.
    pub fn resume<'a>(
        self,
        catalog: &'a Catalog,
        mut quests: QuestLog,
        now_ms: u64,
    ) -> Result<Simulation<'a>, &'static str> {
        let map = SaveFile::parse(&self.map).ok_or("invalid map")?;
        let mut game = Game::from_save(&map);
        game.coins = self.coins;
        game.acorns = self.acorns;
        game.xp = self.xp;
        game.level = self.level;
        game.xp_steps = self.steps;
        quests.statuses = parse_quests(&self.statuses).ok_or("invalid quest statuses")?;
        quests.collected = self.collected;
        quests.done_tasks = self.done_tasks;
        let nursery = Nursery::from_plaintext(&self.nursery).map_err(|_| "invalid nursery")?;
        let mut sim = Simulation::start(catalog, game, quests, self.grid, nursery, now_ms);
        sim.map_header = Some(map.header);
        Ok(sim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quests::tests::{quest_table, task_table};
    use crate::tests::tiny_catalog;
    use reborn_formats::breeding::{BreedingFile, NurserySlot};
    use reborn_formats::village::parse_village;

    // Synthetic inputs only. Combine the existing unit fixtures into one
    // quest with placement, production and a two-harvest coin threshold.
    fn quests() -> QuestLog {
        let mut log = QuestLog::from_data(&quest_table(), &task_table()).unwrap();
        log.defs[0].reward_b = 7;
        let place = log.tasks.get_mut("Test1_Task1").unwrap();
        place.entity = "deco_test".into();
        let template = place.clone();
        for (name, kind) in [("produce", 9), ("coins", 19)] {
            let mut task = template.clone();
            task.name = name.into();
            task.kind = kind;
            task.entity = "ani_test".into();
            task.e = 600;
            log.defs[0].tasks.push(name.into());
            log.tasks.insert(name.into(), task);
        }
        log
    }

    fn start(catalog: &Catalog) -> Simulation<'_> {
        let village = parse_village("0 0 100 100\n0\n1\nani_test 12 20 0 0 0 0\n").unwrap();
        let mut game = Game::new(&village);
        game.coins = 400;
        assert!(game.set_level_steps(vec![1, 5]));
        let grid = Grid::new(3, 1, vec![2, 1, 1]).unwrap();
        let mut slots = std::array::from_fn(|_| NurserySlot::empty());
        slots[1].state = 1;
        let nursery = Nursery::new(BreedingFile {
            slots,
            padding: vec![],
        });
        Simulation::start(catalog, game, quests(), grid, nursery, 100)
    }

    fn placement(x: i32) -> Placement {
        Placement {
            position: (30, 20),
            footprint: Rect {
                x,
                y: 0,
                width: 2,
                height: 1,
            },
            collision: Mask::Object(2),
            occupation: 2,
        }
    }

    fn baby() -> Baby {
        Baby {
            species: "test".into(),
            baby_id: 23,
            template_value_a: 4,
            template_value_b: 5,
            value_90: 6,
            action_code: 1,
        }
    }

    #[test]
    fn failed_actions_preserve_all_blocks_and_counters() {
        let catalog = tiny_catalog();
        let mut sim = start(&catalog);
        let before = sim.checkpoint(None).unwrap();
        for x in [0, 2] {
            assert_eq!(
                sim.buy_and_place("deco_test", placement(x)),
                Err(PlaceError::Blocked)
            );
        }
        assert!(matches!(
            sim.buy_and_place("ani_test", placement(1)),
            Err(PlaceError::Buy(BuyError::NotEnoughCoins { .. }))
        ));
        sim.tick(3_600_099);
        assert_eq!(
            sim.collect(0),
            Err(CollectError::NotReady { ready_in_ms: 1 })
        );
        assert_eq!(sim.collect(1), Err(CollectError::NoSuchObject));
        assert_eq!(before, sim.checkpoint(None).unwrap());
    }

    fn play(resume: bool) -> Checkpoint {
        let catalog = tiny_catalog();
        let mut sim = start(&catalog);
        assert_eq!(sim.quests().status("Test1").unwrap().timestamp_ms, 100);
        assert_eq!(sim.buy_and_place("deco_test", placement(1)), Ok(1));
        assert_eq!(sim.grid().cells(), &[2, 2, 2]);
        assert_eq!(sim.game().coins, 100);
        sim.tick(3_600_100);
        assert_eq!(sim.collect(0), Ok(300));
        assert_eq!(sim.game().coins, 400);
        assert_eq!(sim.adopt(baby()), Ok(1));
        if resume {
            sim = sim
                .checkpoint(None)
                .unwrap()
                .resume(&catalog, quests(), 7_200_100)
                .unwrap();
        } else {
            sim.tick(7_200_100);
        }
        assert_eq!(sim.nursery().now_ms(), sim.game().now_ms);
        assert_eq!(sim.nursery().slots()[1].timer_or_value, 6);
        assert_eq!(sim.adopt(baby()), Err(AdoptionError::NoFreeSlot));
        assert_eq!(
            sim.buy_and_place("deco_test", placement(1)),
            Err(PlaceError::Blocked)
        );
        assert!(sim.quests().is_task_done("Test1", "Test1_Task1"));
        assert!(sim.quests().is_task_done("Test1", "produce"));
        assert_eq!(sim.quests().collected["Test1"], 300);
        assert_eq!(sim.collect(0), Ok(300));
        assert_eq!(sim.game().coins, 1700);
        assert_eq!(sim.game().acorns, 7);
        assert_eq!((sim.game().level, sim.game().xp), (2, 1));
        assert_eq!(
            sim.quests().status("Test1").unwrap().timestamp_ms,
            7_200_100
        );
        let done = sim.checkpoint(None).unwrap();
        let mut loaded = done.resume(&catalog, quests(), 7_200_100).unwrap();
        assert!(loaded.quests().active.is_none());
        assert!(matches!(
            loaded.collect(0),
            Err(CollectError::NotReady { .. })
        ));
        loaded.tick(10_800_100);
        assert_eq!(loaded.collect(0), Ok(300));
        assert_eq!(loaded.game().coins, 2000);
        assert_eq!(loaded.game().acorns, 7);
        loaded.checkpoint(None).unwrap()
    }

    #[test]
    fn uninterrupted_and_resumed_runs_match() {
        assert_eq!(play(false), play(true));
    }

    #[test]
    fn preserve_header_and_reject_truncated_coordinates() {
        let catalog = tiny_catalog();
        let mut sim = start(&catalog);
        let mut base = sim.game().to_save(None);
        base.header[0] = 45;
        let checkpoint = sim.checkpoint(Some(&base)).unwrap();
        let loaded = checkpoint.resume(&catalog, quests(), 100).unwrap();
        assert_eq!(loaded.checkpoint(None).unwrap().map, base.encode());
        sim.game.objects[0].x = i32::MAX;
        assert!(sim.checkpoint(None).is_err());
    }
}
