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

/// Panneau d'achat d'une extension (P14, table `19_020`, `00516210`).
///
/// Fiches : 0 fond (30_003 f0), 1 croix (28_000 f12), 2 personnage
/// (36_000 f2), 3 panneau interne (28_002 f16), 4 titre, 5 message,
/// 6/12 cartes (28_001 f0) avec titre 7/13, barre verte et prix 8/9 et 14/15,
/// illustration 10/16 (`24_004` f105). La troisième carte (18..23) n'est pas
/// peinte : le monde glace n'a que deux monnaies (`00516210` variante 0).
pub(super) enum PanelClick {
    None,
    Close,
    Acorns,
    Coins,
}

pub(super) struct Panel {
    rows: Vec<Vec<i16>>,
    background: Sprite,
    inner: Sprite,
    ui: Sprite,
    cards: Sprite,
    art: Sprite,
    hero: Sprite,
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
        let rows = records(&std::fs::read(cache.join("blobs/19_020.bin")).ok()?)?;
        if rows.len() != 26 || rows[0][0] != 1 || rows[6][0] != 1 || rows[12][0] != 1 {
            return None;
        }
        let background = Sprite::load(cache, rows[0][5], &[rows[0][6] as usize])?;
        let inner = Sprite::load(cache, rows[3][5], &[rows[3][6] as usize])?;
        // Croix (fiche 1) et barres vertes des deux cartes (fiches 8 et 14).
        let ui = Sprite::load(
            cache,
            rows[1][5],
            &[
                rows[1][6] as usize,
                rows[8][6] as usize,
                rows[14][6] as usize,
            ],
        )?;
        let cards = Sprite::load(cache, rows[6][5], &[rows[6][6] as usize])?;
        let art = Sprite::load(cache, rows[10][5], &[rows[10][6] as usize])?;
        let hero = Sprite::load(cache, rows[2][5], &[rows[2][6] as usize])?;
        let icon = Sprite::load(cache, 0, &[29, 182])?;
        Some(Self {
            rows,
            background,
            inner,
            ui,
            cards,
            art,
            hero,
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

    /// Les abscisses de `19_020` sont en unités de 960 de large : elles sont
    /// étirées à la largeur de l'écran (`x × w / 960`), les ordonnées restent
    /// en unités de 640 de haut.
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let r = &self.rows[i];
        vec2(
            (f32::from(r[2]) * w as f32 / 960.).round(),
            f32::from(r[3]),
        )
    }

    fn rect(&self, i: usize, frame: usize, sheet: &Sprite, w: i32) -> Option<(f32, f32, f32, f32)> {
        let bounds = sheet.header.frames.get(frame)?.bounds?;
        let origin = self.pos(i, w);
        Some((
            origin.x + f32::from(bounds.x),
            origin.y + f32::from(bounds.y),
            f32::from(bounds.w),
            f32::from(bounds.h),
        ))
    }

    fn inside(&self, rect: (f32, f32, f32, f32), p: Vec2) -> bool {
        (rect.0..=rect.0 + rect.2).contains(&p.x) && (rect.1..=rect.1 + rect.3).contains(&p.y)
    }

    pub(super) fn click(&self, p: Vec2, w: i32) -> PanelClick {
        if self
            .rect(1, self.rows[1][6] as usize, &self.ui, w)
            .is_some_and(|r| self.inside(r, p))
        {
            return PanelClick::Close;
        }
        if self
            .rect(6, self.rows[6][6] as usize, &self.cards, w)
            .is_some_and(|r| self.inside(r, p))
        {
            return PanelClick::Acorns;
        }
        if self
            .rect(12, self.rows[12][6] as usize, &self.cards, w)
            .is_some_and(|r| self.inside(r, p))
        {
            return PanelClick::Coins;
        }
        PanelClick::Close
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
        // Décor et panneau sont agrandis par le facteur HD (4/3) comme le
        // fond de P3 (`unit * HD`) ; le personnage (fiche 2) est peint devant
        // le décor, à l'échelle 1 : sa boîte fait 562 × 572 et son corps
        // occupe 298 × 444, la taille de la capture de référence.
        self.background
            .draw(self.rows[0][6] as usize, self.pos(0, w) * unit, unit * HD);
        self.hero
            .draw(self.rows[2][6] as usize, self.pos(2, w) * unit, unit);
        self.inner
            .draw(self.rows[3][6] as usize, self.pos(3, w) * unit, unit * HD);
        self.ui
            .draw(self.rows[1][6] as usize, self.pos(1, w) * unit, unit);
        for (bg, bar, art) in [(6usize, 8usize, 10usize), (12, 14, 16)] {
            self.cards
                .draw(self.rows[bg][6] as usize, self.pos(bg, w) * unit, unit);
            self.ui
                .draw(self.rows[bar][6] as usize, self.pos(bar, w) * unit, unit);
            self.art
                .draw(self.rows[art][6] as usize, self.pos(art, w) * unit, unit);
        }
        let center = |i: usize| {
            let r = &self.rows[i];
            self.pos(i, w) + vec2(f32::from(r[5] >> 1), f32::from(r[6] >> 1))
        };
        for (i, text, tint) in [
            (5, self.title.as_str(), [1.; 3]),
            (4, self.message.as_str(), [1.; 3]),
            // Libellés des cartes : bleu foncé sur le fond clair (LABEL_TINT).
            (7, self.acorn_label.as_str(), LABEL_TINT),
            (13, self.coin_label.as_str(), LABEL_TINT),
        ] {
            let scale = (f32::from(self.rows[i][5]) / font.line_width(text)).min(1.);
            let mut item = loading_text(
                &font,
                text,
                (center(i) + vec2(0., baseline(&screen.font_header, scale))).to_array(),
            );
            item.scale = [scale; 2];
            screen.paint(&compose(view, &[item]), tint, &screen.font_atlas);
        }
        for (i, price, frame) in [
            (9usize, self.acorns_price, 29usize),
            (15, self.coins_price, 182),
        ] {
            let text = price.to_string();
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
            // L'icône précède le montant dans la zone de prix.
            self.icon.draw(frame, at * unit, unit * scale);
            at.x += advance * scale;
            let mut item = Item::new(Content::Text(&font, &text, Align::Left), at.to_array());
            item.scale = [scale; 2];
            screen.paint(&compose(view, &[item]), [1.; 3], &screen.font_atlas);
        }
    }
}
