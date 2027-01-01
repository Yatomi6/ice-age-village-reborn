//! Prix en pièces P19 et P6, profil latin sans promotion. Voir research/90-prix.md.
use super::*;

pub(super) struct CoinPrice {
    pub(super) number: String,
    icon: std::rc::Rc<Sprite>,
    frame: usize,
    advance: f32,
    leading_space: bool,
}

// 00730534. Une clé présente avec chaîne vide est distincte d'une clé absente.
pub(super) fn amount(lang: &LoadedLang, value: i64) -> Option<String> {
    let digits = u32::try_from(value).ok()?.to_string();
    let key = match value {
        ..=999 => return Some(digits),
        1000..=9999 => "MainNumberSeperator1000",
        _ => "MainNumberSeperator10000",
    };
    let separator = match lang.get(key)? {
        "SPACE" => " ",
        "NONE" => "",
        text => text,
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

impl CoinPrice {
    pub(super) fn load(
        cache: &Path,
        lang: &LoadedLang,
        value: i64,
        frame: usize,
        leading_space: bool,
    ) -> Option<Self> {
        Self::with_icon(
            std::rc::Rc::new(Sprite::load(cache, 0, &[frame])?),
            lang,
            value,
            frame,
            leading_space,
        )
    }
    pub(super) fn with_icon(
        icon: std::rc::Rc<Sprite>,
        lang: &LoadedLang,
        value: i64,
        frame: usize,
        leading_space: bool,
    ) -> Option<Self> {
        let f = icon.header.frames.get(frame)?;
        if f.fmodule_count != 1 {
            return None;
        }
        let x = icon.header.fmodules.get(usize::from(f.first_fmodule))?.x;
        let advance = (f32::from(x) + f32::from(f.bounds?.w)).abs();
        Some(Self {
            number: amount(lang, value)?,
            icon,
            frame,
            advance,
            leading_space,
        })
    }

    pub(super) fn draw(
        &self,
        screen: &LoadingScreen,
        view: Viewport,
        font: &Font<'_>,
        center: Vec2,
        space: f32,
        face: Option<&Labels>,
    ) {
        let (header, texture) = face
            .map(|l| (&l.header, &l.texture))
            .unwrap_or((&screen.font_header, &screen.font_atlas));
        let gap = if self.leading_space { space } else { 0. };
        let width = (gap + self.advance + font.line_width(&self.number)) as i32;
        let origin = center + vec2(gap - (width >> 1) as f32, baseline(header, 1.));
        for (offset, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., [1.; 3], 1.)] {
            let pos = origin + Vec2::splat(offset);
            let mut coin = Item::new(
                Content::Frame(
                    Atlas {
                        id: 2,
                        header: &self.icon.header,
                    },
                    self.frame,
                ),
                pos.to_array(),
            );
            coin.effect.alpha = alpha;
            screen.paint(&compose(view, &[coin]), [1.; 3], &self.icon.texture);
            let mut number = Item::new(
                Content::Text(font, &self.number, Align::Left),
                (pos + vec2(self.advance, 0.)).to_array(),
            );
            number.effect.alpha = alpha;
            screen.paint(&compose(view, &[number]), tint, texture);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grouping_uses_the_localized_threshold_and_preserves_empty_entries() {
        let mut lang = LoadedLang { entries: vec![] };
        assert_eq!(amount(&lang, 999).as_deref(), Some("999"));
        assert!(amount(&lang, 1000).is_none());
        lang.entries
            .push(("MainNumberSeperator1000".into(), String::new()));
        lang.entries
            .push(("MainNumberSeperator10000".into(), "SPACE".into()));
        assert_eq!(amount(&lang, 1000).as_deref(), Some("1000"));
        assert_eq!(amount(&lang, 1234567).as_deref(), Some("1 234 567"));
    }
}
