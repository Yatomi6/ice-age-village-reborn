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
    AlreadyBreeding,
    Purchase(Refusal),
}

// 004d5e80 et 004e2bd0/004e2fc8, profil hors ligne (recherche 270).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    Coins(i64),
    Acorns(i64),
    Hearts(i64),
    Offline,
    SocialLocked,
}

impl Refusal {
    fn for_purchase(slot: usize, price: i64, balance: i64, market: bool) -> Option<Self> {
        if price <= balance {
            return None;
        }
        let missing = price - balance;
        match (slot, market) {
            (0, true) => Some(Self::Coins(missing)),
            (1, true) => Some(Self::Acorns(missing)),
            (0 | 1, false) => Some(Self::Offline),
            (2, _) => Some(Self::Hearts(missing)),
            _ => None,
        }
    }

    pub(super) fn message(self, lang: &LoadedLang) -> Option<String> {
        let (key, missing) = match self {
            Self::Coins(n) => ("MessageIAP_Popup_ConnectionFailedCoin", n),
            Self::Acorns(n) => ("MessageIAP_Popup_ConnectionFailedCash", n),
            Self::Hearts(n) => ("MessageSocialCurrency_NeedMore", n),
            Self::Offline => return lang.get("MainNoInternetConnection").map(str::to_owned),
            Self::SocialLocked => {
                return lang
                    .get("Android_Tutorial_Social_LockedInformation")
                    .map(str::to_owned)
            }
        };
        Some(lang.get(key)?.replace("%s", &missing.to_string()))
    }
}

pub(super) struct Selection {
    pub(super) panel: companion::Panel,
    model: reborn_formats::tables::ElementDef,
    count: u16,
    offer: Option<(i64, u8)>,
}

// 0049ab18 puis 0049ac34, mêmes remises en P6 et P19.
pub(super) fn member_cost(
    offer: &reborn_formats::tables::ShopEntry,
    count: u16,
    discounts: &[f32; 3],
) -> i64 {
    use reborn_formats::shop::{effective_shop_price, family_member_price};
    let base = effective_shop_price(offer.price, offer.price2, 100.);
    family_member_price(base, count.into(), discounts, 0)
}

// 006adb84 : la présence d'un nid occulte uniquement l'espèce concernée.
// L'arrivée conserve la réservation jusqu'à l'incrément de +ec.
fn family_offers<'a>(
    occupants: impl Iterator<Item = (&'a str, u16)>,
    stored: impl Iterator<Item = &'a str>,
    nursery: &'a reborn_core::breeding::Nursery,
    arriving: Option<&'a str>,
) -> market::Families {
    use market::FamilyOffer;
    let mut families: market::Families = occupants
        .map(|(name, count)| (name.to_owned(), FamilyOffer::for_count(count)))
        .collect();
    let eggs = nursery
        .slots()
        .iter()
        .filter(|s| matches!(s.state, 2..=4) && !s.species.is_empty())
        .map(|s| s.species.as_str());
    for name in stored.chain(eggs).chain(arriving) {
        families.insert(name.to_owned(), FamilyOffer::Hidden);
    }
    families
}

impl Habitat {
    pub(super) fn purchase_dialog(&self) -> Option<Refusal> {
        match self.nest_dialog {
            Some(Dialog::Purchase(reason)) => Some(reason),
            _ => None,
        }
    }

    pub(super) fn dismiss_purchase(&mut self, p: Vec2, w: i32) -> bool {
        let Some(reason) = self.purchase_dialog() else {
            return false;
        };
        if matches!(reason, Refusal::Hearts(_)) {
            let Some(panel) = &self.nursery_panel else {
                return true;
            };
            if panel.confirmation_hit(p, w) {
                // 004cda5c puis 004e590c, profil sans la quête sociale validée.
                self.page = None;
                self.nest_dialog = Some(Dialog::Purchase(Refusal::SocialLocked));
                return true;
            }
            if !panel.cancel_hit(p, w) {
                return true;
            }
        }
        self.nest_dialog = None;
        true
    }

    pub(super) fn check_market_balance(&mut self, order: &market::Order) -> bool {
        let Some(family) = self.family.get() else {
            return false;
        };
        let balance = self.wallet(family)[order.slot];
        if let Some(reason) = Refusal::for_purchase(order.slot, order.cost, balance, true) {
            self.nest_dialog = Some(Dialog::Purchase(reason));
            return false;
        }
        true
    }

    pub(super) fn family_count(&self, name: &str) -> u16 {
        if self.habitat_entity.as_deref() == Some(name) {
            self.members.get()
        } else {
            // 0070bdd0 pose un premier occupant à l'achat.
            self.other_members.borrow().get(name).copied().unwrap_or(1)
        }
    }

    pub(in crate::loading) fn select_family(
        &mut self,
        model: &reborn_formats::tables::ElementDef,
    ) -> Option<()> {
        self.selected_family = None;
        let count = self.family_count(&model.name);
        let offer = self.member_price(&model.name, count);
        let cache = &self.quest_cache;
        let lang = &self.quest_lang;
        // U078 : garder la fiche sans prix ni transaction en l’absence d’offre.
        let price = if let Some((price, currency)) = offer {
            // 005bead4 / 005c1fe8 / 005c2284, recherche 267.
            let icon = match currency {
                0 => 182,
                1 => 29,
                3 => 50,
                _ => return None,
            };
            Some(CoinPrice::load(cache, lang, price, icon, true)?)
        } else {
            None
        };
        let panel = companion::Panel::for_selection(cache, lang, model, price)?;
        panel.set_selection_state(count);
        self.selected_family = Some(Selection {
            panel,
            model: model.clone(),
            count,
            offer,
        });
        Some(())
    }

    // 004e1838 : appelé seulement sur le bouton d’un habitat sélectionné.
    pub(in crate::loading) fn buy_selected(&mut self, elapsed: u64) -> bool {
        let Some(selection) = &self.selected_family else {
            return false;
        };
        let Selection {
            model,
            count,
            offer: Some((price, currency)),
            ..
        } = selection
        else {
            return false;
        };
        if !habitat_buy_click(self.guide6.get(), self.step(), Some(3))
            || *count != self.family_count(&model.name)
            || *count >= 4
        {
            return false;
        }
        let (Some(slot), Some(family)) = (
            reborn_core::shop::displayed_balance_index(*currency),
            self.family.get(),
        ) else {
            return false;
        };
        self.tick_nest(elapsed);
        // 004e1838 tombe sur 004e2368 dès qu'un œuf de l'espèce occupe un nid :
        // 004cc148 ouvre P30 sans débiter, et 00671f6c y pose la demande
        // d'accélération (006704f8, incubation). Un œuf expiré n'ouvre que
        // P30.
        if let Some((index, state)) = self.village_egg(&model.name) {
            if matches!(state, NEST_INCUBATION | NEST_EXPIRED) {
                if self.nursery_panel.is_none() {
                    return false;
                }
                self.nest_index.set(index);
                self.step_started.set(elapsed);
                self.page = Some(DrawerPage::Nursery);
                self.nest_dialog = (state == NEST_INCUBATION).then_some(Dialog::Instant);
                // Vrai comme un achat : l'appelant retire la sélection de
                // l'habitat, donc P6 ne réapparaît pas en revenant au village.
                return true;
            }
        }
        // Un nid existant est consulté ou ouvert sans racheter le bébé.
        if self.village_egg(&model.name).is_none() {
            if let Some(reason) =
                Refusal::for_purchase(slot, *price, self.wallet(family)[slot], false)
            {
                self.nest_dialog = Some(Dialog::Purchase(reason));
                return false;
            }
        }
        if *count == 1 {
            self.purchases[slot] += price;
            self.other_members
                .borrow_mut()
                .insert(model.name.clone(), 2);
            return true;
        }
        if self.nursery_panel.is_none() || self.arrival.get().is_some() {
            return false;
        }
        self.tick_nest(elapsed);
        if let Some((index, NEST_READY)) = self.village_egg(&model.name) {
            return self.start_hatch(index, elapsed).is_some();
        }
        let full = nursery_full(&self.nursery.borrow());
        let pending = self
            .nursery
            .borrow()
            .slots()
            .iter()
            .any(|s| s.species == model.name);
        if !full
            && !pending
            && !self.adopt_species(
                elapsed,
                &model.name,
                [model.ints[1].into(), model.ints[2].into()],
                *price,
                *currency,
            )
        {
            return false;
        }
        self.page = Some(DrawerPage::Nursery);
        self.step_started.set(elapsed);
        self.nest_dialog = full.then_some(Dialog::Full);
        true
    }

    pub(super) fn available_family(&self) -> bool {
        self.habitat_entity
            .as_ref()
            .is_some_and(|name| !self.stored_animals.contains(name))
            && matches!(self.members.get(), 2 | 3)
            && !nursery_full(&self.nursery.borrow())
            && !self
                .nursery
                .borrow()
                .slots()
                .iter()
                .any(|s| Some(s.species.as_str()) == self.habitat_entity.as_deref())
            && self.arrival.get().is_none()
    }
    pub(super) fn open_catalog(&mut self, section: i32, elapsed: u64) -> Option<()> {
        let family = self.family.get()?;
        let level = u16::try_from(self.game.borrow().level).ok()?;
        let breeding = section == 9;
        let families = self.market_families();
        if breeding && !self.available_family() {
            return None;
        }
        self.market.as_mut()?.open(
            &self.quest_cache,
            &self.quest_lang,
            family,
            level,
            section,
            &[],
            families,
        )?;
        self.page = Some(DrawerPage::Market);
        self.step_started.set(elapsed);
        Some(())
    }
    #[cfg(test)]
    pub(super) fn next_baby_price(&self) -> Option<i64> {
        let (value, currency) =
            self.member_price(self.habitat_entity.as_deref()?, self.members.get())?;
        (currency == 0).then_some(value)
    }

    fn member_price(&self, name: &str, count: u16) -> Option<(i64, u8)> {
        let cache = &self.quest_cache;
        let offers = reborn_formats::tables::parse_shop_entries(
            &std::fs::read(cache.join("tables/21_002.bin")).ok()?,
        )?;
        let offer = offers.iter().find(|o| o.name == name)?;
        let price = member_cost(offer, count, &self.family_discounts?);
        (price >= 0).then_some((price, offer.flags))
    }
    fn market_families(&self) -> market::Families {
        let others = self.other_members.borrow();
        let initial = self
            .habitat_entity
            .as_deref()
            .map(|name| (name, self.members.get()));
        let arriving = self.arriving_species.borrow();
        family_offers(
            others
                .iter()
                .map(|(name, count)| (name.as_str(), *count))
                .chain(initial),
            self.stored_animals.iter().map(String::as_str),
            &self.nursery.borrow(),
            arriving.as_deref().filter(|_| self.arrival.get().is_some()),
        )
    }

    // 004d5a1c relit l'état après le contrôle du solde (recherche 269).
    pub(super) fn buy_animal(
        &mut self,
        order: market::Order,
        currency: u8,
        times: [i64; 2],
        elapsed: u64,
    ) {
        use market::FamilyOffer;
        if !self.check_market_balance(&order) {
            eprintln!(
                "P19 : achat de {} refusé (solde, monnaie {}) — 008087d0.",
                order.name, order.slot
            );
            return;
        }
        let name = &order.name;
        let current = self.market_families().get(name).copied();
        if self.village_egg(name).is_some() {
            self.page = Some(DrawerPage::Nursery);
            self.step_started.set(elapsed);
            self.nest_dialog = Some(Dialog::AlreadyBreeding);
            return;
        }
        if self.market.as_ref().and_then(|m| m.family_offer(name)) != current {
            eprintln!(
                "P19 : achat de {name} abandonné — offre de famille périmée (boutique {:?}, état {:?}).",
                self.market.as_ref().and_then(|m| m.family_offer(name)),
                current
            );
            return;
        }
        match current {
            None => self.order = Some(order),
            Some(FamilyOffer::Hidden) => (),
            Some(FamilyOffer::Companion) => self.pending_pair = Some(order),
            Some(FamilyOffer::Baby(_)) => {
                if self.nursery_panel.is_none() {
                    return;
                }
                self.tick_nest(elapsed);
                let full = nursery_full(&self.nursery.borrow());
                if full || self.adopt_species(elapsed, name, times, order.cost, currency) {
                    self.page = Some(DrawerPage::Nursery);
                    self.step_started.set(elapsed);
                    self.nest_dialog = full.then_some(Dialog::Full);
                }
            }
        }
    }

    pub(in crate::loading) fn start_hatch(&mut self, index: usize, elapsed: u64) -> Option<()> {
        self.tick_nest(elapsed);
        let nursery = self.nursery.borrow();
        let slot = nursery.slot(index)?;
        if self
            .accelerated_at
            .get()
            .is_some_and(|start| elapsed.saturating_sub(start) <= 0x1c1)
            || slot.state != NEST_READY
            || slot.species.is_empty()
            || self.arrival.get().is_some()
        {
            return None;
        }
        let panel = self.nursery_panel.as_ref()?;
        let reunion = panel.reunion(&self.quest_cache, &self.quest_lang, &slot.species)?;
        self.hatch.as_ref()?.start(elapsed);
        self.reunion = Some(reunion);
        self.nest_index.set(index);
        self.page = None;
        self.guide6.set(GUIDE6_HATCH);
        Some(())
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
            if matches!(
                dialog,
                Dialog::NoFamily | Dialog::Missing(_) | Dialog::Full | Dialog::AlreadyBreeding
            ) || panel.cancel_hit(p, w)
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
                            if confirm_egg(
                                &mut self.nursery.borrow_mut(),
                                self.nest_index.get(),
                                true,
                                elapsed,
                            ) {
                                self.acorns_spent.set(self.acorns_spent.get() + price);
                                self.accelerated_at.set(Some(elapsed));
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
        self.tick_nest(elapsed);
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
        self.nest_index.set(slot);
        let nursery = self.nursery.borrow();
        let state = nursery.slots()[slot].state;
        let locked = nursery.slots()[slot].flag != 0;
        let species = nursery.slots()[slot].species.clone();
        drop(nursery);
        match state {
            0 if locked => {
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
            NEST_READY if !species.is_empty() => {
                self.start_hatch(slot, elapsed);
            }
            NEST_EXPIRED => {}
            _ if !species.is_empty() && self.instant_price().is_some_and(|v| v > 0) => {
                self.nest_dialog = Some(Dialog::Instant)
            }
            _ => {}
        }
    }
}

#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn species_panels_and_second_nest() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut family = screen.projection.as_ref().unwrap().family().unwrap();
        family.stage = Stage::Exhausted;
        hud.step = Stage::Exhausted;
        hud.tutorial_over.set(true);
        hud.family.set(Some(family));
        let models = reborn_formats::tables::parse_elements(
            &std::fs::read(cache.join("tables/21_001.bin")).unwrap(),
        )
        .unwrap();
        let offers = reborn_formats::tables::parse_shop_entries(
            &std::fs::read(cache.join("tables/21_002.bin")).unwrap(),
        )
        .unwrap();
        let mut missing = vec![];
        for m in models.iter().filter(|m| m.type_ == 0) {
            next_frame().await;
            if hud.select_family(m).is_none() {
                missing.push((m.name.as_str(), m.v12c, m.v12e));
            } else {
                let s = hud.selected_family.as_ref().unwrap();
                assert_eq!(
                    s.panel.price.is_some(),
                    offers.iter().any(|o| o.name == m.name)
                );
                if s.offer.is_none() {
                    assert!(!hud.buy_selected(1000));
                    continue;
                }
                assert_eq!(s.panel.title, hud.quest_lang.get(&m.loc_key).unwrap());
            }
        }
        eprintln!("P6 non résolues : {missing:?}");
        let m = models.iter().find(|m| m.name == "ani_sloth2").unwrap();
        hud.select_family(m).expect("P6 de la seconde espèce");
        let before = hud.wallet(family);
        let price = hud.selected_family.as_ref().unwrap().offer.unwrap().0;
        assert!(hud.buy_selected(1000));
        assert_eq!(hud.family_count(&m.name), 2);
        assert_eq!(hud.wallet(family)[1], before[1] - price);
        let mut file =
            reborn_formats::breeding::BreedingFile::parse(&hud.nursery.borrow().to_plaintext())
                .unwrap();
        file.slots[1] = file.slots[0].clone();
        *hud.nursery.get_mut() = reborn_core::breeding::Nursery::new(file);
        let first = models.iter().find(|m| m.name == family.species()).unwrap();
        hud.select_family(first).unwrap();
        assert!(hud.buy_selected(1500));
        hud.page = None;
        hud.select_family(m).unwrap();
        let price = hud.selected_family.as_ref().unwrap().offer.unwrap().0;
        let before = hud.wallet(family);
        assert!(hud.buy_selected(2000));
        assert_eq!(hud.wallet(family)[1], before[1] - price);
        assert_eq!(hud.nursery.borrow().slots()[1].species, m.name);
        assert_eq!(
            hud.nursery.borrow().slots()[1].parent_a,
            i64::from(m.ints[1])
        );
        assert!(matches!(hud.page, Some(DrawerPage::Nursery)));
        if let Ok(root) = std::env::var("REBORN_TEST_CAPTURE") {
            hud.update(2000);
            hud.draw(
                &screen,
                [screen_width() as u32, screen_height() as u32],
                2000,
                None,
            );
            get_screen_data().export_png(&format!("{root}/p30-nid2.png"));
        }
        let end = 2000 + u64::from(m.ints[1]);
        hud.tick_nest(end);
        assert_eq!(hud.nursery.borrow().slots()[1].state, NEST_READY);
        let point = (0..640)
            .find_map(|y| {
                (0..960)
                    .map(|x| vec2(x as f32, y as f32))
                    .find(|&p| hud.nursery_panel.as_ref().unwrap().fiche_at(p, 960) == Some(6))
            })
            .unwrap();
        hud.release_nest(point, 960, end);
        assert_eq!(hud.guide6.get(), GUIDE6_HATCH);
        let first_egg = hud.nursery.borrow().slots()[0].clone();
        hud.place_egg(end);
        assert_eq!(hud.nursery.borrow().slots()[0], first_egg);
        assert!(hud.nursery.borrow().slots()[1].is_free());
        for t in (end..end + 10000).step_by(100) {
            hud.advance_arrival(t);
        }
        assert_eq!(hud.family_count(&m.name), 3);
        assert_eq!(hud.members.get(), 2);
        assert!(missing.is_empty(), "{} fiches sans rendu", missing.len());
    });
}

#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn village_egg_lifecycle() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut scene = screen.projection.take().unwrap();
        let mut family = scene.family().unwrap();
        family.stage = Stage::Exhausted;
        hud.step = Stage::Exhausted;
        hud.tutorial_over.set(true);
        hud.family.set(Some(family));
        scene.select_initial_for_test(3000);
        let model = scene.selected_element().unwrap().clone();
        hud.select_family(&model).unwrap();
        scene.select_action(false);
        assert!(hud.buy_selected(3000));
        hud.page = None;
        let size = [screen_width() as u32, screen_height() as u32];
        let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as i32;
        let snapshot =
            |scene: &crate::loading::village::Projection, hud: &Habitat, now: u64, name: &str| {
                scene.sync_births(hud, now);
                scene.update_camera(now, Stage::Exhausted, false).unwrap();
                scene
                    .draw(size, now, Stage::Exhausted, false, false, false, None)
                    .unwrap();
                get_screen_data().export_png(&format!("{root}/{name}.png"));
            };
        let [a, b] = hud.nest_times.unwrap();
        eprintln!("Durées 21_001 {a} puis {b} ms");
        let ready = 3000 + a as u64;
        let deadline = ready + b as u64;
        snapshot(&scene, &hud, 3000, "incubation");
        next_frame().await;
        hud.tick_nest(ready);
        snapshot(&scene, &hud, ready, "pret");
        let point = scene.egg_center_for_test(width, ready).unwrap();
        let index = scene.egg_hit(point, width, ready).unwrap();
        let saved = hud.nursery.borrow().clone();
        hud.tick_nest(deadline);
        assert_eq!(hud.village_egg(family.species()), Some((index, NEST_READY)));
        hud.tick_nest(deadline + 1);
        assert!(hud.start_hatch(index, deadline + 1).is_none());
        assert_eq!(hud.members.get(), 2);
        next_frame().await;
        snapshot(&scene, &hud, deadline + 1, "expire");
        hud.page = Some(DrawerPage::Nursery);
        hud.draw(&screen, size, deadline + 1, None);
        get_screen_data().export_png(&format!("{root}/fendu.png"));
        hud.page = None;
        *hud.nursery.borrow_mut() = saved;
        // 0070dbb8 : le clic sur le corps de l'habitat porteur de la pastille
        // d'œuf agit sur l'œuf, pas sur la fiche de l'habitat.
        let body = scene.habitat_body_for_test(width, ready).unwrap();
        scene.pick(body, width, ready, &mut hud, ready).unwrap();
        assert_eq!(hud.guide6.get(), GUIDE6_HATCH);
        assert_eq!(scene.selected_habitat(), None);
        hud.press_egg(index, ready);
        assert_eq!(hud.guide6.get(), GUIDE6_HATCH);
        hud.place_egg(ready);
        let mut captured = false;
        for dt in (0..10000).step_by(50) {
            let now = ready + dt;
            hud.advance_arrival(now);
            scene.sync_births(&hud, now);
            scene.update_camera(now, Stage::Exhausted, false).unwrap();
            if hud.birth_playing(family.species()) && dt % 200 == 0 {
                assert!(scene.passage.sample(now).unwrap().1 > 2.);
                next_frame().await;
                snapshot(&scene, &hud, now, &format!("naissance-{dt}"));
                captured = true;
            }
        }
        assert!(captured);
        assert_eq!(hud.members.get(), 3);
        assert!(hud.nursery.borrow().slots()[index].is_free());

        // Vérifier le routage complet sur le second œuf, accéléré.
        while get_time() < 2.5 {
            next_frame().await;
        }
        hud.select_family(&model).unwrap();
        assert!(hud.buy_selected(0));
        hud.page = None;
        assert!(confirm_egg(hud.nursery.get_mut(), index, true, 0));
        hud.accelerated_at.set(Some(0));
        assert!(hud.start_hatch(index, 449).is_none());
        let now = (get_time() * 1000.) as u64;
        scene.sync_births(&hud, now);
        let point = scene.egg_center_for_test(width, now).unwrap();
        assert!(hud.can_edit());
        screen.dialogue_open = false;
        screen.projection = Some(scene);
        screen.preview = Some(hud);
        assert!(screen.release_at(
            size,
            point
                * vec2(
                    size[0] as f32 / width as f32,
                    size[1] as f32 / REFERENCE_HEIGHT
                )
        ));
        assert_eq!(screen.preview.as_ref().unwrap().guide6.get(), GUIDE6_HATCH);
    });
}

#[cfg(test)]
mod market_tests {
    use super::*;
    use market::FamilyOffer::*;
    use reborn_core::breeding::Nursery;
    use reborn_formats::breeding::{BreedingFile, NurserySlot};

    #[test]
    fn le_refus_distingue_la_source_et_ne_demande_que_le_manque() {
        for (slot, refusal) in [Refusal::Coins(7), Refusal::Acorns(7), Refusal::Hearts(7)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(Refusal::for_purchase(slot, 12, 5, true), Some(refusal));
            assert_eq!(
                Refusal::for_purchase(slot, 12, 5, false),
                Some(if slot == 2 { refusal } else { Refusal::Offline })
            );
            for market in [false, true] {
                assert_eq!(Refusal::for_purchase(slot, 12, 12, market), None);
                assert_eq!(Refusal::for_purchase(slot, 12, 13, market), None);
            }
        }
    }

    #[test]
    fn seule_une_espece_absente_passe_en_pose() {
        let nursery = Nursery::new(BreedingFile {
            slots: std::array::from_fn(|_| NurserySlot::empty()),
            padding: vec![],
        });
        let offers = family_offers(
            [("a", 1), ("b", 2), ("c", 3), ("d", 4), ("e", 2), ("f", 3)].into_iter(),
            ["e"].into_iter(),
            &nursery,
            Some("f"),
        );
        assert_eq!(offers.get("absente"), None);
        assert_eq!(offers["a"], Companion);
        assert_eq!(offers["b"], Baby(2));
        assert_eq!(offers["c"], Baby(3));
        for name in ["d", "e", "f"] {
            assert_eq!(offers[name], Hidden);
        }
    }

    #[test]
    fn chaque_etat_du_nid_retire_uniquement_son_espece() {
        for state in [2, NEST_READY, NEST_EXPIRED] {
            let mut slots = std::array::from_fn(|_| NurserySlot::empty());
            slots[1].state = state;
            slots[1].flag = 0;
            slots[1].species = "b".into();
            let nursery = Nursery::new(BreedingFile {
                slots,
                padding: vec![],
            });
            let offers = family_offers(
                [("a", 2), ("b", 3)].into_iter(),
                std::iter::empty(),
                &nursery,
                None,
            );
            assert_eq!(offers["a"], Baby(2));
            assert_eq!(offers["b"], Hidden);
            assert_eq!(nursery.slots()[1].state, state);
        }
    }

    #[test]
    fn le_prix_du_membre_suit_son_rang_sans_modifier_l_offre() {
        // Données synthétiques, remises distinctes pour détecter un décalage.
        let offer = reborn_formats::tables::ShopEntry {
            name: "test".into(),
            price: 100,
            price2: 0,
            flags: 1,
            tag: 0,
            category: 0,
            field_44: 0,
            id: 0,
            field_5c: 0,
            field_48: 0,
            field_4c: 0,
        };
        let prices = [1, 2, 3].map(|n| member_cost(&offer, n, &[25., 50., 75.]));
        assert_eq!(prices, [75, 50, 25]);
        assert_eq!((offer.price, offer.flags), (100, 1));
    }
}
