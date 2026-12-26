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
    pub parent_a: i64,
    pub parent_b: i64,
    pub timer_or_value: u32,
    pub kind: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdoptionError {
    NoFreeSlot,
    SpeciesNameTooLong,
    UnsupportedKind,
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

    /// Set the current simulation time. Time never comes from the system clock.
    pub fn tick(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    pub fn now_ms(&self) -> u64 {
        self.now_ms
    }

    /// Put the baby into the first free slot (`state == 1`).
    ///
    /// The adoption routine's evidence establishes the free-slot predicate and
    /// field values, but not the occupied state encoding. After writing the
    /// baby, state 0 is used to make this slot unavailable for later adoptions;
    /// confirm this inferred transition against an occupied save capture.
    pub fn adopt(&mut self, baby: Baby) -> Result<usize, AdoptionError> {
        if baby.species.len() > u16::MAX as usize {
            return Err(AdoptionError::SpeciesNameTooLong);
        }
        if !matches!(baby.kind, 0 | 1 | 3) {
            return Err(AdoptionError::UnsupportedKind);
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
        slot.parent_a = baby.parent_a;
        slot.parent_b = baby.parent_b;
        slot.timer_or_value = baby.timer_or_value;
        slot.kind = baby.kind;
        slot.state = 0;
        Ok(index)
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
            parent_a: 42,
            parent_b: 84,
            timer_or_value: 1234,
            kind: 3,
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
        let mut invalid_kind = baby("ani_up8wombat", 1);
        invalid_kind.kind = 2;
        assert_eq!(
            nursery.adopt(invalid_kind),
            Err(AdoptionError::UnsupportedKind)
        );
        assert!(nursery.slot(0).unwrap().is_free());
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
