//! Panneau de première ouverture P55, d'après le chemin 00504e98. Voir research/78.
use super::*;
#[path = "hud.rs"]
pub(super) mod hud;
use reborn_core::anim::{Timeline, DEFAULT_TICK_MS};
use reborn_formats::bsprite::{aframe_index, fmodule_index, Module};

// Profil HD, 006e1c60 et 006e1ebc.
/// Centre vertical de la réplique de Sid, mesuré sur la capture complète
/// de l'original du 31 décembre 2026 (1914 × 1048, unité = 1,6375) :
/// cadre blanc 216..528 px, bleu 230..514 px, centre 372 px = **227 u/640**.
/// research/223 §8 ; la capture 1305 × 662 est un recadrage de la même
/// image (décalage 79, 153), pas un écran complet (research/223 §11).
const QUEST_REPLY_CENTER_Y: i32 = 227;

const HD: f32 = 1.33;
const MARGIN: i32 = 30;
const LOW_PROFILE_EDGE: u32 = 0x141;

fn companion_ratio(bytes: &[u8]) -> Option<u32> {
    let value = std::str::from_utf8(bytes).ok()?.trim();
    let digits = value.as_bytes();
    if digits.len() != 2 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(u32::from(digits[1] - b'0') << 8 | u32::from(digits[0] - b'0'))
}

fn portrait_profile_scale(
    size: [u32; 2],
    table_ratio: u32,
    sprite_flags: u32,
    extra_flags: u32,
) -> f32 {
    let compact = size[0].min(size[1]) < LOW_PROFILE_EDGE;
    let table_marker = table_ratio == 0 && compact;
    let mut scale = if table_ratio > 0 && table_ratio != 0x101 {
        (table_ratio >> 8) as f32 / (table_ratio & 0xff) as f32
    } else {
        1.0
    };
    if table_ratio == 0 && compact && ((extra_flags >> 8) & 3) != 0 {
        scale = 0.5;
    }
    let sprite_scale_flag = sprite_flags & (1 << 26) != 0;
    if !compact && sprite_scale_flag {
        scale *= 2.0;
    } else if compact && !table_marker && !sprite_scale_flag {
        scale *= 0.5;
    }
    scale
}

fn records(mut bytes: &[u8]) -> Option<Vec<Vec<i16>>> {
    let mut rows = Vec::new();
    while !bytes.is_empty() {
        let n = usize::try_from(i16::from_le_bytes(bytes.get(8..10)?.try_into().ok()?)).ok()?;
        let (row, rest) = bytes.split_at_checked(2 * (5 + n))?;
        let words: Vec<_> = row
            .chunks_exact(2)
            .map(|p| i16::from_le_bytes([p[0], p[1]]))
            .collect();
        if !matches!((words[0], n), (1, 25) | (2, 20) | (7, 11)) {
            return None;
        }
        rows.push(words);
        bytes = rest;
    }
    Some(rows)
}

pub(super) struct Sprite {
    pub(super) texture: Texture2D,
    pub(super) header: BspriteHeader,
    extra_flags: u32,
}

impl Sprite {
    // 006e1f58 : les archives de base sont incomplètes pour de nombreuses
    // poses de bébé. Utiliser l’entrée AuroraX du même modèle (recherche 267).
    pub(super) fn animal(cache: &Path, id: u16) -> Option<Self> {
        let file = reborn_formats::tables::sprite_archive(id)?;
        let (archive, _) = file.split_once('_')?;
        let root = cache.join("amz");
        let mut parts = Vec::new();
        if root.join(archive).is_file() {
            parts.push(archive.to_owned());
        } else {
            for i in 1.. {
                let name = format!("{archive}.split_{i:04}");
                if !root.join(&name).is_file() {
                    break;
                }
                parts.push(name);
            }
        }
        let names = parts.iter().map(String::as_str).collect::<Vec<_>>();
        let (image, extra_flags) =
            crate::loading::village::panorama::amz_image(cache, &names, usize::from(id % 100))?;
        let texture = Texture2D::from_rgba8(image.header.width, image.header.height, &image.rgba);
        Some(Self {
            texture,
            header: image.header,
            extra_flags,
        })
    }

    pub(super) fn load(cache: &Path, id: i16, frames: &[usize]) -> Option<Self> {
        let base = format!("{}_{:03}", 24 + 2 * (id / 100), id % 100);
        // Séries 40+ : les atlas de l'APK sont packés `40.pak_000`,
        // `40.pak_003` (nom lu dans `book.rs`), pas `40_000`.
        let packed = base.replacen('_', ".pak_", 1);
        let (name, header) = match load_header(cache, &base) {
            Some(header) => (base, header),
            None => {
                let header = load_header(cache, &packed)?;
                (packed, header)
            }
        };
        for &i in frames {
            let frame = header.frames.get(i)?;
            let start = frame.first_fmodule as usize;
            // 00553e64, P11 : repos vide des animations 2 à 6. Aucune
            // primitive à charger ou à peindre (research/148).
            if name == "24_001"
                && i == 5
                && frame.fmodule_count == 0
                && frame.bounds.is_some_and(|b| b.w == 0 && b.h == 0)
            {
                continue;
            }
            if frame.bounds?.h == 0 {
                return None;
            }
            for fm in header
                .fmodules
                .get(start..start + frame.fmodule_count as usize)?
            {
                if fm.flags & 0x3c != 0
                    || !matches!(
                        header.modules.get(fmodule_index(fm))?,
                        Module::Image { .. } | Module::FillRect { .. } | Module::Marker { .. }
                    )
                {
                    return None;
                }
            }
        }
        Some(Self {
            texture: load_texture(&cache.join(format!("textures/{name}.png")))?,
            header,
            extra_flags: reborn_formats::bsprite::parse_bsprite_extra_flags(
                &std::fs::read(cache.join("meta").join(format!("{name}.bin"))).ok()?,
            )?,
        })
    }

    pub(super) fn bounds(&self, index: usize, pos: Vec2) -> Option<Rect> {
        let b = self.header.frames.get(index)?.bounds?;
        Some(Rect::new(
            pos.x + f32::from(b.x),
            pos.y + f32::from(b.y),
            f32::from(b.w),
            f32::from(b.h),
        ))
    }

    pub(super) fn draw(&self, index: usize, pos: Vec2, scale: Vec2) {
        self.draw_oriented(index, pos, scale, false);
    }

    /// Dessine la frame avec une couleur multiplicatrice (voile bleu des
    /// articles verrouillés de P19).
    pub(super) fn draw_tinted(&self, index: usize, pos: Vec2, scale: Vec2, tint: Color) {
        self.draw_flags_tint(index, pos, scale, 0, 1., tint);
    }

    fn draw_oriented(&self, index: usize, pos: Vec2, scale: Vec2, mirror: bool) {
        self.draw_flags(index, pos, scale, u8::from(mirror));
    }

    fn draw_flags(&self, index: usize, pos: Vec2, scale: Vec2, flags: u8) {
        self.draw_flags_tint(index, pos, scale, flags, 1., WHITE);
    }
    fn draw_flags_alpha(&self, index: usize, pos: Vec2, scale: Vec2, flags: u8, alpha: f32) {
        self.draw_flags_tint(index, pos, scale, flags, alpha, WHITE);
    }
    fn draw_flags_tint(
        &self,
        index: usize,
        pos: Vec2,
        scale: Vec2,
        flags: u8,
        alpha: f32,
        tint: Color,
    ) {
        let frame = &self.header.frames[index];
        let start = frame.first_fmodule as usize;
        for fm in &self.header.fmodules[start..start + frame.fmodule_count as usize] {
            let position = |w, h| {
                let (offset, _) = reborn_core::anim::module_placement(*fm, [w, h], flags);
                pos + scale * vec2(offset[0] as f32, offset[1] as f32)
            };
            match self.header.modules[fmodule_index(fm)] {
                Module::Image { x, y, w, h } => {
                    // 0078c64c : translation locale (miroirs X/Y), puis quart
                    // de tour horaire autour de l'origine du sprite si le
                    // masque 4 est présent. draw_texture_ex tourne autour du
                    // pivot écran ; on lui passe donc le rectangle non tourné.
                    let dx = if flags & 1 == 0 {
                        i32::from(fm.x)
                    } else {
                        -i32::from(fm.x) - i32::from(w)
                    };
                    let dy = if flags & 2 == 0 {
                        i32::from(fm.y)
                    } else {
                        -i32::from(fm.y) - i32::from(h)
                    };
                    let p = pos + scale * vec2(dx as f32, dy as f32);
                    let combined = flags ^ fm.flags;
                    let rotated = flags & 4 != 0;
                    draw_texture_ex(
                        &self.texture,
                        p.x,
                        p.y,
                        Color {
                            a: alpha,
                            r: tint.r,
                            g: tint.g,
                            b: tint.b,
                        },
                        DrawTextureParams {
                            source: Some(Rect::new(x as f32, y as f32, w as f32, h as f32)),
                            dest_size: Some(scale * vec2(w as f32, h as f32)),
                            flip_x: combined & 1 != 0,
                            flip_y: combined & 2 != 0,
                            rotation: if rotated {
                                std::f32::consts::FRAC_PI_2
                            } else {
                                0.
                            },
                            pivot: rotated.then_some(pos),
                            ..Default::default()
                        },
                    )
                }
                Module::FillRect { color, w, h } => {
                    let p = position(w, h);
                    let [a, r, g, b] = color.to_be_bytes();
                    draw_rectangle(
                        p.x,
                        p.y,
                        scale.x * w as f32,
                        scale.y * h as f32,
                        Color::from_rgba(r, g, b, (a as f32 * alpha) as u8),
                    );
                }
                Module::Marker { .. } => {}
                _ => unreachable!("modules validés au chargement"),
            }
        }
    }
}

pub(super) struct Dialogue {
    rows: Vec<Vec<i16>>,
    lines: Vec<DialogueLine>,
    cursor: Cursor,
    story_background: Option<Sprite>,
    portrait: Sprite,
    portrait_ratio: u32,
    tail: Sprite,
    bubble: Sprite,
    arrow: Sprite,
    space: f32,
    height: i32,
    leading: i32,
    opened_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cursor {
    Line(usize),
    Closed,
}

impl Cursor {
    // 006f3618 puis 006f3fdc et 006f4180, file initiale isolée.
    fn activate(&mut self, count: usize) -> bool {
        let Self::Line(index) = *self else {
            return false;
        };
        *self = if index + 1 < count {
            Self::Line(index + 1)
        } else {
            Self::Closed
        };
        true
    }
}

struct DialogueLine {
    portrait: usize,
    text: String,
    side: usize,
}

// 005e1844 cas 55 : table 0165b5e0 indexée par UI+0xb1c, garde `< 0xc`.
// Les douze entrées sont 8, 9, 10, 11, 12, 17, 18, 19, 0, 0, 0, 20 ; seuls
// les indices dont la frame existe dans 26_003 sont retenus ici (les indices
// 8 à 10 rendent la frame 0, vide, et l'indice 11 la frame 20 n'est employé
// que par `Dialog_DinoWorldDialog*`, non implémentés). research/277.
const PORTRAIT_FRAMES: [usize; 8] = [8, 9, 10, 11, 12, 17, 18, 19];

const INTRO_LINES: [(&str, usize); 6] = [
    ("Dialog_NewStoryDialog_1_1", 0),
    ("Dialog_NewStoryDialog_1_4", 1),
    ("Dialog_NewStoryDialog_1_5", 0),
    ("Dialog_NewStoryDialog_1_6", 1),
    ("Dialog_NewStoryDialog_1_7", 0),
    ("Dialog_NewStoryDialog_1_8", 1),
];

// 004e7784 cas 2, appels 006f36cc : la file du second dialogue vient de
// `reborn_core::tutorial::SECOND_STORY_LINES` (research/84 et 99).
fn script(second_story: bool) -> &'static [(&'static str, usize)] {
    if second_story {
        &reborn_core::tutorial::SECOND_STORY_LINES
    } else {
        &INTRO_LINES
    }
}

/// Découpe un texte aux espaces. `00790168` pèse les mots avec l'espace qui
/// les suit : un mot non final compte un espace de plus dans le test de
/// débordement (la ligne 1 anglaise 443 + espace = 450 dépasse 444 et coupe
/// avant « heads » ; la dernière ligne française reste à 441). Un mot seul
/// plus large que la zone reste refusé.
fn wrap_with(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Option<String> {
    let mut lines = Vec::new();
    let space = measure(" ");
    for paragraph in text.lines() {
        let words: Vec<&str> = paragraph.split(' ').collect();
        let mut line = String::new();
        for (i, word) in words.iter().enumerate() {
            if measure(word) > width {
                return None;
            }
            let trailing = if i + 1 < words.len() { space } else { 0. };
            if !line.is_empty() {
                if measure(&line) + space + measure(word) + trailing > width {
                    lines.push(std::mem::take(&mut line));
                } else {
                    line.push(' ');
                }
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn wrap(text: &str, width: f32, font: &Font<'_>) -> Option<String> {
    wrap_with(text, width, |s| font.line_width(s))
}

/// `00619f8c` : hauteur du texte comptée pour dimensionner la bulle.
///
/// Le premier argument (titre) vide compte une ligne de plus que le texte
/// (`L = lignes + 1`) et `fVar11 = DAT_019860d0 × 10` ajoute 10 u en profil
/// standard (`004a6240` : 1,0 entre 321 et 2047 px de côté). La source lit
/// hauteur 23 et interligne 4 (`0078f380`/`0078f350`, marqueurs de la frame 0
/// de `1_000`) : pour 3 lignes, `10 + 23×4 + 4×3 = 114`, soit 174 u avec les
/// 2 × 30 u de marge. La capture de référence (1914 × 1048) mesure un cadre
/// blanc de 216..528 px = **190 u** (bleu 173,4 u, centre 227 u) : l'écart de
/// 16 u vaut exactement `4 × L`. En prenant la hauteur de ligne 27 (23 + 4)
/// comme terme de hauteur, la règle redonne **190 u**, conforme à la mesure.
/// L'appelant exact de `00619f8c` pour la réplique n'est pas identifié
/// (U040) ; la capture reste la référence de calibrage.
fn quest_reply_text_height(lines: i32, line_height: i32, leading: i32) -> i32 {
    let counted = lines + 1;
    10 + line_height * counted + leading * (counted - 1)
}

/// `00619f8c` : `extra` est la hauteur étirée de la frame 59, `half` la
/// demi-hauteur de la bulle (frames 58 + 59 + 60) et `center` le centre
/// vertical. Le panneau ne descend pas sous `max_bottom` (sommet de la flèche
/// moins le jour mesuré), puis le centre est borné par la marge de 30 de
/// chaque côté de l'écran. `top_bottom` = `[h58, h60]` déjà multipliés par `k`.
fn quest_reply_layout(
    lines: i32,
    line_height: i32,
    leading: i32,
    top_bottom: [i32; 2],
    margin: i32,
    max_bottom: i32,
) -> (i32, i32, i32) {
    let text = quest_reply_text_height(lines, line_height, leading);
    let extra = (text + 2 * margin - top_bottom[0] - top_bottom[1]).max(0);
    let half = (top_bottom[0] + extra + top_bottom[1]) / 2;
    let brut = (max_bottom - half).min(QUEST_REPLY_CENTER_Y);
    let lo = half + margin;
    let hi = (640 - half - margin).max(lo);
    (extra, half, brut.clamp(lo, hi))
}

/// Origine de la queue (frame 363 de `24_004`, 57 × 40 u, x de −57 à 0) pour la
/// réplique : son bord droit tombe sur le bord gauche du cadre de la bulle
/// (`anchor.x − 255`) et son centre ~50 u au-dessus du centre vertical, comme
/// sur la capture (triangle blanc 270..302 × 165..189 u). La file P55 garde
/// l'ancrage de sa ligne (`rows[3]` / `rows[8]`).
fn quest_reply_tail_origin(anchor_x: f32, center: i32) -> [f32; 2] {
    [anchor_x - 255.0, (center - 50) as f32]
}

// Réplique de Sid au retour au village : c'est le même widget P55 (19_055)
// qu'une seule ligne, celle que la capture du propriétaire du 30 décembre
// montre en anglais. Clé `.LANG` `TutorialsTutorial_Quest_QuestGiver`,
// présente dans les 22 langues du cache et dans le `.so` (research/193).
const QUEST_GIVER_LINES: [(&str, usize); 1] = [("TutorialsTutorial_Quest_QuestGiver", 0)];

#[cfg(test)]
mod quest_giver_tests {
    /// La réplique de Sid est bien la clé du widget de quête : aucune autre
    /// clé `Tutorials*Quest*` ne parle de la quête (research/213, relevé des
    /// 31 clés `TutorialsTutorial_Quest_*` du cache du propriétaire).
    #[test]
    fn la_replique_de_sid_garde_la_cle_du_widget_de_quete() {
        assert_eq!(
            super::QUEST_GIVER_LINES,
            [("TutorialsTutorial_Quest_QuestGiver", 0)]
        );
    }
}

/// Clé `.LANG` d'une réplique de `Dialog_NewStoryDialog_<série>_<n>`.
/// Les séries 18 et 19 numérotent sur deux chiffres (22.pak_000, appels
/// `006f36cc` de 004fed2c et 005008a0). research/277.
fn story_key(series: u32, index: usize) -> String {
    match series {
        // 00507fac : sept répliques `Dialog_BGTransition_Dialog_01` à `_07`.
        100 => format!("Dialog_BGTransition_Dialog_{index:02}"),
        // 005094cc : introduction puis Manny et Sid en alternance, dans l'ordre
        // des appels `00457c9c` de la fonction (research/282).
        101 => LAND_EXPANSION_KEYS
            .get(index.wrapping_sub(1))
            .copied()
            .unwrap_or_default()
            .to_owned(),
        // 0050a68c : cinq répliques `Dialog_Expansion2_01` à `_05`.
        102 => format!("Dialog_Expansion2_{index:02}"),
        18 | 19 => format!("Dialog_NewStoryDialog_{series}_{index:02}"),
        _ => format!("Dialog_NewStoryDialog_{series}_{index}"),
    }
}

/// Clés de `005094cc` dans l'ordre de ses appels `00457c9c` :
/// `IntroDialogueSid`, `Manny1`, `Sid1`, `Manny2`, `Sid2`, `Manny3`, `Sid3`.
const LAND_EXPANSION_KEYS: [&str; 7] = [
    "Dialog_LandExpansionIntroDialogueSid",
    "Dialog_LandExpansionDialogueManny1",
    "Dialog_LandExpansionDialogueSid1",
    "Dialog_LandExpansionDialogueManny2",
    "Dialog_LandExpansionDialogueSid2",
    "Dialog_LandExpansionDialogueManny3",
    "Dialog_LandExpansionDialogueSid3",
];

#[cfg(test)]
mod story_key_tests {
    /// Les clés des trois séries de `00505f54` : transition de décor
    /// (`00507fac`), agrandissement du territoire (`005094cc`, noms alternés
    /// Manny/Sid) et seconde extension (`0050a68c`).
    #[test]
    fn les_series_de_transition_nomment_leurs_repliques() {
        assert_eq!(
            super::story_key(100, 1),
            "Dialog_BGTransition_Dialog_01".to_string()
        );
        assert_eq!(
            super::story_key(100, 7),
            "Dialog_BGTransition_Dialog_07".to_string()
        );
        assert_eq!(
            super::story_key(101, 1),
            "Dialog_LandExpansionIntroDialogueSid".to_string()
        );
        assert_eq!(
            super::story_key(101, 2),
            "Dialog_LandExpansionDialogueManny1".to_string()
        );
        assert_eq!(
            super::story_key(101, 7),
            "Dialog_LandExpansionDialogueSid3".to_string()
        );
        assert_eq!(super::story_key(102, 5), "Dialog_Expansion2_05".to_string());
        // Les séries de niveau gardent leur forme.
        assert_eq!(
            super::story_key(15, 3),
            "Dialog_NewStoryDialog_15_3".to_string()
        );
        assert_eq!(
            super::story_key(19, 8),
            "Dialog_NewStoryDialog_19_08".to_string()
        );
    }
}

impl Dialogue {
    pub(super) fn load(
        cache: &Path,
        lang: &LoadedLang,
        header: &BspriteHeader,
        mapping: &[Option<u32>],
        advances: &[f32],
        second_story: bool,
    ) -> Option<Self> {
        Self::build(
            cache,
            lang,
            header,
            mapping,
            advances,
            script(second_story),
            "file P55 du niveau 2",
        )
    }

    /// Le dialogue de Sid qui dit de cliquer sur la quête : même widget, une
    /// seule réplique, du côté gauche (portrait à gauche, bulle à droite).
    pub(super) fn quest_giver(
        cache: &Path,
        lang: &LoadedLang,
        header: &BspriteHeader,
        mapping: &[Option<u32>],
        advances: &[f32],
    ) -> Option<Self> {
        Self::build(
            cache,
            lang,
            header,
            mapping,
            advances,
            &QUEST_GIVER_LINES,
            "réplique de Sid",
        )
    }

    pub(super) fn level_story(
        cache: &Path,
        lang: &LoadedLang,
        series: u32,
        actors: &[(usize, usize)],
    ) -> Option<Self> {
        let header = load_header(cache, "1_000")?;
        let mapping = glyph_mapping(
            &std::fs::read_to_string(cache.join("fonts/glyph-map.json")).ok()?,
            "1_000",
        )?;
        let advances = font_metrics(&header).0;
        // Les introductions des trois transitions passent par P3 (006f4ae8).
        let first = if matches!(series, 101 | 102) { 2 } else { 1 };
        let keys: Vec<_> = (first..first + actors.len())
            .map(|i| story_key(series, i))
            .collect();
        let lines: Vec<_> = keys
            .iter()
            .zip(actors)
            .map(|(key, &(_, side))| (key.as_str(), side))
            .collect();
        let mut dialogue = Self::build(
            cache,
            lang,
            &header,
            &mapping,
            &advances,
            &lines,
            "suite de niveau",
        )?;
        // 006f4ae8, argument SP+30 de 006f36cc (recherche 282 §15).
        let id = match series {
            18 | 100..=102 => 302,
            3 | 5 | 6 | 7 | 9 | 11 | 15 | 17 | 19 => 303,
            8 | 10 | 12 | 14 | 16 => 305,
            4 | 13 => 306,
            _ => return None,
        };
        let packs = cache.with_added_extension("story");
        let assets = if packs.is_dir() {
            packs.as_path()
        } else {
            cache
        };
        if id != 303 {
            dialogue.story_background = Some(Sprite::load(assets, id, &[0])?);
        }
        if packs.is_dir() {
            dialogue.portrait = Sprite::load(assets, dialogue.rows[1][5], &PORTRAIT_FRAMES)?;
        }
        for (line, &(actor, _)) in dialogue.lines.iter_mut().zip(actors) {
            line.portrait = actor
        }
        Some(dialogue)
    }
    fn build(
        cache: &Path,
        lang: &LoadedLang,
        header: &BspriteHeader,
        mapping: &[Option<u32>],
        advances: &[f32],
        keys: &[(&str, usize)],
        who: &str,
    ) -> Option<Self> {
        macro_rules! need {
            ($value:expr, $why:expr) => {
                match $value {
                    Some(value) => value,
                    None => return None,
                }
            };
        }
        let rows = need!(
            std::fs::read(cache.join("panels/19_055.bin"))
                .ok()
                .and_then(|raw| records(&raw)),
            "panels/19_055.bin absent ou illisible"
        );
        if rows.len() != 12
            || rows[..5].iter().any(|r| r[0] != 1)
            || rows[5][0] != 7
            || rows[0][5..7] != [303, 0]
            || rows[0][28] != 3
            || rows[1][6] as usize != PORTRAIT_FRAMES[0]
            || rows[1][14] != 0
            || rows[6][0] != 1
            || rows[6][27] != rows[0][1]
            || rows[2][5] != 202
            || rows[4][5] != 200
            || rows[4][27] != rows[0][1]
            || rows[3][5] != 4
            || rows[1][5] != 103
            || [0, 1, 3].iter().any(|&i: &usize| rows[i][10] != 1)
            || [1, 2, 3].iter().any(|&i: &usize| rows[i][27] != rows[0][1])
            || rows[5][11] != rows[0][1]
            || rows[5][7] != 1
        {
            return None;
        }
        let Some(first) = header.frames.first() else {
            return None;
        };
        let start = first.first_fmodule as usize;
        if first.fmodule_count < 3 {
            return None;
        }
        let markers = need!(
            header.fmodules.get(start..start + 3),
            "modules de police de 19_055 absents"
        );
        let height = i32::from(markers[1].y) - i32::from(markers[0].y);
        let leading = i32::from(markers[2].y) - i32::from(markers[1].y);
        let space = need!(
            mapping
                .iter()
                .position(|&cp| cp == Some(' ' as u32))
                .and_then(|at| advances.get(at))
                .copied(),
            "avance de l'espace absente (police 1_000)"
        );
        let font = Font::new(
            Atlas { id: 2, header },
            Some(mapping),
            advances,
            space,
            (height + leading) as f32,
        );
        let mut lines = Vec::with_capacity(keys.len());
        for &(key, side) in keys {
            let text = need!(lang.get(key), format!("clé .LANG absente : {key}"));
            for c in text.chars().chain([' ']).filter(|&c| c != '\n') {
                let frame = need!(
                    font.glyph(c).and_then(|glyph| header.frames.get(glyph)),
                    format!("glyphe absent de 19_055 : {c:?}")
                );
                if frame.fmodule_count == 0
                    || header.fmodules.get(frame.first_fmodule as usize)?.module != 0
                {
                    return None;
                }
            }
            let text_row = &rows[if side == 0 { 5 } else { 10 }];
            let wrapped = need!(
                wrap(text, text_row[5] as f32, &font),
                format!("texte trop large pour {} : {key}", text_row[5])
            );
            lines.push(DialogueLine {
                portrait: side,
                text: wrapped,
                side,
            });
        }
        let arrow = need!(
            Sprite::load(
                cache,
                rows[4][5],
                &[rows[4][6] as usize, rows[9][6] as usize],
            ),
            "sprite de flèche 28_000 absent du cache"
        );
        let anim = need!(arrow.header.anims.first().copied(), "flèche sans animation");
        let af = need!(
            arrow.header.aframes.get(anim.first_aframe as usize),
            "animation de flèche sans première image"
        );
        if anim.aframe_count == 0 || af.flags != 0 || aframe_index(af) != rows[4][6] as usize {
            return None;
        }
        let start = usize::from(anim.first_aframe);
        for step in arrow
            .header
            .aframes
            .get(start..start + usize::from(anim.aframe_count))?
        {
            if step.flags & 0x38 != 0 {
                return None;
            }
            let frame = arrow.header.frames.get(aframe_index(step))?;
            if frame.bounds?.h == 0 {
                return None;
            }
        }
        let _ = Timeline::new(
            anim,
            &arrow.header.aframes,
            arrow.header.frames.len(),
            DEFAULT_TICK_MS,
        )?;
        let bubble = need!(
            Sprite::load(cache, rows[2][5], &[58, 59, 60]),
            "bulle 28_002 frames 58/59/60 absente du cache"
        );
        let height_fixed = [58, 60]
            .map(|i| (bubble.header.frames[i].bounds.unwrap().h as f32 * HD) as i32)
            .iter()
            .sum::<i32>();
        if height <= 0 || leading < 0 || height_fixed > 640 - 2 * MARGIN {
            return None;
        }
        for line in &lines {
            let block = i32::try_from(line.text.lines().count())
                .ok()?
                .checked_mul(height + leading)?
                .checked_sub(leading)?;
            if block > 640 - 4 * MARGIN {
                return None;
            }
        }
        let portrait = need!(
            Sprite::load(cache, rows[1][5], &PORTRAIT_FRAMES),
            "portrait 26_003 frames 8/9 absent du cache"
        );
        let portrait_ratio = need!(
            std::fs::read(cache.join("blobs/27_003.bin"))
                .ok()
                .and_then(|raw| companion_ratio(&raw)),
            "blobs/27_003.bin absent du cache"
        );
        Some(Self {
            space,
            arrow,
            portrait,
            story_background: None,
            portrait_ratio,
            tail: need!(
                Sprite::load(
                    cache,
                    rows[3][5],
                    &[rows[3][6] as usize, rows[8][6] as usize],
                ),
                "queue 24_004 absente du cache"
            ),
            bubble,
            rows,
            lines,
            cursor: Cursor::Line(0),
            height,
            leading,
            opened_ms: (get_time() * 1000.) as u64,
        })
    }

    pub(super) fn draw(&self, screen: &LoadingScreen, size: [u32; 2], now: u64) {
        let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
        let Some(viewport) = Viewport::new([w, 640], size) else {
            return;
        };
        let root = &self.rows[0];
        let x = i64::from(root[2]) * i64::from(w) / 960;
        let dx = x as f32 - root[2] as f32;
        let pos = |r: &[i16]| vec2(r[2] as f32 + dx, r[3] as f32);

        let mut bg = Item::new(
            Content::Frame(
                Atlas {
                    id: 1,
                    header: self
                        .story_background
                        .as_ref()
                        .map_or(&screen.background_header, |b| &b.header),
                },
                root[6] as usize,
            ),
            pos(root).to_array(),
        );
        bg.scale = [HD * w as f32 / 960., HD];
        clear_background(BLACK);
        let texture = self
            .story_background
            .as_ref()
            .map_or(&screen.background, |b| &b.texture);
        screen.paint_with_background(
            &compose(viewport, &[bg]),
            [1.; 3],
            &screen.font_atlas,
            texture,
        );
        self.draw_widget(screen, size, now);
    }

    /// Le widget seul : portrait, queue, bulle, flèche et texte, sans le fond
    /// P55. C'est ce que montre la capture du propriétaire du 30 décembre :
    /// la réplique de Sid se pose sur le village.
    pub(super) fn draw_widget(&self, screen: &LoadingScreen, size: [u32; 2], now: u64) {
        self.draw_widget_at(screen, size, now, None);
    }

    /// Réplique de Sid qui désigne la bulle de quête : le même widget, ancré
    /// plus haut. Seul ce cas porte `QUEST_REPLY_CENTER_Y` ; la file du
    /// premier dialogue et la file du second gardent l'ancrage de la ligne
    /// du widget (`rows[2]` / `rows[7]`). research/223 §3.
    pub(super) fn draw_quest_reply(
        &self,
        screen: &LoadingScreen,
        size: [u32; 2],
        now: u64,
        max_bottom: i32,
    ) {
        self.draw_widget_at(screen, size, now, Some(max_bottom));
    }

    fn draw_widget_at(
        &self,
        screen: &LoadingScreen,
        size: [u32; 2],
        now: u64,
        max_bottom: Option<i32>,
    ) {
        let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
        let Some(viewport) = Viewport::new([w, 640], size) else {
            return;
        };
        let unit = vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT);
        let root = &self.rows[0];
        let x = i64::from(root[2]) * i64::from(w) / 960;
        let dx = x as f32 - root[2] as f32;
        let pos = |r: &[i16]| vec2(r[2] as f32 + dx, r[3] as f32);
        // `FUN_004bfba0`: /27_003=0, flags /26_003 extraFlags=0x200.
        // `FUN_004a5bb0` active DAT_019ac290 sous 321 px; dans ce profil le
        // chargeur applique 0,5, sinon `FUN_007933ac` laisse l'échelle à 1.
        // U027 : garder la dernière composition pour inspection tant que
        // le monde derrière P55 ne peut pas être dessiné.
        let current = match self.cursor {
            Cursor::Line(i) => &self.lines[i],
            Cursor::Closed => self.lines.last().expect("file initiale non vide"),
        };
        let (portrait_anchor, bubble_row, tail, arrow_row, text_row) = if current.side == 0 {
            (
                &self.rows[1],
                &self.rows[2],
                &self.rows[3],
                &self.rows[4],
                &self.rows[5],
            )
        } else {
            (
                &self.rows[6],
                &self.rows[7],
                &self.rows[8],
                &self.rows[9],
                &self.rows[10],
            )
        };
        let scale = portrait_profile_scale(
            size,
            self.portrait_ratio,
            self.portrait.header.flags,
            self.portrait.extra_flags,
        );
        // 006f4ae8 conserve le widget 1 et ne remplace que X et le miroir.
        // Réplique de quête (`max_bottom` fourni) : bulle et portrait sont posés
        // d'après la capture de l'original du 31 décembre 2026 (1914 × 1048) :
        // cadre blanc 483..1354 × 216..528, bleu 500..1337 × 230..514, anneau
        // du portrait 99..377. La capture 1305 × 662 est le même rendu recadré
        // (décalage 79, 153), pas un écran complet.
        // Centre (0,480 · w ; 0,355 · 640), échelle 1,0 de la référence 640 :
        // le cadre 511 u fait 534 u, son remplissage 488 u fait 509 u (836 px
        // mesuré) ; l'anneau du portrait 173 u = 283 px. research/223 §8.
        let quete = max_bottom.is_some();
        // Largeur du panneau = 0,436 de la largeur de l'écran, comme la
        // capture de l'original (bleu 500..1336 sur 1914 = 836 px) : cette
        // largeur est celle du **remplissage** de la frame 58/60 (488 u,
        // module FillRect), pas celle du cadre (511 u). Diviser par 511
        // rétrécissait la bulle de 4,7 % (795 px au lieu de 838 px sur la
        // capture de contrôle). `k` suit donc le rapport d'aspect.
        let k = if quete { 0.436 * w as f32 / 488.0 } else { HD };
        let anchor = if quete {
            vec2(w as f32 * 0.480, pos(bubble_row).y)
        } else {
            pos(bubble_row)
        };
        let mut portrait_pos = vec2(pos(portrait_anchor).x, pos(&self.rows[1]).y);
        if quete {
            let frame = PORTRAIT_FRAMES[current.portrait];
            let b = self
                .portrait
                .header
                .frames
                .get(frame)
                .and_then(|f| f.bounds);
            let (bx, by, bw, bh) = b.map_or((0., 0., 0., 0.), |b| {
                (b.x as f32, b.y as f32, b.w as f32, b.h as f32)
            });
            let centre = vec2(w as f32 * 0.124, 0.372 * 640.);
            portrait_pos = vec2(
                centre.x - (bx + bw * 0.5) * scale,
                centre.y - (by + bh * 0.5) * scale,
            );
        }
        self.portrait.draw_oriented(
            PORTRAIT_FRAMES[current.portrait],
            portrait_pos * unit,
            unit * scale,
            current.side == 1,
        );
        // 00619f8c, un bloc de texte court sans titre.
        let line_height = self.height + self.leading;
        let lines = current.text.lines().count() as i32;
        let block = lines * line_height - self.leading;
        let h = |i: usize| (self.bubble.header.frames[i].bounds.unwrap().h as f32 * k) as i32;
        let margin = MARGIN;
        let (extra, half, center) = match max_bottom {
            // Réplique de quête : `00619f8c` compte une ligne de plus et 10 u
            // pour dimensionner la bulle (hauteur 190 u, haut 132 u sur la
            // référence 1914 × 1048) ; le texte reste centré sur `block`.
            Some(bas) => quest_reply_layout(
                lines,
                line_height,
                self.leading,
                [h(58), h(60)],
                margin,
                bas,
            ),
            // File P55 (premier et second dialogue) : taille sur le bloc
            // visible et ancrage de la ligne du widget (`rows[2]` / `rows[7]`).
            None => {
                let extra = (block + 2 * margin - h(58) - h(60)).max(0);
                let half = (h(58) + extra + h(60)) / 2;
                let center = (anchor.y as i32).clamp(half + margin, 640 - half - margin);
                (extra, half, center)
            }
        };
        let top = center - half;
        // Réplique de quête : la queue pointée vers le portrait est attachée au
        // bord gauche de la bulle, ~50 u au-dessus de son centre (capture de
        // l'original : triangle blanc x 442..495, y 270..310 px sur 1914 × 1048,
        // soit un centre à 177 u et un bord droit sur le cadre gauche à 305 u).
        // La file P55 garde l'ancrage de sa ligne (`rows[3]`, `rows[8]`).
        let tail_pos = if quete {
            Vec2::from_array(quest_reply_tail_origin(anchor.x, center))
        } else {
            pos(tail)
        };
        self.tail.draw(tail[6] as usize, tail_pos * unit, unit);
        let draw = |i, y: i32, sy| {
            self.bubble
                .draw(i, vec2(anchor.x, y as f32) * unit, unit * k * vec2(1., sy))
        };
        draw(58, top, 1.);
        if extra > 0 {
            draw(59, top + h(58), extra as f32 / h(59) as f32);
        }
        draw(60, top + h(58) + extra, 1.);
        // Flèche de P55 (`28_000`, animation 0, UI+0x1758), **verte** : c'est
        // la flèche « suite » des dialogues normaux, posée par `00619f8c` au
        // Y du bas de bulle + `016587ac` (46). La réplique de quête ne la
        // porte pas : elle affiche la flèche orange du pointage
        // (`hud.rs::draw_quest_pointer`). research/223 §2.
        if !quete {
            if let Some(&anim) = self.arrow.header.anims.first() {
                let origin = vec2(pos(arrow_row).x, (top + h(58) + extra + 46) as f32);
                if let Some(timeline) = Timeline::new(
                    anim,
                    &self.arrow.header.aframes,
                    self.arrow.header.frames.len(),
                    DEFAULT_TICK_MS,
                ) {
                    let pose = timeline.sample(now.saturating_sub(self.opened_ms), 0);
                    let (origin, flags) = pose.placement(origin.to_array(), [1.; 2], 1., 0);
                    if let Some(frame) = pose.frame {
                        self.arrow
                            .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
                    }
                }
            }
        }
        let center_text = if quete {
            vec2(anchor.x, anchor.y)
        } else {
            pos(text_row) + vec2((text_row[5] / 2) as f32, (text_row[6] / 2) as f32)
        };
        let font = Font::new(
            Atlas {
                id: 2,
                header: &screen.font_header,
            },
            screen.mapping.as_deref(),
            &screen.advances,
            self.space,
            line_height as f32,
        );
        let y = center_text.y + (center - block / 2 + self.height) as f32 - anchor.y;
        let item = loading_text(&font, &current.text, [center_text.x, y]);
        screen.render(&compose(viewport, &[item]), [1.; 3]);
    }

    // FUN_0072a8ac(0) + FUN_0049c398 : le relâchement du doigt valide la
    // réplique, sans test de coordonnées. Voir research/78 §« File et activation ».
    pub(super) fn advance(&mut self) -> bool {
        self.cursor.activate(self.lines.len())
    }

    pub(super) fn closed(&self) -> bool {
        self.cursor == Cursor::Closed
    }

    /// Réarme le lecteur P55 au premier rang : 004e7784
    /// y remet les sept répliques, et l'animation de la flèche repart du rang
    /// zéro (005f1250).
    pub(super) fn reopen(&mut self, now: u64) {
        self.cursor = Cursor::Line(0);
        self.opened_ms = now;
    }
}

/// Second dialogue de l'histoire (004e7784 cas 2) : l'attente de 1000 ms par
/// 006f3c24, puis les sept répliques de `SECOND_STORY_LINES`. Il n'est ouvert
/// que lorsqu'un `TutorialExit` passe à `SecondStory`, sans le diagnostic
/// La file du second dialogue n'est plus isolée par une option de lancement.
pub(super) struct SecondScreen {
    exit: reborn_core::tutorial::TutorialExit,
    dialogue: Dialogue,
    tail: std::cell::Cell<bool>,
}

impl SecondScreen {
    pub(super) fn open(
        exit: reborn_core::tutorial::TutorialExit,
        mut dialogue: Dialogue,
        now: u64,
    ) -> Option<Self> {
        exit.second_story()?;
        dialogue.reopen(now);
        Some(Self {
            exit,
            dialogue,
            tail: std::cell::Cell::new(false),
        })
    }

    pub(super) fn actor(&self) -> Option<u32> {
        self.exit
            .second_story()
            .and_then(|story| story_actor(story.state()))
    }

    /// 006f3c24 : l'attente de 1000 ms précède le premier 006f36cc.
    ///
    /// Rend `Some(queue_commune)` une seule fois, à la fin de la file : la
    /// queue 003f6a98 appelle `0050b734(UI, niveau, 0)` si `UI+0x17f2 == 0`.
    /// C'est la relance « notez le jeu », pas une étape du tutoriel.
    pub(super) fn update(&mut self, now: u64) -> Option<bool> {
        let story = self.exit.second_story_mut()?;
        story.update(now);
        let tail = story.calls_level_step_tail();
        if story.done() && tail && !self.tail.replace(true) {
            return Some(true);
        }
        None
    }

    /// 006f56ac : chaque relâchement active la réplique suivante ; la
    /// septième referme la file.
    pub(super) fn release(&mut self) -> bool {
        let Some(story) = self.exit.second_story_mut() else {
            return false;
        };
        if !story.activate_line() {
            return false;
        }
        self.dialogue.advance()
    }

    /// Le panneau P55 reste dessiné tant qu'une réplique est affichée.
    pub(super) fn shows_lines(&self) -> bool {
        self.exit.second_story().is_some_and(|story| {
            matches!(
                story.state(),
                reborn_core::tutorial::SecondDialogue::Lines { .. }
            )
        })
    }

    pub(super) fn draw(&self, screen: &LoadingScreen, size: [u32; 2], now: u64) {
        self.dialogue.draw(screen, size, now);
    }
}

// 004e7864 avant l'attente, 004e8604 en queue, y compris si +b34.
fn story_actor(state: reborn_core::tutorial::SecondDialogue) -> Option<u32> {
    use reborn_core::tutorial::SecondDialogue;
    match state {
        SecondDialogue::Waiting => Some(1),
        SecondDialogue::Lines { .. } => None,
        SecondDialogue::Done => Some(0),
    }
}

#[cfg(test)]
mod profile_tests {
    use super::*;

    #[test]
    fn last_activation_closes_the_queue_once() {
        let mut cursor = Cursor::Line(0);
        for i in 0..INTRO_LINES.len() {
            assert_eq!(cursor, Cursor::Line(i));
            assert!(cursor.activate(INTRO_LINES.len()));
        }
        assert_eq!(cursor, Cursor::Closed);
        assert!(!cursor.activate(INTRO_LINES.len()));
    }

    #[test]
    fn story_focus_brackets_the_seven_lines() {
        for skip in [false, true] {
            let mut story = reborn_core::tutorial::SecondStory::open(0, 2, skip, false).unwrap();
            assert_eq!(story_actor(story.state()), Some(1));
            story.update(1000);
            if !skip {
                for _ in script(true) {
                    assert_eq!(story_actor(story.state()), None);
                    assert!(story.activate_line());
                }
            }
            assert_eq!(story_actor(story.state()), Some(0));
        }
    }

    #[test]
    fn second_story_script_is_the_tutorial_queue() {
        assert_eq!(script(true), &reborn_core::tutorial::SECOND_STORY_LINES[..]);
        assert_eq!(script(false), &INTRO_LINES[..]);
        assert_eq!(script(true).len(), 7);
    }

    /// 22.pak_000 : les séries 18 et 19 numérotent sur deux chiffres, les
    /// autres sur un seul (relevé des clés `Dialog_NewStoryDialog_*`).
    #[test]
    fn les_series_18_et_19_ont_deux_chiffres() {
        assert_eq!(story_key(15, 1), "Dialog_NewStoryDialog_15_1");
        assert_eq!(story_key(5, 6), "Dialog_NewStoryDialog_5_6");
        assert_eq!(story_key(18, 1), "Dialog_NewStoryDialog_18_01");
        assert_eq!(story_key(19, 11), "Dialog_NewStoryDialog_19_11");
    }

    /// 005e1844 cas 55 : la table 0165b5e0 indexée par UI+0xb1c commence par
    /// 8, 9, 10, 11, 12, 17, 18, 19 ; les indices 8 à 10 valent 0 et 11 vaut 20.
    #[test]
    fn la_table_des_portraits_suit_0165b5e0() {
        assert_eq!(PORTRAIT_FRAMES, [8, 9, 10, 11, 12, 17, 18, 19]);
    }

    #[test]
    fn first_story_queue_keeps_native_order_and_side_flag() {
        assert_eq!(
            INTRO_LINES,
            [
                ("Dialog_NewStoryDialog_1_1", 0),
                ("Dialog_NewStoryDialog_1_4", 1),
                ("Dialog_NewStoryDialog_1_5", 0),
                ("Dialog_NewStoryDialog_1_6", 1),
                ("Dialog_NewStoryDialog_1_7", 0),
                ("Dialog_NewStoryDialog_1_8", 1),
            ]
        );
    }

    #[test]
    fn portrait_profile_scale_uses_native_min_dimension_branch() {
        assert_eq!(companion_ratio(b"00\r\n"), Some(0));
        assert_eq!(companion_ratio(b"34\r\n"), Some(0x403));
        assert_eq!(companion_ratio(b"bad"), None);
        assert_eq!(
            portrait_profile_scale([320, 640], 0, 0x284d8d31, 0x200),
            0.5
        );
        assert_eq!(
            portrait_profile_scale([321, 640], 0, 0x284d8d31, 0x200),
            1.0
        );
        assert_eq!(
            portrait_profile_scale([960, 540], 0, 0x284d8d31, 0x200),
            1.0
        );
        assert_eq!(portrait_profile_scale([960, 540], 0, 1 << 26, 0), 2.0);
        assert_eq!(
            portrait_profile_scale([320, 640], 0x403, 0x284d8d31, 0x200),
            2.0 / 3.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_partial_or_invalid_records() {
        let mut row = [0u8; 32];
        row[0] = 7;
        row[8] = 11;
        for n in 1..row.len() {
            assert!(records(&row[..n]).is_none());
        }
        assert_eq!(records(&row).unwrap().len(), 1);
        row[9] = 255;
        assert!(records(&row).is_none());
    }
}

#[cfg(test)]
mod quest_reply_tests {
    use super::*;

    /// Avances des glyphes de `1_000` employés par les deux répliques
    /// (relevé du cache privé, 1_000.bin). Le test reste déterministe et sans
    /// cache utilisateur.
    fn avance_1_000(c: char) -> Option<f32> {
        Some(match c {
            ' ' => 7.,
            '!' => 6.,
            '\'' => 4.,
            'Q' => 17.,
            'S' => 16.,
            'V' => 15.,
            'a' => 13.,
            'b' => 13.,
            'c' => 12.,
            'd' => 14.,
            'e' => 12.,
            'f' => 9.,
            'g' => 13.,
            'h' => 13.,
            'i' => 6.,
            'l' => 6.,
            'm' => 20.,
            'n' => 12.,
            'o' => 13.,
            'p' => 13.,
            'q' => 13.,
            'r' => 8.,
            's' => 11.,
            't' => 10.,
            'u' => 12.,
            'v' => 12.,
            'w' => 16.,
            'x' => 12.,
            'y' => 11.,
            _ => return None,
        })
    }

    fn mesure_reference(texte: &str) -> f32 {
        texte.chars().map(|c| avance_1_000(c).unwrap_or(0.)).sum()
    }

    fn replique(langue: u8) -> &'static str {
        match langue {
            0 => {
                "Swing by so we can put our brilliant heads together and figure out where to start!"
            }
            _ => "Viens ! Qu'on connecte nos cerveaux brillants pour savoir par quoi commencer !",
        }
    }

    /// `00790168` : l'original coupe l'anglais en 3 lignes (avant « heads ») et
    /// le français en 2 lignes. Le test de débordement compte l'espace qui suit
    /// le mot non final ; sans lui, « … brilliant heads » (443 u) tiendrait
    /// dans 444 u et l'anglais ne ferait que 2 lignes.
    #[test]
    fn le_wrap_de_la_replique_suit_les_coupures_de_l_original() {
        let en = wrap_with(replique(0), 444., mesure_reference);
        assert_eq!(
            en.as_deref(),
            Some(
                "Swing by so we can put our brilliant\nheads together and figure out where to\nstart!"
            )
        );
        let fr = wrap_with(replique(1), 444., mesure_reference);
        assert_eq!(
            fr.as_deref(),
            Some("Viens ! Qu'on connecte nos cerveaux\nbrillants pour savoir par quoi commencer !")
        );
        // La ligne française la plus large (441 u) tient dans 444 u ; le mot
        // anglais « heads » (443 u + espace = 450 u) ne tient pas.
        assert_eq!(
            mesure_reference("Swing by so we can put our brilliant heads"),
            443.
        );
        assert_eq!(
            mesure_reference("brillants pour savoir par quoi commencer !"),
            441.
        );
    }

    /// `00619f8c` : avec la hauteur de ligne 27 (23 + 4) pour 3 lignes,
    /// `10 + 27×4 + 4×3 = 130 u`, marge 30 : cadre blanc 190 u, centre 227 u,
    /// haut 132 u, bas 322 u — exactement la référence 1914 × 1048
    /// (blanc 216..528 px, centre 372 px = 227,2 u).
    #[test]
    fn la_bulle_de_la_replique_mesure_la_reference() {
        let (extra, half, center) = quest_reply_layout(3, 27, 4, [53, 61], 30, 324);
        assert_eq!(extra, 76);
        assert_eq!(half, 95);
        assert_eq!(center, 227);
        assert_eq!((center - half, center + half), (132, 322));
    }

    /// La réplique française (2 lignes) garde le centre 227 u mais une bulle
    /// plus courte : une ligne de moins (27 u) et 10 u de bord en moins.
    #[test]
    fn la_replique_francaise_de_deux_lignes_garde_le_centre_227() {
        let (extra, half, center) = quest_reply_layout(2, 27, 4, [53, 61], 30, 324);
        assert_eq!(extra, 45);
        assert_eq!(half, 79);
        assert_eq!(center, 227);
        assert_eq!((center - half, center + half), (148, 306));
    }

    /// Plafond bas de `hud::quest_reply_bottom_cap` sur la référence :
    /// haut de bulle 399 → plafond 324 ; `324 − 95 = 229 > 227`, le plafond ne
    /// mord pas et le centre reste 227. Une bulle plus haute (plafond 250)
    /// remonte la réplique à `250 − 95 = 155`.
    #[test]
    fn le_plafond_ne_mord_pas_sur_la_reference_et_remonte_si_la_bulle_monte() {
        let (_, half, center) = quest_reply_layout(3, 27, 4, [53, 61], 30, 324);
        assert_eq!((half, center), (95, 227));
        let (_, _, remonte) = quest_reply_layout(3, 27, 4, [53, 61], 30, 250);
        assert_eq!(remonte, 155);
    }

    /// Même géométrie en unités 640 sur les trois formats : la hauteur de
    /// texte (130 u) domine les deux extrémités (114 × k), donc `half` et `top`
    /// ne bougent pas ; seule l'échelle en pixels change.
    #[test]
    fn la_geometrie_est_la_meme_sur_les_trois_formats() {
        for size in [[1920, 1080], [1280, 720], [1305, 662]] {
            let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
            let k = 0.436 * w as f32 / 488.0;
            let h58 = (53.0 * k) as i32;
            let h60 = (61.0 * k) as i32;
            let (_, half, center) = quest_reply_layout(3, 27, 4, [h58, h60], 30, 324);
            assert_eq!(half, 95, "{size:?} k={k}");
            assert_eq!(center, 227, "{size:?}");
            assert_eq!(center - half, 132, "{size:?}");
            // Centre horizontal = 0,480 de la largeur écran, à toute échelle.
            let x = 0.480 * w as f32;
            let px = x * (size[0] as f32 / w as f32);
            assert!((px - 0.480 * size[0] as f32).abs() < 0.01);
        }
    }

    /// Queue de la réplique : attachée au bord gauche du cadre (`anchor.x −
    /// 255 u`), centre à 50 u au-dessus du centre de la bulle. Sur la capture
    /// 1914 × 1048 (unité 1,6375) : x = 305,6 u = 500 px, y = 177 u = 290 px,
    /// triangle mesuré 442..495 × 270..310 px.
    #[test]
    fn la_queue_de_la_replique_rejoint_le_bord_gauche_de_la_bulle() {
        let [x, y] = quest_reply_tail_origin(560.64, 227);
        assert!((x - 305.64).abs() < 0.01);
        assert_eq!(y, 177.0);
        assert!((x * 1.6375 - 500.5).abs() < 1.0);
        assert!((y * 1.6375 - 289.8).abs() < 1.0);
    }

    /// Capture hors écran de la réplique seule, pour comparaison à la
    /// référence `screenshot-2026-12-31_19-05-13-waydroid.png` (1914 × 1048).
    ///
    /// ```bash
    /// REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
    /// REBORN_TEST_CAPTURE=$PWD/target/captures/sid-reponse-1914.png \
    /// REBORN_P55_LANG=0 REBORN_TEST_W=1914 REBORN_TEST_H=1048 \
    ///   cargo test --locked -p reborn-app sid_reply_capture -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn sid_reply_capture() {
        use macroquad::prelude::*;
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
        let read =
            |k: &str, d: i32| std::env::var(k).map_or(d, |v| v.parse().expect("entier attendu"));
        let mut conf = crate::window_conf();
        conf.window_width = read("REBORN_TEST_W", 1914);
        conf.window_height = read("REBORN_TEST_H", 1048);
        conf.window_resizable = false;
        macroquad::Window::from_config(conf, async move {
            let screen = LoadingScreen::load(&cache).unwrap();
            let header = crate::loading::load_header(&cache, "1_000").unwrap();
            let (advances, _) = crate::loading::font_metrics(&header);
            let map = std::fs::read_to_string(cache.join("fonts/glyph-map.json")).unwrap();
            let mapping = crate::loading::glyph_mapping(&map, "1_000").unwrap();
            let index = std::env::var("REBORN_P55_LANG")
                .ok()
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(0);
            let lang = crate::loading::LoadedLang::load(
                &cache.join(format!("lang/22.pak_{index:03}.bin")),
            )
            .unwrap();
            let dialogue =
                Dialogue::quest_giver(&cache, &lang, &header, &mapping, &advances).unwrap();
            // Fond neige de la capture de référence, pour que les bords
            // translucides (blanc, ombre) se composent comme sur l'original.
            clear_background(Color::from_rgba(243, 247, 253, 255));
            let size = [screen_width() as u32, screen_height() as u32];
            // Plafond de la référence : haut de bulle 399 − 30 − 45 = 324 u.
            dialogue.draw_quest_reply(&screen, size, 0, 324);
            get_screen_data().export_png(&path);
        });
    }
}
