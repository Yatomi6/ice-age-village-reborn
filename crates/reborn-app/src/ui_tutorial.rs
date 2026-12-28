//! Reborn tutorial overlay.
//!
//! This module owns tutorial presentation and input only. It deliberately
//! does not guess an original step order or persist format for
//! `IceAgeFirstAction`; neither is established by a reversible source.

use super::ui_text::paragraph;
use macroquad::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TutorialKind {
    Village,
    KungFuScrat,
    SidEggRescue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TutorialStep {
    pub title_key: &'static str,
    pub body_keys: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TutorialAction {
    Next,
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TutorialState {
    kind: Option<TutorialKind>,
    steps: Vec<TutorialStep>,
    step: usize,
    completed: bool,
    press: Option<(TutorialAction, [u32; 2])>,
}

impl Default for TutorialState {
    fn default() -> Self {
        Self {
            kind: None,
            steps: Vec::new(),
            step: 0,
            completed: false,
            press: None,
        }
    }
}

impl TutorialState {
    pub fn first_session(lang: &HashMap<String, String>, restored: bool) -> Self {
        if restored {
            Self::default()
        } else {
            Self::start_village(lang)
        }
    }

    pub fn start_village(lang: &HashMap<String, String>) -> Self {
        let step = TutorialStep {
            title_key: "TutorialsTutorial_1_Habitat_Intro_Title",
            body_keys: &["TutorialsTutorial_1_Habitat_Intro"],
        };
        Self::with_step(TutorialKind::Village, step, lang)
    }

    pub fn start_kung_fu_scrat(lang: &HashMap<String, String>) -> Self {
        let step = TutorialStep {
            title_key: "Minigame_KungFuScrat_Tuto_Title",
            body_keys: &[
                "Minigame_KungFuScrat_Tuto_Content1",
                "Minigame_KungFuScrat_Tuto_Content2",
                "Minigame_KungFuScrat_Tuto_Content3",
            ],
        };
        Self::with_step(TutorialKind::KungFuScrat, step, lang)
    }

    pub fn start_sid_egg_rescue(lang: &HashMap<String, String>) -> Self {
        let step = TutorialStep {
            title_key: "TutorialsUP13_SidDiving_Popup1",
            body_keys: &[],
        };
        let mut state = Self::with_step(TutorialKind::SidEggRescue, step, lang);
        if state.steps.is_empty() {
            state.kind = None;
        }
        state
    }

    fn with_step(kind: TutorialKind, step: TutorialStep, lang: &HashMap<String, String>) -> Self {
        let available = localized(lang, step.title_key).is_some()
            || step.body_keys.iter().any(|key| localized(lang, key).is_some());
        let steps = if available { vec![step] } else { Vec::new() };
        Self {
            kind: if steps.is_empty() { None } else { Some(kind) },
            steps,
            step: 0,
            completed: false,
            press: None,
        }
    }

    pub fn is_active(&self) -> bool {
        !self.completed && self.kind.is_some() && self.step < self.steps.len()
    }

    pub fn kind(&self) -> Option<TutorialKind> {
        self.kind
    }

    pub fn current_step(&self) -> Option<&TutorialStep> {
        self.steps.get(self.step)
    }

    pub fn act(&mut self, action: TutorialAction) {
        if !self.is_active() {
            return;
        }
        match action {
            TutorialAction::Next => {
                if self.step + 1 < self.steps.len() {
                    self.step += 1;
                } else {
                    self.completed = true;
                }
            }
            TutorialAction::Close => {
                self.completed = true;
            }
        }
    }

    pub fn handle_input(&mut self) {
        if !self.is_active() {
            return;
        }
        if let Some(action) = tutorial_action_from_keys(
            is_key_pressed(KeyCode::Escape),
            is_key_pressed(KeyCode::Enter),
            is_key_pressed(KeyCode::Space),
            is_key_pressed(KeyCode::Right),
        ) {
            self.act(action);
            return;
        }

        let size = [screen_width(), screen_height()];
        let (x, y) = mouse_position();
        if touches().len() > 1 {
            self.press = None;
        } else if is_mouse_button_pressed(MouseButton::Left) {
            self.press = tutorial_action_from_mouse(size[0], size[1], x, y)
                .map(|a| (a, size.map(f32::to_bits)));
        } else if is_mouse_button_released(MouseButton::Left) {
            self.release(size, x, y);
        }
    }

    fn release(&mut self, size: [f32; 2], x: f32, y: f32) {
        if let Some((action, start)) = self.press.take() {
            if size.map(f32::to_bits) == start
                && tutorial_action_from_mouse(size[0], size[1], x, y) == Some(action)
            {
                self.act(action);
            }
        }
    }

    pub fn draw(
        &self,
        lang: &HashMap<String, String>,
        atlases: &[super::Atlas],
        font: Option<&super::RenderFont>,
    ) {
        if !self.is_active() {
            return;
        }
        let Some(step) = self.current_step() else {
            return;
        };
        let (w, h) = (screen_width(), screen_height());
        let Some(view) = super::screen_view(w, h) else {
            return;
        };
        let panel = panel_rect(w, h);
        let close = close_button_rect(w, h);
        let next = next_button_rect(w, h);
        let unit = panel.h;
        draw_rectangle(0., 0., w, h, Color::from_rgba(8, 18, 34, 170));
        super::ui_reborn::surface(panel, Color::from_rgba(15, 124, 186, 255), WHITE);
        let label = |text: &str, bounds: Rect, preferred: f32| {
            let safe = font.map_or_else(|| text.to_owned(), |f| super::renderable(text, f, lang));
            let measure = |s: &str| {
                font.map_or_else(|| measure_text(s, None, 32, 1.).width, |f| f.line_width(s))
            };
            let (scale, lines) = paragraph(&safe, bounds, preferred, &measure);
            let line = scale * 38.;
            let mut y = bounds.center().y - line * lines.len() as f32 * 0.5 + line * 0.75;
            for row in lines {
                if let Some(f) = font {
                    super::draw_label(
                        atlases,
                        &[],
                        view,
                        f,
                        &row,
                        [bounds.center().x, y],
                        scale,
                        WHITE,
                        super::Align::Center,
                    );
                } else {
                    draw_text_ex(
                        &row,
                        bounds.center().x - measure(&row) * scale * 0.5,
                        y,
                        TextParams {
                            font_size: 32,
                            font_scale: scale,
                            color: WHITE,
                            ..Default::default()
                        },
                    );
                }
                y += line;
            }
        };
        if let Some(title) = localized(lang, step.title_key) {
            label(
                &title,
                Rect::new(
                    panel.x + panel.w * 0.13,
                    panel.y + unit * 0.05,
                    panel.w * 0.74,
                    unit * 0.24,
                ),
                unit / 440.,
            );
        }
        let body = step
            .body_keys
            .iter()
            .filter_map(|k| localized(lang, k))
            .collect::<Vec<_>>()
            .join("\n");
        label(
            &body,
            Rect::new(
                panel.x + panel.w * 0.07,
                panel.y + unit * 0.31,
                panel.w * 0.86,
                unit * 0.4,
            ),
            unit / 575.,
        );
        super::ui_reborn::surface(close, Color::from_rgba(212, 54, 42, 255), WHITE);
        let c = close.center();
        let r = close.w * 0.19;
        for sign in [-1., 1.] {
            draw_line(
                c.x - r,
                c.y - r * sign,
                c.x + r,
                c.y + r * sign,
                close.w * 0.09,
                WHITE,
            );
        }
        super::ui_reborn::surface(next, Color::from_rgba(65, 154, 8, 255), WHITE);
        let caption = localized(lang, "MainContinue").unwrap_or_else(|| "CONTINUE".to_owned());
        label(
            &caption,
            Rect::new(next.x + next.w * 0.07, next.y, next.w * 0.86, next.h),
            unit / 540.,
        );
    }
}

fn tutorial_action_from_keys(
    escape: bool,
    enter: bool,
    space: bool,
    right: bool,
) -> Option<TutorialAction> {
    if escape {
        Some(TutorialAction::Close)
    } else if enter || space || right {
        Some(TutorialAction::Next)
    } else {
        None
    }
}

fn tutorial_action_from_mouse(w: f32, h: f32, mx: f32, my: f32) -> Option<TutorialAction> {
    let point = Vec2::new(mx, my);
    if next_button_rect(w, h).contains(point) {
        Some(TutorialAction::Next)
    } else if close_button_rect(w, h).contains(point) {
        Some(TutorialAction::Close)
    } else {
        None
    }
}

fn localized(lang: &HashMap<String, String>, key: &str) -> Option<String> {
    lang.get(key)
        .and_then(|raw| super::format_lang(raw, lang, &[]))
        .filter(|text| !text.trim().is_empty())
}

fn panel_rect(w: f32, h: f32) -> Rect {
    let width = (w * 0.8).min(h * 1.1);
    Rect::new((w - width) * 0.5, h * 0.18, width, h * 0.64)
}
fn close_button_rect(w: f32, h: f32) -> Rect {
    let p = panel_rect(w, h);
    let size = (p.h * 0.106).min(p.w * 0.09);
    Rect::new(p.right() - size * 1.25, p.y + size * 0.25, size, size)
}
fn next_button_rect(w: f32, h: f32) -> Rect {
    let p = panel_rect(w, h);
    Rect::new(p.x + p.w * 0.3, p.y + p.h * 0.77, p.w * 0.4, p.h * 0.15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_keeps_text_and_actions_in_panel() {
        for (w, h) in [(938., 522.), (1168., 730.), (1280., 720.), (1024., 768.)] {
            let panel = panel_rect(w, h);
            for rect in [close_button_rect(w, h), next_button_rect(w, h)] {
                assert!(
                    panel.contains(rect.point())
                        && panel.contains(vec2(rect.right(), rect.bottom()))
                );
            }
            let measure = |s: &str| s.chars().count() as f32 * 20.;
            let bounds = next_button_rect(w, h);
            let (scale, lines) = paragraph(
                &format!("été {}\nfin", "x".repeat(90)),
                bounds,
                1.,
                &measure,
            );
            assert!(lines.iter().all(|l| measure(l) * scale <= bounds.w + 0.001));
            assert!(lines.len() as f32 * scale * 38. <= bounds.h + 0.001);
        }
    }

    fn lang(keys: &[&str]) -> HashMap<String, String> {
        keys.iter()
            .map(|key| ((*key).to_string(), format!("text-{key}")))
            .collect()
    }

    #[test]
    fn village_tutorial_starts_only_when_sourced() {
        let empty = lang(&[]);
        assert!(!TutorialState::start_village(&empty).is_active());

        let source = lang(&["TutorialsTutorial_1_Habitat_Intro"]);
        let tutorial = TutorialState::start_village(&source);
        assert!(tutorial.is_active());
        assert_eq!(tutorial.kind(), Some(TutorialKind::Village));
    }

    #[test]
    fn next_is_bounded_and_close_completes() {
        let source = lang(&["TutorialsTutorial_1_Habitat_Intro"]);
        let mut tutorial = TutorialState::start_village(&source);
        tutorial.act(TutorialAction::Next);
        assert!(!tutorial.is_active());

        let mut tutorial = TutorialState::start_village(&source);
        tutorial.act(TutorialAction::Next);
        tutorial.act(TutorialAction::Next);
        assert!(!tutorial.is_active());

        let mut tutorial = TutorialState::start_village(&source);
        tutorial.act(TutorialAction::Close);
        assert!(!tutorial.is_active());
    }

    #[test]
    fn completed_never_restarts() {
        let source = lang(&["TutorialsTutorial_1_Habitat_Intro"]);
        let mut tutorial = TutorialState::start_village(&source);
        tutorial.act(TutorialAction::Close);
        let completed = tutorial.clone();
        assert!(!completed.is_active());
        tutorial.act(TutorialAction::Next);
        assert_eq!(tutorial, completed);
    }

    #[test]
    fn mini_game_first_screens_use_sourced_keys() {
        let kung = lang(&[
            "Minigame_KungFuScrat_Tuto_Title",
            "Minigame_KungFuScrat_Tuto_Content1",
        ]);
        assert!(TutorialState::start_kung_fu_scrat(&kung).is_active());

        let sid = lang(&["TutorialsUP13_SidDiving_Popup1"]);
        assert!(TutorialState::start_sid_egg_rescue(&sid).is_active());

        assert!(!TutorialState::start_kung_fu_scrat(&lang(&[])).is_active());
        assert!(!TutorialState::start_sid_egg_rescue(&lang(&[])).is_active());
    }

    #[test]
    fn next_and_close_hit_boxes_are_separate() {
        let next = next_button_rect(1280.0, 720.0);
        let close = close_button_rect(1280.0, 720.0);
        assert!(!next.overlaps(&close));
    }

    #[test]
    fn keyboard_and_mouse_actions_are_deterministic() {
        assert_eq!(
            tutorial_action_from_keys(false, true, false, false),
            Some(TutorialAction::Next)
        );
        assert_eq!(
            tutorial_action_from_keys(true, false, false, false),
            Some(TutorialAction::Close)
        );

        let next = next_button_rect(1280.0, 720.0);
        assert_eq!(
            tutorial_action_from_mouse(1280.0, 720.0, next.center().x, next.center().y,),
            Some(TutorialAction::Next)
        );
        let close = close_button_rect(1280.0, 720.0);
        assert_eq!(
            tutorial_action_from_mouse(1280.0, 720.0, close.center().x, close.center().y,),
            Some(TutorialAction::Close)
        );
        assert_eq!(tutorial_action_from_mouse(1280.0, 720.0, 20.0, 20.0), None);
    }

    #[test]
    fn restored_or_empty_intro_and_cancelled_press_do_not_advance() {
        let key = "TutorialsTutorial_1_Habitat_Intro";
        let mut source = lang(&[key]);
        assert!(!TutorialState::first_session(&source, true).is_active());
        let mut intro = TutorialState::first_session(&source, false);
        source.insert(key.into(), " ".into());
        assert!(!TutorialState::first_session(&source, false).is_active());
        for size in [[938., 522.], [1280., 720.], [1920., 720.]] {
            let p = next_button_rect(size[0], size[1]).center();
            intro.press = Some((TutorialAction::Next, [800., 600.].map(f32::to_bits)));
            intro.release(size, p.x, p.y);
            intro.press = Some((TutorialAction::Next, size.map(f32::to_bits)));
            intro.release(size, 0., 0.);
            assert!(intro.is_active());
        }
    }
}
