//! P19 guidé et catalogue libre. Voir research/104, 258 et 259.
use super::*;
#[path = "market_info.rs"]
mod market_info;
use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
};

// 0055e500, 19_019 au repos. Les lecteurs dynamiques restent séparés.
const STATIC_ROWS: &[usize] = &[
    2, 4, 32, 34, 83, 134, 135, 136, 137, 161, 162, 163, 170, 171, 172, 231,
];

// 00494594–004945ac, UI+848 au premier affichage.
const INITIAL_SCROLL: f32 = 50.;

// Croix de fermeture de P19 : fiche 5 de 19_019. id 12, x 919, y 52, parent 95,
// mot +0x0a = 200 soit 28_000 (0066637c), frame 12 (54x54 : FillRect rouge
// 0xffff0000 et deux images, research/157), frame appuyée +0x28 = 32
// (research/117). Les deux fiches du bouton sont réservées au dernier passage.
const CLOSE_ROW: usize = 5;
const CLOSE_SHEET: i16 = 200;
const CLOSE_FRAME: usize = 12;
const CLOSE_PRESSED: usize = 32;
// Cadenas d'un article verrouillé : fiche 102 de 19_000 (research/93), même
// cadenas que le tiroir P0. Le tiroir utilise la planche 4 (24_004) frame 280 :
// module 263, image 70x80 @1133:439. La capture de référence de la boutique
// (/tmp/ref-serre-boutique.png) le montre à l'échelle 0,5, centré sur X du
// libellé de verrou et 52 unités au-dessus. La position exacte du code
// d'origine reste à confirmer (UNKNOWNS U071).
const LOCK_SHEET: i16 = 4;
const LOCK_FRAME: usize = 280;
const LOCK_SCALE: f32 = 0.5;
const LOCK_DX: f32 = -7.;
const LOCK_DY: f32 = 52.;
// Voile bleu : la planche 201 (28_001) est un masque gris/blanc. Sur la
// capture de référence, le fond de la carte verrouillée est uniformément
// RVB (35, 150, 200) = #2396C8, plein (aucune transparence mesurée).
// La constante exacte du code d'origine reste à confirmer (UNKNOWNS U071).
const LOCK_VEIL: [f32; 3] = [35. / 255., 150. / 255., 200. / 255.];
// Masque rond du bouton : fiche 82 de 19_019 (id 214, x 918, y 54), planche
// 28_002, frame 102 = un seul module Image d'atlas 63x65 a (79, 288) : un
// anneau blanc percé au centre (research/240 §6–8).
const CLOSE_RING: usize = 82;
// 006e1844 → 00795324 (research/117 §2) : seule la feuille /28 indice 2
// reçoit le facteur HD. Le rayon du trou est mesuré dans cette feuille.
const CLOSE_RING_SCALE: f32 = HD;
const CLOSE_RADIUS: f32 = 18.;

#[derive(Clone)]
pub(super) struct Order {
    pub(super) name: String,
    pub(super) slot: usize,
    pub(super) cost: i64,
}

pub(super) enum Release {
    Place(Order),
    Ignored,
    Turn,
    /// Bébé de l'habitat (fiche 34, P30 → P19).
    Purchase,
    /// Animal acheté en boutique libre (004dcfd0, type 0).
    Animal(Order, u8, [i64; 2]),
    Section(i32),
    Close,
}

// 006adb84 et 006adef0 (recherche 269). L'absence de clé autorise la pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FamilyOffer {
    Hidden,
    Companion,
    Baby(u16),
}

impl FamilyOffer {
    pub(super) fn for_count(count: u16) -> Self {
        match count {
            1 => Self::Companion,
            2 | 3 => Self::Baby(count),
            _ => Self::Hidden,
        }
    }

    fn count(self) -> Option<u16> {
        match self {
            Self::Companion => Some(1),
            Self::Baby(n) => Some(n),
            Self::Hidden => None,
        }
    }
}

pub(super) type Families = BTreeMap<String, FamilyOffer>;

pub(super) struct Market {
    rows: Vec<Vec<i16>>,
    layers: BTreeMap<i16, Sprite>,
    press: Cell<Option<Vec2>>,
    balance_press: Cell<Option<usize>>,
    cards: Vec<Card>,
    families: Families,
    level: Option<u16>,
    section: i32,
    tabs: Vec<(usize, i32)>,
    category_face: Labels,
    tab_start: Cell<Option<Vec2>>,
    breeding: bool,
    scroll: f32,
    last_y: Option<f32>,
    pub(super) categories: Vec<(usize, String)>,
    heading: Labels,
    balances: Labels,
    unlocked: Labels,
    marker: bool,
    info_press: Cell<Option<usize>>,
    close_press: Cell<Option<Vec2>>,
}

struct Card {
    row: usize,
    dy: f32,
    picture: Texture2D,
    header: BspriteHeader,
    frame: usize,
    scale: f32,
    shift: Vec2,
    title: String,
    lock: Option<String>,
    order: Option<Order>,
    animal_order: Option<Order>,
    currency: u8,
    nest_times: [i64; 2],
    /// Première carte de la catégorie 0 quand le prix du bébé est appliqué.
    #[cfg(test)]
    baby: bool,
    animal: bool,
    info: market_info::Info,
    price: CoinPrice,
}
impl Card {
    fn info_row(&self) -> usize {
        self.row + if self.info.back() { 3 } else { 4 }
    }
}

/// Modèles que la boutique pose dans le village (`0049814c`).
///
/// - types 1 et 2 : attractions et décorations ([map_priority]) ;
/// - type 3 sous-types 0 et 1 : `007b2bb4` et `0072136c` héritent du
///   classe d'attraction `0070ee54`, donc même pose.
fn placeable(model: &reborn_formats::tables::ElementDef) -> bool {
    matches!(model.type_, 1 | 2) || (model.type_ == 3 && matches!(model.subtype, 0 | 1))
}

// 0054313c : bit 0 de +0x38, UI+824. La hauteur de référence reste 640.
fn static_scale(unit: Vec2, w: i32, flags: i16) -> Vec2 {
    if flags & 1 != 0 {
        vec2(unit.x * w as f32 / 960., unit.y)
    } else {
        unit
    }
}

// Fiches 2 et 231 de P19, également 1 et 58 de P13.
pub(super) fn load_sheet(cache: &Path, id: i16, indices: &[usize]) -> Option<Sprite> {
    if id != 102 {
        return Sprite::load(cache, id, indices);
    }
    let (image, extra_flags) = crate::loading::village::panorama::amz_image(cache, &["26"], 2)?;
    for &index in indices {
        image.header.frames.get(index)?;
    }
    Some(Sprite {
        texture: Texture2D::from_rgba8(image.header.width, image.header.height, &image.rgba),
        header: image.header,
        extra_flags,
    })
}

// 005733a4, 0078b9a0 : première pose de l’âge offert, dans la planche du modèle.
fn animal_picture(archive: u16, animation: u16, baby: bool) -> (u16, usize, usize) {
    (
        archive,
        usize::from(animation) + if baby { 0 } else { 2 },
        0,
    )
}

#[test]
fn card_preserves_species_and_selects_age() {
    assert_eq!(animal_picture(100, 0, false), (100, 2, 0));
    assert_eq!(animal_picture(100, 0, true), (100, 0, 0));
    assert_eq!(animal_picture(101, 4, false), (101, 6, 0));
    assert_eq!(animal_picture(101, 4, true), (101, 4, 0));
}

impl Market {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open(
        &mut self,
        cache: &Path,
        lang: &LoadedLang,
        initial: FirstFamily,
        level: u16,
        section: i32,
        unlocked_bonus: &[String],
        families: Families,
    ) -> Option<()> {
        let breeding = section == 9;
        let section = if breeding { 0 } else { section };
        if self.families != families
            || self.level != Some(level)
            || self.section != section
            || self.breeding != breeding
        {
            let models = reborn_formats::tables::parse_elements(
                &std::fs::read(cache.join("tables/21_001.bin")).ok()?,
            )?;
            let mapping = glyph_mapping(
                &std::fs::read_to_string(cache.join("fonts/glyph-map.json")).ok()?,
                FONT_ATLAS,
            )?;
            let header = load_header(cache, FONT_ATLAS)?;
            let advances = font_metrics(&header).0;
            let (height, space) = metrics(&header)?;
            let font = Font::new(
                Atlas {
                    id: 2,
                    header: &header,
                },
                Some(&mapping),
                &advances,
                space,
                height,
            );
            *self = Self::load(
                cache,
                &models,
                lang,
                &font,
                &header,
                initial,
                Some((level, section, breeding)),
                unlocked_bonus,
                families,
            )?;
        }
        self.breeding = breeding;
        self.tab_start.set(None);
        self.last_y = None;
        self.scroll = 0.;
        self.press.set(None);
        self.balance_press.set(None);
        self.close_press.set(None);
        self.info_press.set(None);
        for card in &self.cards {
            card.info.reset()
        }
        Some(())
    }
    pub(super) fn drag(&mut self, p: Vec2, w: i32, pressed: bool) {
        if pressed {
            self.balance_press.set(self.balance_at(p, w));
            self.press.set(self.hit(p, w).then_some(p));
            self.tab_start
                .set((!self.breeding && self.in_row(146, p, w)).then_some(p));
        }
        if !pressed {
            if self.balance_press.get().is_some()
                && self.balance_press.get() != self.balance_at(p, w)
            {
                self.balance_press.set(None);
            }
            if self.press.get().is_some() && self.pressed_card(w) != self.price_at(p, w) {
                self.press.set(None);
            }
        }
        if self.breeding {
            return;
        }
        if pressed {
            let at = self.pos(143, w);
            let area = &self.rows[143];
            self.last_y = Rect::new(at.x, at.y, area[5] as f32, area[6] as f32)
                .contains(p)
                .then_some(p.y);
        } else if let Some(y) = self.last_y {
            let dy = (p.y - y).clamp(-100., 100.);
            self.last_y = Some(p.y);
            let step = f32::from(self.rows[32][3] - self.rows[9][3]);
            let end = self.cards.len().div_ceil(3).saturating_sub(2) as f32 * step + INITIAL_SCROLL;
            self.scroll = (self.scroll + dy).clamp(-end, 0.);
            if dy.abs() > 1. {
                self.info_press.set(None);
                self.press.set(None)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn load(
        cache: &Path,
        models: &[reborn_formats::tables::ElementDef],
        lang: &LoadedLang,
        font: &Font,
        font_header: &BspriteHeader,
        initial: FirstFamily,
        free: Option<(u16, i32, bool)>,
        unlocked_bonus: &[String],
        families: Families,
    ) -> Option<Self> {
        let free_level = free.map(|(l, _, _)| l);
        let (level, section, breeding) = free.unwrap_or((FRESH_LEVEL, 0, false));
        let rows = records(&std::fs::read(cache.join("blobs/19_019.bin")).ok()?)?;
        let offers = reborn_formats::tables::parse_shop_entries(
            &std::fs::read(cache.join("tables/21_002.bin")).ok()?,
        )?;
        let settings = reborn_formats::tables::parse_indexed_floats(
            &std::fs::read(cache.join("tables/21_000.bin")).ok()?,
        )?;
        // 006aea64 : un modèle élément d'une collection (bonus, 21_012) reste
        // hors boutique tant qu'aucune collection qui le donne n'est débloquée
        // (006c3e60 -> 006c40c4). Voir research/262.
        let collections = reborn_formats::collections::parse_collections(
            &std::fs::read(cache.join("tables/21_012.bin")).ok()?,
        )?;
        let bonus_models: BTreeSet<&str> = collections
            .iter()
            .filter(|d| !d.bonus.is_empty())
            .map(|d| d.bonus.as_str())
            .collect();
        let allow_model = |name: &str| {
            families.get(name) != Some(&FamilyOffer::Hidden)
                && (!bonus_models.contains(name) || unlocked_bonus.iter().any(|u| u == name))
        };
        let catalog = if free.is_some() {
            reborn_core::shop::market_catalog(
                models,
                &offers,
                &settings,
                level,
                section,
                &allow_model,
            )?
        } else {
            reborn_core::shop::initial_animals(models, &offers, &settings, level, &allow_model)?
        };
        if (free.is_none() || breeding) && catalog.first()?.0.name != initial.species() {
            return None;
        }
        let mut frames = BTreeMap::<i16, Vec<usize>>::new();
        let base = rows.first()?;
        if base.len() != 30 || base[1] != 95 || base[26] != 5 {
            return None;
        }
        let clip = rows.get(143)?;
        if clip.len() != 16 || clip[0] != 7 || clip[5] <= 0 || clip[6] <= 0 {
            return None;
        }
        let strip = rows.get(134)?;
        if strip.len() != 30 || strip[1] != 92 || strip[26] != 1 || strip[27] != 0 {
            return None;
        }
        // 005a195c, 005a19f4 et 005a1c40, voir research/98-soldes.
        let face = load_header(cache, "1_001")?;
        let mut balances = Labels {
            texture: load_font_texture(&cache.join("textures/1_001.png"), &face)?,
            advances: font_metrics(&face).0,
            header: face,
            texts: Vec::new(),
        };
        for (i, value) in (150..=152).zip(initial.market_balances()) {
            let r = rows.get(i)?;
            if r.len() != 16
                || r[0] != 7
                || r[7] != 1
                || r[11] != strip[1]
                || r[5] <= 0
                || r[6] <= 0
            {
                return None;
            }
            let text = coin_price::amount(lang, value)?;
            validate(&text, &balances.font()?, &balances.header)?;
            balances.texts.push(text);
        }
        // Première liste, aucune clé consultée (006b09cc).
        let marker = free_level.is_none() && initial.market_marker(level, true);
        if marker {
            let r = rows.get(113)?;
            if catalog.first()?.0.flag143 != 0 || r.len() != 30 || r[0] != 1 || r[27] != base[1] {
                return None;
            }
            frames
                .entry(r[5])
                .or_default()
                .push(usize::try_from(r[6]).ok()?);
            validate("!", &balances.font()?, &balances.header)?;
        }
        for i in STATIC_ROWS.iter().copied().chain([CLOSE_ROW, CLOSE_RING]) {
            let r = rows.get(i)?;
            let parent = match i {
                134 => 0,
                135..=137 => strip[1],
                _ => base[1],
            };
            if r.len() != 30
                || r[0] != 1
                || r[27] != parent
                || r[7] != -1
                || (!matches!(i, 32 | 34) && r[10] == 0)
            {
                return None;
            }
            if i == CLOSE_RING && (r[5], r[6]) != (202, 102) {
                return None;
            }
            let frame = usize::try_from(r[6]).ok()?;
            frames.entry(r[5]).or_default().push(frame);
            // 19_019, mot 20 des boutons de prix et de solde (recherche 270).
            if matches!(i, 34 | 135..=137) {
                frames
                    .entry(r[5])
                    .or_default()
                    .push(usize::try_from(r[20]).ok()?);
            }
        }
        // 005fc818 → 005fcb34, profil standard décrit en research/89.

        for i in [33, 94, 96, 99, 138, 145, 173] {
            let r = rows.get(i)?;
            if r.len() != 16 || r[0] != 7 || r[11] != base[1] || r[5] <= 0 || r[6] <= 0 {
                return None;
            }
        }
        // 0049541c → 00494468, profil type 0 et offre standard.
        // 005663a4 → 005facec, fenêtre au repos (research/104).
        let face = load_header(cache, "1_006")?;
        let category_face = Labels {
            texture: load_font_texture(&cache.join("textures/1_006.png"), &face)?,
            advances: font_metrics(&face).0,
            header: face,
            texts: Vec::new(),
        };
        let mapping = glyph_mapping(
            &std::fs::read_to_string(cache.join("fonts/glyph-map.json")).ok()?,
            FONT_ATLAS,
        )?;
        let card_font = category_face.font_with_map(Some(&mapping))?;
        let mut categories = Vec::new();
        let mut tabs = Vec::new();
        let choices = reborn_core::shop::active_categories(
            free.is_none()
                || !reborn_core::shop::market_catalog(
                    models,
                    &offers,
                    &settings,
                    level,
                    8,
                    &allow_model,
                )?
                .is_empty(),
        );
        let current = choices.iter().position(|c| c.id == section)?;
        let mut rows = rows;
        rows[172][6] = i16::try_from(choices[current].frame).ok()?;
        frames
            .entry(rows[172][5])
            .or_default()
            .push(choices[current].frame.into());
        for (index, category) in choices.iter().enumerate() {
            let slot = index as isize - current as isize;
            if !(-2..=3).contains(&slot) {
                continue;
            }
            let i = if slot == 0 { 173 } else { (86 + slot) as usize };
            let text = lang.get(category.label_key)?;
            categories.push((i, text.to_owned()));
            tabs.push((i, category.id));
        }
        let base = &rows[0];
        if rows[173][7] != 1 || rows[147].len() != 16 || rows[147][0] != 7 {
            return None;
        }
        // Fiche 175 (id 53, parent 95) : compteur "%u/%u %s" avec MarketUnlocked.
        // 0x005a141c -> 0x004c2cd0 -> 0x004c8b48, police 0x51f (1_005), palette 1.
        let counter_row = rows.get(175)?;
        if counter_row.len() != 16
            || counter_row[0] != 7
            || counter_row[7] != 1
            || counter_row[11] != base[1]
            || counter_row[5] <= 0
            || counter_row[6] <= 0
        {
            return None;
        }
        let (unlocked_count, total_count) = if free.is_some() {
            (
                catalog
                    .iter()
                    .filter(|(_, offer)| i32::from(offer.category as i16) <= i32::from(level))
                    .count(),
                catalog.len(),
            )
        } else {
            reborn_core::shop::animal_unlock_counts(
                models,
                &offers,
                &settings,
                level,
                section,
                &allow_model,
            )?
        };
        let counter_text = reborn_core::shop::format_unlocked_counter(
            unlocked_count,
            total_count,
            lang.get("MarketUnlocked")?,
        );
        let counter_face = load_header(cache, "1_005")?;
        let unlocked = Labels {
            texture: load_font_texture(&cache.join("textures/1_005.png"), &counter_face)?,
            advances: font_metrics(&counter_face).0,
            header: counter_face,
            texts: vec![counter_text],
        };
        validate(&unlocked.texts[0], &unlocked.font()?, &unlocked.header)?;
        let button = rows.get(36)?;
        if button.len() != 30
            || button[27] != base[1]
            || button[5] != 200
            || button[6] != 76
            || button[20] != 77
        {
            return None;
        }
        frames.entry(button[5]).or_default().extend([76, 77]);
        // Les rappels info et retour ont leur propre routage (research/98-b6).
        let back = rows.get(35)?;
        if back.len() != 30
            || back[5] != button[5]
            || back[6] != 78
            || back[20] != 79
            || back[27] != base[1]
            || rows[32][5] != 201
        {
            return None;
        }
        frames.entry(button[5]).or_default().extend([78, 79]);
        let close = rows.get(CLOSE_ROW)?;
        if close.len() != 30
            || close[0] != 1
            || close[5] != CLOSE_SHEET
            || close[6] != CLOSE_FRAME as i16
            || close[7] != -1
            || close[20] != CLOSE_PRESSED as i16
            || close[27] != base[1]
        {
            return None;
        }
        frames.entry(CLOSE_SHEET).or_default().push(CLOSE_PRESSED);
        let icons = std::rc::Rc::new(Sprite::load(cache, 0, &[22, 29, 50])?);
        let info_icons = market_info::Info::assets(cache, frames.get_mut(&201)?)?;
        let mut cards = Vec::new();
        let mut textures = BTreeMap::new();
        let mut animals = BTreeMap::new();
        // 005f1edc, première page sous le filtre de défilement du tutoriel.
        let anchors = [32, 37, 42, 51, 56, 61];
        let count = if free_level.is_some() {
            catalog.len()
        } else {
            anchors.len()
        };
        for (index, (model, offer)) in catalog.into_iter().take(count).enumerate() {
            let row = anchors[index % anchors.len()];
            let dy = (index / anchors.len() * 2) as f32 * f32::from(rows[32][3] - rows[9][3]);
            for j in 0..5 {
                let r = rows.get(row + j)?;
                let expected = &rows[32 + j];
                if r.len() != expected.len()
                    || r[0] != expected[0]
                    || r[5..7] != expected[5..7]
                    || r.last() != expected.last()
                {
                    return None;
                }
            }
            let animal = model.type_ == 0;
            let lock = if i32::from(offer.category as i16) > i32::from(level) {
                Some(
                    lang.get("MarketItemUnlockLevel")?
                        .replace("%i", &offer.category.to_string()),
                )
            } else {
                None
            };
            let title = lang.get(&model.loc_key)?.to_owned();
            validate(&title, font, font_header)?;
            let title = wrap(&title, f32::from(rows[96][5]), &card_font)?;
            let member = families.get(&model.name).copied();
            let value = if let Some(count) = member.and_then(FamilyOffer::count) {
                let setting = |key| settings.iter().find(|r| r.index == key).map(|r| r.value);
                free_nursery::member_cost(
                    offer,
                    count,
                    &[setting(798)?, setting(799)?, setting(800)?],
                )
            } else if section == 0 && model.name == initial.species() {
                initial.prices()[0]
            } else {
                i64::from(offer.price)
            };
            // 00502968 : offre `+0x6c` nul → format `\[22]%s` ; 00502978 : un
            // → `\[29]%s` ; sinon 0050302c → `\[50]%s`. Les trois clés sont
            // voisines dans le `.so` (ELF 0x155fbbe, 0x155fbc6, 0x155fbce).
            let icon = match offer.flags {
                0 => 22,
                1 => 29,
                _ => 50,
            };
            let price = CoinPrice::with_icon(icons.clone(), lang, value, icon, false)?;
            validate(&price.number, font, font_header)?;
            let info = market_info::Info::load(info_icons.clone(), model, lang)?;
            let baby = matches!(member, Some(FamilyOffer::Baby(_)));
            let (id, anim_index, pose) = if animal {
                animal_picture(model.v12c, model.v12e, baby)
            } else {
                (
                    model.sprite_id,
                    usize::from(model.anim),
                    usize::from(model.v136),
                )
            };
            let (mut header, picture) = if animal {
                let sprite = match animals.entry(id) {
                    std::collections::btree_map::Entry::Vacant(e) => {
                        e.insert(Sprite::animal(cache, id)?)
                    }
                    std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                };
                (sprite.header.clone(), sprite.texture.clone())
            } else {
                let file = reborn_formats::tables::sprite_archive(id)?;
                let stem = file.strip_suffix(".bin")?;
                let packed = stem.replacen('_', ".pak_", 1);
                let name = if cache.join("meta").join(&file).is_file() {
                    stem
                } else {
                    packed.as_str()
                };
                let header = load_header(cache, name)?;
                let picture = if let Some(t) = textures.get(name) {
                    Texture2D::clone(t)
                } else {
                    let t = load_texture(&cache.join(format!("textures/{name}.png")))?;
                    textures.insert(name.to_owned(), t.clone());
                    t
                };
                (header, picture)
            };
            let anim = header.anims.get(anim_index)?;
            if pose >= usize::from(anim.aframe_count) {
                return None;
            }
            let pack = model.type_ == 3 && model.subtype == 4;
            let frame = if pack {
                1
            } else {
                reborn_formats::bsprite::aframe_index(
                    header.aframes.get(usize::from(anim.first_aframe) + pose)?,
                )
            };
            let f = header.frames.get(frame)?;
            let size = vec2(rows[94][5] as f32, rows[94][6] as f32);
            let (rect, centered) = if f.rect_count >= 2 {
                let start: usize = header.frames[..frame]
                    .iter()
                    .map(|f| usize::from(f.rect_count))
                    .sum();
                (*header.rects.get(start + 1)?, true)
            } else {
                (f.bounds?, false)
            };
            if rect.w == 0 || rect.h == 0 {
                return None;
            }
            let scale = (size.x / rect.w as f32).min(size.y / rect.h as f32);
            let scale = if pack {
                1.
            } else if matches!(id, 101..=114 | 200..=216 | 1000..=1006) {
                scale.min(HD)
            } else {
                scale.min(1.)
            };
            let shift = if centered && !pack {
                vec2(
                    axis_shift(rect.x.into(), rect.w.into()),
                    axis_shift(rect.y.into(), rect.h.into()),
                ) * scale
            } else {
                Vec2::ZERO
            };
            if animal {
                let preview = header.frames.get_mut(frame)?;
                preview.first_fmodule = preview.first_fmodule.checked_add(1)?;
                preview.fmodule_count = preview.fmodule_count.checked_sub(1)?;
            }
            cards.push(Card {
                row,
                dy,
                picture,
                header,
                frame,
                scale,
                shift,
                title,
                order: if free_level.is_some() && lock.is_none() && placeable(model) {
                    // 004dcfd0, 00668864, 01658630, hors promotions. Le slot
                    // de la monnaie vient de `+0x6c` : 0 pièces, 1 glands,
                    // 3 cœurs (case 2 du portefeuille affiché).
                    let (slot, cost) = reborn_formats::shop::placement_cost(offer, 100.);
                    (cost == value)
                        .then(|| {
                            reborn_core::shop::displayed_balance_index(slot).map(|slot| Order {
                                name: model.name.clone(),
                                slot,
                                cost,
                            })
                        })
                        .flatten()
                } else {
                    None
                },
                // 004dcfd0 branche type 0 : le prix ordinaire est débité du
                // slot de la monnaie de l'offre (008087d0 / 008085cc).
                currency: offer.flags,
                nest_times: [model.ints[1].into(), model.ints[2].into()],
                animal_order: if free_level.is_some()
                    && lock.is_none()
                    && model.type_ == 0
                    && value > 0
                {
                    reborn_core::shop::displayed_balance_index(offer.flags).map(|slot| Order {
                        name: model.name.clone(),
                        slot,
                        cost: value,
                    })
                } else {
                    None
                },
                #[cfg(test)]
                baby,
                lock,
                animal,
                info,
                price,
            });
        }
        if cards.iter().any(|c| c.lock.is_some()) {
            frames.entry(LOCK_SHEET).or_default().push(LOCK_FRAME);
        }
        let mut layers = BTreeMap::new();
        for (id, indices) in frames {
            layers.insert(id, load_sheet(cache, id, &indices)?);
        }
        if rows[93].len() != 30 || rows[93][27] != base[1] {
            return None;
        }
        let face = load_header(cache, "1_003")?;
        let heading = Labels {
            texture: load_font_texture(&cache.join("textures/1_003.png"), &face)?,
            advances: font_metrics(&face).0,
            header: face,
            texts: vec![lang.get("MessageHUD_Tools_Shop")?.to_owned()],
        };
        if !heading.texts[0].is_ascii() {
            return None;
        }
        validate(&heading.texts[0], &heading.font()?, &heading.header)?;
        // P19 static elements are sourced from 19_019. The former 19_013
        // overlay was the unrelated P13 inventory/collection panel.
        Some(Self {
            rows,
            cards,
            families,
            level: free_level,
            section,
            tabs,
            category_face,
            tab_start: Cell::new(None),
            breeding,
            scroll: 0.,
            last_y: None,
            categories,
            heading,
            balances,
            unlocked,
            marker,
            info_press: Cell::new(None),
            close_press: Cell::new(None),
            layers,
            press: Cell::new(None),
            balance_press: Cell::new(None),
        })
    }
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let root = if matches!(i, 134..=137 | 150..=152) {
            134
        } else {
            0
        };
        let x = i32::from(self.rows[root][2]);
        let row = &self.rows[i];
        let offset = if matches!(i, 32..=34|37..=39|42..=44|51..=53|56..=58|61..=63) {
            INITIAL_SCROLL
        } else {
            0.
        };
        vec2(
            f32::from(row[2]) + (x * w / 960 - x) as f32,
            f32::from(row[3]) + offset,
        )
    }
    fn clip(&self, i: usize, w: i32, unit: Vec2) {
        let p = self.pos(i, w) * unit;
        let r = &self.rows[i];
        let end = p + vec2(f32::from(r[5]), f32::from(r[6])) * unit;
        set_clip(Some((
            p.x as i32,
            p.y as i32,
            end.x as i32 - p.x as i32,
            end.y as i32 - p.y as i32,
        )));
    }
    fn draw_category(&self, screen: &LoadingScreen, view: Viewport, w: i32, i: usize, text: &str) {
        let Some(font) = self.category_face.font_with_map(screen.mapping.as_deref()) else {
            return;
        };
        let row = &self.rows[i];
        let scale = (f32::from(self.rows[173][5]) / font.line_width(text)).min(1.);
        let mut center = self.pos(i, w) + vec2(f32::from(row[5] >> 1), f32::from(row[6] >> 1));
        if i == 85 {
            let icon = &self.rows[172];
            if let (Some(bounds), Some((height, _))) = (
                self.layers[&icon[5]].bounds(icon[6] as usize, self.pos(172, w)),
                metrics(&self.category_face.header),
            ) {
                center.y = center.y.min(bounds.y - height * scale / 2.);
            }
        }
        center.y += baseline(&self.category_face.header, scale);
        text_layer(
            screen,
            view,
            &self.category_face.texture,
            &font,
            text,
            center,
            scale,
        );
    }
    fn in_row(&self, i: usize, p: Vec2, w: i32) -> bool {
        let at = self.pos(i, w);
        let row = &self.rows[i];
        Rect::new(at.x, at.y, row[5] as f32, row[6] as f32).contains(p)
    }
    fn section_at(&self, p: Vec2, w: i32) -> Option<i32> {
        if self.level.is_none() || self.breeding || !self.in_row(146, p, w) {
            return None;
        }
        let start = self.tab_start.take()?;
        let step = self.rows[85][3] - self.rows[84][3];
        let delta = start.y - p.y;
        let row = if delta.abs() >= f32::from(step >> 1) {
            let below = delta > 0.;
            return self
                .tabs
                .iter()
                .filter(|(i, _)| *i != 173 && ((*i > 86) == below))
                .min_by_key(|(i, _)| i.abs_diff(86))
                .map(|(_, id)| *id);
        } else {
            self.tabs.iter().find(|(i, _)| self.in_row(*i, p, w))?.0
        };
        self.tabs
            .iter()
            .find(|(i, _)| *i == row)
            .map(|(_, id)| *id)
            .filter(|id| *id != self.section)
    }
    fn hit(&self, p: Vec2, w: i32) -> bool {
        self.price_at(p, w).is_some()
    }
    fn balance_at(&self, p: Vec2, w: i32) -> Option<usize> {
        (135..=137).find(|&i| {
            let row = &self.rows[i];
            self.layers[&row[5]]
                .bounds(row[6] as usize, self.pos(i, w))
                .is_some_and(|b| b.contains(p))
        })
    }

    fn pressed_card(&self, w: i32) -> Option<usize> {
        self.press.get().and_then(|p| self.price_at(p, w))
    }

    fn price_at(&self, p: Vec2, w: i32) -> Option<usize> {
        if !self.in_row(143, p, w) {
            return None;
        }
        self.visible_cards()
            .iter()
            .enumerate()
            .find_map(|(i, card)| {
                if card.lock.is_some() {
                    return None;
                }
                // Profil guidé : seule la première carte de la catégorie 0
                // (le bébé de l'habitat) répond. En boutique libre, les
                // animaux non verrouillés s'achètent (004dcfd0).
                let buyable = card.order.is_some()
                    || card.animal_order.is_some()
                    || (self.level.is_none() && self.section == 0 && i == 0);
                if !buyable {
                    return None;
                }
                let idx = card.row + 2;
                let row = &self.rows[idx];
                let b = self.layers[&row[5]].header.frames[row[6] as usize].bounds?;
                let at = self.pos(idx, w) + vec2(b.x as f32, b.y as f32 + card.dy + self.scroll);
                Rect::new(at.x, at.y, b.w as f32, b.h as f32)
                    .contains(p)
                    .then_some(i)
            })
    }
    /// La cible inclut le bord blanc, au-delà du disque rouge.
    pub(super) fn close_hit(&self, p: Vec2, w: i32) -> bool {
        // Bounds de l'anneau blanc (fiche 82, 63x65) : c'est le bouton visible.
        let ring = &self.rows[CLOSE_RING];
        let Some(b) = self.layers[&ring[5]].header.frames[ring[6] as usize].bounds else {
            return false;
        };
        disc_hit(
            vec2(b.x as f32, b.y as f32),
            vec2(b.w as f32, b.h as f32),
            (p - self.pos(CLOSE_RING, w)) / CLOSE_RING_SCALE,
        )
    }
    pub(super) fn validate_cards(&self, labels: &Labels, mapping: &[Option<u32>]) -> Option<()> {
        for c in &self.cards {
            c.info.validate(labels, mapping)?;
        }
        Some(())
    }
    #[cfg(test)]
    pub(super) fn test_orders(&self) -> impl Iterator<Item = &Order> {
        self.cards
            .iter()
            .filter(|c| c.lock.is_none())
            .filter_map(|c| c.order.as_ref())
    }
    #[cfg(test)]
    pub(super) fn test_price(&self, w: i32, locked: bool) -> Vec2 {
        self.cards
            .iter()
            .filter(|c| c.lock.is_some() == locked)
            .map(|c| self.pos(c.row + 2, w) + vec2(0., c.dy + self.scroll))
            .find(|&p| self.in_row(143, p, w))
            .unwrap()
    }
    #[cfg(test)]
    pub(super) fn check_section(&self, id: i32) -> usize {
        assert_eq!(self.section, id);
        assert!(self.cards.iter().all(|c| !c.title.is_empty()));
        self.cards.len()
    }
    #[cfg(test)]
    pub(super) fn check_scrolled_info(&self, w: i32) {
        assert!(self.scroll < 0.);
        let (index, card) = self
            .cards
            .iter()
            .enumerate()
            .find(|(i, c)| *i >= 6 && self.info_hit(c, self.info_center(c, w), w))
            .unwrap();
        let p = self.info_center(card, w);
        self.info_press.set(Some(index));
        assert!(matches!(self.release(p, w, 0), Release::Turn));
    }
    fn info_center(&self, card: &Card, w: i32) -> Vec2 {
        self.pos(card.info_row(), w) + vec2(3., INITIAL_SCROLL + card.dy + self.scroll)
    }
    pub(super) fn family_offer(&self, name: &str) -> Option<FamilyOffer> {
        self.families.get(name).copied()
    }
    fn visible_cards(&self) -> &[Card] {
        if self.breeding {
            &self.cards[..1]
        } else {
            &self.cards
        }
    }
    fn info_hit(&self, card: &Card, p: Vec2, w: i32) -> bool {
        if !card.animal || card.info.busy() {
            return false;
        }
        let i = card.info_row();
        let row = &self.rows[i];
        let at = self.info_center(card, w);
        let clip = self.pos(145, w);
        if at.y < clip.y || at.y > clip.y + f32::from(self.rows[145][6]) {
            return false;
        }
        let Some(b) = self.layers[&row[5]].header.frames[row[6] as usize].bounds else {
            return false;
        };
        let d = p - at - vec2(b.x as f32, b.y as f32);
        d.cmpge(Vec2::ZERO).all() && d.cmple(vec2(b.w as f32, b.h as f32)).all()
    }
    pub(super) fn release(&self, p: Vec2, w: i32, ms: u64) -> Release {
        self.balance_press.set(None);
        if let Some(section) = self.section_at(p, w) {
            return Release::Section(section);
        }
        if let Some(index) = self.info_press.take() {
            let card = &self.cards[index];
            self.press.set(None);
            if self.info_hit(card, p, w) {
                card.info.turn(ms);
                return Release::Turn;
            }
            return Release::Ignored;
        }
        if self.close_press.take() == Some(p) && self.close_hit(p, w) {
            return Release::Close;
        }
        let Some(start) = self.press.take() else {
            return Release::Ignored;
        };
        let Some(index) = self.price_at(p, w) else {
            return Release::Ignored;
        };
        if (self.level.is_none() && start != p) || self.price_at(start, w) != Some(index) {
            return Release::Ignored;
        }
        let card = &self.cards[index];
        if let Some(order) = card.order.clone() {
            return Release::Place(order);
        }
        if self.level.is_some() {
            if let Some(order) = card.animal_order.clone() {
                return Release::Animal(order, card.currency, card.nest_times);
            }
        }
        Release::Purchase
    }
    pub(super) fn draw(
        &self,
        screen: &LoadingScreen,
        hud: &Habitat,
        unit: Vec2,
        w: i32,
        ms: u64,
        view: Viewport,
    ) {
        // P19 shell and target card: table 19_019 (research/81, /83).
        let p = Vec2::from(mouse_position()) / unit;
        if hud.purchase_dialog().is_none() && is_mouse_button_pressed(MouseButton::Left) {
            let button = self
                .visible_cards()
                .iter()
                .position(|c| self.info_hit(c, p, w));
            self.info_press.set(button);
            let busy = self.cards.iter().any(|c| c.info.busy());
            let close = self.close_hit(p, w);
            self.close_press.set(close.then_some(p));
            self.press
                .set((button.is_none() && !busy && !close && self.hit(p, w)).then_some(p));
        } else if self.level.is_none() && self.press.get() != Some(p) {
            self.press.set(None);
        }

        let Some(font) = self.category_face.font_with_map(screen.mapping.as_deref()) else {
            return;
        };
        for &i in STATIC_ROWS {
            if i == 161 {
                self.clip(147, w, unit);
                for (i, text) in &self.categories {
                    if *i != 173 && !self.breeding {
                        self.draw_category(screen, view, w, *i, text);
                    }
                }
                set_clip(None);
            }
            if matches!(i, 32 | 34) {
                continue;
            }
            let row = &self.rows[i];
            let scale = static_scale(unit, w, row[28]);
            let frame = row[if self.balance_press.get() == Some(i) {
                20
            } else {
                6
            }];
            self.layers[&row[5]].draw(frame as usize, self.pos(i, w) * unit, scale);
        }

        if let Some(face) = self.balances.font() {
            for (i, text) in (150..=152).zip(&self.balances.texts) {
                let current;
                let text = if let Some(family) = hud.family.get().filter(|_| hud.page.is_some()) {
                    let Some(amount) =
                        coin_price::amount(&hud.quest_lang, hud.wallet(family)[i - 150])
                    else {
                        continue;
                    };
                    current = amount;
                    &current
                } else {
                    text
                };
                let row = &self.rows[i];
                let scale = (f32::from(row[5]) / face.line_width(text)).min(1.);
                let center = self.pos(i, w)
                    + vec2(
                        f32::from(row[5] >> 1),
                        f32::from(row[6] >> 1) + baseline(&self.balances.header, scale),
                    );
                text_layer(
                    screen,
                    view,
                    &self.balances.texture,
                    &face,
                    text,
                    center,
                    scale,
                );
            }
        }
        let reference = self.pos(93, w);
        let center = self.pos(94, w)
            + vec2(
                f32::from(self.rows[94][5] >> 1),
                f32::from(self.rows[94][6] >> 1),
            );
        let delta = center - reference;
        self.clip(145, w, unit);
        let pressed_card = self.pressed_card(w);
        for (index, card) in self.visible_cards().iter().enumerate() {
            let extra = vec2(0., card.dy + self.scroll);
            let anchor = self.pos(card.row + 1, w) + extra;
            if card.info.animate(&self.layers[&201], anchor, unit, ms) {
                continue;
            }
            for i in [card.row, card.row + 2] {
                // Le bouton vert de prix n'apparaît pas sur un article
                // verrouillé : le libellé et le cadenas prennent sa place.
                if i == card.row + 2 && !card_shows_price_button(card.lock.as_deref()) {
                    continue;
                }
                let row = &self.rows[i];
                let at = (self.pos(i, w) + extra) * unit;
                if i == card.row && card.lock.is_some() {
                    self.layers[&row[5]].draw_tinted(
                        row[6] as usize,
                        at,
                        unit,
                        Color::new(LOCK_VEIL[0], LOCK_VEIL[1], LOCK_VEIL[2], 1.),
                    );
                } else {
                    let pressed = i == card.row + 2 && pressed_card == Some(index);
                    self.layers[&row[5]].draw(row[if pressed { 20 } else { 6 }] as usize, at, unit);
                }
            }
            let back = card.info.back();
            if back {
                card.info.draw(
                    screen,
                    &hud.labels,
                    view,
                    unit,
                    anchor + vec2(0., delta.y),
                    self.rows[94][5],
                );
            } else {
                let origin = anchor + vec2(-delta.x, delta.y) + card.shift;
                let mut item = Item::new(
                    Content::Frame(
                        Atlas {
                            id: 2,
                            header: &card.header,
                        },
                        card.frame,
                    ),
                    origin.to_array(),
                );
                item.scale = [card.scale; 2];
                screen.paint(&compose(view, &[item]), [1.; 3], &card.picture);
            }
            // 00601aa8–00601bb0, 00790dc8 (research/104).
            let top = anchor + self.pos(96, w) - reference;
            let header = &self.category_face.header;
            let markers = &header.fmodules[header.frames[0].first_fmodule as usize..];
            let y = f32::from(markers[0].y);
            let height = f32::from(markers[1].y) - y;
            let leading = f32::from(markers[2].y) - f32::from(markers[1].y);
            // Titre bleu sur carte blanche ; blanc sur le voile bleu d'un
            // article verrouillé (capture de référence : pixels 255,255,255).
            let title_tint = if card.lock.is_some() {
                [1.; 3]
            } else {
                [34. / 255., 150. / 255., 201. / 255.]
            };
            for (line, text) in card.title.lines().enumerate() {
                let pen = top
                    + vec2(
                        f32::from(self.rows[96][5] >> 1)
                            - ((font.line_width(text) as i32) >> 1) as f32,
                        -y + line as f32 * (height + (leading * 0.5).trunc()),
                    );
                let title = Item::new(Content::Text(&font, text, Align::Left), pen.to_array());
                screen.paint(
                    &compose(view, &[title]),
                    title_tint,
                    &self.category_face.texture,
                );
            }
            // 00603e90, la référence X inclut le décalage de 005fb8fc.
            if let Some(lock) = &card.lock {
                let badge = self.pos(card.row, w) + extra + vec2(LOCK_DX, LOCK_DY);
                if let Some((sheet, frame)) = lock_badge(Some(lock)) {
                    if let Some(layer) = self.layers.get(&sheet) {
                        layer.draw(frame, badge * unit, unit * LOCK_SCALE);
                    }
                }
                let scale = (self.rows[112][5] as f32 / font.line_width(lock)).min(1.);
                let center = anchor + self.pos(99, w) - reference - vec2(3., 0.);
                text_layer(
                    screen,
                    view,
                    &self.category_face.texture,
                    &font,
                    lock,
                    center + vec2(0., baseline(&self.category_face.header, scale)),
                    scale,
                )
            } else {
                card.price.draw(
                    screen,
                    view,
                    &font,
                    anchor + self.pos(99, w) - reference - vec2(3., 0.),
                    hud.space,
                    Some(&self.category_face),
                );
            }
            if !card.animal {
                continue;
            }
            // 00608cb8, slot 3 normal, état +fa8 nul.
            let i = card.info_row();
            let info = self.info_center(card, w);
            let clip = self.pos(145, w);
            let extent = vec2(f32::from(self.rows[145][5]), f32::from(self.rows[145][6]));
            if info.cmpge(clip).all() && info.cmple(clip + extent).all() {
                let row = &self.rows[i];
                let frame = row[if self.info_press.get() == Some(index) {
                    20
                } else {
                    6
                }];
                self.layers[&row[5]].draw(frame as usize, info * unit, unit);
            }
            // 00606178–0060621c, fiche 113 et caractère 01719a90.
            if index == 0 && self.marker && !back {
                let r = &self.rows[113];
                let at = anchor + self.pos(113, w) - reference - vec2(3., 0.);
                self.layers[&r[5]].draw(r[6] as usize, at * unit, unit);
                if let Some(face) = self.balances.font() {
                    let pen = at + vec2(0., baseline(&self.balances.header, 1.));
                    let label = loading_text(&face, "!", pen.to_array());
                    screen.paint(&compose(view, &[label]), [1.; 3], &self.balances.texture);
                }
            }
        }
        set_clip(None);
        for (i, text) in &self.categories {
            if *i == 173 {
                self.draw_category(screen, view, w, *i, text);
            }
        }
        // 0x005a141c -> 0x004c2cd0 -> 0x004c8b48 : fiche 175, centrée (align 3),
        // y - 1, police 0x51f (1_005), couleur palette 1 (0x0053f910 cas 1).
        if let Some(face) = self.unlocked.font().filter(|_| !self.breeding) {
            let text = &self.unlocked.texts[0];
            let row = &self.rows[175];
            let center = self.pos(175, w)
                + vec2(
                    f32::from(row[5] >> 1),
                    f32::from(row[6] >> 1) - 1. + baseline(&self.unlocked.header, 1.),
                );
            let item = Item::new(Content::Text(&face, text, Align::Center), center.to_array());
            screen.paint(
                &compose(view, &[item]),
                [34. / 255., 150. / 255., 201. / 255.],
                &self.unlocked.texture,
            );
        }
        // 005c282c–005c2880, alignement 4 (origine gauche, haut).
        if let Some(face) = self.heading.font() {
            let text = &self.heading.texts[0];
            let scale = if text.len() <= 15 { 0.95 } else { 0.85 };
            let header = &self.heading.header;
            let y = header.fmodules[header.frames[0].first_fmodule as usize].y;
            let top = self.pos(138, w) - vec2(0., (f32::from(y) * scale).trunc());
            for (offset, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., [1.; 3], 1.)] {
                let mut label = Item::new(
                    Content::Text(&face, text, Align::Left),
                    (top + Vec2::splat(offset)).to_array(),
                );
                label.scale = [scale; 2];
                label.effect.alpha = alpha;
                screen.paint(&compose(view, &[label]), tint, &self.heading.texture);
            }
        }
        if hud.page.is_none() {
            let buttons = &hud.buttons;
            let h = &buttons.header;
            if let Some(t) = Timeline::new(h.anims[51], &h.aframes, h.frames.len(), DEFAULT_TICK_MS)
            {
                let pose = t.sample(ms, 0);
                let source = self.pos(32, w) - vec2(0., INITIAL_SCROLL) + vec2(15., 100.);
                let (origin, flags) = pose.placement(source.to_array(), [1.; 2], 1., 0);
                if let Some(frame) = pose.frame {
                    buttons.draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
                }
            }
        }
        // Dernier passage de P19 (research/240 §8) : découper la fiche 5
        // avant de poser l'anneau 82, dont les coins sont transparents.
        let frame = if self.close_press.get().is_some() {
            CLOSE_PRESSED
        } else {
            CLOSE_FRAME
        };
        let center = self.pos(CLOSE_ROW, w) * unit;
        // Le bord semi-transparent de 28_002 dépasse le trou de 18 u.
        // Prolonger la couleur du fond sous ce bord avec le disque inscrit
        // dans le FillRect de la frame courante (y compris pendant l'appui).
        let sprite = &self.layers[&CLOSE_SHEET];
        let first = sprite.header.frames[frame].first_fmodule as usize;
        let module = fmodule_index(&sprite.header.fmodules[first]);
        if let Module::FillRect { color, w, h } = sprite.header.modules[module] {
            let [a, r, g, b] = color.to_be_bytes();
            let size = unit * vec2(w as f32, h as f32) * 0.5;
            draw_ellipse(
                center.x,
                center.y,
                size.x,
                size.y,
                0.,
                Color::from_rgba(r, g, b, a),
            );
        }
        let radius = unit * CLOSE_RING_SCALE * CLOSE_RADIUS;
        for y in (center.y - radius.y).floor() as i32..(center.y + radius.y).ceil() as i32 {
            if let Some(span) = disc_span(center, radius, y) {
                set_clip(Some(span));
                sprite.draw(frame, center, unit);
            }
        }
        set_clip(None);
        let ring = &self.rows[CLOSE_RING];
        self.layers[&ring[5]].draw(
            ring[6] as usize,
            self.pos(CLOSE_RING, w) * unit,
            unit * CLOSE_RING_SCALE,
        );
    }
}

/// Le bouton vert de prix n'est dessiné que sur un article disponible.
fn card_shows_price_button(lock: Option<&str>) -> bool {
    lock.is_none()
}

/// Fiche et frame du cadenas, présentes seulement sur un article verrouillé.
fn lock_badge(lock: Option<&str>) -> Option<(i16, usize)> {
    lock.map(|_| (LOCK_SHEET, LOCK_FRAME))
}

// Test au centre des pixels, après mise à l'échelle indépendante des deux axes.
fn disc_span(center: Vec2, radius: Vec2, y: i32) -> Option<(i32, i32, i32, i32)> {
    let dy = (y as f32 + 0.5 - center.y) / radius.y;
    if dy.abs() > 1. {
        return None;
    }
    let half = radius.x * (1. - dy * dy).sqrt();
    let left = (center.x - half - 0.5).ceil() as i32;
    let right = (center.x + half - 0.5).floor() as i32;
    (left <= right).then_some((left, y, right - left + 1, 1))
}

fn disc_hit(offset: Vec2, size: Vec2, p: Vec2) -> bool {
    let center = offset + size * 0.5;
    let radius = size.x.min(size.y) * 0.5;
    let d = p - center;
    d.dot(d) <= radius * radius
}

// 00543434, recentrage du rectangle sélectionné.
pub(super) fn axis_shift(origin: i32, extent: i32) -> f32 {
    let half = extent >> 1;
    (if origin < 0 {
        -origin - half
    } else {
        origin + half
    }) as f32
}

// SAFETY: uniquement durant le dessin sur le thread macroquad, sans conserver
// de référence au contexte entre deux appels de rendu.
pub(super) fn set_clip(rect: Option<(i32, i32, i32, i32)>) {
    unsafe {
        macroquad::window::get_internal_gl().quad_gl.scissor(rect);
    }
}

#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn market_capture() {
    use macroquad::prelude::*;
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    let mut conf = crate::window_conf();
    conf.window_width = 1914;
    conf.window_height = 1048;
    conf.window_resizable = false;
    macroquad::Window::from_config(conf, async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        hud.family.set(None);
        hud.step = Stage::Market;
        assert!(hud.market.is_some());
        if std::env::var_os("REBORN_TEST_PRESSED").is_some() {
            hud.market
                .as_ref()
                .unwrap()
                .close_press
                .set(Some(Vec2::ZERO));
        }
        clear_background(BLACK);
        let size = [screen_width() as u32, screen_height() as u32];
        hud.draw(&screen, size, 1000, None);
        let image = get_screen_data();
        image.export_png(&path);
        // SHOP, capture 1914 × 1048 du 30 décembre. Traverser la jonction
        // au milieu de chaque montant blanc : le fond noir ne doit pas percer.
        assert_eq!(size, [1914, 1048]);
        for x in 1590..=1620 {
            assert_ne!(image.get_pixel(x, 110), BLACK, "jonction horizontale x={x}");
        }
        for y in 130..=160 {
            assert_ne!(image.get_pixel(1685, y), BLACK, "jonction verticale y={y}");
        }
        let market = hud.market.as_ref().unwrap();
        let w = (size[0] as f32 * REFERENCE_HEIGHT / size[1] as f32) as i32;
        let origin = market.pos(CLOSE_RING, w);
        assert!(market.close_hit(origin + vec2(36., 0.), w));
        assert!(!market.close_hit(origin + vec2(44., 0.), w));
    });
}

#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn market_tabs_capture() {
    use macroquad::prelude::*;
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut scene = screen.projection.take().unwrap();
        scene.passage.begin(0);
        scene.update_camera(0, Stage::Exhausted, false).unwrap();
        let mut family = scene.family().unwrap();
        family.stage = Stage::Exhausted;
        hud.family.set(Some(family));
        hud.step = Stage::Exhausted;
        hud.tutorial_over.set(true);
        let size = [screen_width() as u32, screen_height() as u32];
        let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as i32;
        let unit = vec2(
            screen_width() / width as f32,
            screen_height() / REFERENCE_HEIGHT,
        );
        let snapshot = |hud: &Habitat, name: &str| {
            clear_background(BLACK);
            hud.draw(&screen, size, 100000, None);
            get_screen_data().export_png(&format!("{root}/{name}.png"));
        };
        // Une famille complète disparaît sans transmettre son prix à sa voisine.
        hud.open_catalog(0, 1000).unwrap();
        let cards = &hud.market.as_ref().unwrap().cards;
        assert!(cards[0].baby && !cards[1].baby);
        let total = cards.len();
        let neighbor = (
            cards[1].title.clone(),
            cards[1].frame,
            cards[1].price.number.clone(),
        );
        let second = cards[1].animal_order.as_ref().unwrap().name.clone();
        hud.members.set(4);
        hud.open_catalog(0, 1000).unwrap();
        let cards = &hud.market.as_ref().unwrap().cards;
        assert_eq!(cards.len(), total - 1);
        assert!(!cards[0].baby);
        assert_eq!(
            (
                cards[0].title.clone(),
                cards[0].frame,
                cards[0].price.number.clone()
            ),
            neighbor
        );
        snapshot(&hud, "p19-famille-complete");
        // Même niveau, même onglet et aucune offre de bébé dans les deux cas.
        hud.other_members.borrow_mut().insert(second.clone(), 4);
        hud.open_catalog(0, 1000).unwrap();
        assert_eq!(hud.market.as_ref().unwrap().cards.len(), total - 2);
        hud.other_members.borrow_mut().remove(&second);
        hud.members.set(2);
        next_frame().await;
        for id in [0, 1, 2, 7, 10] {
            hud.open_catalog(id, 1000).expect("catégorie");
            snapshot(&hud, &format!("onglet-{id}"));
            let n = hud.market.as_ref().unwrap().cards.len();
            eprintln!("Catégorie {id} : {n} cartes");
        }
        // Achat d'un animal de la catégorie 0 : solde avant et après le clic.
        hud.open_catalog(0, 1000).unwrap();
        let before = hud.wallet(family);
        let membres = hud.members.get();
        eprintln!("Soldes avant achat : {before:?}, occupants {membres}");
        let cible = {
            let market = hud.market.as_ref().unwrap();
            market
                .cards
                .iter()
                .filter(|c| c.lock.is_none() && !c.baby)
                .filter_map(|c| {
                    let o = c.animal_order.as_ref()?;
                    let p = market.pos(c.row + 2, width) + vec2(0., c.dy + market.scroll);
                    market.in_row(143, p, width).then_some((o, p))
                })
                .find(|(o, _)| before[o.slot] >= o.cost)
                .map(|(o, p)| (o.clone(), p))
                .expect("animal achetable")
        };
        eprintln!("Achat essayé : {} ({})", cible.0.name, cible.0.cost);
        hud.menu_drag(cible.1, width, true);
        let market = hud.market.as_ref().unwrap();
        assert_eq!(market.pressed_card(width), market.price_at(cible.1, width));
        snapshot(&hud, "prix-appuye");
        hud.menu_drag(cible.1 + vec2(0., 10.), width, false);
        assert!(hud.market.as_ref().unwrap().pressed_card(width).is_none());
        assert!(hud.release_at(size, cible.1 * unit, 1000, None));
        assert!(hud.order.is_none());
        hud.open_catalog(0, 1000).unwrap();
        hud.market.as_mut().unwrap().drag(cible.1, width, true);
        assert!(hud.release_at(size, cible.1 * unit, 1000, None));
        // 004dcfd0 : l'achat enchaîne sur la pose de l'habitat, comme une
        // attraction.
        let order = hud.order.clone().expect("commande d'animal");
        hud.begin_purchase(&mut scene, 100000);
        assert!(scene.moving(), "aperçu de pose de l'animal");
        clear_background(BLACK);
        scene
            .draw(size, 100000, Stage::Exhausted, false, false, false, None)
            .unwrap();
        hud.draw_placement(
            size,
            scene.placement_top(width, 100000).unwrap(),
            true,
            scene.moving_road(),
        );
        get_screen_data().export_png(&format!("{root}/pose-animal.png"));
        hud.finish_placement(&mut scene, true, 100000);
        assert!(!scene.moving());
        let after = hud.wallet(family);
        eprintln!(
            "Soldes après achat : {after:?}, occupants {}",
            hud.members.get()
        );
        assert_eq!(after[order.slot], before[order.slot] - order.cost);
        assert_eq!(hud.members.get(), membres, "l'habitat acheté a sa famille");
        // 0070bdd0 : la famille de l'habitat acheté est dessinée.
        assert!(scene.has_family(), "famille de l'habitat acheté");
        let arrival = |scene: &crate::loading::village::Projection,
                       hud: &Habitat,
                       start: u64,
                       effect,
                       label: &str| {
            assert_eq!(scene.playing_adult(&order.name), None);
            let mut shown = false;
            for now in (start..start + 10000).step_by(50) {
                scene.sync_births(hud, now);
                scene.update_camera(now, Stage::Exhausted, false).unwrap();
                if let Some(active) = scene.playing_adult(&order.name) {
                    assert_eq!(active, effect);
                    if !shown {
                        shown = true;
                        clear_background(BLACK);
                        scene
                            .draw(size, now, Stage::Exhausted, false, false, false, None)
                            .unwrap();
                        get_screen_data().export_png(&format!("{root}/{label}-effet.png"));
                    }
                }
            }
            assert!(shown);
            assert_eq!(scene.playing_adult(&order.name), None);
            clear_background(BLACK);
            scene
                .draw(size, start + 10000, Stage::Exhausted, false, false, false, None)
                .unwrap();
            get_screen_data().export_png(&format!("{root}/{label}.png"));
        };
        arrival(&scene, &hud, 100000, 2, "village-animal");
        // Rachat sur le même onglet et au même niveau après la pose.
        let name = &order.name;
        assert_eq!(hud.other_members.borrow().get(name), Some(&1));
        assert_eq!(scene.animal_names().filter(|n| *n == name).count(), 1);
        assert!(scene.preview_order(&cache, name).is_none());
        hud.open_catalog(0, 2000).unwrap();
        let market = hud.market.as_ref().unwrap();
        assert_eq!(market.family_offer(name), Some(FamilyOffer::Companion));
        let card = &market.cards[market.price_at(cible.1, width).unwrap()];
        let mate = card.animal_order.clone().unwrap();
        assert_eq!(mate.name, *name);
        assert_eq!(mate.slot, order.slot);
        assert_eq!(
            card.price.number,
            coin_price::amount(&hud.quest_lang, mate.cost).unwrap()
        );
        snapshot(&hud, "compagnon-boutique");
        hud.menu_drag(cible.1, width, true);
        assert!(hud.release_at(size, cible.1 * unit, 2000, None));
        assert!(hud.order.is_none());
        hud.begin_purchase(&mut scene, 110000);
        assert!(!scene.moving());
        assert_eq!(scene.animal_names().filter(|n| *n == name).count(), 1);
        assert_eq!(hud.family_count(name), 2);
        assert_eq!(hud.members.get(), membres);
        assert_eq!(hud.wallet(family)[mate.slot], after[mate.slot] - mate.cost);
        let after = hud.wallet(family);
        arrival(&scene, &hud, 110000, 7, "compagnon-village");
        hud.open_catalog(0, 3000).unwrap();
        let market = hud.market.as_ref().unwrap();
        assert_eq!(market.family_offer(name), Some(FamilyOffer::Baby(2)));
        assert!(market.cards[market.price_at(cible.1, width).unwrap()].baby);
        // Spécial : un bâtiment (type 3, sous-type 0/1) suit la même pose.
        hud.open_catalog(7, 1000).unwrap();
        let special = {
            let market = hud.market.as_ref().unwrap();
            market
                .cards
                .iter()
                .filter(|c| c.lock.is_none())
                .filter_map(|c| {
                    let o = c.order.as_ref()?;
                    let p = market.pos(c.row + 2, width) + vec2(0., c.dy + market.scroll);
                    market.in_row(143, p, width).then_some((o.clone(), p))
                })
                .find(|(o, _)| after[o.slot] >= o.cost)
                .expect("bâtiment spécial achetable")
        };
        eprintln!(
            "Bâtiment spécial essayé : {} ({}, case {})",
            special.0.name, special.0.cost, special.0.slot
        );
        hud.market.as_mut().unwrap().drag(special.1, width, true);
        assert!(hud.release_at(size, special.1 * unit, 3000, None));
        assert!(hud.order.is_some(), "ordre de pose du bâtiment spécial");
        hud.begin_purchase(&mut scene, 100000);
        assert!(scene.moving(), "aperçu de pose du bâtiment spécial");
        hud.finish_placement(&mut scene, true, 200000);
        assert!(!scene.moving());
        let final_wallet = hud.wallet(family);
        assert_eq!(
            final_wallet[special.0.slot],
            after[special.0.slot] - special.0.cost
        );
        clear_background(BLACK);
        scene
            .draw(size, 200000, Stage::Exhausted, false, false, false, None)
            .unwrap();
        get_screen_data().export_png(&format!("{root}/village-special.png"));
        // Monnaie 3 (curseur Amis) : solde nul, l'achat est refusé.
        hud.open_catalog(10, 1000).unwrap();
        let celui = {
            let market = hud.market.as_ref().unwrap();
            market
                .cards
                .iter()
                .filter(|c| c.lock.is_none())
                .filter_map(|c| {
                    let o = c.animal_order.as_ref()?;
                    let p = market.pos(c.row + 2, width) + vec2(0., c.dy + market.scroll);
                    market.in_row(143, p, width).then_some((o.clone(), p))
                })
                .next()
        };
        if let Some((o, p)) = celui {
            eprintln!(
                "Achat Amis essayé : {} ({}, case {})",
                o.name, o.cost, o.slot
            );
            hud.market.as_mut().unwrap().drag(p, width, true);
            assert!(hud.release_at(size, p * unit, 2000, None));
            assert!(hud.order.is_none(), "fonds insuffisants");
            assert_eq!(hud.wallet(family), final_wallet, "fonds insuffisants");
        }
    });
}

#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn market_repurchase_with_three_members() {
    use macroquad::prelude::*;
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut scene = screen.projection.take().unwrap();
        scene.passage.begin(0);
        scene.update_camera(0, Stage::Tools, false);
        assert!(hud.debug_play_tutorial(&mut scene, 0));
        let family = hud.family.get().unwrap();
        let name = family.species();
        let now = hud.step_started.get() + 10000;
        hud.sync_animals(&scene);
        assert_eq!(hud.family_count(name), 3);
        assert_eq!(scene.animal_names().filter(|n| *n == name).count(), 1);
        let size = [screen_width() as u32, screen_height() as u32];
        let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as i32;
        let unit = vec2(
            screen_width() / width as f32,
            screen_height() / REFERENCE_HEIGHT,
        );
        let capture = |hud: &Habitat, scene: &crate::loading::village::Projection, label: &str| {
            clear_background(BLACK);
            scene.sync_births(hud, now);
            scene.update_camera(now, Stage::Exhausted, false).unwrap();
            scene
                .draw(size, now, Stage::Exhausted, false, false, false, None)
                .unwrap();
            hud.draw(&screen, size, now + 1000, None);
            get_screen_data().export_png(&format!("{root}/{label}.png"));
        };
        capture(&hud, &scene, "village-avant");
        hud.open_catalog(0, now).unwrap();
        capture(&hud, &scene, "boutique-avant");
        let market = hud.market.as_ref().unwrap();
        let card = &market.cards[0];
        let order = card.animal_order.clone().unwrap();
        let (currency, times) = (card.currency, card.nest_times);
        assert!(card.baby);
        assert_eq!(order.name, name);
        assert_eq!(order.cost, hud.next_baby_price().unwrap());
        assert_eq!(
            card.price.number,
            coin_price::amount(&hud.quest_lang, order.cost).unwrap()
        );
        let p = market.pos(card.row + 2, width) + vec2(0., card.dy + market.scroll);
        let before = hud.wallet(family);
        hud.menu_drag(p, width, true);
        assert!(hud.release_at(size, p * unit, now, None));
        hud.begin_purchase(&mut scene, now);
        assert!(matches!(hud.page, Some(DrawerPage::Nursery)));
        assert!(!scene.moving() && hud.order.is_none());
        let after = hud.wallet(family);
        assert_eq!(after[order.slot], before[order.slot] - order.cost);
        assert_eq!(hud.family_count(name), 3);
        assert_eq!(hud.visible_babies(name), 1);
        assert_eq!(scene.animal_names().filter(|n| *n == name).count(), 1);
        assert_eq!(
            hud.nursery
                .borrow()
                .slots()
                .iter()
                .filter(|s| s.species == name)
                .count(),
            1
        );
        capture(&hud, &scene, "nurserie-apres");
        hud.page = None;
        capture(&hud, &scene, "village-apres");
        // Une ancienne carte ne peut ni redébiter ni remplacer le nid.
        let eggs = hud.nursery.borrow().to_plaintext();
        hud.buy_animal(order.clone(), currency, times, now);
        assert_eq!(hud.nursery.borrow().to_plaintext(), eggs);
        assert_eq!(hud.wallet(family), after);
        assert!(hud.order.is_none());
        hud.nest_dialog = None;
        // 004e1838 → 004e2368 : l'œuf en incubation (006704f8) refuse le second
        // achat depuis la fiche 3 de P6, ouvre P30 (004cc148) et y pose la
        // demande d'accélération (00671f6c) sur le nid de l'espèce.
        hud.page = None;
        let models = reborn_formats::tables::parse_elements(
            &std::fs::read(cache.join("tables/21_001.bin")).unwrap(),
        )
        .unwrap();
        let model = models.iter().find(|m| m.name == name).unwrap();
        assert!(hud.select_family(model).is_some());
        assert_eq!(hud.village_egg(name).map(|(_, state)| state), Some(2));
        let eggs = hud.nursery.borrow().to_plaintext();
        let before_click = hud.wallet(family);
        let nest = hud.village_egg(name).unwrap().0;
        assert!(hud.buy_selected(now));
        assert_eq!(hud.wallet(family), before_click);
        assert_eq!(hud.nursery.borrow().to_plaintext(), eggs);
        assert!(matches!(hud.page, Some(DrawerPage::Nursery)));
        assert_eq!(hud.nest_index.get(), nest);
        assert!(matches!(
            hud.nest_dialog,
            Some(free_nursery::Dialog::Instant)
        ));
        // L'appelant retire la sélection de l'habitat comme après un achat :
        // en revenant au village, la fiche de l'habitat n'est plus ouverte.
        scene.select_action(false);
        assert_eq!(scene.selected_habitat(), None);
        hud.page = None;
        capture(&hud, &scene, "village-sans-fiche");
        hud.page = Some(DrawerPage::Nursery);
        hud.nest_dialog = None;
        // Capture de contrôle : fiche 3 de P6 pendant l'incubation.
        if let Ok(root) = std::env::var("REBORN_TEST_CAPTURE") {
            clear_background(BLACK);
            scene.select_initial_for_test(now);
            scene.sync_births(&hud, now);
            scene.update_camera(now, Stage::Exhausted, false).unwrap();
            scene
                .draw(size, now, Stage::Exhausted, false, false, false, None)
                .unwrap();
            // P6 de l'habitat sélectionné (`screen.projection` est vidé ici).
            let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
            let view = Viewport::new([w, 640], size).unwrap();
            let unit = vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT);
            hud.selected_family
                .as_ref()
                .unwrap()
                .panel
                .draw(&hud, &screen, unit, w as i32, now, view);
            get_screen_data().export_png(&format!("{root}/p6-oeuf.png"));
        }
        // Après l'éclosion (place_egg, 0067172c), le nid est libre et l'achat
        // redevient possible.
        let mut file = reborn_formats::breeding::BreedingFile::parse(&eggs).unwrap();
        let freed = file.slots.iter_mut().find(|s| s.species == name).unwrap();
        freed.species.clear();
        freed.baby_id = -1;
        freed.parent_a = -1;
        freed.parent_b = -1;
        freed.state = 1;
        *hud.nursery.borrow_mut() = reborn_core::breeding::Nursery::new(file);
        assert!(hud.buy_selected(now + 1));
        let after_hatch = hud.wallet(family);
        assert_eq!(
            after_hatch[order.slot],
            before_click[order.slot] - order.cost
        );
        assert_eq!(
            hud.nursery
                .borrow()
                .slots()
                .iter()
                .filter(|s| s.species == name)
                .count(),
            1
        );
        hud.page = None;
        hud.nest_dialog = None;
        hud.open_catalog(0, now).unwrap();
        assert!(hud
            .market
            .as_ref()
            .unwrap()
            .cards
            .iter()
            .all(|c| c.animal_order.as_ref().is_none_or(|o| o.name != name)));
        capture(&hud, &scene, "boutique-apres");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Bounds imaginaires carrés : le coin du rectangle reste hors du disque.
    #[test]
    fn la_zone_de_la_croix_suit_le_disque() {
        let offset = vec2(-22., -22.);
        let size = vec2(44., 44.);
        assert!(disc_hit(offset, size, vec2(0., 0.)));
        assert!(disc_hit(offset, size, vec2(15., 15.)));
        assert!(disc_hit(offset, size, vec2(-21., 0.)));
        assert!(!disc_hit(offset, size, vec2(20., 20.)));
        assert!(!disc_hit(offset, size, vec2(23., 0.)));
    }

    #[test]
    fn snow_stretches_but_rocks_keep_their_width() {
        let unit = vec2(2., 2.);
        assert_eq!(static_scale(unit, 1152, 3), vec2(2.4, 2.));
        assert_eq!(static_scale(unit, 1152, 0), unit);
        assert_eq!(static_scale(unit, 960, 3), unit);
    }

    #[test]
    fn le_masque_suit_le_centre_des_pixels() {
        let center = vec2(41.25, 30.75);
        let radius = vec2(2., 1.5) * CLOSE_RADIUS;
        for y in 0..60 {
            let span = disc_span(center, radius, y);
            for x in 0..80 {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                assert_eq!(
                    span.is_some_and(|(left, _, width, _)| (left..left + width).contains(&x)),
                    ((p - center) / radius).length_squared() <= 1.
                );
            }
        }
    }

    #[test]
    fn le_cadenas_ne_marque_que_les_articles_verrouilles() {
        assert_eq!(lock_badge(Some("Niveau 9")), Some((4, 280)));
        assert_eq!(lock_badge(None), None);
        // Le bouton vert de prix disparaît sur un article verrouillé.
        assert!(!card_shows_price_button(Some("Niveau 9")));
        assert!(card_shows_price_button(None));
        // Planche 4 = 24_004, frame 280 = module 263 (cadenas 70x80).
        assert_eq!(LOCK_SHEET, 4);
        assert_eq!(LOCK_FRAME, 280);
        assert!((LOCK_SCALE - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn la_croix_reste_hors_du_panneau_et_au_dessus() {
        // Fiche 5 : x 919, y 52, parent 95 ; la racine 134..=137 ne
        // s'applique pas, et le panneau s'arrête avant la croix.
        assert_eq!(CLOSE_ROW, 5);
        assert_eq!(CLOSE_SHEET, 200);
        assert_eq!(CLOSE_FRAME, 12);
        assert!(!STATIC_ROWS.contains(&CLOSE_ROW));
        assert!(!STATIC_ROWS.contains(&CLOSE_RING));
    }

    /// Capture de contrôle du catalogue libre au niveau 1 (section 2,
    /// décorations) : les articles verrouillés portent le cadenas.
    ///
    /// REBORN_TEST_CACHE=<cache> REBORN_TEST_CAPTURE=/tmp/market-locked.png \
    ///   cargo test --locked -p reborn-app market_locked_capture -- --ignored
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn market_locked_capture() {
        use macroquad::prelude::*;
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
        let mut conf = crate::window_conf();
        conf.window_width = 1280;
        conf.window_height = 720;
        conf.window_resizable = false;
        macroquad::Window::from_config(conf, async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            let mut hud = screen.preview.take().unwrap();
            let family = screen.projection.as_ref().unwrap().family().unwrap();
            let lang = hud.quest_lang.clone();
            hud.family.set(Some(family));
            hud.page = Some(DrawerPage::Market);
            // Les animaux bonus de collection restent hors du catalogue
            // libre au niveau 1 (006c3e60 -> 006c40c4).
            let collections = reborn_formats::collections::parse_collections(
                &std::fs::read(cache.join("tables/21_012.bin")).unwrap(),
            )
            .unwrap();
            let bonuses: Vec<String> = collections
                .iter()
                .filter(|d| !d.bonus.is_empty())
                .map(|d| d.bonus.clone())
                .collect();
            assert!(!bonuses.is_empty());
            let models = reborn_formats::tables::parse_elements(
                &std::fs::read(cache.join("tables/21_001.bin")).unwrap(),
            )
            .unwrap();
            let offers = reborn_formats::tables::parse_shop_entries(
                &std::fs::read(cache.join("tables/21_002.bin")).unwrap(),
            )
            .unwrap();
            let settings = reborn_formats::tables::parse_indexed_floats(
                &std::fs::read(cache.join("tables/21_000.bin")).unwrap(),
            )
            .unwrap();
            let allow = |name: &str| !bonuses.iter().any(|b| b == name);
            let filtered =
                reborn_core::shop::market_catalog(&models, &offers, &settings, 1, 0, &allow)
                    .unwrap();
            assert!(filtered
                .iter()
                .all(|(m, _)| !bonuses.iter().any(|b| b == &m.name)));
            let unfiltered =
                reborn_core::shop::market_catalog(&models, &offers, &settings, 1, 0, &|_| true)
                    .unwrap();
            assert!(unfiltered
                .iter()
                .any(|(m, _)| bonuses.iter().any(|b| b == &m.name)));
            let market = hud.market.as_mut().unwrap();
            assert!(market
                .open(&cache, &lang, family, 1, 2, &[], Families::new())
                .is_some());
            let locked = market
                .cards
                .iter()
                .position(|c| c.lock.is_some())
                .expect("au moins un article verrouillé");
            assert!(market.cards.iter().any(|c| c.lock.is_none()));
            let anchors = [32usize, 37, 42, 51, 56, 61];
            let anchor = anchors[locked % anchors.len()];
            let dy = market.cards[locked].dy;
            market.scroll = 300. - (market.pos(anchor, 960).y + dy);
            clear_background(BLACK);
            let size = [screen_width() as u32, screen_height() as u32];
            hud.draw(&screen, size, 1000, None);
            get_screen_data().export_png(&path);
        });
    }

    /// Contrôle des 36 animaux d'événement fusionnés depuis le pack 2015
    /// (`reborn-import --animaux-2015`, voir `research/267-animaux-2015.md`).
    ///
    /// REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
    ///   cargo test --locked -p reborn-app animaux_2015_fusion -- --ignored --nocapture
    #[test]
    #[ignore = "cache privé requis"]
    fn animaux_2015_fusion() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let models = reborn_formats::tables::parse_elements(
            &std::fs::read(cache.join("tables/21_001.bin")).unwrap(),
        )
        .unwrap();
        let offers = reborn_formats::tables::parse_shop_entries(
            &std::fs::read(cache.join("tables/21_002.bin")).unwrap(),
        )
        .unwrap();
        let settings = reborn_formats::tables::parse_indexed_floats(
            &std::fs::read(cache.join("tables/21_000.bin")).unwrap(),
        )
        .unwrap();
        // 253 familles animales : le maximum publié par la liste serveur du
        // 24 août 2015 (iris-config, research/266 §2).
        let animals: Vec<_> = models
            .iter()
            .filter(|m| m.name.starts_with("ani_"))
            .collect();
        assert_eq!(animals.len(), 253);
        let evenement: Vec<_> = animals
            .iter()
            .filter(|m| m.b60 != 0 || m.flags_a[3] != 0)
            .collect();
        assert_eq!(evenement.len(), 137, "101 déjà là + 36 fusionnés");
        // Chacun a son offre 21_002 : prix, monnaie, seuil 0.
        let mut avec_offre = 0;
        for animal in &evenement {
            let Some(offer) = offers.iter().find(|o| o.name == animal.name) else {
                // 8 animaux de 3.6.9a n'ont aucune offre (dont les 5 de
                // collection) : ils restent hors boutique.
                continue;
            };
            assert!(offer.price > 0, "{} sans prix", animal.name);
            assert!(
                offer.flags == 0 || offer.flags == 1,
                "{} : monnaie",
                animal.name
            );
            assert_eq!(offer.category, 0, "{} : niveau requis", animal.name);
            avec_offre += 1;
        }
        assert_eq!(avec_offre, 129);
        // Planche `46_008.bin` : les anims 8, 19, 21, 32, 33, 36, 37 et 38
        // existent dans la planche du 3.6.9a (39 animations, indices 0 à 38).
        let meta = std::fs::read(cache.join("meta/46_008.bin"));
        if let Ok(meta) = meta {
            let header = reborn_formats::parse_bsprite_header(&meta).unwrap();
            for anim in [8usize, 19, 21, 32, 33, 36, 37, 38] {
                let entry = header.anims.get(anim).expect("animation de la planche");
                assert!(entry.aframe_count > 0, "anim {anim} vide");
            }
        }
        // P19 hors événement : le filtre 006aea64 écarte ces animaux (+0x61
        // saisonnier, +0x63 promotionnel), comme 56 animaux de 3.6.9a.
        let visible =
            reborn_core::shop::market_catalog(&models, &offers, &settings, 1, 0, &|_| true)
                .unwrap();
        assert!(!visible.iter().any(|(m, _)| m.b60 != 0 || m.flags_a[3] != 0));
    }
}

#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn market_funds_and_social_family() {
    use free_nursery::Refusal;
    use macroquad::prelude::*;
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut scene = screen.projection.take().unwrap();
        scene.passage.begin(0);
        scene.update_camera(0, Stage::Tools, false);
        assert!(hud.debug_play_tutorial(&mut scene, 0));
        let family = hud.family.get().unwrap();
        let now = hud.step_started.get() + 10000;
        scene.update_camera(now, Stage::Exhausted, false).unwrap();
        let size = [screen_width() as u32, screen_height() as u32];
        let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as i32;
        let unit = vec2(
            screen_width() / width as f32,
            screen_height() / REFERENCE_HEIGHT,
        );
        let snap = |hud: &Habitat, label: &str| {
            clear_background(BLACK);
            hud.draw(&screen, size, now + 1000, None);
            get_screen_data().export_png(&format!("{root}/{label}.png"));
        };
        let click = |hud: &mut Habitat, p| {
            hud.menu_drag(p, width, true);
            assert!(hud.release_at(size, p * unit, now, None));
        };
        let before = hud.wallet(family);
        let eggs = hud.nursery.borrow().to_plaintext();
        for (slot, label) in ["manque-pieces", "manque-glands", "manque-coeurs"]
            .into_iter()
            .enumerate()
        {
            hud.open_catalog(if slot == 2 { 10 } else { 0 }, now)
                .unwrap();
            let market = hud.market.as_mut().unwrap();
            let (index, card) = market
                .cards
                .iter()
                .enumerate()
                .find(|(_, c)| c.animal_order.as_ref().is_some_and(|o| o.slot == slot))
                .unwrap();
            let order = card.animal_order.clone().unwrap();
            let target = market.pos(card.row + 2, width) + vec2(0., card.dy);
            if !market.in_row(143, target, width) {
                let start = market.pos(143, width) + vec2(1., 1.);
                market.drag(start, width, true);
                for i in 1..=market.cards.len() {
                    market.drag(start - vec2(0., 100. * i as f32), width, false);
                }
            }
            let at = target + vec2(0., market.scroll);
            assert_eq!(market.price_at(at, width), Some(index));
            hud.purchases[slot] += before[slot];
            click(&mut hud, at);
            let reason = [Refusal::Coins, Refusal::Acorns, Refusal::Hearts][slot](order.cost);
            assert_eq!(hud.purchase_dialog(), Some(reason));
            assert!(hud.order.is_none() && hud.pending_pair.is_none());
            assert_eq!(hud.wallet(family)[slot], 0);
            assert_eq!(hud.nursery.borrow().to_plaintext(), eggs);
            snap(&hud, label);
            hud.purchases[slot] -= before[slot];
            if slot != 2 {
                click(&mut hud, at);
                assert!(hud.purchase_dialog().is_none());
                assert!(hud.order.is_none());
                continue;
            }
            let cancel = hud.nursery_panel.as_ref().unwrap().dialog_button(6, width);
            click(&mut hud, cancel);
            assert!(hud.purchase_dialog().is_none());
            assert_eq!(hud.wallet(family), before);
            click(&mut hud, at);
            let confirm = hud.nursery_panel.as_ref().unwrap().dialog_button(7, width);
            click(&mut hud, confirm);
            assert_eq!(hud.purchase_dialog(), Some(Refusal::SocialLocked));
            assert!(hud.page.is_none());
            click(&mut hud, at);
            hud.open_catalog(10, now).unwrap();
            let market = hud.market.as_mut().unwrap();
            let start = market.pos(143, width) + vec2(1., 1.);
            market.drag(start, width, true);
            for i in 1..=market.cards.len() {
                market.drag(start - vec2(0., 100. * i as f32), width, false);
            }
            assert_eq!(market.price_at(at, width), Some(index));
            crate::debug_menu::force(|s| s.hearts = order.cost);
            click(&mut hud, at);
            assert_eq!(hud.order.as_ref().unwrap().name, order.name);
            hud.begin_purchase(&mut scene, now);
            assert!(scene.moving());
            hud.finish_placement(&mut scene, true, now);
            assert!(!scene.moving());
            assert_eq!(hud.wallet(family), before);
            for t in (now..now + 5000).step_by(50) {
                scene.sync_births(&hud, t);
            }
            let model = scene.select_species_for_test(&order.name);
            for count in [1, 2] {
                hud.select_family(&model).unwrap();
                assert_eq!(hud.family_count(&order.name), count);
                assert!(!hud.buy_selected(now + 5000));
                let Some(Refusal::Hearts(cost)) = hud.purchase_dialog() else {
                    panic!("refus P6")
                };
                assert_eq!(hud.wallet(family), before);
                snap(&hud, &format!("p6-manque-{count}"));
                click(&mut hud, cancel);
                crate::debug_menu::force(|s| s.hearts += cost);
                assert!(hud.buy_selected(now + 5000));
                if count == 1 {
                    scene.join_selected_pair(now + 5000);
                    let mut seen = false;
                    for t in (now + 5000..now + 10000).step_by(50) {
                        scene.sync_births(&hud, t);
                        seen |= scene.playing_adult(&order.name) == Some(7);
                    }
                    assert!(seen);
                }
                assert_eq!(hud.wallet(family), before);
            }
            assert!(matches!(hud.page, Some(DrawerPage::Nursery)));
            assert_eq!(
                hud.nursery
                    .borrow()
                    .slots()
                    .iter()
                    .filter(|s| s.species == order.name)
                    .count(),
                1
            );
            assert_eq!(scene.animal_names().filter(|n| *n == order.name).count(), 1);
            snap(&hud, "nid-ami");
        }
        crate::debug_menu::reset();
    });
}

/// Reproduction du parcours du propriétaire (Q, 2 janvier 2027) : au niveau 4,
/// acheter et poser le paléothère (palier 4), puis acheter l'oiseau à gros bec
/// (`ani_gastornis`, 3 000 pièces) dans la boutique. La commande doit armer,
/// afficher l'aperçu de pose, débiter 3 000 pièces et poser l'habitat.
///
/// Avant le correctif de `prepare_building` (drapeaux `0x20` des modules
/// `Image` de l'animation 9 de `46_008`), le clic ne faisait que l'animation
/// du bouton : `preview_order` rendait `None` et la commande était abandonnée.
///
/// REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
///   cargo test --locked -p reborn-app achat_gastornis_apres_palaeotherium -- --ignored --nocapture
#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn achat_gastornis_apres_palaeotherium() {
    use macroquad::prelude::*;
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut scene = screen.projection.take().unwrap();
        scene.passage.begin(0);
        scene.update_camera(0, Stage::Tools, false);
        assert!(hud.debug_play_tutorial(&mut scene, 0));
        let family = hud.family.get().unwrap();
        let now = hud.step_started.get() + 10_000;
        scene.update_camera(now, Stage::Exhausted, false).unwrap();
        let size = [screen_width() as u32, screen_height() as u32];
        let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as i32;
        let unit = vec2(
            screen_width() / width as f32,
            screen_height() / REFERENCE_HEIGHT,
        );
        crate::debug_menu::force(|s| {
            s.coins = 100_000;
            s.acorns = 1_000;
        });
        fn center_of(market: &Market, card: &Card, width: i32) -> Vec2 {
            let row = card.row + 2;
            let r = &market.rows[row];
            let b = market.layers[&r[5]].header.frames[r[6] as usize]
                .bounds
                .expect("bornes du bouton de prix");
            let at = market.pos(row, width) + vec2(0., card.dy + market.scroll);
            at + vec2(
                f32::from(b.x) + f32::from(b.w) * 0.5,
                f32::from(b.y) + f32::from(b.h) * 0.5,
            )
        }
        // Au niveau 2, l'oiseau à gros bec reste verrouillé (palier 3).
        hud.set_level_for_test(2);
        hud.open_catalog(0, now).unwrap();
        {
            let market = hud.market.as_ref().unwrap();
            let (_, card) = market
                .cards
                .iter()
                .enumerate()
                .find(|(_, c)| c.title.contains("gros bec") || c.title.contains("Beaky"))
                .expect("carte gastornis au niveau 2");
            assert!(card.lock.is_some(), "palier 3 non atteint");
            assert!(card.animal_order.is_none());
        }
        // Niveau 4 : acheter et poser le paléothère (palier 4).
        hud.set_level_for_test(4);
        hud.open_catalog(0, now).unwrap();
        {
            let market = hud.market.as_mut().unwrap();
            let start = market.pos(143, width) + vec2(1., 1.);
            market.drag(start, width, true);
            for i in 1..=3 {
                market.drag(start - vec2(0., 100. * i as f32), width, false);
            }
        }
        let first_center = {
            let market = hud.market.as_ref().unwrap();
            let (_, card) = market
                .cards
                .iter()
                .enumerate()
                .find(|(_, c)| {
                    c.animal_order
                        .as_ref()
                        .is_some_and(|o| o.name == "ani_palaeotherium")
                })
                .expect("carte paléothère au niveau 4");
            center_of(market, card, width)
        };
        hud.menu_drag(first_center, width, true);
        assert!(hud.release_at(size, first_center * unit, now, None));
        assert!(hud.order.is_some(), "commande paléothère armée");
        hud.begin_purchase(&mut scene, now);
        assert!(scene.moving(), "aperçu de pose du paléothère");
        hud.finish_placement(&mut scene, true, now);
        assert!(!scene.moving());
        let before = hud.wallet(family);
        assert!(scene.animal_names().any(|n| n == "ani_palaeotherium"));

        // Réouvrir la boutique et acheter l'oiseau à gros bec.
        hud.open_catalog(0, now).unwrap();
        let gastornis_center = {
            let market = hud.market.as_ref().unwrap();
            let (_, card) = market
                .cards
                .iter()
                .enumerate()
                .find(|(_, c)| {
                    c.animal_order
                        .as_ref()
                        .is_some_and(|o| o.name == "ani_gastornis")
                })
                .expect("carte gastornis au niveau 4");
            assert!(card.lock.is_none());
            center_of(market, card, width)
        };
        hud.menu_drag(gastornis_center, width, true);
        assert!(hud.release_at(size, gastornis_center * unit, now, None));
        let order = hud.order.clone().expect("commande gastornis armée");
        assert_eq!(order.name, "ani_gastornis");
        assert_eq!(order.cost, 3000);
        hud.begin_purchase(&mut scene, now);
        assert!(scene.moving(), "aperçu de pose de l'oiseau à gros bec");
        hud.finish_placement(&mut scene, true, now);
        assert!(!scene.moving());
        assert!(scene.animal_names().any(|n| n == "ani_gastornis"));
        let after = hud.wallet(family);
        assert_eq!(after[order.slot], before[order.slot] - order.cost);
        crate::debug_menu::reset();
    });
}
