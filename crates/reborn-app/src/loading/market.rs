//! Contrôle isolé P19, branche sans défilement. Voir research/81.
use super::*;
use std::cell::Cell;

pub(super) struct Market {
    rows: Vec<Vec<i16>>,
    layers: Vec<(usize, Sprite, usize)>,
    press: Cell<Option<Vec2>>,
}

impl Market {
    pub(super) fn load(cache: &Path, _lang: &LoadedLang) -> Option<Self> {
        let rows = records(&std::fs::read(cache.join("blobs/19_019.bin")).ok()?)?;
        let mut layers = Vec::new();
        let base = rows.first()?;
        if base.len() != 30 || base[1] != 95 || base[26] != 5 {
            return None;
        }
        let clip = rows.get(143)?;
        if clip.len() != 16 || clip[0] != 7 || clip[5] <= 0 || clip[6] <= 0 {
            return None;
        }
        for i in [4, 5, 172, 32, 34] {
            let r = rows.get(i)?;
            if r.len() != 30 || r[0] != 1 || r[27] != base[1] || r[7] != -1 {
                return None;
            }
            let frame = usize::try_from(r[6]).ok()?;
            layers.push((i, Sprite::load(cache, r[5], &[frame])?, frame));
        }
        // P19 static elements are sourced from 19_019. The former 19_013
        // overlay was the unrelated P13 inventory/collection panel.
        Some(Self {
            rows,
            layers,
            press: Cell::new(None),
        })
    }
    fn pos(&self, i: usize, w: i32) -> Vec2 {
        let x = i32::from(self.rows[0][2]);
        let row = &self.rows[i];
        let offset = if matches!(i, 32 | 34) { 50. } else { 0. };
        vec2(
            f32::from(row[2]) + (x * w / 960 - x) as f32,
            f32::from(row[3]) + offset,
        )
    }
    fn hit(&self, p: Vec2, w: i32) -> bool {
        let clip = &self.rows[143];
        let q = p - self.pos(143, w);
        if q.x < 0. || q.y < 0. || q.x > clip[5] as f32 || q.y > clip[6] as f32 {
            return false;
        }
        let Some((_, sprite, frame)) = self.layers.iter().find(|l| l.0 == 34) else {
            return false;
        };
        let Some(b) = sprite.header.frames[*frame].bounds else {
            return false;
        };
        let d = p - self.pos(34, w) - vec2(b.x as f32, b.y as f32);
        d.x >= 0. && d.y >= 0. && d.x <= b.w as f32 && d.y <= b.h as f32
    }
    pub(super) fn release(&self, p: Vec2, w: i32) -> bool {
        self.press.take() == Some(p) && self.hit(p, w)
    }
    pub(super) fn draw(
        &self,
        _screen: &LoadingScreen,
        buttons: &Sprite,
        unit: Vec2,
        w: i32,
        ms: u64,
        _view: Viewport,
    ) {
        // P19 shell and target card: table 19_019 (research/81, /83).
        let p = Vec2::from(mouse_position()) / unit;
        if is_mouse_button_pressed(MouseButton::Left) {
            self.press.set(self.hit(p, w).then_some(p));
        } else if self.press.get() != Some(p) {
            self.press.set(None);
        }
        for (i, sprite, frame) in &self.layers {
            sprite.draw(*frame, self.pos(*i, w) * unit, unit);
        }
        let h = &buttons.header;
        if let Some(t) = Timeline::new(h.anims[51], &h.aframes, h.frames.len(), DEFAULT_TICK_MS) {
            let pose = t.sample(ms, 0);
            let source = self.pos(32, w) - vec2(0., 50.) + vec2(15., 100.);
            let (origin, flags) = pose.placement(source.to_array(), [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                buttons.draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
            }
        }
    }
}
