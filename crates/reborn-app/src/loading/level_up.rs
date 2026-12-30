//! Panneau `0xb`, montée de niveau : `P=11`, table `19_011`.
//!
//! Sources (research/114) :
//! - ouverture `00497640(UI, 0xb, 0, 1)` → groupe 2, `UI+0x8f4 = 2` ;
//! - dessin : bras `563060` du bloc UI fusionné (fiches 47 à 61) puis `565c88`
//!   (fiches 1, 11, 13, 16, 18, 20, 22, 23, 24, 25), le reste par le bras
//!   générique `564474` (sprite au repos de la fiche) ;
//! - initialisation `005e0850` cas `0xb` : planche 9 frame `0xb7`, fiches 8,
//!   10, 12, 15, 19, 21 éteintes, fiche 17 armée avec le rappel `004d1858` ;
//! - clic `00553e64` → `005540c4(UI, 0xb, i)` sur les fiches de type 7 dont
//!   `word[7]` est non nul ; la zone de fermeture est la fiche 18 ;
//! - fermeture `004bcc38(UI, 0xb, 0)` puis `004d1858`.
//!
//! Ce qui n'est **pas** dessiné ici, faute de source (U038) : les sept cases
//! de déblocage (fiches 47 à 60), leur bandeau « Unlocked » (fiche 61) et le
//! « LEVEL %d » (fiche 25, ancrée hors écran à `(-722, -410)`). Les déblocages
//! viennent de la liste `UI+0x1d40` construite par `006b0210` à partir de
//! `006aea64` (déblocages du niveau), non décodée.
use super::*;

// Indices de fiches dans `19_011.bin`.
const BACKGROUND: usize = 0; // id 24, sprite 30_001 frame 0
const PLATE: usize = 9; // id 43, sprite 28_002 frame 183
const BUTTON: usize = 17; // id 57, sprite 28_000 frame 27
const ZONE: usize = 18; // zone 168 × 71 du bouton CONTINUE
const MESSAGE: usize = 23; // bandeau 795 × 103 du message de niveau
const ZONES: usize = 74; // nombre de fiches de la table

// 005e0850 cas 0xb : la planche 9 reçoit la frame 0xb7 (0xb8 en monde dino).
const PLATE_FRAME: usize = 0xb7;
// Bras 565c88, cas 0x19 : `MessageLevel_%i` si le niveau est sous 0x6f, sinon
// `MessageLevel_Generic_%i` (index non établi, U038).
const LAST_NUMBERED_LEVEL: u32 = 0x6e;

/// `005536bc` : une fiche de type 7 dont le bit 0 de `word[10]` est posé est
/// ancrée proportionnellement à la largeur d'écran : `width * x / 960`.
fn anchor(rows: &[Vec<i16>], i: usize, width: i32) -> Vec2 {
    let row = &rows[i];
    let x = i32::from(row[2]);
    let x = if row[0] == 7 && row[10] & 1 != 0 {
        x * width / 960
    } else {
        x
    };
    vec2(x as f32, f32::from(row[3]))
}

/// Zone de la fiche 18 en 960 × 640, indépendante du cache.
fn zone_hit(rows: &[Vec<i16>], point: Vec2, width: i32) -> bool {
    let row = rows.get(ZONE);
    let Some(row) = row else {
        return false;
    };
    let origin = anchor(rows, ZONE, width);
    let delta = point - origin;
    delta.x >= 0. && delta.y >= 0. && delta.x <= f32::from(row[5]) && delta.y <= f32::from(row[6])
}

pub(in crate::loading) struct LevelUp {
    rows: Vec<Vec<i16>>,
    background: Sprite,
    plate: Sprite,
    button: Sprite,
    /// `MessageLevel_<n>` du cache local, indexé par niveau.
    messages: Vec<Option<String>>,
    continue_label: String,
}

impl LevelUp {
    pub(in crate::loading) fn load(cache: &Path, lang: &LoadedLang) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_011.bin")).ok()?)?;
        if rows.len() != ZONES {
            return None;
        }
        // Garde de forme, comme `check_panel` pour 19_000 : fond centré,
        // planche, bouton, zone et bandeau aux coordonnées attendues.
        for i in [BACKGROUND, PLATE, BUTTON, MESSAGE, ZONE] {
            let row = &rows[i];
            if row.len() != if i == BACKGROUND || i == PLATE || i == BUTTON {
                30
            } else {
                16
            } {
                return None;
            }
        }
        if rows[BACKGROUND][1] != 24
            || rows[BACKGROUND][5] != 301
            || rows[PLATE][5] != 202
            || rows[PLATE][6] as usize != PLATE_FRAME
            || rows[BUTTON][5] != 200
            || rows[MESSAGE][5] != 795
            || rows[ZONE][5] != 168
        {
            return None;
        }
        let background = Sprite::load(
            cache,
            rows[BACKGROUND][5],
            &[rows[BACKGROUND][6] as usize],
        )?;
        let plate = Sprite::load(cache, rows[PLATE][5], &[PLATE_FRAME])?;
        let button = Sprite::load(cache, rows[BUTTON][5], &[rows[BUTTON][6] as usize])?;
        let mut messages = vec![None; LAST_NUMBERED_LEVEL as usize + 1];
        for (key, text) in &lang.entries {
            let Some(rest) = key.strip_prefix("MessageLevel_") else {
                continue;
            };
            let Ok(level) = rest.parse::<u32>() else {
                continue;
            };
            if level >= 1 && level <= LAST_NUMBERED_LEVEL {
                messages[level as usize] = Some(text.clone());
            }
        }
        Some(Self {
            rows,
            background,
            plate,
            button,
            messages,
            continue_label: lang.get("MainContinue")?.to_owned(),
        })
    }

    pub(in crate::loading) fn hit(&self, point: Vec2, width: i32) -> bool {
        zone_hit(&self.rows, point, width)
    }

    /// Bras `563060` et `565c88` : fond, planche, message de niveau, bouton
    /// CONTINUE et son libellé (`0053f500`, alignement 3, rétréci à la boîte).
    pub(in crate::loading) fn draw(
        &self,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        width: i32,
        level: u32,
        space: f32,
        line_height: f32,
    ) {
        let pos = |i: usize| anchor(&self.rows, i, width);
        let center = |i: usize| {
            pos(i)
                + vec2(
                    f32::from(self.rows[i][5] >> 1),
                    f32::from(self.rows[i][6] >> 1),
                )
        };
        self.background.draw(
            self.rows[BACKGROUND][6] as usize,
            pos(BACKGROUND) * unit,
            unit,
        );
        self.plate.draw(PLATE_FRAME, pos(PLATE) * unit, unit);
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
        if let Some(text) = self.messages.get(level as usize).and_then(|t| t.as_deref()) {
            let fit = f32::from(self.rows[MESSAGE][5]) / font.line_width(text);
            let scale = fit.min(1.);
            text_layer(
                screen,
                view,
                &screen.font_atlas,
                &font,
                text,
                center(MESSAGE) + vec2(0., baseline(&screen.font_header, scale)),
                scale,
            );
        }
        self.button.draw(
            self.rows[BUTTON][6] as usize,
            pos(BUTTON) * unit,
            unit,
        );
        let label = &self.continue_label;
        let fit = f32::from(self.rows[ZONE][5]) / font.line_width(label);
        let scale = fit.min(1.);
        text_layer(
            screen,
            view,
            &screen.font_atlas,
            &font,
            label,
            center(ZONE) + vec2(0., baseline(&screen.font_header, scale)),
            scale,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fiches minimales : `word[0]` type, `word[2..4]` position, `word[5..7]`
    /// taille ou sprite/frame, `word[10]` drapeaux d'ancrage.
    fn table() -> Vec<Vec<i16>> {
        let mut rows = vec![vec![0i16; 30]; ZONES];
        rows[BACKGROUND] = vec![1, 24, 480, 319, 25, 301, 0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 10,
            0, 0, 0, 1, 0, 5, -1, 3, 0];
        rows[PLATE] = vec![1, 43, 481, 423, 25, 202, 183, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 10,
            0, 0, 0, 1, 0, 0, 24, 0, 0];
        rows[BUTTON] = vec![1, 57, 483, 573, 25, 200, 27, -1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 100, 0, 1,
            28, 0, 0, 0, 1, 1, 10, 24, 0, 0];
        rows[ZONE] = vec![7, 58, 400, 534, 11, 168, 71, 0, 0, 0, 0, 24, 0, 0, 1, 50];
        rows[MESSAGE] = vec![7, 15, 83, 248, 11, 795, 103, 1, 0, 0, 5, 24, 0, 0, 1, 50];
        rows
    }

    /// 005536bc : la fiche 23 (bit 0 de word[10]) suit la largeur d'écran.
    #[test]
    fn level_up_anchors_follow_the_960_flag() {
        let rows = table();
        assert_eq!(anchor(&rows, BACKGROUND, 960).x, 480.);
        assert_eq!(anchor(&rows, MESSAGE, 960).x, 83.);
        // 1137 = 1280 × 640 / 720 : le bandeau garde sa proportion.
        assert_eq!(anchor(&rows, MESSAGE, 1137).x, 98.);
        // Le bouton (type 1, sans drapeau) reste à sa position brute.
        assert_eq!(anchor(&rows, BUTTON, 1137).x, 483.);
        assert_eq!(anchor(&rows, MESSAGE, 960).y, 248.);
    }

    /// La commande de fermeture est la zone 168 × 71 de la fiche 18.
    #[test]
    fn level_up_close_zone_is_the_continue_button() {
        let rows = table();
        assert!(zone_hit(&rows, vec2(400., 534.), 960));
        assert!(zone_hit(&rows, vec2(568., 605.), 960));
        assert!(!zone_hit(&rows, vec2(399., 534.), 960));
        assert!(!zone_hit(&rows, vec2(400., 606.), 960));
        assert!(!zone_hit(&rows, vec2(484., 300.), 960));
        assert!(!zone_hit(&rows[..ZONE], vec2(484., 569.), 960));
    }
}
