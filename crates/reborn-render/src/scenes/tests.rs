use super::*;
use crate::Hud;
use Screen::*;

#[test]
fn nested_lists_share_edges_and_clip_boxes() {
    let root = Node::Row(vec![
        Node::Column(vec![]),
        Node::Column(vec![
            Node::Text("first".into()),
            Node::button("second", Action::Back).at(Rect {
                origin: [-10., 10.],
                size: [50., 500.],
            }),
        ]),
    ]);
    let mut scene = Scene::new(Help, root);
    assert_eq!(
        scene.elements()[0].rect,
        Rect {
            origin: [469., 0.],
            size: [469., 261.]
        }
    );
    assert_eq!(
        scene.elements()[1].rect,
        Rect {
            origin: [469., 271.],
            size: [40., 251.]
        }
    );
    assert_eq!(
        scene.click([469., 271.], Scene::REFERENCE),
        Some(&Action::Back)
    );
    assert_eq!(scene.click([509., 271.], Scene::REFERENCE), None);
    assert_eq!(scene.click([469., 522.], Scene::REFERENCE), None);
}

#[test]
fn empty_or_invalid_boxes_never_receive_focus() {
    let mut scene = Scene::new(
        Loading,
        Node::Panel(
            [0., -1., f32::NAN, f32::INFINITY]
                .map(|w| {
                    Node::button("invalid", Action::Back).at(Rect {
                        origin: [0.; 2],
                        size: [w, 1.],
                    })
                })
                .into(),
        ),
    );
    scene.cycle(false);
    scene.cycle(true);
    assert_eq!(scene.focus(), None);
    assert_eq!(scene.activate(), None);
    assert_eq!(scene.elements().len(), 1);
}

#[test]
fn hud_uses_projected_capture_and_topmost_button() {
    let mut scene = Village.scene();
    let window = [1876, 522];
    for (hud, screen) in [
        (Hud::TopBar, VillageStatus),
        (Hud::Goals, Quests),
        (Hud::Stuff, Shop),
        (Hud::Vip, Vip),
    ] {
        let [x, y] = hud.rect().center();
        assert_eq!(
            scene.click([2. * x, y], window),
            Some(&Action::Open(screen))
        );
        assert_eq!(scene.elements()[scene.focus().unwrap()].rect, hud.rect());
    }
    assert_eq!(scene.click([0.; 2], [0, 10]), None);
    assert_eq!(scene.click([f32::NAN, 0.], window), None);
    assert_eq!(scene.activate(), Some(&Action::Open(Vip)));
}

#[test]
fn disabled_button_blocks_underlying_and_focus_wraps() {
    let mut scene = Scene::new(
        Nursery,
        Node::Panel(vec![Node::button("under", Action::Back), Nursery.layout()]),
    );
    assert_eq!(scene.click([469., 261.], Scene::REFERENCE), None);
    let initial = scene.focus();
    scene.cycle(false);
    assert_eq!(scene.activate(), Some(&Action::Command("slot-0".into())));
    scene.cycle(false);
    assert_eq!(scene.activate(), Some(&Action::Back));
    scene.cycle(false);
    assert_eq!(scene.focus(), initial);
    scene.cycle(true);
    scene.cycle(true);
    assert_eq!(scene.activate(), Some(&Action::Command("slot-0".into())));
}

#[test]
fn navigation_preserves_focus_and_delegates_commands() {
    let mut nav = Navigation::new(Title.scene());
    assert!(!nav.back());
    let action = nav.current().activate().unwrap().clone();
    nav.dispatch(action);
    nav.current_mut().cycle(true);
    let action = nav.current().activate().unwrap().clone();
    assert_eq!(action, Action::Open(Shop));
    nav.dispatch(action.clone());
    assert_eq!(nav.current().screen, Shop);
    assert_eq!(
        nav.dispatch(Action::Command("item".into())),
        Some("item".into())
    );
    nav.dispatch(Action::Back);
    assert_eq!(nav.current().activate(), Some(&action));
    assert!(nav.back());
    assert_eq!(nav.current().screen, Title);
    assert!(!nav.back());
}

#[test]
fn reversible_layers_and_instant_replacement() {
    let mut nav = Navigation::new(Village.scene());
    let t = Transition::PANEL;
    nav.open(Collections.scene());
    assert_eq!(nav.layers(t, 0)[0].0.screen, Village);
    let sample = nav.layers(t, 110);
    assert_eq!(sample.len(), 2);
    assert_eq!(sample[1].1, t.sample(110, true));
    assert_eq!(nav.layers(t, u64::MAX).len(), 1);
    nav.back();
    assert_eq!(nav.layers(t, 0)[0].0.screen, Collections);
    assert_eq!(nav.layers(t, 110)[1].1, t.sample(110, false));
    assert_eq!(nav.layers(t, t.duration_ms)[0].0.screen, Village);
    nav.open(Achievements.scene());
    let cut = Transition {
        duration_ms: 0,
        ..t
    };
    assert_eq!(nav.layers(cut, 0)[0].0.screen, Achievements);
}

#[test]
fn every_screen_has_distinct_stable_interactive_svg() {
    let mut outputs = std::collections::BTreeSet::new();
    for screen in Screen::ALL {
        let scene = screen.scene();
        let svg = scene.to_svg();
        assert_eq!(svg, screen.scene().to_svg());
        assert!(svg.contains(r#"viewBox="0 0 938 522""#));
        assert!(svg.contains(&format!(r#"data-screen="{screen:?}""#)));
        assert_eq!(svg.matches("data-kind=").count(), scene.elements().len());
        assert_eq!(svg.matches(r#"data-focus="true""#).count(), 1);
        assert!(scene.activate().is_some());
        assert!(svg.ends_with("</svg>\n"));
        assert!(outputs.insert(svg));
    }
}

#[test]
fn svg_escapes_keys_and_tracks_focus() {
    let key = "é<&>\u{0}\n\"'";
    let mut scene = Scene::new(
        Help,
        Node::Column(vec![
            Node::Text(key.into()),
            Node::Sprite(key.into()),
            Node::button(key, Action::Back),
            Node::button("other", Action::Back),
        ]),
    );
    let before = scene.to_svg();
    assert_eq!(
        before.matches("é&lt;&amp;&gt;�&#10;&quot;&apos;").count(),
        3
    );
    scene.cycle(false);
    assert_ne!(before, scene.to_svg());
    scene.cycle(true);
    assert_eq!(before, scene.to_svg());
}

#[test]
fn transition_svg_matches_endpoints_and_midpoint() {
    let t = Transition::PANEL;
    let mut nav = Navigation::new(Village.scene());
    nav.open(Collections.scene());
    assert_eq!(nav.to_svg(t, 0), Village.scene().to_svg());
    assert_eq!(nav.to_svg(t, 220), Collections.scene().to_svg());
    let mid = nav.to_svg(t, 110);
    assert!(mid.contains(r#"opacity="0.75" transform="translate(0 10)""#));
    nav.back();
    assert_eq!(nav.to_svg(t, 110), mid);
    assert_eq!(nav.to_svg(t, 220), Village.scene().to_svg());
}
