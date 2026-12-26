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
            gap,
            line_height,
        }
    }

    pub fn glyph(&self, c: char) -> Option<usize> {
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
