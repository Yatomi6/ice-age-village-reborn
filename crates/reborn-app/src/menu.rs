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
        // Mêmes marges internes et échelle que draw_page ; C37 fournit le
        // retour à la ligne partagé (`ui_reborn::wrap_label`).
        lines.extend(wrap_guide_body(
            body,
            ui.w - GUIDE_PANEL_MARGIN - GUIDE_TEXT_MARGIN,
            GUIDE_TEXT_SCALE,
            &|text| ui.font.line_width(text),
        ));
        lines
    }
}

/// Échelle et marges du texte de l'aide dans `scene_ui::draw_page`.
pub(super) const GUIDE_TEXT_SCALE: f32 = 0.62;
pub(super) const GUIDE_PANEL_MARGIN: f32 = 48.0;
pub(super) const GUIDE_TEXT_MARGIN: f32 = 44.0;

/// Retour à la ligne du corps d'une rubrique d'aide (C37 `wrap_label`).
pub(super) fn wrap_guide_body(
    body: &str,
    max_px: f32,
    scale: f32,
    width_of: &dyn Fn(&str) -> f32,
) -> Vec<String> {
    ui_reborn::wrap_label(body, max_px, scale, width_of)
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

    #[test]
    fn guide_wrapping_uses_c37_rule_and_handles_empty_and_long_words() {
        let width = |s: &str| s.chars().count() as f32 * 10.0;
        assert!(super::wrap_guide_body("", 100.0, 0.62, &width).is_empty());
        let lines = super::wrap_guide_body("alpha beta gamma", 62.0, 1.0, &width);
        assert_eq!(
            lines,
            vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()]
        );
        for line in &lines {
            assert!(width(line) <= 62.0);
        }
        let explicit = super::wrap_guide_body("court\nsuite", 200.0, 1.0, &width);
        assert_eq!(explicit, vec!["court".to_string(), "suite".to_string()]);
        // Un mot plus large que la ligne reste seul, sans être coupé ici.
        let long = super::wrap_guide_body("supercalifragilistic", 30.0, 1.0, &width);
        assert_eq!(long, vec!["supercalifragilistic".to_string()]);
        assert_eq!(super::GUIDE_TEXT_SCALE, 0.62);
    }
}
