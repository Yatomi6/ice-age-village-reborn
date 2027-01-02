//! Lecteurs des nids au village et caméra de naissance. Recherche 267.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Egg {
    slot: usize,
    pub(super) state: u32,
    start: u64,
}

// 004c44dc, 007f9aec et 0082e2e8. +58 et +60 dans la ligne en mémoire.
// On ne suppose aucun palier pour les animaux du profil neuf.
pub(super) fn badge_animations(data: &[u8]) -> Option<[usize; 2]> {
    let mut shared = None;
    for tier in reborn_formats::animal_levels::parse_animal_tiers(data)? {
        let pair = [*tier.ids_c.first()? as usize, *tier.ids_c.get(2)? as usize];
        if tier.ids_b.len() != 4 || shared.is_some_and(|previous| previous != pair) {
            return None;
        }
        shared = Some(pair);
    }
    shared
}

impl Projection {
    pub(super) fn occupants(&self, index: usize) -> Option<&Residents> {
        if self.objects.get(index)?.residents {
            self.residents.as_ref()
        } else {
            self.families.get(&index)
        }
    }

    pub(in crate::loading) fn sync_births(&self, hud: &intro::hud::Habitat, now: u64) {
        for (&index, family) in &self.families {
            self.advance_adult(index, family, now);
        }
        for r in self.residents.iter().chain(self.families.values()) {
            let count = hud.visible_babies(&r.species);
            for start in r.babies.iter().take(count) {
                if start.get().is_none() {
                    start.set(Some(now));
                }
            }
            let egg = hud.village_egg(&r.species);
            if r.egg.get().map(|e| (e.slot, e.state)) != egg {
                r.egg.set(egg.map(|(slot, state)| Egg {
                    slot,
                    state,
                    start: now,
                }));
            }
            r.birth.set(hud.birth_playing(&r.species));
        }
        if let Some(species) = hud.take_birth_camera() {
            if let Some(index) = (0..self.objects.len())
                .find(|&i| self.occupants(i).is_some_and(|r| r.species == species))
            {
                self.frame_birth(index, now);
            }
        }
    }

    // 00709fec : comme pour le petit, le premier seuil lance la caméra,
    // le second démarre l'occupant et son effet pour un seul passage.
    fn advance_adult(&self, index: usize, r: &Residents, now: u64) -> Option<()> {
        use reborn_core::tutorial::PlacementClock;
        let mut a = r.adult.get()?;
        let elapsed = now.checked_sub(a.last)?;
        if a.clock == PlacementClock::Playing {
            let fx = &self.sheets.get(&0)?.header;
            let duration = Timeline::new(
                *fx.anims.get(a.effect)?,
                &fx.aframes,
                fx.frames.len(),
                DEFAULT_TICK_MS,
            )?
            .cycle_ms();
            if elapsed >= duration {
                r.adult.set(None);
            }
            return Some(());
        }
        let next = a.clock.advance(u32::try_from(elapsed).ok()?);
        if matches!(
            (a.clock, next),
            (
                PlacementClock::BeforeCamera(_),
                PlacementClock::BeforeEffect(_)
            )
        ) {
            self.frame_birth(index, now);
        }
        if next == PlacementClock::Playing {
            if a.effect == 2 {
                r.first_start.set(Some(now));
            }
            r.arrival.set(Some((a.effect, now)));
        }
        a.clock = next;
        a.last = now;
        r.adult.set(Some(a));
        Some(())
    }

    #[cfg(test)]
    pub(in crate::loading) fn playing_adult(&self, name: &str) -> Option<usize> {
        let r = self.families.values().find(|r| r.species == name)?;
        let a = r.adult.get()?;
        (a.clock == reborn_core::tutorial::PlacementClock::Playing).then_some(a.effect)
    }

    // 0070a4c0, 008697e0 et 00869948. Viser l'objet actuel même après déplacement.
    fn frame_birth(&self, index: usize, now: u64) -> Option<()> {
        let obj = self.objects.get(index)?;
        let (elapsed, zoom, _) = self.passage.sample(now)?;
        let height = self.habitat_height(obj, elapsed)?;
        let mut pan = self.pan.get()?;
        self.focus_world.set(None);
        self.focus_glide.set(false);
        pan.sample(
            now,
            Some((vec2(obj.world[0], obj.world[1] - height * 0.5), 50.)),
        );
        self.pan.set(Some(pan));
        if (zoom - 2.2).abs() >= 0.4 {
            self.passage.birth_zoom.set(Some((now, zoom)));
        }
        Some(())
    }

    // 0070dbb8 : le même AFrame sert au dessin et au test de la pastille.
    pub(super) fn egg_badge(
        &self,
        index: usize,
        pivot: [f32; 2],
        zoom: f32,
    ) -> Option<(usize, [f32; 2])> {
        let egg = self.occupants(index)?.egg.get()?;
        let animation = match egg.state {
            3 => self.egg_badges?[0],
            4 => self.egg_badges?[1],
            _ => return None,
        };
        let h = &self.sheets.get(&quest::SHEET_KEY)?.header;
        let step = h
            .aframes
            .get(usize::from(h.anims.get(animation)?.first_aframe))?;
        let offset = [f32::from(step.x), f32::from(step.y)];
        Some((
            reborn_formats::bsprite::aframe_index(step),
            // Même terme de hauteur que la pastille de production, correction
            // `BADGE_DROP` comprise (movement.rs) : les deux sortes de pastille
            // restent alignées.
            badge_point(pivot, offset, super::movement::badge_label_height(zoom)),
        ))
    }

    // 0070dbb8 : nid de la pastille d'œuf de l'objet (états 3 et 4 seulement,
    // les seuls où `egg_badge` la dessine).
    pub(super) fn egg_slot(&self, index: usize) -> Option<usize> {
        let egg = self.occupants(index)?.egg.get()?;
        matches!(egg.state, 3 | 4).then_some(egg.slot)
    }

    pub(in crate::loading) fn egg_hit(&self, p: Vec2, width: i32, now: u64) -> Option<usize> {
        let center = self.pan.get()?.center.to_array();
        let zoom = self.passage.sample(now)?.1;
        let anchor = [width as f32 / 2., REFERENCE_HEIGHT / 2.];
        self.objects.iter().enumerate().rev().find_map(|(i, obj)| {
            let egg = self.occupants(i)?.egg.get()?;
            let (frame, point) =
                self.egg_badge(i, screen(obj.world, center, zoom, anchor), zoom)?;
            let bounds = self
                .sheets
                .get(&quest::SHEET_KEY)?
                .header
                .frames
                .get(frame)?
                .bounds?;
            quest::inside(marker_rect(point, bounds), p.x, p.y).then_some(egg.slot)
        })
    }

    pub(super) fn draw_egg<'a>(
        &'a self,
        items: &mut Vec<Item<'a>>,
        egg: Egg,
        origin: [f32; 2],
        scale: f32,
        mirror: u8,
        now: u64,
    ) -> Option<()> {
        let sheet = self.sheets.get(&8)?;
        let h = &sheet.header;
        let age = now.saturating_sub(egg.start);
        let duration = |i: usize| {
            Some(
                Timeline::new(
                    *h.anims.get(i)?,
                    &h.aframes,
                    h.frames.len(),
                    DEFAULT_TICK_MS,
                )?
                .cycle_ms(),
            )
        };
        let mut paint = |index, elapsed_ms, plays| {
            let mut item = Item::new(
                Content::Animation {
                    atlas: Atlas { id: 8, header: h },
                    index,
                    elapsed_ms,
                    tick_ms: DEFAULT_TICK_MS,
                    plays,
                },
                origin,
            );
            item.scale = [scale * sheet.factor; 2];
            item.flags = reborn_core::anim::transform_flags(mirror * 2)?;
            items.push(item);
            Some(())
        };
        // 0070b50c, 0070ade8, 0070c490, 00709fec.
        let anim = if egg.state == 2 { 12 } else { 13 };
        let end = duration(anim)?;
        // +368 est rechargé à la fin du mouvement (00709fec).
        let age = age % (end + self.egg_pause?);
        if age < end {
            paint(anim, age, 1)?;
        } else {
            paint(11, age - end, 1)?;
        }
        if egg.state == 2 && age < duration(14)? {
            paint(14, age, 1)?;
        }
        Some(())
    }
}

#[cfg(test)]
impl Projection {
    // Test : centre du corps de l'habitat, sous la pastille.
    pub(in crate::loading) fn habitat_body_for_test(&self, width: i32, now: u64) -> Option<Vec2> {
        let index = self.objects.iter().position(|o| o.residents)?;
        let obj = self.objects[index];
        let zoom = self.passage.sample(now)?.1;
        let pivot = screen(
            obj.world,
            self.pan.get()?.center.to_array(),
            zoom,
            [width as f32 / 2., REFERENCE_HEIGHT / 2.],
        );
        let sheet = self.sheets.get(&obj.sheet)?;
        let b = Projection::first_rect(sheet, obj.animation)?;
        let r = element_rect(pivot, *b, zoom * obj.scale * sheet.factor);
        Some(vec2(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5))
    }

    pub(in crate::loading) fn egg_center_for_test(&self, width: i32, now: u64) -> Option<Vec2> {
        let index = self.objects.iter().position(|o| o.residents)?;
        let zoom = self.passage.sample(now)?.1;
        let pivot = screen(
            self.objects[index].world,
            self.pan.get()?.center.to_array(),
            zoom,
            [width as f32 / 2., REFERENCE_HEIGHT / 2.],
        );
        let (frame, point) = self.egg_badge(index, pivot, zoom)?;
        let [x, y, w, h] = marker_rect(
            point,
            self.sheets[&quest::SHEET_KEY].header.frames[frame].bounds?,
        );
        Some(vec2(x + w / 2., y + h / 2.))
    }
}
