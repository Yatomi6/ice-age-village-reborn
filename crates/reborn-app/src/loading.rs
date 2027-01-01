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

/// Métriques verticales du panneau de debug : hauteur de ligne et montée de
/// la police des dialogues (`1_000`), la même que les autres panneaux.
fn debug_metrics(header: &BspriteHeader) -> Option<crate::debug_menu::Metrics> {
    let (line_height, _) = intro::hud::metrics(header)?;
    let mark = usize::from(header.frames.first()?.first_fmodule);
    let ascent = -f32::from(header.fmodules.get(mark)?.y);
    Some(crate::debug_menu::Metrics {
        line_height,
        ascent,
    })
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
    /// Panneau `0x33` : saisie du nom du village.
    naming: RefCell<Naming>,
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
        let projection = Some(village::Projection::load(cache, true)?);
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
        if !self.dialogue_open && !self.naming.borrow().open {
            if let (Some(hud), Some(scene)) = (&self.preview, &mut self.projection) {
                let placing = hud.can_place() || scene.moving();
                let menu_under = crate::debug_menu::retains(
                    village_point(size, mouse_position().into()).0,
                );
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
        let Some(metrics) = debug_metrics(&self.font_header) else {
            return false;
        };
        let Some(layout) = crate::debug_menu::layout(
            &view,
            bounds,
            p,
            metrics,
            &|text| font.line_width(text),
        ) else {
            return false;
        };
        self.debug_paint(&layout, unit, &font);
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

    /// Peint le panneau de debug : outil sombre (fond, bordure, barre de
    /// titre, onglets, sections, lignes, pied d'aide), sans plaque de jeu,
    /// avec la police des dialogues pour les textes. Les couleurs sont celles
    /// de l'outil, pas des valeurs de jeu.
    /// Peint le panneau de debug : cadre, barre de titre, onglets, ligne
    /// d'état, sections, lignes, champs, boutons, pied et aide. Tout est
    /// dessiné (rectangles arrondis, dégradés, liserés) ; aucun asset du jeu.
    fn debug_paint(&self, layout: &crate::debug_menu::Layout, unit: Vec2, font: &Font<'_>) {
        use crate::debug_menu::Tone;
        // (x, y, largeur, hauteur) à l'écran, depuis l'espace de référence.
        let s = |r: Rect| (r.x * unit.x, r.y * unit.y, r.w * unit.x, r.h * unit.y);
        let px = |v: f32| v * unit.x;
        let py = |v: f32| v * unit.y;
        let hair = py(1.);
        let r4 = px(4.);
        let r8 = px(9.);
        let accent = rgba(96, 172, 255, 255);

        // -- Cadre : ombre en deux passes, contour, fond en dégradé, arête
        // claire sur le bord haut.
        let (x, y, w, h) = s(layout.rect);
        rounded_fill(x, y + py(9.), w, h, r8, rgba(0, 0, 0, 40));
        rounded_fill(x, y + py(3.), w, h, r8, rgba(0, 0, 0, 72));
        rounded_fill(x, y, w, h, r8, rgba(58, 74, 98, 255));
        rounded_gradient(
            x + hair,
            y + hair,
            w - 2. * px(1.),
            h - 2. * hair,
            (r8 - px(1.)).max(0.),
            rgba(30, 40, 55, 255),
            rgba(13, 17, 23, 255),
        );
        draw_rectangle(
            x + r8,
            y + hair,
            w - 2. * r8,
            px(1.),
            rgba(255, 255, 255, 20),
        );

        // -- Barre de titre : bandeau plus clair, filet bas, liseré d'accent
        // à gauche du nom.
        let (tx, ty, tw, th) = s(layout.title_bar);
        rounded_top(tx, ty, tw, th, (r8 - px(1.)).max(0.), rgba(40, 53, 75, 255));
        rounded_top(
            tx + px(1.),
            ty + hair,
            tw - px(2.),
            (th - hair) * 0.42,
            (r8 - px(1.)).max(0.),
            rgba(255, 255, 255, 12),
        );
        draw_rectangle(
            tx + px(1.),
            ty + th - hair,
            tw - px(2.),
            hair,
            rgba(16, 22, 32, 255),
        );
        // Ombre courte sous la barre de titre : elle la détache des onglets.
        for step in 0..4 {
            draw_rectangle(
                tx + px(1.),
                ty + th + py(step as f32),
                tw - px(2.),
                py(1.),
                rgba(6, 9, 14, 70 - step * 16),
            );
        }
        rounded_fill(
            tx + px(5.),
            ty + (th - py(13.)) * 0.5,
            px(3.),
            py(13.),
            px(1.5),
            accent,
        );

        // -- Boutons de la barre de titre (`?` et la croix).
        for (rect, hovered) in [
            (layout.help_button, layout.help_hovered),
            (layout.close, layout.close_hovered),
        ] {
            let (bx, by, bw, bh) = s(rect);
            let base = if hovered {
                rgba(62, 82, 112, 255)
            } else {
                rgba(46, 59, 82, 255)
            };
            rounded_fill(bx, by, bw, bh, r4, rgba(28, 38, 53, 255));
            rounded_fill(bx + hair, by + hair, bw - 2. * hair, bh - 2. * hair, r4 - hair, base);
            rounded_top(
                bx + hair,
                by + hair,
                bw - 2. * hair,
                (bh - 2. * hair) * 0.5,
                (r4 - hair).max(0.),
                rgba(255, 255, 255, 16),
            );
        }

        // -- Badges des réglages actifs : pilules bordées d'un bleu sourd.
        for badge in &layout.badges {
            let (bx, by, bw, bh) = s(badge.rect);
            rounded_fill(bx, by, bw, bh, bh * 0.5, rgba(66, 106, 154, 255));
            rounded_fill(
                bx + hair,
                by + hair,
                bw - 2. * hair,
                bh - 2. * hair,
                (bh - 2. * hair) * 0.5,
                rgba(30, 50, 78, 255),
            );
        }

        // -- Barre d'onglets : pilule, reflet, onglet affiché souligné, point
        // bleu quand un réglage de l'onglet est actif.
        for tab in &layout.tabs {
            let (bx, by, bw, bh) = s(tab.rect);
            if tab.active {
                rounded_fill(bx, by, bw, bh, r4, rgba(48, 69, 100, 255));
                rounded_top(
                    bx + hair,
                    by + hair,
                    bw - 2. * hair,
                    (bh - 2. * hair) * 0.5,
                    (r4 - hair).max(0.),
                    rgba(255, 255, 255, 16),
                );
                draw_rectangle(
                    bx + px(7.),
                    by + bh - py(2.),
                    bw - px(14.),
                    py(2.),
                    accent,
                );
            } else if tab.hovered {
                rounded_fill(bx, by, bw, bh, r4, rgba(31, 41, 57, 255));
            }
            if tab.badge {
                draw_circle(bx + bw - px(5.), by + py(5.), px(2.6), accent);
            }
        }

        // -- Ligne d'état : bande plus sombre, encadrée de deux filets.
        let (sx, sy, sw, sh) = s(layout.status_rect);
        draw_rectangle(sx, sy, sw, sh, rgba(19, 25, 34, 255));
        draw_rectangle(sx, sy, sw, hair, rgba(30, 39, 53, 255));
        draw_rectangle(sx, sy + sh - hair, sw, hair, rgba(30, 39, 53, 255));

        // -- Sections : filet, puis un trait d'accent devant le titre.
        for section in &layout.sections {
            let (cx, cy, cw, ch) = s(section.rect);
            draw_rectangle(cx, cy, cw, hair, rgba(38, 49, 66, 255));
            rounded_fill(
                cx + px(1.),
                cy + (ch - py(11.)) * 0.5,
                px(3.),
                py(11.),
                px(1.5),
                accent,
            );
        }

        // -- Lignes : fond de sélection ou de survol, séparateur, champ,
        // boutons.
        for row in &layout.rows {
            let (rx, ry, rw, rh) = s(row.rect);
            if row.selected {
                rounded_fill(rx, ry + py(1.), rw, rh - py(2.), r4, rgba(37, 57, 86, 255));
                rounded_fill(rx, ry + py(1.), rw, py(1.), (r4 - px(1.)).max(0.), rgba(255, 255, 255, 14));
                rounded_fill(
                    rx + px(1.),
                    ry + py(6.),
                    px(3.),
                    rh - py(12.),
                    px(1.5),
                    accent,
                );
            } else if row.hovered {
                rounded_fill(rx, ry + py(1.), rw, rh - py(2.), r4, rgba(25, 33, 46, 255));
            } else {
                draw_rectangle(
                    rx + px(6.),
                    ry + rh - hair,
                    rw - px(12.),
                    hair,
                    rgba(32, 41, 55, 255),
                );
            }
            if let Some(field) = &row.field {
                let (fx, fy, fw, fh) = s(field.rect);
                let border = if field.focused {
                    accent
                } else if field.changed {
                    rgba(96, 132, 180, 255)
                } else {
                    rgba(48, 62, 82, 255)
                };
                rounded_fill(fx, fy, fw, fh, r4, border);
                // Creux : le haut du champ est plus sombre que le bas.
                rounded_gradient(
                    fx + hair,
                    fy + hair,
                    fw - 2. * hair,
                    fh - 2. * hair,
                    r4 - hair,
                    rgba(7, 10, 14, 255),
                    rgba(17, 22, 30, 255),
                );
            }
            for button in &row.buttons {
                let (bx, by, bw, bh) = s(button.rect);
                let (base, edge, shine) = match button.tone {
                    Tone::Normal => (
                        rgba(40, 51, 70, 255),
                        rgba(27, 36, 52, 255),
                        rgba(255, 255, 255, 20),
                    ),
                    Tone::Hover => (
                        rgba(56, 72, 100, 255),
                        rgba(30, 41, 59, 255),
                        rgba(255, 255, 255, 26),
                    ),
                    Tone::Pressed => (
                        rgba(26, 34, 48, 255),
                        rgba(14, 20, 30, 255),
                        rgba(0, 0, 0, 40),
                    ),
                    Tone::Active => (
                        rgba(42, 92, 160, 255),
                        rgba(20, 48, 88, 255),
                        rgba(255, 255, 255, 34),
                    ),
                    Tone::Disabled => (
                        rgba(24, 29, 38, 255),
                        rgba(17, 22, 30, 255),
                        rgba(0, 0, 0, 0),
                    ),
                };
                rounded_fill(bx, by, bw, bh, r4, edge);
                rounded_fill(bx + hair, by + hair, bw - 2. * hair, bh - 2. * hair, r4 - hair, base);
                if button.tone != Tone::Disabled {
                    rounded_top(
                        bx + hair,
                        by + hair,
                        bw - 2. * hair,
                        (bh - 2. * hair) * 0.48,
                        (r4 - hair).max(0.),
                        shine,
                    );
                }
            }
        }

        // -- Pied : filet au-dessus de l'aide contextuelle.
        let (fx, fy, fw, _) = s(layout.footer.rect);
        draw_rectangle(fx, fy, fw, hair, rgba(38, 49, 66, 255));

        // -- Aide-mémoire : une fenêtre par-dessus le reste.
        if let Some(help) = &layout.help {
            let (hx, hy, hw, hh) = s(help.rect);
            rounded_fill(hx, hy + py(8.), hw, hh, r8, rgba(0, 0, 0, 70));
            rounded_fill(hx, hy, hw, hh, r8, rgba(58, 74, 98, 255));
            rounded_gradient(
                hx + hair,
                hy + hair,
                hw - 2. * hair,
                hh - 2. * hair,
                (r8 - hair).max(0.),
                rgba(26, 35, 49, 255),
                rgba(12, 16, 22, 255),
            );
            let (dx, dy, dw, dh) = s(help.head);
            rounded_top(dx, dy, dw, dh, (r8 - hair).max(0.), rgba(40, 53, 75, 255));
            draw_rectangle(dx + px(1.), dy + dh - hair, dw - px(2.), hair, rgba(16, 22, 32, 255));
            rounded_fill(
                dx + px(5.),
                dy + (dh - py(13.)) * 0.5,
                px(3.),
                py(13.),
                px(1.5),
                accent,
            );
            let (cx, cy, cw, chh) = s(help.close);
            rounded_fill(cx, cy, cw, chh, r4, rgba(28, 38, 53, 255));
            rounded_fill(cx + hair, cy + hair, cw - 2. * hair, chh - 2. * hair, r4 - hair, rgba(46, 59, 82, 255));
            rounded_top(
                cx + hair,
                cy + hair,
                cw - 2. * hair,
                (chh - 2. * hair) * 0.5,
                (r4 - hair).max(0.),
                rgba(255, 255, 255, 16),
            );
        }

        // -- Textes, groupés par teinte : la couleur est portée par le rendu.
        let body = crate::debug_menu::BODY;
        let mut normal: Vec<(String, [f32; 2], f32, Align)> = Vec::new();
        let mut dim: Vec<(String, [f32; 2], f32, Align)> = Vec::new();
        let mut accent_text: Vec<(String, [f32; 2], f32, Align)> = Vec::new();
        let mut muted: Vec<(String, [f32; 2], f32, Align)> = Vec::new();
        let title_scale = crate::debug_menu::TITLE_SCALE;
        // L'aide-mémoire recouvre le panneau : ses textes ne sont pas peints
        // par-dessus, seuls ceux de l'aide le sont.
        if layout.help.is_none() {
            normal.push((layout.title.clone(), layout.title_at, title_scale, Align::Left));
            normal.push(("x".to_owned(), layout.close_at, title_scale, Align::Center));
            normal.push(("?".to_owned(), layout.help_at, title_scale, Align::Center));
            dim.push((layout.version.clone(), layout.version_at, body, Align::Left));
            dim.push((layout.status.clone(), layout.status_at, body, Align::Left));
            dim.push((layout.tab_count.clone(), layout.tab_count_at, body, Align::Right));
            for badge in &layout.badges {
                accent_text.push((badge.text.clone(), badge.text_at, body, Align::Center));
            }
            for tab in &layout.tabs {
                let line = (tab.label.clone(), tab.label_at, body, Align::Center);
                if tab.active {
                    normal.push(line);
                } else {
                    dim.push(line);
                }
            }
            for section in &layout.sections {
                accent_text.push((section.title.clone(), section.at, body, Align::Left));
            }
            for row in &layout.rows {
                let line = (row.label.clone(), row.label_at, body, Align::Left);
                if row.disabled {
                    muted.push(line);
                } else if row.selected {
                    normal.push(line);
                } else {
                    dim.push(line);
                }
                if !row.value.is_empty() {
                    let line = (row.value.clone(), row.value_at, body, Align::Right);
                    if row.disabled {
                        muted.push(line);
                    } else if row.changed {
                        accent_text.push(line);
                    } else {
                        normal.push(line);
                    }
                }
                if !row.unit.is_empty() {
                    dim.push((row.unit.clone(), row.unit_at, body, Align::Left));
                }
                if let Some(field) = &row.field {
                    let line = (field.text.clone(), field.text_at, body, Align::Right);
                    if field.changed {
                        accent_text.push(line);
                    } else {
                        normal.push(line);
                    }
                }
                for button in &row.buttons {
                    let line = (button.label.clone(), button.label_at, body, Align::Center);
                    match button.tone {
                        Tone::Disabled => muted.push(line),
                        Tone::Active => accent_text.push(line),
                        _ => normal.push(line),
                    }
                }
            }
            for (line, at) in &layout.footer.hint {
                normal.push((line.clone(), *at, body, Align::Left));
            }
            dim.push((
                layout.footer.keys.clone(),
                layout.footer.keys_at,
                body,
                Align::Left,
            ));
        }
        if let Some(help) = &layout.help {
            normal.push((help.title.clone(), help.title_at, title_scale, Align::Left));
            normal.push(("x".to_owned(), help.close_at, title_scale, Align::Center));
            for line in &help.lines {
                if !line.key.is_empty() {
                    accent_text.push((line.key.clone(), line.key_at, body, Align::Right));
                }
                normal.push((line.effect.clone(), line.effect_at, body, Align::Left));
            }
        }
        let size = [
            screen_width().max(1.0) as u32,
            screen_height().max(1.0) as u32,
        ];
        let width = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
        let Some(viewport) = Viewport::new([width, 640], size) else {
            return;
        };
        let groups: [(Vec<(String, [f32; 2], f32, Align)>, [f32; 3]); 4] = [
            (normal, [0.89, 0.92, 0.96]),
            (dim, [0.62, 0.68, 0.78]),
            (accent_text, [0.58, 0.81, 1.0]),
            (muted, [0.36, 0.40, 0.47]),
        ];
        for (group, tint) in groups {
            if group.is_empty() {
                continue;
            }
            // L'origine d'un texte est dans l'espace de référence : c'est le
            // `Viewport` qui la projette à l'écran.
            let items: Vec<Item<'_>> = group
                .iter()
                .map(|(text, at, scale, align)| {
                    let mut item = Item::new(Content::Text(font, text.as_str(), *align), *at);
                    item.layer = 1;
                    item.scale = [*scale, *scale];
                    item
                })
                .collect();
            let draws = compose(viewport, &items);
            self.paint(&draws, tint, &self.font_atlas);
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
        if let (Some(hud), Some(scene)) = (&mut self.preview, &mut self.projection) {
            let now = (get_time() * 1000.) as u64;
            let Some(hud_elapsed) = scene.passage.sample(now).and_then(|(_, _, hud)| hud) else {
                return false;
            };
            let (p, w) = village_point(size, point);
            hud.sync_animals(scene);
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
}
