//! Kung Fu Scrat : accueil (P48 `19_048`), partie jouable, HUD et résultat.
//!
//! Textes : clés `.LANG` `Minigame_KungFuScrat_*` / `MessageContextButton-`
//! `MinigameKungFuScrat`. Réglages : `21_000` (ids `0x73`, `0x77..`, `0xa4..`,
//! `0x2be..`). Poissons : `21_001` `ani_piranha` et `ani_spikyfish` (voir
//! `research/281-kung-fu-scrat.md`). Le décor 3D de la piscine et les planches
//! `30_002`, `40_000`, `40_003` ne sont pas décodés / présents dans le cache :
//! le fond est un aplat de diagnostic, consigné dans `UNKNOWNS.md`.

use super::*;
use reborn_core::kung_fu::{KungFuConfig, KungFuGame, KungFuMode, KungFuState};
use reborn_formats::tables::parse_indexed_floats;
use std::collections::{BTreeMap, BTreeSet, HashMap};

// 0053f910 cas 1 : teinte de palette 1 des libellés bleus (nom et soldes).
const LABEL_TINT: [f32; 3] = [34. / 255., 150. / 255., 201. / 255.];
// Fiche 23/45 : icônes de jeton (24_000 f136) et de gland (24_000 f181).
// Icône inline du coût `\[119]` : même atlas, frame 119 (P6).

pub(in crate::loading) struct Ctx<'a> {
    pub cache: &'a Path,
    pub lang: &'a LoadedLang,
    pub font_header: &'a BspriteHeader,
    pub font_atlas: &'a Texture2D,
    pub mapping: Option<&'a [Option<u32>]>,
    pub advances: &'a [f32],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Home,
    Playing,
    Result,
    Jackpot,
}

struct PanelArt {
    rows: Vec<Vec<i16>>,
    sprites: HashMap<i16, intro::Sprite>,
}

#[allow(clippy::chunks_exact_to_as_chunks)]
fn parse_rows(raw: &[u8]) -> Option<Vec<Vec<i16>>> {
    let mut rows = Vec::new();
    let mut bytes = raw;
    while !bytes.is_empty() {
        let n = usize::try_from(i16::from_le_bytes(bytes.get(8..10)?.try_into().ok()?)).ok()?;
        let (row, rest) = bytes.split_at_checked(2 * (5 + n))?;
        rows.push(
            row.chunks_exact(2)
                .map(|p| i16::from_le_bytes([p[0], p[1]]))
                .collect::<Vec<_>>(),
        );
        bytes = rest;
    }
    Some(rows)
}

fn load_panel(cache: &Path, name: &str) -> Option<PanelArt> {
    let raw = std::fs::read(cache.join(format!("blobs/{name}.bin"))).ok()?;
    let rows = parse_rows(&raw)?;
    let mut frames: BTreeMap<i16, BTreeSet<usize>> = BTreeMap::new();
    for row in &rows {
        if row.first() == Some(&1) {
            frames.entry(row[5]).or_default().insert(row[6] as usize);
        }
    }
    let mut sprites = HashMap::new();
    for (id, set) in frames {
        let list: Vec<usize> = set.into_iter().collect();
        if let Some(sprite) = intro::Sprite::load(cache, id, &list) {
            sprites.insert(id, sprite);
        }
    }
    Some(PanelArt { rows, sprites })
}

struct ResultInfo {
    score: u64,
    hits: i64,
    max_combo: i64,
    state: KungFuState,
    new_record: bool,
    practice: bool,
}

pub(in crate::loading) struct Screen {
    phase: Phase,
    config: KungFuConfig,
    home: Option<PanelArt>,
    result_panel: Option<PanelArt>,
    piranha: Option<intro::Sprite>,
    spikey: Option<intro::Sprite>,
    sloth: Option<intro::Sprite>,
    game: Option<KungFuGame>,
    result: Option<ResultInfo>,
    press: Option<Vec2>,
    last_ms: u64,
    flash: Option<(String, u64)>,
    jackpot_ms: u64,
    error: Option<String>,
}

impl Screen {
    pub(in crate::loading) fn load(ctx: &Ctx<'_>) -> Option<Self> {
        let pairs: Vec<(u32, f32)> = std::fs::read(ctx.cache.join("tables/21_000.bin"))
            .ok()
            .and_then(|data| parse_indexed_floats(&data))
            .map(|list| list.into_iter().map(|v| (v.index, v.value)).collect())
            .unwrap_or_default();
        let config = KungFuConfig::from_pairs(pairs);
        let missing = config.missing_required();
        let home = load_panel(ctx.cache, "19_048");
        // P69 = nouvel écran de record (`research/64`).
        let result_panel = load_panel(ctx.cache, "19_069");
        let piranha = intro::Sprite::animal(ctx.cache, 101);
        let spikey = intro::Sprite::animal(ctx.cache, 109);
        // Fiche 16 : personnage `ani_sloth2` (21_001, v12c 101 → 48_001,
        // anim 66, premier aframe → frame 278, bounds -22,-70,42,84).
        let sloth = intro::Sprite::animal(ctx.cache, 101);
        Some(Self {
            phase: Phase::Home,
            config,
            home,
            result_panel,
            piranha,
            spikey,
            sloth,
            game: None,
            result: None,
            press: None,
            last_ms: 0,
            flash: None,
            jackpot_ms: 0,
            error: (!missing.is_empty()).then(|| {
                let ids: Vec<String> = missing.iter().map(|id| format!("0x{id:x}")).collect();
                format!("Réglages 21_000 manquants : {}", ids.join(", "))
            }),
        })
    }

    fn font<'a>(ctx: &'a Ctx<'a>) -> Option<(Font<'a>, f32)> {
        let (line_height, space) = intro::hud::metrics(ctx.font_header)?;
        Some((
            Font::new(
                Atlas {
                    id: 2,
                    header: ctx.font_header,
                },
                ctx.mapping,
                ctx.advances,
                space,
                line_height,
            ),
            line_height,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn text(
        ctx: &Ctx<'_>,
        view: Viewport,
        font: &Font<'_>,
        line_height: f32,
        text: &str,
        center: Vec2,
        scale: f32,
        tint: Color,
    ) {
        let baseline = line_height * 0.35;
        let mut item = Item::new(
            Content::Text(font, text, Align::Center),
            (center + vec2(0., baseline)).to_array(),
        );
        item.scale = [scale; 2];
        for draw in compose(view, &[item]) {
            if draw.texture != 2 {
                continue;
            }
            draw_texture_ex(
                ctx.font_atlas,
                draw.destination.origin[0],
                draw.destination.origin[1],
                Color::new(
                    tint.r * (draw.alpha),
                    tint.g * (draw.alpha),
                    tint.b * (draw.alpha),
                    1.,
                ),
                DrawTextureParams {
                    dest_size: Some(vec2(
                        draw.destination.size[0],
                        draw.destination.size[1],
                    )),
                    source: Some(Rect::new(
                        draw.source.origin[0],
                        draw.source.origin[1],
                        draw.source.size[0],
                        draw.source.size[1],
                    )),
                    ..Default::default()
                },
            );
        }
    }

    fn row_rect(art: &PanelArt, row: usize, w: i32) -> Option<Rect> {
        let r = art.rows.get(row)?;
        let pos = home_row_pos(art, row, w);
        if r[0] == 1 {
            let sprite = art.sprites.get(&r[5])?;
            sprite.bounds(r[6] as usize, pos)
        } else {
            Some(Rect::new(
                pos.x,
                pos.y,
                f32::from(r[5]),
                f32::from(r[6]),
            ))
        }
    }

    fn hits(art: &PanelArt, row: usize, p: Vec2, w: i32) -> bool {
        Self::row_rect(art, row, w).is_some_and(|r| {
            r.x <= p.x && p.x <= r.x + r.w && r.y <= p.y && p.y <= r.y + r.h
        })
    }

    fn start_game(
        &mut self,
        _ctx: &Ctx<'_>,
        hud: &mut intro::hud::Habitat,
        mode: KungFuMode,
        now_ms: u64,
    ) {
        if let Some(err) = &self.error {
            eprintln!("Kung Fu Scrat indisponible : {err}");
            return;
        }
        if mode == KungFuMode::Token {
            let today = (now_ms / 86_400_000) as u32;
            if !hud.charge_kung_fu_token(today) {
                self.error = Some("Jetons insuffisants".to_owned());
                return;
            }
        }
        let seed = (now_ms as u32) ^ 0x006a_3608;
        let level = hud.level();
        self.game = Some(KungFuGame::new(mode, self.config.clone(), seed, level));
        self.phase = Phase::Playing;
        self.result = None;
        self.last_ms = now_ms;
        eprintln!(
            "Kung Fu Scrat : partie {:?} lancée (jetons {}, record {}).",
            mode,
            hud.token_balance(),
            hud.kung_fu_record()
        );
    }

    pub(in crate::loading) fn update(
        &mut self,
        _ctx: &Ctx<'_>,
        hud: &mut intro::hud::Habitat,
        now_ms: u64,
    ) {
        if self.phase != Phase::Playing {
            return;
        }
        let dt = if self.last_ms == 0 {
            0
        } else {
            now_ms.saturating_sub(self.last_ms).min(100)
        };
        self.last_ms = now_ms;
        let Some(game) = self.game.as_mut() else {
            return;
        };
        game.step_ms(dt);
        if game.state != KungFuState::Playing {
            let mode = game.mode;
            let state = game.state;
            let score = game.score.max(0) as u64;
            let hits = game.hits;
            let max_combo = game.max_combo;
            let record = hud.kung_fu_record();
            let (best, new_record) = game.finish(hud.level(), record);
            if mode == KungFuMode::Token && new_record {
                hud.set_kung_fu_record(best);
            }
            let practice = mode == KungFuMode::Practice;
            if game.jackpot {
                self.jackpot_ms = 6000;
                self.phase = Phase::Jackpot;
            } else {
                self.phase = Phase::Result;
            }
            self.result = Some(ResultInfo {
                score,
                hits,
                max_combo,
                state,
                new_record: !practice && new_record,
                practice,
            });
            eprintln!(
                "Kung Fu Scrat : fin {:?}, score {} (record {}, nouveau {}).",
                state, score, best, new_record
            );
        }
    }

    pub(in crate::loading) fn release_at(
        &mut self,
        ctx: &Ctx<'_>,
        hud: &mut intro::hud::Habitat,
        w: i32,
        p: Vec2,
        now_ms: u64,
    ) -> bool {
        match self.phase {
            Phase::Home => {
                if let Some(home) = &self.home {
                    if Self::hits(home, 18, p, w) {
                        self.start_game(ctx, hud, KungFuMode::Token, now_ms);
                        return true;
                    }
                    if Self::hits(home, 20, p, w) {
                        self.start_game(ctx, hud, KungFuMode::Practice, now_ms);
                        return true;
                    }
                    if Self::hits(home, 6, p, w) {
                        return false;
                    }
                }
                true
            }
            Phase::Playing => {
                let from = self.press.take().unwrap_or(p);
                if let Some(game) = self.game.as_mut() {
                    let hit = game.strike(from.x, from.y, p.x, p.y);
                    if hit {
                        let msg = if game.combo > 1 {
                            ctx.lang
                                .get("Minigame_KungFuScrat_HUD_Combo")
                                .map(|s| s.replace("%d", &game.combo.to_string()))
                                .unwrap_or_default()
                        } else {
                            ctx.lang
                                .get("Minigame_KungFuScrat_HUD_Hit")
                                .unwrap_or("HIT")
                                .to_owned()
                        };
                        self.flash = Some((msg, now_ms));
                    } else if game.state == KungFuState::Lost {
                        self.flash = Some((
                            ctx.lang
                                .get("Minigame_KungFuScrat_HUD_Miss")
                                .unwrap_or("MISS")
                                .to_owned(),
                            now_ms,
                        ));
                    }
                }
                true
            }
            Phase::Jackpot => {
                self.jackpot_ms = 0;
                self.phase = Phase::Result;
                true
            }
            Phase::Result => {
                let close = self
                    .result_panel
                    .as_ref()
                    .is_none_or(|panel| Self::hits(panel, 4, p, w) || Self::hits(panel, 8, p, w));
                if close {
                    self.phase = Phase::Home;
                    self.game = None;
                    self.result = None;
                    self.last_ms = 0;
                    eprintln!("Kung Fu Scrat : retour au village (0049cf14).");
                }
                true
            }
        }
    }

    pub(in crate::loading) fn press_at(&mut self, p: Vec2) {
        if self.phase == Phase::Playing {
            self.press = Some(p);
        }
    }
}

fn row_center(rows: &[Vec<i16>], i: usize) -> Vec2 {
    rows.get(i).map_or(Vec2::ZERO, |r| {
        vec2(
            f32::from(r[2]) + f32::from(r[5]) * 0.5,
            f32::from(r[3]) + f32::from(r[6]) * 0.5,
        )
    })
}

// 005536bc : position horizontale d'une fiche de panneau.
// - enfant de la racine (`r[27]` / `r[11]` == `rows[0][1]`) : décalage
//   partagé `rows[0][2]*w/960 - rows[0][2]` ;
// - ancre propre (`r[26]` bit 0) : `x*w/960 - x` ;
// - bord droit (`r[26]` bit 1) : `w - 960`.
fn home_row_pos(art: &PanelArt, i: usize, w: i32) -> Vec2 {
    let rows = &art.rows;
    let root = &rows[0];
    let r = &rows[i];
    let x = i32::from(root[2]);
    let shared = (x * w / 960 - x) as f32;
    let own = (i32::from(r[2]) * w / 960 - i32::from(r[2])) as f32;
    let dx = match r[0] {
        1 => {
            if r.get(27).copied() == Some(root[1]) {
                shared
            } else if r[26] & 1 != 0 {
                own
            } else if r[26] & 2 != 0 {
                (w - 960) as f32
            } else {
                0.
            }
        }
        7 => {
            if r.get(11).copied() == Some(root[1]) {
                shared
            } else {
                0.
            }
        }
        _ => 0.,
    };
    vec2(f32::from(r[2]) + dx, f32::from(r[3]))
}

fn home_row_on_screen(art: &PanelArt, i: usize, w: i32) -> bool {
    let r = &art.rows[i];
    let pos = home_row_pos(art, i, w);
    let (x, width) = if r[0] == 1 {
        let Some(sprite) = art.sprites.get(&r[5]) else {
            return false;
        };
        let Some(rect) = sprite.bounds(r[6] as usize, pos) else {
            return false;
        };
        (rect.x, rect.w)
    } else if r[0] == 7 {
        (pos.x, f32::from(r[5]))
    } else {
        return false;
    };
    x + width > 0. && x < w as f32
}

// Ligne de base de la police `1_000` (0078eb3c).
fn font_baseline(header: &BspriteHeader, scale: f32) -> f32 {
    let i = header.frames[0].first_fmodule as usize;
    let y = i32::from(header.fmodules[i].y);
    let half = (i32::from(header.fmodules[i + 1].y) - y) >> 1;
    (-y as f32 * scale).trunc() - (half as f32 * scale).trunc()
}

fn draw_home_sprite(art: &PanelArt, i: usize, w: i32, unit: Vec2) {
    let r = &art.rows[i];
    let Some(sprite) = art.sprites.get(&r[5]) else {
        return;
    };
    // États observés sur la capture de référence : fiche 2, bouton fermer
    // rond `28_000` f70 sous l'anneau blanc f102 (la table porte f12, carré) ;
    // fiche 13, carte avec personnage `28_002` f104 (525×134, la table porte
    // f95, carte vide 446×104).
    let frame = match i {
        6 => 70,
        12 => 104,
        _ => r[6] as usize,
    };
    if sprite.header.frames.get(frame).and_then(|f| f.bounds).is_none() {
        return;
    }
    if sprite.header.frames.get(frame).and_then(|f| f.bounds).is_none() {
        return;
    }
    let pos = home_row_pos(art, i, w);
    // `r[28]` bit 0 : étirement horizontal du fond (w/960).
    let scale = if r[0] == 1 && r.get(28).is_some_and(|v| v & 1 != 0) {
        vec2(unit.x * w as f32 / 960., unit.y)
    } else {
        unit
    };
    sprite.draw(frame, pos * unit, scale);
}

/// Peint un texte à partir de son origine (ligne de base) et d'une texture
/// de police (1_000 ou 1_005).
fn paint_text(
    texture: &Texture2D,
    view: Viewport,
    font: &Font<'_>,
    text: &str,
    origin: Vec2,
    scale: f32,
    align: Align,
    tint: Color,
) {
    let mut item = Item::new(Content::Text(font, text, align), origin.to_array());
    item.scale = [scale; 2];
    for draw in compose(view, &[item]) {
        if draw.texture != 2 {
            continue;
        }
        draw_texture_ex(
            texture,
            draw.destination.origin[0],
            draw.destination.origin[1],
            Color::new(
                tint.r * draw.alpha,
                tint.g * draw.alpha,
                tint.b * draw.alpha,
                1.,
            ),
            DrawTextureParams {
                dest_size: Some(vec2(
                    draw.destination.size[0],
                    draw.destination.size[1],
                )),
                source: Some(Rect::new(
                    draw.source.origin[0],
                    draw.source.origin[1],
                    draw.source.size[0],
                    draw.source.size[1],
                )),
                ..Default::default()
            },
        );
    }
}

fn draw_panel(art: &PanelArt, unit: Vec2, tint: Option<Color>) {
    for (i, row) in art.rows.iter().enumerate() {
        if row.first() != Some(&1) {
            continue;
        }
        let _ = i;
        let Some(sprite) = art.sprites.get(&row[5]) else {
            continue;
        };
        let frame = row[6] as usize;
        if frame >= sprite.header.frames.len() {
            continue;
        }
        if sprite.header.frames[frame].bounds.is_some() {
            if let Some(tint) = tint {
                sprite.draw_tinted(
                    frame,
                    vec2(f32::from(row[2]), f32::from(row[3])) * unit,
                    unit,
                    tint,
                );
            } else {
                sprite.draw(
                    frame,
                    vec2(f32::from(row[2]), f32::from(row[3])) * unit,
                    unit,
                );
            }
        }
    }
}

impl Screen {
    pub(in crate::loading) fn draw(
        &mut self,
        ctx: &Ctx<'_>,
        hud: &intro::hud::Habitat,
        width: i32,
        unit: Vec2,
        size: [u32; 2],
        now_ms: u64,
    ) {
        let Some(viewport) = Viewport::new([width as u32, 640], size) else {
            return;
        };
        let Some((font, line_height)) = Self::font(ctx) else {
            return;
        };
        let white = Color::new(1., 1., 1., 1.);
        let get = |key: &str| ctx.lang.get(key).unwrap_or("");
        match self.phase {
            Phase::Home => {
                draw_rectangle(
                    0.,
                    0.,
                    width as f32 * unit.x,
                    640. * unit.y,
                    Color::from_rgba(22, 46, 70, 255),
                );
                if let Some(home) = &self.home {
                    let visible = |i: usize| {
                        let Some(r) = home.rows.get(i) else {
                            return false;
                        };
                        r[0] == 1
                            && r.get(10).copied().unwrap_or(0) != 0
                            && r.get(7).copied().unwrap_or(-1) == -1
                            && home_row_on_screen(home, i, width)
                    };
                    // Ordre : décor, croix, bordure, vignettes, carte ; neige
                    // (ligne 39) ; pilule des soldes (28_002 f200, 360×30,
                    // centrée sous les boutons et la carte) ; boutons et
                    // icônes de monnaie (23, 45) au-dessus.
                    for i in 0..13 {
                        if visible(i) {
                            draw_home_sprite(home, i, width, unit);
                        }
                    }
                    if visible(39) {
                        draw_home_sprite(home, 39, width, unit);
                    }
                    if let Some(pill) = home.sprites.get(&202) {
                        let center_x = home_row_pos(home, 12, width).x;
                        pill.draw(200, vec2(center_x, 602.) * unit, unit);
                    }
                    for i in 13..home.rows.len() {
                        if i != 39 && visible(i) {
                            draw_home_sprite(home, i, width, unit);
                        }
                    }
                    // Libellés de `19_048` : police `1_000` (`font_header`),
                    // comme le titre et le bouton de P6 ; bleu `LABEL_TINT`
                    // (palette 1, 0053f910) pour le nom et les soldes.
                    let (label_header, label_texture, label_font, label_height) = (
                        ctx.font_header,
                        ctx.font_atlas,
                        &font,
                        line_height,
                    );
                    let blue = Color::new(LABEL_TINT[0], LABEL_TINT[1], LABEL_TINT[2], 1.);
                    let label = |text: &str, box_w: f32, box_h: f32, center: Vec2, tint: Color| {
                        if text.is_empty() {
                            return;
                        }
                        let widest = text
                            .lines()
                            .map(|line| label_font.line_width(line))
                            .fold(0., f32::max);
                        let lines = text.lines().count().max(1) as f32;
                        let scale = (box_w / widest.max(1.))
                            .min(box_h / (lines * label_height))
                            .min(1.);
                        let origin = center
                            + vec2(
                                0.,
                                font_baseline(label_header, scale)
                                    - (lines - 1.) * label_height * scale * 0.5,
                            );
                        paint_text(
                            label_texture,
                            viewport,
                            &label_font,
                            text,
                            origin,
                            scale,
                            Align::Center,
                            tint,
                        );
                    };
                    for i in 0..home.rows.len() {
                        let r = &home.rows[i];
                        if r[0] != 7 || r.get(7).copied() != Some(1) {
                            continue;
                        }
                        if !home_row_on_screen(home, i, width) {
                            continue;
                        }
                        let pos = home_row_pos(home, i, width);
                        let box_w = f32::from(r[5]);
                        let box_h = f32::from(r[6]);
                        let center = pos + vec2(box_w * 0.5, box_h * 0.5);
                        match i {
                            // Fiche 16 : personnage `ani_sloth2`, frame 278.
                            16 => {
                                if let Some(sloth) = &self.sloth {
                                    if let Some(b) =
                                        sloth.header.frames.get(278).and_then(|f| f.bounds)
                                    {
                                        let local = vec2(
                                            f32::from(b.x) + f32::from(b.w) * 0.5,
                                            f32::from(b.y) + f32::from(b.h) * 0.5,
                                        );
                                        sloth.draw(278, (center - local) * unit, unit);
                                    }
                                }
                            }
                            13 => label(
                                get("Minigame_KungFuScrat_Tuto_Content1"),
                                box_w,
                                box_h,
                                center,
                                white,
                            ),
                            14 => label(
                                get("Minigame_KungFuScrat_Tuto_Content2"),
                                box_w,
                                box_h,
                                center,
                                white,
                            ),
                            17 => label(
                                get("ElementName_Ani_Sloth2"),
                                box_w,
                                box_h,
                                center,
                                blue,
                            ),
                            21 => label(
                                get("Minigame_KungFuScrat_Tuto_Practice"),
                                box_w,
                                box_h,
                                center,
                                white,
                            ),
                            24 => {
                                if let Some(text) = intro::hud::format_amount(
                                    ctx.lang,
                                    hud.token_balance(),
                                ) {
                                    label(&text, box_w, box_h, center, blue);
                                }
                            }
                            40 => {
                                if let Some(text) = hud
                                    .acorn_balance()
                                    .and_then(|v| intro::hud::format_amount(ctx.lang, v))
                                {
                                    label(&text, box_w, box_h, center, blue);
                                }
                            }
                            // Fiche 19 : `Play for %d \[119]` + icône inline
                            // 24_000 frame 119 (coût : 1 jeton, research/281).
                            19 => {
                                let text = get("Minigame_KungFuScrat_Tuto_PayToken")
                                    .replace("%d", "1");
                                let Some((prefix, rest)) = text.split_once("\\[") else {
                                    label(&text, box_w, box_h, center, white);
                                    continue;
                                };
                                let Some((number, tail)) = rest.split_once(']') else {
                                    label(&text, box_w, box_h, center, white);
                                    continue;
                                };
                                let Some(icon) = number.parse::<usize>().ok() else {
                                    label(&text, box_w, box_h, center, white);
                                    continue;
                                };
                                let Some(icons) = home.sprites.get(&0) else {
                                    label(&text, box_w, box_h, center, white);
                                    continue;
                                };
                                let Some(b) =
                                    icons.header.frames.get(icon).and_then(|f| f.bounds)
                                else {
                                    label(&text, box_w, box_h, center, white);
                                    continue;
                                };
                                let lead = label_font.line_width(prefix);
                                let tail_w = label_font.line_width(tail);
                                let advance = f32::from(b.w);
                                let width_total = lead + advance + tail_w;
                                let scale = (box_w / width_total.max(1.))
                                    .min(box_h / label_height)
                                    .min(1.);
                                let origin = vec2(center.x - width_total * scale * 0.5, center.y);
                                let baseline_y =
                                    origin.y + font_baseline(label_header, scale);
                                if !prefix.is_empty() {
                                    paint_text(
                                        label_texture,
                                        viewport,
                                        &label_font,
                                        prefix,
                                        vec2(origin.x, baseline_y),
                                        scale,
                                        Align::Left,
                                        white,
                                    );
                                }
                                let pen = origin.x + lead * scale;
                                icons.draw(
                                    icon,
                                    vec2(
                                        pen - f32::from(b.x) * scale,
                                        center.y
                                            - (f32::from(b.y) + f32::from(b.h) * 0.5) * scale,
                                    ) * unit,
                                    unit * scale,
                                );
                                if !tail.is_empty() {
                                    paint_text(
                                        label_texture,
                                        viewport,
                                        &label_font,
                                        tail,
                                        vec2(pen + advance * scale, baseline_y),
                                        scale,
                                        Align::Left,
                                        white,
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                    if let Some(err) = &self.error {
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            err,
                            vec2(480., 600.),
                            1.,
                            Color::new(1., 0.4, 0.4, 1.),
                        );
                    }
                } else {
                    Self::text(
                        ctx,
                        viewport,
                        &font,
                        line_height,
                        "Panneau 19_048 indisponible",
                        vec2(480., 320.),
                        1.,
                        white,
                    );
                }
            }
            Phase::Playing => {
                draw_rectangle(
                    0.,
                    0.,
                    width as f32 * unit.x,
                    640. * unit.y,
                    Color::from_rgba(10, 52, 92, 255),
                );
                // Zone de jeu logique 960 × 640.
                if let Some(game) = &self.game {
                    for fish in &game.fish {
                        let sprite = if fish.kind == 2 {
                            self.spikey.as_ref()
                        } else {
                            self.piranha.as_ref()
                        };
                        if let Some(sprite) = sprite {
                            // `ani_piranha` / poissons à pointes (`21_001`).
                            sprite.draw(0, vec2(fish.x - 60., fish.y - 60.) * unit, unit * 1.2);
                        } else {
                            draw_circle(
                                fish.x * unit.x,
                                fish.y * unit.y,
                                24. * unit.x,
                                Color::from_rgba(200, 222, 240, 255),
                            );
                        }
                    }
                    let score = get("Minigame_KungFuScrat_HUD_Score")
                        .replace("%d", &game.score.to_string());
                    Self::text(
                        ctx,
                        viewport,
                        &font,
                        line_height,
                        &score,
                        vec2(480., 40.),
                        1.4,
                        white,
                    );
                    let time = get("Minigame_KungFuScrat_HUD_Time")
                        .replace("%s", &game.time_left.to_string());
                    Self::text(
                        ctx,
                        viewport,
                        &font,
                        line_height,
                        &time,
                        vec2(860., 40.),
                        1.2,
                        white,
                    );
                    if game.combo > 1 {
                        let combo = get("Minigame_KungFuScrat_HUD_Combo")
                            .replace("%d", &game.combo.to_string());
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            &combo,
                            vec2(100., 40.),
                            1.2,
                            Color::new(1., 0.85, 0.3, 1.),
                        );
                    }
                    if let Some((flash, at)) = &self.flash {
                        if now_ms.saturating_sub(*at) < 700 {
                            Self::text(
                                ctx,
                                viewport,
                                &font,
                                line_height,
                                flash,
                                vec2(480., 300.),
                                1.5,
                                Color::new(1., 0.9, 0.4, 1.),
                            );
                        }
                    }
                }
            }
            Phase::Jackpot => {
                draw_rectangle(
                    0.,
                    0.,
                    width as f32 * unit.x,
                    640. * unit.y,
                    Color::from_rgba(12, 32, 58, 255),
                );
                let title = get("Minigame_KungFuScrat_Jackpot_Title");
                let content = get("Minigame_KungFuScrat_Jackpot_Content");
                let button = get("Minigame_KungFuScrat_Jackpot_Button_Continue");
                Self::text(
                    ctx,
                    viewport,
                    &font,
                    line_height * 1.4,
                    title,
                    vec2(480., 260.),
                    2.,
                    Color::new(1., 0.85, 0.25, 1.),
                );
                Self::text(
                    ctx,
                    viewport,
                    &font,
                    line_height,
                    content,
                    vec2(480., 340.),
                    1.,
                    white,
                );
                Self::text(
                    ctx,
                    viewport,
                    &font,
                    line_height,
                    &format!("{button} ({} ms)", self.jackpot_ms),
                    vec2(480., 500.),
                    1.2,
                    white,
                );
            }
            Phase::Result => {
                draw_rectangle(
                    0.,
                    0.,
                    width as f32 * unit.x,
                    640. * unit.y,
                    Color::from_rgba(18, 38, 62, 255),
                );
                if let Some(info) = self.result.as_ref() {
                    if let Some(panel) = &self.result_panel {
                        draw_panel(panel, unit, None);
                        let rows = &panel.rows;
                        let title = if info.new_record {
                            get("Minigame_KungFuScrat_NewHighScoreTitle")
                        } else {
                            get("Minigame_KungFuScrat_Win_Title")
                        };
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            title,
                            vec2(501., 195.),
                            1.05,
                            white,
                        );
                        let lines = [
                            (5usize, "Minigame_KungFuScrat_Win_Content1", info.hits.to_string()),
                            (
                                7,
                                "Minigame_KungFuScrat_Win_Content2",
                                info.max_combo.to_string(),
                            ),
                            (
                                9,
                                "Minigame_KungFuScrat_Win_Content3",
                                info.score.to_string(),
                            ),
                        ];
                        for (i, (_, key, value)) in lines.into_iter().enumerate() {
                            let text = format!("{} {}", get(key), value);
                            Self::text(
                                ctx,
                                viewport,
                                &font,
                                line_height,
                                &text,
                                vec2(501., 228. + 27. * i as f32),
                                0.75,
                                white,
                            );
                        }
                        let subtitle = if info.practice {
                            get("Minigame_KungFuScrat_Reward_Practice")
                        } else {
                            get("Minigame_KungFuScrat_Win_Subtitle2")
                        };
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            subtitle,
                            row_center(rows, 13),
                            1.1,
                            Color::new(1., 0.9, 0.5, 1.),
                        );
                        let continue_text = get("Minigame_KungFuScrat_Win_Button_Continue");
                        let later = get("Minigame_KungFuScrat_Lose_Button_Later");
                        let retry = get("Minigame_KungFuScrat_Lose_Button_Rertry");
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            continue_text,
                            row_center(rows, 5),
                            0.8,
                            white,
                        );
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            retry,
                            row_center(rows, 7),
                            0.8,
                            white,
                        );
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            later,
                            row_center(rows, 9),
                            0.8,
                            white,
                        );
                    } else {
                        let title = if info.state == KungFuState::Won {
                            get("Minigame_KungFuScrat_Win_Title")
                        } else {
                            get("Minigame_KungFuScrat_Lose_Button_Rertry")
                        };
                        let score = get("Minigame_KungFuScrat_HUD_Score")
                            .replace("%d", &info.score.to_string());
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            title,
                            vec2(480., 240.),
                            1.6,
                            white,
                        );
                        Self::text(
                            ctx,
                            viewport,
                            &font,
                            line_height,
                            &score,
                            vec2(480., 320.),
                            1.4,
                            white,
                        );
                    }
                }
            }
        }
    }
}

#[test]
#[ignore = "cache privé et écran virtuel"]
fn kung_fu_capture() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let root = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let family = screen.projection.as_ref().unwrap().family().unwrap();
        if let Some(hud) = screen.preview.as_mut() {
            hud.test_exhausted(family);
        }
        let size = [screen_width() as u32, screen_height() as u32];
        let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as i32;
        let unit = vec2(size[0] as f32 / width as f32, size[1] as f32 / REFERENCE_HEIGHT);
        let ctx = Ctx {
            cache: screen.cache.as_deref().unwrap(),
            lang: &screen.lang,
            font_header: &screen.font_header,
            font_atlas: &screen.font_atlas,
            mapping: screen.mapping.as_deref(),
            advances: &screen.advances,
        };
        let mut kf = Screen::load(&ctx).unwrap();
        next_frame().await;
        clear_background(Color::from_rgba(18, 22, 28, 255));
        kf.draw(&ctx, screen.preview.as_ref().unwrap(), width, unit, size, 1000);
        get_screen_data().export_png(&format!("{root}/accueil.png"));
        next_frame().await;
        kf.phase = Phase::Playing;
        let mut game = KungFuGame::new(KungFuMode::Token, kf.config.clone(), 1, 6);
        game.score = 1500;
        game.combo = 3;
        game.fish = vec![
            reborn_core::kung_fu::Fish {
                kind: 1,
                x: 300.,
                y: 260.,
                vx: 0.,
                vy: 0.,
            },
            reborn_core::kung_fu::Fish {
                kind: 2,
                x: 620.,
                y: 360.,
                vx: 0.,
                vy: 0.,
            },
            reborn_core::kung_fu::Fish {
                kind: 3,
                x: 480.,
                y: 180.,
                vx: 0.,
                vy: 0.,
            },
        ];
        kf.game = Some(game);
        kf.flash = Some(("x3".into(), 900));
        clear_background(Color::from_rgba(18, 22, 28, 255));
        kf.draw(&ctx, screen.preview.as_ref().unwrap(), width, unit, size, 1000);
        get_screen_data().export_png(&format!("{root}/partie.png"));
        next_frame().await;
        kf.phase = Phase::Result;
        kf.result = Some(ResultInfo {
            score: 1500,
            hits: 4,
            max_combo: 3,
            state: KungFuState::Won,
            new_record: true,
            practice: false,
        });
        clear_background(Color::from_rgba(18, 22, 28, 255));
        kf.draw(&ctx, screen.preview.as_ref().unwrap(), width, unit, size, 1200);
        get_screen_data().export_png(&format!("{root}/resultat.png"));
        next_frame().await;
    });
}
