//! Inventaire du profil neuf et collections. Voir research/258-tiroir.md.
use super::*;
use reborn_formats::{
    collections::{parse_collections, CollectionDef},
    tables::{parse_elements, sprite_archive, ElementDef},
};
use std::collections::BTreeMap;

type Rows = Vec<Vec<i16>>;
struct Picture {
    header: BspriteHeader,
    texture: Texture2D,
    frame: usize,
    shift: Vec2,
    scale: f32,
}
/// Source de l'image d'un modèle : animal (type 0) pour `v12c` et l'animation
/// `v12e + 2`, décor et attraction pour `sprite_id`, `anim` et la pose
/// `v136` (même règle que la boutique, `0053fd04`, market.rs).
fn picture_source(m: &ElementDef) -> (u16, usize, usize) {
    if m.type_ == 0 {
        (m.v12c, usize::from(m.v12e) + 2, 0)
    } else {
        (m.sprite_id, usize::from(m.anim), usize::from(m.v136))
    }
}

impl Picture {
    fn load(cache: &Path, m: &ElementDef, size: Vec2) -> Option<Self> {
        let (id, anim_index, pose) = picture_source(m);
        let file = sprite_archive(id)?;
        let stem = file.strip_suffix(".bin")?;
        let packed = stem.replacen('_', ".pak_", 1);
        let name = if cache.join("meta").join(&file).is_file() {
            stem
        } else {
            packed.as_str()
        };
        let header = load_header(cache, name)?;
        let anim = header.anims.get(anim_index)?;
        if pose >= usize::from(anim.aframe_count) {
            return None;
        }
        let frame = aframe_index(header.aframes.get(anim.first_aframe as usize + pose)?);
        let f = header.frames.get(frame)?;
        let (r, centered) = if f.rect_count >= 2 {
            let start: usize = header.frames[..frame]
                .iter()
                .map(|f| usize::from(f.rect_count))
                .sum();
            (*header.rects.get(start + 1)?, true)
        } else {
            (f.bounds?, false)
        };
        if r.w == 0 || r.h == 0 {
            return None;
        }
        let scale = (size.x / r.w as f32).min(size.y / r.h as f32).min(1.);
        let shift = if centered {
            vec2(
                market::axis_shift(r.x.into(), r.w.into()),
                market::axis_shift(r.y.into(), r.h.into()),
            ) * scale
        } else {
            Vec2::ZERO
        };
        Some(Self {
            header,
            texture: load_texture(&cache.join(format!("textures/{name}.png")))?,
            frame,
            shift,
            scale,
        })
    }
    fn draw(&self, screen: &LoadingScreen, view: Viewport, center: Vec2) {
        let mut item = Item::new(
            Content::Frame(
                Atlas {
                    id: 2,
                    header: &self.header,
                },
                self.frame,
            ),
            (center + self.shift).to_array(),
        );
        item.scale = [self.scale; 2];
        screen.paint(&compose(view, &[item]), [1.; 3], &self.texture)
    }
}

/// Carte d'un objet de l'inventaire (`61cda4`) : 12 slots de deux rangées de
/// six colonnes, fiches `10 + 3k` (label), `11 + 3k` (ancre, `28_001` f5) et
/// `12 + 3k` (bouton, `28_000` f58). L'onglet Inventaire est celui de
/// `19_013` ; les collections restent sur `19_021`.
const SLOT_COUNT: usize = 12;
/// `00494a90` : le premier objet occupe le slot 2 ; sans objet sélectionné
/// dans le monde, les slots 0 et 1 (hors écran à gauche) restent vides.
const SLOT_START: usize = 2;
/// Fiche 8 de `19_013` : boîte de l'image de l'objet (159 × 88).
const CARD_PICTURE: Vec2 = vec2(159., 88.);
/// Écart entre le libellé et le plateau de l'image, fiche 5 − fiche 4.
const CARD_PLATE: Vec2 = vec2(1., 89.);
/// Fiche 10 de `19_013` : premier label de slot, puis +3 par slot.
const SLOT_LABELS: usize = 10;
/// Fiche 6 de `19_013` (1240 × 244, 175 large) : nom centré, y = 244 − 349.
const CARD_NAME_WIDTH: f32 = 175.;
/// Quantité `x%i` : (fiche 7 x − fiche 4 x + 37, fiche 7 y − fiche 4 y + 30/2).
const CARD_QUANTITY: Vec2 = vec2(21., 46.);
/// Libellé `MessagePlace` (fiche 9, 1256 × 423, 144 × 25) centré.
const CARD_PLACE: Vec2 = vec2(0., 86.);
const CARD_PLACE_WIDTH: f32 = 144.;

/// Résultat d'un relâchement dans P13/P21.
pub(super) enum BookAction {
    None,
    Close,
    /// `498d84` : poser l'objet de cette clé au centre du village.
    Place(String),
}
impl BookAction {
    fn close(&self) -> bool {
        matches!(self, BookAction::Close)
    }
}

/// Position d'un label de slot : la fiche 10 + 3k de `19_013` porte
/// `word[10] = 0` (aucun drapeau d'ancrage `005536bc`) et son parent
/// `word[11] = 1` n'existe pas dans la table : ses coordonnées sont absolues.
fn slot_origin(rows: &[Vec<i16>], index: usize) -> Option<Vec2> {
    let r = rows.get(index)?;
    (r[0] == 7).then(|| vec2(f32::from(r[2]), f32::from(r[3])))
}

/// Décalage des 12 slots de l'inventaire : celui du panneau lui-même.
///
/// `005536bc` étire le panneau avec `x·W/960 − x` sur l'ancre de la fiche 0
/// de `19_013` (`x = 482`). La grille de `19_013` suit ce décalage : la
/// capture de référence montre le bouton « Place » de la première carte
/// centré en 230,8 unités logiques, soit `145 + 88`, et la première case
/// vide à 341 (`341 + 88 − 88`). À 1280 × 720 le décalage vaut 88.
fn slot_shift(rows: &[Vec<i16>], w: i32) -> f32 {
    let Some(anchor) = rows.first().map(|r| f32::from(r[2])) else {
        return 0.;
    };
    anchor * w as f32 / 960. - anchor
}

fn quantity_label(count: i32, kind: Option<u16>) -> Option<String> {
    (count > 1 && kind.is_some_and(|k| k != 0)).then(|| format!("x{count}"))
}

pub(super) struct Book {
    inventory: Rows,
    album: Rows,
    sheets: BTreeMap<i16, Sprite>,
    fonts: BTreeMap<usize, Labels>,
    entries: Vec<CollectionDef>,
    models: BTreeMap<String, ElementDef>,
    cache: std::path::PathBuf,
    pictures: BTreeMap<String, Picture>,
    /// Images des objets de l'inventaire, chargées au premier dessin : la
    /// liste vient de la scène (`Projection::inventory`), pas de `Book::load`.
    inventory_pictures: std::cell::RefCell<BTreeMap<String, Option<Picture>>>,
    /// Clés des cartes affichées, dans l'ordre des slots : la scène les donne
    /// au dessin (`Projection::inventory`), le relâchement les relit.
    inventory_keys: std::cell::RefCell<Vec<String>>,
    current: Option<usize>,
    last: Option<f32>,
    offset: f32,
}
fn size(row: &[i16]) -> Vec2 {
    vec2(row[5] as f32, row[6] as f32)
}
fn xy(row: &[i16]) -> Vec2 {
    vec2(row[2] as f32, row[3] as f32)
}
fn center(row: &[i16]) -> Vec2 {
    xy(row) + (size(row) * 0.5).floor()
}
/// Ancre d'un texte de carte : `5436e0` et `53fd04` centrent en X sur la
/// fiche et prennent son bord supérieur en Y (`53f500`, `542f48`), sans la
/// demi-hauteur.
fn top_center(row: &[i16]) -> Vec2 {
    vec2(xy(row).x + size(row).x * 0.5, xy(row).y)
}
fn target(index: usize, count: usize, offset: f32, step: f32) -> usize {
    if offset < -step * 0.5 {
        (index + 1).min(count - 1)
    } else if offset >= step * 0.5 {
        index.saturating_sub(1)
    } else {
        index
    }
}

impl Book {
    pub(super) fn load(cache: &Path) -> Option<Self> {
        let inventory = records(&std::fs::read(cache.join("blobs/19_013.bin")).ok()?)?;
        let album = records(&std::fs::read(cache.join("blobs/19_021.bin")).ok()?)?;
        if inventory.len() != 60 || album.len() != 58 {
            return None;
        }
        let mut frames = BTreeMap::<i16, Vec<usize>>::new();
        for (rows, images) in [
            (&inventory, &[1, 2, 48, 49, 50, 51, 52, 56, 57, 58][..]),
            (
                &album,
                &[1, 2, 3, 4, 5, 6, 7, 8, 9, 32, 35, 36, 45, 46, 57][..],
            ),
        ] {
            for &i in images {
                let r: &Vec<i16> = &rows[i];
                if r[0] != 1 {
                    return None;
                }
                frames
                    .entry(r[5])
                    .or_default()
                    .push(usize::try_from(r[6]).ok()?);
            }
        }
        frames.entry(album[45][5]).or_default().push(1);
        frames.entry(4).or_default().push(84);
        frames.entry(0).or_default().push(0);
        // Cartes de l'inventaire (`61cda4`) : fond fiche 5 et carte vide
        // fiche 8 de `28_001`, plateau fiche 58 de `28_000`.
        frames.entry(201).or_default().extend([5, 8]);
        frames.entry(200).or_default().push(58);
        let mut sheets = BTreeMap::new();
        for (id, indices) in frames {
            let Some(sprite) = market::load_sheet(cache, id, &indices) else {
                eprintln!("P13/P21 : planche {id}, frames {indices:?} indisponibles");
                return None;
            };
            sheets.insert(id, sprite);
        }
        let mut fonts = BTreeMap::new();
        // Slot 0 = `1_000` : police 0x520 (nom d'article, `MessagePlace`) et
        // 0x51a (quantité), research/76 §2.13.
        for slot in [0, 2, 3, 6] {
            let name = format!("1_{slot:03}");
            let header = load_header(cache, &name)?;
            let texture = load_font_texture(&cache.join(format!("textures/{name}.png")), &header)?;
            fonts.insert(
                slot,
                Labels {
                    advances: font_metrics(&header).0,
                    texture,
                    header,
                    texts: vec![],
                },
            );
        }
        let models: BTreeMap<_, _> =
            parse_elements(&std::fs::read(cache.join("tables/21_001.bin")).ok()?)?
                .into_iter()
                .map(|m| (m.name.clone(), m))
                .collect();
        let mut entries = parse_collections(&std::fs::read(cache.join("tables/21_012.bin")).ok()?)?;
        entries.retain(|d| {
            d.animals.iter().all(|n| models.contains_key(n))
                && (d.bonus.is_empty() || models.contains_key(&d.bonus))
        });
        for d in &mut entries {
            if d.name == "collect_05" && d.animals.len() == 4 {
                d.animals.swap(2, 3)
            }
        }
        if entries.is_empty() || album[40][2] <= album[39][2] {
            return None;
        }
        Some(Self {
            inventory,
            album,
            sheets,
            fonts,
            models,
            entries,
            cache: cache.to_owned(),
            pictures: BTreeMap::new(),
            inventory_pictures: Default::default(),
            inventory_keys: Default::default(),
            current: None,
            last: None,
            offset: 0.,
        })
    }
    /// Bascule des captures : onglet Collections (fiche 52 de `19_013` →
    /// `0049409c` → `00497640(0x15)`, panneau `19_021`).
    #[cfg(test)]
    pub(super) fn show_collections(&mut self) {
        self.select(Some(0));
    }

    fn select(&mut self, index: Option<usize>) {
        self.current = index;
        self.offset = 0.;
        self.last = None;
        let Some(i) = index else {
            self.pictures.clear();
            return;
        };
        let pages = &self.entries[i.saturating_sub(1)..(i + 2).min(self.entries.len())];
        self.pictures
            .retain(|n, _| pages.iter().any(|d| d.animals.contains(n)));
        for page in pages {
            for n in &page.animals {
                if self.pictures.contains_key(n) {
                    continue;
                }
                if let Some(pic) =
                    Picture::load(&self.cache, &self.models[n], size(&self.album[23]))
                {
                    self.pictures.insert(n.clone(), pic);
                }
            }
        }
    }
    fn step(&self) -> f32 {
        xy(&self.album[40]).x - xy(&self.album[39]).x
    }
    pub(super) fn drag(&mut self, p: Vec2, w: i32, pressed: bool) {
        let Some(i) = self.current else { return };
        if pressed {
            self.last = None;
            if let Some(at) = quest::origin(&self.album, 38, w) {
                let d = p - at;
                if d.cmpge(Vec2::ZERO).all() && d.cmple(size(&self.album[38])).all() {
                    self.last = Some(p.x)
                }
            }
        } else if let Some(x) = self.last {
            self.last = Some(p.x);
            let delta = (p.x - x).clamp(-100., 100.);
            self.offset = (self.offset + delta).clamp(
                if i + 1 == self.entries.len() {
                    0.
                } else {
                    -self.step()
                },
                if i == 0 { 0. } else { self.step() },
            );
        }
    }
    /// Relâchement dans le panneau. `bool` : la page se ferme.
    pub(super) fn release(&mut self, p: Vec2, w: i32) -> bool {
        self.release_action(p, w).close()
    }

    /// Action du relâchement : fermeture, changement d'onglet ou pose de
    /// l'objet d'une carte de l'inventaire (`498d84`).
    pub(super) fn release_action(&mut self, p: Vec2, w: i32) -> BookAction {
        if let Some(i) = self.current.filter(|_| self.last.is_some()) {
            self.drag(p, w, false);
            let next = target(i, self.entries.len(), self.offset, self.step());
            self.last = None;
            self.offset = 0.;
            if next != i {
                self.select(Some(next))
            }
            return BookAction::None;
        }
        let (rows, close, tab) = if self.current.is_some() {
            (&self.album, 3, 32)
        } else {
            (&self.inventory, 48, 52)
        };
        let hit = |i: usize| {
            quest::origin(rows, i, w)
                .and_then(|at| self.sheets[&rows[i][5]].bounds(rows[i][6] as usize, at))
                .is_some_and(|b| menu::hit(b, p))
        };
        if hit(close) {
            return BookAction::Close;
        }
        if self.current.is_none() {
            if let Some(name) = self.card_at(p, w) {
                return BookAction::Place(name);
            }
        }
        if hit(tab) {
            self.select(self.current.is_none().then_some(0))
        }
        BookAction::None
    }

    /// Carte de l'inventaire sous le point : bouton `12 + 3k`, recentré sur
    /// `(X + 1, Y + 89)` (`664760`/`664778`, fiche 5 − fiche 4) sur la frame
    /// 58 de `28_000`.
    fn card_at(&self, p: Vec2, w: i32) -> Option<String> {
        let keys = self.inventory_keys.borrow();
        for k in 0..SLOT_COUNT {
            let Some(name) = k.checked_sub(SLOT_START).and_then(|i| keys.get(i)) else {
                continue;
            };
            let Some(mut at) = slot_origin(&self.inventory, SLOT_LABELS + 3 * k) else {
                continue;
            };
            at.x += slot_shift(&self.inventory, w);
            let Some(plate) = self
                .sheets
                .get(&200)
                .and_then(|sheet| sheet.bounds(58, at + CARD_PLATE))
            else {
                continue;
            };
            if menu::hit(plate, p) {
                return Some(name.clone());
            }
        }
        None
    }

    pub(super) fn draw(
        &self,
        hud: &Habitat,
        screen: &LoadingScreen,
        view: Viewport,
        w: i32,
        unit: Vec2,
    ) {
        let lang = &hud.quest_lang;
        let album = self.current.is_some();
        let rows = if album { &self.album } else { &self.inventory };
        let paint = |i: usize, at: Vec2| {
            let r = &rows[i];
            let frame = if (album && i == 45) || (!album && i == 58) {
                1
            } else {
                r[6] as usize
            };
            let mut scale = if matches!(r[5], 202 | 606) {
                unit * HD
            } else {
                unit
            };
            if r[28] & 1 != 0 {
                scale.x *= w as f32 / 960.;
            }
            self.sheets[&r[5]].draw(frame, at * unit, scale)
        };
        let label = |slot: usize, text: &str, at: Vec2, width: f32, blue: bool| {
            let face = &self.fonts[&slot];
            if let Some(font) = face.font_with_map(screen.mapping.as_deref()) {
                let scale = (width / font.line_width(text)).min(1.);
                let mark = at + vec2(0., baseline(&face.header, scale));
                if blue {
                    menu::paint_blue(screen, view, face, &font, text, mark, scale)
                } else {
                    text_layer(screen, view, &face.texture, &font, text, mark, scale)
                }
            }
        };
        // `55e500` parcourt les fiches par indice croissant : les fonds
        // (fiches 1 à 4) passent avant la grille, les baguettes et les onglets
        // (48…58 de `19_013`, 32…57 de `19_021`) après elle et recouvrent ses
        // débordements latéraux.
        // L'onglet Collections garde son ordre : ses baguettes (45/46/57)
        // passent sous la ligne « Récompense ». L'onglet Inventaire, lui,
        // dessine ses baguettes après la grille : elles masquent les deux
        // colonnes hors écran qui dépassaient à gauche.
        let (behind, tabs, baguettes) = if album {
            (&[1, 2, 3, 4, 32, 35, 36, 45, 46, 57][..], &[][..], &[][..])
        } else {
            (&[1, 2][..], &[48, 49, 50, 51, 52][..], &[56, 57, 58][..])
        };
        for &i in behind {
            if let Some(at) = quest::origin(rows, i, w) {
                paint(i, at)
            }
        }
        // Ordre de la table : onglets (51/52 ou 32/35/36), titres (53/54 ou
        // 34/44), puis baguettes (56/57/58 ou 45/46/57).
        macro_rules! titres_et_baguettes {
            () => {
                for &i in tabs {
                    if let Some(at) = quest::origin(rows, i, w) {
                        paint(i, at)
                    }
                }
                for (i, key) in [
                    (if album { 34 } else { 53 }, "MessageInventory_Title"),
                    (if album { 44 } else { 54 }, "MessageCollection_Title"),
                ] {
                    if let (Some(at), Some(text)) = (quest::origin(rows, i, w), lang.get(key)) {
                        label(3, text, at + size(&rows[i]) * 0.5, size(&rows[i]).x, true)
                    }
                }
                for &i in baguettes {
                    if let Some(at) = quest::origin(rows, i, w) {
                        paint(i, at)
                    }
                }
            };
        }
        if self.current.is_none() {
            // Onglet Inventaire : `00494a90` remplit les clés `UI+0x1050` et
            // les quantités `UI+0x1068` depuis le gestionnaire, `61cda4`
            // dessine chaque carte sur les 12 slots de `19_013`.
            let items: Vec<(String, i32)> = screen
                .projection
                .as_ref()
                .map(|scene| {
                    scene
                        .inventory()
                        .iter()
                        .map(|(k, v)| (k.clone(), *v))
                        .collect()
                })
                .unwrap_or_default();
            *self.inventory_keys.borrow_mut() = items.iter().map(|(k, _)| k.clone()).collect();
            // Fiche 3 de `19_013` : la grille est découpée au cadre du panneau
            // (`73f004`), sinon les deux colonnes hors écran débordent.
            let clip = quest::origin(rows, 3, w);
            if let Some(clip) = clip {
                let span = size(&rows[3]) * unit;
                market::set_clip(Some((
                    (clip.x * unit.x) as i32,
                    (clip.y * unit.y) as i32,
                    span.x as i32,
                    span.y as i32,
                )));
            }
            for k in 0..SLOT_COUNT {
                let Some(mut at) = slot_origin(rows, SLOT_LABELS + 3 * k) else {
                    continue;
                };
                at.x += slot_shift(rows, w);
                let Some((name, count)) = k.checked_sub(SLOT_START).and_then(|i| items.get(i))
                else {
                    // 61cda4 sans article : carte vide, frame 8 de `28_001`.
                    if let Some(sheet) = self.sheets.get(&201) {
                        sheet.draw(8, at * unit, unit)
                    }
                    continue;
                };
                if let Some(sheet) = self.sheets.get(&201) {
                    sheet.draw(5, at * unit, unit)
                }
                if let Some(sheet) = self.sheets.get(&200) {
                    sheet.draw(58, (at + CARD_PLATE) * unit, unit)
                }
                let model = self.models.get(name);
                {
                    let mut cache = self.inventory_pictures.borrow_mut();
                    cache.entry(name.clone()).or_insert_with(|| {
                        model.and_then(|m| Picture::load(&self.cache, m, CARD_PICTURE))
                    });
                }
                // `543434` cadre l'image dans la boîte 159 × 88 et la centre
                // sur (X, Y + iVar19) ; iVar19 est nul pour un nom d'une ligne
                // (hauteur du texte < 74, fiche 6).
                if let Some(Some(pic)) = self.inventory_pictures.borrow().get(name) {
                    pic.draw(screen, view, at);
                }
                if let Some(key) = model.map(|m| m.loc_key.as_str()) {
                    if let Some(text) = lang.get(key) {
                        label(0, text, at + vec2(-3., -105.), CARD_NAME_WIDTH, true)
                    }
                }
                if let Some(text) = quantity_label(*count, model.map(|m| m.type_)) {
                    if let Some(face) = self.fonts.get(&0) {
                        if let Some(font) = face.font_with_map(screen.mapping.as_deref()) {
                            let mut item = Item::new(
                                Content::Text(&font, &text, Align::Left),
                                (at + CARD_QUANTITY).to_array(),
                            );
                            item.scale = [1.; 2];
                            screen.paint(
                                &compose(view, &[item]),
                                [34. / 255., 150. / 255., 201. / 255.],
                                &face.texture,
                            );
                        }
                    }
                }
                if let Some(text) = lang.get("MessagePlace") {
                    label(0, text, at + CARD_PLACE, CARD_PLACE_WIDTH, false)
                }
            }
            market::set_clip(None);
            titres_et_baguettes!();
            return;
        }
        let Some(index) = self.current else { return };
        let d = &self.entries[index];
        // Découpe de la grille : la fiche 42 (19, 131, 910, 312) suit le
        // décalage du panneau comme le reste de `19_021`.
        let Some(clip) = quest::origin(rows, 42, w) else {
            return;
        };
        let span = size(&rows[42]) * unit;
        market::set_clip(Some((
            (clip.x * unit.x) as i32,
            (clip.y * unit.y) as i32,
            span.x as i32,
            span.y as i32,
        )));
        for (i, idx) in [
            (39, index.checked_sub(1)),
            (40, Some(index)),
            (41, Some(index + 1)),
        ] {
            let Some(entry) = idx.and_then(|j| self.entries.get(j)) else {
                continue;
            };
            let Some(at) = quest::origin(rows, i, w) else {
                continue;
            };
            let root = at + (size(&rows[i]) * 0.5).floor() + vec2(self.offset, 0.);
            let delta = root - xy(&rows[5]);
            paint(5, root);
            if let Some(name) = lang.get(&entry.loc_name) {
                label(
                    2,
                    name,
                    top_center(&rows[19]) + delta,
                    size(&rows[19]).x,
                    false,
                )
            }
            if let Some(desc) = lang.get(&entry.loc_desc) {
                let face = Font::new(
                    Atlas {
                        id: 2,
                        header: &screen.font_header,
                    },
                    screen.mapping.as_deref(),
                    &screen.advances,
                    hud.space,
                    hud.line_height,
                );
                let scale = (size(&rows[20]).x / face.line_width(desc)).min(1.);
                text_layer(
                    screen,
                    view,
                    &screen.font_atlas,
                    &face,
                    desc,
                    top_center(&rows[20]) + delta + vec2(0., baseline(&screen.font_header, scale)),
                    scale,
                );
            }
            let shift = if entry.animals.len() == 3 { 75. } else { 0. };
            for (j, key) in entry.animals.iter().enumerate() {
                let column = if j == 3 { -1. } else { j as f32 };
                let offset = delta + vec2(column * (xy(&rows[7]).x - xy(&rows[6]).x) - shift, 0.);
                paint(6 + j, xy(&rows[6 + j]) + delta - vec2(shift, 0.));
                if let Some(name) = lang.get(&self.models[key].loc_key) {
                    label(
                        6,
                        name,
                        top_center(&rows[21]) + offset,
                        size(&rows[21]).x,
                        true,
                    )
                }
                if let Some(pic) = self.pictures.get(key) {
                    pic.draw(screen, view, center(&rows[23]) + offset)
                }
            }
        }
        market::set_clip(None);
        for (i, text) in [
            (
                43,
                lang.get("MarketCollectionReward_Reward").map(str::to_owned),
            ),
            (49, coin_price::amount(lang, d.reward.into())),
            (50, coin_price::amount(lang, d.acorns().into())),
        ] {
            if let (Some(at), Some(value)) = (quest::origin(rows, i, w), text) {
                label(2, &value, at + size(&rows[i]) * 0.5, size(&rows[i]).x, true)
            }
        }
        for (i, id, frame) in [(51, 0, 0), (52, 4, 84)] {
            if let Some(at) = quest::origin(rows, i, w) {
                self.sheets[&id].draw(frame, at * unit, unit * 0.5)
            }
        }
        titres_et_baguettes!();
    }
}
#[test]
fn seuil_et_bornes_du_defilement() {
    assert_eq!(target(0, 3, 0., 756.), 0);
    assert_eq!(target(0, 3, 500., 756.), 0);
    assert_eq!(target(1, 3, -377., 756.), 1);
    assert_eq!(target(1, 3, -379., 756.), 2);
    assert_eq!(target(1, 3, 378., 756.), 0);
    assert_eq!(target(2, 3, -500., 756.), 2);
}

/// `61cda4` : la quantité `x%i` n'est imprimée que pour plus d'un objet et
/// hors habitat (test `UI+0x1068[slot] > 1` puis `item+0x30 != 0`).
#[test]
fn la_quantite_n_apparait_qu_au_dela_d_un_objet_hors_habitat() {
    assert_eq!(quantity_label(1, Some(2)), None);
    assert_eq!(quantity_label(0, Some(2)), None);
    assert_eq!(quantity_label(2, Some(2)), Some("x2".to_owned()));
    assert_eq!(quantity_label(12, Some(1)), Some("x12".to_owned()));
    assert_eq!(quantity_label(2, Some(0)), None);
    assert_eq!(quantity_label(2, None), None);
}

/// Les 12 slots de `19_013` : labels `10 + 3k`, ancres `11 + 3k`, boutons
/// `12 + 3k`, sur deux rangées de six colonnes (research/71 §6).
#[test]
fn les_douze_slots_de_l_inventaire_suivent_la_table() {
    let mut rows = Vec::new();
    for i in 0..60i16 {
        // label (type 7), ancre et bouton (type 1) portent seuls l'indice.
        rows.push(match i {
            10..=45 => {
                let k = (i - 10) / 3;
                let column = k % 6;
                let x = [-51, 145, 341, 537, 733, 929][column as usize];
                let y = if k < 2 || k % 2 == 0 { 246 } else { 473 };
                vec![7, i, x, y, 11, 1, 1, 1, 0, 0, 0, 1, 0, 0, 1, 50]
            }
            _ => vec![
                1, i, 0, 0, 25, 200, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 100, 0, 1, 0, 0, 0, 0, 1, 0,
                0, 0, 0, 0,
            ],
        });
    }
    let one = vec![-51i16, 145, 341, 537, 733, 929];
    for k in 0..SLOT_COUNT {
        let at = slot_origin(&rows, SLOT_LABELS + 3 * k).unwrap();
        assert_eq!(at.x, f32::from(one[k % 6]));
        // Deux rangées : slots 0 et 1 à gauche, puis une colonne par slot.
        let expected_y = if k < 2 || k % 2 == 0 { 246. } else { 473. };
        assert_eq!(at.y, expected_y);
    }
    // Le slot 2 est bien le premier objet (`00494a90`).
    assert_eq!(SLOT_START, 2);
    // Aucune fiche de slot ne porte de drapeau d'ancrage `005536bc`.
    assert_eq!(rows[SLOT_LABELS][10], 0);
    assert_eq!(rows[SLOT_LABELS + 33][10], 0);
}

/// La grille suit le panneau : décalage `x·W/960 − x` de l'ancre 482.
#[test]
fn le_decalage_de_la_grille_suit_le_cadre() {
    let rows: Vec<Vec<i16>> = (0..60i16).map(|i| vec![1, i, 482, 0, 25, 0, 0]).collect();
    // 1280 × 720, 1920 × 1080 : largeur logique 1137, décalage 88.
    for w in [1137, 1024] {
        let expected = 482. * w as f32 / 960. - 482.;
        assert!((slot_shift(&rows, w) - expected).abs() < 0.01);
    }
    assert!((slot_shift(&rows, 1137) - 88.9).abs() < 0.1);
    // Fenêtre plus étroite que 960 : décalage négatif, la grille recule.
    assert!(slot_shift(&rows, 853) < 0.);
}
