//! Écran de chargement interne (tranche 1), reconstruit uniquement à partir
//! des fonctions décodées dans `libiceage.so` (voir `research/76-demarrage.md`).
//!
//! - Fond `30_003` (frame 0), table `UI+0x1cf8` : appel `FUN_006e1844` avec
//!   `/30` et l'identifiant `6` (forcé à 3 par `FUN_006e1844` : `0x100`), puis
//!   `FUN_0078bf34(cx, cy, 0, 0, W / largeur, 1.0, ..., 0xff)`.
//! - Astuce : clé `.LANG` `MessageLoadingScreenHintTip` (section 555) et
//!   `MessageLoadingScreenHint<N>` (532..554), dessinée à `y = H - 40`
//!   (`DAT_01658788 = -40.0`, `DAT_019860d0 = 1.0`), centrée.
//! - Dimensions logiques : `FUN_00743f98` fixe la hauteur logique à 640 et
//!   `largeur = largeur_écran * 640 / hauteur_écran`.
//!
//! Police : l'astuce est construite dans la branche `0xb` du panneau P=1
//! (`FUN_00561ab0`) puis remise au moteur via `FUN_0061db0c`, dont l'appel
//! final (`0x646018` dans ce binaire) est un `ret` : le tracé natif n'existe
//! pas dans cette version. La police bitmap de référence de l'interface
//! (`0x51a`, slot `UI+0x1cf8+0x28d0`, atlas `1_000`) est donc celle qui
//! correspond à l'écran validé par le propriétaire (jalon 2).
//!
//! Choix de l'astuce : au démarrage, `FUN_004a5bb0` (cas 0) lit le nombre
//! `FUN_0067cd78(engine, 0x34f)` dans la table `21_000` (clé 847 = 23.0),
//! tire un entier `FUN_0072ac9c(n)` (MT19937, graine `time(NULL)`, modulo n)
//! et le stocke dans `UI+0x11ec4`. `FUN_00493a74` construit ensuite
//! `MessageLoadingScreenHint<index + 1>` (FUN_00657b20 formate `param_3 + 1`).
//! L'algorithme MT19937 est porté dans `MersenneTwister` ci-dessous.

use macroquad::prelude::*;
use reborn_formats::bsprite::BspriteHeader;
use reborn_formats::lang::parse_lang;
use reborn_render::{compose, Align, Atlas, Content, Draw, Effect, Font, Item, Viewport};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const REFERENCE_HEIGHT: f32 = 640.0;
/// Clé `21_000` du nombre d'astuces : `FUN_0067cd78(engine, 0x34f)`
/// (`0x4a5bb0` cas 0) → valeur 23.0 dans la table livrée.
const HINT_COUNT_KEY: u32 = 0x34f;
const BACKGROUND_ATLAS: &str = "30_003";
const BACKGROUND_FRAME: usize = 0;
const FONT_ATLAS: &str = "1_000";
const HINT_Y_OFFSET: f32 = -40.0;
/// Couleur des pages de récit `MainLoadingN` : `FUN_0053f910(ui, 0x520, 2)`
/// (`0x49b484`) branche par défaut (français : `UI+0x11e84` hors 5..15),
/// appliquée par `FUN_0078e550(R, V, B, police)` (`0x78e550`).
/// Constantes lues dans le binaire : `DAT_01658728` = 0.208 (G),
/// `DAT_01658724` = 0.325 (B), R = 0.
const STORY_COLOR: [f32; 3] = [0.0, 0.208, 0.325];

#[path = "loading/intro.rs"]
mod intro;

pub struct LoadingScreen {
    intro: Option<intro::Dialogue>,
    background: Texture2D,
    background_header: BspriteHeader,
    font_atlas: Texture2D,
    font_header: BspriteHeader,
    mapping: Option<Vec<Option<u32>>>,
    advances: Vec<f32>,
    gap: f32,
    line_height: f32,
    hint: String,
    /// Pages de récit `MainLoading1..4` (section `.LANG`).
    story: Vec<String>,
    /// Progression de chargement 0..100 (sélectionne la page de récit).
    progress: u32,
}

struct LoadedLang {
    entries: Vec<(String, String)>,
}

impl LoadedLang {
    fn load(path: &Path) -> Option<Self> {
        let data = std::fs::read(path).ok()?;
        let entries = parse_lang(&data)
            .into_iter()
            .map(|entry| (entry.id, entry.text))
            .collect();
        Some(Self { entries })
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(id, _)| id == key)
            .map(|(_, text)| text.as_str())
    }
}

fn glyph_mapping(json: &str, atlas: &str) -> Option<Vec<Option<u32>>> {
    let doc: serde_json::Value = serde_json::from_str(json).ok()?;
    if doc.get("schema")?.as_u64()? != 1 {
        return None;
    }
    let mapping = doc.get("atlases")?.get(atlas)?.get("mapping")?.as_array()?;
    let out: Vec<Option<u32>> = mapping
        .iter()
        .map(|cp| cp.as_u64().and_then(|v| u32::try_from(v).ok()))
        .collect();
    out.iter().skip(2).any(|cp| cp.is_some()).then_some(out)
}

fn font_metrics(header: &BspriteHeader) -> (Vec<f32>, f32) {
    let raw: Vec<Option<f32>> = header
        .frames
        .iter()
        .map(|frame| {
            let start = frame.first_fmodule as usize;
            let count = frame.fmodule_count as usize;
            header
                .fmodules
                .get(start..start + count)
                .and_then(|fms| fms.first())
                .filter(|fm| fm.module == 0)
                .map(|fm| fm.x as f32)
        })
        .collect();
    let known: Vec<f32> = raw.iter().filter_map(|v| *v).filter(|v| *v > 0.0).collect();
    let gap = if known.is_empty() {
        6.0
    } else {
        known.iter().sum::<f32>() / known.len() as f32
    };
    let advances = raw.into_iter().map(|v| v.unwrap_or(gap)).collect();
    (advances, gap)
}

fn load_texture(path: &Path) -> Option<Texture2D> {
    let bytes = std::fs::read(path).ok()?;
    Some(Texture2D::from_file_with_format(&bytes, None))
}

/// Les atlas de glyphes BSPRITE `0x4444` gardent la clé magenta `(255, g, 255)`
/// où `g` porte la couverture (`research/45` §4.1). On convertit cette clé en
/// alpha avant l'envoi au GPU, sinon chaque glyphe traîne un contour rose.
fn font_pixels(rgba: Vec<u8>, format: Option<u16>) -> Vec<u8> {
    match format {
        Some(0x4444) => reborn_formats::font::magenta_key_to_alpha(rgba),
        _ => rgba,
    }
}

fn load_font_texture(path: &Path, header: &BspriteHeader) -> Option<Texture2D> {
    let bytes = std::fs::read(path).ok()?;
    let mut image = Image::from_file_with_format(&bytes, None).ok()?;
    image.bytes = font_pixels(image.bytes, header.pixel_format);
    Some(Texture2D::from_image(&image))
}

fn load_header(cache: &Path, name: &str) -> Option<BspriteHeader> {
    let data = std::fs::read(cache.join("meta").join(format!("{name}.bin"))).ok()?;
    reborn_formats::parse_bsprite_header(&data)
}

/// MT19937 d'origine (init `69069 * état`, torsion `0x9908b0df`, masques
/// standards), porté depuis `FUN_0072ace8` / `FUN_0072ad68`.
struct MersenneTwister {
    state: [u32; 624],
    index: usize,
}

impl MersenneTwister {
    fn new(seed: u32) -> Self {
        let mut state = [0u32; 624];
        state[0] = seed;
        for i in 1..624 {
            state[i] = state[i - 1].wrapping_mul(69069);
        }
        Self { state, index: 624 }
    }

    fn twist(&mut self) {
        for i in 0..624 {
            let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % 624] & 0x7fff_ffff);
            self.state[i] =
                self.state[(i + 397) % 624] ^ (y >> 1) ^ if y & 1 != 0 { 0x9908_b0df } else { 0 };
        }
        self.index = 0;
    }

    /// `FUN_0072ac9c(limit)` : `FUN_0072ad68` retourne `valeur % limit`.
    fn below(&mut self, limit: u32) -> u32 {
        if limit == 0 {
            return 0;
        }
        if self.index >= 624 {
            self.twist();
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y % limit
    }
}

/// `FUN_00493a74` : clé `"MessageLoadingScreenHint"` + `(param_3 + 1)` en
/// décimal (`FUN_00657b20`), puis préfixe `MessageLoadingScreenHintTip`.
fn command_hint(lang: &LoadedLang, index: u32) -> Option<String> {
    let tip = lang.get("MessageLoadingScreenHintTip")?;
    let key = format!("MessageLoadingScreenHint{}", index + 1);
    let body = lang.get(&key)?;
    Some(format!("{tip} {body}"))
}

fn hint_count(cache: &Path) -> Option<u32> {
    let data = std::fs::read(cache.join("tables/21_000.bin")).ok()?;
    let entries = reborn_formats::tables::parse_indexed_floats(&data)?;
    let value = entries
        .iter()
        .find(|entry| entry.index == HINT_COUNT_KEY)?
        .value;
    (value >= 1.0).then_some(value as u32)
}

/// Graine `time(NULL)` de `FUN_0072ace8`.
fn now_seed() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0)
}

/// Pages de récit référencées par `FUN_0061c87c` : `"MainLoading" + index`.
fn story_pages(lang: &LoadedLang) -> Vec<String> {
    (1..=4)
        .map(|i| {
            lang.get(&format!("MainLoading{i}"))
                .unwrap_or("")
                .to_owned()
        })
        .filter(|text| !text.is_empty())
        .collect()
}

/// Mapping implemented by `FUN_004b71c0` after `GetDeviceLanguage()`.
/// `C`/`POSIX` values are skipped: they carry no language code on Linux.
fn language_index_from(value: &str) -> Option<u8> {
    let parts: Vec<_> = value
        .split(['_', '-', '.', '@'])
        .filter(|part| !part.is_empty())
        .collect();
    let language = parts.first()?.to_ascii_uppercase();
    let index = match language.as_str() {
        "EN" => 0,
        "FR" => 1,
        "DE" => 2,
        "IT" => 3,
        "ES" => 4,
        "JP" | "JA" => 5,
        "KR" | "KO" => 6,
        "ZH" => {
            if parts.iter().any(|part| part.eq_ignore_ascii_case("TW")) {
                15
            } else {
                7
            }
        }
        "PT" | "BR" => 8,
        "RU" => 9,
        "TR" => 10,
        "AR" => 11,
        "TH" => 12,
        "IN" => 13,
        _ => return None,
    };
    Some(index)
}

fn language_index() -> Option<u8> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find_map(|value| language_index_from(&value))
}

/// Sélection de la page de récit par la progression (`FUN_0061ca5c`) :
/// `pas = 100 / pages`, page = `progression / pas`, bornée à la dernière
/// page. Chaque page « disponible » (bit 0x20 des frames) est comptée.
fn story_page_index(pages: usize, progress: u32) -> usize {
    if pages == 0 {
        return 0;
    }
    let step = 100 / pages as u32;
    if step == 0 {
        return 0;
    }
    ((progress / step) as usize).min(pages - 1)
}

fn loading_text<'a>(font: &'a Font<'a>, text: &'a str, origin: [f32; 2]) -> Item<'a> {
    let mut item = Item::new(Content::Text(font, text, Align::Center), origin);
    // À couche égale, compose dessine le premier élément (le fond) en dernier.
    item.layer = 1;
    item
}

impl LoadingScreen {
    pub fn load(cache: &Path) -> Option<Self> {
        let background = load_texture(&cache.join(format!("textures/{BACKGROUND_ATLAS}.png")))?;
        let background_header = load_header(cache, BACKGROUND_ATLAS)?;
        let font_header = load_header(cache, FONT_ATLAS)?;
        let font_atlas = load_font_texture(
            &cache.join(format!("textures/{FONT_ATLAS}.png")),
            &font_header,
        )?;
        let mapping = std::fs::read_to_string(cache.join("fonts/glyph-map.json"))
            .ok()
            .and_then(|json| glyph_mapping(&json, FONT_ATLAS));
        let (advances, gap) = font_metrics(&font_header);
        // À la première ouverture, le natif consomme UI+0xa36 et ouvre
        // Dialog_NewStoryDialog_1_1 (research/78). La langue suit
        // FUN_004b71c0; l'env ne sert qu'à comparer explicitement une langue.
        let index = match std::env::var("REBORN_P55_LANG") {
            Ok(value) => value.parse::<u8>().ok()?,
            Err(_) => language_index()?,
        };
        let lang = LoadedLang::load(&cache.join(format!("lang/22.pak_{index:03}.bin")))?;
        let dialogue =
            intro::Dialogue::load(cache, &lang, &font_header, mapping.as_deref()?, &advances)?;
        Some(Self {
            intro: Some(dialogue),
            background,
            background_header,
            font_atlas,
            font_header,
            mapping,
            advances,
            gap,
            line_height: 24.0,
            hint: String::new(),
            story: Vec::new(),
            progress: 0,
        })
    }

    fn logical_width(screen_width: f32, screen_height: f32) -> f32 {
        screen_width * REFERENCE_HEIGHT / screen_height.max(1.0)
    }

    fn background_frame_width(&self) -> f32 {
        self.background_header
            .frames
            .get(BACKGROUND_FRAME)
            .and_then(|frame| frame.bounds)
            .map(|bounds| f32::from(bounds.w))
            .unwrap_or(1.0)
    }

    pub fn draw(&self) {
        let screen = [
            screen_width().max(1.0) as u32,
            screen_height().max(1.0) as u32,
        ];
        if let Some(dialogue) = &self.intro {
            dialogue.draw(self, screen);
            return;
        }
        let logical_w = Self::logical_width(screen[0] as f32, screen[1] as f32);
        let viewport = match Viewport::new([logical_w.round() as u32, 640], screen) {
            Some(v) => v,
            None => return,
        };

        let mut background = Item::new(
            Content::Frame(
                Atlas {
                    id: 1,
                    header: &self.background_header,
                },
                BACKGROUND_FRAME,
            ),
            [(logical_w / 2.0).round(), REFERENCE_HEIGHT / 2.0],
        );
        background.scale = [logical_w / self.background_frame_width(), 1.0];
        background.effect = Effect::VISIBLE;

        let font = Font::new(
            Atlas {
                id: 2,
                header: &self.font_header,
            },
            self.mapping.as_deref(),
            &self.advances,
            self.gap,
            self.line_height,
        );
        let hint = loading_text(
            &font,
            &self.hint,
            [(logical_w / 2.0).round(), REFERENCE_HEIGHT + HINT_Y_OFFSET],
        );

        let draws = compose(viewport, &[background, hint]);
        clear_background(BLACK);
        self.render(&draws, [1.0, 1.0, 1.0]);
        // Page de récit affichée pendant le chargement (hors village) :
        // texte centré, police 0x520 → atlas 1_000 en français, couleur
        // `FUN_0053f910(ui, 0x520, 2)`.
        if let Some(page) = self
            .story
            .get(story_page_index(self.story.len(), self.progress))
        {
            let story = loading_text(
                &font,
                page,
                [(logical_w / 2.0).round(), (REFERENCE_HEIGHT / 2.0).round()],
            );
            let story_draws = compose(viewport, &[story]);
            self.render(&story_draws, STORY_COLOR);
        }
    }

    pub fn advance_at(&mut self, size: [u32; 2], point: Vec2) -> bool {
        self.intro
            .as_mut()
            .is_some_and(|dialogue| dialogue.advance_at(size, point))
    }

    fn render(&self, draws: &[Draw], tint: [f32; 3]) {
        for draw in draws {
            let texture = match draw.texture {
                1 => &self.background,
                2 => &self.font_atlas,
                _ => continue,
            };
            let src = Rect::new(
                draw.source.origin[0],
                draw.source.origin[1],
                draw.source.size[0],
                draw.source.size[1],
            );
            let dest = vec2(draw.destination.size[0], draw.destination.size[1]);
            draw_texture_ex(
                texture,
                draw.destination.origin[0],
                draw.destination.origin[1],
                Color::new(tint[0], tint[1], tint[2], draw.alpha),
                DrawTextureParams {
                    dest_size: Some(dest),
                    source: Some(src),
                    ..Default::default()
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_keyed_fonts_use_green_as_coverage() {
        let pixels = vec![255, 0, 255, 255, 255, 119, 255, 255, 0, 0, 0, 0];
        for format in [None, Some(0x8888)] {
            assert_eq!(font_pixels(pixels.clone(), format), pixels);
        }
        assert_eq!(
            font_pixels(pixels, Some(0x4444)),
            [255, 255, 255, 0, 255, 255, 255, 119, 0, 0, 0, 0]
        );
    }

    #[test]
    fn logical_size_matches_decoded_height() {
        assert_eq!(
            LoadingScreen::logical_width(1280.0, 720.0),
            1280.0 * 640.0 / 720.0
        );
        assert_eq!(LoadingScreen::logical_width(0.0, 0.0), 0.0);
    }

    #[test]
    fn text_layer_stays_above_background() {
        use reborn_formats::bsprite::{FModule, Frame, Module};

        let frame = Frame {
            first_fmodule: 0,
            fmodule_count: 1,
            rect_count: 0,
            bounds: None,
            collision: None,
        };
        let h = BspriteHeader {
            flags: 0,
            width: 2,
            height: 2,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
            rects: vec![],
            modules: vec![Module::Image {
                x: 0,
                y: 0,
                w: 2,
                h: 2,
            }],
            fmodules: vec![FModule {
                module: 0,
                x: 0,
                y: 0,
                flags: 0,
            }],
            frames: vec![frame; 3],
            aframes: vec![],
            anims: vec![],
        };
        let font = Font::new(
            Atlas { id: 2, header: &h },
            Some(&[None, None, Some('x' as u32)]),
            &[0., 0., 2.],
            0.,
            2.,
        );
        let bg = Item::new(Content::Frame(Atlas { id: 1, header: &h }, 0), [0., 0.]);
        let text = loading_text(&font, "x", [1., 0.]);
        let draws = compose(Viewport::new([2, 2], [2, 2]).unwrap(), &[bg, text]);
        assert_eq!(draws.len(), 2);
        assert_eq!([draws[0].texture, draws[1].texture], [1, 2]);
        assert_eq!(draws[0].destination, draws[1].destination);
    }

    #[test]
    fn hint_uses_lang_sections() {
        let lang = LoadedLang {
            entries: vec![
                ("MessageLoadingScreenHintTip".into(), "Astuce :".into()),
                ("MessageLoadingScreenHint1".into(), "Texte".into()),
                ("MessageLoadingScreenHint23".into(), "Dernier".into()),
            ],
        };
        assert_eq!(command_hint(&lang, 0).as_deref(), Some("Astuce : Texte"));
        assert_eq!(command_hint(&lang, 22).as_deref(), Some("Astuce : Dernier"));
        assert_eq!(command_hint(&lang, 1), None);
    }

    #[test]
    fn mt19937_matches_the_original_sequence() {
        // Généré depuis FUN_0072ace8/FUN_0072ad68 (init 69069, MT19937).
        let mut mt = MersenneTwister::new(1);
        assert_eq!(mt.below(u32::MAX), 3_796_174_982);
        assert_eq!(mt.below(u32::MAX), 4_182_529_786);
        let mut mt = MersenneTwister::new(12345);
        assert_eq!(mt.below(23), 9);
        assert_eq!(mt.below(23), 5);
        assert_eq!(mt.below(23), 22);
        assert_eq!(MersenneTwister::new(7).below(0), 0);
    }

    #[test]
    fn story_pages_use_mainloading_keys() {
        let lang = LoadedLang {
            entries: vec![
                ("MainLoading1".into(), "Un".into()),
                ("MainLoading2".into(), "Deux".into()),
                ("MainLoading4".into(), "Quatre".into()),
            ],
        };
        assert_eq!(story_pages(&lang), vec!["Un", "Deux", "Quatre"]);
    }

    #[test]
    fn story_page_follows_loading_progress() {
        // `FUN_0061ca5c` : pas = 100 / 4 = 25 par page.
        assert_eq!(story_page_index(4, 0), 0);
        assert_eq!(story_page_index(4, 24), 0);
        assert_eq!(story_page_index(4, 25), 1);
        assert_eq!(story_page_index(4, 50), 2);
        assert_eq!(story_page_index(4, 100), 3);
        assert_eq!(story_page_index(0, 100), 0);
    }

    #[test]
    fn language_index_matches_native_mapping() {
        assert_eq!(language_index_from("en_US.UTF-8"), Some(0));
        assert_eq!(language_index_from("fr-FR"), Some(1));
        assert_eq!(language_index_from("zh_Hant_TW"), Some(15));
        assert_eq!(language_index_from("zh_CN"), Some(7));
        assert_eq!(language_index_from("pt_BR"), Some(8));
        assert_eq!(language_index_from("C.UTF-8"), None);
        assert_eq!(language_index_from("xx_YY"), None);
    }
}
