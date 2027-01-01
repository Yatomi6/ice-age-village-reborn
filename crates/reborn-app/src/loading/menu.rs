//! Pile du menu en village libre. Sources et limites dans research/257-menu.md.
use super::*;
use std::collections::BTreeMap;

// Nombre de fiches des blocs 19_PPP vérifiés.
const PAGES: [(usize, usize); 10] = [
    (12, 55),
    (16, 11),
    (25, 13),
    (26, 6),
    (27, 24),
    (34, 3),
    (35, 37),
    (46, 28),
    (108, 20),
    (112, 12),
];
const NOTICES: [&str; 8] = [
    "IOS_notificationReward",
    "IOS_notificationAdoption",
    "IOS_notificationInactivity",
    "IOS_notificationCollect",
    "IOS_notificationSick",
    "MainHelp_Networking_HyraxTree_Title",
    "IOS_TimedEventsTitle",
    "IOS_Notification_Playerproject_Menu_Caption",
];

#[derive(Debug)]
struct Navigation {
    stack: Vec<usize>,
    category: usize,
    alerts: bool,
    effects: bool,
    notices: [bool; 8],
    volume: [u8; 2],
    enabled: [bool; 2],
    language: Option<u8>,
}
impl Navigation {
    fn fresh() -> Self {
        // 007838e4, +32a…333 et +364/365.
        Self {
            stack: vec![],
            category: 0,
            alerts: true,
            effects: true,
            notices: [true; 8],
            volume: [0x3c; 2],
            enabled: [true; 2],
            language: None,
        }
    }
    fn page(&self) -> usize {
        self.stack.last().copied().unwrap_or(0)
    }
    fn back(&mut self) {
        // P26 remplace P25 à l'aller et le rouvre au retour (0049cbb8).
        if self.stack.pop() == Some(26) {
            self.stack.push(25)
        }
    }
    fn activate(&mut self, i: usize) {
        // 005e0850. P16 = 004c97bc dans l'état initial de 0081ddb4.
        let target = match (self.page(), i) {
            (0, 91) => 12,
            (12, 2) => 16,
            (12, 3) => 25,
            (12, 10) => 34,
            (16, 2) => 46,
            (16, 3) => 35,
            (16, 4) => 27,
            (16, 5) => 112,
            (25, 2..=5) => {
                self.category = i - 2;
                self.stack.pop();
                26
            }
            (25, 6) => 108,
            (12 | 16 | 25 | 26 | 35 | 46 | 108 | 112, 0) | (27, 1) | (34, 2) => return self.back(),
            (27, 8..=22) => {
                // 005e0850 et 005266dc…00526754
                self.language = Some([0, 8, 1, 5, 2, 6, 4, 7, 3, 9, 10, 11, 13, 12, 15][i - 8]);
                return;
            }
            (46, 18 | 22) => {
                let channel = (i - 18) / 4;
                self.enabled[channel] = !self.enabled[channel];
                return;
            }
            (112, 6 | 7) if i == 6 + usize::from(self.alerts) => {
                self.alerts = !self.alerts;
                return;
            }
            (46, 20 | 21) if i == 20 + usize::from(self.effects) => {
                self.effects = !self.effects;
                return;
            }
            (35, 4..=32) if i % 4 == 0 => {
                let flag = &mut self.notices[i / 4 - 1];
                *flag = !*flag;
                return;
            }
            _ => return,
        };
        self.stack.push(target)
    }
    fn visible(&self, i: usize, row: &[i16]) -> bool {
        match (self.page(), i) {
            (12, 5 | 7 | 14..=19) | (27, 0 | 7) => false,
            (35, 3..=34) => true,
            (46, 5 | 10) => true,
            (112, 4) => self.alerts,
            (112, 6 | 7) => i == 6 + usize::from(self.alerts),
            (46, 14) => self.effects,
            (46, 20 | 21) => i == 20 + usize::from(self.effects),
            _ => row[10] != 0,
        }
    }
}

type Rows = Vec<Vec<i16>>;
struct Line {
    slot: usize,
    text: String,
}
struct Credit {
    line: Line,
    kind: u32,
    image: Option<(i16, usize)>,
}
pub(super) struct Menu {
    nav: Navigation,
    panels: BTreeMap<usize, Rows>,
    sheets: BTreeMap<i16, Sprite>,
    fonts: BTreeMap<usize, Labels>,
    mapping: Vec<Option<u32>>,
    captions: BTreeMap<(usize, usize), Line>,
    switches: [String; 2],
    help: [Vec<Line>; 4],
    credits: Vec<Credit>,
    slider: Option<usize>,
    start: u64,
    scroll: f32,
    drag: Option<f32>,
    moved: bool,
}

// 00512118, branche 019860f8. Les clés des deux colonnes sont distinctes.
fn help(lang: &LoadedLang, category: usize) -> Vec<Line> {
    let mut lines = vec![];
    let (group, topics): (&str, &[&str]) = match category {
        0 => (
            "Gameplay",
            &[
                "Habitats",
                "Breeding",
                "FunBuildings",
                "Decorations",
                "Quests",
                "Expansions",
                "Collections",
                "ScratEvent",
                "SnowPiles",
                "KungFu",
                "CollectFrenzy",
                "HabCustomization",
                "DinoWorld",
                "SidDiving",
                "PlayerProject",
                "AnimalLeveling",
            ],
        ),
        1 => (
            "Networking",
            &[
                "Community",
                "NPCVillage",
                "RandomVillage",
                "BonusGift",
                "FindScrat",
                "Like",
                "HyraxTree",
                "Character",
                "Following",
                "CommunityEvents",
            ],
        ),
        2 => (
            "Resources",
            &[
                "Coins",
                "Cash",
                "Xp",
                "Reputation",
                "Token",
                "CollectFrenzyToken",
                "HolidayTokens",
                "WheelTokens",
            ],
        ),
        _ => ("IAPL", &["Thank", "Policy"]),
    };
    for topic in topics {
        let base = format!("MainHelp_{group}_{topic}");
        let (title, body) = match *topic {
            "Community" => (format!("{base}_Title"), "MessageCoppa_friendsmap".into()),
            "RandomVillage" => (format!("{base}_Title"), "MessageCoppa_OtherVillage".into()),
            "Character" => (
                "MessageCoppa_Character_Village".into(),
                "MessageHelp_Character_Villages".into(),
            ),
            "Thank" => (
                "IOS_IAPL_Help_Title".into(),
                "Android_IAPL_ThankMessage2_ANMP".into(),
            ),
            "Policy" => (String::new(), "Android_IAPL_GameloftPolicy_Pub".into()),
            _ => (format!("{base}_Title"), format!("{base}_Content")),
        };
        for (slot, key) in [(3, title), (0, body)] {
            if let Some(text) = lang.get(&key) {
                lines.push(Line {
                    slot,
                    text: text.to_owned(),
                })
            }
        }
    }
    lines
}

fn credits(mut bytes: &[u8], lang: &LoadedLang) -> Option<Vec<Credit>> {
    fn word(bytes: &mut &[u8]) -> Option<u32> {
        let (v, rest) = bytes.split_at_checked(4)?;
        *bytes = rest;
        Some(u32::from_le_bytes(v.try_into().ok()?))
    }
    let mut lines = vec![];
    for _ in 0..word(&mut bytes)? {
        word(&mut bytes)?;
        let n = u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?);
        let (key, rest) = bytes[2..].split_at_checked(n.into())?;
        bytes = rest;
        let kind = word(&mut bytes)?;
        let sheet = word(&mut bytes)?;
        let frame = word(&mut bytes)?;
        let image = if kind == 4 {
            Some((i16::try_from(sheet).ok()?, frame as usize))
        } else {
            None
        };
        let text = if image.is_some() {
            String::new()
        } else {
            let Some(value) = lang.get(std::str::from_utf8(key).ok()?) else {
                continue;
            };
            if kind == 3 {
                value.replace("%s", "3.6.9a")
            } else {
                value.to_owned()
            }
        };
        lines.push(Credit {
            kind,
            image,
            line: Line {
                slot: if kind == 2 { 2 } else { 0 },
                text,
            },
        });
    }
    Some(lines)
}

impl Menu {
    pub(super) fn load(cache: &Path, lang: &LoadedLang, mapping: &[Option<u32>]) -> Option<Self> {
        let mut panels = BTreeMap::new();
        let mut required = BTreeMap::<i16, Vec<usize>>::new();
        let mut captions = BTreeMap::new();
        let mut fonts = BTreeMap::new();
        for slot in [0, 2, 3, 5, 6] {
            let name = format!("1_{slot:03}");
            let header = load_header(cache, &name)?;
            let texture = load_font_texture(&cache.join(format!("textures/{name}.png")), &header)?;
            metrics(&header)?;
            let (advances, _) = font_metrics(&header);
            fonts.insert(
                slot,
                Labels {
                    header,
                    texture,
                    advances,
                    texts: vec![],
                },
            );
        }
        for (p, count) in PAGES {
            let rows = records(&std::fs::read(cache.join(format!("blobs/19_{p:03}.bin"))).ok()?)?;
            if rows.len() != count {
                return None;
            }
            if (p == 35 && rows[31][0] != 1) || (p == 46 && rows[4][0] != 1) {
                return None;
            }
            for (i, r) in rows.iter().enumerate() {
                if r[0] == 1 {
                    if r[10] != 0
                        || (p == 35 && (3..=34).contains(&i))
                        || (p == 46 && matches!(i, 5 | 10 | 14 | 20 | 21))
                        || (p == 112 && matches!(i, 4 | 6 | 7))
                    {
                        let frames = required.entry(r[5]).or_default();
                        frames.push(usize::try_from(r[6]).ok()?);
                        if p == 46 && matches!(i, 18 | 19 | 22 | 23) {
                            frames.push(65);
                        }
                        if p == 35 && (4..=32).contains(&i) && i % 4 == 0 {
                            frames.push(0x2b);
                        }
                    }
                } else if r[0] == 2 && r[24] != 0 {
                    let entry = lang.entries.get(usize::try_from(r[17]).ok()?)?;
                    captions.insert(
                        (p, i),
                        Line {
                            slot: r[7] as usize,
                            text: entry.1.clone(),
                        },
                    );
                }
            }
            panels.insert(p, rows);
        }
        for (p, i, slot, key) in [
            (12, 26, 0, "MainSettings"),
            (12, 27, 2, "MainHelp"),
            (12, 28, 2, "MainCustomerSupport"),
            (12, 32, 2, "MainAbout"),
            (12, 33, 5, "MainPrivacyPolicy"),
            (12, 43, 0, "MainTermsOfUse"),
            (12, 44, 0, "MessageDisclaimer_CookiesPolicy"),
            (34, 0, 2, "MainCredits_Title"),
            (25, 12, 2, "Contact_Contact_Menu_Title"),
            (108, 4, 2, "Contact_Contact_Menu_Title"),
            (46, 25, 6, "MainSound"),
            (46, 27, 6, "MainMusic"),
            (46, 26, 6, "MainVFX"),
            (112, 8, 6, "MainAlerts_Acorn_Confirmation"),
            (112, 9, 6, "MainOffLabel"),
            (112, 10, 6, "MainOnLabel"),
        ] {
            if let Some(text) = lang.get(key) {
                captions.insert(
                    (p, i),
                    Line {
                        slot,
                        text: text.to_owned(),
                    },
                );
            }
        }
        for (j, key) in NOTICES.iter().enumerate() {
            if let Some(text) = lang.get(key) {
                captions.insert(
                    (35, 5 + j * 4),
                    Line {
                        slot: 2,
                        text: text.to_owned(),
                    },
                );
            }
        }
        if let (Some(address), Some(email)) = (
            lang.get("Contact_Contact_Menu_Address"),
            lang.get("Contact_Contact_Menu_Email"),
        ) {
            captions.insert(
                (108, 5),
                Line {
                    slot: 0,
                    text: format!("{address}\n{email}"),
                },
            );
        }
        let switches = [
            lang.get("MainOffLabel")?.to_owned(),
            lang.get("MainOnLabel")?.to_owned(),
        ];
        let mut help: [Vec<Line>; 4] = std::array::from_fn(|i| help(lang, i));
        let mut credits = credits(&std::fs::read(cache.join("tables/21_021.bin")).ok()?, lang)?;
        // Les largeurs logiques sont fixes. Préparer les retours à la ligne une
        // fois par langue, y compris les crédits hors de la zone visible.
        let prepare = |line: &mut Line, width: i16| -> Option<()> {
            let font = fonts.get(&line.slot)?.font_with_map(Some(mapping))?;
            line.text = wrap(&line.text, f32::from(width), &font)?;
            Some(())
        };
        for page in &mut help {
            page.retain_mut(|line| prepare(line, panels[&26][2][5]).is_some());
        }
        credits.retain_mut(|credit| {
            credit.image.is_some() || prepare(&mut credit.line, panels[&34][0][5]).is_some()
        });
        for credit in &credits {
            if let Some((sheet, index)) = credit.image {
                required.entry(sheet).or_default().push(index);
            }
        }
        let mut sheets = BTreeMap::new();
        for (sheet, mut frames) in required {
            frames.sort_unstable();
            frames.dedup();
            let sprite = Sprite::load(cache, sheet, &frames)?;
            sheets.insert(sheet, sprite);
        }
        Some(Self {
            nav: Navigation::fresh(),
            panels,
            sheets,
            fonts,
            mapping: mapping.to_vec(),
            captions,
            switches,
            help,
            credits,
            slider: None,
            start: 0,
            scroll: 0.,
            drag: None,
            moved: false,
        })
    }
    pub(super) fn requested_language(&mut self) -> Option<u8> {
        self.nav.language.take()
    }
    pub(super) fn translated_resources(&self, cache: &Path, lang: &LoadedLang) -> Option<Menu> {
        Self::load(cache, lang, &self.mapping)
    }
    pub(super) fn translated(&mut self, mut translated: Menu) {
        self.nav.back();
        std::mem::swap(&mut self.nav, &mut translated.nav);
        *self = translated;
    }
    pub(super) fn open(&self) -> bool {
        self.nav.page() != 0
    }
    pub(super) fn back(&mut self) {
        self.nav.back();
        self.reset_scroll();
    }
    fn reset_scroll(&mut self) {
        self.scroll = 0.;
        self.drag = None;
        self.slider = None;
        self.moved = false;
    }
    fn pos(&self, rows: &Rows, i: usize, width: i32) -> Option<Vec2> {
        let mut pos = quest::origin(rows, i, width)?;
        if self.nav.page() == 46 && matches!(i, 5 | 10) {
            let channel = i / 5 - 1;
            let (left, length) = self.track(width)?;
            let volume = if self.nav.enabled[channel] {
                self.nav.volume[channel]
            } else {
                0
            };
            pos.x = left + (length * f32::from(volume) / 100.).floor();
        }
        if self.nav.page() == 35 && (3..=34).contains(&i) {
            pos.y -= self.scroll;
        }
        Some(pos)
    }
    fn track(&self, width: i32) -> Option<(f32, f32)> {
        let rows = &self.panels[&46];
        let pos = quest::origin(rows, 4, width)?;
        let length = self.sheets[&rows[4][5]].bounds(46, pos)?.w;
        (length > 0.).then_some((pos.x - (length / 2.).floor(), length))
    }
    pub(super) fn release(&mut self, point: Vec2, width: i32, elapsed: u64) {
        self.drag = None;
        if self.slider.take().is_some() {
            return;
        }
        if std::mem::take(&mut self.moved) {
            return;
        }
        let p = self.nav.page();
        let rows = &self.panels[&p];
        for (i, r) in rows.iter().enumerate() {
            if r[0] != 1 || r[9] == 0 || !self.nav.visible(i, r) {
                continue;
            }
            let Some(pos) = self.pos(rows, i, width) else {
                continue;
            };
            if p == 35 && i != 0 {
                let Some(zone) = quest::origin(rows, 2, width) else {
                    continue;
                };
                if !Rect::new(zone.x, zone.y, rows[2][5] as f32, rows[2][6] as f32).contains(point)
                {
                    continue;
                }
            }
            if self.sheets[&r[5]]
                .bounds(r[6] as usize, pos)
                .is_some_and(|b| hit(b, point))
            {
                self.nav.activate(i);
                if p != self.nav.page() {
                    self.start = elapsed;
                    self.reset_scroll();
                }
                return;
            }
        }
    }
    pub(super) fn enter(&mut self, elapsed: u64) {
        self.nav.activate(91);
        self.start = elapsed
    }
}
pub(super) fn hit(b: Rect, p: Vec2) -> bool {
    // 00663d7c : demi-marge entière de 5.
    p.x >= b.x - 2. && p.x <= b.x + b.w + 2. && p.y >= b.y - 2. && p.y <= b.y + b.h + 2.
}

impl Menu {
    fn flow_height(
        &self,
        mut paint: impl FnMut(&Line, &str, f32, bool, Option<(i16, usize)>),
    ) -> f32 {
        let mut y = 0.;
        let mut append = |line: &Line, kind: u32, image: Option<(i16, usize)>| {
            if let Some((sheet, index)) = image {
                if let Some(bounds) = self
                    .sheets
                    .get(&sheet)
                    .and_then(|s| s.bounds(index, Vec2::ZERO))
                {
                    paint(line, "", y + bounds.h, false, image);
                    y += bounds.h;
                }
                return;
            }
            let labels = &self.fonts[&line.slot];
            let Some((height, _)) = metrics(&labels.header) else {
                return;
            };
            for part in line.text.lines() {
                paint(line, part, y + height / 2., matches!(kind, 1 | 2), None);
                y += height;
            }
            if self.nav.page() == 34 && kind != 1 {
                y += height;
            }
        };
        if self.nav.page() == 26 {
            for line in &self.help[self.nav.category] {
                append(line, 0, None)
            }
        } else {
            for credit in &self.credits {
                append(&credit.line, credit.kind, credit.image)
            }
        }
        y
    }
    pub(super) fn drag(&mut self, point: Vec2, width: i32, pressed: bool) {
        let p = self.nav.page();
        if p == 46 {
            let rows = &self.panels[&p];
            if pressed {
                self.slider = [5, 10].iter().position(|&i| {
                    self.pos(rows, i, width)
                        .and_then(|pos| self.sheets[&rows[i][5]].bounds(rows[i][6] as usize, pos))
                        .is_some_and(|b| b.contains(point))
                });
            }
            if let (Some(channel), Some((left, length))) = (self.slider, self.track(width)) {
                let volume = ((point.x - left) / length).clamp(0., 1.);
                self.nav.volume[channel] = (100. * volume) as u8;
                self.nav.enabled[channel] = volume > 0.;
            }
            return;
        }
        if !matches!(p, 26 | 35) {
            return;
        }
        let rows = &self.panels[&p];
        let i = if p == 26 { 3 } else { 2 };
        let Some(pos) = quest::origin(rows, i, width) else {
            return;
        };
        let rect = Rect::new(pos.x, pos.y, rows[i][5] as f32, rows[i][6] as f32);
        if pressed {
            self.drag = rect.contains(point).then_some(point.y);
            self.moved = false;
        }
        if let Some(last) = self.drag {
            let height = if p == 26 {
                self.flow_height(|_, _, _, _, _| {})
            } else {
                let last = &rows[31];
                let Some(bounds) = self.sheets[&last[5]].bounds(last[6] as usize, Vec2::ZERO)
                else {
                    return;
                };
                last[3] as f32 + (bounds.y + bounds.h) * HD - pos.y
            };
            let next = (self.scroll + last - point.y).clamp(0., (height - rect.h).max(0.));
            self.moved |= next != self.scroll;
            self.scroll = next;
            self.drag = Some(point.y);
        }
    }
    pub(super) fn draw(
        &self,
        screen: &LoadingScreen,
        view: Viewport,
        width: i32,
        unit: Vec2,
        elapsed: u64,
    ) {
        let p = self.nav.page();
        // 005f68d0 cas 12, 0061e5f0
        draw_rectangle(
            0.,
            0.,
            screen_width(),
            screen_height(),
            Color::from_rgba(0, 0, 0x11, 0xaf),
        );
        if p == 34 {
            draw_rectangle(
                0.,
                0.,
                screen_width(),
                screen_height(),
                Color::from_rgba(0, 0, 0, 0x96),
            );
        }
        let rows = &self.panels[&p];
        for (i, r) in rows.iter().enumerate() {
            if (p, i) == (35, 3) || (p, i) == (26, 3) {
                let zone = if p == 35 { 2 } else { 3 };
                let Some(start) = quest::origin(rows, zone, width) else {
                    return;
                };
                let size = vec2(rows[zone][5] as f32, rows[zone][6] as f32) * unit;
                market::set_clip(Some((
                    (start.x * unit.x) as i32,
                    (start.y * unit.y) as i32,
                    size.x as i32,
                    size.y as i32,
                )));
            }
            if (p, i) == (35, 35) || (p, i) == (26, 4) {
                market::set_clip(None);
            }
            let Some(pos) = self.pos(rows, i, width) else {
                continue;
            };
            if r[0] == 1 {
                if self.nav.visible(i, r) {
                    let scale = if r[5] == 202 { HD } else { 1. };
                    let frame = if p == 35
                        && (4..=32).contains(&i)
                        && i % 4 == 0
                        && !self.nav.notices[i / 4 - 1]
                    {
                        0x2b
                    } else if p == 46
                        && matches!(i, 18 | 19 | 22 | 23)
                        && !self.nav.enabled[(i - 18) / 4]
                    {
                        65
                    } else {
                        r[6] as usize
                    };
                    self.sheets[&r[5]].draw(frame, pos * unit, unit * scale);
                }
                continue;
            }
            if (p, i) == (26, 3) || (p, i) == (34, 0) {
                let offset = if p == 26 {
                    pos.y - self.scroll
                } else {
                    // 00523688, 005540c4, cas 0x22
                    let h = self.flow_height(|_, _, _, _, _| {})
                        + 30.
                        + metrics(&self.fonts[&2].header).unwrap().0;
                    let y = (r[6] >> 2) as f32
                        - 65. * elapsed.saturating_sub(self.start).saturating_sub(0x578) as f32
                            / 1000.;
                    REFERENCE_HEIGHT - (REFERENCE_HEIGHT - y).rem_euclid(REFERENCE_HEIGHT + h)
                };
                let top = if p == 26 { pos.y } else { 0. };
                let bottom = if p == 26 {
                    top + r[6] as f32
                } else {
                    REFERENCE_HEIGHT
                };
                let center_x = if p == 34 {
                    (width >> 1) as f32
                } else {
                    pos.x + (r[5] >> 1) as f32
                };
                let start = if p == 34 {
                    let labels = &self.fonts[&2];
                    let Some((h, _)) = metrics(&labels.header) else {
                        continue;
                    };
                    if let (Some(title), Some(font)) = (
                        self.captions.get(&(34, 0)),
                        labels.font_with_map(Some(&self.mapping)),
                    ) {
                        text_layer(
                            screen,
                            view,
                            &labels.texture,
                            &font,
                            &title.text,
                            vec2(
                                center_x,
                                offset + 20. + h / 2. + baseline(&labels.header, 1.),
                            ),
                            1.,
                        );
                    }
                    30. + h
                } else {
                    0.
                };
                self.flow_height(|line, text, y, blue, image| {
                    let y = y + start;
                    if let Some((sheet, index)) = image {
                        self.sheets[&sheet].draw(index, vec2(center_x, y + offset) * unit, unit);
                        return;
                    }
                    let y = y + offset;
                    if y >= top && y <= bottom {
                        let labels = &self.fonts[&line.slot];
                        let Some(font) = labels.font_with_map(Some(&self.mapping)) else {
                            return;
                        };
                        let center = vec2(center_x, y + baseline(&labels.header, 1.));
                        if blue {
                            paint_blue(screen, view, labels, &font, text, center, 1.)
                        } else {
                            text_layer(screen, view, &labels.texture, &font, text, center, 1.);
                        }
                    }
                });
                continue;
            }
            let (slot, text) = if p == 35 && (6..=34).contains(&i) && i % 4 == 2 {
                (
                    0,
                    self.switches[usize::from(self.nav.notices[i / 4 - 1])].as_str(),
                )
            } else if let Some(line) = self.captions.get(&(p, i)) {
                (line.slot, line.text.as_str())
            } else {
                continue;
            };
            let Some(labels) = self.fonts.get(&slot) else {
                continue;
            };
            let Some(font) = labels.font_with_map(Some(&self.mapping)) else {
                continue;
            };
            let center = pos + vec2((r[5] >> 1) as f32, (r[6] >> 1) as f32);
            let Some((height, _)) = metrics(&labels.header) else {
                continue;
            };
            let lines = text.lines().count() as f32;
            for (j, part) in text.lines().enumerate() {
                let scale = (r[5] as f32 / font.line_width(part)).min(1.);
                let mark = center
                    + vec2(
                        0.,
                        baseline(&labels.header, scale) + (j as f32 - (lines - 1.) / 2.) * height,
                    );
                if (p == 35 && i % 4 == 1) || slot == 6 {
                    paint_blue(screen, view, labels, &font, part, mark, scale)
                } else {
                    text_layer(screen, view, &labels.texture, &font, part, mark, scale);
                }
            }
        }
    }
}

// 0053f910 variante 1, profil latin.
pub(super) fn paint_blue(
    screen: &LoadingScreen,
    view: Viewport,
    labels: &Labels,
    font: &Font<'_>,
    text: &str,
    mark: Vec2,
    scale: f32,
) {
    let mut item = loading_text(font, text, mark.to_array());
    item.scale = [scale; 2];
    screen.paint(
        &compose(view, &[item]),
        [34. / 255., 150. / 255., 201. / 255.],
        &labels.texture,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routes_and_returns() {
        for path in [
            &[(2, 16), (2, 46)][..],
            &[(2, 16), (3, 35)],
            &[(2, 16), (4, 27)],
            &[(2, 16), (5, 112)],
            &[(3, 25), (6, 108)],
            &[(10, 34)],
        ] {
            let mut nav = Navigation::fresh();
            for i in [79, 83, 85, 87, 99, 98] {
                nav.activate(i);
                assert_eq!(nav.page(), 0)
            }
            nav.activate(91);
            for &(button, panel) in path {
                nav.activate(button);
                assert_eq!(nav.page(), panel)
            }
            for &(_, panel) in path.iter().rev() {
                assert_eq!(nav.page(), panel);
                nav.activate(match panel {
                    27 => 1,
                    34 => 2,
                    _ => 0,
                });
            }
            assert_eq!(nav.page(), 12);
            nav.activate(0);
            assert_eq!(nav.page(), 0);
        }
    }
    #[test]
    fn all_help_categories_reopen_the_list() {
        let mut nav = Navigation::fresh();
        nav.activate(91);
        nav.activate(3);
        for i in 2..=5 {
            nav.activate(i);
            assert_eq!(nav.page(), 26);
            assert_eq!(nav.category, i - 2);
            nav.activate(0);
            assert_eq!(nav.page(), 25);
        }
        nav.activate(0);
        assert_eq!(nav.page(), 12);
    }
    #[test]
    fn unavailable_services_do_not_push_or_close_panels() {
        let mut nav = Navigation::fresh();
        nav.activate(91);
        for button in [4, 5, 6, 7, 8, 9, 11, 12, 13] {
            nav.activate(button);
            assert_eq!(nav.page(), 12);
        }
    }
    #[test]
    fn bad_credit_count_or_short_key_does_not_read_past_input() {
        let lang = LoadedLang { entries: vec![] };
        assert!(credits(&[255; 4], &lang).is_none());
        assert!(credits(&[1, 0, 0, 0, 0, 0, 0, 0, 4, 0, 1], &lang).is_none());
    }
    #[test]
    fn mute_only_affects_the_selected_channel() {
        let mut nav = Navigation::fresh();
        for i in [91, 2, 2, 18] {
            nav.activate(i);
        }
        assert_eq!(nav.enabled, [false, true]);
        nav.activate(22);
        nav.activate(18);
        assert_eq!(nav.enabled, [true, false]);
        assert_eq!(nav.volume, [0x3c; 2]);
    }
    #[test]
    fn switches_keep_their_state_across_pages() {
        let mut nav = Navigation::fresh();
        for i in [91, 2, 5, 7, 0, 2, 21, 0, 3, 4, 0, 5] {
            nav.activate(i)
        }
        assert!(!nav.alerts && !nav.effects && !nav.notices[0]);
        assert!(nav.notices[1..].iter().all(|v| *v));
        nav.activate(6);
        assert!(nav.alerts)
    }
}

#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn menu_capture() {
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
        assert!(hud.menu.is_some(), "chargement menu");
        let snapshot = |hud: &Habitat, id: usize| {
            clear_background(BLACK);
            hud.draw(&screen, size, 100000, None);
            get_screen_data().export_png(&format!("{root}/tiroir-{id}.png"));
        };
        let click =
            |hud: &mut Habitat, pos: Vec2| assert!(hud.release_at(size, pos * unit, 1000, None));
        let button = |hud: &mut Habitat, i: usize| {
            let mut pos = position(&hud.rows, i, width);
            if hud.rows[i][0] == 7 {
                pos += vec2((hud.rows[i][5] >> 1) as f32, (hud.rows[i][6] >> 1) as f32)
            }
            click(hud, pos);
        };
        button(&mut hud, 79);
        button(&mut hud, 100);
        hud.game.borrow_mut().level = 2;
        hud.members.set(3);
        assert!(hud.drawer_open && !hud.menu_open() && hud.social_locked());
        for (i, p) in [(90, 19), (86, 30), (84, 13)] {
            if !hud.drawer_open {
                button(&mut hud, 79)
            }
            button(&mut hud, i);
            assert!(hud.menu_open() && !hud.drawer_open, "fiche {i}");
            snapshot(&hud, p);
            let pos = |id: usize, i: usize| {
                let rows =
                    records(&std::fs::read(cache.join(format!("blobs/19_{id:03}.bin"))).unwrap())
                        .unwrap();
                quest::origin(&rows, i, width).unwrap()
            };
            match p {
                19 => {
                    let start = pos(19, 143) + vec2(300., 480.);
                    hud.menu_drag(start, width, true);
                    for i in 1..=4 {
                        hud.menu_drag(start - vec2(0., 100. * i as f32), width, false)
                    }
                    // Coin haut-gauche de la grille : hors des cartes, donc
                    // sans achat d'animal depuis 004dcfd0 (U071).
                    click(&mut hud, pos(19, 143) + vec2(2., 6.));
                    snapshot(&hud, 1901);
                    hud.market.as_ref().unwrap().check_scrolled_info(width);
                    snapshot(&hud, 1902);
                    let mut wallet = hud.wallet(family);
                    let mut bought = [false; 3];
                    for (tab, id) in [
                        (173, 0),
                        (87, 1),
                        (87, 2),
                        (88, 7),
                        (84, 2),
                        (84, 0),
                        (85, 8),
                        (87, 0),
                    ] {
                        if tab != 173 {
                            let at = pos(19, tab) + vec2(80., 23.);
                            hud.menu_drag(at, width, true);
                            click(&mut hud, at);
                        }
                        let n = hud.market.as_ref().unwrap().check_section(id);
                        snapshot(&hud, 19000 + id as usize);
                        if tab == 87 && matches!(id, 1 | 2) && !bought[id as usize] {
                            bought[id as usize] = true;
                            for offer in hud.market.as_ref().unwrap().test_orders() {
                                scene.preview_order(&cache, &offer.name).expect(&offer.name);
                                scene.placement_top(width, 100000).expect(&offer.name);
                                scene.finish_move(false).unwrap();
                            }
                            let at = hud.market.as_ref().unwrap().test_price(width, false);
                            hud.purchases[0] += wallet[0];
                            hud.menu_drag(at, width, true);
                            click(&mut hud, at);
                            assert!(hud.order.is_none() && hud.menu_open());
                            assert!(hud.purchase_dialog().is_some());
                            click(&mut hud, at);
                            assert!(hud.purchase_dialog().is_none());
                            hud.purchases[0] -= wallet[0];
                            for confirm in [false, true] {
                                let at = hud.market.as_ref().unwrap().test_price(width, false);
                                hud.menu_drag(at, width, true);
                                click(&mut hud, at);
                                let order = hud.order.clone().expect("commande");
                                hud.begin_purchase(&mut scene, 100000);
                                assert!(scene.moving());
                                if confirm {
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
                                    get_screen_data().export_png(&format!("{root}/pose-{id}.png"));
                                }
                                assert_eq!(hud.wallet(family), wallet);
                                hud.finish_placement(&mut scene, confirm, 1000);
                                assert!(!scene.moving());
                                if confirm {
                                    wallet[order.slot] -= order.cost
                                }
                                assert_eq!(hud.wallet(family), wallet);
                                hud.open_catalog(id, 1000).unwrap();
                            }
                        }
                        hud.menu_drag(start, width, true);
                        for j in 1..=n {
                            hud.menu_drag(start - vec2(0., 100. * j as f32), width, false);
                        }
                        snapshot(&hud, 19100 + id as usize);
                        if matches!(id, 0..=2) {
                            let at = hud.market.as_ref().unwrap().test_price(width, true);
                            hud.menu_drag(at, width, true);
                            click(&mut hud, at);
                            assert!(hud.order.is_none() && hud.menu_open());
                            assert!(hud.purchase_dialog().is_none());
                        }
                        assert_eq!(hud.wallet(family), wallet);
                    }
                    // Le glissement vers le bas suit la liste native
                    // 8, 0, 1, 2, 10 (Amis), 7 (00621a90).
                    for id in [1, 2, 10, 7] {
                        let at = pos(19, 87) + vec2(80., 23.);
                        hud.menu_drag(at, width, true);
                        click(&mut hud, pos(19, 85) + vec2(80., 23.));
                        hud.market.as_ref().unwrap().check_section(id);
                    }
                    click(&mut hud, pos(19, 5))
                }
                30 => {
                    let before = hud.wallet(family);
                    click(&mut hud, pos(30, 6));
                    assert!(matches!(
                        hud.nest_dialog,
                        Some(free_nursery::Dialog::Missing(_))
                    ));
                    snapshot(&hud, 3001);
                    click(&mut hud, pos(3, 21));
                    assert_eq!(hud.wallet(family), before);
                    click(&mut hud, pos(30, 5));
                    assert!(matches!(hud.page, Some(DrawerPage::Market)));
                    snapshot(&hud, 1909);
                    let price = hud.next_baby_price().unwrap();
                    let buy = pos(19, 34) + vec2(0., 50.);
                    hud.menu_drag(buy, width, true);
                    click(&mut hud, buy);
                    assert!(matches!(hud.page, Some(DrawerPage::Nursery)));
                    assert_eq!(hud.wallet(family)[0], before[0] - price);
                    snapshot(&hud, 3002);
                    click(&mut hud, pos(30, 5));
                    assert_eq!(hud.nest_dialog, Some(free_nursery::Dialog::Instant));
                    click(&mut hud, pos(3, 6));
                    assert!(hud.nest_dialog.is_none());
                    click(&mut hud, pos(30, 3));
                    button(&mut hud, 79);
                    button(&mut hud, 86);
                    click(&mut hud, pos(30, 5));
                    let cost = hud.instant_price().unwrap();
                    click(&mut hud, pos(3, 7));
                    assert_eq!(hud.nursery.borrow().slots()[0].state, NEST_READY);
                    assert_eq!(hud.wallet(family)[1], before[1] - cost);
                    assert_eq!(hud.wallet(family)[0], before[0] - price);
                    snapshot(&hud, 3003);
                    click(&mut hud, pos(30, 3));
                }
                13 => {
                    click(&mut hud, pos(13, 52));
                    snapshot(&hud, 21);
                    let start = pos(21, 38) + vec2(800., 100.);
                    hud.menu_drag(start, width, true);
                    for j in 1..=5 {
                        hud.menu_drag(start - vec2(100. * j as f32, 0.), width, false);
                    }
                    click(&mut hud, start - vec2(500., 0.));
                    snapshot(&hud, 2101);
                    click(&mut hud, pos(21, 32));
                    click(&mut hud, pos(13, 48));
                }
                _ => unreachable!(),
            }
            assert!(hud.can_edit(), "fermeture {p}");
        }
        for i in [79, 98] {
            let mut pos = position(&hud.rows, i, width);
            if i == 98 {
                pos += vec2((hud.rows[i][5] >> 1) as f32, (hud.rows[i][6] >> 1) as f32)
            }
            assert!(hud.release_at(size, pos * unit, 1000 * i as u64, None));
        }
        let menu = hud.menu.as_mut().unwrap();
        assert_eq!(menu.nav.page(), 12);
        assert_eq!(menu.help.each_ref().map(Vec::len), [32, 20, 16, 3]);
        menu.release(Vec2::ZERO, width, 0);
        assert_eq!(menu.nav.page(), 12);
        for (p, button) in [
            (12, 2),
            (16, 2),
            (46, 0),
            (16, 3),
            (35, 0),
            (16, 4),
            (27, 1),
            (16, 5),
            (112, 0),
            (16, 0),
            (12, 3),
            (25, 2),
            (26, 0),
            (25, 3),
            (26, 0),
            (25, 4),
            (26, 0),
            (25, 5),
            (26, 0),
            (25, 6),
            (108, 0),
            (25, 0),
            (12, 10),
            (34, 2),
            (12, 0),
        ] {
            assert_eq!(menu.nav.page(), p, "avant bouton {button}");
            clear_background(BLACK);
            menu.draw(
                &screen,
                Viewport::new([width as u32, 640], size).unwrap(),
                width,
                unit,
                100000,
            );
            get_screen_data().export_png(&format!(
                "{root}/p{p}-{}.png",
                if p == 26 { menu.nav.category } else { 0 }
            ));
            if p == 46 {
                let knob = menu.pos(&menu.panels[&46], 5, width).unwrap();
                menu.drag(knob, width, true);
                let (left, length) = menu.track(width).unwrap();
                let end = vec2(left + length, knob.y);
                menu.drag(end, width, false);
                menu.release(end, width, 0);
                assert_eq!(menu.nav.volume[0], 100);
            }
            if matches!(p, 26 | 35) {
                let row = &menu.panels[&p][if p == 26 { 3 } else { 2 }];
                let pos = menu
                    .pos(&menu.panels[&p], if p == 26 { 3 } else { 2 }, width)
                    .unwrap();
                let mid = pos + vec2(row[5] as f32, row[6] as f32) / 2.;
                menu.drag(mid, width, true);
                menu.drag(pos, width, false);
                menu.release(pos, width, 0);
                assert!(menu.scroll > 0.);
            }
            let point = menu.pos(&menu.panels[&p], button, width).unwrap();
            menu.release(point, width, 100000);
        }
        assert!(!menu.open());
        assert!(hud.can_edit());
        for (code, index) in [
            (0, 8),
            (1, 10),
            (2, 12),
            (3, 16),
            (4, 14),
            (8, 9),
            (9, 17),
            (10, 18),
            (13, 20),
            (1, 10),
        ] {
            let menu = hud.menu.as_mut().unwrap();
            for i in [91, 2, 4] {
                menu.nav.activate(i)
            }

            let pos = menu.pos(&menu.panels[&27], index, width).unwrap();
            menu.release(pos, width, 0);
            let name = hud.apply_menu_language().expect("changement de langue");
            let source =
                LoadedLang::load(&cache.join(format!("lang/22.pak_{code:03}.bin"))).unwrap();
            assert_eq!(source.get("MessageHUD_Name"), Some(name.as_str()));
            assert_eq!(hud.actions.texts[4], source.get(ACTIONS[4].1).unwrap());
            assert_eq!(hud.menu.as_ref().unwrap().nav.page(), 16);
            hud.menu_back();
            hud.menu_back();
        }
        button(&mut hud, 79);
        button(&mut hud, 86);
        assert!(hud.release_at([960, 640], vec2(372., 501.), 30000, Some(family)));
        assert_eq!(hud.guide6.get(), GUIDE6_HATCH);
        for now in (30000..60000).step_by(100) {
            hud.draw(&screen, size, now, None);
            if hud.guide6.get() != GUIDE6_HATCH {
                break;
            }
            next_frame().await;
        }
        assert!(hud.nursery.borrow().slots()[0].is_free());
        for now in (60000..70000).step_by(100) {
            hud.advance_arrival(now);
        }
        assert_eq!(hud.members.get(), 4);
        assert_eq!(hud.guide6.get(), GUIDE6_REUNION);
        snapshot(&hud, 3004);
        let rows = records(&std::fs::read(cache.join("blobs/19_002.bin")).unwrap()).unwrap();
        click(&mut hud, quest::origin(&rows, 11, width).unwrap());
        assert!(hud.can_edit());
    });
}
