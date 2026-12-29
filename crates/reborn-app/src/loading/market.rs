//! Contrôle isolé P19, branche sans défilement. Voir research/81.
use super::*;
use std::cell::Cell;

pub(super) struct Market {
    rows: Vec<Vec<i16>>,
    layers: Vec<(usize, Sprite, usize)>,
    store_rows: Vec<Vec<i16>>,
    store_layers: Vec<(usize, Sprite, usize)>,
    store_font: Labels,
    store_titles: [String; 2],
    press: Cell<Option<Vec2>>,
}

impl Market {
    pub(super) fn load(cache: &Path, lang: &LoadedLang) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_019.bin")).ok()?)?;
        let store_rows = records(&std::fs::read(cache.join("blobs/19_013.bin")).ok()?)?;
        let mut layers = Vec::new();
        let mut store_layers = Vec::new();
        let base = rows.first()?;
        if base.len() != 30 || base[1] != 95 || base[26] != 5 {
            return None;
        }
        let clip = rows.get(143)?;
        if clip.len() != 16 || clip[0] != 7 || clip[5] <= 0 || clip[6] <= 0 {
            return None;
        }
        for i in [4, 5, 172, 32, 34] {
            let r = rows.get(i)?;
            if r.len() != 30 || r[0] != 1 || r[27] != base[1] || r[7] != -1 {
                return None;
            }
            let frame = usize::try_from(r[6]).ok()?;
            layers.push((i, Sprite::load(cache, r[5], &[frame])?, frame));
        }
        // P=13 static shell, in the order used by 55e500. Dynamic article
        // cards are deliberately not synthesized here; 006aea64 determines
        // their list and ordering from player/world state (research/71 §4).
        for i in [2, 48, 49, 50, 51, 52, 56, 57] {
            let r = store_rows.get(i)?;
            if r.len() != 30 || r[0] != 1 || r[7] != -1 || r[10] == 0 {
                return None;
            }
            let frame = usize::try_from(r[6]).ok()?;
            store_layers.push((i, Sprite::load(cache, r[5], &[frame])?, frame));
        }
        for (i, key) in [
            (53, "MessageInventory_Title"),
            (54, "MessageCollection_Title"),
        ] {
            let r = store_rows.get(i)?;
            if r.len() != 16 || r[0] != 7 || r[5] <= 0 || r[6] <= 0 {
                return None;
            }
            lang.get(key)?;
        }
        let store_font_header = load_header(cache, "1_005")?;
        let store_font = Labels {
            header: store_font_header.clone(),
            texture: load_font_texture(&cache.join("textures/1_005.png"), &store_font_header)?,
            advances: font_metrics(&store_font_header).0,
            texts: Vec::new(),
        };
        let store_titles = [
            lang.get("MessageInventory_Title")?.to_owned(),
            lang.get("MessageCollection_Title")?.to_owned(),
        ];
        let font = store_font.font()?;
        for (text, row) in store_titles.iter().zip([&store_rows[53], &store_rows[54]]) {
            validate(text, &font, &store_font.header)?;
            if font.line_width(text) <= 0. || row[5] <= 0 {
                return None;
            }
        }
        Some(Self {
            rows,
            layers,
            store_rows,
            store_layers,
            store_font,
            store_titles,
            press: Cell::new(None),
        })
    }
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let x = i32::from(self.rows[0][2]);
        let row = &self.rows[i];
        let offset = if matches!(i, 32 | 34) { 50. } else { 0. };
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
        let Some((_, sprite, frame)) = self.layers.iter().find(|l| l.0 == 34) else {
            return false;
        };
        let Some(b) = sprite.header.frames[*frame].bounds else {
            return false;
        };
        let d = p - self.pos(34, w) - vec2(b.x as f32, b.y as f32);
        d.x >= 0. && d.y >= 0. && d.x <= b.w as f32 && d.y <= b.h as f32
    }
    pub(super) fn release(&self, p: Vec2, w: i32) -> bool {
        self.press.take() == Some(p) && self.hit(p, w)
    }
    pub(super) fn draw(
        &self,
        screen: &LoadingScreen,
        buttons: &Sprite,
        unit: Vec2,
        w: i32,
        ms: u64,
        view: Viewport,
    ) {
        // P=13 layers outside the card clip. The item cards inside indices
        // 4..46 are populated by native state and are not represented until
        // the 006aea64 profile list is reconstructed.
        for (i, sprite, frame) in &self.store_layers {
            sprite.draw(*frame, self.store_pos(*i, w) * unit, unit);
        }
        if let Some(font) = self.store_font.font() {
            for (slot, row_index) in [53usize, 54].into_iter().enumerate() {
                let row = &self.store_rows[row_index];
                let text = &self.store_titles[slot];
                // 0053f500 passes scale 0, measures through 0053f6d8 and
                // uses frame-width/measured-width only when it overflows.
                let width = font.line_width(text);
                let scale = (row[5] as f32 / width).min(1.);
                let center = self.store_pos(row_index, w)
                    + vec2(f32::from(row[5] >> 1), f32::from(row[6] >> 1));
                text_layer(
                    screen,
                    view,
                    &self.store_font.texture,
                    &font,
                    text,
                    center + vec2(0., baseline(&self.store_font.header, scale)),
                    scale,
                );
            }
        }
        let p = Vec2::from(mouse_position()) / unit;
        if is_mouse_button_pressed(MouseButton::Left) {
            self.press.set(self.hit(p, w).then_some(p));
        } else if self.press.get() != Some(p) {
            self.press.set(None);
        }
        for (i, sprite, frame) in &self.layers {
            sprite.draw(*frame, self.pos(*i, w) * unit, unit);
        }
        let h = &buttons.header;
        if let Some(t) = Timeline::new(h.anims[51], &h.aframes, h.frames.len(), DEFAULT_TICK_MS) {
            let pose = t.sample(ms, 0);
            let source = self.pos(32, w) - vec2(0., 50.) + vec2(15., 100.);
            let (origin, flags) = pose.placement(source.to_array(), [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                buttons.draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
            }
        }
    }

    fn store_pos(&self, i: usize, w: i32) -> Vec2 {
        let row = &self.store_rows[i];
        let x = i32::from(self.store_rows[0][2]);
        vec2(
            f32::from(row[2]) + (x * w / 960 - x) as f32,
            f32::from(row[3]),
        )
    }
}
