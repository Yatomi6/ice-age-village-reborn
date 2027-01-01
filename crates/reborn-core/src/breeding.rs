//! Deterministic nursery state backed by the original `IceAgeBreeding` format.
//!
//! Adoption follows `FUN_00670858`: the first slot whose state is exactly 1
//! is selected. `flag` and `timer_or_value` are passed through without
//! interpretation because their meanings have only medium confidence
//! (`research/22-breeding.md`).

use reborn_formats::breeding::{BreedingFile, NurserySlot, SLOT_COUNT};

/// Values supplied to the original adoption operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Baby {
    pub species: String,
    pub baby_id: i64,
    /// Raw nursery-slot value copied from the entity template at `+0xec`.
    pub template_value_a: i64,
    /// Raw nursery-slot value copied from the entity template at `+0xf0`.
    pub template_value_b: i64,
    /// Raw value written to the slot at `+0x90` (the purchase caller supplies
    /// the negative final price; its meaning may differ in other call paths).
    pub value_90: u32,
    /// Raw action code written to the slot at `+0x9c`.
    pub action_code: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdoptionError {
    NoFreeSlot,
    SpeciesNameTooLong,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NurseryError {
    InvalidSave,
}

/// The three original nursery slots and the last explicitly injected time.
///
/// No automatic hatching is modeled: the available evidence does not establish
/// what `timer_or_value` measures or how it changes a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nursery {
    file: BreedingFile,
    now_ms: u64,
}

impl Nursery {
    pub fn new(file: BreedingFile) -> Self {
        Self { file, now_ms: 0 }
    }

    /// Load a decrypted save, applying the original legacy species renames.
    pub fn from_plaintext(bytes: &[u8]) -> Result<Self, NurseryError> {
        let mut file = BreedingFile::parse(bytes).ok_or(NurseryError::InvalidSave)?;
        file.apply_legacy_renames();
        Ok(Self::new(file))
    }

    /// Load an encrypted original-format save.
    pub fn from_encrypted(bytes: &[u8]) -> Result<Self, NurseryError> {
        let mut file = BreedingFile::decode(bytes).ok_or(NurseryError::InvalidSave)?;
        file.apply_legacy_renames();
        Ok(Self::new(file))
    }

    pub fn to_plaintext(&self) -> Vec<u8> {
        self.file.encode()
    }

    pub fn to_encrypted(&self) -> Vec<u8> {
        self.file.encode_encrypted()
    }

    pub fn slots(&self) -> &[NurserySlot; SLOT_COUNT] {
        &self.file.slots
    }

    pub fn slot(&self, index: usize) -> Option<&NurserySlot> {
        self.file.slots.get(index)
    }

    /// Match a species and its raw nursery status, as the three family
    /// predicates do. The status codes' biological meaning is unconfirmed.
    pub fn has_species_state(&self, species: &str, state: u32) -> bool {
        self.file
            .slots
            .iter()
            .any(|slot| slot.species == species && slot.state == state)
    }

    /// Set the current simulation time. Time never comes from the system clock.
    pub fn tick(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    /// 0066f1c8, recherche 267. L’état 5 recale d’abord le départ.
    /// La durée après disponibilité est indépendante de l’incubation.
    pub fn refresh_eggs(&mut self, now_ms: u64) {
        self.tick(now_ms);
        for slot in &mut self.file.slots {
            if slot.flag != 0
                || slot.species.is_empty()
                || slot.parent_a < 0
                || slot.parent_b < 0
                || !matches!(slot.state, 0 | 2 | 3 | 5)
            {
                continue;
            }
            if slot.state == 5 {
                let Ok(now) = i64::try_from(now_ms) else {
                    continue;
                };
                slot.baby_id = now - slot.parent_a;
            }
            let age = i128::from(now_ms) - i128::from(slot.baby_id);
            let incubation = i128::from(slot.parent_a);
            slot.state = if age > incubation + i128::from(slot.parent_b) {
                4
            } else if age >= incubation {
                3
            } else {
                2
            };
        }
    }

    pub fn now_ms(&self) -> u64 {
        self.now_ms
    }

    /// Put the baby into the first free slot (`state == 1`).
    ///
    /// The adoption routine's evidence establishes the free-slot predicate and
    /// copied field values, but not the occupied state encoding. State 0 is
    /// still used as an inferred transition; the routine itself does not write
    /// `+0xc0`, so confirm it against an occupied save capture.
    pub fn adopt(&mut self, baby: Baby) -> Result<usize, AdoptionError> {
        if baby.species.len() > u16::MAX as usize {
            return Err(AdoptionError::SpeciesNameTooLong);
        }
        let index = self
            .file
            .slots
            .iter()
            .position(NurserySlot::is_free)
            .ok_or(AdoptionError::NoFreeSlot)?;
        let slot = &mut self.file.slots[index];
        slot.species = baby.species;
        slot.baby_id = baby.baby_id;
        slot.parent_a = baby.template_value_a;
        slot.parent_b = baby.template_value_b;
        slot.timer_or_value = baby.value_90;
        slot.kind = baby.action_code;
        slot.state = 0;
        Ok(index)
    }
}

/// Apply the `AnimalFamilyMembersPrice_Discount` benefit to an existing price.
///
/// This mirrors `FUN_0049ac34`: `price + (price * benefit_value / 100)`.
/// The signed benefit value comes from table `21_023` (for example, -15 or
/// -30); it is passed in rather than embedded in the simulation.
pub fn apply_family_member_discount(price: i32, benefit_value: i32) -> i32 {
    price + ((price as f32 * benefit_value as f32) / 100.0) as i32
}

/// Rendement en pièces au ramassage, `FUN_00572dbc` (research/98, 24 §3.4).
/// `base` est `ints[4]` du modèle, `bonus_percent` le bonus de décoration
/// stocké sur l'objet (`+0x27c`). La division entière tronque vers zéro.
pub fn habitat_yield(base: i64, bonus_percent: i64) -> i64 {
    base + (base * bonus_percent) / 100
}

/// Temps de production restant en millisecondes, `FUN_0073dba0` et
/// `FUN_0072cb8c` (research/98, `UI+0x920 = 1` sur profil neuf).
/// L'origine `start_ms` est l'instant de placement stocké en `objet+8`.
pub fn production_remaining_ms(duration_ms: i64, start_ms: i64, now_ms: i64) -> i64 {
    if now_ms < start_ms {
        return duration_ms.max(0);
    }
    let elapsed = now_ms - start_ms;
    if duration_ms <= elapsed {
        0
    } else {
        duration_ms - elapsed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn free_slot() -> NurserySlot {
        NurserySlot {
            state: 1,
            ..NurserySlot::empty()
        }
    }

    fn save(slots: [NurserySlot; SLOT_COUNT]) -> BreedingFile {
        BreedingFile {
            slots,
            padding: vec![0; 3],
        }
    }

    fn baby(species: &str, baby_id: i64) -> Baby {
        Baby {
            species: species.into(),
            baby_id,
            template_value_a: 42,
            template_value_b: 84,
            value_90: 1234,
            action_code: 3,
        }
    }

    #[test]
    fn adopts_into_first_free_slot_and_marks_it_unavailable() {
        let mut nursery = Nursery::new(save([NurserySlot::empty(), free_slot(), free_slot()]));

        assert_eq!(nursery.adopt(baby("ani_up8wombat", 9001)), Ok(1));
        assert_eq!(nursery.slot(0).unwrap().baby_id, -1);
        let adopted = nursery.slot(1).unwrap();
        assert_eq!(adopted.species, "ani_up8wombat");
        assert_eq!(adopted.baby_id, 9001);
        assert_eq!((adopted.parent_a, adopted.parent_b), (42, 84));
        assert_eq!((adopted.timer_or_value, adopted.kind), (1234, 3));
        assert_eq!(adopted.state, 0);
        assert_eq!(nursery.adopt(baby("ani_up8panda", 9002)), Ok(2));
    }

    #[test]
    fn occupied_or_locked_slots_are_not_selected() {
        let mut nursery = Nursery::new(save([
            NurserySlot {
                baby_id: 77,
                ..NurserySlot::empty()
            },
            NurserySlot::empty(),
            free_slot(),
        ]));

        assert_eq!(nursery.adopt(baby("ani_up8panda", 12)), Ok(2));
        assert_eq!(nursery.slot(0).unwrap().baby_id, 77);
        assert_eq!(
            nursery.adopt(baby("ani_up8wombat", 13)),
            Err(AdoptionError::NoFreeSlot)
        );
    }

    #[test]
    fn plaintext_and_encrypted_saves_roundtrip() {
        let original = save([free_slot(), NurserySlot::empty(), NurserySlot::empty()]);
        let mut nursery = Nursery::from_plaintext(&original.encode()).unwrap();
        assert_eq!(nursery.to_plaintext(), original.encode());
        assert_eq!(nursery.adopt(baby("ani_up8wombat", 9001)), Ok(0));

        let plaintext = nursery.to_plaintext();
        let loaded_plaintext = Nursery::from_plaintext(&plaintext).unwrap();
        assert_eq!(loaded_plaintext.slot(0).unwrap().baby_id, 9001);
        assert_eq!(loaded_plaintext.to_plaintext(), plaintext);

        let encrypted = nursery.to_encrypted();
        let loaded = Nursery::from_encrypted(&encrypted).unwrap();
        assert_eq!(loaded.to_encrypted(), encrypted);
        assert_eq!(loaded.slot(0).unwrap().parent_a, 42);
    }

    #[test]
    fn matches_raw_family_status_by_exact_species() {
        let nursery = Nursery::new(save([
            NurserySlot {
                species: "ani_up8wombat".into(),
                state: 2,
                ..NurserySlot::empty()
            },
            NurserySlot {
                species: "ani_up8wombat".into(),
                state: 4,
                ..NurserySlot::empty()
            },
            NurserySlot {
                species: "ani_up8panda".into(),
                state: 3,
                ..NurserySlot::empty()
            },
        ]));

        assert!(nursery.has_species_state("ani_up8wombat", 2));
        assert!(nursery.has_species_state("ani_up8wombat", 4));
        assert!(!nursery.has_species_state("ani_up8wombat", 3));
        assert!(!nursery.has_species_state("ani_up8panda", 4));
    }

    #[test]
    fn family_discount_uses_signed_table_value_as_percent() {
        assert_eq!(apply_family_member_discount(1_000, -15), 850);
        assert_eq!(apply_family_member_discount(1_000, -30), 700);
    }

    #[test]
    fn habitat_yield_adds_floor_decoration_percent() {
        assert_eq!(habitat_yield(50, 0), 50);
        assert_eq!(habitat_yield(50, 20), 60);
        assert_eq!(habitat_yield(301, 25), 376);
        assert_eq!(habitat_yield(50, -10), 45);
    }

    /// Chaîne complète du bonus de décoration : `FUN_00499c54` (auras qui
    /// chevauchent l'empreinte, `FUN_008696e4` marge 3 tuiles) puis
    /// `FUN_00572dbc` (`base + base × bonus / 100`). `vip.deco = 0`.
    #[test]
    fn deco_aura_raises_habitat_yield() {
        use reborn_formats::shop::{
            compute_deco_bonus_pct, DecorationAura, DECO_AURA_MARGIN_TILES,
        };
        let auras = [
            DecorationAura::from_decoration(0, 0, 2, 2, 10, DECO_AURA_MARGIN_TILES),
            DecorationAura::from_decoration(40, 40, 2, 2, 25, DECO_AURA_MARGIN_TILES),
        ];
        let bonus = compute_deco_bonus_pct(4, 4, 2, 2, &auras, 0);
        assert_eq!(bonus, 10);
        assert_eq!(habitat_yield(50, 0), 50);
        assert_eq!(habitat_yield(50, i64::from(bonus)), 55);
    }

    #[test]
    fn production_remaining_is_a_pure_function_of_injected_now() {
        let duration = 30_239;
        let start = 1_000_000;
        assert_eq!(production_remaining_ms(duration, start, start), duration);
        assert_eq!(
            production_remaining_ms(duration, start, start + 3_000),
            27_239
        );
        assert_eq!(
            production_remaining_ms(duration, start, start + duration),
            0
        );
        assert_eq!(production_remaining_ms(duration, start, start + 100_000), 0);
        // Horloge antérieure : 0073d19c réinitialise au présent.
        assert_eq!(
            production_remaining_ms(duration, start, start - 5),
            duration
        );
    }

    #[test]
    fn legacy_species_are_normalized_when_loaded() {
        let legacy = save([
            NurserySlot {
                species: "ani_up1wombat".into(),
                baby_id: 9001,
                ..NurserySlot::empty()
            },
            NurserySlot::empty(),
            NurserySlot::empty(),
        ]);

        let loaded = Nursery::from_plaintext(&legacy.encode()).unwrap();
        assert_eq!(loaded.slot(0).unwrap().species, "ani_up8wombat");
    }

    #[test]
    fn invalid_saves_and_unrepresentable_species_are_rejected() {
        assert_eq!(Nursery::from_plaintext(&[]), Err(NurseryError::InvalidSave));
        assert_eq!(Nursery::from_encrypted(&[]), Err(NurseryError::InvalidSave));

        let mut nursery = Nursery::new(save([
            free_slot(),
            NurserySlot::empty(),
            NurserySlot::empty(),
        ]));
        let too_long = "x".repeat(u16::MAX as usize + 1);
        assert_eq!(
            nursery.adopt(baby(&too_long, 1)),
            Err(AdoptionError::SpeciesNameTooLong)
        );
        assert!(nursery.slot(0).unwrap().is_free());
    }

    #[test]
    fn adoption_preserves_unclassified_action_codes() {
        let mut nursery = Nursery::new(save([
            free_slot(),
            NurserySlot::empty(),
            NurserySlot::empty(),
        ]));
        let mut baby = baby("ani_up8wombat", 1);
        baby.action_code = 5;

        assert_eq!(nursery.adopt(baby), Ok(0));
        assert_eq!(nursery.slot(0).unwrap().kind, 5);
    }

    #[test]
    fn injected_time_is_explicit_and_does_not_infer_timer_semantics() {
        let mut nursery = Nursery::new(save([
            free_slot(),
            NurserySlot::empty(),
            NurserySlot::empty(),
        ]));
        nursery.tick(50_000);
        assert_eq!(nursery.now_ms(), 50_000);
        nursery.tick(10);
        assert_eq!(nursery.now_ms(), 10);
        assert!(nursery.slot(0).unwrap().is_free());
    }
}

#[test]
fn egg_deadlines_follow_the_two_model_durations() {
    let mut file = BreedingFile {
        slots: std::array::from_fn(|_| NurserySlot::empty()),
        padding: vec![0; 3],
    };
    let slot = &mut file.slots[1];
    slot.flag = 0;
    slot.species = "test".into();
    slot.state = 0;
    slot.baby_id = 100;
    slot.parent_a = 20;
    slot.parent_b = 45;
    let mut n = Nursery::new(file);
    for (time, state) in [(119, 2), (120, 3), (165, 3), (166, 4)] {
        n.refresh_eggs(time);
        assert!(n.has_species_state("test", state));
        assert_eq!(n.slots()[0], NurserySlot::empty());
    }
    n.file.slots[1].state = 5;
    n.refresh_eggs(200);
    assert_eq!(n.slots()[1].baby_id, 180);
    n.refresh_eggs(246);
    assert!(n.has_species_state("test", 4));
}
