//! File de première ouverture 006f9fc8. Sources dans research/80.
//! Les événements sont ceux du gestionnaire après contrôles métier.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Tools,
    Shop,
    Market,
    Placement,
    HabitatDelay(u64),
    Animal,
    AnimalPanel,
    AnimalUpdate,
    AnimalDelay(u64),
    OutsideCases,
    Exhausted,
}

impl Stage {
    // 006faf2c et 006fb418, tables 01673320 et 016733bc.
    pub fn expected(self) -> Option<i32> {
        Some(match self {
            Self::Tools => 0,
            Self::Shop => 1,
            Self::Market => 2,
            Self::Placement => 3,
            Self::HabitatDelay(_) | Self::AnimalDelay(_) => 22,
            Self::Animal => 4,
            Self::AnimalPanel => 5,
            Self::AnimalUpdate => 7,
            Self::OutsideCases | Self::Exhausted => return None,
        })
    }

    /// 006f7164 puis 006faf54 ou 006fb440. Le code 22 est comparé
    /// après le dernier cas. Il n'exécute aucun cas supplémentaire.
    pub fn notify(self, event: i32, now: u64) -> Option<Self> {
        if self.expected()? != event {
            return None;
        }
        Some(match self {
            Self::Tools => Self::Shop,
            Self::Shop => Self::Market,
            Self::Market => Self::Placement,
            Self::Placement => Self::HabitatDelay(now),
            Self::Animal => Self::AnimalPanel,
            Self::AnimalPanel => Self::AnimalUpdate,
            Self::AnimalUpdate => Self::AnimalDelay(now),
            Self::HabitatDelay(_) | Self::AnimalDelay(_) => Self::OutsideCases,
            _ => return None,
        })
    }

    /// 006faed4, 006fb360. Le second objet lance son dernier cas
    /// dès sa mise à jour au compteur 3.
    pub fn update(self, now: u64) -> Self {
        match self {
            Self::HabitatDelay(t) if now.wrapping_sub(t) > 1000 => Self::Animal,
            Self::AnimalUpdate => Self::AnimalDelay(now),
            Self::AnimalDelay(t) if now.wrapping_sub(t) > 1000 => Self::Exhausted,
            _ => self,
        }
    }

    /// Fiches directement acceptées hors exception de type et hors monde.
    /// 006fb1b0 et 006fb760. Un clic autorisé ne valide pas un achat.
    pub fn accepts_widget(self, panel: i32, widget: i32, drawer_open: bool) -> bool {
        match self {
            Self::Tools | Self::Shop if (panel, widget) == (0, 79) => !drawer_open,
            Self::Shop => (panel, widget) == (0, 87),
            Self::Market => (panel, widget) == (19, 32),
            Self::AnimalPanel => (panel, widget) == (6, 3),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Stage::*;
    #[test]
    fn first_queue_requires_confirmed_actions_and_both_delays() {
        assert_eq!(Tools.notify(1, 0), None);
        let shop = Tools.notify(0, 0).unwrap();
        assert!(!shop.accepts_widget(0, 79, true));
        let market = shop.notify(1, 1).unwrap();
        assert!(market.accepts_widget(19, 32, false));
        assert!(!market.accepts_widget(19, 37, false));
        assert_eq!(market.update(9999), market);
        assert_eq!(market.notify(3, 10), None);
        let wait = market.notify(2, 10).unwrap().notify(3, 12).unwrap();
        assert_eq!(wait.update(1012), wait);
        let animal = wait.update(1013);
        assert_eq!(animal, Animal);
        let panel = animal.notify(4, 1100).unwrap();
        assert!(panel.accepts_widget(6, 3, false));
        let next = panel.notify(5, 1200).unwrap();
        let last = next.update(1250);
        assert_eq!(next.notify(7, 1250), Some(last));
        assert_eq!(last.update(2250), last);
        assert_eq!(last.update(2251), Exhausted);
        assert_eq!(Exhausted.expected(), None);
    }
}

/// 00665054, 0073b304 et 0073b570, option nulle. Table 01665c40.
fn collision(model: &reborn_formats::tables::ElementDef) -> Option<u32> {
    match (model.type_, model.subtype) {
        (2, 2) => Some(0x802),
        (2, _) => Some(
            [0x46, 0x44, 2, 6, 0x46, 0x46, 0x46, 0x200]
                .get(usize::from(model.v144))
                .copied()
                .unwrap_or(0),
        ),
        (99, 0) => Some(0x400),
        (0..=4, _) | (99, 1) => Some(0x46),
        _ => None,
    }
}

/// 004d5868, 004d68c0 et 004c6014. Profil start.data, sans retournement.
/// Ne consomme aucune monnaie et ne modifie pas le village.
pub fn first_habitat_anchor(
    map: &reborn_formats::village::Village,
    models: &[reborn_formats::tables::ElementDef],
    target: &reborn_formats::tables::ElementDef,
    [x, y]: [i32; 2],
) -> Option<(i32, i32)> {
    use crate::village::{Grid, Mask, Rect};
    if target.type_ != 0 || map.objects.iter().any(|o| o.name == target.name) {
        return None;
    }
    // 0048c754 et 0065bdbc
    let mut grid = Grid::new(98, 98, vec![0x401; 98 * 98])?;
    for &(x, y) in &map.plots {
        grid.release(
            Rect {
                x,
                y,
                width: 7,
                height: 7,
            },
            0x400,
        );
    }
    let footprint = |x, y, m: &reborn_formats::tables::ElementDef| Rect {
        x,
        y,
        width: u32::from(m.height),
        height: u32::from(m.width),
    };
    for object in &map.objects {
        let model = models.iter().find(|m| m.name == object.name)?;
        grid.occupy(footprint(object.x, object.y, model), collision(model)?);
    }
    grid.market_anchor(footprint(x, y, target), Mask::Object(collision(target)?))
}

/// 0070bd80 puis 00709fec, pour +ec ≤ 4 (research/81).
/// L'appelant doit avoir confirmé l'entrée dans 0070bd80.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementClock {
    BeforeCamera(i64),
    BeforeEffect(i64),
    Playing,
}

impl PlacementClock {
    pub fn armed() -> Self {
        Self::BeforeCamera(300)
    }

    /// Les deux tests précèdent la soustraction du delta UI+cc0.
    /// La fin de l'effet reste à vérifier séparément par 00856934.
    pub fn advance(self, delta_ms: u32) -> Self {
        let dt = i64::from(delta_ms);
        match self {
            Self::BeforeCamera(n) if n < 0 => Self::BeforeEffect(1000 - dt),
            Self::BeforeCamera(n) => Self::BeforeCamera(n - dt),
            Self::BeforeEffect(n) if n < 0 => Self::Playing,
            Self::BeforeEffect(n) => Self::BeforeEffect(n - dt),
            Self::Playing => self,
        }
    }
}

#[test]
fn placement_checks_previous_value_and_charges_transition_tick_once() {
    use PlacementClock::*;
    let state = PlacementClock::armed().advance(300);
    assert_eq!(state, BeforeCamera(0));
    let state = state.advance(1);
    assert_eq!(state, BeforeCamera(-1));
    let state = state.advance(20).advance(980);
    assert_eq!(state, BeforeEffect(0));
    assert_eq!(state.advance(1), BeforeEffect(-1));
    assert_eq!(state.advance(1).advance(0), Playing);
}
