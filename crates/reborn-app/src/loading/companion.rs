//! Sous-ensemble de P6 au repos, profil de research/87.
use super::*;

pub(super) struct Panel {
    pub(super) captions: [String; 2],
    rows: Vec<Vec<i16>>,
    background: Sprite,
    controls: Sprite,
    pub(super) price: CoinPrice,
    pub(super) title: String,
    pub(super) buy: String,
}

impl Panel {
    pub(super) fn load(
        cache: &Path,
        lang: &LoadedLang,
        model: &reborn_formats::tables::ElementDef,
        price: CoinPrice,
    ) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_006.bin")).ok()?)?;
        let base = rows.get(1)?;
        if base.len() != 30 || base[1] != 96 || base[26] != 9 || base[5] != 202 || base[6] != 71 {
            return None;
        }
        for i in [0, 3, 4, 6, 7, 8, 9] {
            let r = rows.get(i)?;
            if r.len() != 30
                || r[27] != base[1]
                || r[7] != -1
                || r[5] != if matches!(i, 6 | 8 | 9) { 4 } else { 200 }
            {
                return None;
            }
        }
        for i in [10, 13, 17, 18] {
            let row = rows.get(i)?;
            if row.len() != 16 || row[11] != base[1] {
                return None;
            }
        }
        let label = rows.get(12)?;
        if label.len() != 16 || label[11] != base[1] {
            return None;
        }
        let frames = [0, 3, 4, 7].map(|i| rows[i][6] as usize);
        let background = Sprite::load(cache, base[5], &[base[6] as usize])?;
        let controls = Sprite::load(cache, rows[3][5], &frames)?;
        controls.header.frames[frames[1]].bounds?;
        Some(Self {
            price,
            title: lang.get(&model.loc_key)?.to_owned(),
            captions: [
                lang.get("MessageContextButtonMove")?.to_owned(),
                lang.get("MessageContextButtonPutAway")?.to_owned(),
            ],
            rows,
            background,
            controls,
            buy: lang.get("MessageContextButtonBuy")?.to_owned(),
        })
    }
    pub(super) fn icons(&self) -> [usize; 3] {
        [self.rows[6][6] as usize, self.rows[8][6] as usize, 93]
    }
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let x = i32::from(self.rows[1][2]);
        vec2(
            f32::from(self.rows[i][2]) + (x * w / 960 - x) as f32,
            f32::from(self.rows[i][3]),
        )
    }
    pub(super) fn hit(&self, p: Vec2, w: i32) -> bool {
        let Some(b) = self.controls.header.frames[self.rows[3][6] as usize].bounds else {
            return false;
        };
        let d = p - self.pos(3, w) - vec2(b.x as f32, b.y as f32);
        d.x >= 0. && d.y >= 0. && d.x <= b.w as f32 && d.y <= b.h as f32
    }
    pub(super) fn draw(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        unit: Vec2,
        w: i32,
        ms: u64,
        view: Viewport,
    ) {
        let pos = |i| self.pos(i, w);
        let frame = |i: usize| self.rows[i][6] as usize;
        self.background.draw(frame(1), pos(1) * unit, unit * HD);
        for i in [3, 4, 7, 0] {
            self.controls.draw(frame(i), pos(i) * unit, unit);
        }
        for i in [6, 8, 9] {
            hud.buttons
                .draw(if i == 9 { 93 } else { frame(i) }, pos(i) * unit, unit);
        }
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
        // 005657ec → 00581ce8, titre du modèle sélectionné.
        let r = &self.rows[10];
        let scale = (f32::from(r[5]) / font.line_width(&self.title)).min(1.);
        let center = pos(10)
            + vec2(
                (r[5] >> 1) as f32,
                (r[6] >> 1) as f32 + baseline(&screen.font_header, scale),
            );
        text_layer(
            screen,
            view,
            &screen.font_atlas,
            &font,
            &self.title,
            center,
            scale,
        );
        let r = &self.rows[12];
        let center = pos(12)
            + vec2(
                (r[5] >> 1) as f32,
                (r[6] >> 1) as f32 + baseline(&screen.font_header, 1.),
            );
        text_layer(
            screen,
            view,
            &screen.font_atlas,
            &font,
            &self.buy,
            center,
            1.,
        );
        // 005c824c–005c8280, fiche 13.
        let r = &self.rows[13];
        self.price.draw(
            screen,
            view,
            &font,
            pos(13) + vec2(f32::from(r[5] >> 1), f32::from(r[6] >> 1)),
            hud.space,
        );
        // 00573258 et 00573350, police 0x51f et alignement 3.
        if let Some(labels) = hud.labels.font_with_map(screen.mapping.as_deref()) {
            for (i, text) in [17, 18].into_iter().zip(&self.captions) {
                let row = &self.rows[i];
                let center = pos(i)
                    + vec2(
                        (row[5] >> 1) as f32,
                        (row[6] >> 1) as f32 + baseline(&hud.labels.header, 1.),
                    );
                text_layer(screen, view, &hud.labels.texture, &labels, text, center, 1.);
            }
        }
        let h = &hud.buttons.header;
        if let Some(t) = Timeline::new(h.anims[51], &h.aframes, h.frames.len(), DEFAULT_TICK_MS) {
            let pose = t.sample(ms, 0);
            let (origin, flags) =
                pose.placement((pos(3) + vec2(232., 36.)).to_array(), [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                hud.buttons
                    .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
            }
        }
    }
}
