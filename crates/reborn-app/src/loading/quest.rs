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
use reborn_core::quests::QuestLog;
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

/// `005f68d0` (groupe d'ids contenant `0x18` et `8`) + `FUN_00740224` : voile
/// plein écran `0x66ffffff` posé avant `FUN_0055e500` pour P24 et P8.
/// Octets mémoire = RGBA (255, 255, 255, 0x66) : blanc à alpha 102/255.
/// Aucun voile foncé n'est sourcé pour ces deux panneaux.
pub(super) const SCRIM: (u8, u8, u8, u8) = (255, 255, 255, 0x66);

pub(super) fn scrim_color() -> Color {
    let (r, g, b, a) = SCRIM;
    Color::from_rgba(r, g, b, a)
}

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

/// `0071f160` → `006c89b0(gestionnaire, +0x344, 1, 0)` : le clic sur la bulle
/// est la seule entrée de la présentation P24 (`Phase::Intro`).
///
/// `006c7be0` (retour au village) appelle la même fonction avec `0` en
/// troisième argument, mais ce troisième argument n'est **pas lu** dans le
/// corps de `006c89b0` (revu le 30 décembre : aucune occurrence de `param_3`
/// dans les 519 lignes du corps) : les deux entrées ouvrent le même panneau,
/// dont la fiche dépend de l'état de la quête, pas de l'appelant. Le retour au
/// village n'ouvre donc aucun panneau ici : c'est le clic de la bulle qui
/// entre dans la présentation, dont le bouton d'acceptation mène aux tâches
/// (`QuestAction::AcceptIntro`). Voir research/189.
pub(super) const CLICK_PHASE: Phase = Phase::Intro;

pub(super) struct Picture {
    scale: f32,
    sprite: Sprite,
    frame: usize,
}

impl Picture {
    pub(super) fn reward_icon(cache: &Path, frame: usize) -> Option<Self> {
        Some(Self {
            sprite: Sprite::load(cache, 0, &[frame])?,
            frame,
            scale: 1.,
        })
    }
    fn load(cache: &Path, row: &[i16]) -> Option<Self> {
        if row.len() != 30 || row[0] != 1 || row[7] != -1 {
            return None;
        }
        let frame = usize::try_from(row[6]).ok()?;
        let sprite = Sprite::load(cache, row[5], &[frame])?;
        let scale = Self::sheet_scale(row[5]);
        Some(Self {
            sprite,
            frame,
            scale,
        })
    }

    /// `006e1844`, branche `/28` entrée 2 du profil HD : la planche `28_002`
    /// (id 202) reçoit 1,33 ; `36_000` (600) et `28_000` (200) restent à 1,0.
    /// research/117, research/279.
    fn sheet_scale(id: i16) -> f32 {
        if id == 202 {
            HD
        } else {
            1.
        }
    }

    // 0078b830 et 0078b868, image de la fiche 13 de P8.
    fn half_size(&self) -> Option<Vec2> {
        let b = self.sprite.header.frames[self.frame].bounds?;
        Some(vec2(
            ((f32::from(b.w) * self.scale) as i32 >> 1) as f32,
            ((f32::from(b.h) * self.scale) as i32 >> 1) as f32,
        ))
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
    pub(super) fn draw_icon(&self, center: Vec2, zone: &[i16], unit: Vec2) {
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
        self.sprite.draw(self.frame, pos * unit, unit * self.scale);
    }
}

// 005536bc : les enfants partagent le déplacement de leur parent.
// P24 et P8 sont en profil paysage, hauteur logique constante 640.
pub(super) fn origin(rows: &[Vec<i16>], index: usize, width: i32) -> Option<Vec2> {
    let r = rows.get(index)?;
    let parent = match r[0] {
        1 => r[27],
        2 => r[19],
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
        2 => root[18],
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

#[derive(Clone, Copy, Default)]
pub(in crate::loading) struct GoContext {
    pub target_exists: bool,
    pub target_type: Option<u16>,
}

// 006cddc0, consulted by 006cd734 and 006ce860. Unknown quest state is not
// promoted to a positive result for the collection and Sid Diving cases.
fn go_to_available(task: &TaskDef, count: u32, context: GoContext) -> bool {
    if count >= u32::from(task.c) {
        return false;
    }
    match task.kind {
        1 => context.target_type != Some(4),
        2 | 6 | 8 | 13..=17 | 25 | 27 | 30..=33 | 44 | 45 | 48 | 49 | 51 => true,
        4 | 10 | 11 | 12 | 29 => {
            if task.kind == 12 {
                return task.c <= 1 && task.d == 0;
            }
            if task.kind == 11 && task.entity == "ani_sloth" && task.f0 == 2 {
                return false;
            }
            context.target_exists || task.name == "Expansion1_Task1"
        }
        7 => task.name == "Expansion1_Task1",
        21 | 50 => false,
        _ => false,
    }
}

fn task_text_row(count: u32, target: u32, skippable: bool) -> usize {
    if count >= target {
        16
    } else if skippable {
        15
    } else {
        17
    }
}

pub(super) fn market_section(task: &TaskDef, target_type: Option<u16>) -> Option<i32> {
    if matches!(
        task.name.as_str(),
        "UP8_HomeTree1_Task1" | "Decoration2_Task1" | "UP1Decoration2_Task1"
    ) {
        return None;
    }
    let section = |value| match value {
        0 => Some(0),
        1 => Some(1),
        2 => Some(2),
        3 => Some(7),
        _ => None,
    };
    match task.f0 {
        0 => Some(match task.d {
            0 => 0,
            2 => 2,
            3 => 7,
            _ => 1,
        }),
        1 if task.d == 1 && task.e as u16 != 0 => None,
        1 => section(task.d),
        2 => target_type.and_then(section),
        _ => None,
    }
}

struct GoTo {
    image: Picture,
    caption: Caption,
}

fn row_offset(rows: &[Vec<i16>], index: usize) -> Vec2 {
    vec2(f32::from(rows[index][2]), f32::from(rows[index][3]))
}

fn row_pivot(rows: &[Vec<i16>], start: Vec2, half: Vec2, index: usize) -> Vec2 {
    let step = f32::from(rows[12][3]) - f32::from(rows[11][3]);
    start + half + vec2(0., index as f32 * step) - row_offset(rows, 13)
}

fn go_to_hit(point: Vec2, center: Vec2, half: Vec2) -> bool {
    let delta = (point - center).abs();
    delta.x < half.x && delta.y < half.y
}

struct Objective {
    go_to: Option<GoTo>,
    icon: Option<Picture>,
    raw_description: String,
    description: Caption,
    counter: Caption,
    count: u32,
    target: u32,
    text_row: usize,
}

struct TaskList {
    quest: String,
    mapping: Vec<Option<u32>>,
    frame: Picture,
    completed: Picture,
    objectives: Vec<Objective>,
}

// P8, 00561d84 et 006ce2e4. La planche du portrait porte aussi
// l'animation 0 dont seul le décalage horizontal est lu.
struct Hint {
    anchor: usize,
    text: Caption,
    opened: Cell<Option<u64>>,
}

fn hint_x(header: &BspriteHeader, age: u64) -> Option<f32> {
    let t = Timeline::new(
        *header.anims.first()?,
        &header.aframes,
        header.frames.len(),
        DEFAULT_TICK_MS,
    )?;
    Some(f32::from(t.sample(age, 1).step.x))
}

pub(super) struct Panel {
    hint: Option<Hint>,
    phase: Phase,
    rows: Vec<Vec<i16>>,
    images: Vec<(usize, Picture)>,
    captions: Vec<(usize, Caption)>,
    list: Option<TaskList>,
    zone: usize,
}

// 006c9af0, branche ordinaire. Le rang dans le tiroir reste stable
// jusqu'à la fin de la quête, même après acceptation (+52 effacé).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Entry {
    pub index: usize,
    pub marker: Offer,
    pub accepted: bool,
    pub seen: bool,
    pub rect: Option<[f32; 4]>,
}

pub(in crate::loading) const STANDARD_ACTORS: usize = 3;
pub(super) const LIMIT: usize = 6;

// 006cd5c8, 01671fe0. Le portrait annonce la première lecture.
pub(super) fn drawer_icon(def: &QuestDef, seen: bool) -> Option<u32> {
    if seen {
        Some(if def.a == 0 { 0x31 } else { def.a })
    } else {
        [31, 32, 33].get(carrier(def)? as usize).copied()
    }
}

pub(super) fn refresh(entries: &mut Vec<Entry>, log: &mut QuestLog, level: u32) {
    entries.retain(|e| !log.is_completed(&log.defs[e.index].name));
    let completed: Vec<_> = log
        .statuses
        .iter()
        .filter(|s| log.is_completed(&s.name))
        .map(|s| s.name.as_str())
        .collect();
    let added = {
        let mut candidates = reborn_core::tutorial::unlocked_quests(&log.defs, level, &completed);
        // 006c99a8, 008713d4 : niveau minimum puis nom.
        candidates.sort_by_key(|q| {
            (
                q.prereqs
                    .iter()
                    .filter_map(|p| p.min_level())
                    .min()
                    .unwrap_or(1),
                &q.name,
            )
        });
        let mut added: Vec<Entry> = Vec::new();
        for def in candidates {
            if entries.len() + added.len() == LIMIT {
                break;
            }
            let Some(marker) = offer(def) else { continue };
            if marker.actor as usize >= STANDARD_ACTORS
                || entries
                    .iter()
                    .chain(added.iter())
                    .any(|e| e.marker.actor == marker.actor)
            {
                continue;
            }
            let Some(index) = log.defs.iter().position(|q| std::ptr::eq(q, def)) else {
                continue;
            };
            eprintln!(
                "006ca48c Quest_NewQuest : {} (acteur {})",
                def.name, marker.actor
            );
            added.push(Entry {
                index,
                marker,
                seen: log.is_started(&def.name),
                accepted: log.is_started(&def.name),
                rect: None,
            });
        }
        added
    };
    entries.extend(added);
    // 006c9af0/006ca48c : chaque quête offerte (présente dans les entrées,
    // bulle ou non lue) est suivie par le journal ; sa bulle et son panneau
    // P24 ne sont que l'état de lecture (`seen`/`accepted`), pas la condition
    // de progression. Les quêtes hors entrées (limite de six, conflit
    // d'acteur) ne progressent pas tant qu'elles ne sont pas offertes.
    let offered: Vec<String> = entries
        .iter()
        .map(|e| log.defs[e.index].name.clone())
        .collect();
    log.set_available(offered);
    // `active` reste la quête acceptée (P8/GO) ; les événements du joueur
    // sont aussi distribués aux quêtes disponibles non acceptées par
    // `QuestLog::set_available`.
    if !entries
        .iter()
        .any(|e| e.accepted && log.active.as_ref() == Some(&log.defs[e.index].name))
    {
        log.active = entries
            .iter()
            .find(|e| e.accepted)
            .map(|e| log.defs[e.index].name.clone());
    }
}

pub(super) fn accept_offer(log: &mut QuestLog, index: Option<usize>, now: u64) -> bool {
    let Some(def) = index.and_then(|i| log.defs.get(i)) else {
        return false;
    };
    let name = def.name.clone();
    !log.is_completed(&name) && log.accept(&name, now)
}

fn objective_count(log: &QuestLog, def: &QuestDef, task: &TaskDef) -> u32 {
    if log.is_task_done(&def.name, &task.name) {
        u32::from(task.c)
    } else if task.kind == 19 && task.f0 == 2 {
        log.collected
            .get(&def.name)
            .copied()
            .unwrap_or(0)
            .min(u64::from(task.c)) as u32
    } else {
        log.progress.get(&task.name).copied().unwrap_or(0)
    }
}

impl Panel {
    pub(super) fn load(
        cache: &Path,
        lang: &LoadedLang,
        def: &QuestDef,
        log: &QuestLog,
        phase: Phase,
        scene: Option<&super::super::village::Projection>,
    ) -> Option<Self> {
        // 005e0850, 0165b5b0 : trois porteurs du village standard.
        let portrait = match carrier(def)? {
            id @ 0..=2 => id as i16,
            _ => return None,
        };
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
        let mut hint = None;
        match phase {
            Phase::Intro => {
                // 005e19a0 : 0165b5b0[acteur] dans la fiche 0, rappel de la 3.
                rows[0][6] = portrait;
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
                rows[0][6] = portrait;
                // 0165a874 : seules les zones 7 et 9 appellent 00561d84.
                if matches!(base, 6 | 8) {
                    if let Some(raw) = lang.get(&def.loc_hint).filter(|s| !s.is_empty()) {
                        hint = Some(Hint {
                            anchor: base + 1,
                            text: Caption::load(cache, "1_005", raw, rows[3][5], &mapping)?,
                            opened: Cell::new(None),
                        });
                    }
                }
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
                list = Some(TaskList::load(
                    cache, lang, def, log, &rows, &mapping, scene,
                )?);
            }
        }
        Some(Self {
            phase,
            rows,
            images,
            captions,
            zone,
            hint,
            list,
        })
    }

    pub(super) fn phase(&self) -> Phase {
        self.phase
    }

    // Le moteur peut déjà avoir sélectionné la quête suivante. P8 conserve
    // celle de son ouverture jusqu’à la fermeture du panneau.
    pub(super) fn refresh_counts(&mut self, log: &QuestLog, cache: &Path) -> Option<()> {
        let Some(list) = &mut self.list else {
            return Some(());
        };
        let def = log.def(&list.quest)?;
        for (objective, key) in list.objectives.iter_mut().zip(&def.tasks) {
            let task = log.tasks.get(key)?;
            let count = objective_count(log, def, task);
            let target = u32::from(task.c);
            let text_row = task_text_row(count, target, task.f1 > 0);
            if count >= target {
                objective.go_to = None;
            }
            if count != objective.count || text_row != objective.text_row {
                objective.counter = Caption::load(
                    cache,
                    "1_000",
                    &format!("{} / {}", count, task.c),
                    self.rows[text_row][5],
                    &list.mapping,
                )?;
                objective.description = Caption::load(
                    cache,
                    "1_000",
                    &objective.raw_description,
                    self.rows[text_row][5],
                    &list.mapping,
                )?;
                objective.count = count;
                objective.text_row = text_row;
            }
        }
        Some(())
    }

    pub(super) fn guides_first_family(&self, task: &TaskDef) -> bool {
        self.phase == Phase::Tasks
            && self
                .list
                .as_ref()
                .is_some_and(|list| list.quest == "Breeding1")
            && task.kind == 10
            && task.name == "Breeding1_Task1"
    }

    pub(super) fn go_closes_without_route(&self, task: &TaskDef) -> bool {
        self.guides_first_family(task)
            || matches!(
                task.name.as_str(),
                "VisitFriend1_Task1"
                    | "UP3_AddRandom1_Task1"
                    | "UP2_TutorialSC2_Task1"
                    | "Inventory1_Task1"
                    | "Expansion1_Task1"
            )
            || self.list.as_ref().is_some_and(|list| {
                matches!(
                    list.quest.as_str(),
                    "SocialCurrency2" | "UP2TutorialSC2" | "UP2TutorialSC1"
                )
            })
    }

    pub(super) fn go_to_task_at(&self, point: Vec2, width: i32, log: &QuestLog) -> Option<TaskDef> {
        let Some(list) = &self.list else { return None };
        let Some(def) = log.active_def().filter(|d| d.name == list.quest) else {
            return None;
        };
        let (Some(start), Some(half)) = (origin(&self.rows, 11, width), list.frame.half_size())
        else {
            return None;
        };
        list.objectives
            .iter()
            .zip(&def.tasks)
            .enumerate()
            .find_map(|(i, (obj, key))| {
                let Some(button) = &obj.go_to else {
                    return None;
                };
                if log.is_task_done(&list.quest, key) {
                    return None;
                }
                let center = row_pivot(&self.rows, start, half, i) + row_offset(&self.rows, 19);
                button
                    .image
                    .half_size()
                    .filter(|size| go_to_hit(point, center, *size))
                    .and_then(|_| log.tasks.get(key).cloned())
            })
    }

    #[cfg(test)]
    pub(super) fn go_to_habitat(&self, point: Vec2, width: i32, log: &QuestLog) -> bool {
        self.go_to_task_at(point, width, log).is_some()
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

    pub(super) fn draw(
        &self,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        width: i32,
        now: u64,
    ) {
        // 005f68d0, cas 0x18 (P24) et 8 (P8) : voile plein écran 0x66ffffff
        // avant FUN_0055e500. Le monde est peint avant la pile des panneaux
        // (0052adb0, puis 005f68d0), donc le voile couvre bien le village.
        draw_rectangle(0., 0., screen_width(), screen_height(), scrim_color());
        // 0055e500 : ordre des fiches de la table, sans effacer le village.
        for i in 0..self.rows.len() {
            let Some(pos) = origin(&self.rows, i, width) else {
                continue;
            };
            for (_, image) in self.images.iter().filter(|(index, _)| *index == i) {
                if self.phase == Phase::Tasks && i == 2 {
                    let Some(hint) = &self.hint else { continue };
                    let start = hint.opened.get().unwrap_or(now);
                    hint.opened.set(Some(start));
                    let Some(dx) =
                        hint_x(&self.images[0].1.sprite.header, now.saturating_sub(start))
                    else {
                        continue;
                    };
                    let Some(anchor) = origin(&self.rows, hint.anchor, width) else {
                        continue;
                    };
                    let zone = &self.rows[hint.anchor];
                    let pivot =
                        anchor + vec2(f32::from(zone[5] >> 1) + dx, f32::from(zone[6] >> 1));
                    image.draw(pivot, unit);
                    let text = &self.rows[3];
                    let center = pivot - pos
                        + vec2(
                            f32::from(text[2] + (text[5] >> 1)),
                            f32::from(text[3] + (text[6] >> 1)),
                        );
                    hint.text.paint(screen, view, center, Style::Task);
                } else {
                    image.draw(pos, unit);
                }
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
        log: &QuestLog,
        rows: &[Vec<i16>],
        mapping: &[Option<u32>],
        scene: Option<&super::super::village::Projection>,
    ) -> Option<Self> {
        let frame = Picture::load(cache, &rows[13])?;
        frame.half_size()?;
        let completed = Picture::load(cache, &rows[14])?;
        let mut objectives = Vec::new();
        for key in &def.tasks {
            let task = log.tasks.get(key)?;
            // 006ce860 : icône (+78) /34 entrée 1, animation à t=0,
            // centrée dans la zone 18 par 00543434.
            let icon = sprite_icon(cache, task.a);
            if icon.is_none() {
                eprintln!("U038 : icône indisponible pour {}", task.name);
            }
            let raw_description = lang.get(&task.loc_key)?.to_owned();
            let count = objective_count(log, def, task);
            let target = u32::from(task.c);
            let text_row = task_text_row(count, target, task.f1 > 0);
            let description =
                Caption::load(cache, "1_000", &raw_description, rows[text_row][5], mapping)?;
            let counter = Caption::load(
                cache,
                "1_000",
                &format!("{} / {}", count, task.c),
                rows[text_row][5],
                mapping,
            )?;
            let context = scene.map_or_else(GoContext::default, |scene| scene.go_context(task));
            let go_to = if go_to_available(task, count, context) {
                // 006ce860, profil standard : frame au repos de la fiche 19.
                let image = Picture::load(cache, &rows[19])?;
                image.half_size()?;
                let caption = Caption::load(
                    cache,
                    "1_001",
                    lang.get("Quest_GoToBTN")?,
                    rows[20][5],
                    mapping,
                )?;
                Some(GoTo { image, caption })
            } else {
                None
            };
            objectives.push(Objective {
                go_to,
                icon,
                raw_description,
                description,
                counter,
                count,
                target,
                text_row,
            });
        }
        Some(Self {
            quest: def.name.clone(),
            mapping: mapping.to_vec(),
            frame,
            completed,
            objectives,
        })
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
        let offset = |i: usize| vec2(f32::from(rows[i][2]), f32::from(rows[i][3]));
        let middle =
            |i: usize| offset(i) + vec2((rows[i][5] >> 1) as f32, (rows[i][6] >> 1) as f32);
        for (i, obj) in self.objectives.iter().enumerate() {
            let relative = row_pivot(rows, start, half, i);
            self.frame.draw(relative + offset(13), unit);
            if obj.count >= obj.target {
                self.completed.draw(relative + row_offset(rows, 14), unit);
            }
            if let Some(button) = &obj.go_to {
                button.image.draw(relative + offset(19), unit);
                button
                    .caption
                    .paint(screen, view, relative + middle(20), Style::Plain);
            }
            // 006ce860, fiche 18, pictogramme de tâche.
            if let Some(icon) = &obj.icon {
                icon.draw_icon(relative + middle(18), &rows[18], unit);
            }
            let center = relative + middle(obj.text_row);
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

pub(super) fn sprite_icon(cache: &Path, index: u32) -> Option<Picture> {
    // 006ce860 : DAT_0165ceb0, entrée 1. 0078b9a0 renvoie la frame
    // de l'animation et 00543434 l'ajuste à la fiche 18.
    let header = load_header(cache, &format!("34_{ICON_SHEET:03}"))?;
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
        scale: 1.,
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

    /// Fiches de `19_024` (P24 Intro) telles que lues dans le cache privé :
    /// 0 portrait `36_000` f0, 1 fond `28_002` f48, 2 texte, 3 bouton
    /// `28_000` f4, 4 libellé. Seuls `x`, `y`, drapeaux, parent, frame et
    /// tailles de zone sont utiles ici.
    fn p24_rows() -> Vec<Vec<i16>> {
        vec![
            vec![
                1, 11, 480, 290, 25, 600, 0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 0, 0, 0, 0,
                1, 0, 8, -1, 0, 0,
            ],
            vec![
                1, 14, 580, 333, 25, 202, 48, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 0, 0, 0, 0,
                1, 0, 5, -1, 0, 0,
            ],
            vec![7, 5, 330, 150, 11, 556, 275, 1, 0, 0, 5, 14, 0, 0, 1, 50],
            vec![
                1, 8, 610, 474, 25, 200, 4, -1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 5, 0, 0, 0,
                1, 1, 5, 14, 0, 1,
            ],
            vec![7, 9, 470, 439, 11, 272, 63, 1, 0, 0, 5, 14, 0, 0, 1, 50],
        ]
    }

    fn scaled_box(pos: Vec2, bounds: [f32; 4], scale: f32) -> [f32; 4] {
        [
            pos.x + bounds[0] * scale,
            pos.y + bounds[1] * scale,
            bounds[2] * scale,
            bounds[3] * scale,
        ]
    }

    /// `19_024` : `28_002` frame 48 (fiche 1) est à l'échelle HD 1,33
    /// (`006e1844`, `/28` entrée 2) ; la boîte bleue `488×300` devient
    /// `649×399` et le texte (556 de large) y est centré ; en 1,0 il déborde.
    /// Géométrie identique en 1280×720 et 1920×1080 (16:9, `w = 1137`).
    #[test]
    fn p24_geometry_fits_hd_scale_on_1280x720_and_1920x1080() {
        let rows = p24_rows();
        assert_eq!(Picture::sheet_scale(202), HD);
        assert_eq!(Picture::sheet_scale(600), 1.);
        assert_eq!(Picture::sheet_scale(200), 1.);
        // Bornes de `28_002` frame 48, module FillRect bleu et `28_000` f4.
        const PANEL: [f32; 4] = [-271., -160., 543., 321.];
        const BLUE: [f32; 4] = [-223., -150., 488., 300.];
        const BUTTON: [f32; 4] = [-155., -36., 310., 72.];
        assert_eq!(origin(&rows, 0, 1137), Some(vec2(480., 290.)));
        assert_eq!(origin(&rows, 1, 960), Some(vec2(580., 333.)));
        for (w_px, h_px) in [(1280u32, 720u32), (1920, 1080)] {
            let width = (w_px as f32 * 640. / h_px as f32) as i32;
            assert_eq!(width, 1137);
            let unit = vec2(w_px as f32 / width as f32, h_px as f32 / 640.);
            let anchor = origin(&rows, 1, width).unwrap();
            assert_eq!(anchor, vec2(686., 333.));
            let panel = scaled_box(anchor, PANEL, Picture::sheet_scale(202));
            assert!((panel[0] - 325.57).abs() < 0.05);
            assert!((panel[1] - 120.2).abs() < 0.05);
            assert!((panel[2] - 722.19).abs() < 0.05);
            assert!((panel[3] - 426.93).abs() < 0.05);
            let share_x = panel[2] * unit.x / w_px as f32;
            let share_y = panel[3] * unit.y / h_px as f32;
            assert!((share_x - 0.635).abs() < 0.001, "largeur {share_x}");
            assert!((share_y - 0.667).abs() < 0.001, "hauteur {share_y}");
            let blue = scaled_box(anchor, BLUE, Picture::sheet_scale(202));
            let blue_center = blue[0] + blue[2] / 2.;
            let text_pos = origin(&rows, 2, width).unwrap();
            let text = [text_pos.x, text_pos.y, rows[2][5] as f32, rows[2][6] as f32];
            assert!((text[0] + text[2] / 2. - blue_center).abs() < 0.5);
            let left = text[0] - blue[0];
            let right = blue[0] + blue[2] - text[0] - text[2];
            assert!(left > 46. && right > 46.);
            assert!((left - right).abs() < 0.5);
            assert!(text[1] > blue[1] && text[1] + text[3] < blue[1] + blue[3]);
            let button = scaled_box(
                origin(&rows, 3, width).unwrap(),
                BUTTON,
                Picture::sheet_scale(200),
            );
            assert!((button[0] + button[2] / 2. - blue_center).abs() < 2.5);
            assert!(button[1] + button[3] < blue[1] + blue[3]);
            // En 1,0 (état du 30 décembre), le texte (556) déborde du bleu (488).
            let blue_10 = scaled_box(anchor, BLUE, 1.);
            assert!(text[0] < blue_10[0] && text[0] + text[2] > blue_10[0] + blue_10[2]);
        }
    }

    /// `005f68d0` cas `0x18` et `8` : voile plein écran `0x66ffffff` avant
    /// `0055e500`, soit RGBA (255, 255, 255, 102) — blanc à 40 %, comme
    /// `menu.rs` lit `0xaf110000` en (0, 0, 0x11, 0xaf). Aucun voile foncé.
    #[test]
    fn quest_panels_use_the_white_40_percent_scrim() {
        assert_eq!(SCRIM, (255, 255, 255, 102));
        let scrim = scrim_color();
        assert_eq!((scrim.r, scrim.g, scrim.b), (1., 1., 1.));
        assert!((scrim.a - 102. / 255.).abs() < 1e-6);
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
    fn drawer_switches_from_carrier_to_quest_on_read() {
        let mut q = def(1);
        assert_eq!(drawer_icon(&q, false), Some(32));
        assert_eq!(drawer_icon(&q, true), Some(q.a));
        q.a = 0;
        assert_eq!(drawer_icon(&q, true), Some(0x31));
    }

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

    /// `0071f160` : le clic sur la bulle entre dans la présentation (titre,
    /// texte d'introduction, bouton d'acceptation) ; l'acceptation mène aux
    /// tâches. Rien n'ouvre P24 au retour au village (research/189).
    #[test]
    fn the_bubble_click_opens_the_intro_phase() {
        assert_eq!(CLICK_PHASE, Phase::Intro);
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

    #[test]
    fn accepted_purchase_updates_p8_then_installation_unlocks_only_the_linked_offer() {
        use reborn_formats::quests::Prereq;
        let mut first = def(0);
        first.tasks = vec!["buy".into(), "install".into()];
        let mut next = def(1);
        next.name = "next".into();
        next.prereqs = vec![
            Prereq {
                mode: 1,
                quest: first.name.clone(),
                value: String::new(),
                extra: 0,
            },
            Prereq {
                mode: 2,
                quest: String::new(),
                value: "2".into(),
                extra: 0,
            },
        ];
        let mut unrelated = def(0);
        unrelated.name = "unrelated".into();
        let task = |name: &str, kind| TaskDef {
            name: name.into(),
            a: 0,
            kind,
            c: 1,
            d: 0,
            e: 0,
            loc_key: String::new(),
            f0: 2,
            f1: 0,
            pack: String::new(),
            entity: "test".into(),
            entities: vec![],
        };
        let build =
            |defs| QuestLog::from_definitions(defs, vec![task("buy", 10), task("install", 11)]);
        let mut log = build(vec![first.clone(), unrelated, next.clone()]);
        assert!(accept_offer(&mut log, Some(0), 100));
        assert!(go_to_available(
            &log.tasks["buy"],
            0,
            GoContext {
                target_exists: true,
                target_type: Some(3),
            }
        ));
        assert!(!go_to_available(&log.tasks["buy"], 0, GoContext::default()));
        assert!(!go_to_available(&log.tasks["buy"], 1, GoContext::default()));
        assert!(go_to_available(
            &log.tasks["install"],
            0,
            GoContext {
                target_exists: true,
                target_type: Some(3),
            }
        ));
        use reborn_core::breeding::{AdoptionError, Baby, Nursery};
        use reborn_formats::breeding::{BreedingFile, NurserySlot};
        let mut nursery = Nursery::new(BreedingFile {
            slots: std::array::from_fn(|_| NurserySlot::empty()),
            padding: vec![],
        });
        let baby = Baby {
            species: "test".into(),
            baby_id: 7,
            template_value_a: 8,
            template_value_b: 9,
            value_90: 10,
            action_code: 11,
        };
        assert_eq!(
            log.adopt(&mut nursery, baby.clone(), 100),
            Err(AdoptionError::NoFreeSlot)
        );
        assert_eq!(log.remaining_tasks(&first.name), 2);
        let mut slots = nursery.slots().clone();
        slots[0].state = 1;
        slots[0].flag = 0;
        nursery = Nursery::new(BreedingFile {
            slots,
            padding: vec![],
        });
        assert_eq!(log.adopt(&mut nursery, baby.clone(), 101), Ok((0, None)));
        assert_eq!(nursery.slots()[0].baby_id, baby.baby_id);
        assert_eq!(
            log.adopt(&mut nursery, baby, 102),
            Err(AdoptionError::NoFreeSlot)
        );
        let active = log.active_def().unwrap();
        assert_eq!(objective_count(&log, active, &log.tasks["buy"]), 1);
        assert_eq!(objective_count(&log, active, &log.tasks["install"]), 0);
        assert_eq!(log.remaining_tasks(&active.name), 1);
        let mut entries = Vec::new();
        assert_eq!(
            log.on_entity_event(11, "test", 1, 103),
            Some(first.name.clone())
        );
        refresh(&mut entries, &mut log, 1);
        assert!(entries.iter().all(|e| e.index == 1));
        refresh(&mut entries, &mut log, 2);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].marker, offer(&next).unwrap());
        assert!(!log.is_started("next"));
        assert!(!accept_offer(&mut log, Some(0), 106));
        let mut other = next.clone();
        other.name = "other".into();
        let mut same_actor = build(vec![first, next, other])
            .with_statuses(vec![log.status(&log.defs[0].name).unwrap().clone()]);
        entries.clear();
        refresh(&mut entries, &mut same_actor, 2);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].index, 1);
    }

    /// Une quête disponible (débloquée, bulle non vue) est suivie par le
    /// journal : elle progresse et se termine sans clic de bulle ni P24.
    /// Ses drapeaux de lecture restent vierges pour l'UI ; `refresh` retire
    /// ensuite la quête terminée sans toucher aux autres bulles.
    #[test]
    fn available_quest_progresses_without_bubble_and_keeps_bubbles_intact() {
        let task = |name: &str, kind: u16| TaskDef {
            name: name.into(),
            a: 0,
            kind,
            c: 0,
            d: 0,
            e: 1,
            loc_key: String::new(),
            f0: 2,
            f1: 0,
            pack: String::new(),
            entity: String::new(),
            entities: vec![],
        };
        let mut first = def(0);
        first.name = "Test1".into();
        first.tasks = vec!["t1".into()];
        let mut second = def(1);
        second.name = "Test2".into();
        second.tasks = vec!["t2".into()];
        let mut log =
            QuestLog::from_definitions(vec![first, second], vec![task("t1", 6), task("t2", 8)]);
        let mut entries = Vec::new();
        refresh(&mut entries, &mut log, 2);
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().all(|e| !e.seen && !e.accepted));
        assert!(log.is_available("Test1") && log.is_available("Test2"));
        assert!(!log.is_started("Test1"));
        // Le joueur accomplit la tâche de Test1 sans avoir vu sa bulle.
        assert_eq!(
            log.on_village_increment_event(6, 1, 10).as_deref(),
            Some("Test1")
        );
        assert!(log.is_completed("Test1"));
        assert!(!log.is_completed("Test2"));
        // La quête terminée sort, l'autre bulle reste intacte.
        refresh(&mut entries, &mut log, 2);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].index, 1);
        assert!(!entries[0].seen && !entries[0].accepted);
        assert!(log.is_available("Test2"));
        assert_eq!(
            log.on_village_increment_event(8, 1, 20).as_deref(),
            Some("Test2")
        );
        assert!(log.is_completed("Test2"));
    }

    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn goals_after_skip_open_both_quests_and_retire_completed_entries() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        macroquad::Window::from_config(crate::window_conf(), async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            let mut hud = screen.preview.take().unwrap();
            let scene = screen.projection.as_mut().unwrap();
            scene.passage.begin(0);
            scene.update_camera(0, Stage::Tools, false);
            assert!(hud.debug_play_tutorial(scene, 0));
            let size = [screen_width() as u32, screen_height() as u32];
            let width = (screen_width() * 640. / screen_height()) as i32;
            let unit = vec2(screen_width() / width as f32, screen_height() / 640.);
            let scene = screen.projection.as_ref().unwrap();
            let draw = |hud: &Habitat, now| {
                scene.update_camera(now, hud.step(), false).unwrap();
                scene
                    .draw(size, now, hud.step(), false, false, false, None)
                    .unwrap();
                hud.draw(&screen, size, now, None);
            };
            let capture = |name: &str| {
                if let Ok(dir) = std::env::var("REBORN_TEST_CAPTURE") {
                    get_screen_data().export_png(&format!("{dir}/{name}.png"));
                }
            };
            let button = |hud: &Habitat, phase| {
                let panel = hud.quest_panel.borrow();
                let panel = panel.as_ref().unwrap();
                assert_eq!(panel.phase, phase);
                origin(&panel.rows, panel.zone, width).unwrap() * unit
            };
            draw(&hud, 4000);
            draw(&hud, 5000);
            assert_eq!(hud.quest_badge().as_deref(), Some("2"));
            let tab = position(&hud.rows, 52, width) * unit;
            for rank in [0, 1] {
                let t = 6000 + rank as u64 * 5000;
                assert!(hud.release_at(size, tab, t, None));
                draw(&hud, t + 1000);
                assert!(hud.goal_icons.iter().all(Option::is_some));
                let at = if rank == 0 {
                    capture("onglet-test");
                    assert!(hud.release_at(size, tab, t + 1000, None));
                    let [x, y, w, h] = hud.quest_entries.borrow()[rank].rect.unwrap();
                    vec2(x + w / 2., y + h / 2.)
                } else {
                    capture("onglet-mixte");
                    hud.goal_center(rank, width, t + 1000).unwrap()
                };
                assert!(hud.release_at(size, at * unit, t + 1001, None));
                assert!(hud.quest_entries.borrow()[rank].seen);
                assert!(hud.quest_entries.borrow()[rank].rect.is_none());
                draw(&hud, t + 1002);
                capture(&format!("intro-{rank}"));
                assert!(hud.release_at(size, button(&hud, Phase::Intro), t + 1003, None));
                draw(&hud, t + 1004);
                draw(&hud, t + 3000);
                capture(&format!("taches-{rank}"));
                assert!(hud.release_at(size, button(&hud, Phase::Tasks), t + 3001, None));
                assert!(hud.quest_entries.borrow()[rank].accepted);
            }
            // Le portrait a laissé place à l'icône. Relire saute P24.
            assert!(hud.release_at(size, tab, 15000, None));
            draw(&hud, 16000);
            let at = hud.goal_center(1, width, 16000).unwrap();
            assert!(hud.release_at(size, at * unit, 16001, None));
            assert!(hud.release_at(size, button(&hud, Phase::Tasks), 16002, None));
            let target = hud.habitat_entity.as_deref().unwrap();
            hud.quests
                .borrow_mut()
                .on_village_objective(12, target, 17000);
            let before = hud.wallet(hud.family.get().unwrap());
            hud.update(17001);
            draw(&hud, 17002);
            draw(&hud, 17003);
            capture("p9");
            let ok = {
                let reward = hud.quest_reward.borrow();
                let reward = reward.as_ref().unwrap();
                assert_eq!(
                    hud.wallet(hud.family.get().unwrap())[0],
                    before[0] + reward.coins
                );
                reward.pos(6, width) * unit
            };
            assert!(hud.release_at(size, Vec2::ZERO, 17004, None));
            assert!(hud.quest_reward.borrow().is_some());
            let paid = hud.wallet(hud.family.get().unwrap());
            assert!(hud.release_at(size, ok, 17005, None));
            hud.update(17006);
            assert!(hud.quest_reward.borrow().is_none());
            assert_eq!(hud.wallet(hud.family.get().unwrap()), paid);
            let log = hud.quests.borrow();
            assert!(log.is_completed("CompleteFamily1"));
            for name in ["CollectFamily1", "Coins1", "KungFuScrat1"] {
                let def = log.def(name).unwrap();
                let panel = Panel::load(&cache, &hud.quest_lang, def, &log, Phase::Tasks, None)
                    .unwrap_or_else(|| panic!("{name}"));
                let list = panel.list.unwrap();
                assert_eq!(list.objectives.len(), def.tasks.len());
                assert!(list.objectives.iter().all(|obj| obj.icon.is_some()));
            }
            assert!(hud
                .quest_entries
                .borrow()
                .iter()
                .all(|e| !log.is_completed(&log.defs[e.index].name)));
            assert!(scene
                .quest_marker_rect(offer(log.def("CompleteFamily1").unwrap()).unwrap())
                .is_none());
            let wall = log.tasks[&log.def("Placement1").unwrap().tasks[0]]
                .entity
                .clone();
            drop(log);
            for kind in [4, 29] {
                hud.quests
                    .borrow_mut()
                    .on_village_objective(kind, &wall, 18000);
            }
            hud.update(18001);
            draw(&hud, 18002);
            capture("p9-manny");
            assert!(hud.quest_reward.borrow().is_some());
        });
    }

    /// Quête disponible terminée **sans clic de bulle** sur le cache privé :
    /// l'objectif compte, la quête sort du tiroir et P9 crédite sa récompense
    /// une seule fois. La bulle de l'autre quête disponible reste intacte.
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn available_quest_without_bubble_rewards_once_private_cache() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        macroquad::Window::from_config(crate::window_conf(), async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            let mut hud = screen.preview.take().unwrap();
            let scene = screen.projection.as_mut().unwrap();
            scene.passage.begin(0);
            scene.update_camera(0, Stage::Tools, false);
            assert!(hud.debug_play_tutorial(scene, 0));
            let size = [screen_width() as u32, screen_height() as u32];
            let width = (screen_width() * 640. / screen_height()) as i32;
            let unit = vec2(screen_width() / width as f32, screen_height() / 640.);
            let scene = screen.projection.as_ref().unwrap();
            let draw = |hud: &Habitat, now| {
                scene.update_camera(now, hud.step(), false).unwrap();
                scene
                    .draw(size, now, hud.step(), false, false, false, None)
                    .unwrap();
                hud.draw(&screen, size, now, None);
            };
            draw(&hud, 4000);
            draw(&hud, 5000);
            assert_eq!(hud.quest_badge().as_deref(), Some("2"));
            let rank = hud
                .quest_entries
                .borrow()
                .iter()
                .position(|e| hud.quests.borrow().defs[e.index].name == "Placement1")
                .expect("Placement1 disponible");
            assert!(!hud.quest_entries.borrow()[rank].seen);
            assert!(!hud.quest_entries.borrow()[rank].accepted);
            let tasks: Vec<(u16, String)> = {
                let log = hud.quests.borrow();
                assert!(log.is_available("Placement1"));
                assert!(!log.is_started("Placement1"));
                let def = log.def("Placement1").unwrap();
                def.tasks
                    .iter()
                    .map(|key| {
                        let t = &log.tasks[key];
                        (t.kind, t.entity.clone())
                    })
                    .collect()
            };
            // Tâches de Placement1 (kinds 4 et 29) accomplies sans bulle.
            for (kind, entity) in &tasks {
                hud.quests
                    .borrow_mut()
                    .on_village_objective(*kind, entity, 6000);
            }
            {
                let log = hud.quests.borrow();
                assert!(log.is_completed("Placement1"));
                assert!(!log.is_completed("CompleteFamily1"));
            }
            let before = hud.wallet(hud.family.get().unwrap());
            hud.update(6001);
            draw(&hud, 6002);
            draw(&hud, 6003);
            let (coins, ok) = {
                let reward = hud.quest_reward.borrow();
                let reward = reward.as_ref().expect("P9 ouvert sans bulle");
                (reward.coins, reward.pos(6, width) * unit)
            };
            assert_eq!(hud.wallet(hud.family.get().unwrap())[0], before[0] + coins);
            assert!(hud.release_at(size, ok, 6005, None));
            hud.update(6006);
            assert!(hud.quest_reward.borrow().is_none());
            let paid = hud.wallet(hud.family.get().unwrap());
            assert!(hud
                .quest_entries
                .borrow()
                .iter()
                .all(|e| hud.quests.borrow().defs[e.index].name != "Placement1"));
            let others = hud.quest_entries.borrow().clone();
            assert!(others
                .iter()
                .any(|e| hud.quests.borrow().defs[e.index].name == "CompleteFamily1"));
            assert!(others.iter().all(|e| !e.seen && !e.accepted));
            // Rejouer l'objectif ne recrédite rien.
            for (kind, entity) in &tasks {
                hud.quests
                    .borrow_mut()
                    .on_village_objective(*kind, entity, 7000);
            }
            hud.update(7001);
            assert!(hud.quest_reward.borrow().is_none());
            assert_eq!(hud.wallet(hud.family.get().unwrap()), paid);
        });
    }

    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn sid_bubble_opens_intro_and_sliding_hint() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        macroquad::Window::from_config(crate::window_conf(), async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            let mut hud = screen.preview.take().unwrap();
            hud.game.borrow_mut().level = 2;
            hud.open_quests();
            hud.free_village();
            hud.quest_greeting.set(true);
            hud.quest_dialogue.borrow_mut().as_mut().unwrap().reopen(0);
            screen.projection.as_mut().unwrap().passage.begin(0);
            let scene = screen.projection.as_ref().unwrap();
            let size = [screen_width() as u32, screen_height() as u32];
            let width = (screen_width() * 640. / screen_height()) as i32;
            let unit = vec2(screen_width() / width as f32, screen_height() / 640.);
            scene.update_camera(3000, Stage::Exhausted, false).unwrap();
            scene.focus_story_actor(0);
            let draw = |hud: &Habitat, now| {
                scene.update_camera(now, Stage::Exhausted, false).unwrap();
                scene
                    .draw(size, now, Stage::Exhausted, false, false, false, None)
                    .unwrap();
                hud.draw(&screen, size, now, None);
            };
            let capture = |name: &str| {
                if let Ok(dir) = std::env::var("REBORN_TEST_CAPTURE") {
                    get_screen_data().export_png(&format!("{dir}/{name}.png"));
                }
            };
            draw(&hud, 4000);
            draw(&hud, 5000);
            assert_eq!(hud.quest_entries.borrow().len(), 1);
            assert_eq!(hud.quest_badge().as_deref(), Some("1"));
            let [x, y, w, h] = hud.quest_entries.borrow()[0].rect.unwrap();
            assert!(hud.quest_reply_open());
            capture("sid");
            assert!(hud.release_at(size, vec2(x + w / 2., y + h / 2.) * unit, 5001, None));
            assert!(!hud.quest_reply_open());
            let button = {
                let panel = hud.quest_panel.borrow();
                let panel = panel.as_ref().unwrap();
                assert_eq!(panel.phase, Phase::Intro);
                origin(&panel.rows, panel.zone, width).unwrap()
            };
            assert!(hud.release_at(size, button * unit, 5002, None));
            draw(&hud, 5003);
            capture("indice-debut");
            draw(&hud, 8000);
            capture("indice-fin");
            let panel = hud.quest_panel.borrow();
            let panel = panel.as_ref().unwrap();
            assert_eq!(panel.phase, Phase::Tasks);
            assert!(panel.hint.is_some());
            let header = &panel.images[0].1.sprite.header;
            assert!(hint_x(header, 0).unwrap() < hint_x(header, 2997).unwrap());
            assert_eq!(hint_x(header, 2997), Some(0.));
            assert!(hud.quest_entries.borrow()[0].accepted);
        });
    }

    #[test]
    fn go_to_hit_tracks_each_row_and_excludes_the_edges() {
        let mut rows = vec![vec![0; 4]; 21];
        rows[11][3] = 50;
        rows[12][3] = 130;
        rows[13][2] = 200;
        rows[19][2] = 130;
        let half = vec2(20., 10.);
        for x in [80., 180.] {
            let at = |i| row_pivot(&rows, vec2(x, 50.), vec2(100., 40.), i) + row_offset(&rows, 19);
            assert_eq!(at(0), vec2(x + 30., 90.));
            assert!(go_to_hit(at(0), at(0), half));
            assert!(!go_to_hit(at(1), at(0), half));
            assert!(!go_to_hit(at(0) + vec2(20., 0.), at(0), half));
            assert!(!go_to_hit(at(0) - vec2(0., 10.), at(0), half));
        }
    }

    #[test]
    fn go_to_is_available_for_an_unfinished_non_tutorial_target_task() {
        let task = TaskDef {
            name: "Placement1_Task1".to_owned(),
            a: 0,
            kind: 4,
            c: 1,
            d: 0,
            e: 0,
            loc_key: "Quest_Task_Placement1_Task1".to_owned(),
            f0: 2,
            f1: 0,
            pack: String::new(),
            entity: "ani_sloth".to_owned(),
            entities: Vec::new(),
        };
        let context = GoContext {
            target_exists: true,
            target_type: Some(3),
        };

        assert!(go_to_available(&task, 0, context));
        assert!(!go_to_available(&task, 1, context));
    }

    #[test]
    fn go_to_presence_matches_the_sourced_task_kinds_and_guards() {
        let task = |name: &str, kind, f0, entity: &str| TaskDef {
            name: name.into(),
            a: 0,
            kind,
            c: 1,
            d: 0,
            e: 0,
            loc_key: String::new(),
            f0,
            f1: 0,
            pack: String::new(),
            entity: entity.into(),
            entities: Vec::new(),
        };
        let no_target = GoContext::default();
        let target = GoContext {
            target_exists: true,
            target_type: Some(3),
        };
        for kind in [
            2, 6, 8, 13, 14, 15, 16, 17, 25, 27, 30, 31, 32, 33, 44, 45, 48, 49, 51,
        ] {
            assert!(go_to_available(&task("task", kind, 0, ""), 0, no_target));
        }
        assert!(go_to_available(
            &task("task", 1, 0, "ani_sloth"),
            0,
            no_target
        ));
        assert!(go_to_available(
            &task("task", 1, 0, "ani_sloth"),
            0,
            GoContext {
                target_type: Some(3),
                ..no_target
            }
        ));
        assert!(!go_to_available(
            &task("task", 1, 0, "ani_sloth"),
            0,
            GoContext {
                target_type: Some(4),
                ..no_target
            }
        ));
        assert!(go_to_available(&task("task", 4, 2, "ani_sloth"), 0, target));
        assert!(!go_to_available(
            &task("task", 4, 2, "ani_sloth"),
            0,
            no_target
        ));
        assert!(go_to_available(
            &task("task", 10, 2, "ani_sloth"),
            0,
            target
        ));
        assert!(!go_to_available(
            &task("task", 10, 2, "ani_sloth"),
            0,
            no_target
        ));
        assert!(!go_to_available(
            &task("task", 11, 2, "ani_sloth"),
            0,
            target
        ));
        assert!(go_to_available(
            &task("task", 29, 2, "ani_sloth"),
            0,
            target
        ));
        assert!(!go_to_available(
            &task("task", 29, 2, "ani_sloth"),
            0,
            no_target
        ));
        assert!(go_to_available(&task("task", 12, 2, ""), 0, no_target));
        let mut too_many = task("task", 12, 0, "");
        too_many.c = 2;
        assert!(!go_to_available(&too_many, 0, no_target));
        assert!(go_to_available(
            &task("Expansion1_Task1", 7, 0, ""),
            0,
            no_target
        ));
        assert!(!go_to_available(&task("task", 4, 3, ""), 0, no_target));
        assert!(go_to_available(
            &task("Expansion1_Task1", 4, 3, ""),
            0,
            no_target
        ));
        assert!(!go_to_available(&task("task", 21, 0, ""), 0, no_target));
        assert!(!go_to_available(&task("task", 50, 0, ""), 0, no_target));
    }

    #[test]
    fn task_text_uses_the_in_progress_complete_and_skippable_rows() {
        assert_eq!(task_text_row(0, 1, false), 17);
        assert_eq!(task_text_row(1, 1, false), 16);
        assert_eq!(task_text_row(0, 1, true), 15);
        assert_eq!(task_text_row(1, 1, true), 16);
    }

    #[test]
    fn market_section_uses_only_the_sourced_task_fields() {
        let mut task = TaskDef {
            name: "task".into(),
            a: 0,
            kind: 1,
            c: 1,
            d: 0,
            e: 0,
            loc_key: String::new(),
            f0: 0,
            f1: 0,
            pack: String::new(),
            entity: "ani_sloth".into(),
            entities: Vec::new(),
        };

        assert_eq!(market_section(&task, None), Some(0));
        task.d = 2;
        assert_eq!(market_section(&task, None), Some(2));
        task.d = 3;
        assert_eq!(market_section(&task, None), Some(7));
        task.d = 1;
        assert_eq!(market_section(&task, None), Some(1));
        task.f0 = 1;
        assert_eq!(market_section(&task, None), Some(1));
        task.e = 0x1_0000;
        assert_eq!(market_section(&task, None), Some(1));
        task.e = 1;
        assert_eq!(market_section(&task, None), None);
        task.f0 = 2;
        task.e = 0;
        assert_eq!(market_section(&task, Some(3)), Some(7));
        assert_eq!(market_section(&task, Some(4)), None);
        for name in [
            "UP8_HomeTree1_Task1",
            "Decoration2_Task1",
            "UP1Decoration2_Task1",
        ] {
            task.name = name.into();
            assert_eq!(market_section(&task, Some(3)), None);
        }
    }

    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn go_to_private_cache() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        macroquad::Window::from_config(crate::window_conf(), async move {
            let mut log = QuestLog::load(&cache).unwrap();
            assert!(log.accept("Breeding1", 100));
            let def = log.active_def().unwrap();
            let mut screen = LoadingScreen::load(&cache).unwrap();
            screen.projection.as_mut().unwrap().passage.begin(0);
            screen
                .projection
                .as_ref()
                .unwrap()
                .update_camera(3000, reborn_core::tutorial::Stage::Exhausted, false)
                .unwrap();
            for index in [0, 1] {
                let scene = screen.projection.as_ref().unwrap();
                let lang =
                    LoadedLang::load(&cache.join(format!("lang/22.pak_{index:03}.bin"))).unwrap();
                assert!(!lang.get("Quest_GoToBTN").unwrap().is_empty());
                let panel =
                    Panel::load(&cache, &lang, def, &log, Phase::Tasks, Some(scene)).unwrap();
                let size = [
                    macroquad::prelude::screen_width() as u32,
                    macroquad::prelude::screen_height() as u32,
                ];
                let width = size[0] * 640 / size[1];
                let view = Viewport::new([width, 640], size).unwrap();
                macroquad::prelude::clear_background(macroquad::prelude::BLACK);
                scene
                    .draw(
                        size,
                        3000,
                        reborn_core::tutorial::Stage::Exhausted,
                        false,
                        false,
                        false,
                        None,
                    )
                    .unwrap();
                panel.draw(
                    &screen,
                    view,
                    vec2(size[0] as f32 / width as f32, size[1] as f32 / 640.),
                    width as i32,
                    0,
                );
                if index == 1 {
                    if let Ok(path) = std::env::var("REBORN_TEST_CAPTURE") {
                        get_screen_data().export_png(&path);
                    }
                    if let Ok(path) = std::env::var("REBORN_TEST_CAPTURE_DONE") {
                        let mut completed = QuestLog::load(&cache).unwrap();
                        assert!(completed.accept("Breeding1", 100));
                        completed.on_village_entity_event(10, "ani_sloth", 1, 101);
                        let completed_panel = Panel::load(
                            &cache,
                            &lang,
                            def,
                            &completed,
                            Phase::Tasks,
                            Some(screen.projection.as_ref().unwrap()),
                        )
                        .unwrap();
                        assert_eq!(
                            completed_panel.list.as_ref().unwrap().objectives[0].text_row,
                            16
                        );
                        macroquad::prelude::clear_background(macroquad::prelude::BLACK);
                        screen
                            .projection
                            .as_ref()
                            .unwrap()
                            .draw(
                                size,
                                3000,
                                reborn_core::tutorial::Stage::Exhausted,
                                false,
                                false,
                                false,
                                None,
                            )
                            .unwrap();
                        completed_panel.draw(
                            &screen,
                            view,
                            vec2(size[0] as f32 / width as f32, size[1] as f32 / 640.),
                            width as i32,
                            0,
                        );
                        get_screen_data().export_png(&path);
                    }
                }
                let hint = panel.hint.as_ref().unwrap();
                assert!(!hint.text.labels.texts[0].is_empty());
                let header = &panel.images[0].1.sprite.header;
                let anim = Timeline::new(
                    header.anims[0],
                    &header.aframes,
                    header.frames.len(),
                    DEFAULT_TICK_MS,
                )
                .unwrap();
                let end = anim.cycle_ms();
                assert!(hint_x(header, 0).unwrap() < hint_x(header, end / 2).unwrap());
                assert_eq!(hint_x(header, end), Some(0.));
                let list = panel.list.as_ref().unwrap();
                assert!(list.objectives[0].go_to.is_some());
                assert!(list.objectives[1].go_to.is_none());
                for width in [960, 1200] {
                    let pos = origin(&panel.rows, 11, width).unwrap();
                    let half = list.frame.half_size().unwrap();
                    let center =
                        |i| row_pivot(&panel.rows, pos, half, i) + row_offset(&panel.rows, 19);
                    assert!(panel.go_to_habitat(center(0), width, &log));
                    assert!(!panel.go_to_habitat(center(1), width, &log));
                    assert!(!panel.hit(center(0), width));
                }
                let start = origin(&panel.rows, 11, width as i32).unwrap();
                let button = row_pivot(&panel.rows, start, list.frame.half_size().unwrap(), 0)
                    + row_offset(&panel.rows, 19);
                let unit = vec2(size[0] as f32 / width as f32, size[1] as f32 / 640.);
                let close = origin(&panel.rows, panel.zone, width as i32).unwrap();
                assert!(panel.hit(close, width as i32));
                assert!(!panel.go_to_habitat(close, width as i32, &log));
                let hud = screen.preview.as_mut().unwrap();
                assert!(hud.quests.get_mut().accept(&def.name, 100));
                screen.projection.as_mut().unwrap().passage.begin(0);
                screen
                    .projection
                    .as_ref()
                    .unwrap()
                    .update_camera(3000, reborn_core::tutorial::Stage::Exhausted, false)
                    .unwrap();
                let reopened = Panel::load(
                    &cache,
                    &lang,
                    def,
                    &log,
                    Phase::Tasks,
                    Some(screen.projection.as_ref().unwrap()),
                )
                .unwrap();
                for (panel, point, guide) in [(panel, button, true), (reopened, close, false)] {
                    hud.quest_panel.replace(Some(panel));
                    assert!(hud.release_at(size, point * unit, 101, None));
                    assert!(hud.quest_panel.borrow().is_none());
                    assert_eq!(hud.guide_habitat.replace(false), guide);
                    if guide {
                        screen
                            .projection
                            .as_mut()
                            .unwrap()
                            .guide_to_habitat(3000)
                            .unwrap();
                    }
                    assert_eq!(hud.quests.get_mut().remaining_tasks(&def.name), 2);
                }
            }
        });
    }

    /// Voile et taille de P24 (Intro) puis P8 (Tasks) sur le cache privé.
    /// `005f68d0` (cas `0x18` et `8`) peint `0x66ffffff` plein écran avant
    /// `0055e500` : sur fond noir, le coin vaut (102, 102, 102) et le bleu
    /// intérieur du panneau reste (41, 172, 255) (voile posé avant les fiches).
    ///
    /// ```bash
    /// # Xvnc avec GLX : sans GLX, le framebuffer miniquad reste vide.
    /// __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json \
    /// LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe Xvnc :96 -geometry 1280x720 \
    ///   -depth 24 -SecurityTypes None -AlwaysShared -rfbport 5996 &
    /// DISPLAY=:96 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
    /// REBORN_TEST_CAPTURE=/tmp/fenetre-famille REBORN_TEST_W=1280 REBORN_TEST_H=720 \
    ///   cargo test --locked -p reborn-app p24_scrim_capture -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn p24_scrim_capture() {
        use macroquad::prelude::*;
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let read =
            |k: &str, d: i32| std::env::var(k).map_or(d, |v| v.parse().expect("entier attendu"));
        let mut conf = crate::window_conf();
        conf.window_width = read("REBORN_TEST_W", 1280);
        conf.window_height = read("REBORN_TEST_H", 720);
        conf.window_resizable = false;
        macroquad::Window::from_config(conf, async move {
            fn rgb_of(image: &macroquad::texture::Image, x: u32, y: u32) -> [i32; 3] {
                let c = image.get_pixel(x, y);
                [
                    (c.r * 255.).round() as i32,
                    (c.g * 255.).round() as i32,
                    (c.b * 255.).round() as i32,
                ]
            }
            let screen = LoadingScreen::load(&cache).unwrap();
            let lang = LoadedLang::load(&cache.join("lang/22.pak_001.bin")).unwrap();
            let mut log = QuestLog::load(&cache).unwrap();
            let def = log.def("Breeding1").unwrap().clone();
            let size = [screen_width() as u32, screen_height() as u32];
            let width = (size[0] * 640 / size[1]) as i32;
            let view = Viewport::new([width as u32, 640], size).unwrap();
            let unit = vec2(size[0] as f32 / width as f32, size[1] as f32 / 640.);
            let out = std::env::var("REBORN_TEST_CAPTURE").ok();
            let blue_at = vec2(425., 460.) * unit;
            // `Image::get_pixel` lit les lignes de bas en haut (le PNG est
            // remis à l'endroit par `export_png`) : on repasse en coordonnées
            // écran pour échantillonner ce qui est affiché.
            let at = |image: &macroquad::texture::Image, p: Vec2| {
                rgb_of(image, p.x.round() as u32, size[1] - 1 - p.y.round() as u32)
            };

            // P24 (Intro) : 28_002 frame 48 à 1,33 et voile 0x66ffffff.
            let intro = Panel::load(&cache, &lang, &def, &log, Phase::Intro, None).unwrap();
            assert_eq!(intro.phase, Phase::Intro);
            let (_, panel) = intro.images.iter().find(|(i, _)| *i == 1).unwrap();
            assert_eq!((panel.scale, panel.frame), (HD, 48));
            assert_eq!(origin(&intro.rows, 1, width), Some(vec2(686., 333.)));
            clear_background(BLACK);
            intro.draw(&screen, view, unit, width, 0);
            let image = get_screen_data();
            if let Some(dir) = &out {
                image.export_png(&format!("{dir}/p24-intro.png"));
            }
            let a = at(&image, vec2(2., 2.));
            let b = at(&image, vec2(size[0] as f32 - 3., 2.));
            assert!(
                a.iter().chain(b.iter()).all(|c| (c - 102).abs() <= 3),
                "voile P24 attendu ~102, coins {a:?} / {b:?}"
            );
            let blue = at(&image, blue_at);
            assert!(
                (blue[0] - 41).abs() <= 6
                    && (blue[1] - 172).abs() <= 6
                    && (blue[2] - 255).abs() <= 6,
                "bleu P24 attendu (41,172,255), obtenu {blue:?}"
            );

            // P8 (Tasks) : même voile, avant les fiches.
            assert!(log.accept("Breeding1", 100));
            let tasks = Panel::load(&cache, &lang, &def, &log, Phase::Tasks, None).unwrap();
            assert_eq!(tasks.phase, Phase::Tasks);
            clear_background(BLACK);
            tasks.draw(&screen, view, unit, width, 0);
            let image = get_screen_data();
            if let Some(dir) = &out {
                image.export_png(&format!("{dir}/p8-tasks.png"));
            }
            let a = at(&image, vec2(2., 2.));
            let b = at(&image, vec2(size[0] as f32 - 3., 2.));
            assert!(
                a.iter().chain(b.iter()).all(|c| (c - 102).abs() <= 3),
                "voile P8 attendu ~102, coins {a:?} / {b:?}"
            );
        });
    }
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn go_to_placement_private_cache() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        macroquad::Window::from_config(crate::window_conf(), async move {
            let mut log = QuestLog::load(&cache).unwrap();
            let def = log.def("Placement1").unwrap().clone();
            assert!(log.accept(&def.name, 100));
            let mut screen = LoadingScreen::load(&cache).unwrap();
            screen.projection.as_mut().unwrap().passage.begin(0);
            screen
                .projection
                .as_ref()
                .unwrap()
                .update_camera(1000, reborn_core::tutorial::Stage::Exhausted, false)
                .unwrap();
            let scene = screen.projection.as_ref().unwrap();
            let (task_index, task) = def
                .tasks
                .iter()
                .enumerate()
                .filter_map(|(index, key)| log.tasks.get(key).map(|task| (index, task.clone())))
                .find(|(_, task)| {
                    matches!(task.kind, 4 | 29)
                        && task.f0 == 2
                        && task.c == 1
                        && task.d == 0
                        && task.e == 0
                        && go_to_available(task, 0, scene.go_context(task))
                })
                .expect("Placement1 has no sourced GO target in the private village");
            let lang = LoadedLang::load(&cache.join("lang/22.pak_001.bin")).unwrap();
            let panel = Panel::load(&cache, &lang, &def, &log, Phase::Tasks, Some(scene)).unwrap();
            let mut refreshed_panel =
                Panel::load(&cache, &lang, &def, &log, Phase::Tasks, Some(scene)).unwrap();
            let size = [
                macroquad::prelude::screen_width() as u32,
                macroquad::prelude::screen_height() as u32,
            ];
            let width = size[0] * 640 / size[1];
            let view = Viewport::new([width, 640], size).unwrap();
            let start = origin(&panel.rows, 11, width as i32).unwrap();
            let list = panel.list.as_ref().unwrap();
            for (index, key) in def.tasks.iter().enumerate() {
                let task = &log.tasks[key];
                if matches!(task.kind, 4 | 29) && scene.go_context(task).target_exists {
                    assert!(list.objectives[index].go_to.is_some());
                    let at = row_pivot(&panel.rows, start, list.frame.half_size().unwrap(), index)
                        + row_offset(&panel.rows, 19);
                    assert_eq!(
                        panel.go_to_task_at(at, width as i32, &log).unwrap().name,
                        task.name
                    );
                }
            }
            assert!(list.objectives[task_index].go_to.is_some());
            let button = row_pivot(
                &panel.rows,
                start,
                list.frame.half_size().unwrap(),
                task_index,
            ) + row_offset(&panel.rows, 19);
            assert_eq!(
                panel
                    .go_to_task_at(button, width as i32, &log)
                    .unwrap()
                    .name,
                task.name
            );
            macroquad::prelude::clear_background(macroquad::prelude::BLACK);
            scene
                .draw(
                    size,
                    1000,
                    reborn_core::tutorial::Stage::Exhausted,
                    false,
                    false,
                    false,
                    None,
                )
                .unwrap();
            panel.draw(
                &screen,
                view,
                vec2(size[0] as f32 / width as f32, size[1] as f32 / 640.),
                width as i32,
                1000,
            );
            if let Ok(path) = std::env::var("REBORN_TEST_CAPTURE_GO") {
                get_screen_data().export_png(&path);
            }
            let unit = vec2(size[0] as f32 / width as f32, size[1] as f32 / 640.);
            let mut hud = screen.preview.take().unwrap();
            let arrow_before = scene
                .go_target_arrow(
                    width,
                    &task,
                    1000,
                    hud.pointer_frame_height(GO_POINTER, 1000).unwrap(),
                )
                .unwrap();
            assert!(hud.quests.get_mut().accept(&def.name, 100));
            let scene = screen.projection.as_mut().unwrap();
            let before = scene.camera_center_for_test().unwrap();
            hud.quest_panel.replace(Some(panel));
            assert!(hud.release_at_with_scene(
                size,
                button * unit,
                1000,
                None,
                Some(&mut *scene),
                1000,
            ));
            assert!(hud.quest_panel.borrow().is_none());
            assert!(!hud.guide_habitat.get());
            assert_eq!(
                hud.go_pointer_task
                    .borrow()
                    .as_ref()
                    .map(|(quest, target)| (quest.as_str(), target.name.as_str())),
                Some((def.name.as_str(), task.name.as_str()))
            );
            assert_eq!(
                hud.active_go_pointer_task()
                    .as_ref()
                    .map(|target| target.name.as_str()),
                Some(task.name.as_str())
            );
            scene
                .update_camera(1500, reborn_core::tutorial::Stage::Exhausted, false)
                .unwrap();
            assert_ne!(before, scene.camera_center_for_test().unwrap());
            let arrow = scene
                .go_target_arrow(
                    width,
                    &task,
                    1500,
                    hud.pointer_frame_height(GO_POINTER, 1500).unwrap(),
                )
                .unwrap();
            assert!(arrow.x.is_finite() && arrow.y.is_finite());
            assert_ne!(arrow_before, arrow);
            let scene = screen.projection.as_ref().unwrap();
            macroquad::prelude::clear_background(macroquad::prelude::BLACK);
            scene
                .draw(
                    size,
                    1500,
                    reborn_core::tutorial::Stage::Exhausted,
                    false,
                    false,
                    false,
                    None,
                )
                .unwrap();
            hud.draw_pointer(GO_POINTER, arrow, 1500, unit);
            if let Ok(path) = std::env::var("REBORN_TEST_CAPTURE_GO") {
                get_screen_data().export_png(&path);
            }
            {
                let quest_log = hud.quests.get_mut();
                quest_log.on_village_entity_event(task.kind, &task.entity, 1, 1501);
                quest_log.on_village_objective(task.kind, &task.entity, 1501);
                assert!(quest_log.is_task_done(&def.name, &task.name));
                refreshed_panel.refresh_counts(quest_log, &cache).unwrap();
                let objective = &refreshed_panel.list.as_ref().unwrap().objectives[task_index];
                assert_eq!(objective.count, u32::from(task.c));
                assert_eq!(objective.text_row, 16);
                assert!(objective.go_to.is_none());
            }
            assert!(hud.active_go_pointer_task().is_none());
            assert!(hud.go_pointer_task.borrow().is_none());
        });
    }
}
