//! P19, branche animal disponible, profil latin sans bonus. research/98-b6.
use super::*;

const FLIP: usize = 2;
const ICONS: [usize; 3] = [186, 188, 187];

#[derive(Default, Clone, Copy)]
pub(super) struct Face {
    pub(super) back: bool,
    started: Option<u64>,
}

impl Face {
    pub(super) fn turn(&mut self, now: u64) {
        if self.started.is_none() {
            self.started = Some(now);
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.started.is_some()
    }

    fn elapsed(&mut self, now: u64, duration: u64) -> Option<u64> {
        let elapsed = now.saturating_sub(self.started?);
        if elapsed < duration {
            return Some(elapsed);
        }
        self.started = None;
        self.back = !self.back;
        None
    }
}

pub(in super::super) struct Info {
    state: Cell<Face>,
    icons: std::rc::Rc<Sprite>,
    lines: [String; 3],
}

fn duration(lang: &LoadedLang, ms: u32) -> Option<String> {
    let seconds = ms / 1000;
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        Some(format!("{h}:{m:02}:{s:02}"))
    } else if m > 0 {
        Some(format!("{m}:{s:02}"))
    } else {
        let key = if s < 2 {
            "GameTimeShortSecond"
        } else {
            "GameTimeShortSeconds"
        };
        Some(format!("{s:02} {}", lang.get(key)?))
    }
}

impl Info {
    pub(super) fn reset(&self) {
        self.state.set(Face::default())
    }
    pub(super) fn assets(cache: &Path, frames: &mut Vec<usize>) -> Option<std::rc::Rc<Sprite>> {
        let h = load_header(cache, "28_001")?;
        let a = *h.anims.get(FLIP)?;
        Timeline::new(a, &h.aframes, h.frames.len(), DEFAULT_TICK_MS)?;
        let start = usize::from(a.first_aframe);
        for step in h.aframes.get(start..start + usize::from(a.aframe_count))? {
            frames.push(aframe_index(step));
        }
        Some(std::rc::Rc::new(Sprite::load(cache, 0, &ICONS)?))
    }
    pub(super) fn load(
        icons: std::rc::Rc<Sprite>,
        model: &reborn_formats::tables::ElementDef,
        lang: &LoadedLang,
    ) -> Option<Self> {
        Some(Self {
            state: Cell::default(),
            icons,
            lines: [
                coin_price::amount(lang, model.ints[4].into())?,
                coin_price::amount(lang, model.ints[5].into())?,
                duration(lang, model.ints[0])?,
            ],
        })
    }

    pub(in super::super) fn validate(
        &self,
        labels: &Labels,
        mapping: &[Option<u32>],
    ) -> Option<()> {
        let font = labels.font_with_map(Some(mapping))?;
        for line in &self.lines {
            validate(line, &font, &labels.header)?;
        }
        Some(())
    }

    pub(super) fn turn(&self, now: u64) {
        let mut state = self.state.take();
        state.turn(now);
        self.state.set(state);
    }

    pub(super) fn back(&self) -> bool {
        self.state.get().back
    }
    pub(super) fn busy(&self) -> bool {
        self.state.get().busy()
    }

    pub(super) fn animate(&self, sprite: &Sprite, anchor: Vec2, unit: Vec2, ms: u64) -> bool {
        let h = &sprite.header;
        let Some(t) = Timeline::new(h.anims[FLIP], &h.aframes, h.frames.len(), DEFAULT_TICK_MS)
        else {
            return false;
        };
        let mut state = self.state.get();
        let elapsed = state.elapsed(ms, t.cycle_ms());
        self.state.set(state);
        let Some(elapsed) = elapsed else { return false };
        let pose = t.sample(elapsed, 1);
        let (origin, flags) = pose.placement(anchor.to_array(), [1.; 2], 1., 0);
        if let Some(frame) = pose.frame {
            sprite.draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
        }
        true
    }

    pub(super) fn draw(
        &self,
        screen: &LoadingScreen,
        labels: &Labels,
        view: Viewport,
        unit: Vec2,
        center: Vec2,
        width: i16,
    ) {
        let Some(font) = labels.font_with_map(screen.mapping.as_deref()) else {
            return;
        };
        let span = width - 20;
        for ((frame, text), dy) in ICONS.into_iter().zip(&self.lines).zip([-10., 20., 50.]) {
            self.icons.draw(
                frame,
                (center + vec2(-f32::from(span / 2), dy)) * unit,
                unit,
            );
            let pen = center
                + vec2(
                    5. - f32::from(span / 4),
                    dy - 10. + baseline(&labels.header, 1.),
                );
            let label = Item::new(Content::Text(&font, text, Align::Left), pen.to_array());
            screen.paint(
                &compose(view, &[label]),
                [34. / 255., 150. / 255., 201. / 255.],
                &labels.texture,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_turn_per_release_even_when_busy() {
        let mut face = Face::default();
        face.turn(5);
        face.turn(7);
        assert_eq!(face.elapsed(9, 5), Some(4));
        assert!(!face.back);
        assert_eq!(face.elapsed(10, 5), None);
        assert!(face.back);
        face.turn(11);
        face.elapsed(16, 5);
        assert!(!face.back);
        assert!(!face.busy());
    }
    #[test]
    fn short_timer_uses_localization_only_below_one_minute() {
        let lang = LoadedLang {
            entries: vec![("GameTimeShortSeconds".into(), "unit".into())],
        };
        assert_eq!(duration(&lang, 1999), None);
        assert_eq!(duration(&lang, 2999).as_deref(), Some("02 unit"));
        assert_eq!(duration(&lang, 60000).as_deref(), Some("1:00"));
        assert_eq!(duration(&lang, 3600000).as_deref(), Some("1:00:00"));
    }
}
