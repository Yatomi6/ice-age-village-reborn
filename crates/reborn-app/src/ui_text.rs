//! Mise en page des paragraphes dans une boîte du client.
use super::{ui_reborn::Bounds, Align, Color, Effect, Rect, Ui};

// Use the same glyph advances for wrapping and drawing. Scale a long
// unbroken word as well as a paragraph with explicit line breaks.
pub(super) fn paragraph(
    text: &str,
    bounds: Rect,
    preferred: f32,
    measure: &dyn Fn(&str) -> f32,
) -> (f32, Vec<String>) {
    let lines = super::ui_reborn::wrap_label(text, bounds.w, preferred, measure);
    let widest = lines.iter().map(|s| measure(s)).fold(1., f32::max);
    let scale = preferred
        .min(bounds.w / widest)
        .min(bounds.h / (38. * lines.len().max(1) as f32));
    (scale, lines)
}

impl Ui<'_, '_> {
    pub fn paragraph(
        &self,
        bounds: Bounds,
        text: &str,
        preferred: f32,
        color: Color,
        align: Align,
        fx: Effect,
    ) {
        let text = super::renderable(text, self.font, self.lang);
        let (scale, lines) = paragraph(&text, bounds.rect(), preferred, &|s| {
            self.font.line_width(s)
        });
        let x = match align {
            Align::Left => bounds.x,
            Align::Center => bounds.x + bounds.w * 0.5,
            Align::Right => bounds.x + bounds.w,
        };
        let leading = 38. * scale;
        let y = bounds.y + (bounds.h - leading * lines.len() as f32) * 0.5 + leading * 0.75;
        for (i, line) in lines.iter().enumerate() {
            self.text(line, x, y + i as f32 * leading, scale, color, align, fx);
        }
    }
}
