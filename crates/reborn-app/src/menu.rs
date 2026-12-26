//! Secondary pages. Local tables only, see research/30 §4 and research/19.
use super::*;

pub struct Menu {
    pub topics: Vec<(String, String)>,
    pub topic: usize,
    pub vip_start: usize,
    pub descriptions: HashMap<String, String>,
    pub tiers: HashMap<String, String>,
    pub audio: Option<(bool, f32)>,
    pub language: &'static str,
}

impl Menu {
    pub fn new(cache: &Path) -> Self {
        let tiers = std::fs::read(cache.join("tables/21_022.bin"))
            .ok()
            .and_then(|b| reborn_formats::vip::parse_vip_levels(&b))
            .unwrap_or_default()
            .into_iter()
            .map(|t| (format!("VIP_LEVEL_{}", t.level), t.name))
            .collect();
        let descriptions = std::fs::read(cache.join("tables/21_024.bin"))
            .ok()
            .and_then(|b| reborn_formats::vip::parse_vip_benefit_info(&b))
            .unwrap_or_default()
            .into_iter()
            .map(|b| (b.id, b.desc_key))
            .collect();
        Self {
            descriptions,
            topics: vec![],
            topic: 0,
            vip_start: 0,
            tiers,
            audio: None,
            language: "",
        }
    }

    pub fn load(&mut self, cache: &Path, french: bool) -> Option<HashMap<String, String>> {
        let (file, name) = if french {
            ("22.pak_001.bin", "Français")
        } else {
            ("22.pak_000.bin", "English")
        };
        let bytes = std::fs::read(cache.join("lang").join(file)).ok()?;
        let entries = reborn_formats::lang::parse_lang(&bytes);
        let lang: HashMap<_, _> = entries
            .iter()
            .map(|e| (e.id.clone(), e.text.clone()))
            .collect();
        if !lang.contains_key("MainContinue") {
            return None;
        }
        // Keep the table's order, independent of HashMap iteration.
        self.topics = entries
            .into_iter()
            .filter_map(|e| {
                let prefix = e.id.strip_suffix("_Content")?;
                if !prefix.starts_with("MainHelp_") {
                    return None;
                }
                Some((lang.get(&format!("{prefix}_Title"))?.clone(), e.text))
            })
            .collect();
        self.topic = 0;
        self.language = name;
        Some(lang)
    }

    pub fn guide(&self, ui: &Ui) -> Vec<String> {
        let Some((title, body)) = self.topics.get(self.topic) else {
            return vec!["—".into()];
        };
        let mut lines = vec![format!(
            "{} / {}    {}",
            self.topic + 1,
            self.topics.len(),
            title
        )];
        for paragraph in body.lines() {
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                let next = format!("{line} {word}");
                // Same inner margins and type scale as draw_page.
                if !line.is_empty() && ui.font.line_width(&next) * 0.62 > ui.w - 48. - 44. {
                    lines.push(std::mem::take(&mut line));
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
            }
            lines.push(line);
        }
        lines
    }
}

pub fn benefit(text: &str, value: i32) -> String {
    text.replace("%d", &value.unsigned_abs().to_string())
        .replace("%%", "%")
}

#[cfg(test)]
mod tests {
    #[test]
    fn numeric_benefits_preserve_literal_percent_and_static_descriptions() {
        assert_eq!(super::benefit("%d %%", 17), "17 %");
        assert_eq!(super::benefit("%d %%", -10), "10 %");
        assert_eq!(super::benefit("fixed", 0), "fixed");
    }
}
