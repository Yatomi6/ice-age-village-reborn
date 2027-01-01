use super::{Atlas, Painter};
use reborn_formats::font::{fold_char, glyph_frame};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Advances indexed by frame. Missing values and unmapped characters use gap.
pub struct Font<'a> {
    atlas: Atlas<'a>,
    mapping: Option<BTreeMap<char, usize>>,
    advances: &'a [f32],
    space_frame: Option<usize>,
    gap: f32,
    line_height: f32,
}

impl<'a> Font<'a> {
    /// Decoded schema-1 mapping. None selects D2 printable ASCII mode.
    pub fn new(
        atlas: Atlas<'a>,
        mapping: Option<&[Option<u32>]>,
        advances: &'a [f32],
        gap: f32,
        line_height: f32,
    ) -> Self {
        let mapping = mapping.map(|entries| {
            let mut map = BTreeMap::new();
            for (i, &cp) in entries
                .iter()
                .take(atlas.header.frames.len())
                .enumerate()
                .skip(2)
            {
                if let Some(c) = cp.and_then(char::from_u32) {
                    map.entry(c).or_insert(i);
                }
            }
            map
        });
        Self {
            atlas,
            mapping,
            advances,
            space_frame: None,
            gap,
            line_height,
        }
    }

    /// Use a specific advance marker for spaces in this font instance.
    pub fn with_space_frame(mut self, frame: usize) -> Self {
        self.space_frame = Some(frame);
        self
    }

    pub fn glyph(&self, c: char) -> Option<usize> {
        if c == ' ' && self.space_frame.is_some() {
            return self.space_frame;
        }
        match &self.mapping {
            Some(map) => map.get(&c).or_else(|| map.get(&fold_char(c))).copied(),
            None => glyph_frame(c).filter(|&i| i < self.atlas.header.frames.len()),
        }
    }

    fn advance(&self, index: Option<usize>) -> f32 {
        index
            .and_then(|i| self.advances.get(i))
            .copied()
            .unwrap_or(self.gap)
    }

    pub fn line_width(&self, line: &str) -> f32 {
        line.chars().map(|c| self.advance(self.glyph(c))).sum()
    }

    pub(super) fn paint(&self, p: &mut Painter<'_, '_>, string: &str, align: Align) {
        let item = p.item;
        for (row, line) in string.lines().enumerate() {
            let mut pen = match align {
                Align::Left => 0.,
                Align::Center => -self.line_width(line) / 2.,
                Align::Right => -self.line_width(line),
            };
            for c in line.chars() {
                let index = self.glyph(c);
                if let Some(frame) = index.filter(|_| c != ' ') {
                    let origin = [
                        item.origin[0] + pen * item.scale[0],
                        item.origin[1] + row as f32 * self.line_height * item.scale[1],
                    ];
                    p.frame(self.atlas, frame, origin, item.flags, true);
                }
                pen += self.advance(index);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compose, Atlas, Content, Draw, Item, Viewport};
    use reborn_formats::bsprite::{BspriteHeader, FModule, Frame, Module};

    const BASE: [f32; 2] = [100., 50.];

    /// Atlas synthétique : un module image 1×1 par frame, frames 2.. = glyphes.
    /// `advances` suit l’index de frame (frames 0 et 1 = marqueurs d’avance).
    fn header(glyphs: usize) -> BspriteHeader {
        let frames = glyphs + 2;
        BspriteHeader {
            flags: 0,
            width: 64,
            height: 64,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
            rects: vec![],
            modules: (0..frames)
                .map(|i| Module::Image {
                    x: (i * 2) as i16,
                    y: 0,
                    w: 1,
                    h: 1,
                })
                .collect(),
            fmodules: (0..frames)
                .map(|i| FModule {
                    module: i as u8,
                    x: 0,
                    y: 0,
                    flags: 0,
                })
                .collect(),
            frames: (0..frames)
                .map(|i| Frame {
                    first_fmodule: i as u16,
                    fmodule_count: 1,
                    rect_count: 0,
                    bounds: None,
                    collision: None,
                })
                .collect(),
            aframes: vec![],
            anims: vec![],
        }
    }

    /// Avances par frame (`research/25` : avance du FModule marqueur).
    /// Frames : 2 = espace (4), 3 = a (6), 4 = b (8), 5 = 1 (5), 6 = 2 (7),
    /// 7 = e (9). `gap` = avance de secours (10).
    const ADVANCES: [f32; 9] = [0., 0., 4., 6., 8., 5., 7., 9., 0.];
    const GAP: f32 = 10.;

    fn font(header: &BspriteHeader) -> Font<'_> {
        let mapping = [
            None,
            None,
            Some(32),
            Some('a' as u32),
            Some('b' as u32),
            Some('1' as u32),
            Some('2' as u32),
            Some('e' as u32),
            None,
        ];
        Font::new(Atlas { id: 1, header }, Some(&mapping), &ADVANCES, GAP, 24.)
    }

    fn view() -> Viewport {
        Viewport::new([938, 522], [938, 522]).unwrap()
    }

    fn draws(font: &Font<'_>, text: &str, align: Align) -> Vec<Draw> {
        let item = Item::new(Content::Text(font, text, align), BASE);
        compose(view(), &[item])
    }

    fn xs(draws: &[Draw]) -> Vec<f32> {
        draws.iter().map(|d| d.destination.origin[0]).collect()
    }

    #[test]
    fn explicit_space_marker_applies_to_width_and_paint() {
        let h = header(7);
        let f = font(&h).with_space_frame(5);
        assert_eq!(f.line_width("a b"), 6. + 5. + 8.);
        assert_eq!(xs(&draws(&f, "a b", Align::Left)), vec![100., 111.]);
    }

    #[test]
    fn spaces_advance_without_drawing() {
        let h = header(7);
        let f = font(&h);
        // Frame 2 (espace) est mappée : avance 4, aucun quad.
        assert_eq!(f.line_width(" "), 4.);
        assert_eq!(f.line_width("a b"), 6. + 4. + 8.);
        assert_eq!(xs(&draws(&f, "a b", Align::Left)), vec![100., 110.]);
    }

    #[test]
    fn accented_characters_fall_back_to_the_base_glyph() {
        let h = header(7);
        let f = font(&h);
        // « é » absent de la table : repli `fold_char` sur « e » (frame 7).
        assert_eq!(f.line_width("\u{e9}"), f.line_width("e"));
        assert_eq!(f.line_width("\u{e9}"), 9.);
        assert_eq!(xs(&draws(&f, "\u{e9}", Align::Left)), vec![100.]);
        assert_eq!(xs(&draws(&f, "e", Align::Left)), vec![100.]);
    }

    #[test]
    fn digits_use_their_frame_advance() {
        let h = header(7);
        let f = font(&h);
        assert_eq!(f.line_width("12"), 5. + 7.);
        assert_eq!(xs(&draws(&f, "12", Align::Left)), vec![100., 105.]);
    }

    #[test]
    fn absent_character_advances_by_the_gap_and_draws_nothing() {
        let h = header(7);
        let f = font(&h);
        assert_eq!(f.glyph('Z'), None);
        assert_eq!(f.line_width("Z"), GAP);
        assert!(draws(&f, "Z", Align::Left).is_empty());
        assert_eq!(f.line_width("aZb"), 6. + GAP + 8.);
        assert_eq!(xs(&draws(&f, "aZb", Align::Left)), vec![100., 116.]);
    }

    #[test]
    fn the_three_alignments_agree_with_the_measured_width() {
        let h = header(7);
        let f = font(&h);
        let width = f.line_width("ab");
        assert_eq!(width, 14.);
        let cases = [
            (Align::Left, 0., vec![100., 106.]),
            (Align::Center, -width / 2., vec![93., 99.]),
            (Align::Right, -width, vec![86., 92.]),
        ];
        for (align, start, expected) in cases {
            let emitted = draws(&f, "ab", align);
            assert_eq!(emitted.len(), 2);
            assert_eq!(xs(&emitted), expected);
            // Fin du tracé : origine du dernier glyphe + son avance.
            let last = &emitted[1];
            let end = last.destination.origin[0] + 8. - BASE[0];
            assert!(
                (end - start - width).abs() < 1e-6,
                "{end} vs {start}+{width}"
            );
        }
    }

    #[test]
    fn scale_multiplies_pen_positions_consistently() {
        let h = header(7);
        let f = font(&h);
        let mut item = Item::new(Content::Text(&f, "ab", Align::Center), BASE);
        item.scale = [2., 1.];
        let emitted = compose(view(), &[item]);
        // Centre et avances sont mis à l’échelle sans dérive : « b » se place
        // à deux fois l’avance de « a » après le début du tracé.
        let width = f.line_width("ab");
        assert_eq!(xs(&emitted)[0], BASE[0] - width / 2. * 2.);
        assert_eq!(xs(&emitted)[1], BASE[0] - width / 2. * 2. + 6. * 2.);
    }
}
