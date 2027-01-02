//! Extensions de territoire (`land_lock`, modèle 99). Voir
//! `research/269-extensions-territoire.md`.
//!
//! Sources ARM64 :
//! - `004bd1a8` → `0068455c` : modèle (99, 0) `land_lock` de 7 × 14 tuiles
//!   (`+0x13c` et `+0x13a`) ;
//! - `0050f44c` : après l'achat, la parcelle ouvre `0x400` sur `7 × 14` et
//!   pose les verrous voisins en `(x ± 7, y)` et `(x, y ± 14)` ; seules les
//!   quatre cases bord à bord sont donc achetables (pas de diagonale) ;
//! - `0051713c` : indice du prix dans `21_000` (`0067cd78`), branché sur le
//!   compteur `profil + 0x2b4` (monde glace, glands `param_2 = 1`) ;
//! - `0065d268` / `004bba68` : la grille fait 98 × 98 (`0x61` borne haute du
//!   filtre de carte) et une parcelle reste dans `x, y < 98`.

use reborn_formats::tables::IndexedFloat;

/// Côté de la grille du village (`walkers::SIDE`, borne `0x61` de `004bba68`).
pub const SIDE: i32 = 98;
/// Largeur d'une parcelle `land_lock` (`+0x13c` de `0068455c`, `004bd1a8`).
pub const PARCEL_WIDTH: i32 = 7;
/// Hauteur d'une parcelle `land_lock` (`+0x13a` de `0068455c`, `004bd1a8`).
pub const PARCEL_HEIGHT: i32 = 14;

/// Parcelle `(x, y)` (origine en tuiles) qui contient la case `cell`, ou
/// `None` hors de la grille 98 × 98.
pub fn parcel_at(cell: (i32, i32)) -> Option<(i32, i32)> {
    if cell.0 < 0 || cell.1 < 0 || cell.0 >= SIDE || cell.1 >= SIDE {
        return None;
    }
    Some((
        (cell.0 / PARCEL_WIDTH) * PARCEL_WIDTH,
        (cell.1 / PARCEL_HEIGHT) * PARCEL_HEIGHT,
    ))
}

/// Les quatre voisines bord à bord, `0050f44c` : `(x ± 7, y)` et
/// `(x, y ± 14)`. Aucune diagonale.
pub fn neighbours(parcel: (i32, i32)) -> [(i32, i32); 4] {
    [
        (parcel.0 + PARCEL_WIDTH, parcel.1),
        (parcel.0 - PARCEL_WIDTH, parcel.1),
        (parcel.0, parcel.1 + PARCEL_HEIGHT),
        (parcel.0, parcel.1 - PARCEL_HEIGHT),
    ]
}

/// Vrai si la parcelle est entièrement dans la grille 98 × 98.
pub fn inside_grid(parcel: (i32, i32)) -> bool {
    parcel.0 >= 0
        && parcel.1 >= 0
        && parcel.0 + PARCEL_WIDTH <= SIDE
        && parcel.1 + PARCEL_HEIGHT <= SIDE
}

/// Vrai si la parcelle est une voisine bord à bord d'une parcelle possédée.
pub fn adjacent(owned: &[(i32, i32)], parcel: (i32, i32)) -> bool {
    neighbours(parcel).iter().any(|n| owned.contains(n))
}

/// Achetable : dans la grille, pas déjà possédée, et adjacente au territoire.
pub fn buyable(owned: &[(i32, i32)], parcel: (i32, i32)) -> bool {
    inside_grid(parcel) && !owned.contains(&parcel) && adjacent(owned, parcel)
}

/// 004bba68 limite les deux axes à la carte effectivement ouverte.
pub fn buyable_on_map(map: u8, owned: &[(i32, i32)], parcel: (i32, i32)) -> bool {
    let side = match map {
        1 => 42,
        2 => 56,
        3 => 70,
        4 => SIDE,
        _ => return false,
    };
    parcel.0 <= side - PARCEL_WIDTH
        && parcel.1 <= side - PARCEL_HEIGHT
        && parcel_at(parcel) == Some(parcel)
        && buyable(owned, parcel)
}

/// Indice `21_000` du prix d'une extension, monde glace, glands (`0051713c`
/// avec `param_2 = 1`, `param_3 = 1`, `UI + 0x11fe8` nul).
///
/// `count` est le compteur `profil + 0x2b4` avant l'achat : nombre de
/// parcelles possédées moins un (1 au départ). `None` hors du domaine.
pub fn price_key(count: i64) -> Option<u32> {
    price_key_for(count, true)
}

/// Même clé, avec la monnaie : `0051713c(param_1, param_2, 1)` utilise
/// `~param_2 & 1` en bit 0 — `param_2 = 1` (glands, `00517a30`) donne les clés
/// paires, `param_2 = 0` (pièces, `00517870`) les clés impaires.
pub fn price_key_for(count: i64, acorns: bool) -> Option<u32> {
    if count < 1 {
        return None;
    }
    let key = if count < 0x11 {
        (count - 1) * 2
    } else if count < 0x1f {
        0x1b4 + (count - 0x11) * 2
    } else if count < 0x31 {
        0x2fa + (count - 0x1f) * 2
    } else {
        0x35c + (count - 0x31) * 2
    };
    let key = key | i64::from(!acorns);
    u32::try_from(key).ok()
}

/// Débit de glands (`008087d0` puis `008085cc` avec le montant négatif) :
/// refuse et laisse le solde intact si `acorns < price`.
pub fn debit(acorns: &mut i64, price: i64) -> bool {
    if price < 0 || *acorns < price {
        return false;
    }
    *acorns -= price;
    true
}

/// Prix en glands : valeur de `21_000` à l'indice `price_key(count)`, tronquée
/// en entier comme le cast C de `0051713c`. `None` si la clé manque ou si la
/// valeur n'est pas un prix positif ou nul.
pub fn price(settings: &[IndexedFloat], count: i64) -> Option<i64> {
    price_for(settings, count, true)
}

/// Prix dans la monnaie demandée (`true` = glands, `false` = pièces).
pub fn price_for(settings: &[IndexedFloat], count: i64, acorns: bool) -> Option<i64> {
    let key = price_key_for(count, acorns)?;
    let value = settings.iter().find(|record| record.index == key)?.value;
    (value.is_finite() && value >= 0.).then_some((value as i64).max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expansion_stops_at_each_map_edge() {
        for (map, count) in [(1, 18), (2, 32), (3, 50), (4, 98)] {
            let mut plots = vec![(0, 0)];
            let mut i = 0;
            while i < plots.len() {
                for p in neighbours(plots[i]) {
                    if buyable_on_map(map, &plots, p) {
                        plots.push(p);
                    }
                }
                i += 1;
            }
            assert_eq!(plots.len(), count);
            if map < 4 {
                assert!(plots
                    .iter()
                    .flat_map(|&p| neighbours(p))
                    .any(|p| buyable_on_map(map + 1, &plots, p)));
            }
        }
    }

    fn settings(pairs: &[(u32, f32)]) -> Vec<IndexedFloat> {
        pairs
            .iter()
            .map(|&(index, value)| IndexedFloat { index, value })
            .collect()
    }

    #[test]
    fn parcel_origin_is_a_7_by_14_tile() {
        assert_eq!(parcel_at((0, 0)), Some((0, 0)));
        assert_eq!(parcel_at((6, 13)), Some((0, 0)));
        assert_eq!(parcel_at((7, 0)), Some((7, 0)));
        assert_eq!(parcel_at((0, 14)), Some((0, 14)));
        assert_eq!(parcel_at((97, 97)), Some((91, 84)));
        assert_eq!(parcel_at((-1, 0)), None);
        assert_eq!(parcel_at((98, 0)), None);
        assert_eq!(parcel_at((0, 98)), None);
    }

    #[test]
    fn only_edge_neighbours_are_buyable() {
        let owned = vec![(0, 0), (7, 0)];
        assert!(buyable(&owned, (14, 0)));
        assert!(buyable(&owned, (0, 14)));
        assert!(buyable(&owned, (7, 14)));
        // Déjà possédée.
        assert!(!buyable(&owned, (0, 0)));
        // Diagonale de (7, 0) : refusée.
        assert!(!buyable(&owned, (14, 14)));
        // Hors limites de la grille : 91 + 7 = 98 est la dernière colonne.
        let edge = vec![(84, 0)];
        assert!(buyable(&edge, (91, 0)));
        assert!(!buyable(&edge, (98, 0)));
        assert!(!buyable(&edge, (91, 84 + 14)));
        assert!(!buyable(&owned, (-7, 0)));
    }

    #[test]
    fn price_index_follows_the_five_tables() {
        // Compteur 1..16 : clés paires 0..30.
        assert_eq!(price_key(1), Some(0));
        assert_eq!(price_key(2), Some(2));
        assert_eq!(price_key(16), Some(30));
        // 17..30 : 0x1b4 + 2 × (compteur − 17).
        assert_eq!(price_key(17), Some(0x1b4));
        assert_eq!(price_key(30), Some(0x1ce));
        // 31..48 : 0x2fa + 2 × (compteur − 31).
        assert_eq!(price_key(31), Some(0x2fa));
        assert_eq!(price_key(48), Some(0x31c));
        // 49 et plus : 0x35c + 2 × (compteur − 49).
        assert_eq!(price_key(49), Some(0x35c));
        assert_eq!(price_key(50), Some(0x35e));
        assert_eq!(price_key(0), None);
    }

    #[test]
    fn price_rises_from_the_table_and_caps() {
        // Extrait fidèle de 21_000 (21_000.bin du cache) pour les clés paires.
        let table = settings(&[
            (0, 0.),
            (2, 10.),
            (4, 20.),
            (30, 99.),
            (0x1b4, 105.),
            (0x1b6, 110.),
            (0x1ce, 170.),
            (0x2fa, 170.),
            (0x35c, 170.),
        ]);
        // Première extension gratuite (compteur 1 → clé 0).
        assert_eq!(price(&table, 1), Some(0));
        assert_eq!(price(&table, 2), Some(10));
        assert_eq!(price(&table, 3), Some(20));
        assert_eq!(price(&table, 16), Some(99));
        assert_eq!(price(&table, 17), Some(105));
        assert_eq!(price(&table, 18), Some(110));
        assert_eq!(price(&table, 30), Some(170));
        assert_eq!(price(&table, 31), Some(170));
        assert_eq!(price(&table, 49), Some(170));
        // Clé absente : pas de repli inventé.
        assert_eq!(price(&settings(&[]), 2), None);
    }

    #[test]
    fn coin_prices_use_the_odd_keys() {
        // 0051713c(profil, 0, 1) : même formule, bit 0 à 1.
        assert_eq!(price_key_for(1, false), Some(1));
        assert_eq!(price_key_for(2, false), Some(3));
        assert_eq!(price_key_for(17, false), Some(0x1b5));
        assert_eq!(price_key_for(49, false), Some(0x35d));
        let table = settings(&[(1, 0.), (3, 10000.), (5, 50000.)]);
        assert_eq!(price_for(&table, 1, false), Some(0));
        assert_eq!(price_for(&table, 2, false), Some(10000));
        assert_eq!(price_for(&table, 3, false), Some(50000));
        assert_eq!(price_for(&table, 4, false), None);
    }

    #[test]
    fn debit_refuses_a_short_balance_and_keeps_the_rest() {
        let mut acorns = 25;
        // Première extension gratuite puis 10 glands : le solde suit.
        assert!(debit(&mut acorns, 0));
        assert_eq!(acorns, 25);
        assert!(debit(&mut acorns, 10));
        assert_eq!(acorns, 15);
        // 20 glands demandés, 15 en caisse : refus, solde inchangé.
        assert!(!debit(&mut acorns, 20));
        assert_eq!(acorns, 15);
        assert!(!debit(&mut acorns, -1));
    }
}
