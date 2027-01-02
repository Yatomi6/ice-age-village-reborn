//! Déplacement sur la grille du village. Voir research/254.
use super::*;
use reborn_core::village::{building_key, Grid, Mask, Rect};
use reborn_formats::tables::ElementDef;

#[derive(Clone, Copy)]
pub(super) struct Site {
    footprint: Footprint,
    priority: i32,
    model_index: usize,
    kind: u16,
    subtype: u16,
    bonus: i32,
    pub(super) rotated: bool,
    alternate: Option<usize>,
}

impl Site {
    /// Rang du modèle dans la table `21_001` (outil de capture).
    pub(super) fn model_index(&self) -> usize {
        self.model_index
    }

    pub(super) fn new(model_index: usize, m: &ElementDef, x: i32, y: i32) -> Option<Self> {
        let priority = match m.type_ {
            0 => HABITAT_PRIORITY,
            1 | 2 | 3 => map_priority(m.type_, m.subtype, m.v144, &m.name)?,
            _ => return None,
        };
        Some(Self {
            footprint: Footprint {
                rect: Rect {
                    x,
                    y,
                    width: m.height.into(),
                    height: m.width.into(),
                },
                mask: walkers::mask(m)?,
            },
            priority,
            model_index,
            kind: m.type_,
            subtype: m.subtype,
            bonus: m.ints[7] as i32,
            rotated: false,
            alternate: (matches!(m.type_, 1 | 2) && m.v134 as i16 >= 0).then_some(m.v134 as usize),
        })
    }

    // 00714460–007146b4 : dans l'ordre des quatre appels à 0078bccc.
    pub(super) fn arrows(self) -> [(usize, [f32; 2]); 4] {
        let r = self.footprint.rect;
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.width as f32, r.height as f32);
        [
            (102, [x + w * 0.5, y]),
            (104, [x + w, y + h * 0.5]),
            (103, [x + w * 0.5, y + h]),
            (101, [x, y + h * 0.5]),
        ]
    }

    pub(super) fn corners(self) -> [[i32; 2]; 4] {
        let r = self.footprint.rect;
        let (x, y) = (r.x, r.y);
        let (u, v) = (x + r.width as i32, y + r.height as i32);
        [[x, y], [u, y], [u, v], [x, v]]
    }

    fn road(self) -> bool {
        (self.kind, self.subtype) == (2, 2)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Edit {
    Idle,
    Selected(usize),
    Moving {
        index: usize,
        original: Option<Placement>,
    },
}

// 00497444. Le point et la taille sont exprimés dans le même repère que le HUD.
fn cell_at(center: Vec2, offset: Vec2, zoom: f32) -> Option<[i32; 2]> {
    GRID.cell((center + offset / zoom).to_array().map(|v| v as i32))
}

// Le panoramique change le centre, la pose change le point monde de l’objet.
fn drag_target(base: Vec2, start: Vec2, p: Vec2, zoom: f32, placing: bool) -> Vec2 {
    let shift = (p - start) / zoom;
    if placing {
        base + shift
    } else {
        base - shift
    }
}

fn origin(rect: Rect) -> [f32; 2] {
    GRID.project([rect.x as f32, rect.y as f32])
        .map(|v| v as f32)
}

impl Placement {
    // 0073c1ec et 0073d0ec : origine conservée, dimensions échangées.
    fn turned(mut self, grid: &Grid) -> Option<Self> {
        let site = self.site.as_mut()?;
        if site.road() {
            return None;
        }
        let mut r = site.footprint.rect;
        std::mem::swap(&mut r.width, &mut r.height);
        if !grid.can_place(r, site.footprint.mask) {
            return None;
        }
        site.rotated = !site.rotated;
        if let Some(alternate) = site.alternate.as_mut() {
            std::mem::swap(alternate, &mut self.animation);
        }
        self.at(r)
    }

    pub(super) fn mirrored(&self) -> bool {
        self.site
            .is_some_and(|s| s.rotated && s.alternate.is_none())
    }

    fn preview(self, grid: &Grid, [x, y]: [i32; 2], market: bool) -> Option<Self> {
        let f = self.site?.footprint;
        let requested = Rect { x, y, ..f.rect };
        let mask = Mask::Object(f.mask);
        let r = if market {
            let (x, y) = grid.market_anchor(requested, mask)?;
            Rect { x, y, ..requested }
        } else {
            grid.placement_anchor(requested, mask)?
        };
        if !grid.can_place(r, f.mask) {
            return None;
        }
        self.at(r)
    }

    fn at(mut self, r: Rect) -> Option<Self> {
        let site = self.site.as_mut()?;
        site.footprint.rect = r;
        self.world = pose_world(
            r.x,
            r.y,
            r.height.try_into().ok()?,
            r.width.try_into().ok()?,
        )?;
        self.key = building_key(
            site.priority,
            (r.x as i16, r.y as i16),
            (r.width as f32 * 0.5, r.height as f32 * 0.5),
            GRID.half.into(),
        );
        Some(self)
    }
}

/// `004de6e0` → `0069dd68(inventaire, nom, n)` : la quantité rendue à
/// l'inventaire est le nombre d'occupants `+0xec` de l'habitat (`type 0`),
/// une seule entrée pour un décor ou une attraction. Le cas `type 3`,
/// sous-type 9 (`0x90000`) suit la même quantité de 1, par sa propre branche.
fn put_away_count(model: &ElementDef, members: i32) -> i32 {
    if model.type_ == 0 {
        members
    } else {
        1
    }
}

/// Cases des routes posées (type 2, sous-type 2).
fn road_cells_of(objects: &[Placement]) -> std::collections::BTreeSet<(i32, i32)> {
    objects
        .iter()
        .filter_map(|o| {
            let s = o.site?;
            let r = s.footprint.rect;
            s.road().then_some((r.x, r.y))
        })
        .collect()
}

/// `004dee10` : raccords des routes, relus pour chaque route de la liste.
fn relink_roads(objects: &mut [Placement]) {
    let roads = road_cells_of(objects);
    for item in objects.iter_mut() {
        if let Some(s) = item.site.filter(|s| s.road()) {
            let r = s.footprint.rect;
            item.animation = road_animation(&roads, r.x, r.y);
        }
    }
}

/// Effet du bouton « Enlever » sur la liste du village : nom et quantité
/// rendus à l'inventaire, et si l'objet retiré était l'habitat.
struct PutAway {
    name: String,
    count: i32,
    residents: bool,
}

/// `004de6e0` : libère l'empreinte (`0073cff8` → `0065cf68`), retire l'objet de
/// la liste, ajoute une entrée à l'inventaire (`0069dd68`) et relance les
/// raccords de route (`004dee10`).
fn put_away_object(
    objects: &mut Vec<Placement>,
    starts: &mut Vec<Option<u64>>,
    herd: &mut walkers::Herd,
    inventory: &mut std::collections::BTreeMap<String, i32>,
    models: &[ElementDef],
    index: usize,
    members: i32,
) -> Option<PutAway> {
    let obj = *objects.get(index)?;
    let site = obj.site?;
    let model = models.get(site.model_index)?;
    let count = put_away_count(model, members);
    let f = site.footprint;
    herd.release(f.rect, f.mask);
    *inventory.entry(model.name.clone()).or_insert(0) += count;
    objects.remove(index);
    starts.remove(index);
    relink_roads(objects);
    Some(PutAway {
        name: model.name.clone(),
        count,
        residents: obj.residents,
    })
}

// État 2 de 0070f1f4. Un décor sans durée ne produit jamais.
fn remaining(duration: i64, start: Option<u64>, now: u64) -> Option<i64> {
    let start = start?;
    (duration > 0)
        .then(|| reborn_core::breeding::production_remaining_ms(duration, start as i64, now as i64))
}

/// Catégorie d'un objet pour le diviseur de durée du panneau de debug.
/// `type_` (`21_001`) : 0 = habitat, 1 = attraction, 2 et 3 = décors.
fn production_kind(obj: &Placement) -> crate::debug_menu::Kind {
    match obj.site {
        Some(site) if site.kind == 0 => crate::debug_menu::Kind::Animal,
        Some(site) if site.kind == 1 => crate::debug_menu::Kind::Attraction,
        _ => crate::debug_menu::Kind::Decoration,
    }
}

/// Aura d'une décoration : empreinte au sol (`width` × `height`) élargie de
/// `DECO_AURA_MARGIN_TILES` de chaque côté (`00499c54`, `00714a00`,
/// `00714b4c`). L'étendue x est `modèle+0x13c` (= `model.height`, notre
/// `rect.width`) et l'étendue y `modèle+0x13a` (= `model.width`, notre
/// `rect.height`), voir `Site::new` et `pose_world`.
fn deco_aura(rect: Rect, bonus: i32) -> reborn_formats::shop::DecorationAura {
    use reborn_formats::shop::{DecorationAura, DECO_AURA_MARGIN_TILES};
    DecorationAura::from_decoration(
        rect.x,
        rect.y,
        rect.width as i32,
        rect.height as i32,
        bonus,
        DECO_AURA_MARGIN_TILES,
    )
}

/// Auras de toutes les décorations à bonus non nul (`00499c54`).
fn deco_auras(sites: &[Site]) -> Vec<reborn_formats::shop::DecorationAura> {
    sites
        .iter()
        .filter_map(|site| {
            (site.kind == 2 && site.bonus != 0).then(|| deco_aura(site.footprint.rect, site.bonus))
        })
        .collect()
}

/// Bonus cumulé d'une cible (`00499c54`, profil client sans majoration VIP).
fn deco_bonus_for(r: Rect, auras: &[reborn_formats::shop::DecorationAura]) -> i32 {
    use reborn_formats::shop::compute_deco_bonus_pct;
    compute_deco_bonus_pct(r.x, r.y, r.width as i32, r.height as i32, auras, 0)
}

/// Bâtiments couverts par l'aura de la décoration en cours de déplacement et
/// bonus cumulé qu'ils auront à la position proposée (`00714b4c`). `moving`
/// est le rang de l'aperçu dans `sites`; les autres décorations ne reçoivent
/// pas de bonus (`receives_deco_bonus`).
fn zone_bonus_targets(moving: usize, sites: &[Option<Site>]) -> Vec<(usize, i32)> {
    use reborn_formats::shop::receives_deco_bonus;
    let Some(site) = sites.get(moving).copied().flatten() else {
        return Vec::new();
    };
    if site.kind != 2 || site.bonus == 0 {
        return Vec::new();
    }
    let aura = deco_aura(site.footprint.rect, site.bonus);
    let all: Vec<Site> = sites.iter().filter_map(|site| *site).collect();
    let auras = deco_auras(&all);
    sites
        .iter()
        .enumerate()
        .filter_map(|(index, other)| {
            let other = (*other)?;
            if index == moving || !receives_deco_bonus(other.kind, other.subtype) {
                return None;
            }
            let r = other.footprint.rect;
            aura.intersects(r.x, r.y, r.width as i32, r.height as i32)
                .then(|| (index, deco_bonus_for(r, &auras)))
        })
        .collect()
}

/// `.LANG` `MessageBuilding_Bonus` (`Bonus:\n+%i%%` en anglais,
/// `Bonus :\n+ %i %%` en français) : `%i` reçoit le bonus cumulé, `%%` un `%`.
pub(super) fn deco_bonus_text(template: &str, total: i32) -> String {
    template
        .replace("%i", &total.to_string())
        .replace("%%", "%")
}

impl Projection {
    // 00499c54, profil sans majoration VIP. Les positions changent pendant la partie.
    pub(super) fn current_bonus(&self) -> i32 {
        self.habitat.as_ref().map_or(0, |h| self.bonus_for(h.rect))
    }

    fn bonus_for(&self, r: Rect) -> i32 {
        let sites: Vec<Site> = self.objects.iter().filter_map(|obj| obj.site).collect();
        deco_bonus_for(r, &deco_auras(&sites))
    }

    /// Aura de la décoration en cours de déplacement (`00714a00`). `None`
    /// pour un habitat, une attraction ou une décoration sans bonus.
    pub(super) fn moving_deco_aura(&self) -> Option<reborn_formats::shop::DecorationAura> {
        let site = self.moving_object()?.site?;
        (site.kind == 2 && site.bonus != 0).then(|| deco_aura(site.footprint.rect, site.bonus))
    }

    /// `00714b4c` : paires (rang du bâtiment, bonus cumulé) des bâtiments
    /// couverts par l'aura de la décoration déplacée. Vide hors déplacement
    /// d'une décoration à bonus.
    pub(super) fn deco_zone_bonuses(&self) -> Vec<(usize, i32)> {
        let Edit::Moving { index, .. } = self.edit else {
            return Vec::new();
        };
        let sites: Vec<Option<Site>> = self.objects.iter().map(|obj| obj.site).collect();
        zone_bonus_targets(index, &sites)
    }

    /// `+0xb8` de l'aperçu (`0071538c`) : la case courante est libre pour
    /// l'empreinte. La zone d'influence n'est peinte que dans ce cas
    /// (`00714a00`), contrairement aux bulles (`00714b4c`).
    pub(super) fn moving_deco_valid(&self) -> bool {
        let Some(obj) = self.moving_object() else {
            return false;
        };
        let Some(site) = obj.site else {
            return false;
        };
        self.walkers
            .borrow()
            .grid()
            .is_some_and(|grid| grid.can_place(site.footprint.rect, site.footprint.mask))
    }

    pub(in crate::loading) fn animal_names(&self) -> impl Iterator<Item = &str> {
        self.objects.iter().enumerate().filter_map(|(i, obj)| {
            if let Some(residents) = self.occupants(i) {
                return Some(residents.species.as_str());
            }
            // Une planche manquante ne rend pas le terrain à nouveau achetable.
            let site = obj.site?;
            (site.kind == 0).then(|| self.models[site.model_index].name.as_str())
        })
    }

    pub(in crate::loading) fn join_market_pair(&self, name: &str, now: u64) -> bool {
        let Some(family) = (0..self.objects.len())
            .filter_map(|i| self.occupants(i))
            .find(|r| r.species == name)
        else {
            return false;
        };
        family.adult.set(Some(AdultArrival::new(7, now)));
        true
    }

    pub(in crate::loading) fn join_selected_pair(&self, now: u64) {
        if let Edit::Selected(index) = self.edit {
            if let Some(r) = self.families.get(&index) {
                r.adult.set(Some(AdultArrival::new(7, now)));
            }
        }
    }

    pub(in crate::loading) fn restore_family(&self, index: usize, members: i32, now: u64) {
        if let Some(family) = self.families.get(&index) {
            family.adult.set(None);
            family
                .arrival
                .set(Some((if members >= 2 { 7 } else { 1 }, now)));
        }
    }

    pub(in crate::loading) fn selected_habitat(&self) -> Option<bool> {
        match self.edit {
            Edit::Selected(i) => Some(self.objects[i].site?.kind == 0),
            _ => None,
        }
    }

    /// Attraction de mini-jeu `spe_kungfuscrat` sélectionnée (type 3,
    /// sous-type 1) : fiche P6 à bouton vert `Play game!`.
    pub(in crate::loading) fn selected_kung_fu(&self) -> bool {
        let Edit::Selected(i) = self.edit else {
            return false;
        };
        let Some(site) = self.objects.get(i).and_then(|o| o.site) else {
            return false;
        };
        site.kind == 3
            && site.subtype == 1
            && self
                .models
                .get(site.model_index)
                .is_some_and(|m| m.name == reborn_core::kung_fu::KUNG_FU_BUILDING)
    }

    /// Production de l'attraction de mini-jeu sélectionnée : temps restant et
    /// jetons (`ints[4]`, un jeton par récolte).
    pub(in crate::loading) fn kung_fu_production(&self, now: u64) -> Option<(i64, i64)> {
        let Edit::Selected(i) = self.edit else {
            return None;
        };
        let site = self.objects.get(i)?.site?;
        let model = self.models.get(site.model_index)?;
        if model.name != reborn_core::kung_fu::KUNG_FU_BUILDING {
            return None;
        }
        Some((
            self.production_remaining(i, now)?,
            i64::from(reborn_core::kung_fu::harvest_tokens(&model.ints)),
        ))
    }

    // 0056ecf0 et 0056ee2c, fiches 9 et 10 de P7. Même origine que la pastille.
    pub(in crate::loading) fn attraction_production(&self, now: u64) -> Option<(i64, i64)> {
        let Edit::Selected(i) = self.edit else {
            return None;
        };
        let site = self.objects.get(i)?.site?;
        if site.kind != 1 {
            return None;
        }
        let remaining = self.production_remaining(i, now)?;
        let base = i64::from(self.models.get(site.model_index)?.ints[4]);
        let bonus = i64::from(self.bonus_for(site.footprint.rect));
        Some((remaining, reborn_core::breeding::habitat_yield(base, bonus)))
    }

    pub(in crate::loading) fn selected_label(&self) -> Option<&str> {
        let Edit::Selected(i) = self.edit else {
            return None;
        };
        Some(&self.models.get(self.objects[i].site?.model_index)?.loc_key)
    }

    /// Modèle `21_001` de l'élément sélectionné : la fiche P7 en tire son nom
    /// localisé (`loc_key`) et, pour une décoration (`type 2`), son bonus
    /// (`ints[7]`, `+0x104`, `005f28ec`). research/265.
    pub(in crate::loading) fn selected_element(&self) -> Option<&ElementDef> {
        let Edit::Selected(i) = self.edit else {
            return None;
        };
        self.models.get(self.objects.get(i)?.site?.model_index)
    }

    /// Famille présente dans le village (habitat du tutoriel ou acheté).
    #[cfg(test)]
    pub(in crate::loading) fn has_family(&self) -> bool {
        self.residents
            .as_ref()
            .is_some_and(|r| r.arrival.get().is_some())
            || !self.families.is_empty()
    }
    pub(in crate::loading) fn moving_road(&self) -> bool {
        self.moving_object()
            .and_then(|o| o.site)
            .is_some_and(Site::road)
    }

    pub(super) fn moving_object(&self) -> Option<&Placement> {
        match self.edit {
            Edit::Moving { index, .. } => self.objects.get(index),
            _ => None,
        }
    }

    pub(in crate::loading) fn moving(&self) -> bool {
        self.moving_object().is_some()
    }

    pub(in crate::loading) fn habitat_start(&self) -> Option<u64> {
        if let Edit::Selected(i) = self.edit {
            if !self.objects[i].residents {
                return self.production_starts[i];
            }
        }
        let i = self.objects.iter().position(|o| o.residents)?;
        self.production_starts[i].or_else(p6_clock::placement_start)
    }

    pub(super) fn production_remaining(&self, i: usize, now: u64) -> Option<i64> {
        let obj = self.objects.get(i)?;
        let start = if obj.residents {
            self.production_starts[i].or_else(p6_clock::placement_start)
        } else {
            self.production_starts[i]
        };
        // Diviseur de session du panneau de debug, relu à chaque calcul.
        remaining(
            crate::debug_menu::production_ms(production_kind(obj), obj.production_ms),
            start,
            now,
        )
    }

    pub(super) fn production_badge(
        &self,
        index: usize,
        remaining: Option<i64>,
        pivot: [f32; 2],
        zoom: f32,
    ) -> Option<(usize, [f32; 2])> {
        if let Some(badge) = self.egg_badge(index, pivot, zoom) {
            return Some(badge);
        }
        let (frame, offset) = badge_pose(
            &self.sheets.get(&quest::SHEET_KEY)?.header,
            remaining?,
            self.objects.get(index)?.feeding,
        )?;
        Some((
            frame,
            badge_point(pivot, offset, self.badge_label_height(index, zoom)?),
        ))
    }

    pub(in crate::loading) fn draw_drops(
        &self,
        hud: &intro::hud::Habitat,
        size: [u32; 2],
        elapsed: u64,
    ) {
        if let (Some(pan), Some(zoom)) = (self.pan.get(), self.passage.last_zoom.get()) {
            let w = (size[0] as f32 * REFERENCE_HEIGHT / size[1] as f32) as i32;
            hud.draw_drops(
                elapsed,
                pan.center,
                zoom,
                w,
                vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT),
            )
        }
    }

    pub(in crate::loading) fn pick(
        &mut self,
        p: Vec2,
        width: i32,
        now: u64,
        hud: &mut intro::hud::Habitat,
        elapsed: u64,
    ) -> Option<()> {
        let stamp = p6_clock::now_ms();
        let anchor = [width as f32 / 2., REFERENCE_HEIGHT / 2.];
        let center = self.pan.get()?.center.to_array();
        let zoom = self.passage.sample(now)?.1;
        let grid = self.walkers.borrow().grid()?;
        let mut picked = None;
        for (i, obj) in self.objects.iter().enumerate() {
            let Some(site) = obj.site else { continue };
            let r = site.footprint.rect;
            if grid.blocked(
                r,
                Mask::Override(0x400),
                reborn_core::village::Bounds::Strict,
            ) {
                continue;
            }
            let polygon = site.corners().map(|cell| {
                screen(
                    GRID.project(cell.map(|c| c as f32)).map(|c| c as f32),
                    center,
                    zoom,
                    anchor,
                )
            });
            let pivot = screen(obj.world, center, zoom, anchor);
            let remaining = self.production_remaining(i, stamp);
            let ready = remaining == Some(0);
            let badge = self.production_badge(i, remaining, pivot, zoom);
            let on_badge = badge.is_some_and(|(frame, point)| {
                self.sheets[&quest::SHEET_KEY]
                    .header
                    .frames
                    .get(frame)
                    .and_then(|f| f.bounds)
                    .is_some_and(|b| quest::inside(marker_rect(point, b), p.x, p.y))
            });
            // La pastille d'œuf (nid prêt ou expiré) vaut la même priorité que
            // la production prête : le corps de l'habitat reste cliquable.
            let egg = self.egg_slot(i).is_some();
            let special = site.kind == 3
                && site.subtype == 1
                && self
                    .models
                    .get(site.model_index)
                    .is_some_and(|m| m.name == reborn_core::kung_fu::KUNG_FU_BUILDING);
            let body = (ready || egg || special)
                && self.sheets.get(&obj.sheet).is_some_and(|sheet| {
                    Self::first_rect(sheet, obj.animation).is_some_and(|b| {
                        quest::inside(
                            element_rect(pivot, *b, zoom * obj.scale * sheet.factor),
                            p.x,
                            p.y,
                        )
                    })
                });
            let key = (on_badge, obj.key);
            if (on_badge || body || intro::hud::guide6_target_hit(polygon, p))
                && picked.is_none_or(|(old, _, _)| key >= old)
            {
                picked = Some((key, i, ready));
            }
        }
        // La pastille reste cliquable même si une pièce passe devant.
        if !matches!(picked, Some(((true, _), _, _)))
            && hud.pickup(p, center.into(), zoom, anchor.into(), elapsed)
        {
            return Some(());
        }
        let (_, index, ready) = picked?;
        let item = self.objects[index];
        // 0070dbb8 : la pastille d'œuf prime sur l'ouverture de la fiche, comme
        // la production prête (00710a04, research 256).
        if let Some(slot) = self.egg_slot(index) {
            hud.press_egg(slot, elapsed);
            return Some(());
        }
        if ready {
            let site = item.site?;
            let model = self.models.get(site.model_index)?;
            let bonus = if reborn_formats::shop::receives_deco_bonus(site.kind, site.subtype) {
                self.bonus_for(site.footprint.rect)
            } else {
                0
            };
            // 0073dc98 : centre de l'empreinte, y compris après rotation.
            let r = site.footprint.rect;
            let world = GRID.project([
                r.x as f32 + r.width as f32 * 0.5,
                r.y as f32 + r.height as f32 * 0.5,
            ]);
            use intro::hud::Production;
            let action = if item.feeding {
                Production::Feed
            } else if site.kind == 0 {
                Production::Collect
            } else {
                Production::Attraction
            };
            hud.harvest(
                model,
                bonus,
                action,
                elapsed,
                vec2(world[0] as f32, world[1] as f32),
                item.scale,
            )?;
            // 0070e2e0 puis 0070df88 → 0070e500.
            self.objects[index].feeding = matches!(action, Production::Collect);
            if !self.objects[index].feeding {
                self.production_starts[index] = Some(stamp);
            }
            return Some(());
        }
        // Sans rectangle de sprite, 006f0d04 ne peut pas positionner la barre.
        Self::first_rect(self.sheets.get(&item.sheet)?, item.animation)?;
        self.edit = Edit::Selected(index);
        Some(())
    }

    pub(in crate::loading) fn select_action(&mut self, take: bool) -> Option<()> {
        let Edit::Selected(index) = self.edit else {
            return None;
        };
        self.edit = Edit::Idle;
        if take {
            let original = self.objects[index];
            let f = original.site?.footprint;
            self.walkers.get_mut().release(f.rect, f.mask);
            self.edit = Edit::Moving {
                index,
                original: Some(original),
            };
            self.pan.set(Some(Pan::new(origin(f.rect).into())));
        }
        Some(())
    }

    /// `004de6e0` : bouton « Enlever » de P7/2 (`19_007`) et P6/4 (`19_006`).
    ///
    /// 1. `0073cff8` → `0065cf68` libère l'empreinte dans la grille ;
    /// 2. `0069dd68(inventaire, nom, n)` ajoute le modèle à l'inventaire :
    ///    `n` vaut le nombre d'occupants `+0xec` pour un habitat (type 0) et 1
    ///    pour un décor ou une attraction ;
    /// 3. l'objet est retiré de la liste et la sélection remise à zéro
    ///    (`UI+0x710`). Le binaire remet aussi à zéro le bonus `+0x27c` de
    ///    chaque objet puis relance `00499c54` : ici le bonus est recalculé à
    ///    la demande par `bonus_for`, donc sans état à rafraîchir ;
    /// 4. `004dee10` recalcule les raccords des routes restantes.
    ///
    /// Non reproduit : le garde `IceAgePlayerVO +0x2b0` (octet négatif exigé)
    /// et les filtres `006f7e3c` du tutoriel, voir UNKNOWNS PRO-ENLEVER.
    pub(in crate::loading) fn put_away(&mut self) -> Option<()> {
        let Edit::Selected(index) = self.edit else {
            return None;
        };
        self.edit = Edit::Idle;
        let members = self
            .families
            .get(&index)
            .or(self.residents.as_ref())
            .map_or(1, |r| {
                if matches!(r.arrival.get(), Some((7, _)))
                    || r.adult.get().is_some_and(|a| a.effect == 7)
                {
                    2 + r.babies.iter().filter(|b| b.get().is_some()).count() as i32
                } else {
                    1
                }
            });
        let done = put_away_object(
            &mut self.objects,
            &mut self.production_starts,
            self.walkers.get_mut(),
            &mut self.inventory,
            &self.models,
            index,
            members,
        )?;
        if index < self.initial_count {
            self.initial_count -= 1;
        }
        // objects.remove décale aussi les indices des familles suivantes.
        self.families = std::mem::take(&mut self.families)
            .into_iter()
            .filter(|(i, _)| *i != index)
            .map(|(i, family)| (if i > index { i - 1 } else { i }, family))
            .collect();
        if done.residents {
            // `00714304` disparaît avec l'habitat, `self.residents` garde la
            // configuration de ses occupants : `498d84` la restitue quand
            // l'habitat ressort de l'inventaire (`00494a90` compte `+0xec`
            // entrées de plus, une par occupant).
            self.habitat = None;
            self.candidate = None;
            self.occupied.set(false);
        }
        eprintln!(
            "Enlever {} ×{} : grille libérée, village {} placements, inventaire {} entrées.",
            done.name,
            done.count,
            self.objects.len(),
            self.inventory.len()
        );
        Some(())
    }

    /// Une unité de l'objet quitte l'inventaire quand sa pose est validée
    /// (`498d84` : la carte passe en pose et l'objet est planté). Pour un
    /// habitat, la quantité rendue par `004de6e0` est le nombre d'occupants
    /// (`+0xec`) : la famille revient avec lui, effet 7 pour deux membres et
    /// 1 pour un seul (`0070a524`, research/82 et 85).
    pub(in crate::loading) fn take_inventory(&mut self, name: &str, now: u64) -> Option<i32> {
        let members = *self.inventory.get(name)?;
        let habitat = self.models.iter().any(|m| m.name == name && m.type_ == 0);
        let left = if habitat {
            // La quantité d'un habitat est son nombre d'occupants : toute la
            // famille repart avec lui.
            self.inventory.remove(name);
            0
        } else {
            let count = self.inventory.get_mut(name)?;
            *count -= 1;
            let left = *count;
            if left <= 0 {
                self.inventory.remove(name);
            }
            left
        };
        if habitat && self.family().is_some_and(|f| f.species() == name) {
            if let Some(residents) = &self.residents {
                let effect = if members >= 2 { 7 } else { 1 };
                residents.arrival.set(Some((effect, now)));
            }
        }
        eprintln!("Poser {name} depuis l'inventaire : il en reste {left}.");
        Some(left)
    }

    pub(super) fn restore_placements(&mut self, old: &mut Self) {
        for (index, &object) in old.objects.iter().enumerate() {
            if index < old.initial_count && !object.residents {
                continue;
            }
            if let Some(site) = object.site {
                if !object.residents || old.occupied.get() {
                    let f = site.footprint;
                    self.walkers.get_mut().occupy(f.rect, f.mask);
                }
            }
            if let Some(family) = old.families.remove(&index) {
                self.families.insert(self.objects.len(), family);
            }
            self.objects.push(object);
            self.production_starts.push(old.production_starts[index]);
        }
        relink_roads(&mut self.objects);
    }

    fn replace_site(&mut self, index: usize, obj: Placement) -> Option<()> {
        let f = obj.site?.footprint;
        if obj.residents {
            self.habitat = Some(f);
            self.candidate = Some((obj, origin(f.rect)));
        }
        self.objects[index] = obj;
        Some(())
    }

    fn preview_index(&self) -> Option<usize> {
        match self.edit {
            Edit::Moving { index, .. } => Some(index),
            Edit::Idle if !self.occupied.get() => self.objects.iter().position(|o| o.residents),
            _ => None,
        }
    }

    pub(in crate::loading) fn rotate(&mut self) -> Option<()> {
        let index = self.preview_index()?;
        let obj = self.objects[index].turned(&self.walkers.get_mut().grid()?)?;
        let h = &self.sheets.get(&obj.sheet)?.header;
        Timeline::new(
            *h.anims.get(obj.animation)?,
            &h.aframes,
            h.frames.len(),
            DEFAULT_TICK_MS,
        )?;
        Self::first_rect(self.sheets.get(&obj.sheet)?, obj.animation)?;
        self.replace_site(index, obj)
    }

    fn road_cells(&self) -> std::collections::BTreeSet<(i32, i32)> {
        road_cells_of(&self.objects)
    }
    // 004d68c0, 0065d4f0 et 008699d4. Pas d'occupation avant confirmation.
    pub(in crate::loading) fn preview_order(&mut self, cache: &Path, name: &str) -> Option<()> {
        if !matches!(self.edit, Edit::Idle) || self.animal_names().any(|species| species == name) {
            return None;
        }
        let [x, y] = GRID.cell(self.pan.get()?.center.to_array().map(|v| v as i32))?;
        let roads = self.road_cells();
        let mut base = prepare_building(cache, &self.models, &mut self.sheets, &roads, name, x, y)?;
        // Seule la famille initiale utilise le champ residents. Les achats
        // P19 reçoivent leur propre entrée dans families (0070bdd0).
        if self.inventory.contains_key(name) && self.family().is_some_and(|f| f.species() == name) {
            base.residents = true;
        }
        // La case sous le centre de la caméra peut être prise (par exemple par
        // l'objet qu'on vient de poser) : l'aperçu cherche alors la case libre
        // la plus proche au lieu de perdre la commande.
        let mut obj = {
            let grid = self.walkers.get_mut().grid()?;
            let mut found = None;
            'rings: for radius in 0..=16i32 {
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        if dx.abs().max(dy.abs()) != radius {
                            continue;
                        }
                        if let Some(p) = base.preview(&grid, [x + dx, y + dy], true) {
                            found = Some(p);
                            break 'rings;
                        }
                    }
                }
            }
            found?
        };
        let _ = &mut obj;
        self.pan
            .set(Some(Pan::new(origin(obj.site?.footprint.rect).into())));
        self.edit = Edit::Moving {
            index: self.objects.len(),
            original: None,
        };
        self.objects.push(obj);
        self.production_starts.push(None);
        self.drag = None;
        Some(())
    }
    /// 006f1e9c : comparer la pose à l'original avant que finish_move
    /// n'efface l'aperçu. Seule la validation émettra ces événements.
    pub(in crate::loading) fn quest_move(&self) -> Option<(String, bool, bool)> {
        let Edit::Moving {
            index,
            original: Some(old),
        } = self.edit
        else {
            return None;
        };
        let before = old.site?;
        let after = self.objects.get(index)?.site?;
        let a = before.footprint.rect;
        let b = after.footprint.rect;
        Some((
            self.models.get(after.model_index)?.name.clone(),
            before.rotated != after.rotated,
            (a.x, a.y) != (b.x, b.y),
        ))
    }

    /// Rend le rang de l'objet validé (0070bdd0 : la famille de l'habitat
    /// acheté entre ensuite dans la liste).
    pub(in crate::loading) fn finish_move(&mut self, confirm: bool) -> Option<usize> {
        let Edit::Moving { index, original } = self.edit else {
            return None;
        };
        let obj = if confirm {
            self.objects[index]
        } else if let Some(original) = original {
            original
        } else {
            debug_assert_eq!(index + 1, self.objects.len());
            self.objects.pop();
            self.production_starts.pop();
            self.edit = Edit::Idle;
            self.drag = None;
            return Some(index);
        };
        let site = obj.site?;
        let f = site.footprint;
        if confirm && !self.walkers.get_mut().grid()?.can_place(f.rect, f.mask) {
            return None;
        }
        self.replace_site(index, obj)?;
        self.walkers.get_mut().occupy(f.rect, f.mask);
        if original.is_none() && obj.production_ms > 0 {
            self.production_starts[index] = Some(p6_clock::now_ms());
        }
        if site.road() {
            // 006f1e9c → 004dee10, raccords des routes.
            relink_roads(&mut self.objects);
        }
        self.edit = Edit::Idle;
        self.drag = None;
        Some(index)
    }

    fn propose(&mut self, center: Vec2, offset: Vec2, zoom: f32) -> Option<()> {
        let index = self.preview_index()?;
        let item = self.objects[index];
        let cell = cell_at(center, offset, zoom)?;
        let grid = self.walkers.get_mut().grid()?;
        let preview = item.preview(&grid, cell, false)?;
        self.replace_site(index, preview)
    }

    pub(in crate::loading) fn gesture(
        &mut self,
        p: Vec2,
        width: i32,
        now: u64,
        pressed: bool,
        released: bool,
        placing: bool,
    ) -> Option<bool> {
        let center = self.pan.get()?.center;
        let zoom = self.passage.sample(now)?.1;
        if pressed {
            let base = if placing {
                origin(self.objects[self.preview_index()?].site?.footprint.rect).into()
            } else {
                center
            };
            self.drag = Some((p, base));
        }
        let (start, base) = self.drag?;
        if released {
            self.drag = None;
        }
        let delta = p - start;
        // 004ad540/55c : relâchement court, par axe dans le repère logique.
        if delta.abs().max_element() <= 0x22 as f32 {
            if released && placing {
                self.propose(
                    center,
                    p.trunc() - vec2((width >> 1) as f32, REFERENCE_HEIGHT / 2.),
                    zoom,
                );
            }
            return Some(placing);
        }
        let target = drag_target(base, start, p, zoom, placing);
        if placing {
            self.propose(target, Vec2::ZERO, zoom);
        } else {
            self.pan.set(Some(Pan::new(target)));
        }
        Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Élément de `21_001` réduit à son nom et à son type.
    fn modele(name: &str, type_: u16, subtype: u16) -> ElementDef {
        ElementDef {
            name: name.to_owned(),
            type_,
            subtype,
            loc_key: String::new(),
            sprite_id: 0,
            anim: 0,
            v12c: 0,
            v12e: 0,
            v130: 0,
            v132: 0,
            v134: 0,
            v136: 0,
            a0: String::new(),
            ints: [0; 8],
            width: 2,
            height: 2,
            v144: 0,
            v110: 0,
            flags_a: [0; 4],
            b64: 0,
            list_a: Vec::new(),
            flag142: 0,
            list_strings: Vec::new(),
            v108: 0,
            v10c: 0,
            b60: 0,
            holiday: String::new(),
            v138: 0,
            flag143: 0,
            v114: 0,
            v118: 0,
            extra: [0; 2],
            v128: 0,
        }
    }

    fn pose(r: Rect, mask: u32, kind: u16, residents: bool) -> Placement {
        Placement {
            residents,
            ..fixture(r, mask)
        }
        .with_kind(r, mask, kind)
    }

    /// `004de6e0` : l'habitat quitte le village, la grille est libérée et
    /// l'inventaire reçoit une entrée par occupant (`+0xec`).
    #[test]
    fn enlever_libere_la_grille_et_remplit_l_inventaire() {
        let r = Rect {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        };
        let mask = 0x46;
        let mut objects = vec![pose(r, mask, 0, true)];
        let mut starts = vec![Some(0u64)];
        let mut herd = walkers::Herd::with_cells(6, 6, vec![1; 36]);
        herd.occupy(r, mask);
        assert!(!herd.grid().unwrap().can_place(r, mask));
        let mut inventory = std::collections::BTreeMap::new();
        let models = vec![modele("ani_sloth", 0, 0)];
        let done = put_away_object(
            &mut objects,
            &mut starts,
            &mut herd,
            &mut inventory,
            &models,
            0,
            2,
        )
        .unwrap();
        assert_eq!(done.name, "ani_sloth");
        assert_eq!(done.count, 2);
        assert!(done.residents);
        assert!(objects.is_empty());
        assert!(starts.is_empty());
        assert!(herd.grid().unwrap().can_place(r, mask));
        assert_eq!(inventory.get("ani_sloth"), Some(&2));
    }

    /// Un décor rend une seule entrée et laisse les autres objets en place.
    #[test]
    fn enlever_un_decor_rend_une_entree_et_garde_les_autres_objets() {
        let first = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let second = Rect {
            x: 3,
            y: 3,
            width: 1,
            height: 1,
        };
        let mut objects = vec![pose(first, 0x46, 2, false), pose(second, 0x46, 2, false)];
        let mut starts = vec![Some(0u64), Some(0u64)];
        let mut herd = walkers::Herd::with_cells(6, 6, vec![1; 36]);
        let mut inventory = std::collections::BTreeMap::new();
        let models = vec![modele("deco_sign", 2, 0)];
        put_away_object(
            &mut objects,
            &mut starts,
            &mut herd,
            &mut inventory,
            &models,
            0,
            2,
        )
        .unwrap();
        assert_eq!(objects.len(), 1);
        assert_eq!(starts.len(), 1);
        assert_eq!(objects[0].site.unwrap().footprint.rect.x, second.x);
        assert_eq!(inventory.get("deco_sign"), Some(&1));
        // Le même nom revient une seconde fois : les quantités s'additionnent
        // (`0069dd68` : `count += param_3`).
        put_away_object(
            &mut objects,
            &mut starts,
            &mut herd,
            &mut inventory,
            &models,
            0,
            1,
        )
        .unwrap();
        assert!(objects.is_empty());
        assert_eq!(inventory.get("deco_sign"), Some(&2));
    }

    /// La quantité rendue suit le type : occupants de l'habitat pour `type 0`,
    /// une seule entrée pour un décor, une attraction ou la route.
    #[test]
    fn la_quantite_rendue_suit_le_type_de_l_element() {
        assert_eq!(put_away_count(&modele("ani_sloth", 0, 0), 2), 2);
        assert_eq!(put_away_count(&modele("ani_sloth", 0, 0), 1), 1);
        for (type_, subtype) in [(1u16, 0u16), (2, 2), (3, 9)] {
            assert_eq!(put_away_count(&modele("objet", type_, subtype), 4), 1);
        }
    }

    /// `004dee10` : après le retrait d'une route, les raccords de l'autre
    /// route changent.
    #[test]
    fn enlever_une_route_relance_les_raccords() {
        let first = Rect {
            x: 1,
            y: 1,
            width: 1,
            height: 1,
        };
        let second = Rect {
            x: 2,
            y: 1,
            width: 1,
            height: 1,
        };
        let mut objects = vec![pose(first, 0x46, 2, false), pose(second, 0x46, 2, false)];
        let mut starts = vec![Some(0u64), Some(0u64)];
        let mut herd = walkers::Herd::with_cells(6, 6, vec![1; 36]);
        let mut inventory = std::collections::BTreeMap::new();
        let models = vec![modele("route", 2, 2)];
        // Type 2, sous-type 2 : `Site::road` (19_007 et 004dee10).
        for obj in &mut objects {
            if let Some(site) = obj.site.as_mut() {
                site.subtype = 2;
            }
        }
        relink_roads(&mut objects);
        // Voisin de gauche (bit 0) : (1, 1).
        assert_eq!(objects[1].animation, 0b0001);
        put_away_object(
            &mut objects,
            &mut starts,
            &mut herd,
            &mut inventory,
            &models,
            0,
            1,
        )
        .unwrap();
        assert_eq!(objects.len(), 1);
        assert_eq!(objects[0].animation, 0);
    }

    #[test]
    fn harvest_restarts_only_the_clicked_producer() {
        let duration = 300_002; // 21_001, paroi peinte
        let now = duration as u64;
        let mut starts = [Some(0), Some(0)];
        assert_eq!(remaining(duration, starts[0], now - 1), Some(1));
        assert_eq!(remaining(duration, starts[0], now), Some(0));
        starts[0] = Some(now);
        assert_eq!(remaining(duration, starts[0], now), Some(duration));
        assert_eq!(remaining(duration, starts[1], now), Some(0));
        assert_eq!(remaining(duration, starts[0], now * 2), Some(0));
        assert_eq!(remaining(0, starts[1], now), None);
        assert_eq!(remaining(duration, None, now), None);
    }

    #[test]
    fn debug_divisor_reaches_the_production_timer() {
        use crate::debug_menu::{production_ms, Kind};
        let duration = 300_002; // 21_001, paroi peinte
        crate::debug_menu::force(|s| s.animal_div = 10);
        assert_eq!(
            remaining(production_ms(Kind::Animal, duration), Some(0), 0),
            Some(30_000)
        );
        crate::debug_menu::force(|s| s.animal_div = 1);
        assert_eq!(
            remaining(production_ms(Kind::Animal, duration), Some(0), 0),
            Some(duration)
        );
    }

    /// Accélérer l'horloge de jeu (×10) fait vieillir une production dix fois
    /// plus vite : le minuteur tombe à zéro en conséquence.
    #[test]
    fn accelerated_clock_empties_the_production_timer() {
        use crate::debug_menu;
        debug_menu::reset();
        debug_menu::set_speed_at(0, 10);
        let duration = 300_000;
        let start = Some(debug_menu::game_time(0));
        // 20 s réelles valent 200 s de jeu : il reste 100 s.
        assert_eq!(
            remaining(duration, start, debug_menu::game_time(20_000)),
            Some(100_000)
        );
        // 30 s réelles valent 300 s de jeu : le minuteur est à zéro.
        assert_eq!(
            remaining(duration, start, debug_menu::game_time(30_000)),
            Some(0)
        );
        // Gelé, le minuteur ne bouge plus du tout.
        debug_menu::freeze_at(30_000);
        assert_eq!(
            remaining(duration, start, debug_menu::game_time(600_000)),
            Some(0)
        );
        // Au repos (×1, sans gel), 20 s réelles ne retirent que 20 s.
        debug_menu::reset();
        assert_eq!(
            remaining(duration, Some(0), debug_menu::game_time(20_000)),
            Some(280_000)
        );
    }

    #[test]
    fn production_kind_follows_the_object_type() {
        use crate::debug_menu::Kind;
        let r = Rect {
            x: 0,
            y: 0,
            width: 2,
            height: 2,
        };
        assert_eq!(production_kind(&fixture(r, 1)), Kind::Animal);
        assert_eq!(
            production_kind(&fixture(r, 1).with_kind(r, 1, 1)),
            Kind::Attraction
        );
        assert_eq!(
            production_kind(&fixture(r, 1).with_kind(r, 1, 2)),
            Kind::Decoration
        );
    }

    fn site(kind: u16, subtype: u16, bonus: i32, r: Rect) -> Site {
        Site {
            footprint: Footprint {
                rect: r,
                mask: 0x46,
            },
            priority: HABITAT_PRIORITY,
            model_index: 0,
            kind,
            subtype,
            bonus,
            rotated: false,
            alternate: None,
        }
    }

    /// `00499c54`, `00714a00` : l'aura s'étend sur `rect.width` en x et
    /// `rect.height` en y (`modèle+0x13c` / `+0x13a`), pas l'inverse. Un décor
    /// de modèle 1×3 (`rect.width = 3`, `rect.height = 1`) couvre donc
    /// x ∈ [x−3, x+6[ et y ∈ [y−3, y+4[.
    #[test]
    fn decoration_aura_uses_the_world_footprint_axes() {
        let deco = site(
            2,
            1,
            7,
            Rect {
                x: 0,
                y: 0,
                width: 3,
                height: 1,
            },
        );
        let auras = deco_auras(&[deco]);
        assert_eq!(auras.len(), 1);
        assert_eq!(
            (auras[0].x, auras[0].y, auras[0].width, auras[0].height),
            (-3, -3, 9, 7)
        );
        // x = 5 tomberait hors d'une aura transposée (largeur 7 au lieu de 9).
        let target = Rect {
            x: 5,
            y: 0,
            width: 2,
            height: 1,
        };
        assert_eq!(deco_bonus_for(target, &auras), 7);
        assert_eq!(
            deco_bonus_for(
                Rect {
                    x: 7,
                    y: 0,
                    width: 2,
                    height: 1,
                },
                &auras
            ),
            0
        );
    }

    /// `00714b4c` : la zone liste les bâtiments receveurs qui chevauchent
    /// l'aura, avec leur bonus cumulé (toutes décorations comprises).
    #[test]
    fn zone_bonus_targets_are_receivers_summed_with_all_decorations() {
        let sites = vec![
            Some(site(
                2,
                1,
                10,
                Rect {
                    x: 0,
                    y: 0,
                    width: 3,
                    height: 1,
                },
            )),
            Some(site(
                0,
                0,
                0,
                Rect {
                    x: 5,
                    y: 0,
                    width: 2,
                    height: 1,
                },
            )),
            Some(site(
                3,
                7,
                0,
                Rect {
                    x: -2,
                    y: 0,
                    width: 1,
                    height: 2,
                },
            )),
            Some(site(
                2,
                1,
                20,
                Rect {
                    x: 0,
                    y: 0,
                    width: 1,
                    height: 1,
                },
            )),
            Some(site(
                3,
                4,
                0,
                Rect {
                    x: -2,
                    y: 0,
                    width: 1,
                    height: 2,
                },
            )),
            Some(site(
                1,
                0,
                0,
                Rect {
                    x: 20,
                    y: 20,
                    width: 2,
                    height: 2,
                },
            )),
        ];
        // Le bâtiment 1 (x = 5) n'est couvert que par l'aura du décor 0 ;
        // le 2 (type 3/7) l'est par les deux décors (10 + 20).
        assert_eq!(zone_bonus_targets(0, &sites), vec![(1, 10), (2, 30)]);
        // Un décor sans bonus n'ouvre pas de zone.
        let mut no_bonus = sites.clone();
        no_bonus[0] = Some(site(
            2,
            1,
            0,
            Rect {
                x: 0,
                y: 0,
                width: 3,
                height: 1,
            },
        ));
        assert!(zone_bonus_targets(0, &no_bonus).is_empty());
        // Un habitat ou une attraction ne portent pas d'aura.
        let mut habitat = sites.clone();
        habitat[0] = Some(site(
            0,
            0,
            0,
            Rect {
                x: 0,
                y: 0,
                width: 3,
                height: 1,
            },
        ));
        assert!(zone_bonus_targets(0, &habitat).is_empty());
        assert!(zone_bonus_targets(5, &sites).is_empty());
    }

    #[test]
    fn building_bonus_text_fills_the_lang_template() {
        assert_eq!(deco_bonus_text("Bonus :\n+ %i %%", 15), "Bonus :\n+ 15 %");
        assert_eq!(deco_bonus_text("Bonus:\n+%i%%", 15), "Bonus:\n+15%");
    }

    fn fixture(r: Rect, mask: u32) -> Placement {
        Placement {
            sheet: 0,
            animation: 0,
            scale: 0.5,
            world: [0.; 2],
            key: 0,
            residents: true,
            feeding: false,
            walker: None,
            market_visible: false,
            production_ms: 0,
            site: Some(Site {
                footprint: Footprint { rect: r, mask },
                priority: HABITAT_PRIORITY,
                model_index: 0,
                kind: 0,
                subtype: 0,
                bonus: 0,
                rotated: false,
                alternate: None,
            }),
            model_index: Some(0),
        }
        .at(r)
        .unwrap()
    }

    impl Placement {
        fn with_kind(mut self, r: Rect, _mask: u32, kind: u16) -> Self {
            if let Some(site) = self.site.as_mut() {
                site.kind = kind;
            }
            self.at(r).unwrap()
        }
    }

    #[test]
    fn turn_swaps_sides_and_preserves_the_anchor() {
        let r = Rect {
            x: 1,
            y: 1,
            width: 2,
            height: 4,
        };
        let item = fixture(r, 0x46);
        let mut grid = Grid::new(6, 6, vec![1; 36]).unwrap();
        let turned = item.turned(&grid).unwrap();
        assert!(turned.mirrored());
        assert_eq!(turned.world, pose_world(1, 1, 2, 4).unwrap());
        assert_eq!(
            turned.site.unwrap().arrows(),
            [
                (102, [3., 1.]),
                (104, [5., 2.]),
                (103, [3., 3.]),
                (101, [1., 2.])
            ]
        );
        let back = turned.turned(&grid).unwrap();
        assert!(!back.mirrored());
        assert_eq!(back.world, item.world);
        grid.occupy(
            Rect {
                x: 4,
                y: 2,
                width: 1,
                height: 1,
            },
            0x802,
        );
        assert!(item.turned(&grid).is_none());
    }

    #[test]
    fn alternate_animation_is_not_mirrored_and_roads_do_not_turn() {
        let mut item = fixture(
            Rect {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            },
            0x46,
        );
        let grid = Grid::new(1, 1, vec![1]).unwrap();
        let site = item.site.as_mut().unwrap();
        site.kind = 2;
        site.alternate = Some(3);
        let turned = item.turned(&grid).unwrap();
        assert_eq!(turned.animation, 3);
        assert!(!turned.mirrored());
        assert_eq!(turned.turned(&grid).unwrap().animation, item.animation);
        item.site.as_mut().unwrap().subtype = 2;
        assert!(item.turned(&grid).is_none());
    }

    #[test]
    fn drag_changes_the_proposal_pivot_and_depth_before_arrival() {
        let r = Rect {
            x: 4,
            y: 7,
            width: 4,
            height: 4,
        };
        let mask = 0x46;
        let old = fixture(r, mask);
        let mut grid = Grid::new(14, 14, vec![1; 196]).unwrap();
        let start = Vec2::from(origin(r));
        let target = Vec2::from(origin(Rect { x: 8, y: 8, ..r }));
        let zoom = 2.;
        let delta = (target - start) * zoom;
        let press = vec2(640., 470.);
        let moved = drag_target(start, press, press + delta, zoom, true);
        assert_eq!(moved, target);
        assert_eq!(
            drag_target(start, press, press + delta, zoom, false),
            start - delta / zoom
        );
        let cell = cell_at(moved, Vec2::ZERO, zoom).unwrap();
        assert_eq!(cell, [8, 8]);
        assert_eq!(cell_at(start, delta, zoom), Some(cell));
        let next = old.preview(&grid, cell, true).unwrap();
        assert_ne!(next.key, old.key);
        assert_eq!(next.world, pose_world(8, 8, 4, 4).unwrap());
        let destination = next.site.unwrap().footprint.rect;
        assert!(grid.can_place(destination, mask));
        grid.occupy(destination, mask);
        assert!(grid.can_place(r, mask));
        assert!(!grid.can_place(destination, mask));
        let locked = Grid::new(14, 14, vec![0x401; 196]).unwrap();
        assert!(old.preview(&locked, cell, false).is_none());
        assert!(old.preview(&locked, cell, true).is_none());
    }
}

#[cfg(test)]
impl Projection {
    pub(in crate::loading) fn select_species_for_test(&mut self, name: &str) -> ElementDef {
        let index = *self
            .families
            .iter()
            .find(|(_, r)| r.species == name)
            .unwrap()
            .0;
        self.edit = Edit::Selected(index);
        self.selected_element().unwrap().clone()
    }

    pub(in crate::loading) fn select_initial_for_test(&mut self, now: u64) {
        self.passage.begin(0);
        self.update_camera(now, Stage::Exhausted, false).unwrap();
        self.begin_arrival(7, 0);
        let index = self.objects.iter().position(|o| o.residents).unwrap();
        self.edit = Edit::Selected(index);
        self.production_starts[index] = Some(p6_clock::now_ms());
    }

    pub(in crate::loading) fn ready_for_test(&mut self, now: u64, width: i32) -> Vec2 {
        let i = self.objects.iter().position(|o| o.residents).unwrap();
        let item = self.objects[i];
        self.production_starts[i] = Some(p6_clock::now_ms() - item.production_ms as u64);
        let zoom = self.passage.sample(now).unwrap().1;
        let pivot = screen(
            item.world,
            self.pan.get().unwrap().center.to_array(),
            zoom,
            [width as f32 / 2., REFERENCE_HEIGHT / 2.],
        );
        let (frame, p) = self
            .production_badge(
                i,
                self.production_remaining(i, p6_clock::now_ms()),
                pivot,
                zoom,
            )
            .unwrap();
        let bounds = self.sheets[&quest::SHEET_KEY].header.frames[frame]
            .bounds
            .unwrap();
        let r = marker_rect(p, bounds);
        vec2(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)
    }
}

#[test]
#[ignore = "cache privé et écran virtuel"]
fn kung_fu_panel_capture() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        hud.free_village();
        let scene = screen.projection.as_mut().unwrap();
        let model_index = scene
            .models
            .iter()
            .position(|m| m.name == reborn_core::kung_fu::KUNG_FU_BUILDING)
            .unwrap();
        let model = scene.models[model_index].clone();
        let x = 4;
        let y = 7;
        let roads = std::collections::BTreeSet::new();
        let obj = prepare_building(
            &cache,
            &scene.models,
            &mut scene.sheets,
            &roads,
            &model.name,
            x,
            y,
        )
        .unwrap();
        scene.objects.push(obj);
        let index = scene.objects.len() - 1;
        scene
            .production_starts
            .push(Some(p6_clock::now_ms() - 7_000_000));
        while scene.production_starts.len() < scene.objects.len() {
            scene.production_starts.push(None);
        }
        scene.edit = Edit::Selected(index);
        assert!(scene.selected_kung_fu());
        assert!(hud.has_kung_fu_panel());
        // Fiches P6 : 3 = bouton vert « Jouer ! », 4 = Enlever, 7 = Déplacer,
        // 0 = croix. Centres des zones (317..631 × 395..482, etc.).
        assert_eq!(
            hud.selection_action(false, true, vec2(474., 439.), 960),
            Some(intro::hud::ObjectAction::PlayGame)
        );
        assert_eq!(
            hud.selection_action(false, true, vec2(395., 528.), 960),
            Some(intro::hud::ObjectAction::Move)
        );
        assert_eq!(
            hud.selection_action(false, true, vec2(553., 528.), 960),
            Some(intro::hud::ObjectAction::PutAway)
        );
        assert_eq!(
            hud.selection_action(false, true, vec2(640., 335.), 960),
            Some(intro::hud::ObjectAction::Close)
        );
        let size = [screen_width() as u32, screen_height() as u32];
        let now = 10000;
        clear_background(Color::from_rgba(58, 92, 134, 255));
        hud.draw(&screen, size, now, None);
        get_screen_data().export_png(&format!("{root}/kung-fu-panel.png"));
        next_frame().await;
    })
}

#[test]
#[ignore = "cache privé et écran virtuel"]
fn attraction_panel_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let hud = screen.preview.take().unwrap();
        let scene = screen.projection.as_mut().unwrap();
        let size = [screen_width() as u32, screen_height() as u32];
        let now = 10000;
        scene.passage.begin(0);
        scene.update_camera(now, Stage::Exhausted, false).unwrap();
        assert!(hud.has_other_panel());
        let index = scene
            .objects
            .iter()
            .position(|o| o.site.is_some_and(|s| s.kind == 1) && o.production_ms > 0)
            .unwrap();
        let item = scene.objects[index];
        let site = item.site.unwrap();
        let model = &scene.models[site.model_index];
        let (coins, _) = reborn_core::simulation::Vip::default().harvest_reward(
            model,
            scene.bonus_for(site.footprint.rect),
            reborn_core::simulation::Stage::Base,
        );
        let start = scene.production_starts[index].unwrap();
        scene.edit = Edit::Selected(index);
        assert!(coins > 0);
        assert_eq!(
            scene.attraction_production(start),
            Some((item.production_ms, coins as i64))
        );
        assert_eq!(
            scene.attraction_production(start + 1),
            Some((item.production_ms - 1, coins as i64))
        );
        assert_eq!(
            scene.attraction_production(start + item.production_ms as u64),
            Some((0, coins as i64))
        );
        for (name, elapsed) in [("cours", 0), ("fin", item.production_ms as u64)] {
            let scene = screen.projection.as_mut().unwrap();
            scene.production_starts[index] = Some(p6_clock::now_ms() - elapsed);
            clear_background(BLACK);
            scene
                .draw(size, now, Stage::Exhausted, false, false, false, None)
                .unwrap();
            hud.draw(&screen, size, now, None);
            get_screen_data().export_png(&format!("{root}/attraction-{name}.png"));
            next_frame().await;
        }
        let scene = screen.projection.as_mut().unwrap();
        scene.select_action(false).unwrap();
        assert!(scene.attraction_production(start).is_none());
        let deco = scene
            .objects
            .iter()
            .position(|o| o.site.is_some_and(|s| s.kind == 2))
            .unwrap();
        scene.edit = Edit::Selected(deco);
        assert!(scene.attraction_production(start).is_none());
    })
}

/// Capture du déplacement d'une décoration : zone d'influence (`00714a00`) et
/// bulles `MessageBuilding_Bonus` (`00714b4c`) autour d'un bâtiment receveur.
/// Le décor est déplacé par le même `propose` que le glissement.
#[test]
#[ignore = "cache privé et écran virtuel"]
fn deco_zone_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let _hud = screen.preview.take().unwrap();
        let scene = screen.projection.as_mut().unwrap();
        let size = [screen_width() as u32, screen_height() as u32];
        let now = 10000;
        scene.passage.begin(0);
        scene.update_camera(now, Stage::Exhausted, false).unwrap();
        let zoom = scene.passage.sample(now).unwrap().1;
        let receiver = |index: usize| {
            let site = scene.objects[index].site?;
            reborn_formats::shop::receives_deco_bonus(site.kind, site.subtype)
                .then_some((index, site.footprint.rect))
        };
        let decos: Vec<usize> = (0..scene.objects.len())
            .filter(|&i| {
                scene.objects[i]
                    .site
                    .is_some_and(|s| s.kind == 2 && s.bonus != 0)
            })
            .collect();
        let buildings: Vec<(usize, Rect)> = (0..scene.objects.len()).filter_map(receiver).collect();
        let mut chosen = None;
        for &deco in &decos {
            scene.edit = Edit::Selected(deco);
            if scene.select_action(true).is_none() {
                continue;
            }
            'search: for &(building, br) in &buildings {
                for cy in (br.y - 4)..=(br.y + br.height as i32 + 4) {
                    for cx in (br.x - 6)..=(br.x + br.width as i32 + 4) {
                        let world = GRID.project([cx as f32, cy as f32]).map(|v| v as f32);
                        if scene.propose(Vec2::from(world), Vec2::ZERO, zoom).is_some()
                            && scene
                                .deco_zone_bonuses()
                                .iter()
                                .any(|&(index, _)| index == building)
                        {
                            chosen = Some((deco, building));
                            break 'search;
                        }
                    }
                }
            }
            if chosen.is_some() {
                break;
            }
            scene.finish_move(false);
        }
        let (deco, building) = chosen.expect("décor à bonus déplaçable dans une zone");
        let model = |index: usize| {
            let site = scene.objects[index].site.unwrap();
            scene.models[site.model_index].name.clone()
        };
        let targets = scene.deco_zone_bonuses();
        eprintln!(
            "Décor {} (#{deco}) déplacé près de {} (#{building}) ; cibles {targets:?}.",
            model(deco),
            model(building)
        );
        clear_background(BLACK);
        scene
            .draw(size, now, Stage::Exhausted, false, false, false, None)
            .unwrap();
        get_screen_data().export_png(&format!("{root}/deco-zone.png"));
        next_frame().await;
    })
}

/// Parcours du bouton « Enlever » sur le village libre : capture avant et
/// après le retrait, grille libérée et inventaire rempli. Le décor retenu est
/// le premier de `start.data` de type 2 (`Site::kind`).
#[test]
#[ignore = "cache privé et écran virtuel"]
fn put_away_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        // Village libre : même bascule que la capture de la barre.
        hud.free_village();
        let scene = screen.projection.as_mut().unwrap();
        let size = [screen_width() as u32, screen_height() as u32];
        let now = 10000;
        scene.passage.begin(0);
        scene.update_camera(now, Stage::Exhausted, false).unwrap();
        // Un décor posé : les `ld_*` de `start.data` sont l'eau et le relief.
        let (index, site) = scene
            .objects
            .iter()
            .enumerate()
            .find_map(|(i, o)| {
                let site = o.site.filter(|s| s.kind == 2)?;
                let name = &scene.models[site.model_index].name;
                (!name.starts_with("ld_")).then_some((i, site))
            })
            .unwrap();
        let model = scene.models[site.model_index].clone();
        let rect = site.footprint.rect;
        scene.edit = Edit::Selected(index);
        clear_background(BLACK);
        scene
            .draw(size, now, Stage::Exhausted, false, false, false, None)
            .unwrap();
        hud.draw(&screen, size, now, None);
        get_screen_data().export_png(&format!("{root}/enlever-avant.png"));
        next_frame().await;

        let scene = screen.projection.as_mut().unwrap();
        let before = scene.objects.len();
        scene.put_away().unwrap();
        assert_eq!(scene.objects.len(), before - 1);
        assert!(!scene.objects.iter().any(|o| o
            .site
            .is_some_and(|s| (s.footprint.rect.x, s.footprint.rect.y) == (rect.x, rect.y))));
        assert_eq!(scene.inventory.get(&model.name), Some(&1));
        assert!(scene.selected_habitat().is_none());
        clear_background(BLACK);
        scene
            .draw(size, now, Stage::Exhausted, false, false, false, None)
            .unwrap();
        hud.draw(&screen, size, now, None);
        get_screen_data().export_png(&format!("{root}/enlever-apres.png"));
        next_frame().await;

        // L'habitat : une entrée par occupant (`+0xec`) ; l'effet d'arrivée
        // n'a pas joué ici, un seul occupant est compté.
        let scene = screen.projection.as_mut().unwrap();
        let habitat = scene.objects.iter().position(|o| o.residents).unwrap();
        let model = scene.models[scene.objects[habitat].site.unwrap().model_index].clone();
        let rect = scene.objects[habitat].site.unwrap().footprint.rect;
        let mask = scene.objects[habitat].site.unwrap().footprint.mask;
        scene.edit = Edit::Selected(habitat);
        scene.put_away().unwrap();
        assert!(!scene.objects.iter().any(|o| o.residents));
        assert!(scene.walkers.borrow().grid().unwrap().can_place(rect, mask));
        assert_eq!(scene.inventory.get(&model.name), Some(&1));
        assert!(scene.residents.is_none() && scene.habitat.is_none());
    })
}

/// Parcours de l'inventaire : deux décors de même nom retirés du village,
/// puis ouverture de P13 (`19_013`) sur l'onglet Inventaire. Capture de la
/// grille des cartes (`61cda4`).
#[test]
#[ignore = "cache privé et écran virtuel"]
fn inventaire_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        hud.free_village();
        hud.ensure_family(screen.projection.as_ref().and_then(|s| s.family()));
        let size = [screen_width() as u32, screen_height() as u32];
        let now = 10000;
        let name = {
            let scene = screen.projection.as_mut().unwrap();
            scene.passage.begin(0);
            scene.update_camera(now, Stage::Exhausted, false).unwrap();
            // Deux décors de start.data portant le même nom (hors `ld_*`,
            // eau et relief) : la carte doit afficher « x2 ».
            let mut counts: BTreeMap<String, usize> = BTreeMap::new();
            for o in &scene.objects {
                if let Some(site) = o.site.filter(|s| s.kind == 2) {
                    let name = &scene.models[site.model_index].name;
                    if !name.starts_with("ld_") {
                        *counts.entry(name.clone()).or_default() += 1;
                    }
                }
            }
            let name = counts
                .iter()
                .find(|(_, n)| **n >= 2)
                .map(|(n, _)| n.clone())
                .unwrap();
            for _ in 0..2 {
                let index = scene
                    .objects
                    .iter()
                    .position(|o| {
                        o.site.is_some_and(|s| {
                            s.kind == 2 && scene.models[s.model_index].name == name
                        })
                    })
                    .unwrap();
                scene.edit = Edit::Selected(index);
                scene.put_away().unwrap();
            }
            assert_eq!(scene.inventory.get(&name), Some(&2));
            name
        };
        assert!(hud.open_book());
        {
            let scene = screen.projection.as_ref().unwrap();
            clear_background(BLACK);
            scene
                .draw(size, now, Stage::Exhausted, false, false, false, None)
                .unwrap();
            hud.draw(&screen, size, now, None);
        }
        get_screen_data().export_png(&format!("{root}/inventaire.png"));
        next_frame().await;

        // Clic sur la carte 0 (bouton `12`, recentré sur (X + 1, Y + 89)) :
        // 498d84 ferme P13 et passe l'objet en pose.
        let width = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as i32;
        // Label du slot 2 : `19_013` fiche 16 (145, 246) ; le bouton est
        // recentré sur (X + 1, Y + 89) = (146, 335).
        let at = vec2(146., 335.);
        hud.book_release_at(at, width);
        assert!(hud.inventory_order());
        let scene = screen.projection.as_mut().unwrap();
        hud.begin_purchase(scene, now);
        assert!(scene.moving());
        // Confirmation de la pose : l'objet reste et l'inventaire est débité.
        hud.finish_placement(scene, true, now);
        let scene = screen.projection.as_mut().unwrap();
        assert!(!scene.moving());
        assert_eq!(scene.inventory.get(&name), Some(&1));
        clear_background(BLACK);
        scene
            .draw(size, now, Stage::Exhausted, false, false, false, None)
            .unwrap();
        hud.draw(&screen, size, now, None);
        get_screen_data().export_png(&format!("{root}/inventaire-pose.png"));
        next_frame().await;
    })
}

/// Capture de l'onglet Collections (P21, `19_021`).
#[test]
#[ignore = "cache privé et écran virtuel"]
fn collections_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        hud.free_village();
        let size = [screen_width() as u32, screen_height() as u32];
        let now = 10000;
        let scene = screen.projection.as_mut().unwrap();
        scene.passage.begin(0);
        scene.update_camera(now, Stage::Exhausted, false).unwrap();
        assert!(hud.open_collections());
        let scene = screen.projection.as_ref().unwrap();
        clear_background(BLACK);
        scene
            .draw(size, now, Stage::Exhausted, false, false, false, None)
            .unwrap();
        hud.draw(&screen, size, now, None);
        get_screen_data().export_png(&format!("{root}/collections.png"));
        next_frame().await;
    })
}

/// Capture de l'inventaire avec plusieurs objets différents.
#[test]
#[ignore = "cache privé et écran virtuel"]
fn inventaire_multiple_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        hud.free_village();
        hud.ensure_family(screen.projection.as_ref().and_then(|s| s.family()));
        let size = [screen_width() as u32, screen_height() as u32];
        let now = 10000;
        {
            let scene = screen.projection.as_mut().unwrap();
            scene.passage.begin(0);
            scene.update_camera(now, Stage::Exhausted, false).unwrap();
            let mut seen: BTreeMap<String, ()> = BTreeMap::new();
            for _ in 0..3 {
                let found = scene.objects.iter().position(|o| {
                    let Some(site) = o.site.filter(|s| s.kind == 2) else {
                        return false;
                    };
                    let name = &scene.models[site.model_index].name;
                    !name.starts_with("ld_") && !seen.contains_key(name)
                });
                let Some(index) = found else { break };
                let name = scene.models[scene.objects[index].site.unwrap().model_index]
                    .name
                    .clone();
                seen.insert(name, ());
                scene.edit = Edit::Selected(index);
                scene.put_away().unwrap();
            }
        }
        assert!(hud.open_book());
        let scene = screen.projection.as_ref().unwrap();
        clear_background(BLACK);
        scene
            .draw(size, now, Stage::Exhausted, false, false, false, None)
            .unwrap();
        hud.draw(&screen, size, now, None);
        get_screen_data().export_png(&format!("{root}/inventaire-multiple.png"));
        next_frame().await;
    })
}

/// Retrait de l'habitat puis dessin : contrôle du parcours réel.
#[test]
#[ignore = "cache privé et écran virtuel"]
fn enlever_habitat_journey() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        hud.free_village();
        hud.ensure_family(screen.projection.as_ref().and_then(|s| s.family()));
        let size = [screen_width() as u32, screen_height() as u32];
        let now = 10000;
        {
            let scene = screen.projection.as_mut().unwrap();
            scene.passage.begin(0);
            scene.update_camera(now, Stage::Exhausted, false).unwrap();
            // Deux occupants dans l'habitat : effet d'arrivée 7.
            scene.residents.as_ref().unwrap().arrival.set(Some((7, 0)));
            let index = scene.objects.iter().position(|o| o.residents).unwrap();
            scene.edit = Edit::Selected(index);
            scene.put_away().unwrap();
            assert_eq!(scene.inventory.get("ani_sloth"), Some(&2));
        }
        // Deux passes de dessin après le retrait.
        for step in 0..2 {
            let drawn = {
                let scene = screen.projection.as_mut().unwrap();
                clear_background(BLACK);
                scene
                    .draw(
                        size,
                        now + step * 16,
                        Stage::Exhausted,
                        false,
                        false,
                        false,
                        None,
                    )
                    .is_some()
            };
            assert!(drawn, "la scène reste peinte après le retrait");
            hud.draw(&screen, size, now + step * 16, None);
            let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as i32;
            screen
                .projection
                .as_mut()
                .unwrap()
                .pick(vec2(600., 400.), w, now, &mut hud, 0);
            next_frame().await;
        }
        get_screen_data().export_png(&format!("{root}/enlever-habitat.png"));
        assert!(hud.open_book());
        let scene = screen.projection.as_ref().unwrap();
        clear_background(BLACK);
        scene
            .draw(size, now, Stage::Exhausted, false, false, false, None)
            .unwrap();
        hud.draw(&screen, size, now, None);
        get_screen_data().export_png(&format!("{root}/inventaire-habitat.png"));
        next_frame().await;

        // Repose l'habitat depuis l'inventaire : la famille revient avec lui.
        let width = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as i32;
        hud.book_release_at(vec2(146., 335.), width);
        assert!(hud.inventory_order());
        let scene = screen.projection.as_mut().unwrap();
        hud.begin_purchase(scene, now);
        assert!(scene.moving());
        hud.finish_placement(scene, true, now);
        let scene = screen.projection.as_mut().unwrap();
        let habitat = scene.objects.iter().position(|o| o.residents).unwrap();
        assert!(scene.objects[habitat].site.is_some());
        assert_eq!(
            scene
                .residents
                .as_ref()
                .unwrap()
                .arrival
                .get()
                .map(|(e, _)| e),
            Some(7)
        );
        assert!(scene.inventory.is_empty());
        clear_background(BLACK);
        scene
            .draw(size, now, Stage::Exhausted, false, false, false, None)
            .unwrap();
        hud.draw(&screen, size, now, None);
        get_screen_data().export_png(&format!("{root}/habitat-repose.png"));
    })
}
