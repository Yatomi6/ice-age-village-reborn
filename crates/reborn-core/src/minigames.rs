//! Deterministic progress and run state for the documented mini-games.
//!
//! Unlock requirements are supplied from table `21_018`. Score settings and
//! reward scales are supplied by the caller because the numerical values are
//! remote-configured or not yet decoded. No wall clock, renderer, or network
//! access is used here; callers inject timestamps and resolved game events.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MiniGame {
    KungFuScrat,
    SidEggRescue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    High,
    Medium,
    Low,
}

/// A value tied to its evidence instead of an undocumented gameplay default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sourced<T> {
    pub value: T,
    pub source: String,
    pub confidence: Confidence,
}

impl<T> Sourced<T> {
    pub fn new(value: T, source: impl Into<String>, confidence: Confidence) -> Self {
        Self {
            value,
            source: source.into(),
            confidence,
        }
    }
}

/// Levels are read from `21_018`; they are deliberately not embedded here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlockRules {
    pub kung_fu_scrat: Sourced<u32>,
    pub sid_egg_rescue: Sourced<u32>,
    pub dino_world_access: Sourced<u32>,
    pub dino_world_free_unlock: Sourced<u32>,
}

impl UnlockRules {
    pub fn is_mini_game_unlocked(&self, game: MiniGame, level: u32) -> bool {
        let required = match game {
            MiniGame::KungFuScrat => self.kung_fu_scrat.value,
            MiniGame::SidEggRescue => self.sid_egg_rescue.value,
        };
        level >= required
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Coins,
    Acorns,
    Tokens,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewardAmount {
    pub currency: Currency,
    pub amount: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RewardBundle {
    pub amounts: Vec<RewardAmount>,
}

/// One externally-sourced score threshold and its corresponding payout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewardBand {
    pub minimum_score: Sourced<u64>,
    pub payout: Sourced<RewardBundle>,
}

/// Empty when no reward table has been decoded; never substitutes guessed payouts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RewardScale {
    bands: Vec<RewardBand>,
}

impl RewardScale {
    pub fn new(mut bands: Vec<RewardBand>) -> Result<Self, RewardScaleError> {
        bands.sort_by_key(|band| band.minimum_score.value);
        if bands
            .windows(2)
            .any(|pair| pair[0].minimum_score.value == pair[1].minimum_score.value)
        {
            return Err(RewardScaleError::DuplicateThreshold);
        }
        Ok(Self { bands })
    }

    /// Highest known threshold not exceeding the score, if any.
    pub fn payout_for(&self, score: u64) -> Option<&Sourced<RewardBundle>> {
        self.bands
            .iter()
            .rev()
            .find(|band| score >= band.minimum_score.value)
            .map(|band| &band.payout)
    }

    pub fn bands(&self) -> &[RewardBand] {
        &self.bands
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewardScaleError {
    DuplicateThreshold,
}

/// Score thresholds/settings for Kung Fu Scrat. Values must come from a
/// captured remote settings profile; M1 found the identifiers, not their values.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KungFuSettings {
    values: BTreeMap<u32, Sourced<f32>>,
}

impl KungFuSettings {
    pub fn insert(&mut self, setting_id: u32, value: Sourced<f32>) -> Option<Sourced<f32>> {
        self.values.insert(setting_id, value)
    }

    pub fn get(&self, setting_id: u32) -> Option<&Sourced<f32>> {
        self.values.get(&setting_id)
    }
}

/// Setting identifiers observed in `research/28-mini-jeux-dino.md` §5.4.
/// Their numerical values are not present in the APK and are never defaulted.
pub mod kung_fu_setting_id {
    pub const DURATION: u32 = 0x2d1;
    pub const DURATION_REARM: u32 = 0x2e4;
    pub const JACKPOT_SCORE: u32 = 0x2ea;
    pub const TARGET_TIME_INTERVAL: u32 = 0x2c1;
    pub const TARGET_TIME_BONUS: u32 = 0x2be;
    pub const POINT_TIME_INTERVAL: u32 = 0x2e1;
    pub const POINT_TIME_BONUS: u32 = 0x2bf;

    pub fn tier_time_budget(level: u32) -> Option<u32> {
        level.checked_mul(3).and_then(|n| 0x77u32.checked_add(n))
    }

    pub fn tier_target_score(level: u32) -> Option<u32> {
        level.checked_mul(3).and_then(|n| 0x78u32.checked_add(n))
    }

    pub fn tier_points_per_unit(level: u32) -> Option<u32> {
        level.checked_mul(3).and_then(|n| 0x79u32.checked_add(n))
    }
}

/// One tier's interpretation of the remote Kung Fu Scrat settings. The
/// thresholds and formula mapping are medium confidence; the values themselves
/// remain externally supplied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KungFuTier {
    pub target_score: u64,
    pub time_budget_ms: u64,
    pub points_per_unit: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KungFuScoringRules {
    pub tiers: Vec<Sourced<KungFuTier>>,
    pub jackpot_score: Option<Sourced<u64>>,
    pub rewards: RewardScale,
}

impl KungFuScoringRules {
    /// Selects the greatest supplied tier target reached by the current score.
    pub fn reached_tier(&self, score: u64) -> Option<usize> {
        self.tiers
            .iter()
            .enumerate()
            .filter(|(_, tier)| score >= tier.value.target_score)
            .max_by_key(|(_, tier)| tier.value.target_score)
            .map(|(index, _)| index)
    }

    pub fn is_jackpot(&self, score: u64) -> Option<bool> {
        self.jackpot_score
            .as_ref()
            .map(|threshold| score >= threshold.value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayMode {
    Paid,
    Free,
    Practice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    Ready,
    Running,
    Paused,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    KungFuScrat(KungFuPhase),
    SidEggRescue(SidEggRescuePhase),
}

/// The code documents engine states 1, 2, 3/4 and 6/7; state 8 is the
/// timed jackpot bonus. Win/loss is not distinguished in the available notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KungFuPhase {
    Startup,
    Waves,
    Results,
    Cleanup,
    JackpotBonus { ends_at_ms: u64 },
}

/// Sid's screens establish an active dive and a result screen, not its
/// internal gameplay loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidEggRescuePhase {
    Diving,
    Results,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStats {
    KungFuScrat {
        hits: u64,
        misses: u64,
        max_combo: u64,
    },
    SidEggRescue {
        bubbles: u64,
        deepest_distance: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiniGameProgress {
    pub game: MiniGame,
    pub high_score: Option<u64>,
    pub best_distance: Option<u64>,
    pub completed_runs: u64,
}

impl MiniGameProgress {
    pub fn new(game: MiniGame) -> Self {
        Self {
            game,
            high_score: None,
            best_distance: None,
            completed_runs: 0,
        }
    }

    pub fn start(&self, mode: PlayMode) -> MiniGameRun {
        MiniGameRun::new(self.game, mode)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunResult {
    pub game: MiniGame,
    pub score: u64,
    pub elapsed_ms: u64,
    pub new_record: bool,
    pub stats: RunStats,
    pub payout: Option<RewardBundle>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunError {
    WrongProgressGame,
    InvalidState,
    TimeWentBackwards,
    TimeOverflow,
    ScoreBelowJackpot,
    BonusNotElapsed,
    PracticeReward,
}

/// A single run. Inputs carry resolved score changes because the original
/// point-award computation is not fully available for either game's runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiniGameRun {
    pub game: MiniGame,
    pub mode: PlayMode,
    pub state: RunState,
    pub phase: GamePhase,
    pub score: u64,
    stats: RunStats,
    started_at_ms: Option<u64>,
    last_transition_ms: Option<u64>,
    paused_at_ms: Option<u64>,
    paused_total_ms: u64,
}

impl MiniGameRun {
    fn new(game: MiniGame, mode: PlayMode) -> Self {
        let stats = match game {
            MiniGame::KungFuScrat => RunStats::KungFuScrat {
                hits: 0,
                misses: 0,
                max_combo: 0,
            },
            MiniGame::SidEggRescue => RunStats::SidEggRescue {
                bubbles: 0,
                deepest_distance: None,
            },
        };
        Self {
            game,
            mode,
            state: RunState::Ready,
            phase: match game {
                MiniGame::KungFuScrat => GamePhase::KungFuScrat(KungFuPhase::Startup),
                MiniGame::SidEggRescue => GamePhase::SidEggRescue(SidEggRescuePhase::Diving),
            },
            score: 0,
            stats,
            started_at_ms: None,
            last_transition_ms: None,
            paused_at_ms: None,
            paused_total_ms: 0,
        }
    }

    pub fn stats(&self) -> &RunStats {
        &self.stats
    }

    pub fn start(&mut self, now_ms: u64) -> Result<(), RunError> {
        if self.state != RunState::Ready {
            return Err(RunError::InvalidState);
        }
        self.state = RunState::Running;
        self.phase = match self.game {
            MiniGame::KungFuScrat => GamePhase::KungFuScrat(KungFuPhase::Startup),
            MiniGame::SidEggRescue => GamePhase::SidEggRescue(SidEggRescuePhase::Diving),
        };
        self.started_at_ms = Some(now_ms);
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn pause(&mut self, now_ms: u64) -> Result<(), RunError> {
        self.require_running_time(now_ms)?;
        self.state = RunState::Paused;
        self.paused_at_ms = Some(now_ms);
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn resume(&mut self, now_ms: u64) -> Result<(), RunError> {
        if self.state != RunState::Paused {
            return Err(RunError::InvalidState);
        }
        let paused_at = self.paused_at_ms.ok_or(RunError::InvalidState)?;
        if now_ms < paused_at {
            return Err(RunError::TimeWentBackwards);
        }
        self.paused_total_ms = self.paused_total_ms.saturating_add(now_ms - paused_at);
        self.paused_at_ms = None;
        self.last_transition_ms = Some(now_ms);
        self.state = RunState::Running;
        Ok(())
    }

    pub fn kung_fu_hit(
        &mut self,
        now_ms: u64,
        awarded_score: u64,
        combo: u64,
    ) -> Result<(), RunError> {
        self.require_game_time(MiniGame::KungFuScrat, now_ms)?;
        if self.phase != GamePhase::KungFuScrat(KungFuPhase::Waves) {
            return Err(RunError::InvalidState);
        }
        self.score = self.score.saturating_add(awarded_score);
        if let RunStats::KungFuScrat {
            hits, max_combo, ..
        } = &mut self.stats
        {
            *hits = hits.saturating_add(1);
            *max_combo = (*max_combo).max(combo);
        }
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn kung_fu_miss(&mut self, now_ms: u64) -> Result<(), RunError> {
        self.require_game_time(MiniGame::KungFuScrat, now_ms)?;
        if self.phase != GamePhase::KungFuScrat(KungFuPhase::Waves) {
            return Err(RunError::InvalidState);
        }
        if let RunStats::KungFuScrat { misses, .. } = &mut self.stats {
            *misses = misses.saturating_add(1);
        }
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn kung_fu_begin_waves(&mut self, now_ms: u64) -> Result<(), RunError> {
        self.require_game_time(MiniGame::KungFuScrat, now_ms)?;
        if self.phase != GamePhase::KungFuScrat(KungFuPhase::Startup) {
            return Err(RunError::InvalidState);
        }
        self.phase = GamePhase::KungFuScrat(KungFuPhase::Waves);
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn kung_fu_show_results(&mut self, now_ms: u64) -> Result<(), RunError> {
        self.require_game_time(MiniGame::KungFuScrat, now_ms)?;
        if self.phase != GamePhase::KungFuScrat(KungFuPhase::Waves) {
            return Err(RunError::InvalidState);
        }
        self.phase = GamePhase::KungFuScrat(KungFuPhase::Results);
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn kung_fu_begin_jackpot_bonus(
        &mut self,
        now_ms: u64,
        rules: &KungFuScoringRules,
        duration_ms: &Sourced<u64>,
    ) -> Result<(), RunError> {
        self.require_game_time(MiniGame::KungFuScrat, now_ms)?;
        if self.phase != GamePhase::KungFuScrat(KungFuPhase::Results) {
            return Err(RunError::InvalidState);
        }
        if rules.is_jackpot(self.score) != Some(true) {
            return Err(RunError::ScoreBelowJackpot);
        }
        let ends_at_ms = now_ms
            .checked_add(duration_ms.value)
            .ok_or(RunError::TimeOverflow)?;
        self.phase = GamePhase::KungFuScrat(KungFuPhase::JackpotBonus { ends_at_ms });
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn kung_fu_end_jackpot_bonus(&mut self, now_ms: u64) -> Result<(), RunError> {
        self.require_game_time(MiniGame::KungFuScrat, now_ms)?;
        let GamePhase::KungFuScrat(KungFuPhase::JackpotBonus { ends_at_ms }) = self.phase else {
            return Err(RunError::InvalidState);
        };
        if now_ms < ends_at_ms {
            return Err(RunError::BonusNotElapsed);
        }
        self.phase = GamePhase::KungFuScrat(KungFuPhase::Results);
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn kung_fu_cleanup(&mut self, now_ms: u64) -> Result<(), RunError> {
        self.require_game_time(MiniGame::KungFuScrat, now_ms)?;
        if self.phase != GamePhase::KungFuScrat(KungFuPhase::Results) {
            return Err(RunError::InvalidState);
        }
        self.phase = GamePhase::KungFuScrat(KungFuPhase::Cleanup);
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn sid_bubble(&mut self, now_ms: u64, awarded_score: u64) -> Result<(), RunError> {
        self.require_game_time(MiniGame::SidEggRescue, now_ms)?;
        if self.phase != GamePhase::SidEggRescue(SidEggRescuePhase::Diving) {
            return Err(RunError::InvalidState);
        }
        self.score = self.score.saturating_add(awarded_score);
        if let RunStats::SidEggRescue { bubbles, .. } = &mut self.stats {
            *bubbles = bubbles.saturating_add(1);
        }
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn sid_show_results(&mut self, now_ms: u64) -> Result<(), RunError> {
        self.require_game_time(MiniGame::SidEggRescue, now_ms)?;
        if self.phase != GamePhase::SidEggRescue(SidEggRescuePhase::Diving) {
            return Err(RunError::InvalidState);
        }
        self.phase = GamePhase::SidEggRescue(SidEggRescuePhase::Results);
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn sid_depth(&mut self, now_ms: u64, distance: u64) -> Result<(), RunError> {
        self.require_game_time(MiniGame::SidEggRescue, now_ms)?;
        if self.phase != GamePhase::SidEggRescue(SidEggRescuePhase::Diving) {
            return Err(RunError::InvalidState);
        }
        if let RunStats::SidEggRescue {
            deepest_distance, ..
        } = &mut self.stats
        {
            *deepest_distance = Some(deepest_distance.unwrap_or(0).max(distance));
        }
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    pub fn finish(
        &mut self,
        progress: &mut MiniGameProgress,
        now_ms: u64,
        payout: Option<RewardBundle>,
    ) -> Result<RunResult, RunError> {
        if progress.game != self.game {
            return Err(RunError::WrongProgressGame);
        }
        let can_finish = match (self.game, self.phase) {
            (
                MiniGame::KungFuScrat,
                GamePhase::KungFuScrat(KungFuPhase::Results | KungFuPhase::Cleanup),
            ) => true,
            (MiniGame::SidEggRescue, GamePhase::SidEggRescue(SidEggRescuePhase::Results)) => true,
            _ => false,
        };
        if !can_finish {
            return Err(RunError::InvalidState);
        }
        if self.mode == PlayMode::Practice && payout.is_some() {
            return Err(RunError::PracticeReward);
        }
        let elapsed_ms = match self.state {
            RunState::Running => {
                self.require_running_time(now_ms)?;
                let started = self.started_at_ms.ok_or(RunError::InvalidState)?;
                now_ms - started - self.paused_total_ms
            }
            RunState::Paused => {
                let paused = self.paused_at_ms.ok_or(RunError::InvalidState)?;
                if now_ms < paused {
                    return Err(RunError::TimeWentBackwards);
                }
                let started = self.started_at_ms.ok_or(RunError::InvalidState)?;
                paused - started - self.paused_total_ms
            }
            RunState::Ready | RunState::Finished => return Err(RunError::InvalidState),
        };

        let new_record = progress.high_score.map_or(true, |best| self.score > best);
        progress.high_score = Some(
            progress
                .high_score
                .map_or(self.score, |best| best.max(self.score)),
        );
        if let RunStats::SidEggRescue {
            deepest_distance: Some(distance),
            ..
        } = &self.stats
        {
            progress.best_distance = Some(
                progress
                    .best_distance
                    .map_or(*distance, |best| best.max(*distance)),
            );
        }
        progress.completed_runs = progress.completed_runs.saturating_add(1);
        if self.game == MiniGame::KungFuScrat {
            self.phase = GamePhase::KungFuScrat(KungFuPhase::Cleanup);
        }
        self.state = RunState::Finished;
        self.last_transition_ms = Some(now_ms);

        Ok(RunResult {
            game: self.game,
            score: self.score,
            elapsed_ms,
            new_record,
            stats: self.stats.clone(),
            payout,
        })
    }

    fn require_game_time(&self, game: MiniGame, now_ms: u64) -> Result<(), RunError> {
        if self.game != game {
            return Err(RunError::InvalidState);
        }
        self.require_running_time(now_ms)
    }

    fn require_running_time(&self, now_ms: u64) -> Result<(), RunError> {
        if self.state != RunState::Running {
            return Err(RunError::InvalidState);
        }
        if self.last_transition_ms.is_some_and(|last| now_ms < last) {
            return Err(RunError::TimeWentBackwards);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DinoWorldAvailability {
    Locked,
    EarlyUnlockAvailable,
    Unlocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DinoWorldProgress {
    pub unlocked: bool,
    pub visits: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DinoWorldError {
    BelowAccessLevel,
    AlreadyUnlocked,
    NotUnlocked,
    NotEarlyUnlock,
    NotEnoughAcorns { price: u64, have: u64 },
}

impl DinoWorldProgress {
    pub fn availability(&self, level: u32, rules: &UnlockRules) -> DinoWorldAvailability {
        if self.unlocked || level >= rules.dino_world_free_unlock.value {
            DinoWorldAvailability::Unlocked
        } else if level >= rules.dino_world_access.value {
            DinoWorldAvailability::EarlyUnlockAvailable
        } else {
            DinoWorldAvailability::Locked
        }
    }

    /// Apply an early-unlock transaction using an explicitly sourced price.
    /// The price is not known from the APK; caller supplies the resolved value.
    pub fn purchase_early(
        &mut self,
        level: u32,
        rules: &UnlockRules,
        acorns: &mut u64,
        price: &Sourced<u64>,
    ) -> Result<(), DinoWorldError> {
        if level < rules.dino_world_access.value {
            return Err(DinoWorldError::BelowAccessLevel);
        }
        if self.unlocked {
            return Err(DinoWorldError::AlreadyUnlocked);
        }
        if level >= rules.dino_world_free_unlock.value {
            return Err(DinoWorldError::NotEarlyUnlock);
        }
        if *acorns < price.value {
            return Err(DinoWorldError::NotEnoughAcorns {
                price: price.value,
                have: *acorns,
            });
        }
        *acorns -= price.value;
        self.unlocked = true;
        Ok(())
    }

    /// Record an explicit free unlock (for example, the documented VIP benefit).
    pub fn grant_free_unlock(
        &mut self,
        level: u32,
        rules: &UnlockRules,
    ) -> Result<(), DinoWorldError> {
        if level < rules.dino_world_access.value {
            return Err(DinoWorldError::BelowAccessLevel);
        }
        self.unlocked = true;
        Ok(())
    }

    pub fn record_visit(&mut self, level: u32, rules: &UnlockRules) -> Result<(), DinoWorldError> {
        if self.availability(level, rules) != DinoWorldAvailability::Unlocked {
            return Err(DinoWorldError::NotUnlocked);
        }
        self.visits = self.visits.saturating_add(1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> UnlockRules {
        UnlockRules {
            kung_fu_scrat: Sourced::new(3, "synthetic 21_018 fixture", Confidence::High),
            sid_egg_rescue: Sourced::new(30, "synthetic 21_018 fixture", Confidence::High),
            dino_world_access: Sourced::new(25, "synthetic 21_018 fixture", Confidence::High),
            dino_world_free_unlock: Sourced::new(35, "synthetic 21_018 fixture", Confidence::High),
        }
    }

    #[test]
    fn unlocks_use_supplied_table_values() {
        let rules = rules();
        assert!(!rules.is_mini_game_unlocked(MiniGame::KungFuScrat, 2));
        assert!(rules.is_mini_game_unlocked(MiniGame::KungFuScrat, 3));
        assert!(!rules.is_mini_game_unlocked(MiniGame::SidEggRescue, 29));
        assert!(rules.is_mini_game_unlocked(MiniGame::SidEggRescue, 30));
    }

    #[test]
    fn reward_scale_returns_only_a_sourced_matching_band() {
        let scale = RewardScale::new(vec![
            RewardBand {
                minimum_score: Sourced::new(100, "synthetic config", Confidence::Medium),
                payout: Sourced::new(
                    RewardBundle {
                        amounts: vec![RewardAmount {
                            currency: Currency::Acorns,
                            amount: 2,
                        }],
                    },
                    "synthetic config",
                    Confidence::Medium,
                ),
            },
            RewardBand {
                minimum_score: Sourced::new(10, "synthetic config", Confidence::Medium),
                payout: Sourced::new(
                    RewardBundle::default(),
                    "synthetic config",
                    Confidence::Medium,
                ),
            },
        ])
        .unwrap();
        assert!(scale.payout_for(9).is_none());
        assert_eq!(scale.payout_for(10).unwrap().source, "synthetic config");
        assert_eq!(scale.payout_for(99).unwrap().value, RewardBundle::default());
        assert_eq!(scale.payout_for(100).unwrap().value.amounts[0].amount, 2);
        assert!(RewardScale::new(vec![
            RewardBand {
                minimum_score: Sourced::new(4, "fixture", Confidence::Low),
                payout: Sourced::new(RewardBundle::default(), "fixture", Confidence::Low),
            },
            RewardBand {
                minimum_score: Sourced::new(4, "fixture", Confidence::Low),
                payout: Sourced::new(RewardBundle::default(), "fixture", Confidence::Low),
            },
        ])
        .is_err());
    }

    #[test]
    fn kung_fu_tier_and_jackpot_require_supplied_thresholds() {
        let rules = KungFuScoringRules {
            tiers: vec![
                Sourced::new(
                    KungFuTier {
                        target_score: 10,
                        time_budget_ms: 1000,
                        points_per_unit: 2,
                    },
                    "synthetic remote profile",
                    Confidence::Medium,
                ),
                Sourced::new(
                    KungFuTier {
                        target_score: 20,
                        time_budget_ms: 1500,
                        points_per_unit: 3,
                    },
                    "synthetic remote profile",
                    Confidence::Medium,
                ),
            ],
            jackpot_score: Some(Sourced::new(
                25,
                "synthetic remote profile",
                Confidence::Medium,
            )),
            rewards: RewardScale::default(),
        };
        assert_eq!(rules.reached_tier(19), Some(0));
        assert_eq!(rules.reached_tier(20), Some(1));
        assert_eq!(rules.is_jackpot(24), Some(false));
        assert_eq!(rules.is_jackpot(25), Some(true));
        assert_eq!(KungFuScoringRules::default().is_jackpot(100), None);
    }

    #[test]
    fn kung_fu_run_tracks_score_combo_and_deterministic_active_time() {
        let mut progress = MiniGameProgress::new(MiniGame::KungFuScrat);
        let mut run = progress.start(PlayMode::Paid);
        run.start(100).unwrap();
        run.kung_fu_begin_waves(100).unwrap();
        run.kung_fu_hit(300, 7, 1).unwrap();
        run.kung_fu_hit(450, 5, 3).unwrap();
        run.kung_fu_miss(500).unwrap();
        run.kung_fu_show_results(500).unwrap();
        assert_eq!(run.kung_fu_miss(500), Err(RunError::InvalidState));
        run.pause(600).unwrap();
        assert_eq!(run.resume(1600), Ok(()));
        let result = run.finish(&mut progress, 2100, None).unwrap();
        assert_eq!(result.elapsed_ms, 1000);
        assert_eq!(result.score, 12);
        assert!(result.new_record);
        assert_eq!(
            result.stats,
            RunStats::KungFuScrat {
                hits: 2,
                misses: 1,
                max_combo: 3
            }
        );
        assert_eq!(progress.high_score, Some(12));
        assert_eq!(progress.completed_runs, 1);
    }

    #[test]
    fn kung_fu_jackpot_bonus_uses_injected_duration_and_time() {
        let mut progress = MiniGameProgress::new(MiniGame::KungFuScrat);
        let mut run = progress.start(PlayMode::Paid);
        run.start(0).unwrap();
        run.kung_fu_begin_waves(1).unwrap();
        run.kung_fu_hit(2, 50, 1).unwrap();
        run.kung_fu_show_results(3).unwrap();
        let scoring = KungFuScoringRules {
            jackpot_score: Some(Sourced::new(50, "synthetic profile", Confidence::Medium)),
            ..KungFuScoringRules::default()
        };
        let bonus_time = Sourced::new(6000, "FUN_006a3608", Confidence::Medium);
        run.kung_fu_begin_jackpot_bonus(4, &scoring, &bonus_time)
            .unwrap();
        assert_eq!(
            run.phase,
            GamePhase::KungFuScrat(KungFuPhase::JackpotBonus { ends_at_ms: 6004 })
        );
        assert_eq!(
            run.kung_fu_end_jackpot_bonus(6003),
            Err(RunError::BonusNotElapsed)
        );
        assert_eq!(run.kung_fu_end_jackpot_bonus(6004), Ok(()));
        run.kung_fu_cleanup(6005).unwrap();
        run.finish(&mut progress, 6005, None).unwrap();
    }

    #[test]
    fn sid_run_records_bubbles_distance_and_best_score() {
        let mut progress = MiniGameProgress::new(MiniGame::SidEggRescue);
        let mut run = progress.start(PlayMode::Free);
        run.start(10).unwrap();
        run.sid_bubble(100, 3).unwrap();
        run.sid_depth(150, 50).unwrap();
        run.sid_depth(200, 40).unwrap();
        run.sid_show_results(200).unwrap();
        assert_eq!(run.sid_bubble(200, 1), Err(RunError::InvalidState));
        let result = run.finish(&mut progress, 210, None).unwrap();
        assert_eq!(result.elapsed_ms, 200);
        assert_eq!(
            result.stats,
            RunStats::SidEggRescue {
                bubbles: 1,
                deepest_distance: Some(50)
            }
        );
        assert_eq!(progress.best_distance, Some(50));
    }

    #[test]
    fn run_rejects_invalid_transitions_time_regression_and_practice_payout() {
        let mut progress = MiniGameProgress::new(MiniGame::KungFuScrat);
        let mut run = progress.start(PlayMode::Practice);
        assert_eq!(run.pause(0), Err(RunError::InvalidState));
        run.start(10).unwrap();
        run.kung_fu_begin_waves(10).unwrap();
        assert_eq!(run.kung_fu_miss(9), Err(RunError::TimeWentBackwards));
        run.kung_fu_show_results(10).unwrap();
        assert_eq!(
            run.finish(&mut progress, 11, Some(RewardBundle::default())),
            Err(RunError::PracticeReward)
        );
        assert_eq!(
            run.finish(&mut progress, 9, None),
            Err(RunError::TimeWentBackwards)
        );
        assert_eq!(run.finish(&mut progress, 11, None).unwrap().payout, None);
    }

    #[test]
    fn dino_world_requires_explicit_early_unlock_or_free_level() {
        let rules = rules();
        let mut world = DinoWorldProgress::default();
        assert_eq!(
            world.availability(24, &rules),
            DinoWorldAvailability::Locked
        );
        assert_eq!(
            world.availability(25, &rules),
            DinoWorldAvailability::EarlyUnlockAvailable
        );
        assert_eq!(
            world.record_visit(25, &rules),
            Err(DinoWorldError::NotUnlocked)
        );

        let price = Sourced::new(4, "synthetic store config", Confidence::Medium);
        let mut acorns = 3;
        assert_eq!(
            world.purchase_early(25, &rules, &mut acorns, &price),
            Err(DinoWorldError::NotEnoughAcorns { price: 4, have: 3 })
        );
        assert_eq!(acorns, 3);
        acorns = 4;
        world
            .purchase_early(25, &rules, &mut acorns, &price)
            .unwrap();
        assert_eq!(acorns, 0);
        world.record_visit(25, &rules).unwrap();
        assert_eq!(world.visits, 1);

        let mut free_at_35 = DinoWorldProgress::default();
        assert_eq!(
            free_at_35.availability(35, &rules),
            DinoWorldAvailability::Unlocked
        );
        free_at_35.record_visit(35, &rules).unwrap();
    }

    #[test]
    fn setting_identifiers_do_not_imply_values() {
        let mut settings = KungFuSettings::default();
        assert!(settings.get(kung_fu_setting_id::DURATION).is_none());
        settings.insert(
            kung_fu_setting_id::DURATION,
            Sourced::new(12.0, "synthetic remote profile", Confidence::Medium),
        );
        assert_eq!(
            settings.get(kung_fu_setting_id::DURATION).unwrap().value,
            12.0
        );
        assert_eq!(kung_fu_setting_id::tier_target_score(2), Some(0x7e));
        assert_eq!(kung_fu_setting_id::tier_time_budget(u32::MAX), None);
    }
}
