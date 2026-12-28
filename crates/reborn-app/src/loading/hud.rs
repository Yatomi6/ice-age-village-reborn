//! Couche P0 seule, cas 0 de 006faf54. Voir research/79-hud-habitat.md.
//! Seules les fiches 52, 58, 79, 82, 107, 109, 110 et 113 sont dessinées.
//! La barre supérieure et la colonne d'actions du HUD complet dépendent de
//! `FUN_005e0850` et `FUN_005540c4` (état de sauvegarde non décodé, U005/U029) :
//! les ajouter ici serait un écran inventé.
use super::*;
use reborn_core::anim::{Timeline, DEFAULT_TICK_MS};

const POINTER: usize = 52; // 01673110[1], 006f6d24
const MESSAGE: &str = "TutorialsTutorial_1_Habitat_Tools";

pub(in crate::loading) struct Habitat {
    rows: Vec<Vec<i16>>,
    buttons: Sprite,
    portrait: Sprite,
    bubble: Sprite,
    labels: Labels,
    message: String,
    bubble_frame: usize,
    line_height: f32,
    space: f32,
}

struct Labels {
    header: BspriteHeader,
    texture: Texture2D,
    advances: Vec<f32>,
    texts: [String; 2],
}

fn check_panel(rows: &[Vec<i16>]) -> Option<()> {
    for i in [52, 79, 107, 109, 110] {
        let row = rows.get(i)?;
        if row.first() != Some(&1) || row.len() != 30 || row[7] != -1 || row[28] != 0 {
            return None;
        }
    }
    for i in [58, 82, 113] {
        let row = rows.get(i)?;
        if row.first() != Some(&7) || row.len() != 16 || row[5] <= 0 || row[6] <= 0 {
            return None;
        }
    }
    (rows[52][26] == 8
        && rows[79][26] == 10
        && rows[107][26] == 1
        && rows[52][5] == 4
        && rows[79][5] == 4
        && rows[110][5] == 4
        && rows[107][5] == 2
        && rows[109][5] == 202
        && rows[58][11] == rows[52][1]
        && rows[82][10] == 10
        && rows[109][27] == rows[107][1]
        && rows[110][27] == rows[107][1]
        && rows[113][11] == rows[107][1])
        .then_some(())
}

// 005536bc, repère paysage standard, panneau au repos.
fn position(rows: &[Vec<i16>], i: usize, width: i32) -> Vec2 {
    let row = &rows[i];
    let x = i32::from(rows[107][2]);
    let dx = match i {
        52 | 58 => 0,
        79 | 82 => width - 960,
        _ => x * width / 960 - x,
    };
    vec2(f32::from(row[2]) + dx as f32, f32::from(row[3]))
}

fn metrics(header: &BspriteHeader) -> Option<(f32, f32)> {
    let frame = header.frames.first()?;
    if frame.fmodule_count < 3 {
        return None;
    }
    let start = usize::from(frame.first_fmodule);
    let marks = header.fmodules.get(start..start + 3)?;
    Some((
        f32::from(marks[2].y) - f32::from(marks[0].y),
        f32::from(
            header
                .fmodules
                .get(header.frames.get(2)?.first_fmodule as usize)?
                .x,
        ),
    ))
}

// 0078eb3c, 0079207c et 00791230. Les deux troncatures sont distinctes.
fn baseline(header: &BspriteHeader, scale: f32) -> f32 {
    let i = header.frames[0].first_fmodule as usize;
    let y = i32::from(header.fmodules[i].y);
    let half = (i32::from(header.fmodules[i + 1].y) - y) >> 1;
    (-y as f32 * scale).trunc() - (half as f32 * scale).trunc()
}

fn validate(text: &str, font: &Font<'_>, header: &BspriteHeader) -> Option<()> {
    for c in text.chars() {
        let f = header.frames.get(font.glyph(c)?)?;
        if f.fmodule_count == 0 || header.fmodules.get(f.first_fmodule as usize)?.module != 0 {
            return None;
        }
    }
    Some(())
}

fn text_layer(
    screen: &LoadingScreen,
    view: Viewport,
    texture: &Texture2D,
    font: &Font<'_>,
    text: &str,
    center: Vec2,
    scale: f32,
) {
    for (delta, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., [1.; 3], 1.)] {
        let mut item = loading_text(font, text, (center + Vec2::splat(delta)).to_array());
        item.scale = [scale; 2];
        item.effect.alpha = alpha;
        screen.paint(&compose(view, &[item]), tint, texture);
    }
}

impl Habitat {
    pub(in crate::loading) fn load(
        cache: &Path,
        index: u8,
        lang: &LoadedLang,
        header: &BspriteHeader,
        mapping: &[Option<u32>],
        advances: &[f32],
    ) -> Option<Self> {
        if index >= 5 {
            return None;
        }
        let rows = records(&std::fs::read(cache.join("blobs/19_000.bin")).ok()?)?;
        check_panel(&rows)?;
        let (line_height, space) = metrics(header)?;
        let font = Font::new(
            Atlas { id: 2, header },
            Some(mapping),
            advances,
            space,
            line_height,
        );
        let raw = lang.get(MESSAGE)?;
        validate(raw, &font, header)?;
        let message = wrap(raw, rows[113][5] as f32, &font)?;
        let bubble_frame = if message.lines().count() < 2 { 99 } else { 98 };
        let portrait = Sprite::load(cache, rows[107][5], &[usize::try_from(rows[107][6]).ok()?])?;
        let bubble = Sprite::load(cache, rows[109][5], &[bubble_frame])?;
        let hud = load_header(cache, "24_004")?;
        let anim = *hud.anims.get(POINTER)?;
        Timeline::new(anim, &hud.aframes, hud.frames.len(), DEFAULT_TICK_MS)?;
        let start = anim.first_aframe as usize;
        let mut frames = Vec::new();
        for af in hud.aframes.get(start..start + anim.aframe_count as usize)? {
            if af.flags & 0x3c != 0 {
                return None;
            }
            frames.push(aframe_index(af));
        }
        for i in [52, 79, 110] {
            frames.push(usize::try_from(rows[i][6]).ok()?);
        }
        let buttons = Sprite::load(cache, rows[79][5], &frames)?;
        let header = load_header(cache, "1_005")?;
        let texture = load_font_texture(&cache.join("textures/1_005.png"), &header)?;
        let (advances, _) = font_metrics(&header);
        let texts = [
            lang.get("MessageHUD_Quest")?.to_owned(),
            lang.get("MessageHUD_Tools")?.to_owned(),
        ];
        let labels = Labels {
            header,
            texture,
            advances,
            texts,
        };
        let font = labels.font()?;
        for text in &labels.texts {
            if !text.is_ascii() {
                return None;
            }
            validate(text, &font, &labels.header)?;
        }
        Some(Self {
            rows,
            buttons,
            portrait,
            bubble,
            labels,
            message,
            bubble_frame,
            line_height,
            space,
        })
    }

    pub(in crate::loading) fn draw(&self, screen: &LoadingScreen, size: [u32; 2], elapsed: u64) {
        if size[0].min(size[1]) < LOW_PROFILE_EDGE {
            return;
        }
        let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
        let Some(view) = Viewport::new([w, 640], size) else {
            return;
        };
        let unit = vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT);
        let pos = |i| position(&self.rows, i, w as i32);
        let center =
            |i: usize| pos(i) + vec2((self.rows[i][5] >> 1) as f32, (self.rows[i][6] >> 1) as f32);
        let frame = |i: usize| self.rows[i][6] as usize;
        let Some(labels) = self.labels.font() else {
            return;
        };
        for ((button, label), text) in [(52, 58), (79, 82)].into_iter().zip(&self.labels.texts) {
            self.buttons.draw(frame(button), pos(button) * unit, unit);
            let scale = (self.rows[label][5] as f32 / labels.line_width(text)).min(1.);
            text_layer(
                screen,
                view,
                &self.labels.texture,
                &labels,
                text,
                center(label) + vec2(0., baseline(&self.labels.header, scale)),
                scale,
            );
        }
        self.portrait.draw(frame(107), pos(107) * unit, unit);
        self.bubble
            .draw(self.bubble_frame, pos(109) * unit, unit * HD);
        self.buttons.draw(frame(110), pos(110) * unit, unit);
        let font = Font::new(
            Atlas {
                id: 2,
                header: &screen.font_header,
            },
            screen.mapping.as_deref(),
            &screen.advances,
            self.space,
            self.line_height,
        );
        let origin = center(113) + vec2(0., baseline(&screen.font_header, 1.))
            - vec2(
                0.,
                (self.message.lines().count() - 1) as f32 * self.line_height / 2.,
            );
        text_layer(
            screen,
            view,
            &screen.font_atlas,
            &font,
            &self.message,
            origin,
            1.,
        );
        let h = &self.buttons.header;
        if let Some(t) = Timeline::new(
            h.anims[POINTER],
            &h.aframes,
            h.frames.len(),
            DEFAULT_TICK_MS,
        ) {
            let pose = t.sample(elapsed, 0);
            let (origin, flags) =
                pose.placement((pos(79) - vec2(0., 50.)).to_array(), [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                self.buttons
                    .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
            }
        }
    }
}

impl Labels {
    fn font(&self) -> Option<Font<'_>> {
        let (height, space) = metrics(&self.header)?;
        Some(Font::new(
            Atlas {
                id: 2,
                header: &self.header,
            },
            None,
            &self.advances,
            space,
            height,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchors_preserve_margins_and_parent_offset() {
        let mut rows = vec![vec![0; 4]; 114];
        rows[107][2] = 120;
        rows[109][2] = 300;
        rows[79][2] = 810;
        assert_eq!(position(&rows, 52, 1200).x, 0.);
        assert_eq!(position(&rows, 79, 1200).x, 1050.);
        assert_eq!(position(&rows, 109, 1200).x, 330.);
        assert!(check_panel(&rows).is_none());
        assert!(check_panel(&[]).is_none());
    }
}
