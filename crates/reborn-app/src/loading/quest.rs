//! Bulle orange de quête au-dessus du personnage (acteur du circuit QuestNPC).
//!
//! Sources Ghidra (`~/tmp/reborn-exports/all.txt`), résumées dans
//! `research/137-suite-apres-dialogue-3.md` :
//!
//! - `0071e1f8`, le constructeur des acteurs que `006cc45c` crée, appelle le
//!   slot `+0xd0` de la table `01934c40` (`0071e3bc`) : le sprite `+0x128` est
//!   pris dans `/24` entrée 4 (`24_004`, `006e1844`), puis `0085664c(sprite,
//!   0x30, 0, 0)` arme l'animation **48** ;
//! - `0071eae8` (appelé par `006cc798`) cherche, pour chaque acteur, la
//!   définition de quête dont le champ `+0x104` vaut le numéro d'acteur
//!   `+0x340` (`006cc45c` écrit ce numéro, 0..11 comme `006cd5c8` qui indexe
//!   une table de douze entrées par le même champ). Quête en attente
//!   (`+0x52` non nul) → `+0x2a6 = 1`, sinon `+0x2a6 = 0` et `+0x2a7 = 1` ;
//! - `0071e6bc` (slot `+0x80` de `01934c40`, la surcharge du QuestNPC, absente
//!   du dump mais lue dans `.rela.dyn` et déassemblée) est le vrai dessin :
//!   il sort si `+0x128` est nul ou si l'entier 16 bits `+0x2a6` vaut 0 ou
//!   dépasse `0xff` (c'est-à-dire bulle éteinte ou déjà servie), pose le
//!   sprite `+0x128` au point projeté de l'acteur **échelle 1,0**, écrit
//!   l'alpha par `008565f4`, blitte `00856964`, puis blitte **l'icône de la
//!   quête** : ressource `/34` entrée 1 (`34_001`), animation `+0x358`
//!   (`= définition +0xf0`, `0071eae8` ; `0x42` si nul), au point
//!   `(x, y − trunc(0,5 × hauteur de l'image 70))` (`0078b868`), échelle 1,0 ;
//! - `0073cb08` rend 1 quand le doigt est dans le rectangle de ce même sprite
//!   (`005522d0` le consulte pour désigner l'élément sous le curseur) ;
//! - `0071f160` sert le clic : `006c89b0(gestionnaire, +0x344, 1, 0)` ouvre la
//!   présentation P24 de la quête (titre et introduction, research/148), puis
//!   `004973e0(UI, 9)` ;
//! - `00499958(UI, numéro d'acteur)`, action ponctuelle du pas `006f611c` :
//!   `0071ed54` deux fois puis `0071b7fc` arrêtent l'acteur ciblé, et
//!   `008699d4` pose la caméra sur lui (`y − (DAT_0198695c >> 2) / zoom`,
//!   `DAT_0198695c = 640`, donc 160 divisé par l'échelle).
//!
//! Le dessin se fait dans le dessin de l'acteur (`village.rs`), au moment où
//! `00551f60` appelle le slot `+0x60` (corps) puis le slot `+0x80` (bulle) du
//! même élément : la bulle suit donc l'acteur dans la liste triée.
use super::super::Sprite;
use super::*;
use reborn_formats::quests::{QuestDef, TaskDef};
use std::path::Path;

/// `006e1844(gestionnaire, "/24", 4)` : la ressource `24_004`.
pub(in crate::loading) const SHEET: u16 = 4;

/// Clé interne de la carte `sheets` de `village.rs` pour `24_004` :
/// `sprite_archive` ne sait pas désigner l'archive 24 (46 + 2·seau).
pub(in crate::loading) const SHEET_KEY: u16 = u16::MAX;

/// `0085664c(sprite, 0x30, 0, 0)` : animation 48 de `24_004`, une seule
/// image (image 70, bornes −42, −100, 85 × 104 : la bulle est ancrée 100 px
/// au-dessus du point de l'acteur).
pub(in crate::loading) const ANIMATION: usize = 0x30;

/// `008565e4(0x3f800000, sprite)` : échelle fixe 1,0, sans le zoom du corps.
pub(in crate::loading) const SCALE: f32 = 1.;

/// `0071eae8` borne les numéros d'acteur à douze (`006cd5c8` : table
/// `01671fe0` de douze entrées, repli `0x1f` au-delà).
pub(in crate::loading) const ACTORS: u32 = 12;

/// `006e1844(gestionnaire, "/34", 1)` : l'icône de la quête, `34_001`.
pub(in crate::loading) const ICON_SHEET: u16 = 1;

/// Clé interne de la carte `sheets` de `village.rs` pour `34_001`.
pub(in crate::loading) const ICON_SHEET_KEY: u16 = u16::MAX - 1;

/// `0071e6bc` : une animation d'icône nulle est remplacée par `0x42` (66).
pub(in crate::loading) const ICON_FALLBACK: u32 = 0x42;

/// `0071e6bc` (ELF `0x61e79c`–`0x61e7c4`) : la bulle et son icône ne sont pas
/// posées au seul point projeté de l'acteur. Après `0073c1b0`, le dessin du
/// QuestNPC appelle `0078baac(corps, image courante, 0, &rect)` et ajoute en
/// `y` le **`y` du premier rectangle de l'image du corps** multiplié par la
/// projection du monde (`DAT_019ac320 + 0x38` × `UI+0x11e50`), c'est-à-dire
/// par le zoom du monde **sans** le 0,75 que `0071c050` réserve au corps :
///
/// ```text
/// 61e79c  bl 0078baac            ; rect 0 de l'image courante du corps
/// 61e7b0  ldur s0, [x29, #-0x4c] ; rect.y
/// 61e7b4  fmul s1, s10, s11      ; monde × zoom (sans 0,75)
/// 61e7bc  scvtf s0, s0
/// 61e7c0  fmul s0, s1, s0
/// 61e7c4  fadd s9, s9, s0        ; s9 = y rendue par 0073c1b0
/// ```
///
/// `world` est le produit `monde × zoom` déjà employé par la projection ;
/// `body_rect_y` est négatif (haut de l'image du corps, ex. −74 pour Sid).
#[cfg_attr(not(test), allow(dead_code))]
pub(in crate::loading) fn marker_lift(body_rect_y: i32, world: f32) -> f32 {
    body_rect_y as f32 * world
}

/// `00499958` : la caméra se pose sur l'acteur, `DAT_0198695c >> 2` (640 / 4
/// = 160) divisé par l'échelle au-dessus de son point.
pub(in crate::loading) const FOCUS_LIFT: i32 = 640 >> 2;

/// `0073cb08` : le doigt doit tomber dans le rectangle de la bulle, bornes
/// comprises (`local_58 <= x && x <= local_50 && local_54 <= y && y <= local_4c`).
pub(in crate::loading) fn inside(rect: [f32; 4], x: f32, y: f32) -> bool {
    let [left, top, width, height] = rect;
    left <= x && x <= left + width && top <= y && y <= top + height
}

/// Numéro d'acteur QuestNPC qui porte la bulle de cette quête : le champ
/// `+0x104` de la définition, comparé au `+0x340` de l'acteur par `0071eae8`.
/// C'est le champ `intro_flag` de `21_003` (les entiers de la définition sont
/// rangés `a` `+0xf0`, `b` `+0xf4`, récompenses `+0xf8`/`+0xfc`/`+0x100`,
/// `intro_flag` `+0x104`, `quest_id` `+0x108`).
pub(in crate::loading) fn carrier(def: &QuestDef) -> Option<u32> {
    (def.intro_flag < ACTORS).then_some(def.intro_flag)
}

/// Quête offerte : l'acteur qui porte la bulle et l'animation de son icône
/// (`+0x358`, posé par `0071eae8` depuis le champ `+0xf0` de la définition).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::loading) struct Offer {
    pub actor: u32,
    pub icon: u32,
}

pub(in crate::loading) fn offer(def: &QuestDef) -> Option<Offer> {
    Some(Offer {
        actor: carrier(def)?,
        icon: if def.a == 0 { ICON_FALLBACK } else { def.a },
    })
}

// 006f4ae8, 004e5064 et 006c89b0. Même définition, deux surfaces.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Phase {
    Intro,
    Tasks,
}

/// `006c7be0` → `006c89b0(gestionnaire, +0x344, 0, 0)` : la présentation s'ouvre
/// au retour au village, la file P55 finie.
pub(super) const OFFER_PHASE: Phase = Phase::Intro;

/// `0071f160` → `006c89b0(gestionnaire, +0x344, 1, 0)` : le clic sur la bulle
/// réentre avec l'autre phase.
pub(super) const CLICK_PHASE: Phase = Phase::Tasks;

struct Picture {
    sprite: Sprite,
    frame: usize,
}

impl Picture {
    fn load(cache: &Path, row: &[i16]) -> Option<Self> {
        if row.len() != 30 || row[0] != 1 || row[7] != -1 {
            return None;
        }
        let frame = usize::try_from(row[6]).ok()?;
        let sprite = Sprite::load(cache, row[5], &[frame])?;
        Some(Self { sprite, frame })
    }

    // 0078b830 et 0078b868, image de la fiche 13 de P8.
    fn half_size(&self) -> Option<Vec2> {
        let b = self.sprite.header.frames[self.frame].bounds?;
        Some(vec2(f32::from(b.w >> 1), f32::from(b.h >> 1)))
    }

    // 0078baac, index de rectangle 0.
    fn first_rect(&self) -> Option<reborn_formats::bsprite::Rect> {
        let header = &self.sprite.header;
        if header.frames[self.frame].rect_count == 0 {
            return None;
        }
        let start = header.frames[..self.frame]
            .iter()
            .map(|f| usize::from(f.rect_count))
            .sum::<usize>();
        header.rects.get(start).copied()
    }

    // 00543434, module -1, centrage 1 et multiplicateur 1.
    fn draw_icon(&self, center: Vec2, zone: &[i16], unit: Vec2) {
        let Some(bounds) = self.sprite.header.frames[self.frame].bounds else {
            return;
        };
        let scale = 1_f32
            .min(f32::from(zone[5]) / f32::from(bounds.w))
            .min(f32::from(zone[6]) / f32::from(bounds.h));
        let shift = |x: i16, w: u16| {
            if x < 0 {
                -f32::from(x) - f32::from(w >> 1)
            } else {
                f32::from(x) + f32::from(w >> 1)
            }
        };
        // 0078baac renvoie un rectangle nul si le compte vaut zéro.
        let delta = self
            .first_rect()
            .map_or(Vec2::ZERO, |r| vec2(shift(r.x, r.w), shift(r.y, r.h)));
        self.sprite
            .draw(self.frame, (center + delta * scale) * unit, unit * scale);
    }

    fn draw(&self, pos: Vec2, unit: Vec2) {
        self.sprite.draw(self.frame, pos * unit, unit);
    }
}

// 005536bc : les enfants partagent le déplacement de leur parent.
// P24 et P8 sont en profil paysage, hauteur logique constante 640.
fn origin(rows: &[Vec<i16>], index: usize, width: i32) -> Option<Vec2> {
    let r = rows.get(index)?;
    let parent = match r[0] {
        1 => r[27],
        7 => r[11],
        _ => return None,
    };
    let root = if parent > 0 {
        rows.iter().find(|row| row[1] == parent)?
    } else {
        r
    };
    let flags = match root[0] {
        1 => root[26],
        7 => root[10],
        _ => return None,
    };
    let x = i32::from(root[2]);
    let dx = if flags & 1 != 0 {
        x * width / 960 - x
    } else if flags & 2 != 0 {
        width - 960
    } else {
        0
    };
    Some(vec2((i32::from(r[2]) + dx) as f32, f32::from(r[3])))
}

struct Caption {
    labels: Labels,
    height: i32,
    leading: i32,
}

impl Caption {
    // 0053f910 et table UI+1cf8, recherche 76. Les atlas latins ont le
    // même ordre de glyphes que 1_000 (chargement du HUD).
    fn load(
        cache: &Path,
        name: &str,
        text: &str,
        width: i16,
        mapping: &[Option<u32>],
    ) -> Option<Self> {
        let header = load_header(cache, name)?;
        if header.frames.len() != mapping.len() {
            return None;
        }
        let (advances, _) = font_metrics(&header);
        let texture = load_font_texture(&cache.join(format!("textures/{name}.png")), &header)?;
        let labels = Labels {
            header,
            texture,
            advances,
            texts: Vec::new(),
        };
        let font = labels.font_with_map(Some(mapping))?;
        validate(text, &font, &labels.header)?;
        let content = super::super::wrap(text, width as f32, &font)?;
        let start = labels.header.frames.first()?.first_fmodule as usize;
        let marks = labels.header.fmodules.get(start..start + 3)?;
        let height = i32::from(marks[1].y) - i32::from(marks[0].y);
        let leading = i32::from(marks[2].y) - i32::from(marks[1].y);
        Some(Self {
            labels: Labels {
                texts: vec![content],
                ..labels
            },
            height,
            leading,
        })
    }

    fn block(&self) -> i32 {
        (self.height + self.leading) * self.labels.texts[0].lines().count() as i32 - self.leading
    }

    fn paint(&self, screen: &LoadingScreen, view: Viewport, center: Vec2, style: Style) {
        let Some(font) = self.labels.font_with_map(screen.mapping.as_deref()) else {
            return;
        };
        let mark = center
            + vec2(
                0.,
                baseline(&self.labels.header, 1.) - ((self.block() - self.height) / 2) as f32,
            );
        if style == Style::Task {
            let item = loading_text(&font, &self.labels.texts[0], mark.to_array());
            screen.paint(&compose(view, &[item]), style.tint(), &self.labels.texture);
        } else {
            // 00542d64 (titre de P24), 00543028 (corps de P24) et 005e0050
            // (bouton) : 0078e550(0,0,0, police) puis 0053f500 à (x+1, y+1)
            // avec alpha × 0,3333 avant la palette 0 et le texte à (x, y).
            text_layer(
                screen,
                view,
                &self.labels.texture,
                &font,
                &self.labels.texts[0],
                mark,
                1.,
            );
        }
    }
}

// 0053f910 cas 0 et 1, UI+11fe8 nul. Tous les textes de P24 et P8 posent
// l'ombre noire de 00542d64 / 00543028 / 005e0050 (0078e550(0,0,0), copie à
// +1,+1, alpha × 0,3333) ; seule la variante 1 des libellés de tâches
// (006ce860, `Task`) reste sans ombre.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Plain,
    Button,
    Task,
}

impl Style {
    fn tint(self) -> [f32; 3] {
        match self {
            Self::Plain | Self::Button => [1.; 3],
            Self::Task => [34. / 255., 150. / 255., 201. / 255.],
        }
    }
}

struct Objective {
    icon: Picture,
    description: Caption,
    counter: Caption,
}

struct TaskList {
    frame: Picture,
    objectives: Vec<Objective>,
}

pub(super) struct Panel {
    phase: Phase,
    rows: Vec<Vec<i16>>,
    images: Vec<(usize, Picture)>,
    captions: Vec<(usize, Caption)>,
    list: Option<TaskList>,
    zone: usize,
}

impl Panel {
    pub(super) fn load(
        cache: &Path,
        lang: &LoadedLang,
        def: &QuestDef,
        phase: Phase,
    ) -> Option<Self> {
        // 005e0850 cas 24 et 8 : +b1c indexe 0165b5b0. Seul le profil
        // initial (acteur 0, village standard) est couvert ici.
        if def.intro_flag != 0 {
            return None;
        }
        let (file, count, zone) = match phase {
            Phase::Intro => ("19_024.bin", 5, 3),
            Phase::Tasks => ("19_008.bin", 23, 1),
        };
        let mut rows = super::super::records(&std::fs::read(cache.join("blobs").join(file)).ok()?)?;
        if rows.len() != count || rows[zone][0] != 1 || rows[zone][9] != 1 || rows[zone][28] != 0 {
            return None;
        }
        let map = std::fs::read_to_string(cache.join("fonts/glyph-map.json")).ok()?;
        let mapping = glyph_mapping(&map, FONT_ATLAS)?;
        let mut images = Vec::new();
        let mut captions = Vec::new();
        let mut list = None;
        match phase {
            Phase::Intro => {
                // 005e19a0 : 0165b5b0[0] dans la fiche 0, rappel de la 3.
                rows[0][6] = 0;
                for i in [0, 1, 3] {
                    images.push((i, Picture::load(cache, &rows[i])?));
                }
                if rows[2][0] != 7 || rows[4][0] != 7 || rows[2][7] != 1 || rows[4][7] != 1 {
                    return None;
                }
                // 00561a64 cas 2 : +90 → UI+b10, +78 → UI+3a8.
                let title = Caption::load(
                    cache,
                    "1_003",
                    lang.get(&def.loc_title)?,
                    rows[2][5],
                    &mapping,
                )?;
                if title.labels.texts[0].lines().count() > 2 {
                    return None;
                }
                let body = Caption::load(
                    cache,
                    "1_000",
                    lang.get(&def.loc_intro)?,
                    rows[2][5],
                    &mapping,
                )?;
                // 005670d4, clé à 016607ad, 005e0050.
                let accept = Caption::load(
                    cache,
                    "1_002",
                    lang.get("Quest_AcceptBTN")?,
                    rows[4][5],
                    &mapping,
                )?;
                captions.extend([(2, title), (2, body), (4, accept)]);
            }
            Phase::Tasks => {
                // 005e0850 cas 8 : fond et fermeture. 006c89b0 choisit
                // 4/6/8 suivant les trois emplacements non vides.
                let base = match def.tasks.len() {
                    1 => 8,
                    2 => 6,
                    3 => 4,
                    _ => return None,
                };
                rows[2][6] = 0x2a;
                rows[0][6] = 0;
                for i in [0, 1, 2, base] {
                    images.push((i, Picture::load(cache, &rows[i])?));
                }
                // 00561d64, 00569cc0 → 006ce050 : titre de la fiche 10.
                let title = Caption::load(
                    cache,
                    "1_003",
                    lang.get(&def.loc_title)?,
                    rows[10][5],
                    &mapping,
                )?;
                if title.labels.texts[0].lines().count() > 2 {
                    return None;
                }
                captions.push((10, title));
                let tasks = reborn_formats::quests::parse_tasks(
                    &std::fs::read(cache.join("tables/21_004.bin")).ok()?,
                )?;
                list = TaskList::load(cache, lang, def, &tasks, &rows, &mapping);
                if list.is_none() {
                    eprintln!("U038 : branche de tâches de 006ce860 non couverte.");
                }
            }
        }
        Some(Self {
            phase,
            rows,
            images,
            captions,
            zone,
            list,
        })
    }

    pub(super) fn phase(&self) -> Phase {
        self.phase
    }

    // 0055e1c8 → 006642c0, T1 active. Alignement 3 sur la frame
    // ou 0x14 sur le premier rectangle interne, marge 5 >> 1.
    pub(super) fn hit(&self, p: Vec2, width: i32) -> bool {
        let Some(pos) = origin(&self.rows, self.zone, width) else {
            return false;
        };
        let Some((_, image)) = self.images.iter().find(|(i, _)| *i == self.zone) else {
            return false;
        };
        let header = &image.sprite.header;
        let frame = &header.frames[image.frame];
        if frame.rect_count == 0 {
            return frame.bounds.is_some_and(|b| {
                reborn_core::tutorial::placement_button_hit(
                    pos.to_array(),
                    [b.w.into(), b.h.into()],
                    p.to_array(),
                )
            });
        }
        image.first_rect().is_some_and(|r| {
            inside(
                [
                    pos.x + f32::from(r.x) - 2.,
                    pos.y + f32::from(r.y) - 2.,
                    f32::from(r.w) + 4.,
                    f32::from(r.h) + 4.,
                ],
                p.x,
                p.y,
            )
        })
    }

    pub(super) fn draw(&self, screen: &LoadingScreen, view: Viewport, unit: Vec2, width: i32) {
        // 0055e500 : ordre des fiches de la table, sans effacer le village.
        for i in 0..self.rows.len() {
            let Some(pos) = origin(&self.rows, i, width) else {
                continue;
            };
            for (_, image) in self.images.iter().filter(|(index, _)| *index == i) {
                image.draw(pos, unit);
            }
            let row = &self.rows[i];
            if row[0] != 7 {
                continue;
            }
            let center = pos + vec2((row[5] >> 1) as f32, (row[6] >> 1) as f32);
            if self.phase == Phase::Tasks && i == 11 {
                // 00569a10 : origine et pas vertical de 006ce6b0.
                if let Some(list) = &self.list {
                    list.draw(screen, view, unit, &self.rows, pos);
                }
            } else if self.phase == Phase::Intro && i == 2 {
                // 0058997c : titre 0x11 au sommet du bloc puis corps
                // 0x01 à la ligne suivante, séparés de 32 unités.
                let title = &self.captions[0].1;
                let body = &self.captions[1].1;
                let step = title.block() + 32;
                let top = center.y - ((step + body.block()) >> 1) as f32;
                title.paint(
                    screen,
                    view,
                    vec2(center.x, top + (title.block() >> 1) as f32),
                    Style::Plain,
                );
                body.paint(
                    screen,
                    view,
                    vec2(center.x, top + step as f32 + (body.block() >> 1) as f32),
                    Style::Plain,
                );
            } else {
                for (_, label) in self.captions.iter().filter(|(index, _)| *index == i) {
                    label.paint(
                        screen,
                        view,
                        center,
                        if self.phase == Phase::Intro {
                            Style::Button
                        } else {
                            Style::Plain
                        },
                    );
                }
            }
        }
    }
}

// 00569a10 → 006ce6b0 → 006ce860, branche du premier élevage,
// monde standard, profil neuf. Voir research/148 pour les gardes.
impl TaskList {
    fn load(
        cache: &Path,
        lang: &LoadedLang,
        def: &QuestDef,
        tasks: &[TaskDef],
        rows: &[Vec<i16>],
        mapping: &[Option<u32>],
    ) -> Option<Self> {
        let frame = Picture::load(cache, &rows[13])?;
        frame.half_size()?;
        let mut objectives = Vec::new();
        for key in &def.tasks {
            let task = tasks.iter().find(|t| t.name == *key)?;
            // 006c9af0 : compteurs initialisés par création. Le profil de
            // sortie n'a encore déclenché aucun des événements 10 et 11.
            if !matches!(task.kind, 10 | 11)
                || task.c == 0
                || task.d != 0
                || task.e != 0
                || task.f0 != 2
            {
                return None;
            }
            // 006ce860 : icône (+78) /34 entrée 1, animation à t=0,
            // centrée dans la zone 18 par 00543434.
            let icon = sprite_icon(cache, task.a)?;
            let raw = lang.get(&task.loc_key)?;
            let description = Caption::load(cache, "1_000", raw, rows[17][5], mapping)?;
            if description.labels.texts[0].lines().count() != 1 {
                return None;
            }
            let counter = Caption::load(
                cache,
                "1_000",
                &format!("{} / {}", 0, task.c),
                rows[17][5],
                mapping,
            )?;
            objectives.push(Objective {
                icon,
                description,
                counter,
            });
        }
        Some(Self { frame, objectives })
    }
    fn draw(
        &self,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        rows: &[Vec<i16>],
        start: Vec2,
    ) {
        let Some(half) = self.frame.half_size() else {
            return;
        };
        let step = rows[12][3] - rows[11][3];
        let offset = |i: usize| vec2(f32::from(rows[i][2]), f32::from(rows[i][3]));
        let middle =
            |i: usize| offset(i) + vec2((rows[i][5] >> 1) as f32, (rows[i][6] >> 1) as f32);
        for (i, obj) in self.objectives.iter().enumerate() {
            let top = start + vec2(0., i as f32 * f32::from(step));
            let pivot = top + half;
            self.frame.draw(pivot, unit);
            let relative = pivot - offset(13);
            // 006ce860, fiche 18, pictogramme de tâche.
            obj.icon.draw_icon(relative + middle(18), &rows[18], unit);
            let center = relative + middle(17);
            // 006cfa08 : local_170 (compteur), puis local_110 (libellé).
            let y = center.y - ((obj.counter.block() + obj.description.block() + 9) >> 1) as f32;
            obj.counter.paint(
                screen,
                view,
                vec2(center.x, y + (obj.counter.block() >> 1) as f32),
                Style::Task,
            );
            obj.description.paint(
                screen,
                view,
                vec2(
                    center.x,
                    y + (obj.counter.block() + 9 + (obj.description.block() >> 1)) as f32,
                ),
                Style::Task,
            );
        }
    }
}

fn sprite_icon(cache: &Path, index: u32) -> Option<Picture> {
    // 006ce860 : DAT_0165ceb0, entrée 1. 0078b9a0 renvoie la frame
    // de l'animation et 00543434 l'ajuste à la fiche 18.
    let header = load_header(cache, "34_001")?;
    let anim = header.anims.get(index as usize)?;
    if anim.aframe_count == 0 {
        return None;
    }
    let af = header.aframes.get(anim.first_aframe as usize)?;
    let frame = aframe_index(af);
    let pivot = header.frames.get(frame)?.bounds?;
    if pivot.w == 0 || pivot.h == 0 || af.flags & 0x3c != 0 {
        return None;
    }
    let texture = load_texture(&cache.join("textures/34_001.png"))?;
    let extra_flags = reborn_formats::bsprite::parse_bsprite_extra_flags(
        &std::fs::read(cache.join("meta/34_001.bin")).ok()?,
    )?;
    Some(Picture {
        sprite: Sprite {
            texture,
            header,
            extra_flags,
        },
        frame,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_and_caption_follow_the_parent_in_wide_mode() {
        let mut parent = vec![0; 30];
        parent[0] = 1;
        parent[1] = 14;
        parent[2] = 580;
        parent[26] = 5;
        let mut button = vec![0; 30];
        button[0] = 1;
        button[2] = 610;
        button[3] = 474;
        button[27] = 14;
        let mut caption = vec![0; 16];
        caption[0] = 7;
        caption[2] = 470;
        caption[11] = 14;
        let rows = [parent, button, caption];
        assert_eq!(origin(&rows, 1, 960), Some(vec2(610., 474.)));
        assert_eq!(origin(&rows, 1, 1137), Some(vec2(716., 474.)));
        assert_eq!(origin(&rows, 2, 1137), Some(vec2(576., 0.)));
        assert_eq!(origin(&rows[1..], 0, 1137), None);
    }

    fn def(intro_flag: u32) -> QuestDef {
        QuestDef {
            name: "Breeding1".to_owned(),
            a: 36,
            b: 0,
            prereqs: Vec::new(),
            tasks: Vec::new(),
            reward_a: 1000,
            reward_b: 0,
            reward_c: 5,
            entity: String::new(),
            loc_intro: "Quest_Intro_Breeding1".to_owned(),
            intro_flag,
            loc_title: "Quest_Title_Breeding1".to_owned(),
            loc_hint: "Quest_Hint_Breeding1".to_owned(),
            loc_end: "Quest_End_Breeding1".to_owned(),
            quest_id: 23287,
            condition: "0_Always".to_owned(),
            flags: [1; 4],
            extra_u16: Vec::new(),
            tail: [0; 2],
        }
    }

    /// `0071eae8` et `0071e6bc` : porteur = champ `+0x104`, icône = champ
    /// `+0xf0` de la définition, `0x42` quand il est nul.
    #[test]
    fn the_offer_carries_the_actor_and_the_icon_animation() {
        let breeding = def(0);
        assert_eq!(breeding.a, 36);
        assert_eq!(offer(&breeding), Some(Offer { actor: 0, icon: 36 }));
        let mut empty = def(0);
        empty.a = 0;
        assert_eq!(
            offer(&empty),
            Some(Offer {
                actor: 0,
                icon: ICON_FALLBACK
            })
        );
        assert_eq!(offer(&def(12)), None);
    }

    /// `0071eae8` : le porteur est le champ `+0x104` de la définition.
    #[test]
    fn the_carrier_is_the_definition_field() {
        assert_eq!(carrier(&def(0)), Some(0));
        assert_eq!(carrier(&def(11)), Some(11));
        // `006cd5c8` refuse au-delà de douze acteurs.
        assert_eq!(carrier(&def(12)), None);
        assert_eq!(carrier(&def(0x1f)), None);
    }

    /// `0071e3bc` et `0073c2bc` : ressource `/24` entrée 4, animation 48,
    /// échelle 1,0 (le corps du marcheur garde son 0,75, `0071c050`).
    #[test]
    fn the_bubble_sprite_is_the_one_0071e3bc_builds() {
        assert_eq!(SHEET, 4);
        assert_eq!(ANIMATION, 48);
        assert_eq!(SCALE, 1.);
    }

    /// `0071e6bc` : la bulle est levée de `rect.y × monde × zoom`, sans le
    /// 0,75 du corps. Sid (`46_005`) arrêté : frame 41, rect 0 `(−17, −74,
    /// 29, 79)`.
    #[test]
    fn the_bubble_is_lifted_by_the_body_rect() {
        assert_eq!(marker_lift(-74, 1.884), -74. * 1.884);
        assert_eq!(marker_lift(0, 1.884), 0.);
        // 139 px plus haut que le point de l'acteur au zoom 1,884.
        assert!((marker_lift(-74, 1.884) - (-139.416)).abs() < 1e-2);
    }

    /// `006c7be0` et `0071f160` : les deux entrées de `006c89b0` ne donnent pas
    /// la même phase. Le retour au village ouvre la présentation (0), le clic
    /// sur la bulle entre dans les tâches (1).
    #[test]
    fn the_offer_opens_the_intro_and_the_click_the_tasks() {
        assert_eq!(OFFER_PHASE, Phase::Intro);
        assert_eq!(CLICK_PHASE, Phase::Tasks);
        assert_ne!(OFFER_PHASE, CLICK_PHASE);
    }

    /// `0073cb08` : bornes comprises, comme le test du binaire.
    #[test]
    fn the_click_test_includes_the_bounds() {
        let rect = [10., 20., 30., 40.];
        assert!(inside(rect, 10., 20.));
        assert!(inside(rect, 40., 60.));
        assert!(inside(rect, 25., 40.));
        assert!(!inside(rect, 9.9, 40.));
        assert!(!inside(rect, 25., 60.1));
    }
}
