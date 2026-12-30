//! Panneau `0xb`, montée de niveau : `P=11`, table `19_011` (research/114).
//!
//! Sources :
//! - ouverture `00497640(UI, 0xb, 0, 1)` → `005e0850` cas `0xb` : planche 9
//!   frame `0xb7` (`0xb8` en monde dino), fiche 8 éteinte (`word[10] = 0`),
//!   fiches 10, 12, 15, 19, 21 éteintes par `004cbf70`, zones 11 et 16 éteintes
//!   (`word[7] = 0`), zone 18 (CONTINUE) activée, fiche 17 rallumée par
//!   `004e3c54(UI, 0xb, 0x11)` ;
//! - dessin : bras `563060` (fiches 47 à 61, cases de déblocage : U038) et
//!   `565c88` (fiches 0xb à 0x19, textes) ; les sprites de type 1 sont
//!   dessinés par la boucle par fiche à la position `word[2..4]`, frame
//!   `word[6]`, sprite `word[5]` ;
//! - chiffres du niveau : `005e0850` cas `0xb` pose la frame des fiches 5,
//!   6 et 7 (centaines, dizaines, unités de `player+0x280`) et éteint par
//!   `word[10] = 0` les places inutilisées (moins de trois chiffres) :
//!   niveau < 10 → fiche 6 seule ; < 100 → fiches 5 et 6 ; au-delà → les
//!   trois. La fiche 4 porte le mot `LEVEL` (table `0x165b840` par langue,
//!   frame 0xb par défaut) ;
//! - textes du bras `565c88` : fiche 18 → `MainContinue`, fiche 23 →
//!   `MessageLevel_%i` (niveau < 0x6f) ou `MessageLevel_Generic_%i`, centrés
//!   sur la fiche (`x + w/2`, `y + h/2`) par `0053f500` à l'échelle `1.0`
//!   avec la largeur de la fiche pour boîte ; fiche 14 →
//!   `MessageLevelUpUnlock`, sous condition que la liste des déblocages
//!   `UI+0x1d40` soit non vide ; fiche 25 →
//!   `MessageLevel_Number`, ancrée hors écran à `(-722, -410)` ;
//! - clic : `00553e64` (appelée par `0049d4c8` pour chaque panneau ouvert)
//!   appelle `005540c4(UI, 0xb, i)` pour chaque fiche de type 7 dont
//!   `word[7]` est non nul ; le cas `0xb` de `005540c4` teste `UI+0xb34` et
//!   appelle `004d1858(UI)` ;
//! - fermeture : `004d1858` → `004bcc38(UI, 0xb)` puis `004e7784` (second
//!   dialogue) avec `sfx_ui_confirm`.
//!
//! Ce qui n'est **pas** modélisé faute de source (U038) : les sept cases de
//! déblocage (fiches 47 à 60) et leur bandeau (fiche 61), le texte
//! `MessageLevelUpUnlock` et la liste `UI+0x1d40` (`006b0210` / `006aea64`),
//! `MessageLevel_Generic_%i`, les drapeaux `UI+0xb34` et `UI+0xb18` (jamais
//! posés dans le dump), `UI+0x17f2`, `UI+0x11ff7`, `UI+0x11fff` et le
//! battement `UI+0xcd1` bit 1.
use super::*;

// Indices de fiches dans `19_011.bin`.
const BACKGROUND: usize = 0; // id 24, sprite 30_001 frame 0
const PLATE: usize = 9; // id 43, sprite 28_002 frame 183
const DECOR: usize = 14; // id 14, sprite 28_002 frame 85
const BUTTON: usize = 17; // id 57, sprite 28_000 frame 27
const ZONE: usize = 18; // zone 168 × 71 du bouton CONTINUE
const MESSAGE: usize = 23; // bandeau 795 × 103 du message de niveau
const ZONES: usize = 74; // nombre de fiches de la table

// 005e0850 cas 0xb : places des chiffres du niveau (sprite 36_004, frames 0
// à 9 = les chiffres 0..9 ; la fiche 4 porte le titre localisé).
const TITLE: usize = 4;
const DIGIT_SLOTS: [usize; 3] = [5, 6, 7];

// 005e0850 cas 0xb : fiches éteintes à l'ouverture — 8 par `word[10] = 0`,
// 10, 12, 15, 19, 21 par `004cbf70(UI, 0xb, i)`, 11 et 16 par `word[7] = 0`.
const DISABLED: [usize; 8] = [8, 10, 11, 12, 15, 16, 19, 21];
// 005e0850 cas 0xb : la planche 9 reçoit la frame 0xb7 (0xb8 en monde dino).
const PLATE_FRAME: usize = 0xb7;
// Bras 565c88, cas 0x17 : `MessageLevel_%i` si le niveau est sous 0x6f, sinon
// `MessageLevel_Generic_%i` (index non établi, U038).
const LAST_NUMBERED_LEVEL: u32 = 0x6e;

/// Texte dessiné par le bras `565c88` sur une fiche de type 7.
enum Text {
    /// Fiche 18 : `MainContinue`, le libellé du bouton.
    Continue,
    /// Fiche 23 : `MessageLevel_<niveau>`.
    Level,
}

/// Un élément de la composition, dans l'ordre de la table.
enum Piece {
    /// Sprite d'une fiche de type 1 : `slot` dans `sprites`, `frame` de la
    /// fiche (`word[6]`).
    Image {
        row: usize,
        slot: usize,
        frame: usize,
    },
    /// Chiffre du niveau : `place` dans `DIGIT_SLOTS` (0 centaines, 1
    /// dizaines, 2 unités). La frame n'est pas dans la table : `005e0850`
    /// cas 0xb la pose à l'ouverture, donc elle se recalcule à chaque dessin.
    Digit {
        row: usize,
        slot: usize,
        place: usize,
    },
    /// Texte centré d'une fiche de type 7.
    Label { row: usize, text: Text },
}

/// `005e0850` cas 0xb : frame de chaque place de chiffre pour un niveau.
/// `None` = place éteinte par `word[10] = 0`. Le niveau 2 ne pose qu'un
/// chiffre (place 1) ; la valeur `level / 100` d'un niveau à quatre chiffres
/// n'est plus une frame de chiffre (36_004 n'en a que 0 à 9) : la place
/// reste alors éteinte plutôt que de sortir de l'atlas.
fn digit_frames(level: u32) -> [Option<usize>; 3] {
    let frame = |value: u32| usize::try_from(value).ok().filter(|f| *f < 10);
    if level < 10 {
        [None, frame(level % 10), None]
    } else if level < 100 {
        [frame(level / 10), frame(level % 10), None]
    } else {
        [
            frame(level / 100),
            frame((level / 10) % 10),
            frame(level % 10),
        ]
    }
}

// 005eff4c, langues acceptées par Hud::load (research/132).
fn title_frame(language: u8) -> Option<i16> {
    [11, 80, 81, 83, 82].get(usize::from(language)).copied()
}

// 005e0850, branche commune EN à ES. 0078b830 mesure aussi la frame 1
// pour l'espace entre le titre et le premier chiffre visible.
fn title_positions(
    width: i32,
    title: usize,
    digits: [Option<usize>; 3],
    measure: impl Fn(usize) -> Option<i32>,
) -> Option<[i32; 4]> {
    let prefix = measure(title)? + measure(1)?;
    let mut advances = [0; 3];
    for (advance, frame) in advances.iter_mut().zip(digits) {
        if let Some(frame) = frame {
            *advance = measure(frame)?;
        }
    }
    let left = width / 2 - (prefix + advances.iter().sum::<i32>()) / 2;
    let first = left + prefix;
    Some([
        left,
        first,
        first + advances[0],
        first + advances[0] + advances[1],
    ])
}

/// `005536bc` : ancrage proportionnel. Une fiche de type 7 dont le bit 0 de
/// `word[10]` est posé suit la largeur d'écran (`x * width / 960`), le bit 1
/// la hauteur (`y * height / 640`). Une fiche de type 1 lit les mêmes bits
/// dans `word[28]`. Le fond porte les deux bits dans 19_011.
fn anchor(rows: &[Vec<i16>], i: usize, width: i32, height: i32) -> Vec2 {
    let row = &rows[i];
    let flags = match row[0] {
        1 => row[28],
        7 => row[10],
        _ => 0,
    };
    let x = i32::from(row[2]);
    let y = i32::from(row[3]);
    let x = if flags & 1 != 0 { x * width / 960 } else { x };
    let y = if flags & 2 != 0 { y * height / 640 } else { y };
    vec2(x as f32, y as f32)
}

/// `005e0850` cas 0xb : les fiches réellement affichées après l'init.
fn shown(rows: &[Vec<i16>], i: usize) -> bool {
    if DISABLED.contains(&i) {
        return false;
    }
    // 005e0850 cas 0xb active la zone CONTINUE (fiche 18, `word[7] = 1`) et
    // 004e3c54(UI, 0xb, 0x11) rallume le bouton (fiche 17, `word[10] = 1`).
    if matches!(i, ZONE | BUTTON | PLATE | DECOR) {
        return true;
    }
    match rows[i][0] {
        1 => rows[i][10] != 0,
        7 => rows[i][7] != 0,
        _ => false,
    }
}

/// `00553e64` : une fiche de type 7 dont `word[7]` est non nul est une zone
/// cliquable, remise à `005540c4(UI, 0xb, i)`.
fn clickable(rows: &[Vec<i16>], i: usize) -> bool {
    rows[i][0] == 7 && shown(rows, i)
}

/// Une frame sans aire (bornes nulles) ne dessine rien : la fiche 14 du
/// panneau 0xb pointe la frame 85 du sprite 28_002, vide.
fn frame_has_area(cache: &Path, id: i16, frame: usize) -> bool {
    let name = format!("{}_{:03}", 24 + 2 * (id / 100), id % 100);
    let Some(header) = load_header(cache, &name) else {
        return false;
    };
    header
        .frames
        .get(frame)
        .and_then(|f| f.bounds)
        .is_some_and(|b| b.h != 0)
}

/// Composition du panneau dans l'ordre de la table, et zones cliquables.
/// Fonction pure : testable sans cache.
fn compose(rows: &[Vec<i16>]) -> (Vec<Piece>, Vec<usize>) {
    let mut pieces = Vec::new();
    let mut zones = Vec::new();
    let mut ids: Vec<i16> = Vec::new();
    for i in 0..rows.len() {
        if clickable(rows, i) {
            zones.push(i);
        }
        if !shown(rows, i) {
            continue;
        }
        match rows[i][0] {
            1 => {
                let id = rows[i][5];
                let slot = match ids.iter().position(|s| *s == id) {
                    Some(slot) => slot,
                    None => {
                        ids.push(id);
                        ids.len() - 1
                    }
                };
                match DIGIT_SLOTS.iter().position(|r| *r == i) {
                    Some(place) => pieces.push(Piece::Digit {
                        row: i,
                        slot,
                        place,
                    }),
                    None => pieces.push(Piece::Image {
                        row: i,
                        slot,
                        frame: rows[i][6].max(0) as usize,
                    }),
                }
            }
            7 => {
                let text = match i {
                    ZONE => Text::Continue,
                    MESSAGE => Text::Level,
                    _ => continue,
                };
                pieces.push(Piece::Label { row: i, text });
            }
            _ => {}
        }
    }
    (pieces, zones)
}

pub(in crate::loading) struct LevelUp {
    rows: Vec<Vec<i16>>,
    sprites: Vec<Sprite>,
    pieces: Vec<Piece>,
    /// Fiches de type 7 cliquables (`word[7] != 0`).
    zones: Vec<usize>,
    /// `MessageLevel_<n>` du cache local, indexée par niveau.
    messages: Vec<Option<String>>,
    continue_label: String,
}

impl LevelUp {
    pub(in crate::loading) fn load(cache: &Path, language: u8, lang: &LoadedLang) -> Option<Self> {
        let mut rows = records(&std::fs::read(cache.join("blobs/19_011.bin")).ok()?)?;
        if rows.len() != ZONES {
            return None;
        }
        // Garde de forme, comme `check_panel` pour 19_000 : fond, planche,
        // décor, bouton, message et zone aux valeurs attendues.
        for i in [BACKGROUND, PLATE, DECOR, BUTTON, MESSAGE, ZONE] {
            let len = if rows[i][0] == 1 { 30 } else { 16 };
            if rows[i].len() != len {
                return None;
            }
        }
        if rows[BACKGROUND][1] != 24
            || rows[BACKGROUND][5] != 301
            || rows[PLATE][5] != 202
            || rows[PLATE][6] as usize != PLATE_FRAME
            || rows[DECOR][5] != 202
            || rows[BUTTON][5] != 200
            || rows[MESSAGE][5] != 795
            || rows[ZONE][5] != 168
            || rows[ZONE][6] != 71
        {
            return None;
        }
        if rows[TITLE..=7].iter().any(|r| r[0] != 1 || r[5] != 604) {
            return None;
        }
        rows[TITLE][6] = title_frame(language)?;
        let (mut pieces, zones) = compose(&rows);
        // Une image sans aire n'est pas dessinée (fiche 14 : frame vide).
        pieces.retain(|piece| match piece {
            Piece::Image { row: TITLE, .. } => true,
            Piece::Image { row, frame, .. } => frame_has_area(cache, rows[*row][5], *frame),
            Piece::Digit { .. } | Piece::Label { .. } => true,
        });
        // Les sprites se chargent une fois par identifiant, avec toutes les
        // frames que la composition emploie ; les places de chiffres portent
        // les dix frames 0 à 9, l'une d'elles étant choisie au dessin.
        let slots = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Image { slot, .. } | Piece::Digit { slot, .. } => Some(*slot),
                Piece::Label { .. } => None,
            })
            .max()
            .map_or(0, |m| m + 1);
        let mut ids = vec![0i16; slots];
        let mut frames: Vec<Vec<usize>> = vec![Vec::new(); slots];
        for piece in &pieces {
            match piece {
                Piece::Image { row, slot, frame } => {
                    ids[*slot] = rows[*row][5];
                    if !frames[*slot].contains(frame) {
                        frames[*slot].push(*frame);
                    }
                }
                Piece::Digit { row, slot, .. } => {
                    ids[*slot] = rows[*row][5];
                    for digit in 0..10 {
                        if !frames[*slot].contains(&digit) {
                            frames[*slot].push(digit);
                        }
                    }
                }
                Piece::Label { .. } => {}
            }
        }
        let mut sprites = Vec::with_capacity(slots);
        for (id, frames) in ids.iter().zip(&frames) {
            sprites.push(Sprite::load(cache, *id, frames)?);
        }
        let mut messages = vec![None; LAST_NUMBERED_LEVEL as usize + 1];
        for (key, text) in &lang.entries {
            let Some(rest) = key.strip_prefix("MessageLevel_") else {
                continue;
            };
            let Ok(level) = rest.parse::<u32>() else {
                continue;
            };
            if (1..=LAST_NUMBERED_LEVEL).contains(&level) {
                messages[level as usize] = Some(text.clone());
            }
        }
        Some(Self {
            rows,
            sprites,
            pieces,
            zones,
            messages,
            continue_label: lang.get("MainContinue")?.to_owned(),
        })
    }

    /// Commande de fermeture : n'importe laquelle des zones cliquables
    /// (`00553e64` → `005540c4`), dont la zone 168 × 71 du bouton CONTINUE.
    pub(in crate::loading) fn hit(&self, point: Vec2, width: i32, height: i32) -> bool {
        self.zones.iter().any(|i| {
            let row = &self.rows[*i];
            let origin = anchor(&self.rows, *i, width, height);
            let delta = point - origin;
            delta.x >= 0.
                && delta.y >= 0.
                && delta.x <= f32::from(row[5])
                && delta.y <= f32::from(row[6])
        })
    }

    /// Sprites de type 1 et textes de type 7, dans l'ordre de la table :
    /// boucle par fiche du bloc UI, bras `563060` et `565c88`.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::loading) fn draw(
        &self,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        width: i32,
        height: i32,
        level: u32,
        space: f32,
        line_height: f32,
    ) {
        let font = Font::new(
            Atlas {
                id: 2,
                header: &screen.font_header,
            },
            screen.mapping.as_deref(),
            &screen.advances,
            space,
            line_height,
        );
        let digits = digit_frames(level);
        let mut positions = None;
        for piece in &self.pieces {
            match piece {
                Piece::Image { row, slot, frame } => {
                    let mut pos = anchor(&self.rows, *row, width, height);
                    if *row == TITLE {
                        positions = title_positions(width, *frame, digits, |i| {
                            Some(i32::from(
                                self.sprites[*slot].header.frames.get(i)?.bounds?.w,
                            ))
                        });
                        let Some(xs) = positions else { continue };
                        pos.x = xs[0] as f32;
                    }
                    self.sprites[*slot].draw(*frame, pos * unit, unit);
                }
                // 005e0850 cas 0xb : la frame du chiffre vient du niveau, et
                // la place reste éteinte quand le niveau n'a pas ce chiffre.
                Piece::Digit { row, slot, place } => {
                    let Some(frame) = digits[*place] else {
                        continue;
                    };
                    let Some(xs) = positions else { continue };
                    let pos = vec2(xs[*place + 1] as f32, f32::from(self.rows[*row][3]));
                    self.sprites[*slot].draw(frame, pos * unit, unit);
                }
                Piece::Label { row, text } => {
                    // Le texte est centré sur la fiche : x + w/2, y + h/2.
                    let row_data = &self.rows[*row];
                    let center = anchor(&self.rows, *row, width, height)
                        + vec2(f32::from(row_data[5]) / 2., f32::from(row_data[6]) / 2.);
                    let content = match text {
                        Text::Continue => Some(self.continue_label.as_str()),
                        Text::Level => self
                            .messages
                            .get(level as usize)
                            .and_then(|text| text.as_deref()),
                    };
                    let Some(content) = content else {
                        continue;
                    };
                    // 0053f500 reçoit l'échelle 1.0 : pas de rétrécissement.
                    text_layer(
                        screen,
                        view,
                        &screen.font_atlas,
                        &font,
                        content,
                        center + vec2(0., baseline(&screen.font_header, 1.)),
                        1.,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fiches minimales : `word[0]` type, `word[1]` id, `word[2..4]` position,
    /// `word[5..7]` taille ou sprite/frame, `word[10]` visibilité (type 1) ou
    /// drapeaux (type 7), `word[7]` zone cliquable, `word[28]` ancrage type 1.
    fn table() -> Vec<Vec<i16>> {
        let mut rows = vec![vec![0i16; 16]; ZONES];
        for row in &mut rows[..47] {
            *row = vec![0i16; 30];
        }
        rows[BACKGROUND] = vec![
            1, 24, 480, 319, 25, 301, 0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 10, 0, 0, 0, 1,
            0, 5, -1, 3, 0,
        ];
        rows[PLATE] = vec![
            1, 43, 481, 423, 25, 202, 183, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 10, 0, 0, 0,
            1, 0, 0, 24, 0, 0,
        ];
        rows[DECOR] = vec![
            1, 14, 475, 474, 25, 202, 85, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 0, 0, 0, 0, 1,
            0, 5, 24, 0, 0,
        ];
        rows[BUTTON] = vec![
            1, 57, 483, 573, 25, 200, 27, -1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 100, 0, 1, 28, 0, 0, 0, 1,
            1, 10, 24, 0, 0,
        ];
        rows[ZONE] = vec![7, 58, 400, 534, 11, 168, 71, 0, 0, 0, 0, 24, 0, 0, 1, 50];
        rows[MESSAGE] = vec![7, 15, 83, 248, 11, 795, 103, 1, 0, 0, 5, 24, 0, 0, 1, 50];
        // Fiche 4 (mot LEVEL) et fiches 5, 6, 7 (chiffres) : sprite 604,
        // frames de la table à 0 pour les chiffres, 11 pour le mot.
        for (row, frame, x) in [(4, 11, 230), (5, 0, 581), (6, 0, 651), (7, 0, 721)] {
            rows[row] = vec![
                1, 40, x, 110, 25, 604, frame, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 0, 0, 0,
                0, 1, 0, 5, 24, 0, 0,
            ];
        }
        rows
    }

    /// 005536bc : la fiche 23 (bit 0 de word[10]) suit la largeur d'écran ;
    /// le bouton (type 1, sans drapeau) reste à sa position brute.
    #[test]
    fn level_up_anchors_follow_the_960_flag() {
        let rows = table();
        assert_eq!(anchor(&rows, BACKGROUND, 960, 640).x, 480.);
        assert_eq!(anchor(&rows, MESSAGE, 960, 640).x, 83.);
        // 1137 = 1280 × 640 / 720 : le bandeau garde sa proportion.
        assert_eq!(anchor(&rows, BACKGROUND, 1137, 640).x, 568.);
        assert_eq!(anchor(&rows, MESSAGE, 1137, 640).x, 98.);
        assert_eq!(anchor(&rows, BUTTON, 1137, 640).x, 483.);
        assert_eq!(anchor(&rows, MESSAGE, 960, 640).y, 248.);
    }

    /// 005e0850 cas 0xb : le bouton 17 est rallumé, la zone 18 activée ;
    /// composition = fond, planche, décor, bouton, message, libellé.
    #[test]
    fn level_up_composition_follows_the_init() {
        let rows = table();
        let (pieces, zones) = compose(&rows);
        let images: Vec<usize> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Image { row, .. } => Some(*row),
                _ => None,
            })
            .collect();
        let labels: Vec<usize> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Label { row, .. } => Some(*row),
                _ => None,
            })
            .collect();
        // Fiche 17 (word[10] = 0 dans la table) rallumée par 004e3c54.
        assert_eq!(images, vec![BACKGROUND, 4, PLATE, DECOR, BUTTON]);
        // Fiche 18 activée par l'init, fiche 23 déjà cliquable dans la table.
        assert_eq!(labels, vec![ZONE, MESSAGE]);
        assert_eq!(zones, vec![ZONE, MESSAGE]);
        // La zone 18 est bien la commande de fermeture, 168 × 71.
        assert!(rows[ZONE][5] == 168 && rows[ZONE][6] == 71);
    }

    /// 00553e64 : le clic ne répond que dans une zone cliquable, et
    /// 004cbf70 éteint les fiches 10, 12, 15, 19, 21.
    #[test]
    fn level_up_clickable_zones_cover_the_continue_button() {
        let mut rows = table();
        // Une fiche 21 raccordée mais éteinte par 004cbf70 : jamais cliquable.
        rows[21] = vec![
            1, 55, 473, 387, 25, 200, 27, -1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 28, 0, 0, 0, 1,
            1, 0, 24, 0, 0,
        ];
        assert!(!shown(&rows, 21));
        assert!(!clickable(&rows, 21));
        // Les trois places de chiffres ne sont pas des zones cliquables.
        for slot in DIGIT_SLOTS {
            assert!(!clickable(&rows, slot));
        }
        // Une zone de type 7 masquée (word[7] = 0) n'est pas cliquable.
        rows[20] = vec![7, 45, 254, 349, 11, 168, 71, 1, 0, 0, 0, 24, 0, 0, 1, 50];
        assert!(clickable(&rows, 20));
        rows[20][7] = 0;
        assert!(!clickable(&rows, 20));
    }

    /// 005e0850 cas 0xb : les fiches 5, 6 et 7 portent les chiffres du niveau
    /// (`player+0x280`), les places sans chiffre sont éteintes (`word[10] = 0`).
    /// Le niveau 2 du tutoriel n'affiche donc plus « 000 » mais « 2 ».
    #[test]
    fn level_up_digits_follow_the_level() {
        // Un chiffre : la place 1 seulement (place 0 et 2 éteintes).
        assert_eq!(digit_frames(2), [None, Some(2), None]);
        assert_eq!(digit_frames(9), [None, Some(9), None]);
        // Deux chiffres : places 0 et 1.
        assert_eq!(digit_frames(10), [Some(1), Some(0), None]);
        assert_eq!(digit_frames(47), [Some(4), Some(7), None]);
        // Trois chiffres : les trois places.
        assert_eq!(digit_frames(100), [Some(1), Some(0), Some(0)]);
        assert_eq!(digit_frames(110), [Some(1), Some(1), Some(0)]);
        // Au-delà, `level / 100` n'est plus une frame de chiffre : la place
        // reste éteinte au lieu de sortir de l'atlas.
        assert_eq!(digit_frames(1234), [None, Some(3), Some(4)]);
    }

    /// La composition garde l'ordre de la table : le mot LEVEL (fiche 4) et
    /// ses trois places de chiffres (fiches 5, 6, 7) restent des éléments
    /// distincts, dessinés à leur rang.
    #[test]
    fn level_up_composition_keeps_the_digit_places() {
        let rows = table();
        let (pieces, _) = compose(&rows);
        let digits: Vec<(usize, usize)> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Digit { row, place, .. } => Some((*row, *place)),
                _ => None,
            })
            .collect();
        assert_eq!(digits, vec![(5, 0), (6, 1), (7, 2)]);
        let order: Vec<usize> = pieces
            .iter()
            .map(|p| match p {
                Piece::Image { row, .. } | Piece::Digit { row, .. } | Piece::Label { row, .. } => {
                    *row
                }
            })
            .collect();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(order, sorted, "ordre de la table");
        assert!(order.contains(&4), "le mot LEVEL reste une image");
    }

    #[test]
    fn level_up_localizes_title() {
        assert_eq!(
            [0, 1, 2, 3, 4, 5].map(title_frame),
            [Some(11), Some(80), Some(81), Some(83), Some(82), None]
        );
    }

    #[test]
    fn level_up_centers_visible_digits_with_frame_one_gap() {
        let measure = |i| match i {
            80 => Some(201),
            1 => Some(45),
            2 => Some(57),
            _ => None,
        };
        assert_eq!(
            title_positions(1137, 80, digit_frames(2), measure),
            Some([417, 663, 663, 720])
        );
        assert_eq!(
            title_positions(960, 80, digit_frames(12), measure),
            Some([306, 552, 597, 654])
        );
        assert_eq!(
            title_positions(960, 80, digit_frames(212), measure),
            Some([278, 524, 581, 626])
        );
        assert_eq!(title_positions(960, 80, digit_frames(3), measure), None);
    }

    #[test]
    fn level_up_init_overrides_visibility() {
        let mut rows = table();
        for i in [PLATE, DECOR] {
            rows[i][10] = 0;
            assert!(shown(&rows, i));
        }
        for i in [8, 10, 11, 12, 15, 16, 19, 21] {
            rows[i] = rows[if matches!(i, 11 | 16) { MESSAGE } else { PLATE }].clone();
            assert!(!shown(&rows, i));
        }
    }
}
