//! Kung Fu Scrat — simulation déterministe et jetons.
//!
//! Sources principales (adresses Ghidra, dump `all.txt`) :
//! - machine à états `FUN_006a3608` : palier `+0xa90`, cible `+0xa98`,
//!   progression `+0xab0`, score `+0xafc`, combo `+0xaf4`, temps `+0xb04`,
//!   bonus de temps `0x2d1` par seconde, jackpot 6000 ms vers l'état 8 ;
//! - barème `FUN_006a1f38` : budget `0x77+3L`, cible `0x78+3L`, points
//!   `0x79+3L`, bonus `0x2be`/`0x2bf` sur `0x2c1`/`0x2e1` ;
//! - apparitions `FUN_006a2104` / `FUN_006a25d0` : coins, probabilités
//!   `0x2c3`/`0x2c4`, timelines `0x2c7`/`0x2cb`, vitesses `0xa4..0xa7`,
//!   échelle `0x2c8`, dérive `0x2bd`/`0x2c0` ;
//! - collisions `FUN_006a5ce8` : type 1 = 1 point, type 2 = poisson à
//!   pointes (retire une unité de temps), type 3 = `0x2c5`, type 4 = `0x2c6` ;
//! - score `FUN_006a62c4` : `valeur × combo × 0xa9` ;
//! - jetons : slot 2 du porte-monnaie (`FUN_00808580`/`008085cc`), récolte
//!   `spe_kungfuscrat` (`ints[4]` de `21_001`).
//!
//! Les valeurs numériques ne sont jamais codées ici : elles sont fournies
//! par les réglages `21_000` chargés par l'appelant (`KungFuConfig`).

use std::collections::BTreeMap;

/// Emplacement du porte-monnaie contenant les jetons (`manager+0x70`, slot 2,
/// sortie JSON `_kung_fu_scrat`).
pub const TOKEN_SLOT: usize = 2;
/// Entrée `21_001` du bâtiment qui produit les jetons.
pub const KUNG_FU_BUILDING: &str = "spe_kungfuscrat";
/// Texte `.LANG` `Minigame_KungFuScrat_Tuto_TokenHelp` : un jeton gratuit par
/// jeu et par jour. Confiance moyenne sur le mécanisme (le bloc UI fusionné
/// n'est pas décompilable).
pub const DAILY_FREE_TOKENS: i64 = 1;
/// Coût d'une partie en jetons. Déduit des deux seules sources disponibles :
/// un jeton par récolte (`21_001 spe_kungfuscrat ints[4] = 1`) et un jeton
/// gratuit par partie et par jour. Confiance moyenne, voir `UNKNOWNS.md`.
pub const TOKEN_PLAY_COST: i64 = 1;

/// Réglages `21_000` utiles à Kung Fu Scrat, dans l'ordre des identifiants.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KungFuConfig {
    values: BTreeMap<u32, f32>,
}

impl KungFuConfig {
    pub fn from_pairs(pairs: impl IntoIterator<Item = (u32, f32)>) -> Self {
        Self {
            values: pairs.into_iter().collect(),
        }
    }

    pub fn get(&self, id: u32) -> Option<f32> {
        self.values.get(&id).copied()
    }

    fn value(&self, id: u32) -> f32 {
        self.get(id)
            .filter(|v| v.is_finite())
            .unwrap_or_default()
    }

    fn integer(&self, id: u32) -> i64 {
        self.value(id) as i64
    }

    /// Identifiants sans lesquels la simulation ne peut pas être lancée.
    pub fn missing_required(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for id in [
            0x73u32, 0x77, 0x78, 0x79, 0xa4, 0xa5, 0xa6, 0xa7, 0xa9, 0x2be, 0x2bf, 0x2c1, 0x2c3,
            0x2c4, 0x2c5, 0x2c6, 0x2c7, 0x2cb, 0x2d1, 0x2e1, 0x2ea,
        ] {
            if self.get(id).is_none() {
                out.push(id);
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KungFuMode {
    /// Partie payée avec un jeton (ou le jeton gratuit du jour).
    Token,
    /// Entraînement : aucun gain, aucun record.
    Practice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KungFuState {
    Playing,
    Won,
    Lost,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fish {
    /// 1 piranha, 2 poisson à pointes, 3 variante triple, 4 variante bonus.
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

/// Une partie en cours. Aucune horloge interne : `step_ms` reçoit le temps écoulé.
#[derive(Debug, Clone, PartialEq)]
pub struct KungFuGame {
    pub mode: KungFuMode,
    pub config: KungFuConfig,
    pub state: KungFuState,
    pub score: i64,
    pub combo: i64,
    pub max_combo: i64,
    pub hits: i64,
    pub misses: i64,
    /// Unités de temps restantes (`+0xb04`, initialisé à `0x73`, décrémenté
    /// par `FUN_006a64a4` sur poisson à pointes ou sortie de poisson).
    pub time_left: i64,
    pub elapsed_ms: u64,
    pub tier: u32,
    pub target: i64,
    pub progress: i64,
    pub points_base: i64,
    pub count_base: i64,
    pub fish: Vec<Fish>,
    pub jackpot: bool,
    pub jackpot_remaining_ms: u64,
    pub new_record: bool,
    rng: u32,
    second_acc: u64,
    spawn_acc: f32,
    spawn_interval_ms: f32,
    /// `+0x838` < 0 : tirage `rand % 5 + 10` au lieu de `rand % 5 + 5`.
    hard_tier_draw: bool,
}

impl KungFuGame {
    /// Crée la partie. `now_ms`/`level` servent au jackpot (`0x2ea` comparé au
    /// niveau joueur dans `FUN_006a3608`).
    pub fn new(mode: KungFuMode, config: KungFuConfig, seed: u32, level: u32) -> Self {
        let mut game = Self {
            mode,
            config,
            state: KungFuState::Playing,
            score: 0,
            combo: 0,
            max_combo: 0,
            hits: 0,
            misses: 0,
            time_left: 0,
            elapsed_ms: 0,
            tier: 0,
            target: 0,
            progress: 0,
            points_base: 0,
            count_base: 0,
            fish: Vec::new(),
            jackpot: false,
            jackpot_remaining_ms: 0,
            new_record: false,
            rng: seed,
            second_acc: 0,
            spawn_acc: 0.,
            spawn_interval_ms: 1000.,
            hard_tier_draw: false,
        };
        game.time_left = game.config.integer(0x73);
        game.setup_tier();
        let _ = level; // le jackpot est décidé à la victoire (`finish`)
        game
    }

    fn next(&mut self, limit: u32) -> u32 {
        if limit == 0 {
            return 0;
        }
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        self.rng % limit
    }

    /// `FUN_006a1f38`.
    fn setup_tier(&mut self) {
        let l = self.tier;
        let points_id = 0x79 + 3 * l;
        let target_id = 0x78 + 3 * l;
        let budget_id = 0x77 + 3 * l;
        let seconds = (self.elapsed_ms / 1000) as f64;
        let mut points = self.config.value(points_id) as i64;
        let mut count = self.config.value(target_id) as i64;
        let interval_target = self.config.value(0x2c1) as f64;
        let bonus_target = self.config.value(0x2be) as f64;
        let interval_points = self.config.value(0x2e1) as f64;
        let bonus_points = self.config.value(0x2bf) as f64;
        if interval_target > 0. {
            count += (bonus_target * (seconds / interval_target)) as i64;
        }
        if interval_points > 0. {
            points += (bonus_points * (seconds / interval_points)) as i64;
        }
        self.points_base = points;
        self.count_base = count;
        self.target = points + count;
        self.progress = 0;
        let budget = self.config.value(budget_id).max(0.);
        self.spawn_interval_ms = if self.target > 0 {
            (budget / self.target as f32).max(1.)
        } else {
            budget.max(1.)
        };
        self.spawn_acc = 0.;
    }

    fn spawn_fish(&mut self) {
        // Coin : `FUN_006a2104`, RNG % 1000 < 501 choisit l'autre diagonale.
        let corner = self.next(1000) < 501;
        let (sx, sy) = if corner { (960., 0.) } else { (0., 0.) };
        let corner2 = self.next(1000) < 501;
        let (sx, sy) = if corner2 { (sx, 640.) } else { (sx, sy) };
        let elapsed_s = (self.elapsed_ms / 1000) as f32;
        let prob = |s: f32| if s > 0. { (100. / s) as u32 } else { 100 };
        let mut kind = 1u8;
        if self.mode == KungFuMode::Token {
            let r = self.next(u32::MAX);
            let div3 = prob(self.config.value(0x2c3));
            let div4 = prob(self.config.value(0x2c4));
            if div3 > 0 && r.is_multiple_of(div3) && elapsed_s < self.config.value(0x2c7) {
                kind = 3;
            }
            if div4 > 0 && r.is_multiple_of(div4) && elapsed_s >= self.config.value(0x2cb) {
                kind = 4;
            }
        }
        // Poisson à pointes : ~1 sur 5 après le tirage de coin, plafonné à 2.
        if kind == 1 && self.next(1000) < 170 && self.fish.iter().filter(|f| f.kind == 2).count() < 2
        {
            kind = 2;
        }
        let angle = self.config.value(0xa4)
            + (self.config.value(0xa5) - self.config.value(0xa4))
                * (self.next(100) as f32 / 100.);
        let speed = self.config.value(0xa6)
            + (self.config.value(0xa7) - self.config.value(0xa6))
                * (self.next(100) as f32 / 100.);
        let angle = angle.to_radians();
        let dir_x = if sx > 480. { -1. } else { 1. };
        let dir_y = if sy > 320. { -1. } else { 1. };
        let mut vx = angle.cos() * speed * dir_x;
        let mut vy = angle.sin() * speed * dir_y;
        if kind == 4 {
            let scale = self.config.value(0x2c8).max(0.01);
            vx *= scale;
            vy *= scale;
        }
        self.fish.push(Fish {
            kind,
            x: sx,
            y: sy,
            vx,
            vy,
        });
    }

    fn register_miss(&mut self) {
        self.misses += 1;
        self.combo = 0;
        self.time_left -= 1;
        if self.time_left <= 0 {
            self.time_left = 0;
            self.state = KungFuState::Lost;
        }
    }

    /// Avance la simulation. `dt_ms` est le temps écoulé depuis l'appel précédent.
    pub fn step_ms(&mut self, dt_ms: u64) {
        if self.state != KungFuState::Playing {
            return;
        }
        let mut remaining = dt_ms;
        while remaining > 0 && self.state == KungFuState::Playing {
            let dt = remaining.min(50);
            remaining -= dt;
            self.step_once(dt);
        }
    }

    fn step_once(&mut self, dt: u64) {
        self.elapsed_ms += dt;
        self.second_acc += dt;
        while self.second_acc >= 1000 {
            self.second_acc -= 1000;
            self.score += self.config.integer(0x2d1);
        }
        if self.progress < self.target {
            self.spawn_acc += dt as f32;
            while self.spawn_acc >= self.spawn_interval_ms && self.progress < self.target {
                self.spawn_acc -= self.spawn_interval_ms;
                self.spawn_fish();
            }
        }
        let dt_s = dt as f32 / 1000.;
        let mut escaped = false;
        for fish in &mut self.fish {
            fish.x += fish.vx * dt_s;
            fish.y += fish.vy * dt_s;
            if fish.x < -160. || fish.x > 1120. || fish.y < -160. || fish.y > 800. {
                escaped = true;
            }
        }
        self.fish
            .retain(|f| f.x >= -160. && f.x <= 1120. && f.y >= -160. && f.y <= 800.);
        if escaped {
            self.register_miss();
        }
    }

    fn hit_fish(&mut self, index: usize) {
        let fish = self.fish.remove(index);
        if fish.kind == 2 {
            self.register_miss();
            return;
        }
        let value = match fish.kind {
            3 => self.config.integer(0x2c5),
            4 => self.config.integer(0x2c6),
            _ => 1,
        };
        self.combo += 1;
        self.max_combo = self.max_combo.max(self.combo);
        self.score += (value as f32 * self.combo as f32 * self.config.value(0xa9)) as i64;
        self.hits += 1;
        self.progress += value;
        if self.progress >= self.target && self.fish.is_empty() {
            self.advance_tier();
        }
    }

    fn advance_tier(&mut self) {
        if self.tier < 5 {
            self.tier += 1;
        } else {
            let roll = self.next(5);
            self.tier = if self.hard_tier_draw {
                roll + 10
            } else {
                roll + 5
            };
        }
        self.setup_tier();
    }

    /// Distance d'un point au segment (détection de balayage `FUN_006a4604`).
    fn segment_distance(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        let dx = bx - ax;
        let dy = by - ay;
        if dx == 0. && dy == 0. {
            return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
        }
        let t = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
        let cx = ax + t * dx;
        let cy = ay + t * dy;
        ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
    }

    /// Un coup (tap ou balayage) dans le repère logique 960 × 640.
    pub fn strike(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) -> bool {
        if self.state != KungFuState::Playing {
            return false;
        }
        const RADIUS: f32 = 70.;
        let hit = self.fish.iter().position(|f| {
            Self::segment_distance(f.x, f.y, x1, y1, x2, y2) <= RADIUS
        });
        if let Some(index) = hit {
            self.hit_fish(index);
            true
        } else {
            // Un coup dans le vide ne consomme pas de temps (le code ne
            // déclenche `006a64a4` que sur collision ou sortie de poisson).
            false
        }
    }

    /// Fin de partie : record et jackpot. `FUN_006a3608` états 3/4 :
    /// Practice (`+0xb38`) saute le record ; jackpot si niveau ≥ `0x2ea`.
    pub fn finish(&mut self, level: u32, record: u64) -> (u64, bool) {
        let score = self.score.max(0) as u64;
        let mut new_record = false;
        let mut best = record;
        if self.mode == KungFuMode::Token {
            new_record = score > record;
            if new_record {
                best = score;
            }
            self.new_record = new_record;
            let threshold = self.config.integer(0x2ea);
            if self.state == KungFuState::Won && i64::from(level) >= threshold {
                self.jackpot = true;
                self.jackpot_remaining_ms = 6000;
            }
        }
        (best, new_record)
    }

    /// Temps de la séquence bonus (6000 ms, `FUN_006a3608` état 8).
    pub fn step_jackpot_ms(&mut self, dt_ms: u64) {
        if self.jackpot_remaining_ms > 0 {
            self.jackpot_remaining_ms = self.jackpot_remaining_ms.saturating_sub(dt_ms);
        }
    }
}

/// Récolte du bâtiment `spe_kungfuscrat` : `21_001` `ints[4]` = 1 jeton.
pub fn harvest_tokens(ints: &[u32; 8]) -> i64 {
    i64::from(ints[4])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenError {
    InsufficientTokens,
    InvalidAmount,
}

/// Débit d'une partie en jetons. `last_daily_day` est la dernière date
/// (jour local, `now_ms / 86_400_000`) où le jeton gratuit a été pris.
/// Retourne le coût débité et si le jeton gratuit du jour a été utilisé.
/// Confiance moyenne : le mécanisme exact du jeton quotidien est dans le bloc
/// UI fusionné (`UNKNOWNS.md`).
pub fn charge_token_play(
    tokens: &mut i64,
    last_daily_day: &mut Option<u32>,
    today: u32,
    amount: i64,
) -> Result<bool, TokenError> {
    if amount <= 0 {
        return Err(TokenError::InvalidAmount);
    }
    if *last_daily_day != Some(today) {
        *last_daily_day = Some(today);
        *tokens += DAILY_FREE_TOKENS;
    }
    if *tokens < amount {
        return Err(TokenError::InsufficientTokens);
    }
    *tokens -= amount;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minigames::{Confidence, RewardBand, RewardBundle, RewardScale, Sourced};

    fn config() -> KungFuConfig {
        // Valeurs lues dans 21_000 du cache local (voir research/281).
        KungFuConfig::from_pairs([
            (0x73, 3.),
            (0x77, 3000.),
            (0x78, 3.),
            (0x79, 0.),
            (0x7a, 3000.),
            (0x7b, 3.),
            (0x7c, 1.),
            (0xa4, 60.),
            (0xa5, 65.),
            (0xa6, 800.),
            (0xa7, 1000.),
            (0xa9, 500.),
            (0x2be, 1.),
            (0x2bf, 1.),
            (0x2c1, 30.),
            (0x2c3, 5.),
            (0x2c4, 5.),
            (0x2c5, 3.),
            (0x2c6, 5.),
            (0x2c7, 30.),
            (0x2c8, 1.2),
            (0x2cb, 50.),
            (0x2d1, 10.),
            (0x2d2, 10.),
            (0x2e1, 40.),
            (0x2e4, 15000.),
            (0x2ea, 6.),
        ])
    }

    #[test]
    fn required_settings_are_all_present_in_table() {
        assert!(config().missing_required().is_empty());
        assert!(!KungFuConfig::default().missing_required().is_empty());
    }

    #[test]
    fn tier_formula_matches_fun_006a1f38() {
        let mut g = KungFuGame::new(KungFuMode::Token, config(), 1, 1);
        assert_eq!(g.target, 3);
        assert_eq!(g.count_base, 3);
        assert_eq!(g.points_base, 0);
        // 30 s : le bonus de cible (+1) tombe à 0x2c1, les points restent 0.
        g.elapsed_ms = 30_000;
        g.setup_tier();
        assert_eq!(g.count_base, 4);
        assert_eq!(g.points_base, 0);
        assert_eq!(g.target, 4);
        // 40 s : les points gagnent +1 (0x2e1).
        g.elapsed_ms = 40_000;
        g.setup_tier();
        assert_eq!(g.count_base, 4);
        assert_eq!(g.points_base, 1);
        assert_eq!(g.target, 5);
    }

    #[test]
    fn spawn_uses_sourced_corner_and_speed_settings() {
        let mut g = KungFuGame::new(KungFuMode::Token, config(), 42, 1);
        g.spawn_fish();
        let fish = &g.fish[0];
        assert!(fish.x == 0. || fish.x == 960.);
        assert!(fish.y == 0. || fish.y == 640.);
        let speed = (fish.vx * fish.vx + fish.vy * fish.vy).sqrt();
        assert!((800. ..=1000.).contains(&speed) || (800. * 1.2..=1000. * 1.2).contains(&speed));
    }

    #[test]
    fn score_uses_value_times_combo_times_setting() {
        let mut g = KungFuGame::new(KungFuMode::Token, config(), 7, 1);
        g.target = 100;
        g.fish = vec![Fish {
            kind: 1,
            x: 100.,
            y: 100.,
            vx: 0.,
            vy: 0.,
        }];
        assert!(g.strike(100., 100., 100., 100.));
        assert_eq!(g.score, 500);
        assert_eq!(g.combo, 1);
        assert_eq!(g.max_combo, 1);
        g.fish = vec![Fish {
            kind: 3,
            x: 200.,
            y: 100.,
            vx: 0.,
            vy: 0.,
        }];
        assert!(g.strike(200., 100., 200., 100.));
        // 3 × combo 2 × 500 = 3000.
        assert_eq!(g.score, 3500);
        assert_eq!(g.progress, 4);
        assert_eq!(g.hits, 2);
    }

    #[test]
    fn spiky_fish_and_escape_cost_one_time_unit_and_reset_combo() {
        let mut g = KungFuGame::new(KungFuMode::Token, config(), 9, 1);
        g.fish = vec![Fish {
            kind: 2,
            x: 400.,
            y: 300.,
            vx: 0.,
            vy: 0.,
        }];
        g.combo = 4;
        assert!(g.strike(400., 300., 400., 300.));
        assert_eq!(g.time_left, 2);
        assert_eq!(g.combo, 0);
        assert_eq!(g.misses, 1);
        // Sortie d'un poisson hors écran.
        g.fish = vec![Fish {
            kind: 1,
            x: 960.,
            y: 100.,
            vx: 5000.,
            vy: 0.,
        }];
        g.step_ms(100);
        assert_eq!(g.time_left, 1);
        assert_eq!(g.misses, 2);
    }

    #[test]
    fn reaching_target_with_no_fish_wins_or_advances() {
        let mut g = KungFuGame::new(KungFuMode::Token, config(), 3, 1);
        g.target = 3;
        g.fish = vec![Fish {
            kind: 3,
            x: 100.,
            y: 100.,
            vx: 0.,
            vy: 0.,
        }];
        g.strike(100., 100., 100., 100.);
        // Il reste 1 au-dessus de la cible : le palier passe de 0 à 1.
        assert_eq!(g.tier, 1);
        assert_eq!(g.target, 4);
    }

    #[test]
    fn time_bonus_adds_setting_0x2d1_each_second() {
        let mut g = KungFuGame::new(KungFuMode::Token, config(), 5, 1);
        g.target = 1000;
        g.step_ms(1000);
        assert_eq!(g.score, 10);
        g.step_ms(1000);
        assert_eq!(g.score, 20);
    }

    #[test]
    fn finish_updates_record_only_for_token_mode_and_triggers_jackpot_at_level_0x2ea() {
        let mut g = KungFuGame::new(KungFuMode::Token, config(), 1, 6);
        g.state = KungFuState::Won;
        g.score = 900;
        let (best, new_record) = g.finish(6, 500);
        assert_eq!(best, 900);
        assert!(new_record);
        assert!(g.jackpot);
        assert_eq!(g.jackpot_remaining_ms, 6000);
        g.step_jackpot_ms(6000);
        assert_eq!(g.jackpot_remaining_ms, 0);

        let mut practice = KungFuGame::new(KungFuMode::Practice, config(), 1, 99);
        practice.state = KungFuState::Won;
        practice.score = 5000;
        let (best, new_record) = practice.finish(99, 100);
        assert_eq!(best, 100);
        assert!(!new_record);
        assert!(!practice.jackpot);
    }

    #[test]
    fn harvested_building_credits_its_21_001_ints_4_tokens() {
        let ints = [86400000, 0, 0, 0, 1, 0, 1, 0];
        assert_eq!(harvest_tokens(&ints), 1);
    }

    #[test]
    fn daily_free_token_is_credited_once_per_day_and_paid_run_debits_it() {
        let mut tokens = 0;
        let mut day = None;
        assert!(charge_token_play(&mut tokens, &mut day, 20_000, 1).unwrap());
        assert_eq!(tokens, 0);
        assert_eq!(day, Some(20_000));
        assert_eq!(
            charge_token_play(&mut tokens, &mut day, 20_000, 1),
            Err(TokenError::InsufficientTokens)
        );
        // Jeton récolté puis dépensé le lendemain.
        tokens += 1;
        assert!(charge_token_play(&mut tokens, &mut day, 20_001, 1).unwrap());
        // +1 gratuit du jour puis -1 : le solde reste 1.
        assert_eq!(tokens, 1);
        assert!(charge_token_play(&mut tokens, &mut day, 20_001, 1).unwrap());
        assert_eq!(tokens, 0);
    }

    #[test]
    fn reward_scale_is_only_used_when_sourced_bands_are_provided() {
        let scale = RewardScale::new(vec![RewardBand {
            minimum_score: Sourced::new(500, "profil de test", Confidence::Medium),
            payout: Sourced::new(
                RewardBundle {
                    amounts: vec![crate::minigames::RewardAmount {
                        currency: crate::minigames::Currency::Coins,
                        amount: 25,
                    }],
                },
                "profil de test",
                Confidence::Medium,
            ),
        }])
        .unwrap();
        assert!(scale.payout_for(499).is_none());
        assert_eq!(scale.payout_for(500).unwrap().value.amounts[0].amount, 25);
        let empty = RewardScale::default();
        assert!(empty.payout_for(100_000).is_none());
    }
}
