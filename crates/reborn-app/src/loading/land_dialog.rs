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
    /// Montants formatés par `00730534` (`coin_price::amount`, séparateur de
    /// milliers localisé).
    acorns_text: String,
    coins_text: String,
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
            acorns_text: String::new(),
            coins_text: String::new(),
        })
    }

    pub(super) fn prepare(
        &mut self,
        lang: &LoadedLang,
        parcel: (i32, i32),
        acorns_price: i64,
        coins_price: i64,
    ) -> Option<()> {
        self.parcel = parcel;
        self.acorns_price = acorns_price;
        self.coins_price = coins_price;
        // `00730534` : les montants de P14 passent par le même séparateur de
        // milliers localisé que les prix de P19 (`MainNumberSeperator1000`).
        self.acorns_text = coin_price::amount(lang, acorns_price)?;
        self.coins_text = coin_price::amount(lang, coins_price)?;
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

    /// Largeur logique de l'écran (`DAT_01986960`), en unités de 640 de haut.
    fn logical(w: i32) -> i32 {
        w.max(1)
    }

    /// `005536bc` : décalage d'alignement d'une fiche dans la zone logique,
    /// puis `0054313c` : facteur d'échelle du modèle. `DAT_019860d0` vaut 1
    /// (écran ni minuscule ni géant) et `DAT_0198695c` vaut 640 : les
    /// drapeaux du modèle (mot 28 pour une image, mot 12 pour un texte)
    /// étirent en X vers `largeur / 960`, et le mot d'alignement (mot 26 /
    /// mot 10) décale vers le bord droit (`largeur − 960`) ou étire.
    fn place(&self, i: usize, w: i32) -> (Vec2, Vec2) {
        layout(&self.rows[i], w)
    }

    /// Abscisse du modèle, sans debordement hors de la zone logique.
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        self.place(i, w).0
    }

    /// `00516210` : variante 3 quand la première extension est offerte
    /// (`005f7218` : prix en glands nul), sinon variante 0.
    fn variant(&self) -> i32 {
        if self.acorns_price == 0 {
            3
        } else {
            0
        }
    }

    /// `00516210` déplace les cartes : variante 0, `record 24 x + w/2` = 447
    /// et `record 25 x + w/2` = 738 ; variante 3, une seule carte à
    /// l'abscisse de la fiche 12 (595), la carte pièces (fiches 12..17) et la
    /// troisième (fiche 18) sont retirées.
    fn card_centers(&self) -> [Option<i32>; 2] {
        let v = self.variant();
        [card_x(&self.rows, v, 0), card_x(&self.rows, v, 1)]
    }

    /// Rectangle de la carte `which` (0 glands, 1 pièces) à l'écran logique.
    fn card_rect(&self, which: usize, w: i32) -> Option<(f32, f32, f32, f32)> {
        let row = if which == 0 { 6 } else { 12 };
        let cx = self.card_centers()[which]? as f32;
        let bounds = self
            .cards
            .header
            .frames
            .get(self.rows[row][6] as usize)?
            .bounds?;
        let y = self.place(row, w).0.y;
        Some((
            cx + f32::from(bounds.x),
            y + f32::from(bounds.y),
            f32::from(bounds.w),
            f32::from(bounds.h),
        ))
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
        if self.card_rect(0, w).is_some_and(|r| self.inside(r, p)) {
            return PanelClick::Acorns;
        }
        if self.card_rect(1, w).is_some_and(|r| self.inside(r, p)) {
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
        // Chaque fiche est peinte à sa position du modèle plus le décalage
        // d'alignement (`005536bc`), avec le facteur d'échelle de ses
        // drapeaux (`0054313c`) : aucune autre échelle (le facteur HD 4/3
        // des fiches 0 et 3 n'a aucune source).
        let sprite = |i: usize| {
            let (pos, scale) = self.place(i, w);
            (pos * unit, unit * scale)
        };
        let (at, scale) = sprite(0);
        self.background.draw(self.rows[0][6] as usize, at, scale);
        let (at, scale) = sprite(2);
        self.hero.draw(self.rows[2][6] as usize, at, scale);
        let (at, scale) = sprite(3);
        self.inner.draw(self.rows[3][6] as usize, at, scale);
        let (at, scale) = sprite(1);
        self.ui.draw(self.rows[1][6] as usize, at, scale);
        // Cartes : leur abscisse vient de `00516210` (`card_centers`), leur
        // ordonnée de la fiche.
        for (slot, bg, bar, art) in [(0usize, 6usize, 8usize, 10usize), (1, 12, 14, 16)] {
            let Some(cx) = self.card_centers()[slot] else {
                continue;
            };
            for (i, sheet, frames) in [
                (bg, &self.cards, self.rows[bg][6] as usize),
                (bar, &self.ui, self.rows[bar][6] as usize),
                (art, &self.art, self.rows[art][6] as usize),
            ] {
                let (pos, scale) = self.place(i, w);
                sheet.draw(frames, vec2(cx as f32, pos.y) * unit, unit * scale);
            }
        }
        let center = |i: usize| {
            let r = &self.rows[i];
            self.pos(i, w) + vec2(f32::from(r[5] >> 1), f32::from(r[6] >> 1))
        };
        // Libellé et prix sont centrés sur leur carte (`00516210` prend les
        // fiches 24 et 25, zones de 213 × 250 centrées sur les cartes).
        let on_card = |i: usize, slot: usize| {
            let r = &self.rows[i];
            let vy = self.pos(i, w).y + f32::from(r[6] >> 1);
            self.card_centers()[slot].map_or(center(i), |cx| vec2(cx as f32, vy))
        };
        for (i, slot, text, tint) in [
            (5usize, None, self.title.as_str(), [1.; 3]),
            (4, None, self.message.as_str(), [1.; 3]),
            // Libellés des cartes : bleu foncé sur le fond clair (LABEL_TINT).
            (7, Some(0), self.acorn_label.as_str(), LABEL_TINT),
            (13, Some(1), self.coin_label.as_str(), LABEL_TINT),
        ] {
            if slot.is_some_and(|s| self.card_centers()[s].is_none()) {
                continue;
            }
            let scale = (f32::from(self.rows[i][5]) / font.line_width(text)).min(1.);
            let at = slot.map_or_else(|| center(i), |s| on_card(i, s));
            let mut item = loading_text(
                &font,
                text,
                (at + vec2(0., baseline(&screen.font_header, scale))).to_array(),
            );
            item.scale = [scale; 2];
            screen.paint(&compose(view, &[item]), tint, &screen.font_atlas);
        }
        for (i, slot, text, frame) in [
            (9usize, 0usize, self.acorns_text.as_str(), 29usize),
            (15, 1, self.coins_text.as_str(), 182),
        ] {
            if self.card_centers()[slot].is_none() {
                continue;
            }
            let advance = self
                .icon
                .header
                .frames
                .get(frame)
                .and_then(|f| f.bounds)
                .map_or(0., |b| f32::from(b.w));
            let width = font.line_width(text) + advance;
            let scale = (f32::from(self.rows[i][5]) / width).min(1.);
            let mut at =
                on_card(i, slot) + vec2(-width * scale / 2., baseline(&screen.font_header, scale));
            // L'icône précède le montant dans la zone de prix.
            self.icon.draw(frame, at * unit, unit * scale);
            at.x += advance * scale;
            let mut item = Item::new(Content::Text(&font, text, Align::Left), at.to_array());
            item.scale = [scale; 2];
            screen.paint(&compose(view, &[item]), [1.; 3], &screen.font_atlas);
        }
    }
}

/// `005536bc` (décalage d'alignement) et `0054313c` (échelle du modèle) sur
/// une fiche de panneau, en unités logiques de 640 de haut.
///
/// Mots lus : une image (type 1) porte ses drapeaux au mot 28 et son
/// alignement au mot 26, un texte (type 7) au mot 12 et au mot 10. Bits des
/// drapeaux : 0 → `(largeur × x) / 960 − x` et échelle `largeur / 960`,
/// 1 → même chose en Y sur 640. Bits d'alignement : 0 et 4 → même étirement
/// (`005536bc`), 1 → bord droit (`largeur − 960`), 3 → bord bas
/// (`hauteur − 640`).
fn layout(row: &[i16], w: i32) -> (Vec2, Vec2) {
    let w = w.max(1);
    let (flags, align) = if row.first() == Some(&1) {
        (
            i32::from(row.get(28).copied().unwrap_or(0)),
            i32::from(row.get(26).copied().unwrap_or(0)),
        )
    } else {
        (
            i32::from(row.get(12).copied().unwrap_or(0)),
            i32::from(row.get(10).copied().unwrap_or(0)),
        )
    };
    let (x, y) = (i32::from(row[2]), i32::from(row[3]));
    let height = REFERENCE_HEIGHT as i32;
    let mut dx = 0;
    let mut dy = 0;
    if flags & 1 != 0 || align & 1 != 0 {
        dx = w * x / 960 - x;
    }
    if flags & 2 != 0 || align & 4 != 0 {
        dy = height * y / 640 - y;
    }
    if align & 2 != 0 {
        dx = w - 960;
    }
    if align & 8 != 0 {
        dy = height - 640;
    }
    let sx = if flags & 1 != 0 { w as f32 / 960. } else { 1. };
    let sy = if flags & 2 != 0 {
        REFERENCE_HEIGHT as f32 / 640.
    } else {
        1.
    };
    (vec2((x + dx) as f32, (y + dy) as f32), vec2(sx, sy))
}

/// `00516210` : abscisse d'une carte de P14. Variante 0 (glands et pièces) :
/// `record 24 x + w/2` = 447 pour la carte glands, `record 25 x + w/2` = 738
/// pour la carte pièces. Variante 3 (première extension offerte) : une seule
/// carte, à l'abscisse de la fiche 12 (595). `None` : carte retirée.
fn card_x(rows: &[Vec<i16>], variant: i32, slot: usize) -> Option<i32> {
    if variant == 3 {
        if slot != 0 {
            return None;
        }
        return rows.get(12).map(|row| i32::from(row[2]));
    }
    let row = rows.get(if slot == 0 { 24 } else { 25 })?;
    Some(i32::from(row[2]) + (i32::from(row[5]) >> 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fiche d'image de `19_020` : type 1, abscisse, ordonnée, drapeaux au
    /// mot 28, alignement au mot 26 (relevé sur la table du cache local).
    fn sprite(x: i16, y: i16, align: i16, flags: i16) -> Vec<i16> {
        let mut row = vec![0i16; 30];
        row[0] = 1;
        row[2] = x;
        row[3] = y;
        row[26] = align;
        row[28] = flags;
        row
    }

    #[test]
    fn p14_layout_matches_the_measured_positions() {
        // 1280 × 720 : largeur logique `DAT_01986960` = 1138 (640 de haut).
        let w = 1138;
        // Fond `30_003` f0 : mot 28 = 3 → étiré en X (`1138 / 960`).
        let (pos, scale) = layout(&sprite(484, 356, 0, 3), w);
        assert_eq!(pos, vec2(573., 356.));
        assert!((scale.x - 1138. / 960.).abs() < 1e-4 && scale.y == 1.);
        // Panneau interne `28_002` f16 : alignement 5 → `x × 1138 / 960`.
        let (pos, scale) = layout(&sprite(580, 328, 5, 0), w);
        assert_eq!(pos, vec2(687., 328.));
        assert_eq!(scale, vec2(1., 1.));
        // Croix `28_000` f12 : (909, 92) → 1077, 92.
        assert_eq!(layout(&sprite(909, 92, 5, 0), w).0, vec2(1077., 92.));
        // Personnage `36_000` f2 : aucun drapeau, aucun décalage.
        assert_eq!(layout(&sprite(470, 332, 0, 0), w).0, vec2(470., 332.));
        // Cartes déplacées par `00516210` : la fiche garde son alignement 5
        // mais c'est l'abscisse de `00516210` qui est peinte.
        assert_eq!(layout(&sprite(447, 440, 5, 0), w).0.y, 440.);
    }

    #[test]
    fn card_positions_follow_the_variant_of_00516210() {
        // Zones 24 et 25 de `19_020` : 213 × 250 en (341, 312) et (632, 312).
        let mut rows = vec![vec![0i16; 16]; 26];
        rows[12][2] = 595;
        for (i, x) in [(24usize, 341i16), (25, 632)] {
            rows[i][5] = 213;
            rows[i][2] = x;
        }
        assert_eq!(card_x(&rows, 0, 0), Some(447));
        assert_eq!(card_x(&rows, 0, 1), Some(738));
        assert_eq!(card_x(&rows, 3, 0), Some(595));
        assert_eq!(card_x(&rows, 3, 1), None);
    }

    #[test]
    fn text_rows_read_their_own_alignment_words() {
        // Texte type 7 : drapeaux au mot 12, alignement au mot 10.
        let mut row = vec![0i16; 16];
        row[0] = 7;
        row[2] = 266;
        row[3] = 140;
        assert_eq!(layout(&row, 1138).0, vec2(266., 140.));
        row[10] = 1;
        assert_eq!(layout(&row, 1138).0, vec2(315., 140.));
        row[10] = 2;
        assert_eq!(layout(&row, 1138).0, vec2(444., 140.));
    }
}
