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
