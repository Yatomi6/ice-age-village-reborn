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
impl Picture {
    fn load(cache: &Path, m: &ElementDef, size: Vec2) -> Option<Self> {
        let file = sprite_archive(m.v12c)?;
        let name = file.strip_suffix(".bin")?;
        let header = load_header(cache, name)?;
        let anim = header.anims.get(usize::from(m.v12e) + 2)?;
        if anim.aframe_count == 0 {
            return None;
        }
        let frame = aframe_index(header.aframes.get(anim.first_aframe as usize)?);
        let f = header.frames.get(frame)?;
        if f.rect_count < 2 {
            return None;
        }
        let start: usize = header.frames[..frame]
            .iter()
            .map(|f| usize::from(f.rect_count))
            .sum();
        let r = header.rects.get(start + 1)?;
        if r.w == 0 || r.h == 0 {
            return None;
        }
        let scale = (size.x / r.w as f32).min(size.y / r.h as f32).min(1.);
        let shift = vec2(
            market::axis_shift(r.x.into(), r.w.into()),
            market::axis_shift(r.y.into(), r.h.into()),
        ) * scale;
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

pub(super) struct Book {
    inventory: Rows,
    album: Rows,
    sheets: BTreeMap<i16, Sprite>,
    fonts: BTreeMap<usize, Labels>,
    entries: Vec<CollectionDef>,
    models: BTreeMap<String, ElementDef>,
    cache: std::path::PathBuf,
    pictures: BTreeMap<String, Picture>,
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
        let mut sheets = BTreeMap::new();
        for (id, indices) in frames {
            let Some(sprite) = market::load_sheet(cache, id, &indices) else {
                eprintln!("P13/P21 : planche {id}, frames {indices:?} indisponibles");
                return None;
            };
            sheets.insert(id, sprite);
        }
        let mut fonts = BTreeMap::new();
        for slot in [2, 3, 6] {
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
            current: None,
            last: None,
            offset: 0.,
        })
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
    pub(super) fn release(&mut self, p: Vec2, w: i32) -> bool {
        if let Some(i) = self.current.filter(|_| self.last.is_some()) {
            self.drag(p, w, false);
            let next = target(i, self.entries.len(), self.offset, self.step());
            self.last = None;
            self.offset = 0.;
            if next != i {
                self.select(Some(next))
            }
            return false;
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
            return true;
        }
        if hit(tab) {
            self.select(self.current.is_none().then_some(0))
        }
        false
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
        let static_rows = if album {
            &[1, 2, 3, 4, 32, 35, 36, 45, 46, 57][..]
        } else {
            &[1, 2, 48, 49, 50, 51, 52, 56, 57, 58][..]
        };
        for &i in static_rows {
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
        let Some(index) = self.current else { return };
        let d = &self.entries[index];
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
                label(2, name, center(&rows[19]) + delta, size(&rows[19]).x, false)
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
                    center(&rows[20]) + delta + vec2(0., baseline(&screen.font_header, scale)),
                    scale,
                );
            }
            let shift = if entry.animals.len() == 3 { 75. } else { 0. };
            for (j, key) in entry.animals.iter().enumerate() {
                let column = if j == 3 { -1. } else { j as f32 };
                let offset = delta + vec2(column * (xy(&rows[7]).x - xy(&rows[6]).x) - shift, 0.);
                paint(6 + j, xy(&rows[6 + j]) + delta - vec2(shift, 0.));
                if let Some(name) = lang.get(&self.models[key].loc_key) {
                    label(6, name, center(&rows[21]) + offset, size(&rows[21]).x, true)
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
