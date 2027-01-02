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

    /// 006f4ae8, type 0 et côté 1, rangées 17 à 21.
    pub(super) fn story_notice(
        cache: &Path,
        lang: &LoadedLang,
        key: &str,
        actor: usize,
    ) -> Option<Self> {
        let mut panel = Self::load(cache, lang)?;
        // 005e1844 cas 3, 0165b580 (distinct de 0165b5e0 pour P55).
        let frame = *[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12].get(actor)?;
        panel.notice_sprites.as_ref()?.0.header.frames.get(frame)?;
        panel.rows[18][6] = frame as i16;
        panel.notice = true;
        panel.message = lang.get(key)?.to_owned();
        Some(panel)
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
        self.draw_at(hud, screen, size, 0);
    }

    pub(super) fn draw_at(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        size: [u32; 2],
        elapsed: u64,
    ) {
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
        speaker.draw(self.rows[18][6] as usize, a * unit, unit);
        tail.draw(self.rows[19][6] as usize, b * unit, unit);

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
        // P3, 00576124–00576174 → 00619f8c, comme le bloc court de P30.
        if let Some(timeline) = arrow.header.anims.first().and_then(|&anim| {
            Timeline::new(
                anim,
                &arrow.header.aframes,
                arrow.header.frames.len(),
                DEFAULT_TICK_MS,
            )
        }) {
            let pose = timeline.sample(elapsed, 0);
            let (pos, flags) = pose.placement([c.x, point.y + 46.], [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                arrow.draw_flags(frame, Vec2::from_array(pos) * unit, unit, flags)
            }
        }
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
                screen.paint(&compose(view, &[item]), ICON_TINT, &screen.font_atlas);
                at.x += font.line_width(text) * scale;
            }
        }
    }
}

/// Panneau d'achat d'une extension (P14, table `19_020`, `00516210`).
///
/// Fiches : 0 fond (30_003 f0), 1 croix (28_000 f12), 2 personnage
/// (36_000 f2), 3 panneau interne (28_002 f16), 4 message, 5 titre,
/// 6/12 cartes (28_001 f0) avec titre 7/13, barre verte et prix 8/9 et 14/15,
/// illustration 10/16 (`24_004` f105). La troisième carte (18..23) n'est pas
/// peinte : le monde glace n'a que deux monnaies (`00516210` variante 0).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PanelClick {
    None,
    Close,
    Acorns,
    Coins,
}

/// Croix de fermeture : la fiche 1 de `19_020` porte la frame 12 de `28_000`
/// (rectangle rouge uni 54 × 54), mais la mesure de l'original à
/// 1920 × 1080 montre un **disque** rouge de 53 unités : c'est la frame 70
/// de la même planche (module 146, disque 53 × 53 centré dans une boîte
/// 62 × 61, mêmes modules d'X 44 et 43). Choix par mesure (`research/276`).
/// La zone de clic reste celle de la fiche (frame 12).
const CROSS_FRAME: usize = 70;
/// Couple du disque de 28_000, mots 6 et 20 de 19_034 (research/276).
const CROSS_DOWN: usize = 71;

/// Police `0x520` du titre de P14 (`00542f48`, `mov w1, #0x520` à
/// `005916e0`) : `research/76` §2.13 la donne pour `1_006` quand `w20` est
/// vrai, sinon `1_000`. La mesure de l'original (capitales grasses de 31 px)
/// tranche pour `1_006`.
const TITLE_ATLAS: &str = "1_006";

pub(super) struct Panel {
    rows: Vec<Vec<i16>>,
    background: Sprite,
    inner: Sprite,
    ui: Sprite,
    cards: Sprite,
    art: Sprite,
    hero: Sprite,
    icon: Sprite,
    title_face: Labels,
    pressed: Option<PanelClick>,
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
                CROSS_FRAME,
                CROSS_DOWN,
                rows[8][6] as usize,
                rows[8][20] as usize,
                rows[14][6] as usize,
                rows[14][20] as usize,
            ],
        )?;
        let cards = Sprite::load(
            cache,
            rows[6][5],
            &[
                rows[6][6] as usize,
                rows[6][20] as usize,
                rows[12][6] as usize,
                rows[12][20] as usize,
            ],
        )?;
        let art = Sprite::load(cache, rows[10][5], &[rows[10][6] as usize])?;
        let hero = Sprite::load(cache, rows[2][5], &[rows[2][6] as usize])?;
        let icon = Sprite::load(cache, 0, &[29, 22])?;
        let title_face = Labels::load(cache, TITLE_ATLAS)?;
        Some(Self {
            rows,
            background,
            inner,
            ui,
            cards,
            art,
            hero,
            icon,
            title_face,
            pressed: None,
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
        self.pressed = None;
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

    /// Position d'une fiche : `x` de la table plus le décalage d'ancre du
    /// panneau, `y` tel quel ; les sprites `30_003` et `28_002` au profil HD.
    fn place(&self, i: usize, w: i32) -> (Vec2, Vec2) {
        layout(&self.rows[i], w, panel_root(&self.rows))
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
    fn card_centers(&self, w: i32) -> [Option<i32>; 2] {
        let v = self.variant();
        let root = panel_root(&self.rows);
        let dx = w.max(1) * root / 960 - root;
        [0, 1].map(|slot| card_x(&self.rows, v, slot).map(|x| x + dx))
    }

    /// Rectangle de la carte `which` (0 glands, 1 pièces) à l'écran logique.
    fn card_rect(&self, which: usize, w: i32) -> Option<(f32, f32, f32, f32)> {
        let row = if which == 0 { 6 } else { 12 };
        let cx = self.card_centers(w)[which]? as f32;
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

    fn target(&self, p: Vec2, w: i32) -> PanelClick {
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
        PanelClick::None
    }

    pub(super) fn drag(&mut self, p: Vec2, w: i32, start: bool) {
        let target = self.target(p, w);
        if start {
            self.pressed = Some(target);
        } else if self.pressed != Some(target) {
            // Comme P19, sortir annule l’appui, même en revenant.
            self.pressed = None;
        }
    }

    pub(super) fn click(&mut self, p: Vec2, w: i32) -> PanelClick {
        let target = self.target(p, w);
        if self.pressed.take() != Some(target) {
            return PanelClick::None;
        }
        // Un clic commencé et terminé hors bouton ferme toujours P14.
        if target == PanelClick::None {
            PanelClick::Close
        } else {
            target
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
        )
        .with_space_frame(1);
        // Ancre et échelle HD du décor, voir research/274.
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
        // Disque mesuré 3 px plus bas à 1080p (research/276).
        let cross = if self.pressed == Some(PanelClick::Close) {
            CROSS_DOWN
        } else {
            CROSS_FRAME
        };
        self.ui.draw(cross, at + vec2(0., 2. * unit.y), scale);
        // Cartes : leur abscisse vient de `00516210` (`card_centers`), leur
        // ordonnée de la fiche.
        for (slot, bg, bar, art) in [(0usize, 6usize, 8usize, 10usize), (1, 12, 14, 16)] {
            let Some(cx) = self.card_centers(w)[slot] else {
                continue;
            };
            // 0054313c : le mot 20 remplace la trame au repos pendant
            // l’appui. La barre accompagne la carte de la même monnaie.
            let button = [PanelClick::Acorns, PanelClick::Coins][slot];
            let column = if self.pressed == Some(button) { 20 } else { 6 };
            for (i, sheet, frames) in [
                (bg, &self.cards, self.rows[bg][column] as usize),
                (bar, &self.ui, self.rows[bar][column] as usize),
                (art, &self.art, self.rows[art][6] as usize),
            ] {
                let (pos, scale) = self.place(i, w);
                let mut at = vec2(cx as f32, pos.y) * unit;
                if i == bg {
                    // Aligner le bord supérieur de la trame, sans déplacer
                    // l’illustration ni la barre (mesure 1920 × 1080, note 276).
                    let Some(bounds) = sheet.header.frames[frames].bounds else {
                        continue;
                    };
                    at.y = card_origin_y(pos.y, bounds.y, unit.y * scale.y);
                }
                sheet.draw(frames, at, unit * scale);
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
            self.card_centers(w)[slot].map_or(center(i), |cx| vec2(cx as f32, vy))
        };
        // Titre : `00542f48` — ombre noire à +1 et `alpha/3`, puis le texte en
        // palette 0 (blanche), police `0x520` (voir `TITLE_ATLAS`).
        if let Some(title_font) = self.title_face.font_with_map(screen.mapping.as_deref()) {
            let title_font = title_font.with_space_frame(1);
            let scale =
                (f32::from(self.rows[5][5]) / title_font.line_width(self.title.as_str())).min(1.);
            let at = center(5) + vec2(0., baseline(&self.title_face.header, scale));
            for (delta, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., [1.; 3], 1.)] {
                let mut item = loading_text(
                    &title_font,
                    self.title.as_str(),
                    (at + Vec2::splat(delta)).to_array(),
                );
                item.scale = [scale; 2];
                item.effect.alpha = alpha;
                screen.paint(&compose(view, &[item]), tint, &self.title_face.texture);
            }
        }
        for (i, slot, text, tint) in [
            (4usize, None, self.message.as_str(), [1.; 3]),
            // Libellés des cartes : bleu foncé sur le fond clair (LABEL_TINT).
            (7, Some(0), self.acorn_label.as_str(), LABEL_TINT),
            (13, Some(1), self.coin_label.as_str(), LABEL_TINT),
        ] {
            if slot.is_some_and(|s| self.card_centers(w)[s].is_none()) {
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
            (15, 1, self.coins_text.as_str(), 22),
        ] {
            if self.card_centers(w)[slot].is_none() {
                continue;
            }
            // Icônes de P14 (research/269). Comme CoinPrice, inclure
            // le décalage du module dans l’avance avant de centrer.
            let Some(bounds) = self.icon.header.frames[frame].bounds else {
                continue;
            };
            let advance = f32::from(bounds.x) + f32::from(bounds.w);
            let width = font.line_width(text) + advance;
            let scale = (f32::from(self.rows[i][5]) / width).min(1.);
            let mut at = on_card(i, slot)
                + vec2(
                    -(width * scale / 2.).floor(),
                    baseline(&screen.font_header, scale),
                );
            // L'icône précède le montant dans la zone de prix.
            self.icon.draw(frame, at * unit, unit * scale);
            at.x += advance * scale;
            // Ombre du montant comme le titre (00542f48).
            for (offset, tint, alpha) in [(1., [0.; 3], 1. / 3.), (0., [1.; 3], 1.)] {
                let mut item = Item::new(
                    Content::Text(&font, text, Align::Left),
                    (at + Vec2::splat(offset)).to_array(),
                );
                item.scale = [scale; 2];
                item.effect.alpha = alpha;
                screen.paint(&compose(view, &[item]), tint, &screen.font_atlas);
            }
        }
    }
}

/// Le haut de 28_001 f0 tombe à 524 px pour 311 × 1080 / 640.
fn card_origin_y(y: f32, top: i16, unit: f32) -> f32 {
    let offset = f32::from(top) * unit;
    (y * unit + offset).floor() - offset
}

/// Ancre horizontale du panneau : la fiche `28_002` (identifiant 202), comme
/// le fond de P3 (`Dialog::pos`, fiche 3), la barre du HUD (`bar_position`,
/// fiche 95) et P19 (`market::Panel::pos`, fiche 0 ou 134). Le décalage
/// appliqué à tout le panneau est `(largeur logique × ancre) / 960 − ancre`.
fn panel_root(rows: &[Vec<i16>]) -> i32 {
    rows.iter()
        .find(|row| row.first() == Some(&1) && row.get(5) == Some(&202))
        .map_or(0, |row| i32::from(row[2]))
}

/// Position d'une fiche de panneau (`005536bc`) et son échelle (`0054313c`).
///
/// Le fond `30_003` (identifiant 303) et le panneau interne `28_002` (202)
/// sont peints au profil HD (`const HD`, `006e1c60` / `006e1ebc`), comme le
/// fond de P3 et les panneaux de `companion.rs`. Le fond suit aussi les
/// drapeaux du mot 28 (research/276). Les autres fiches gardent
/// l'échelle 1. Vérifié sur la capture de l'original (1920 × 1080) : croix
/// 1014 unités (modèle 1016), cartes 549 et 841 (modèle 554 et 845),
/// personnage +106, panneau bleu 663 unités de large (modèle 669).
fn layout(row: &[i16], w: i32, root: i32) -> (Vec2, Vec2) {
    let w = w.max(1);
    // 0054313c : le fond 30_003 suit le canevas, pas l’ancre
    // du panneau. Le second axe reste à 640/640 (research/276).
    if row[0] == 1 && row[5] == 303 && row[28] & 1 != 0 {
        let stretch = w as f32 / 960.;
        return (
            vec2(f32::from(row[2]) * stretch, f32::from(row[3])),
            vec2(HD * stretch, HD),
        );
    }
    let dx = w * root / 960 - root;
    let scale = if row.first() == Some(&1) && matches!(row.get(5), Some(303) | Some(202)) {
        HD
    } else {
        1.
    };
    (
        vec2((i32::from(row[2]) + dx) as f32, f32::from(row[3])),
        vec2(scale, scale),
    )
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
        // Ancre : la fiche `28_002` de `19_020`, en (580, 328) → +107.
        let mut rows = vec![vec![0i16; 30]; 26];
        for (i, x, y, id) in [
            (0usize, 484i16, 356i16, 303i16),
            (1, 909, 92, 200),
            (2, 470, 332, 600),
            (3, 580, 328, 202),
        ] {
            rows[i][0] = 1;
            rows[i][2] = x;
            rows[i][3] = y;
            rows[i][5] = id;
        }
        let root = panel_root(&rows);
        assert_eq!(root, 580);
        // Croix `28_000` f12 : 909 → 1016 unités (capture : 1014), échelle 1.
        assert_eq!(layout(&rows[1], w, root), (vec2(1016., 92.), vec2(1., 1.)));
        // Personnage `36_000` f2 : aucun décalage de fiche.
        assert_eq!(layout(&rows[2], w, root), (vec2(577., 332.), vec2(1., 1.)));
        // Cadre `30_003` f0 et panneau `28_002` f16 : profil HD.
        rows[0][28] = 3;
        let (origin, scale) = layout(&rows[0], 1137, root);
        let unit = 1920. / 1137.;
        assert!((origin.x * unit - 968.).abs() < 0.001);
        assert!((scale.x * unit - 2.66).abs() < 0.001);
        assert_eq!((origin.y, scale.y), (356., HD));
        assert_eq!(layout(&rows[3], w, root), (vec2(687., 328.), vec2(HD, HD)));
        // Cartes déplacées par `00516210` : (447, 440) → 554.
        assert_eq!(layout(&sprite(447, 440, 0, 0), w, root).0, vec2(554., 440.));
        assert_eq!(layout(&sprite(738, 440, 0, 0), w, root).0, vec2(845., 440.));
        let mut text = vec![0i16; 16];
        text[0] = 7;
        text[2] = 266;
        text[3] = 140;
        assert_eq!(layout(&text, w, root), (vec2(373., 140.), vec2(1., 1.)));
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
    fn p14_card_top_matches_the_first_non_blue_scanline() {
        // 19_020 fiches 6 et 12, 28_001 f0, research/276.
        let unit = 1080. / REFERENCE_HEIGHT;
        let y = card_origin_y(440., -129, unit);
        assert_eq!(y - 129. * unit, 524.);
        assert_eq!(y + 129. * unit, 524. + 258. * unit);
    }

    #[test]
    #[ignore = "cache privé REBORN_TEST_CACHE"]
    fn p14_card_heights_and_positions_from_cache() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let rows = records(&std::fs::read(cache.join("blobs/19_020.bin")).unwrap()).unwrap();
        let sheet = load_header(&cache, "28_001").unwrap();
        let root = panel_root(&rows);
        for (slot, row) in [(0, 6), (1, 12)] {
            assert_eq!(rows[row][5], 201);
            let bounds = sheet.frames[rows[row][6] as usize].bounds.unwrap();
            assert_eq!(
                (bounds.x, bounds.y, bounds.w, bounds.h),
                (-107, -129, 214, 258)
            );
            let (origin, scale) = layout(&rows[row], 1137, root);
            assert_eq!(scale, Vec2::ONE);
            assert_eq!(origin.y + f32::from(bounds.y), 311.);
            assert_eq!(rows[24 + slot][6], 250);
            assert_eq!(rows[row + 1][6], 30);
            assert_eq!(rows[row + 3][6], 47);
            let center =
                |variant| card_x(&rows, variant, slot).map(|x| x + 1137 * root / 960 - root);
            assert_eq!(center(0), [Some(553), Some(844)][slot]);
            assert_eq!(center(3), [Some(701), None][slot]);
        }
    }

    #[test]
    fn text_rows_keep_their_table_position() {
        // Texte type 7 : meme decalage d'ancre que les images, echelle 1.
        let mut row = vec![0i16; 16];
        row[0] = 7;
        row[2] = 266;
        row[3] = 140;
        assert_eq!(layout(&row, 1138, 580), (vec2(373., 140.), vec2(1., 1.)));
    }
}
