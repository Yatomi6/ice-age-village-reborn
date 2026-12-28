//! Deterministic SVG export for composed scenes. See research/42-rendu-svg.md.
//!
//! The exporter reads the same `Draw` commands as the client renderer. It adds
//! no dependency, no clock, no random value and no file access. Without texture
//! images, each draw becomes a coloured rectangle with geometry metadata. With
//! texture images supplied by the caller, the source sub-rectangle is clipped
//! and placed with the mirror and quarter-turn flags of the draw.

use super::{compose_traced, Align, Content, Draw, Item, Viewport};
use std::fmt::Write as _;

/// Optional image source for one texture handle.
#[derive(Clone, Copy)]
pub struct SvgTexture<'a> {
    pub id: u32,
    /// Reference for `<image href>` (file path or data URI), escaped on write.
    pub href: &'a str,
    /// Atlas pixel dimensions.
    pub size: [u32; 2],
}

/// Deterministic scene export settings.
#[derive(Clone, Copy)]
pub struct SvgOptions<'a> {
    /// Output window in pixels; also the viewBox size.
    pub window: [u32; 2],
    /// Opaque background colour, or `None` for transparency.
    pub background: Option<[u8; 3]>,
    /// Atlas images keyed by texture handle. Unmatched handles use rectangles.
    pub textures: &'a [SvgTexture<'a>],
}

impl<'a> SvgOptions<'a> {
    /// Transparent background and no embedded texture images.
    pub fn new(window: [u32; 2]) -> Self {
        Self {
            window,
            background: None,
            textures: &[],
        }
    }
}

/// Export pre-composed draw commands in painter order, without layer groups.
pub fn draws_to_svg(draws: &[Draw], options: SvgOptions<'_>) -> String {
    let visible: Vec<&Draw> = draws.iter().filter(|draw| finite_draw(draw)).collect();
    let mut out = String::new();
    push_header(&mut out, options);
    push_defs(&mut out, visible.iter().copied().enumerate(), options);
    out.push_str("<g class=\"draws\">\n");
    for (index, draw) in visible.iter().enumerate() {
        push_draw(&mut out, index, draw, options);
    }
    out.push_str("</g>\n</svg>\n");
    out
}

/// Export a composed scene with layer and item groups plus text metadata.
///
/// Draw order, skipping rules, poses, text metrics and transitions match
/// [`super::compose`]. A draw with non-finite geometry is omitted.
pub fn scene_to_svg(view: Viewport, items: &[Item<'_>], options: SvgOptions<'_>) -> String {
    let trace = compose_traced(view, items);
    let visible: Vec<(usize, &Draw)> = trace
        .iter()
        .filter(|entry| finite_draw(&entry.draw))
        .map(|entry| (entry.item, &entry.draw))
        .collect();

    let mut out = String::new();
    push_header(&mut out, options);
    push_defs(
        &mut out,
        visible
            .iter()
            .enumerate()
            .map(|(index, &(_, draw))| (index, draw)),
        options,
    );

    let mut open_layer: Option<i32> = None;
    let mut open_item: Option<usize> = None;
    for (index, &(item_index, draw)) in visible.iter().enumerate() {
        let item = &items[item_index];
        if open_layer != Some(item.layer) {
            if open_item.is_some() {
                out.push_str("</g>\n");
                open_item = None;
            }
            if open_layer.is_some() {
                out.push_str("</g>\n");
            }
            let _ = writeln!(out, "<g class=\"layer\" data-layer=\"{}\">", item.layer);
            open_layer = Some(item.layer);
        }
        if open_item != Some(item_index) {
            if open_item.is_some() {
                out.push_str("</g>\n");
            }
            push_item_open(&mut out, item_index, item);
            open_item = Some(item_index);
        }
        push_draw(&mut out, index, draw, options);
    }
    if open_item.is_some() {
        out.push_str("</g>\n");
    }
    if open_layer.is_some() {
        out.push_str("</g>\n");
    }
    out.push_str("</svg>\n");
    out
}

pub(crate) fn push_header(out: &mut String, options: SvgOptions<'_>) {
    let [width, height] = options.window;
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">"
    );
    out.push_str("<title>Ice Age Village: Reborn scene</title>\n");
    if let Some([red, green, blue]) = options.background {
        let _ = writeln!(
            out,
            "<rect id=\"background\" x=\"0\" y=\"0\" width=\"{width}\" height=\"{height}\" fill=\"#{red:02x}{green:02x}{blue:02x}\"/>"
        );
    }
}

fn push_defs<'a>(
    out: &mut String,
    draws: impl Iterator<Item = (usize, &'a Draw)>,
    options: SvgOptions<'a>,
) {
    let mut pending = String::new();
    for (index, draw) in draws {
        if texture_for(draw, options).is_some() {
            let [dx, dy] = draw.destination.origin;
            let [dw, dh] = draw.destination.size;
            let _ = writeln!(
                pending,
                "<clipPath id=\"clip-{index}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>",
                num(dx),
                num(dy),
                num(dw),
                num(dh)
            );
        }
    }
    if !pending.is_empty() {
        out.push_str("<defs>\n");
        out.push_str(&pending);
        out.push_str("</defs>\n");
    }
}

fn push_item_open(out: &mut String, item_index: usize, item: &Item<'_>) {
    let _ = write!(
        out,
        "<g class=\"item\" data-item=\"{item_index}\" data-layer=\"{}\" data-depth=\"{}\"",
        item.layer, item.depth
    );
    push_attr(
        out,
        "data-origin",
        &format!("{} {}", num(item.origin[0]), num(item.origin[1])),
    );
    push_attr(
        out,
        "data-scale",
        &format!("{} {}", num(item.scale[0]), num(item.scale[1])),
    );
    push_attr(out, "data-effect-alpha", &num(item.effect.alpha));
    push_attr(
        out,
        "data-effect-offset",
        &format!(
            "{} {}",
            num(item.effect.offset[0]),
            num(item.effect.offset[1])
        ),
    );
    match item.content {
        Content::Frame(_, frame) => {
            let _ = write!(out, " data-kind=\"frame\" data-frame=\"{frame}\"");
        }
        Content::Animation {
            index,
            elapsed_ms,
            tick_ms,
            plays,
            ..
        } => {
            let _ = write!(
                out,
                " data-kind=\"animation\" data-animation=\"{index}\" data-elapsed-ms=\"{elapsed_ms}\" data-tick-ms=\"{tick_ms}\" data-plays=\"{plays}\""
            );
        }
        Content::Text(_, string, align) => {
            let align = match align {
                Align::Left => "left",
                Align::Center => "center",
                Align::Right => "right",
            };
            let _ = write!(out, " data-kind=\"text\" data-align=\"{align}\"");
            push_attr(out, "data-string", string);
        }
    }
    out.push_str(">\n");
}

fn push_draw(out: &mut String, index: usize, draw: &Draw, options: SvgOptions<'_>) {
    let [sx, sy] = draw.source.origin;
    let [sw, sh] = draw.source.size;
    let [dx, dy] = draw.destination.origin;
    let [dw, dh] = draw.destination.size;
    let alpha = draw.alpha.clamp(0., 1.);
    let _ = write!(
        out,
        "<g class=\"draw\" data-index=\"{index}\" data-texture=\"{}\"",
        draw.texture
    );
    push_attr(
        out,
        "data-source",
        &format!("{} {} {} {}", num(sx), num(sy), num(sw), num(sh)),
    );
    push_attr(
        out,
        "data-destination",
        &format!("{} {} {} {}", num(dx), num(dy), num(dw), num(dh)),
    );
    let _ = write!(
        out,
        " data-flags=\"{}\" data-alpha=\"{}\" opacity=\"{}\">\n",
        draw.flags,
        num(draw.alpha),
        num(alpha)
    );
    if let Some(texture) = texture_for(draw, options) {
        let [a, b, c, d, e, f] = image_transform(draw);
        out.push_str("<image href=\"");
        push_escaped(out, texture.href);
        let _ = writeln!(
            out,
            "\" x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" clip-path=\"url(#clip-{index})\" transform=\"matrix({} {} {} {} {} {})\"/>",
            texture.size[0],
            texture.size[1],
            num(a),
            num(b),
            num(c),
            num(d),
            num(e),
            num(f)
        );
    } else {
        let [red, green, blue] = placeholder_color(draw.texture);
        let _ = writeln!(
            out,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#{red:02x}{green:02x}{blue:02x}\"/>",
            num(dx),
            num(dy),
            num(dw),
            num(dh)
        );
    }
    out.push_str("</g>\n");
}

fn texture_for<'a>(draw: &Draw, options: SvgOptions<'a>) -> Option<SvgTexture<'a>> {
    let [sw, sh] = draw.source.size;
    let [dw, dh] = draw.destination.size;
    if sw <= 0. || sh <= 0. || dw <= 0. || dh <= 0. {
        return None;
    }
    options
        .textures
        .iter()
        .copied()
        .find(|texture| texture.id == draw.texture && texture.size[0] > 0 && texture.size[1] > 0)
}

fn finite_draw(draw: &Draw) -> bool {
    draw.source
        .origin
        .into_iter()
        .chain(draw.source.size)
        .chain(draw.destination.origin)
        .chain(draw.destination.size)
        .chain([draw.alpha])
        .all(f32::is_finite)
}

/// Affine matrix `(a, b, c, d, e, f)` mapping atlas pixel coordinates to screen:
/// `x' = a*x + c*y + e`, `y' = b*x + d*y + f`. Flags 1/2 mirror X/Y and flag 4
/// rotates a clockwise quarter-turn, before non-uniform destination scaling.
fn image_transform(draw: &Draw) -> [f32; 6] {
    let [sx, sy] = draw.source.origin;
    let [sw, sh] = draw.source.size;
    let [dx, dy] = draw.destination.origin;
    let [dw, dh] = draw.destination.size;
    let flip_x = draw.flags & 1 != 0;
    let flip_y = draw.flags & 2 != 0;
    if draw.flags & 4 != 0 {
        let c = if flip_y { dw / sh } else { -dw / sh };
        let b = if flip_x { -dh / sw } else { dh / sw };
        let e = dx + if flip_y { 0. } else { dw } - c * sy;
        let f = dy + if flip_x { dh } else { 0. } - b * sx;
        [0., b, c, 0., e, f]
    } else {
        let a = if flip_x { -dw / sw } else { dw / sw };
        let d = if flip_y { -dh / sh } else { dh / sh };
        let e = dx + if flip_x { dw } else { 0. } - a * sx;
        let f = dy + if flip_y { dh } else { 0. } - d * sy;
        [a, 0., 0., d, e, f]
    }
}

fn placeholder_color(id: u32) -> [u8; 3] {
    let hash = id.wrapping_mul(0x9E37_79B9);
    [
        96 + (hash & 0x7f) as u8,
        96 + ((hash >> 8) & 0x7f) as u8,
        96 + ((hash >> 16) & 0x7f) as u8,
    ]
}

pub(crate) fn num(value: f32) -> String {
    let value = if value == 0. { 0. } else { value };
    let text = format!("{value:.3}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn push_attr(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    push_escaped(out, value);
    out.push('"');
}

pub(crate) fn push_escaped(out: &mut String, value: &str) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\t' => out.push_str("&#9;"),
            c if c.is_control() || c == '\u{FFFE}' || c == '\u{FFFF}' => out.push('\u{FFFD}'),
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Atlas, Font};
    use reborn_formats::bsprite::{AFrame, Anim, BspriteHeader, FModule, Frame, Module};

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
        Atlas { id: 7, header }
    }

    #[test]
    fn scene_svg_is_deterministic_and_grouped() {
        let h = sprite();
        let font = Font::new(
            atlas(&h),
            Some(&[
                Some('e' as u32),
                Some('é' as u32),
                Some('λ' as u32),
                Some('e' as u32),
            ]),
            &[0., 0., 6., 8.],
            2.,
            12.,
        );
        let mut text = Item::new(
            Content::Text(&font, "é λ & <x>", Align::Center),
            [200., 120.],
        );
        text.layer = 2;
        text.depth = -1;
        text.effect = crate::Effect { alpha: 0.75, offset: [0., 10.] };
        let frame = Item::new(Content::Frame(atlas(&h), 0), [20., 30.]);
        let mut animated = Item::new(
            Content::Animation {
                atlas: atlas(&h),
                index: 0,
                elapsed_ms: 10,
                tick_ms: 10,
                plays: 1,
            },
            [40., 50.],
        );
        animated.layer = 1;
        let options = SvgOptions {
            window: [938, 522],
            background: Some([10, 20, 30]),
            textures: &[],
        };
        let view = Viewport::new([938, 522], [938, 522]).unwrap();
        let first = scene_to_svg(view, &[text, frame, animated], options);
        let second = scene_to_svg(view, &[text, frame, animated], options);
        assert_eq!(first, second);
        assert!(first.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg "));
        assert!(first.contains("width=\"938\" height=\"522\" viewBox=\"0 0 938 522\""));
        assert!(first.contains("fill=\"#0a141e\""));
        assert!(first.contains("<g class=\"layer\" data-layer=\"0\">"));
        assert!(first.contains("<g class=\"layer\" data-layer=\"1\">"));
        assert!(first.contains("<g class=\"layer\" data-layer=\"2\">"));
        assert!(first.contains("data-kind=\"text\""));
        assert!(first.contains("data-string=\"é λ &amp; &lt;x&gt;\""));
        assert!(first.contains("data-kind=\"animation\""));
        assert!(first.contains("data-kind=\"frame\""));
        assert!(first.contains("opacity=\"0.75\""));
        assert_eq!(first.matches("<g ").count(), first.matches("</g>").count());
        assert!(first.ends_with("</svg>\n"));
    }

    #[test]
    fn text_escapes_xml_and_invalid_controls() {
        let h = sprite();
        let font = Font::new(
            atlas(&h),
            Some(&[None, None, Some('a' as u32)]),
            &[],
            1.,
            1.,
        );
        let text = Item::new(
            Content::Text(&font, "a < b & \"c\" λ\ncontrôle \u{1}", Align::Right),
            [10., 10.],
        );
        let svg = scene_to_svg(
            Viewport::new([938, 522], [938, 522]).unwrap(),
            &[text],
            SvgOptions::new([938, 522]),
        );
        assert!(svg.contains("data-align=\"right\""));
        assert!(
            svg.contains("data-string=\"a &lt; b &amp; &quot;c&quot; λ&#10;contrôle \u{FFFD}\"")
        );
        assert!(!svg.contains('\u{1}'));
    }

    #[test]
    fn embedded_texture_uses_clip_and_matrix_and_unmatched_uses_rect() {
        let h = sprite();
        let mut item = Item::new(Content::Frame(atlas(&h), 0), [0., 0.]);
        item.effect = crate::Effect {
            alpha: 0.5,
            offset: [0., 0.],
        };
        let view = Viewport::new([938, 522], [938, 522]).unwrap();
        let textures = [SvgTexture {
            id: 7,
            href: "textures/7 & co.png",
            size: [16, 16],
        }];
        let options = SvgOptions {
            textures: &textures,
            ..SvgOptions::new([938, 522])
        };
        let svg = scene_to_svg(view, &[item], options);
        assert!(svg.contains("<defs>"));
        assert!(svg.contains("<clipPath id=\"clip-0\">"));
        assert!(svg.contains("href=\"textures/7 &amp; co.png\""));
        assert!(svg.contains("clip-path=\"url(#clip-0)\""));
        assert!(svg.contains("opacity=\"0.5\""));

        let fallback = scene_to_svg(view, &[item], SvgOptions::new([938, 522]));
        assert!(!fallback.contains("<defs>"));
        assert!(fallback.contains("<rect x="));
        assert!(fallback.contains("fill=\"#"));
    }

    #[test]
    fn orientation_matrix_maps_source_corners_to_destination() {
        for flags in 0..8u8 {
            let draw = Draw {
                texture: 1,
                source: crate::Rect {
                    origin: [3., 4.],
                    size: [5., 7.],
                },
                destination: if flags & 4 != 0 {
                    crate::Rect {
                        origin: [100., 50.],
                        size: [14., 10.],
                    }
                } else {
                    crate::Rect {
                        origin: [100., 50.],
                        size: [10., 14.],
                    }
                },
                flags,
                alpha: 1.,
            };
            let matrix = image_transform(&draw);
            let map = |x: f32, y: f32| {
                [
                    matrix[0] * x + matrix[2] * y + matrix[4],
                    matrix[1] * x + matrix[3] * y + matrix[5],
                ]
            };
            let [sx, sy] = draw.source.origin;
            let [sw, sh] = draw.source.size;
            let [dx, dy] = draw.destination.origin;
            let [dw, dh] = draw.destination.size;
            let corners = [
                map(sx, sy),
                map(sx + sw, sy),
                map(sx, sy + sh),
                map(sx + sw, sy + sh),
            ];
            let min_x = corners.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
            let max_x = corners
                .iter()
                .map(|p| p[0])
                .fold(f32::NEG_INFINITY, f32::max);
            let min_y = corners.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
            let max_y = corners
                .iter()
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!((min_x - dx).abs() < 1e-4, "flags {flags}: {min_x} != {dx}");
            assert!((max_x - (dx + dw)).abs() < 1e-4, "flags {flags}");
            assert!((min_y - dy).abs() < 1e-4, "flags {flags}");
            assert!((max_y - (dy + dh)).abs() < 1e-4, "flags {flags}");
        }
    }

    #[test]
    fn draws_export_preserves_painter_order_and_skips_non_finite() {
        let h = sprite();
        let item = |id: u32, layer: i32| Item {
            layer,
            ..Item::new(Content::Frame(Atlas { id, header: &h }, 0), [0., 0.])
        };
        let draws = crate::compose(
            Viewport::new([938, 522], [938, 522]).unwrap(),
            &[item(1, 1), item(2, 0)],
        );
        let svg = draws_to_svg(&draws, SvgOptions::new([938, 522]));
        assert!(svg.contains("data-index=\"0\" data-texture=\"2\""));
        assert!(svg.contains("data-index=\"1\" data-texture=\"1\""));
        assert!(!svg.contains("class=\"layer\""));

        let bad = Draw {
            texture: 9,
            source: crate::Rect {
                origin: [f32::NAN, 0.],
                size: [1., 1.],
            },
            destination: crate::Rect {
                origin: [0., 0.],
                size: [1., 1.],
            },
            flags: 0,
            alpha: 1.,
        };
        let clean = draws_to_svg(&[bad], SvgOptions::new([10, 10]));
        assert!(!clean.contains("data-texture=\"9\""));
        assert!(clean.contains("</svg>"));
    }
}
