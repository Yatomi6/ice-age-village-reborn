use super::*;
use reborn_formats::bsprite::{AFrame, Anim, Frame};

fn sprite() -> BspriteHeader {
    let frame = Frame {
        first_fmodule: 0,
        fmodule_count: 1,
        rect_count: 0,
        bounds: None,
        collision: None,
    };
    let step = AFrame {
        frame: 0,
        time: 1,
        x: 4,
        y: 2,
        flags: 1,
    };
    BspriteHeader {
        flags: 0,
        width: 16,
        height: 16,
        image_size: 0,
        tail_meta: 0,
        pixel_format: None,
        header_len: 0,
        rects: vec![],
        modules: vec![Module::Image {
            x: 2,
            y: 3,
            w: 5,
            h: 7,
        }],
        fmodules: vec![FModule {
            module: 0,
            x: 1,
            y: -1,
            flags: 0,
        }],
        frames: vec![frame; 6],
        anims: vec![Anim {
            first_aframe: 0,
            aframe_count: 2,
        }],
        aframes: vec![AFrame { frame: 99, ..step }, step],
    }
}

fn atlas(header: &BspriteHeader) -> Atlas<'_> {
    Atlas { id: 1, header }
}
fn view() -> Viewport {
    Viewport::new([938, 522], [938, 522]).unwrap()
}

#[test]
fn pose_gap_loop_hold_and_mirror() {
    let h = sprite();
    let sample = |elapsed_ms, plays| {
        let mut item = Item::new(
            Content::Animation {
                atlas: atlas(&h),
                index: 0,
                elapsed_ms,
                tick_ms: 10,
                plays,
            },
            [20., 30.],
        );
        item.scale = [2., 3.];
        compose(view(), &[item])
    };
    assert!(sample(9, 0).is_empty());
    assert!(sample(20, 0).is_empty());
    let last = sample(10, 0);
    assert_eq!(last, sample(u64::MAX, 1));
    assert_eq!(last[0].flags, 1);
    assert_eq!(
        last[0].destination,
        Rect {
            origin: [16., 33.],
            size: [10., 21.]
        }
    );
}

#[test]
fn layers_signed_depth_and_reverse_ties_keep_modules_together() {
    let mut h = sprite();
    h.modules.push(Module::Image {
        x: 8,
        y: 0,
        w: 1,
        h: 1,
    });
    h.fmodules.push(FModule {
        module: 1,
        ..h.fmodules[0]
    });
    h.frames[0].fmodule_count = 2;
    let item = |id, layer, depth| Item {
        layer,
        depth,
        ..Item::new(Content::Frame(Atlas { id, header: &h }, 0), [0.; 2])
    };
    let commands = compose(
        view(),
        &[item(1, 1, -1), item(2, 0, 1), item(3, 0, -1), item(4, 0, 1)],
    );
    assert_eq!(
        commands.iter().map(|d| d.texture).collect::<Vec<_>>(),
        [3, 3, 4, 4, 2, 2, 1, 1]
    );
    assert_eq!(commands[0].source.origin, [2., 3.]);
    assert_eq!(commands[1].source.origin, [8., 0.]);
}

#[test]
fn glyphs_first_match_exact_before_fold_and_centered_lines() {
    let h = sprite();
    let map = ['e', 'e', 'e', 'é', 'e', '?'].map(|c| Some(c as u32));
    let font = Font::new(atlas(&h), Some(&map), &[0., 0., 6., 8.], 2., 12.);
    assert_eq!(font.glyph('è'), Some(2));
    assert_eq!(font.glyph('é'), Some(3));
    assert_eq!(font.line_width("é e!"), 18.);
    let item = Item::new(Content::Text(&font, "é e!\r\nè", Align::Center), [20., 10.]);
    let commands = compose(view(), &[item]);
    assert_eq!(
        commands
            .iter()
            .map(|d| d.destination.origin)
            .collect::<Vec<_>>(),
        [[12., 9.], [22., 9.], [18., 21.]]
    );
}

#[test]
fn sequential_font_recovers_wrapped_module() {
    let mut h = sprite();
    h.frames.resize(1026, h.frames[0]);
    h.frames[1025].fmodule_count = 2;
    h.modules.resize(1025, Module::Marker { w: 0, h: 0 });
    h.modules.swap(0, 1024);
    h.fmodules.push(h.fmodules[0]);
    let mut map = vec![None; 1026];
    map[1025] = Some('λ' as u32);
    let font = Font::new(atlas(&h), Some(&map), &[], 1., 1.);
    let item = Item::new(Content::Text(&font, "λ", Align::Left), [0.; 2]);
    assert_eq!(compose(view(), &[item]).len(), 1);
}

#[test]
fn invalid_ranges_and_outside_source_are_skipped() {
    let mut h = sprite();
    h.frames[0].first_fmodule = u16::MAX;
    h.width = 6;
    let items = [0, 1, usize::MAX].map(|i| Item::new(Content::Frame(atlas(&h), i), [0.; 2]));
    assert!(compose(view(), &items).is_empty());
}

#[test]
fn slide_before_projection_and_rotation() {
    let mut h = sprite();
    h.fmodules[0].flags = 4;
    let mut item = Item::new(Content::Frame(atlas(&h), 0), [0.; 2]);
    item.effect = Effect {
        alpha: 0.75,
        offset: [0., 10.],
    };
    let draws = compose(Viewport::new([938, 522], [938, 522]).unwrap(), &[item]);
    assert_eq!(
        draws[0].destination,
        Rect {
            origin: [1., 9.],
            size: [7., 5.]
        }
    );
    assert_eq!(draws[0].alpha, 0.75);
}
