//! Client bindings for R5. Keep the R7 title prompt at 58% of the viewport.
use super::*;
use reborn_render::scenes::{Action, Node, Scene, Screen};

pub fn intro(loading: bool) -> Scene {
    let (screen, key, next) = if loading {
        (Screen::Loading, "MainMiscTapToCont", Screen::Title)
    } else {
        (Screen::Title, "MainContinue", Screen::Village)
    };
    Scene::new(screen, Node::button(key, Action::Open(next)))
}

pub fn pointer(scene: &mut Scene) -> Option<Action> {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    scene
        .click(
            mouse_position().into(),
            [screen_width() as u32, screen_height() as u32],
        )
        .cloned()
}

pub fn advance(scene: &mut Scene) -> Option<Screen> {
    let action = if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        scene.activate().cloned()
    } else {
        pointer(scene)
    };
    match action {
        Some(Action::Open(screen)) => Some(screen),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intro_accepts_taps_and_confirmation() {
        for (loading, next) in [(true, Screen::Title), (false, Screen::Village)] {
            let mut scene = intro(loading);
            let expected = Action::Open(next);
            assert_eq!(scene.activate(), Some(&expected));
            assert_eq!(scene.click([640., 418.], [1280, 720]), Some(&expected));
        }
    }
}
