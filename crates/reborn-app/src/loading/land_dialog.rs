//! Confirmation d'achat d'une extension de territoire.
//!
//! `00517a30` : solde de glands contrôlé (`008087d0`), puis `006f36cc` avec
//! `MessageLandExpansionConfirm` et les boutons `MessageCashConfirmYes` /
//! `MessageCashConfirmCancel` ; en cas de refus, le message
//! `MessageIAP_Popup_ConnectionFailedCash` avec le montant manquant (`%s`).
//! Le texte de la confirmation avec prix est `MainLand_Expansion_Confirmation`
//! (`%d \[29]`, clé `.LANG` de l'agrandissement). Le panneau est `19_003`
//! (P3), comme `006f4ae8` et la confirmation de la nurserie.
use super::*;

const LABEL_TINT: [f32; 3] = [34. / 255., 150. / 255., 201. / 255.];
const ICON_TINT: [f32; 3] = [1.; 3];

pub(super) enum Click {
    None,
    Close,
    Accept,
}

pub(super) struct Dialog {
    rows: Vec<Vec<i16>>,
    background: Sprite,
    buttons: Sprite,
    acorn: Sprite,
    notice_sprites: Option<(Sprite, Sprite, Sprite)>,
    cancel: String,
    yes: String,
    /// Message déjà formaté (`%d` ou `%s` remplacés).
    message: String,
    /// Vrai pour le refus de solde : aucune étiquette et aucun bouton.
    notice: bool,
    parcel: (i32, i32),
    price: i64,
    /// Monnaie débitée : `true` glands (`00517a30`), `false` pièces
    /// (`00517870`).
    acorns: bool,
}

impl Dialog {
    pub(super) fn load(cache: &Path, lang: &LoadedLang) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_003.bin")).ok()?)?;
        if rows.len() != 33
            || [3, 6, 7].iter().any(|&i| rows[i][0] != 1)
            || [4, 8, 9].iter().any(|&i| rows[i][0] != 7)
        {
            return None;
        }
        let background = Sprite::load(cache, rows[3][5], &[rows[3][6] as usize, 58, 59, 60])?;
        let buttons = Sprite::load(
            cache,
            rows[7][5],
            &[rows[6][6] as usize, rows[7][6] as usize],
        )?;
        let acorn = Sprite::load(cache, 0, &[29, 182])?;
        let notice_sprites = (|| {
            Some((
                Sprite::load(cache, rows[18][5], &[0])?,
                Sprite::load(cache, rows[19][5], &[rows[19][6] as usize])?,
                Sprite::load(cache, rows[20][5], &[rows[20][6] as usize])?,
            ))
        })();
        Some(Self {
            rows,
            background,
            buttons,
            acorn,
            notice_sprites,
            cancel: lang.get("MessageCashConfirmCancel")?.to_owned(),
            yes: lang.get("MessageCashConfirmYes")?.to_owned(),
            message: String::new(),
            notice: false,
            parcel: (0, 0),
            price: 0,
            acorns: true,
        })
    }

    /// Prépare la confirmation d'achat. `None` si la clé `.LANG` manque.
    pub(super) fn prepare(
        &mut self,
        lang: &LoadedLang,
        parcel: (i32, i32),
        price: i64,
        acorns: bool,
    ) -> Option<()> {
        self.message = lang.get("MessageLandExpansionConfirm")?.to_owned();
        self.notice = false;
        self.parcel = parcel;
        self.price = price;
        self.acorns = acorns;
        Some(())
    }

    /// Message de refus (`00517a30` : montant manquant en `%s`).
    pub(super) fn refuse(
        &mut self,
        lang: &LoadedLang,
        parcel: (i32, i32),
        missing: i64,
    ) -> Option<()> {
        let text = lang.get("MessageIAP_Popup_ConnectionFailedCash")?;
        self.message = text.replace("%s", &missing.to_string());
        self.notice = true;
        self.parcel = parcel;
        self.price = 0;
        self.acorns = true;
        Some(())
    }

    pub(super) fn parcel(&self) -> (i32, i32) {
        self.parcel
    }

    pub(super) fn price(&self) -> i64 {
        self.price
    }

    pub(super) fn acorns(&self) -> bool {
        self.acorns
    }

    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let r = &self.rows[i];
        let x = i32::from(self.rows[3][2]);
        vec2(f32::from(r[2]) + (x * w / 960 - x) as f32, f32::from(r[3]))
    }

    fn button_hit(&self, i: usize, p: Vec2, w: i32) -> bool {
        let frame = self.rows[i][6] as usize;
        let header = &self.buttons.header;
        let Some(f) = header.frames.get(frame) else {
            return false;
        };
        let rect = (f.rect_count > 0)
            .then(|| {
                let start = header.frames[..frame]
                    .iter()
                    .map(|f| usize::from(f.rect_count))
                    .sum::<usize>();
                header.rects.get(start).copied()
            })
            .flatten();
        let origin = self.pos(i, w);
        let Some(bounds) = f.bounds else {
            return false;
        };
        let target = rect.unwrap_or(bounds);
        let x0 = origin.x + f32::from(target.x);
        let y0 = origin.y + f32::from(target.y);
        (x0..=x0 + f32::from(target.w)).contains(&p.x)
            && (y0..=y0 + f32::from(target.h)).contains(&p.y)
    }

    pub(super) fn click(&self, p: Vec2, w: i32) -> Click {
        if self.notice {
            return Click::Close;
        }
        if self.button_hit(7, p, w) {
            Click::Accept
        } else if self.button_hit(6, p, w) {
            Click::Close
        } else {
            Click::None
        }
    }

    pub(super) fn draw(&self, hud: &Habitat, screen: &LoadingScreen, size: [u32; 2]) {
        let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1].max(1) as f32)) as i32;
        let Some(view) = Viewport::new([w.max(1) as u32, REFERENCE_HEIGHT as u32], size) else {
            return;
        };
        let unit = vec2(
            size[0] as f32 / w.max(1) as f32,
            size[1] as f32 / REFERENCE_HEIGHT,
        );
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
        let center = |i: usize| {
            let r = &self.rows[i];
            self.pos(i, w) + vec2(f32::from(r[5] >> 1), f32::from(r[6] >> 1))
        };
        let zone = if self.notice { 21 } else { 4 };
        if !self.notice {
            self.background
                .draw(self.rows[3][6] as usize, self.pos(3, w) * unit, unit * HD);
            for i in [6, 7] {
                self.buttons
                    .draw(self.rows[i][6] as usize, self.pos(i, w) * unit, unit);
            }
            for (i, text) in [(8, self.cancel.as_str()), (9, self.yes.as_str())] {
                let scale = (f32::from(self.rows[i][5]) / font.line_width(text)).min(1.);
                text_layer(
                    screen,
                    view,
                    &screen.font_atlas,
                    &font,
                    text,
                    center(i) + vec2(0., baseline(&screen.font_header, scale)),
                    scale,
                );
            }
            let lines = self.message.lines().count() as f32;
            let origin = center(zone);
            for (i, line) in self.message.lines().enumerate() {
                let (left, right) = line
                    .split_once(r"\[29]")
                    .map_or((line, None), |(l, r)| (l, Some(r)));
                let icon = self.acorn.header.frames[29].bounds;
                let advance = if right.is_some() {
                    icon.map_or(0., |b| f32::from(b.w))
                } else {
                    0.
                };
                let width =
                    font.line_width(left) + advance + right.map_or(0., |r| font.line_width(r));
                let scale = (f32::from(self.rows[zone][5]) / width).min(1.);
                let mut at = origin
                    + vec2(
                        -width * scale / 2.,
                        (i as f32 - (lines - 1.) / 2.) * hud.line_height
                            + baseline(&screen.font_header, scale),
                    );
                for (part, text) in [Some(left), right].into_iter().enumerate() {
                    let Some(text) = text else { continue };
                    if part == 1 {
                        self.acorn.draw(29, at * unit, unit * scale);
                        at.x += advance * scale;
                    }
                    let mut item =
                        Item::new(Content::Text(&font, text, Align::Left), at.to_array());
                    item.scale = [scale; 2];
                    screen.paint(&compose(view, &[item]), ICON_TINT, &screen.font_atlas);
                    at.x += font.line_width(text) * scale;
                }
            }
            return;
        }
        // Refus de solde : bloc court sans titre, fiches 17..21 de 19_003.
        let Some((speaker, tail, arrow)) = &self.notice_sprites else {
            return;
        };
        let at = |i: usize| quest::origin(&self.rows, i, w);
        let (Some(anchor), Some(a), Some(b), Some(c)) = (at(17), at(18), at(19), at(20)) else {
            return;
        };
        speaker.draw(0, a * unit, unit);
        tail.draw(self.rows[19][6] as usize, b * unit, unit);
        arrow.draw(self.rows[20][6] as usize, c * unit, unit);
        let height = |i: usize| {
            self.background.header.frames[i]
                .bounds
                .map(|r| (r.h as f32 * HD) as i32)
        };
        let (Some(top), Some(mid), Some(bottom)) = (height(58), height(59), height(60)) else {
            return;
        };
        let lines = self.message.lines().count() as f32;
        let extra = ((lines * hud.line_height) as i32 + 2 * MARGIN - top - bottom).max(0);
        let mut point = anchor - vec2(0., ((top + extra + bottom) / 2) as f32);
        self.background.draw(58, point * unit, unit * HD);
        point.y += top as f32;
        if extra > 0 && mid > 0 {
            self.background.draw(
                59,
                point * unit,
                unit * HD * vec2(1., extra as f32 / mid as f32),
            );
            point.y += extra as f32;
        }
        self.background.draw(60, point * unit, unit * HD);
        let origin = at(zone).map(|pos| {
            pos + vec2(
                f32::from(self.rows[zone][5] >> 1),
                f32::from(self.rows[zone][6] >> 1),
            )
        });
        let Some(origin) = origin else {
            return;
        };
        for (i, line) in self.message.lines().enumerate() {
            let (left, right) = line
                .split_once(r"\[29]")
                .map_or((line, None), |(l, r)| (l, Some(r)));
            let icon = self.acorn.header.frames[29].bounds;
            let advance = if right.is_some() {
                icon.map_or(0., |b| f32::from(b.w))
            } else {
                0.
            };
            let width = font.line_width(left) + advance + right.map_or(0., |r| font.line_width(r));
            let scale = (f32::from(self.rows[zone][5]) / width).min(1.);
            let mut at = origin
                + vec2(
                    -width * scale / 2.,
                    (i as f32 - (lines - 1.) / 2.) * hud.line_height
                        + baseline(&screen.font_header, scale),
                );
            for (part, text) in [Some(left), right].into_iter().enumerate() {
                let Some(text) = text else { continue };
                if part == 1 {
                    self.acorn.draw(29, at * unit, unit * scale);
                    at.x += advance * scale;
                }
                let mut item = Item::new(Content::Text(&font, text, Align::Left), at.to_array());
                item.scale = [scale; 2];
                screen.paint(&compose(view, &[item]), LABEL_TINT, &screen.font_atlas);
                at.x += font.line_width(text) * scale;
            }
        }
    }
}


/// Panneau d'achat d'une extension (P14, table `19_014`, `00516210`).
///
/// Fiches : 2 fond (28_002 f37), 3 boîte d'icône (f78), 4 bouton vert
/// (28_000 f4), 0 barre du bas (28_002 f42), 6 titre, 7 message, 5/1
/// libellés des deux boutons. Les clés `.LANG` sont `MessageBuyExpansionTitle`,
/// `MessageBuyExpansion`, et les prix portent l'icône inline `\[29]` (glands)
/// ou `\[22]` (pièces, `24_000` f182, research 98).
pub(super) enum PanelClick {
    None,
    Close,
    Acorns,
    Coins,
}

pub(super) struct Panel {
    rows: Vec<Vec<i16>>,
    frames: Sprite,
    green: Sprite,
    icon: Sprite,
    title: String,
    message: String,
    acorn_label: String,
    coin_label: String,
    parcel: (i32, i32),
    acorns_price: i64,
    coins_price: i64,
}

impl Panel {
    pub(super) fn load(cache: &Path, lang: &LoadedLang) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_014.bin")).ok()?)?;
        if rows.len() != 8 || rows[2][0] != 1 || rows[4][0] != 1 {
            return None;
        }
        let frames = Sprite::load(
            cache,
            rows[2][5],
            &[rows[0][6] as usize, rows[2][6] as usize, rows[3][6] as usize],
        )?;
        let green = Sprite::load(cache, rows[4][5], &[rows[4][6] as usize])?;
        let icon = Sprite::load(cache, 0, &[29, 105, 182])?;
        Some(Self {
            rows,
            frames,
            green,
            icon,
            title: lang.get("MessageBuyExpansionTitle")?.to_owned(),
            message: lang.get("MessageBuyExpansion")?.to_owned(),
            acorn_label: lang.get("MessageBuyExpansion1")?.to_owned(),
            coin_label: lang.get("MessageBuyExpansion2")?.to_owned(),
            parcel: (0, 0),
            acorns_price: 0,
            coins_price: 0,
        })
    }

    pub(super) fn prepare(
        &mut self,
        parcel: (i32, i32),
        acorns_price: i64,
        coins_price: i64,
    ) -> Option<()> {
        self.parcel = parcel;
        self.acorns_price = acorns_price;
        self.coins_price = coins_price;
        Some(())
    }

    pub(super) fn parcel(&self) -> (i32, i32) {
        self.parcel
    }

    pub(super) fn acorns_price(&self) -> i64 {
        self.acorns_price
    }

    pub(super) fn coins_price(&self) -> i64 {
        self.coins_price
    }

    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let r = &self.rows[i];
        let x = i32::from(self.rows[2][2]);
        vec2(f32::from(r[2]) + (x * w / 960 - x) as f32, f32::from(r[3]))
    }

    fn inside(&self, i: usize, frame: usize, sheet: &Sprite, p: Vec2, w: i32) -> bool {
        let Some(bounds) = sheet.header.frames.get(frame).and_then(|f| f.bounds) else {
            return false;
        };
        let origin = self.pos(i, w);
        let x0 = origin.x + f32::from(bounds.x);
        let y0 = origin.y + f32::from(bounds.y);
        (x0..=x0 + f32::from(bounds.w)).contains(&p.x)
            && (y0..=y0 + f32::from(bounds.h)).contains(&p.y)
    }

    pub(super) fn click(&self, p: Vec2, w: i32) -> PanelClick {
        if self.inside(4, self.rows[4][6] as usize, &self.green, p, w) {
            PanelClick::Acorns
        } else if self.inside(0, self.rows[0][6] as usize, &self.frames, p, w) {
            PanelClick::Coins
        } else if self.inside(2, self.rows[2][6] as usize, &self.frames, p, w) {
            PanelClick::None
        } else {
            PanelClick::Close
        }
    }

    pub(super) fn draw(&self, hud: &Habitat, screen: &LoadingScreen, size: [u32; 2]) {
        let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1].max(1) as f32)) as i32;
        let Some(view) = Viewport::new([w.max(1) as u32, REFERENCE_HEIGHT as u32], size) else {
            return;
        };
        let unit = vec2(
            size[0] as f32 / w.max(1) as f32,
            size[1] as f32 / REFERENCE_HEIGHT,
        );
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
        self.frames
            .draw(self.rows[2][6] as usize, self.pos(2, w) * unit, unit);
        self.green
            .draw(self.rows[4][6] as usize, self.pos(4, w) * unit, unit);
        self.frames
            .draw(self.rows[0][6] as usize, self.pos(0, w) * unit, unit);
        let center = |i: usize| {
            let r = &self.rows[i];
            self.pos(i, w) + vec2(f32::from(r[5] >> 1), f32::from(r[6] >> 1))
        };
        for (i, text) in [(6, self.title.as_str()), (7, self.message.as_str())] {
            let scale = (f32::from(self.rows[i][5]) / font.line_width(text)).min(1.);
            text_layer(
                screen,
                view,
                &screen.font_atlas,
                &font,
                text,
                center(i) + vec2(0., baseline(&screen.font_header, scale)),
                scale,
            );
        }
        for (i, label, price, frame) in [
            (5, self.acorn_label.as_str(), self.acorns_price, 29usize),
            (1, self.coin_label.as_str(), self.coins_price, 182),
        ] {
            let text = format!("{} {}", label, price);
            let advance = self
                .icon
                .header
                .frames
                .get(frame)
                .and_then(|f| f.bounds)
                .map_or(0., |b| f32::from(b.w));
            let width = font.line_width(&text) + advance;
            let scale = (f32::from(self.rows[i][5]) / width).min(1.);
            let mut at =
                center(i) + vec2(-width * scale / 2., baseline(&screen.font_header, scale));
            let mut item = Item::new(Content::Text(&font, &text, Align::Left), at.to_array());
            item.scale = [scale; 2];
            screen.paint(&compose(view, &[item]), LABEL_TINT, &screen.font_atlas);
            at.x += font.line_width(&text) * scale;
            self.icon.draw(frame, at * unit, unit * scale);
        }
    }
}
