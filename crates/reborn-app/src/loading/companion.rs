//! Sous-ensemble de P6 au repos, profil de research/87.
use super::*;
use crate::loading::p6_clock;
use reborn_formats::bsprite::{aframe_index, fmodule_index, Module, Rect};

// État `+0xec` de l'objet sélectionné sur le profil neuf (research/86, 98).
const FRESH_SELECTION_STATE: u16 = 1;
// Après l’arrivée du compagnon, les deux adultes sont visibles (village::draw_residents).
pub(super) const GUIDE6_SELECTION_STATE: u16 = 2;
// 0059f608 : modèle de la fiche 16 et icône pièce de 24_000.
const YIELD_TEMPLATE_ICON: usize = 182;
// 0053f910 cas 1 : couleur de palette des fiches 15 et 16 (index 1 sur le
// profil standard, UI+0x11fe8 nul — 005733e4 et 005ae9dc, `csel w2` 10/1).
const LABEL_TINT: [f32; 3] = [34. / 255., 150. / 255., 201. / 255.];
// 0059f608 / 005ae9dc : l'icône inline (`\[182]`, `\[183]`) est lue dans
// l'atlas « /24 » (`24_000`, 006e1844) et blittée par 0078bf88 → 0078c64c, qui
// prend sa teinte dans l'objet atlas (+0x248..+0x250). 0053f910 ne règle que
// l'objet police (UI+0x1cf8) : la palette 1 ne touche donc que le texte et
// l'icône garde les couleurs de son sprite.
const ICON_TINT: [f32; 3] = [1.; 3];
// 0055e500 : les fiches d'un panneau sont dessinées dans l'ordre de leur
// indice. La croix (fiche 0) passe donc avant le fond (fiche 1).
const FICHE_ORDER: [usize; 5] = [0, 1, 3, 4, 7];
// Fiches du guidage : achat (3) et croix (0). Le déplacement libre utilise la fiche 7.
const BUTTON_FICHES: [usize; 2] = [3, 0];

/// Actions des fiches bouton de la fiche d'un objet posé.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::loading) enum ObjectAction {
    Buy,
    /// `004deee0` : entrée dans le mini-jeu (fiche 3 de P6).
    PlayGame,
    /// `004ddc94` : prise de l'objet pour le déplacer.
    Move,
    /// `004de6e0` : l'objet quitte le village et entre à l'inventaire.
    PutAway,
    /// `0049e844` : fermeture de la fiche (croix).
    Close,
}

// 005e0850 cas 6 et cas 7 : chaque fiche bouton du panneau reçoit un rappel.
// P6 : 7 → 004ddc94, 4 → 004de6e0, 0 → 0049e844. Les légendes 17 et 18 de
// `19_006` sont posées sous les fiches 7 et 4 (x 348 et 504). P7 : 5 → 004ddc94,
// 2 → 004de6e0, 0 → 0049e844, légendes 12 et 13 de `19_007` sous 5 et 2.
const P6_BUTTONS: [(usize, ObjectAction); 4] = [
    (7, ObjectAction::Move),
    (4, ObjectAction::PutAway),
    (0, ObjectAction::Close),
    (3, ObjectAction::Buy),
];
const P7_BUTTONS: [(usize, ObjectAction); 3] = [
    (5, ObjectAction::Move),
    (2, ObjectAction::PutAway),
    (0, ObjectAction::Close),
];

/// P6 pour une attraction de mini-jeu (type 3, `spe_kungfuscrat`).
/// Mêmes fiches 3/4/7/0 que P6 : le bouton 3 est le bouton vert
/// `MessageContextButtonMinigameKungFuScrat` (`004deee0`).
const MINIGAME_BUTTONS: [(usize, ObjectAction); 4] = [
    (7, ObjectAction::Move),
    (4, ObjectAction::PutAway),
    (0, ObjectAction::Close),
    (3, ObjectAction::PlayGame),
];

/// Icône du jeton (`\[119]`, atlas `24_000`), texte et minuterie de P6.
const TOKEN_ICON: usize = 119;
const TIMER_ICON: usize = 183;

// 0049ab18 : clé de réglage (FUN_0067cd78 sur FUN_00643000) remise par
// l'état `+0xec` ; 1 → 0x31e (798), 2 → 799, 3 → 800, autre → pas de remise.
pub(super) fn discount_key(state: u16) -> Option<u32> {
    match state {
        1 => Some(0x31e),
        2 => Some(799),
        3 => Some(800),
        _ => None,
    }
}

// 0049ab18 : fVar3 = valeur * 0.01 ; prix -= (int)(fVar3 * prix).
pub(super) fn price_after_discount(price: i64, percent: i64) -> i64 {
    price - ((percent as f32 * 0.01) * price as f32) as i64
}

/// P30 (`0x1e`), table `19_030`, 50 fiches (28 type 1, 22 type 7),
/// ouverte par `004cc148` (`00497640(UI, 0x1e, 0, 1)`). Voir research/212.
/// Les modalités de la fiche 5 et de `004e2fc8` sont dans research/212.
pub(super) struct NurseryPanel {
    rows: Vec<Vec<i16>>,
    images: Vec<(usize, Sprite, usize)>,
    heading: Labels,
    count: Option<Labels>,
    egg: Sprite,
    confirm: InstantDialog,
    place: String,
    description: String,
    babies: std::collections::BTreeMap<String, (String, reborn_formats::tables::ElementDef)>,
    instant: String,
    unlock: String,
}

impl NurseryPanel {
    pub(super) fn reunion(
        &self,
        cache: &Path,
        lang: &LoadedLang,
        species: &str,
    ) -> Option<Reunion> {
        let (_, model) = self.babies.get(species)?;
        Reunion::load(cache, lang, lang.get(&model.loc_key)?, model)
    }

    pub(super) fn load(cache: &Path, lang: &LoadedLang) -> Option<Self> {
        let template = lang.get("MessageBreedingMenu_Baby")?;
        let babies = reborn_formats::tables::parse_elements(
            &std::fs::read(cache.join("tables/21_001.bin")).ok()?,
        )?
        .into_iter()
        .filter(|m| m.type_ == 0)
        .filter_map(|m| {
            let label = template.replace("%s", lang.get(&m.loc_key)?);
            Some((m.name.clone(), (label, m)))
        })
        .collect();
        let rows = records(&std::fs::read(cache.join("blobs/19_030.bin")).ok()?)?;
        if rows.len() != 50 {
            return None;
        }
        let mut images = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            if row.len() != 30 || row[0] != 1 {
                continue;
            }
            let frame = usize::try_from(row[6]).ok()?;
            // Frames 495 de 24_004 (lignes 44 à 46) : 0 module, 0×0, aucune
            // primitive à peindre (même cas que 24_001 frame 5, intro.rs).
            let name = format!("{}_{:03}", 24 + 2 * (row[5] / 100), row[5] % 100);
            let empty = load_header(cache, &name).is_some_and(|h| {
                h.frames.get(frame).is_some_and(|f| {
                    f.fmodule_count == 0 && f.bounds.is_some_and(|b| b.w == 0 && b.h == 0)
                })
            });
            if empty {
                continue;
            }
            let sprite = Sprite::load(cache, row[5], &[frame])?;
            images.push((i, sprite, frame));
        }
        // 00584a98 : titre en 0x51d (1_003, research/76).
        let face = load_header(cache, "1_003")?;
        let heading = Labels {
            texture: load_font_texture(&cache.join("textures/1_003.png"), &face)?,
            advances: font_metrics(&face).0,
            header: face,
            texts: vec![lang.get("MessageBreedingMenu_Title")?.to_owned()],
        };
        Some(Self {
            rows,
            images,
            heading,
            count: (|| {
                let face = load_header(cache, "1_002")?;
                Some(Labels {
                    texture: load_font_texture(&cache.join("textures/1_002.png"), &face)?,
                    advances: font_metrics(&face).0,
                    header: face,
                    texts: vec![],
                })
            })(),
            // 0056df28 : archive /36, ressource 3, état 2 (incubation).
            egg: Sprite::load(cache, 603, &[1, 2, 3, 4])?,
            confirm: InstantDialog::load(cache, lang)?,
            place: lang.get("MessageBreedingMenu_Button_Place")?.to_owned(),
            description: lang.get("MessageBreedingMenu_Desc")?.to_owned(),
            babies,
            instant: lang.get("MessageBreedingMenu_Instant")?.to_owned(),
            unlock: lang.get("MessageBreedingMenu_Button_Unlock")?.to_owned(),
        })
    }

    // 005536bc : position de la fiche i (largeur logique w, hauteur 640,
    // DAT_019860d0 = 1,0). Masque d'ancrage word[26], échelle word[28].
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let r = &self.rows[i];
        let (x, y) = (f32::from(r[2]), f32::from(r[3]));
        // 005536bc : décalage partagé par les enfants du fond et de la barre.
        let (parent, anchor, scale) = if r[0] == 7 {
            (r[11], r[12], r[14])
        } else {
            (r[27], r[26], r[28])
        };
        let dx = if parent == self.rows[0][1] || parent == self.rows[17][1] {
            let base = if parent == self.rows[0][1] { 0 } else { 17 };
            let px = i32::from(self.rows[base][2]);
            (px * w / 960 - px) as f32
        } else if anchor & 1 != 0 || scale & 1 != 0 {
            x * w as f32 / 960. - x
        } else if anchor & 2 != 0 {
            w as f32 - 960.
        } else {
            0.
        };
        vec2(x + dx, y)
    }

    // 006f87e0 : 005450f0 lit les mots 2 et 3 de la fiche 5.
    pub(super) fn pointer(&self, w: i32) -> Vec2 {
        self.pos(5, w) + vec2(15., 0.)
    }

    // 0055e500 : ordre croissant. Premier nid juste après 00670858.
    pub(super) fn draw(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        w: i32,
    ) {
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

        let slots = hud.nursery.borrow();
        let available = hud.tutorial_over() && hud.available_family();
        let mut images = self.images.iter().peekable();
        for (i, r) in self.rows.iter().enumerate() {
            if let Some((_, sprite, frame)) = images.next_if(|(index, _, _)| *index == i) {
                if (11..=13).contains(&i) && slots.slots()[i - 11].flag == 0 {
                    continue;
                }
                if (47..=49).contains(&i) && (!available || !slots.slots()[i - 47].is_free()) {
                    continue;
                }
                if (6..=7).contains(&i) && slots.slots()[i - 5].flag == 0 {
                    if let Some((_, image, frame)) = self.images.iter().find(|(j, _, _)| *j == 5) {
                        image.draw(*frame, self.pos(i, w) * unit, unit);
                    }
                    continue;
                }
                // 0066f1c8 : masque 11 pour le premier nid déverrouillé
                // et 47..49 hors de la branche des nids libres.
                if !matches!(i, 14..=16 | 19 | 20) {
                    // 006e1844, profil standard (research/78).
                    let scale = if matches!(r[5], 303 | 202) { 1.33 } else { 1. };
                    // 0054313c, 004c135c : même étirement que le fond P55.
                    // La hauteur logique vaut déjà 640 (bit 1).
                    let stretch = if r[28] & 1 != 0 { w as f32 / 960. } else { 1. };
                    sprite.draw(
                        *frame,
                        self.pos(i, w) * unit,
                        unit * scale * vec2(stretch, 1.),
                    );
                }
                continue;
            }
            if r[0] != 7 {
                continue;
            }
            let pos = self.pos(i, w);
            let center = pos + vec2((r[5] >> 1) as f32, (r[6] >> 1) as f32);
            // 005846dc/00584574 : soldes du joueur, comme P0.
            if let 23 | 24 = i {
                if let (Some(face), Some(family)) = (&hud.bar_balance_font, hud.family.get()) {
                    let wallet = hud.wallet(family);
                    if let (Some(f), Some(value)) = (
                        face.font(),
                        coin_price::amount(&hud.quest_lang, wallet[i - 23]),
                    ) {
                        text_layer(
                            screen,
                            view,
                            &face.texture,
                            &f,
                            &value,
                            center + vec2(0., baseline(&face.header, 1.)),
                            1.,
                        );
                    }
                }
                continue;
            }
            // 00584b90 et 005845dc, compteurs de 0067032c.
            if hud.tutorial_over() && matches!(i, 26 | 27) {
                let (key, value) = if i == 26 {
                    ("MessageBreedingMenu_Info1", hud.members.get() == 4)
                } else {
                    ("MessageBreedingMenu_Info2", available)
                };
                if let Some(text) = hud.quest_lang.get(key) {
                    let scale = (r[5] as f32 / font.line_width(text)).min(1.);
                    let mut item = loading_text(
                        &font,
                        text,
                        (center
                            + vec2(
                                0.,
                                baseline(&screen.font_header, scale) - hud.line_height * 0.5,
                            ))
                        .to_array(),
                    );
                    item.scale = [scale; 2];
                    screen.paint(&compose(view, &[item]), LABEL_TINT, &screen.font_atlas);
                }
                if let Some(face) = &self.count {
                    if let Some(f) = face.font_with_map(screen.mapping.as_deref()) {
                        menu::paint_blue(
                            screen,
                            view,
                            face,
                            &f,
                            &u8::from(value).to_string(),
                            center + vec2(0., baseline(&face.header, 1.) + hud.line_height * 0.5),
                            1.,
                        )
                    }
                }
                continue;
            }
            if available && (28..=30).contains(&i) {
                let key = match i {
                    28 => "MarketHatch_OneMoreBaby",
                    29 => "MarketHatch_OpenNestFill",
                    _ => continue,
                };
                if let Some(text) = hud.quest_lang.get(key) {
                    let scale = (r[5] as f32 / font.line_width(text)).min(1.);
                    text_layer(
                        screen,
                        view,
                        &screen.font_atlas,
                        &font,
                        text,
                        center + vec2(0., baseline(&screen.font_header, scale)),
                        scale,
                    )
                }
                continue;
            }
            // 00584c54 : les deux messages d’état sont inactifs en guide.
            if i == 30 {
                if let Some(desc) = wrap(&self.description, f32::from(r[5]), &font) {
                    let n = desc.lines().count() as f32;
                    let scale = (f32::from(r[6]) / (n * hud.line_height)).min(1.);
                    let origin = center
                        + vec2(
                            0.,
                            baseline(&screen.font_header, scale)
                                - (n - 1.) * hud.line_height * scale / 2.,
                        );
                    let mut item = loading_text(&font, &desc, origin.to_array());
                    item.scale = [scale; 2];
                    screen.paint(&compose(view, &[item]), ICON_TINT, &screen.font_atlas);
                }
                continue;
            }
            if i == 25 {
                if let Some(face) = self.heading.font() {
                    text_layer(
                        screen,
                        view,
                        &self.heading.texture,
                        &face,
                        &self.heading.texts[0],
                        center + vec2(0., baseline(&self.heading.header, 1.)),
                        1.,
                    );
                }
                continue;
            }
            // 00561fbc, premier nid : les deux durées ont la même origine.
            if (31..=33).contains(&i) {
                let slot = &slots.slots()[i - 31];
                if slot.species.is_empty() || slot.state == NEST_EXPIRED {
                    continue;
                }
                let ready = slot.state == NEST_READY;
                let ms = nest_remaining(slot, slots.now_ms());
                let lang = &hud.quest_lang;
                let key = if ready {
                    "MessageBreedingMenu_TimeTilSick"
                } else {
                    "MessageBreedingMenu_UntilRdy"
                };
                let (Some(template), Some(clock)) = (
                    lang.get(key),
                    format_timer(
                        ms,
                        lang.get("GameTimeShortSecond"),
                        lang.get("GameTimeShortSeconds"),
                    ),
                ) else {
                    continue;
                };
                let Some(face) = hud.labels.font_with_map(screen.mapping.as_deref()) else {
                    continue;
                };
                let Some((height, _)) = metrics(&hud.labels.header) else {
                    continue;
                };
                let timer = template.replace("%s", &clock);
                let lines = timer.lines().count() as f32;
                let scale = timer
                    .lines()
                    .map(|line| f32::from(r[5]) / face.line_width(line))
                    .fold(1_f32, f32::min)
                    .min(f32::from(r[6]) / (height * lines));
                for (line, text) in timer.lines().enumerate() {
                    let y = (line as f32 - (lines - 1.) / 2.) * height * scale;
                    let origin = center + vec2(0., y + baseline(&hud.labels.header, scale));
                    let mut item = loading_text(&face, text, origin.to_array());
                    item.scale = [scale; 2];
                    screen.paint(&compose(view, &[item]), LABEL_TINT, &hud.labels.texture);
                }
                continue;
            }
            // 0066f1c8, 0056e07c, 0056dfc0 et 0056df28 (research/220).
            // Le guide vient de réserver le premier nid. Le zéro écrit par
            // Nursery::adopt ne distingue pas un œuf d'un nid verrouillé.
            let text = match i {
                34..=36 => {
                    let slot = &slots.slots()[i - 34];
                    let Some((label, _)) = self.babies.get(&slot.species) else {
                        continue;
                    };
                    label
                }
                37..=39 if slots.slots()[i - 37].is_free() => {
                    let Some(text) = hud.quest_lang.get("MessageBreedingMenu_Button_Breed") else {
                        continue;
                    };
                    text
                }
                37..=39 if slots.slots()[i - 37].state == NEST_EXPIRED => {
                    let Some(text) = hud.quest_lang.get("MessageBreedingMenu_Button_Heal") else {
                        continue;
                    };
                    text
                }
                37..=39 if slots.slots()[i - 37].state == NEST_READY => &self.place,
                37..=39 if slots.slots()[i - 37].flag != 0 => &self.unlock,
                37..=39 => &self.instant,
                // 0056df28 dessine aussi la frame 1 pour un nid sans œuf.
                40..=42 => {
                    let slot = &slots.slots()[i - 40];
                    let frame = match slot.state {
                        NEST_READY => 3,
                        NEST_EXPIRED => 4,
                        _ if !slot.species.is_empty() => 2,
                        _ => 1,
                    };
                    if let Some(rect) = self.egg.header.frames[frame].bounds {
                        let scale = (f32::from(r[5]) / f32::from(rect.w))
                            .min(f32::from(r[6]) / f32::from(rect.h))
                            .min(1.);
                        let shift = vec2(
                            axis_shift(rect.x.into(), rect.w.into()),
                            axis_shift(rect.y.into(), rect.h.into()),
                        );
                        self.egg
                            .draw(frame, (center + shift * scale) * unit, unit * scale);
                    }
                    continue;
                }
                _ => continue,
            };
            let scale = (f32::from(r[5]) / font.line_width(text)).min(1.);
            let origin = center + vec2(0., baseline(&screen.font_header, scale));
            if i < 37 {
                let mut item = loading_text(&font, text, origin.to_array());
                item.scale = [scale; 2];
                screen.paint(&compose(view, &[item]), LABEL_TINT, &screen.font_atlas);
            } else {
                text_layer(screen, view, &screen.font_atlas, &font, text, origin, scale);
            }
        }
        if hud.nest_dialog.is_some() {
            self.confirm.draw(hud, screen, view, unit, w);
        }
    }

    #[cfg(test)]
    pub(super) fn dialog_button(&self, index: usize, w: i32) -> Vec2 {
        self.confirm.pos(index, w)
    }

    pub(super) fn cancel_hit(&self, p: Vec2, w: i32) -> bool {
        self.confirm.button_hit(6, p, w)
    }

    pub(super) fn confirmation_hit(&self, p: Vec2, w: i32) -> bool {
        self.confirm.hit(p, w)
    }

    pub(super) fn draw_confirmation(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        w: i32,
    ) -> Vec2 {
        self.confirm.draw(hud, screen, view, unit, w)
    }

    /// Fiche cliquable sous le point (colonne 9 de la table = 1) : ligne.
    pub(super) fn fiche_at(&self, p: Vec2, w: i32) -> Option<i32> {
        for (i, sprite, frame) in &self.images {
            if self.rows[*i][9] != 1 {
                continue;
            }
            let f = sprite.header.frames.get(*frame)?;
            let Some(bounds) = f.bounds else {
                continue;
            };
            let rect = (f.rect_count != 0)
                .then(|| {
                    let start: usize = sprite.header.frames[..*frame]
                        .iter()
                        .map(|f| usize::from(f.rect_count))
                        .sum();
                    sprite.header.rects.get(start).copied()
                })
                .flatten();
            if fiche_hit(self.pos(*i, w), bounds, rect.or(Some(bounds)), p) {
                return Some(*i as i32);
            }
        }
        None
    }
}

// 00671f6c → 006f36cc → 006f4ae8, sorte 1. Seulement le premier
// nid de Breeding1, branche payante demandée dans le profil market.
struct InstantDialog {
    rows: Vec<Vec<i16>>,
    background: Sprite,
    buttons: Sprite,
    acorn: Sprite,
    notice: Option<(Sprite, Sprite, Sprite)>,
    message: String,
    cancel: String,
    yes: String,
}

impl InstantDialog {
    fn load(cache: &Path, lang: &LoadedLang) -> Option<Self> {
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
            &[
                rows[6][6] as usize,
                rows[7][6] as usize,
                rows[6][20] as usize,
                rows[7][20] as usize,
            ],
        )?;
        let acorn = Sprite::load(cache, 0, &[22, 29, 50])?;
        Some(Self {
            notice: (|| {
                Some((
                    Sprite::load(cache, rows[18][5], &[0])?,
                    Sprite::load(cache, rows[19][5], &[rows[19][6] as usize])?,
                    Sprite::load(cache, rows[20][5], &[rows[20][6] as usize])?,
                ))
            })(),
            rows,
            background,
            buttons,
            acorn,
            message: lang.get("MessageBreedingMenu_AskInstant")?.to_owned(),
            cancel: lang.get("MainWait_Button")?.to_owned(),
            yes: lang.get("MessageCashConfirmYes")?.to_owned(),
        })
    }

    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let r = &self.rows[i];
        let x = i32::from(self.rows[3][2]);
        vec2(f32::from(r[2]) + (x * w / 960 - x) as f32, f32::from(r[3]))
    }

    fn hit(&self, p: Vec2, w: i32) -> bool {
        // 006fad68, écran 3 fiche 7 uniquement.
        self.button_hit(7, p, w)
    }
    fn button_hit(&self, i: usize, p: Vec2, w: i32) -> bool {
        let frame = self.rows[i][6] as usize;
        let header = &self.buttons.header;
        let f = &header.frames[frame];
        let rect = (f.rect_count > 0)
            .then(|| {
                let start = header.frames[..frame]
                    .iter()
                    .map(|f| usize::from(f.rect_count))
                    .sum::<usize>();
                header.rects.get(start).copied()
            })
            .flatten();
        f.bounds
            .is_some_and(|b| fiche_hit(self.pos(i, w), b, rect.or(Some(b)), p))
    }

    fn draw(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        w: i32,
    ) -> Vec2 {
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
            self.pos(i, w) + vec2((self.rows[i][5] >> 1) as f32, (self.rows[i][6] >> 1) as f32)
        };
        use free_nursery::{Dialog, Refusal};
        let notice = !matches!(
            hud.nest_dialog,
            None | Some(
                Dialog::Instant | Dialog::Unlock(..) | Dialog::Purchase(Refusal::Hearts(_))
            )
        );
        let zone = if notice { 21 } else { 4 };
        if !notice {
            self.background
                .draw(self.rows[3][6] as usize, self.pos(3, w) * unit, unit * 1.33);
            for i in [6, 7] {
                let held = is_mouse_button_down(MouseButton::Left)
                    && self.button_hit(i, Vec2::from(mouse_position()) / unit, w);
                self.buttons.draw(
                    self.rows[i][if held { 20 } else { 6 }] as usize,
                    self.pos(i, w) * unit,
                    unit,
                );
            }
            let cancel = if matches!(
                hud.nest_dialog,
                Some(Dialog::Unlock(..) | Dialog::Purchase(Refusal::Hearts(_)))
            ) {
                let Some(label) = hud.quest_lang.get("MessageCashConfirmCancel") else {
                    return self.pos(6, w);
                };
                label
            } else {
                self.cancel.as_str()
            };
            for (i, text) in [(8, cancel), (9, self.yes.as_str())] {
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
        }
        let message = match hud.nest_dialog {
            Some(Dialog::Purchase(reason)) => reason.message(&hud.quest_lang),
            Some(Dialog::Missing(n)) => hud
                .quest_lang
                .get("MessageIAP_Popup_ConnectionFailedCash")
                .map(|s| s.replace("%s", &n.to_string())),
            Some(Dialog::NoFamily) => hud
                .quest_lang
                .get("MessageBreedingMenu_NoFamilies")
                .map(str::to_owned),
            Some(Dialog::AlreadyBreeding) => hud
                .quest_lang
                .get("MessageAnimalAlreadyBreeding")
                .map(str::to_owned),
            Some(Dialog::Full) => hud
                .quest_lang
                .get("MessageBreedingMenu_Full")
                .map(str::to_owned),
            Some(Dialog::Unlock(_, price)) => hud
                .quest_lang
                .get("MessageBreedingMenu_Unlock2")
                .map(|s| s.replace("%d", &price.to_string())),
            _ => hud
                .instant_price()
                .map(|price| self.message.replace("%d", &price.to_string())),
        };
        let Some(message) = message else {
            return self.pos(7, w);
        };
        let origin = if notice {
            let Some(pos) = quest::origin(&self.rows, zone, w) else {
                return self.pos(7, w);
            };
            pos + vec2(
                (self.rows[zone][5] >> 1) as f32,
                (self.rows[zone][6] >> 1) as f32,
            )
        } else {
            center(zone)
        };
        let icon = match hud.purchase_dialog() {
            Some(Refusal::Coins(_)) => 22,
            Some(Refusal::Hearts(_)) => 50,
            _ => 29,
        };
        let marker = format!(r"\[{icon}]");
        let advance = self.acorn.header.frames[icon]
            .bounds
            .map_or(0., |b| f32::from(b.w));
        let measure = |line: &str| {
            line.split(&marker)
                .enumerate()
                .map(|(i, part)| font.line_width(part) + if i == 0 { 0. } else { advance })
                .sum::<f32>()
        };
        let width_limit = f32::from(self.rows[zone][5]);
        let mut lines = Vec::new();
        for paragraph in message.lines() {
            let mut line = String::new();
            for word in paragraph.split(' ') {
                if !line.is_empty() {
                    if measure(&line) + font.line_width(" ") + measure(word) > width_limit {
                        lines.push(std::mem::take(&mut line));
                    } else {
                        line.push(' ');
                    }
                }
                line.push_str(word);
            }
            lines.push(line);
        }
        let line_count = lines.len() as f32;
        if notice {
            // 00576174 → 00619f8c, bloc court sans titre (research/258).
            let Some((speaker, tail, arrow)) = &self.notice else {
                return origin;
            };
            let at = |i| quest::origin(&self.rows, i, w);
            let (Some(anchor), Some(a), Some(b), Some(c)) = (at(17), at(18), at(19), at(20)) else {
                return origin;
            };
            speaker.draw(0, a * unit, unit);
            tail.draw(self.rows[19][6] as usize, b * unit, unit);
            let height = |i: usize| {
                self.background.header.frames[i]
                    .bounds
                    .map(|r| (r.h as f32 * HD) as i32)
            };
            let (Some(top), Some(mid), Some(bottom)) = (height(58), height(59), height(60)) else {
                return origin;
            };
            let extra = ((line_count * hud.line_height) as i32 + 2 * MARGIN - top - bottom).max(0);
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
            if let Some(timeline) = arrow.header.anims.first().and_then(|&anim| {
                Timeline::new(
                    anim,
                    &arrow.header.aframes,
                    arrow.header.frames.len(),
                    DEFAULT_TICK_MS,
                )
            }) {
                let pose = timeline.sample(
                    hud.nursery
                        .borrow()
                        .now_ms()
                        .saturating_sub(hud.step_started.get()),
                    0,
                );
                let (pos, flags) = pose.placement([c.x, point.y + 46.], [1.; 2], 1., 0);
                if let Some(frame) = pose.frame {
                    arrow.draw_flags(frame, Vec2::from_array(pos) * unit, unit, flags)
                }
            }
        }
        let height_scale = if notice {
            1.
        } else {
            (f32::from(self.rows[zone][6]) / (line_count * hud.line_height)).min(1.)
        };
        for (i, line) in lines.iter().enumerate() {
            let width = measure(line);
            let scale = (width_limit / width).min(height_scale);
            let mut at = origin
                + vec2(
                    -width * scale / 2.,
                    (i as f32 - (line_count - 1.) / 2.) * hud.line_height * height_scale
                        + baseline(&screen.font_header, scale),
                );
            for (part, text) in line.split(&marker).enumerate() {
                if part != 0 {
                    self.acorn.draw(icon, at * unit, unit * scale);
                    at.x += advance * scale;
                }
                let mut item = Item::new(Content::Text(&font, text, Align::Left), at.to_array());
                item.scale = [scale; 2];
                screen.paint(&compose(view, &[item]), ICON_TINT, &screen.font_atlas);
                at.x += font.line_width(text) * scale;
            }
        }
        self.pos(7, w) + vec2(40., 0.)
    }
}

pub(super) struct Panel {
    held: std::cell::Cell<Option<usize>>,
    other: Option<Vec<Vec<i16>>>,
    /// Police `0x51a` (`1_000`, `0056ee60`) de la fiche 11 de P7 : la ligne
    /// de bonus d'une décoration, distincte de `hud.labels` (`0x51f`).
    bonus_face: Option<Labels>,
    pub(super) captions: [String; 2],
    rows: Vec<Vec<i16>>,
    background: Sprite,
    controls: Sprite,
    pub(super) price: Option<CoinPrice>,
    pub(super) title: String,
    pub(super) buy: String,
    pub(super) complete: String,
    /// 00573104 (ELF 0x473104, branche 0x489bd4) : les trois autres libellés de
    /// la fiche 12 quand l'espèce a un œuf au nid — prêt (00670618),
    /// incubation (006704f8), expiré (00670738).
    baby_ready: String,
    breed_in_progress: String,
    baby_recover: String,
    change: String,
    /// Nom de modèle (`21_001`) : clé de recherche de l'œuf dans les nids
    /// (`006704f8`, `00670618`, `00670738`).
    species: String,
    selection_state: std::cell::Cell<u16>,
    picture: Sprite,
    picture_frame: usize,
    picture_rect: Rect,
    guide_picture: (usize, Rect),
    icons: Sprite,
    yield_advance: f32,
    yield_text: Option<String>,
    /// Rendement de base (`ints[4]` du modèle, `FUN_00572dbc`) : sert à
    /// recalculer le texte quand le bonus de décoration (`objet+0x27c`,
    /// `FUN_00499c54`) de l'habitat placé est non nul.
    yield_base: i64,
    /// Séparateurs de milliers résolus (`00730534`), pour reformater le
    /// rendement décoré sans le `.LANG` au dessin.
    separators: Option<(String, String)>,
    timer_icon: Option<usize>,
    timer_advance: Option<f32>,
    timer_duration_ms: i64,
    ready: Option<String>,
    second_singular: Option<String>,
    second_plural: Option<String>,
}

// P6/10 (00581ce8) et P7/7 (0057aa08), police 0x520.
fn panel_title(
    screen: &LoadingScreen,
    view: Viewport,
    font: &Font<'_>,
    title: &str,
    r: &[i16],
    pos: Vec2,
) {
    let scale = (f32::from(r[5]) / font.line_width(title)).min(1.);
    let center = pos
        + vec2(
            (r[5] >> 1) as f32,
            (r[6] >> 1) as f32 + baseline(&screen.font_header, scale),
        );
    text_layer(screen, view, &screen.font_atlas, font, title, center, scale);
}

fn production_center(row: &[i16], pos: Vec2, hud: &Habitat) -> Vec2 {
    pos + vec2(
        f32::from(row[5] >> 1),
        f32::from(row[6] >> 1) + baseline(&hud.labels.header, 1.),
    )
}

/// Panneau P6 d'une attraction de mini-jeu : titre du modèle, bouton vert
/// `MessageContextButtonMinigameKungFuScrat`, `Move`/`Put Away`, rendement
/// en jetons (`\[119]+N`) et temps de production restant.
/// Les fiches 6, 8 et 9 (vignette/patte d'habitat) ne sont pas dessinées.
pub(super) struct MinigamePanel {
    rows: Vec<Vec<i16>>,
    background: Sprite,
    controls: Sprite,
    icons: Sprite,
    icon_advance: (f32, f32),
    label: String,
    pub(super) captions: [String; 2],
    held: std::cell::Cell<Option<usize>>,
    ready: Option<String>,
    second_singular: Option<String>,
    second_plural: Option<String>,
}

impl MinigamePanel {
    pub(super) fn load(cache: &Path, lang: &LoadedLang) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_006.bin")).ok()?)?;
        let base = rows.get(1)?;
        if base.len() != 30 || base[1] != 96 || base[5] != 202 || base[6] != 71 {
            return None;
        }
        let mut frames = Vec::new();
        for i in [0, 3, 4, 7] {
            let row = rows.get(i)?;
            if row.len() != 30 || row[27] != base[1] || row[7] != -1 || row[5] != 200 {
                return None;
            }
            frames.push(row[6] as usize);
            frames.push(row[20] as usize);
        }
        let background = Sprite::load(cache, base[5], &[base[6] as usize])?;
        let controls = Sprite::load(cache, rows[3][5], &frames)?;
        let icons = Sprite::load(cache, 0, &[TOKEN_ICON, TIMER_ICON])?;
        let icon_advance = (
            frame_advance(&icons, TOKEN_ICON)?,
            frame_advance(&icons, TIMER_ICON)?,
        );
        Some(Self {
            rows,
            background,
            controls,
            icons,
            icon_advance,
            label: lang
                .get("MessageContextButtonMinigameKungFuScrat")?
                .to_owned(),
            captions: [
                lang.get("MessageContextButtonMove")?.to_owned(),
                lang.get("MessageContextButtonPutAway")?.to_owned(),
            ],
            held: Default::default(),
            ready: lang.get("MessageReady").map(str::to_owned),
            second_singular: lang.get("GameTimeShortSecond").map(str::to_owned),
            second_plural: lang.get("GameTimeShortSeconds").map(str::to_owned),
        })
    }

    fn pos(&self, i: usize, w: i32) -> Vec2 {
        edit_pos(&self.rows, i, w)
    }

    fn button_hit(&self, i: usize, p: Vec2, w: i32) -> Option<bool> {
        let frame = self.rows[i][6] as usize;
        let h = &self.controls.header;
        let f = h.frames.get(frame)?;
        let rect = if f.rect_count == 0 {
            None
        } else {
            let start = h.frames[..frame]
                .iter()
                .map(|f| usize::from(f.rect_count))
                .sum::<usize>();
            Some(*h.rects.get(start)?)
        };
        Some(fiche_hit(edit_pos(&self.rows, i, w), f.bounds?, rect, p))
    }

    fn edit_hit(&self, i: usize, p: Vec2, w: i32) -> bool {
        if i == 0 {
            let frame = &self.controls.header.frames[self.rows[i][6] as usize];
            if frame
                .bounds
                .is_some_and(|b| fiche_hit(edit_pos(&self.rows, i, w), b, Some(b), p))
            {
                return true;
            }
        }
        self.button_hit(i, p, w) == Some(true)
    }

    fn pressed(&self, buttons: &[usize], unit: Vec2, w: i32) -> Option<usize> {
        let p = Vec2::from(mouse_position()) / unit;
        if is_mouse_button_pressed(MouseButton::Left) {
            self.held
                .set(buttons.iter().copied().find(|&i| self.edit_hit(i, p, w)));
        } else if !is_mouse_button_down(MouseButton::Left) {
            self.held.set(None);
        }
        self.held
            .get()
            .filter(|&i| buttons.contains(&i) && self.edit_hit(i, p, w))
    }

    pub(super) fn edit_action(&self, p: Vec2, w: i32) -> Option<ObjectAction> {
        MINIGAME_BUTTONS
            .iter()
            .find(|&&(i, _)| self.edit_hit(i, p, w))
            .map(|&(_, action)| action)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        unit: Vec2,
        w: i32,
        view: Viewport,
        remaining: i64,
        tokens: i64,
    ) {
        let pos = |i| self.pos(i, w);
        let pressed = if hud.purchase_dialog().is_some() {
            None
        } else {
            self.pressed(&[0, 3, 4, 7], unit, w)
        };
        let frame = |i: usize| self.rows[i][if pressed == Some(i) { 20 } else { 6 }] as usize;
        for i in FICHE_ORDER {
            if i == 1 {
                self.background.draw(frame(1), pos(1) * unit, unit * HD);
            } else {
                self.controls.draw(frame(i), pos(i) * unit, unit);
            }
        }
        // Icônes des boutons orange (fiches 6 et 8, sprite 4 = 24_004) :
        // igloo de « Enlever » et flèches de « Déplacer ». La fiche 9
        // (empreintes de l'habitat) n'appartient pas à cette attraction.
        for i in [6, 8] {
            hud.buttons.draw(frame(i), pos(i) * unit, unit);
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
        if let Some(title) = screen
            .projection
            .as_ref()
            .and_then(|s| s.selected_label())
            .and_then(|key| hud.quest_lang.get(key))
        {
            panel_title(screen, view, &font, title, &self.rows[10], pos(10));
        }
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
            &self.label,
            center,
            1.,
        );
        let Some(labels) = hud.labels.font_with_map(screen.mapping.as_deref()) else {
            return;
        };
        let timer_center = production_center(&self.rows[15], pos(15), hud);
        let yield_center = production_center(&self.rows[16], pos(16), hud);
        if remaining < 1 {
            if let Some(ready) = &self.ready {
                text_layer_tinted(
                    screen,
                    view,
                    &hud.labels.texture,
                    &labels,
                    ready,
                    timer_center,
                    1.,
                    LABEL_TINT,
                );
            }
        } else if let Some(time) = format_timer(
            remaining,
            self.second_singular.as_deref(),
            self.second_plural.as_deref(),
        ) {
            icon_text(
                screen,
                view,
                &self.icons,
                TIMER_ICON,
                self.icon_advance.1,
                &labels,
                &hud.labels.texture,
                &time,
                timer_center,
                LABEL_TINT,
            );
        }
        if let Some(value) = amount(&hud.quest_lang, tokens).map(|v| format!("+{v}")) {
            icon_text(
                screen,
                view,
                &self.icons,
                TOKEN_ICON,
                self.icon_advance.0,
                &labels,
                &hud.labels.texture,
                &value,
                yield_center,
                LABEL_TINT,
            );
        }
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
}

fn edit_pos(rows: &[Vec<i16>], i: usize, w: i32) -> Vec2 {
    let x = i32::from(rows[1][2]);
    vec2(
        f32::from(rows[i][2]) + (x * w / 960 - x) as f32,
        f32::from(rows[i][3]),
    )
}

impl Panel {
    pub(super) fn load(
        cache: &Path,
        lang: &LoadedLang,
        model: &reborn_formats::tables::ElementDef,
        price: CoinPrice,
    ) -> Option<Self> {
        Self::for_selection(cache, lang, model, Some(price))
    }

    pub(super) fn for_selection(
        cache: &Path,
        lang: &LoadedLang,
        model: &reborn_formats::tables::ElementDef,
        price: Option<CoinPrice>,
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
        for i in [10, 13, 14, 15, 16, 17, 18] {
            let row = rows.get(i)?;
            if row.len() != 16 || row[11] != base[1] || row[5] <= 0 || row[6] <= 0 {
                return None;
            }
        }
        let label = rows.get(12)?;
        if label.len() != 16 || label[11] != base[1] {
            return None;
        }
        let frames = [0, 3, 4, 7].map(|i| rows[i][6] as usize);
        let mut required = frames.to_vec();
        required.extend([0, 3, 4, 7].map(|i| rows[i][20] as usize));
        let background = Sprite::load(cache, base[5], &[base[6] as usize])?;
        let controls = Sprite::load(cache, rows[3][5], &required)?;
        controls.header.frames[frames[1]].bounds?;
        let picture = Sprite::animal(cache, model.v12c)?;
        let (picture_frame, picture_rect) =
            picture_frame_and_rect(&picture.header, model, FRESH_SELECTION_STATE)?;
        let guide_picture = picture_frame_and_rect(&picture.header, model, GUIDE6_SELECTION_STATE)?;
        let timer_icon = timer_icon_frame(lang);
        let mut icon_frames = vec![YIELD_TEMPLATE_ICON];
        if let Some(frame) = timer_icon {
            if frame != YIELD_TEMPLATE_ICON {
                icon_frames.push(frame);
            }
        }
        let icons = Sprite::load(cache, 0, &icon_frames)?;
        let yield_advance = frame_advance(&icons, YIELD_TEMPLATE_ICON)?;
        let timer_advance = timer_icon.and_then(|frame| frame_advance(&icons, frame));
        let yield_base = i64::from(model.ints[4]);
        let separators = number_separators(lang);
        let yield_value = reborn_core::breeding::habitat_yield(yield_base, 0);
        Some(Self {
            other: std::fs::read(cache.join("blobs/19_007.bin"))
                .ok()
                .and_then(|b| records(&b))
                .filter(|p7| {
                    // Les commandes et icônes de P7 utilisent les frames déjà
                    // validées de P6. Le fond diffère (005e0850 cas 7).
                    [(0, 0), (2, 4), (4, 6), (5, 7), (6, 8)]
                        .iter()
                        .all(|&(i, j)| {
                            p7.get(i).is_some_and(|r| {
                                r.len() == 30
                                    && r[5..8] == rows[j][5..8]
                                    && (r[5] != 200 || r[20] == rows[j][20])
                            })
                        })
                        && p7.get(1).is_some_and(|r| {
                            r.len() == 30
                                && r[5] == base[5]
                                && r[6] == 0x49
                                && background
                                    .header
                                    .frames
                                    .get(r[6] as usize)
                                    .is_some_and(|f| f.bounds.is_some())
                        })
                        && [7, 9, 10, 12, 13]
                            .iter()
                            .all(|&i| p7.get(i).is_some_and(|r| r.len() == 16))
                }),
            price,
            title: species_label(lang, &model.loc_key)?,
            captions: [
                lang.get("MessageContextButtonMove")?.to_owned(),
                lang.get("MessageContextButtonPutAway")?.to_owned(),
            ],
            rows,
            bonus_face: load_labels(cache, DECO_BONUS_FONT),
            background,
            controls,
            buy: lang.get("MessageContextButtonBuy")?.to_owned(),
            complete: lang.get("MessageContextButtonComplete")?.to_owned(),
            baby_ready: lang.get("MessageContextButtonBabyReady")?.to_owned(),
            breed_in_progress: lang.get("MessageContextButtonBabyBreedInProg")?.to_owned(),
            baby_recover: lang.get("MessageContextButtonBabyRecover")?.to_owned(),
            change: lang.get("MessageContextButtonChangeHabitat")?.to_owned(),
            species: model.name.clone(),
            // Le libellé de l'état 2/3 (fiches 8/9) n'est pas le nom brut du
            // modèle (`ani_sloth`) : `21_001` porte pour chaque élément une clé
            // localisée `loc_key` (tables.rs, ligne 300) ; le binaire l'affiche
            // via `getLangString`. La planche `21_001` donne `ElementName_Ani_Sloth`
            // pour le modèle `ani_sloth` (lang/22.pak_000.bin, research/225).
            held: Default::default(),
            selection_state: std::cell::Cell::new(FRESH_SELECTION_STATE),
            picture,
            picture_frame,
            picture_rect,
            guide_picture,
            icons,
            yield_advance,
            yield_text: amount(lang, yield_value).map(|value| format!("+{value}")),
            yield_base,
            separators,
            timer_icon,
            timer_advance,
            timer_duration_ms: i64::from(model.ints[0]),
            ready: lang.get("MessageReady").map(str::to_owned),
            second_singular: lang.get("GameTimeShortSecond").map(str::to_owned),
            second_plural: lang.get("GameTimeShortSeconds").map(str::to_owned),
        })
    }
    pub(super) fn icons(&self) -> [usize; 3] {
        [self.rows[6][6] as usize, self.rows[8][6] as usize, 93]
    }
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        edit_pos(&self.rows, i, w)
    }
    pub(super) fn hit(&self, p: Vec2, w: i32) -> bool {
        self.fiche_at(p, w).is_some()
    }
    /// Fiche bouton sous le point pendant le guidage : 3 (achat) ou 0 (croix).
    pub(super) fn fiche_at(&self, p: Vec2, w: i32) -> Option<i32> {
        BUTTON_FICHES
            .into_iter()
            .find(|&i| self.button_hit(&self.rows, i, p, w) == Some(true))
            .map(|i| i as i32)
    }

    fn button_hit(&self, rows: &[Vec<i16>], i: usize, p: Vec2, w: i32) -> Option<bool> {
        let frame = rows[i][6] as usize;
        let h = &self.controls.header;
        let f = h.frames.get(frame)?;
        let rect = if f.rect_count == 0 {
            None
        } else {
            let start = h.frames[..frame]
                .iter()
                .map(|f| usize::from(f.rect_count))
                .sum::<usize>();
            Some(*h.rects.get(start)?)
        };
        Some(fiche_hit(edit_pos(rows, i, w), f.bounds?, rect, p))
    }

    // La croix visible de P6/P7 est centrée sur la fiche (research/117).
    fn edit_hit(&self, rows: &[Vec<i16>], i: usize, p: Vec2, w: i32) -> bool {
        if i == 0 {
            let frame = &self.controls.header.frames[rows[i][6] as usize];
            if frame
                .bounds
                .is_some_and(|b| fiche_hit(edit_pos(rows, i, w), b, Some(b), p))
            {
                return true;
            }
        }
        self.button_hit(rows, i, p, w) == Some(true)
    }

    fn pressed(&self, rows: &[Vec<i16>], buttons: &[usize], unit: Vec2, w: i32) -> Option<usize> {
        let p = Vec2::from(mouse_position()) / unit;
        if is_mouse_button_pressed(MouseButton::Left) {
            self.held.set(
                buttons
                    .iter()
                    .copied()
                    .find(|&i| self.edit_hit(rows, i, p, w)),
            );
        } else if !is_mouse_button_down(MouseButton::Left) {
            self.held.set(None);
        }
        self.held
            .get()
            .filter(|&i| buttons.contains(&i) && self.edit_hit(rows, i, p, w))
    }

    pub(super) fn other_available(&self) -> bool {
        self.other.is_some()
    }

    // 005e0850 : 004ddc94 est lié à P6/7 et P7/5, 004de6e0 à P6/4 et P7/2.
    pub(super) fn edit_action(&self, habitat: bool, p: Vec2, w: i32) -> Option<ObjectAction> {
        let (rows, buttons) = if habitat {
            (&self.rows, &P6_BUTTONS[..])
        } else {
            (self.other.as_ref()?, &P7_BUTTONS[..])
        };
        buttons
            .iter()
            .find(|&&(i, _)| self.edit_hit(rows, i, p, w))
            .map(|&(_, action)| action)
    }

    // P6 et P7 réutilisent 0061a748 et le gabarit 016607c6 (recherches 98, 261).
    fn draw_production(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        view: Viewport,
        labels: &Font<'_>,
        [timer_center, yield_center]: [Vec2; 2],
        (remaining, value): (i64, Option<String>),
    ) {
        if remaining < 1 {
            if let Some(ready) = &self.ready {
                text_layer_tinted(
                    screen,
                    view,
                    &hud.labels.texture,
                    labels,
                    ready,
                    timer_center,
                    1.,
                    LABEL_TINT,
                );
            }
        } else if let (Some(frame), Some(advance)) = (self.timer_icon, self.timer_advance) {
            if let Some(time) = format_timer(
                remaining,
                self.second_singular.as_deref(),
                self.second_plural.as_deref(),
            ) {
                icon_text(
                    screen,
                    view,
                    &self.icons,
                    frame,
                    advance,
                    labels,
                    &hud.labels.texture,
                    &time,
                    timer_center,
                    LABEL_TINT,
                );
            }
        }
        if let Some(value) = value {
            icon_text(
                screen,
                view,
                &self.icons,
                YIELD_TEMPLATE_ICON,
                self.yield_advance,
                labels,
                &hud.labels.texture,
                &value,
                yield_center,
                LABEL_TINT,
            );
        }
    }

    pub(super) fn draw_other(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        unit: Vec2,
        w: i32,
        view: Viewport,
    ) {
        let Some(rows) = &self.other else { return };
        let pos = |i| edit_pos(rows, i, w);
        let pressed = self.pressed(rows, &[0, 2, 5], unit, w);
        let frame = |i: usize| rows[i][if pressed == Some(i) { 20 } else { 6 }] as usize;
        self.controls.draw(frame(0), pos(0) * unit, unit);
        self.background.draw(frame(1), pos(1) * unit, unit * HD);
        for i in [2, 5] {
            self.controls.draw(frame(i), pos(i) * unit, unit);
        }
        for i in [4, 6] {
            hud.buttons.draw(frame(i), pos(i) * unit, unit);
        }
        if let Some(title) = screen
            .projection
            .as_ref()
            .and_then(|s| s.selected_label())
            .and_then(|key| hud.quest_lang.get(key))
        {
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
            panel_title(screen, view, &font, title, &rows[7], pos(7));
        }
        if let Some(labels) = hud.labels.font_with_map(screen.mapping.as_deref()) {
            if let Some((remaining, coins)) = screen
                .projection
                .as_ref()
                .and_then(|scene| scene.attraction_production(p6_clock::now_ms()))
            {
                let centers = [10, 9].map(|i| production_center(&rows[i], pos(i), hud));
                let value = amount(&hud.quest_lang, coins).map(|v| format!("+{v}"));
                self.draw_production(hud, screen, view, &labels, centers, (remaining, value));
            }
            for (i, text) in [12, 13].into_iter().zip(&self.captions) {
                let row = &rows[i];
                let center = pos(i)
                    + vec2(
                        (row[5] >> 1) as f32,
                        (row[6] >> 1) as f32 + baseline(&hud.labels.header, 1.),
                    );
                text_layer(screen, view, &hud.labels.texture, &labels, text, center, 1.);
            }
        }
        // 0056ee60 (ELF 0x46ee60, fiche 11 de P7) : bonus d'une décoration
        // (type 2), peint par 00542f48 en police 0x51a (`1_000`) et palette 1
        // (LABEL_TINT), alignement 3, opacité 255 — research/275.
        if let (Some(face), Some(text)) = (
            &self.bonus_face,
            screen
                .projection
                .as_ref()
                .and_then(|scene| scene.selected_element())
                .and_then(|element| decoration_bonus(&hud.quest_lang, element)),
        ) {
            if let Some(font) = face.font_with_map(screen.mapping.as_deref()) {
                let row = &rows[DECO_BONUS_ROW];
                let center = pos(DECO_BONUS_ROW)
                    + vec2(
                        (row[5] >> 1) as f32,
                        (row[6] >> 1) as f32 + baseline(&face.header, 1.),
                    );
                text_layer_tinted(
                    screen,
                    view,
                    &face.texture,
                    &font,
                    &text,
                    center,
                    1.,
                    DECO_BONUS_TINT,
                );
            }
        }
    }

    pub(super) fn set_selection_state(&self, state: u16) {
        self.selection_state.set(state);
    }
    fn label(&self, nest: Option<u32>) -> &str {
        if self.selection_state.get() == 4 {
            return &self.change;
        }
        action_label(
            self.selection_state.get(),
            nest,
            &ButtonLabels {
                buy: &self.buy,
                ready: &self.baby_ready,
                breeding: &self.breed_in_progress,
                recover: &self.baby_recover,
                complete: &self.complete,
            },
        )
    }
    /// Fiche 16 : `FUN_00572dbc` avec le bonus de décoration cumulé de
    /// l'habitat placé (`objet+0x27c`, `FUN_00499c54`). Bonus nul : texte
    /// calculé au chargement, à l'identique.
    fn yield_text_with(&self, bonus_pct: i64) -> Option<String> {
        if bonus_pct == 0 {
            return self.yield_text.clone();
        }
        let value = reborn_core::breeding::habitat_yield(self.yield_base, bonus_pct);
        let formatted = amount_with(self.separators.as_ref()?, value)?;
        Some(format!("+{formatted}"))
    }
    fn picture_bounds(&self) -> (usize, Rect) {
        match self.selection_state.get() {
            2 | 3 => self.guide_picture,
            _ => (self.picture_frame, self.picture_rect),
        }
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
        let pressed = if hud.purchase_dialog().is_some() {
            None
        } else {
            self.pressed(&self.rows, &[0, 3, 4, 7], unit, w)
        };
        let frame = |i: usize| {
            if i == 3 && self.selection_state.get() == 4 {
                if pressed == Some(i) {
                    52
                } else {
                    48
                }
            } else {
                self.rows[i][if pressed == Some(i) { 20 } else { 6 }] as usize
            }
        };
        for i in FICHE_ORDER {
            if i == 1 {
                // Le fond est à l'échelle du groupe /28 (006e1844, indice 2).
                self.background.draw(frame(1), pos(1) * unit, unit * HD);
            } else {
                self.controls.draw(frame(i), pos(i) * unit, unit);
            }
        }
        for i in [6, 8, 9] {
            hud.buttons.draw(
                if i == 9 {
                    paw_frame(self.selection_state.get())
                } else {
                    frame(i)
                },
                pos(i) * unit,
                unit,
            );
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
        panel_title(screen, view, &font, &self.title, &self.rows[10], pos(10));
        // 00573104 lit l'état du nid de l'espèce sélectionnée : 00670618 (prêt),
        // 006704f8 (incubation), 00670738 (expiré).
        let nest = hud.village_egg(&self.species);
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
            self.label(nest.map(|(_, state)| state)),
            center,
            1.,
        );
        // 005c824c–005c8280 puis 00581e10, fiche 13 : un œuf en incubation
        // remplace le prix par le temps restant du nid.
        let r = &self.rows[13];
        let price_center = pos(13) + vec2(f32::from(r[5] >> 1), f32::from(r[6] >> 1));
        if let Some((index, NEST_INCUBATION)) = nest {
            // 006704f8 vrai → 006717d8 rend la durée restante (état 2 seulement,
            // sinon -1) et 0072cb8c la formate avec les unités de 22.pak_000.
            let clock = {
                let nursery = hud.nursery.borrow();
                nursery
                    .slot(index)
                    .map(|slot| nest_remaining(slot, nursery.now_ms()))
                    .and_then(|ms| {
                        format_timer(
                            ms,
                            self.second_singular.as_deref(),
                            self.second_plural.as_deref(),
                        )
                    })
            };
            if let Some(clock) = clock {
                // 00543028 en 0x4c8280 : police 0x51a (`UI+0x1cf8` + 0x28d0,
                // atlas `1_000`), la même que le prix et le libellé de P6.
                text_layer(
                    screen,
                    view,
                    &screen.font_atlas,
                    &font,
                    &clock,
                    price_center + vec2(0., baseline(&screen.font_header, 1.)),
                    1.,
                );
            }
        } else if let Some(price) = self
            .price
            .as_ref()
            .filter(|_| self.selection_state.get() < 4)
        {
            price.draw(screen, view, &font, price_center, hud.space, None);
        }
        // 005733a4, fiche 14 : vignette du modèle sélectionné.
        let r = &self.rows[14];
        let center = pos(14) + vec2((r[5] >> 1) as f32, (r[6] >> 1) as f32);
        let (picture_frame, rect) = self.picture_bounds();
        let scale = (f32::from(r[5]) / f32::from(rect.w))
            .min(f32::from(r[6]) / f32::from(rect.h))
            .min(1.);
        let shift = vec2(
            axis_shift(rect.x.into(), rect.w.into()),
            axis_shift(rect.y.into(), rect.h.into()),
        );
        self.picture.draw_flags(
            picture_frame,
            (center + shift * scale) * unit,
            unit * scale,
            0,
        );
        // 005733e4 et 00572dbc, fiches 15 et 16, police 0x51f.
        if let Some(labels) = hud.labels.font_with_map(screen.mapping.as_deref()) {
            let Some(start) = screen.projection.as_ref().and_then(|s| s.habitat_start()) else {
                return;
            };
            let start = start as i64;
            let remaining = reborn_core::breeding::production_remaining_ms(
                self.timer_duration_ms,
                start,
                p6_clock::now_ms() as i64,
            );
            let bonus_pct = screen
                .projection
                .as_ref()
                .map_or(0, |scene| i64::from(scene.deco_bonus_pct()));
            let centers = [15, 16].map(|i| production_center(&self.rows[i], pos(i), hud));
            self.draw_production(
                hud,
                screen,
                view,
                &labels,
                centers,
                (remaining, self.yield_text_with(bonus_pct)),
            );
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
        if hud.can_edit() {
            return;
        } // La flèche de P6/3 appartient au guidage.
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

// 0055e1c8 : zone tactile d'une fiche bouton (`+0x12 > 0`). Quand la frame a
// des sous-rectangles (`0078bbfc` > 0), c'est le rectangle 0 (`0078baac`)
// posé à l'origine de la fiche ; sinon `0078b830` / `0078b868` donnent la
// taille de la frame, sans décalage. La croix (frame 49 de `28_000`, aucun
// sous-rectangle, bounds `(-18, -18, 36, 36)`) est donc cliquable sur
// `627..663 × 321..357`, pas sur le carré dessiné `609..645 × 303..339`.
fn fiche_hit(origin: Vec2, bounds: Rect, rect: Option<Rect>, p: Vec2) -> bool {
    let (offset, w, h) = match rect {
        Some(r) => (vec2(r.x as f32, r.y as f32), r.w as f32, r.h as f32),
        None => (vec2(0., 0.), bounds.w as f32, bounds.h as f32),
    };
    let d = p - origin - offset;
    d.x >= 0. && d.y >= 0. && d.x <= w && d.y <= h
}

// 00543434, recentrage du rectangle de la frame (même formule que P19).
fn axis_shift(origin: i32, extent: i32) -> f32 {
    let half = extent >> 1;
    (if origin < 0 {
        -origin - half
    } else {
        origin + half
    }) as f32
}

fn picture_animation(v12e: u16, state: u16) -> Option<u16> {
    match state {
        1 | 4 => v12e.checked_add(2),
        2 | 3 => Some(v12e),
        _ => None,
    }
}

// 00573104 (ELF 0x473104) : fiche 12 de P6.
/// Libellé de l'action d'état 2/3 : la clé localisée de l'élément
/// (`loc_key` de `21_001`, ex. `ElementName_Ani_Sloth`) et non le nom brut du
/// modèle (`ani_sloth`). Aucun repli : clé absente → pas de panneau.
fn species_label(lang: &LoadedLang, loc_key: &str) -> Option<String> {
    lang.get(loc_key).map(str::to_owned)
}

/// Libellés de la fiche 12 de P6 : achat, prêt, incubation, expiré, neutre.
pub(super) struct ButtonLabels<'a> {
    pub(super) buy: &'a str,
    pub(super) ready: &'a str,
    pub(super) breeding: &'a str,
    pub(super) recover: &'a str,
    pub(super) complete: &'a str,
}

// 00573104 : état 1 → `MessageContextButtonBuy` (« Trouver amie »). Été 2/3 :
// `00670618` (nid prêt) → `MessageContextButtonBabyReady`, `006704f8`
// (incubation) → `MessageContextButtonBabyBreedInProg`, `00670738` (expiré)
// → `MessageContextButtonBabyRecover`, sinon `MessageContextButtonComplete`
// (« Bébé : »). État 4 → `MessageContextButtonChangeHabitat` + ` \[%i]`.
fn action_label<'a>(state: u16, nest: Option<u32>, text: &ButtonLabels<'a>) -> &'a str {
    match (state, nest) {
        (2 | 3, Some(NEST_READY)) => text.ready,
        (2 | 3, Some(NEST_INCUBATION)) => text.breeding,
        (2 | 3, Some(NEST_EXPIRED)) => text.recover,
        (2 | 3, _) => text.complete,
        _ => text.buy,
    }
}

// 005f28ec, branche `sVar4 == 2` : la ligne de bonus d'une décoration est
// portée par la fiche 11 de `19_007` (`+0x2e8` du widget, 336 × 600, 270 × 26,
// style 9 comme les fiches 9 et 10 — voir research/265).
const DECO_BONUS_ROW: usize = 11;

// 0056ee60 (ELF 0x46ee60, cible de la table `0165a560` index fiche − 7) :
// `00542f48(UI, 0x51a, 1, texte, centre, 3, 255)`. La police est `0x51a`, soit
// l'atlas `1_000` (`0053f910`), et non `0x51f` (`1_005`) des libellés ; la
// palette vaut 1 (`csel w2, #10, #1` sur l'octet `UI+0x11fe8`, nul sur le
// profil standard) — donc `LABEL_TINT`, la teinte bleue des fiches 9/10.
const DECO_BONUS_FONT: &str = "1_000";
const DECO_BONUS_TINT: [f32; 3] = LABEL_TINT;

/// 005f28ec : clé `.LANG` du bonus d'une décoration, `BONUS +%s%%` en anglais
/// (`lang/22.pak_000.bin`). Le `%s` reçoit le bonus de la décoration,
/// `21_001` `ints[7]` (`+0x104`).
fn decoration_bonus(
    lang: &LoadedLang,
    element: &reborn_formats::tables::ElementDef,
) -> Option<String> {
    if element.type_ != 2 {
        return None;
    }
    let template = lang.get("MarketDecoration_Desc_Line2")?;
    // `%%` est l'échappement de `%` du gabarit printf.
    let text = template.replacen("%%", "%", usize::MAX);
    Some(text.replacen("%s", &element.ints[7].to_string(), 1))
}

// 005e0850 cas 6 (ELF 0x4e0850, ``strh`` en 0x4e0b58) : la fiche 9 de
// `19_006` reçoit la frame `+0xec + 0x5c`, soit 93 à 96 pour un à quatre
// animaux dans l'habitat. Ces frames de `24_004` empilent 1 à 4 empreintes
// pleines sur les quatre empreintes vides (research/226).
const PAW_FRAME_BASE: usize = 92;

fn paw_frame(state: u16) -> usize {
    usize::from(state) + PAW_FRAME_BASE
}

fn picture_frame_and_rect(
    header: &reborn_formats::bsprite::BspriteHeader,
    model: &reborn_formats::tables::ElementDef,
    state: u16,
) -> Option<(usize, Rect)> {
    let anim_index = usize::from(picture_animation(model.v12e, state)?);
    let anim = header.anims.get(anim_index)?;
    if anim.aframe_count == 0 {
        return None;
    }
    let af = header.aframes.get(usize::from(anim.first_aframe))?;
    let frame = aframe_index(af);
    let f = header.frames.get(frame)?;
    if f.rect_count == 0 {
        return None;
    }
    let start: usize = header.frames[..frame]
        .iter()
        .map(|f| usize::from(f.rect_count))
        .sum();
    let rect = *header.rects.get(start)?;
    let first = usize::from(f.first_fmodule);
    for fm in header
        .fmodules
        .get(first..first + usize::from(f.fmodule_count))?
    {
        if !matches!(
            header.modules.get(fmodule_index(fm))?,
            Module::Image { .. } | Module::FillRect { .. } | Module::Marker { .. }
        ) {
            return None;
        }
    }
    Some((frame, rect))
}

fn load_named_sprite(cache: &Path, name: &str) -> Option<Sprite> {
    let header = load_header(cache, name)?;
    let texture = load_texture(&cache.join(format!("textures/{name}.png")))?;
    let extra_flags = reborn_formats::bsprite::parse_bsprite_extra_flags(
        &std::fs::read(cache.join("meta").join(format!("{name}.bin"))).ok()?,
    )?;
    Some(Sprite {
        texture,
        header,
        extra_flags,
    })
}

// 0078eb28 : avance d'une icône inline (un seul module).
fn frame_advance(sprite: &Sprite, frame: usize) -> Option<f32> {
    let f = sprite.header.frames.get(frame)?;
    if f.fmodule_count != 1 {
        return None;
    }
    let fm = sprite.header.fmodules.get(usize::from(f.first_fmodule))?;
    Some(f32::from(fm.x).abs() + f32::from(f.bounds?.w))
}

// 00730534, dupliqué de coin_price.rs (fichier réservé à un autre agent).
fn amount(lang: &LoadedLang, value: i64) -> Option<String> {
    let digits = u32::try_from(value).ok()?.to_string();
    if value <= 999 {
        return Some(digits);
    }
    let key = if value <= 9999 {
        "MainNumberSeperator1000"
    } else {
        "MainNumberSeperator10000"
    };
    let resolve = |key: &str| match lang.get(key)? {
        "SPACE" => Some(" ".to_string()),
        "NONE" => Some(String::new()),
        text => Some(text.to_string()),
    };
    let separator = resolve(key)?;
    let mut result = String::new();
    for (i, digit) in digits.char_indices() {
        if i != 0 && (digits.len() - i).is_multiple_of(3) {
            result.push_str(&separator);
        }
        result.push(digit);
    }
    Some(result)
}

/// Séparateurs de milliers et de miriers résolus depuis `.LANG`
/// (`MainNumberSeperator1000` / `MainNumberSeperator10000`).
fn number_separators(lang: &LoadedLang) -> Option<(String, String)> {
    let resolve = |key: &str| match lang.get(key)? {
        "SPACE" => Some(" ".to_string()),
        "NONE" => Some(String::new()),
        text => Some(text.to_string()),
    };
    Some((
        resolve("MainNumberSeperator1000")?,
        resolve("MainNumberSeperator10000")?,
    ))
}

/// Même rendu que `amount` à partir des séparateurs déjà résolus.
fn amount_with(separators: &(String, String), value: i64) -> Option<String> {
    let digits = u32::try_from(value).ok()?.to_string();
    let separator = if value <= 9999 {
        &separators.0
    } else {
        &separators.1
    };
    let mut result = String::new();
    for (i, digit) in digits.char_indices() {
        if i != 0 && (digits.len() - i).is_multiple_of(3) {
            result.push_str(separator);
        }
        result.push(digit);
    }
    Some(result)
}

// Police d'un panneau depuis une planche de texte (`1_000`...).
fn load_labels(cache: &Path, name: &str) -> Option<Labels> {
    let header = load_header(cache, name)?;
    let texture = load_font_texture(&cache.join(format!("textures/{name}.png")), &header)?;
    Some(Labels {
        advances: font_metrics(&header).0,
        texture,
        header,
        texts: vec![],
    })
}

/// Ligne de bonus de la famille réunie : fiche **9** de `19_002`.
#[derive(PartialEq, Eq, Debug)]
struct BonusLine {
    icon: usize,
    prefix: String,
    text: String,
}

/// Découpe un gabarit `.LANG` du type `+\[nn]reste` : texte avant l'icône,
/// numéro de frame inline, puis reste à composer.
fn inline_icon_frame(raw: &str) -> Option<(&str, usize, &str)> {
    let (prefix, rest) = raw.split_once("\\[")?;
    let (number, tail) = rest.split_once(']')?;
    Some((prefix, number.parse().ok()?, tail))
}

// 0070d970 : montant de pièces d'un modèle, palier `tier` (2 → ×1,25 ;
// 3 → ×1,5 ; 4 → ×2) puis bonus de conception `Coin_AnimalsAndBuildings`
// (`0049af88`, pourcentage VIP). `tier` vaut 4 dans la fiche 9 (famille
// réunie) ; le profil ne porte pas de niveau VIP (`vip_pct` = 0).
fn bonus_amount(base: i64, tier: u8, vip_pct: i64) -> i64 {
    let scaled = match tier {
        4 => base * 2,
        3 => base * 3 / 2,
        2 => base * 5 / 4,
        _ => base,
    };
    scaled + scaled * vip_pct / 100
}

// 0072cb8c(out, lang, ms, 1, 1, 1, 1, 1) : durée localisée. Les cinq drapeaux
// valent 1 dans la fiche 9 : arrondi des secondes, heures ramenées à moins de
// 24 par jour, libellés longs, secondes montrées, secondes seules étiquetées.
fn game_time_text(lang: &LoadedLang, ms: i64) -> Option<String> {
    if ms < 0 {
        return Some(String::new());
    }
    let seconds = ms / 1000;
    let minutes = (seconds / 60) % 60;
    let remainder = seconds % 60;
    let hours_mod = (seconds / 3600) % 24;
    // Drapeau 1 : les secondes ne s'affichent que si aucune minute n'est
    // comptée ; au-delà de 30 elles arrondissent la minute.
    let (seconds_out, minutes) = if remainder > 29 {
        let counted = minutes != 0;
        let shown = if remainder <= 30 || !counted {
            remainder
        } else {
            0
        };
        let rounded = minutes + i64::from(remainder > 30 && counted);
        (shown, rounded)
    } else if minutes == 0 {
        (remainder, minutes)
    } else {
        (0, minutes)
    };
    // Drapeau 2 : une durée d'un à deux jours avec moins de treize heures
    // reste en heures (24 à 36) ; au-delà, les heures de plus de midi
    // arrondissent le jour et sont retirées.
    let (days, hours) = if (86400..172800).contains(&seconds) && hours_mod < 13 {
        (0, hours_mod + 24)
    } else {
        let bump = i64::from(seconds > 86399 && hours_mod > 12);
        (
            seconds / 86400 + bump,
            if bump == 0 { hours_mod } else { 0 },
        )
    };
    if days != 0 {
        let key = if days < 2 {
            "GameTimeDay"
        } else {
            "GameTimeDays"
        };
        return Some(format!("{days} {}", lang.get(key)?));
    }
    if hours >= 1 {
        let key = if hours < 2 {
            "GameTimeHour"
        } else {
            "GameTimeHours"
        };
        return Some(format!("{hours} {}", lang.get(key)?));
    }
    if minutes != 0 {
        let key = if minutes < 2 {
            "GameTimeMinute"
        } else {
            "GameTimeMinutes"
        };
        return Some(format!("{minutes} {}", lang.get(key)?));
    }
    // Drapeau 4 : la seconde seule porte son libellé court, complété d'un
    // zéro quand elle n'a qu'un chiffre ; drapeau 5 : libellé de secondes.
    let key = if seconds_out < 2 {
        "GameTimeShortSecond"
    } else {
        "GameTimeShortSeconds"
    };
    let pad = if seconds_out < 10 { "0" } else { "" };
    Some(format!("{pad}{seconds_out} {}", lang.get(key)?))
}

/// `0072ea74` : ligne de bonus de la fiche 9 (`MessageFamilyComplete_Info` =
/// `+\[22]%d/%s`), montant `0070d970(modèle, 4)` puis durée `0072cb8c` de
/// `ints[0]`. La comparaison au littéral anglais « 1 day » (constantes
/// `01660096` / `01660098`) est celle du binaire.
fn family_bonus(
    lang: &LoadedLang,
    model: &reborn_formats::tables::ElementDef,
) -> Option<BonusLine> {
    let raw = lang.get("MessageFamilyComplete_Info")?;
    let (prefix, icon, template) = inline_icon_frame(raw)?;
    if template != "%d/%s" {
        return None;
    }
    // Le `%d` est écrit tel quel par le formateur (`007337a0`) : la capture de
    // l'original montre « 10500 » avec le séparateur anglais « , » actif, donc
    // aucun séparateur de milliers ici.
    let coins = bonus_amount(i64::from(model.ints[4]), 4, 0);
    if coins < 0 {
        return None;
    }
    let value = coins.to_string();
    let period = game_time_text(lang, i64::from(model.ints[0]))?;
    if period.is_empty() {
        return None;
    }
    let period = if period == "1 day" {
        "day".to_string()
    } else {
        period
    };
    Some(BonusLine {
        icon,
        prefix: prefix.to_string(),
        text: format!("{value}/{period}"),
    })
}

// MessageContextButtonTimer : \[nn]%s.
fn timer_icon_frame(lang: &LoadedLang) -> Option<usize> {
    let raw = lang.get("MessageContextButtonTimer")?;
    let rest = raw.strip_prefix("\\[")?;
    let (number, tail) = rest.split_once(']')?;
    if tail != "%s" {
        return None;
    }
    number.parse().ok()
}

// 0072cb8c(out, lang, ms, 0, 0, 0, 1, 1), research/98.
fn format_timer(ms: i64, singular: Option<&str>, plural: Option<&str>) -> Option<String> {
    if ms < 0 {
        return Some(String::new());
    }
    let total_seconds = ms / 1000;
    let seconds = total_seconds % 60;
    let minutes = (total_seconds / 60) % 60;
    let hours = ms / 3_600_000;
    let mut out = String::new();
    if hours >= 1 {
        out.push_str(&hours.to_string());
        out.push(':');
        if minutes < 10 {
            out.push('0');
        }
        out.push_str(&minutes.to_string());
        out.push(':');
    } else if minutes != 0 {
        out.push_str(&minutes.to_string());
        out.push(':');
    }
    if seconds < 10 {
        out.push('0');
    }
    out.push_str(&seconds.to_string());
    if hours == 0 && minutes == 0 {
        out.push(' ');
        let label = if seconds < 2 { singular? } else { plural? };
        out.push_str(label);
    }
    Some(out)
}

// 00542f48 : ombre noire décalée d'un pixel (alpha/3), puis texte à la
// couleur de palette passée en paramètre.
#[allow(clippy::too_many_arguments)]
fn text_layer_tinted(
    screen: &LoadingScreen,
    view: Viewport,
    texture: &Texture2D,
    font: &Font<'_>,
    text: &str,
    center: Vec2,
    scale: f32,
    color: [f32; 3],
) {
    for (delta, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., color, 1.)] {
        let mut item = loading_text(font, text, (center + Vec2::splat(delta)).to_array());
        item.scale = [scale; 2];
        item.effect.alpha = alpha;
        screen.paint(&compose(view, &[item]), tint, texture);
    }
}

#[allow(clippy::too_many_arguments)]
fn icon_text(
    screen: &LoadingScreen,
    view: Viewport,
    icons: &Sprite,
    icon_frame: usize,
    advance: f32,
    font: &Font<'_>,
    text_texture: &Texture2D,
    text: &str,
    center: Vec2,
    color: [f32; 3],
) {
    let width = (advance + font.line_width(text)) as i32;
    let origin = center + vec2(-(width >> 1) as f32, 0.);
    for (delta, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., color, 1.)] {
        let pos = origin + Vec2::splat(delta);
        let mut icon = Item::new(
            Content::Frame(
                Atlas {
                    id: 2,
                    header: &icons.header,
                },
                icon_frame,
            ),
            pos.to_array(),
        );
        icon.effect.alpha = alpha;
        screen.paint(&compose(view, &[icon]), ICON_TINT, &icons.texture);
        let mut number = Item::new(
            Content::Text(font, text, Align::Left),
            (pos + vec2(advance, 0.)).to_array(),
        );
        number.effect.alpha = alpha;
        screen.paint(&compose(view, &[number]), tint, text_texture);
    }
}

/// `\[nn]` précédé d'un texte (`+`) : même composition que `icon_text`, le
/// préfixe du gabarit est peint avant l'icône.
#[allow(clippy::too_many_arguments)]
fn inline_icon_text(
    screen: &LoadingScreen,
    view: Viewport,
    icons: &Sprite,
    icon_frame: usize,
    advance: f32,
    font: &Font<'_>,
    text_texture: &Texture2D,
    prefix: &str,
    text: &str,
    center: Vec2,
    color: [f32; 3],
) {
    let lead = if prefix.is_empty() {
        0.
    } else {
        font.line_width(prefix)
    };
    let width = lead + advance + font.line_width(text);
    let origin = center + vec2(-(width / 2.), 0.);
    for (delta, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., color, 1.)] {
        let pos = origin + Vec2::splat(delta);
        if !prefix.is_empty() {
            let mut item = Item::new(Content::Text(font, prefix, Align::Left), pos.to_array());
            item.effect.alpha = alpha;
            screen.paint(&compose(view, &[item]), tint, text_texture);
        }
        let mut icon = Item::new(
            Content::Frame(
                Atlas {
                    id: 2,
                    header: &icons.header,
                },
                icon_frame,
            ),
            (pos + vec2(lead, 0.)).to_array(),
        );
        icon.effect.alpha = alpha;
        screen.paint(&compose(view, &[icon]), ICON_TINT, &icons.texture);
        let mut number = Item::new(
            Content::Text(font, text, Align::Left),
            (pos + vec2(lead + advance, 0.)).to_array(),
        );
        number.effect.alpha = alpha;
        screen.paint(&compose(view, &[number]), tint, text_texture);
    }
}

// P54, 006807c0 → 00680cdc. Le relâchement du bouton P30 ne frotte pas l’œuf.
pub(super) struct Hatch {
    rows: Vec<Vec<i16>>,
    sprite: Sprite,
    banner: Sprite,
    info: String,
    goal: u64,
    coin: Sprite,
    reward: [i64; 6],
    period: u64,
    decay: f32,
    success: String,
    drops: std::cell::RefCell<Vec<(i64, f32)>>,
    rates: [u64; 6],
    reveal: u64,
    fade: f32,
    state: Cell<HatchState>,
}

// 0067fe68, 006807c0, 00681fd0. Les cœurs ne dépendent pas du paiement.
#[derive(Default, Clone, Copy)]
struct Hearts {
    ages: [Option<u64>; 7],
    credit: Option<u64>,
    left: bool,
}

impl Hearts {
    fn advance(&mut self, dt: u64, rate: Option<u64>, cycle: u64) {
        if let Some(rate) = rate {
            let credit = self.credit.map_or(2000, |v| v + dt * rate / 2);
            if credit >= 2000 {
                let order = if self.left {
                    [3, 2, 1, 0]
                } else {
                    [3, 4, 5, 6]
                };
                if let Some(i) = order.into_iter().find(|&i| self.ages[i].is_none()) {
                    self.ages[i] = Some(0);
                    self.left = !self.left;
                }
                self.credit = Some(credit - 2000);
            } else {
                self.credit = Some(credit);
            }
        } else if self.credit.is_some() {
            self.credit = Some(0);
        }
        for age in &mut self.ages {
            *age = age.and_then(|a| (a < cycle).then_some(a + (dt as f32 * 0.9) as u64));
        }
    }
}

// 00681074, 00683418. Ancre haute commune pour le texte et la pièce.
fn gain_origins(origin: Vec2, height: i16, alpha: f32, width: f32) -> (Vec2, Vec2) {
    let coin = origin + vec2(0., (alpha / 255. * f32::from(height)).trunc());
    (coin, coin + vec2(width + 3., 0.))
}

#[derive(Default, Clone, Copy)]
struct HatchState {
    hearts: Hearts,
    last: u64,
    anchor: Option<Vec2>,
    work: u64,
    paid: i64,
    active_ms: u64,
    after: u64,
    opacity: u8,
    rubbing_until: u64,
    stroke_squared: f32,
    speed: f32,
    rubbed: bool,
    animation: usize,
    since: u64,
}

// 00682418 : intersection du segment de frottement avec la fiche 8.
fn crosses_egg(a: Vec2, b: Vec2, min: Vec2, extent: Vec2) -> bool {
    let (mut lo, mut hi) = (0_f32, 1_f32);
    for axis in 0..2 {
        let d = b[axis] - a[axis];
        let start = min[axis] - a[axis];
        let end = start + extent[axis];
        if d == 0. {
            if start > 0. || end < 0. {
                return false;
            }
        } else {
            lo = lo.max((start / d).min(end / d));
            hi = hi.min((start / d).max(end / d));
        }
    }
    lo <= hi
}

impl Hatch {
    pub(super) fn load(
        cache: &Path,
        lang: &LoadedLang,
        setting: impl Fn(u32) -> Option<f32>,
    ) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_054.bin")).ok()?)?;
        if rows.len() < 13 || rows[0][5] != 801 || rows[8].len() != 16 {
            return None;
        }
        let sprite = if cache.join("meta/40_001.bin").exists() {
            Sprite::load(cache, 801, &[])?
        } else {
            load_named_sprite(cache, "40.pak_001")?
        };
        let header = &sprite.header;
        header.frames.get(usize::try_from(rows[0][6]).ok()?)?;
        for i in (2..=6).chain([9]) {
            Timeline::new(
                *header.anims.get(i)?,
                &header.aframes,
                header.frames.len(),
                DEFAULT_TICK_MS,
            )?;
        }
        for i in [2, 3] {
            header.frames.get(usize::try_from(rows[i][6]).ok()?)?;
        }
        let banner = Sprite::load(
            cache,
            rows[4][5],
            &[rows[4][6] as usize, rows[5][6] as usize],
        )?;
        let goal = setting(200)? as u64;
        if goal < 4 {
            return None;
        }
        Some(Self {
            sprite,
            banner,
            rows,
            goal,
            coin: Sprite::load(cache, 0, &[1])?,
            reward: [
                0,
                setting(205)? as i64,
                setting(206)? as i64,
                setting(207)? as i64,
                setting(208)? as i64,
                setting(306)? as i64,
            ],
            period: setting(318)? as u64,
            decay: setting(319)?,
            success: lang
                .get("MessageBreedingMenu_EggHatching_Success")?
                .to_owned(),
            drops: Default::default(),
            rates: [
                1,
                setting(201)? as u64,
                setting(202)? as u64,
                setting(203)? as u64,
                setting(204)? as u64,
                setting(279)? as u64,
            ],
            reveal: setting(320)? as u64,
            fade: setting(295)?,
            info: lang.get("MessageBreedingMenu_EggHatching_Info")?.to_owned(),
            state: Cell::default(),
        })
    }

    #[cfg(test)]
    pub(super) fn progress(&self) -> (u64, u64) {
        (self.state.get().work, self.goal)
    }

    #[cfg(test)]
    pub(super) fn revealing(&self) -> bool {
        self.state.get().animation == 6
    }

    fn heart_timeline(&self) -> Option<Timeline<'_>> {
        let header = &self.sprite.header;
        Timeline::new(
            *header.anims.get(9)?,
            &header.aframes,
            header.frames.len(),
            DEFAULT_TICK_MS,
        )
    }

    pub(super) fn coins(&self) -> i64 {
        self.state.get().paid
    }

    pub(super) fn start(&self, now: u64) {
        self.drops.borrow_mut().clear();
        self.state.set(HatchState {
            last: now,
            since: now,
            animation: 2,
            ..Default::default()
        });
    }

    pub(super) fn advance(&self, now: u64, touch: Option<Vec2>, w: i32) -> bool {
        let mut state = self.state.get();
        let dt = now.saturating_sub(state.last);
        state.last = now;
        let area = &self.rows[8];
        let origin = vec2(area[2] as f32 + (w - 960) as f32 / 2., area[3] as f32);
        let extent = vec2(area[5] as f32, area[6] as f32);
        if let Some(b) = touch {
            let a = state.anchor.get_or_insert(b);
            let d2 = a.distance_squared(b);
            if d2 > 50. * 50. {
                if crosses_egg(*a, b, origin, extent) {
                    let amplitude = d2.min(100. * 100.);
                    state.stroke_squared = if now < state.rubbing_until {
                        state.stroke_squared.max(amplitude)
                    } else {
                        amplitude
                    };
                    state.rubbed = true;
                    state.rubbing_until = now + 300;
                }
                *a = b;
            }
        } else {
            state.anchor = None;
            state.rubbing_until = 0;
        }
        let mut drops = self.drops.borrow_mut();
        drops.retain_mut(|(_, opacity)| {
            *opacity = (*opacity - self.decay * dt as f32).trunc();
            *opacity > 0.
        });
        let rubbing = now < state.rubbing_until;
        let mut heart_rate = None;
        if state.work < self.goal {
            // 00681c94 / 00681cf0, vitesse par paliers de 500.
            let delta = if rubbing {
                0.12 * state.stroke_squared * dt as f32 / 1000.
            } else {
                -0.9 * dt as f32
            };
            state.speed = (state.speed + delta).clamp(0., 3000.);
            let tier = ((state.speed / 500.) as usize).min(5);
            state.work += dt * self.rates[tier];
            heart_rate = (tier > 0).then_some(self.rates[tier]);
            let rate = self.reward[tier];
            // 00681074, une attribution par période et la fraction au relâchement.
            let gain = if rubbing && rate > 0 {
                state.active_ms += dt;
                if state.active_ms >= self.period {
                    state.active_ms -= self.period;
                    rate
                } else {
                    0
                }
            } else if !rubbing {
                std::mem::take(&mut state.active_ms) as i64 * rate / 1000
            } else {
                0
            };
            if gain > 0 {
                state.paid += gain;
                drops.push((gain, 255.));
            }
            if state.work >= self.goal {
                let fraction = state.active_ms as i64 * rate / 1000;
                if fraction > 0 {
                    state.paid += fraction;
                    drops.push((fraction, 255.));
                }
                state.active_ms = 0;
            }
        } else {
            if state.animation == 6 {
                if state.opacity == 255 {
                    return true;
                }
                state.opacity = (f32::from(state.opacity) + dt as f32 * self.fade) as u8;
            }
            state.after += dt;
        }
        if let Some(t) = self.heart_timeline() {
            state.hearts.advance(dt, heart_rate, t.cycle_ms());
        }
        let anim = if state.work >= self.goal && state.after >= self.reveal {
            6
        } else {
            2 + (state.work / (self.goal / 4)).min(3) as usize
        };
        if state.animation != anim {
            state.animation = anim;
            state.since = now;
        }
        self.state.set(state);
        false
    }

    // /40 entrée 1, frame 3. Conserver les deux bords arrondis, sans
    // répéter la colonne sombre du bord droit au milieu de la jauge.
    fn draw_fill(&self, origin: Vec2, unit: Vec2) {
        let header = &self.sprite.header;
        let frame = &header.frames[self.rows[3][6] as usize];
        let start = frame.first_fmodule as usize;
        let parts = &header.fmodules[start..start + frame.fmodule_count as usize];
        let Some(bounds) = frame.bounds else {
            return;
        };
        let right = bounds.x as i32 + bounds.w as i32;
        let Some(left) = parts.iter().min_by_key(|m| m.x) else {
            return;
        };
        let Some(last) = parts.iter().max_by_key(|m| m.x) else {
            return;
        };
        let Some(middle) = parts.iter().find(|m| m.x > left.x && m.x < last.x) else {
            return;
        };
        let Module::Image { w: first_width, .. } = header.modules[fmodule_index(left)] else {
            return;
        };
        let split = left.x as i32 + first_width as i32 - 1;
        for (fm, from, to) in [
            (left, left.x as i32, split),
            (middle, split, last.x as i32),
            (last, last.x as i32, right),
        ] {
            let Module::Image { x, y, w, h } = header.modules[fmodule_index(fm)] else {
                continue;
            };
            let source_width = if fm.x == last.x {
                w
            } else {
                w.saturating_sub(1)
            };
            let at = (origin + vec2(from as f32, fm.y as f32)) * unit;
            let end = (origin + vec2(to as f32, fm.y as f32 + h as f32)) * unit;
            draw_texture_ex(
                &self.sprite.texture,
                at.x.round(),
                at.y.round(),
                WHITE,
                DrawTextureParams {
                    dest_size: Some(end.round() - at.round()),
                    source: Some(macroquad::prelude::Rect::new(
                        x as f32,
                        y as f32,
                        source_width as f32,
                        h as f32,
                    )),
                    ..Default::default()
                },
            );
        }
    }

    pub(super) fn draw(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        w: i32,
    ) {
        let state = self.state.get();
        let pos = |i: usize| {
            vec2(
                self.rows[i][2] as f32 + (w - 960) as f32 / 2.,
                self.rows[i][3] as f32,
            )
        };
        let header = &self.sprite.header;
        self.sprite.draw(
            self.rows[0][6] as usize,
            pos(0) * unit,
            unit * vec2(w as f32 / 960., 1.),
        );
        if let Some(t) = Timeline::new(
            header.anims[state.animation],
            &header.aframes,
            header.frames.len(),
            DEFAULT_TICK_MS,
        ) {
            let pose = t.sample(
                ((state.last - state.since) as f32 * 0.9) as u64,
                u32::from(state.animation == 6),
            );
            let (origin, flags) = pose.placement(pos(1).to_array(), [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                self.sprite
                    .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
            }
        }
        if let Some(t) = self.heart_timeline() {
            for i in [0, 1, 2, 6, 5, 4, 3] {
                let Some(age) = state.hearts.ages[i] else {
                    continue;
                };
                let pose = t.sample(age, 1);
                let center = pos(9)
                    + vec2(
                        (self.rows[9][5] / 6) as f32 * i as f32,
                        (self.rows[9][6] / 2) as f32,
                    );
                let (origin, flags) = pose.placement(center.to_array(), [1.; 2], 1., 0);
                if let Some(frame) = pose.frame {
                    self.sprite
                        .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
                }
            }
        }
        let success = state.work >= self.goal;
        if !success {
            // 00682b00 : le remplissage est découpé, sans déformer son image.
            self.sprite
                .draw(self.rows[2][6] as usize, pos(2) * unit, unit);
            let left = (pos(9).x * unit.x) as i32;
            let width =
                (self.rows[9][5] as f32 * unit.x * state.work as f32 / self.goal as f32) as i32;
            if width > 0 {
                unsafe {
                    macroquad::window::get_internal_gl().quad_gl.scissor(Some((
                        left,
                        0,
                        width,
                        (REFERENCE_HEIGHT * unit.y) as i32,
                    )));
                }
                self.draw_fill(pos(3), unit);
                unsafe {
                    macroquad::window::get_internal_gl().quad_gl.scissor(None);
                }
            }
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
        for &(gain, alpha) in self.drops.borrow().iter() {
            let Some(rect) = self.coin.header.frames[1].bounds else {
                continue;
            };
            let (at, text_at) = gain_origins(pos(12), self.rows[12][6], alpha, rect.w as f32);
            self.coin
                .draw_flags_alpha(1, at * unit, unit, 0, alpha / 255.);
            if let Some(text) = coin_price::amount(&hud.quest_lang, gain) {
                // 0x14 vise le haut, Item attend la ligne de base.
                let y = rect.y as f32 + (rect.h / 2) as f32 + baseline(&screen.font_header, 1.);
                let mut item = Item::new(
                    Content::Text(&font, &text, Align::Left),
                    (text_at + vec2(0., y)).to_array(),
                );
                item.effect.alpha = alpha / 255.;
                screen.paint(&compose(view, &[item]), ICON_TINT, &screen.font_atlas);
            }
        }
        if !state.rubbed || success {
            let (banner, index, text) = if success {
                (5, 11, &self.success)
            } else {
                (4, 10, &self.info)
            };
            self.banner
                .draw(self.rows[banner][6] as usize, pos(banner) * unit, unit * HD);
            let r = &self.rows[index];
            let center = pos(index) + vec2(r[5] as f32, r[6] as f32) / 2.;
            for (i, line) in text.lines().enumerate() {
                let scale = (r[5] as f32 / font.line_width(line)).min(1.);
                let y = (i as f32 - (text.lines().count().saturating_sub(1)) as f32 / 2.)
                    * hud.line_height;
                text_layer(
                    screen,
                    view,
                    &screen.font_atlas,
                    &font,
                    line,
                    center + vec2(0., y + baseline(&screen.font_header, scale)),
                    scale,
                );
            }
        }
        // 0068367c : fondu blanc après l’ouverture de la coquille.
        if state.opacity != 0 {
            draw_rectangle(
                0.,
                0.,
                w as f32 * unit.x,
                REFERENCE_HEIGHT * unit.y,
                Color::new(1., 1., 1., f32::from(state.opacity) / 255.),
            );
        }
    }
}

// 0056259c et 0165a4dc, branche sans publicité (recherche 278).
pub(super) struct QuestReward {
    icons: Vec<(usize, quest::Picture)>,
    rows: Vec<Vec<i16>>,
    layers: Vec<(usize, Sprite)>,
    labels: Vec<(usize, String)>,
    pub(super) coins: i64,
    pub(super) nuts: i64,
    pub(super) xp: u64,
}

impl QuestReward {
    pub(super) fn load(cache: &Path, lang: &LoadedLang, def: &QuestDef) -> Option<Self> {
        let mut rows = records(&std::fs::read(cache.join("blobs/19_009.bin")).ok()?)?;
        if rows.len() < 25 {
            return None;
        }
        let actor = quest::carrier(def)?;
        if actor as usize >= quest::STANDARD_ACTORS {
            return None;
        }
        rows[1][6] = actor as i16;
        let coins = i64::from(def.reward_coins());
        let nuts = i64::from(def.reward_currency());
        let xp = u64::from(def.reward_xp());
        let mut labels = vec![
            (3, lang.get(&def.loc_title)?.to_owned()),
            (4, lang.get(&def.loc_end)?.to_owned()),
            (5, lang.get("Quest_Reward")?.to_owned()),
            (7, lang.get("MainOKLabel")?.to_owned()),
        ];
        let mut icons = Vec::new();
        let mut indices = vec![0, 1, 2];
        // 0165a4dc et 00577c60 / 0057820c / 00578330.
        for (value, bg, zone, frame) in
            [(coins, 10, 11, 0), (xp as i64, 8, 13, 4), (nuts, 9, 15, 10)]
        {
            if value > 0 {
                indices.push(bg);
                icons.push((zone, quest::Picture::reward_icon(cache, frame)?));
                labels.push((zone + 1, amount(lang, value)?));
            }
        }
        indices.push(6);
        let mut layers = Vec::new();
        for i in indices {
            let r = &rows[i];
            let sprite = Sprite::load(cache, r[5], &[])?;
            sprite.header.frames.get(usize::try_from(r[6]).ok()?)?;
            layers.push((i, sprite));
        }
        Some(Self {
            rows,
            layers,
            labels,
            icons,
            coins,
            nuts,
            xp,
        })
    }
    pub(super) fn pos(&self, i: usize, w: i32) -> Vec2 {
        let r = &self.rows[i];
        vec2(r[2] as f32 + (w - 960) as f32 / 2., r[3] as f32)
    }
    pub(super) fn hit(&self, p: Vec2, w: i32) -> bool {
        let Some((_, sprite)) = self.layers.last() else {
            return false;
        };
        let f = &sprite.header.frames[self.rows[6][6] as usize];
        f.bounds
            .is_some_and(|b| fiche_hit(self.pos(6, w), b, Some(b), p))
    }
    pub(super) fn draw(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        w: i32,
    ) {
        let offset = ((self.rows[11][2] - self.rows[13][2]) >> 1) as f32;
        let pos = |i: usize| {
            self.pos(i, w)
                + if self.icons.len() == 2 && (8..=16).contains(&i) {
                    vec2(offset, 0.)
                } else {
                    Vec2::ZERO
                }
        };
        for (i, sprite) in &self.layers {
            let r = &self.rows[*i];
            let scale = if r[5] == 202 { HD } else { 1. };
            let stretch = if r[28] & 1 != 0 { w as f32 / 960. } else { 1. };
            sprite.draw(
                r[6] as usize,
                pos(*i) * unit,
                unit * scale * vec2(stretch, 1.),
            );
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
        for (i, icon) in &self.icons {
            let r = &self.rows[*i];
            icon.draw_icon(pos(*i) + vec2(r[5] as f32, r[6] as f32) / 2., r, unit);
        }
        for (i, raw) in &self.labels {
            let r = &self.rows[*i];
            let center = pos(*i) + vec2(r[5] as f32, r[6] as f32) / 2.;
            let Some(text) = wrap(raw, r[5] as f32, &font) else {
                continue;
            };
            let lines = text.lines().count() as f32;
            let scale = (r[6] as f32 / (hud.line_height * lines)).min(1.);
            for (n, line) in text.lines().enumerate() {
                let y = (n as f32 - (lines - 1.) / 2.) * hud.line_height * scale;
                let origin = center + vec2(0., y + baseline(&screen.font_header, scale));
                if matches!(*i, 4 | 5 | 12 | 14 | 16) {
                    let mut item = loading_text(&font, line, origin.to_array());
                    item.scale = [scale; 2];
                    screen.paint(&compose(view, &[item]), LABEL_TINT, &screen.font_atlas);
                } else {
                    text_layer(screen, view, &screen.font_atlas, &font, line, origin, scale);
                }
            }
        }
    }
}

struct Portrait {
    habitat: Sprite,
    family: Sprite,
    base: usize,
    members: [(usize, Vec2); 4],
    shift: Vec2,
    scale: f32,
}

impl Portrait {
    // 00562058, 0057f180 et 00580034, variante standard du premier habitat.
    fn load(cache: &Path, model: &reborn_formats::tables::ElementDef, row: &[i16]) -> Option<Self> {
        let sheet = |id: u16| {
            let file = reborn_formats::tables::sprite_archive(id)?;
            let name = file.strip_suffix(".bin")?;
            Some(Sprite {
                header: load_header(cache, name)?,
                texture: load_texture(&cache.join(format!("textures/{name}.png")))?,
                extra_flags: reborn_formats::bsprite::parse_bsprite_extra_flags(
                    &std::fs::read(cache.join(format!("meta/{name}.bin"))).ok()?,
                )?,
            })
        };
        let habitat = sheet(model.sprite_id)?;
        let family = Sprite::animal(cache, model.v12c)?;
        let pose = |s: &Sprite, i: usize| {
            let anim = s.header.anims.get(i)?;
            if anim.aframe_count == 0 {
                return None;
            }
            let frame = aframe_index(s.header.aframes.get(anim.first_aframe as usize)?);
            s.header.frames.get(frame)?;
            Some(frame)
        };
        let base = pose(&habitat, model.anim.into())?;
        let h = &habitat.header;
        let f = h.frames.get(base)?;
        if f.rect_count < 2 || f.fmodule_count < 4 {
            return None;
        }
        let start: usize = h.frames[..base]
            .iter()
            .map(|f| usize::from(f.rect_count))
            .sum();
        let r = h.rects.get(start + 1)?;
        if r.w == 0 || r.h == 0 {
            return None;
        }
        let scale = 0.9 * (row[5] as f32 / r.w as f32).min(row[6] as f32 / r.h as f32);
        let shift = vec2(r.x as f32 + (r.w >> 1) as f32, r.y as f32 + r.h as f32) * scale;
        let mut members = Vec::new();
        for (i, offset) in [2, 2, 0, 0].into_iter().enumerate() {
            let marker = h.fmodules.get(f.first_fmodule as usize + i)?;
            let at = vec2(marker.x as f32, marker.y as f32) * scale;
            members.push((
                pose(&family, model.v12e as usize + offset)?,
                vec2(at.x.trunc(), at.y.trunc()),
            ));
        }
        Some(Self {
            habitat,
            family,
            base,
            members: members.try_into().ok()?,
            shift,
            scale,
        })
    }
    fn draw(&self, bottom: Vec2, unit: Vec2) {
        self.habitat
            .draw(self.base, (bottom - self.shift) * unit, unit * self.scale);
        for (frame, offset) in self.members {
            self.family
                .draw(frame, (bottom + offset) * unit, unit * self.scale);
        }
    }
}

// 00709fec, 0056201c, table relative 0165ac88.
pub(super) struct Reunion {
    portrait: Option<Portrait>,
    rows: Vec<Vec<i16>>,
    layers: Vec<(usize, Sprite)>,
    texts: [String; 3],
    /// Fiche 8 : libellé `MarketCollectionReward_Reward` (« Récompense »).
    reward: Option<String>,
    /// Fiche 9 : ligne de bonus `MessageFamilyComplete_Info` (recherche 268).
    bonus: Option<String>,
    /// Texte du gabarit placé avant l'icône inline (`+`).
    bonus_prefix: String,
    /// Icône inline `\[nn]` de la ligne de bonus (atlas `/24`, `006e1844`).
    bonus_icon: Option<(Sprite, usize, f32)>,
    /// Police `0x51a` = `1_000` (`0053f910`), commune aux fiches 8 et 9.
    bonus_face: Option<Labels>,
    pub(super) effect_ms: u64,
}
impl Reunion {
    pub(super) fn load(
        cache: &Path,
        lang: &LoadedLang,
        title: &str,
        model: &reborn_formats::tables::ElementDef,
    ) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_002.bin")).ok()?)?;
        if rows.len() != 17 {
            return None;
        }
        let mut layers = Vec::new();
        for i in [0, 1, 2, 3, 4, 11] {
            layers.push((i, Sprite::load(cache, rows[i][5], &[])?));
        }
        let fx = load_header(cache, "46_000")?;
        let effect_ms = Timeline::new(
            *fx.anims.get(2)?,
            &fx.aframes,
            fx.frames.len(),
            DEFAULT_TICK_MS,
        )?
        .cycle_ms();
        let bonus = family_bonus(lang, model);
        let bonus_icon = bonus.as_ref().and_then(|line| {
            let sprite = Sprite::load(cache, 0, &[line.icon])?;
            let advance = frame_advance(&sprite, line.icon)?;
            Some((sprite, line.icon, advance))
        });
        Some(Self {
            portrait: Portrait::load(cache, model, &rows[5]),
            rows,
            layers,
            effect_ms,
            texts: [
                lang.get("MessageFamilyComplete_Title")?.to_owned(),
                lang.get("MessageFamilyComplete_Desc")?.replace("%s", title),
                lang.get("MainContinue")?.to_owned(),
            ],
            reward: lang.get("MarketCollectionReward_Reward").map(str::to_owned),
            bonus_prefix: bonus.as_ref().map(|l| l.prefix.clone()).unwrap_or_default(),
            bonus: bonus.map(|line| line.text),
            bonus_icon,
            bonus_face: load_labels(cache, "1_000"),
        })
    }
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let r = &self.rows[i];
        let x = if i == 0 {
            r[2] as f32 * w as f32 / 960.
        } else {
            r[2] as f32 + (w - 960) as f32 / 2.
        };
        vec2(x, r[3] as f32)
    }
    pub(super) fn hit(&self, p: Vec2, w: i32) -> bool {
        let Some((_, sprite)) = self.layers.last() else {
            return false;
        };
        let f = &sprite.header.frames[self.rows[11][6] as usize];
        f.bounds
            .is_some_and(|b| fiche_hit(self.pos(11, w), b, Some(b), p))
    }
    pub(super) fn draw(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        w: i32,
    ) {
        for (i, sprite) in &self.layers {
            let r = &self.rows[*i];
            let scale = if matches!(r[5], 303 | 202) { HD } else { 1. };
            let stretch = if r[28] & 1 != 0 { w as f32 / 960. } else { 1. };
            sprite.draw(
                r[6] as usize,
                self.pos(*i, w) * unit,
                unit * scale * vec2(stretch, 1.),
            );
        }
        if let Some(portrait) = &self.portrait {
            let row = &self.rows[5];
            portrait.draw(
                self.pos(5, w) + vec2((row[5] >> 1) as f32, row[6] as f32),
                unit,
            );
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
        for (i, raw) in [6, 7, 14].into_iter().zip(&self.texts) {
            let r = &self.rows[i];
            let center = self.pos(i, w) + vec2(r[5] as f32, r[6] as f32) / 2.;
            if i != 7 {
                let Some(panel) = &hud.nursery_panel else {
                    continue;
                };
                let Some(face) = (if i == 6 {
                    Some(&panel.heading)
                } else {
                    panel.count.as_ref()
                }) else {
                    continue;
                };
                let Some(f) = face.font_with_map(screen.mapping.as_deref()) else {
                    continue;
                };
                let scale = if i == 6 {
                    (r[5] as f32 / f.line_width(raw)).min(1.)
                } else {
                    1.
                };
                text_layer(
                    screen,
                    view,
                    &face.texture,
                    &f,
                    raw,
                    center + vec2(0., baseline(&face.header, scale)),
                    scale,
                );
                continue;
            }
            let Some(text) = wrap(raw, r[5] as f32, &font) else {
                continue;
            };
            let lines = text.lines().count() as f32;
            let scale = (r[6] as f32 / (hud.line_height * lines)).min(1.);
            for (n, line) in text.lines().enumerate() {
                let y = (n as f32 - (lines - 1.) / 2.) * hud.line_height * scale;
                let origin = center + vec2(0., y + baseline(&screen.font_header, scale));
                let mut item = loading_text(&font, line, origin.to_array());
                item.scale = [scale; 2];
                screen.paint(&compose(view, &[item]), LABEL_TINT, &screen.font_atlas);
            }
        }
        // Fiches 8 et 9 : libellé `MarketCollectionReward_Reward` (`0053f500`)
        // et ligne de bonus `MessageFamilyComplete_Info` (`00791230`), police
        // `0x51a` = `1_000`, palette 1, alignement 3 (recherche 268).
        let Some(face) = &self.bonus_face else {
            return;
        };
        let Some(labels) = face.font_with_map(screen.mapping.as_deref()) else {
            return;
        };
        for (i, text) in [(8usize, &self.reward), (9, &self.bonus)] {
            let Some(text) = text.as_ref() else {
                continue;
            };
            let r = &self.rows[i];
            let center = self.pos(i, w)
                + vec2(r[5] as f32, r[6] as f32) / 2.
                + vec2(0., baseline(&face.header, 1.));
            if let Some((icons, frame, advance)) = &self.bonus_icon {
                if i == 9 {
                    inline_icon_text(
                        screen,
                        view,
                        icons,
                        *frame,
                        *advance,
                        &labels,
                        &face.texture,
                        &self.bonus_prefix,
                        text,
                        center,
                        LABEL_TINT,
                    );
                    continue;
                }
            }
            text_layer_tinted(
                screen,
                view,
                &face.texture,
                &labels,
                text,
                center,
                1.,
                LABEL_TINT,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0049ab18 : clés 798/799/800 par état `+0xec` 1/2/3, remise en pourcentage.
    #[test]
    fn hearts_start_in_center_then_alternate_and_expire() {
        let mut h = Hearts::default();
        h.advance(10, None, 2000);
        assert_eq!(h.ages, [None; 7]);
        h.advance(10, Some(10), 2000);
        assert_eq!(h.ages[3], Some(9));
        h.advance(400, Some(10), 2000);
        assert_eq!(h.ages[2], Some(360));
        h.advance(400, Some(10), 2000);
        assert_eq!(h.ages[4], Some(360));
        h.advance(3000, None, 2000);
        h.advance(1, None, 2000);
        assert_eq!(h.ages, [None; 7]);
    }

    #[test]
    fn coin_and_amount_share_integer_top() {
        let (coin, number) = gain_origins(vec2(10., 20.), 100, 128., 25.);
        assert_eq!(coin, vec2(10., 70.));
        assert_eq!(number, vec2(38., 70.));
    }

    #[test]
    fn rubbing_counts_crossings_even_with_both_ends_outside() {
        let hit = |a, b| crosses_egg(a, b, Vec2::ZERO, vec2(10., 10.));
        assert!(hit(vec2(-1., 5.), vec2(11., 5.)));
        assert!(hit(vec2(4., 12.), vec2(4., -2.)));
        assert!(!hit(vec2(-1., 11.), vec2(11., 11.)));
        assert!(!hit(vec2(-5., 1.), vec2(1., -5.)));
    }

    #[test]
    fn price_discount_follows_the_selection_state() {
        assert_eq!(discount_key(1), Some(0x31e));
        assert_eq!(discount_key(2), Some(799));
        assert_eq!(discount_key(3), Some(800));
        assert_eq!(discount_key(4), None);
        assert_eq!(price_after_discount(100, 25), 75);
        assert_eq!(price_after_discount(100, 0), 100);
    }

    // 0055e500 : boucle croissante sur l'indice de fiche. La croix de
    // fermeture (fiche 0, 19_006) est donc sous le fond (fiche 1).
    #[test]
    fn fiches_are_drawn_in_ascending_index_order() {
        assert!(FICHE_ORDER.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(FICHE_ORDER[0], 0);
        assert_eq!(FICHE_ORDER[1], 1);
    }

    // 0055e1c8 : la zone tactile d'une fiche bouton est le rectangle 0 de la
    // frame (`0078baac`) quand elle a des sous-rectangles, sinon la taille de
    // la frame (`0078b830` / `0078b868`) posée à l'origine de la fiche.
    // La croix (fiche 0, frame 49 de 28_000, aucun sous-rectangle) est donc
    // cliquable sur 627..663 x 321..357, alors que son carré rouge est dessiné
    // sur 609..645 x 303..339.
    #[test]
    fn cross_hit_zone_follows_the_button_rect_rule() {
        let origin = vec2(627., 321.);
        let bounds = Rect {
            x: -18,
            y: -18,
            w: 36,
            h: 36,
        };
        for (x, y) in [(627., 321.), (645., 339.), (663., 357.)] {
            assert!(fiche_hit(origin, bounds, None, vec2(x, y)), "{x},{y}");
        }
        for (x, y) in [(626.9, 321.), (663.1, 357.), (627., 320.9), (627., 357.1)] {
            assert!(!fiche_hit(origin, bounds, None, vec2(x, y)), "{x},{y}");
        }
        // Le bouton « déplacer » (fiche 3, frame 48) a un sous-rectangle, le
        // premier de 28_000 : (2, -1, 308, 84) à l'origine (317, 396).
        let move_bounds = Rect {
            x: 0,
            y: 0,
            w: 314,
            h: 87,
        };
        let move_rect = Some(Rect {
            x: 2,
            y: -1,
            w: 308,
            h: 84,
        });
        assert!(fiche_hit(
            vec2(317., 396.),
            move_bounds,
            move_rect,
            vec2(319., 395.)
        ));
        assert!(!fiche_hit(
            vec2(317., 396.),
            move_bounds,
            move_rect,
            vec2(318.9, 395.)
        ));
        assert!(!fiche_hit(
            vec2(317., 396.),
            move_bounds,
            move_rect,
            vec2(627.1, 395.)
        ));
    }

    // 0053f910 ne règle que l'objet police : l'icône inline (atlas /24, donc
    // 24_000) garde les couleurs de son sprite, sans la palette des textes.
    // 005e0850 cas 6 et 7 : fiche « Déplacer » (004ddc94), fiche « Enlever »
    // (004de6e0) et croix (0049e844). Les légendes 17/18 de `19_006` et 12/13
    // de `19_007` sont posées sous les fiches 7/4 et 5/2.
    #[test]
    fn la_fiche_du_rangement_suit_le_panneau() {
        assert_eq!(
            P6_BUTTONS,
            [
                (7, ObjectAction::Move),
                (4, ObjectAction::PutAway),
                (0, ObjectAction::Close),
                (3, ObjectAction::Buy)
            ]
        );
        assert_eq!(
            P7_BUTTONS,
            [
                (5, ObjectAction::Move),
                (2, ObjectAction::PutAway),
                (0, ObjectAction::Close)
            ]
        );
        // La croix reste la fiche 0 des deux panneaux, le guidage garde ses
        // deux fiches 3 et 0.
        assert_eq!(P6_BUTTONS[2].0, 0);
        assert_eq!(P7_BUTTONS[2].0, 0);
        assert_eq!(BUTTON_FICHES, [3, 0]);
    }

    #[test]
    fn inline_icons_keep_their_own_colors() {
        assert_eq!(ICON_TINT, [1.; 3]);
        assert_ne!(ICON_TINT, LABEL_TINT);
    }

    // 0053f910 cas 1 : la palette 1 vaut 0x3e088889, 0x3f169697, 0x3f49c9ca,
    // soit (34, 150, 201) — la couleur des fiches 15 et 16.
    #[test]
    fn yield_and_timer_use_palette_index_one() {
        assert_eq!(LABEL_TINT[0], 34. / 255.);
        assert_eq!(LABEL_TINT[1], 150. / 255.);
        assert_eq!(LABEL_TINT[2], 201. / 255.);
        assert_eq!(BUTTON_FICHES, [3, 0]);
        // L'icône inline n'est pas teintée par cette palette.
        assert_ne!(ICON_TINT, LABEL_TINT);
    }

    #[test]
    fn picture_animation_follows_selection_state() {
        assert_eq!(picture_animation(0, 1), Some(2));
        assert_eq!(picture_animation(0, 4), Some(2));
        assert_eq!(picture_animation(3, 2), Some(3));
        assert_eq!(picture_animation(3, 3), Some(3));
        assert_eq!(picture_animation(0, 0), None);
        assert_eq!(picture_animation(u16::MAX, 1), None);
    }

    // 005e0850 cas 6 : `+0xec + 0x5c` ; les frames 93..96 de `24_004`
    // données par le cache portent 1 à 4 empreintes pleines.
    #[test]
    fn paw_frame_follows_the_habitat_animal_count() {
        assert_eq!(paw_frame(1), 93);
        assert_eq!(paw_frame(2), 94);
        assert_eq!(paw_frame(3), 95);
        assert_eq!(paw_frame(4), 96);
        assert_eq!(PAW_FRAME_BASE, 0x5c);
    }

    /// `21_001` réduit à son type et à ses huit entiers.
    fn herite(type_: u16, ints: [u32; 8]) -> reborn_formats::tables::ElementDef {
        reborn_formats::tables::ElementDef {
            name: String::new(),
            type_,
            subtype: 0,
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
            ints,
            width: 1,
            height: 1,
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

    // 005f28ec : `MarketDecoration_Desc_Line2` avec `ints[7]` (+0x104) sur la
    // fiche 11 de 19_007. La capture de l'original montre « BONUS +1% » pour
    // `env_road` (`ints[7] = 1`), sans division par dix.
    #[test]
    fn decoration_bonus_is_the_localized_percentage_line() {
        let mut lang = LoadedLang { entries: vec![] };
        let road = herite(2, [0, 0, 0, 5, 0, 0, 0, 1]);
        assert_eq!(decoration_bonus(&lang, &road), None);
        lang.entries
            .push(("MarketDecoration_Desc_Line2".into(), "BONUS +%s%%".into()));
        assert_eq!(decoration_bonus(&lang, &road).as_deref(), Some("BONUS +1%"));
        let hive = herite(2, [0, 0, 0, 5, 0, 0, 0, 30]);
        assert_eq!(
            decoration_bonus(&lang, &hive).as_deref(),
            Some("BONUS +30%")
        );
        // Version française (`lang/22.pak_001.bin`) : les espaces du gabarit
        // sont conservés.
        lang.entries[0].1 = "BONUS + %s %%".into();
        assert_eq!(
            decoration_bonus(&lang, &hive).as_deref(),
            Some("BONUS + 30 %")
        );
        // Seule la décoration (type 2) porte la ligne.
        let habitat = herite(0, [0, 0, 0, 5, 0, 0, 0, 30]);
        assert_eq!(decoration_bonus(&lang, &habitat), None);
    }

    // 0056ee60 : la fiche 11 de P7 peint la ligne de bonus par `00542f48`
    // avec la palette 1 (`LABEL_TINT`, bleu) et la police `0x51a` (`1_000`),
    // et non en blanc avec la police des libellés `0x51f` (`1_005`).
    #[test]
    fn decoration_bonus_uses_the_blue_palette_and_the_51a_face() {
        assert_eq!(DECO_BONUS_TINT, LABEL_TINT);
        assert_ne!(DECO_BONUS_TINT, [1.; 3]);
        assert_eq!(DECO_BONUS_TINT, [34. / 255., 150. / 255., 201. / 255.]);
        assert_eq!(DECO_BONUS_FONT, "1_000");
        // Les libellés de P7 (fiches 12/13, `hud.labels`) gardent `1_005`.
        assert_ne!(DECO_BONUS_FONT, "1_005");
    }

    // 0070d970 : le montant de la fiche 9 est `ints[4]` multiplié par le
    // palier (4 → ×2, famille réunie), puis majoré du bonus de conception.
    #[test]
    fn family_bonus_amount_follows_the_tier_multiplier() {
        assert_eq!(bonus_amount(50, 4, 0), 100);
        assert_eq!(bonus_amount(50, 3, 0), 75);
        assert_eq!(bonus_amount(50, 2, 0), 62);
        assert_eq!(bonus_amount(50, 1, 0), 50);
        assert_eq!(bonus_amount(50, 4, 25), 125);
    }

    // 0072cb8c(out, lang, ms, 1, 1, 1, 1, 1) : durée localisée.
    #[test]
    fn game_time_text_keeps_the_two_day_window_in_hours() {
        let mut lang = LoadedLang { entries: vec![] };
        for (key, value) in [
            ("GameTimeDay", "jour"),
            ("GameTimeDays", "jours"),
            ("GameTimeHour", "heure"),
            ("GameTimeHours", "heures"),
            ("GameTimeMinute", "minute"),
            ("GameTimeMinutes", "minutes"),
            ("GameTimeShortSecond", "s"),
            ("GameTimeShortSeconds", "s"),
        ] {
            lang.entries.push((key.into(), value.into()));
        }
        // Une journée pile reste en heures (24 à 36 h), comme le binaire.
        assert_eq!(
            game_time_text(&lang, 86_400_000).as_deref(),
            Some("24 heures")
        );
        assert_eq!(
            game_time_text(&lang, 43_200_000).as_deref(),
            Some("12 heures")
        );
        assert_eq!(game_time_text(&lang, 3_600_000).as_deref(), Some("1 heure"));
        assert_eq!(
            game_time_text(&lang, 600_000).as_deref(),
            Some("10 minutes")
        );
        // Au-delà de deux jours, les heures de plus de midi arrondissent.
        assert_eq!(
            game_time_text(&lang, 172_800_000).as_deref(),
            Some("2 jours")
        );
        assert_eq!(
            game_time_text(&lang, 226_800_000).as_deref(),
            Some("3 jours")
        );
        // Secondes seules : libellé court, zéro de tête sous dix.
        assert_eq!(game_time_text(&lang, 30_239).as_deref(), Some("30 s"));
        assert_eq!(game_time_text(&lang, 5_000).as_deref(), Some("05 s"));
        assert_eq!(game_time_text(&lang, -1).as_deref(), Some(""));
    }

    // 0072ea74 : `MessageFamilyComplete_Info` (`+\[22]%d/%s`) sur la fiche 9.
    #[test]
    fn family_bonus_line_uses_the_lang_template() {
        let mut lang = LoadedLang { entries: vec![] };
        // `ani_sloth` de `21_001` : `ints[0] = 30239`, `ints[4] = 50`.
        let sloth = herite(0, [30_239, 29_999, 129_600_000, 50, 50, 1, 1, 0]);
        assert_eq!(family_bonus(&lang, &sloth), None);
        lang.entries
            .push(("MessageFamilyComplete_Info".into(), "+\\[22]%d/%s".into()));
        // Sans les libellés de durée, pas de ligne : aucun repli.
        assert_eq!(family_bonus(&lang, &sloth), None);
        lang.entries
            .push(("GameTimeShortSeconds".into(), "s".into()));
        let line = family_bonus(&lang, &sloth).unwrap();
        assert_eq!(line.icon, 22);
        assert_eq!(line.prefix, "+");
        // 0070d970(sloth, 4) = 100 ; 0072cb8c(30239 ms) = « 30 s ».
        assert_eq!(line.text, "100/30 s");
        // Version anglaise de `22.pak_000.bin` : une journée donne « 1 day ».
        lang.entries.clear();
        for (key, value) in [
            ("MessageFamilyComplete_Info", "+\\[22]%d/%s"),
            ("GameTimeHour", "hour"),
            ("GameTimeHours", "hours"),
            ("GameTimeDay", "day"),
            ("GameTimeDays", "days"),
        ] {
            lang.entries.push((key.into(), value.into()));
        }
        let parent = herite(0, [86_400_000, 3_600_000, 129_600_000, 50, 50, 1, 1, 0]);
        assert_eq!(family_bonus(&lang, &parent).unwrap().text, "100/24 hours");
    }

    #[test]
    fn species_label_is_the_localized_element_name() {
        let mut lang = LoadedLang { entries: vec![] };
        assert_eq!(species_label(&lang, "ElementName_Ani_Sloth"), None);
        lang.entries
            .push(("ElementName_Ani_Sloth".into(), "Sloth".into()));
        let label = species_label(&lang, "ElementName_Ani_Sloth").unwrap();
        assert_eq!(label, "Sloth");
    }

    // 00572d74 → 006717d8 → 0072cb8c : pendant l'incubation, la fiche 13
    // affiche le temps restant du nid, dans le format du minuteur de P30.
    #[test]
    fn incubation_shows_the_remaining_nest_time() {
        use reborn_formats::breeding::NurserySlot;
        let slot = NurserySlot {
            species: "ani_sloth".into(),
            baby_id: 4_000,
            parent_a: 60_000,
            parent_b: 36_000,
            flag: 0,
            timer_or_value: 0,
            kind: 1,
            state: NEST_INCUBATION,
        };
        // 006717d8 : (début − maintenant) + première durée, état 2 seulement.
        let remaining = nest_remaining(&slot, 4_000);
        assert_eq!(remaining, 60_000);
        assert_eq!(
            format_timer(remaining, Some("s"), Some("secs")).as_deref(),
            Some("1:00")
        );
        assert_eq!(
            format_timer(nest_remaining(&slot, 63_000), Some("s"), Some("secs")).as_deref(),
            Some("01 s")
        );
        // Un nid prêt (état 3) ajoute la seconde durée de 21_001.
        let ready = NurserySlot {
            state: NEST_READY,
            ..slot.clone()
        };
        assert_eq!(nest_remaining(&ready, 4_000), 96_000);
    }

    #[test]
    fn action_label_follows_habitat_state() {
        let text = ButtonLabels {
            buy: "Trouver amie",
            ready: "Bébé prêt",
            breeding: "Élevage en cours",
            recover: "Récupérer bébé",
            complete: "Bébé :",
        };
        assert_eq!(action_label(1, None, &text), "Trouver amie");
        assert_eq!(action_label(2, None, &text), "Bébé :");
        assert_eq!(action_label(3, None, &text), "Bébé :");
        assert_eq!(action_label(4, None, &text), "Trouver amie");
        assert_eq!(action_label(2, Some(NEST_READY), &text), "Bébé prêt");
        assert_eq!(
            action_label(3, Some(NEST_INCUBATION), &text),
            "Élevage en cours"
        );
        assert_eq!(action_label(2, Some(NEST_EXPIRED), &text), "Récupérer bébé");
        // État 1 : la fiche 12 garde l'achat même si un œuf est au nid.
        assert_eq!(
            action_label(1, Some(NEST_INCUBATION), &text),
            "Trouver amie"
        );
        assert_eq!(GUIDE6_SELECTION_STATE, 2);
    }

    #[test]
    fn amounts_use_localized_thresholds() {
        let mut lang = LoadedLang { entries: vec![] };
        assert_eq!(amount(&lang, 50).as_deref(), Some("50"));
        assert!(amount(&lang, 1_000).is_none());
        lang.entries
            .push(("MainNumberSeperator1000".into(), String::new()));
        lang.entries
            .push(("MainNumberSeperator10000".into(), "SPACE".into()));
        assert_eq!(amount(&lang, 1_000).as_deref(), Some("1000"));
        assert_eq!(amount(&lang, 1_234_567).as_deref(), Some("1 234 567"));
    }

    #[test]
    fn timer_icon_is_read_from_language_template() {
        let mut lang = LoadedLang {
            entries: vec![("MessageContextButtonTimer".into(), "\\[183]%s".into())],
        };
        assert_eq!(timer_icon_frame(&lang), Some(183));
        lang.entries[0].1 = "No icon".into();
        assert_eq!(timer_icon_frame(&lang), None);
        lang.entries.clear();
        assert_eq!(timer_icon_frame(&lang), None);
    }

    #[test]
    fn timer_format_matches_the_native_branches() {
        let fr = (Some("s"), Some("s"));
        assert_eq!(format_timer(0, fr.0, fr.1).as_deref(), Some("00 s"));
        assert_eq!(format_timer(1_000, fr.0, fr.1).as_deref(), Some("01 s"));
        assert_eq!(format_timer(30_239, fr.0, fr.1).as_deref(), Some("30 s"));
        assert_eq!(format_timer(5_000, fr.0, fr.1).as_deref(), Some("05 s"));
        assert_eq!(format_timer(60_000, fr.0, fr.1).as_deref(), Some("1:00"));
        assert_eq!(format_timer(65_000, fr.0, fr.1).as_deref(), Some("1:05"));
        assert_eq!(
            format_timer(3_661_000, fr.0, fr.1).as_deref(),
            Some("1:01:01")
        );
        assert_eq!(
            format_timer(3_600_000, fr.0, fr.1).as_deref(),
            Some("1:00:00")
        );
        assert_eq!(
            format_timer(129_600_000, fr.0, fr.1).as_deref(),
            Some("36:00:00")
        );
        let en = (Some("sec"), Some("secs"));
        assert_eq!(format_timer(1_000, en.0, en.1).as_deref(), Some("01 sec"));
        assert_eq!(format_timer(30_239, en.0, en.1).as_deref(), Some("30 secs"));
        // U017 : clé absente masquée, sans repli anglais.
        assert_eq!(format_timer(30_239, None, None), None);
        // Au-delà d'une minute, aucune clé de libellé n'est utilisée.
        assert_eq!(format_timer(65_000, None, None).as_deref(), Some("1:05"));
    }

    #[test]
    fn remaining_time_updates_with_injected_now() {
        let mut lang = LoadedLang {
            entries: vec![("MessageContextButtonTimer".into(), "\\[183]%s".into())],
        };
        assert_eq!(timer_icon_frame(&lang), Some(183));
        let duration = 30_239;
        let start = 100_000;
        let at = |now_ms: i64| {
            let remaining = reborn_core::breeding::production_remaining_ms(duration, start, now_ms);
            (remaining, format_timer(remaining, Some("s"), Some("s")))
        };
        assert_eq!(at(start).1.as_deref(), Some("30 s"));
        assert_eq!(at(start + 15_239).1.as_deref(), Some("15 s"));
        assert_eq!(at(start + duration).0, 0);
        lang.entries.clear();
    }
}
