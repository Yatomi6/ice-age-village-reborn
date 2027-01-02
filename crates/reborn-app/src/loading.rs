//! Dialogue d'ouverture P55. Son chemin natif et la file de répliques sont
//! documentés dans `research/78-dialogue-p55.md`. Le panneau charge ses
//! textes depuis la langue sélectionnée par `FUN_004b71c0` et ses textures,
//! atlas et tables depuis le cache local issu de l'APK.

use macroquad::prelude::*;
use reborn_core::progression::VillageName;
use reborn_formats::bsprite::BspriteHeader;
use reborn_formats::lang::parse_lang;
use reborn_render::{compose, Align, Atlas, Content, Draw, Font, Item, Viewport};
use std::cell::RefCell;
use std::path::Path;

const REFERENCE_HEIGHT: f32 = 640.0;
const BACKGROUND_ATLAS: &str = "30_003";
const FONT_ATLAS: &str = "1_000";

#[path = "loading/intro.rs"]
mod intro;
#[path = "loading/p6_clock.rs"]
mod p6_clock;
#[path = "loading/profile.rs"]
mod profile;
#[path = "loading/village.rs"]
mod village;

/// Polices monospace système essayées pour le panneau de debug, dans
/// l'ordre : la première lisible sert à tous les textes du panneau. Aucune
/// police n'est embarquée dans le dépôt ; sans elles, le panneau retombe sur
/// la police des dialogues (`1_000`), comme les autres panneaux.
const DEBUG_FONTS: [&str; 8] = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/liberation/LiberationMono-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaMono-Regular.ttf",
];

/// Charge la première police monospace système lisible, si la machine en a
/// une.
fn debug_font() -> Option<macroquad::text::Font> {
    for path in DEBUG_FONTS {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        if let Ok(font) = macroquad::text::load_ttf_font_from_bytes(&bytes) {
            return Some(font);
        }
    }
    None
}

/// Tailles en pixels d'écran des trois niveaux typographiques du panneau :
/// titre, intertitre de section, corps.
fn debug_sizes(unit: Vec2) -> [f32; 3] {
    [
        (crate::debug_menu::SIZE_TITLE * unit.y).round().max(8.),
        (crate::debug_menu::SIZE_SECTION * unit.y).round().max(6.),
        (crate::debug_menu::SIZE_BODY * unit.y).round().max(8.),
    ]
}

/// Taille d'un niveau typographique.
fn level_size(level: crate::debug_menu::Level, sizes: [f32; 3]) -> f32 {
    match level {
        crate::debug_menu::Level::Title => sizes[0],
        crate::debug_menu::Level::Section => sizes[1],
        crate::debug_menu::Level::Body => sizes[2],
    }
}

/// Métriques verticales du panneau de debug, à la taille du corps : celles
/// de la police monospace système si elle est là, sinon celles de la police
/// des dialogues (`1_000`).
fn debug_metrics(
    header: &BspriteHeader,
    mono: Option<&macroquad::text::Font>,
    unit: Vec2,
) -> Option<crate::debug_menu::Metrics> {
    let title_scale = crate::debug_menu::SIZE_TITLE / crate::debug_menu::SIZE_BODY;
    let section_scale = crate::debug_menu::SIZE_SECTION / crate::debug_menu::SIZE_BODY;
    if let Some(font) = mono {
        let size = debug_sizes(unit)[2] as u16;
        let dims = measure_text("Hg", Some(font), size, 1.0);
        return Some(crate::debug_menu::Metrics {
            line_height: dims.height / unit.y,
            ascent: dims.offset_y / unit.y,
            title_scale,
            section_scale,
        });
    }
    let (line_height, _) = intro::hud::metrics(header)?;
    let mark = usize::from(header.frames.first()?.first_fmodule);
    let ascent = -f32::from(header.fmodules.get(mark)?.y);
    let body = crate::debug_menu::BODY;
    Some(crate::debug_menu::Metrics {
        line_height: line_height * body,
        ascent: ascent * body,
        title_scale,
        section_scale,
    })
}

/// Contour arrondi de `thickness` pixels : quatre côtés droits et quatre arcs
/// de coin (aucune dépendance nouvelle).
fn rounded_outline(x: f32, y: f32, w: f32, h: f32, radius: f32, thickness: f32, color: Color) {
    if w <= 0. || h <= 0. || thickness <= 0. {
        return;
    }
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.);
    let t = thickness.min(w * 0.5).min(h * 0.5);
    if r <= 0.5 {
        draw_rectangle(x, y, w, t, color);
        draw_rectangle(x, y + h - t, w, t, color);
        draw_rectangle(x, y, t, h, color);
        draw_rectangle(x + w - t, y, t, h, color);
        return;
    }
    draw_rectangle(x + r, y, (w - 2. * r).max(0.), t, color);
    draw_rectangle(x + r, y + h - t, (w - 2. * r).max(0.), t, color);
    draw_rectangle(x, y + r, t, (h - 2. * r).max(0.), color);
    draw_rectangle(x + w - t, y + r, t, (h - 2. * r).max(0.), color);
    // Quatre arcs de coin, de 90° chacun : l'angle 0 regarde à droite et les
    // angles tournent vers le bas de l'écran.
    let inner = (r - t).max(0.);
    for (cx, cy, rotation) in [
        (x + r, y + r, 180.),
        (x + w - r, y + r, 270.),
        (x + w - r, y + h - r, 0.),
        (x + r, y + h - r, 90.),
    ] {
        draw_arc(cx, cy, 8, inner, rotation, t, 90., color);
    }
}

/// Couleur du panneau de debug depuis des composantes 0…255.
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::new(
        r as f32 / 255.,
        g as f32 / 255.,
        b as f32 / 255.,
        a as f32 / 255.,
    )
}

/// Rectangle arrondi plein : un corps, deux bandes et quatre disques de coin
/// (aucune dépendance nouvelle, `draw_circle` de macroquad suffit).
fn rounded_fill(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    if w <= 0. || h <= 0. {
        return;
    }
    let r = radius.min(w * 0.5).min(h * 0.5);
    if r <= 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }
    draw_rectangle(x + r, y, w - 2. * r, h, color);
    draw_rectangle(x, y + r, r, h - 2. * r, color);
    draw_rectangle(x + w - r, y + r, r, h - 2. * r, color);
    draw_circle(x + r, y + r, r, color);
    draw_circle(x + w - r, y + r, r, color);
    draw_circle(x + r, y + h - r, r, color);
    draw_circle(x + w - r, y + h - r, r, color);
}

/// Rectangle arrondi **en haut** seulement (barre de titre, barre d'onglets).
fn rounded_top(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    if w <= 0. || h <= 0. {
        return;
    }
    let r = radius.min(w * 0.5).min(h);
    if r <= 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }
    draw_rectangle(x, y + r, w, h - r, color);
    draw_rectangle(x + r, y, w - 2. * r, r, color);
    draw_circle(x + r, y + r, r, color);
    draw_circle(x + w - r, y + r, r, color);
}

/// Rectangle arrondi rempli d'un dégradé vertical : macroquad ne sait pas
/// dégradér un rectangle, on peint donc des bandes dont les coins suivent
/// l'arrondi.
fn rounded_gradient(x: f32, y: f32, w: f32, h: f32, radius: f32, top: Color, bottom: Color) {
    if w <= 0. || h <= 0. {
        return;
    }
    let r = radius.min(w * 0.5).min(h * 0.5);
    let bands = (h / 2.5).ceil().clamp(2., 80.);
    let count = bands as i32;
    let step = h / bands;
    for index in 0..count {
        let t = (index as f32 + 0.5) / bands;
        let mid = y + t * h;
        // Demi-largeur retirée dans les coins : l'arc d'un disque de rayon r.
        let off = if mid < y + r {
            r - (mid - y)
        } else if mid > y + h - r {
            r - (y + h - mid)
        } else {
            0.
        };
        let inset = if off > 0. {
            r - (r * r - off * off).max(0.).sqrt()
        } else {
            0.
        };
        draw_rectangle(
            x + inset,
            mid - step * 0.5 - 0.5,
            w - 2. * inset,
            step + 1.,
            lerp_color(top, bottom, t),
        );
    }
}

/// Mélange deux couleurs (`t` = 0 rend `a`, `t` = 1 rend `b`).
fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn village_point(size: [u32; 2], point: Vec2) -> (Vec2, i32) {
    let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as i32;
    (
        point / vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT),
        w,
    )
}

pub struct LoadingScreen {
    /// Cache local, gardé pour reconstruire la scène après une cinématique
    /// de transition (research/87).
    cache: Option<std::path::PathBuf>,
    /// Variante de carte actuellement peinte (`UI+0xa10`).
    map_shown: u8,
    intro: Option<intro::Dialogue>,
    dialogue_open: bool,
    projection: Option<village::Projection>,
    preview: Option<intro::hud::Habitat>,
    background: Texture2D,
    background_header: BspriteHeader,
    font_atlas: Texture2D,
    font_header: BspriteHeader,
    mapping: Option<Vec<Option<u32>>>,
    advances: Vec<f32>,
    /// Nom du village (`_villagename`). `FUN_004cc870` l'écrit depuis la
    /// saisie, `FUN_00530f40` l'enregistre dans la sauvegarde, `FUN_0049b4d0`
    /// l'affiche (repli sur `MessageHUD_Name`). research/243.
    village_name: RefCell<VillageName>,
    profile_path: Option<std::path::PathBuf>,
    /// Horloge (ms) du décompte `00621598` avant l'ouverture de P14.
    land_clock: u64,
    /// Panneau `0x33` : saisie du nom du village.
    naming: RefCell<Naming>,
    /// Police monospace système du panneau de debug (hors dépôt, hors jeu).
    /// Vide : le panneau retombe sur la police des dialogues.
    debug_font: Option<macroquad::text::Font>,
}

/// Panneau `0x33` (`blobs/19_051.bin`, fiche de 10 lignes).
///
/// `FUN_004cc6d0` l'ouvre dès qu'aucun nom n'est enregistré (`FUN_00642ca4()`
/// renvoie une chaîne vide), `FUN_004cac78` passe la main au clavier logiciel
/// Android (`VirtualKeyboard::ShowKeyboard`), `FUN_004cc870` valide et
/// `FUN_004cc7f0` ferme. research/243.
struct Naming {
    open: bool,
    done: bool,
    /// Texte du clavier, initialisé au libellé et modifiable jusqu’au vide.
    text: String,
    title: String,
    default_name: String,
    ok_label: String,
    /// `(x, y, w, h)` dans l'espace 960 × 640 : fiche 9 = titre, fiche 8 =
    /// champ du nom, fiche 7 = bouton de validation.
    zones: Option<[(f32, f32, f32, f32); 3]>,
    /// Cadre du panneau (fiches 1 à 6, type 1) : sprite `row[5]`, image
    /// `row[6]`, posé en `(row[2], row[3])`.
    frame: Vec<(intro::Sprite, usize, [f32; 2])>,
    /// Décalage horizontal de la racine (fiche 2), règle `x·w/960 − x`.
    shift_x: i16,
}

impl Naming {
    fn shift(&self, width: u32) -> f32 {
        (i64::from(self.shift_x) * i64::from(width) / 960) as f32 - f32::from(self.shift_x)
    }

    fn hit(&self, row: usize, point: Vec2) -> bool {
        self.frame
            .get(row - 1)
            .and_then(|(sprite, index, at)| sprite.bounds(*index, Vec2::from(*at)))
            .is_some_and(|rect| rect.contains(point))
    }
}

/// Lignes du panneau `0x33` lues dans `blobs/19_051.bin` : dix fiches de mots
/// i16, `[0]` type, `[2]/[3]` x/y, `[5]` sprite (ou largeur), `[6]` image.
fn naming_rows(raw: &[u8]) -> Option<Vec<Vec<i16>>> {
    let mut rows: Vec<Vec<i16>> = Vec::new();
    let mut bytes = raw;
    while !bytes.is_empty() {
        let n = usize::try_from(i16::from_le_bytes(bytes.get(8..10)?.try_into().ok()?)).ok()?;
        let (row, rest) = bytes.split_at_checked(2 * (5 + n))?;
        let words: Vec<i16> = row
            .chunks_exact(2)
            .map(|p| i16::from_le_bytes([p[0], p[1]]))
            .collect();
        if !matches!((words[0], n), (1, 25) | (7, 11)) {
            return None;
        }
        rows.push(words);
        bytes = rest;
    }
    if rows.len() != 10 || rows[7..10].iter().any(|r| r[0] != 7) {
        return None;
    }
    Some(rows)
}

/// Rectangles des trois zones de texte (fiches 9, 8, 7). Pour une fiche de
/// type 7, `[5]` et `[6]` sont bien la largeur et la hauteur.
fn naming_zones(rows: &[Vec<i16>]) -> Option<[(f32, f32, f32, f32); 3]> {
    let zone = |i: usize| -> Option<(f32, f32, f32, f32)> {
        let row = rows.get(i)?;
        Some((
            f32::from(row[2]),
            f32::from(row[3]),
            f32::from(row[5]),
            f32::from(row[6]),
        ))
    };
    Some([zone(9)?, zone(8)?, zone(7)?])
}

/// Cadre du panneau : fiches 1 à 6 (type 1), `[5]` = sprite, `[6]` = image.
fn naming_frame(cache: &Path, rows: &[Vec<i16>]) -> Option<Vec<(intro::Sprite, usize, [f32; 2])>> {
    rows.iter()
        .skip(1)
        .take(6)
        .map(|row| {
            (row[0] == 1 && row[7] == -1).then_some(())?;
            let frame = usize::try_from(row[6]).ok()?;
            let sprite = intro::Sprite::load(cache, row[5], &[frame])?;
            Some((sprite, frame, [f32::from(row[2]), f32::from(row[3])]))
        })
        .collect()
}

/// Drapeaux de la branche de première ouverture posés par `FUN_0048c6b4` :
/// `UI+0xa33 = 1`, `UI+0xa34 = 0`, `UI+0xa36 = 1` (research 78).
/// `UndefinedFunction_0082108c` consomme `+0xa36`, puis `FUN_00505dc8` teste
/// `+0xa33` et `FUN_00504e98` consomme `+0xa34` avant de mettre P55 en file.
/// Le trajet automatique du lancement jusqu'à `FUN_0048c6b4` reste U028.
struct FirstOpen {
    a33: bool,
    a34: bool,
    a36: bool,
}

impl FirstOpen {
    fn from_48c6b4() -> Self {
        Self {
            a33: true,
            a34: false,
            a36: true,
        }
    }

    fn take_dialogue(&mut self) -> bool {
        if !self.a36 {
            return false;
        }
        self.a36 = false;
        if !self.a33 || self.a34 {
            return false;
        }
        self.a34 = true;
        true
    }
}

#[derive(Clone)]
pub(super) struct LoadedLang {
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
        let (advances, _) = font_metrics(&font_header);
        // Branche de première ouverture : 0048c6b4 pose UI+a33/a34/a36,
        // 0082108c consomme +a36 puis 00505dc8/00504e98 ouvrent P55
        // (Dialog_NewStoryDialog_1_1, research/78). La langue suit
        // FUN_004b71c0; l'env ne sert qu'à comparer explicitement une langue.
        let index = match std::env::var("REBORN_P55_LANG") {
            Ok(value) => value.parse::<u8>().ok()?,
            Err(_) => language_index()?,
        };
        let lang = LoadedLang::load(&cache.join(format!("lang/22.pak_{index:03}.bin")))?;
        // Variables de lancement pour la langue
        // (`REBORN_P55_LANG`, plus haut) et la sauvegarde on/off. Le facteur de test
        // --xp est lu dans village_levels. Sans
        // sauvegarde (défaut), chaque lancement est une première ouverture :
        // rien n'est lu ni écrit.
        let save_on = std::env::var("REBORN_SAVE_ON")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        eprintln!(
            "Lancement : profil neuf, langue {}, sauvegarde {}.",
            index,
            if save_on { "on" } else { "off" }
        );
        let (profile_path, village_name) = if save_on {
            match profile::path()
                .and_then(|path| profile::load(&path).map(|name| (Some(path), name)))
            {
                Ok(profile) => profile,
                Err(err) => {
                    eprintln!("IceAgePlayerVO indisponible, nom en mémoire uniquement ({err}).");
                    (None, VillageName::default())
                }
            }
        } else {
            (None, VillageName::default())
        };
        let dialogue = intro::Dialogue::load(
            cache,
            &lang,
            &font_header,
            mapping.as_deref()?,
            &advances,
            false,
        )?;
        let mut first_open = FirstOpen::from_48c6b4();
        let dialogue_open = first_open.take_dialogue();
        eprintln!(
            "Lancement : logo puis branche de première ouverture 0048c6b4 (P55), attente 1000 ms, zoom 1000 ms avec callback 004975f8, consigne P0 cas 0 ; trajet automatique du boot vers 0048c6b4 : U028."
        );
        if !dialogue_open {
            eprintln!("P55 non demandé : drapeaux de première ouverture incomplets (U028).");
        }
        // P55 → 00504e98 : attente 1000, zoom 1000 vers (-56,147,×2,2) avec
        // callback 004975f8 (P0 cas 0), attente 1500.
        // La première famille et l'habitat candidat viennent des tables du
        // profil neuf (`21_002`), plus d'un mode de diagnostic.
        // Parcelles déjà achetées dans la carte locale (`IceAgeMap`, objets
        // `land_lock` à 1) : `004c743c` les rouvre au chargement.
        let saved_plots = profile_path
            .as_deref()
            .map(|path| profile::load_plots_for_world(path, reborn_core::collections::World::Ice))
            .unwrap_or_default();
        let projection = Some(village::Projection::load(cache, true, &saved_plots)?);
        let preview = Some(intro::hud::Habitat::load(
            cache,
            index,
            &lang,
            &font_header,
            mapping.as_deref()?,
            &advances,
            projection.as_ref().and_then(village::Projection::family),
        )?);
        let rows = std::fs::read(cache.join("blobs/19_051.bin"))
            .ok()
            .as_deref()
            .and_then(naming_rows);
        Some(Self {
            cache: Some(cache.to_path_buf()),
            map_shown: 1,
            projection,
            preview,
            intro: Some(dialogue),
            dialogue_open,
            background,
            background_header,
            font_atlas,
            font_header,
            mapping,
            advances,
            village_name: RefCell::new(village_name),
            profile_path,
            land_clock: 0,
            // Outil de développement seulement : sans `REBORN_DEBUG_MENU`,
            // aucune police système n'est chargée.
            debug_font: if crate::debug_menu::enabled() {
                debug_font()
            } else {
                None
            },
            naming: RefCell::new(Naming {
                open: false,
                done: false,
                text: String::new(),
                title: lang.get("MessageVillageNaming")?.to_owned(),
                default_name: lang.get("MessageHUD_Name")?.to_owned(),
                ok_label: lang.get("MainContinue")?.to_owned(),
                zones: rows.as_deref().and_then(naming_zones),
                frame: rows
                    .as_deref()
                    .and_then(|rows| naming_frame(cache, rows))
                    .unwrap_or_default(),
                shift_x: rows
                    .as_ref()
                    .and_then(|rows| rows.get(2))
                    .map_or(0, |root| root[2]),
            }),
        })
    }

    /// Une image : saisie du nom du village, puis la scène, puis le panneau.
    pub fn draw(&mut self) {
        self.finish_land_reveal();
        self.reload_map_if_needed();
        self.naming_input(self.preview.as_ref().is_some_and(|hud| hud.tutorial_over()));
        let size = [screen_width() as u32, screen_height() as u32];
        if let Some(hud) = self.preview.as_mut().filter(|h| h.menu_open()) {
            if is_key_pressed(KeyCode::Backspace) {
                hud.menu_back();
            }
            if is_mouse_button_down(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Left)
            {
                let (p, w) = village_point(size, mouse_position().into());
                hud.menu_drag(p, w, is_mouse_button_pressed(MouseButton::Left));
            }
            self.draw_scene();
            return;
        }
        let mut gesture = None;
        if let Some(hud) = self.preview.as_mut().filter(|h| h.land_panel_open()) {
            let start = is_mouse_button_pressed(MouseButton::Left);
            if start || is_mouse_button_down(MouseButton::Left) {
                let (p, w) = village_point(size, mouse_position().into());
                if !crate::debug_menu::retains(p) {
                    hud.land_panel_drag(p, w, start);
                }
            }
        } else if !self.dialogue_open && !self.naming.borrow().open {
            if let (Some(hud), Some(scene)) = (&self.preview, &mut self.projection) {
                let placing = hud.can_place() || scene.moving();
                let menu_under =
                    crate::debug_menu::retains(village_point(size, mouse_position().into()).0);
                if (placing || hud.can_edit())
                    && scene.selected_habitat().is_none()
                    && !menu_under
                    && !scene.zoom_input(size)
                    && (is_mouse_button_down(MouseButton::Left)
                        || is_mouse_button_pressed(MouseButton::Left))
                {
                    gesture = Some(placing);
                }
            }
        }
        self.draw_scene();
        if !self.dialogue_open && self.projection.is_some() {
            if let Some(hud) = &self.preview {
                hud.draw_land_dialog(self, size);
            }
        }
        self.naming_draw();
        if let (Some(placing), Some(hud), Some(scene)) =
            (gesture, &self.preview, &mut self.projection)
        {
            if !placing || hud.placement_button().is_none() {
                let (p, w) = village_point(size, mouse_position().into());
                scene.gesture(
                    p,
                    w,
                    (get_time() * 1000.) as u64,
                    is_mouse_button_pressed(MouseButton::Left),
                    false,
                    placing,
                );
            }
        }
    }

    /// Panneau de debug (outil de développement, voir
    /// `docs/progress/relais-menu-debug.md`). Rend vrai quand le clic reste au
    /// panneau : l'appelant ne le transmet pas au jeu.
    pub fn debug_menu(&mut self, point: Vec2) -> bool {
        let Some(view) = self.preview.as_ref().map(|hud| hud.debug_view()) else {
            return false;
        };
        let size = [
            screen_width().max(1.0) as u32,
            screen_height().max(1.0) as u32,
        ];
        // Le panneau vit dans l'espace de référence du HUD (960 × 640), comme
        // les panneaux du jeu : même police, même échelle.
        let (p, w) = village_point(size, point);
        let unit = vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT);
        let Some((line_height, space)) = intro::hud::metrics(&self.font_header) else {
            return false;
        };
        let font = Font::new(
            Atlas {
                id: 2,
                header: &self.font_header,
            },
            self.mapping.as_deref(),
            &self.advances,
            space,
            line_height,
        );
        let bounds = vec2(w as f32, REFERENCE_HEIGHT);
        let mono = self.debug_font.as_ref();
        let sizes = debug_sizes(unit);
        let Some(metrics) = debug_metrics(&self.font_header, mono, unit) else {
            return false;
        };
        // Largeur d'un texte du corps : dans la police monospace système (en
        // pixels, ramenée dans l'espace de référence) ou dans celle du jeu.
        let body = sizes[2] as u16;
        let measure = |text: &str| match mono {
            Some(font) => measure_text(text, Some(font), body, 1.0).width / unit.x,
            None => font.line_width(text) * crate::debug_menu::BODY,
        };
        let Some(layout) = crate::debug_menu::layout(&view, bounds, p, metrics, &measure) else {
            return false;
        };
        self.debug_paint(&layout, unit, &font, mono);
        // Une valeur validée au clavier (`Entrée`) passe par le même chemin
        // qu'un bouton.
        if let Some(command) = crate::debug_menu::take_command() {
            self.debug_run(command);
        }
        // Un bouton maintenu se répète ; relâché, l'état `appuyé` retombe.
        if !is_mouse_button_down(MouseButton::Left) {
            crate::debug_menu::released();
        }
        // Le panneau garde les clics qu'il couvre ; seul un appui applique un
        // bouton, le simple survol ne change rien.
        if !crate::debug_menu::retains(p) {
            return false;
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            if let crate::debug_menu::Click::Command(command) = crate::debug_menu::press(p) {
                self.debug_run(command);
            }
        } else if is_mouse_button_down(MouseButton::Left) {
            if let crate::debug_menu::Click::Command(command) = crate::debug_menu::held(p) {
                self.debug_run(command);
            }
        }
        true
    }

    /// Fait jouer une commande du panneau de debug au HUD.
    fn debug_run(&mut self, command: crate::debug_menu::Command) {
        let now = (get_time() * 1000.) as u64;
        let elapsed = self
            .projection
            .as_ref()
            .and_then(|scene| scene.passage.sample(now))
            .and_then(|(_, _, elapsed)| elapsed)
            .unwrap_or(now);
        if let Some(hud) = &mut self.preview {
            hud.debug_command(command, elapsed, self.projection.as_mut());
        }
        // « Sauter le tuto » referme aussi la file P55 du premier dialogue :
        // le joueur n'a pas de réplique à lire pour entrer dans le jeu
        // (même sortie que le dernier relâchement de `release_at`).
        if command == crate::debug_menu::Command::SkipTutorial && self.dialogue_open {
            if let Some(dialogue) = &mut self.intro {
                while dialogue.advance() && !dialogue.closed() {}
            }
            self.dialogue_open = false;
            if let Some(scene) = &mut self.projection {
                scene.passage.begin((get_time() * 1000.) as u64);
            }
        }
        // Le panneau du nom (`19_051`), posé dès la fin du tutoriel, est
        // validé avec le nom par défaut : le joueur arrive directement en jeu.
        if command == crate::debug_menu::Command::SkipTutorial && !self.naming.borrow().done {
            self.naming_confirm();
        }
    }

    /// Peint le panneau de debug : cadre sombre à coins arrondis, barre de
    /// titre, onglets segmentés, bande d'état à pastilles, sections, lignes,
    /// champs en pilule, boutons icône, pied encadré et aide. Tout est
    /// dessiné (aucun asset du jeu) ; les textes viennent de
    /// `debug_menu::texts`, dans la police monospace système si elle existe.
    fn debug_paint(
        &self,
        layout: &crate::debug_menu::Layout,
        unit: Vec2,
        font: &Font<'_>,
        mono: Option<&macroquad::text::Font>,
    ) {
        use crate::debug_menu::{palette as pal, DotKind, TextAlign, Tint, Tone};
        // Opacité du fondu (80 ms) et lissage du survol.
        let alpha = layout.alpha.clamp(0., 1.);
        let mix = layout.hover_mix.clamp(0., 1.);
        // Couleur de la palette, atténuée par le fondu et par un facteur.
        let k = |rgb: [u8; 4], f: f32| -> Color {
            rgba(
                rgb[0],
                rgb[1],
                rgb[2],
                (f32::from(rgb[3]) * f * alpha).clamp(0., 255.) as u8,
            )
        };
        let (x, y, w, h) = (
            layout.rect.x * unit.x,
            layout.rect.y * unit.y,
            layout.rect.w * unit.x,
            layout.rect.h * unit.y,
        );
        let px = |v: f32| v * unit.x;
        let py = |v: f32| v * unit.y;
        let hair = py(1.);
        let r10 = px(crate::debug_menu::RADIUS);
        let r8 = px(crate::debug_menu::RADIUS_S);

        // -- Ombre douce en deux passes, puis le fond à 92 % d'opacité et le
        // contour intérieur d'un pixel à ~6 % de blanc.
        rounded_fill(
            x - px(1.),
            y + py(10.),
            w + px(2.),
            h,
            r10 + px(2.),
            rgba(0, 0, 0, (26. * alpha) as u8),
        );
        rounded_fill(x, y + py(4.), w, h, r10, rgba(0, 0, 0, (46. * alpha) as u8));
        rounded_fill(x, y, w, h, r10, k(pal::BG, 1.));
        rounded_outline(
            x + px(0.5),
            y + px(0.5),
            w - px(1.),
            h - px(1.),
            r10,
            px(1.),
            k(pal::INNER, 1.),
        );

        // -- Bandeau de titre : liseré d'accent, filet de séparation, deux
        // boutons icône ronds (`?` et `x`).
        rounded_fill(
            x + px(crate::debug_menu::MARK_PAD),
            y + py((crate::debug_menu::TITLE_H - 16.) * 0.5),
            px(crate::debug_menu::MARK_W),
            py(16.),
            px(1.5),
            k(pal::ACCENT, 1.),
        );
        draw_rectangle(
            x + px(crate::debug_menu::PAD),
            y + py(crate::debug_menu::TITLE_H) - hair,
            w - 2. * px(crate::debug_menu::PAD),
            hair,
            k(pal::LINE, 1.),
        );
        for (rect, hovered) in [
            (layout.help_button, layout.help_hovered),
            (layout.close, layout.close_hovered),
        ] {
            // Fond transparent au repos, éclairci au survol (lissage 90 ms).
            if hovered {
                let cx = (rect.x + rect.w * 0.5) * unit.x;
                let cy = (rect.y + rect.h * 0.5) * unit.y;
                draw_circle(cx, cy, rect.h * 0.5 * unit.y, k(pal::SURFACE_HI, mix));
            }
        }

        // -- Badges des réglages actifs : pastilles d'accent très sombre.
        for badge in &layout.badges {
            let (bx, by, bw, bh) = (
                badge.rect.x * unit.x,
                badge.rect.y * unit.y,
                badge.rect.w * unit.x,
                badge.rect.h * unit.y,
            );
            rounded_fill(bx, by, bw, bh, bh * 0.5, k(pal::ACCENT, 0.18));
        }

        // -- Barre d'onglets segmentée : fond de surface, onglet affiché en
        // pilule d'accent soulignée, survol éclairci, pastille si l'onglet
        // porte un réglage.
        let (sbx, sby, sbw, sbh) = (
            layout.tab_bar.x * unit.x,
            layout.tab_bar.y * unit.y,
            layout.tab_bar.w * unit.x,
            layout.tab_bar.h * unit.y,
        );
        rounded_fill(sbx, sby, sbw, sbh, r8, k(pal::SURFACE, 1.));
        for tab in &layout.tabs {
            let (bx, by, bw, bh) = (
                tab.rect.x * unit.x,
                tab.rect.y * unit.y,
                tab.rect.w * unit.x,
                tab.rect.h * unit.y,
            );
            if tab.active {
                rounded_fill(bx, by, bw, bh, r8 - px(2.), k(pal::ACCENT, 0.20));
                draw_rectangle(
                    bx + px(6.),
                    by + bh - py(2.),
                    bw - px(12.),
                    py(2.),
                    k(pal::ACCENT, 1.),
                );
            } else if tab.hovered {
                rounded_fill(bx, by, bw, bh, r8 - px(2.), k(pal::SURFACE_HI, mix));
            }
            if tab.badge {
                draw_circle(bx + bw - px(6.), by + py(6.), px(2.5), k(pal::ACCENT, 1.));
            }
        }

        // -- Bande d'état : surface arrondie, pastilles de couleur, champ de
        // filtre en pilule.
        let (stx, sty, stw, sth) = (
            layout.status_rect.x * unit.x,
            layout.status_rect.y * unit.y,
            layout.status_rect.w * unit.x,
            layout.status_rect.h * unit.y,
        );
        rounded_fill(stx, sty, stw, sth, r8, k(pal::SURFACE, 1.));
        for dot in &layout.dots {
            let color = match dot.kind {
                DotKind::Frozen => pal::ACCENT,
                DotKind::Speed => pal::CHANGED,
                DotKind::Advance => pal::OK,
            };
            draw_circle(
                dot.center[0] * unit.x,
                dot.center[1] * unit.y,
                dot.radius * unit.y,
                k(color, 1.),
            );
        }
        if let Some(search) = &layout.search {
            let (fx, fy, fw, fh) = (
                search.rect.x * unit.x,
                search.rect.y * unit.y,
                search.rect.w * unit.x,
                search.rect.h * unit.y,
            );
            rounded_fill(fx, fy, fw, fh, fh * 0.5, k(pal::FIELD, 1.));
            let border = if search.active {
                k(pal::ACCENT, 1.)
            } else {
                k(pal::FIELD_BORDER, 1.)
            };
            rounded_outline(fx, fy, fw, fh, fh * 0.5, hair, border);
        }

        // -- Sections : filet d'un pixel au-dessus du titre.
        for section in &layout.sections {
            let (cx, cy, cw) = (
                section.rect.x * unit.x,
                section.rect.y * unit.y,
                section.rect.w * unit.x,
            );
            draw_rectangle(cx, cy, cw, hair, k(pal::LINE, 0.7));
        }

        // -- Lignes : séparateur, survol et sélection, champ en pilule,
        // boutons icône ronds ou pilules.
        for row in &layout.rows {
            let (rx, ry, rw, rh) = (
                row.rect.x * unit.x,
                row.rect.y * unit.y,
                row.rect.w * unit.x,
                row.rect.h * unit.y,
            );
            if row.selected {
                rounded_fill(rx, ry + py(1.), rw, rh - py(2.), r8, k(pal::SURFACE_HI, 1.));
                rounded_fill(
                    rx + px(1.),
                    ry + py(6.),
                    px(crate::debug_menu::MARK_W),
                    rh - py(12.),
                    px(1.5),
                    k(pal::ACCENT, 1.),
                );
            } else if row.hovered {
                rounded_fill(rx, ry + py(1.), rw, rh - py(2.), r8, k(pal::SURFACE, 1.));
            } else {
                draw_rectangle(
                    rx + px(4.),
                    ry + rh - hair,
                    rw - px(8.),
                    hair,
                    k(pal::LINE, 0.7),
                );
            }
            if let Some(field) = &row.field {
                let (fx, fy, fw, fh) = (
                    field.rect.x * unit.x,
                    field.rect.y * unit.y,
                    field.rect.w * unit.x,
                    field.rect.h * unit.y,
                );
                rounded_fill(fx, fy, fw, fh, fh * 0.5, k(pal::FIELD, 1.));
                let border = if field.focused {
                    k(pal::ACCENT, 1.)
                } else if field.changed {
                    k(pal::CHANGED, 0.6)
                } else {
                    k(pal::FIELD_BORDER, 1.)
                };
                rounded_outline(fx, fy, fw, fh, fh * 0.5, hair, border);
                if field.focused {
                    // Liseré de focus de deux pixels, et curseur qui clignote.
                    rounded_outline(
                        fx - px(1.5),
                        fy - px(1.5),
                        fw + px(3.),
                        fh + px(3.),
                        fh * 0.5 + px(1.5),
                        px(2.),
                        k(pal::ACCENT, 0.28),
                    );
                    if (get_time() * 1000.) as u64 % 1_000 < 500 {
                        draw_rectangle(
                            field.text_at[0] * unit.x + px(2.),
                            fy + py(5.),
                            px(1.5),
                            fh - py(10.),
                            k(pal::ACCENT, 1.),
                        );
                    }
                }
            }
            for button in &row.buttons {
                let (bx, by, bw, bh) = (
                    button.rect.x * unit.x,
                    button.rect.y * unit.y,
                    button.rect.w * unit.x,
                    button.rect.h * unit.y,
                );
                // Fond et contour selon l'état ; le survol s'installe en 90 ms.
                let (fill, line) = match (button.tone, button.icon) {
                    (Tone::Disabled, _) => (k(pal::SURFACE, 0.5), None),
                    (Tone::Hover, true) => (k(pal::SURFACE_HI, mix), None),
                    (Tone::Hover, false) => (
                        lerp_color(k(pal::SURFACE, 1.), k(pal::SURFACE_HI, 1.), mix),
                        None,
                    ),
                    (Tone::Pressed, _) => (k(pal::ACCENT, 0.30), Some(k(pal::ACCENT, 1.))),
                    (Tone::Active, _) => (k(pal::ACCENT, 0.20), Some(k(pal::ACCENT, 1.))),
                    // Au repos, un bouton n'a pas de fond : la surface
                    // n'apparaît qu'au survol, à l'appui ou quand l'option
                    // est retenue (accent).
                    (Tone::Normal, _) => (k(pal::SURFACE_HI, 0.), None),
                };
                if button.icon {
                    let radius = bh * 0.5;
                    draw_circle(bx + bw * 0.5, by + bh * 0.5, radius, fill);
                    if let Some(line) = line {
                        rounded_outline(bx, by, bw, bh, radius, hair, line);
                    }
                } else {
                    rounded_fill(bx, by, bw, bh, r8 - px(2.), fill);
                    if let Some(line) = line {
                        rounded_outline(bx, by, bw, bh, r8 - px(2.), hair, line);
                    }
                }
            }
        }

        // -- Pied : encadré de surface, puce, puis capsules de touches.
        let (ox, oy, ow, oh) = (
            layout.footer.rect.x * unit.x,
            layout.footer.rect.y * unit.y,
            layout.footer.rect.w * unit.x,
            layout.footer.rect.h * unit.y,
        );
        rounded_fill(ox, oy, ow, oh, r8, k(pal::SURFACE, 1.));
        draw_circle(
            layout.footer.icon[0] * unit.x,
            layout.footer.icon[1] * unit.y,
            px(2.5),
            k(pal::ACCENT, 0.9),
        );
        for cap in &layout.footer.keys {
            if !cap.key {
                continue;
            }
            let (cx, cy, cw, ch) = (
                cap.rect.x * unit.x,
                cap.rect.y * unit.y,
                cap.rect.w * unit.x,
                cap.rect.h * unit.y,
            );
            rounded_fill(cx, cy, cw, ch, px(4.), k(pal::SURFACE_HI, 1.));
            rounded_outline(cx, cy, cw, ch, px(4.), hair, k(pal::LINE, 1.));
        }

        // -- Aide-mémoire : une fenêtre par-dessus le reste.
        let paint_help = |help: &crate::debug_menu::HelpPanel| {
            let (hx, hy, hw, hh) = (
                help.rect.x * unit.x,
                help.rect.y * unit.y,
                help.rect.w * unit.x,
                help.rect.h * unit.y,
            );
            rounded_fill(
                hx,
                hy + py(10.),
                hw,
                hh,
                r10,
                rgba(0, 0, 0, (60. * alpha) as u8),
            );
            rounded_fill(hx, hy, hw, hh, r10, k(pal::BG_SOLID, 1.));
            rounded_outline(
                hx + px(0.5),
                hy + px(0.5),
                hw - px(1.),
                hh - px(1.),
                r10,
                px(1.),
                k(pal::INNER, 1.),
            );
            draw_rectangle(
                hx + px(crate::debug_menu::PAD),
                hy + py(crate::debug_menu::TITLE_H) - hair,
                hw - 2. * px(crate::debug_menu::PAD),
                hair,
                k(pal::LINE, 1.),
            );
            rounded_fill(
                hx + px(crate::debug_menu::MARK_PAD),
                hy + py((crate::debug_menu::TITLE_H - 16.) * 0.5),
                px(crate::debug_menu::MARK_W),
                py(16.),
                px(1.5),
                k(pal::ACCENT, 1.),
            );
            let cx = (help.close.x + help.close.w * 0.5) * unit.x;
            let cy = (help.close.y + help.close.h * 0.5) * unit.y;
            draw_circle(cx, cy, help.close.h * 0.5 * unit.y, k(pal::SURFACE, 1.));
        };

        // -- Textes du panneau, puis (si elle est ouverte) la fenêtre d'aide
        // et ses textes par-dessus : deux couches, `layer` 0 puis 1.
        let runs = crate::debug_menu::texts(layout);
        let sizes = debug_sizes(unit);
        let tint_of = |tint: Tint| -> [u8; 4] {
            match tint {
                Tint::Main => pal::TEXT,
                Tint::Dim => pal::TEXT_DIM,
                Tint::Accent => pal::ACCENT,
                Tint::Changed => pal::CHANGED,
                Tint::Muted => pal::MUTED,
                Tint::Ok => pal::OK,
                Tint::Error => pal::ERROR,
            }
        };
        let size = [
            screen_width().max(1.0) as u32,
            screen_height().max(1.0) as u32,
        ];
        let viewport = Viewport::new(
            [
                (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32,
                640,
            ],
            size,
        );
        for layer in [0u8, 1] {
            // La police monospace système est dessinée par macroquad, pixel
            // par pixel ; sans elle, on retombe sur la police du jeu (atlas
            // `1_000`), comme les autres panneaux.
            if let Some(mono) = mono {
                for run in runs.iter().filter(|run| run.layer == layer) {
                    let size = level_size(run.level, sizes) as u16;
                    let width = measure_text(&run.text, Some(mono), size, 1.0).width;
                    let dx = match run.align {
                        TextAlign::Left => 0.,
                        TextAlign::Center => -width * 0.5,
                        TextAlign::Right => -width,
                    };
                    draw_text_ex(
                        &run.text,
                        run.at[0] * unit.x + dx,
                        run.at[1] * unit.y,
                        TextParams {
                            font: Some(mono),
                            font_size: size,
                            font_scale: 1.,
                            color: k(tint_of(run.tint), 1.),
                            ..Default::default()
                        },
                    );
                }
            } else if let Some(viewport) = viewport {
                let body = crate::debug_menu::BODY;
                for tint in [
                    Tint::Main,
                    Tint::Dim,
                    Tint::Accent,
                    Tint::Changed,
                    Tint::Muted,
                    Tint::Ok,
                    Tint::Error,
                ] {
                    let group: Vec<&crate::debug_menu::TextRun> = runs
                        .iter()
                        .filter(|run| run.layer == layer && run.tint == tint)
                        .collect();
                    if group.is_empty() {
                        continue;
                    }
                    let items: Vec<Item<'_>> = group
                        .iter()
                        .map(|run| {
                            let scale = body * level_size(run.level, sizes) / sizes[2];
                            let align = match run.align {
                                TextAlign::Left => Align::Left,
                                TextAlign::Center => Align::Center,
                                TextAlign::Right => Align::Right,
                            };
                            let mut item =
                                Item::new(Content::Text(font, run.text.as_str(), align), run.at);
                            item.layer = 1;
                            item.scale = [scale, scale];
                            item
                        })
                        .collect();
                    let draws = compose(viewport, &items);
                    let rgb = tint_of(tint);
                    let tint_rgb = [
                        f32::from(rgb[0]) / 255. * alpha,
                        f32::from(rgb[1]) / 255. * alpha,
                        f32::from(rgb[2]) / 255. * alpha,
                    ];
                    self.paint(&draws, tint_rgb, &self.font_atlas);
                }
            }
            // La fenêtre d'aide se pose entre les deux couches de textes.
            if layer == 0 {
                if let Some(help) = &layout.help {
                    paint_help(help);
                }
            }
        }
    }

    /// Saisie du nom (`0x33`). Le clavier de la machine remplace le clavier
    /// logiciel Android (`FUN_004cac78` → `ShowKeyboard`).
    fn naming_input(&self, tutorial_over: bool) {
        if self.dialogue_open || self.naming.borrow().done {
            return;
        }
        if !self.naming.borrow().open {
            // `FUN_004cc6d0` : aucun nom enregistré et chaîne du tutoriel
            // vidée (nurserie, récompense, répliques des pièces et des glands).
            let ready = self.naming.borrow().zones.is_some()
                && !self.naming.borrow().frame.is_empty()
                && self.village_name.borrow().stored().is_none()
                && tutorial_over;
            if !ready {
                return;
            }
            let mut naming = self.naming.borrow_mut();
            naming.open = true;
            // 005eb814 : curseur en fin de texte. Écarter les touches du tutoriel.
            clear_input_queue();
            naming.text = naming.default_name.clone();
            eprintln!("Panneau 0x33 (19_051) : saisie du nom du village.");
        }
        let mut naming = self.naming.borrow_mut();
        if is_key_pressed(KeyCode::Backspace) {
            naming.text.pop();
        }
        while let Some(c) = get_char_pressed() {
            VillageName::append(&mut naming.text, c);
        }
        drop(naming);
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            self.naming_confirm();
        }
    }

    /// `FUN_004cc870` : une saisie égale au libellé par défaut (`MessageHUD_Name`)
    /// ou vide laisse `_villagename` vide ; sinon elle est enregistrée.
    fn naming_confirm(&self) {
        let mut naming = self.naming.borrow_mut();
        let mut village = self.village_name.borrow_mut();
        village.validate(&naming.text, &naming.default_name);
        if let Some(path) = &self.profile_path {
            if let Err(err) = profile::store(path, &village) {
                eprintln!(
                    "Nom du village en mémoire uniquement ({}): {err}",
                    path.display()
                );
            }
        }
        naming.open = false;
        naming.done = true;
    }

    /// Panneau 0x33, fiches 1 à 9.
    fn naming_draw(&self) {
        let naming = self.naming.borrow();
        if !naming.open {
            return;
        }
        let Some(zones) = naming.zones else {
            return;
        };
        let screen = [
            screen_width().max(1.0) as u32,
            screen_height().max(1.0) as u32,
        ];
        let w = (screen[0] as f32 * (REFERENCE_HEIGHT / screen[1] as f32)) as u32;
        let Some(viewport) = Viewport::new([w, 640], screen) else {
            return;
        };
        let unit = vec2(
            screen[0] as f32 / w as f32,
            screen[1] as f32 / REFERENCE_HEIGHT,
        );
        let Some((line_height, space)) = intro::hud::metrics(&self.font_header) else {
            return;
        };
        let font = Font::new(
            Atlas {
                id: 2,
                header: &self.font_header,
            },
            self.mapping.as_deref(),
            &self.advances,
            space,
            line_height,
        );
        // Cadre du panneau (fiches 1 à 6) avant ses textes.
        let dx = naming.shift(w);
        for (sprite, frame, at) in &naming.frame {
            sprite.draw(*frame, vec2(at[0] + dx, at[1]) * unit, unit);
        }
        // Même ligne de base que le HUD à l’échelle 1 (0078eb3c, 0079207c,
        // 00791230). Les trois repères viennent d’être vérifiés par metrics.
        let start = usize::from(self.font_header.frames[0].first_fmodule);
        let marks = &self.font_header.fmodules[start..];
        let top = i32::from(marks[0].y);
        let baseline = (-top - ((i32::from(marks[1].y) - top) >> 1)) as f32;
        let centre = |z: (f32, f32, f32, f32)| [z.0 + dx + z.2 / 2.0, z.1 + z.3 / 2.0 + baseline];
        let items = [
            loading_text(&font, &naming.title, centre(zones[0])),
            loading_text(&font, &naming.text, centre(zones[1])),
            loading_text(&font, &naming.ok_label, centre(zones[2])),
        ];
        self.render(&compose(viewport, &items), [1.; 3]);
    }

    fn draw_scene(&self) {
        let screen = [
            screen_width().max(1.0) as u32,
            screen_height().max(1.0) as u32,
        ];
        let now = (get_time() * 1000.) as u64;
        if let Some(hud) = &self.preview {
            if let Some(scene) = &self.projection {
                let mut playing = false;
                if let Some((_, _, Some(ms))) = scene.passage.sample(now) {
                    // Le panneau 0x33 est au sommet : l'XP de sortie de
                    // tutoriel (004aca24) attend la validation du nom.
                    hud.set_naming_open(self.naming.borrow().open);
                    hud.set_village_name(Some(
                        self.village_name
                            .borrow()
                            .displayed(&self.naming.borrow().default_name)
                            .to_owned(),
                    ));
                    hud.update(ms);
                    scene.sync_births(hud, now);
                    scene.update_camera(now, hud.step(), hud.framing_purchase());
                    if let Some((effect, age)) = hud.effect(ms) {
                        playing = true;
                        scene.begin_arrival(effect, now - age);
                    }
                    if hud.step() == reborn_core::tutorial::Stage::Animal
                        && is_mouse_button_pressed(MouseButton::Left)
                    {
                        let w = (screen[0] as f32 * (REFERENCE_HEIGHT / screen[1] as f32)) as u32;
                        let p = Vec2::from(mouse_position())
                            / vec2(
                                screen[0] as f32 / w as f32,
                                screen[1] as f32 / REFERENCE_HEIGHT,
                            );
                        hud.press_animal(p, scene.hit_animal(p, w, now) == Some(true));
                    }
                }
                if let Some((age, arrow)) = scene.draw(
                    screen,
                    now,
                    hud.step(),
                    playing,
                    hud.can_place(),
                    hud.habitat_panel_open(),
                    hud.land_selected(),
                ) {
                    if let Some(ms) = age {
                        scene.draw_drops(hud, screen, ms);
                        if hud.showing_candidate() || scene.moving() {
                            let width =
                                (screen[0] as f32 * (REFERENCE_HEIGHT / screen[1] as f32)) as i32;
                            if let Some(top) = scene.placement_top(width, now) {
                                hud.draw_placement(
                                    screen,
                                    top,
                                    scene.moving(),
                                    scene.moving_road(),
                                );
                            }
                        } else {
                            hud.draw(self, screen, ms, arrow);
                        }
                    }
                    return;
                }
            } else {
                hud.draw(self, screen, now, None);
                return;
            }
        }
        // Un seul widget P55 (`panels/19_055.bin`, cas 55 de `005e1844`, ouvert
        // par `006f4ae8` → `00497640`) : quand la réplique `QuestGiver` de Sid
        // l'occupe, la file du premier dialogue n'est plus peinte — sinon elle
        // recouvre la réplique et sa flèche. research/218.
        let reply = self
            .preview
            .as_ref()
            .is_some_and(|hud| hud.quest_reply_open());
        if intro_file_shown(self.dialogue_open, reply) {
            if let Some(dialogue) = &self.intro {
                dialogue.draw(self, screen, now);
            }
        }
    }

    /// Relâchement du bouton gauche. P55 valide sur tout l'écran (research 78),
    /// puis le tiroir P0 reçoit la cible sous le doigt (research 79).
    /// `004e590c` : l'animation `58_004` terminée, la parcelle s'ouvre
    /// (`0050f44c`) et la carte locale est écrite.
    fn finish_land_reveal(&mut self) {
        let now = (get_time() * 1000.) as u64;
        self.step_land_select(now);
        let profile_path = self.profile_path.clone();
        let Some(scene) = &mut self.projection else {
            return;
        };
        let Some(parcel) = scene.land_reveal_done(now) else {
            return;
        };
        scene.clear_land_reveal();
        if !scene.buy_land(parcel) {
            return;
        }
        if let Some(path) = &profile_path {
            if let Err(err) =
                profile::store_plot_for_world(path, reborn_core::collections::World::Ice, parcel)
            {
                eprintln!(
                    "Extension non enregistrée dans IceAgeMap ({}): {err}",
                    path.display()
                );
            }
        }
        eprintln!(
            "Extension ouverte : parcelle ({}, {}) (0050f44c).",
            parcel.0, parcel.1
        );
    }

    /// `005f7218` : décompte du délai `00621598` (300 ms) entre le tap sur une
    /// parcelle verrouillée et l'ouverture de P14. Le contour bleu de la
    /// parcelle est peint pendant tout le décompte (`land_selected`).
    fn step_land_select(&mut self, now: u64) {
        let Some(hud) = &mut self.preview else {
            return;
        };
        let elapsed = now.saturating_sub(self.land_clock) as i64;
        if elapsed <= 0 {
            return;
        }
        self.land_clock = now;
        hud.step_land_select(elapsed);
    }

    /// `0050b494` marque la clé de récit puis `004bb754` recharge la carte :
    /// la sélection `UI+0xa10` passe de 1 à 2, 3 ou 4 (research/87 et 97). Le
    /// décor change à la fin de la cinématique ; la scène est reconstruite
    /// avec la variante demandée, sans toucher au HUD.
    fn reload_map_if_needed(&mut self) {
        let Some(hud) = &self.preview else {
            return;
        };
        let want = hud.map_level();
        if want == self.map_shown {
            return;
        }
        let Some(cache) = self.cache.as_deref() else {
            return;
        };
        let saved = self
            .profile_path
            .as_deref()
            .map(|path| profile::load_plots_for_world(path, reborn_core::collections::World::Ice))
            .unwrap_or_default();
        match village::Projection::load_map(cache, true, &saved, want) {
            Some(mut scene) => {
                eprintln!(
                    "Carte {} : {}",
                    want,
                    village::Projection::map_file(want).unwrap_or("?")
                );
                // `004bb754` relance le passage sur la scène rechargée :
                // sans `begin`, `Passage::sample` rend `None` et l'écran
                // restait noir (aucune scène peinte).
                scene
                    .passage
                    .begin((macroquad::time::get_time() * 1000.) as u64);
                self.map_shown = want;
                self.projection = Some(scene);
            }
            None => {
                eprintln!(
                    "Carte {} indisponible : décor précédent conservé (U105)",
                    want
                );
                self.map_shown = want;
            }
        }
    }

    pub fn release_at(&mut self, size: [u32; 2], point: Vec2) -> bool {
        if self.naming.borrow().open {
            let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
            let unit = vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT);
            let mut naming = self.naming.borrow_mut();
            let p = point / unit - vec2(naming.shift(w), 0.);
            // 005e0850, cas 0x33 : fermeture (1), confirmation (6).
            if naming.hit(1, p) {
                naming.open = false;
                naming.done = true;
                return true;
            }
            if naming.hit(6, p) {
                drop(naming);
                self.naming_confirm();
                return true;
            }
            return false;
        }
        if self.preview.is_some() && self.projection.is_none() {
            return false;
        }
        if self.dialogue_open {
            let Some(dialogue) = &mut self.intro else {
                return false;
            };
            let advanced = dialogue.advance();
            if advanced && dialogue.closed() {
                // 006f4180 / 004bcc38 retirent P55 : les relâchements
                // suivants vont au HUD P0, plus au dialogue.
                if self.projection.is_none() && self.preview.is_none() {
                    eprintln!("Fin du diagnostic 004e7784. Suite du tutoriel ouverte (U030).");
                    return true;
                }
                self.dialogue_open = false;
                if let Some(scene) = &mut self.projection {
                    // 00504e98 : attente 1000, zoom 1000 (callback 004975f8),
                    // attente 1500. Le début de la scène est l'instant où la
                    // dernière réplique P55 est validée.
                    scene.passage.begin((get_time() * 1000.) as u64);
                } else {
                    eprintln!("P55 fermé. Scène du village non chargée (U027).");
                }
            }
            return advanced;
        }
        let profile_path = self.profile_path.clone();
        if let (Some(hud), Some(scene)) = (&mut self.preview, &mut self.projection) {
            let now = (get_time() * 1000.) as u64;
            let Some(hud_elapsed) = scene.passage.sample(now).and_then(|(_, _, hud)| hud) else {
                return false;
            };
            let (p, w) = village_point(size, point);
            hud.sync_animals(scene);
            // 00516210 : le panneau d'achat P14 est modal.
            if hud.land_panel_open() {
                match hud.land_panel_click(p, w) {
                    intro::hud::LandPanelClick::None => {}
                    intro::hud::LandPanelClick::Close => {
                        eprintln!("Panneau d'extension fermé (004bcc38).");
                    }
                    intro::hud::LandPanelClick::Acorns { parcel, price } => {
                        hud.begin_land_purchase(parcel, price, true);
                    }
                    intro::hud::LandPanelClick::Coins { parcel, price } => {
                        hud.begin_land_purchase(parcel, price, false);
                    }
                }
                return true;
            }
            // 00517a30 / 00517870 : la confirmation d'extension est modale.
            if hud.land_dialog_open() {
                match hud.land_click(p, w) {
                    intro::hud::LandClick::Accept {
                        parcel,
                        price,
                        acorns,
                    } => {
                        if scene.start_land_reveal(parcel, now) {
                            hud.land_paid(price, acorns);
                            eprintln!(
                                "Extension achetée : parcelle ({}, {}), {} {} (00517218, 0051744c).",
                                parcel.0,
                                parcel.1,
                                price,
                                if acorns { "glands" } else { "pièces" }
                            );
                        } else {
                            eprintln!(
                                "Extension refusée : parcelle ({}, {}) non adjacente ou hors limites.",
                                parcel.0, parcel.1
                            );
                        }
                    }
                    intro::hud::LandClick::Close => {
                        eprintln!("Extension annulée (00517a30).");
                    }
                    intro::hud::LandClick::None => {}
                }
                return true;
            }
            if hud.menu_open() {
                hud.release_at(size, point, hud_elapsed, None);
                hud.begin_purchase(scene, now);
                if let Some(name) = hud.apply_menu_language() {
                    self.naming.borrow_mut().default_name = name;
                }
                return true;
            }
            if scene.pinching() {
                return true;
            }
            // P55 est modal : tant qu'une réplique est lue, le relâchement la
            // valide et ne va pas plus loin (research 78). Sans ce garde, un
            // habitat sélectionné (`selected_habitat`) avalait le clic et le
            // second dialogue du niveau 2 restait bloqué sur sa dernière
            // réplique.
            if hud.dialogue_p55_open() {
                hud.release_at(size, point, hud_elapsed, scene.family());
                return true;
            }
            if let Some(habitat) = scene.selected_habitat() {
                // 005e0850 cas 6 et 7 : déplacement (004ddc94), rangement
                // (004de6e0) ou fermeture (0049e844) de la fiche de l'objet.
                match hud.selection_action(habitat, p, w) {
                    Some(intro::hud::ObjectAction::Buy) => {
                        if hud.buy_selected(hud_elapsed) {
                            if hud.can_edit() {
                                scene.join_selected_pair(now);
                            }
                            scene.select_action(false);
                        }
                    }
                    Some(intro::hud::ObjectAction::Move) => {
                        scene.select_action(true);
                    }
                    Some(intro::hud::ObjectAction::PutAway) => {
                        scene.put_away();
                    }
                    Some(intro::hud::ObjectAction::Close) => {
                        scene.select_action(false);
                    }
                    None => {}
                }
                return true;
            }
            let placing = hud.can_place() || scene.moving();
            let free = hud.can_edit();
            if let Some((button, inside)) = hud.take_placement_button().filter(|_| placing) {
                if !inside {
                    return true;
                }
                if button == 1 {
                    scene.rotate();
                    return true;
                }
                if scene.moving() {
                    hud.finish_placement(scene, button == 0, now);
                    return true;
                }
            } else if (placing || free)
                && scene.gesture(p, w, now, false, true, placing) == Some(true)
            {
                return true;
            }
            let before = hud.step();
            let advanced = hud.release_at(size, point, hud_elapsed, scene.family());
            if hud.inventory_order() {
                // 498d84 : la carte de l'inventaire passe l'objet en pose
                // (`00497fc8`) ; l'aperçu remplace la page du tiroir.
                hud.begin_purchase(scene, now);
                return true;
            }
            if !advanced && free && !placing {
                if let Some(index) = scene.egg_hit(p, w, now) {
                    hud.press_egg(index, hud_elapsed);
                    return true;
                }
                let picked = scene.pick(p, w, now, hud, hud_elapsed).is_some();
                if !picked {
                    if let Some(parcel) = scene.land_click(p, w, now) {
                        // `00621598` : le tap sélectionne la parcelle et arme
                        // le délai de 300 ms ; `005f7218` ouvre P14 ensuite.
                        if hud.begin_land_select(parcel, scene.land_count()).is_some() {
                            return true;
                        }
                    }
                }
                if scene.selected_habitat() == Some(true)
                    && scene
                        .selected_element()
                        .and_then(|model| hud.select_family(model))
                        .is_none()
                {
                    scene.select_action(false);
                    return false;
                }
                if scene.selected_habitat() == Some(false) && !hud.has_other_panel() {
                    scene.select_action(false);
                    return false;
                }
                return picked;
            }
            if advanced && before == reborn_core::tutorial::Stage::Placement {
                // 004dcfd0 → 0073d19c : le placement fixe l'origine du temps.
                p6_clock::note_placement_start(p6_clock::now_ms());
            }
            if advanced {
                eprintln!(
                    "Tutoriel Habitat {:?} (006faf54), UI+a27={}. Profil local sans sauvegarde (U030).",
                    hud.step(),
                    u8::from(hud.drawer_open())
                );
            }
            return advanced;
        }
        false
    }

    fn render(&self, draws: &[Draw], tint: [f32; 3]) {
        self.paint(draws, tint, &self.font_atlas);
    }

    fn paint(&self, draws: &[Draw], tint: [f32; 3], font: &Texture2D) {
        for draw in draws {
            let texture = match draw.texture {
                1 => &self.background,
                2 => font,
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

/// Contenu du widget P55 à peindre : la file du premier dialogue n'est
/// peinte que si son panneau est ouvert et que la réplique `QuestGiver`
/// n'occupe pas déjà l'unique P55. research/218.
fn intro_file_shown(dialogue_open: bool, quest_reply_open: bool) -> bool {
    dialogue_open && !quest_reply_open
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_replique_de_sid_occupe_seule_le_widget_p55() {
        assert!(intro_file_shown(true, false));
        assert!(!intro_file_shown(true, true));
        assert!(!intro_file_shown(false, false));
    }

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
    fn first_open_flags_are_consumed_once() {
        let mut flags = FirstOpen::from_48c6b4();
        assert!(flags.take_dialogue());
        assert!(!flags.take_dialogue());

        let mut closed = FirstOpen::from_48c6b4();
        closed.a33 = false;
        assert!(!closed.take_dialogue());

        let mut already = FirstOpen::from_48c6b4();
        already.a34 = true;
        assert!(!already.take_dialogue());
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

    /// Ligne de panneau `19_xxx` : 5 mots d'en-tête et `n` mots de corps.
    fn panel_row(kind: i16, element: i16, x: i16, y: i16, w: i16, h: i16) -> Vec<u8> {
        let n = if kind == 7 { 11 } else { 25 };
        let mut words = vec![kind, element, x, y, n, w, h];
        words.resize(5 + n as usize, 0);
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    #[test]
    fn naming_zones_read_the_three_text_rows_of_panel_19_051() {
        // Relevé de `blobs/19_051.bin` : fiches 7 à 10 de type 7.
        let mut raw = Vec::new();
        for _ in 0..7 {
            raw.extend(panel_row(1, 2, 0, 0, 0, 0));
        }
        raw.extend(panel_row(7, 15, 406, 234, 160, 62));
        raw.extend(panel_row(7, 4, 233, 159, 494, 50));
        raw.extend(panel_row(7, 7, 268, 104, 434, 38));
        let rows = naming_rows(&raw).unwrap();
        assert_eq!(rows.len(), 10);
        let zones = naming_zones(&rows).unwrap();
        assert_eq!(zones[0], (268., 104., 434., 38.));
        assert_eq!(zones[1], (233., 159., 494., 50.));
        assert_eq!(zones[2], (406., 234., 160., 62.));
    }

    #[test]
    fn naming_zones_refuse_a_panel_without_the_three_text_rows() {
        let mut raw = Vec::new();
        for _ in 0..10 {
            raw.extend(panel_row(1, 2, 0, 0, 0, 0));
        }
        assert!(naming_rows(&raw).is_none());
    }

    #[test]
    fn the_default_name_is_shown_until_the_player_types_one() {
        let mut village = VillageName::default();
        let default = "Ice Age Village";
        assert_eq!(village.displayed(default), default);
        // FUN_004cc870 : le texte égal au libellé par défaut n'est pas écrit.
        assert_eq!(village.validate("Ice Age Village", default), None);
        assert_eq!(
            village.validate("Sid-Tropolis", default),
            Some("Sid-Tropolis")
        );
        assert_eq!(village.displayed(default), "Sid-Tropolis");
    }
    /// `0050b494` puis `004bb754` rechargent la carte après la cinématique de
    /// transition : la variante 2 est `start_update.data`, qui porte le bateau
    /// pirate `spe_pirate` absent de `start.data` (research/87 et 97).
    #[test]
    #[ignore = "cache privé requis"]
    fn la_carte_mise_a_jour_porte_le_bateau_pirate() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        assert_eq!(village::Projection::map_file(1), Some("amz/start.data"));
        assert_eq!(
            village::Projection::map_file(2),
            Some("amz/start_update.data")
        );
        assert_eq!(
            village::Projection::map_file(6),
            Some("amz/start_dino.data")
        );
        assert_eq!(village::Projection::map_file(0), None);
        let text = std::fs::read_to_string(cache.join("amz/start_update.data")).unwrap();
        let map = reborn_formats::village::parse_village(&text).unwrap();
        assert!(map.objects.iter().any(|o| o.name == "spe_pirate"));
        let base = std::fs::read_to_string(cache.join("amz/start.data")).unwrap();
        let base = reborn_formats::village::parse_village(&base).unwrap();
        assert!(!base.objects.iter().any(|o| o.name == "spe_pirate"));
    }

    /// Cherche des packs dans tous les `.amz` d'un dossier.
    #[test]
    #[ignore = "packs prives requis"]
    fn chercher_packs_dans_les_amz() {
        let dir = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_AMZ").unwrap());
        let names: Vec<String> = std::env::var("REBORN_TEST_NAMES")
            .unwrap_or_else(|_| "52,58,60".into())
            .split(',')
            .map(str::to_owned)
            .collect();
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "amz") {
                continue;
            }
            let Ok(data) = std::fs::read(&path) else {
                continue;
            };
            for e in reborn_formats::amz::extract_amz(&data) {
                if names.iter().any(|n| *n == e.name) && e.data.len() > 4096 {
                    eprintln!(
                        "TROUVE {} -> {} ({} o)",
                        path.file_name().unwrap().to_string_lossy(),
                        e.name,
                        e.data.len()
                    );
                }
            }
        }
    }

    /// Extrait les packs `52`, `58` et `60` d'un `.amz` telecharge vers un
    /// dossier (outil de travail, hors depot).
    #[test]
    #[ignore = "packs prives requis"]
    fn extraire_les_packs_d_un_amz() {
        let path = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_AMZ").unwrap());
        let out = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_OUT").unwrap());
        std::fs::create_dir_all(&out).unwrap();
        let entries = reborn_formats::amz::extract_amz(&std::fs::read(&path).unwrap());
        let names: Vec<String> = std::env::var("REBORN_TEST_NAMES")
            .unwrap_or_else(|_| "52,58,60".into())
            .split(',')
            .map(str::to_owned)
            .collect();
        for e in &entries {
            if names.iter().any(|n| *n == e.name) {
                let file = out.join(&e.name);
                std::fs::write(&file, &e.data).unwrap();
                eprintln!("ECRIT {} {}", file.display(), e.data.len());
            }
        }
    }

    /// Éléments et planches du décor mis à jour : `dino_iceportal_idle`
    /// (type 3 sous-type 5, sprite 607) demande une animation absente de la
    /// planche lue par le client (U108).
    #[test]
    #[ignore = "cache privé requis"]
    fn elements_du_decor_mis_a_jour() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let elements = reborn_formats::tables::parse_elements(
            &std::fs::read(cache.join("tables/21_001.bin")).unwrap(),
        )
        .unwrap();
        for e in elements
            .iter()
            .filter(|e| e.name == "dino_iceportal_idle" || e.name == "spe_pirate")
        {
            eprintln!(
                "{} type {} sous-type {} sprite {} anim {} v12c {} v134 {} {}x{}",
                e.name, e.type_, e.subtype, e.sprite_id, e.anim, e.v12c, e.v134, e.width, e.height
            );
        }
        for name in ["58.pak_007", "60_007", "60_000"] {
            match load_header(&cache, name) {
                Some(h) => eprintln!(
                    "{name} : {} anims, {} frames",
                    h.anims.len(),
                    h.frames.len()
                ),
                None => eprintln!("{name} : illisible"),
            }
        }
    }

    /// Charge la variante 2 (`start_update.data`, décor du bateau pirate)
    /// dans une fenêtre macroquad : les planches exigent un contexte graphique.
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn carte_update_charge() {
        use macroquad::prelude::*;
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let mut conf = crate::window_conf();
        conf.window_width = 640;
        conf.window_height = 360;
        conf.window_resizable = false;
        macroquad::Window::from_config(conf, async move {
            next_frame().await;
            let loaded = village::Projection::load_map(&cache, false, &[], 2);
            eprintln!(
                "carte 2 : {}",
                if loaded.is_some() {
                    "chargee"
                } else {
                    "refusee"
                }
            );
            assert!(loaded.is_some(), "start_update.data non chargeable");
        });
    }

    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn naming_capture() {
        use macroquad::prelude::*;
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
        let mut conf = crate::window_conf();
        conf.window_width = 1280;
        conf.window_height = 720;
        conf.window_resizable = false;
        macroquad::Window::from_config(conf, async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            screen.profile_path = None;
            screen.dialogue_open = false;
            screen.naming_input(false);
            assert!(!screen.naming.borrow().open);
            screen.naming_input(true);
            assert!(screen.naming.borrow().open);
            assert_eq!(screen.naming.borrow().frame.len(), 6);
            clear_background(BLACK);
            screen.naming_draw();
            get_screen_data().export_png(&path);
            let name = "Étoile du nord";
            let zone = screen.naming.borrow().zones.unwrap()[2];
            {
                let mut field = screen.naming.borrow_mut();
                assert_eq!(field.text, field.default_name);
                while field.text.pop().is_some() {}
                for c in name.chars() {
                    VillageName::append(&mut field.text, c);
                }
            }
            let size = [screen_width() as u32, screen_height() as u32];
            let unit = vec2(
                screen_width() / (screen_width() * 640. / screen_height()).floor(),
                screen_height() / 640.,
            );
            let screen_shift = screen
                .naming
                .borrow()
                .shift((screen_width() / unit.x).round() as u32);
            assert!(screen.release_at(
                size,
                vec2(zone.0 + zone.2 / 2. + screen_shift, zone.1 + zone.3 / 2.) * unit
            ));
            assert!(screen.naming.borrow().done);
            assert!(!screen.naming.borrow().open);
            assert_eq!(screen.village_name.borrow().stored(), Some(name));
            screen.naming_input(true);
            assert!(!screen.naming.borrow().open);
        });
    }

    /// Capture hors écran de la carte du bateau pirate (`start_update.data`).
    ///
    /// ```bash
    /// REBORN_TEST_CACHE=~/iav-cache REBORN_TEST_CAPTURE=/tmp/carte2.png \
    ///   cargo test --locked -p reborn-app carte2_capture -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn carte2_capture() {
        use macroquad::prelude::*;
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
        let mut conf = crate::window_conf();
        conf.window_width = 1280;
        conf.window_height = 720;
        conf.window_resizable = false;
        macroquad::Window::from_config(conf, async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            screen.profile_path = None;
            screen.naming.borrow_mut().done = true;
            screen.dialogue_open = false;
            let map: u8 = std::env::var("REBORN_TEST_MAP")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2);
            screen.projection =
                Some(village::Projection::load_map(&cache, false, &[], map).unwrap());
            screen.projection.as_mut().unwrap().passage.begin(0);
            match std::env::var("REBORN_TEST_OBJ")
                .ok()
                .and_then(|name| screen.projection.as_ref().unwrap().placement_world(&name))
            {
                Some([x, y]) => screen.projection.as_mut().unwrap().center_on_world(x, y),
                None => screen.projection.as_mut().unwrap().center_on_village(),
            }
            let size = [screen_width() as u32, screen_height() as u32];
            clear_background(BLACK);
            let now = 10_000;
            screen.projection.as_mut().unwrap().update_camera(
                now,
                reborn_core::tutorial::Stage::Exhausted,
                false,
            );
            let scene = screen.projection.as_ref().unwrap();
            let drawn = scene.draw(
                size,
                now,
                reborn_core::tutorial::Stage::Exhausted,
                false,
                false,
                false,
                None,
            );
            eprintln!("dessine : {}", drawn.is_some());
            get_screen_data().export_png(&path);
        });
    }

    /// Capture hors écran de la transition de décor du niveau 11 : la caméra
    /// sur la case `(-4, 7)` et l'animation de Scrat (`0052e054`, planche
    /// `58_004`, case `(0, 14)`) en cours.
    ///
    /// ```bash
    /// REBORN_TEST_CACHE=~/iav-cache REBORN_TEST_CAPTURE=/tmp/scrat.png \
    ///   cargo test --locked -p reborn-app transition_scrat_capture -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn transition_scrat_capture() {
        use macroquad::prelude::*;
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
        let mut conf = crate::window_conf();
        conf.window_width = 1280;
        conf.window_height = 720;
        conf.window_resizable = false;
        macroquad::Window::from_config(conf, async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            screen.profile_path = None;
            screen.naming.borrow_mut().done = true;
            screen.dialogue_open = false;
            let map: u8 = std::env::var("REBORN_TEST_MAP")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1);
            screen.projection =
                Some(village::Projection::load_map(&cache, false, &[], map).unwrap());
            let scene = screen.projection.as_mut().unwrap();
            scene.passage.begin(0);
            let [x, y] = village::cell_world(-4, 7);
            scene.center_on_world(x, y);
            let now = village::Projection::scene_clock();
            eprintln!("scrat arme : {}", scene.start_scrat_fx());
            let size = [screen_width() as u32, screen_height() as u32];
            clear_background(BLACK);
            scene.update_camera(now, reborn_core::tutorial::Stage::Exhausted, false);
            let drawn = scene.draw(
                size,
                now + 400,
                reborn_core::tutorial::Stage::Exhausted,
                false,
                false,
                false,
                None,
            );
            eprintln!("dessine : {}", drawn.is_some());
            get_screen_data().export_png(&path);
        });
    }

    /// Capture hors écran d'une extension de territoire : la confirmation
    /// avec son prix, puis la parcelle achetée.
    ///
    /// ```bash
    /// REBORN_TEST_CACHE=~/iav-cache REBORN_TEST_CAPTURE=/tmp/ext.png \
    ///   cargo test --locked -p reborn-app land_expansion_capture -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn land_expansion_capture() {
        use macroquad::prelude::*;
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
        // `REBORN_TEST_SIZE=1920x1080` pour comparer à la mesure de l'original.
        let (width, height) = std::env::var("REBORN_TEST_SIZE")
            .ok()
            .and_then(|s| {
                let (w, h) = s.split_once('x')?;
                Some((w.parse().ok()?, h.parse().ok()?))
            })
            .unwrap_or((1280u32, 720u32));
        let mut conf = crate::window_conf();
        conf.window_width = width as i32;
        conf.window_height = height as i32;
        conf.window_resizable = false;
        macroquad::Window::from_config(conf, async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            screen.profile_path = None;
            screen.naming.borrow_mut().done = true;
            screen.dialogue_open = false;
            let family = screen.projection.as_ref().unwrap().family().unwrap();
            let hud = screen.preview.as_mut().unwrap();
            hud.free_village();
            hud.ensure_family(Some(family));
            hud.set_naming_open(false);
            // Le zoom du passage est à 1 après WAIT + MOVE (2000 ms).
            screen.projection.as_mut().unwrap().passage.begin(0);
            screen.projection.as_mut().unwrap().center_on_village();
            let size = [screen_width() as u32, screen_height() as u32];
            // Largeur logique (`DAT_01986960`) : 640 unités de haut.
            let logical = (size[0] as f32 * 640. / size[1] as f32) as i32;
            let parcel = (14, 0);
            let count = screen.projection.as_ref().unwrap().land_count();
            {
                // `00621598` : le tap sélectionne la parcelle et arme les
                // 300 ms du contour bleu ; P14 s'ouvre ensuite (`005f7218`).
                let hud = screen.preview.as_mut().unwrap();
                hud.begin_land_select(parcel, count).unwrap();
                assert_eq!(hud.land_selected(), Some(parcel));
            }
            macro_rules! paint {
                ($now:expr) => {{
                    let now = $now;
                    screen.projection.as_mut().unwrap().update_camera(
                        now,
                        reborn_core::tutorial::Stage::Exhausted,
                        false,
                    );
                    {
                        let scene = screen.projection.as_ref().unwrap();
                        assert!(scene
                            .draw(
                                size,
                                now,
                                reborn_core::tutorial::Stage::Exhausted,
                                false,
                                false,
                                false,
                                screen.preview.as_ref().and_then(|h| h.land_selected()),
                            )
                            .is_some());
                    }
                    let hud = screen.preview.as_ref().unwrap();
                    hud.draw(&screen, size, now, None);
                    hud.draw_land_dialog(&screen, size);
                }};
            }
            // Contour bleu de la parcelle visée, avant l'ouverture de P14.
            clear_background(BLACK);
            paint!(10_000);
            get_screen_data().export_png(&format!("{path}-contour.png"));
            // `005f7218` : les 300 ms écoulées, P14 s'ouvre (`00516210`).
            {
                let hud = screen.preview.as_mut().unwrap();
                assert_eq!(hud.step_land_select(300), Some(parcel));
                assert!(hud.land_panel_open());
                assert_eq!(hud.land_selected(), Some(parcel));
            }
            clear_background(BLACK);
            paint!(10_000);
            get_screen_data().export_png(&format!("{path}-panel.png"));
            screen
                .preview
                .as_mut()
                .unwrap()
                .land_panel_drag(vec2(701., 440.), logical, true);
            clear_background(BLACK);
            paint!(10_000);
            get_screen_data().export_png(&format!("{path}-offerte-appui.png"));
            // La carte glands ouvre la confirmation (`00517a30`).
            {
                let hud = screen.preview.as_mut().unwrap();
                assert!(matches!(
                    hud.land_panel_click(vec2(701., 440.), logical),
                    intro::hud::LandPanelClick::Acorns {
                        parcel: p,
                        price: 0
                    } if p == parcel
                ));
                hud.begin_land_purchase(parcel, 0, true).unwrap();
            }
            let price = screen.preview.as_ref().unwrap().land_price().unwrap();
            assert_eq!(price, 0);
            clear_background(BLACK);
            paint!(10_000);
            get_screen_data().export_png(&format!("{path}-confirmation.png"));
            // Acceptation : `0051744c` lance l'animation sur la parcelle.
            {
                let hud = screen.preview.as_mut().unwrap();
                hud.land_paid(price, true);
            }
            assert!(screen
                .projection
                .as_mut()
                .unwrap()
                .start_land_reveal(parcel, 10_000));
            clear_background(BLACK);
            paint!(11_000);
            get_screen_data().export_png(&format!("{path}-animation.png"));
            // Fin de l'animation (`004e590c`) : la parcelle s'ouvre.
            assert_eq!(
                screen.projection.as_ref().unwrap().land_reveal_done(20_000),
                Some(parcel)
            );
            screen.projection.as_ref().unwrap().clear_land_reveal();
            assert!(screen.projection.as_mut().unwrap().buy_land(parcel));
            assert_eq!(screen.projection.as_ref().unwrap().land_count(), count + 1);
            clear_background(BLACK);
            paint!(20_000);
            get_screen_data().export_png(&format!("{path}-achetee.png"));
            // Hors limite ou non adjacente : refus.
            assert!(!screen.projection.as_mut().unwrap().buy_land((28, 28)));
            assert!(!screen.projection.as_mut().unwrap().buy_land((7, 0)));
            // Deuxième achat : le prix monte (compteur 2 → clé 2 = 10 glands).
            let next = (21, 0);
            let count = screen.projection.as_ref().unwrap().land_count();
            // Même rang de prix que la référence Waydroid (21_000).
            let hud = screen.preview.as_mut().unwrap();
            hud.begin_land_panel(next, count + 1).unwrap();
            clear_background(BLACK);
            paint!(20_000);
            let idle = get_screen_data();
            idle.export_png(&format!("{path}-panel-3.png"));
            // Vérifier les trames enfoncées et l’annulation par glissement.
            for (name, p) in [
                ("glands", vec2(553., 542.)),
                ("pieces", vec2(844., 542.)),
                ("croix", vec2(1015., 92.)),
            ] {
                screen
                    .preview
                    .as_mut()
                    .unwrap()
                    .land_panel_drag(p, logical, true);
                clear_background(BLACK);
                paint!(20_000);
                let down = get_screen_data();
                assert!(idle.bytes != down.bytes, "aucun changement pour {name}");
                down.export_png(&format!("{path}-{name}-appui.png"));
                let hud = screen.preview.as_mut().unwrap();
                hud.land_panel_drag(Vec2::ZERO, logical, false);
                assert!(matches!(
                    hud.land_panel_click(p, logical),
                    intro::hud::LandPanelClick::None
                ));
                assert!(hud.land_panel_open());
                clear_background(BLACK);
                paint!(20_000);
                assert!(
                    idle.bytes == get_screen_data().bytes,
                    "appui persistant sur {name}"
                );
            }
            {
                let hud = screen.preview.as_mut().unwrap();
                let cross = vec2(1015., 92.);
                hud.land_panel_drag(cross, logical, true);
                assert!(matches!(
                    hud.land_panel_click(cross, logical),
                    intro::hud::LandPanelClick::Close
                ));
                assert!(!hud.land_panel_open());
                hud.begin_land_panel(next, count).unwrap();
                for (x, acorns) in [(553., true), (844., false)] {
                    hud.land_panel_drag(vec2(x, 440.), logical, true);
                    let click = hud.land_panel_click(vec2(x, 440.), logical);
                    assert!(matches!(
                        (click, acorns),
                        (intro::hud::LandPanelClick::Acorns { .. }, true)
                            | (intro::hud::LandPanelClick::Coins { .. }, false)
                    ));
                }
            }
            // Variante 0 (`00516210`) : deux cartes, glands à 447 et pièces à 738.
            clear_background(BLACK);
            paint!(20_000);
            get_screen_data().export_png(&format!("{path}-panel-2.png"));
            let price = {
                let hud = screen.preview.as_mut().unwrap();
                hud.begin_land_purchase(next, 10, true).unwrap();
                hud.land_price().unwrap()
            };
            assert_eq!(price, 10);
            clear_background(BLACK);
            paint!(20_000);
            get_screen_data().export_png(&format!("{path}-confirmation-2.png"));
        });
    }
}
