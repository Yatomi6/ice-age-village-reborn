//! Contrôle isolé P19, branche sans défilement. Voir research/81.
use super::*;
#[path = "market_info.rs"]
mod market_info;
use std::{cell::Cell, collections::BTreeMap};

// 0055e500, 19_019 au repos. Les lecteurs dynamiques restent séparés.
const STATIC_ROWS: &[usize] = &[
    2, 4, 5, 32, 34, 83, 134, 135, 136, 137, 161, 162, 163, 170, 171, 172, 231,
];

// 00494594–004945ac, UI+848 au premier affichage.
const INITIAL_SCROLL: f32 = 50.;

pub(super) enum Release {
    Ignored,
    Turn,
    Purchase,
}

pub(super) struct Market {
    rows: Vec<Vec<i16>>,
    layers: BTreeMap<i16, Sprite>,
    press: Cell<Option<Vec2>>,
    picture: Texture2D,
    header: BspriteHeader,
    frame: usize,
    scale: f32,
    shift: Vec2,
    title: String,
    pub(super) category: String,
    heading: Labels,
    balances: Labels,
    marker: bool,
    pub(super) info: market_info::Info,
    info_press: Cell<bool>,

    price: CoinPrice,
}

impl Market {
    pub(super) fn load(
        cache: &Path,
        model: &reborn_formats::tables::ElementDef,
        lang: &LoadedLang,
        title: &str,
        font: &Font,
        price: CoinPrice,
        initial: FirstFamily,
    ) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_019.bin")).ok()?)?;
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
        let marker = initial.market_marker(FRESH_LEVEL, true);
        if marker {
            let r = rows.get(113)?;
            if model.flag143 != 0 || r.len() != 30 || r[0] != 1 || r[27] != base[1] {
                return None;
            }
            frames
                .entry(r[5])
                .or_default()
                .push(usize::try_from(r[6]).ok()?);
            validate("!", &balances.font()?, &balances.header)?;
        }
        for &i in STATIC_ROWS {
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
            let frame = usize::try_from(r[6]).ok()?;
            frames.entry(r[5]).or_default().push(frame);
        }
        // 005fc818 → 005fcb34, profil standard décrit en research/89.
        if model.type_ != 0 || model.v12c != 100 {
            return None;
        }
        for i in [33, 94, 96, 99, 138, 145, 173] {
            let r = rows.get(i)?;
            if r.len() != 16 || r[0] != 7 || r[11] != base[1] || r[5] <= 0 || r[6] <= 0 {
                return None;
            }
        }
        // 0049541c → 00494468, profil type 0 et offre standard.
        let category = lang.get("Mainstore_category_animals")?.to_owned();
        if rows[173][7] != 1 || font.line_width(&category) <= 0. {
            return None;
        }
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
        let info = market_info::Info::load(cache, model, lang, frames.get_mut(&201)?)?;
        let mut layers = BTreeMap::new();
        for (id, indices) in frames {
            layers.insert(id, Sprite::load(cache, id, &indices)?);
        }
        let reference = rows.get(93)?;
        if reference.len() != 30
            || reference[27] != base[1]
            || font.line_width(title) > f32::from(rows[96][5])
        {
            return None;
        }
        let file = reborn_formats::tables::sprite_archive(model.v12c)?;
        let name = file.strip_suffix(".bin")?;
        let mut header = load_header(cache, name)?;
        let picture = load_texture(&cache.join(format!("textures/{name}.png")))?;
        let anim = header.anims.get(usize::from(model.v12e) + 2)?;
        if anim.aframe_count == 0 {
            return None;
        }
        let frame = reborn_formats::bsprite::aframe_index(
            header.aframes.get(usize::from(anim.first_aframe))?,
        );
        if header.frames.get(frame)?.rect_count < 2 {
            return None;
        }
        let start: usize = header.frames[..frame]
            .iter()
            .map(|f| usize::from(f.rect_count))
            .sum();
        let rect = header.rects.get(start + 1)?;
        if rect.w == 0 || rect.h == 0 {
            return None;
        }
        let size = vec2(f32::from(rows[94][5]), f32::from(rows[94][6]));
        let scale = (size.x / rect.w as f32).min(size.y / rect.h as f32).min(1.);
        let shift = vec2(
            axis_shift(rect.x.into(), rect.w.into()),
            axis_shift(rect.y.into(), rect.h.into()),
        ) * scale;
        // UI+a21, 005fc958 et 0078c268. Cette feuille est privée à P19.
        let preview = header.frames.get_mut(frame)?;
        preview.first_fmodule = preview.first_fmodule.checked_add(1)?;
        preview.fmodule_count = preview.fmodule_count.checked_sub(1)?;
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
            picture,
            header,
            frame,
            scale,
            shift,
            title: title.to_owned(),
            category,
            heading,
            balances,
            marker,
            info,
            info_press: Cell::new(false),
            price,
            layers,
            press: Cell::new(None),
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
        let offset = if matches!(i, 32..=34) {
            INITIAL_SCROLL
        } else {
            0.
        };
        vec2(
            f32::from(row[2]) + (x * w / 960 - x) as f32,
            f32::from(row[3]) + offset,
        )
    }
    fn hit(&self, p: Vec2, w: i32) -> bool {
        let clip = &self.rows[143];
        let q = p - self.pos(143, w);
        if q.x < 0. || q.y < 0. || q.x > clip[5] as f32 || q.y > clip[6] as f32 {
            return false;
        }
        let row = &self.rows[34];
        let sprite = &self.layers[&row[5]];
        let Some(b) = sprite.header.frames[row[6] as usize].bounds else {
            return false;
        };
        let d = p - self.pos(34, w) - vec2(b.x as f32, b.y as f32);
        d.x >= 0. && d.y >= 0. && d.x <= b.w as f32 && d.y <= b.h as f32
    }
    fn info_row(&self) -> usize {
        if self.info.back() {
            35
        } else {
            36
        }
    }
    fn info_hit(&self, p: Vec2, w: i32) -> bool {
        if self.info.busy() {
            return false;
        }
        let i = self.info_row();
        let row = &self.rows[i];
        let at = self.pos(i, w) + vec2(3., INITIAL_SCROLL);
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
        if self.info_press.replace(false) {
            self.press.set(None);
            if self.info_hit(p, w) {
                self.info.turn(ms);
                return Release::Turn;
            }
            return Release::Ignored;
        }
        if self.press.take() == Some(p) && self.hit(p, w) {
            Release::Purchase
        } else {
            Release::Ignored
        }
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
        if is_mouse_button_pressed(MouseButton::Left) {
            let button = self.info_hit(p, w);
            self.info_press.set(button);
            let busy = self.info.busy();
            self.press
                .set((!button && !busy && self.hit(p, w)).then_some(p));
        } else if self.press.get() != Some(p) {
            self.press.set(None);
        }
        let anchor = self.pos(33, w);
        let mut turning = false;
        for &i in STATIC_ROWS {
            if i == 32 {
                turning = self.info.animate(&self.layers[&201], anchor, unit, ms);
            }
            if turning && matches!(i, 32 | 34) {
                continue;
            }
            let row = &self.rows[i];
            self.layers[&row[5]].draw(row[6] as usize, self.pos(i, w) * unit, unit);
        }
        let back = self.info_row() == 35;
        if let Some(face) = self.balances.font() {
            for (i, text) in (150..=152).zip(&self.balances.texts) {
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
        if back && !turning {
            self.info.draw(
                screen,
                &hud.labels,
                view,
                unit,
                anchor + vec2(0., delta.y),
                self.rows[94][5],
            );
        } else if !turning {
            let origin = anchor + vec2(-delta.x, delta.y) + self.shift;
            let mut item = Item::new(
                Content::Frame(
                    Atlas {
                        id: 2,
                        header: &self.header,
                    },
                    self.frame,
                ),
                origin.to_array(),
            );
            item.scale = [self.scale; 2];
            screen.paint(&compose(view, &[item]), [1.; 3], &self.picture);
        }
        // 00601900 → 00601bb0, titre latin sur une ligne, alignement 0x11.
        let font = Font::new(
            Atlas {
                id: 2,
                header: &screen.font_header,
            },
            screen.mapping.as_deref(),
            &screen.advances,
            hud.space,
            hud.line_height,
        );
        // 00561270–005612b8 → 005a1b2c, libellé de la catégorie courante
        // (research/92). La visibilité de la fiche 173 (type 7, parent 95) est
        // vérifiée au chargement ; ce lecteur ne donne pas les catégories
        // inactives, dont le rôle reste à établir (research/103).
        let row = &self.rows[173];
        let scale = (f32::from(row[5]) / font.line_width(&self.category)).min(1.);
        let center = self.pos(173, w)
            + vec2(
                f32::from(row[5] >> 1),
                f32::from(row[6] >> 1) + baseline(&screen.font_header, scale),
            );
        text_layer(
            screen,
            view,
            &screen.font_atlas,
            &font,
            &self.category,
            center,
            scale,
        );
        if !turning {
            let top = anchor + self.pos(96, w) - reference;
            let y =
                screen.font_header.fmodules[screen.font_header.frames[0].first_fmodule as usize].y;
            let pen = top
                + vec2(
                    f32::from(self.rows[96][5] >> 1)
                        - ((font.line_width(&self.title) as i32) >> 1) as f32,
                    -f32::from(y),
                );
            let title = Item::new(
                Content::Text(&font, &self.title, Align::Left),
                pen.to_array(),
            );
            screen.paint(
                &compose(view, &[title]),
                [34. / 255., 150. / 255., 201. / 255.],
                &screen.font_atlas,
            );
            // 00603e90, la référence X inclut le décalage de 005fb8fc.
            self.price.draw(
                screen,
                view,
                &font,
                anchor + self.pos(99, w) - reference - vec2(3., 0.),
                hud.space,
            );
            // 00608cb8, slot 3 normal, état +fa8 nul.
            let i = self.info_row();
            let info = self.pos(i, w) + vec2(3., INITIAL_SCROLL);
            let clip = self.pos(145, w);
            let extent = vec2(f32::from(self.rows[145][5]), f32::from(self.rows[145][6]));
            if info.cmpge(clip).all() && info.cmple(clip + extent).all() {
                let row = &self.rows[i];
                let frame = row[if self.info_press.get() { 20 } else { 6 }];
                self.layers[&row[5]].draw(frame as usize, info * unit, unit);
            }
            // 00606178–0060621c, fiche 113 et caractère 01719a90.
            if self.marker && !back {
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
        let buttons = &hud.buttons;
        let h = &buttons.header;
        if let Some(t) = Timeline::new(h.anims[51], &h.aframes, h.frames.len(), DEFAULT_TICK_MS) {
            let pose = t.sample(ms, 0);
            let source = self.pos(32, w) - vec2(0., INITIAL_SCROLL) + vec2(15., 100.);
            let (origin, flags) = pose.placement(source.to_array(), [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                buttons.draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
            }
        }
    }
}

// 00543434, recentrage du rectangle sélectionné.
fn axis_shift(origin: i32, extent: i32) -> f32 {
    let half = extent >> 1;
    (if origin < 0 {
        -origin - half
    } else {
        origin + half
    }) as f32
}
