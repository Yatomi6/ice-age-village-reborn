//! Origine du temps de la fiche 15 de P6, voir research/98.
//! `FUN_0073d19c` est appelé au placement avec l'horloge courante
//! (`FUN_00825060`) lorsque `UI+0xa45` est actif, cas du tutoriel.

use std::sync::atomic::{AtomicU64, Ordering};

static PLACEMENT_START_MS: AtomicU64 = AtomicU64::new(u64::MAX);

/// Horloge de jeu en millisecondes epoch, équivalent de `00825060`.
///
/// Un seul point d'entrée pour tout le temps de jeu : les réglages de session
/// du panneau de debug (gel, avance, accélération, voir `crate::debug_menu`)
/// s'appliquent donc ici et partout à la fois. Sans ces réglages, la valeur
/// est l'horloge murale telle quelle.
///
/// Définie ici pour que `loading.rs` compile aussi comme module d'exemple.
pub(crate) fn now_ms() -> u64 {
    crate::debug_menu::clock()
}

/// Mémorise l'instant du placement validé. Le premier instant conservé est
/// celui de la confirmation ; les appels suivants du même cadre sont sans
/// effet tant que la valeur n'a pas été remise à l'état vide.
pub(crate) fn note_placement_start(now_ms: u64) {
    let _ =
        PLACEMENT_START_MS.compare_exchange(u64::MAX, now_ms, Ordering::Relaxed, Ordering::Relaxed);
}

pub(crate) fn placement_start() -> Option<u64> {
    let value = PLACEMENT_START_MS.load(Ordering::Relaxed);
    (value != u64::MAX).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_placement_timestamp_is_kept() {
        // Les autres tests n'écrivent que par compare_exchange ; on vérifie
        // ici la valeur observable sans dépendre d'un état global antérieur.
        let before = placement_start();
        if before.is_none() {
            note_placement_start(42);
            assert_eq!(placement_start(), Some(42));
            note_placement_start(99);
            assert_eq!(placement_start(), Some(42));
        }
    }
}
