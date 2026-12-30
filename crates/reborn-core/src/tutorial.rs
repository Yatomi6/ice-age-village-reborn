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
    let mut rect = footprint(x, y, target);
    let bits = collision(target)?;
    let (x, y) = grid.market_anchor(rect, Mask::Object(bits))?;
    rect.x = x;
    rect.y = y;
    let strict = if bits & 4 != 0 { bits | 0x10 } else { bits };
    (!grid.blocked(rect, Mask::Object(strict), crate::village::Bounds::Strict)).then_some((x, y))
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

/// 0048cf6c → 00834d80 → 0080834c, profil hors ligne de research/82.
/// Prix lus dans 21_002 et 21_000. Aucune écriture de sauvegarde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstFamily {
    pub stage: Stage,
    coins: i64,
    marker_threshold: u16,
    marker_override: u32,
    offer: i64,
    habitat: i64,
    companion: i64,
    effects: [u64; 2],
    pending: Option<(PlacementClock, u64)>,
}

impl FirstFamily {
    pub fn from_market(
        offer: &reborn_formats::tables::ShopEntry,
        settings: &[reborn_formats::tables::IndexedFloat],
        effects: [u64; 2],
    ) -> Option<Self> {
        use reborn_formats::shop::{effective_shop_price, family_member_price};
        if offer.flags != 0 || offer.name != "ani_sloth" || effects.contains(&0) {
            return None;
        }
        let setting = |key| {
            settings
                .iter()
                .find(|r| r.index == key)
                .map(|r| r.value)
                .filter(|v| v.is_finite())
        };
        let discounts = [setting(798)?, setting(799)?, setting(800)?];
        let base = effective_shop_price(offer.price, offer.price2, 100.);
        let companion = family_member_price(base, 1, &discounts, 0);
        if companion < 0 {
            return None;
        }
        Some(Self {
            stage: Stage::Market,
            // 0080834c, profil neuf : premier solde lu par 00808484 = 5000
            // (research/82, exécution isolée du binaire local).
            coins: 5000,
            marker_threshold: offer.category,
            marker_override: offer.field_44,
            offer: base,
            habitat: i64::from(offer.price),
            companion,
            effects,
            pending: None,
        })
    }
    /// 006022d4 and 005bea58, the prices used by this first-family profile.
    pub fn prices(&self) -> [i64; 2] {
        [self.habitat, self.companion]
    }
    /// P19, fiches 150–152 du profil neuf (research/98-soldes).
    /// Seules les pièces changent pendant les deux achats guidés.
    pub fn market_balances(&self) -> [i64; 3] {
        [self.coins, 20, 0]
    }
    /// 00606104–58, offre normale du profil neuf (research/98-marqueur).
    pub fn market_marker(&self, level: u16, unseen: bool) -> bool {
        unseen
            && ((self.marker_threshold != 0 && level >= self.marker_threshold)
                || self.marker_override != 0)
    }
    pub fn coins(&self) -> i64 {
        self.coins
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn choose(&mut self, now: u64) -> bool {
        if self.stage != Stage::Market || self.coins < self.offer {
            return false;
        }
        let Some(next) = self.stage.notify(2, now) else {
            return false;
        };
        self.stage = next;
        true
    }
    pub fn confirm(&mut self, now: u64) -> bool {
        if self.busy() {
            return false;
        }
        match self.stage {
            Stage::Placement if self.coins >= self.offer && self.coins >= self.habitat => {}
            Stage::AnimalPanel if self.coins >= self.companion => self.coins -= self.companion,
            _ => return false,
        }
        self.pending = Some((PlacementClock::armed(), now));
        true
    }
    pub fn select_habitat(&mut self, now: u64) -> bool {
        if self.stage != Stage::Animal {
            return false;
        }
        let Some(next) = self.stage.notify(4, now) else {
            return false;
        };
        self.stage = next;
        true
    }
    pub fn update(&mut self, now: u64) {
        let Some((clock, start)) = self.pending else {
            self.stage = self.stage.update(now);
            return;
        };
        let Some(age) = now.checked_sub(start) else {
            return;
        };
        if clock == PlacementClock::Playing {
            let second = self.stage == Stage::AnimalPanel;
            if age >= self.effects[usize::from(second)] {
                if let Some(next) = self.stage.notify(if second { 5 } else { 3 }, now) {
                    self.stage = next;
                    self.pending = None;
                }
            }
        } else if let Ok(delta) = u32::try_from(age) {
            let next = clock.advance(delta);
            if next == PlacementClock::Playing && self.stage == Stage::Placement {
                self.coins -= self.habitat;
            }
            self.pending = Some((next, now));
        }
    }
    /// 0070a4ec, après le premier compteur et avant le début de l'effet.
    pub fn framing_purchase(&self) -> bool {
        matches!(self.pending, Some((PlacementClock::BeforeEffect(_), _)))
    }

    pub fn effect(&self, now: u64) -> Option<(usize, u64)> {
        let (PlacementClock::Playing, start) = self.pending? else {
            return None;
        };
        Some((
            if self.stage == Stage::Placement { 2 } else { 7 },
            now.checked_sub(start)?,
        ))
    }
}

#[test]
fn first_family_debits_once_at_each_native_gate() {
    use Stage::*;
    let mut f = FirstFamily {
        stage: Market,
        coins: 17,
        marker_threshold: 1,
        marker_override: 0,
        offer: 10,
        habitat: 10,
        companion: 7,
        effects: [31, 59],
        pending: None,
    };
    assert!(f.market_marker(1, true));
    assert!(!f.market_marker(0, true));
    assert!(!f.market_marker(1, false));
    assert!(!f.confirm(0));
    assert!(f.choose(0));
    assert!(f.confirm(0));
    assert!(!f.confirm(0));
    f.update(301);
    assert!(!f.framing_purchase());
    f.update(1302);
    assert!(f.framing_purchase());
    assert_eq!(f.market_balances(), [17, 20, 0]);
    f.update(1303);
    assert!(!f.framing_purchase());
    assert_eq!(f.market_balances(), [7, 20, 0]);
    f.update(1333);
    assert_eq!(f.stage, Placement);
    f.update(1334);
    assert_eq!(f.stage, HabitatDelay(1334));
    f.update(2334);
    assert!(!f.select_habitat(2334));
    f.update(2335);
    assert!(f.select_habitat(2335));
    assert!(f.confirm(2335));
    assert_eq!(f.market_balances(), [0, 20, 0]);
    assert!(!f.confirm(2336));
    f.update(2636);
    f.update(3637);
    f.update(3638);
    f.update(3696);
    assert_eq!(f.stage, AnimalPanel);
    f.update(3697);
    assert_eq!(f.stage, AnimalUpdate);
    f.update(3698);
    f.update(4698);
    assert_eq!(f.stage, AnimalDelay(3698));
    f.update(4699);
    assert_eq!(f.stage, Exhausted);
}
