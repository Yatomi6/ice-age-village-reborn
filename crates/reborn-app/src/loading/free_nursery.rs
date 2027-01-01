//! P30 hors guidage, premier habitat du profil neuf. Voir research/258.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Dialog {
    Instant,
    Unlock(usize, i64),
    Missing(i64),
    NoFamily,
    /// `004e2fc8` : aucun nid libre (`+0xc0`), `MessageBreedingMenu_Full`.
    Full,
}

impl Habitat {
    pub(super) fn available_family(&self) -> bool {
        matches!(self.members.get(), 2 | 3)
            && self.nursery.borrow().slots()[0].is_free()
            && self.arrival.get().is_none()
    }
    pub(super) fn open_catalog(&mut self, section: i32, elapsed: u64) -> Option<()> {
        let family = self.family.get()?;
        let level = u16::try_from(self.game.borrow().level).ok()?;
        let breeding = section == 9;
        let price = if matches!(section, 0 | 9) && self.available_family() {
            Some(self.next_baby_price()?)
        } else {
            None
        };
        if breeding && price.is_none() {
            return None;
        }
        // Le client ne suit pas encore les collections : aucun bonus
        // d'animal de collection n'est débloqué.
        self.market.as_mut()?.open(
            &self.quest_cache,
            &self.quest_lang,
            family,
            level,
            section,
            price,
            &[],
        )?;
        self.page = Some(DrawerPage::Market);
        self.step_started.set(elapsed);
        Some(())
    }
    fn next_baby_price(&self) -> Option<i64> {
        use reborn_formats::shop::{effective_shop_price, family_member_price};
        let cache = &self.quest_cache;
        let offers = reborn_formats::tables::parse_shop_entries(
            &std::fs::read(cache.join("tables/21_002.bin")).ok()?,
        )?;
        let name = self.habitat_entity.as_deref()?;
        let offer = offers.iter().find(|o| o.name == name && o.flags == 0)?;
        let base = effective_shop_price(offer.price, offer.price2, 100.);
        let price =
            family_member_price(base, self.members.get().into(), &self.family_discounts?, 0);
        (price >= 0).then_some(price)
    }
    pub(super) fn buy_baby(&mut self, elapsed: u64) {
        if !self.available_family() {
            return;
        }
        let Some(price) = self.market.as_ref().and_then(|m| m.baby_price) else {
            return;
        };
        if self.adopt_at_price(elapsed, price) {
            self.page = Some(DrawerPage::Nursery);
        }
    }
    fn unlock_price(&self, index: usize) -> Option<i64> {
        let nursery = self.nursery.borrow();
        let slots = nursery.slots();
        if slots.get(index)?.flag == 0 {
            return None;
        }
        let locked = slots.iter().filter(|s| s.flag != 0).count();
        let price = match locked {
            2 => self.unlock_costs[0]?,
            1 => self.unlock_costs[1]?,
            _ => return None,
        };
        (price >= 0).then_some(price)
    }
    fn accept_unlock(&self, index: usize, price: i64, elapsed: u64) {
        if self.unlock_price(index) != Some(price)
            || !self
                .family
                .get()
                .is_some_and(|f| self.wallet(f)[1] >= price)
        {
            return;
        }
        let mut nursery = self.nursery.borrow_mut();
        let Some(mut file) = reborn_formats::breeding::BreedingFile::parse(&nursery.to_plaintext())
        else {
            return;
        };
        let slot = &mut file.slots[index];
        slot.flag = 0;
        slot.state = 1;
        slot.species.clear();
        slot.baby_id = -1;
        slot.parent_a = -1;
        slot.parent_b = -1;
        *nursery = reborn_core::breeding::Nursery::new(file);
        nursery.tick(elapsed);
        self.acorns_spent.set(self.acorns_spent.get() + price)
    }
    pub(super) fn release_nest(&mut self, p: Vec2, w: i32, elapsed: u64) {
        let (Some(panel), Some(family)) = (&self.nursery_panel, self.family.get()) else {
            return;
        };
        if let Some(dialog) = self.nest_dialog {
            if matches!(dialog, Dialog::NoFamily | Dialog::Missing(_) | Dialog::Full)
                || panel.cancel_hit(p, w)
            {
                self.nest_dialog = None;
            } else if panel.confirmation_hit(p, w) {
                self.nest_dialog = None;
                match dialog {
                    Dialog::Instant => {
                        if let Some(price) = self
                            .instant_price()
                            .filter(|&v| v > 0 && self.wallet(family)[1] >= v)
                        {
                            if confirm_first_egg(&mut self.nursery.borrow_mut(), true, elapsed) {
                                self.acorns_spent.set(self.acorns_spent.get() + price);
                                self.step_started.set(elapsed)
                            }
                        }
                    }
                    Dialog::Unlock(i, price) => self.accept_unlock(i, price, elapsed),
                    _ => {}
                }
            }
            return;
        }
        let Some(i) = panel.fiche_at(p, w) else {
            return;
        };
        if i == 3 {
            self.page = None;
            return;
        }
        let slot = match i {
            5..=7 => i - 5,
            8..=10 => i - 8,
            _ => return,
        } as usize;
        let state = self.nursery.borrow().slots()[slot].state;
        match state {
            0 if slot != 0 => {
                if let Some(price) = self.unlock_price(slot) {
                    self.step_started.set(elapsed);
                    let missing = price - self.wallet(family)[1];
                    self.nest_dialog = Some(if missing > 0 {
                        Dialog::Missing(missing)
                    } else {
                        Dialog::Unlock(slot, price)
                    })
                }
            }
            1 => {
                if self.available_family() {
                    self.open_catalog(9, elapsed);
                } else {
                    self.step_started.set(elapsed);
                    self.nest_dialog = Some(Dialog::NoFamily)
                }
            }
            NEST_READY if slot == 0 => {
                if elapsed.saturating_sub(self.step_started.get()) > 0x1c1 {
                    if let Some(hatch) = &self.hatch {
                        hatch.start(elapsed);
                        self.page = None;
                        self.guide6.set(GUIDE6_HATCH);
                    }
                }
            }
            _ if slot == 0 && self.instant_price().is_some_and(|v| v > 0) => {
                self.nest_dialog = Some(Dialog::Instant)
            }
            _ => {}
        }
    }
}
