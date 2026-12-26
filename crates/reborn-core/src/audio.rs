//! Deterministic audio-state rules, expressed as commands for a separate player.
//!
//! This module never loads or plays audio. Timers use caller-supplied
//! milliseconds, and random delays/selections are inputs so the same frame
//! produces the same commands.

const MAP_STATES: [u32; 6] = [0, 1, 6, 7, 33, 47];
const MAP_DELAY_MS: core::ops::RangeInclusive<u64> = 5_000..=15_000;
const AMBIENCE_DELAY_MS: core::ops::RangeInclusive<u64> = 20_000..=30_000;
const AMBIENCE_UPDATE_MS: u64 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bank {
    Default,
    Music,
    Mc,
    Object,
    Amb,
    PersonalAmbience,
    Npc,
    Ui,
    Animal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackBehaviour {
    DoNothing,
    StealOldest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BankRule {
    pub bank: Bank,
    pub parent: Option<Bank>,
    pub max_playbacks: u8,
    pub priority: u8,
    pub behaviour: PlaybackBehaviour,
}

/// Values copied from the `soundpack` XML `<banks>` table (research N1,
/// confidence high). The player is responsible for enforcing these limits.
pub const BANK_RULES: [BankRule; 9] = [
    BankRule {
        bank: Bank::Default,
        parent: None,
        max_playbacks: 10,
        priority: 1,
        behaviour: PlaybackBehaviour::DoNothing,
    },
    BankRule {
        bank: Bank::Music,
        parent: Some(Bank::Default),
        max_playbacks: 1,
        priority: 1,
        behaviour: PlaybackBehaviour::DoNothing,
    },
    BankRule {
        bank: Bank::Mc,
        parent: Some(Bank::Default),
        max_playbacks: 4,
        priority: 1,
        behaviour: PlaybackBehaviour::StealOldest,
    },
    BankRule {
        bank: Bank::Object,
        parent: Some(Bank::Default),
        max_playbacks: 3,
        priority: 1,
        behaviour: PlaybackBehaviour::StealOldest,
    },
    BankRule {
        bank: Bank::Amb,
        parent: Some(Bank::Default),
        max_playbacks: 2,
        priority: 1,
        behaviour: PlaybackBehaviour::DoNothing,
    },
    BankRule {
        bank: Bank::PersonalAmbience,
        parent: Some(Bank::Default),
        max_playbacks: 1,
        priority: 1,
        behaviour: PlaybackBehaviour::DoNothing,
    },
    BankRule {
        bank: Bank::Npc,
        parent: Some(Bank::Default),
        max_playbacks: 4,
        priority: 1,
        behaviour: PlaybackBehaviour::StealOldest,
    },
    BankRule {
        bank: Bank::Ui,
        parent: Some(Bank::Default),
        max_playbacks: 4,
        priority: 1,
        behaviour: PlaybackBehaviour::StealOldest,
    },
    BankRule {
        bank: Bank::Animal,
        parent: Some(Bank::Default),
        max_playbacks: 10,
        priority: 1,
        behaviour: PlaybackBehaviour::StealOldest,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum World {
    Village,
    DinoWorld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Map1,
    Map2,
    Map3,
    Map4,
    Map5,
    Map6,
    Map7,
    Map8,
    Title,
    TundraClose,
    TundraFar,
    DinoWorldAmbience,
    TigerAmbience1,
    TigerAmbience2,
    TigerAmbience3,
    KungFuIntro,
    KungFuLoop,
    KungFuWin,
    KungFuLose,
    SidIntro,
    SidWater,
    SidLose,
    DiveNisStart,
    DiveNisEnd,
    DiveUnderwaterAmbience,
    DiveCountdown,
    DiveFishHit,
    PiranhaFalling,
    ScratFails,
    PiranhaBite,
    ScratCryout,
    PiranhaAppear,
    Gong,
    LotteryWheelTick,
    LotteryWheelStop,
    LotteryWheelPost,
    VipCue,
    CommunityEventWin,
    IceTunnel,
    Geyser,
    EarthquakeLoop,
}

impl Cue {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Map1 => "m_map_1",
            Self::Map2 => "m_map_2",
            Self::Map3 => "m_map_3",
            Self::Map4 => "m_map_4",
            Self::Map5 => "m_map_5",
            Self::Map6 => "m_map_6",
            Self::Map7 => "m_map_7",
            Self::Map8 => "m_map_8",
            Self::Title => "m_title",
            Self::TundraClose => "sfx_amb_tundra_close",
            Self::TundraFar => "sfx_amb_tundra_far",
            Self::DinoWorldAmbience => "sfx_amb_dino_world",
            Self::TigerAmbience1 => "sfx_p_amb_tiger_01",
            Self::TigerAmbience2 => "sfx_p_amb_tiger_02",
            Self::TigerAmbience3 => "sfx_p_amb_tiger_03",
            Self::KungFuIntro => "m_minigame_kungfu_fight_intro",
            Self::KungFuLoop => "m_minigame_kungfu_fight_loop",
            Self::KungFuWin => "m_minigame_kungfu_fight_win",
            Self::KungFuLose => "m_minigame_kungfu_fight_loose",
            Self::SidIntro => "m_intro_1",
            Self::SidWater => "m_minigame_water",
            Self::SidLose => "sfx_lose",
            Self::DiveNisStart => "sfx_dive_nis_start",
            Self::DiveNisEnd => "sfx_dive_nis_end",
            Self::DiveUnderwaterAmbience => "sfx_dive_underwater_amb",
            Self::DiveCountdown => "sfx_countdown",
            Self::DiveFishHit => "sfx_dive_fish_hit",
            Self::PiranhaFalling => "sfx_piranha_falling",
            Self::ScratFails => "sfx_scrat_fails",
            Self::PiranhaBite => "sfx_piranha_bite",
            Self::ScratCryout => "sfx_scrat_cryout",
            Self::PiranhaAppear => "sfx_piranha_appear_01",
            Self::Gong => "sfx_gong",
            Self::LotteryWheelTick => "sfx_lottery_wheel_tik",
            Self::LotteryWheelStop => "sfx_lottery_wheel_slows_stops",
            Self::LotteryWheelPost => "sfx_post_lottery",
            Self::VipCue => "sfx_ui_gold_vip_cue",
            Self::CommunityEventWin => "sfx_ui_commevent_win",
            Self::IceTunnel => "sfx_ice_tunnel",
            Self::Geyser => "sfx_geyser",
            Self::EarthquakeLoop => "sfx_earthquake_loop",
        }
    }

    pub const fn bank(self) -> Option<Bank> {
        match self {
            Self::Map1
            | Self::Map2
            | Self::Map3
            | Self::Map4
            | Self::Map5
            | Self::Map6
            | Self::Map7
            | Self::Map8
            | Self::Title
            | Self::KungFuIntro
            | Self::KungFuLoop
            | Self::KungFuWin
            | Self::KungFuLose => Some(Bank::Music),
            Self::TundraClose | Self::TundraFar | Self::DinoWorldAmbience => Some(Bank::Amb),
            Self::TigerAmbience1 | Self::TigerAmbience2 | Self::TigerAmbience3 => {
                Some(Bank::PersonalAmbience)
            }
            Self::SidLose => Some(Bank::Object),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RandomEvent {
    MapMusic,
    DinoAmbience,
    MammothAmbience,
    SlothAmbience,
    TigerAmbience,
    ScratRun,
    ScratMoves,
    KungFuWarCry,
    KungFuPunch,
    KungFuKick,
    ScratSwipe,
    PiranhaHit,
    EggShake,
    DiveStroke,
}

impl RandomEvent {
    pub const fn label(self) -> &'static str {
        match self {
            Self::MapMusic => "m_map",
            Self::DinoAmbience => "env_p_amb_dino",
            Self::MammothAmbience => "env_p_amb_mammoth",
            Self::SlothAmbience => "env_p_amb_sloth",
            Self::TigerAmbience => "env_p_amb_tiger",
            Self::ScratRun => "evt_scrat",
            Self::ScratMoves => "evt_scrat_moves ",
            Self::KungFuWarCry => "evt_kungFuScrat_warCry",
            Self::KungFuPunch => "evt_kungFuScrat_punch",
            Self::KungFuKick => "evt_kungFuScrat_kick",
            Self::ScratSwipe => "evt_scrat_swipes",
            Self::PiranhaHit => "evt_pirana_hit",
            Self::EggShake => "evt_egg_shakes",
            Self::DiveStroke => "evt_dive_stroke",
        }
    }

    pub const fn bank(self) -> Option<Bank> {
        match self {
            Self::MapMusic => Some(Bank::Music),
            Self::DinoAmbience
            | Self::MammothAmbience
            | Self::SlothAmbience
            | Self::TigerAmbience => Some(Bank::PersonalAmbience),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Play {
        cue: Cue,
        looping: Option<bool>,
    },
    PlayIfNotPlaying {
        cue: Cue,
        looping: Option<bool>,
    },
    PlayEvent {
        event: RandomEvent,
        looping: Option<bool>,
    },
    Stop {
        cue: Cue,
        fade_ms: u32,
    },
    Resume {
        cue: Cue,
    },
}

impl Command {
    /// Bank when the N1 notes identify it; `None` means the source did not
    /// establish a bank for this cue/event.
    pub const fn bank(self) -> Option<Bank> {
        match self {
            Self::Play { cue, .. }
            | Self::PlayIfNotPlaying { cue, .. }
            | Self::Stop { cue, .. }
            | Self::Resume { cue } => cue.bank(),
            Self::PlayEvent { event, .. } => event.bank(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackStatus {
    Playing,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveCue {
    pub cue: Cue,
    pub status: PlaybackStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbientRoll {
    Mammoth,
    Sloth,
}

/// Values the game obtains from its random source. The model validates only
/// the documented delay bounds; the caller performs the random draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RandomInputs {
    pub map_delay_ms: u64,
    pub ambient_delay_ms: u64,
    pub mammoth_or_sloth: AmbientRoll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VillageFrame {
    pub screen_state: u32,
    pub world: World,
    /// Aggregate of the seven undocumented internal audio-blocking flags.
    pub blocked: bool,
    pub dinosaurs_present: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioError {
    InvalidMapDelay,
    InvalidAmbientDelay,
    TimeWentBackwards,
    TimeOverflow,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AudioModel {
    next_map_ms: Option<u64>,
    next_ambience_update_ms: Option<u64>,
    next_ambient_event_ms: Option<u64>,
    last_now_ms: Option<u64>,
}

impl AudioModel {
    /// Advance village audio using an injected clock and random decisions.
    /// Callers provide current playback state because this model has no player.
    pub fn tick_village(
        &mut self,
        now_ms: u64,
        frame: VillageFrame,
        random: RandomInputs,
        active: &[ActiveCue],
    ) -> Result<Vec<Command>, AudioError> {
        if !MAP_DELAY_MS.contains(&random.map_delay_ms) {
            return Err(AudioError::InvalidMapDelay);
        }
        if !AMBIENCE_DELAY_MS.contains(&random.ambient_delay_ms) {
            return Err(AudioError::InvalidAmbientDelay);
        }
        if self.last_now_ms.is_some_and(|last| now_ms < last) {
            return Err(AudioError::TimeWentBackwards);
        }
        self.last_now_ms = Some(now_ms);

        let mut commands = Vec::new();
        if frame.blocked {
            self.next_map_ms = None;
            self.next_ambience_update_ms = None;
            self.next_ambient_event_ms = None;
            return Ok(commands);
        }

        let map_allowed =
            MAP_STATES.contains(&frame.screen_state) || frame.world == World::DinoWorld;
        if map_allowed {
            let tracks = [
                Cue::Map1,
                Cue::Map2,
                Cue::Map3,
                Cue::Map4,
                Cue::Map5,
                Cue::Map6,
                Cue::Map7,
                Cue::Map8,
            ];
            if let Some(paused) = tracks.iter().find(|cue| {
                active
                    .iter()
                    .any(|a| a.cue == **cue && a.status == PlaybackStatus::Paused)
            }) {
                commands.push(Command::Resume { cue: *paused });
            } else if !tracks
                .iter()
                .any(|cue| active.iter().any(|a| a.cue == *cue))
            {
                let due = match self.next_map_ms {
                    Some(due) => due,
                    None => {
                        let due = now_ms
                            .checked_add(random.map_delay_ms)
                            .ok_or(AudioError::TimeOverflow)?;
                        self.next_map_ms = Some(due);
                        due
                    }
                };
                if now_ms >= due {
                    commands.push(Command::PlayEvent {
                        event: RandomEvent::MapMusic,
                        looping: None,
                    });
                    self.next_map_ms = Some(
                        now_ms
                            .checked_add(random.map_delay_ms)
                            .ok_or(AudioError::TimeOverflow)?,
                    );
                }
            } else {
                self.next_map_ms = None;
            }
        } else {
            self.next_map_ms = None;
        }

        if self.next_ambience_update_ms.is_none() {
            self.next_ambience_update_ms = Some(
                now_ms
                    .checked_add(AMBIENCE_UPDATE_MS)
                    .ok_or(AudioError::TimeOverflow)?,
            );
        }
        if self
            .next_ambience_update_ms
            .is_some_and(|due| now_ms >= due)
        {
            match frame.world {
                World::Village => {
                    update_loop(Cue::TundraClose, active, &mut commands);
                    update_loop(Cue::TundraFar, active, &mut commands);
                }
                World::DinoWorld => update_loop(Cue::DinoWorldAmbience, active, &mut commands),
            }
            self.next_ambience_update_ms = Some(
                now_ms
                    .checked_add(AMBIENCE_UPDATE_MS)
                    .ok_or(AudioError::TimeOverflow)?,
            );
        }

        let ambient_allowed = MAP_STATES.contains(&frame.screen_state) || frame.screen_state == 10;
        if ambient_allowed {
            let due = match self.next_ambient_event_ms {
                Some(due) => due,
                None => {
                    let due = now_ms
                        .checked_add(random.ambient_delay_ms)
                        .ok_or(AudioError::TimeOverflow)?;
                    self.next_ambient_event_ms = Some(due);
                    due
                }
            };
            if now_ms >= due {
                let event = if frame.dinosaurs_present {
                    RandomEvent::DinoAmbience
                } else {
                    match random.mammoth_or_sloth {
                        AmbientRoll::Mammoth => RandomEvent::MammothAmbience,
                        AmbientRoll::Sloth => RandomEvent::SlothAmbience,
                    }
                };
                commands.push(Command::PlayEvent {
                    event,
                    looping: Some(false),
                });
                self.next_ambient_event_ms = Some(
                    now_ms
                        .checked_add(random.ambient_delay_ms)
                        .ok_or(AudioError::TimeOverflow)?,
                );
            }
        } else {
            self.next_ambient_event_ms = None;
        }
        Ok(commands)
    }

    /// Apply a screen transition. State `0x22` is associated with the title
    /// track in N1, but the screen's user-facing identity is only medium
    /// confidence. States `0x0c` and `0x12` stop that track with a 300 ms fade.
    pub fn screen_transition(to_state: u32) -> Vec<Command> {
        match to_state {
            0x22 => vec![Command::PlayIfNotPlaying {
                cue: Cue::Title,
                looping: None,
            }],
            0x0c | 0x12 => vec![Command::Stop {
                cue: Cue::Title,
                fade_ms: 300,
            }],
            _ => Vec::new(),
        }
    }

    /// Emit commands for a confirmed gameplay transition; state entry and
    /// timing remain owned by the caller.
    pub fn gameplay_transition(event: GameplayTransition, music_enabled: bool) -> Vec<Command> {
        use Command::{Play, PlayIfNotPlaying, Stop};
        use Cue::*;
        match event {
            GameplayTransition::KungFuIntro => {
                vec![PlayIfNotPlaying {
                    cue: KungFuIntro,
                    looping: None,
                }]
            }
            GameplayTransition::KungFuFight => vec![
                Stop {
                    cue: KungFuIntro,
                    fade_ms: 300,
                },
                Play {
                    cue: KungFuLoop,
                    looping: None,
                },
            ],
            GameplayTransition::KungFuWin => vec![
                Stop {
                    cue: KungFuLoop,
                    fade_ms: 300,
                },
                Play {
                    cue: KungFuWin,
                    looping: None,
                },
                Play {
                    cue: PiranhaFalling,
                    looping: None,
                },
            ],
            GameplayTransition::KungFuLose => vec![
                Stop {
                    cue: KungFuLoop,
                    fade_ms: 300,
                },
                Play {
                    cue: KungFuLose,
                    looping: None,
                },
                Play {
                    cue: ScratFails,
                    looping: None,
                },
            ],
            GameplayTransition::KungFuExit => vec![
                Stop {
                    cue: KungFuLoop,
                    fade_ms: 300,
                },
                Stop {
                    cue: KungFuWin,
                    fade_ms: 300,
                },
                Stop {
                    cue: KungFuLose,
                    fade_ms: 300,
                },
            ],
            GameplayTransition::SidDiveIntro => {
                vec![PlayIfNotPlaying {
                    cue: SidIntro,
                    looping: None,
                }]
            }
            GameplayTransition::SidDiveNisEnd => vec![
                Stop {
                    cue: SidIntro,
                    fade_ms: 0,
                },
                Play {
                    cue: DiveNisEnd,
                    looping: None,
                },
                Play {
                    cue: SidWater,
                    looping: None,
                },
            ],
            GameplayTransition::SidDiveLose if music_enabled => {
                vec![PlayIfNotPlaying {
                    cue: SidLose,
                    looping: None,
                }]
            }
            GameplayTransition::SidDiveLose => Vec::new(),
        }
    }

    /// Stop the ambience set listed by N1 when the caller observes its
    /// corresponding scene transition. The triggering scene condition is not
    /// inferred here.
    pub fn stop_village_ambience() -> Vec<Command> {
        [
            Cue::TundraClose,
            Cue::TundraFar,
            Cue::DinoWorldAmbience,
            Cue::TigerAmbience1,
            Cue::TigerAmbience2,
            Cue::TigerAmbience3,
            Cue::EarthquakeLoop,
        ]
        .into_iter()
        .map(|cue| Command::Stop { cue, fade_ms: 200 })
        .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameplayTransition {
    KungFuIntro,
    KungFuFight,
    KungFuWin,
    KungFuLose,
    KungFuExit,
    SidDiveIntro,
    SidDiveNisEnd,
    SidDiveLose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameplaySound {
    ScratRun,
    ScratMoves,
    KungFuWarCry,
    KungFuPunch,
    KungFuKick,
    ScratSwipe,
    PiranhaHit,
    EggShake,
    DiveStroke,
    DiveNisStart,
    DiveUnderwaterAmbience,
    DiveCountdown,
    DiveFishHit,
    PiranhaBite,
    ScratCryout,
    PiranhaAppear,
    Gong,
    LotteryWheelTick,
    LotteryWheelStop,
    LotteryWheelPost,
    VipCue,
    CommunityEventWin,
    EnvironmentElement(World),
}

impl AudioModel {
    /// Translate a documented gameplay sound trigger into a player command.
    pub fn trigger_gameplay_sound(sound: GameplaySound) -> Command {
        use GameplaySound::*;
        match sound {
            ScratRun => Command::PlayEvent {
                event: RandomEvent::ScratRun,
                looping: None,
            },
            ScratMoves => Command::PlayEvent {
                event: RandomEvent::ScratMoves,
                looping: None,
            },
            KungFuWarCry => Command::PlayEvent {
                event: RandomEvent::KungFuWarCry,
                looping: None,
            },
            KungFuPunch => Command::PlayEvent {
                event: RandomEvent::KungFuPunch,
                looping: None,
            },
            KungFuKick => Command::PlayEvent {
                event: RandomEvent::KungFuKick,
                looping: None,
            },
            ScratSwipe => Command::PlayEvent {
                event: RandomEvent::ScratSwipe,
                looping: None,
            },
            PiranhaHit => Command::PlayEvent {
                event: RandomEvent::PiranhaHit,
                looping: None,
            },
            EggShake => Command::PlayEvent {
                event: RandomEvent::EggShake,
                looping: None,
            },
            DiveStroke => Command::PlayEvent {
                event: RandomEvent::DiveStroke,
                looping: None,
            },
            DiveNisStart => Command::Play {
                cue: Cue::DiveNisStart,
                looping: None,
            },
            DiveUnderwaterAmbience => Command::PlayIfNotPlaying {
                cue: Cue::DiveUnderwaterAmbience,
                looping: Some(true),
            },
            DiveCountdown => Command::PlayIfNotPlaying {
                cue: Cue::DiveCountdown,
                looping: None,
            },
            DiveFishHit => Command::Play {
                cue: Cue::DiveFishHit,
                looping: None,
            },
            PiranhaBite => Command::PlayIfNotPlaying {
                cue: Cue::PiranhaBite,
                looping: None,
            },
            ScratCryout => Command::PlayIfNotPlaying {
                cue: Cue::ScratCryout,
                looping: None,
            },
            PiranhaAppear => Command::PlayIfNotPlaying {
                cue: Cue::PiranhaAppear,
                looping: None,
            },
            Gong => Command::PlayIfNotPlaying {
                cue: Cue::Gong,
                looping: None,
            },
            LotteryWheelTick => Command::Play {
                cue: Cue::LotteryWheelTick,
                looping: Some(false),
            },
            LotteryWheelStop => Command::Play {
                cue: Cue::LotteryWheelStop,
                looping: None,
            },
            LotteryWheelPost => Command::Play {
                cue: Cue::LotteryWheelPost,
                looping: None,
            },
            VipCue => Command::Play {
                cue: Cue::VipCue,
                looping: None,
            },
            CommunityEventWin => Command::Play {
                cue: Cue::CommunityEventWin,
                looping: None,
            },
            EnvironmentElement(World::Village) => Command::Play {
                cue: Cue::IceTunnel,
                looping: None,
            },
            EnvironmentElement(World::DinoWorld) => Command::Play {
                cue: Cue::Geyser,
                looping: None,
            },
        }
    }
}

fn update_loop(cue: Cue, active: &[ActiveCue], commands: &mut Vec<Command>) {
    match active.iter().find(|a| a.cue == cue) {
        Some(ActiveCue {
            status: PlaybackStatus::Paused,
            ..
        }) => {
            commands.push(Command::Resume { cue });
        }
        Some(ActiveCue {
            status: PlaybackStatus::Playing,
            ..
        }) => {}
        None => commands.push(Command::PlayIfNotPlaying {
            cue,
            looping: Some(true),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn random(map_delay_ms: u64, ambient_delay_ms: u64) -> RandomInputs {
        RandomInputs {
            map_delay_ms,
            ambient_delay_ms,
            mammoth_or_sloth: AmbientRoll::Mammoth,
        }
    }

    fn frame(screen_state: u32, world: World) -> VillageFrame {
        VillageFrame {
            screen_state,
            world,
            blocked: false,
            dinosaurs_present: false,
        }
    }

    #[test]
    fn map_music_waits_with_injected_delay_and_uses_random_event() {
        let mut model = AudioModel::default();
        let f = frame(0, World::Village);
        let r = random(5_000, 20_000);
        let ambience = [
            ActiveCue {
                cue: Cue::TundraClose,
                status: PlaybackStatus::Playing,
            },
            ActiveCue {
                cue: Cue::TundraFar,
                status: PlaybackStatus::Playing,
            },
        ];
        assert!(model.tick_village(100, f, r, &ambience).unwrap().is_empty());
        assert!(model
            .tick_village(5_099, f, r, &ambience)
            .unwrap()
            .is_empty());
        assert_eq!(
            model.tick_village(5_100, f, r, &ambience).unwrap(),
            [Command::PlayEvent {
                event: RandomEvent::MapMusic,
                looping: None
            }]
        );
    }

    #[test]
    fn map_paused_track_resumes_and_blocked_or_unknown_screen_does_not_start_it() {
        let mut model = AudioModel::default();
        let f = frame(47, World::Village);
        let r = random(15_000, 30_000);
        assert_eq!(
            model
                .tick_village(
                    0,
                    f,
                    r,
                    &[ActiveCue {
                        cue: Cue::Map4,
                        status: PlaybackStatus::Paused
                    }],
                )
                .unwrap(),
            [Command::Resume { cue: Cue::Map4 }]
        );
        let mut blocked = f;
        blocked.blocked = true;
        assert!(model.tick_village(1, blocked, r, &[]).unwrap().is_empty());
        assert!(model
            .tick_village(2, frame(99, World::Village), r, &[])
            .unwrap()
            .is_empty());
    }

    #[test]
    fn village_loops_are_reconciled_each_second_and_paused_loops_resume() {
        let mut model = AudioModel::default();
        let r = random(10_000, 25_000);
        assert!(model
            .tick_village(0, frame(0, World::Village), r, &[])
            .unwrap()
            .is_empty());
        assert_eq!(
            model
                .tick_village(1_000, frame(0, World::Village), r, &[])
                .unwrap(),
            [
                Command::PlayIfNotPlaying {
                    cue: Cue::TundraClose,
                    looping: Some(true)
                },
                Command::PlayIfNotPlaying {
                    cue: Cue::TundraFar,
                    looping: Some(true)
                },
            ]
        );
        assert_eq!(
            model
                .tick_village(
                    2_000,
                    frame(0, World::Village),
                    r,
                    &[ActiveCue {
                        cue: Cue::TundraClose,
                        status: PlaybackStatus::Paused
                    }],
                )
                .unwrap(),
            [
                Command::Resume {
                    cue: Cue::TundraClose
                },
                Command::PlayIfNotPlaying {
                    cue: Cue::TundraFar,
                    looping: Some(true)
                },
            ]
        );
    }

    #[test]
    fn intermittent_ambience_obeys_interval_and_injected_species_roll() {
        let mut model = AudioModel::default();
        let f = frame(10, World::Village);
        let r = random(10_000, 20_000);
        let loops = [
            ActiveCue {
                cue: Cue::TundraClose,
                status: PlaybackStatus::Playing,
            },
            ActiveCue {
                cue: Cue::TundraFar,
                status: PlaybackStatus::Playing,
            },
        ];
        model.tick_village(0, f, r, &loops).unwrap();
        assert!(model.tick_village(19_999, f, r, &loops).unwrap().is_empty());
        assert_eq!(
            model.tick_village(20_000, f, r, &loops).unwrap(),
            [Command::PlayEvent {
                event: RandomEvent::MammothAmbience,
                looping: Some(false),
            }]
        );

        let mut with_dinosaur = f;
        with_dinosaur.dinosaurs_present = true;
        assert_eq!(
            model
                .tick_village(40_000, with_dinosaur, r, &loops)
                .unwrap(),
            [Command::PlayEvent {
                event: RandomEvent::DinoAmbience,
                looping: Some(false),
            }]
        );
    }

    #[test]
    fn transitions_preserve_documented_fades_and_music_gate() {
        assert_eq!(
            AudioModel::screen_transition(0x22),
            [Command::PlayIfNotPlaying {
                cue: Cue::Title,
                looping: None
            }]
        );
        assert_eq!(
            AudioModel::screen_transition(0x0c),
            [Command::Stop {
                cue: Cue::Title,
                fade_ms: 300
            }]
        );
        assert_eq!(
            AudioModel::gameplay_transition(GameplayTransition::KungFuFight, true),
            [
                Command::Stop {
                    cue: Cue::KungFuIntro,
                    fade_ms: 300
                },
                Command::Play {
                    cue: Cue::KungFuLoop,
                    looping: None
                },
            ]
        );
        assert_eq!(
            AudioModel::gameplay_transition(GameplayTransition::SidDiveLose, false),
            []
        );
        assert_eq!(
            AudioModel::gameplay_transition(GameplayTransition::SidDiveLose, true),
            [Command::PlayIfNotPlaying {
                cue: Cue::SidLose,
                looping: None
            }]
        );
    }

    #[test]
    fn bank_limits_and_ambience_stop_fades_match_soundpack_tables() {
        assert_eq!(BANK_RULES.len(), 9);
        assert_eq!(BANK_RULES[1].bank, Bank::Music);
        assert_eq!(BANK_RULES[1].max_playbacks, 1);
        assert_eq!(BANK_RULES[2].behaviour, PlaybackBehaviour::StealOldest);
        assert_eq!(Cue::Map1.bank(), Some(Bank::Music));
        assert_eq!(
            RandomEvent::DinoAmbience.bank(),
            Some(Bank::PersonalAmbience)
        );
        assert_eq!(Cue::PiranhaBite.bank(), None);
        let stops = AudioModel::stop_village_ambience();
        assert_eq!(stops.len(), 7);
        assert!(stops.contains(&Command::Stop {
            cue: Cue::TigerAmbience3,
            fade_ms: 200,
        }));
        assert!(stops
            .iter()
            .all(|c| matches!(c, Command::Stop { fade_ms: 200, .. })));
    }

    #[test]
    fn gameplay_sfx_keep_documented_event_labels_and_loop_modes() {
        assert_eq!(RandomEvent::ScratMoves.label(), "evt_scrat_moves ");
        assert_eq!(
            AudioModel::trigger_gameplay_sound(GameplaySound::EggShake),
            Command::PlayEvent {
                event: RandomEvent::EggShake,
                looping: None
            }
        );
        assert_eq!(
            AudioModel::trigger_gameplay_sound(GameplaySound::DiveUnderwaterAmbience),
            Command::PlayIfNotPlaying {
                cue: Cue::DiveUnderwaterAmbience,
                looping: Some(true),
            }
        );
        assert_eq!(
            AudioModel::trigger_gameplay_sound(GameplaySound::LotteryWheelTick),
            Command::Play {
                cue: Cue::LotteryWheelTick,
                looping: Some(false)
            }
        );
        assert_eq!(
            AudioModel::trigger_gameplay_sound(GameplaySound::EnvironmentElement(World::DinoWorld)),
            Command::Play {
                cue: Cue::Geyser,
                looping: None
            }
        );
    }

    #[test]
    fn rejects_undocumented_delays_and_non_monotonic_time() {
        let mut model = AudioModel::default();
        let f = frame(0, World::Village);
        assert_eq!(
            model.tick_village(0, f, random(4_999, 20_000), &[]),
            Err(AudioError::InvalidMapDelay)
        );
        model
            .tick_village(10, f, random(5_000, 20_000), &[])
            .unwrap();
        assert_eq!(
            model.tick_village(9, f, random(5_000, 20_000), &[]),
            Err(AudioError::TimeWentBackwards)
        );
    }
}
