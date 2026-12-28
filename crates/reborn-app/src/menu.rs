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
        self.load_checked(cache, french, |_| true)
    }

    pub fn load_checked(
        &mut self,
        cache: &Path,
        french: bool,
        supports: impl FnOnce(&HashMap<String, String>) -> bool,
    ) -> Option<HashMap<String, String>> {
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
        if lang.get("MainContinue").is_none_or(|t| t.trim().is_empty()) || !supports(&lang) {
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
        self.topic = self.topic.min(self.topics.len().saturating_sub(1));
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

// Host owns the audio engine and the save session. Keep preferences independent
// of device availability so a silent launch cannot overwrite the user's mix.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Preferences {
    pub french: bool,
    pub muted: bool,
    pub master: f32,
    pub music: f32,
    pub effects: f32,
}

#[allow(dead_code)]
impl Preferences {
    fn validate(self) -> std::io::Result<Self> {
        if [self.master, self.music, self.effects]
            .iter()
            .all(|v| (0.0..=1.0).contains(v))
        {
            Ok(self)
        } else {
            Err(std::io::ErrorKind::InvalidData.into())
        }
    }
    pub fn toggle(&mut self, device_available: bool) -> bool {
        if device_available {
            self.muted = !self.muted;
        }
        device_available
    }
    pub fn restore(map: &Path) -> std::io::Result<Self> {
        let bytes = std::fs::read(map.with_file_name("options-v1.reborn.json"))?;
        serde_json::from_slice::<Self>(&bytes)?.validate()
    }
    pub fn stage(self, map: &Path, batch: &mut transaction::Batch) -> std::io::Result<()> {
        batch.stage(
            &map.with_file_name("options-v1.reborn.json"),
            &serde_json::to_vec(&self.validate()?)?,
        )
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    #[test]
    fn options_restart() {
        let dir = std::env::temp_dir().join(format!("options-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let map = dir.join("map");
        let session = transaction::Session::open(&map).unwrap();
        let mut p = Preferences {
            french: true,
            muted: false,
            master: 0.5,
            music: 0.3,
            effects: 0.7,
        };
        assert!(!p.toggle(false));
        assert!(!p.muted);
        assert!(p.toggle(true));
        assert!(p.muted);
        assert!(p.toggle(true));
        assert!(!p.muted);
        let mut batch = transaction::Batch::default();
        p.stage(&map, &mut batch).unwrap();
        batch.commit(&session).unwrap();
        let mut interrupted = transaction::Batch::default();
        Preferences { music: 0., ..p }
            .stage(&map, &mut interrupted)
            .unwrap();
        drop(interrupted);
        drop(session);
        let session = transaction::Session::open(&map).unwrap();
        assert_eq!(Preferences::restore(&map).unwrap(), p);
        assert!(Preferences {
            effects: f32::NAN,
            ..p
        }
        .validate()
        .is_err());
        drop(session);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn missing_font_preserves_selection() {
        let dir = std::env::temp_dir().join(format!("lang-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::create_dir(dir.join("lang")).unwrap();
        let mut menu = Menu::new(&dir);
        let mut bytes = Vec::new();
        for (key, value) in [
            ("MainContinue", "x"),
            ("MainHelp_A_Title", "a"),
            ("MainHelp_A_Content", "b"),
            ("MainHelp_B_Title", "c"),
            ("MainHelp_B_Content", "d"),
        ] {
            for field in [key, value] {
                bytes.extend((field.len() as u16).to_be_bytes());
                bytes.extend(field.as_bytes());
            }
            bytes.extend([0; 4]);
        }
        for file in ["22.pak_000.bin", "22.pak_001.bin"] {
            std::fs::write(dir.join("lang").join(file), &bytes).unwrap();
        }
        menu.load(&dir, true).unwrap();
        let topics = menu.topics.clone();
        menu.topic = 1;
        let before = menu.language;
        assert!(menu.load_checked(&dir, false, |_| false).is_none());
        assert_eq!(menu.language, before);
        assert_eq!(menu.topic, 1);
        assert_eq!(menu.topics, topics);
        menu.load_checked(&dir, false, |_| true).unwrap();
        assert_ne!(menu.language, before);
        assert_eq!(menu.topic, 1);
        assert_eq!(menu.topics.len(), topics.len());
        // Un fichier de langue absent laisse la langue et les rubriques en place.
        std::fs::remove_file(dir.join("lang").join("22.pak_000.bin")).unwrap();
        let language = menu.language;
        assert!(menu.load_checked(&dir, false, |_| true).is_none());
        assert_eq!(menu.language, language);
        assert_eq!(menu.topics.len(), topics.len());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refused_write_preserves_saved_preferences() {
        let dir = std::env::temp_dir().join(format!("options-refused-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).unwrap();
        let map = dir.join("map");
        let session = transaction::Session::open(&map).unwrap();
        let saved = Preferences {
            french: false,
            muted: true,
            master: 0.4,
            music: 0.6,
            effects: 0.8,
        };
        let mut batch = transaction::Batch::default();
        saved.stage(&map, &mut batch).unwrap();
        batch.commit(&session).unwrap();

        // Un résidu invalide dans le répertoire de préparation fait échouer
        // la publication, comme une écriture refusée en profil privé.
        let preparing = dir.join(".reborn-preparing");
        std::fs::create_dir(&preparing).unwrap();
        std::fs::write(preparing.join("keep.txt"), b"x").unwrap();
        let next = Preferences {
            french: true,
            master: 0.1,
            ..saved
        };
        let mut batch = transaction::Batch::default();
        next.stage(&map, &mut batch).unwrap();
        assert!(batch.commit(&session).is_err());
        assert_eq!(Preferences::restore(&map).unwrap(), saved);

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn invalid_saved_options_are_never_accepted() {
        let dir = std::env::temp_dir().join(format!("options-invalid-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).unwrap();
        let map = dir.join("map");
        let path = map.with_file_name("options-v1.reborn.json");
        for body in [
            "{\"french\":true,\"muted\":false,\"master\":1.5,\"music\":1.0,\"effects\":1.0}",
            "{\"french\":true,\"muted\":false,\"master\":0.5,\"music\":0.5,\"effects\":0.5,\"extra\":1}",
            "not-json",
        ] {
            std::fs::write(&path, body).unwrap();
            assert!(Preferences::restore(&map).is_err());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
