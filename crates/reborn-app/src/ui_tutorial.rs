//! Reborn tutorial overlay.
//!
//! This module owns tutorial presentation and input only. It deliberately
//! does not guess an original step order or persist format for
//! `IceAgeFirstAction`; neither is established by a reversible source.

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
}

impl Default for TutorialState {
    fn default() -> Self {
        Self {
            kind: None,
            steps: Vec::new(),
            step: 0,
            completed: false,
        }
    }
}

impl TutorialState {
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
        let available = lang.contains_key(step.title_key)
            || step.body_keys.iter().any(|key| lang.contains_key(*key));
        let steps = if available { vec![step] } else { Vec::new() };
        Self {
            kind: if steps.is_empty() { None } else { Some(kind) },
            steps,
            step: 0,
            completed: false,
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
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if let Some(action) =
                tutorial_action_from_mouse(screen_width(), screen_height(), mx, my)
            {
                self.act(action);
            }
        }
    }

    pub fn draw(&self, lang: &HashMap<String, String>) {
        if !self.is_active() {
            return;
        }
        let w = screen_width();
        let h = screen_height();

        // Dim the village and block interaction while the tutorial is open.
        draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(8, 18, 34, 170));

        let panel = Rect::new(w * 0.22, h * 0.18, w * 0.56, h * 0.64);
        draw_rectangle(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            Color::from_rgba(41, 172, 255, 255),
        );
        draw_rectangle_lines(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            3.0,
            Color::from_rgba(14, 18, 18, 255),
        );

        if let Some(step) = self.current_step() {
            let title = localized(lang, step.title_key);
            if let Some(title) = title {
                draw_text(&title, panel.center().x, panel.y + 48.0, 30.0, WHITE);
            }

            let mut y = panel.y + 112.0;
            for key in step.body_keys {
                if let Some(text) = localized(lang, key) {
                    draw_multiline_text(&text, panel.x + 36.0, y, 22.0, WHITE);
                    y += 58.0;
                }
            }
        }

        let close = close_button_rect(w, h);
        draw_rectangle(
            close.x,
            close.y,
            close.w,
            close.h,
            Color::from_rgba(220, 55, 45, 255),
        );
        draw_text(
            "X",
            close.center().x - 8.0,
            close.center().y + 10.0,
            28.0,
            WHITE,
        );

        let next = next_button_rect(w, h);
        draw_rectangle(
            next.x,
            next.y,
            next.w,
            next.h,
            Color::from_rgba(87, 184, 0, 255),
        );
        let label = localized(lang, "MainContinue").unwrap_or_else(|| "CONTINUE".to_string());
        draw_text(
            &label,
            next.center().x - (label.len().min(12) as f32 * 7.0),
            next.center().y + 9.0,
            24.0,
            WHITE,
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

fn close_button_rect(w: f32, h: f32) -> Rect {
    Rect::new(w * 0.755, h * 0.145, w.min(h) * 0.055, w.min(h) * 0.055)
}

fn next_button_rect(w: f32, h: f32) -> Rect {
    Rect::new(w * 0.40, h * 0.70, w * 0.20, h * 0.075)
}

fn draw_multiline_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let max_chars = 58usize;
    let mut line = String::new();
    let mut yy = y;
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + word.len() + 1 > max_chars {
            draw_text(&line, x, yy, size, color);
            yy += size * 1.35;
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        draw_text(&line, x, yy, size, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
