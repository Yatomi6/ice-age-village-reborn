//! Amas de neige interactifs du village (« clutter »).
//!
//! Sources (dump `~/tmp/reborn-exports/all.txt`, hors dépôt) :
//! - gestionnaire : `FUN_00643d2c` (singleton 0x50 o), `FUN_006756c0` (init
//!   depuis `21_000`), `FUN_006757b0` (tick/spawn), `FUN_006759f0` (pose),
//!   `FUN_00675c14` (parcelle ouverte + cellule), `FUN_00675d8c` (sons) ;
//! - entité : `FUN_00711c50` (constructeur), `FUN_00712080` (croissance),
//!   `FUN_00712240` (tap : taille−1, quête 20, récompenses), `FUN_0073c2bc`
//!   (dessin de l'entité, ici simplifié) ;
//! - réglages `21_000` : 0x5f croissance 30 000 ms, 0x60 plafond 10,
//!   0x61/0x62 intervalle 60 000..180 000 ms ; récompenses 0x126, 0x124/0x125,
//!   0x118/0x119/0x11a, 0x5d/0x5e ;
//! - sprites : archive `/46` entrée 1 = `46_001` (anims 0/1/2 = tailles 1..3,
//!   3 = fin de nettoyage, 4 = nettoyage partiel) ; entrée 0 = `46_000`
//!   (récompenses, non dessinée ici).
//!
//! Limites assumées : voir `docs/progress/relais-monticules-neige.md`.
use super::*;
use reborn_core::village::{Bounds, Grid, Mask, Rect};

/// `006e1f58(monde, "/46", 1)` : indices 0..99 du groupe `/46` = `46_000..`.
/// L'entrée 1 est `46_001`, portée par `Sheet::named(..., 1.0)` (facteur 1,0 :
/// `006e21f8` ne pose 2,0 que pour les indices 3..8).
pub(super) const SHEET: u16 = 46_001;

/// Facteur d'échelle de la scène pendant le village (`UI+0x11e50`).
/// `004c78b8` et `004c7aa8` y écrivent `0x3f000000` (0,5) : `orr w13, wzr,
/// #0x3f000000 ; movk w12, #0x1e50 ; str w13, [x19, x12]`. Le dessin du corps
/// de l'amas (`00712cec`) pose `DAT_019ac320 × UI+0x11e50`, et la boîte de
/// clic (`006e44b8`) applique le même produit à la frame (`0078b9fc`).
/// C'est aussi le `scale: 0.5` des objets du village (`004c78b8`), déjà
/// utilisé par le rendu et les tests de clic des objets.
pub(super) const SCALE: f32 = 0.5;

/// `+0x254` de la feuille `46_001` (`004bfba0`).
/// En-tête `0x284d8d31` : `+0x2c3` = 0x28 (bit 2 nul), `+0x2c5` sans effet
/// ici, et `DAT_019ac290 = 0` pour un écran logique ≥ 0x141 (1280×720) :
/// le facteur reste la valeur initiale 1,0 (`006e21f8` n'appelle pas
/// `00795324` pour les indices 0..2 de `/46`, cf. research/107 §2).
const SHEET_FACTOR: f32 = 1.0;

/// Animations de `46_001` utilisées par l'amas (`FUN_00711c50`, `FUN_00712240`).
const PARTIAL_ANIM: usize = 4;
const CLEARED_ANIM: usize = 3;

/// `006757b0` : aucun amas tant que le niveau du joueur (`+0x280`) est < 3.
const MIN_LEVEL: u32 = 3;
/// `0073bdf4` / `0073c2bc` : masque d'occupation d'un amas (1×1).
const PILE_MASK: u32 = 0x46;
/// `0065d4f0(..., 0x6f0, 1, 1, 0x6f4, 0xffffffff)` : cases testées et limite.
const FREE_MASK: Mask = Mask::Override(0x6f4);
const SEARCH_LIMIT: u32 = 100;
/// `0073b304` : priorité de tri de l'amas (même famille que les objets).
const PILE_PRIORITY: i32 = 3;
/// `FUN_0073bdf4` : empreinte d'un amas (`+0x288/+0x28c` = 1×1).
const PILE_FOOTPRINT: (f32, f32) = (0.5, 0.5);
/// Parcelle standard (`0073d0ec`, `0052ba68`) : 7 cases X × 14 cases Y.
const PARCEL: (u32, u32) = (7, 14);

/// Réglages de récompense d'un tap (`FUN_00712240` + `FUN_006ed1a8`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Reward {
    /// `0x126` = 4,0 : multiplicateur du niveau avant `006ed1a8`.
    pub(super) base: f32,
    /// `0x124` / `0x125` : paliers de niveau (11 et 35).
    pub(super) low_level: f32,
    pub(super) high_level: f32,
    /// `0x118` / `0x119` / `0x11a` : facteurs de pièces (0,9 / 1,3 / 1,5).
    pub(super) low_factor: f32,
    pub(super) mid_factor: f32,
    pub(super) high_factor: f32,
    /// `0x5d` = 5 (% de chance) et `0x5e` = 1 gland.
    pub(super) acorn_chance: f32,
    pub(super) acorn_amount: f32,
}

impl Reward {
    /// `FUN_006ed1a8(joueur, (int)(niveau × 0x126), 0)` : pièces de la
    /// dernière tape. Le calcul garde la troncature de l'original.
    pub(super) fn coins(&self, level: u32) -> i64 {
        let base = (level as f32 * self.base) as i64;
        let factor = if (level as f32) < self.low_level {
            self.low_factor
        } else if (level as f32) < self.high_level {
            self.mid_factor
        } else {
            self.high_factor
        };
        (base as f32 * factor) as i64
    }

    /// `0072ac14() % 100 < 0x5d` → `0x5e` gland(s), sinon pièces.
    /// `roll` est le tirage dans `0..100`.
    pub(super) fn clear(&self, level: u32, roll: u32) -> (i64, i64) {
        if (roll as f32) < self.acorn_chance {
            (0, self.acorn_amount as i64)
        } else {
            (self.coins(level), 0)
        }
    }
}

/// Pièces que la **prochaine** tape sur un amas de taille `size` crédite.
///
/// C'est la règle de `FUN_00712240` (`apply_tap`) elle-même, partagée avec
/// l'affichage de la pastille « pièce + montant » :
/// - dernière tape (taille 1) : `FUN_006ed1a8(joueur, (int)(niveau × 0x126), 0)`
///   → [`Reward::coins`] ;
/// - tape partielle (taille ≥ 2) : la seule pièce de
///   `004e15ac(amas, 0, 1, 1, …)`.
///
/// Le montant affiché ne peut donc pas diverger du montant crédité.
pub(super) fn next_tap_coins(reward: &Reward, level: u32, size: u8) -> i64 {
    if size <= 1 {
        reward.coins(level)
    } else {
        1
    }
}

/// Réglages du gestionnaire, tous lus dans `21_000` (`FUN_006756c0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Config {
    /// `0x5f` : temps de croissance d'une taille (30 000 ms).
    pub(super) growth_ms: u64,
    /// `0x60` : nombre maximal d'amas en monde glace (10).
    pub(super) max_piles: u32,
    /// `0x61` / `0x62` : intervalle de spawn en monde glace (60 s..180 s).
    pub(super) min_interval_ms: u64,
    pub(super) max_interval_ms: u64,
    pub(super) reward: Reward,
}

impl Config {
    /// Lit les clés du monde glace. Une clé absente ou non finie refuse la
    /// configuration : aucune valeur de repli n'est inventée.
    pub(super) fn from_settings(
        settings: &[reborn_formats::tables::IndexedFloat],
    ) -> Option<Self> {
        let get = |key: u32| {
            settings
                .iter()
                .find(|s| s.index == key)
                .map(|s| s.value)
        };
        let need = |key: u32| get(key).filter(|v| v.is_finite() && *v >= 0.);
        Some(Self {
            growth_ms: need(0x5f)? as u64,
            max_piles: need(0x60)? as u32,
            min_interval_ms: need(0x61)? as u64,
            max_interval_ms: need(0x62)? as u64,
            reward: Reward {
                base: need(0x126)?,
                low_level: need(0x124)?,
                high_level: need(0x125)?,
                low_factor: need(0x118)?,
                mid_factor: need(0x119)?,
                high_factor: need(0x11a)?,
                acorn_chance: need(0x5d)?,
                acorn_amount: need(0x5e)?,
            },
        })
    }
}

/// `0072ac14` / `0072ac1c` : même générateur congruentiel que `harvest.rs`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Random(pub(super) u32);

impl Random {
    pub(super) fn next(&mut self, limit: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        if limit == 0 {
            0
        } else {
            self.0 % limit
        }
    }
    pub(super) fn fraction(&mut self) -> f32 {
        self.next(100) as f32 / 100.
    }
}

/// Tap en cours : animation de nettoyage et instant de départ (horloge de jeu).
#[derive(Clone, Copy, Debug)]
struct Burst {
    anim: usize,
    start: u64,
    cleared: bool,
}

#[derive(Clone, Debug)]
struct Pile {
    cell: (i32, i32),
    world: [f32; 2],
    key: i32,
    /// Taille courante 1..=3 (`+0x2c8`), 0 une fois vidé.
    size: u8,
    /// Temps de croissance accumulé (`+0x2c0`).
    growth_ms: u64,
    burst: Option<Burst>,
}

/// Amas prêt à être dessiné (une image de `46_001` par amas).
pub(super) struct RenderPile {
    pub(super) key: i32,
    pub(super) world: [f32; 2],
    pub(super) animation: usize,
    pub(super) age: u64,
    /// Pièces que la prochaine tape va créditer ([`next_tap_coins`]), 0 pour
    /// un amas déjà vidé qui joue encore son animation de nettoyage.
    pub(super) coins: i64,
}

/// Résultat d'un tap, crédité par le HUD (`FUN_00712240`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::loading) struct Tap {
    pub(in crate::loading) coins: i64,
    pub(in crate::loading) acorns: i64,
    pub(in crate::loading) cleared: bool,
    /// Quête terminée par l'incrément de la tâche 20, si elle vient de finir.
    pub(in crate::loading) quest: Option<String>,
}

impl Default for Tap {
    fn default() -> Self {
        Self {
            coins: 0,
            acorns: 0,
            cleared: false,
            quest: None,
        }
    }
}

pub(super) struct Clutter {
    config: Option<Config>,
    rng: Random,
    piles: Vec<Pile>,
    /// Niveau du joueur (`player+0x280`), relu à chaque image par
    /// `tick_clutter` : c'est le même que celui que `hud::take_snow_pile` passe
    /// à `apply_tap`, donc la pastille annonce exactement le crédit.
    level: u32,
    /// `Timeline::cycle_ms()` des animations de nettoyage (3 et 4).
    cleared_ms: u64,
    partial_ms: u64,
    /// Prochaine échéance de spawn (`+0x20`). `None` = première échéance
    /// due (champs `player+0x48/+0x50` non mappés dans la sauvegarde).
    next_spawn_at: Option<u64>,
    last_tick: Option<u64>,
    enabled: bool,
}

impl Clutter {
    /// Charge la configuration `21_000` et la planche `46_001`. Sans l'une
    /// ou l'autre, le système reste inactif (aucune valeur inventée).
    pub(super) fn load(cache: &Path, sheets: &mut BTreeMap<u16, Sheet>) -> Self {
        let config = std::fs::read(cache.join("tables/21_000.bin"))
            .ok()
            .and_then(|d| reborn_formats::tables::parse_indexed_floats(&d))
            .and_then(|s| Config::from_settings(&s));
        let mut cleared_ms = 0;
        let mut partial_ms = 0;
        let mut enabled = false;
        if let Some(sheet) = Sheet::named(cache, "46_001", SHEET_FACTOR) {
            let h = &sheet.header;
            let duration = |index: usize| {
                h.anims
                    .get(index)
                    .and_then(|a| Timeline::new(*a, &h.aframes, h.frames.len(), DEFAULT_TICK_MS))
                    .map(|timeline| timeline.cycle_ms())
                    .unwrap_or(0)
            };
            cleared_ms = duration(CLEARED_ANIM);
            partial_ms = duration(PARTIAL_ANIM);
            let frames_ok = (0..=PARTIAL_ANIM).all(|i| {
                h.anims
                    .get(i)
                    .and_then(|a| h.aframes.get(usize::from(a.first_aframe)))
                    .is_some_and(|af| h.frames.get(usize::from(af.frame)).is_some())
            });
            enabled = config.is_some() && frames_ok && cleared_ms > 0 && partial_ms > 0;
            sheets.insert(SHEET, sheet);
        }
        if !enabled {
            eprintln!(
                "Amas de neige : configuration 21_000 ou planche 46_001 indisponible, système inactif."
            );
        }
        Self {
            config,
            rng: Random(p6_clock::now_ms() as u32),
            piles: Vec::new(),
            level: 0,
            cleared_ms,
            partial_ms,
            next_spawn_at: None,
            last_tick: None,
            enabled,
        }
    }

    pub(super) fn enabled(&self) -> bool {
        self.enabled
    }

    /// Niveau courant du joueur, relu par `tick_clutter` à chaque image.
    pub(super) fn set_level(&mut self, level: u32) {
        self.level = level;
    }

    pub(super) fn count(&self) -> usize {
        self.piles.iter().filter(|p| p.size > 0).count()
    }

    fn interval(&mut self, cfg: &Config) -> u64 {
        if cfg.max_interval_ms <= cfg.min_interval_ms {
            return cfg.min_interval_ms;
        }
        let span = (cfg.max_interval_ms - cfg.min_interval_ms) as f32;
        cfg.min_interval_ms + (self.rng.fraction() * span) as u64
    }

    /// `FUN_00712240` : décrémente la taille, joue le nettoyage, incrémente la
    /// tâche de quête 20 et calcule les pièces/glands.
    pub(super) fn apply_tap(
        &mut self,
        index: usize,
        level: u32,
        now: u64,
        log: &mut reborn_core::quests::QuestLog,
    ) -> Option<Tap> {
        if !self.enabled {
            return None;
        }
        let cfg = self.config?;
        let roll = self.rng.next(100);
        let pile = self.piles.get_mut(index)?;
        if pile.size == 0 {
            return None;
        }
        let size = pile.size;
        pile.size -= 1;
        let cleared = pile.size == 0;
        let (coins, acorns) = if cleared {
            cfg.reward.clear(level, roll)
        } else {
            // `004e15ac(param_1, 0, 1, 1, ...)` : une pièce par tape partielle,
            // exactement le montant que la pastille annonce (`next_tap_coins`).
            (next_tap_coins(&cfg.reward, level, size), 0)
        };
        pile.burst = Some(Burst {
            anim: if cleared { CLEARED_ANIM } else { PARTIAL_ANIM },
            start: now,
            cleared,
        });
        // `006c6428(..., 0x14, 1, ...)` : une tape = +1 sur la tâche 20.
        let quest = log.on_increment_event(20, 1, now);
        Some(Tap {
            coins,
            acorns,
            cleared,
            quest,
        })
    }

    /// Retire les amas dont le nettoyage est fini et rend leurs cellules.
    fn prune(&mut self, now: u64) -> Vec<(i32, i32)> {
        let mut removed = Vec::new();
        let cleared_ms = self.cleared_ms;
        let partial_ms = self.partial_ms;
        self.piles.retain_mut(|pile| {
            if let Some(burst) = pile.burst {
                let duration = if burst.cleared {
                    cleared_ms
                } else {
                    partial_ms
                };
                if now.saturating_sub(burst.start) >= duration {
                    if burst.cleared {
                        removed.push(pile.cell);
                        return false;
                    }
                    pile.burst = None;
                }
            }
            true
        });
        removed
    }

    /// `FUN_00712080` + `FUN_007757b0` : croissance puis spawn.
    /// `spawn` choisit une cellule libre ; `growth_ok` teste `0065d178`
    /// (rectangles 3×1 et 1×2 autour de l'amas).
    fn tick(
        &mut self,
        now: u64,
        level: u32,
        active: bool,
        spawn: &mut dyn FnMut(&mut Random) -> Option<(i32, i32)>,
        growth_ok: &mut dyn FnMut((i32, i32)) -> bool,
    ) -> Vec<(i32, i32)> {
        let Some(cfg) = self.config else {
            return Vec::new();
        };
        if !self.enabled {
            return Vec::new();
        }
        if !active {
            // Pause : le temps de jeu écoulé n'est pas compté en croissance.
            self.last_tick = Some(now);
            return Vec::new();
        }
        let dt = match self.last_tick {
            Some(last) => now.saturating_sub(last),
            None => 0,
        };
        self.last_tick = Some(now);
        // Croissance (`00712080`) : +dt dans `+0x2c0` ; au seuil `0x5f`, si la
        // place est libre, taille +1 jusqu'à 3. `+0x2c0` n'est pas remis à zéro
        // quand la place manque (l'amas pousse dès qu'elle se libère).
        for pile in &mut self.piles {
            if pile.size >= 3 || pile.size == 0 {
                continue;
            }
            pile.growth_ms = pile.growth_ms.saturating_add(dt);
            if pile.growth_ms >= cfg.growth_ms && growth_ok(pile.cell) {
                pile.growth_ms = 0;
                pile.size += 1;
            }
        }
        // Spawn (`006757b0`) : niveau ≥ 3, hors pause, plafond `0x60`.
        if level < MIN_LEVEL {
            return Vec::new();
        }
        let due = self.next_spawn_at.is_none_or(|at| now >= at);
        if !due {
            return Vec::new();
        }
        if self.count() >= cfg.max_piles as usize {
            // Plafond atteint : l'échéance reste due, le prochain amas
            // apparaîtra dès qu'une place se libère.
            self.next_spawn_at = Some(now);
            return Vec::new();
        }
        let Some(cell) = spawn(&mut self.rng) else {
            self.next_spawn_at = Some(now + cfg.min_interval_ms);
            return Vec::new();
        };
        let world = GRID
            .project([cell.0 as f32, cell.1 as f32])
            .map(|v| v as f32);
        let key = reborn_core::village::building_key(
            PILE_PRIORITY,
            (cell.0 as i16, cell.1 as i16),
            PILE_FOOTPRINT,
            (GRID.half[0], GRID.half[1]),
        );
        self.piles.push(Pile {
            cell,
            world,
            key,
            size: 1,
            growth_ms: 0,
            burst: None,
        });
        self.next_spawn_at = Some(now + self.interval(&cfg));
        vec![cell]
    }

    /// QA (`Snow Pile x%d`, fiche 50 du menu debug original) : pose jusqu'à
    /// `count` amas, sans condition de niveau ni d'intervalle, plafond compris.
    fn qa_spawn(
        &mut self,
        count: u32,
        spawn: &mut dyn FnMut(&mut Random) -> Option<(i32, i32)>,
    ) -> Vec<(i32, i32)> {
        let Some(cfg) = self.config else {
            return Vec::new();
        };
        if !self.enabled {
            return Vec::new();
        }
        let mut placed = Vec::new();
        for _ in 0..count {
            if self.count() >= cfg.max_piles as usize {
                break;
            }
            let Some(cell) = spawn(&mut self.rng) else {
                break;
            };
            let world = GRID
                .project([cell.0 as f32, cell.1 as f32])
                .map(|v| v as f32);
            let key = reborn_core::village::building_key(
                PILE_PRIORITY,
                (cell.0 as i16, cell.1 as i16),
                PILE_FOOTPRINT,
                (GRID.half[0], GRID.half[1]),
            );
            self.piles.push(Pile {
                cell,
                world,
                key,
                size: 1,
                growth_ms: 0,
                burst: None,
            });
            placed.push(cell);
        }
        placed
    }

    fn burst_duration(&self, cleared: bool) -> u64 {
        if cleared {
            self.cleared_ms
        } else {
            self.partial_ms
        }
    }

    /// Animation et âge affichés à `now` pour un amas.
    fn shown(&self, pile: &Pile, now: u64) -> Option<(usize, u64)> {
        if let Some(burst) = pile.burst {
            let age = now.saturating_sub(burst.start);
            if age < self.burst_duration(burst.cleared) {
                return Some((burst.anim, age));
            }
            if burst.cleared {
                return None;
            }
        }
        (pile.size > 0).then(|| (usize::from(pile.size - 1), 0))
    }

    /// Amas visibles pour le dessin (`Projection::draw`).
    pub(super) fn render_list(&self, now: u64) -> Vec<RenderPile> {
        self.piles
            .iter()
            .filter_map(|pile| {
                let (animation, age) = self.shown(pile, now)?;
                Some(RenderPile {
                    key: pile.key,
                    world: pile.world,
                    animation,
                    age,
                    coins: match self.config {
                        Some(cfg) if pile.size > 0 => {
                            next_tap_coins(&cfg.reward, self.level, pile.size)
                        }
                        _ => 0,
                    },
                })
            })
            .collect()
    }

    /// `006e44b8` : test du rectangle écran de l'image courante. La pile la
    /// plus « haute » (clé de tri la plus grande) l'emporte. `scale` est
    /// l'échelle de dessin complète (`zoom × SCALE × facteur de feuille`),
    /// comme pour les objets (`zoom × scale × sheet.factor`) ; le pivot seul
    /// reste projeté par `zoom` (`00869bcc`).
    fn hit(
        &self,
        p: Vec2,
        center: [f32; 2],
        zoom: f32,
        anchor: [f32; 2],
        scale: f32,
        now: u64,
        header: &BspriteHeader,
    ) -> Option<usize> {
        let mut found: Option<(i32, usize)> = None;
        for (index, pile) in self.piles.iter().enumerate() {
            let Some((animation, age)) = self.shown(pile, now) else {
                continue;
            };
            // Une pile vidée qui joue encore son nettoyage n'est plus cliquable.
            if pile.size == 0 {
                continue;
            }
            let Some(anim) = header.anims.get(animation) else {
                continue;
            };
            let Some(timeline) = Timeline::new(*anim, &header.aframes, header.frames.len(), DEFAULT_TICK_MS)
            else {
                continue;
            };
            let Some(frame) = timeline.sample(age, 0).frame else {
                continue;
            };
            let Some(bounds) = header.frames.get(frame).and_then(|f| f.bounds) else {
                continue;
            };
            let pivot = screen(pile.world, center, zoom, anchor);
            let r = element_rect(pivot, bounds, scale);
            if p.x >= r[0] && p.x < r[0] + r[2] && p.y >= r[1] && p.y < r[1] + r[3] {
                if found.is_none_or(|(key, _)| pile.key > key) {
                    found = Some((pile.key, index));
                }
            }
        }
        found.map(|(_, index)| index)
    }
}

/// Lit les réglages `21_000` et prépare le système (planche `46_001` insérée
/// dans `sheets` sous la clé [`SHEET`]).
pub(super) fn load(cache: &Path, sheets: &mut BTreeMap<u16, Sheet>) -> Clutter {
    Clutter::load(cache, sheets)
}

impl Projection {
    /// `00675c14` : parcelle ouverte au hasard puis cellule au hasard dans son
    /// empreinte 7×14, ramenée à la première case libre (`0065d4f0`, masque
    /// `0x6f4`, limite 100).
    fn random_pile_cell(
        grid: &Grid,
        plots: &[(i32, i32)],
        rng: &mut Random,
    ) -> Option<(i32, i32)> {
        if plots.is_empty() {
            return None;
        }
        for _ in 0..32 {
            let parcel = plots[rng.next(plots.len() as u32) as usize];
            let x = parcel.0 + rng.next(PARCEL.0) as i32;
            let y = parcel.1 + rng.next(PARCEL.1) as i32;
            if let Some(cell) = grid.first_free(
                Rect {
                    x,
                    y,
                    width: 1,
                    height: 1,
                },
                FREE_MASK,
                SEARCH_LIMIT,
            ) {
                return Some(cell);
            }
        }
        None
    }

    /// Tick du gestionnaire : prunage des nettoyages finis, croissance, spawn.
    /// Appelé chaque image par `LoadingScreen::draw_scene` avec l'horloge de
    /// jeu (`p6_clock::now_ms`), le niveau du joueur et `hud.can_edit()`.
    pub(in crate::loading) fn tick_clutter(&self, now: u64, level: u32, active: bool) {
        // Le niveau sert aussi à la pastille « pièce + montant »
        // (`RenderPile::coins`) avant tout retour anticipé.
        self.clutter.borrow_mut().set_level(level);
        if !self.clutter.borrow().enabled() {
            return;
        }
        let Some(grid) = self.walkers.borrow().grid() else {
            return;
        };
        let removed = self.clutter.borrow_mut().prune(now);
        for cell in removed {
            self.walkers.borrow_mut().release(
                Rect {
                    x: cell.0,
                    y: cell.1,
                    width: 1,
                    height: 1,
                },
                PILE_MASK,
            );
        }
        let plots = &self.plots;
        let mut spawn = |rng: &mut Random| Self::random_pile_cell(&grid, plots, rng);
        let mut growth_ok = |cell: (i32, i32)| {
            // `00712080` → `0065d178` : rectangle (x−1, y−1, 3×1) ou
            // (x−1, y, 1×2) ; les deux doivent être libres.
            let above = Rect {
                x: cell.0 - 1,
                y: cell.1 - 1,
                width: 3,
                height: 1,
            };
            let left = Rect {
                x: cell.0 - 1,
                y: cell.1,
                width: 1,
                height: 2,
            };
            !grid.blocked(above, FREE_MASK, Bounds::Strict)
                && !grid.blocked(left, FREE_MASK, Bounds::Strict)
        };
        let spawned = self
            .clutter
            .borrow_mut()
            .tick(now, level, active, &mut spawn, &mut growth_ok);
        for cell in spawned {
            self.walkers.borrow_mut().occupy(
                Rect {
                    x: cell.0,
                    y: cell.1,
                    width: 1,
                    height: 1,
                },
                PILE_MASK,
            );
        }
    }

    /// QA : pose `count` amas sur des cellules libres, sans gate de niveau
    /// (`Snow Pile x%d`, fiche 50 du menu de debug original). Rend le nombre
    /// réellement posé (plafond `0x60` et place disponible).
    pub(in crate::loading) fn qa_snow_piles(&self, count: u32) -> u32 {
        if !self.clutter.borrow().enabled() {
            return 0;
        }
        let Some(grid) = self.walkers.borrow().grid() else {
            return 0;
        };
        let plots = &self.plots;
        let mut spawn = |rng: &mut Random| Self::random_pile_cell(&grid, plots, rng);
        let placed = self.clutter.borrow_mut().qa_spawn(count, &mut spawn);
        for cell in &placed {
            self.walkers.borrow_mut().occupy(
                Rect {
                    x: cell.0,
                    y: cell.1,
                    width: 1,
                    height: 1,
                },
                PILE_MASK,
            );
        }
        placed.len() as u32
    }

    /// Nombre d'amas encore visibles (diagnostic et tests).
    pub(in crate::loading) fn snow_pile_count(&self) -> usize {
        self.clutter.borrow().count()
    }

    /// Tap sur un amas (`006e44b8` → `00712240`). `real_now` sert à la caméra
    /// (`passage.sample`), `game_now` à l'animation et à la quête.
    pub(in crate::loading) fn tap_clutter(
        &self,
        p: Vec2,
        width: u32,
        real_now: u64,
        game_now: u64,
        level: u32,
        log: &mut reborn_core::quests::QuestLog,
    ) -> Option<Tap> {
        let center = self
            .pan
            .get()
            .map_or(CENTER, |pan| pan.center.to_array());
        let zoom = world_zoom(Stage::Exhausted, self.passage.sample(real_now)?.1);
        let anchor = [width as f32 * 0.5, REFERENCE_HEIGHT * 0.5];
        let hit = {
            let clutter = self.clutter.borrow();
            let sheet = self.sheets.get(&SHEET)?;
            let scale = zoom * SCALE * sheet.factor;
            clutter.hit(p, center, zoom, anchor, scale, game_now, &sheet.header)
        }?;
        self.clutter
            .borrow_mut()
            .apply_tap(hit, level, game_now, log)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_core::quests::QuestLog;
    use reborn_formats::bsprite::{AFrame, Anim, Frame, Rect as BoundsRect};
    use reborn_formats::quests::{QuestDef, TaskDef};

    fn config(max_piles: u32) -> Config {
        Config {
            growth_ms: 30_000,
            max_piles,
            min_interval_ms: 60_000,
            max_interval_ms: 180_000,
            reward: Reward {
                base: 4.,
                low_level: 11.,
                high_level: 35.,
                low_factor: 0.9,
                mid_factor: 1.3,
                high_factor: 1.5,
                acorn_chance: 5.,
                acorn_amount: 1.,
            },
        }
    }

    fn clutter(max_piles: u32) -> Clutter {
        Clutter {
            config: Some(config(max_piles)),
            rng: Random(0),
            piles: Vec::new(),
            level: 0,
            cleared_ms: 500,
            partial_ms: 300,
            next_spawn_at: None,
            last_tick: None,
            enabled: true,
        }
    }

    fn snow_log(target: u32) -> QuestLog {
        let quest = QuestDef {
            name: "SnowTest".into(),
            a: 0,
            b: 0,
            prereqs: vec![],
            tasks: vec!["SnowTest_Task1".into()],
            reward_a: 0,
            reward_b: 0,
            reward_c: 0,
            entity: String::new(),
            loc_intro: String::new(),
            intro_flag: 0,
            loc_title: String::new(),
            loc_hint: String::new(),
            loc_end: String::new(),
            quest_id: 0,
            condition: String::new(),
            flags: [0; 4],
            extra_u16: vec![],
            tail: [0; 2],
        };
        let task = TaskDef {
            name: "SnowTest_Task1".into(),
            a: 0,
            kind: 20,
            c: 0,
            d: 0,
            e: target,
            loc_key: String::new(),
            f0: 0,
            f1: 0,
            pack: String::new(),
            entity: String::new(),
            entities: vec![],
        };
        QuestLog::from_definitions(vec![quest], vec![task]).with_statuses(vec![])
    }

    #[test]
    fn spawn_is_gated_by_level_three_and_free_play() {
        let mut c = clutter(2);
        let mut next = 0;
        let mut spawn = |_: &mut Random| {
            let cell = (next, 0);
            next += 1;
            Some(cell)
        };
        let mut grow = |_: (i32, i32)| true;
        // Niveau 2 : le gate `player+0x280 < 3` refuse le spawn.
        assert!(c.tick(1_000, 2, true, &mut spawn, &mut grow).is_empty());
        assert_eq!(c.count(), 0);
        // Niveau 3 mais pause (panneau/menu) : rien.
        assert!(c.tick(2_000, 3, false, &mut spawn, &mut grow).is_empty());
        // Niveau 3 en jeu libre : la première échéance est due.
        assert_eq!(c.tick(3_000, 3, true, &mut spawn, &mut grow), vec![(0, 0)]);
        assert_eq!(c.count(), 1);
        // Avant l'intervalle minimal de 60 s, pas de second amas.
        assert!(c.tick(60_000, 3, true, &mut spawn, &mut grow).is_empty());
        // Après l'intervalle maximal de 180 s, un second amas naît.
        assert_eq!(
            c.tick(200_000, 3, true, &mut spawn, &mut grow),
            vec![(1, 0)]
        );
        // Plafond `0x60` atteint : plus de spawn.
        assert!(c.tick(500_000, 3, true, &mut spawn, &mut grow).is_empty());
        assert_eq!(c.count(), 2);
    }

    #[test]
    fn piles_grow_every_growth_interval_when_space_is_free() {
        let mut c = clutter(2);
        let mut next = 0;
        let mut spawn = |_: &mut Random| {
            let cell = (next, 0);
            next += 1;
            Some(cell)
        };
        assert_eq!(
            c.tick(0, 3, true, &mut spawn, &mut |_| true),
            vec![(0, 0)]
        );
        // Place occupée : la croissance attend (le temps continue de s'accumuler).
        c.tick(30_000, 3, true, &mut spawn, &mut |_| false);
        assert_eq!(c.piles[0].size, 1);
        // Place libérée : la taille passe à 2 avec le temps déjà accumulé.
        c.tick(31_000, 3, true, &mut spawn, &mut |_| true);
        assert_eq!(c.piles[0].size, 2);
        // Une seconde croissance après 30 s, puis plafond de taille 3.
        c.tick(61_000, 3, true, &mut spawn, &mut |_| true);
        assert_eq!(c.piles[0].size, 3);
        c.tick(200_000, 3, true, &mut spawn, &mut |_| true);
        assert_eq!(c.piles[0].size, 3);
    }

    #[test]
    fn clear_reward_follows_the_level_scale_and_the_acorn_roll() {
        let reward = config(10).reward;
        // FUN_006ed1a8 : niveau × 4 × facteur (0,9 / 1,3 / 1,5).
        assert_eq!(reward.coins(3), 10); // 12 × 0,9 = 10,8 tronqué
        assert_eq!(reward.coins(10), 36); // 40 × 0,9
        assert_eq!(reward.coins(11), 57); // 44 × 1,3 = 57,2
        assert_eq!(reward.coins(35), 210); // 140 × 1,5
        assert_eq!(reward.clear(3, 4), (0, 1)); // 0x5d : 4 < 5 → 1 gland
        assert_eq!(reward.clear(3, 5), (10, 0)); // sinon pièces
    }

    /// Pastille « pièce + montant » (demande du propriétaire, 2 janvier 2027) :
    /// le montant annoncé est celui que la tape va créditer —
    /// `clutter::next_tap_coins`, la fonction qu'utilise aussi `apply_tap`.
    #[test]
    fn badge_amount_is_the_amount_the_tap_credits() {
        let reward = config(10).reward;
        // Taille 1 : la tape vide l'amas → `FUN_006ed1a8` = `Reward::coins`.
        assert_eq!(next_tap_coins(&reward, 3, 1), 10);
        assert_eq!(next_tap_coins(&reward, 11, 1), 57);
        assert_eq!(next_tap_coins(&reward, 35, 1), 210);
        // Tailles 2 et 3 : tape partielle → la pièce de `004e15ac(..., 0, 1, 1)`.
        assert_eq!(next_tap_coins(&reward, 3, 2), 1);
        assert_eq!(next_tap_coins(&reward, 35, 3), 1);
        // Niveau 0 (aucun niveau connu) : aucun montant inventé.
        assert_eq!(next_tap_coins(&reward, 0, 1), 0);
        // Cross-check : les montants rendus par `render_list` sont exactement
        // ceux que `apply_tap` crédite, taille par taille.
        for size in 1..=3u8 {
            let mut c = clutter(2);
            c.set_level(3);
            c.piles.push(Pile {
                cell: (0, 0),
                world: [0., 0.],
                key: 0,
                size,
                growth_ms: 0,
                burst: None,
            });
            let shown = c.render_list(0)[0].coins;
            assert_eq!(shown, next_tap_coins(&c.config.unwrap().reward, 3, size));
            let mut log = snow_log(9);
            c.rng = Random(0); // 23 ≥ 5 : pas de gland
            let tap = c.apply_tap(0, 3, 1_000, &mut log).unwrap();
            assert_eq!(tap.coins, shown, "taille {size}");
        }
        // Amas vidé : plus de montant (la pastille disparaît).
        let mut c = clutter(2);
        c.set_level(3);
        c.piles.push(Pile {
            cell: (0, 0),
            world: [0., 0.],
            key: 0,
            size: 0,
            growth_ms: 0,
            burst: Some(Burst {
                anim: CLEARED_ANIM,
                start: 0,
                cleared: true,
            }),
        });
        assert_eq!(c.render_list(0)[0].coins, 0);
    }

    #[test]
    fn tapping_shrinks_the_pile_pays_and_advances_quest_kind_20() {
        let mut c = clutter(2);
        let mut next = 0;
        let mut spawn = |_: &mut Random| {
            let cell = (next, 0);
            next += 1;
            Some(cell)
        };
        c.tick(0, 3, true, &mut spawn, &mut |_| true);
        c.tick(30_000, 3, true, &mut spawn, &mut |_| true);
        assert_eq!(c.piles[0].size, 2);
        let mut log = snow_log(2);
        // Tape 1 : taille 2 → 1, une pièce, nettoyage partiel, quête 1/2.
        c.rng = Random(0);
        let first = c.apply_tap(0, 3, 40_000, &mut log).unwrap();
        assert_eq!(first.coins, 1);
        assert_eq!(first.acorns, 0);
        assert!(!first.cleared);
        assert_eq!(c.piles[0].size, 1);
        assert!(!log.is_completed("SnowTest"));
        assert_eq!(log.progress.get("SnowTest_Task1"), Some(&1));
        // Tape 2 : taille 1 → 0, pièces du niveau 3 (10), quête 2/2 terminée.
        c.rng = Random(0);
        let second = c.apply_tap(0, 3, 41_000, &mut log).unwrap();
        assert_eq!(second.coins, 10);
        assert_eq!(second.acorns, 0);
        assert!(second.cleared);
        assert_eq!(second.quest.as_deref(), Some("SnowTest"));
        assert!(log.is_completed("SnowTest"));
        assert_eq!(c.piles[0].size, 0);
        // Une pile vidée ne répond plus.
        assert!(c.apply_tap(0, 3, 42_000, &mut log).is_none());
    }

    #[test]
    fn acorn_roll_gives_one_acorn_instead_of_coins() {
        let mut c = clutter(2);
        c.piles.push(Pile {
            cell: (0, 0),
            world: [0., 0.],
            key: 0,
            size: 1,
            growth_ms: 0,
            burst: None,
        });
        let mut log = snow_log(1);
        // Seed 1975 : premier tirage `% 100` = 2 (< 5).
        c.rng = Random(1975);
        let tap = c.apply_tap(0, 3, 1_000, &mut log).unwrap();
        assert_eq!((tap.coins, tap.acorns), (0, 1));
        assert!(tap.cleared);
    }

    #[test]
    fn burst_animation_expires_and_cleared_piles_are_released() {
        let mut c = clutter(2);
        c.piles.push(Pile {
            cell: (0, 0),
            world: [0., 0.],
            key: 0,
            size: 2,
            growth_ms: 0,
            burst: None,
        });
        let mut log = snow_log(9);
        c.rng = Random(0);
        c.apply_tap(0, 3, 1_000, &mut log).unwrap();
        // Nettoyage partiel (300 ms) : la pile reste, taille 1.
        assert_eq!(c.render_list(1_100).len(), 1);
        assert!(c.prune(1_299).is_empty());
        assert!(c.prune(1_300).is_empty());
        assert!(c.piles[0].burst.is_none());
        assert_eq!(c.piles[0].size, 1);
        // Dernière tape : nettoyage final (500 ms) puis retrait.
        c.apply_tap(0, 3, 2_000, &mut log).unwrap();
        assert_eq!(c.render_list(2_100).len(), 1);
        assert_eq!(c.render_list(2_500).len(), 0);
        assert_eq!(c.prune(2_499), vec![]);
        assert_eq!(c.prune(2_500), vec![(0, 0)]);
        assert!(c.piles.is_empty());
    }

    #[test]
    fn hit_test_uses_the_frame_bounds_and_skips_cleared_piles() {
        let bounds = BoundsRect {
            x: -20,
            y: -20,
            w: 40,
            h: 40,
        };
        let header = BspriteHeader {
            flags: 0,
            modules: vec![],
            fmodules: vec![],
            rects: vec![],
            frames: vec![Frame {
                fmodule_count: 0,
                first_fmodule: 0,
                rect_count: 0,
                bounds: Some(bounds),
                collision: None,
            }],
            aframes: vec![AFrame {
                frame: 0,
                time: 1,
                x: 0,
                y: 0,
                flags: 0,
            }],
            anims: vec![
                Anim {
                    aframe_count: 1,
                    first_aframe: 0,
                };
                5
            ],
            width: 40,
            height: 40,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        };
        let mut c = clutter(2);
        c.piles.push(Pile {
            cell: (0, 0),
            world: [0., 0.],
            key: 10,
            size: 1,
            growth_ms: 0,
            burst: None,
        });
        // Zoom 2 : l'échelle de dessin vaut 2 × 0,5 = 1, donc les bornes
        // 40 × 40 couvrent [-20 ; 20). Un clic à 21 px (qui aurait touché
        // avec l'ancienne échelle zoom × 1,0, large de 80 px) doit manquer.
        let hit = |c: &Clutter, x: f32, y: f32| {
            c.hit(
                Vec2::new(x, y),
                [0., 0.],
                2.,
                [0., 0.],
                2. * SCALE,
                0,
                &header,
            )
        };
        assert_eq!(hit(&c, 10., 10.), Some(0));
        assert_eq!(hit(&c, -20., -20.), Some(0));
        assert_eq!(hit(&c, 19.9, 19.9), Some(0));
        assert_eq!(hit(&c, 21., 0.), None);
        // Une pile vidée qui joue son nettoyage n'est plus cliquable.
        c.piles[0].size = 0;
        c.piles[0].burst = Some(Burst {
            anim: CLEARED_ANIM,
            start: 0,
            cleared: true,
        });
        assert_eq!(hit(&c, 10., 10.), None);
    }

    /// `004c78b8`/`004c7aa8` : `UI+0x11e50 = 0,5` pendant le village ;
    /// `00712cec` dessine l'amas à `zoom × 0,5` (feuille `46_001` à 1,0).
    /// L'ancien `zoom × 1,0` doublait la taille du monticule et de sa boîte.
    #[test]
    fn drawn_scale_is_zoom_times_the_village_factor() {
        assert_eq!(SCALE, 0.5);
        assert_eq!(SHEET_FACTOR, 1.);
        assert_eq!(SCALE * SHEET_FACTOR, 0.5);
        // À zoom 2,2 (passage du client), la frame 0 (232 × 140) est peinte
        // sur 255,2 × 154 px et la boîte de clic a exactement cette taille.
        let zoom = 2.2f32;
        let bounds = BoundsRect {
            x: -75,
            y: -55,
            w: 232,
            h: 140,
        };
        let r = element_rect([640., 360.], bounds, zoom * SCALE * SHEET_FACTOR);
        assert!((r[0] - (640. - 75. * 1.1)).abs() < 1e-3);
        assert!((r[1] - (360. - 55. * 1.1)).abs() < 1e-3);
        assert!((r[2] - 232. * 1.1).abs() < 1e-3);
        assert!((r[3] - 140. * 1.1).abs() < 1e-3);
    }

    #[test]
    fn qa_spawn_bypasses_the_level_gate_and_respects_the_cap() {
        let mut c = clutter(10);
        let mut next = 0;
        let mut spawn = |_: &mut Random| {
            let cell = (next, 0);
            next += 1;
            Some(cell)
        };
        assert_eq!(c.qa_spawn(5, &mut spawn).len(), 5);
        assert_eq!(c.qa_spawn(8, &mut spawn).len(), 5);
        assert_eq!(c.qa_spawn(5, &mut spawn).len(), 0);
        assert_eq!(c.count(), 10);
    }

    /// Capture d'écran du village avec amas de neige (cache privé).
    ///
    /// ```bash
    /// REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
    /// REBORN_TEST_CAPTURE=/tmp/monticules.png \
    ///   cargo test --locked -p reborn-app snow_piles_capture -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn snow_piles_capture() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let out = std::env::var("REBORN_TEST_CAPTURE").ok();
        macroquad::Window::from_config(crate::window_conf(), async move {
            let mut screen = crate::loading::LoadingScreen::load(&cache).unwrap();
            let real_now = (get_time() * 1000.) as u64;
            {
                let (Some(hud), Some(scene)) = (&mut screen.preview, &mut screen.projection) else {
                    panic!("HUD ou scène absent");
                };
                scene.passage.begin(real_now);
                scene.update_camera(real_now, Stage::Tools, false);
                assert!(hud.debug_play_tutorial(scene, real_now));
                // Le panneau 0x33 ne doit pas recouvrir le village.
                screen.naming.borrow_mut().done = true;
                // 1) gate normal : niveau 3, jeu libre → un amas naît aussitôt.
                hud.set_level_for_test(3);
                let game_now = p6_clock::now_ms();
                scene.tick_clutter(game_now, 3, true);
                let auto = scene.snow_pile_count();
                assert!(auto >= 1, "un amas doit naître au niveau 3");
                // 2) QA 50 : cinq amas de plus, indépendamment du niveau.
                let qa = scene.qa_snow_piles(5);
                assert!(qa >= 1, "QA doit poser des amas");
                // 3) croissance de 30 s.
                scene.tick_clutter(game_now + 30_000, 3, true);
                assert!(scene.snow_pile_count() >= auto + qa as usize);
            }
            let size = [screen_width() as u32, screen_height() as u32];
            let now = (get_time() * 1000.) as u64;
            {
                let (Some(hud), Some(scene)) = (&screen.preview, &screen.projection) else {
                    panic!("HUD ou scène absent");
                };
                scene.pan.set(Some(Pan::new(Vec2::from(CENTER))));
                clear_background(BLACK);
                let drawn = scene.draw(size, now, Stage::Exhausted, false, false, false, None);
                assert!(drawn.is_some(), "scene.draw n'a rien peint : {drawn:?}");
                hud.draw(&screen, size, now, None);
            }
            if let Some(path) = &out {
                get_screen_data().export_png(path);
            }
            next_frame().await;
        });
    }

    /// `006e44b8` → `00712240` : un amas de taille 2 demande deux tapes ;
    /// la première crédite 1 pièce (`004e15ac(..., 0, 1, 1, ...)`), la
    /// dernière `floor(niveau × 4 × 0,9)` pièces (niveau 3 → 10). Le crédit
    /// passe par `clutter_gains` et `wallet`, la même source que la barre et
    /// les achats (`check_market_balance`).
    ///
    /// ```bash
    /// REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
    ///   cargo test --locked -p reborn-app tap_pays_partial_then_final -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn tap_pays_partial_then_final_and_credits_the_wallet() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        macroquad::Window::from_config(crate::window_conf(), async move {
            let mut shell = crate::loading::LoadingScreen::load(&cache).unwrap();
            let mut hud = shell.preview.take().unwrap();
            let mut scene = shell.projection.take().unwrap();
            let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as i32;
            scene.passage.begin(0);
            // Dernier instant de la montée de zoom (1 → 2,2) : le zoom du
            // dessin et celui du hit-test doivent être identiques.
            let now = 1_999;
            scene.passage.sample(now);
            scene.update_camera(now, Stage::Exhausted, false).unwrap();
            // Même chemin que le menu debug « Sauter le tuto » : famille,
            // habitat, bébé, niveau 2 puis jeu libre (niveau 3 ici).
            hud.debug_command(
                crate::debug_menu::Command::SkipTutorial,
                100_000,
                Some(&mut scene),
            );
            hud.set_level_for_test(3);
            assert!(hud.can_edit());
            assert_eq!(scene.qa_snow_piles(1), 1);
            {
                let mut c = scene.clutter.borrow_mut();
                c.piles[0].size = 2;
                // Premier tirage 23 (partiel : ignoré), puis 23 ≥ 5 → pièces.
                c.rng = Random(0);
            }
            let world = scene.clutter.borrow().render_list(p6_clock::now_ms())[0].world;
            let center = scene.pan.get().unwrap().center.to_array();
            let zoom = scene.passage.sample(now).unwrap().1;
            let anchor = [width as f32 * 0.5, REFERENCE_HEIGHT * 0.5];
            let pivot = Vec2::from(screen(world, center, zoom, anchor));
            let family = scene.family().unwrap();
            let before = hud.wallet_for_test(family);
            assert!(hud.take_snow_pile(&mut scene, pivot, width as u32, now));
            let after_partial = hud.wallet_for_test(family);
            assert_eq!(scene.snow_pile_count(), 1, "la taille 2 → 1 reste posée");
            assert_eq!(after_partial[0] - before[0], 1);
            assert_eq!(after_partial[1] - before[1], 0);
            // Dernière tape : le tirage de gland est contrôlé (23 ≥ 5).
            scene.clutter.borrow_mut().rng = Random(0);
            assert!(hud.take_snow_pile(&mut scene, pivot, width as u32, now));
            let after_final = hud.wallet_for_test(family);
            assert_eq!(after_final[0] - after_partial[0], 10);
            assert_eq!(after_final[1] - after_partial[1], 0);
            assert_eq!(scene.snow_pile_count(), 0, "la dernière tape retire l'amas");
            next_frame().await;
        });
    }
}
